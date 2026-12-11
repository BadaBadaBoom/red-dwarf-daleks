#!/usr/bin/env python3
"""Build a high-detail TOS Klingon warrior and a matching low-poly LOD.

Blender convention here:
    +X = model right, -Y = facing direction, +Z = up.
The OBJ is exported with Blender's forward=-Z / up=+Y mapping, which produces
the game convention: facing +Z, up +Y, right +X. The origin is at the feet,
centred in X/Y.

The warrior follows the reference TOS silhouette from ``src/models.rs``:
the right hand holds a forward-pointing TOS disruptor, the left arm hangs
relaxed, and the bat'leth is carried diagonally across the back. Game space
therefore has the disruptor muzzle around (0.335, 1.170, 0.710); the back
mounted bat'leth is the ``weapon`` part with pivot (0.000, 1.300, -0.280) and
is intended to ride with the torso, not the right forearm.

Run:
    blender --background --python tools/build_klingon.py
The script writes assets/klingon_hd.obj + .mtl and assets/klingon_lod.obj +
.mtl, plus target/klingon_preview/parts_report.txt. Set KLINGON_NO_RENDER=1
for an export-only pass. Otherwise one fast Workbench hero preview is rendered
to target/klingon_preview/klingon_hero.png.
"""

import bpy
import bmesh
import math
import os
from mathutils import Vector

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSET_DIR = os.path.join(ROOT, "assets")
PREVIEW_DIR = os.path.join(ROOT, "target", "klingon_preview")
os.makedirs(ASSET_DIR, exist_ok=True)
os.makedirs(PREVIEW_DIR, exist_ok=True)

TAU = math.tau
D = math.radians


# ----------------------------------------------------------------------------
# palette
# ----------------------------------------------------------------------------

def srgb_to_linear(c):
    c = c / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def rgba(rgb):
    return tuple(srgb_to_linear(c) for c in rgb) + (1.0,)


# Exact bytes from src/models.rs::klingon_palette().  eye/energy are stored as
# float Colors there; their byte equivalents are 242,173,82 and 255,112,33.
# name: (sRGB palette colour, metallic, roughness, emission strength)
MAT_DEFS = {
    "klingon_armour":       ((48, 43, 38),   0.10, 0.78, 0.0),
    "klingon_armour_light": ((78, 71, 60),   0.10, 0.72, 0.0),
    "klingon_armour_dark":  ((25, 22, 20),   0.06, 0.84, 0.0),
    "klingon_bronze":       ((178, 121, 56), 0.78, 0.30, 0.0),
    "klingon_bronze_dark":  ((110, 70, 31),  0.68, 0.38, 0.0),
    "klingon_sash":         ((98, 61, 34),   0.03, 0.84, 0.0),
    "klingon_leather":      ((39, 31, 26),   0.02, 0.88, 0.0),
    "klingon_skin":         ((124, 89, 63),  0.00, 0.56, 0.0),
    "klingon_skin_dark":    ((88, 58, 39),   0.00, 0.64, 0.0),
    "klingon_hair":         ((23, 19, 17),   0.00, 0.72, 0.0),
    "klingon_blade":        ((150, 155, 160), 0.88, 0.24, 0.0),
    "klingon_blade_dark":   ((86, 91, 97),   0.76, 0.34, 0.0),
    "klingon_eye":          ((242, 173, 82), 0.00, 0.25, 0.0),
    "klingon_energy":       ((255, 112, 33), 0.05, 0.30, 2.4),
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
# coordinate helpers
# ----------------------------------------------------------------------------

def G(x, y, z):
    """Game axes (x right, y up, z forward) -> Blender axes."""
    return Vector((x, -z, y))


def game_bbox(obj):
    """Return (x0,x1, y0,y1, z0,z1) in game axes from Blender model space."""
    xs = [v.co.x for v in obj.data.vertices]
    ys = [v.co.z for v in obj.data.vertices]
    zs = [-v.co.y for v in obj.data.vertices]
    return (min(xs), max(xs), min(ys), max(ys), min(zs), max(zs))


# ----------------------------------------------------------------------------
# geometry helpers
# ----------------------------------------------------------------------------

ALL_PARTS = []
CURRENT_PART = "torso"
LOD_BUILD = False


def set_part(name):
    global CURRENT_PART
    CURRENT_PART = name


def tag_part(obj):
    obj["klingon_part"] = CURRENT_PART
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
    if LOD_BUILD and bevel > 0:
        bevel = 0.0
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
    if LOD_BUILD:
        bevel = 0.0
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
               subsurf=0, smooth=True, split=None):
    if LOD_BUILD:
        segments = min(segments, 10)
        rings = min(rings, 6)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segments, ring_count=rings,
                                         radius=1.0, location=loc, rotation=rot)
    obj = bpy.context.object
    obj.name = name
    obj.scale = radii
    assign(obj, mat)
    ALL_PARTS.append(tag_part(obj))
    finish(obj, subsurf=subsurf, smooth=smooth, split=split)
    return obj


def add_cone_between(name, p0, p1, r0, r1, mat, *, segments=16,
                     bevel=0.0, smooth=True, split=None):
    if LOD_BUILD:
        segments = min(segments, 8)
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
    finish(obj, bevel=bevel, smooth=smooth, split=split)
    return obj


def add_torus(name, loc, major, minor, mat, *, rot=(0, 0, 0),
              scale=(1, 1, 1), major_segments=32, minor_segments=10,
              smooth=True, split=None):
    if LOD_BUILD:
        major_segments = min(major_segments, 8)
        minor_segments = min(minor_segments, 3)
    bpy.ops.mesh.primitive_torus_add(location=loc, rotation=rot,
                                     major_radius=major, minor_radius=minor,
                                     major_segments=major_segments,
                                     minor_segments=minor_segments)
    obj = bpy.context.object
    obj.name = name
    obj.scale = scale
    assign(obj, mat)
    ALL_PARTS.append(tag_part(obj))
    finish(obj, smooth=smooth, split=split)
    return obj


def add_loft(name, rings, mat, *, segments=32, subsurf=0, smooth=True,
             close_bottom=True, close_top=True, split=40.0, bevel=0.0,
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
             bevel=0.0, split=None):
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
                       split=split)


def add_tube(name, points, radius, mat, *, sides=8, closed=False,
             radii=None, smooth=True, split=None):
    if LOD_BUILD:
        sides = min(sides, 5)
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
        ring = []
        for s in range(sides):
            a = TAU * s / sides
            ring.append(p + n * (math.cos(a) * r) + b * (math.sin(a) * r))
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
    return create_mesh(name, verts, faces, mat, smooth=smooth, split=split)


def add_shell(name, loc, radii, mat, *, cut, segments=24, rings=12,
              rot=(0, 0, 0), solidify=0.006, smooth=True, split=None):
    """A sphere shell with the faces rejected by cut(center) removed."""
    if LOD_BUILD:
        segments = min(segments, 10)
        rings = min(rings, 5)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segments, ring_count=rings,
                                         radius=1.0, location=loc, rotation=rot)
    obj = bpy.context.object
    obj.name = name
    obj.scale = radii
    assign(obj, mat)
    ALL_PARTS.append(tag_part(obj))
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    doomed = [f for f in bm.faces if cut(f.calc_center_median())]
    bmesh.ops.delete(bm, geom=doomed, context="FACES")
    bm.to_mesh(obj.data)
    bm.free()
    finish(obj, solidify=solidify, smooth=smooth, split=split)
    obj.select_set(False)
    return obj


def smoothstep(a, b, x):
    if a == b:
        return 0.0 if x < a else 1.0
    t = max(0.0, min(1.0, (x - a) / (b - a)))
    return t * t * (3.0 - 2.0 * t)


# ----------------------------------------------------------------------------
# head
# ----------------------------------------------------------------------------

HEAD_CENTER_Z = 1.655
HEAD_RX, HEAD_RY, HEAD_RZ = 0.093, 0.105, 0.121
HEAD_Y = -0.005


def skull_surface_y(x, z):
    """Approximate front (-Y) surface of the head ellipsoid."""
    X = x / HEAD_RX
    Z = (z - HEAD_CENTER_Z) / HEAD_RZ
    s = 1.0 - X * X - Z * Z
    if s <= 0.01:
        s = 0.01
    return HEAD_Y - HEAD_RY * math.sqrt(s)


def add_head_shell(lod=False):
    seg = 16 if lod else 32
    rings = 10 if lod else 20
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=rings,
                                         radius=1.0)
    obj = bpy.context.object
    obj.name = "head_shell"
    assign(obj, "klingon_skin")
    ALL_PARTS.append(tag_part(obj))
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

    for v in obj.data.vertices:
        d = v.co.copy()
        x = d.x * HEAD_RX
        y = HEAD_Y + d.y * HEAD_RY
        wz = HEAD_CENTER_Z + d.z * HEAD_RZ

        # broad Klingon jaw, tight below the cheekbones and wider at the chin
        jaw = smoothstep(1.655, 1.560, wz)
        x *= 1.0 + 0.10 * jaw * (1.0 - 0.55 * smoothstep(1.575, 1.525, wz))
        if d.y < 0.0:
            y -= 0.018 * smoothstep(1.610, 1.535, wz) * (1.0 - abs(x) / 0.11)
            # heavy brow and deep eye sockets
            brow = 0.013 * math.exp(-((wz - 1.704) / 0.022) ** 2) \
                * math.exp(-(x / 0.080) ** 2)
            y -= brow
            for sx in (-1.0, 1.0):
                socket = 0.0065 * math.exp(
                    -((x - sx * 0.039) / 0.024) ** 2
                    - ((wz - 1.676) / 0.016) ** 2)
                y += socket
            # flattened Klingon forehead
            if wz > 1.720:
                y += 0.004 * smoothstep(1.720, 1.775, wz)
        # cheekbones
        for sx in (-1.0, 1.0):
            cheek = 0.007 * math.exp(
                -((x - sx * 0.060) / 0.026) ** 2
                - ((wz - 1.635) / 0.024) ** 2)
            x += sx * cheek * 0.6
            if d.y < 0.1:
                y -= cheek * 0.5
        # slightly flattened temples
        for sx in (-1.0, 1.0):
            temple = 0.004 * math.exp(
                -((x - sx * 0.088) / 0.020) ** 2
                - ((wz - 1.715) / 0.028) ** 2)
            x -= sx * temple
        v.co = Vector((x, y, wz))

    finish(obj, subsurf=0, smooth=True, split=None)
    obj.select_set(False)
    return obj


def add_almond(name, cx, cz, rx, rz, y, mat, *, rot_y=0.0,
               thickness=0.0015, dome=0.0015, segments=20, split=None):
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
                       smooth=True, split=split)


def add_eye(side, lod=False):
    ex = side * 0.039
    rot = side * D(-5)
    ey = skull_surface_y(ex, 1.674) - 0.001
    if not lod:
        add_almond("eye_socket", ex, 1.674, 0.028, 0.0140, ey + 0.002,
                   "klingon_armour_dark", rot_y=rot, thickness=0.0012,
                   segments=18, split=None)
    add_almond("eye_white", ex, 1.674, 0.0215, 0.0090, ey - 0.0005,
               "klingon_eye", rot_y=rot, thickness=0.0012,
               segments=12 if lod else 18, split=None)
    add_almond("eye_pupil", ex + side * 0.001, 1.674, 0.0040, 0.0062,
               ey - 0.0018, "klingon_hair", rot_y=rot, thickness=0.0010,
               segments=8 if lod else 10, split=None)


def add_nose(lod=False):
    rings = [
        (0.0, HEAD_Y - 0.086, 1.692, 0.008, 0.005),
        (0.0, HEAD_Y - 0.097, 1.672, 0.012, 0.008),
        (0.0, HEAD_Y - 0.107, 1.651, 0.018, 0.011),
        (0.0, HEAD_Y - 0.111, 1.637, 0.022, 0.013),
        (0.0, HEAD_Y - 0.103, 1.628, 0.016, 0.007),
    ]
    if lod:
        rings = [rings[0], rings[2], rings[4]]
    add_loft("nose", rings, "klingon_skin", segments=6 if lod else 14,
             subsurf=0, close_bottom=True, close_top=True, split=None)
    if lod:
        return
    for side in (-1, 1):
        add_sphere("nose_wing", (side * 0.017, HEAD_Y - 0.107, 1.632),
                   (0.008, 0.0075, 0.0060), "klingon_skin",
                   segments=10, rings=6)
        add_sphere("nostril", (side * 0.013, HEAD_Y - 0.113, 1.629),
                   (0.0028, 0.0023, 0.0025), "klingon_armour_dark",
                   segments=8, rings=5)


def add_mouth(lod=False):
    y = skull_surface_y(0.0, 1.594) - 0.001
    add_box("mouth_line", (0.0, y, 1.594), (0.052, 0.003, 0.0035),
            "klingon_armour_dark", bevel=0.0006, split=None)
    if lod:
        return
    add_sphere("lower_lip", (0.0, y - 0.001, 1.588),
               (0.025, 0.0035, 0.0028), "klingon_skin_dark",
               segments=14, rings=6)


def add_brow_ridges(lod=False):
    # heavy continuous brow bar
    brow_pts = []
    n = 5 if lod else 9
    for i in range(n):
        x = -0.075 + 0.150 * i / (n - 1)
        z = 1.701 + 0.007 * (1.0 - (x / 0.075) ** 2)
        brow_pts.append((x, skull_surface_y(x, z) - 0.006, z))
    add_tube("brow_ridge", brow_pts, 0.012 if not lod else 0.014,
             "klingon_skin_dark", sides=5 if lod else 8)
    if lod:
        return
    for side in (-1, 1):
        # thick dark eyebrows
        pts = [(side * 0.014, skull_surface_y(side * 0.014, 1.709) - 0.014, 1.709),
               (side * 0.036, skull_surface_y(side * 0.036, 1.714) - 0.014, 1.714),
               (side * 0.060, skull_surface_y(side * 0.060, 1.709) - 0.011, 1.709)]
        add_tube("eyebrow", pts, 0.0055, "klingon_hair", sides=6)

    # segmented forehead ridges: bony fans running up to the hairline
    for side in (-1, 1):
        for k in range(3):
            pts = []
            for i in range(4):
                t = i / 3.0
                x = side * (0.010 + 0.020 * k + (0.010 + 0.010 * k) * t)
                z = 1.704 + (0.026 + 0.003 * k) * t
                pts.append((x, skull_surface_y(x, z) - 0.0055, z))
            add_tube("forehead_ridge", pts,
                     0.0075 if k else 0.0085, "klingon_skin_dark",
                     sides=6, radii=[0.0048, 0.0072 - 0.0006 * k,
                                     0.0058 - 0.0006 * k, 0.0030])
    # central ridge from the bridge of the nose to the hairline
    pts = []
    for i in range(5):
        t = i / 4.0
        z = 1.700 + 0.040 * t
        pts.append((0.0, skull_surface_y(0.0, z) - 0.006, z))
    add_tube("crest_ridge", pts, 0.0080, "klingon_skin_dark", sides=6,
             radii=[0.0055, 0.0078, 0.0070, 0.0050, 0.0028])
    if not lod:
        for k in (1, 2):
            add_sphere("crest_knob", pts[k], (0.007, 0.005, 0.008),
                       "klingon_skin", segments=6, rings=4)


def add_ears(lod=False):
    for side in (-1, 1):
        add_sphere("ear", (side * 0.098, -0.006, 1.655),
                   (0.012, 0.030, 0.043), "klingon_skin",
                   segments=6 if lod else 14, rings=4 if lod else 8,
                   rot=(0.0, side * D(-8), 0.0))
        if lod:
            continue
        add_sphere("ear_inner", (side * 0.105, -0.010, 1.654),
                   (0.006, 0.019, 0.030), "klingon_skin_dark",
                   segments=8, rings=5)
        add_cone_between("ear_point",
                         (side * 0.102, -0.002, 1.691),
                         (side * 0.115, 0.006, 1.712),
                         0.010, 0.002, "klingon_skin", segments=6)


def add_hair(lod=False):
    # slicked-back cap, opened at the face so the ridged forehead stays clear
    def cut(c):
        return c.z < 1.732 and c.y < 0.015

    add_shell("hair_cap", (0.0, 0.012, 1.669),
              (0.099, 0.108, 0.117), "klingon_hair",
              cut=cut, segments=16 if lod else 30, rings=8 if lod else 16,
              solidify=0.004 if lod else 0.006, split=None)

    # V-shaped widow's peak breaking the straight hairline
    if not lod:
        peak_rows = [
            [(-0.055, skull_surface_y(-0.055, 1.744) - 0.004, 1.744),
             (0.0, skull_surface_y(0.0, 1.748) - 0.004, 1.748),
             (0.055, skull_surface_y(0.055, 1.744) - 0.004, 1.744)],
            [(-0.040, skull_surface_y(-0.040, 1.728) - 0.005, 1.728),
             (0.0, skull_surface_y(0.0, 1.710) - 0.005, 1.710),
             (0.040, skull_surface_y(0.040, 1.728) - 0.005, 1.728)],
        ]
        add_grid("hair_peak", peak_rows, "klingon_hair",
                 thickness=0.005, smooth=True, split=None)

    for side in (-1, 1):
        # side hair falling behind the ears
        add_sphere("hair_side", (side * 0.080, 0.040, 1.650),
                   (0.024, 0.045, 0.060), "klingon_hair",
                   segments=6 if lod else 14, rings=4 if lod else 8,
                   rot=(0.0, side * D(-6), 0.0))
        # sideburn joining the hair to the beard
        if lod:
            continue
        add_sphere("sideburn", (side * 0.077, -0.053, 1.622),
                   (0.020, 0.023, 0.055), "klingon_hair",
                   segments=10, rings=6,
                   rot=(D(4), 0.0, side * D(-7)))

    # ponytail and its bronze/leather tie
    if lod:
        add_cone_between("ponytail", (0.0, 0.105, 1.690),
                         (0.0, 0.165, 1.520), 0.034, 0.014,
                         "klingon_hair", segments=8)
        return
    add_tube("ponytail",
             [(0.0, 0.105, 1.690), (0.0, 0.137, 1.635),
              (0.0, 0.158, 1.575), (0.0, 0.164, 1.515)],
             0.032, "klingon_hair", sides=10,
             radii=[0.036, 0.033, 0.026, 0.014])
    add_torus("ponytail_tie", (0.0, 0.112, 1.675), 0.030, 0.006,
              "klingon_bronze_dark", rot=(D(76), 0.0, 0.0),
              major_segments=16, minor_segments=6)
    # a few separated locks for a hairy silhouette
    for side in (-1, 1):
        add_cone_between("ponytail_lock",
                         (side * 0.012, 0.120, 1.660),
                         (side * 0.030, 0.170, 1.545),
                         0.011, 0.004, "klingon_hair", segments=5)


def add_beard(lod=False):
    if lod:
        add_sphere("beard_chin", (0.0, -0.083, 1.560),
                   (0.038, 0.032, 0.040), "klingon_hair",
                   segments=8, rings=5)
        add_box("moustache", (0.0, -0.106, 1.601),
                (0.062, 0.010, 0.012), "klingon_hair",
                bevel=0.003, split=None)
        return

    # jaw beard lobes
    for side in (-1, 1):
        add_sphere("beard_jaw", (side * 0.054, -0.069, 1.578),
                   (0.029, 0.030, 0.052), "klingon_hair",
                   segments=12, rings=7, rot=(D(-7), 0.0, side * D(-12)))
        add_sphere("beard_jaw_tip", (side * 0.070, -0.031, 1.555),
                   (0.018, 0.020, 0.032), "klingon_hair",
                   segments=8, rings=5)
    add_sphere("beard_chin", (0.0, -0.082, 1.560),
               (0.041, 0.034, 0.044), "klingon_hair",
               segments=14, rings=7)
    add_cone_between("beard_goatee", (0.0, -0.090, 1.542),
                     (0.0, -0.074, 1.492), 0.026, 0.008,
                     "klingon_hair", segments=8)
    # moustache, split under the nose
    for side in (-1, 1):
        add_cone_between("moustache",
                         (side * 0.003, -0.112, 1.604),
                         (side * 0.034, -0.101, 1.589),
                         0.0075, 0.0035, "klingon_hair", segments=6)
    add_sphere("soul_patch", (0.0, -0.099, 1.573),
               (0.018, 0.010, 0.012), "klingon_hair",
               segments=10, rings=5)


def build_head(lod=False):
    set_part("head")
    # neck
    add_cone_between("neck", (0.0, 0.004, 1.455), (0.0, 0.000, 1.565),
                     0.056, 0.048, "klingon_skin_dark",
                     segments=10 if lod else 20)
    add_head_shell(lod=lod)
    add_eye(-1, lod=lod)
    add_eye(1, lod=lod)
    add_nose(lod=lod)
    add_mouth(lod=lod)
    add_brow_ridges(lod=lod)
    add_ears(lod=lod)
    add_hair(lod=lod)
    add_beard(lod=lod)
    if not lod:
        # two throat tendons, mostly hidden by the collar
        for side in (-1, 1):
            add_tube("neck_tendon",
                     [(side * 0.020, -0.043, 1.470),
                      (side * 0.028, -0.038, 1.505),
                      (side * 0.032, -0.028, 1.545)],
                     0.0055, "klingon_skin", sides=6)


# ----------------------------------------------------------------------------
# pelvis, belt and loincloth
# ----------------------------------------------------------------------------

def build_pelvis(lod=False):
    seg = 12 if lod else 32
    set_part("pelvis")
    # hip mass under the belt
    add_loft("hips",
             [(0.0, 0.004, 0.815, 0.145, 0.100),
              (0.0, 0.002, 0.865, 0.158, 0.108),
              (0.0, 0.000, 0.930, 0.166, 0.112),
              (0.0, 0.000, 1.000, 0.160, 0.108),
              (0.0, 0.000, 1.045, 0.152, 0.104)],
             "klingon_armour", segments=seg,
             subsurf=0, close_bottom=True, close_top=True)

    # wide wrap belt; the bronze rims and buckle read from every angle
    add_loft("belt",
             [(0.0, 0.000, 0.985, 0.172, 0.117),
              (0.0, 0.000, 1.010, 0.178, 0.122),
              (0.0, 0.000, 1.055, 0.176, 0.121),
              (0.0, 0.000, 1.078, 0.168, 0.115)],
             "klingon_sash", segments=seg,
             subsurf=0, close_bottom=False, close_top=False)
    for z, major in ((0.988, 0.176), (1.072, 0.172)):
        if lod and z < 1.0:
            continue
        add_torus("belt_rim", (0.0, 0.000, z), major, 0.0065,
                  "klingon_bronze_dark", scale=(1.0, 0.68, 1.0),
                  major_segments=12 if lod else 24,
                  minor_segments=5 if lod else 6)
    # big rectangular buckle with a triangular Klingon device
    add_box("buckle_plate", (0.0, -0.126, 1.033), (0.104, 0.024, 0.078),
            "klingon_bronze", bevel=0.006, bevel_segments=2, split=None)
    if not lod:
        add_box("buckle_inner", (0.0, -0.140, 1.033), (0.074, 0.010, 0.052),
                "klingon_armour_dark", bevel=0.003, split=None)
    tri = []
    for i in range(3):
        a = -math.pi / 2.0 + TAU * i / 3.0
        tri.append((0.032 * math.cos(a), -0.147, 1.033 + 0.032 * math.sin(a)))
    create_mesh("buckle_trefoil", tri, [(0, 1, 2)], "klingon_bronze",
                bevel=0.002, split=None)
    add_sphere("buckle_gem", (0.0, -0.149, 1.033),
               (0.014, 0.004, 0.014), "klingon_energy",
               segments=8 if lod else 10, rings=5 if lod else 6)
    if not lod:
        for side in (-1, 1):
            add_sphere("buckle_stud", (side * 0.040, -0.142, 1.055),
                       (0.004, 0.003, 0.004), "klingon_bronze_dark",
                       segments=8, rings=5)

    # side pouches
    for side in (-1, 1):
        add_box("pouch", (side * 0.168, -0.045, 0.960),
                (0.064, 0.060, 0.092), "klingon_leather",
                rot=(0.0, 0.0, side * D(6)), bevel=0.008,
                bevel_segments=2, split=None)
        if lod:
            continue
        add_box("pouch_flap", (side * 0.168, -0.077, 0.995),
                (0.058, 0.014, 0.040), "klingon_sash",
                bevel=0.004, split=None)
        add_box("pouch_clasp", (side * 0.168, -0.085, 0.985),
                (0.024, 0.008, 0.014), "klingon_bronze",
                bevel=0.002, split=None)
        for k in (-1, 0, 1):
            add_sphere("pouch_stud",
                       (side * 0.168 + k * 0.016, -0.083, 0.995),
                       (0.0038, 0.003, 0.0038), "klingon_bronze",
                       segments=8, rings=5)

    # front and back tunic panels, with bronze hems and studs
    def panel(name, y0, y1, z0, z1, width0, width1, mat):
        rows = []
        nr = 3 if lod else 5
        nc = 3 if lod else 5
        for r in range(nr):
            t = r / (nr - 1)
            z = z0 + (z1 - z0) * t
            y = y0 + (y1 - y0) * t
            half = (width0 + (width1 - width0) * t) * 0.5
            row = []
            for c in range(nc):
                u = -1.0 + 2.0 * c / (nc - 1)
                row.append((half * u, y + 0.006 * (1.0 - u * u), z))
            rows.append(row)
        add_grid(name, rows, mat, thickness=0.008,
                 subsurf=0, split=None)

    panel("loincloth_front", -0.128, -0.100, 0.985, 0.705, 0.190, 0.150,
          "klingon_sash")
    panel("loincloth_back", 0.120, 0.105, 0.985, 0.735, 0.185, 0.150,
          "klingon_sash")
    if not lod:
        # bronze hem and vertical trim on the front panel
        hem = [(-0.075 + i * 0.01875, -0.099, 0.705) for i in range(9)]
        for i, p in enumerate(hem):
            hem[i] = (p[0], p[1] - 0.005, p[2])
        add_tube("loincloth_hem", hem, 0.006, "klingon_bronze_dark", sides=6)
        for side in (-1, 1):
            add_tube("loincloth_edge",
                     [(side * 0.095, -0.130, 0.985),
                      (side * 0.088, -0.115, 0.850),
                      (side * 0.075, -0.104, 0.708)],
                     0.005, "klingon_bronze_dark", sides=6)
            for z in (0.930, 0.845, 0.760):
                add_sphere("loincloth_stud", (side * 0.082, -0.116, z),
                           (0.0045, 0.003, 0.0045), "klingon_bronze",
                           segments=8, rings=5)

    # armoured tassets hanging over the thighs
    for side in (-1, 1):
        add_box("tasset", (side * 0.170, -0.030, 0.905),
                (0.090, 0.060, 0.145), "klingon_armour_light",
                rot=(0.0, 0.0, side * D(-5)), bevel=0.008,
                bevel_segments=2, split=None)
        if lod:
            continue
        add_box("tasset_trim", (side * 0.170, -0.062, 0.972),
                (0.094, 0.012, 0.020), "klingon_bronze_dark",
                bevel=0.003, split=None)
        for z in (0.872, 0.930):
            add_sphere("tasset_stud", (side * 0.170, -0.065, z),
                       (0.005, 0.003, 0.005), "klingon_bronze",
                       segments=8, rings=5)


# ----------------------------------------------------------------------------
# torso and sash
# ----------------------------------------------------------------------------

TORSO_RINGS = [
    (0.0, 0.000, 0.955, 0.158, 0.106),
    (0.0, 0.000, 1.020, 0.164, 0.110),
    (0.0, 0.000, 1.090, 0.171, 0.115),
    (0.0, -0.002, 1.170, 0.190, 0.127),
    (0.0, -0.004, 1.260, 0.222, 0.143),
    (0.0, -0.006, 1.340, 0.252, 0.157),
    (0.0, -0.002, 1.405, 0.246, 0.153),
    (0.0, 0.003, 1.455, 0.192, 0.130),
    (0.0, 0.005, 1.485, 0.125, 0.098),
    (0.0, 0.005, 1.505, 0.078, 0.078),
]


def torso_ring(z):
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
                     thickness=0.007, subsurf=0, bevel=0.0, split=None):
    rows = []
    for z in zs:
        rx, ry, cy = torso_ring(z)
        row = []
        for a in angles:
            row.append(((rx + offset) * math.sin(a),
                        cy - (ry + offset) * math.cos(a), z))
        rows.append(row)
    return add_grid(name, rows, mat, thickness=thickness, subsurf=subsurf,
                    bevel=bevel, split=split)


def add_rib(name, z, half_angle, height, mat, *, offset=0.013,
            thickness=0.005):
    angles = [-half_angle + 2.0 * half_angle * i / 8.0 for i in range(9)]
    return add_curved_panel(name, [z - height * 0.5, z + height * 0.5],
                            angles, mat, offset=offset,
                            thickness=thickness, bevel=0.0015)


def add_sash(lod=False):
    # Diagonal cloth from the left shoulder (-x) to the right hip (+x),
    # projected onto the front of the torso.
    def surface(z, x):
        rx, ry, cy = torso_ring(z)
        u = max(-0.98, min(0.98, x / max(1e-5, rx)))
        return cy - (ry + 0.013) * math.sqrt(max(0.02, 1.0 - u * u))

    nc = 4 if lod else 7
    nr = 5 if lod else 9
    rows = []
    for r in range(nr):
        t = r / (nr - 1)
        z = 1.445 - 0.405 * t
        cx = -0.145 + 0.300 * t
        half = 0.055 + 0.015 * math.sin(math.pi * t)
        row = []
        for c in range(nc):
            u = -1.0 + 2.0 * c / (nc - 1)
            x = cx + half * u
            row.append((x, surface(z, x) - 0.002, z))
        rows.append(row)
    add_grid("sash", rows, "klingon_sash", thickness=0.012,
             subsurf=0, split=None)
    if lod:
        return
    # bronze piping down both sash edges
    for c in (0, nc - 1):
        pts = [rows[r][c] for r in range(nr)]
        add_tube("sash_edge", pts, 0.0045, "klingon_bronze_dark", sides=6)
    # sash knot and hanging tail at the right hip
    add_sphere("sash_knot", (0.176, -0.104, 1.036),
               (0.055, 0.030, 0.050), "klingon_sash",
               segments=8 if lod else 14, rings=5 if lod else 8)
    tail_rows = []
    for r in range(3 if lod else 5):
        t = r / (2 if lod else 4)
        z = 1.020 - 0.190 * t
        y = -0.120 + 0.020 * t
        half = 0.040 - 0.010 * t
        tail_rows.append([(0.150 + half * (-1.0 + 2.0 * c / (2 if lod else 4)),
                           y, z) for c in range(3 if lod else 5)])
    add_grid("sash_tail", tail_rows, "klingon_sash", thickness=0.007,
             split=None)
    add_box("sash_ring", (0.185, -0.117, 1.022), (0.030, 0.012, 0.030),
            "klingon_bronze", bevel=0.003, split=None)


def build_torso(lod=False):
    seg = 12 if lod else 36
    set_part("torso")
    add_loft("torso", TORSO_RINGS, "klingon_armour", segments=seg,
             subsurf=0, close_bottom=True, close_top=True)

    # chest plastron
    angles = [D(-46) + D(92) * i / (4 if lod else 10)
              for i in range(5 if lod else 11)]
    zs = [1.150, 1.320, 1.435] if lod else \
        [1.150, 1.235, 1.320, 1.395, 1.435]
    add_curved_panel("chest_plate", zs,
                     angles, "klingon_armour_light", offset=0.008,
                     thickness=0.010, subsurf=0)
    if not lod:
        add_curved_panel("chest_ridge", [1.180, 1.280, 1.380, 1.430],
                         [D(-3), D(0), D(3)], "klingon_armour",
                         offset=0.016, thickness=0.006)
        for z in (1.190, 1.275, 1.360):
            add_rib("chest_rib", z, D(40), 0.008, "klingon_bronze_dark",
                    offset=0.017, thickness=0.004)
    # abdominal plates
    for i, z in enumerate((1.075, 1.135)):
        a = D(-34) + D(68) * i / (3 if lod else 7)
        add_curved_panel("abdomen_plate",
                         [z, z + 0.042],
                         [D(-30) + D(60) * j / (3 if lod else 8)
                          for j in range(4 if lod else 9)],
                         "klingon_armour_light", offset=0.006,
                         thickness=0.008, subsurf=0)
        if not lod:
            add_curved_panel("abdomen_seam", [z - 0.004, z + 0.003],
                             [D(-31) + D(62) * j / 8 for j in range(9)],
                             "klingon_bronze_dark", offset=0.013,
                             thickness=0.004)

    # high collar and bronze rim
    add_loft("collar",
             [(0.0, 0.004, 1.462, 0.108, 0.095),
              (0.0, 0.004, 1.500, 0.114, 0.099),
              (0.0, 0.004, 1.535, 0.104, 0.091)],
             "klingon_armour_dark", segments=seg,
             subsurf=0, close_bottom=False, close_top=False,
             split=None)
    add_torus("collar_rim", (0.0, 0.004, 1.535), 0.104, 0.0055,
              "klingon_bronze", scale=(1.0, 0.875, 1.0),
              major_segments=12 if lod else 24,
              minor_segments=5 if lod else 6)
    if not lod:
        for i in range(8):
            a = TAU * i / 8.0
            add_box("collar_stud",
                    (0.106 * math.sin(a), 0.004 - 0.093 * math.cos(a), 1.516),
                    (0.012, 0.012, 0.012), "klingon_bronze",
                    rot=(0.0, 0.0, -a), bevel=0.002, split=None)

    # leather baldric and bat'leth harness on the back
    if not lod:
        add_curved_panel("back_baldric", [1.44, 1.32, 1.20, 1.08],
                         [D(160), D(180), D(200)],
                         "klingon_leather", offset=0.012, thickness=0.010,
                         subsurf=0)
    if not lod:
        # bronze buckles where the harness passes over the shoulders
        for side in (-1, 1):
            add_box("harness_buckle", (side * 0.095, 0.150, 1.405),
                    (0.030, 0.016, 0.050), "klingon_bronze",
                    rot=(0.0, 0.0, side * D(-12)), bevel=0.003, split=None)
        # short leather loops from the back to the bat'leth grip
        for side in (-1, 1):
            add_box("weapon_loop", (side * 0.103, 0.226, 1.300),
                    (0.032, 0.130, 0.020), "klingon_leather",
                    rot=(0.0, D(18), 0.0), bevel=0.003, split=None)
            add_sphere("weapon_loop_rivet", (side * 0.103, 0.288, 1.322),
                       (0.004, 0.004, 0.004), "klingon_bronze",
                       segments=8, rings=5)

    # chest insignia: Klingon trefoil on the left chest, glowing centre
    ex, ez = -0.095, 1.330
    rx, ry, cy = torso_ring(ez)
    ey = cy - (ry + 0.020) * math.sqrt(max(0.02, 1.0 - (ex / rx) ** 2))
    for k in range(3):
        a = math.pi / 2.0 + TAU * k / 3.0
        tip = (ex + 0.045 * math.cos(a), ey - 0.001,
               ez + 0.045 * math.sin(a))
        add_cone_between("insignia_blade", (ex, ey, ez), tip,
                         0.013, 0.0025, "klingon_bronze",
                         segments=8 if lod else 12)
    add_sphere("insignia_gem", (ex, ey - 0.006, ez),
               (0.014, 0.005, 0.014), "klingon_energy",
               segments=8 if lod else 10, rings=5 if lod else 6)
    if not lod:
        add_sphere("insignia_ring", (ex, ey - 0.001, ez),
                   (0.022, 0.004, 0.022), "klingon_bronze_dark",
                   segments=16, rings=6)

    # a few rivets and shoulder-seam studs
    if not lod:
        for side in (-1, 1):
            for z in (1.245, 1.315, 1.385):
                a = side * D(58)
                rx, ry, cy = torso_ring(z)
                add_sphere("torso_rivet",
                           ((rx + 0.010) * math.sin(a),
                            cy - (ry + 0.010) * math.cos(a), z),
                           (0.005, 0.005, 0.005), "klingon_bronze",
                           segments=8, rings=5)

    add_sash(lod=lod)


# ----------------------------------------------------------------------------
# arms and hands
# ----------------------------------------------------------------------------

def add_shoulder_pads(side, part, lod=False):
    cx = side * 0.243
    # two overlapping armour scales; the lower one has a bronze rim
    add_shell("pauldron",
              (cx, -0.003, 1.424), (0.118, 0.108, 0.083),
              "klingon_armour",
              cut=lambda c: c.z < 1.397,
              segments=12 if lod else 24, rings=7 if lod else 12,
              solidify=0.008 if lod else 0.010, split=None)
    add_torus("pauldron_rim",
              (cx + side * 0.012, -0.003, 1.366), 0.101, 0.006,
              "klingon_bronze_dark",
              rot=(D(6), 0.0, side * D(-6)),
              scale=(1.0, 0.93, 1.0),
              major_segments=12 if lod else 24,
              minor_segments=5 if lod else 7)
    if not lod:
        add_shell("pauldron_lower",
                  (cx + side * 0.012, -0.003, 1.402), (0.102, 0.095, 0.069),
                  "klingon_armour_light",
                  cut=lambda c: c.z < 1.363,
                  segments=20, rings=10,
                  solidify=0.007, split=None)
        # rivet row along the rim
        for k in (-1, 0, 1):
            a = D(-52) + D(52) * (k + 1)
            add_sphere("pauldron_rivet",
                       (cx + 0.098 * math.sin(a),
                        -0.003 - 0.090 * math.cos(a),
                        1.386),
                       (0.0055, 0.0055, 0.0055),
                       "klingon_bronze", segments=8, rings=5)
    # upper-arm plate under the pauldron
    add_box("arm_plate", (cx + side * 0.010, -0.002, 1.350),
            (0.150, 0.140, 0.052), "klingon_armour_dark",
            rot=(0.0, side * D(-7), 0.0), bevel=0.006, split=None)


def add_finger(name, base, mid, tip, r0, r1, mat, *, sides=8):
    add_cone_between(name + "_a", base, mid, r0, r0 * 0.94, mat,
                     segments=sides)
    add_cone_between(name + "_b", mid, tip, r0 * 0.92, r1, mat,
                     segments=sides)
    add_sphere(name + "_knuckle", mid,
               (r0 * 0.96, r0 * 0.96, r0 * 0.96), mat,
               segments=sides, rings=max(4, sides // 2))


def build_arm_left(lod=False):
    seg = 10 if lod else 18
    # game-space chain then converted
    sh = G(-0.245, 1.425, 0.006)
    el = G(-0.296, 1.205, 0.012)
    wr = G(-0.306, 1.018, 0.038)
    hand = G(-0.306, 0.972, 0.060)

    set_part("arm_l_upper")
    add_shoulder_pads(-1, "arm_l_upper", lod=lod)
    add_cone_between("l_upper_arm", sh, el, 0.066, 0.052,
                     "klingon_armour", segments=seg)
    add_torus("l_bicep_band", G(-0.271, 1.325, 0.009),
              0.064, 0.008, "klingon_bronze_dark",
              major_segments=12 if lod else 20,
              minor_segments=5 if lod else 7)
    if not lod:
        for z in (1.372, 1.298):
            add_sphere("l_bicep_stud", G(-0.258 if z > 1.35 else -0.278,
                                          z, 0.080 if z > 1.35 else 0.070),
                       (0.005, 0.005, 0.005), "klingon_bronze",
                       segments=8, rings=5)

    set_part("arm_l_fore")
    add_sphere("l_elbow", el, (0.060, 0.060, 0.060),
               "klingon_armour_dark", segments=seg, rings=max(5, seg // 2))
    add_cone_between("l_forearm", el, wr, 0.052, 0.038,
                     "klingon_armour", segments=seg)
    # layered vambrace
    add_loft("l_vambrace",
             [(-0.296, -0.030, 1.155, 0.058, 0.058),
              (-0.298, -0.038, 1.105, 0.060, 0.060),
              (-0.302, -0.050, 1.055, 0.052, 0.052)],
             "klingon_armour_light", segments=seg, closed=True,
             subsurf=0, close_bottom=False, close_top=False)
    for z in ((1.058,) if lod else (1.148, 1.058)):
        add_torus("l_vambrace_rim", G(-0.298, z, 0.038 if z > 1.1 else 0.048),
                  0.058 if z > 1.1 else 0.052, 0.005,
                  "klingon_bronze_dark", major_segments=12 if lod else 20,
                  minor_segments=5 if lod else 7)
    if not lod:
        for k in range(3):
            add_box("l_vambrace_plate",
                    G(-0.301 - 0.009 * k, 1.112 - 0.030 * k, 0.060),
                    (0.070, 0.026, 0.012), "klingon_armour",
                    rot=(0.0, 0.0, D(8)), bevel=0.003, split=None)
        for k in (-1, 1):
            add_sphere("l_vambrace_stud",
                       G(-0.306, 1.120, 0.045 + 0.017 * k),
                       (0.0045, 0.004, 0.0045), "klingon_bronze",
                       segments=8, rings=5)

    # glove cuff and open relaxed hand
    cuff = G(-0.306, 1.030, 0.045)
    add_torus("l_glove_cuff", cuff, 0.047, 0.010, "klingon_leather",
              major_segments=12 if lod else 20, minor_segments=5 if lod else 7)
    add_sphere("l_palm", hand, (0.040, 0.050, 0.030),
               "klingon_leather", segments=seg, rings=max(5, seg // 2))
    add_box("l_hand_plate", G(-0.306, 0.990, 0.075),
            (0.070, 0.040, 0.016), "klingon_armour_light",
            rot=(D(80), 0.0, 0.0), bevel=0.004, split=None)
    if lod:
        add_box("l_fingers", G(-0.306, 0.927, 0.066),
                (0.072, 0.075, 0.036), "klingon_leather",
                bevel=0.008, split=None)
        return
    for i in range(4):
        x = -0.306 + (i - 1.5) * 0.019
        base = G(x, 0.948, 0.062)
        mid = G(x, 0.916, 0.076)
        tip = G(x, 0.896, 0.066)
        add_finger("l_finger", base, mid, tip, 0.0085, 0.0060,
                   "klingon_leather", sides=8)
    add_finger("l_thumb",
               G(-0.272, 0.974, 0.071),
               G(-0.262, 0.950, 0.091),
               G(-0.265, 0.934, 0.083),
               0.010, 0.0065, "klingon_leather", sides=8)
    # bronze knuckle studs
    for i in range(4):
        x = -0.306 + (i - 1.5) * 0.019
        add_sphere("l_knuckle_stud", G(x, 0.930, 0.086),
                   (0.0035, 0.0035, 0.0035), "klingon_bronze",
                   segments=6, rings=4)


def add_disruptor(lod=False):
    """TOS disruptor held in the right fist, pointing forward (+Z game)."""
    c = G(0.335, 1.170, 0.445)
    # body
    add_box("disruptor_body", c, (0.062, 0.245, 0.078),
            "klingon_armour_dark", bevel=0.006, bevel_segments=1, split=None)
    add_box("disruptor_upper", G(0.335, 1.190, 0.455),
            (0.050, 0.155, 0.036), "klingon_armour",
            bevel=0.004, bevel_segments=1, split=None)
    add_box("disruptor_spine", G(0.335, 1.193, 0.470),
            (0.022, 0.135, 0.010), "klingon_bronze_dark",
            bevel=0.002, bevel_segments=1, split=None)
    for k in range(3):
        add_box("disruptor_fin", G(0.335, 1.200, 0.365 + 0.045 * k),
                (0.012, 0.032, 0.028), "klingon_bronze",
                rot=(D(12), 0.0, 0.0), bevel=0.002, bevel_segments=1,
                split=None)
    # grip and trigger guard
    add_box("disruptor_grip", G(0.335, 1.097, 0.360),
            (0.046, 0.090, 0.062), "klingon_leather",
            rot=(D(-18), 0.0, 0.0), bevel=0.006, bevel_segments=1, split=None)
    add_box("disruptor_grip_band", G(0.335, 1.105, 0.385),
            (0.052, 0.022, 0.018), "klingon_bronze_dark",
            rot=(D(-18), 0.0, 0.0), bevel=0.002, bevel_segments=1, split=None)
    add_torus("disruptor_guard", G(0.335, 1.130, 0.402),
              0.042, 0.005, "klingon_bronze_dark",
              rot=(D(90), 0.0, 0.0), scale=(1.0, 1.0, 0.55),
              major_segments=6 if lod else 14,
              minor_segments=3 if lod else 5)
    # side fins and barrel
    if not lod:
        for side in (-1, 1):
            add_box("disruptor_side_fin",
                    G(0.335 + side * 0.040, 1.170, 0.425),
                    (0.012, 0.040, 0.085), "klingon_bronze_dark",
                    bevel=0.002, bevel_segments=1, split=None)
    add_cone_between("disruptor_barrel",
                     G(0.335, 1.170, 0.575), G(0.335, 1.170, 0.665),
                     0.023, 0.018, "klingon_blade_dark",
                     segments=8 if lod else 14)
    add_cone_between("disruptor_muzzle",
                     G(0.335, 1.170, 0.660), G(0.335, 1.170, 0.694),
                     0.019, 0.030, "klingon_bronze",
                     segments=8 if lod else 14)
    # emitter: its forward tip is the disruptor muzzle reference point
    add_sphere("disruptor_emitter", G(0.335, 1.170, 0.698),
               (0.017, 0.012, 0.017) if lod else (0.016, 0.012, 0.016),
               "klingon_energy", segments=8 if lod else 12,
               rings=6)
    if not lod:
        add_box("disruptor_sight", G(0.335, 1.207, 0.375),
                (0.014, 0.022, 0.018), "klingon_bronze",
                bevel=0.002, bevel_segments=1, split=None)
    if lod:
        return
    add_box("disruptor_cell", G(0.303, 1.182, 0.445),
            (0.008, 0.070, 0.028), "klingon_energy",
            bevel=0.002, bevel_segments=1, split=None)
    add_box("disruptor_trigger", G(0.335, 1.132, 0.370),
            (0.010, 0.020, 0.030), "klingon_bronze_dark",
            rot=(D(-18), 0.0, 0.0), bevel=0.002, bevel_segments=1,
            split=None)
    for side in (-1, 1):
        add_sphere("disruptor_rivet",
                   G(0.335 + side * 0.032, 1.219, 0.440),
                   (0.0045, 0.0045, 0.0045), "klingon_bronze",
                   segments=8, rings=5)


def build_arm_right(lod=False):
    seg = 10 if lod else 18
    sh = G(0.245, 1.425, 0.006)
    el = G(0.335, 1.200, 0.020)
    wr = G(0.335, 1.145, 0.235)
    hand = G(0.335, 1.105, 0.320)

    set_part("arm_r_upper")
    add_shoulder_pads(1, "arm_r_upper", lod=lod)
    add_cone_between("r_upper_arm", sh, el, 0.066, 0.053,
                     "klingon_armour", segments=seg)
    add_torus("r_bicep_band", G(0.292, 1.320, 0.012),
              0.062, 0.008, "klingon_bronze_dark",
              major_segments=12 if lod else 20,
              minor_segments=5 if lod else 7)
    if not lod:
        for k in (-1, 1):
            add_sphere("r_bicep_stud", G(0.300, 1.340, 0.055 + 0.016 * k),
                       (0.005, 0.005, 0.005), "klingon_bronze",
                       segments=8, rings=5)

    set_part("arm_r_fore")
    add_sphere("r_elbow", el, (0.062, 0.062, 0.060),
               "klingon_armour_dark", segments=seg, rings=max(5, seg // 2))
    add_cone_between("r_forearm", el, wr, 0.053, 0.040,
                     "klingon_armour", segments=seg)
    add_loft("r_vambrace",
             [(0.335, -0.065, 1.182, 0.058, 0.058),
              (0.335, -0.135, 1.160, 0.061, 0.061),
              (0.335, -0.205, 1.150, 0.053, 0.053)],
             "klingon_armour_light", segments=seg, closed=True,
             subsurf=0, close_bottom=False, close_top=False)
    for y in ((1.153,) if lod else (1.178, 1.153)):
        add_torus("r_vambrace_rim", G(0.335, y, 0.120 + (1.178 - y) * 2.2),
                  0.059, 0.005, "klingon_bronze_dark",
                  rot=(D(88), 0.0, 0.0),
                  major_segments=12 if lod else 14,
                  minor_segments=5 if lod else 5)
    if not lod:
        for k in range(3):
            add_box("r_vambrace_plate",
                    G(0.335, 1.166 - 0.004 * k, 0.150 + 0.030 * k),
                    (0.072, 0.012, 0.080), "klingon_armour",
                    rot=(D(82), 0.0, 0.0), bevel=0.003, split=None)
    # glove cuff
    add_torus("r_glove_cuff", G(0.335, 1.145, 0.240),
              0.047, 0.010, "klingon_leather",
              rot=(D(88), 0.0, 0.0),
              major_segments=12 if lod else 20,
              minor_segments=5 if lod else 7)
    # fist wrapped around the pistol grip
    add_sphere("r_fist", G(0.335, 1.108, 0.328),
               (0.043, 0.056, 0.048), "klingon_leather",
               segments=seg, rings=max(5, seg // 2))
    add_box("r_hand_plate", G(0.335, 1.140, 0.332),
            (0.072, 0.060, 0.014), "klingon_armour_light",
            rot=(0.0, D(78), 0.0), bevel=0.004, split=None)
    if lod:
        add_box("r_fingers", G(0.335, 1.075, 0.350),
                (0.075, 0.060, 0.050), "klingon_leather",
                bevel=0.008, split=None)
    else:
        for i in range(4):
            y = 1.090 + (i - 1.5) * 0.016
            add_finger("r_finger",
                       G(0.307, y, 0.315),
                       G(0.295, y, 0.350),
                       G(0.313, y, 0.378),
                       0.0085, 0.0060, "klingon_leather", sides=6)
        add_finger("r_thumb",
                   G(0.360, 1.148, 0.300),
                   G(0.380, 1.120, 0.330),
                   G(0.370, 1.090, 0.352),
                   0.010, 0.0065, "klingon_leather", sides=6)
        for i in range(4):
            y = 1.090 + (i - 1.5) * 0.016
            add_sphere("r_knuckle_stud", G(0.288, y, 0.354),
                       (0.0035, 0.0035, 0.0035), "klingon_bronze",
                       segments=6, rings=4)
    add_disruptor(lod=lod)


# ----------------------------------------------------------------------------
# legs and boots
# ----------------------------------------------------------------------------

def build_leg(side, lod=False):
    seg = 10 if lod else 18
    x = side * 0.112
    hip = G(x, 0.930, 0.000)
    knee = G(side * 0.120, 0.535, 0.010)
    ankle = G(side * 0.122, 0.145, 0.010)
    upper_part = "leg_l_upper" if side < 0 else "leg_r_upper"
    lower_part = "leg_l_lower" if side < 0 else "leg_r_lower"

    set_part(upper_part)
    add_sphere("hip", hip, (0.090, 0.090, 0.075),
               "klingon_armour", segments=seg, rings=max(5, seg // 2))
    add_cone_between("thigh", hip, knee, 0.088, 0.068,
                     "klingon_armour", segments=seg)
    # front thigh plate, bronze rivets and a leather strap
    add_box("thigh_plate", G(x, 0.770, 0.095),
            (0.135, 0.030, 0.200), "klingon_armour_light",
            rot=(D(-6), 0.0, 0.0), bevel=0.010, bevel_segments=2, split=None)
    add_box("thigh_plate_lower", G(x, 0.640, 0.082),
            (0.110, 0.024, 0.110), "klingon_armour_light",
            rot=(D(-10), 0.0, 0.0), bevel=0.006, split=None)
    add_torus("thigh_strap", G(x, 0.840, 0.000),
              0.091, 0.008, "klingon_leather",
              scale=(1.0, 0.98, 1.0),
              major_segments=12 if lod else 22,
              minor_segments=5 if lod else 7)
    if not lod:
        for z in (0.720, 0.825):
            add_sphere("thigh_rivet", G(x, z, 0.116),
                       (0.005, 0.005, 0.005), "klingon_bronze",
                       segments=8, rings=5)
        add_box("thigh_buckle", G(x, 0.840, 0.094),
                (0.030, 0.034, 0.014), "klingon_bronze",
                bevel=0.003, split=None)

    set_part(lower_part)
    add_sphere("knee", knee, (0.073, 0.073, 0.070),
               "klingon_armour_dark", segments=seg, rings=max(5, seg // 2))
    add_cone_between("calf", knee, ankle, 0.070, 0.052,
                     "klingon_armour_dark", segments=seg)
    # knee guard with a short bronze spike
    add_box("knee_guard", G(side * 0.120, 0.535, 0.100),
            (0.116, 0.028, 0.105), "klingon_armour_light",
            rot=(D(7), 0.0, 0.0), bevel=0.010, bevel_segments=2, split=None)
    add_cone_between("knee_spike",
                     G(side * 0.120, 0.535, 0.128),
                     G(side * 0.120, 0.540, 0.160),
                     0.026, 0.008, "klingon_bronze_dark", segments=6)
    # shin plate
    add_box("shin_plate", G(side * 0.121, 0.330, 0.095),
            (0.104, 0.028, 0.200), "klingon_armour_light",
            rot=(D(-5), 0.0, 0.0), bevel=0.008, bevel_segments=2, split=None)
    if not lod:
        add_box("shin_trim", G(side * 0.121, 0.405, 0.112),
                (0.080, 0.014, 0.018), "klingon_bronze",
                bevel=0.002, split=None)

    # heavy leather boot
    add_loft("boot",
             [(side * 0.122, -0.035, 0.040, 0.078, 0.125),
              (side * 0.122, -0.030, 0.070, 0.083, 0.130),
              (side * 0.122, -0.020, 0.145, 0.076, 0.100),
              (side * 0.122, -0.010, 0.215, 0.070, 0.085),
              (side * 0.122, -0.005, 0.275, 0.078, 0.090)],
             "klingon_leather", segments=seg,
             subsurf=0, close_bottom=True, close_top=False)
    add_box("boot_sole", (side * 0.122, -0.045, 0.020),
            (0.166, 0.300, 0.040), "klingon_armour_dark",
            bevel=0.010, bevel_segments=2, split=None)
    add_box("toe_cap", (side * 0.122, -0.170, 0.064),
            (0.136, 0.082, 0.070), "klingon_bronze_dark",
            bevel=0.012, bevel_segments=2, split=None)
    add_torus("ankle_strap", G(side * 0.122, 0.185, 0.030),
              0.072, 0.010, "klingon_bronze_dark",
              scale=(1.0, 1.25, 1.0),
              major_segments=12 if lod else 16,
              minor_segments=4 if lod else 5)
    add_loft("boot_cuff",
             [(side * 0.122, -0.005, 0.262, 0.076, 0.090),
              (side * 0.122, 0.000, 0.310, 0.088, 0.102)],
             "klingon_leather", segments=seg, closed=True,
             subsurf=0, close_bottom=False, close_top=False)
    add_torus("boot_cuff_trim", (side * 0.122, 0.000, 0.310),
              0.088, 0.0055, "klingon_bronze",
              scale=(1.0, 1.16, 1.0),
              major_segments=12 if lod else 16,
              minor_segments=4 if lod else 5)
    if not lod:
        # toe studs and a couple of heavy sole rivets
        for k in (-1, 1):
            add_sphere("toe_stud", (side * 0.122 + k * 0.038,
                                   -0.207, 0.080),
                       (0.006, 0.005, 0.006), "klingon_bronze",
                       segments=8, rings=5)
        add_torus("boot_strap", G(side * 0.122, 0.250, 0.005),
                  0.073, 0.0075, "klingon_leather",
                  scale=(1.0, 1.10, 1.0),
                  major_segments=16, minor_segments=5)
        add_box("boot_strap_buckle", G(side * 0.122, 0.250, 0.076),
                (0.026, 0.022, 0.012), "klingon_bronze",
                bevel=0.002, bevel_segments=1, split=None)


def build_legs(lod=False):
    build_leg(-1, lod=lod)
    build_leg(1, lod=lod)


# ----------------------------------------------------------------------------
# bat'leth carried across the back
# ----------------------------------------------------------------------------

def build_weapon(lod=False):
    """Bat'leth in the back plane, centred on the torso-parented pivot.

    Pivot (game): (0.000, 1.300, -0.280).  The blade plane is roughly parallel
    to the back: it lies in Blender X/Z at y=+0.280, tilted 20 degrees so the
    weapon reads as a diagonal back carry rather than a flat cross.
    """
    set_part("weapon")
    center = G(0.0, 1.300, -0.280)
    ang = D(20)
    u = Vector((math.cos(ang), 0.0, math.sin(ang)))   # long blade axis
    w = Vector((math.sin(ang), 0.0, math.cos(ang)))   # in-plane curve
    n = Vector((0.0, 1.0, 0.0))                       # back normal

    widths = [0.018, 0.040, 0.058, 0.068, 0.064, 0.053, 0.038, 0.022, 0.008] \
        if not lod else [0.018, 0.052, 0.062, 0.040, 0.006]
    stations = len(widths)
    verts = []
    faces = []

    for side in (-1, 1):
        base = len(verts)
        for i in range(stations):
            t = i / (stations - 1)
            a = 0.055 + 0.380 * t
            b = 0.012 + 0.160 * (t ** 1.7)
            p = center + u * (side * a) + w * b
            wd = widths[i] * 0.5
            th = (0.011 * (1.0 - 0.55 * t) + 0.0025)
            verts.extend([
                p - w * wd,
                p - w * (wd * 0.34) + n * th,
                p + w * (wd * 0.34) + n * th,
                p + w * wd,
                p + w * (wd * 0.34) - n * th,
                p - w * (wd * 0.34) - n * th,
            ])
        for i in range(stations - 1):
            r0 = base + i * 6
            r1 = r0 + 6
            for k in range(6):
                j = (k + 1) % 6
                faces.append((r0 + k, r0 + j, r1 + j, r1 + k))
        # end caps (the base sits under the bolster)
        faces.append(tuple(reversed(range(base, base + 6))))
        end = base + (stations - 1) * 6
        faces.append(tuple(end + k for k in range(6)))

        if not lod:
            # dark fuller along the outer face of each wing
            pts = []
            for i in range(stations):
                t = i / (stations - 1)
                a = 0.055 + 0.380 * t
                b = 0.012 + 0.160 * (t ** 1.7)
                p = center + u * (side * a) + w * b
                th = (0.011 * (1.0 - 0.55 * t) + 0.0025)
                pts.append(p + n * (th + 0.0012))
            add_tube("blade_fuller", pts, 0.0032, "klingon_blade_dark",
                     sides=5, radii=[0.0045] + [0.0032] * (stations - 2)
                     + [0.0018])

    create_mesh("batleth_blades", verts, faces, "klingon_blade",
                smooth=True, split=32)

    # inner barbs: the two short points near the grip
    for side in (-1, 1):
        p0 = center + u * (side * 0.080) + w * 0.020
        p1 = center + u * (side * 0.135) + w * 0.145
        add_cone_between("batleth_barb", p0, p1,
                         0.016, 0.003, "klingon_blade_dark",
                         segments=6 if lod else 10)
    # central grip and bronze bolsters
    g0 = center - u * 0.085
    g1 = center + u * 0.085
    add_cone_between("batleth_grip", g0, g1, 0.017, 0.017,
                     "klingon_leather", segments=8 if lod else 12)
    for k in ((-1, 0, 1) if not lod else (0,)):
        gc = center + u * (k * 0.062)
        add_cone_between("batleth_ferrule", gc - u * 0.010, gc + u * 0.010,
                         0.021, 0.021, "klingon_bronze_dark",
                         segments=8 if lod else 12)
    for side in (-1, 1):
        add_box("batleth_bolster", center + u * (side * 0.078),
                (0.070, 0.036, 0.050), "klingon_bronze_dark",
                rot=(0.0, -ang, 0.0), bevel=0.004, split=None)
    # glowing gem on the outward face of the guard
    if not lod:
        add_torus("batleth_gem_ring", center + n * 0.020, 0.026, 0.006,
                  "klingon_bronze", rot=(D(90), 0.0, 0.0),
                  major_segments=16, minor_segments=6)
    add_sphere("batleth_gem", center + n * 0.023,
               (0.014, 0.008, 0.014), "klingon_energy",
               segments=6 if lod else 12, rings=4 if lod else 6)


# ----------------------------------------------------------------------------
# assembly / report / export
# ----------------------------------------------------------------------------

CANONICAL_PART_ORDER = [
    "pelvis", "torso", "head",
    "arm_l_upper", "arm_l_fore", "arm_r_upper", "arm_r_fore",
    "leg_l_upper", "leg_l_lower", "leg_r_upper", "leg_r_lower",
    "weapon",
]

# Game-space pivots (x right, y up, z forward); Blender is z-up / -y forward.
PART_PIVOTS = {
    "pelvis":      (0.000, 0.900, 0.000),
    "torso":       (0.000, 1.020, 0.000),
    "head":        (0.000, 1.530, 0.000),
    "arm_l_upper": (-0.220, 1.420, 0.000),
    "arm_l_fore":  (-0.280, 1.200, 0.020),
    "arm_r_upper": (0.220, 1.420, 0.000),
    "arm_r_fore":  (0.280, 1.200, 0.020),
    "leg_l_upper": (-0.110, 0.880, 0.000),
    "leg_l_lower": (-0.120, 0.510, 0.010),
    "leg_r_upper": (0.110, 0.880, 0.000),
    "leg_r_lower": (0.120, 0.510, 0.010),
    "weapon":      (0.000, 1.300, -0.280),
}

EXPECTED_PART_COUNTS = {"klingon_hd": 12, "klingon_lod": 12}
EXPECTED_TRIS_RANGE = {"klingon_hd": (20000, 40000),
                       "klingon_lod": (2000, 5000)}

PART_REPORT_LINES = []


def write_parts_report():
    path = os.path.join(PREVIEW_DIR, "parts_report.txt")
    with open(path, "w") as f:
        f.write("\n".join(PART_REPORT_LINES) + "\n")


def build_model(lod=False):
    global LOD_BUILD
    LOD_BUILD = lod
    bpy.ops.wm.read_factory_settings(use_empty=True)
    make_materials()
    ALL_PARTS.clear()
    build_legs(lod=lod)
    build_pelvis(lod=lod)
    build_torso(lod=lod)
    build_arm_left(lod=lod)
    build_arm_right(lod=lod)
    build_head(lod=lod)
    build_weapon(lod=lod)
    return finalize_model("klingon_lod" if lod else "klingon_hd")


def finalize_model(name):
    """Join ALL_PARTS by klingon_part tag and snap the feet to y=0."""
    groups = {}
    for obj in ALL_PARTS:
        tag = obj.get("klingon_part")
        if tag not in PART_PIVOTS:
            raise RuntimeError(f"{obj.name} has invalid klingon_part {tag!r}")
        groups.setdefault(tag, []).append(obj)
    parts = []
    for tag in CANONICAL_PART_ORDER:
        objs = groups.get(tag)
        if not objs:
            raise RuntimeError(f"{name}: missing part {tag}")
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


def part_tris(obj):
    return sum(max(0, len(p.vertices) - 2) for p in obj.data.polygons)


def disruptor_tip(parts):
    """Forward-most game-Z vertex of arm_r_fore, i.e. the muzzle tip."""
    fore = next(p for p in parts if p.name == "arm_r_fore")
    best = max((v.co for v in fore.data.vertices), key=lambda c: -c.y)
    return Vector((best.x, best.z, -best.y))


def verify_parts(stem, parts, lod=False):
    expected_count = EXPECTED_PART_COUNTS[stem]
    names = [p.name for p in parts]
    if len(parts) != expected_count:
        raise RuntimeError(f"{stem}: expected {expected_count} parts, "
                           f"got {len(parts)}")
    if names != CANONICAL_PART_ORDER:
        raise RuntimeError(f"{stem}: part order/name mismatch: {names}")
    for part in parts:
        if len(part.data.vertices) >= 65535:
            raise RuntimeError(f"{stem}/{part.name}: over u16 vertex limit")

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
        tris = part_tris(part)
        verts = len(part.data.vertices)
        total_tris += tris
        total_verts += verts
        for i in range(0, 6, 2):
            whole[i] = min(whole[i], bb[i])
            whole[i + 1] = max(whole[i + 1], bb[i + 1])
        pivot = PART_PIVOTS[part.name]
        # contract: pivot inside the part bbox expanded by 0.05
        ok = all(bb[i] - 0.05 <= pivot[i // 2] <= bb[i + 1] + 0.05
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
    deviations = []
    if whole[1] > 0.45:
        deviations.append(f"x max {whole[1]:+.3f} > +0.45 (bat'leth wing)")
    if whole[4] < -0.30:
        deviations.append(f"z min {whole[4]:+.3f} < -0.30 (back-mounted bat'leth)")
    if whole[5] > 0.45:
        deviations.append(f"z max {whole[5]:+.3f} > +0.45 (forward disruptor muzzle)")
    lines.append("deviations: "
                 + ("; ".join(deviations) if deviations else "none"))
    tip = disruptor_tip(parts)
    weapon_pivot = PART_PIVOTS["weapon"]
    lines.append(
        f"weapon pivot (game): ({weapon_pivot[0]:+.3f}, "
        f"{weapon_pivot[1]:+.3f}, {weapon_pivot[2]:+.3f})  parent: torso")
    lines.append(
        f"disruptor muzzle tip (game): ({tip.x:+.4f}, {tip.y:+.4f}, "
        f"{tip.z:+.4f})")
    lines.append(f"pivot check: "
                 f"{'PASS' if not failed else 'FAIL ' + ','.join(failed)}")
    lines.append("")

    for line in lines:
        print(line)
    PART_REPORT_LINES.extend(lines)
    write_parts_report()

    if failed:
        raise RuntimeError(f"{stem}: pivots outside part bbox: {failed}")

    lo, hi = EXPECTED_TRIS_RANGE[stem]
    if not lo <= total_tris <= hi:
        raise RuntimeError(f"{stem}: {total_tris} tris outside {lo}..{hi}")
    if abs(whole[2]) > 1e-4:
        raise RuntimeError(f"{stem}: min y is {whole[2]:.6f}, expected 0")
    height = whole[3] - whole[2]
    if not 1.75 <= height <= 1.90:
        raise RuntimeError(f"{stem}: height {height:.3f} out of range")
    if not -0.60 <= whole[0] and whole[1] <= 0.60:
        raise RuntimeError(f"{stem}: bbox x {whole[0]:.3f}.."
                           f"{whole[1]:.3f} out of range")
    # The bat'leth is the rear-most element and the held disruptor is the
    # front-most; both deliberately go beyond the old -0.30..0.45 guide.
    if not -0.45 <= whole[4] and whole[5] <= 0.80:
        raise RuntimeError(f"{stem}: bbox z {whole[4]:.3f}.."
                           f"{whole[5]:.3f} out of range")
    print(f"{stem}: height {height:.4f} m, bbox x {whole[0]:+.3f}.."
          f"{whole[1]:+.3f} z {whole[4]:+.3f}..{whole[5]:+.3f}")
    return whole, tip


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
    if len(obj_names) != len(expected_names) or \
            sorted(obj_names) != sorted(expected_names):
        raise RuntimeError(f"{stem}: exported object names {obj_names} do not "
                           f"match parts {expected_names}")
    if len(set(obj_names)) != len(obj_names):
        raise RuntimeError(f"{stem}: duplicate exported object names: "
                           f"{obj_names}")
    if any(n.endswith(tuple(f".{i:03d}" for i in range(1, 10)))
           for n in obj_names):
        raise RuntimeError(f"{stem}: exported object name has a suffix: "
                           f"{obj_names}")

    nv, nt, mn, mx, mtls = obj_stats(out_obj)
    print(f"\n=== {title} REPORT ===")
    print(f"OBJ: {out_obj}")
    print(f"MTL: {out_mtl}")
    print(f"objects ({len(obj_names)}): {', '.join(obj_names)}")
    print(f"exported vertices: {nv}")
    print(f"exported triangles: {nt}")
    print("bbox (game axes, x right / y up / z forward):")
    print(f"  x [{mn[0]:.5f}, {mx[0]:.5f}]  size {mx[0] - mn[0]:.5f}")
    print(f"  y [{mn[1]:.5f}, {mx[1]:.5f}]  size {mx[1] - mn[1]:.5f}")
    print(f"  z [{mn[2]:.5f}, {mx[2]:.5f}]  size {mx[2] - mn[2]:.5f}")
    print(f"materials: {', '.join(mtls)}")
    print("=== END REPORT ===\n")
    PART_REPORT_LINES.append(
        f"{stem} OBJ objects ({len(obj_names)}): {', '.join(obj_names)}")
    PART_REPORT_LINES.append(
        f"{stem} export: {nt} tris, {nv} verts, materials {len(mtls)}")
    PART_REPORT_LINES.append(
        f"{stem} export bbox: x {mn[0]:+.4f}..{mx[0]:+.4f}  "
        f"y {mn[1]:+.4f}..{mx[1]:+.4f}  z {mn[2]:+.4f}..{mx[2]:+.4f}")
    PART_REPORT_LINES.append("")
    write_parts_report()
    return mn, mx, nv, nt, mtls, obj_names


# ----------------------------------------------------------------------------
# optional fast Workbench preview
# ----------------------------------------------------------------------------

def render_preview():
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "MATERIAL"
    scene.display.shading.show_shadows = True
    scene.display.shading.show_cavity = True
    scene.display.shading.cavity_type = "WORLD"
    scene.display.shading.curvature_ridge_factor = 1.2
    scene.display.shading.curvature_valley_factor = 1.0
    scene.display.shading.show_specular_highlight = True
    scene.render.resolution_x = 760
    scene.render.resolution_y = 950
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.film_transparent = False

    world = bpy.data.worlds.new("klingon_preview_world")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if bg:
        bg.inputs[0].default_value = (0.025, 0.028, 0.033, 1.0)

    cam_data = bpy.data.cameras.new("klingon_camera")
    cam = bpy.data.objects.new("klingon_camera", cam_data)
    bpy.context.scene.collection.objects.link(cam)
    scene.camera = cam
    cam_data.lens = 62
    cam.location = Vector((1.9, -3.5, 1.55))
    target = Vector((0.0, 0.0, 1.0))
    cam.rotation_euler = (target - cam.location).to_track_quat(
        "-Z", "Y").to_euler()

    # neutral floor so the feet read against the background
    bpy.ops.mesh.primitive_plane_add(size=8, location=(0, 0, 0))
    floor = bpy.context.object
    floor.name = "preview_floor"
    fm = bpy.data.materials.new("preview_floor")
    fm.diffuse_color = (0.035, 0.038, 0.042, 1.0)
    floor.data.materials.append(fm)

    scene.render.filepath = os.path.join(PREVIEW_DIR, "klingon_hero.png")
    bpy.ops.render.render(write_still=True)
    print(f"rendered {scene.render.filepath}")


# ----------------------------------------------------------------------------
# main
# ----------------------------------------------------------------------------

def main():
    no_render = os.environ.get("KLINGON_NO_RENDER") == "1"
    variants = os.environ.get("KLINGON_VARIANTS", "hd,lod").split(",")

    summary = {}
    if "hd" in variants:
        parts = build_model(lod=False)
        summary["hd"] = verify_parts("klingon_hd", parts, lod=False)
        summary["hd_export"] = export_model(parts, "klingon_hd",
                                            "KLINGON WARRIOR HD")
    if "lod" in variants:
        parts = build_model(lod=True)
        summary["lod"] = verify_parts("klingon_lod", parts, lod=True)
        summary["lod_export"] = export_model(parts, "klingon_lod",
                                             "KLINGON WARRIOR LOD")

    if no_render:
        print("skipping preview render (KLINGON_NO_RENDER=1)")
        print("DONE")
        return

    # one fast Workbench hero shot of the HD build
    build_model(lod=False)
    render_preview()
    print("DONE")


if __name__ == "__main__":
    main()
