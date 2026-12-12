#!/usr/bin/env python3
"""Build the Red Dwarf humanoid and boss guards.

Three characters as HD and LOD assets:
    rd_simulant     heavy armoured mercenary with a blocky shotgun
    rd_wax_droid    Waxworld assassin in a suit with a blade (single mesh)
    rd_inquisitor   towering robed judge with staff, chains and halo

The Simulant and Inquisitor are exported as named rigid parts in one OBJ so
the game can animate walking, aim and weapon recoil:
    torso, head, arm_l, arm_r, gun, leg_l, leg_r (, pelvis)
The Wax Droid keeps its single-mesh export because its blade is rigid with
the right arm.

Blender convention here:
    +X = model right, -Y = facing direction, +Z = up.
The OBJ is exported with Blender's forward=-Z / up=+Y mapping, which turns
this into the game convention: facing +Z, up +Y, right +X. The origin is at
the feet, centred in X/Y. Every part is exported at its authored world-space
position; the parts are not re-centred independently.

Run:
    RD_GUARDS_NO_RENDER=1 blender --background --python tools/build_rd_guards.py
    blender --background --python tools/build_rd_guards.py

Outputs:
    assets/rd_{simulant,wax_droid,inquisitor}_{hd,lod}.obj + .mtl
    target/rd_guards_preview/parts_report.txt
    target/rd_guards_preview/<stem>_hero.png (unless RD_GUARDS_NO_RENDER=1)
"""

import bpy
import bmesh
import math
import os
from mathutils import Quaternion, Vector

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSET_DIR = os.path.join(ROOT, "assets")
PREVIEW_DIR = os.path.join(ROOT, "target", "rd_guards_preview")
os.makedirs(ASSET_DIR, exist_ok=True)
os.makedirs(PREVIEW_DIR, exist_ok=True)

TAU = math.tau
D = math.radians


# ----------------------------------------------------------------------------
# materials
# ----------------------------------------------------------------------------

def srgb_to_linear(c):
    c = c / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def rgba(rgb):
    return tuple(srgb_to_linear(c) for c in rgb) + (1.0,)


SIMULANT_MATS = {
    "rd_simulant_armour":       ((58, 64, 68),    0.58, 0.54, 0.0),
    "rd_simulant_armour_light": ((112, 118, 120), 0.62, 0.42, 0.0),
    "rd_simulant_armour_dark":  ((27, 30, 33),    0.42, 0.68, 0.0),
    "rd_simulant_skin":         ((126, 79, 64),   0.02, 0.64, 0.0),
    "rd_simulant_metal":        ((96, 84, 68),    0.86, 0.33, 0.0),
    "rd_simulant_gun":          ((37, 36, 34),    0.66, 0.44, 0.0),
    "rd_simulant_visor":        ((66, 255, 174),  0.10, 0.22, 3.0),
}

WAX_MATS = {
    "rd_wax_body":  ((218, 190, 146), 0.02, 0.22, 0.0),
    "rd_wax_light": ((246, 227, 188), 0.02, 0.17, 0.0),
    "rd_wax_dark":  ((118, 91, 61),   0.01, 0.38, 0.0),
    "rd_wax_suit":  ((29, 26, 34),    0.03, 0.54, 0.0),
    "rd_wax_blade": ((185, 194, 198), 0.86, 0.17, 0.0),
    "rd_wax_eye":   ((255, 178, 74),  0.00, 0.20, 2.6),
}

INQUISITOR_MATS = {
    "rd_inquisitor_robe":         ((21, 23, 27),   0.02, 0.82, 0.0),
    "rd_inquisitor_armour":       ((45, 49, 54),   0.56, 0.47, 0.0),
    "rd_inquisitor_armour_light": ((94, 103, 108), 0.72, 0.30, 0.0),
    "rd_inquisitor_dark":         ((9, 10, 12),    0.08, 0.72, 0.0),
    "rd_inquisitor_glow":         ((57, 255, 156), 0.05, 0.22, 3.4),
    "rd_inquisitor_staff":        ((78, 71, 56),   0.80, 0.34, 0.0),
}

MODEL_DEFS = {
    "rd_simulant": {
        "title": "SIMULANT MERCENARY",
        "mats": SIMULANT_MATS,
        "height": (2.05, 2.20),
        "tris": {"hd": (10000, 22000), "lod": (2000, 5000)},
        "x": (-0.70, 0.70),
        "z": (-0.55, 1.05),
    },
    "rd_wax_droid": {
        "title": "WAX DROID ASSASSIN",
        "mats": WAX_MATS,
        "height": (1.80, 1.95),
        "tris": {"hd": (8000, 18000), "lod": (1500, 4000)},
        "x": (-0.60, 0.60),
        "z": (-0.55, 0.95),
    },
    "rd_inquisitor": {
        "title": "THE INQUISITOR",
        "mats": INQUISITOR_MATS,
        "height": (2.50, 2.80),
        "tris": {"hd": (15000, 30000), "lod": (3000, 7000)},
        "x": (-0.95, 0.95),
        "z": (-0.70, 0.95),
    },
}

MATS = {}
MAT_DEFS = {}
ALL_PARTS = []
COMPONENT_STATS = []
LOW_POLY = False
CURRENT_PART = "body"
LAST_SNAP_Z = 0.0

# Rigid-part exports. Part names are the exact `o <name>` names in the OBJ and
# are also the values stored in each primitive's `rd_guard_part` property.
MULTIPART_PARTS = {
    "rd_simulant": (
        "torso", "head", "arm_l", "arm_r", "gun", "leg_l", "leg_r", "pelvis",
    ),
    "rd_inquisitor": (
        "torso", "head", "arm_l", "arm_r", "gun", "leg_l", "leg_r", "pelvis",
    ),
}

# Joint pivots in Blender model space (x right, y back, z up), taken from the
# authored limb roots. They are converted to game axes after the feet snap.
MULTIPART_PIVOTS = {
    "rd_simulant": {
        "hip_l":      (-0.152, 0.000, 1.000),
        "hip_r":      (0.152, 0.000, 1.000),
        "shoulder_l": (-0.370, -0.010, 1.475),
        "shoulder_r": (0.370, -0.010, 1.475),
        "neck":       (0.000, 0.005, 1.620),
        # Underside of the trigger hand, at the top of the authored gun_grip
        # box (its geometric centre is 1.065 m up, 0.325 m forward).
        "gun_grip":   (0.065, -0.300, 1.141),
    },
    "rd_inquisitor": {
        # The robe hides the hip sockets; these sit on the hip-chain belt line
        # above the boots, at the robe's leg spacing.
        "hip_l":      (-0.140, 0.000, 1.390),
        "hip_r":      (0.140, 0.000, 1.390),
        "shoulder_l": (-0.470, 0.000, 1.855),
        "shoulder_r": (0.470, 0.000, 1.855),
        # Neck base just under the hood, inside the collar ring.
        "neck":       (0.000, 0.010, 1.800),
        "gun_grip":   (0.535, -0.145, 1.300),
    },
}

# Combined game-space bbox of the pre-multipart assets. Splitting is purely a
# grouping operation, so these must not move.
EXPECTED_OBJ_BBOX = {
    "rd_simulant_hd": (-0.548065, 0.548065, 0.000000, 2.120565,
                       -0.216107, 0.855000),
    "rd_simulant_lod": (-0.535000, 0.535000, 0.000000, 2.120565,
                        -0.216107, 0.820000),
    "rd_inquisitor_hd": (-0.685000, 0.850000, 0.000000, 2.700703,
                         -0.468958, 0.380172),
    "rd_inquisitor_lod": (-0.685923, 0.850000, 0.000000, 2.700703,
                          -0.421212, 0.371060),
}
BBOX_TOL = 1e-4



def make_materials(defs):
    global MAT_DEFS
    MAT_DEFS = defs
    MATS.clear()
    for name, (rgb, metal, rough, emit) in defs.items():
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        bsdf = m.node_tree.nodes.get("Principled BSDF")
        bsdf.inputs["Base Color"].default_value = rgba(rgb)
        bsdf.inputs["Metallic"].default_value = metal
        bsdf.inputs["Roughness"].default_value = rough
        if emit > 0:
            emis = bsdf.inputs.get("Emission Color") or bsdf.inputs.get("Emission")
            if emis:
                emis.default_value = rgba(rgb)
            strength = bsdf.inputs.get("Emission Strength")
            if strength:
                strength.default_value = emit
        m.diffuse_color = rgba(rgb)
        MATS[name] = m


# ----------------------------------------------------------------------------
# geometry helpers
# ----------------------------------------------------------------------------

def set_part(name):
    global CURRENT_PART
    CURRENT_PART = name


def tag_part(obj):
    obj["rd_guard_part"] = CURRENT_PART
    return obj


def assign(obj, mat):
    obj.data.materials.append(MATS[mat])


def finish(obj, *, bevel=0.0, bevel_segments=2, subsurf=0,
           solidify=0.0, smooth=True, split=40.0):
    if LOW_POLY and bevel > 0.0:
        bevel = min(bevel, 0.006)
        bevel_segments = 1
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    if subsurf > 0:
        mod = obj.modifiers.new("subsurf", "SUBSURF")
        mod.levels = subsurf
        mod.render_levels = subsurf
        bpy.ops.object.modifier_apply(modifier=mod.name)
    if solidify > 0:
        mod = obj.modifiers.new("solidify", "SOLIDIFY")
        mod.thickness = solidify
        mod.offset = 0.0
        bpy.ops.object.modifier_apply(modifier=mod.name)
    if bevel > 0:
        mod = obj.modifiers.new("bevel", "BEVEL")
        mod.width = bevel
        mod.segments = bevel_segments
        mod.limit_method = "ANGLE"
        mod.angle_limit = D(30.0)
        mod.miter_outer = "MITER_ARC"
        mod.use_clamp_overlap = True
        bpy.ops.object.modifier_apply(modifier=mod.name)
    if smooth:
        for p in obj.data.polygons:
            p.use_smooth = True
        if split:
            mod = obj.modifiers.new("edge_split", "EDGE_SPLIT")
            mod.use_edge_angle = True
            mod.split_angle = D(split)
            mod.use_edge_sharp = True
            bpy.ops.object.modifier_apply(modifier=mod.name)
    obj.select_set(False)
    return obj


def create_mesh(name, verts, faces, mat, *, bevel=0.0, bevel_segments=2,
                subsurf=0, solidify=0.0, smooth=True, split=40.0):
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.validate(verbose=False)
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()
    obj = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(obj)
    assign(obj, mat)
    ALL_PARTS.append(tag_part(obj))
    finish(obj, bevel=bevel, bevel_segments=bevel_segments, subsurf=subsurf,
           solidify=solidify, smooth=smooth, split=split)
    return obj


def add_box(name, loc, dims, mat, *, rot=(0, 0, 0), bevel=0.0035,
            bevel_segments=2, subsurf=0, smooth=True, split=40.0):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    obj = bpy.context.object
    obj.name = name
    obj.scale = dims
    assign(obj, mat)
    ALL_PARTS.append(tag_part(obj))
    finish(obj, bevel=bevel, bevel_segments=bevel_segments, subsurf=subsurf,
           smooth=smooth, split=split)
    return obj


def add_sphere(name, loc, radii, mat, *, segments=24, rings=12, rot=(0, 0, 0),
               subsurf=0, smooth=True):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segments, ring_count=rings,
                                         radius=1.0, location=loc, rotation=rot)
    obj = bpy.context.object
    obj.name = name
    obj.scale = radii
    assign(obj, mat)
    ALL_PARTS.append(tag_part(obj))
    finish(obj, subsurf=subsurf, smooth=smooth, split=None)
    return obj


def add_cone_between(name, p0, p1, r0, r1, mat, *, segments=16,
                     bevel=0.0, smooth=True):
    p0 = Vector(p0)
    p1 = Vector(p1)
    axis = p1 - p0
    length = axis.length
    if length < 1e-6:
        return None
    bpy.ops.mesh.primitive_cone_add(vertices=segments, radius1=r0, radius2=r1,
                                    depth=length, end_fill_type="NGON",
                                    location=(0.0, 0.0, 0.0))
    obj = bpy.context.object
    obj.name = name
    obj.rotation_euler = axis.to_track_quat("Z", "Y").to_euler()
    obj.location = (p0 + p1) * 0.5
    assign(obj, mat)
    ALL_PARTS.append(tag_part(obj))
    finish(obj, bevel=bevel, smooth=smooth, split=None)
    return obj


def add_torus(name, loc, major, minor, mat, *, rot=(0, 0, 0),
              scale=(1, 1, 1), major_segments=32, minor_segments=10,
              smooth=True):
    bpy.ops.mesh.primitive_torus_add(location=loc, rotation=rot,
                                     major_radius=major, minor_radius=minor,
                                     major_segments=major_segments,
                                     minor_segments=minor_segments)
    obj = bpy.context.object
    obj.name = name
    obj.scale = scale
    assign(obj, mat)
    ALL_PARTS.append(tag_part(obj))
    finish(obj, smooth=smooth, split=None)
    return obj


def add_loft(name, rings, mat, *, segments=32, subsurf=0, smooth=True,
             close_bottom=True, close_top=True, split=None, bevel=0.0,
             solidify=0.0, a0=0.0, a1=TAU, closed=True):
    """rings: (cx, cy, cz, rx, ry). Angle 0 is the front (-Y)."""
    verts = []
    for (cx, cy, cz, rx, ry) in rings:
        for i in range(segments):
            if closed:
                a = a0 + (a1 - a0) * i / segments
            else:
                a = a0 + (a1 - a0) * i / (segments - 1)
            verts.append((cx + rx * math.sin(a), cy - ry * math.cos(a), cz))
    faces = []
    cols = segments
    for r in range(len(rings) - 1):
        count = cols if closed else cols - 1
        for i in range(count):
            j = (i + 1) % cols
            faces.append((r * cols + i, r * cols + j,
                          (r + 1) * cols + j, (r + 1) * cols + i))
    if closed and close_bottom:
        faces.append(tuple(reversed(range(cols))))
    if closed and close_top:
        base = (len(rings) - 1) * cols
        faces.append(tuple(base + i for i in range(cols)))
    return create_mesh(name, verts, faces, mat, subsurf=subsurf,
                       smooth=smooth, split=split, bevel=bevel,
                       solidify=solidify)


def add_grid(name, rows, mat, *, thickness=0.006, subsurf=0, smooth=True,
             bevel=0.0):
    nr = len(rows)
    nc = len(rows[0])
    verts = [v for row in rows for v in row]
    faces = []
    for r in range(nr - 1):
        for c in range(nc - 1):
            a = r * nc + c
            b = a + 1
            d = (r + 1) * nc + c
            e = d + 1
            faces.append((a, b, e, d))
    return create_mesh(name, verts, faces, mat, solidify=thickness,
                       subsurf=subsurf, smooth=smooth, bevel=bevel,
                       split=None)


def add_tube(name, points, radius, mat, *, sides=8, closed=False,
             radii=None, smooth=True):
    pts = [Vector(p) for p in points]
    if len(pts) < 2:
        return None
    verts = []
    for i, p in enumerate(pts):
        if i == 0:
            t = (pts[1] - pts[0]).normalized()
        elif i == len(pts) - 1:
            t = (pts[-1] - pts[-2]).normalized()
        else:
            t = (pts[i + 1] - pts[i - 1]).normalized()
        up = Vector((0.0, 0.0, 1.0))
        if abs(t.dot(up)) > 0.95:
            up = Vector((0.0, 1.0, 0.0))
        n = t.cross(up).normalized()
        b = n.cross(t).normalized()
        r = radius if radii is None else radii[i]
        for s in range(sides):
            a = TAU * s / sides
            verts.append(p + n * (math.cos(a) * r) + b * (math.sin(a) * r))
    faces = []
    for i in range(len(pts) - 1):
        for s in range(sides):
            j = (s + 1) % sides
            faces.append((i * sides + s, i * sides + j,
                          (i + 1) * sides + j, (i + 1) * sides + s))
    if closed:
        for s in range(sides):
            j = (s + 1) % sides
            faces.append(((len(pts) - 1) * sides + s,
                          (len(pts) - 1) * sides + j, j, s))
    else:
        faces.append(tuple(reversed(range(sides))))
        base = (len(pts) - 1) * sides
        faces.append(tuple(base + s for s in range(sides)))
    return create_mesh(name, verts, faces, mat, smooth=smooth, split=None)


def ring_at(rings, z):
    if z <= rings[0][2]:
        r = rings[0]
        return r[3], r[4], r[1]
    if z >= rings[-1][2]:
        r = rings[-1]
        return r[3], r[4], r[1]
    for i in range(len(rings) - 1):
        a, b = rings[i], rings[i + 1]
        if a[2] <= z <= b[2]:
            t = (z - a[2]) / max(1e-6, b[2] - a[2])
            return (a[3] + (b[3] - a[3]) * t,
                    a[4] + (b[4] - a[4]) * t,
                    a[1] + (b[1] - a[1]) * t)
    r = rings[-1]
    return r[3], r[4], r[1]


def add_curved_panel(name, rings, zs, angles, mat, *, offset=0.008,
                     thickness=0.008, subsurf=0, bevel=0.0):
    rows = []
    for z in zs:
        rx, ry, cy = ring_at(rings, z)
        rows.append([((rx + offset) * math.sin(a),
                      cy - (ry + offset) * math.cos(a), z)
                     for a in angles])
    return add_grid(name, rows, mat, thickness=thickness, subsurf=subsurf,
                    bevel=bevel)


def add_spike(name, p0, p1, r0, mat, *, segments=10):
    return add_cone_between(name, p0, p1, r0, 0.004, mat, segments=segments)


def add_finger(name, base, mid, tip, r0, r1, mat, *, lod=False,
               knuckle=True):
    seg = 6 if lod else 8
    add_cone_between(name + "_a", base, mid, r0, r0 * 0.92, mat,
                     segments=seg)
    add_cone_between(name + "_b", mid, tip, r0 * 0.90, r1, mat,
                     segments=seg)
    if not lod and knuckle:
        add_sphere(name + "_knuckle", mid,
                   (r0 * 0.95, r0 * 0.95, r0 * 0.95), mat,
                   segments=8, rings=5)


def add_chain(name, points, links, mat, *, major=0.042, minor=0.009,
              major_segments=16, minor_segments=5, stretch=1.35):
    pts = [Vector(p) for p in points]
    lengths = [0.0]
    for i in range(len(pts) - 1):
        lengths.append(lengths[-1] + (pts[i + 1] - pts[i]).length)
    total = lengths[-1]
    if total <= 1e-6:
        return
    for k in range(links):
        s = total * (k + 0.5) / links
        seg = 0
        while seg < len(lengths) - 2 and s > lengths[seg + 1]:
            seg += 1
        t = (s - lengths[seg]) / max(1e-6, lengths[seg + 1] - lengths[seg])
        p = pts[seg].lerp(pts[seg + 1], t)
        tangent = (pts[seg + 1] - pts[seg]).normalized()
        q = tangent.to_track_quat("Z", "Y")
        if k % 2:
            q = q @ Quaternion((0.0, 0.0, 1.0), D(90))
        add_torus(f"{name}_{k:02d}", p, major, minor, mat,
                  rot=q.to_euler(), scale=(stretch, 1.0, 1.0),
                  major_segments=major_segments,
                  minor_segments=minor_segments)


# ----------------------------------------------------------------------------
# SIMULANT - heavy armoured mercenary with shotgun
# ----------------------------------------------------------------------------

SIM_TORSO = [
    (0.0, 0.010, 0.98, 0.188, 0.136),
    (0.0, 0.004, 1.10, 0.212, 0.152),
    (0.0, 0.000, 1.24, 0.232, 0.166),
    (0.0, 0.004, 1.38, 0.258, 0.176),
    (0.0, 0.010, 1.50, 0.272, 0.184),
    (0.0, 0.012, 1.57, 0.202, 0.154),
]


def build_simulant(lod=False):
    seg = 12 if lod else 24
    for side in (-1, 1):
        set_part("leg_l" if side < 0 else "leg_r")
        sx = side * 0.155
        # boots
        add_box("sole", (sx, -0.065, 0.032), (0.202, 0.345, 0.064),
                "rd_simulant_armour_dark", bevel=0.012 if lod else 0.024,
                bevel_segments=2 if lod else 3, split=None)
        boot_rings = [(sx, -0.030, 0.060, 0.083, 0.132)]
        if not lod:
            boot_rings.append((sx, -0.020, 0.130, 0.082, 0.116))
        boot_rings.append((sx, -0.010, 0.235, 0.076, 0.094))
        add_loft("boot", boot_rings,
                 "rd_simulant_armour", segments=seg,
                 subsurf=0 if lod else 1, close_bottom=False,
                 close_top=False)
        add_box("toe_cap", (sx, -0.173, 0.062), (0.160, 0.120, 0.098),
                "rd_simulant_armour_light", bevel=0.010, split=None)
        if not lod:
            add_box("toe_band", (sx, -0.205, 0.035), (0.150, 0.050, 0.035),
                    "rd_simulant_metal", bevel=0.004, split=None)
        add_torus("ankle_ring", (sx, -0.012, 0.222), 0.078, 0.011,
                  "rd_simulant_metal", scale=(1.0, 1.18, 1.0),
                  major_segments=seg, minor_segments=6)
        # shins and knees
        knee = (sx, -0.020, 0.565)
        ankle = (sx, 0.000, 0.160)
        add_cone_between("calf", knee, ankle, 0.078, 0.058,
                         "rd_simulant_armour", segments=seg)
        add_sphere("knee", knee, (0.083, 0.082, 0.078),
                   "rd_simulant_armour_dark",
                   segments=seg, rings=max(6, seg // 2))
        add_box("knee_cap", (sx, -0.088, 0.566), (0.166, 0.060, 0.160),
                "rd_simulant_armour_light", rot=(D(-5), 0, 0),
                bevel=0.012, split=None)
        if not lod:
            add_spike("knee_spike", (sx, -0.118, 0.585),
                      (sx, -0.210, 0.545), 0.018, "rd_simulant_metal",
                      segments=8)
        add_box("shin_plate", (sx, -0.082, 0.334), (0.148, 0.046, 0.260),
                "rd_simulant_armour", rot=(D(-3), 0, 0),
                bevel=0.010, split=None)
        if not lod:
            add_box("shin_trim", (sx, -0.108, 0.392), (0.112, 0.012, 0.024),
                    "rd_simulant_metal", bevel=0.002, split=None)
        # thighs
        hip = (side * 0.152, 0.000, 1.000)
        add_cone_between("thigh", hip, knee, 0.108, 0.086,
                         "rd_simulant_armour", segments=seg)
        add_box("thigh_plate", (sx + side * 0.018, -0.070, 0.820),
                (0.172, 0.052, 0.240), "rd_simulant_armour_dark",
                rot=(0, side * D(-5), 0), bevel=0.010, split=None)
        if not lod:
            add_box("thigh_strap", (sx, -0.020, 0.740),
                    (0.190, 0.192, 0.028),
                    "rd_simulant_metal", bevel=0.005, split=None)
            add_box("hip_plate", (side * 0.245, -0.015, 0.965),
                    (0.058, 0.210, 0.180), "rd_simulant_armour_light",
                    rot=(0, side * D(-8), 0), bevel=0.010, split=None)
            add_spike("hip_spike", (side * 0.270, -0.030, 1.020),
                      (side * 0.335, -0.060, 1.120), 0.017,
                      "rd_simulant_metal", segments=8)

    # pelvis and belt
    set_part("pelvis")
    add_loft("pelvis",
             [(0.0, 0.005, 0.920, 0.198, 0.148),
              (0.0, 0.002, 1.000, 0.218, 0.160),
              (0.0, 0.006, 1.060, 0.210, 0.156)],
             "rd_simulant_armour_dark", segments=seg,
             subsurf=0 if lod else 1, close_bottom=True, close_top=False)
    add_torus("belt", (0.0, 0.002, 1.048), 0.218, 0.024,
              "rd_simulant_metal", scale=(1.0, 0.74, 1.0),
              major_segments=seg, minor_segments=6)
    add_box("buckle", (0.0, -0.166, 1.046), (0.092, 0.036, 0.070),
            "rd_simulant_armour_light", bevel=0.008, split=None)
    add_box("buckle_core", (0.0, -0.188, 1.046), (0.044, 0.010, 0.038),
            "rd_simulant_metal", bevel=0.003, split=None)
    add_box("codpiece", (0.0, -0.140, 0.965), (0.118, 0.055, 0.120),
            "rd_simulant_armour", rot=(D(8), 0, 0), bevel=0.010, split=None)
    if not lod:
        for side in (-1, 1):
            add_box("pouch", (side * 0.200, -0.090, 0.988),
                    (0.076, 0.066, 0.104), "rd_simulant_armour_dark",
                    rot=(0, 0, side * D(7)), bevel=0.008, split=None)

    # bare muscle carapace; the armour is bolted over it in panels
    set_part("torso")
    add_loft("torso_skin", SIM_TORSO, "rd_simulant_skin", segments=seg,
             subsurf=0 if lod else 1, close_bottom=True, close_top=False)
    front = [-1.15 + 2.30 * i / 8.0 for i in range(9)]
    add_curved_panel("chest_plate", SIM_TORSO,
                     [1.180, 1.235, 1.290, 1.345, 1.400, 1.455, 1.500],
                     front, "rd_simulant_armour", offset=0.030,
                     thickness=0.010 if lod else 0.018,
                     subsurf=0 if lod else 1, bevel=0.0)
    if not lod:
        add_curved_panel("chest_ridge", SIM_TORSO,
                         [1.250, 1.340, 1.430], [-0.10, 0.0, 0.10],
                         "rd_simulant_armour_light", offset=0.046,
                         thickness=0.006, subsurf=0)
        # torn plate window showing the muscle carapace and cables beneath
        add_sphere("wound_cavity", (0.135, -0.238, 1.345),
                   (0.076, 0.022, 0.106), "rd_simulant_gun",
                   segments=16, rings=8)
        for i, xx in enumerate((0.092, 0.122, 0.152, 0.182)):
            add_cone_between("muscle_strand",
                             (xx, -0.252, 1.264),
                             (xx + 0.008, -0.256, 1.414),
                             0.014, 0.010, "rd_simulant_skin",
                             segments=7)
            add_sphere("muscle_bulge", (xx, -0.258, 1.345),
                       (0.019, 0.010, 0.043), "rd_simulant_skin",
                       segments=8, rings=5)
        add_cone_between("muscle_fibre",
                         (0.085, -0.254, 1.310),
                         (0.195, -0.254, 1.288),
                         0.008, 0.006, "rd_simulant_skin",
                         segments=6)
        for side in (-1, 1):
            add_box("plate_jag", (0.135 + side * 0.082, -0.230, 1.355),
                    (0.026, 0.020, 0.110), "rd_simulant_armour_light",
                    rot=(0, side * D(12), side * D(8)), bevel=0.004,
                    split=None)
        add_box("plate_jag_top", (0.135, -0.236, 1.438),
                (0.158, 0.020, 0.026), "rd_simulant_armour_light",
                rot=(D(0), D(0), D(-8)), bevel=0.004, split=None)
        add_box("plate_jag_bottom", (0.135, -0.232, 1.252),
                (0.120, 0.020, 0.022), "rd_simulant_armour_light",
                rot=(D(0), D(0), D(6)), bevel=0.004, split=None)
        add_tube("chest_cable_a",
                 [(0.070, -0.238, 1.440), (0.115, -0.262, 1.390),
                  (0.150, -0.268, 1.335), (0.150, -0.262, 1.290)],
                 0.010, "rd_simulant_metal", sides=6)
        add_tube("chest_cable_b",
                 [(0.020, -0.236, 1.430), (0.060, -0.264, 1.370),
                  (0.088, -0.266, 1.310)],
                 0.008, "rd_simulant_metal", sides=5)
        add_tube("flank_cable",
                 [(-0.230, -0.130, 1.300), (-0.248, -0.160, 1.220),
                  (-0.236, -0.155, 1.130)],
                 0.012, "rd_simulant_metal", sides=6)
        # battle scars and strap work on the plate
        for i, (xx, zz, ang) in enumerate(((-0.085, 1.405, 28),
                                           (0.045, 1.300, -22),
                                           (-0.150, 1.285, 14))):
            add_box("plate_scar", (xx, -0.226, zz),
                    (0.135, 0.010, 0.014),
                    "rd_simulant_armour_dark", rot=(0, D(ang), 0),
                    bevel=0.002, split=None)
        for xx in (-0.175, 0.175):
            add_box("chest_seam", (xx, -0.220, 1.330),
                    (0.016, 0.018, 0.190), "rd_simulant_armour_dark",
                    bevel=0.003, split=None)
    ab_heights = (1.055, 1.155) if lod else (1.055, 1.125, 1.195)
    ab_cols = 5 if lod else 7
    for z in ab_heights:
        add_curved_panel("ab_plate", SIM_TORSO, [z, z + 0.052],
                         [-0.82 + 1.64 * i / (ab_cols - 1)
                          for i in range(ab_cols)],
                         "rd_simulant_armour_dark", offset=0.026,
                         thickness=0.010, subsurf=0)
    add_curved_panel("back_plate", SIM_TORSO,
                     [1.180, 1.300, 1.420, 1.510],
                     [math.pi - 0.95 + 1.90 * i / 7.0 for i in range(8)],
                     "rd_simulant_armour_dark", offset=0.022,
                     thickness=0.012, subsurf=0)
    # exposed spine and cables in the open back
    add_tube("spine_cable",
             [(0.0, 0.150, 1.060), (0.0, 0.180, 1.220),
              (0.0, 0.190, 1.380), (0.0, 0.172, 1.520)],
             0.022, "rd_simulant_metal", sides=8)
    if not lod:
        for side in (-1, 1):
            add_tube("rib_cable",
                     [(side * 0.150, 0.132, 1.080),
                      (side * 0.182, 0.155, 1.230),
                      (side * 0.190, 0.158, 1.390),
                      (side * 0.150, 0.142, 1.500)],
                     0.011, "rd_simulant_metal", sides=6)
            add_curved_panel("side_plate", SIM_TORSO,
                             [1.220, 1.340, 1.460],
                             [side * g for g in (1.10, 1.35, 1.60, 1.85)],
                             "rd_simulant_armour", offset=0.022,
                             thickness=0.012, subsurf=0)
    # collar / neck
    add_tube("neck", [(0.0, 0.005, 1.545), (0.0, 0.005, 1.660)],
             0.072, "rd_simulant_skin", sides=seg)
    add_torus("collar", (0.0, 0.006, 1.590), 0.112, 0.026,
              "rd_simulant_armour_dark", scale=(1.0, 0.90, 1.0),
              major_segments=seg, minor_segments=6)
    add_curved_panel("collar_plate", SIM_TORSO,
                     [1.532, 1.575],
                     [-1.0 + 2.0 * i / 7.0 for i in range(8)],
                     "rd_simulant_armour", offset=0.026,
                     thickness=0.010, subsurf=0)

    # shoulders (rigid with the torso; the arms pivot underneath)
    set_part("torso")
    for side in (-1, 1):
        sx = side * 0.355
        add_sphere("pauldron_core", (sx, 0.000, 1.505),
                   (0.175, 0.155, 0.120), "rd_simulant_armour",
                   segments=seg, rings=max(6, seg // 2))
        add_sphere("pauldron_plate", (sx + side * 0.015, -0.006, 1.535),
                   (0.165, 0.145, 0.075),
                   "rd_simulant_armour_light",
                   segments=seg, rings=max(6, seg // 2))
        add_box("pauldron_edge", (sx, -0.010, 1.455),
                (0.320, 0.250, 0.032), "rd_simulant_armour_dark",
                rot=(0, side * D(-8), 0), bevel=0.008, split=None)
        add_spike("shoulder_spike_a", (sx + side * 0.040, 0.020, 1.590),
                  (sx + side * 0.120, 0.050, 1.770), 0.032,
                  "rd_simulant_metal", segments=10)
        if not lod:
            add_spike("shoulder_spike_b", (sx + side * 0.100, 0.070, 1.550),
                      (sx + side * 0.190, 0.100, 1.680), 0.022,
                      "rd_simulant_metal", segments=8)
            for k in (-1, 0, 1):
                add_sphere("shoulder_bolt",
                           (sx + side * 0.13, -0.09 + k * 0.085, 1.575),
                           (0.014, 0.014, 0.010),
                           "rd_simulant_metal", segments=8, rings=5)

    # arms
    set_part("arm_l")
    l_sh = (-0.370, -0.010, 1.475)
    l_el = (-0.430, -0.070, 1.265)
    l_wr = (-0.300, -0.355, 1.205)
    add_sphere("l_shoulder_ball", l_sh, (0.092, 0.090, 0.090),
               "rd_simulant_armour_dark", segments=seg,
               rings=max(6, seg // 2))
    add_cone_between("l_upper", l_sh, l_el, 0.088, 0.070,
                     "rd_simulant_skin", segments=seg)
    add_box("l_upper_plate", (-0.405, -0.030, 1.390),
            (0.160, 0.150, 0.170), "rd_simulant_armour",
            rot=(D(-10), 0, D(-8)), bevel=0.010, split=None)
    add_sphere("l_elbow", l_el, (0.074, 0.072, 0.070),
               "rd_simulant_armour_dark", segments=seg,
               rings=max(6, seg // 2))
    add_cone_between("l_fore", l_el, l_wr, 0.070, 0.056,
                     "rd_simulant_armour", segments=seg)
    if not lod:
        add_box("l_fore_plate", (-0.380, -0.215, 1.245),
                (0.142, 0.210, 0.130), "rd_simulant_armour_light",
                rot=(D(-38), 0, D(-4)), bevel=0.010, split=None)
        add_tube("l_fore_cable",
                 [(-0.430, -0.120, 1.260), (-0.405, -0.230, 1.225),
                  (-0.355, -0.315, 1.205)],
                 0.011, "rd_simulant_metal", sides=6)

    set_part("arm_r")
    r_sh = (0.370, -0.010, 1.475)
    r_el = (0.395, -0.155, 1.280)
    r_wr = (0.150, -0.300, 1.160)
    add_sphere("r_shoulder_ball", r_sh, (0.092, 0.090, 0.090),
               "rd_simulant_armour_dark", segments=seg,
               rings=max(6, seg // 2))
    add_cone_between("r_upper", r_sh, r_el, 0.088, 0.070,
                     "rd_simulant_armour", segments=seg)
    add_box("r_upper_plate", (0.400, -0.075, 1.395),
            (0.158, 0.150, 0.170), "rd_simulant_armour_light",
            rot=(D(-14), 0, D(8)), bevel=0.010, split=None)
    add_sphere("r_elbow", r_el, (0.074, 0.072, 0.070),
               "rd_simulant_armour_dark", segments=seg,
               rings=max(6, seg // 2))
    add_cone_between("r_fore", r_el, r_wr, 0.070, 0.054,
                     "rd_simulant_skin", segments=seg)
    if not lod:
        add_box("r_fore_plate", (0.300, -0.235, 1.225),
                (0.142, 0.185, 0.125), "rd_simulant_armour",
                rot=(D(-52), 0, D(-16)), bevel=0.010, split=None)
        add_tube("r_fore_cable",
                 [(0.392, -0.165, 1.275), (0.330, -0.235, 1.225),
                  (0.205, -0.292, 1.165)],
                 0.010, "rd_simulant_metal", sides=6)

    # hands (keep each hand with its own arm)
    for side, wrist, grip in ((-1, l_wr, "support"),
                              (1, r_wr, "trigger")):
        set_part("arm_l" if side < 0 else "arm_r")
        hx, hy, hz = wrist
        add_sphere("hand", (hx - 0.040, hy - 0.038, hz - 0.005),
                   (0.056, 0.060, 0.050), "rd_simulant_skin",
                   segments=seg, rings=max(6, seg // 2))
        if lod:
            add_box("fingers", (hx - 0.060, hy - 0.090, hz - 0.025),
                    (0.085, 0.085, 0.075), "rd_simulant_skin",
                    bevel=0.012, split=None)
        else:
            for i in range(4):
                off = (i - 1.5) * 0.021
                add_finger("finger",
                           (hx - 0.055 + off, hy - 0.082, hz - 0.010),
                           (hx - 0.062 + off, hy - 0.112, hz - 0.040),
                           (hx - 0.048 + off, hy - 0.135, hz - 0.065),
                           0.011, 0.0075, "rd_simulant_skin")
            add_finger("thumb", (hx + 0.005, hy - 0.045, hz + 0.010),
                       (hx + 0.020, hy - 0.070, hz - 0.010),
                       (hx + 0.018, hy - 0.092, hz - 0.038),
                       0.013, 0.0085, "rd_simulant_skin")

    # helmet and head
    set_part("head")
    add_sphere("helmet", (0.0, 0.006, 1.775), (0.138, 0.148, 0.158),
               "rd_simulant_armour_dark", segments=seg,
               rings=max(6, seg // 2))
    add_box("faceplate", (0.0, -0.120, 1.758), (0.208, 0.090, 0.178),
            "rd_simulant_armour", rot=(D(3), 0, 0), bevel=0.014, split=None)
    add_box("brow", (0.0, -0.168, 1.830), (0.220, 0.036, 0.052),
            "rd_simulant_armour_light", bevel=0.006, split=None)
    add_box("visor", (0.0, -0.174, 1.782), (0.176, 0.020, 0.052),
            "rd_simulant_visor", bevel=0.008, split=None)
    add_box("jaw_guard", (0.0, -0.132, 1.678), (0.160, 0.076, 0.080),
            "rd_simulant_armour_dark", bevel=0.008, split=None)
    for side in (-1, 1):
        if not lod:
            add_box("cheek_vent", (side * 0.092, -0.146, 1.700),
                    (0.040, 0.030, 0.090), "rd_simulant_metal",
                    rot=(0, side * D(9), 0), bevel=0.005, split=None)
            add_sphere("ear_disc", (side * 0.138, -0.010, 1.768),
                       (0.026, 0.036, 0.040), "rd_simulant_metal",
                       segments=14, rings=6)
            add_box("helmet_stud", (side * 0.075, -0.060, 1.920),
                    (0.032, 0.032, 0.030),
                    "rd_simulant_armour_light", bevel=0.004, split=None)
        add_spike("helmet_horn", (side * 0.105, 0.050, 1.885),
                  (side * 0.175, 0.080, 2.070), 0.024,
                  "rd_simulant_metal", segments=10)
    add_spike("crest_spike", (0.0, 0.030, 1.910), (0.0, 0.060, 2.120),
              0.030, "rd_simulant_metal", segments=12)
    add_tube("neck_cable",
             [(-0.085, 0.080, 1.620), (-0.070, 0.120, 1.520),
              (-0.040, 0.145, 1.420)],
             0.012, "rd_simulant_metal", sides=6)
    add_tube("neck_cable_r",
             [(0.085, 0.080, 1.620), (0.078, 0.118, 1.510),
              (0.055, 0.150, 1.400)],
             0.012, "rd_simulant_metal", sides=6)

    # blocky shotgun held across the chest
    set_part("gun")
    gx, gy, gz = 0.055, -0.430, 1.190
    if lod:
        add_box("gun_body", (gx, gy, gz), (0.112, 0.360, 0.135),
                "rd_simulant_gun", bevel=0.010, split=None)
        add_box("gun_stock", (gx + 0.010, gy + 0.235, gz - 0.030),
                (0.095, 0.160, 0.115), "rd_simulant_gun",
                rot=(D(-8), 0, 0), bevel=0.008, split=None)
        add_cone_between("gun_barrel",
                         (gx, gy - 0.165, gz + 0.020),
                         (gx, gy - 0.390, gz + 0.020), 0.036, 0.032,
                         "rd_simulant_metal", segments=12)
        add_box("gun_glow", (gx, gy - 0.150, gz + 0.020),
                (0.020, 0.030, 0.026), "rd_simulant_visor",
                bevel=0.003, split=None)
        return

    add_box("gun_body", (gx, gy, gz), (0.118, 0.370, 0.142),
            "rd_simulant_gun", bevel=0.008, split=None)
    add_box("gun_top", (gx, gy - 0.010, gz + 0.084),
            (0.092, 0.300, 0.034), "rd_simulant_metal",
            bevel=0.006, split=None)
    add_box("gun_stock", (gx + 0.010, gy + 0.250, gz - 0.032),
            (0.100, 0.190, 0.120), "rd_simulant_gun",
            rot=(D(-8), 0, 0), bevel=0.008, split=None)
    add_box("gun_stock_butt", (gx + 0.012, gy + 0.355, gz - 0.044),
            (0.118, 0.055, 0.150), "rd_simulant_metal",
            rot=(D(-8), 0, 0), bevel=0.010, split=None)
    add_cone_between("gun_barrel",
                     (gx, gy - 0.170, gz + 0.022),
                     (gx, gy - 0.400, gz + 0.022), 0.040, 0.034,
                     "rd_simulant_metal", segments=16)
    add_cone_between("gun_muzzle",
                     (gx, gy - 0.390, gz + 0.022),
                     (gx, gy - 0.425, gz + 0.022), 0.046, 0.052,
                     "rd_simulant_gun", segments=16)
    add_box("gun_pump", (gx, gy - 0.260, gz - 0.045),
            (0.110, 0.155, 0.080), "rd_simulant_gun",
            bevel=0.010, split=None)
    add_box("gun_glow", (gx, gy - 0.150, gz + 0.022),
            (0.020, 0.030, 0.026), "rd_simulant_visor",
            bevel=0.003, split=None)
    add_box("gun_sight", (gx, gy - 0.070, gz + 0.118),
            (0.030, 0.026, 0.028), "rd_simulant_armour_light",
            bevel=0.003, split=None)
    add_box("gun_grip", (gx + 0.010, gy + 0.105, gz - 0.125),
            (0.072, 0.080, 0.160), "rd_simulant_gun",
            rot=(D(-18), 0, 0), bevel=0.008, split=None)
    add_box("gun_trigger_guard", (gx, gy + 0.030, gz - 0.072),
            (0.050, 0.085, 0.020), "rd_simulant_metal",
            bevel=0.004, split=None)
    add_torus("gun_sling_ring", (gx - 0.066, gy + 0.150, gz + 0.010),
              0.028, 0.006, "rd_simulant_metal",
              rot=(0, D(90), 0), major_segments=12,
              minor_segments=5)
    add_tube("gun_sling",
             [(gx - 0.070, gy + 0.160, gz + 0.010),
              (-0.140, -0.240, 1.360), (-0.260, -0.090, 1.450)],
             0.012, "rd_simulant_metal", sides=6)


# ----------------------------------------------------------------------------
# WAX DROID - Waxworld assassin
# ----------------------------------------------------------------------------

WAX_TORSO = [
    (0.0, 0.006, 0.900, 0.158, 0.112),
    (0.0, 0.004, 1.040, 0.168, 0.118),
    (0.0, 0.002, 1.180, 0.180, 0.124),
    (0.0, 0.004, 1.330, 0.198, 0.132),
    (0.0, 0.006, 1.440, 0.208, 0.136),
    (0.0, 0.008, 1.500, 0.150, 0.112),
]


def add_blade(name, base, tip, width, thickness, mat, *, curve=0.06,
              segments=7, lod=False):
    base = Vector(base)
    tip = Vector(tip)
    axis = tip - base
    length = axis.length
    q = axis.to_track_quat("Z", "Y")
    rings = []
    n = 4 if lod else max(5, segments)
    for i in range(n):
        s = i / n
        w = width * (0.35 + 0.75 * math.sin(math.pi * (0.10 + 0.86 * s)))
        th = max(0.0015, thickness * (0.35 + 0.65 * math.sin(math.pi * s)))
        bend = curve * math.sin(math.pi * s)
        ring = []
        for sx, sy in ((1, 1), (-1, 1), (-1, -1), (1, -1)):
            local = Vector((sx * w + bend, sy * th * 0.5, s * length))
            ring.append(base + q @ local)
        rings.append(ring)
    verts = [v for ring in rings for v in ring]
    faces = []
    for r in range(len(rings) - 1):
        for c in range(4):
            j = (c + 1) % 4
            faces.append((r * 4 + c, r * 4 + j,
                          (r + 1) * 4 + j, (r + 1) * 4 + c))
    faces.append((3, 2, 1, 0))
    tip_local = Vector((curve * math.sin(math.pi * 0.98), 0.0, length))
    tip_i = len(verts)
    verts.append(base + q @ tip_local)
    last = (len(rings) - 1) * 4
    for c in range(4):
        j = (c + 1) % 4
        faces.append((last + c, last + j, tip_i))
    return create_mesh(name, verts, faces, mat, smooth=True, split=None)


def build_wax_droid(lod=False):
    seg = 10 if lod else 24
    seg_j = 10 if lod else 18
    # museum plinth under the right foot
    set_part("plinth")
    add_box("plinth", (0.175, -0.010, 0.070), (0.360, 0.440, 0.140),
            "rd_wax_dark", bevel=0.012 if lod else 0.022,
            bevel_segments=2 if lod else 3, split=None)
    add_box("plinth_top", (0.175, -0.010, 0.143), (0.310, 0.390, 0.022),
            "rd_wax_light", bevel=0.006, split=None)
    add_box("plinth_plaque", (0.175, -0.238, 0.088), (0.200, 0.014, 0.060),
            "rd_wax_blade", bevel=0.004, split=None)
    if not lod:
        for i in range(3):
            add_box("plinth_step", (0.175, -0.010, 0.160 + i * 0.012),
                    (0.300 - i * 0.018, 0.380 - i * 0.018, 0.010),
                    "rd_wax_dark", bevel=0.003, split=None)

    # legs
    set_part("legs")
    for side in (-1, 1):
        sx = side * 0.105
        hip = (side * 0.112, 0.002, 0.925)
        if side > 0:
            ankle = (0.155, -0.005, 0.175)
            knee = (0.135, -0.018, 0.545)
        else:
            ankle = (-0.120, -0.015, 0.095)
            knee = (-0.120, -0.020, 0.535)
        add_cone_between("trouser", hip, knee, 0.088, 0.068,
                         "rd_wax_suit", segments=seg)
        add_cone_between("trouser_lower", knee, ankle, 0.066, 0.050,
                         "rd_wax_suit", segments=seg)
        add_sphere("knee", knee, (0.066, 0.066, 0.060),
                   "rd_wax_suit", segments=seg, rings=max(6, seg // 2))
        if side < 0:
            add_box("shoe", (sx, -0.075, 0.050), (0.128, 0.285, 0.100),
                    "rd_wax_suit",
                    bevel=0.014, bevel_segments=2 if lod else 3, split=None)
            add_box("shoe_cap", (sx, -0.185, 0.047), (0.118, 0.075, 0.072),
                    "rd_wax_dark", bevel=0.008, split=None)
            add_box("shoe_heel", (sx, 0.048, 0.026), (0.110, 0.060, 0.052),
                    "rd_wax_dark", bevel=0.006, split=None)
            add_cone_between("ankle", (sx, -0.010, 0.095),
                             (sx, -0.008, 0.145), 0.050, 0.053,
                             "rd_wax_body", segments=seg)
        else:
            add_cone_between("plinth_leg", (0.155, -0.005, 0.150),
                             (0.155, -0.005, 0.205), 0.058, 0.058,
                             "rd_wax_body", segments=seg)
            add_torus("plinth_cuff", (0.155, -0.005, 0.205), 0.062, 0.012,
                      "rd_wax_light", major_segments=seg, minor_segments=5)

    # coat and torso
    set_part("coat")
    add_loft("coat_skirt",
             [(0.0, 0.008, 0.560, 0.218, 0.178),
              (0.0, 0.006, 0.700, 0.204, 0.164),
              (0.0, 0.004, 0.860, 0.186, 0.144),
              (0.0, 0.004, 0.980, 0.172, 0.128)],
             "rd_wax_suit", segments=seg, subsurf=0 if lod else 1,
             close_bottom=False, close_top=False)
    add_torus("coat_hem", (0.0, 0.008, 0.566), 0.218, 0.009,
              "rd_wax_dark", scale=(1.0, 0.82, 1.0),
              major_segments=seg, minor_segments=5)
    add_loft("torso", WAX_TORSO, "rd_wax_suit", segments=seg,
             subsurf=0 if lod else 1, close_bottom=False,
             close_top=False)
    # shirt front, lapels and tie
    add_box("shirt", (0.0, -0.132, 1.360), (0.122, 0.018, 0.240),
            "rd_wax_light", bevel=0.006, split=None)
    for side in (-1, 1):
        add_box("lapel", (side * 0.074, -0.145, 1.390),
                (0.086, 0.030, 0.220), "rd_wax_suit",
                rot=(D(0), side * D(16), side * D(-12)),
                bevel=0.006, split=None)
        add_box("collar", (side * 0.062, -0.118, 1.505),
                (0.072, 0.052, 0.070), "rd_wax_light",
                rot=(D(12), side * D(-8), 0), bevel=0.006, split=None)
    add_box("tie", (0.0, -0.152, 1.405), (0.032, 0.014, 0.130),
            "rd_wax_dark", bevel=0.004, split=None)
    add_sphere("tie_knot", (0.0, -0.158, 1.478), (0.030, 0.016, 0.024),
               "rd_wax_dark", segments=10 if lod else 14, rings=6)
    for k in range(3):
        add_sphere("button", (0.0, -0.146, 1.300 - k * 0.070),
                   (0.012, 0.010, 0.012), "rd_wax_light",
                   segments=8, rings=5)
    if not lod:
        for side in (-1, 1):
            add_box("pocket", (side * 0.125, -0.130, 1.085),
                    (0.102, 0.026, 0.048), "rd_wax_dark",
                    rot=(0, 0, side * D(-6)), bevel=0.005, split=None)
        # coat tails behind the legs
        for side in (-1, 1):
            rows = []
            for r in range(4):
                t = r / 3.0
                z = 0.960 - 0.560 * t
                row = []
                for c in range(4):
                    u = c / 3.0
                    x = side * (0.020 + 0.155 * u + 0.030 * t)
                    y = 0.128 + 0.050 * t + 0.020 * math.sin(
                        2.5 * math.pi * u) * t
                    row.append((x, y, z))
                rows.append(row)
            add_grid("coat_tail", rows, "rd_wax_suit", thickness=0.012,
                     subsurf=0)
    # melting shoulders: wax flesh over the suit, with drips
    set_part("shoulders")
    for side in (-1, 1):
        sx = side * 0.172
        add_sphere("wax_shoulder", (sx, 0.000, 1.448),
                   (0.128, 0.118, 0.090), "rd_wax_body",
                   segments=seg_j, rings=max(6, seg_j // 2))
        add_sphere("wax_shoulder_light", (sx, -0.020, 1.466),
                   (0.104, 0.092, 0.050), "rd_wax_light",
                   segments=8 if lod else 14,
                   rings=5 if lod else 7)
        drips = 1 if lod else 5
        for i in range(drips):
            a = -0.045 + i * 0.022
            top = (sx + side * (0.055 + i * 0.012),
                   -0.055 + a, 1.420 - i * 0.006)
            end = (top[0] + side * 0.010,
                   top[1] + 0.006, 1.300 - (i % 3) * 0.038)
            add_cone_between("drip", top, end,
                             0.024 - i * 0.002, 0.008,
                             "rd_wax_body", segments=7 if lod else 10)
            add_sphere("drip_end", end, (0.012, 0.012, 0.016),
                       "rd_wax_light", segments=7 if lod else 10, rings=5)
    # neck and blank wax face
    set_part("head")
    add_tube("neck", [(0.0, 0.004, 1.470), (0.0, 0.004, 1.575)],
             0.060, "rd_wax_body", sides=seg)
    add_sphere("head", (0.0, 0.002, 1.705), (0.112, 0.120, 0.152),
               "rd_wax_body", segments=10 if lod else 20,
               rings=6 if lod else 10, subsurf=0 if lod else 1)
    add_sphere("hair", (0.0, 0.036, 1.782), (0.108, 0.108, 0.098),
               "rd_wax_dark", segments=seg_j,
               rings=max(6, seg_j // 2))
    if not lod:
        add_sphere("quiff", (0.0, -0.056, 1.824), (0.084, 0.064, 0.040),
                   "rd_wax_dark", rot=(D(-12), 0, 0),
                   segments=14, rings=7)
        add_sphere("brow_wax", (0.0, -0.085, 1.760), (0.088, 0.030, 0.026),
                   "rd_wax_light", segments=14, rings=6)
    for side in (-1, 1):
        add_sphere("eye_socket", (side * 0.042, -0.108, 1.716),
                   (0.030, 0.012, 0.020), "rd_wax_dark",
                   segments=8 if lod else 12, rings=5 if lod else 6)
        add_sphere("eye", (side * 0.042, -0.119, 1.716),
                   (0.014, 0.008, 0.010), "rd_wax_eye",
                   segments=6 if lod else 10, rings=4 if lod else 6)
    if not lod:
        # seams and a chipped wax cheek
        add_tube("face_seam",
                 [(0.045, -0.116, 1.650), (0.078, -0.096, 1.690),
                  (0.090, -0.070, 1.740)],
                 0.0045, "rd_wax_dark", sides=5)
        add_box("cheek_chip", (0.068, -0.103, 1.662), (0.030, 0.014, 0.024),
                "rd_wax_dark", rot=(0, 0, D(-18)), bevel=0.003, split=None)

    # arms
    set_part("arm_l")
    l_sh = (-0.205, 0.000, 1.425)
    l_el = (-0.255, -0.035, 1.190)
    l_wr = (-0.245, -0.070, 0.960)
    add_sphere("l_shoulder", l_sh, (0.075, 0.075, 0.075),
               "rd_wax_suit", segments=seg_j, rings=max(6, seg_j // 2))
    add_cone_between("l_upper", l_sh, l_el, 0.078, 0.064,
                     "rd_wax_suit", segments=seg)
    add_sphere("l_elbow", l_el, (0.058, 0.058, 0.056),
               "rd_wax_suit", segments=seg_j, rings=max(6, seg_j // 2))
    add_cone_between("l_fore", l_el, l_wr, 0.062, 0.046,
                     "rd_wax_suit", segments=seg)
    add_torus("l_cuff", (l_el[0], l_el[1], l_el[2] - 0.005),
              0.062, 0.008, "rd_wax_light",
              rot=(D(6), 0, D(4)), major_segments=seg, minor_segments=5)
    add_sphere("l_hand", (-0.245, -0.080, 0.925),
               (0.050, 0.042, 0.062), "rd_wax_body",
               segments=seg_j, rings=max(6, seg_j // 2))
    if lod:
        add_box("l_fingers", (-0.245, -0.084, 0.875),
                (0.075, 0.050, 0.060), "rd_wax_body",
                bevel=0.010, split=None)
    else:
        for i in range(4):
            x = -0.245 + (i - 1.5) * 0.021
            add_finger("l_finger", (x, -0.086, 0.902),
                       (x, -0.090, 0.872), (x, -0.094, 0.850),
                       0.0095, 0.0065, "rd_wax_body", knuckle=False)
        add_finger("l_thumb", (-0.205, -0.072, 0.937),
                   (-0.198, -0.092, 0.914), (-0.202, -0.102, 0.896),
                   0.011, 0.0075, "rd_wax_body", knuckle=False)

    set_part("arm_r")
    r_sh = (0.205, 0.000, 1.425)
    r_el = (0.286, -0.100, 1.265)
    r_wr = (0.292, -0.285, 1.180)
    add_sphere("r_shoulder", r_sh, (0.075, 0.075, 0.075),
               "rd_wax_suit", segments=seg_j, rings=max(6, seg_j // 2))
    add_cone_between("r_upper", r_sh, r_el, 0.078, 0.064,
                     "rd_wax_suit", segments=seg)
    add_box("r_sleeve_tear", (0.256, -0.030, 1.340),
            (0.092, 0.110, 0.120), "rd_wax_body",
            rot=(D(-18), 0, D(6)), bevel=0.008, split=None)
    add_sphere("r_elbow", r_el, (0.058, 0.058, 0.056),
               "rd_wax_suit", segments=seg_j, rings=max(6, seg_j // 2))
    add_cone_between("r_fore", r_el, r_wr, 0.062, 0.044,
                     "rd_wax_suit", segments=seg)
    add_torus("r_cuff", (r_wr[0], r_wr[1] + 0.050, r_wr[2] + 0.035),
              0.052, 0.009, "rd_wax_light",
              rot=(D(72), 0, D(-4)), major_segments=seg, minor_segments=5)
    add_sphere("r_hand", (0.292, -0.320, 1.165),
               (0.050, 0.052, 0.048), "rd_wax_body",
               segments=seg_j, rings=max(6, seg_j // 2))
    if not lod:
        for i in range(4):
            add_finger("r_finger",
                       (0.292 + (i - 1.5) * 0.020, -0.348, 1.155),
                       (0.292 + (i - 1.5) * 0.019, -0.368, 1.135),
                       (0.292 + (i - 1.5) * 0.018, -0.370, 1.110),
                       0.0085, 0.0060, "rd_wax_body", knuckle=False)
        add_finger("r_thumb", (0.254, -0.315, 1.170),
                   (0.244, -0.338, 1.152), (0.246, -0.350, 1.132),
                   0.010, 0.0070, "rd_wax_body", knuckle=False)

    # blade and guard, held forward/up
    set_part("blade")
    add_cone_between("blade_grip", (0.292, -0.310, 1.140),
                     (0.292, -0.310, 1.060), 0.020, 0.018,
                     "rd_wax_dark", segments=10 if lod else 14)
    add_box("blade_guard", (0.292, -0.310, 1.178), (0.108, 0.032, 0.024),
            "rd_wax_blade", rot=(D(-8), 0, 0), bevel=0.006, split=None)
    add_blade("wax_blade", (0.292, -0.316, 1.185),
              (0.215, -0.615, 1.840), 0.042, 0.011,
              "rd_wax_blade", curve=0.050, segments=9 if lod else 13,
              lod=lod)
    if not lod:
        add_tube("blade_fullers",
                 [(0.300, -0.330, 1.235), (0.286, -0.390, 1.360),
                  (0.272, -0.455, 1.490)],
                 0.005, "rd_wax_light", sides=5)

    # a few melting drips from the coat hem and hands
    if not lod:
        set_part("coat")
        for side in (-1, 1):
            for i in range(3):
                x = side * (0.120 + i * 0.035)
                add_cone_between("hem_drip", (x, 0.060 + i * 0.012, 0.575),
                                 (x, 0.066 + i * 0.012, 0.505),
                                 0.014, 0.005, "rd_wax_body", segments=7)
        add_sphere("wax_tear", (0.102, -0.130, 1.058),
                   (0.016, 0.010, 0.026), "rd_wax_light",
                   segments=10, rings=6)


# ----------------------------------------------------------------------------
# INQUISITOR - towering robed judge
# ----------------------------------------------------------------------------

INQ_ROBE = [
    (0.0, 0.012, 0.030, 0.360, 0.290),
    (0.0, 0.010, 0.240, 0.344, 0.278),
    (0.0, 0.006, 0.520, 0.312, 0.250),
    (0.0, 0.004, 0.820, 0.276, 0.222),
    (0.0, 0.002, 1.120, 0.250, 0.204),
    (0.0, 0.000, 1.380, 0.248, 0.204),
    (0.0, 0.002, 1.600, 0.286, 0.226),
    (0.0, 0.004, 1.790, 0.344, 0.254),
    (0.0, 0.006, 1.900, 0.402, 0.272),
]


def build_inquisitor(lod=False):
    seg = 14 if lod else 32
    seg_s = 14 if lod else 24
    set_part("torso")
    add_loft("robe", INQ_ROBE, "rd_inquisitor_robe", segments=seg,
             subsurf=0 if lod else 1, close_bottom=True, close_top=False)
    add_torus("robe_hem", (0.0, 0.012, 0.058), 0.360, 0.025,
              "rd_inquisitor_armour", scale=(1.0, 0.81, 1.0),
              major_segments=seg, minor_segments=6)
    # heavy boots just visible below the robe; the robe itself stays with the
    # torso so the long skirt does not tear apart when the torso twists.
    for side in (-1, 1):
        set_part("leg_l" if side < 0 else "leg_r")
        add_box("boot", (side * 0.135, -0.070, 0.060),
                (0.190, 0.300, 0.120), "rd_inquisitor_armour",
                bevel=0.018, bevel_segments=2 if lod else 3, split=None)
        add_box("boot_toe", (side * 0.135, -0.195, 0.052),
                (0.170, 0.100, 0.090),
                "rd_inquisitor_armour_light", bevel=0.010, split=None)
    # Small rigid hip section for the rig root. It sits inside the closed robe
    # and is never visible; the robe itself stays with the torso.
    set_part("pelvis")
    add_box("pelvis_core", (0.0, 0.000, 1.300), (0.300, 0.180, 0.180),
            "rd_inquisitor_dark", bevel=0.0, smooth=False, split=None)
    set_part("torso")
    # front robe panel and vertical folds
    front = [-0.48 + 0.96 * i / 6.0 for i in range(7)]
    add_curved_panel("robe_panel", INQ_ROBE, [0.170, 0.420, 0.700, 0.990,
                                             1.260, 1.500],
                     front, "rd_inquisitor_robe", offset=0.010,
                     thickness=0.010 if lod else 0.014,
                     subsurf=0 if lod else 1)
    if not lod:
        for i in range(7):
            a = -1.35 + 2.70 * i / 6.0
            pts = []
            for z in (0.120, 0.420, 0.760, 1.080, 1.380):
                rx, ry, cy = ring_at(INQ_ROBE, z)
                pts.append(((rx + 0.014) * math.sin(a),
                            cy - (ry + 0.014) * math.cos(a), z))
            add_tube("robe_fold", pts, 0.010, "rd_inquisitor_dark",
                     sides=5)
    # armour chest over the robe
    set_part("torso")
    add_curved_panel("chest_armour", INQ_ROBE, [1.500, 1.620, 1.740, 1.850],
                     [-1.08 + 2.16 * i / 8.0 for i in range(9)],
                     "rd_inquisitor_armour", offset=0.026,
                     thickness=0.018, subsurf=0 if lod else 1)
    add_curved_panel("chest_trim", INQ_ROBE, [1.520, 1.600, 1.680],
                     [-0.70 + 1.40 * i / 6.0 for i in range(7)],
                     "rd_inquisitor_armour_light", offset=0.044,
                     thickness=0.007, subsurf=0)
    # judgement core
    add_box("core_frame", (0.0, -0.272, 1.690), (0.158, 0.040, 0.158),
            "rd_inquisitor_armour_light", rot=(0, 0, D(45)),
            bevel=0.010, split=None)
    add_box("core", (0.0, -0.296, 1.690), (0.096, 0.018, 0.096),
            "rd_inquisitor_glow", rot=(0, 0, D(45)),
            bevel=0.006, split=None)
    add_torus("core_ring", (0.0, -0.284, 1.690), 0.108, 0.012,
              "rd_inquisitor_staff", rot=(D(90), 0, D(45)),
              major_segments=24, minor_segments=5)
    # collar and hood base
    add_curved_panel("collar_armour", INQ_ROBE, [1.845, 1.900],
                     [-1.20 + 2.40 * i / 9.0 for i in range(10)],
                     "rd_inquisitor_armour", offset=0.045,
                     thickness=0.014, subsurf=0)
    add_torus("collar_ring", (0.0, 0.006, 1.885), 0.306, 0.026,
              "rd_inquisitor_staff", scale=(1.0, 0.82, 1.0),
              major_segments=seg, minor_segments=6)

    # broad shoulder armour (rigid with the torso)
    set_part("torso")
    for side in (-1, 1):
        sx = side * 0.455
        add_sphere("pauldron_core", (sx, 0.010, 1.885),
                   (0.230, 0.200, 0.145), "rd_inquisitor_armour",
                   segments=seg_s, rings=max(6, seg_s // 2))
        add_sphere("pauldron_plate", (sx + side * 0.020, -0.010, 1.915),
                   (0.205, 0.180, 0.085),
                   "rd_inquisitor_armour_light",
                   segments=seg_s, rings=max(6, seg_s // 2))
        add_box("pauldron_rim", (sx, 0.000, 1.822),
                (0.420, 0.320, 0.038), "rd_inquisitor_dark",
                rot=(0, side * D(-9), 0), bevel=0.010, split=None)
        add_spike("pauldron_spike", (sx + side * 0.090, 0.020, 1.985),
                  (sx + side * 0.200, 0.030, 2.190), 0.038,
                  "rd_inquisitor_staff", segments=12)
        if not lod:
            for k in (-1, 0, 1):
                add_sphere("pauldron_rivet",
                           (sx + side * 0.16, -0.13 + k * 0.11, 1.945),
                           (0.017, 0.017, 0.012),
                           "rd_inquisitor_armour_light",
                           segments=8, rings=5)

    # arms
    set_part("arm_l")
    l_sh = (-0.470, 0.000, 1.855)
    l_el = (-0.545, -0.050, 1.590)
    l_wr = (-0.590, -0.160, 1.315)
    add_cone_between("l_upper", l_sh, l_el, 0.118, 0.092,
                     "rd_inquisitor_robe", segments=seg)
    add_sphere("l_elbow", l_el, (0.095, 0.095, 0.090),
               "rd_inquisitor_armour", segments=seg,
               rings=max(6, seg // 2))
    add_cone_between("l_fore", l_el, l_wr, 0.100, 0.078,
                     "rd_inquisitor_armour", segments=seg)
    add_box("l_gauntlet", (-0.585, -0.175, 1.300),
            (0.180, 0.170, 0.190),
            "rd_inquisitor_armour_light",
            rot=(D(-25), 0, D(-6)), bevel=0.014, split=None)
    add_sphere("l_hand", (-0.598, -0.240, 1.225),
               (0.070, 0.070, 0.060),
               "rd_inquisitor_armour", segments=seg,
               rings=max(6, seg // 2))
    if lod:
        add_box("l_fingers", (-0.598, -0.270, 1.180),
                (0.090, 0.080, 0.075),
                "rd_inquisitor_dark", bevel=0.012, split=None)
    else:
        for i in range(4):
            x = -0.598 + (i - 1.5) * 0.023
            add_finger("l_finger", (x, -0.265, 1.210),
                       (x - 0.002, -0.292, 1.178),
                       (x - 0.004, -0.304, 1.152),
                       0.012, 0.008,
                       "rd_inquisitor_dark")

    set_part("arm_r")
    r_sh = (0.470, 0.000, 1.855)
    r_el = (0.545, -0.020, 1.600)
    r_wr = (0.522, -0.095, 1.365)
    add_cone_between("r_upper", r_sh, r_el, 0.118, 0.092,
                     "rd_inquisitor_robe", segments=seg)
    add_sphere("r_elbow", r_el, (0.095, 0.095, 0.090),
               "rd_inquisitor_armour", segments=seg,
               rings=max(6, seg // 2))
    add_cone_between("r_fore", r_el, r_wr, 0.100, 0.078,
                     "rd_inquisitor_armour", segments=seg)
    add_box("r_gauntlet", (0.525, -0.100, 1.355),
            (0.180, 0.175, 0.185),
            "rd_inquisitor_armour_light",
            rot=(D(-8), 0, D(4)), bevel=0.014, split=None)
    add_sphere("r_hand", (0.522, -0.125, 1.300),
               (0.072, 0.080, 0.062),
               "rd_inquisitor_armour", segments=seg,
               rings=max(6, seg // 2))
    if lod:
        add_box("r_fingers", (0.522, -0.160, 1.272),
                (0.090, 0.085, 0.075),
                "rd_inquisitor_dark", bevel=0.012, split=None)
    else:
        for i in range(4):
            x = 0.522 + (i - 1.5) * 0.023
            add_finger("r_finger", (x, -0.160, 1.290),
                       (x + 0.002, -0.178, 1.258),
                       (x + 0.004, -0.168, 1.230),
                       0.012, 0.008,
                       "rd_inquisitor_dark")

    # staff / gavel of judgement (the gun hand weapon)
    set_part("gun")
    sx, sy = 0.535, -0.145
    add_cone_between("staff_shaft", (sx, sy, 0.060), (sx, sy, 2.430),
                     0.028, 0.026, "rd_inquisitor_staff",
                     segments=16 if lod else 24)
    for z in (0.300, 1.050, 1.800):
        add_torus("staff_band", (sx, sy, z), 0.033, 0.008,
                  "rd_inquisitor_armour_light",
                  major_segments=14 if lod else 20, minor_segments=5)
    add_box("staff_glow", (sx, sy - 0.030, 1.600),
            (0.020, 0.024, 0.180), "rd_inquisitor_glow",
            bevel=0.005, split=None)
    add_cone_between("staff_cap", (sx, sy, 0.060), (sx, sy, 0.005),
                     0.040, 0.020, "rd_inquisitor_dark",
                     segments=12)
    # gavel head
    add_box("gavel_hub", (sx, sy, 2.430), (0.120, 0.130, 0.120),
            "rd_inquisitor_armour", bevel=0.012, split=None)
    add_box("gavel_bar", (sx, sy, 2.430), (0.460, 0.090, 0.090),
            "rd_inquisitor_staff", bevel=0.010, split=None)
    for side in (-1, 1):
        add_box("gavel_head", (sx + side * 0.245, sy, 2.430),
                (0.130, 0.180, 0.180),
                "rd_inquisitor_armour", bevel=0.014, split=None)
        add_box("gavel_face", (sx + side * 0.245, sy, 2.430),
                (0.140, 0.150, 0.150),
                "rd_inquisitor_armour_light", bevel=0.010, split=None)
    add_sphere("gavel_core", (sx, sy - 0.090, 2.430),
               (0.060, 0.040, 0.060), "rd_inquisitor_glow",
               segments=12 if lod else 18, rings=6 if lod else 9)
    add_cone_between("gavel_spike", (sx, sy, 2.490), (sx, sy, 2.620),
                     0.040, 0.005, "rd_inquisitor_staff",
                     segments=10)

    # hood and head
    set_part("head")
    hood_rings = [
        (0.0, 0.020, 1.760, 0.330, 0.255),
        (0.0, 0.025, 1.920, 0.315, 0.245),
        (0.0, 0.030, 2.100, 0.280, 0.225),
        (0.0, 0.035, 2.280, 0.230, 0.192),
        (0.0, 0.040, 2.400, 0.160, 0.150),
    ]
    add_loft("hood", hood_rings, "rd_inquisitor_robe", segments=seg,
             subsurf=0 if lod else 1, close_bottom=False, close_top=False,
             solidify=0.016 if lod else 0.026,
             a0=D(52), a1=TAU - D(52), closed=False)
    add_loft("hood_crown",
             [(0.0, 0.040, 2.380, 0.165, 0.150),
              (0.0, 0.050, 2.500, 0.110, 0.105),
              (0.0, 0.060, 2.580, 0.050, 0.052)],
             "rd_inquisitor_dark", segments=seg,
             subsurf=0 if lod else 1, close_bottom=False, close_top=True)
    add_cone_between("hood_crest", (0.0, 0.070, 2.560),
                     (0.0, 0.095, 2.700), 0.030, 0.004,
                     "rd_inquisitor_staff", segments=10)
    # rim along the open front
    for side in (-1, 1):
        rim = []
        for (cx, cy, cz, rx, ry) in hood_rings:
            a = D(52) if side > 0 else TAU - D(52)
            rim.append((cx + (rx + 0.010) * math.sin(a),
                        cy - (ry + 0.010) * math.cos(a), cz))
        add_tube("hood_rim", rim, 0.014, "rd_inquisitor_armour_light",
                 sides=7)
    # dark head and glowing eyes inside the hood
    add_sphere("head_void", (0.0, -0.010, 2.105), (0.145, 0.135, 0.170),
               "rd_inquisitor_dark", segments=seg,
               rings=max(6, seg // 2))
    add_box("face_mask", (0.0, -0.128, 2.100), (0.210, 0.052, 0.180),
            "rd_inquisitor_armour", bevel=0.014, split=None)
    add_box("face_slit", (0.0, -0.158, 2.112), (0.160, 0.014, 0.030),
            "rd_inquisitor_dark", bevel=0.004, split=None)
    for side in (-1, 1):
        add_sphere("eye", (side * 0.058, -0.170, 2.118),
                   (0.024, 0.012, 0.018), "rd_inquisitor_glow",
                   segments=10 if lod else 16, rings=6 if lod else 8)
        if not lod:
            add_sphere("eye_socket", (side * 0.058, -0.165, 2.118),
                       (0.038, 0.010, 0.028),
                       "rd_inquisitor_dark", segments=12, rings=7)
    add_box("mouth_grille", (0.0, -0.150, 2.020), (0.120, 0.024, 0.050),
            "rd_inquisitor_armour_light", bevel=0.005, split=None)

    # time-loop halo behind the shoulders (rigid with the torso)
    set_part("torso")
    hz = 2.080
    hy = 0.315
    add_torus("halo_ring", (0.0, hy, hz), 0.585, 0.030,
              "rd_inquisitor_staff", rot=(D(90), 0, D(-7)),
              major_segments=16 if lod else 40,
              minor_segments=6 if lod else 10)
    add_torus("halo_glow", (0.0, hy + 0.024, hz), 0.585, 0.011,
              "rd_inquisitor_glow", rot=(D(90), 0, D(-7)),
              major_segments=12 if lod else 32,
              minor_segments=4 if lod else 6)
    runes = 4 if lod else 12
    for i in range(runes):
        a = TAU * (i + 0.5) / runes
        x = 0.585 * math.cos(a)
        z = hz + 0.585 * math.sin(a)
        add_box("halo_rune", (x, hy + 0.045, z),
                (0.050, 0.026, 0.085), "rd_inquisitor_armour_light",
                rot=(0, -a, 0), bevel=0.004, split=None)
    if not lod:
        add_torus("halo_inner", (0.0, hy + 0.060, hz), 0.430, 0.012,
                  "rd_inquisitor_armour", rot=(D(90), 0, D(11)),
                  major_segments=32, minor_segments=5)

    # chains: one across the chest, one hanging from the belt (torso)
    set_part("torso")
    add_chain("chest_chain",
              [(-0.455, -0.175, 1.865), (-0.250, -0.270, 1.660),
               (0.000, -0.300, 1.520), (0.260, -0.265, 1.570),
               (0.455, -0.150, 1.760)],
              4 if lod else 13, "rd_inquisitor_staff",
              major=0.050, minor=0.011,
              major_segments=10 if lod else 16,
              minor_segments=4 if lod else 5)
    add_chain("hip_chain",
              [(0.290, -0.235, 1.390), (0.315, -0.245, 1.160),
               (0.280, -0.260, 0.920), (0.190, -0.275, 0.760)],
              3 if lod else 8, "rd_inquisitor_staff",
              major=0.044, minor=0.010,
              major_segments=10 if lod else 16,
              minor_segments=4 if lod else 5)
    # chain anchor rings
    for side in (-1, 1):
        add_torus("chain_anchor", (side * 0.455, -0.155, 1.860),
                  0.055, 0.012, "rd_inquisitor_armour_light",
                  rot=(D(90), 0, D(90)),
                  major_segments=12 if lod else 16, minor_segments=5)
    # glowing rune strip down the robe
    for i in range(3 if lod else 7):
        z = 0.360 + i * 0.140
        rx, ry, cy = ring_at(INQ_ROBE, z)
        add_box("robe_rune", (0.0, cy - ry - 0.022, z),
                (0.042, 0.016, 0.048), "rd_inquisitor_glow",
                rot=(0, 0, D(45)), bevel=0.003, split=None)


# ----------------------------------------------------------------------------
# assembly / validation / export
# ----------------------------------------------------------------------------

PART_REPORT_LINES = []


def write_parts_report():
    path = os.path.join(PREVIEW_DIR, "parts_report.txt")
    with open(path, "w") as f:
        f.write("\n".join(PART_REPORT_LINES) + "\n")


def game_bbox(obj):
    """Return (x0,x1, y0,y1, z0,z1) in game axes from Blender model space."""
    xs = [v.co.x for v in obj.data.vertices]
    ys = [v.co.z for v in obj.data.vertices]
    zs = [-v.co.y for v in obj.data.vertices]
    return (min(xs), max(xs), min(ys), max(ys), min(zs), max(zs))


def mesh_tris(obj):
    return sum(max(0, len(p.vertices) - 2) for p in obj.data.polygons)


def build_model(stem, lod):
    global LOW_POLY
    LOW_POLY = lod
    bpy.ops.wm.read_factory_settings(use_empty=True)
    make_materials(MODEL_DEFS[stem]["mats"])
    ALL_PARTS.clear()
    if stem == "rd_simulant":
        build_simulant(lod=lod)
    elif stem == "rd_wax_droid":
        build_wax_droid(lod=lod)
    else:
        build_inquisitor(lod=lod)
    name = stem + ("_lod" if lod else "_hd")
    if stem in MULTIPART_PARTS:
        return finalize_multipart_model(name, stem)
    return finalize_model(name)


def collect_component_stats(z_offset=0.0):
    groups = {}
    for obj in ALL_PARTS:
        tag = obj.get("rd_guard_part", "body")
        tris = mesh_tris(obj)
        verts = len(obj.data.vertices)
        bb = list(game_bbox(obj))
        bb[2] += z_offset
        bb[3] += z_offset
        row = groups.setdefault(tag, [0, 0, bb])
        row[0] += tris
        row[1] += verts
        for i in range(0, 6, 2):
            row[2][i] = min(row[2][i], bb[i])
            row[2][i + 1] = max(row[2][i + 1], bb[i + 1])
    lines = []
    for tag in sorted(groups):
        tris, verts, bb = groups[tag]
        lines.append(
            f"  {tag:<12} tris {tris:>6}  verts {verts:>6}  "
            f"x {bb[0]:+.3f}..{bb[1]:+.3f}  "
            f"y {bb[2]:+.3f}..{bb[3]:+.3f}  "
            f"z {bb[4]:+.3f}..{bb[5]:+.3f}")
    return lines


def finalize_model(name):
    """Join every authored primitive into a single mesh and snap to the floor."""
    if not ALL_PARTS:
        raise RuntimeError(f"{name}: no geometry")
    min_z = min(v.co.z for obj in ALL_PARTS for v in obj.data.vertices)
    COMPONENT_STATS.clear()
    COMPONENT_STATS.extend(collect_component_stats(-min_z))
    bpy.ops.object.select_all(action="DESELECT")
    for obj in ALL_PARTS:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = ALL_PARTS[0]
    if len(ALL_PARTS) > 1:
        bpy.ops.object.join()
    obj = bpy.context.object
    obj.name = name
    obj.data.name = name
    obj["rd_guard_part"] = "body"
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

    for v in obj.data.vertices:
        v.co.z -= min_z
    obj.location = (0.0, 0.0, 0.0)
    obj.rotation_euler = (0.0, 0.0, 0.0)
    obj.scale = (1.0, 1.0, 1.0)
    for p in obj.data.polygons:
        p.use_smooth = True
    return obj


def finalize_multipart_model(name, stem):
    """Join primitives by rd_guard_part and snap every part to the floor."""
    global LAST_SNAP_Z
    if not ALL_PARTS:
        raise RuntimeError(f"{name}: no geometry")
    expected = MULTIPART_PARTS[stem]
    min_z = min(v.co.z for obj in ALL_PARTS for v in obj.data.vertices)
    LAST_SNAP_Z = min_z
    COMPONENT_STATS.clear()
    COMPONENT_STATS.extend(collect_component_stats(-min_z))

    groups = {}
    for obj in ALL_PARTS:
        tag = obj.get("rd_guard_part")
        if tag not in expected:
            raise RuntimeError(f"{name}: {obj.name} has invalid part tag "
                               f"{tag!r}")
        groups.setdefault(tag, []).append(obj)
    missing = [tag for tag in expected if not groups.get(tag)]
    if missing:
        raise RuntimeError(f"{name}: missing part(s) {missing}")

    parts = []
    for tag in expected:
        objs = groups[tag]
        bpy.ops.object.select_all(action="DESELECT")
        for o in objs:
            o.select_set(True)
        active = objs[0]
        bpy.context.view_layer.objects.active = active
        if len(objs) > 1:
            bpy.ops.object.join()
            obj = bpy.context.object
        else:
            obj = active
        obj.name = tag
        obj.data.name = tag
        bpy.ops.object.transform_apply(location=True, rotation=True,
                                       scale=True)
        obj.select_set(False)
        parts.append(obj)

    # Shift every part by the same feet offset. Parts keep their authored
    # world-space positions relative to one another; none is re-centred.
    for obj in parts:
        if not obj.data.polygons:
            raise RuntimeError(f"{name}: part {obj.name} has no faces")
        for v in obj.data.vertices:
            v.co.z -= min_z
        obj.location = (0.0, 0.0, 0.0)
        obj.rotation_euler = (0.0, 0.0, 0.0)
        obj.scale = (1.0, 1.0, 1.0)
        for p in obj.data.polygons:
            p.use_smooth = True
    return parts


def game_pivot(blender_point, snap_z):
    """Blender (x right, y back, z up) -> game (x right, y up, z forward)."""
    x, y, z = blender_point
    return (x + 0.0, (z - snap_z) + 0.0, (-y) + 0.0)


def part_game_pivots(stem):
    return {name: game_pivot(p, LAST_SNAP_Z)
            for name, p in MULTIPART_PIVOTS[stem].items()}


def component_stats():
    return list(COMPONENT_STATS)


def verify_model(stem, obj, lod):
    key = "lod" if lod else "hd"
    spec = MODEL_DEFS[stem]
    tri_lo, tri_hi = spec["tris"][key]
    bb = game_bbox(obj)
    tris = mesh_tris(obj)
    verts = len(obj.data.vertices)
    height = bb[3] - bb[2]

    names = [o.name for o in bpy.data.objects if o.type == "MESH"]
    if names != [stem + ("_lod" if lod else "_hd")]:
        raise RuntimeError(f"{stem} {key}: unexpected mesh objects {names}")
    used = {obj.data.materials[p.material_index].name
            for p in obj.data.polygons}
    expected = set(spec["mats"])
    if used != expected:
        raise RuntimeError(f"{stem} {key}: used materials {sorted(used)} "
                           f"!= {sorted(expected)}")

    lines = [f"=== {stem + '_' + key} ===",
             f"  object: 1  name: {obj.name}",
             f"  mesh tris: {tris}  mesh verts: {verts}  "
             f"height: {height:.4f} m",
             f"  bbox game x {bb[0]:+.4f}..{bb[1]:+.4f}  "
             f"y {bb[2]:+.4f}..{bb[3]:+.4f}  "
             f"z {bb[4]:+.4f}..{bb[5]:+.4f}",
             f"  materials: {', '.join(sorted(used))}"]
    lines.extend(component_stats())
    lines.append("")
    for line in lines:
        print(line)
    PART_REPORT_LINES.extend(lines)
    write_parts_report()

    if tris < tri_lo or tris > tri_hi:
        raise RuntimeError(f"{stem} {key}: {tris} tris outside "
                           f"{tri_lo}..{tri_hi}")
    if verts >= 65535:
        raise RuntimeError(f"{stem} {key}: {verts} mesh verts exceed u16")
    if abs(bb[2]) > 1e-4:
        raise RuntimeError(f"{stem} {key}: min y {bb[2]:.6f}, expected 0")
    if not (spec["height"][0] <= height <= spec["height"][1]):
        raise RuntimeError(f"{stem} {key}: height {height:.3f} outside "
                           f"{spec['height']}")
    if not (spec["x"][0] <= bb[0] and bb[1] <= spec["x"][1]):
        raise RuntimeError(f"{stem} {key}: x bbox "
                           f"{bb[0]:.3f}..{bb[1]:.3f}")
    if not (spec["z"][0] <= bb[4] and bb[5] <= spec["z"][1]):
        raise RuntimeError(f"{stem} {key}: z bbox "
                           f"{bb[4]:.3f}..{bb[5]:.3f}")
    if abs((bb[0] + bb[1]) * 0.5) > 0.12:
        raise RuntimeError(f"{stem} {key}: x bbox not centred "
                           f"({(bb[0] + bb[1]) * 0.5:+.3f})")
    return {
        "stem": stem + ("_lod" if lod else "_hd"),
        "mesh_tris": tris,
        "mesh_verts": verts,
        "bbox": bb,
        "height": height,
    }


def verify_multipart_model(stem, parts, lod):
    key = "lod" if lod else "hd"
    full = stem + "_" + key
    spec = MODEL_DEFS[stem]
    tri_lo, tri_hi = spec["tris"][key]
    expected = MULTIPART_PARTS[stem]
    names = [p.name for p in parts]
    if names != list(expected):
        raise RuntimeError(f"{full}: part order/name mismatch {names} != "
                           f"{list(expected)}")
    if len(set(names)) != len(names):
        raise RuntimeError(f"{full}: duplicate part names {names}")

    lines = [f"=== {full} ===",
             f"  parts: {len(parts)}  names: {', '.join(names)}",
             f"  {'part':<10} {'tris':>6} {'verts':>6}  "
             f"bbox game x / y / z (min..max)"]
    total_tris = 0
    total_verts = 0
    whole = [float("inf"), float("-inf"), float("inf"), float("-inf"),
             float("inf"), float("-inf")]
    used_mats = set()
    for part in parts:
        bb = game_bbox(part)
        tris = mesh_tris(part)
        verts = len(part.data.vertices)
        total_tris += tris
        total_verts += verts
        for i in range(0, 6, 2):
            whole[i] = min(whole[i], bb[i])
            whole[i + 1] = max(whole[i + 1], bb[i + 1])
        used_mats.update(part.data.materials[p.material_index].name
                         for p in part.data.polygons)
        lines.append(
            f"  {part.name:<10} {tris:>6} {verts:>6}  "
            f"x {bb[0]:+.4f}..{bb[1]:+.4f}  "
            f"y {bb[2]:+.4f}..{bb[3]:+.4f}  "
            f"z {bb[4]:+.4f}..{bb[5]:+.4f}")
        if tris <= 0:
            raise RuntimeError(f"{full}/{part.name}: no triangles")
        if verts >= 65535:
            raise RuntimeError(f"{full}/{part.name}: {verts} verts exceed u16")

    height = whole[3] - whole[2]
    lines.append(f"  combined: {total_tris} tris, {total_verts} verts, "
                 f"height {height:.4f} m")
    lines.append(f"  bbox game x {whole[0]:+.4f}..{whole[1]:+.4f}  "
                 f"y {whole[2]:+.4f}..{whole[3]:+.4f}  "
                 f"z {whole[4]:+.4f}..{whole[5]:+.4f}")
    lines.append(f"  materials: {', '.join(sorted(used_mats))}")

    expected_mats = set(spec["mats"])
    if used_mats != expected_mats:
        raise RuntimeError(f"{full}: used materials {sorted(used_mats)} != "
                           f"{sorted(expected_mats)}")
    if total_tris < tri_lo or total_tris > tri_hi:
        raise RuntimeError(f"{full}: {total_tris} tris outside "
                           f"{tri_lo}..{tri_hi}")
    if total_verts >= 65535:
        raise RuntimeError(f"{full}: {total_verts} verts exceed u16")
    if abs(whole[2]) > 1e-4:
        raise RuntimeError(f"{full}: min y {whole[2]:.6f}, expected 0")
    if not (spec["height"][0] <= height <= spec["height"][1]):
        raise RuntimeError(f"{full}: height {height:.3f} outside "
                           f"{spec['height']}")
    if not (spec["x"][0] <= whole[0] and whole[1] <= spec["x"][1]):
        raise RuntimeError(f"{full}: x bbox "
                           f"{whole[0]:.3f}..{whole[1]:.3f}")
    if not (spec["z"][0] <= whole[4] and whole[5] <= spec["z"][1]):
        raise RuntimeError(f"{full}: z bbox "
                           f"{whole[4]:.3f}..{whole[5]:.3f}")

    expected_bb = EXPECTED_OBJ_BBOX[full]
    if any(abs(whole[i] - expected_bb[i]) > BBOX_TOL for i in range(6)):
        raise RuntimeError(f"{full}: combined bbox moved: "
                           f"{tuple(round(v, 6) for v in whole)} != "
                           f"{expected_bb}")

    pivots = part_game_pivots(stem)
    lines.append("  joint pivots (game x right / y up / z forward):")
    for name in ("hip_l", "hip_r", "shoulder_l", "shoulder_r",
                 "neck", "gun_grip"):
        p = pivots[name]
        lines.append(f"    {name:<10} ({p[0]:+.4f}, {p[1]:+.4f}, "
                     f"{p[2]:+.4f})")
    if stem == "rd_inquisitor":
        lines.append("  note: robe, shoulder pads, halo and chains are in "
                     "torso; leg_l/leg_r are the boots below the robe; "
                     "pelvis is a hidden hip block.")
    elif stem == "rd_simulant":
        lines.append("  note: shoulder pads are in torso; the left hand is "
                     "in arm_l and the right hand is in arm_r.")
    lines.append("")
    for line in lines:
        print(line)
    PART_REPORT_LINES.extend(lines)
    write_parts_report()
    return {
        "stem": full,
        "mesh_tris": total_tris,
        "mesh_verts": total_verts,
        "bbox": tuple(whole),
        "height": height,
        "parts": names,
        "pivots": pivots,
    }



def write_canonical_mtl(path, title, defs):
    lines = [f"# {title} - canonical Red Dwarf guard palette",
             "# Kd values are the sRGB palette bytes / 255.",
             ""]
    for name, (rgb, metal, rough, emit) in defs.items():
        r, g, b = [c / 255.0 for c in rgb]
        lines.append(f"newmtl {name}")
        lines.append("Ka 0.000 0.000 0.000")
        lines.append(f"Kd {r:.6f} {g:.6f} {b:.6f}")
        ks = 0.55 if metal > 0.7 else (0.28 if metal > 0.4 else 0.10)
        lines.append(f"Ks {ks:.3f} {ks:.3f} {ks:.3f}")
        lines.append(f"Ns {max(8.0, (1.0 - rough) * 240.0):.1f}")
        lines.append("d 1.000000")
        lines.append("illum 2" if metal > 0.7 else "illum 1")
        if emit > 0:
            lum = min(1.0, 0.35 + emit * 0.10)
            lines.append(f"Ke {r * lum:.6f} {g * lum:.6f} {b * lum:.6f}")
        lines.append("")
    with open(path, "w") as f:
        f.write("\n".join(lines))


def obj_stats(path):
    verts = []
    tris = 0
    ngons = 0
    mtls = []
    objects = []
    with open(path) as f:
        for line in f:
            if line.startswith("v "):
                verts.append(tuple(float(x) for x in line.split()[1:4]))
            elif line.startswith("o "):
                objects.append(line.split(maxsplit=1)[1].strip())
            elif line.startswith("f "):
                n = len(line.split()) - 1
                if n != 3:
                    ngons += 1
                tris += max(0, n - 2)
            elif line.startswith("usemtl "):
                m = line.split(maxsplit=1)[1].strip()
                if m not in mtls:
                    mtls.append(m)
    mn = [min(v[i] for v in verts) for i in range(3)]
    mx = [max(v[i] for v in verts) for i in range(3)]
    return len(verts), tris, ngons, mn, mx, mtls, objects


def parse_obj_parts(path):
    """Parse an exported OBJ into per-`o` part geometry in game axes."""
    positions = []
    parts = []
    materials = []
    ngons = 0
    current = None
    with open(path) as f:
        for raw in f:
            line = raw.strip()
            if not line or line.startswith("#"):
                continue
            fields = line.split()
            tag = fields[0]
            if tag == "v":
                positions.append(tuple(float(x) for x in fields[1:4]))
            elif tag == "o":
                name = line.split(maxsplit=1)[1].strip()
                current = {"name": name, "faces": [], "materials": []}
                parts.append(current)
            elif tag == "usemtl":
                name = line.split(maxsplit=1)[1].strip()
                if name not in materials:
                    materials.append(name)
                if current is not None and name not in current["materials"]:
                    current["materials"].append(name)
            elif tag == "f":
                if current is None:
                    current = {"name": "", "faces": [], "materials": []}
                    parts.append(current)
                face = []
                for token in fields[1:]:
                    vi = int(token.split("/")[0])
                    if vi < 0:
                        vi = len(positions) + vi
                    else:
                        vi -= 1
                    if vi < 0 or vi >= len(positions):
                        raise RuntimeError(f"{path}: bad face index {vi}")
                    face.append(vi)
                if len(face) < 3:
                    continue
                if len(face) != 3:
                    ngons += 1
                current["faces"].append(face)

    stats = []
    for part in parts:
        used = sorted({i for face in part["faces"] for i in face})
        if not used:
            stats.append({"name": part["name"], "tris": 0, "verts": 0,
                          "bbox": None, "materials": part["materials"]})
            continue
        xs = [positions[i][0] for i in used]
        ys = [positions[i][1] for i in used]
        zs = [positions[i][2] for i in used]
        tris = sum(len(face) - 2 for face in part["faces"])
        stats.append({
            "name": part["name"],
            "tris": tris,
            "verts": len(used),
            "bbox": (min(xs), max(xs), min(ys), max(ys),
                     min(zs), max(zs)),
            "materials": part["materials"],
        })
    return positions, stats, materials, ngons



def export_model(obj, stem, title):
    out_obj = os.path.join(ASSET_DIR, stem + ".obj")
    out_mtl = os.path.join(ASSET_DIR, stem + ".mtl")
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.wm.obj_export(
        filepath=out_obj,
        export_selected_objects=True,
        forward_axis="NEGATIVE_Z",
        up_axis="Y",
        apply_modifiers=True,
        apply_transform=True,
        export_triangulated_mesh=True,
        export_normals=True,
        export_uv=False,
        export_colors=False,
        export_materials=True,
        # False writes one `o <object>` block; True would collapse the object
        # separation into `g` lines, which the game cannot use.
        export_object_groups=False,
        export_material_groups=True,
        path_mode="AUTO",
    )
    write_canonical_mtl(out_mtl, title, MODEL_DEFS[stem.rsplit("_", 1)[0]]["mats"])

    nv, nt, ngons, mn, mx, mtls, objects = obj_stats(out_obj)
    if objects != [stem]:
        raise RuntimeError(f"{stem}: OBJ objects {objects} != [{stem}]")
    if ngons:
        raise RuntimeError(f"{stem}: {ngons} non-triangle faces")
    if nv >= 65535:
        raise RuntimeError(f"{stem}: exported {nv} verts exceeds u16")
    if abs(mn[1]) > 1e-4:
        raise RuntimeError(f"{stem}: exported min Y {mn[1]:.6f}")
    expected_mtls = list(MODEL_DEFS[stem.rsplit("_", 1)[0]]["mats"])
    if sorted(mtls) != sorted(expected_mtls):
        raise RuntimeError(f"{stem}: OBJ materials {mtls} != {expected_mtls}")

    print(f"\n=== {title} OBJ REPORT ===")
    print(f"OBJ: {out_obj}")
    print(f"MTL: {out_mtl}")
    print(f"objects ({len(objects)}): {', '.join(objects)}")
    print(f"exported vertices: {nv}")
    print(f"exported triangles: {nt}  non-triangles: {ngons}")
    print("bbox (game axes, x right / y up / z forward):")
    print(f"  x [{mn[0]:.5f}, {mx[0]:.5f}]  size {mx[0]-mn[0]:.5f}")
    print(f"  y [{mn[1]:.5f}, {mx[1]:.5f}]  size {mx[1]-mn[1]:.5f}")
    print(f"  z [{mn[2]:.5f}, {mx[2]:.5f}]  size {mx[2]-mn[2]:.5f}")
    print(f"materials: {', '.join(mtls)}")
    print("=== END REPORT ===\n")
    PART_REPORT_LINES.append(
        f"  files: {os.path.basename(out_obj)} + {os.path.basename(out_mtl)}")
    line = (f"  OBJ metrics: {nt} tris, {nv} verts, "
            f"bbox x {mn[0]:+.4f}..{mx[0]:+.4f}  "
            f"y {mn[1]:+.4f}..{mx[1]:+.4f}  "
            f"z {mn[2]:+.4f}..{mx[2]:+.4f}")
    PART_REPORT_LINES.append(line)
    write_parts_report()
    return {
        "obj_tris": nt,
        "obj_verts": nv,
        "bbox": (mn[0], mx[0], mn[1], mx[1], mn[2], mx[2]),
        "mtls": mtls,
        "objects": objects,
    }


def mtl_material_names(path):
    names = []
    with open(path) as f:
        for line in f:
            if line.startswith("newmtl "):
                names.append(line.split(maxsplit=1)[1].strip())
    return names


def export_multipart_model(parts, stem, title):
    out_obj = os.path.join(ASSET_DIR, stem + ".obj")
    out_mtl = os.path.join(ASSET_DIR, stem + ".mtl")
    model_stem = stem.rsplit("_", 1)[0]
    expected_names = list(MULTIPART_PARTS[model_stem])
    expected_mats = list(MODEL_DEFS[model_stem]["mats"])
    tri_lo, tri_hi = MODEL_DEFS[model_stem]["tris"][
        "lod" if stem.endswith("_lod") else "hd"]

    bpy.ops.object.select_all(action="DESELECT")
    for obj in parts:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.wm.obj_export(
        filepath=out_obj,
        export_selected_objects=True,
        forward_axis="NEGATIVE_Z",
        up_axis="Y",
        apply_modifiers=True,
        apply_transform=True,
        export_triangulated_mesh=True,
        export_normals=True,
        export_uv=False,
        export_colors=False,
        export_materials=True,
        # False writes one `o <object>` block; True would collapse the object
        # separation into `g` lines, which the game cannot use.
        export_object_groups=False,
        export_material_groups=True,
        path_mode="AUTO",
    )
    write_canonical_mtl(out_mtl, title, MODEL_DEFS[model_stem]["mats"])

    positions, part_stats, mtls, ngons = parse_obj_parts(out_obj)
    names = [p["name"] for p in part_stats]
    if len(names) != len(expected_names):
        raise RuntimeError(f"{stem}: exported {len(names)} objects, expected "
                           f"{len(expected_names)}: {names}")
    if sorted(names) != sorted(expected_names):
        raise RuntimeError(f"{stem}: OBJ objects {names} != {expected_names}")
    if len(set(names)) != len(names):
        raise RuntimeError(f"{stem}: duplicate exported objects {names}")
    if any(n.endswith(tuple(f".{i:03d}" for i in range(1, 10)))
           for n in names):
        raise RuntimeError(f"{stem}: exported object name has a suffix: "
                           f"{names}")
    if ngons:
        raise RuntimeError(f"{stem}: {ngons} non-triangle faces")
    nv = len(positions)
    nt = sum(p["tris"] for p in part_stats)
    if nv >= 65535:
        raise RuntimeError(f"{stem}: exported {nv} verts exceeds u16")
    for p in part_stats:
        if p["verts"] <= 0 or p["tris"] <= 0:
            raise RuntimeError(f"{stem}/{p['name']}: empty part")
        if p["verts"] >= 65535:
            raise RuntimeError(f"{stem}/{p['name']}: {p['verts']} verts "
                               f"exceeds u16")
    if nt < tri_lo or nt > tri_hi:
        raise RuntimeError(f"{stem}: {nt} tris outside {tri_lo}..{tri_hi}")

    mn = [min(pos[i] for pos in positions) for i in range(3)]
    mx = [max(pos[i] for pos in positions) for i in range(3)]
    if abs(mn[1]) > 1e-4:
        raise RuntimeError(f"{stem}: exported min Y {mn[1]:.6f}")
    expected_bb = EXPECTED_OBJ_BBOX[stem]
    actual_bb = (mn[0], mx[0], mn[1], mx[1], mn[2], mx[2])
    if any(abs(actual_bb[i] - expected_bb[i]) > BBOX_TOL
           for i in range(6)):
        raise RuntimeError(f"{stem}: exported bbox moved: "
                           f"{tuple(round(v, 6) for v in actual_bb)} != "
                           f"{expected_bb}")

    if sorted(mtls) != sorted(expected_mats):
        raise RuntimeError(f"{stem}: OBJ materials {mtls} != {expected_mats}")
    mtl_names = mtl_material_names(out_mtl)
    if sorted(mtl_names) != sorted(expected_mats):
        raise RuntimeError(f"{stem}: MTL materials {mtl_names} != "
                           f"{expected_mats}")
    with open(out_obj) as f:
        mtllibs = [line.split(maxsplit=1)[1].strip()
                   for line in f if line.startswith("mtllib ")]
    if (len(mtllibs) != 1
            or os.path.basename(mtllibs[0]) != stem + ".mtl"):
        raise RuntimeError(f"{stem}: expected one shared MTL, got {mtllibs}")

    pivots = part_game_pivots(model_stem)
    print(f"\n=== {title} OBJ REPORT ===")
    print(f"OBJ: {out_obj}")
    print(f"MTL: {out_mtl}")
    print(f"objects ({len(names)}): {', '.join(names)}")
    print(f"exported vertices: {nv}")
    print(f"exported triangles: {nt}  non-triangles: {ngons}")
    bbox_lines = []
    for p in part_stats:
        bb = p["bbox"]
        bbox_lines.append(
            f"  {p['name']:<10} {p['tris']:>6} tris {p['verts']:>6} verts  "
            f"x {bb[0]:+.4f}..{bb[1]:+.4f}  "
            f"y {bb[2]:+.4f}..{bb[3]:+.4f}  "
            f"z {bb[4]:+.4f}..{bb[5]:+.4f}")
    print("part bboxes (game axes, x right / y up / z forward):")
    for line in bbox_lines:
        print(line)
    print("combined bbox (game axes, x right / y up / z forward):")
    print(f"  x [{mn[0]:.5f}, {mx[0]:.5f}]  size {mx[0]-mn[0]:.5f}")
    print(f"  y [{mn[1]:.5f}, {mx[1]:.5f}]  size {mx[1]-mn[1]:.5f}  "
          f"height {mx[1]-mn[1]:.4f} m")
    print(f"  z [{mn[2]:.5f}, {mx[2]:.5f}]  size {mx[2]-mn[2]:.5f}")
    print("joint pivots (game axes, x right / y up / z forward):")
    for name in ("hip_l", "hip_r", "shoulder_l", "shoulder_r",
                 "neck", "gun_grip"):
        p = pivots[name]
        print(f"  {name:<10} ({p[0]:+.4f}, {p[1]:+.4f}, {p[2]:+.4f})")
    print(f"materials: {', '.join(mtls)}")
    print("=== END REPORT ===\n")

    PART_REPORT_LINES.extend([
        f"  files: {os.path.basename(out_obj)} + "
        f"{os.path.basename(out_mtl)}",
        f"  OBJ objects ({len(names)}): {', '.join(names)}",
        f"  OBJ metrics: {nt} tris, {nv} verts, "
        f"bbox x {mn[0]:+.4f}..{mx[0]:+.4f}  "
        f"y {mn[1]:+.4f}..{mx[1]:+.4f}  "
        f"z {mn[2]:+.4f}..{mx[2]:+.4f}",
    ])
    PART_REPORT_LINES.extend("  " + line for line in bbox_lines)
    for name in ("hip_l", "hip_r", "shoulder_l", "shoulder_r",
                 "neck", "gun_grip"):
        p = pivots[name]
        PART_REPORT_LINES.append(
            f"  pivot {name:<10} ({p[0]:+.4f}, {p[1]:+.4f}, {p[2]:+.4f})")
    write_parts_report()
    return {
        "obj_tris": nt,
        "obj_verts": nv,
        "bbox": actual_bb,
        "mtls": mtls,
        "objects": names,
        "parts": part_stats,
        "pivots": pivots,
    }



# ----------------------------------------------------------------------------
# optional fast Workbench preview
# ----------------------------------------------------------------------------

def render_preview(stem, height):
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    shading = scene.display.shading
    shading.light = "STUDIO"
    shading.color_type = "MATERIAL"
    shading.show_shadows = True
    shading.show_cavity = True
    shading.cavity_type = "WORLD"
    shading.show_specular_highlight = True
    shading.background_type = "VIEWPORT"
    shading.background_color = (0.020, 0.026, 0.030)
    scene.render.resolution_x = 720
    scene.render.resolution_y = 960
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = False
    scene.render.image_settings.file_format = "PNG"

    bpy.ops.mesh.primitive_plane_add(size=12.0, location=(0.0, 0.0, -0.002))
    floor = bpy.context.object
    floor.name = "rd_guard_preview_floor"
    fm = bpy.data.materials.new("rd_guard_preview_floor")
    fm.diffuse_color = (0.035, 0.040, 0.044, 1.0)
    floor.data.materials.append(fm)

    bpy.ops.object.camera_add(location=(height * 0.72, -height * 2.25,
                                        height * 0.82))
    cam = bpy.context.object
    cam.name = "rd_guard_preview_camera"
    cam.data.lens = 66
    target = Vector((0.0, 0.0, height * 0.52))
    cam.rotation_euler = (target - cam.location).to_track_quat(
        "-Z", "Y").to_euler()
    scene.camera = cam
    scene.render.filepath = os.path.join(PREVIEW_DIR, stem + "_hero.png")
    bpy.ops.render.render(write_still=True)
    print(f"rendered {scene.render.filepath}")


# ----------------------------------------------------------------------------
# main
# ----------------------------------------------------------------------------

def main():
    no_render = os.environ.get("RD_GUARDS_NO_RENDER") == "1"
    variants = os.environ.get(
        "RD_GUARDS_VARIANTS",
        "rd_simulant_hd,rd_simulant_lod,"
        "rd_wax_droid_hd,rd_wax_droid_lod,"
        "rd_inquisitor_hd,rd_inquisitor_lod")
    wanted = set(variants.split(","))

    PART_REPORT_LINES.extend([
        "RED DWARF GUARDS EXPORT REPORT",
        "Blender convention: +X right, -Y front, +Z up.",
        "Game convention: +X right, +Y up, +Z front.",
        "Simulant and Inquisitor: named rigid parts in one OBJ per variant.",
        "Wax Droid: single-mesh OBJ (blade rig is one piece).",
        "Every asset has its origin at the feet.",
        "",
    ])
    write_parts_report()

    results = {}
    for stem in ("rd_simulant", "rd_wax_droid", "rd_inquisitor"):
        for lod in (False, True):
            full = stem + ("_lod" if lod else "_hd")
            if full not in wanted:
                continue
            built = build_model(stem, lod)
            title = MODEL_DEFS[stem]["title"] + " " + (
                "LOD" if lod else "HD")
            if isinstance(built, list):
                mesh = verify_multipart_model(stem, built, lod)
                out = export_multipart_model(built, full, title)
            else:
                mesh = verify_model(stem, built, lod)
                out = export_model(built, full, title)
            mesh.update(out)
            results[full] = mesh
            if not lod and not no_render:
                try:
                    render_preview(full, mesh["height"])
                except Exception as exc:
                    print(f"preview render skipped for {full}: {exc}")

    summary = ["=== EXPORT SUMMARY ==="]
    for full in sorted(results):
        r = results[full]
        bb = r["bbox"]
        summary.append(
            f"{full:<20} tris {r['obj_tris']:>6}  verts {r['obj_verts']:>6}  "
            f"height {r['height']:.4f} m  "
            f"bbox x {bb[0]:+.3f}..{bb[1]:+.3f}  "
            f"y {bb[2]:+.3f}..{bb[3]:+.3f}  "
            f"z {bb[4]:+.3f}..{bb[5]:+.3f}  "
            f"objects {len(r['objects'])}")
    summary.append("=== END SUMMARY ===")
    summary.append("")
    for line in summary:
        print(line)
    PART_REPORT_LINES.extend(summary)
    write_parts_report()
    if no_render:
        print("skipping preview renders (RD_GUARDS_NO_RENDER=1)")
    print("DONE")


if __name__ == "__main__":
    main()
