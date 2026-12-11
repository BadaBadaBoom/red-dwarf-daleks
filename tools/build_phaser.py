#!/usr/bin/env python3
"""Build a high-detail TOS Type-II phaser for Red Dwarf Daleks.

Blender convention here:
    +X = gun right, +Y = muzzle / forward, +Z = up.
The OBJ is exported with Blender's forward=-Z / up=+Y mapping, which turns
this into the game convention: muzzle -Z, up +Y, right +X.

Run:
    blender --background --python tools/build_phaser.py
Renders previews into target/phaser_preview and writes
assets/phaser_hd.obj + assets/phaser_hd.mtl.
"""

import bpy
import bmesh
import math
import os
from mathutils import Vector, Matrix, Euler

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSET_DIR = os.path.join(ROOT, "assets")
PREVIEW_DIR = os.path.join(ROOT, "target", "phaser_preview")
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
    "body":       ((72, 78, 84),    0.38, 0.46, 0.0),
    "body_dark":  ((40, 44, 49),    0.30, 0.50, 0.0),
    "silver":     ((158, 166, 172), 0.92, 0.22, 0.0),
    "grip":       ((27, 28, 30),    0.03, 0.80, 0.0),
    "tip":        ((255, 56, 15),   0.05, 0.35, 1.8),
    "amber":      ((255, 158, 26),  0.15, 0.30, 1.1),
    "energy":     ((64, 217, 255),  0.10, 0.28, 1.5),
}

MATS = {}
MAT_SRGB = {}


def make_materials():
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


def link_object(name, mesh, mat):
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    if mat is not None:
        obj.data.materials.append(MATS[mat] if isinstance(mat, str) else mat)
    ALL_PARTS.append(obj)
    return obj


def mesh_from_data(name, verts, faces, mat, *, bevel=0.0, segments=2,
                   smooth=True, split=45.0, recalc=True):
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.validate(verbose=False)
    if recalc:
        bm = bmesh.new()
        bm.from_mesh(me)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bm.to_mesh(me)
        bm.free()
    obj = link_object(name, me, mat)
    finish(obj, bevel=bevel, segments=segments, smooth=smooth, split=split)
    return obj


def finish(obj, *, bevel=0.0, segments=2, smooth=True, split=45.0):
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    # Apply any object-level rotation / scale so bevel widths are true.
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    if bevel and bevel > 0:
        mod = obj.modifiers.new("edge_bevel", "BEVEL")
        mod.width = bevel
        mod.segments = segments
        mod.limit_method = "ANGLE"
        mod.angle_limit = D(24.0)
        mod.miter_outer = "MITER_ARC"
        mod.use_clamp_overlap = True
        bpy.ops.object.modifier_apply(modifier=mod.name)
    if smooth:
        for p in obj.data.polygons:
            p.use_smooth = True
        if split is not None:
            mod = obj.modifiers.new("edge_split", "EDGE_SPLIT")
            mod.use_edge_angle = True
            mod.split_angle = D(split)
            mod.use_edge_sharp = True
            bpy.ops.object.modifier_apply(modifier=mod.name)
    obj.select_set(False)
    return obj


def add_box(name, loc, dims, mat, *, bevel=0.0018, segments=2,
            rot=(0, 0, 0), smooth=True, split=45.0):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    obj = bpy.context.object
    obj.name = name
    obj.dimensions = dims
    obj.data.materials.append(MATS[mat] if isinstance(mat, str) else mat)
    ALL_PARTS.append(obj)
    # Very thin rails and inserts only need a single chamfer edge.
    if min(dims) < 0.006:
        segments = min(segments, 1)
    finish(obj, bevel=bevel, segments=segments, smooth=smooth, split=split)
    return obj


def add_cylinder(name, loc, radius, depth, axis, mat, *,
                 verts=32, bevel=0.0007, segments=2, smooth=True):
    rot = {"Z": (0, 0, 0), "X": (0, D(90), 0), "Y": (D(90), 0, 0)}[axis]
    # Keep the silhouette round while holding the model inside the
    # 20k-40k triangle budget.
    verts = max(16, int(round(verts * 0.78)))
    bpy.ops.mesh.primitive_cylinder_add(
        vertices=verts, radius=radius, depth=depth, end_fill_type="NGON",
        location=loc, rotation=rot)
    obj = bpy.context.object
    obj.name = name
    obj.data.materials.append(MATS[mat] if isinstance(mat, str) else mat)
    ALL_PARTS.append(obj)
    finish(obj, bevel=bevel, segments=segments, smooth=smooth, split=35.0)
    return obj


def add_cone(name, loc, r1, r2, depth, axis, mat, *,
             verts=32, bevel=0.0006, segments=2):
    rot = {"Z": (0, 0, 0), "X": (0, D(90), 0), "Y": (D(-90), 0, 0)}[axis]
    bpy.ops.mesh.primitive_cone_add(
        vertices=verts, radius1=r1, radius2=r2, depth=depth,
        end_fill_type="NGON", location=loc, rotation=rot)
    obj = bpy.context.object
    obj.name = name
    obj.data.materials.append(MATS[mat] if isinstance(mat, str) else mat)
    ALL_PARTS.append(obj)
    finish(obj, bevel=bevel, segments=segments, smooth=True, split=35.0)
    return obj


def add_torus(name, loc, major, minor, axis, mat, *,
              major_segments=48, minor_segments=12, rot_extra=0.0):
    rot = {
        "Z": (0, 0, 0),
        "X": (0, D(90), 0),
        "Y": (D(90), 0, 0),
    }[axis]
    bpy.ops.mesh.primitive_torus_add(
        major_radius=major, minor_radius=minor,
        major_segments=major_segments, minor_segments=minor_segments,
        location=loc, rotation=rot)
    obj = bpy.context.object
    obj.name = name
    if rot_extra:
        obj.rotation_euler.rotate_axis("Z", rot_extra)
    obj.data.materials.append(MATS[mat] if isinstance(mat, str) else mat)
    ALL_PARTS.append(obj)
    finish(obj, bevel=0.0, smooth=True, split=None)
    return obj


def profile_prism(name, points, x0, x1, mat, **kwargs):
    """Extrude a closed (y, z) polygon between two x planes."""
    n = len(points)
    verts = [(x0, y, z) for (y, z) in points] + [(x1, y, z) for (y, z) in points]
    faces = [list(range(n)), list(range(n, 2 * n))[::-1]]
    for i in range(n):
        j = (i + 1) % n
        faces.append([i, j, n + j, n + i])
    return mesh_from_data(name, verts, faces, mat, **kwargs)


def superellipse(w, d, n, segments, z, cx=0.0, cy=0.0):
    pts = []
    for i in range(segments):
        a = TAU * i / segments
        c, s = math.cos(a), math.sin(a)
        x = math.copysign(abs(c) ** (2.0 / n), c) * w
        y = math.copysign(abs(s) ** (2.0 / n), s) * d
        pts.append((cx + x, cy + y, z))
    return pts


def loft(name, rings, mat, *, cap_start=True, cap_end=True, **kwargs):
    """rings is a list of equal-length lists of (x, y, z) points."""
    seg = len(rings[0])
    verts = []
    for ring in rings:
        verts.extend(ring)
    faces = []
    for r in range(len(rings) - 1):
        a = r * seg
        b = (r + 1) * seg
        for i in range(seg):
            j = (i + 1) % seg
            faces.append([a + i, a + j, b + j, b + i])
    if cap_start:
        faces.append(list(range(seg))[::-1])
    if cap_end:
        off = (len(rings) - 1) * seg
        faces.append(list(range(off, off + seg)))
    return mesh_from_data(name, verts, faces, mat, **kwargs)


def add_screw(name, loc, axis, mat="silver", *, r=0.0036, depth=0.0024,
              slot_angle=0.0):
    x, y, z = loc
    # loc is the surface point; sink the head halfway.
    off = {"X": (depth * 0.45, 0, 0), "Y": (0, depth * 0.45, 0),
           "Z": (0, 0, depth * 0.45)}[axis]
    if axis == "X" and x < 0:
        off = (-depth * 0.45, 0, 0)
    if axis == "Y" and y < 0:
        off = (0, -depth * 0.45, 0)
    if axis == "Z" and z < 0:
        off = (0, 0, -depth * 0.45)
    c = (x + off[0], y + off[1], z + off[2])
    head = add_cylinder(name + "_head", c, r, depth, axis, mat,
                        verts=20, bevel=0.0004, segments=2)
    # dark slot
    if axis == "X":
        sc = (c[0] + math.copysign(depth * 0.52, off[0]), c[1], c[2])
        dims = (0.0007, r * 1.55, r * 0.30)
        rot = (D(22) + slot_angle, 0, 0)
    elif axis == "Y":
        sc = (c[0], c[1] + math.copysign(depth * 0.52, off[1]), c[2])
        dims = (r * 1.55, 0.0007, r * 0.30)
        rot = (0, 0, D(22) + slot_angle)
    else:
        sc = (c[0], c[1], c[2] + math.copysign(depth * 0.52, off[2]))
        dims = (r * 0.30, r * 1.55, 0.0007)
        rot = (0, 0, D(22) + slot_angle)
    add_box(name + "_slot", sc, dims, "grip", bevel=0.00008,
            segments=1, rot=rot, smooth=False)
    return [head, bpy.data.objects.get(name + "_slot")]


def rounded_rect_points(cy, cz, hy, hz, r, seg=5):
    r = min(r, hy * 0.9, hz * 0.9)
    pts = []
    corners = [
        (cy + hy - r, cz - hz + r, -90, 0),
        (cy + hy - r, cz + hz - r, 0, 90),
        (cy - hy + r, cz + hz - r, 90, 180),
        (cy - hy + r, cz - hz + r, 180, 270),
    ]
    for cx, czc, a0, a1 in corners:
        for i in range(seg + 1):
            a = D(a0 + (a1 - a0) * i / seg)
            pts.append((cx + r * math.cos(a), czc + r * math.sin(a)))
    # remove duplicated corner points
    out = []
    for p in pts:
        if not out or (abs(p[0] - out[-1][0]) + abs(p[1] - out[-1][1])) > 1e-7:
            out.append(p)
    if (abs(out[0][0] - out[-1][0]) + abs(out[0][1] - out[-1][1])) < 1e-7:
        out.pop()
    return out


def rounded_frame(name, cy, cz, hy, hz, r, x0, x1, mat, *,
                  thickness=0.004, seg=5, bevel=0.0008):
    outer = rounded_rect_points(cy, cz, hy, hz, r, seg)
    inner = rounded_rect_points(cy, cz, hy - thickness, hz - thickness,
                                max(0.001, r - thickness * 0.7), seg)
    n = len(outer)
    assert len(inner) == n, (len(outer), len(inner))
    verts = ([(x0, y, z) for y, z in outer] +
             [(x1, y, z) for y, z in outer] +
             [(x0, y, z) for y, z in inner] +
             [(x1, y, z) for y, z in inner])
    faces = []
    O0, O1 = 0, n
    I0, I1 = 2 * n, 3 * n
    for i in range(n):
        j = (i + 1) % n
        faces.append([O0 + i, O0 + j, O1 + j, O1 + i])  # outer wall
        faces.append([I0 + j, I0 + i, I1 + i, I1 + j])  # inner wall
        faces.append([O0 + i, I0 + i, I0 + j, O0 + j])  # x0 cap
        faces.append([O1 + j, I1 + j, I1 + i, O1 + i])  # x1 cap
    return mesh_from_data(name, verts, faces, mat,
                          bevel=bevel, segments=2, smooth=True, split=45.0)


def add_tube_curve(name, pts, radius, mat, *, scale_x=1.0,
                   resolution=16, bevel_res=4):
    cu = bpy.data.curves.new(name + "_curve", type="CURVE")
    cu.dimensions = "3D"
    cu.resolution_u = resolution
    cu.bevel_depth = radius
    cu.bevel_resolution = bevel_res
    cu.fill_mode = "FULL"
    sp = cu.splines.new("BEZIER")
    sp.bezier_points.add(len(pts) - 1)
    for bp, p in zip(sp.bezier_points, pts):
        bp.co = Vector(p)
        bp.handle_left_type = "AUTO"
        bp.handle_right_type = "AUTO"
    sp.use_cyclic_u = True
    obj = bpy.data.objects.new(name, cu)
    bpy.context.scene.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.convert(target="MESH")
    obj = bpy.context.object
    obj.scale.x = scale_x
    obj.data.materials.append(MATS[mat])
    ALL_PARTS.append(obj)
    finish(obj, bevel=0.0, smooth=True, split=None)
    return obj


def diamond_stud(name, center, size_y, size_z, depth, mat, sign=1):
    """Small raised pyramid on a grip side, local coordinates."""
    x, y, z = center
    sy, sz = size_y, size_z
    base = [
        (x, y - sy, z),
        (x, y, z - sz),
        (x, y + sy, z),
        (x, y, z + sz),
    ]
    apex = (x + sign * depth, y, z)
    verts = base + [apex]
    faces = [
        [0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4],
        [0, 3, 2, 1],
    ]
    return mesh_from_data(name, verts, faces, mat, bevel=0.0,
                          smooth=False, recalc=True)


# ----------------------------------------------------------------------------
# build the phaser
# ----------------------------------------------------------------------------

def build_phaser():
    make_materials()

    # ---- central receiver / chassis -------------------------------------
    chassis_profile = [
        (0.238, 0.018), (0.243, 0.040), (0.222, 0.060),
        (0.175, 0.069), (-0.070, 0.069), (-0.098, 0.053),
        (-0.100, 0.006), (-0.070, -0.020), (0.135, -0.027),
        (0.190, -0.010), (0.230, 0.002),
    ]
    profile_prism("receiver_core", chassis_profile, -0.051, 0.051,
                  "body_dark", bevel=0.004, segments=2, smooth=True)

    # Main side armour: faceted plate, slightly inset outline against core.
    side_profile = [
        (0.205, 0.022), (0.212, 0.048), (0.190, 0.064),
        (0.140, 0.069), (-0.055, 0.069), (-0.083, 0.055),
        (-0.085, 0.010), (-0.058, -0.012), (0.120, -0.018),
        (0.180, -0.002),
    ]
    for s in (-1, 1):
        profile_prism(f"side_armour_{s}", side_profile,
                      s * 0.051, s * 0.061, "body",
                      bevel=0.0035, segments=2, smooth=True)

    # Lower silver rail.
    lower_rail = [
        (0.170, -0.013), (0.170, 0.001), (0.112, 0.001),
        (0.112, -0.013),
    ]
    for s in (-1, 1):
        profile_prism(f"lower_rail_{s}", lower_rail,
                      s * 0.061, s * 0.0645, "silver",
                      bevel=0.0008, segments=2, smooth=True)
    # Upper thin silver line between armour and top module.
    for s in (-1, 1):
        add_box(f"upper_rail_{s}", (s * 0.0585, 0.020, 0.0665),
                (0.004, 0.245, 0.003), "silver",
                bevel=0.0006, segments=2)

    # Dark seam lines pressed into the side panels.
    for s in (-1, 1):
        add_box(f"seam_h_{s}", (s * 0.0617, 0.035, 0.056),
                (0.0010, 0.235, 0.0016), "grip",
                bevel=0.00012, segments=1, smooth=False)
        for y in (-0.030, 0.070, 0.185):
            add_box(f"seam_v_{s}_{y}", (s * 0.0617, y, 0.048),
                    (0.0010, 0.0015, 0.025), "grip",
                    bevel=0.00012, segments=1, smooth=False)

    # ---- top phaser-1 module -------------------------------------------
    top_profile = [
        (0.170, 0.062), (0.164, 0.097), (0.150, 0.114),
        (-0.068, 0.114), (-0.088, 0.101), (-0.090, 0.072),
        (-0.075, 0.059), (0.155, 0.059),
    ]
    profile_prism("top_module", top_profile, -0.0385, 0.0385, "body",
                  bevel=0.0045, segments=3, smooth=True)
    # dark trim plate under the silver cap
    add_box("top_cap_trim", (0.0, 0.032, 0.1145),
            (0.070, 0.208, 0.005), "body_dark",
            bevel=0.0016, segments=2)
    add_box("top_cap", (0.0, 0.032, 0.1175),
            (0.063, 0.199, 0.008), "silver",
            bevel=0.0032, segments=3)
    # central raised spine and long dark panel lines
    add_box("top_spine", (0.0, 0.020, 0.1218),
            (0.022, 0.155, 0.0028), "silver",
            bevel=0.0012, segments=2)
    for x in (-0.021, 0.021):
        for y in (-0.058, 0.072):
            add_screw(f"top_screw_{x}_{y}", (x, y, 0.1215),
                      "Z", r=0.0027, depth=0.0015)
    for x in (-0.0105, 0.0105):
        add_box(f"top_groove_{x}", (x, 0.025, 0.1219),
                (0.0012, 0.150, 0.0010), "grip",
                bevel=0.00008, segments=1, smooth=False)
    # compact charge gauge let into the top cap
    add_box("top_gauge_frame", (0.0205, -0.010, 0.1219),
            (0.0145, 0.041, 0.0018), "grip",
            bevel=0.0006, segments=2)
    add_box("top_gauge_glass", (0.0205, -0.010, 0.1229),
            (0.0110, 0.034, 0.0009), "body_dark",
            bevel=0.0003, segments=1, smooth=False)
    for i in range(4):
        add_box(f"top_gauge_bar_{i}", (0.0205, -0.023 + i * 0.0088, 0.1235),
                (0.0080, 0.0042, 0.0008), "energy",
                bevel=0.0001, segments=1, smooth=False)

    # top module side rails and inset panels
    for s in (-1, 1):
        add_box(f"top_rail_{s}", (s * 0.0391, 0.020, 0.070),
                (0.0024, 0.205, 0.014), "silver",
                bevel=0.0008, segments=2)
        add_box(f"top_side_panel_{s}", (s * 0.0387, 0.008, 0.090),
                (0.0018, 0.105, 0.030), "body_dark",
                bevel=0.0012, segments=2)
        add_box(f"top_side_inner_{s}", (s * 0.0398, 0.008, 0.090),
                (0.0008, 0.094, 0.022), "grip",
                bevel=0.0004, segments=1, smooth=False)
        for yy in (-0.028, 0.001, 0.030):
            add_box(f"top_vent_{s}_{yy}", (s * 0.0402, yy, 0.090),
                    (0.0008, 0.0045, 0.016), "silver",
                    bevel=0.00025, segments=1, smooth=False)
    # small top-side round control (left) and cyan bar (right)
    add_cylinder("top_dial_bezel", (-0.0412, 0.071, 0.087), 0.0115, 0.0038,
                 "X", "silver", verts=28, bevel=0.0005)
    add_cylinder("top_dial", (-0.0432, 0.071, 0.087), 0.0088, 0.0028,
                 "X", "body_dark", verts=28, bevel=0.0004)
    add_box("top_dial_bar", (-0.0448, 0.071, 0.087),
            (0.0010, 0.0015, 0.0075), "amber",
            bevel=0.0002, segments=1, smooth=False)
    add_box("top_charge_well", (0.0396, 0.055, 0.087),
            (0.0012, 0.042, 0.007), "grip",
            bevel=0.0004, segments=2)
    for i in range(4):
        add_box(f"top_charge_{i}", (0.0402, 0.041 + i * 0.009, 0.087),
                (0.0010, 0.004, 0.004), "energy",
                bevel=0.0002, segments=1, smooth=False)

    # top module front emitter assembly (the little hand-phaser nose)
    add_cylinder("p1_collar", (0.0, 0.174, 0.088), 0.0215, 0.014, "Y",
                 "body_dark", verts=36, bevel=0.0012)
    add_cylinder("p1_ring1", (0.0, 0.185, 0.088), 0.0185, 0.010, "Y",
                 "silver", verts=36, bevel=0.0008)
    add_cylinder("p1_barrel", (0.0, 0.198, 0.088), 0.0120, 0.022, "Y",
                 "silver", verts=32, bevel=0.0005)
    add_cylinder("p1_muzzle", (0.0, 0.210, 0.088), 0.0155, 0.006, "Y",
                 "body_dark", verts=32, bevel=0.0006)
    add_cylinder("p1_lens_bezel", (0.0, 0.2135, 0.088), 0.0117, 0.003, "Y",
                 "silver", verts=32, bevel=0.0005)
    add_cylinder("p1_lens", (0.0, 0.2158, 0.088), 0.0080, 0.0022, "Y",
                 "amber", verts=28, bevel=0.0004)

    # rear status lamp on top module
    add_cylinder("top_rear_bezel", (0.0, -0.092, 0.094), 0.0135, 0.006, "Y",
                 "silver", verts=32, bevel=0.0007)
    add_cylinder("top_rear_lens", (0.0, -0.096, 0.094), 0.0092, 0.0028, "Y",
                 "amber", verts=28, bevel=0.0003)
    add_box("top_rear_dark", (0.0, -0.090, 0.075),
            (0.050, 0.008, 0.020), "grip",
            bevel=0.0008, segments=2)

    # sights: front blade + rear notch blocks
    front_sight_pts = [
        (0.118, 0.117), (0.143, 0.117), (0.140, 0.127),
        (0.132, 0.131), (0.122, 0.128),
    ]
    profile_prism("front_sight", front_sight_pts, -0.0040, 0.0040,
                  "silver", bevel=0.0006, segments=2, smooth=True)
    add_box("front_sight_face", (0.0, 0.143, 0.126),
            (0.004, 0.0015, 0.005), "grip",
            bevel=0.0002, segments=1, smooth=False)
    for s in (-1, 1):
        add_box(f"rear_sight_{s}", (s * 0.0125, -0.067, 0.1235),
                (0.012, 0.013, 0.012), "silver",
                bevel=0.0010, segments=2)
    add_box("rear_sight_bridge", (0.0, -0.073, 0.1210),
            (0.039, 0.008, 0.005), "body_dark",
            bevel=0.0006, segments=2)

    # ---- muzzle / emitter barrel ---------------------------------------
    # Game-alignment: emitter axis sits at (x=0, game y=0.058) and the
    # luminous muzzle is at game z=-0.352, exactly where the view-model
    # muzzle flash is drawn.
    BZ = 0.058
    add_cylinder("barrel_collar", (0.0, 0.247, BZ), 0.0430, 0.023, "Y",
                 "body_dark", verts=48, bevel=0.0018, segments=3)
    add_cylinder("barrel_collar_trim", (0.0, 0.259, BZ), 0.0445, 0.0065,
                 "Y", "silver", verts=48, bevel=0.0009)
    add_cylinder("barrel_collar_step", (0.0, 0.268, BZ), 0.0385, 0.018, "Y",
                 "body", verts=48, bevel=0.0012, segments=2)
    # radial slots around the collar step
    for i in range(10):
        a = TAU * i / 10 + 0.16
        r = 0.0372
        loc = (r * math.sin(a), 0.268, BZ + r * math.cos(a))
        add_box(f"collar_slot_{i}", loc, (0.0045, 0.019, 0.0060),
                "grip", bevel=0.0005, segments=1,
                rot=(0, a, 0), smooth=False)
    # barrel core and finned section
    add_cylinder("barrel_core", (0.0, 0.292, BZ), 0.0240, 0.052, "Y",
                 "silver", verts=40, bevel=0.0008)
    for i, y in enumerate((0.279, 0.297, 0.315)):
        add_cylinder(f"barrel_rib_{i}", (0.0, y, BZ), 0.0325, 0.0062, "Y",
                     "body_dark", verts=44, bevel=0.0009)
    # twelve radial cooling fins between the rings
    for i in range(12):
        a = TAU * i / 12 + 0.13
        r = 0.0285
        loc = (r * math.sin(a), 0.297, BZ + r * math.cos(a))
        add_box(f"barrel_fin_{i}", loc, (0.0030, 0.030, 0.0125),
                "silver", bevel=0.0006, segments=2,
                rot=(0, a, 0), smooth=True, split=35.0)
    # flared muzzle with a recessed emitter face
    add_cone("muzzle_flare", (0.0, 0.3255, BZ), 0.0255, 0.0360, 0.022,
             "Y", "silver", verts=48, bevel=0.0010, segments=2)
    add_cylinder("muzzle_neck", (0.0, 0.3380, BZ), 0.0352, 0.008, "Y",
                 "silver", verts=44, bevel=0.0006)
    add_cone("muzzle_crown", (0.0, 0.3454, BZ), 0.0352, 0.0372, 0.011,
             "Y", "silver", verts=48, bevel=0.0008, segments=2)
    add_cylinder("muzzle_face_dark", (0.0, 0.3492, BZ), 0.0300, 0.0032, "Y",
                 "grip", verts=40, bevel=0.0004)
    add_cylinder("muzzle_energy_ring", (0.0, 0.3498, BZ), 0.0180, 0.0022, "Y",
                 "energy", verts=36, bevel=0.0003)
    add_cylinder("muzzle_tip", (0.0, 0.3502, BZ), 0.0112, 0.0020, "Y",
                 "tip", verts=32, bevel=0.0003)
    add_cone("muzzle_tip_cone", (0.0, 0.3509, BZ), 0.0092, 0.0038, 0.0024,
             "Y", "tip", verts=28, bevel=0.0002)
    # Flare slots around the very muzzle.
    for i in range(8):
        a = TAU * i / 8 + 0.39
        r = 0.0325
        loc = (r * math.sin(a), 0.3315, BZ + r * math.cos(a))
        add_box(f"muzzle_slot_{i}", loc, (0.0035, 0.009, 0.0045),
                "grip", bevel=0.0003, segments=1,
                rot=(0, a, 0), smooth=False)

    # nose side vent banks
    for s in (-1, 1):
        add_box(f"vent_frame_{s}", (s * 0.0622, 0.222, 0.046),
                (0.0036, 0.040, 0.036), "silver",
                bevel=0.0012, segments=2)
        add_box(f"vent_recess_{s}", (s * 0.0642, 0.222, 0.046),
                (0.0012, 0.032, 0.028), "grip",
                bevel=0.0004, segments=1, smooth=False)
        for i in range(4):
            add_box(f"vent_slot_{s}_{i}", (s * 0.0651, 0.2115 + i * 0.0070, 0.046),
                    (0.0008, 0.0030, 0.024), "body_dark",
                    bevel=0.0002, segments=1, smooth=False,
                    rot=(D(-12), 0, 0))
        add_screw(f"vent_screw_{s}", (s * 0.0642, 0.243, 0.060), "X",
                  r=0.0027, depth=0.0018)
    # underbarrel rail
    add_box("underbarrel_block", (0.0, 0.232, -0.004),
            (0.044, 0.095, 0.016), "body_dark",
            bevel=0.0022, segments=2)
    add_box("underbarrel_plate", (0.0, 0.232, -0.0128),
            (0.034, 0.080, 0.0035), "silver",
            bevel=0.0010, segments=2)
    for i in range(3):
        add_box(f"underbarrel_slot_{i}", (0.0, 0.207 + i * 0.024, -0.0148),
                (0.018, 0.006, 0.0012), "grip",
                bevel=0.0002, segments=1, smooth=False)
    # small cyan sensor on lower left nose
    add_cylinder("nose_sensor_bezel", (-0.0560, 0.240, 0.010), 0.0090, 0.004, "X",
                 "silver", verts=24, bevel=0.0005)
    add_cylinder("nose_sensor", (-0.0590, 0.240, 0.010), 0.0060, 0.0020, "X",
                 "energy", verts=24, bevel=0.0003)

    # ---- side energy-cell windows --------------------------------------
    for s in (-1, 1):
        # dark cavity behind the glass
        add_box(f"cell_cavity_{s}", (s * 0.0628, 0.135, 0.033),
                (0.0040, 0.110, 0.046), "grip",
                bevel=0.0015, segments=2)
        add_box(f"cell_glass_{s}", (s * 0.0652, 0.135, 0.033),
                (0.0012, 0.090, 0.036), "body_dark",
                bevel=0.0010, segments=2)
        for i, zz in enumerate((0.0185, 0.0320, 0.0455)):
            add_box(f"cell_bar_{s}_{i}", (s * 0.0660, 0.135, zz),
                    (0.0009, 0.0755, 0.0046), "energy",
                    bevel=0.0003, segments=1, smooth=False)
        for i, yy in enumerate((0.100, 0.135, 0.170)):
            add_box(f"cell_sep_{s}_{i}", (s * 0.0665, yy, 0.032),
                    (0.0009, 0.0030, 0.030), "silver",
                    bevel=0.0002, segments=1, smooth=False)
        rounded_frame(f"cell_frame_{s}", 0.135, 0.033, 0.066, 0.031,
                      0.0105, s * 0.0605, s * 0.0685, "silver",
                      thickness=0.0050, seg=5, bevel=0.0008)
        # corner screws around the frame
        for yy, zz in ((0.080, 0.008), (0.190, 0.008),
                       (0.080, 0.058), (0.190, 0.058)):
            add_screw(f"cell_screw_{s}_{yy}_{zz}", (s * 0.0690, yy, zz),
                      "X", r=0.0025, depth=0.0016)
        # small warning light above frame
        add_cylinder(f"cell_led_bezel_{s}", (s * 0.0626, 0.203, 0.040),
                     0.0066, 0.0032, "X", "silver",
                     verts=20, bevel=0.0004)
        add_cylinder(f"cell_led_{s}", (s * 0.0644, 0.203, 0.040),
                     0.0040, 0.0018, "X", "amber",
                     verts=20, bevel=0.0002)

    # ---- right-side power dial and controls ----------------------------
    # dial on the left side, behind the cell window
    add_cylinder("power_dial_bezel", (-0.0620, -0.028, 0.042), 0.0205, 0.0050,
                 "X", "silver", verts=36, bevel=0.0007)
    add_cylinder("power_dial_face", (-0.0652, -0.028, 0.042), 0.0172, 0.0042,
                 "X", "amber", verts=36, bevel=0.0005)
    add_cylinder("power_dial_inner", (-0.0674, -0.028, 0.042), 0.0115, 0.0022,
                 "X", "silver", verts=32, bevel=0.0003)
    add_box("power_dial_pointer", (-0.0688, -0.028, 0.049),
            (0.0010, 0.0025, 0.0080), "grip",
            bevel=0.0002, segments=1, smooth=False)
    for i in range(18):
        a = TAU * i / 18
        r = 0.0185
        loc = (-0.0682, -0.028 + r * math.sin(a), 0.042 + r * math.cos(a))
        add_box(f"dial_knurl_{i}", loc, (0.0045, 0.0028, 0.0024),
                "body_dark", bevel=0.0003, segments=1,
                rot=(a, 0, 0), smooth=False)
    # side selector / safety on right
    add_box("selector_base", (0.0618, -0.035, 0.021),
            (0.0030, 0.030, 0.016), "silver",
            bevel=0.0008, segments=2)
    add_box("selector_lever", (0.0648, -0.030, 0.024),
            (0.0034, 0.016, 0.006), "silver",
            bevel=0.0012, segments=2, rot=(D(-28), 0, 0))
    add_box("selector_slot", (0.0662, -0.035, 0.021),
            (0.0009, 0.021, 0.002), "grip",
            bevel=0.0001, segments=1, smooth=False)
    add_box("selector_amber", (0.0664, -0.043, 0.017),
            (0.0012, 0.004, 0.003), "amber",
            bevel=0.0002, segments=1, smooth=False)
    # red-orange arming button by the rear
    add_cylinder("arm_button_bezel", (0.0628, -0.071, 0.045), 0.0095, 0.004, "X",
                 "silver", verts=24, bevel=0.0005)
    add_cylinder("arm_button", (0.0650, -0.071, 0.045), 0.0068, 0.0035, "X",
                 "tip", verts=24, bevel=0.0004)
    # left-side silver rocker and tiny energy strip
    add_box("rocker_base", (-0.0620, -0.070, 0.028),
            (0.0030, 0.024, 0.020), "silver",
            bevel=0.0008, segments=2)
    add_box("rocker_upper", (-0.0641, -0.070, 0.0335),
            (0.0030, 0.020, 0.006), "body_dark",
            bevel=0.0008, segments=2, rot=(D(-8), 0, 0))
    add_box("rocker_lower", (-0.0641, -0.070, 0.0225),
            (0.0030, 0.020, 0.006), "body_dark",
            bevel=0.0008, segments=2, rot=(D(8), 0, 0))
    add_box("rocker_led", (-0.0658, -0.079, 0.0335),
            (0.0010, 0.0025, 0.0025), "energy",
            bevel=0.0002, segments=1, smooth=False)
    # panel screws on the rear shoulders
    for s in (-1, 1):
        for yy, zz in ((0.030, 0.006), (0.030, 0.060), (-0.060, 0.060)):
            add_screw(f"rear_panel_screw_{s}_{yy}_{zz}",
                      (s * 0.0620, yy, zz), "X",
                      r=0.0030, depth=0.0017)

    # ---- rear plate, lanyard and bumper --------------------------------
    add_box("rear_plate", (0.0, -0.098, 0.030),
            (0.086, 0.011, 0.074), "body_dark",
            bevel=0.0040, segments=3)
    add_box("rear_plate_silver", (0.0, -0.104, 0.030),
            (0.056, 0.005, 0.047), "silver",
            bevel=0.0024, segments=2)
    add_box("rear_plate_inset", (0.0, -0.107, 0.030),
            (0.034, 0.0020, 0.026), "grip",
            bevel=0.0012, segments=2)
    for s in (-1, 1):
        for zz in (0.012, 0.048):
            add_screw(f"rear_plate_screw_{s}_{zz}", (s * 0.020, -0.108, zz),
                      "Y", r=0.0028, depth=0.0018)
    add_torus("lanyard_ring", (0.0, -0.103, 0.003), 0.0140, 0.0034, "X",
              "silver", major_segments=32, minor_segments=8)
    add_box("lanyard_mount", (0.0, -0.099, 0.010),
            (0.020, 0.016, 0.020), "body_dark",
            bevel=0.0020, segments=2)
    # rubber rear bumper
    add_box("rear_bumper", (0.0, -0.096, -0.011),
            (0.058, 0.012, 0.014), "grip",
            bevel=0.0035, segments=3)

    # ---- trigger guard and trigger ------------------------------------
    guard_pts = [
        (0.0, -0.010, -0.020), (0.045, -0.006, -0.062),
        (0.088, 0.004, -0.092), (0.125, 0.018, -0.071),
        (0.132, 0.034, -0.036), (0.113, 0.040, -0.014),
    ]
    # re-order to a closed loop around the trigger (y, z), x=0
    guard_pts = [
        (-0.002, -0.015), (0.050, -0.002), (0.090, -0.018),
        (0.117, -0.050), (0.112, -0.076), (0.075, -0.087),
        (0.035, -0.074), (0.002, -0.048),
    ]
    add_tube_curve("trigger_guard",
                   [(0.0, y, z) for (y, z) in guard_pts],
                   0.0048, "silver", scale_x=1.45,
                   resolution=18, bevel_res=3)
    # trigger blade, with a curved finger face
    trig_pts = [
        (0.043, -0.013), (0.057, -0.020), (0.071, -0.043),
        (0.068, -0.055), (0.059, -0.052), (0.047, -0.031),
        (0.039, -0.016),
    ]
    profile_prism("trigger_blade", trig_pts, -0.0065, 0.0065,
                  "silver", bevel=0.0011, segments=2, smooth=True)
    for i in range(3):
        add_box(f"trigger_groove_{i}", (0.0, 0.061 + i * 0.0045, -0.033 - i * 0.006),
                (0.0145, 0.0010, 0.0011), "grip",
                bevel=0.0001, segments=1, smooth=False,
                rot=(D(-30), 0, 0))
    add_cylinder("trigger_pivot", (0.0, 0.040, -0.012), 0.0078, 0.0150, "X",
                 "body_dark", verts=24, bevel=0.0005)
    add_screw("trigger_pin", (0.0078, 0.040, -0.012), "X",
              r=0.0030, depth=0.0015)
    # guard anchor blocks at the receiver
    add_box("guard_anchor_rear", (0.0, 0.002, -0.021),
            (0.022, 0.022, 0.016), "body_dark",
            bevel=0.0020, segments=2)
    add_box("guard_anchor_front", (0.0, 0.112, -0.028),
            (0.022, 0.020, 0.014), "body_dark",
            bevel=0.0018, segments=2)

    # ---- grip ----------------------------------------------------------
    grip_angle = D(-19.5)
    grip_top = Vector((0.0, -0.004, -0.010))
    M_grip = Matrix.Translation(grip_top) @ Matrix.Rotation(grip_angle, 4, "X")

    grip_rings = []
    grip_sections = [
        (0.026, 0.0315, 0.0400, 0.0000),
        (0.000, 0.0340, 0.0435, 0.0000),
        (-0.045, 0.0358, 0.0460, 0.0010),
        (-0.090, 0.0372, 0.0468, 0.0020),
        (-0.135, 0.0362, 0.0452, 0.0014),
        (-0.176, 0.0342, 0.0420, 0.0000),
        (-0.188, 0.0325, 0.0400, -0.0006),
    ]
    for z, hw, hd, yoff in grip_sections:
        grip_rings.append(superellipse(hw, hd, 5.2, 24, z, cy=yoff))
    grip_main = loft("grip_main", grip_rings, "grip",
                     bevel=0.0020, segments=2, smooth=True, split=38.0)
    grip_main.matrix_world = M_grip @ grip_main.matrix_world

    # Wrap-around rib bands.
    grip_rib_z = [-0.036, -0.054, -0.072, -0.090, -0.108, -0.126,
                  -0.144, -0.162]
    for i, z in enumerate(grip_rib_z):
        # interpolate section scale at this height
        t = max(0.0, min(1.0, (-z - 0.0) / 0.188))
        hw = 0.0340 + 0.0030 * math.sin(math.pi * t) + 0.0008
        hd = 0.0435 + 0.0030 * math.sin(math.pi * t) + 0.0008
        rings = [
            superellipse(hw, hd, 5.2, 24, z - 0.0025, cy=0.0010),
            superellipse(hw, hd, 5.2, 24, z + 0.0025, cy=0.0010),
        ]
        rib = loft(f"grip_rib_{i}", rings, "grip",
                   bevel=0.0007, segments=1, smooth=True, split=50.0)
        rib.matrix_world = M_grip @ rib.matrix_world

    # Side grip panels with diamond checkering.
    for s in (-1, 1):
        panel = add_box(f"grip_panel_{s}", (s * 0.0380, 0.0005, -0.103),
                        (0.0042, 0.052, 0.108), "grip",
                        bevel=0.0024, segments=2)
        panel.matrix_world = M_grip @ panel.matrix_world
        # 4 x 8 diamond pattern
        for row in range(8):
            z = -0.058 - row * 0.0112
            for col in range(4):
                y = -0.0195 + col * 0.0128
                if row % 2:
                    y += 0.0064
                if abs(y) > 0.025:
                    continue
                d = diamond_stud(f"checker_{s}_{row}_{col}",
                                 (s * 0.0402, y, z), 0.0042, 0.0045,
                                 0.0017, "grip", sign=s)
                d.matrix_world = M_grip @ d.matrix_world
        # oval silver medallion at the lower side panel
        med = add_cylinder(f"grip_medallion_{s}", (s * 0.0412, 0.0005, -0.165),
                           0.0100, 0.0026, "X", "silver",
                           verts=28, bevel=0.0005)
        med.matrix_world = M_grip @ med.matrix_world
        dot = add_cylinder(f"grip_medallion_dot_{s}", (s * 0.0427, 0.0005, -0.165),
                           0.0042, 0.0012, "X", "amber",
                           verts=20, bevel=0.0002)
        dot.matrix_world = M_grip @ dot.matrix_world

    # Grip top collar and backstrap insert.
    collar = add_box("grip_collar", (0.0, 0.0, -0.010),
                     (0.077, 0.092, 0.014), "body_dark",
                     bevel=0.0032, segments=3)
    collar.matrix_world = M_grip @ collar.matrix_world
    backstrap = add_box("backstrap", (0.0, 0.046, -0.104),
                        (0.032, 0.0060, 0.090), "silver",
                        bevel=0.0018, segments=2)
    backstrap.matrix_world = M_grip @ backstrap.matrix_world
    for i in range(6):
        z = -0.068 - i * 0.0140
        rib = add_box(f"backstrap_rib_{i}", (0.0, 0.0495, z),
                      (0.026, 0.0022, 0.0042), "body_dark",
                      bevel=0.0005, segments=1, smooth=False)
        rib.matrix_world = M_grip @ rib.matrix_world

    # front strap ribs (finer, metal-capped)
    for i in range(7):
        z = -0.043 - i * 0.0160
        rib = add_box(f"frontstrap_rib_{i}", (0.0, -0.0435, z),
                      (0.054, 0.0020, 0.0050), "grip",
                      bevel=0.0006, segments=1, smooth=True, split=60.0)
        rib.matrix_world = M_grip @ rib.matrix_world

    # bottom cap, silver base and lanyard stud
    cap = add_box("grip_cap", (0.0, 0.0005, -0.198),
                  (0.074, 0.091, 0.019), "body_dark",
                  bevel=0.0045, segments=3)
    cap.matrix_world = M_grip @ cap.matrix_world
    cap_plate = add_box("grip_cap_plate", (0.0, 0.0005, -0.2075),
                        (0.060, 0.076, 0.005), "silver",
                        bevel=0.0020, segments=2)
    cap_plate.matrix_world = M_grip @ cap_plate.matrix_world
    stud = add_cylinder("grip_cap_stud", (0.0, 0.0005, -0.2115),
                        0.0125, 0.004, "Z", "silver",
                        verts=28, bevel=0.0005)
    stud.matrix_world = M_grip @ stud.matrix_world
    for s in (-1, 1):
        sc = add_screw(f"grip_cap_screw_{s}", (s * 0.022, 0.0005, -0.2103),
                       "Z", r=0.0026, depth=0.0016)
        for part in sc:
            part.matrix_world = M_grip @ part.matrix_world

    # thumb rest / hammer shroud at the rear of the grip junction
    add_box("thumb_rest", (0.0, -0.067, 0.003),
            (0.050, 0.028, 0.018), "body_dark",
            bevel=0.0028, segments=3)
    add_box("thumb_rest_plate", (0.0, -0.069, 0.012),
            (0.032, 0.013, 0.005), "silver",
            bevel=0.0010, segments=2)

    # ---- small greebles / markings ------------------------------------
    # low rails on top of the receiver, either side of the top module
    for s in (-1, 1):
        add_box(f"receiver_top_pad_{s}", (s * 0.027, 0.185, 0.0675),
                (0.020, 0.055, 0.006), "body_dark",
                bevel=0.0018, segments=2)
        add_box(f"receiver_top_pad_silver_{s}", (s * 0.027, 0.185, 0.0710),
                (0.013, 0.041, 0.0028), "silver",
                bevel=0.0008, segments=2)
    # tiny vent grille on the rear shoulders
    for s in (-1, 1):
        for i in range(3):
            add_box(f"shoulder_vent_{s}_{i}", (s * 0.0618, -0.055 + i * 0.008, 0.052),
                    (0.0008, 0.0045, 0.008), "grip",
                    bevel=0.00015, segments=1, smooth=False)

    return finish_join()


def finish_join():
    # select every mesh part and join into one object
    bpy.ops.object.select_all(action="DESELECT")
    meshes = [o for o in ALL_PARTS if o.name in bpy.data.objects and o.type == "MESH"]
    for o in meshes:
        o.select_set(True)
    bpy.context.view_layer.objects.active = meshes[0]
    bpy.ops.object.join()
    obj = bpy.context.object
    obj.name = "TOS_TypeII_Phaser_HD"
    obj.data.name = "TOS_TypeII_Phaser_HD"

    # triangulate and apply, as required by the game loader / u16 indices
    mod = obj.modifiers.new("triangulate", "TRIANGULATE")
    mod.quad_method = "BEAUTY"
    mod.ngon_method = "BEAUTY"
    bpy.ops.object.modifier_apply(modifier=mod.name)

    # clean tiny duplicate verts within each shell without merging separate
    # coincident parts (threshold is deliberately tiny)
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-7)
    bm.to_mesh(obj.data)
    bm.free()

    obj.location = (0, 0, 0)
    obj.rotation_euler = (0, 0, 0)
    obj.scale = (1, 1, 1)
    return obj


# ----------------------------------------------------------------------------
# export and stats
# ----------------------------------------------------------------------------

def write_canonical_mtl(path):
    lines = ["# TOS Type-II phaser HD - canonical palette for Red Dwarf Daleks",
             "# Kd values are the sRGB palette bytes from src/models.rs / 255.",
             ""]
    for name, (rgb, metal, _rough, emit) in MAT_DEFS.items():
        r, g, b = [c / 255.0 for c in rgb]
        lines.append(f"newmtl {name}")
        lines.append("Ka 0.000 0.000 0.000")
        lines.append(f"Kd {r:.6f} {g:.6f} {b:.6f}")
        # Specular tint follows the material; metals get a brighter Ks.
        ks = 0.55 if metal > 0.7 else (0.28 if metal > 0.4 else 0.10)
        lines.append(f"Ks {ks:.3f} {ks:.3f} {ks:.3f}")
        lines.append(f"Ns {max(8.0, (1.0 - _rough) * 240.0):.1f}")
        lines.append("d 1.000000")
        lines.append("illum 2" if metal > 0.7 else "illum 1")
        if emit > 0:
            lum = min(1.0, 0.35 + emit * 0.10)
            lines.append(f"Ke {r * lum:.6f} {g * lum:.6f} {b * lum:.6f}")
        lines.append("")
    with open(path, "w") as f:
        f.write("\n".join(lines))


def export_and_report(obj):
    out_obj = os.path.join(ASSET_DIR, "phaser_hd.obj")
    out_mtl = os.path.join(ASSET_DIR, "phaser_hd.mtl")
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
    write_canonical_mtl(out_mtl)

    verts = []
    tris = 0
    mtls = []
    with open(out_obj) as f:
        for line in f:
            if line.startswith("v "):
                verts.append(tuple(float(x) for x in line.split()[1:4]))
            elif line.startswith("f "):
                # fan-triangulate in case the exporter emitted polys
                n = len(line.split()) - 1
                tris += max(0, n - 2)
            elif line.startswith("usemtl "):
                name = line.split(maxsplit=1)[1].strip()
                if name not in mtls:
                    mtls.append(name)
    mn = [min(v[i] for v in verts) for i in range(3)]
    mx = [max(v[i] for v in verts) for i in range(3)]
    print("\n=== PHASER HD REPORT ===")
    print(f"OBJ: {out_obj}")
    print(f"MTL: {out_mtl}")
    print(f"exported vertices: {len(verts)}")
    print(f"exported triangles: {tris}")
    print(f"blender mesh verts: {len(obj.data.vertices)}")
    print(f"blender mesh tris: {len(obj.data.polygons)}")
    print("bbox (game axes, x right / y up / z forward):")
    print(f"  x [{mn[0]:.5f}, {mx[0]:.5f}]  size {mx[0]-mn[0]:.5f}")
    print(f"  y [{mn[1]:.5f}, {mx[1]:.5f}]  size {mx[1]-mn[1]:.5f}")
    print(f"  z [{mn[2]:.5f}, {mx[2]:.5f}]  size {mx[2]-mn[2]:.5f}")
    print(f"materials: {', '.join(mtls)}")
    print(f"material count: {len(mtls)}")
    print("=== END REPORT ===\n")
    return mn, mx


# ----------------------------------------------------------------------------
# preview render
# ----------------------------------------------------------------------------

def setup_render():
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = int(os.environ.get("PHASER_SAMPLES", "32"))
    scene.cycles.use_denoising = True
    scene.cycles.denoiser = "OPENIMAGEDENOISE"
    scene.cycles.max_bounces = 6
    scene.render.resolution_x = 1200
    scene.render.resolution_y = 900
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = False
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"

    world = bpy.data.worlds.new("studio_world")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    bg.inputs[0].default_value = (0.035, 0.038, 0.043, 1.0)
    bg.inputs[1].default_value = 1.0

    # matte studio floor, only visible in the hero/muzzle views
    bpy.ops.mesh.primitive_plane_add(size=12, location=(0, 0, -0.26))
    floor = bpy.context.object
    floor.name = "studio_floor"
    fm = bpy.data.materials.new("studio_floor")
    fm.use_nodes = True
    bsdf = fm.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (0.040, 0.043, 0.047, 1)
    bsdf.inputs["Roughness"].default_value = 0.68
    bsdf.inputs["Metallic"].default_value = 0.0
    floor.data.materials.append(fm)
    floor.hide_render = True

    def area(name, loc, energy, size, color=(1, 1, 1), target=(0, 0, 0.0)):
        data = bpy.data.lights.new(name, "AREA")
        data.energy = energy
        data.shape = "DISK"
        data.size = size
        data.color = color
        obj = bpy.data.objects.new(name, data)
        bpy.context.scene.collection.objects.link(obj)
        obj.location = loc
        direction = Vector(target) - obj.location
        obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
        return obj

    area("key", (1.35, 1.55, 1.45), 360, 2.0, (1.0, 0.97, 0.93))
    area("fill", (-1.55, 0.75, 0.55), 110, 2.4, (0.82, 0.88, 1.0))
    area("rim", (-0.15, -1.35, 1.10), 260, 1.3, (0.9, 0.95, 1.0))
    area("front_fill", (0.10, 1.7, 0.25), 90, 1.5, (0.95, 0.97, 1.0))

    # camera
    cam_data = bpy.data.cameras.new("preview_camera")
    cam = bpy.data.objects.new("preview_camera", cam_data)
    bpy.context.scene.collection.objects.link(cam)
    scene.camera = cam
    scene.render.film_transparent = False
    return cam, floor


def look_at(cam, loc, target, up="Y"):
    cam.location = loc
    direction = Vector(target) - Vector(loc)
    cam.rotation_euler = direction.to_track_quat("-Z", up).to_euler()


def render_view(cam, floor, name, loc, target, *, lens=70,
                ortho=None, floor_visible=False, up="Y"):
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
    wanted = os.environ.get("PHASER_VIEWS", "all")
    def want(name):
        return wanted == "all" or name in wanted.split(",")

    # Hero 3/4 from front-right, looking slightly down.
    if want("hero"):
        render_view(cam, floor, "phaser_hero",
                    (0.86, 1.02, 0.50), (0.0, 0.115, -0.025),
                    lens=74, floor_visible=True)
    # Side orthographic, muzzle to the right.
    if want("side"):
        render_view(cam, floor, "phaser_side",
                    (0.95, 0.117, -0.038), (0.0, 0.117, -0.038),
                    ortho=0.54, floor_visible=False)
    # Top orthographic, rolled to a landscape composition.
    if want("top"):
        render_view(cam, floor, "phaser_top",
                    (0.0, 0.117, 0.95), (0.0, 0.117, 0.0),
                    ortho=0.54, floor_visible=False, up="X")
    # Muzzle / emitter close-up.
    if want("muzzle"):
        render_view(cam, floor, "phaser_muzzle",
                    (0.26, 0.60, 0.145), (0.0, 0.315, 0.058),
                    lens=90, floor_visible=True)


# ----------------------------------------------------------------------------
# main
# ----------------------------------------------------------------------------

def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    # make sure Cycles addon is enabled
    try:
        bpy.context.preferences.addons["cycles"].module
    except Exception:
        bpy.ops.preferences.addon_enable(module="cycles")

    obj = build_phaser()
    mn, mx = export_and_report(obj)

    if os.environ.get("PHASER_NO_RENDER") == "1":
        print("skipping preview renders (PHASER_NO_RENDER=1)")
        return

    # The previews should not change geometry: just add studio props.
    cam, floor = setup_render()
    render_previews(cam, floor)
    print("DONE")


if __name__ == "__main__":
    main()
