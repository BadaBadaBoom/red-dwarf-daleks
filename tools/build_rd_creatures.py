#!/usr/bin/env python3
"""Build the Red Dwarf creature/robot enemies in Blender.

Three single-mesh enemies are authored here, each with an HD and a game LOD:

    assets/rd_polymorph_{hd,lod}.obj   shape-shifting blob
    assets/rd_gelf_{hd,lod}.obj        lanky genetically engineered creature
    assets/rd_skutter_{hd,lod}.obj     rogue maintenance skutter

Blender convention in this script:
    +X = model right, -Y = facing direction, +Z = up.
The OBJ export uses forward=-Z / up=+Y, which turns that into the game
convention: facing +Z, up +Y, right +X.  The origin is on the floor, centred
in X/Y.  Each OBJ contains exactly one ``o <stem>`` object; the game animates
the whole mesh (bob, squash, lunge), so no rig/split is exported.

Every mesh is triangulated, has normals and no UVs.  The MTL is written by
hand in the canonical Red Dwarf palette style so material names stay stable.

Run:
    blender --background --python tools/build_rd_creatures.py
    RD_CREATURES_NO_RENDER=1 blender --background --python tools/build_rd_creatures.py
    RD_CREATURES_PREVIEW=0 blender --background --python tools/build_rd_creatures.py

The normal run also writes fast Workbench previews and a verification report
into ``target/rd_creatures_preview``.  ``RD_CREATURES_NO_RENDER=1`` is the
export-only path.
"""

import math
import os

import bmesh
import bpy
from mathutils import Vector

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSET_DIR = os.path.join(ROOT, "assets")
PREVIEW_DIR = os.path.join(ROOT, "target", "rd_creatures_preview")
os.makedirs(ASSET_DIR, exist_ok=True)
os.makedirs(PREVIEW_DIR, exist_ok=True)

TAU = math.tau
D = math.radians

# ---------------------------------------------------------------------------
# palette
# ---------------------------------------------------------------------------

# model: {material: (sRGB bytes, metallic, roughness, emission strength)}
MATERIAL_DEFS = {
    "rd_polymorph": {
        "rd_polymorph_body":  ((82, 46, 118), 0.00, 0.22, 0.0),
        "rd_polymorph_light": ((122, 188, 104), 0.00, 0.20, 0.0),
        "rd_polymorph_dark":  ((33, 23, 45), 0.05, 0.42, 0.0),
        "rd_polymorph_eye":   ((206, 255, 108), 0.00, 0.16, 3.0),
    },
    "rd_gelf": {
        "rd_gelf_skin":       ((88, 142, 54), 0.00, 0.60, 0.0),
        "rd_gelf_skin_light": ((148, 200, 94), 0.00, 0.54, 0.0),
        "rd_gelf_skin_dark":  ((48, 84, 36), 0.00, 0.66, 0.0),
        "rd_gelf_rag":        ((78, 64, 44), 0.00, 0.90, 0.0),
        "rd_gelf_claw":       ((30, 28, 24), 0.05, 0.40, 0.0),
        "rd_gelf_eye":        ((196, 255, 80), 0.00, 0.14, 4.0),
        "rd_gelf_acid":       ((120, 255, 48), 0.00, 0.10, 3.2),
    },
    "rd_skutter": {
        "rd_skutter_shell":       ((112, 124, 134), 0.55, 0.42, 0.0),
        "rd_skutter_shell_light": ((172, 188, 198), 0.50, 0.32, 0.0),
        "rd_skutter_dark":        ((34, 38, 44), 0.62, 0.48, 0.0),
        "rd_skutter_tread":       ((28, 26, 24), 0.05, 0.86, 0.0),
        "rd_skutter_eye":         ((58, 178, 255), 0.00, 0.12, 5.0),
        "rd_skutter_warning":     ((238, 190, 44), 0.10, 0.46, 0.0),
    },
}

MATS = {}
ALL_PARTS = []


def srgb_to_linear(c):
    c = c / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def rgba(rgb):
    return tuple(srgb_to_linear(c) for c in rgb) + (1.0,)


def make_materials(defs):
    MATS.clear()
    for name, (rgb, metal, rough, emit) in defs.items():
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        bsdf = m.node_tree.nodes.get("Principled BSDF")
        bsdf.inputs["Base Color"].default_value = rgba(rgb)
        bsdf.inputs["Metallic"].default_value = metal
        bsdf.inputs["Roughness"].default_value = rough
        if "IOR" in bsdf.inputs:
            bsdf.inputs["IOR"].default_value = 1.42
        if emit > 0.0:
            emis = (bsdf.inputs.get("Emission Color")
                    or bsdf.inputs.get("Emission"))
            if emis:
                emis.default_value = rgba(rgb)
            strength = bsdf.inputs.get("Emission Strength")
            if strength:
                strength.default_value = emit
        m.diffuse_color = rgba(rgb)
        MATS[name] = m


def assign(obj, mat):
    obj.data.materials.append(MATS[mat])


# ---------------------------------------------------------------------------
# mesh helpers
# ---------------------------------------------------------------------------

def finish(obj, *, bevel=0.0, bevel_segments=2, subsurf=0,
           solidify=0.0, smooth=True, split=40.0):
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    if subsurf > 0:
        mod = obj.modifiers.new("subsurf", "SUBSURF")
        mod.levels = subsurf
        mod.render_levels = subsurf
        bpy.ops.object.modifier_apply(modifier=mod.name)
    if solidify > 0.0:
        mod = obj.modifiers.new("solidify", "SOLIDIFY")
        mod.thickness = solidify
        mod.offset = 0.0
        bpy.ops.object.modifier_apply(modifier=mod.name)
    if bevel > 0.0:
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
    else:
        for p in obj.data.polygons:
            p.use_smooth = False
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
    ALL_PARTS.append(obj)
    finish(obj, bevel=bevel, bevel_segments=bevel_segments, subsurf=subsurf,
           solidify=solidify, smooth=smooth, split=split)
    return obj


def add_box(name, loc, dims, mat, *, rot=(0, 0, 0), bevel=0.0035,
            bevel_segments=2, smooth=True, split=40.0):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    obj = bpy.context.object
    obj.name = name
    obj.scale = dims
    assign(obj, mat)
    ALL_PARTS.append(obj)
    finish(obj, bevel=bevel, bevel_segments=bevel_segments,
           smooth=smooth, split=split)
    return obj


def add_sphere(name, loc, radii, mat, *, segments=24, rings=12, rot=(0, 0, 0),
               smooth=True):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segments, ring_count=rings,
                                         radius=1.0, location=loc, rotation=rot)
    obj = bpy.context.object
    obj.name = name
    obj.scale = radii
    assign(obj, mat)
    ALL_PARTS.append(obj)
    finish(obj, smooth=smooth, split=None)
    return obj


def add_cone_between(name, p0, p1, r0, r1, mat, *, segments=12,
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
    ALL_PARTS.append(obj)
    finish(obj, bevel=bevel, smooth=smooth, split=None)
    return obj


def add_torus(name, loc, major, minor, mat, *, rot=(0, 0, 0),
              scale=(1, 1, 1), major_segments=32, minor_segments=8,
              smooth=True):
    bpy.ops.mesh.primitive_torus_add(location=loc, rotation=rot,
                                     major_radius=major, minor_radius=minor,
                                     major_segments=major_segments,
                                     minor_segments=minor_segments)
    obj = bpy.context.object
    obj.name = name
    obj.scale = scale
    assign(obj, mat)
    ALL_PARTS.append(obj)
    finish(obj, smooth=smooth, split=None)
    return obj


def add_loft(name, rings, mat, *, segments=24, subsurf=0, smooth=True,
             close_bottom=True, close_top=True, split=None, bevel=0.0,
             a0=0.0, a1=TAU, closed=True):
    """rings: (cx, cy, cz, rx, ry). Angle 0 is the front (-Y)."""
    verts = []
    for (cx, cy, cz, rx, ry) in rings:
        for i in range(segments):
            if closed:
                a = a0 + (a1 - a0) * i / segments
            else:
                a = a0 + (a1 - a0) * i / (segments - 1)
            verts.append((cx + rx * math.sin(a),
                          cy - ry * math.cos(a), cz))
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
                       smooth=smooth, split=split, bevel=bevel)


def add_tube(name, points, radius, mat, *, sides=8, closed=False, radii=None,
             smooth=True):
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
            verts.append(p + n * (math.cos(a) * r)
                         + b * (math.sin(a) * r))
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


def bezier(p0, p1, p2, p3, count):
    p0, p1, p2, p3 = Vector(p0), Vector(p1), Vector(p2), Vector(p3)
    out = []
    for i in range(count):
        t = i / (count - 1)
        u = 1.0 - t
        out.append(p0 * (u ** 3) + p1 * (3 * u * u * t)
                   + p2 * (3 * u * t * t) + p3 * (t ** 3))
    return out


def add_ragged_wrap(name, rings, mat, *, segments=24, thickness=0.012,
                    jag=0.06, smooth=True):
    """Open skirt/wrap with a torn, wavy hem on its last ring."""
    verts = []
    for ri, (cx, cy, cz, rx, ry) in enumerate(rings):
        last = ri == len(rings) - 1
        for i in range(segments):
            a = TAU * i / segments
            z = cz
            if last:
                z += jag * (0.55 * math.sin(i * 2.17 + 0.4)
                            + 0.30 * math.sin(i * 4.71 - 1.3) + 0.15)
            rr = 1.0 + (0.035 * math.sin(i * 3.1 + ri) if last else 0.0)
            verts.append((cx + rx * rr * math.sin(a),
                          cy - ry * rr * math.cos(a), z))
    faces = []
    cols = segments
    for r in range(len(rings) - 1):
        for i in range(cols):
            j = (i + 1) % cols
            faces.append((r * cols + i, r * cols + j,
                          (r + 1) * cols + j, (r + 1) * cols + i))
    return create_mesh(name, verts, faces, mat, solidify=thickness,
                       smooth=smooth, split=None)


def add_cloth_panel(name, rows, mat, *, thickness=0.010, smooth=True):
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
                       smooth=smooth, split=None)


def add_claw(name, base, mid, tip, r0, mat, *, segments=8):
    add_cone_between(name + "_base", base, mid, r0, r0 * 0.62, mat,
                     segments=segments)
    add_cone_between(name + "_tip", mid, tip, r0 * 0.60, 0.002, mat,
                     segments=segments)


# ---------------------------------------------------------------------------
# polymorph
# ---------------------------------------------------------------------------

def build_polymorph(lod=False):
    seg = 28 if lod else 64
    rings = 14 if lod else 32
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=rings,
                                         radius=1.0)
    body = bpy.context.object
    body.name = "polymorph_mass"
    body.scale = (0.44, 0.38, 0.55)
    assign(body, "rd_polymorph_body")
    ALL_PARTS.append(body)
    bpy.context.view_layer.objects.active = body
    body.select_set(True)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    for v in body.data.vertices:
        x, y, z = v.co
        theta = math.atan2(y, x)
        s = (1.0 + 0.075 * math.sin(3.0 * theta + 0.9)
             + 0.045 * math.cos(5.0 * theta - 0.4))
        s *= 0.94 + 0.06 * math.cos(math.atan2(z, 0.42))
        x *= s
        y *= s
        x += 0.055 * (max(0.0, z) / 0.55) ** 1.4
        y += 0.022 * math.sin(z * 7.0 + theta)
        bump = 0.035 * math.exp(-(((x - 0.15) ** 2 + (y - 0.10) ** 2
                                   + (z - 0.36) ** 2) / 0.10))
        x += bump * 0.7
        y += bump * 0.4
        v.co = (x, y, z + 0.62)
    finish(body, smooth=True, split=None)

    lobe_specs = [
        ((0.24, 0.08, 0.10), (0.24, 0.21, 0.11), "rd_polymorph_body"),
        ((-0.30, -0.02, 0.09), (0.19, 0.17, 0.09), "rd_polymorph_body"),
        ((0.02, -0.26, 0.10), (0.20, 0.15, 0.10), "rd_polymorph_light"),
        ((-0.14, 0.10, 0.94), (0.25, 0.22, 0.20), "rd_polymorph_body"),
        ((0.34, 0.10, 0.45), (0.16, 0.16, 0.20), "rd_polymorph_light"),
    ]
    lobe_seg, lobe_rings = (12, 6) if lod else (24, 12)
    for loc, radii, mat in lobe_specs:
        add_sphere("polymorph_lobe", loc, radii, mat,
                   segments=lobe_seg, rings=lobe_rings)

    # tendrils: curved tubes with tapered tips
    tendrils = [
        ((0.32, 0.10, 0.24), (0.48, 0.15, 0.26),
         (0.58, 0.05, 0.38), (0.60, -0.02, 0.52)),
        ((-0.30, 0.05, 0.18), (-0.48, 0.02, 0.20),
         (-0.55, -0.10, 0.32), (-0.52, -0.18, 0.50)),
        ((0.10, 0.30, 0.28), (0.05, 0.46, 0.34),
         (0.02, 0.50, 0.55), (0.08, 0.42, 0.72)),
        ((-0.20, -0.28, 0.36), (-0.28, -0.44, 0.50),
         (-0.26, -0.44, 0.68), (-0.16, -0.36, 0.80)),
        ((0.30, 0.20, 0.45), (0.44, 0.30, 0.52),
         (0.52, 0.26, 0.66), (0.48, 0.16, 0.76)),
        ((-0.38, 0.12, 0.42), (-0.52, 0.18, 0.50),
         (-0.56, 0.12, 0.64), (-0.48, 0.02, 0.72)),
    ]
    if lod:
        tendrils = tendrils[:4]
    for i, (p0, p1, p2, p3) in enumerate(tendrils):
        pts = bezier(p0, p1, p2, p3, 5 if lod else 9)
        r0 = 0.055
        radii = [r0 * (1.0 - 0.82 * k / (len(pts) - 1)) for k in range(len(pts))]
        add_tube("polymorph_tendril", pts, r0, "rd_polymorph_body",
                 sides=6 if lod else 10, radii=radii)
    # two glowing eye-bulbs on tendril tips in HD
    if not lod:
        for p in ((0.08, 0.42, 0.72), (-0.16, -0.36, 0.80)):
            add_sphere("polymorph_tendril_eye", p, (0.035, 0.035, 0.035),
                       "rd_polymorph_eye", segments=12, rings=6)

    # several uneven eyes, mostly facing forward
    eyes = [
        ((0.10, -0.355, 0.84), 0.072, D(4)),
        ((-0.18, -0.335, 0.72), 0.058, D(-10)),
        ((-0.02, -0.305, 1.03), 0.042, 0.0),
        ((0.30, -0.245, 0.55), 0.050, D(34)),
    ]
    if not lod:
        eyes.append(((-0.335, -0.175, 0.47), 0.044, D(-40)))
    eye_seg, eye_ring = (8, 4) if lod else (14, 7)
    for i, (loc, r, yaw) in enumerate(eyes):
        loc = Vector(loc)
        fwd = Vector((math.sin(yaw), -math.cos(yaw), 0.0))
        add_sphere("polymorph_eye_socket", loc,
                   (r * 1.14, r * 0.66, r * 1.22),
                   "rd_polymorph_dark", segments=eye_seg, rings=eye_ring,
                   rot=(0, 0, yaw))
        add_sphere("polymorph_eye", loc + fwd * (r * 0.35),
                   (r * 0.90, r * 0.58, r * 0.98),
                   "rd_polymorph_eye", segments=eye_seg, rings=eye_ring,
                   rot=(0, 0, yaw))
        if not lod:
            add_sphere("polymorph_pupil", loc + fwd * (r * 0.58),
                       (r * 0.20, r * 0.20, r * 0.54),
                       "rd_polymorph_dark", segments=8, rings=4,
                       rot=(0, 0, yaw))

    # distorted crate / medkit half-swallowed by the blob
    crate_rot = (D(4), D(-10), D(12))
    add_box("polymorph_crate", (0.43, -0.09, 0.55), (0.24, 0.28, 0.30),
            "rd_polymorph_light", rot=crate_rot, bevel=0.018,
            bevel_segments=2)
    add_box("polymorph_crate_band", (0.43, -0.09, 0.55), (0.252, 0.292, 0.040),
            "rd_polymorph_dark", rot=crate_rot, bevel=0.006,
            bevel_segments=1)
    add_box("polymorph_crate_cross_h", (0.43, -0.235, 0.57),
            (0.145, 0.014, 0.038), "rd_polymorph_dark",
            rot=(0, 0, D(12)), bevel=0.004, bevel_segments=1)
    add_box("polymorph_crate_cross_v", (0.43, -0.235, 0.57),
            (0.038, 0.014, 0.145), "rd_polymorph_dark",
            rot=(0, 0, D(12)), bevel=0.004, bevel_segments=1)
    add_box("polymorph_crate_lid", (0.37, -0.02, 0.43), (0.16, 0.20, 0.08),
            "rd_polymorph_light", rot=(D(2), D(-18), D(6)),
            bevel=0.012, bevel_segments=1)

    # dark veins crawling over the skin
    veins = [
        [(0.15, -0.35, 0.40), (0.04, -0.39, 0.56),
         (-0.08, -0.38, 0.70), (-0.16, -0.34, 0.86)],
        [(0.32, -0.22, 0.48), (0.38, -0.08, 0.62),
         (0.36, 0.06, 0.76)],
    ]
    if lod:
        veins = veins[:1]
    for pts in veins:
        add_tube("polymorph_vein", pts, 0.011, "rd_polymorph_dark",
                 sides=6 if lod else 8)

    # bright warty pustules
    pustules = [
        (0.29, -0.24, 0.78, 0.030), (-0.31, -0.24, 0.56, 0.026),
        (0.18, 0.30, 0.76, 0.028), (-0.20, 0.30, 0.90, 0.024),
        (0.00, -0.35, 0.34, 0.022), (-0.40, -0.04, 0.70, 0.026),
        (0.40, 0.05, 0.80, 0.024), (0.14, -0.26, 1.01, 0.020),
    ]
    if lod:
        pustules = pustules[:4]
    for (x, y, z, r) in pustules:
        add_sphere("polymorph_pustule", (x, y, z), (r, r, r),
                   "rd_polymorph_light",
                   segments=8 if lod else 10, rings=4 if lod else 5)

    return body


# ---------------------------------------------------------------------------
# gelf
# ---------------------------------------------------------------------------

GELF_TORSO = [
    (0.0, 0.015, 0.94, 0.190, 0.140),
    (0.0, 0.010, 1.05, 0.165, 0.125),
    (0.0, 0.000, 1.18, 0.185, 0.135),
    (0.0, -0.025, 1.32, 0.235, 0.155),
    (0.0, -0.055, 1.44, 0.300, 0.170),
    (0.0, -0.080, 1.53, 0.260, 0.155),
    (0.0, -0.100, 1.59, 0.130, 0.110),
]


def add_gelf_hand(side, wrist, outward, lod=False):
    """Palm plus four curved digits, each ending in a black claw."""
    palm = Vector(wrist) + (Vector((side * 0.01, -0.03, -0.055)))
    add_sphere("gelf_palm", palm, (0.045, 0.030, 0.060),
               "rd_gelf_skin", segments=8 if lod else 14,
               rings=4 if lod else 7)
    base_dir = Vector(outward).normalized()
    for i in range(4):
        spread = (i - 1.5) * 0.020
        root = palm + Vector((spread, -0.010, -0.035))
        mid = root + base_dir * 0.055 + Vector((0, 0, -0.045))
        tip = mid + base_dir * 0.030 + Vector((0, 0, -0.045))
        add_cone_between("gelf_finger", root, mid, 0.011, 0.008,
                         "rd_gelf_skin", segments=6 if lod else 8)
        add_claw("gelf_claw", mid, (mid + tip) * 0.5 + Vector((0, 0, 0.006)),
                 tip, 0.009, "rd_gelf_claw", segments=5 if lod else 7)


def add_gelf_foot(side, ankle, lod=False):
    ax, ay, az = ankle
    add_box("gelf_foot", (ax, ay - 0.095, 0.055),
            (0.120, 0.285, 0.095), "rd_gelf_skin",
            rot=(0, 0, side * D(-5)), bevel=0.024, bevel_segments=2)
    for k in range(3):
        toe_x = ax + (k - 1) * 0.035
        base = (toe_x, ay - 0.225, 0.060)
        mid = (toe_x, ay - 0.300, 0.055)
        tip = (toe_x + (k - 1) * 0.006, ay - 0.370, 0.035)
        add_claw("gelf_toe", base, mid, tip, 0.016, "rd_gelf_claw",
                 segments=5 if lod else 7)


def build_gelf(lod=False):
    seg = 14 if lod else 24
    # hunched torso
    add_loft("gelf_torso", GELF_TORSO, "rd_gelf_skin", segments=seg,
             subsurf=0 if lod else 1, close_bottom=True, close_top=True)
    add_sphere("gelf_pelvis", (0.0, 0.012, 0.945), (0.195, 0.140, 0.120),
               "rd_gelf_skin", segments=10 if lod else 20,
               rings=5 if lod else 10)

    # hunched upper back and raised trapezius masses
    add_sphere("gelf_back_hump", (0.0, 0.095, 1.475),
               (0.245, 0.170, 0.145), "rd_gelf_skin",
               segments=8 if lod else 16, rings=4 if lod else 8)
    for side in (-1, 1):
        add_sphere("gelf_trapezius", (side * 0.150, 0.030, 1.515),
                   (0.140, 0.130, 0.100), "rd_gelf_skin",
                   segments=6 if lod else 12, rings=3 if lod else 6)
    if not lod:
        for i in range(4):
            add_cone_between("gelf_spine_ridge",
                             (0.0, 0.145 + i * 0.004, 1.375 + i * 0.045),
                             (0.0, 0.225 + i * 0.008, 1.405 + i * 0.045),
                             0.024, 0.002, "rd_gelf_skin_dark",
                             segments=7)

    # neck, big head, protruding jaw
    add_cone_between("gelf_neck", (0.0, -0.095, 1.555),
                     (0.0, -0.180, 1.700), 0.080, 0.095,
                     "rd_gelf_skin_dark", segments=8 if lod else 14)
    add_sphere("gelf_head", (0.0, -0.200, 1.830), (0.200, 0.210, 0.205),
               "rd_gelf_skin", segments=16 if lod else 32,
               rings=8 if lod else 16)
    jaw_rings = [
        (0.0, -0.245, 1.845, 0.135, 0.115),
        (0.0, -0.305, 1.800, 0.165, 0.145),
        (0.0, -0.345, 1.750, 0.150, 0.130),
        (0.0, -0.365, 1.705, 0.105, 0.095),
    ]
    add_loft("gelf_jaw", jaw_rings, "rd_gelf_skin", segments=10 if lod else 20,
             subsurf=0 if lod else 1, close_bottom=True, close_top=True)
    add_box("gelf_mouth", (0.0, -0.365, 1.735), (0.205, 0.045, 0.045),
            "rd_gelf_skin_dark", bevel=0.010, bevel_segments=1)
    tooth_count = 4 if lod else 6
    for k in range(tooth_count):
        x = (k - (tooth_count - 1) * 0.5) * 0.028
        add_cone_between("gelf_tooth", (x, -0.382, 1.744),
                         (x, -0.386, 1.716), 0.009, 0.0015,
                         "rd_gelf_claw", segments=5 if lod else 7)
        add_cone_between("gelf_tooth_lower", (x, -0.378, 1.722),
                         (x, -0.382, 1.746), 0.007, 0.0015,
                         "rd_gelf_claw", segments=5 if lod else 7)

    # eyes (two big, one small central) and nostrils
    eye_seg, eye_rings = (8, 4) if lod else (14, 7)
    for side in (-1, 1):
        yaw = side * D(9)
        eye_r = 1.08 if side < 0 else 0.90
        loc = Vector((side * 0.095, -0.355, 1.865))
        fwd = Vector((math.sin(yaw), -math.cos(yaw), 0.0))
        add_sphere("gelf_eye_socket", loc,
                   (0.066 * eye_r, 0.040, 0.056 * eye_r),
                   "rd_gelf_skin_dark", segments=eye_seg, rings=eye_rings,
                   rot=(0, 0, yaw))
        add_sphere("gelf_eye", loc + fwd * 0.020,
                   (0.049 * eye_r, 0.030, 0.043 * eye_r),
                   "rd_gelf_eye", segments=eye_seg, rings=eye_rings,
                   rot=(0, 0, yaw))
        add_sphere("gelf_pupil", loc + fwd * 0.035,
                   (0.012, 0.012, 0.030 * eye_r),
                   "rd_gelf_claw", segments=6 if lod else 8,
                   rings=3 if lod else 4, rot=(0, 0, yaw))
        add_sphere("gelf_nostril", (side * 0.038, -0.405, 1.790),
                   (0.013, 0.010, 0.010), "rd_gelf_skin_dark",
                   segments=6 if lod else 8, rings=3 if lod else 4)
        if not lod:
            add_cone_between("gelf_brow",
                             (side * 0.025, -0.380, 1.908),
                             (side * 0.175, -0.325, 1.912),
                             0.023, 0.007, "rd_gelf_skin_dark",
                             segments=8)
            add_sphere("gelf_cheek", (side * 0.145, -0.325, 1.790),
                       (0.035, 0.020, 0.022), "rd_gelf_skin_light",
                       segments=8, rings=4)
    if not lod:
        add_sphere("gelf_eye_socket", (0.0, -0.355, 1.980),
                   (0.042, 0.026, 0.040), "rd_gelf_skin_dark",
                   segments=10, rings=5)
        add_sphere("gelf_eye", (0.0, -0.372, 1.980),
                   (0.030, 0.019, 0.029), "rd_gelf_eye",
                   segments=10, rings=5)

    # pointed ears and bony crest
    for side in (-1, 1):
        add_cone_between("gelf_ear", (side * 0.180, -0.170, 1.870),
                         (side * 0.335, -0.095, 2.020), 0.055, 0.004,
                         "rd_gelf_skin", segments=6 if lod else 10)
        add_cone_between("gelf_ear_ridge", (side * 0.195, -0.185, 1.900),
                         (side * 0.315, -0.120, 1.995), 0.016, 0.003,
                         "rd_gelf_skin_light", segments=5 if lod else 7)
    crest_x = [0.0, -0.035, 0.030]
    for i, x in enumerate(crest_x):
        z0 = 1.985 + 0.008 * math.cos(i * 1.7)
        add_cone_between("gelf_crest", (x, -0.115 + i * 0.035, z0),
                         (x, -0.090 + i * 0.040, z0 + 0.075),
                         0.022, 0.002, "rd_gelf_skin_dark",
                         segments=5 if lod else 7)

    # lanky legs, one planted, one stepping forward
    leg_seg = 8 if lod else 16
    legs = [
        (-1, (-0.130, 0.010, 0.955), (-0.165, -0.030, 0.575),
         (-0.150, 0.015, 0.150)),
        (1, (0.155, 0.005, 0.950), (0.195, -0.105, 0.555),
         (0.205, -0.165, 0.150)),
    ]
    for side, hip, knee, ankle in legs:
        add_sphere("gelf_hip", hip, (0.095, 0.090, 0.085),
                   "rd_gelf_skin", segments=8 if lod else 14,
                   rings=4 if lod else 7)
        add_cone_between("gelf_thigh", hip, knee, 0.088, 0.064,
                         "rd_gelf_skin", segments=leg_seg)
        add_sphere("gelf_knee", knee, (0.070, 0.070, 0.065),
                   "rd_gelf_skin_dark", segments=8 if lod else 14,
                   rings=4 if lod else 7)
        add_cone_between("gelf_shin", knee, ankle, 0.064, 0.043,
                         "rd_gelf_skin", segments=leg_seg)
        add_sphere("gelf_ankle", ankle, (0.050, 0.050, 0.048),
                   "rd_gelf_skin_dark", segments=8 if lod else 12,
                   rings=4 if lod else 6)
        add_gelf_foot(side, ankle, lod=lod)

    # long arms, the right one reaching forward
    arm_seg = 8 if lod else 16
    arms = [
        (-1, (-0.300, -0.050, 1.480), (-0.405, -0.015, 1.180),
         (-0.425, -0.140, 0.885), (-0.425, -0.175, 0.800),
         (-0.30, -0.30, -0.30)),
        (1, (0.300, -0.055, 1.495), (0.405, -0.225, 1.215),
         (0.410, -0.425, 1.020), (0.410, -0.505, 0.930),
         (0.15, -0.95, -0.25)),
    ]
    for side, sh, elbow, wrist, hand, out in arms:
        add_sphere("gelf_shoulder", sh, (0.085, 0.080, 0.080),
                   "rd_gelf_skin", segments=8 if lod else 14,
                   rings=4 if lod else 7)
        add_cone_between("gelf_upper_arm", sh, elbow, 0.062, 0.046,
                         "rd_gelf_skin", segments=arm_seg)
        add_sphere("gelf_elbow", elbow, (0.055, 0.055, 0.052),
                   "rd_gelf_skin_dark", segments=8 if lod else 12,
                   rings=4 if lod else 6)
        add_cone_between("gelf_forearm", elbow, wrist, 0.052, 0.034,
                         "rd_gelf_skin", segments=arm_seg)
        add_sphere("gelf_wrist", wrist, (0.036, 0.036, 0.034),
                   "rd_gelf_skin_dark", segments=6 if lod else 10,
                   rings=3 if lod else 5)
        add_gelf_hand(side, hand, out, lod=lod)
        # elbow / shoulder warts
        add_sphere("gelf_wart", (side * 0.34, -0.11, 1.36),
                   (0.026, 0.022, 0.022), "rd_gelf_skin_light",
                   segments=6 if lod else 8, rings=3 if lod else 4)

    # ragged tunic, belt, hanging strips and a shoulder wrap
    tunic_rings = [
        (0.0, -0.040, 1.390, 0.285, 0.190),
        (0.0, -0.025, 1.280, 0.265, 0.175),
        (0.0, -0.005, 1.145, 0.255, 0.165),
        (0.0, 0.005, 1.030, 0.275, 0.180),
    ]
    add_ragged_wrap("gelf_tunic", tunic_rings, "rd_gelf_rag",
                    segments=14 if lod else 28, thickness=0.012,
                    jag=0.115)
    add_torus("gelf_belt", (0.0, 0.000, 1.045), 0.268, 0.022,
              "rd_gelf_rag", scale=(1.0, 0.66, 1.0),
              major_segments=12 if lod else 26,
              minor_segments=4 if lod else 7)
    strip_count = 4 if lod else 6
    for i in range(strip_count):
        z_bottom = 0.820 - 0.070 * math.sin(i * 1.9)
        a = -1.15 + i * (2.30 / (strip_count - 1))
        x = 0.255 * math.sin(a)
        y = 0.005 - 0.175 * math.cos(a)
        rows = [
            [(x, y, 1.020), (x + 0.020, y + 0.008, 1.020)],
            [(x - 0.012, y - 0.014, 0.930),
             (x + 0.024, y + 0.004, 0.925)],
            [(x + 0.006, y - 0.022, z_bottom + 0.055),
             (x + 0.036, y - 0.002, z_bottom + 0.040)],
            [(x - 0.004, y - 0.027, z_bottom),
             (x + 0.026, y - 0.006, z_bottom + 0.012)],
        ]
        add_cloth_panel("gelf_rag_strip", rows, "rd_gelf_rag",
                        thickness=0.008)
    if not lod:
        for side in (-1, 1):
            rows = []
            for r in range(4):
                t = r / 3.0
                row = []
                for c in range(5):
                    u = -1.0 + 2.0 * c / 4.0
                    x = side * (0.180 + 0.180 * u * (0.8 + 0.2 * t))
                    y = 0.070 + 0.020 * t + 0.018 * math.sin(u * 5.0 + 0.6)
                    z = 1.515 - 0.300 * t + 0.025 * math.sin(u * 4.0 + r)
                    if r == 3:
                        z -= 0.045 * (0.5 + 0.5 * math.sin(c * 2.7 + side))
                    row.append((x, y, z))
                rows.append(row)
            add_cloth_panel("gelf_shoulder_rag", rows, "rd_gelf_rag",
                            thickness=0.010)
        for side in (-1, 1):
            add_torus("gelf_leg_wrap", (side * (0.16 if side < 0 else 0.20),
                                        -0.03 if side < 0 else -0.07, 0.360),
                      0.060, 0.012, "rd_gelf_rag",
                      rot=(D(8), 0, 0), scale=(1.0, 1.15, 1.0),
                      major_segments=12, minor_segments=4)
    # rag wraps around the lanky upper arms
    arm_band_specs = [
        ((-0.352, -0.032, 1.330), (-0.105, 0.035, -0.300)),
        ((0.352, -0.140, 1.355), (0.105, -0.170, -0.280)),
    ]
    for loc, axis in arm_band_specs:
        rot = Vector(axis).to_track_quat("Z", "Y").to_euler()
        add_torus("gelf_arm_wrap", loc, 0.058, 0.011, "rd_gelf_rag",
                  rot=rot, scale=(1.0, 1.0, 1.0),
                  major_segments=10 if lod else 18,
                  minor_segments=4 if lod else 6)

    # glowing acid gland and drips on the jaw, claws and shoulder
    add_sphere("gelf_acid_gland", (-0.300, 0.020, 1.455),
               (0.058, 0.050, 0.078), "rd_gelf_acid",
               segments=8 if lod else 14, rings=4 if lod else 7)
    drips = [
        (0.05, -0.390, 1.700, 0.022), (-0.055, -0.388, 1.696, 0.019),
        (0.0, -0.395, 1.655, 0.015), (0.405, -0.530, 0.900, 0.017),
        (-0.430, -0.200, 0.785, 0.015), (-0.235, -0.020, 1.525, 0.019),
        (-0.300, 0.020, 1.385, 0.014),
    ]
    if lod:
        drips = drips[:4]
    for (x, y, z, r) in drips:
        add_sphere("gelf_acid", (x, y, z), (r, r, r * 1.3),
                   "rd_gelf_acid", segments=6 if lod else 10,
                   rings=3 if lod else 5)
    if not lod:
        for x in (-0.10, 0.10):
            pts = bezier((x, -0.380, 1.700), (x, -0.400, 1.660),
                         (x, -0.400, 1.620), (x * 1.4, -0.390, 1.590), 5)
            add_tube("gelf_acid_drip", pts, 0.010, "rd_gelf_acid", sides=6)
        gland_pts = bezier((-0.300, 0.020, 1.430),
                           (-0.315, 0.030, 1.390),
                           (-0.318, 0.025, 1.350),
                           (-0.305, 0.015, 1.315), 5)
        add_tube("gelf_acid_drip", gland_pts, 0.009, "rd_gelf_acid", sides=6)

    # scattered warts on the back and shoulders
    warts = [
        (0.20, 0.115, 1.430, 0.030), (-0.24, 0.100, 1.380, 0.025),
        (0.10, 0.135, 1.280, 0.022), (-0.12, 0.130, 1.220, 0.019),
        (0.06, -0.155, 1.610, 0.020), (-0.075, -0.145, 1.630, 0.017),
    ]
    if lod:
        warts = warts[:2]
    for (x, y, z, r) in warts:
        add_sphere("gelf_wart", (x, y, z), (r, r * 0.75, r),
                   "rd_gelf_skin_light", segments=6 if lod else 9,
                   rings=3 if lod else 5)

    return None


# ---------------------------------------------------------------------------
# skutter
# ---------------------------------------------------------------------------

def build_skutter(lod=False):
    # tracked undercarriage
    for side in (-1, 1):
        x = side * 0.235
        add_box("skutter_tread_belt", (x, 0.0, 0.145),
                (0.125, 0.430, 0.190), "rd_skutter_tread",
                bevel=0.032, bevel_segments=2 if lod else 3)
        plate_count = 6 if lod else 16
        for i in range(plate_count):
            a = TAU * i / plate_count
            y = 0.215 * math.sin(a)
            z = 0.145 + 0.104 * math.cos(a)
            add_box("skutter_tread_plate", (x, y, z),
                    (0.145, 0.032, 0.040), "rd_skutter_dark",
                    rot=(-a, 0, 0), bevel=0.005, bevel_segments=1)
        add_cone_between("skutter_tread_hub",
                         (side * 0.255, 0.0, 0.145),
                         (side * 0.315, 0.0, 0.145), 0.062, 0.062,
                         "rd_skutter_dark", segments=10 if lod else 18)
        add_sphere("skutter_tread_cap", (side * 0.317, 0.0, 0.145),
                   (0.018, 0.050, 0.050), "rd_skutter_shell_light",
                   segments=6 if lod else 14, rings=3 if lod else 7)

    # chassis and boxy body
    body_bevel = 1 if lod else 2
    add_box("skutter_chassis", (0.0, 0.0, 0.270), (0.470, 0.350, 0.120),
            "rd_skutter_dark", bevel=0.018, bevel_segments=body_bevel)
    add_box("skutter_body", (0.0, 0.020, 0.415), (0.400, 0.320, 0.240),
            "rd_skutter_shell", bevel=0.026, bevel_segments=body_bevel)
    add_box("skutter_deck", (0.0, 0.000, 0.535), (0.340, 0.280, 0.060),
            "rd_skutter_shell_light", bevel=0.014, bevel_segments=body_bevel)
    add_box("skutter_front_panel", (0.0, -0.148, 0.425),
            (0.300, 0.022, 0.170), "rd_skutter_shell_light",
            bevel=0.008, bevel_segments=1)
    for side in (-1, 1):
        add_box("skutter_side_panel", (side * 0.202, 0.020, 0.420),
                (0.014, 0.250, 0.155), "rd_skutter_shell_light",
                bevel=0.005, bevel_segments=1)
    add_box("skutter_rear_vent", (0.0, 0.184, 0.420),
            (0.250, 0.020, 0.140), "rd_skutter_dark",
            bevel=0.008, bevel_segments=1)
    if not lod:
        for i in range(3):
            add_box("skutter_vent_slat", (0.0, 0.195, 0.375 + i * 0.045),
                    (0.200, 0.010, 0.014), "rd_skutter_shell",
                    bevel=0.002, bevel_segments=1)
        for side in (-1, 1):
            for z in (0.365, 0.470):
                add_sphere("skutter_rivet", (side * 0.178, -0.163, z),
                           (0.012, 0.008, 0.012), "rd_skutter_shell_light",
                           segments=8, rings=4)

    # domed sensor head
    add_torus("skutter_dome_rim", (0.0, -0.020, 0.552), 0.145, 0.018,
              "rd_skutter_dark", scale=(1.0, 1.0, 0.62),
              major_segments=12 if lod else 28,
              minor_segments=4 if lod else 8)
    add_sphere("skutter_dome", (0.0, -0.020, 0.600),
               (0.145, 0.145, 0.118), "rd_skutter_shell_light",
               segments=16 if lod else 32, rings=8 if lod else 16)
    eye_yaw = 0.0
    add_sphere("skutter_eye_socket", (0.0, -0.158, 0.622),
               (0.066, 0.028, 0.058), "rd_skutter_dark",
               segments=8 if lod else 16, rings=4 if lod else 8,
               rot=(0, 0, eye_yaw))
    add_sphere("skutter_eye", (0.0, -0.176, 0.622),
               (0.046, 0.016, 0.040), "rd_skutter_eye",
               segments=8 if lod else 16, rings=4 if lod else 8)
    add_torus("skutter_eye_rim", (0.0, -0.168, 0.622), 0.052, 0.007,
              "rd_skutter_shell", rot=(D(90), 0, 0),
              major_segments=10 if lod else 20,
              minor_segments=3 if lod else 5)
    # antenna with a warning/eye tip
    add_cone_between("skutter_antenna", (0.065, 0.055, 0.695),
                     (0.085, 0.075, 0.775), 0.010, 0.003,
                     "rd_skutter_dark", segments=6 if lod else 8)
    add_sphere("skutter_antenna_tip", (0.085, 0.075, 0.778),
               (0.013, 0.013, 0.013), "rd_skutter_eye",
               segments=6 if lod else 10, rings=3 if lod else 5)

    # two tool arms: drill on the left, pincer on the right
    for side in (-1, 1):
        shoulder = (side * 0.235, -0.105, 0.455)
        elbow = (side * 0.355, -0.235, 0.405)
        wrist = (side * 0.350, -0.370, 0.355)
        add_sphere("skutter_shoulder", shoulder, (0.058, 0.054, 0.054),
                   "rd_skutter_dark", segments=6 if lod else 14,
                   rings=3 if lod else 7)
        add_cone_between("skutter_upper_arm", shoulder, elbow,
                         0.035, 0.027, "rd_skutter_shell",
                         segments=8 if lod else 14)
        add_sphere("skutter_elbow", elbow, (0.040, 0.040, 0.038),
                   "rd_skutter_shell_light", segments=6 if lod else 12,
                   rings=3 if lod else 6)
        add_cone_between("skutter_forearm", elbow, wrist,
                         0.028, 0.024, "rd_skutter_dark",
                         segments=8 if lod else 12)
        if side < 0:
            add_cone_between("skutter_drill_body", wrist,
                             (side * 0.350, -0.445, 0.340),
                             0.042, 0.038, "rd_skutter_shell",
                             segments=8 if lod else 16)
            add_cone_between("skutter_drill_tip",
                             (side * 0.350, -0.445, 0.340),
                             (side * 0.350, -0.545, 0.320),
                             0.038, 0.003, "rd_skutter_shell_light",
                             segments=8 if lod else 16)
            if not lod:
                for k in range(2):
                    add_torus("skutter_drill_ring",
                              (side * 0.350, -0.462 - k * 0.032,
                               0.336 - k * 0.008),
                              0.040, 0.006, "rd_skutter_dark",
                              rot=(D(90), 0, 0), major_segments=14,
                              minor_segments=4)
        else:
            add_box("skutter_pincer_base", wrist,
                    (0.065, 0.090, 0.060), "rd_skutter_dark",
                    bevel=0.010, bevel_segments=1)
            add_claw("skutter_pincer",
                     (side * 0.330, -0.405, 0.375),
                     (side * 0.320, -0.500, 0.390),
                     (side * 0.300, -0.565, 0.370),
                     0.022, "rd_skutter_shell_light",
                     segments=6 if lod else 9)
            add_claw("skutter_pincer",
                     (side * 0.370, -0.405, 0.335),
                     (side * 0.380, -0.500, 0.320),
                     (side * 0.400, -0.565, 0.340),
                     0.022, "rd_skutter_shell_light",
                     segments=6 if lod else 9)

    # exposed cables looping from the chassis to the arms and dome
    cables = [
        ((-0.075, 0.180, 0.455), (-0.220, 0.165, 0.500),
         (-0.330, 0.010, 0.470), (-0.350, -0.205, 0.420)),
        ((0.075, 0.180, 0.455), (0.220, 0.165, 0.500),
         (0.330, 0.010, 0.470), (0.350, -0.205, 0.420)),
        ((0.000, 0.175, 0.490), (0.020, 0.190, 0.560),
         (0.035, 0.155, 0.600), (0.030, 0.105, 0.630)),
    ]
    if lod:
        cables = cables[:2]
    for p0, p1, p2, p3 in cables:
        pts = bezier(p0, p1, p2, p3, 5 if lod else 8)
        add_tube("skutter_cable", pts, 0.012, "rd_skutter_dark",
                 sides=4 if lod else 6)
        for p in (pts[0], pts[-1]):
            add_sphere("skutter_cable_plug", p, (0.018, 0.018, 0.018),
                       "rd_skutter_shell_light",
                       segments=6 if lod else 8, rings=3 if lod else 4)

    # warning stripes on the front bumper
    add_box("skutter_warning_plate", (0.0, -0.172, 0.315),
            (0.300, 0.014, 0.090), "rd_skutter_warning",
            bevel=0.004, bevel_segments=1)
    stripe_count = 2 if lod else 5
    for i in range(stripe_count):
        x = (i - (stripe_count - 1) * 0.5) * 0.055
        add_box("skutter_warning_stripe", (x, -0.181, 0.315),
                (0.030, 0.010, 0.105), "rd_skutter_dark",
                rot=(0, D(45), 0), bevel=0.002, bevel_segments=1)
    if not lod:
        # small hazard flashes on the tread fenders
        for side in (-1, 1):
            for k in range(2):
                add_box("skutter_fender_flash",
                        (side * 0.235, -0.155 + k * 0.310, 0.240),
                        (0.135, 0.060, 0.018), "rd_skutter_warning",
                        bevel=0.004, bevel_segments=1)

    return None


# ---------------------------------------------------------------------------
# finalisation, export, verification
# ---------------------------------------------------------------------------

SPECS = {
    "rd_polymorph": {
        "title": "RD POLYMORPH",
        "height": (1.0, 1.3),
        "budget": {"hd": (6000, 15000), "lod": (1000, 3000)},
        "builder": build_polymorph,
    },
    "rd_gelf": {
        "title": "RD GELF",
        "height": (1.9, 2.1),
        "budget": {"hd": (8000, 18000), "lod": (1500, 4000)},
        "builder": build_gelf,
    },
    "rd_skutter": {
        "title": "RD SKUTTER",
        "height": (0.6, 0.8),
        "budget": {"hd": (4000, 10000), "lod": (1000, 2500)},
        "builder": build_skutter,
    },
}

REPORT_LINES = []
SUMMARY_LINES = []


def write_report():
    path = os.path.join(PREVIEW_DIR, "parts_report.txt")
    with open(path, "w") as f:
        f.write("\n".join(REPORT_LINES + SUMMARY_LINES) + "\n")


def finalize_mesh(stem):
    if not ALL_PARTS:
        raise RuntimeError(f"{stem}: nothing built")
    bpy.ops.object.select_all(action="DESELECT")
    for obj in ALL_PARTS:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = ALL_PARTS[0]
    if len(ALL_PARTS) > 1:
        bpy.ops.object.join()
    obj = bpy.context.object
    obj.name = stem
    obj.data.name = stem
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    mod = obj.modifiers.new("triangulate", "TRIANGULATE")
    mod.quad_method = "BEAUTY"
    mod.ngon_method = "BEAUTY"
    bpy.ops.object.modifier_apply(modifier=mod.name)

    min_x = min(v.co.x for v in obj.data.vertices)
    max_x = max(v.co.x for v in obj.data.vertices)
    min_y = min(v.co.y for v in obj.data.vertices)
    max_y = max(v.co.y for v in obj.data.vertices)
    min_z = min(v.co.z for v in obj.data.vertices)
    dx = -(min_x + max_x) * 0.5
    dy = -(min_y + max_y) * 0.5
    dz = -min_z
    for v in obj.data.vertices:
        v.co.x += dx
        v.co.y += dy
        v.co.z += dz
    obj.location = (0.0, 0.0, 0.0)
    obj.rotation_euler = (0.0, 0.0, 0.0)
    obj.scale = (1.0, 1.0, 1.0)

    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(obj.data)
    bm.free()
    obj.data.update()
    obj.select_set(False)
    return obj


def parse_obj(path):
    with open(path) as f:
        lines = f.readlines()
    verts = []
    tris = 0
    objects = []
    current = None
    mat_names = []
    used_mats = set()
    max_index = 0
    non_tri_faces = 0
    for line in lines:
        if line.startswith("v "):
            verts.append(tuple(float(x) for x in line.split()[1:4]))
        elif line.startswith("o "):
            current = line.split(maxsplit=1)[1].strip()
            objects.append(current)
        elif line.startswith("usemtl "):
            m = line.split(maxsplit=1)[1].strip()
            used_mats.add(m)
            if m not in mat_names:
                mat_names.append(m)
        elif line.startswith("f "):
            corners = line.split()[1:]
            if len(corners) != 3:
                non_tri_faces += 1
            tris += max(0, len(corners) - 2)
            for c in corners:
                idx = int(c.split("/")[0])
                max_index = max(max_index, abs(idx))
    if not verts:
        raise RuntimeError(f"{path}: no vertices")
    mn = [min(v[i] for v in verts) for i in range(3)]
    mx = [max(v[i] for v in verts) for i in range(3)]
    return {
        "verts": len(verts),
        "tris": tris,
        "mn": mn,
        "mx": mx,
        "objects": objects,
        "mats": mat_names,
        "used_mats": used_mats,
        "max_index": max_index,
        "non_tri_faces": non_tri_faces,
    }


def write_canonical_mtl(path, title, defs):
    lines = [f"# {title} - canonical palette for Red Dwarf Daleks",
             "# Kd values are the sRGB palette bytes / 255.", ""]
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
        if emit > 0.0:
            lum = min(1.0, 0.35 + emit * 0.10)
            lines.append(f"Ke {r * lum:.6f} {g * lum:.6f} {b * lum:.6f}")
        lines.append("")
    with open(path, "w") as f:
        f.write("\n".join(lines))


def export_model(obj, stem, title, defs):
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
        export_object_groups=False,
        export_material_groups=True,
        path_mode="AUTO",
    )
    write_canonical_mtl(out_mtl, title, defs)
    return out_obj, out_mtl


def verify_export(stem, spec, lod, out_obj, out_mtl):
    stats = parse_obj(out_obj)
    suffix = "lod" if lod else "hd"
    budget = spec["budget"][suffix]
    height_range = spec["height"]
    defs = MATERIAL_DEFS[stem.rsplit("_", 1)[0]]
    expected_mats = list(defs.keys())

    if stats["objects"] != [stem]:
        raise RuntimeError(f"{stem}: objects {stats['objects']} != [{stem}]")
    if stats["non_tri_faces"]:
        raise RuntimeError(f"{stem}: {stats['non_tri_faces']} faces are not triangles")
    if stats["verts"] >= 65536 or stats["max_index"] >= 65536:
        raise RuntimeError(f"{stem}: vertex count/index exceeds u16 "
                           f"({stats['verts']} verts, max index {stats['max_index']})")
    if not (budget[0] <= stats["tris"] <= budget[1]):
        raise RuntimeError(f"{stem}: {stats['tris']} tris outside "
                           f"{budget[0]}..{budget[1]}")
    if stats["used_mats"] != set(expected_mats):
        raise RuntimeError(f"{stem}: used materials {sorted(stats['used_mats'])} "
                           f"!= {expected_mats}")

    with open(out_mtl) as f:
        mtl_names = [line.split(maxsplit=1)[1].strip()
                     for line in f if line.startswith("newmtl ")]
    if mtl_names != expected_mats:
        raise RuntimeError(f"{stem}: MTL names {mtl_names} != {expected_mats}")

    mn, mx = stats["mn"], stats["mx"]
    height = mx[1] - mn[1]
    if abs(mn[1]) > 1e-5:
        raise RuntimeError(f"{stem}: min y is {mn[1]:.6f}, expected 0")
    if not (height_range[0] <= height <= height_range[1]):
        raise RuntimeError(f"{stem}: height {height:.3f} outside "
                           f"{height_range[0]}..{height_range[1]}")
    center_x = (mn[0] + mx[0]) * 0.5
    center_z = (mn[2] + mx[2]) * 0.5
    if abs(center_x) > 0.02:
        raise RuntimeError(f"{stem}: bbox not centred in x ({center_x:+.4f})")
    if abs(center_z) > 0.02:
        raise RuntimeError(f"{stem}: bbox not centred in z ({center_z:+.4f})")
    if mx[0] - mn[0] > height * 1.6 or mx[2] - mn[2] > height * 1.6:
        raise RuntimeError(f"{stem}: bbox footprint is not sane")
    if stats["verts"] >= 50000:
        raise RuntimeError(f"{stem}: {stats['verts']} exported verts is "
                           "too close to the u16 limit")

    lines = [
        f"=== {stem} ===",
        f"file: {os.path.basename(out_obj)}  mtl: {os.path.basename(out_mtl)}",
        f"objects: {len(stats['objects'])} ({stats['objects'][0]})  "
        f"source parts: {len(ALL_PARTS)}",
        f"triangles: {stats['tris']} (budget {budget[0]}..{budget[1]})  "
        f"exported vertices: {stats['verts']}",
        f"bbox game (x right / y up / z forward): "
        f"x {mn[0]:+.4f}..{mx[0]:+.4f}  "
        f"y {mn[1]:+.4f}..{mx[1]:+.4f}  "
        f"z {mn[2]:+.4f}..{mx[2]:+.4f}",
        f"size: {mx[0]-mn[0]:.4f} x {mx[1]-mn[1]:.4f} x {mx[2]-mn[2]:.4f}  "
        f"height {height:.4f} (budget {height_range[0]}..{height_range[1]})",
        f"materials ({len(stats['used_mats'])}): {', '.join(stats['mats'])}",
        "check: PASS (1 object, all triangles, min y 0, u16 safe, "
        "budgets and bounds OK)",
        "",
    ]
    for line in lines:
        print(line)
    REPORT_LINES.extend(lines)
    write_report()
    SUMMARY_LINES.append(
        f"{stem:<16} tris {stats['tris']:>6}  verts {stats['verts']:>6}  "
        f"height {height:.3f}  "
        f"bbox x {mn[0]:+.3f}..{mx[0]:+.3f}  "
        f"y {mn[1]:+.3f}..{mx[1]:+.3f}  "
        f"z {mn[2]:+.3f}..{mx[2]:+.3f}")
    write_report()
    return stats


# ---------------------------------------------------------------------------
# fast Workbench previews
# ---------------------------------------------------------------------------

def look_at(obj, target):
    direction = Vector(target) - obj.location
    obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()


def setup_preview(height):
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.resolution_x = 900
    scene.render.resolution_y = 900
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.film_transparent = False
    shading = scene.display.shading
    shading.light = "STUDIO"
    shading.studio_light = "paint.sl"
    shading.color_type = "MATERIAL"
    shading.show_shadows = True
    shading.show_cavity = True
    shading.cavity_type = "BOTH"
    shading.background_type = "VIEWPORT"
    shading.background_color = (0.020, 0.024, 0.032)
    scene.display.render_aa = "8"

    bpy.ops.mesh.primitive_plane_add(size=max(4.0, height * 4.0),
                                     location=(0, 0, 0))
    floor = bpy.context.object
    floor.name = "preview_floor"
    fm = bpy.data.materials.new("preview_floor")
    fm.diffuse_color = (0.055, 0.060, 0.070, 1.0)
    floor.data.materials.append(fm)
    floor.hide_render = False

    cam_data = bpy.data.cameras.new("rd_creature_preview_camera")
    cam_data.lens = 58.0
    cam = bpy.data.objects.new("rd_creature_preview_camera", cam_data)
    scene.collection.objects.link(cam)
    cam.location = (height * 1.05, -height * 2.25, height * 0.92)
    look_at(cam, (0.0, 0.0, height * 0.46))
    scene.camera = cam
    return cam, floor


def render_preview(stem, height, view, loc, target):
    scene = bpy.context.scene
    cam = scene.camera
    cam.location = loc
    look_at(cam, target)
    scene.render.filepath = os.path.join(
        PREVIEW_DIR, f"{stem}_{view}")
    bpy.ops.render.render(write_still=True)
    print(f"preview: {scene.render.filepath}.png")


def render_previews(stem, height, lod=False):
    try:
        cam, floor = setup_preview(height)
        if lod:
            render_preview(stem, height, "lod",
                           (height * 1.1, -height * 2.25, height * 0.9),
                           (0.0, 0.0, height * 0.46))
            return
        render_preview(stem, height, "hero",
                       (height * 1.05, -height * 2.25, height * 0.92),
                       (0.0, 0.0, height * 0.46))
        render_preview(stem, height, "front",
                       (0.0, -height * 2.55, height * 0.70),
                       (0.0, 0.0, height * 0.46))
    except Exception as exc:  # previews are optional
        print(f"preview skipped for {stem}: {exc}")


# ---------------------------------------------------------------------------
# main
# ---------------------------------------------------------------------------

def main():
    no_render = os.environ.get("RD_CREATURES_NO_RENDER") == "1"
    want_preview = (not no_render and
                    os.environ.get("RD_CREATURES_PREVIEW", "1") != "0")
    wanted = os.environ.get("RD_CREATURES_VARIANTS", "all")
    REPORT_LINES.clear()
    SUMMARY_LINES.clear()

    for base, spec in SPECS.items():
        for lod in (False, True):
            suffix = "lod" if lod else "hd"
            stem = f"{base}_{suffix}"
            if wanted != "all" and stem not in wanted.split(","):
                continue
            bpy.ops.wm.read_factory_settings(use_empty=True)
            defs = MATERIAL_DEFS[base]
            make_materials(defs)
            ALL_PARTS.clear()
            spec["builder"](lod=lod)
            obj = finalize_mesh(stem)
            out_obj, out_mtl = export_model(obj, stem, spec["title"] + " " +
                                            suffix.upper(), defs)
            stats = verify_export(stem, spec, lod, out_obj, out_mtl)
            if want_preview:
                render_previews(stem, stats["mx"][1] - stats["mn"][1],
                                lod=lod)

    SUMMARY_LINES.append("")
    SUMMARY_LINES.append(
        "RD creature build complete: 3 models x HD/LOD, one mesh each.")
    write_report()
    print("\n".join(SUMMARY_LINES))
    print(f"report: {os.path.join(PREVIEW_DIR, 'parts_report.txt')}")
    print("DONE")


if __name__ == "__main__":
    main()
