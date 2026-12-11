#!/usr/bin/env python3
"""Build high-detail TOS Romulan scout and commander models.

Blender convention here:
    +X = model right, -Y = facing direction, +Z = up.
The OBJ is exported with Blender's forward=-Z / up=+Y mapping, which turns
this into the game convention: facing +Z, up +Y, right +X. The origin is at
the feet, centred in X/Y.

Run:
    blender --background --python tools/build_romulan.py
Renders previews into target/romulan_preview and writes
assets/romulan_{scout,commander}_{hd,lod}.obj + .mtl.

The pointed ears are deliberately modelled as separate, clearly readable
leaf-shaped meshes on both LODs; they are never hidden by the hair cap.
"""

import bpy
import bmesh
import math
import os
from mathutils import Vector

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSET_DIR = os.path.join(ROOT, "assets")
PREVIEW_DIR = os.path.join(ROOT, "target", "romulan_preview")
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


# name: (sRGB palette colour, metallic, roughness, emission strength)
MAT_DEFS = {
    "romulan_uniform":      ((48, 55, 38),    0.04, 0.82, 0.0),
    "romulan_uniform_light": ((80, 88, 60),   0.04, 0.78, 0.0),
    "romulan_uniform_dark": ((26, 30, 21),    0.04, 0.86, 0.0),
    "romulan_bronze":       ((154, 112, 54),  0.78, 0.30, 0.0),
    "romulan_bronze_dark":  ((98, 68, 31),    0.68, 0.38, 0.0),
    "romulan_leather":      ((44, 38, 28),    0.02, 0.88, 0.0),
    "romulan_helmet":       ((62, 58, 42),    0.55, 0.42, 0.0),
    "romulan_helmet_light": ((96, 86, 58),    0.50, 0.40, 0.0),
    "romulan_helmet_dark":  ((38, 35, 27),    0.45, 0.50, 0.0),
    "romulan_shadow":       ((38, 30, 27),    0.00, 0.72, 0.0),
    "romulan_skin":         ((148, 123, 98),  0.00, 0.58, 0.0),
    "romulan_skin_dark":    ((112, 90, 70),   0.00, 0.64, 0.0),
    "romulan_hair":         ((24, 18, 14),    0.00, 0.72, 0.0),
    "romulan_hair_light":   ((40, 30, 22),    0.00, 0.70, 0.0),
    "romulan_eye":          ((206, 176, 108), 0.00, 0.24, 0.0),
    "romulan_iris":         ((168, 124, 48),  0.00, 0.28, 0.0),
    "romulan_pupil":        ((10, 8, 6),      0.00, 0.20, 0.0),
    "romulan_lip":          ((132, 94, 78),   0.00, 0.62, 0.0),
    "romulan_cape":         ((48, 54, 38),    0.02, 0.88, 0.0),
    "romulan_cape_trim":    ((146, 104, 48),  0.66, 0.40, 0.0),
    "romulan_energy":       ((96, 255, 128),  0.05, 0.28, 2.2),
}

MATS = {}
MAT_SRGB = {}


def make_materials():
    MATS.clear()
    MAT_SRGB.clear()
    for name, (rgb, metal, rough, emit) in MAT_DEFS.items():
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
        MAT_SRGB[name] = rgb


# ----------------------------------------------------------------------------
# geometry helpers
# ----------------------------------------------------------------------------

ALL_PARTS = []

CURRENT_PART = "torso"


def set_part(name):
    global CURRENT_PART
    CURRENT_PART = name


def tag_part(obj):
    obj["romulan_part"] = CURRENT_PART
    return obj


def assign(obj, mat):
    obj.data.materials.append(MATS[mat])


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
             a0=0.0, a1=TAU, closed=True):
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
                       smooth=smooth, split=split, bevel=bevel)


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
    rings = []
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
        ring = []
        for s in range(sides):
            a = TAU * s / sides
            ring.append(p + n * (math.cos(a) * r) + b * (math.sin(a) * r))
        rings.append(ring)
        verts.extend(ring)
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


def smooth_outline(ctrl, subdivisions=2):
    """Linear subdivision that preserves the sharp tip of an ear."""
    out = []
    for i in range(len(ctrl)):
        a = Vector(ctrl[i])
        b = Vector(ctrl[(i + 1) % len(ctrl)])
        out.append((a.x, a.y))
        for k in range(1, subdivisions):
            p = a.lerp(b, k / subdivisions)
            out.append((p.x, p.y))
    return out


# ----------------------------------------------------------------------------
# ears - the signature feature
# ----------------------------------------------------------------------------

# Outline in (y, z) relative to the ear root. Negative y is toward the face.
# The outline runs up the front edge, over the sharp tip, then down the back.
EAR_CTRL = [
    (0.006, -0.034),   # lobe bottom
    (-0.018, -0.032),  # front lower
    (-0.034, -0.010),  # front mid
    (-0.034, 0.018),   # front upper
    (-0.021, 0.048),   # upper front
    (-0.005, 0.076),   # pre-tip
    (0.014, 0.112),    # sharp tip
    (0.033, 0.076),    # back upper
    (0.045, 0.044),    # back mid
    (0.047, 0.008),    # back lower
    (0.033, -0.022),   # lobe back
]


def add_ear(side, *, lod=False, z=1.640):
    """A large pointed ear angled outward so it reads from the front."""
    scaled = [(y * 0.88, zz * 0.88) for (y, zz) in EAR_CTRL]
    outline = smooth_outline(scaled, 3 if not lod else 1)
    root_x = 0.098
    theta = D(-24)
    ct, st = math.cos(theta), math.sin(theta)
    zs = [p[1] for p in outline]
    z_min, z_max = min(zs), max(zs)

    def ep(dx, y, zz):
        x = root_x + dx * ct - y * st
        yy = dx * st + y * ct
        return (side * x, yy, z + zz)

    verts = []
    for (y, zz) in outline:
        verts.append(ep(-0.002, y, zz))
    for (y, zz) in outline:
        t = (zz - z_min) / max(1e-6, z_max - z_min)
        verts.append(ep(0.010 + 0.008 * t, y * 0.97, zz))
    n = len(outline)
    faces = []
    for i in range(n):
        j = (i + 1) % n
        faces.append((i, j, n + j, n + i))
    faces.append(tuple(reversed(range(n))))
    faces.append(tuple(n + i for i in range(n)))
    obj = create_mesh(f"ear_{'R' if side > 0 else 'L'}", verts, faces,
                      "romulan_skin", bevel=0.0014, bevel_segments=2,
                      smooth=True, split=None)
    if lod:
        return obj

    # smooth recessed inner-ear leaf on the outer face
    concha = []
    for i in range(16):
        a = TAU * i / 16
        concha.append(ep(0.016, 0.004 + 0.017 * math.cos(a),
                         0.026 + 0.026 * math.sin(a)))
    create_mesh(f"ear_concha_{'R' if side > 0 else 'L'}", concha,
                [tuple(range(16))], "romulan_skin_dark",
                solidify=0.0006, smooth=True, split=None)

    # raised helix around the whole ear
    rim = []
    for (y, zz) in outline:
        t = (zz - z_min) / max(1e-6, z_max - z_min)
        rim.append(ep(0.015 + 0.008 * t, y * 0.97, zz))
    add_tube(f"ear_rim_{'R' if side > 0 else 'L'}", rim, 0.0012,
             "romulan_skin", sides=6, closed=True)
    add_sphere(f"ear_tragus_{'R' if side > 0 else 'L'}",
               ep(0.016, -0.008, -0.010),
               (0.004, 0.005, 0.007), "romulan_skin",
               segments=10, rings=6)
    return obj


# ----------------------------------------------------------------------------
# head and face
# ----------------------------------------------------------------------------

def smoothstep(a, b, x):
    if a == b:
        return 0.0 if x < a else 1.0
    t = max(0.0, min(1.0, (x - a) / (b - a)))
    return t * t * (3.0 - 2.0 * t)


HEAD_CENTER = Vector((0.0, 0.004, 1.660))
HEAD_RX, HEAD_RY, HEAD_RZ = 0.090, 0.104, 0.132


def add_head_shell(lod=False):
    seg = 20 if lod else 40
    rings = 12 if lod else 24
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=rings,
                                         radius=1.0)
    obj = bpy.context.object
    obj.name = "head_shell"
    assign(obj, "romulan_skin")
    ALL_PARTS.append(tag_part(obj))
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

    for v in obj.data.vertices:
        d = v.co.copy()
        x = d.x * HEAD_RX
        y = d.y * HEAD_RY
        z = d.z * HEAD_RZ
        wz = HEAD_CENTER.z + z
        if wz < 1.625:
            f = 0.56 + 0.44 * smoothstep(1.520, 1.625, wz)
            x *= f
            y *= 0.94 + 0.06 * smoothstep(1.520, 1.625, wz)
        chin = smoothstep(1.612, 1.548, wz) * max(0.0, -d.y)
        y -= 0.026 * chin
        for sx in (-1.0, 1.0):
            c = Vector((sx * 0.054, -0.062, 1.640))
            p = Vector((x, y, wz))
            bump = 0.009 * math.exp(-((p - c).length / 0.038) ** 2)
            x += sx * bump * 0.75
            y -= bump * 0.45
        if d.y < 0.0:
            brow = 0.0070 * math.exp(-((wz - 1.700) / 0.021) ** 2) \
                * math.exp(-(x / 0.070) ** 2)
            y -= brow
            for sx in (-1.0, 1.0):
                socket = 0.0055 * math.exp(
                    -((x - sx * 0.037) / 0.023) ** 2
                    - ((wz - 1.663) / 0.015) ** 2)
                y += socket
            if wz > 1.700:
                y += 0.0035 * smoothstep(1.700, 1.770, wz)
        for sx in (-1.0, 1.0):
            temple = 0.0035 * math.exp(
                -((x - sx * 0.084) / 0.020) ** 2
                - ((wz - 1.708) / 0.030) ** 2)
            x -= sx * temple
        v.co = Vector((x, y, wz))

    finish(obj, subsurf=0 if lod else 1, smooth=True, split=None)
    obj.select_set(False)
    return obj


def add_almond(name, cx, cz, rx, rz, y, mat, *, rot_y=0.0,
               thickness=0.0015, dome=0.0015, segments=20):
    ca, sa = math.cos(rot_y), math.sin(rot_y)
    verts = []
    for i in range(segments):
        t = TAU * i / segments
        x = rx * math.cos(t)
        z = rz * math.sin(t)
        xr = x * ca + z * sa
        zr = -x * sa + z * ca
        verts.append((cx + xr, y, cz + zr))
    verts.append((cx, y - dome, cz))
    faces = []
    for i in range(segments):
        j = (i + 1) % segments
        faces.append((segments, i, j))
    return create_mesh(name, verts, faces, mat, solidify=thickness,
                       smooth=True, split=None)


def add_eye(side, lod=False):
    ex = side * 0.037
    rot = side * D(-6)
    add_almond("eye_shadow", ex, 1.664, 0.025, 0.0120, -0.0988,
               "romulan_shadow", rot_y=rot, thickness=0.0010,
               segments=16 if lod else 24)
    add_almond("eye_white", ex, 1.664, 0.0190, 0.0082, -0.1010,
               "romulan_eye", rot_y=rot, thickness=0.0012,
               segments=16 if lod else 24)
    add_almond("eye_iris", ex, 1.664, 0.0080, 0.0080, -0.1024,
               "romulan_iris", rot_y=rot, thickness=0.0010,
               segments=12 if lod else 18)
    add_almond("eye_pupil", ex, 1.664, 0.0034, 0.0044, -0.1032,
               "romulan_pupil", rot_y=rot, thickness=0.0008,
               segments=10 if lod else 14)


def add_nose(lod=False):
    rings = [
        (0.0, -0.0990, 1.676, 0.0068, 0.0045),
        (0.0, -0.1035, 1.658, 0.0090, 0.0065),
        (0.0, -0.1080, 1.640, 0.0120, 0.0085),
        (0.0, -0.1095, 1.627, 0.0150, 0.0095),
        (0.0, -0.1040, 1.620, 0.0125, 0.0060),
    ]
    add_loft("nose", rings, "romulan_skin", segments=8 if lod else 16,
             subsurf=0 if lod else 1, close_bottom=True, close_top=True)
    if lod:
        return
    for side in (-1, 1):
        add_sphere("nose_wing", (side * 0.014, -0.1045, 1.622),
                   (0.0068, 0.0062, 0.0052), "romulan_skin",
                   segments=12, rings=7)
        add_sphere("nostril", (side * 0.0115, -0.1090, 1.618),
                   (0.0024, 0.0020, 0.0022), "romulan_pupil",
                   segments=8, rings=5)


def add_mouth(lod=False):
    add_box("mouth_line", (0.0, -0.0910, 1.5735), (0.046, 0.0022, 0.0018),
            "romulan_pupil", bevel=0.0005, split=None)
    if lod:
        return
    add_sphere("lower_lip", (0.0, -0.0912, 1.5680),
               (0.026, 0.0038, 0.0032), "romulan_skin_dark",
               segments=18, rings=7)


def add_eyebrows(lod=False):
    for side in (-1, 1):
        add_cone_between("eyebrow",
                         (side * 0.016, -0.0995, 1.6880),
                         (side * 0.052, -0.0910, 1.7020),
                         0.0032, 0.0012, "romulan_hair",
                         segments=6 if lod else 10)


def add_helmet_details(lod=False):
    if lod:
        return
    for side in (-1, 1):
        seam = [(side * 0.086, -0.058, 1.714),
                (side * 0.096, -0.012, 1.736),
                (side * 0.089, 0.042, 1.731),
                (side * 0.062, 0.088, 1.702),
                (side * 0.032, 0.108, 1.662)]
        add_tube("helmet_seam", seam, 0.0024, "romulan_bronze_dark",
                 sides=6)
        for k in (0, 2, 4):
            add_sphere("helmet_rivet", seam[k], (0.0038, 0.0038, 0.0038),
                       "romulan_bronze", segments=8, rings=5)
        add_box("ear_base_plate", (side * 0.101, 0.0, 1.642),
                (0.006, 0.030, 0.050), "romulan_bronze_dark",
                rot=(0.0, 0.0, side * D(-24)), bevel=0.002, split=None)
    for i in range(3):
        add_box("helmet_vent", (0.0, 0.109, 1.600 + i * 0.020),
                (0.048, 0.004, 0.006), "romulan_helmet_dark",
                bevel=0.001, split=None)
    # a small bronze plate under the crest at the back
    add_box("helmet_back_plate", (0.0, 0.104, 1.680),
            (0.060, 0.008, 0.032), "romulan_bronze_dark",
            bevel=0.003, split=None)


def build_head(lod=False, commander=False):
    set_part("torso")
    add_cone_between("neck", (0.0, 0.004, 1.468), (0.0, 0.004, 1.552),
                     0.056, 0.049, "romulan_skin_dark",
                     segments=10 if lod else 20)
    set_part("head")
    add_head_shell(lod=lod)
    for side in (-1, 1):
        add_eye(side, lod=lod)
        add_ear(side, lod=lod)
    add_nose(lod=lod)
    add_mouth(lod=lod)
    add_eyebrows(lod=lod)
    add_helmet(lod=lod, commander=commander)
    if not lod:
        liners = [o for o in ALL_PARTS if o.name.startswith("helmet_liner")]
        assert len(liners) == 2, f"expected 2 helmet liners, got {len(liners)}"


def add_helmet_crest(lod=False):
    cols = 5 if lod else 11
    rows = []
    for r in range(2):
        row = []
        for c in range(cols):
            t = c / (cols - 1)
            y = -0.100 + 0.245 * t
            z = 1.724 + 0.100 * math.sin(math.pi * t) - 0.030 * t
            if r == 1:
                z += 0.030 * (0.35 + 0.65 * math.sin(math.pi * t))
            row.append((0.0, y, z))
        rows.append(row)
    add_grid("helmet_crest", rows, "romulan_helmet",
             thickness=0.012, subsurf=0 if lod else 1)
    if lod:
        return
    top = [(0.0, rows[1][c][1], rows[1][c][2] - 0.001)
           for c in range(cols)]
    add_tube("crest_trim", top, 0.0032, "romulan_bronze", sides=6)


def add_helmet(lod=False, commander=False):
    seg = 20 if lod else 40
    rings = 12 if lod else 24
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=rings,
                                         radius=1.0,
                                         location=(0.0, 0.006, 1.665))
    obj = bpy.context.object
    obj.name = "helmet_shell"
    obj.scale = (0.100, 0.108, 0.138)
    assign(obj, "romulan_helmet")
    ALL_PARTS.append(tag_part(obj))
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

    bm = bmesh.new()
    bm.from_mesh(obj.data)
    doomed = []
    for f in bm.faces:
        c = f.calc_center_median()
        # open the face, keep the side/cheek panels and the back
        if c.z < 1.716 and c.y < -0.020 and abs(c.x) < 0.076:
            doomed.append(f)
        elif c.z < 1.535:
            doomed.append(f)
    bmesh.ops.delete(bm, geom=doomed, context="FACES")
    bm.to_mesh(obj.data)
    bm.free()
    finish(obj, solidify=0.008 if not lod else 0.005, smooth=True,
           split=None)
    obj.select_set(False)

    if not lod:
        for side in (-1, 1):
            liner = [(side * 0.078, -0.030, 1.540),
                     (side * 0.080, -0.045, 1.580),
                     (side * 0.080, -0.058, 1.630),
                     (side * 0.078, -0.068, 1.680),
                     (side * 0.076, -0.074, 1.716)]
            add_tube("helmet_liner", liner, 0.0060,
                     "romulan_helmet_dark", sides=8)
        add_tube("helmet_bottom_trim",
                 [(0.100 * math.sin(D(70) + D(220) * i / 16.0),
                   0.006 - 0.108 * math.cos(D(70) + D(220) * i / 16.0),
                   1.536) for i in range(17)],
                 0.0045, "romulan_bronze_dark", sides=6)


    band = []
    for i in range(15):
        phi = -1.02 + 2.04 * i / 14.0
        band.append((0.100 * math.sin(phi),
                     -0.108 * math.cos(phi) + 0.006,
                     1.716))
    add_tube("helmet_band", band, 0.0070, "romulan_bronze",
             sides=8, radii=[0.0045] + [0.0070] * 13 + [0.0045])
    if commander:
        add_sphere("helmet_gem", (0.0, -0.1140, 1.7200),
                   (0.012, 0.005, 0.014), "romulan_energy",
                   segments=10, rings=6)
    add_helmet_crest(lod=lod)
    add_helmet_details(lod=lod)


# ----------------------------------------------------------------------------
# torso and uniform
# ----------------------------------------------------------------------------

TORSO_RINGS = [
    (0.0, 0.006, 0.940, 0.150, 0.106),
    (0.0, 0.002, 1.000, 0.160, 0.112),
    (0.0, 0.000, 1.060, 0.155, 0.108),
    (0.0, 0.000, 1.160, 0.176, 0.116),
    (0.0, -0.004, 1.280, 0.214, 0.130),
    (0.0, -0.005, 1.380, 0.235, 0.136),
    (0.0, 0.000, 1.440, 0.226, 0.131),
    (0.0, 0.005, 1.490, 0.150, 0.106),
    (0.0, 0.006, 1.522, 0.086, 0.080),
]


def torso_ring(z):
    """Interpolate the torso ellipse at height z."""
    rings = TORSO_RINGS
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
            rx = a[3] + (b[3] - a[3]) * t
            ry = a[4] + (b[4] - a[4]) * t
            cy = a[1] + (b[1] - a[1]) * t
            return rx, ry, cy
    return 0.2, 0.13, 0.0


def add_curved_panel(name, zs, angles, mat, *, offset=0.006,
                     thickness=0.007, subsurf=0, bevel=0.0):
    rows = []
    for z in zs:
        rx, ry, cy = torso_ring(z)
        row = []
        for a in angles:
            row.append(((rx + offset) * math.sin(a),
                        cy - (ry + offset) * math.cos(a), z))
        rows.append(row)
    return add_grid(name, rows, mat, thickness=thickness, subsurf=subsurf,
                    bevel=bevel)


def add_rib(name, z, half_angle, height, mat, *, offset=0.013,
            thickness=0.005):
    angles = [-half_angle + 2.0 * half_angle * i / 8.0 for i in range(9)]
    return add_curved_panel(name, [z - height * 0.5, z + height * 0.5],
                            angles, mat, offset=offset,
                            thickness=thickness, bevel=0.0015)


def build_torso(lod=False, commander=False):
    seg = 16 if lod else 32
    set_part("torso")
    add_loft("torso", TORSO_RINGS, "romulan_uniform", segments=seg,
             subsurf=0 if lod else 2, close_bottom=True, close_top=True)

    # pelvis under the skirt
    set_part("pelvis")
    add_sphere("pelvis", (0.0, 0.004, 0.938), (0.148, 0.108, 0.095),
               "romulan_uniform", segments=12 if lod else 20,
               rings=6 if lod else 10)

    if lod:
        # belt, collar, shoulder pads, skirt and a hint of the chest panel
        set_part("pelvis")
        add_torus("belt", (0.0, 0.0, 1.038), 0.166, 0.020,
                  "romulan_leather", scale=(1.0, 0.72, 1.0),
                  major_segments=20, minor_segments=6)
        add_box("buckle", (0.0, -0.132, 1.038), (0.070, 0.025, 0.050),
                "romulan_bronze", bevel=0.004, split=None)
        set_part("torso")
        add_loft("collar",
                 [(0.0, 0.005, 1.468, 0.086, 0.076),
                  (0.0, 0.005, 1.548, 0.100, 0.088)],
                 "romulan_uniform_dark", segments=12, closed=True,
                 close_bottom=False, close_top=False)
        for side in (-1, 1):
            add_sphere("pauldron", (side * 0.245, 0.0, 1.435),
                       (0.135, 0.120, 0.070), "romulan_uniform",
                       segments=10, rings=6)
            add_box("pauldron_trim", (side * 0.245, 0.0, 1.402),
                    (0.220, 0.190, 0.020), "romulan_bronze_dark",
                    bevel=0.003, split=None)
        set_part("pelvis")
        add_loft("skirt",
                 [(0.0, 0.004, 1.020, 0.170, 0.120),
                  (0.0, 0.010, 0.930, 0.190, 0.140),
                  (0.0, 0.016, 0.840, 0.205, 0.155)],
                 "romulan_uniform_dark", segments=16, closed=False,
                 a0=0.16, a1=TAU - 0.16, close_bottom=False, close_top=False)
        set_part("torso")
        add_curved_panel("chest_panel", [1.12, 1.26, 1.40, 1.46],
                         [D(-42) + D(84) * i / 6.0 for i in range(7)],
                         "romulan_uniform_dark", offset=0.004,
                         thickness=0.006)
        return

    # ---------------------------------------------------------------- belt
    set_part("pelvis")
    add_torus("belt", (0.0, 0.0, 1.038), 0.166, 0.020,
              "romulan_leather", scale=(1.0, 0.72, 1.0),
              major_segments=32, minor_segments=10)
    add_torus("belt_upper", (0.0, 0.0, 1.066), 0.160, 0.0055,
              "romulan_bronze_dark", scale=(1.0, 0.72, 1.0),
              major_segments=32, minor_segments=6)
    add_torus("belt_lower", (0.0, 0.0, 1.012), 0.164, 0.0055,
              "romulan_bronze_dark", scale=(1.0, 0.72, 1.0),
              major_segments=32, minor_segments=6)
    add_box("buckle_frame", (0.0, -0.133, 1.038), (0.064, 0.022, 0.048),
            "romulan_bronze", bevel=0.005, split=None)
    add_box("buckle_inner", (0.0, -0.146, 1.038), (0.040, 0.008, 0.028),
            "romulan_uniform_dark", bevel=0.003, split=None)
    add_sphere("buckle_gem", (0.0, -0.151, 1.038), (0.008, 0.003, 0.011),
               "romulan_energy", segments=12, rings=6)
    for side in (-1, 1):
        add_box("pouch", (side * 0.160, -0.055, 0.998),
                (0.062, 0.050, 0.086), "romulan_leather",
                rot=(0.0, 0.0, side * D(8)), bevel=0.006, split=None)
        add_box("pouch_clasp", (side * 0.160, -0.084, 1.028),
                (0.030, 0.012, 0.018), "romulan_bronze",
                bevel=0.002, split=None)

    # ------------------------------------------------------------- collar
    set_part("torso")
    add_loft("collar",
             [(0.0, 0.004, 1.466, 0.082, 0.074),
              (0.0, 0.004, 1.510, 0.092, 0.082),
              (0.0, 0.004, 1.548, 0.104, 0.090)],
             "romulan_uniform_dark", segments=32, closed=True,
             close_bottom=False, close_top=False)
    add_torus("collar_trim", (0.0, 0.004, 1.548), 0.104, 0.005,
              "romulan_bronze", scale=(1.0, 0.865, 1.0),
              major_segments=32, minor_segments=6)

    # ------------------------------------------------------- chest panel
    angles = [D(-48) + D(96) * i / 10.0 for i in range(11)]
    add_curved_panel("chest_panel", [1.10, 1.18, 1.26, 1.34, 1.42, 1.47],
                     angles, "romulan_uniform_dark", offset=0.006,
                     thickness=0.008, subsurf=1)
    add_curved_panel("chest_stripe", [1.10, 1.20, 1.30, 1.40, 1.46],
                     [D(-2.5), D(0), D(2.5)], "romulan_uniform_light",
                     offset=0.012, thickness=0.005)
    for z in (1.17, 1.25, 1.33, 1.41):
        add_rib("chest_rib", z, D(44), 0.008, "romulan_bronze_dark",
                offset=0.012, thickness=0.0035)
    add_rib("collar_bone", 1.445, D(52), 0.010, "romulan_bronze",
            offset=0.011, thickness=0.004)

    # chest insignia: stylised bird-of-prey in bronze
    ex, ey, ez = -0.090, -0.140, 1.372
    add_sphere("insignia_body", (ex, ey, ez), (0.020, 0.006, 0.024),
               "romulan_bronze", segments=12, rings=6)
    for side in (-1, 1):
        add_box("insignia_wing", (ex + side * 0.030, ey - 0.002, ez + 0.006),
                (0.040, 0.006, 0.010), "romulan_bronze",
                rot=(0.0, side * D(-22), 0.0), bevel=0.0015, split=None)
    add_sphere("insignia_gem", (ex, ey - 0.007, ez), (0.007, 0.003, 0.010),
               "romulan_energy", segments=10, rings=5)

    # ---------------------------------------------------- shoulder plates
    for side in (-1, 1):
        for layer, (cx, cz, rx, ry, rz) in enumerate([
            (0.236, 1.438, 0.110, 0.102, 0.060),
            (0.250, 1.407, 0.091, 0.086, 0.048),
            (0.262, 1.382, 0.072, 0.070, 0.038),
        ]):
            bpy.ops.mesh.primitive_uv_sphere_add(segments=24, ring_count=12,
                                                 radius=1.0,
                                                 location=(side * cx, 0.0, cz))
            obj = bpy.context.object
            obj.name = "pauldron"
            obj.scale = (rx, ry, rz)
            assign(obj, "romulan_uniform" if layer == 0 else "romulan_uniform_light")
            ALL_PARTS.append(tag_part(obj))
            bpy.context.view_layer.objects.active = obj
            obj.select_set(True)
            bpy.ops.object.transform_apply(location=True, rotation=True,
                                           scale=True)
            bm = bmesh.new()
            bm.from_mesh(obj.data)
            doomed = [f for f in bm.faces
                      if f.calc_center_median().z < cz - rz * 0.18]
            bmesh.ops.delete(bm, geom=doomed, context="FACES")
            bm.to_mesh(obj.data)
            bm.free()
            finish(obj, solidify=0.008, smooth=True, split=None)
            obj.select_set(False)
            add_torus("pauldron_trim", (side * cx, 0.0, cz - rz * 0.18),
                      1.0, 0.006, "romulan_bronze_dark",
                      scale=(rx, ry, 1.0), major_segments=24,
                      minor_segments=6)
            for k in (-1, 0, 1):
                a = k * 0.55
                add_sphere("rivet",
                           (side * cx + rx * 0.80 * math.sin(a),
                            -ry * 0.80 * math.cos(a), cz + rz * 0.55),
                           (0.007, 0.007, 0.007), "romulan_bronze",
                           segments=8, rings=5)

    # -------------------------------------------------------- tunic skirt
    set_part("pelvis")
    add_loft("skirt",
             [(0.0, 0.004, 1.020, 0.170, 0.120),
              (0.0, 0.008, 0.960, 0.182, 0.132),
              (0.0, 0.012, 0.900, 0.194, 0.144),
              (0.0, 0.016, 0.840, 0.204, 0.154),
              (0.0, 0.020, 0.790, 0.210, 0.160)],
             "romulan_uniform_dark", segments=32, closed=False,
             a0=0.17, a1=TAU - 0.17, close_bottom=False, close_top=False,
             subsurf=1)
    # bronze hem and slit trim
    hem = []
    for i in range(25):
        a = 0.17 + (TAU - 0.34) * i / 24.0
        hem.append((0.210 * math.sin(a), 0.020 - 0.160 * math.cos(a), 0.790))
    add_tube("skirt_hem", hem, 0.006, "romulan_bronze_dark", sides=6)
    for side in (-1, 1):
        a = 0.17 if side > 0 else TAU - 0.17
        edge = [(0.170 * math.sin(a), 0.004 - 0.120 * math.cos(a), 1.020),
                (0.194 * math.sin(a), 0.012 - 0.144 * math.cos(a), 0.900),
                (0.210 * math.sin(a), 0.020 - 0.160 * math.cos(a), 0.790)]
        add_tube("skirt_edge", edge, 0.005, "romulan_bronze_dark", sides=6)

    if commander:
        # shoulder mantle over the cape attachment
        set_part("torso")
        add_loft("mantle",
                 [(0.0, 0.006, 1.470, 0.150, 0.118),
                  (0.0, 0.010, 1.420, 0.245, 0.160),
                  (0.0, 0.014, 1.360, 0.285, 0.180)],
                 "romulan_cape", segments=32, closed=True,
                 close_bottom=False, close_top=False, subsurf=1)
        add_torus("mantle_trim", (0.0, 0.014, 1.360), 1.0, 0.007,
                  "romulan_cape_trim", scale=(0.285, 0.180, 1.0),
                  major_segments=32, minor_segments=6)


# ----------------------------------------------------------------------------
# arms and hands
# ----------------------------------------------------------------------------

def add_finger(name, base, mid, tip, r0, r1, mat):
    add_cone_between(name + "_a", base, mid, r0, r0 * 0.92, mat,
                     segments=8)
    add_cone_between(name + "_b", mid, tip, r0 * 0.90, r1, mat,
                     segments=8)
    add_sphere(name + "_knuckle", mid, (r0 * 0.95, r0 * 0.95, r0 * 0.95),
               mat, segments=8, rings=5)


def build_arms(lod=False, commander=False):
    seg = 10 if lod else 20
    # --------------------------------------------------------- left arm
    l_sh = (-0.240, 0.0, 1.425)
    l_el = (-0.300, -0.010, 1.220)
    l_wr = (-0.298, -0.050, 1.020)
    set_part("arm_l_upper")
    add_sphere("l_shoulder", l_sh, (0.073, 0.073, 0.073),
               "romulan_uniform", segments=seg, rings=seg // 2)
    add_cone_between("l_upper", l_sh, l_el, 0.069, 0.055,
                     "romulan_uniform", segments=seg)
    set_part("arm_l_fore")
    add_sphere("l_elbow", l_el, (0.056, 0.056, 0.056),
               "romulan_uniform_dark", segments=seg, rings=seg // 2)
    add_cone_between("l_fore", l_el, l_wr, 0.054, 0.044,
                     "romulan_uniform", segments=seg)
    set_part("arm_l_upper")
    add_torus("l_band", (-0.281, -0.004, 1.330), 0.070, 0.008,
              "romulan_bronze_dark", rot=(D(6), 0.0, D(-8)),
              major_segments=16, minor_segments=6)
    set_part("arm_l_fore")
    add_loft("l_cuff",
             [(-0.298, -0.050, 1.000, 0.050, 0.050),
              (-0.298, -0.050, 1.030, 0.060, 0.060)],
             "romulan_uniform_light", segments=seg, closed=True,
             close_bottom=False, close_top=False)
    add_torus("l_cuff_trim", (-0.298, -0.050, 1.000), 0.050, 0.005,
              "romulan_bronze", major_segments=16, minor_segments=5)

    # left hand, relaxed with visible fingers
    palm = (-0.298, -0.060, 0.978)
    add_sphere("l_palm", palm, (0.043, 0.028, 0.055),
               "romulan_skin", segments=seg, rings=seg // 2,
               rot=(D(-8), 0.0, 0.0))
    if lod:
        add_box("l_fingers", (-0.298, -0.068, 0.930),
                (0.070, 0.032, 0.055), "romulan_skin",
                bevel=0.010, split=None)
    else:
        for i in range(4):
            x = -0.298 + (i - 1.5) * 0.021
            base = (x, -0.062, 0.948)
            mid = (x, -0.070, 0.912)
            tip = (x, -0.082, 0.890)
            add_finger("l_finger", base, mid, tip, 0.0095, 0.0065,
                       "romulan_skin")
        add_finger("l_thumb", (-0.260, -0.058, 0.985),
                   (-0.250, -0.078, 0.960),
                   (-0.252, -0.090, 0.938), 0.011, 0.0075,
                   "romulan_skin")

    # -------------------------------------------------------- right arm
    r_sh = (0.240, 0.0, 1.425)
    r_el = (0.300, -0.060, 1.230)
    r_wr = (0.300, -0.200, 1.130)
    set_part("arm_r_upper")
    add_sphere("r_shoulder", r_sh, (0.073, 0.073, 0.073),
               "romulan_uniform", segments=seg, rings=seg // 2)
    add_cone_between("r_upper", r_sh, r_el, 0.069, 0.055,
                     "romulan_uniform", segments=seg)
    set_part("arm_r_fore")
    add_sphere("r_elbow", r_el, (0.056, 0.056, 0.056),
               "romulan_uniform_dark", segments=seg, rings=seg // 2)
    add_cone_between("r_fore", r_el, r_wr, 0.054, 0.044,
                     "romulan_uniform", segments=seg)
    set_part("arm_r_upper")
    add_torus("r_band", (0.283, -0.036, 1.330), 0.070, 0.008,
              "romulan_bronze_dark", rot=(D(-8), 0.0, D(8)),
              major_segments=16, minor_segments=6)
    set_part("arm_r_fore")
    add_loft("r_cuff",
             [(0.300, -0.200, 1.110, 0.050, 0.050),
              (0.300, -0.200, 1.145, 0.060, 0.060)],
             "romulan_uniform_light", segments=seg, closed=True,
             close_bottom=False, close_top=False)
    add_torus("r_cuff_trim", (0.300, -0.200, 1.110), 0.050, 0.005,
              "romulan_bronze", major_segments=16, minor_segments=5)

    # right hand gripping the disruptor
    set_part("gun_r")
    add_sphere("r_palm", (0.300, -0.240, 1.100), (0.045, 0.052, 0.048),
               "romulan_skin", segments=seg, rings=seg // 2,
               rot=(D(-20), 0.0, 0.0))
    if lod:
        add_box("r_fingers", (0.300, -0.275, 1.075),
                (0.070, 0.055, 0.060), "romulan_skin",
                bevel=0.010, split=None)
    else:
        for i in range(4):
            x = 0.300 + (i - 1.5) * 0.019
            base = (x, -0.266, 1.092)
            mid = (x, -0.282, 1.070)
            tip = (x, -0.276, 1.048)
            add_finger("r_finger", base, mid, tip, 0.0090, 0.0062,
                       "romulan_skin")
        add_finger("r_thumb", (0.265, -0.240, 1.100),
                   (0.260, -0.262, 1.082),
                   (0.268, -0.272, 1.060), 0.011, 0.0075,
                   "romulan_skin")

    if commander:
        # bronze braid loops on the left shoulder (rides with the torso)
        set_part("torso")
        for k in range(3):
            add_torus("braid", (-0.245, -0.020 + k * 0.018, 1.410),
                      0.055, 0.0045, "romulan_cape_trim",
                      rot=(D(90), 0.0, D(12)), major_segments=14,
                      minor_segments=5)


# ----------------------------------------------------------------------------
# legs and boots
# ----------------------------------------------------------------------------

def build_legs(lod=False, commander=False):
    seg = 10 if lod else 20
    for side in (-1, 1):
        upper_part = "leg_l_upper" if side < 0 else "leg_r_upper"
        lower_part = "leg_l_lower" if side < 0 else "leg_r_lower"
        hip = (side * 0.120, 0.0, 0.930)
        knee = (side * 0.130, -0.008, 0.550)
        ankle = (side * 0.130, 0.004, 0.150)
        set_part(upper_part)
        add_sphere("hip", hip, (0.100, 0.100, 0.090),
                   "romulan_uniform", segments=seg, rings=seg // 2)
        add_cone_between("thigh", hip, knee, 0.098, 0.074,
                         "romulan_uniform", segments=seg)
        set_part(lower_part)
        add_sphere("knee", knee, (0.076, 0.076, 0.072),
                   "romulan_uniform_dark", segments=seg, rings=seg // 2)
        add_cone_between("calf", knee, ankle, 0.074, 0.054,
                         "romulan_uniform", segments=seg)
        add_box("knee_guard", (side * 0.130, -0.076, 0.548),
                (0.098, 0.045, 0.125), "romulan_uniform_dark",
                rot=(D(6), 0.0, 0.0), bevel=0.010, split=None)
        add_box("knee_trim", (side * 0.130, -0.100, 0.600),
                (0.078, 0.010, 0.018), "romulan_bronze",
                bevel=0.002, split=None)

        # boot
        add_box("sole", (side * 0.130, -0.045, 0.026),
                (0.162, 0.300, 0.052), "romulan_leather",
                bevel=0.016, bevel_segments=3, split=None)
        add_loft("boot",
                 [(side * 0.130, -0.035, 0.045, 0.078, 0.138),
                  (side * 0.130, -0.025, 0.110, 0.076, 0.118),
                  (side * 0.130, -0.015, 0.185, 0.072, 0.094),
                  (side * 0.130, -0.008, 0.255, 0.066, 0.078)],
                 "romulan_leather", segments=seg, subsurf=0 if lod else 1,
                 close_bottom=True, close_top=False)
        add_box("toe_cap", (side * 0.130, -0.175, 0.060),
                (0.130, 0.075, 0.075), "romulan_bronze_dark",
                bevel=0.012, split=None)
        add_torus("ankle_strap", (side * 0.130, -0.015, 0.190),
                  0.068, 0.010, "romulan_bronze",
                  scale=(1.0, 1.35, 1.0), major_segments=16,
                  minor_segments=6)
        add_loft("boot_cuff",
                 [(side * 0.130, -0.008, 0.245, 0.065, 0.082),
                  (side * 0.130, -0.005, 0.285, 0.078, 0.095)],
                 "romulan_uniform_light", segments=seg, closed=True,
                 close_bottom=False, close_top=False)
        add_torus("boot_cuff_trim", (side * 0.130, -0.005, 0.285),
                  0.078, 0.005, "romulan_bronze",
                  scale=(1.0, 1.22, 1.0), major_segments=16,
                  minor_segments=5)
        if not lod:
            add_box("shin_plate", (side * 0.130, -0.086, 0.220),
                    (0.095, 0.030, 0.105), "romulan_uniform_dark",
                    rot=(D(-6), 0.0, 0.0), bevel=0.008, split=None)
            add_box("shin_trim", (side * 0.130, -0.102, 0.260),
                    (0.070, 0.008, 0.012), "romulan_bronze",
                    bevel=0.002, split=None)
        if commander:
            set_part(upper_part)
            add_box("thigh_plate", (side * 0.205, -0.010, 0.760),
                    (0.045, 0.105, 0.185), "romulan_bronze_dark",
                    rot=(0.0, side * D(-8), 0.0), bevel=0.010,
                    split=None)
            add_box("thigh_tassel", (side * 0.215, 0.012, 0.665),
                    (0.030, 0.060, 0.090), "romulan_cape_trim",
                    bevel=0.008, split=None)


# ----------------------------------------------------------------------------
# disruptor pistol
# ----------------------------------------------------------------------------

def build_disruptor(lod=False):
    set_part("gun_r")
    cx, cy, cz = 0.300, -0.365, 1.125
    if lod:
        add_box("gun_body", (cx, cy, cz), (0.055, 0.215, 0.072),
                "romulan_uniform_dark", bevel=0.008, split=None)
        add_box("gun_grip", (cx, cy + 0.060, cz - 0.060),
                (0.045, 0.060, 0.120), "romulan_leather",
                rot=(D(-18), 0.0, 0.0), bevel=0.006, split=None)
        add_cone_between("gun_barrel", (cx, cy - 0.105, cz + 0.012),
                         (cx, cy - 0.205, cz + 0.012), 0.020, 0.016,
                         "romulan_bronze_dark", segments=8)
        add_sphere("gun_emitter", (cx, cy - 0.210, cz + 0.012),
                   (0.015, 0.015, 0.015), "romulan_energy",
                   segments=8, rings=5)
        return

    add_box("gun_body", (cx, cy, cz), (0.058, 0.225, 0.074),
            "romulan_uniform_dark", bevel=0.006, split=None)
    add_box("gun_top", (cx, cy - 0.015, cz + 0.050),
            (0.046, 0.170, 0.030), "romulan_uniform",
            bevel=0.005, split=None)
    add_box("gun_spine", (cx, cy - 0.005, cz + 0.068),
            (0.020, 0.150, 0.010), "romulan_bronze_dark",
            bevel=0.002, split=None)
    for k in range(3):
        add_box("gun_fin", (cx, cy - 0.035 - k * 0.048, cz + 0.082),
                (0.010, 0.030, 0.030), "romulan_bronze",
                rot=(D(12), 0.0, 0.0), bevel=0.002, split=None)
    add_box("gun_grip", (cx, cy + 0.070, cz - 0.058),
            (0.044, 0.062, 0.125), "romulan_leather",
            rot=(D(-18), 0.0, 0.0), bevel=0.006, split=None)
    add_box("gun_grip_band", (cx, cy + 0.058, cz - 0.040),
            (0.050, 0.020, 0.018), "romulan_bronze_dark",
            rot=(D(-18), 0.0, 0.0), bevel=0.002, split=None)
    add_torus("gun_guard", (cx, cy + 0.028, cz - 0.040), 0.045, 0.005,
              "romulan_bronze_dark", rot=(D(90), 0.0, 0.0),
              scale=(1.0, 1.0, 0.55), major_segments=16, minor_segments=5)
    add_cone_between("gun_barrel", (cx, cy - 0.110, cz + 0.012),
                     (cx, cy - 0.205, cz + 0.012), 0.022, 0.017,
                     "romulan_bronze_dark", segments=14)
    add_cone_between("gun_muzzle", (cx, cy - 0.200, cz + 0.012),
                     (cx, cy - 0.225, cz + 0.012), 0.018, 0.030,
                     "romulan_bronze", segments=14)
    add_sphere("gun_emitter", (cx, cy - 0.230, cz + 0.012),
               (0.017, 0.014, 0.017), "romulan_energy",
               segments=12, rings=6)
    add_box("gun_sight", (cx, cy - 0.090, cz + 0.090),
            (0.014, 0.020, 0.016), "romulan_bronze",
            bevel=0.002, split=None)
    add_box("gun_cell", (cx - 0.032, cy + 0.020, cz + 0.004),
            (0.008, 0.075, 0.030), "romulan_energy",
            bevel=0.002, split=None)
    add_box("gun_trigger", (cx, cy + 0.030, cz - 0.032),
            (0.010, 0.018, 0.028), "romulan_bronze_dark",
            rot=(D(-18), 0.0, 0.0), bevel=0.002, split=None)


# ----------------------------------------------------------------------------
# commander cape
# ----------------------------------------------------------------------------

def build_cape(lod=False):
    rows = []
    nr = 6 if lod else 13
    nc = 9 if lod else 17
    for r in range(nr):
        t = r / (nr - 1)
        z = 1.455 - 1.135 * t
        half = 0.245 + 0.115 * t
        row = []
        for c in range(nc):
            u = -1.0 + 2.0 * c / (nc - 1)
            y = 0.095 + 0.120 * t + 0.022 * math.sin(5.0 * math.pi * u + 0.7) \
                * (0.35 + 0.65 * t) + 0.020 * (1.0 - u * u)
            row.append((half * u, y, z))
        rows.append(row)
    if lod:
        set_part("cape_upper")
        add_grid("cape_upper", rows, "romulan_cape", thickness=0.009,
                 subsurf=0)
        set_part("torso")
        add_sphere("cape_clasp", (0.0, -0.118, 1.490),
                   (0.030, 0.012, 0.022), "romulan_bronze",
                   segments=14, rings=7)
        add_sphere("cape_clasp_gem", (0.0, -0.129, 1.490),
                   (0.012, 0.004, 0.014), "romulan_energy",
                   segments=10, rings=5)
        return
    # three overlapping bands; shared rows 4 and 8 are duplicated so the
    # bands line up exactly when the game rotates each one about its pivot.
    bands = (("cape_upper", 0, 4), ("cape_mid", 4, 8),
             ("cape_lower", 8, 12))
    for tag, r0, r1 in bands:
        set_part(tag)
        band_rows = rows[r0:r1 + 1]
        add_grid(tag, band_rows, "romulan_cape", thickness=0.009, subsurf=1)
        for c in (0, nc - 1):
            edge = [(band_rows[r][c][0], band_rows[r][c][1] - 0.004,
                     band_rows[r][c][2]) for r in range(len(band_rows))]
            add_tube(tag + "_edge", edge, 0.005, "romulan_cape_trim",
                     sides=6)
    # bronze hem on the bottom band only
    set_part("cape_lower")
    hem = [(rows[-1][c][0], rows[-1][c][1] - 0.004, rows[-1][c][2])
           for c in range(nc)]
    add_tube("cape_hem", hem, 0.007, "romulan_cape_trim", sides=6)
    # shoulder clasp rides with the torso
    set_part("torso")
    add_sphere("cape_clasp", (0.0, -0.118, 1.490),
               (0.030, 0.012, 0.022), "romulan_bronze",
               segments=14, rings=7)
    add_sphere("cape_clasp_gem", (0.0, -0.129, 1.490),
               (0.012, 0.004, 0.014), "romulan_energy",
               segments=10, rings=5)


# ----------------------------------------------------------------------------
# assembly / export
# ----------------------------------------------------------------------------

def build_model(commander=False, lod=False):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    make_materials()
    ALL_PARTS.clear()
    build_legs(lod=lod, commander=commander)
    build_torso(lod=lod, commander=commander)
    build_arms(lod=lod, commander=commander)
    build_head(lod=lod, commander=commander)
    build_disruptor(lod=lod)
    if commander:
        build_cape(lod=lod)
    return finalize_model("romulan_commander" if commander else "romulan_scout",
                          lod=lod)


CANONICAL_PART_ORDER = [
    "pelvis", "torso", "head",
    "arm_l_upper", "arm_l_fore", "arm_r_upper", "arm_r_fore", "gun_r",
    "leg_l_upper", "leg_l_lower", "leg_r_upper", "leg_r_lower",
    "cape_upper", "cape_mid", "cape_lower",
]

# Game-space pivots (x right, y up, z forward); Blender is z-up / -y forward.
PART_PIVOTS = {
    "pelvis":       (0.000, 0.950, 0.000),
    "torso":        (0.000, 1.020, 0.000),
    "head":         (0.000, 1.520, 0.000),
    "arm_l_upper":  (-0.240, 1.425, 0.000),
    "arm_l_fore":   (-0.300, 1.220, 0.010),
    "arm_r_upper":  (0.240, 1.425, 0.000),
    "arm_r_fore":   (0.300, 1.230, 0.060),
    "gun_r":        (0.300, 1.130, 0.200),
    "leg_l_upper":  (-0.120, 0.930, 0.000),
    "leg_l_lower":  (-0.130, 0.550, 0.008),
    "leg_r_upper":  (0.120, 0.930, 0.000),
    "leg_r_lower":  (0.130, 0.550, 0.008),
    "cape_upper":   (0.000, 1.455, -0.120),
    "cape_mid":     (0.000, 1.077, -0.163),
    "cape_lower":   (0.000, 0.698, -0.206),
}

EXPECTED_PART_COUNTS = {
    "romulan_scout_hd": 12,
    "romulan_scout_lod": 12,
    "romulan_commander_hd": 15,
    "romulan_commander_lod": 13,
}

EXPECTED_TRIS = {
    "romulan_scout_hd": 50388,
    "romulan_scout_lod": 8496,
    "romulan_commander_hd": 55100,
    "romulan_commander_lod": 9552,
}

PART_REPORT_LINES = []


def write_parts_report():
    path = os.path.join(PREVIEW_DIR, "parts_report.txt")
    with open(path, "w") as f:
        f.write("\n".join(PART_REPORT_LINES) + "\n")


def finalize_model(name, lod=False):
    """Join ALL_PARTS by romulan_part tag, snap to the floor, return parts."""
    groups = {}
    for obj in ALL_PARTS:
        tag = obj.get("romulan_part")
        if tag not in PART_PIVOTS:
            raise RuntimeError(f"{obj.name} has invalid romulan_part {tag!r}")
        groups.setdefault(tag, []).append(obj)
    parts = []
    for tag in CANONICAL_PART_ORDER:
        objs = groups.get(tag)
        if not objs:
            continue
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

    # snap the global lowest vertex to z=0; subtract the same offset from
    # every part so the assembled model and all pivots stay aligned.
    min_z = min(v.co.z for obj in parts for v in obj.data.vertices)
    for obj in parts:
        for v in obj.data.vertices:
            v.co.z -= min_z
        obj.location = (0.0, 0.0, 0.0)
        obj.rotation_euler = (0.0, 0.0, 0.0)
        obj.scale = (1.0, 1.0, 1.0)
        for p in obj.data.polygons:
            p.use_smooth = True
    return parts


def game_bbox(obj):
    """Return (x0,x1, y0,y1, z0,z1) in game axes from Blender model space."""
    xs = [v.co.x for v in obj.data.vertices]
    ys = [v.co.z for v in obj.data.vertices]
    zs = [-v.co.y for v in obj.data.vertices]
    return (min(xs), max(xs), min(ys), max(ys), min(zs), max(zs))


def verify_parts(stem, parts):
    expected_count = EXPECTED_PART_COUNTS[stem]
    names = [p.name for p in parts]
    assert len(parts) == expected_count, \
        f"{stem}: expected {expected_count} parts, got {len(parts)}"
    assert len(set(names)) == len(names), f"{stem}: duplicate part names {names}"
    missing = [n for n in names if n not in PART_PIVOTS]
    assert not missing, f"{stem}: unexpected part names {missing}"

    lines = [f"=== {stem} ===",
             f"{'part':<14} {'tris':>7} {'verts':>7}  "
             f"{'bbox game x/y/z (min..max)':<58} {'pivot':<26} ok"]
    total_tris = 0
    total_verts = 0
    whole = [float("inf"), float("-inf"), float("inf"), float("-inf"),
             float("inf"), float("-inf")]
    failed = []
    for part in parts:
        bb = game_bbox(part)
        tris = sum(max(0, len(p.vertices) - 2) for p in part.data.polygons)
        verts = len(part.data.vertices)
        total_tris += tris
        total_verts += verts
        for i in range(0, 6, 2):
            whole[i] = min(whole[i], bb[i])
            whole[i + 1] = max(whole[i + 1], bb[i + 1])
        pivot = PART_PIVOTS[part.name]
        ok = all(bb[i] - 0.03 <= pivot[i // 2] <= bb[i + 1] + 0.03
                 for i in range(0, 6, 2))
        if not ok:
            failed.append(part.name)
        lines.append(
            f"{part.name:<14} {tris:>7} {verts:>7}  "
            f"x {bb[0]:+.3f}..{bb[1]:+.3f}  "
            f"y {bb[2]:+.3f}..{bb[3]:+.3f}  "
            f"z {bb[4]:+.3f}..{bb[5]:+.3f}  "
            f"({pivot[0]:+.3f},{pivot[1]:+.3f},{pivot[2]:+.3f})  "
            f"{'ok' if ok else 'FAIL'}")
    lines.append(f"parts: {len(parts)}  tris: {total_tris}  verts: {total_verts}")
    lines.append(f"bbox x {whole[0]:+.4f}..{whole[1]:+.4f}  "
                 f"y {whole[2]:+.4f}..{whole[3]:+.4f}  "
                 f"z {whole[4]:+.4f}..{whole[5]:+.4f}")
    lines.append(f"pivot check: {'PASS' if not failed else 'FAIL ' + ','.join(failed)}")
    lines.append("")

    for line in lines:
        print(line)
    PART_REPORT_LINES.extend(lines)
    write_parts_report()

    if failed:
        raise RuntimeError(f"{stem}: pivots outside part bbox: {failed}")

    baseline = EXPECTED_TRIS[stem]
    delta = abs(total_tris - baseline) / baseline
    assert delta <= 0.05, \
        f"{stem}: {total_tris} tris is {delta * 100:.1f}% from baseline {baseline}"
    if abs(whole[2]) > 1e-4:
        raise RuntimeError(f"{stem}: min y is {whole[2]:.6f}, expected 0")
    height = whole[3] - whole[2]
    assert 1.80 <= height <= 1.88, f"{stem}: height {height:.3f} out of range"
    assert -0.40 <= whole[0] and whole[1] <= 0.40, \
        f"{stem}: bbox x {whole[0]:.3f}..{whole[1]:.3f} out of range"
    assert -0.27 <= whole[4] and whole[5] <= 0.63, \
        f"{stem}: bbox z {whole[4]:.3f}..{whole[5]:.3f} out of range"


def write_canonical_mtl(path, title):
    lines = [f"# {title} - canonical palette for Red Dwarf Daleks",
             "# Kd values are the sRGB palette bytes / 255.", ""]
    for name, (rgb, metal, rough, emit) in MAT_DEFS.items():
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
    mtls = []
    with open(path) as f:
        for line in f:
            if line.startswith("v "):
                verts.append(tuple(float(x) for x in line.split()[1:4]))
            elif line.startswith("f "):
                tris += max(0, len(line.split()) - 3)
            elif line.startswith("usemtl "):
                m = line.split(maxsplit=1)[1].strip()
                if m not in mtls:
                    mtls.append(m)
    mn = [min(v[i] for v in verts) for i in range(3)]
    mx = [max(v[i] for v in verts) for i in range(3)]
    return len(verts), tris, mn, mx, mtls


def obj_object_names(path):
    names = []
    with open(path) as f:
        for line in f:
            if line.startswith("o "):
                names.append(line.split(maxsplit=1)[1].strip())
    return names


def export_model(parts, stem, title):
    out_obj = os.path.join(ASSET_DIR, stem + ".obj")
    out_mtl = os.path.join(ASSET_DIR, stem + ".mtl")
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
        # False writes one `o <object>` block per part; True emits `g` lines
        # and collapses the object separation, which the game cannot use.
        export_object_groups=False,
        export_material_groups=True,
        path_mode="AUTO",
    )
    write_canonical_mtl(out_mtl, title)

    expected_names = [p.name for p in parts]
    obj_names = obj_object_names(out_obj)
    if len(obj_names) != len(expected_names):
        raise RuntimeError(f"{stem}: exported {len(obj_names)} objects, "
                           f"expected {len(expected_names)}: {obj_names}")
    if sorted(obj_names) != sorted(expected_names):
        raise RuntimeError(f"{stem}: exported object names {obj_names} do not "
                           f"match parts {expected_names}")
    if any(n.endswith(tuple(f".{i:03d}" for i in range(1, 10)))
           for n in obj_names):
        raise RuntimeError(f"{stem}: exported object name has a suffix: {obj_names}")

    nv, nt, mn, mx, mtls = obj_stats(out_obj)
    print(f"\n=== {title} REPORT ===")
    print(f"OBJ: {out_obj}")
    print(f"MTL: {out_mtl}")
    print(f"objects ({len(obj_names)}): {', '.join(obj_names)}")
    print(f"exported vertices: {nv}")
    print(f"exported triangles: {nt}")
    print("bbox (game axes, x right / y up / z forward):")
    print(f"  x [{mn[0]:.5f}, {mx[0]:.5f}]  size {mx[0]-mn[0]:.5f}")
    print(f"  y [{mn[1]:.5f}, {mx[1]:.5f}]  size {mx[1]-mn[1]:.5f}")
    print(f"  z [{mn[2]:.5f}, {mx[2]:.5f}]  size {mx[2]-mn[2]:.5f}")
    print(f"materials: {', '.join(mtls)}")
    print("=== END REPORT ===\n")
    return mn, mx


# ----------------------------------------------------------------------------
# preview render
# ----------------------------------------------------------------------------

def setup_render():
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = int(os.environ.get("ROMULAN_SAMPLES", "24"))
    scene.cycles.use_denoising = True
    scene.cycles.denoiser = "OPENIMAGEDENOISE"
    scene.cycles.max_bounces = 6
    scene.view_settings.exposure = -0.15
    scene.render.resolution_x = int(os.environ.get("ROMULAN_RES_X", "900"))
    scene.render.resolution_y = int(os.environ.get("ROMULAN_RES_Y", "675"))
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = False
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"

    world = bpy.data.worlds.new("studio_world")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    bg.inputs[0].default_value = (0.028, 0.032, 0.036, 1.0)
    bg.inputs[1].default_value = 1.0

    bpy.ops.mesh.primitive_plane_add(size=12, location=(0, 0, 0.0))
    floor = bpy.context.object
    floor.name = "studio_floor"
    fm = bpy.data.materials.new("studio_floor")
    fm.use_nodes = True
    bsdf = fm.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (0.035, 0.038, 0.042, 1)
    bsdf.inputs["Roughness"].default_value = 0.68
    floor.data.materials.append(fm)
    floor.hide_render = True

    def area(name, loc, energy, size, color=(1, 1, 1), target=(0, 0, 1.1)):
        data = bpy.data.lights.new(name, "AREA")
        data.energy = energy
        data.shape = "DISK"
        data.size = size
        data.color = color
        obj = bpy.data.objects.new(name, data)
        bpy.context.scene.collection.objects.link(obj)
        obj.location = loc
        obj.rotation_euler = (Vector(target) - obj.location).to_track_quat(
            "-Z", "Y").to_euler()
        return obj

    area("key", (1.8, -2.1, 2.6), 260, 2.0, (1.0, 0.97, 0.92))
    area("fill", (-2.2, -1.0, 1.5), 90, 2.6, (0.80, 0.88, 1.0))
    area("rim", (0.4, 2.4, 2.1), 220, 1.6, (0.90, 0.96, 1.0))
    area("face_fill", (0.0, -2.6, 1.8), 70, 1.4, (1.0, 0.95, 0.88),
         target=(0, 0, 1.65))

    cam_data = bpy.data.cameras.new("preview_camera")
    cam = bpy.data.objects.new("preview_camera", cam_data)
    bpy.context.scene.collection.objects.link(cam)
    scene.camera = cam
    return cam, floor


def look_at(cam, loc, target, up="Y"):
    cam.location = loc
    direction = Vector(target) - Vector(loc)
    cam.rotation_euler = direction.to_track_quat("-Z", up).to_euler()


def render_view(cam, floor, name, loc, target, *, lens=70, ortho=None,
                floor_visible=False, up="Y"):
    scene = bpy.context.scene
    cam.data.lens = lens
    if ortho:
        cam.data.type = "ORTHO"
        cam.data.ortho_scale = ortho
    else:
        cam.data.type = "PERSP"
    look_at(cam, loc, target, up)
    floor.hide_render = not floor_visible
    scene.render.filepath = os.path.join(PREVIEW_DIR, name)
    bpy.ops.render.render(write_still=True)
    print(f"rendered {scene.render.filepath}.png")


def render_previews(cam, floor):
    wanted = os.environ.get("ROMULAN_VIEWS", "all")
    def want(name):
        return wanted == "all" or name in wanted.split(",")

    if want("hero"):
        render_view(cam, floor, "romulan_scout_hero",
                    (1.55, -3.35, 1.65), (0.0, 0.0, 0.95),
                    lens=64, floor_visible=True)
    if want("front"):
        render_view(cam, floor, "romulan_scout_front",
                    (0.0, -4.4, 1.05), (0.0, 0.0, 0.95),
                    lens=70, floor_visible=True)
    if want("ears"):
        render_view(cam, floor, "romulan_ear_closeup",
                    (0.42, -1.05, 1.72), (0.0, -0.01, 1.67),
                    lens=100, floor_visible=False)
    if want("side"):
        render_view(cam, floor, "romulan_head_side",
                    (1.15, 0.0, 1.68), (0.0, 0.0, 1.66),
                    lens=100, floor_visible=False)
    if want("headfront"):
        render_view(cam, floor, "romulan_head_front",
                    (0.0, -1.35, 1.70), (0.0, 0.0, 1.66),
                    lens=100, floor_visible=False)
    if want("commander"):
        render_view(cam, floor, "romulan_commander_hero",
                    (1.75, -3.55, 1.80), (0.0, 0.0, 0.95),
                    lens=62, floor_visible=True)


# ----------------------------------------------------------------------------
# main
# ----------------------------------------------------------------------------

def main():
    try:
        bpy.context.preferences.addons["cycles"].module
    except Exception:
        bpy.ops.preferences.addon_enable(module="cycles")

    no_render = os.environ.get("ROMULAN_NO_RENDER") == "1"
    variants = os.environ.get("ROMULAN_VARIANTS", "scout_hd,scout_lod,commander_hd,commander_lod")
    wanted = set(variants.split(","))

    renders = []
    if "scout_hd" in wanted:
        parts = build_model(commander=False, lod=False)
        verify_parts("romulan_scout_hd", parts)
        export_model(parts, "romulan_scout_hd", "ROMULAN SCOUT HD")
        renders.append((False, False))
    if "scout_lod" in wanted:
        parts = build_model(commander=False, lod=True)
        verify_parts("romulan_scout_lod", parts)
        export_model(parts, "romulan_scout_lod", "ROMULAN SCOUT LOD")
    if "commander_hd" in wanted:
        parts = build_model(commander=True, lod=False)
        verify_parts("romulan_commander_hd", parts)
        export_model(parts, "romulan_commander_hd", "ROMULAN COMMANDER HD")
        renders.append((True, False))
    if "commander_lod" in wanted:
        parts = build_model(commander=True, lod=True)
        verify_parts("romulan_commander_lod", parts)
        export_model(parts, "romulan_commander_lod", "ROMULAN COMMANDER LOD")

    if no_render or not renders:
        print("skipping preview renders")
        return

    # rebuild the scout HD and render; then the commander
    for commander, _ in renders:
        obj = build_model(commander=commander, lod=False)
        cam, floor = setup_render()
        if commander:
            wanted_views = os.environ.get("ROMULAN_VIEWS", "commander")
            old = os.environ.get("ROMULAN_VIEWS")
            os.environ["ROMULAN_VIEWS"] = wanted_views
            render_view(cam, floor, "romulan_commander_hero",
                        (1.75, -3.55, 1.80), (0.0, 0.0, 0.95),
                        lens=62, floor_visible=True)
            if old is not None:
                os.environ["ROMULAN_VIEWS"] = old
        else:
            render_previews(cam, floor)
        # clear the studio for the next model
        for o in list(bpy.data.objects):
            if o.type in {"LIGHT", "CAMERA"} or o.name.startswith("studio_"):
                bpy.data.objects.remove(o, do_unlink=True)
    print("DONE")


if __name__ == "__main__":
    main()
