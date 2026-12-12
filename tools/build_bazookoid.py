#!/usr/bin/env python3
"""Build the high-detail Red Dwarf Bazookoid (Level 1 player weapon).

Blender convention here:
    +X = gun right, +Y = muzzle / forward, +Z = up.
The OBJ is exported with Blender's forward=-Z / up=+Y mapping, which turns
this into the game convention: muzzle -Z, up +Y, right +X.

The mesh is authored with its grip base at game Y = 0 and the origin under the
rear pistol grip, so the existing first-person gun transform seats the weapon
below the camera with the receiver in the lower-right of the view.  It is a
heavy two-handed energy rifle: thick rectangular receiver, vented side armour,
a reinforced barrel cage around exposed glowing coils, a flared muzzle, fixed
stock, rear pistol grip and a forward vertical grip.

Run:
    blender --background --python tools/build_bazookoid.py
Writes assets/bazookoid_hd.obj + assets/bazookoid_hd.mtl and previews/report
under target/bazookoid_preview/.
"""

import bpy
import bmesh
import math
import os
import re
from mathutils import Vector, Matrix

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSET_DIR = os.path.join(ROOT, "assets")
PREVIEW_DIR = os.path.join(ROOT, "target", "bazookoid_preview")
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


# Material names map onto the palette in src/obj.rs.  Do not invent names:
# the game resolves colours from these exact strings.
# name: (sRGB palette colour, metallic, roughness, emission strength)
MAT_DEFS = {
    "body":              ((72, 78, 84),    0.38, 0.46, 0.0),
    "body_dark":         ((40, 44, 49),    0.30, 0.50, 0.0),
    "silver":            ((158, 166, 172), 0.92, 0.22, 0.0),
    "grip":              ((27, 28, 30),    0.03, 0.80, 0.0),
    "canary_yellow":     ((206, 158, 42),  0.25, 0.42, 0.0),
    "canary_yellow_dark": ((140, 98, 22),  0.25, 0.50, 0.0),
    "energy":            ((64, 217, 255),  0.10, 0.28, 0.8),
    "amber":             ((255, 158, 26),  0.15, 0.30, 0.55),
    "tip":               ((255, 56, 15),   0.05, 0.35, 0.7),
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
    # One chamfer row is enough at view-model scale.  Very thin decal plates
    # skip the bevel entirely; their edges are too small to read and the
    # saved triangles go into the large silhouettes.
    if min(dims) < 0.010:
        bevel = 0.0
        smooth = False
    segments = 1
    finish(obj, bevel=bevel, segments=segments, smooth=smooth, split=split)
    return obj


def add_cylinder(name, loc, radius, depth, axis, mat, *,
                 verts=28, bevel=0.0007, segments=2, smooth=True):
    rot = {"Z": (0, 0, 0), "X": (0, D(90), 0), "Y": (D(90), 0, 0)}[axis]
    verts = min(verts, 20)
    segments = min(segments, 1)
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
             verts=28, bevel=0.0006, segments=2):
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
              major_segments=32, minor_segments=8):
    rot = {
        "Z": (0, 0, 0),
        "X": (0, D(90), 0),
        "Y": (D(90), 0, 0),
    }[axis]
    major_segments = min(major_segments, 20)
    minor_segments = min(minor_segments, 5)
    bpy.ops.mesh.primitive_torus_add(
        major_radius=major, minor_radius=minor,
        major_segments=major_segments, minor_segments=minor_segments,
        location=loc, rotation=rot)
    obj = bpy.context.object
    obj.name = name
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


def add_screw(name, loc, axis, mat="silver", *, r=0.0032, depth=0.0022,
              slot_angle=0.0):
    x, y, z = loc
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
                        verts=10, bevel=0.0003, segments=1)
    if axis == "X":
        sc = (c[0] + math.copysign(depth * 0.52, off[0]), c[1], c[2])
        dims = (0.0006, r * 1.55, r * 0.30)
        rot = (D(22) + slot_angle, 0, 0)
    elif axis == "Y":
        sc = (c[0], c[1] + math.copysign(depth * 0.52, off[1]), c[2])
        dims = (r * 1.55, 0.0006, r * 0.30)
        rot = (0, 0, D(22) + slot_angle)
    else:
        sc = (c[0], c[1], c[2] + math.copysign(depth * 0.52, off[2]))
        dims = (r * 0.30, r * 1.55, 0.0006)
        rot = (0, 0, D(22) + slot_angle)
    add_box(name + "_slot", sc, dims, "grip", bevel=0.00006,
            segments=1, rot=rot, smooth=False)
    return head


def add_tube_curve(name, pts, radius, mat, *, scale_x=1.0,
                   resolution=14, bevel_res=3):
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


def hazard_triangle(name, x, cy, cz, size, mat="canary_yellow"):
    """Flat warning triangle on a side plate, pointing up."""
    pts = [
        (cy - size * 0.60, cz + size * 0.38),
        (cy + size * 0.60, cz + size * 0.38),
        (cy, cz - size * 0.62),
    ]
    sign = 1.0 if x >= 0 else -1.0
    x0, x1 = x, x + sign * 0.0015
    return profile_prism(name, pts, x0, x1, mat,
                         bevel=0.00012, segments=1, smooth=False)


# ----------------------------------------------------------------------------
# build the bazookoid
# ----------------------------------------------------------------------------

def build_bazookoid():
    make_materials()

    # ---- receiver -------------------------------------------------------
    # Thick rectangular core with a clipped rear and a tapered front nose.
    receiver_profile = [
        (-0.075, 0.112), (-0.090, 0.132), (-0.090, 0.220),
        (-0.072, 0.244), (0.250, 0.244), (0.275, 0.226),
        (0.282, 0.198), (0.272, 0.120), (0.250, 0.102),
        (0.205, 0.096), (-0.050, 0.096), (-0.068, 0.100),
    ]
    profile_prism("receiver_core", receiver_profile, -0.051, 0.051,
                  "body_dark", bevel=0.0040, segments=2, smooth=True)

    # Layered side armour, slightly inset from the core silhouette.
    side_profile = [
        (-0.068, 0.122), (-0.079, 0.138), (-0.079, 0.212),
        (-0.062, 0.232), (0.240, 0.232), (0.260, 0.216),
        (0.264, 0.195), (0.252, 0.130), (0.232, 0.115),
        (0.210, 0.112), (-0.040, 0.112),
    ]
    for s in (-1, 1):
        profile_prism(f"side_armour_{s}", side_profile,
                      s * 0.051, s * 0.0595, "body",
                      bevel=0.0030, segments=2, smooth=True)

    # Lower chassis rail and its silver wear strip.
    add_box("lower_rail", (0.0, 0.100, 0.0925),
            (0.094, 0.330, 0.017), "body_dark",
            bevel=0.0030, segments=2)
    add_box("lower_rail_silver", (0.0, 0.100, 0.0810),
            (0.066, 0.280, 0.006), "silver",
            bevel=0.0012, segments=2)
    for i in range(4):
        add_box(f"lower_rail_slot_{i}", (0.0, 0.000 + i * 0.060, 0.0800),
                (0.032, 0.012, 0.0012), "grip",
                bevel=0.0001, segments=1, smooth=False)

    # Top cover, rail and Picatinny-style teeth.
    add_box("top_cover", (0.0, 0.095, 0.2505),
            (0.096, 0.340, 0.015), "body_dark",
            bevel=0.0028, segments=2)
    add_box("top_rail", (0.0, 0.095, 0.2600),
            (0.038, 0.320, 0.006), "silver",
            bevel=0.0009, segments=2)
    for i in range(7):
        add_box(f"top_rail_tooth_{i}", (0.0, -0.040 + i * 0.048, 0.2645),
                (0.034, 0.0085, 0.004), "grip",
                bevel=0.0002, segments=1, smooth=False)

    # Side panel seams and inset armour.
    for s in (-1, 1):
        add_box(f"side_inset_{s}", (s * 0.0597, 0.030, 0.176),
                (0.0016, 0.155, 0.075), "body_dark",
                bevel=0.0010, segments=2)
        for zz in (0.145, 0.208):
            add_box(f"side_seam_h_{s}_{zz}", (s * 0.0606, 0.020, zz),
                    (0.0012, 0.150, 0.0016), "grip",
                    bevel=0.0001, segments=1, smooth=False)
        for yy in (-0.030, 0.055, 0.140):
            add_box(f"side_seam_v_{s}_{yy}", (s * 0.0606, yy, 0.177),
                    (0.0012, 0.0018, 0.083), "grip",
                    bevel=0.0001, segments=1, smooth=False)
        for yy, zz in ((0.090, 0.150), (0.195, 0.150), (0.090, 0.205)):
            add_screw(f"receiver_screw_{s}_{yy}_{zz}",
                      (s * 0.0606, yy, zz), "X", r=0.0029, depth=0.0018)

    # Front vent banks: silver frame, dark throat, four angled slats.
    for s in (-1, 1):
        add_box(f"vent_frame_{s}", (s * 0.0600, 0.218, 0.175),
                (0.0040, 0.056, 0.064), "silver",
                bevel=0.0012, segments=2)
        add_box(f"vent_recess_{s}", (s * 0.0622, 0.218, 0.175),
                (0.0014, 0.046, 0.052), "grip",
                bevel=0.0004, segments=1, smooth=False)
        for i in range(4):
            add_box(f"vent_slat_{s}_{i}", (s * 0.0631, 0.198 + i * 0.0133, 0.175),
                    (0.0010, 0.0055, 0.044), "body_dark",
                    bevel=0.00018, segments=1, smooth=False,
                    rot=(D(-10), 0, 0))
        add_screw(f"vent_screw_{s}", (s * 0.0624, 0.246, 0.203), "X",
                  r=0.0025, depth=0.0016)

    # Hazard chevrons on the forward shoulders.
    for s in (-1, 1):
        add_box(f"hazard_plate_{s}", (s * 0.0601, 0.252, 0.142),
                (0.0016, 0.048, 0.042), "body_dark",
                bevel=0.0006, segments=1, smooth=False)
        for i in range(3):
            stripe_mat = "canary_yellow_dark" if i == 1 else "canary_yellow"
            add_box(f"hazard_stripe_{s}_{i}",
                    (s * 0.0612, 0.238 + i * 0.0135, 0.142),
                    (0.0012, 0.0075, 0.040), stripe_mat,
                    bevel=0.00012, segments=1, smooth=False,
                    rot=(D(34), 0, 0))

    # Warning triangle decals, one per side.
    for s in (-1, 1):
        hazard_triangle(f"warning_triangle_{s}", s * 0.0608, 0.165, 0.204,
                        0.030)
        add_box(f"warning_mark_{s}", (s * 0.0625, 0.165, 0.201),
                (0.0010, 0.0032, 0.014), "grip",
                bevel=0.00008, segments=1, smooth=False)

    # Right-side ejection port and heavy charging handle.
    add_box("ejection_frame", (0.0600, 0.055, 0.213),
            (0.0040, 0.070, 0.038), "silver",
            bevel=0.0012, segments=2)
    add_box("ejection_inset", (0.0620, 0.055, 0.213),
            (0.0012, 0.058, 0.027), "grip",
            bevel=0.0004, segments=1, smooth=False)
    add_box("charging_handle", (0.0715, 0.030, 0.218),
            (0.022, 0.026, 0.011), "silver",
            bevel=0.0018, segments=2)
    add_cylinder("charging_knob", (0.0840, 0.022, 0.218), 0.0110, 0.016,
                 "X", "body_dark", verts=20, bevel=0.0012)
    add_box("charging_tip", (0.0925, 0.022, 0.218),
            (0.0030, 0.012, 0.008), "canary_yellow",
            bevel=0.0008, segments=2)

    # Right-side round charge gauge.
    add_cylinder("gauge_bezel", (0.0600, 0.050, 0.178), 0.0210, 0.008,
                 "X", "silver", verts=28, bevel=0.0007)
    add_cylinder("gauge_face", (0.0645, 0.050, 0.178), 0.0172, 0.004,
                 "X", "body_dark", verts=28, bevel=0.0005)
    add_box("gauge_needle", (0.0670, 0.050, 0.185),
            (0.0012, 0.0026, 0.0130), "tip",
            bevel=0.00012, segments=1, smooth=False, rot=(D(18), 0, 0))
    for i, a in enumerate((-0.62, -0.20, 0.20, 0.62)):
        add_box(f"gauge_tick_{i}",
                (0.0668, 0.050 + 0.0140 * math.sin(a),
                 0.178 + 0.0140 * math.cos(a)),
                (0.0009, 0.0022, 0.0042), "amber",
                bevel=0.00008, segments=1, smooth=False, rot=(a, 0, 0))

    # ---- rear status lamp and stock ------------------------------------
    add_cylinder("rear_lamp_bezel", (0.0, -0.091, 0.230), 0.0140, 0.007, "Y",
                 "silver", verts=24, bevel=0.0006)
    add_cylinder("rear_lamp", (0.0, -0.095, 0.230), 0.0090, 0.003, "Y",
                 "amber", verts=24, bevel=0.0003)
    add_box("rear_lamp_hood", (0.0, -0.089, 0.242),
            (0.038, 0.020, 0.010), "body_dark",
            bevel=0.0012, segments=2)

    # Fixed stock: central beam, armoured cheeks, rubber butt pad.
    add_box("stock_beam", (0.0, -0.135, 0.175),
            (0.082, 0.135, 0.095), "body",
            bevel=0.0045, segments=2)
    for s in (-1, 1):
        add_box(f"stock_cheek_{s}", (s * 0.0435, -0.130, 0.178),
                (0.011, 0.112, 0.076), "body_dark",
                bevel=0.0028, segments=2)
        add_box(f"stock_inset_{s}", (s * 0.0495, -0.130, 0.178),
                (0.0014, 0.080, 0.048), "grip",
                bevel=0.0007, segments=1, smooth=False)
        add_box(f"stock_stripe_{s}", (s * 0.0505, -0.155, 0.208),
                (0.0012, 0.050, 0.011), "canary_yellow",
                bevel=0.00012, segments=1, smooth=False)
        for yy in (-0.175, -0.095):
            add_screw(f"stock_screw_{s}_{yy}", (s * 0.0505, yy, 0.165),
                      "X", r=0.0030, depth=0.0017)
    add_box("stock_top", (0.0, -0.125, 0.235),
            (0.062, 0.105, 0.026), "body_dark",
            bevel=0.0028, segments=2)
    add_box("stock_top_pad", (0.0, -0.125, 0.250),
            (0.050, 0.090, 0.006), "grip",
            bevel=0.0015, segments=2)
    add_box("butt_pad", (0.0, -0.212, 0.170),
            (0.095, 0.022, 0.125), "grip",
            bevel=0.0060, segments=3)
    for i, zz in enumerate((0.130, 0.170, 0.210)):
        add_box(f"butt_rib_{i}", (0.0, -0.224, zz),
                (0.084, 0.004, 0.012), "body_dark",
                bevel=0.0008, segments=1, smooth=False)
    add_box("stock_sling_mount", (0.0, -0.190, 0.130),
            (0.050, 0.018, 0.018), "body_dark",
            bevel=0.0018, segments=2)
    add_torus("stock_sling_loop", (0.048, -0.190, 0.130), 0.0110, 0.0028,
              "X", "silver", major_segments=20, minor_segments=6)

    # Hazard label low on the stock.
    add_box("stock_warning_plate", (-0.0500, -0.170, 0.145),
            (0.0014, 0.028, 0.022), "canary_yellow",
            bevel=0.0004, segments=1, smooth=False)
    for i in range(2):
        add_box(f"stock_warning_slash_{i}", (-0.0510, -0.176 + i * 0.012, 0.145),
                (0.0010, 0.0045, 0.025), "grip",
                bevel=0.00008, segments=1, smooth=False,
                rot=(D(36), 0, 0))

    # ---- rear pistol grip ----------------------------------------------
    grip_angle = D(-18.0)
    M_grip = (Matrix.Translation((0.0, -0.018, 0.1347)) @
              Matrix.Rotation(grip_angle, 4, "X"))
    grip_sections = [
        (0.010, 0.0280, 0.0350, 0.0000),
        (0.000, 0.0300, 0.0380, 0.0000),
        (-0.030, 0.0310, 0.0400, 0.0008),
        (-0.060, 0.0308, 0.0392, 0.0012),
        (-0.088, 0.0294, 0.0372, 0.0010),
        (-0.108, 0.0272, 0.0342, 0.0005),
        (-0.118, 0.0252, 0.0315, 0.0000),
    ]
    grip_rings = [superellipse(hw, hd, 5.2, 16, z, cy=yoff)
                  for z, hw, hd, yoff in grip_sections]
    grip = loft("grip_main", grip_rings, "grip",
                bevel=0.0022, segments=1, smooth=True, split=38.0)
    grip.matrix_world = M_grip @ grip.matrix_world

    # Wrap-around grip bands.
    for i, z in enumerate((-0.026, -0.046, -0.066, -0.086, -0.104)):
        t = max(0.0, min(1.0, (-z - 0.0) / 0.118))
        hw = 0.0300 + 0.0012 * math.sin(math.pi * t)
        hd = 0.0380 + 0.0016 * math.sin(math.pi * t) + 0.0007
        rings = [superellipse(hw, hd, 5.2, 16, z - 0.0022, cy=0.0008),
                 superellipse(hw, hd, 5.2, 16, z + 0.0022, cy=0.0008)]
        rib = loft(f"grip_rib_{i}", rings, "grip",
                   bevel=0.0006, segments=1, smooth=True, split=55.0)
        rib.matrix_world = M_grip @ rib.matrix_world

    # Checkered side panels, backstrap and silver butt.
    for s in (-1, 1):
        panel = add_box(f"grip_panel_{s}", (s * 0.0315, 0.0005, -0.060),
                        (0.0028, 0.045, 0.065), "grip",
                        bevel=0.0014, segments=2)
        panel.matrix_world = M_grip @ panel.matrix_world
        stripe = add_box(f"grip_stripe_{s}", (s * 0.0328, 0.0000, -0.105),
                         (0.0009, 0.038, 0.006), "canary_yellow",
                         bevel=0.0001, segments=1, smooth=False)
        stripe.matrix_world = M_grip @ stripe.matrix_world
    backstrap = add_box("grip_backstrap", (0.0, -0.0395, -0.060),
                        (0.030, 0.005, 0.080), "silver",
                        bevel=0.0010, segments=2)
    backstrap.matrix_world = M_grip @ backstrap.matrix_world
    for i in range(4):
        rib = add_box(f"backstrap_rib_{i}", (0.0, -0.0425, -0.033 - i * 0.017),
                      (0.024, 0.0018, 0.0045), "body_dark",
                      bevel=0.0003, segments=1, smooth=False)
        rib.matrix_world = M_grip @ rib.matrix_world
    cap = add_box("grip_cap", (0.0, 0.0, -0.122),
                  (0.060, 0.078, 0.014), "body_dark",
                  bevel=0.0035, segments=2)
    cap.matrix_world = M_grip @ cap.matrix_world
    cap_plate = add_box("grip_cap_plate", (0.0, 0.0, -0.130),
                        (0.046, 0.058, 0.004), "silver",
                        bevel=0.0012, segments=2)
    cap_plate.matrix_world = M_grip @ cap_plate.matrix_world

    # ---- trigger group --------------------------------------------------
    guard_pts = [
        (0.0, 0.012, 0.090), (0.0, 0.028, 0.058), (0.0, 0.065, 0.046),
        (0.0, 0.105, 0.054), (0.0, 0.122, 0.078), (0.0, 0.112, 0.094),
    ]
    add_tube_curve("trigger_guard", guard_pts, 0.0058, "silver",
                   scale_x=1.55, resolution=4, bevel_res=1)
    trigger_pts = [
        (0.070, 0.090), (0.061, 0.084), (0.055, 0.065),
        (0.060, 0.054), (0.070, 0.061), (0.075, 0.082),
    ]
    profile_prism("trigger_blade", trigger_pts, -0.0062, 0.0062,
                  "silver", bevel=0.0010, segments=2, smooth=True)
    for i in range(3):
        add_box(f"trigger_groove_{i}", (0.0, 0.063 + i * 0.0038, 0.073 - i * 0.005),
                (0.0135, 0.0010, 0.0012), "grip",
                bevel=0.00006, segments=1, smooth=False,
                rot=(D(-30), 0, 0))
    add_cylinder("trigger_pivot", (0.0, 0.069, 0.089), 0.0078, 0.0140, "X",
                 "body_dark", verts=18, bevel=0.0005)
    add_box("guard_anchor_rear", (0.0, 0.012, 0.095),
            (0.022, 0.024, 0.018), "body_dark",
            bevel=0.0018, segments=2)
    add_box("guard_anchor_front", (0.0, 0.115, 0.095),
            (0.022, 0.020, 0.016), "body_dark",
            bevel=0.0016, segments=2)

    # ---- forward vertical grip -----------------------------------------
    fore_angle = D(10.0)
    M_fore = (Matrix.Translation((0.0, 0.340, 0.128)) @
              Matrix.Rotation(fore_angle, 4, "X"))
    fore_sections = [
        (0.010, 0.0250, 0.0300, 0.0000),
        (0.000, 0.0270, 0.0325, 0.0000),
        (-0.030, 0.0288, 0.0345, 0.0008),
        (-0.062, 0.0284, 0.0340, 0.0012),
        (-0.092, 0.0264, 0.0318, 0.0008),
        (-0.112, 0.0242, 0.0290, 0.0000),
    ]
    fore_rings = [superellipse(hw, hd, 4.8, 16, z, cy=yoff)
                  for z, hw, hd, yoff in fore_sections]
    fore = loft("foregrip_main", fore_rings, "grip",
                bevel=0.0020, segments=1, smooth=True, split=38.0)
    fore.matrix_world = M_fore @ fore.matrix_world
    for i, z in enumerate((-0.022, -0.044, -0.066, -0.088, -0.104)):
        t = max(0.0, min(1.0, (-z) / 0.112))
        hw = 0.0270 + 0.0012 * math.sin(math.pi * t)
        hd = 0.0325 + 0.0016 * math.sin(math.pi * t) + 0.0007
        rings = [superellipse(hw, hd, 4.8, 16, z - 0.0022, cy=0.0008),
                 superellipse(hw, hd, 4.8, 16, z + 0.0022, cy=0.0008)]
        rib = loft(f"foregrip_rib_{i}", rings, "grip",
                   bevel=0.0006, segments=1, smooth=True, split=55.0)
        rib.matrix_world = M_fore @ rib.matrix_world
    band = add_box("foregrip_yellow_band", (0.0, 0.0, -0.008),
                   (0.0545, 0.066, 0.010), "canary_yellow",
                   bevel=0.0010, segments=2)
    band.matrix_world = M_fore @ band.matrix_world
    fore_cap = add_box("foregrip_cap", (0.0, 0.0, -0.114),
                       (0.050, 0.061, 0.014), "body_dark",
                       bevel=0.0028, segments=2)
    fore_cap.matrix_world = M_fore @ fore_cap.matrix_world
    add_box("foregrip_mount", (0.0, 0.340, 0.137),
            (0.052, 0.060, 0.028), "body_dark",
            bevel=0.0024, segments=2)
    for s in (-1, 1):
        for i in range(3):
            add_box(f"foregrip_slot_{s}_{i}",
                    (s * 0.0335, 0.326 + i * 0.014, 0.126),
                    (0.0010, 0.0050, 0.016), "body_dark",
                    bevel=0.0001, segments=1, smooth=False)

    # ---- top optic ------------------------------------------------------
    add_box("optic_base", (0.0, 0.115, 0.263),
            (0.060, 0.145, 0.012), "body_dark",
            bevel=0.0016, segments=2)
    add_box("optic_housing", (0.0, 0.115, 0.278),
            (0.060, 0.125, 0.024), "body",
            bevel=0.0035, segments=3)
    add_box("optic_top", (0.0, 0.115, 0.291),
            (0.050, 0.100, 0.006), "body_dark",
            bevel=0.0014, segments=2)
    add_cylinder("optic_front_bezel", (0.0, 0.181, 0.279), 0.0165, 0.010,
                 "Y", "silver", verts=28, bevel=0.0007)
    add_cylinder("optic_front_lens", (0.0, 0.1865, 0.279), 0.0120, 0.0028,
                 "Y", "energy", verts=28, bevel=0.00025)
    add_cylinder("optic_rear_bezel", (0.0, 0.050, 0.279), 0.0125, 0.010,
                 "Y", "silver", verts=24, bevel=0.0006)
    add_cylinder("optic_rear_lens", (0.0, 0.044, 0.279), 0.0085, 0.0028,
                 "Y", "energy", verts=24, bevel=0.00025)
    for s in (-1, 1):
        add_box(f"optic_wing_{s}", (s * 0.0355, 0.115, 0.280),
                (0.011, 0.110, 0.030), "body_dark",
                bevel=0.0020, segments=2)
        add_box(f"optic_clamp_{s}", (s * 0.0330, 0.078, 0.264),
                (0.012, 0.014, 0.016), "silver",
                bevel=0.0010, segments=2)
    add_box("optic_indicator", (0.0, 0.088, 0.2945),
            (0.010, 0.012, 0.003), "amber",
            bevel=0.0002, segments=1, smooth=False)

    # ---- front sight ----------------------------------------------------
    add_box("front_sight_base", (0.0, 0.520, 0.230),
            (0.050, 0.038, 0.020), "body_dark",
            bevel=0.0018, segments=2)
    add_torus("front_sight_hood", (0.0, 0.524, 0.250), 0.0195, 0.0042,
              "Y", "silver", major_segments=24, minor_segments=6)
    sight_pts = [
        (0.518, 0.232), (0.528, 0.232), (0.526, 0.264), (0.522, 0.266),
    ]
    profile_prism("front_sight_blade", sight_pts, -0.0030, 0.0030,
                  "silver", bevel=0.0004, segments=2, smooth=True)
    add_box("front_sight_face", (0.0, 0.529, 0.252),
            (0.0045, 0.0015, 0.014), "grip",
            bevel=0.0001, segments=1, smooth=False)

    # ---- reinforced barrel with exposed energy coils -------------------
    add_cylinder("barrel_collar", (0.0, 0.300, 0.175), 0.058, 0.050, "Y",
                 "body_dark", verts=32, bevel=0.0022, segments=2)
    add_cylinder("barrel_collar_rear_ring", (0.0, 0.272, 0.175), 0.060, 0.008,
                 "Y", "silver", verts=32, bevel=0.0008)
    add_cylinder("barrel_collar_front_ring", (0.0, 0.329, 0.175), 0.060, 0.010,
                 "Y", "silver", verts=32, bevel=0.0008)
    # Heavy radial locking lugs around the collar.
    for i in range(6):
        a = TAU * i / 6 + 0.20
        r = 0.0555
        add_box(f"barrel_lug_{i}",
                (r * math.sin(a), 0.300, 0.175 + r * math.cos(a)),
                (0.010, 0.032, 0.010), "body",
                bevel=0.0010, segments=2, rot=(0, a, 0))

    # Glowing core, interrupted by armoured sleeves.
    add_cylinder("energy_core", (0.0, 0.440, 0.175), 0.0325, 0.215, "Y",
                 "energy", verts=28, bevel=0.0004)
    for name, yy, depth, mat in (
            ("jacket_rear", 0.350, 0.042, "body"),
            ("jacket_mid", 0.419, 0.040, "body_dark"),
            ("jacket_front", 0.488, 0.042, "body")):
        add_cylinder(name, (0.0, yy, 0.175), 0.047, depth, "Y",
                     mat, verts=32, bevel=0.0018, segments=2)
    # Silver clamp rings frame the exposed coil gaps.
    for i, yy in enumerate((0.368, 0.402, 0.436, 0.470, 0.510)):
        add_cylinder(f"coil_clamp_{i}", (0.0, yy, 0.175), 0.050, 0.007, "Y",
                     "silver", verts=32, bevel=0.0007)
    # Four stacked energy coils, visible through the gaps.
    for i, yy in enumerate((0.378, 0.392, 0.446, 0.460)):
        add_torus(f"energy_coil_{i}", (0.0, yy, 0.175), 0.036, 0.0065,
                  "Y", "energy", major_segments=32, minor_segments=8)
    # Longitudinal cage ribs reinforce the jacket.
    for i in range(8):
        a = TAU * i / 8 + 0.19
        r = 0.0505
        mat = "silver" if i % 2 else "body_dark"
        add_box(f"barrel_cage_rib_{i}",
                (r * math.sin(a), 0.432, 0.175 + r * math.cos(a)),
                (0.010, 0.192, 0.012), mat,
                bevel=0.0008, segments=2, rot=(0, a, 0))
    # Clamp blocks where the cage meets the sleeve rings.
    for i, yy in enumerate((0.338, 0.526)):
        for k in range(4):
            a = TAU * k / 4 + 0.19
            r = 0.052
            add_box(f"cage_clamp_{i}_{k}",
                    (r * math.sin(a), yy, 0.175 + r * math.cos(a)),
                    (0.014, 0.012, 0.014), "silver",
                    bevel=0.0008, segments=2, rot=(0, a, 0))

    # Under-barrel handguard and vents.
    add_box("handguard", (0.0, 0.392, 0.133),
            (0.064, 0.190, 0.036), "body_dark",
            bevel=0.0030, segments=2)
    add_box("handguard_silver", (0.0, 0.392, 0.1165),
            (0.044, 0.160, 0.006), "silver",
            bevel=0.0012, segments=2)
    for s in (-1, 1):
        for i in range(4):
            add_box(f"handguard_vent_{s}_{i}",
                    (s * 0.0330, 0.330 + i * 0.035, 0.135),
                    (0.0012, 0.022, 0.014), "grip",
                    bevel=0.0001, segments=1, smooth=False)
    add_box("front_sling_mount", (0.040, 0.470, 0.130),
            (0.022, 0.020, 0.018), "body_dark",
            bevel=0.0016, segments=2)
    add_torus("front_sling_loop", (0.050, 0.470, 0.130), 0.0100, 0.0026,
              "X", "silver", major_segments=18, minor_segments=6)

    # ---- flared muzzle --------------------------------------------------
    add_cylinder("muzzle_collar", (0.0, 0.536, 0.175), 0.056, 0.032, "Y",
                 "body_dark", verts=32, bevel=0.0018, segments=2)
    add_cylinder("muzzle_hazard_band", (0.0, 0.539, 0.175), 0.0585, 0.014,
                 "Y", "canary_yellow", verts=32, bevel=0.0008)
    add_cylinder("muzzle_trim_ring", (0.0, 0.556, 0.175), 0.0575, 0.010, "Y",
                 "silver", verts=32, bevel=0.0007)
    add_cone("muzzle_flare", (0.0, 0.590, 0.175), 0.044, 0.072, 0.055,
             "Y", "body", verts=32, bevel=0.0014, segments=2)
    add_cylinder("muzzle_crown", (0.0, 0.625, 0.175), 0.0730, 0.016, "Y",
                 "silver", verts=32, bevel=0.0010)
    add_cylinder("muzzle_crown_dark", (0.0, 0.635, 0.175), 0.0580, 0.010, "Y",
                 "grip", verts=32, bevel=0.0005)
    add_cylinder("muzzle_emitter_ring", (0.0, 0.641, 0.175), 0.0400, 0.006, "Y",
                 "energy", verts=32, bevel=0.0003)
    add_cylinder("muzzle_emitter", (0.0, 0.646, 0.175), 0.0265, 0.005, "Y",
                 "tip", verts=28, bevel=0.0003)
    add_cone("muzzle_emitter_cone", (0.0, 0.6535, 0.175), 0.0260, 0.0100,
             0.012, "Y", "tip", verts=28, bevel=0.0002)
    # Flare relief cuts and crown vents.
    for i in range(8):
        a = TAU * i / 8 + 0.39
        r = 0.0605
        add_box(f"muzzle_flare_slot_{i}",
                (r * math.sin(a), 0.600, 0.175 + r * math.cos(a)),
                (0.0050, 0.026, 0.0060), "grip",
                bevel=0.0003, segments=1, smooth=False, rot=(0, a, 0))
    for i in range(6):
        a = TAU * i / 6 + 0.22
        r = 0.0655
        add_box(f"muzzle_crown_vent_{i}",
                (r * math.sin(a), 0.628, 0.175 + r * math.cos(a)),
                (0.0055, 0.011, 0.0050), "grip",
                bevel=0.0002, segments=1, smooth=False, rot=(0, a, 0))
    # Yellow index marks around the flare.
    for i in range(4):
        a = TAU * i / 4 + 0.5
        r = 0.0615
        add_box(f"muzzle_hazard_tick_{i}",
                (r * math.sin(a), 0.578, 0.175 + r * math.cos(a)),
                (0.0040, 0.018, 0.0035), "canary_yellow",
                bevel=0.0001, segments=1, smooth=False, rot=(0, a, 0))

    # ---- left-side energy cell / charge window -------------------------
    add_box("cell_mount", (-0.0615, 0.095, 0.183),
            (0.010, 0.105, 0.075), "silver",
            bevel=0.0016, segments=2)
    add_box("cell_housing", (-0.0700, 0.095, 0.183),
            (0.020, 0.110, 0.095), "body_dark",
            bevel=0.0035, segments=2)
    add_box("cell_top_cap", (-0.0700, 0.095, 0.234),
            (0.026, 0.115, 0.012), "body",
            bevel=0.0018, segments=2)
    add_box("cell_bottom_cap", (-0.0700, 0.095, 0.132),
            (0.026, 0.115, 0.012), "body",
            bevel=0.0018, segments=2)
    add_box("cell_glass", (-0.0808, 0.095, 0.183),
            (0.0020, 0.070, 0.052), "grip",
            bevel=0.0004, segments=1, smooth=False)
    # Silver window surround, four strips.
    add_box("cell_frame_top", (-0.0818, 0.095, 0.213),
            (0.0022, 0.082, 0.007), "silver",
            bevel=0.0006, segments=2)
    add_box("cell_frame_bottom", (-0.0818, 0.095, 0.153),
            (0.0022, 0.082, 0.007), "silver",
            bevel=0.0006, segments=2)
    for s in (-1, 1):
        add_box(f"cell_frame_side_{s}", (-0.0818, 0.095 + s * 0.041, 0.183),
                (0.0022, 0.007, 0.060), "silver",
                bevel=0.0006, segments=2)
    # Five charge bars: amber up to red at the top.
    for i in range(5):
        mat = "tip" if i >= 3 else "amber"
        add_box(f"cell_charge_bar_{i}",
                (-0.0822, 0.095, 0.161 + i * 0.0105),
                (0.0012, 0.064, 0.0060), mat,
                bevel=0.0001, segments=1, smooth=False)
    add_cylinder("cell_led_bezel", (-0.0810, 0.155, 0.224), 0.0065, 0.004,
                 "X", "silver", verts=16, bevel=0.0004)
    add_cylinder("cell_led", (-0.0835, 0.155, 0.224), 0.0040, 0.002, "X",
                 "tip", verts=16, bevel=0.0002)
    for i in range(2):
        add_screw(f"cell_screw_{i}", (-0.0820, 0.055, 0.155 + i * 0.055),
                  "X", r=0.0026, depth=0.0015)

    # ---- small receiver greebles ---------------------------------------
    # Top rear serial plate with vent slits.
    add_box("rear_plate", (0.0, -0.078, 0.205),
            (0.030, 0.018, 0.030), "silver",
            bevel=0.0012, segments=2)
    for i in range(3):
        add_box(f"rear_plate_slit_{i}", (0.0, -0.088, 0.194 + i * 0.008),
                (0.022, 0.0012, 0.0022), "grip",
                bevel=0.00006, segments=1, smooth=False)
    # Top-side yellow index stripes near the optic.
    for s in (-1, 1):
        add_box(f"top_index_{s}", (s * 0.030, 0.170, 0.2545),
                (0.012, 0.008, 0.004), "canary_yellow",
                bevel=0.00012, segments=1, smooth=False)
    # Under-receiver accessory tab.
    add_box("accessory_tab", (0.0, 0.235, 0.090),
            (0.054, 0.045, 0.012), "body_dark",
            bevel=0.0016, segments=2)
    add_box("accessory_tab_silver", (0.0, 0.235, 0.083),
            (0.034, 0.030, 0.004), "silver",
            bevel=0.0008, segments=2)

    return finish_join()


def finish_join():
    bpy.ops.object.select_all(action="DESELECT")
    meshes = [o for o in ALL_PARTS if o.name in bpy.data.objects and o.type == "MESH"]
    for o in meshes:
        o.select_set(True)
    bpy.context.view_layer.objects.active = meshes[0]
    bpy.ops.object.join()
    obj = bpy.context.object
    obj.name = "RedDwarf_Bazookoid_HD"
    obj.data.name = "RedDwarf_Bazookoid_HD"

    mod = obj.modifiers.new("triangulate", "TRIANGULATE")
    mod.quad_method = "BEAUTY"
    mod.ngon_method = "BEAUTY"
    bpy.ops.object.modifier_apply(modifier=mod.name)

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
# export and validation
# ----------------------------------------------------------------------------

def write_canonical_mtl(path):
    lines = [
        "# Red Dwarf Bazookoid HD - canonical palette for Red Dwarf Daleks",
        "# Kd values are the sRGB palette bytes from src/obj.rs / 255.",
        "",
    ]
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


def validate_mtl(path):
    text = open(path).read()
    names = re.findall(r"^newmtl (.+)$", text, re.M)
    assert names, "MTL has no materials"
    assert len(names) == len(set(names)), "duplicate material names in MTL"
    for name in names:
        assert name in MAT_DEFS, f"MTL material {name!r} is not in the game palette"
        block = re.search(rf"^newmtl {re.escape(name)}$(.*?)(?=^newmtl |\Z)",
                          text, re.M | re.S)
        assert block and re.search(r"^Kd \d", block.group(1), re.M), \
            f"material {name} has no Kd"
    return names


def export_and_report(obj):
    out_obj = os.path.join(ASSET_DIR, "bazookoid_hd.obj")
    out_mtl = os.path.join(ASSET_DIR, "bazookoid_hd.mtl")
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
    objects = []
    mtls = []
    with open(out_obj) as f:
        for line in f:
            if line.startswith("v "):
                verts.append(tuple(float(x) for x in line.split()[1:4]))
            elif line.startswith("f "):
                n = len(line.split()) - 1
                tris += max(0, n - 2)
            elif line.startswith("o "):
                objects.append(line.split(maxsplit=1)[1].strip())
            elif line.startswith("usemtl "):
                name = line.split(maxsplit=1)[1].strip()
                if name not in mtls:
                    mtls.append(name)
    mn = [min(v[i] for v in verts) for i in range(3)]
    mx = [max(v[i] for v in verts) for i in range(3)]
    size = [mx[i] - mn[i] for i in range(3)]
    mtl_names = validate_mtl(out_mtl)

    # Hard validation for the game loader and the requested design envelope.
    assert len(objects) == 1, f"expected exactly one OBJ object, got {objects}"
    assert len(verts) <= 65535, f"too many vertices: {len(verts)}"
    assert 8000 <= tris <= 18000, f"triangle count outside 8k..18k: {tris}"
    assert all(n in mtl_names for n in mtls), "OBJ uses an undefined material"
    assert abs(mn[1]) < 0.003, f"game-axis min Y should be ~0, got {mn[1]:.5f}"
    assert 0.75 <= size[2] <= 0.95, f"length outside 0.75..0.95: {size[2]:.4f}"
    assert 0.22 <= size[1] <= 0.30, f"height outside 0.22..0.30: {size[1]:.4f}"
    assert size[0] <= 0.20, f"unexpectedly wide: {size[0]:.4f}"
    assert "energy" in mtls and "canary_yellow" in mtls and "tip" in mtls, \
        "missing an emissive or hazard material"

    print("\n=== BAZOOKOID HD REPORT ===")
    print(f"OBJ: {out_obj}")
    print(f"MTL: {out_mtl}")
    print(f"OBJ objects: {objects}")
    print(f"exported vertices: {len(verts)}")
    print(f"exported triangles: {tris}")
    print(f"blender mesh verts: {len(obj.data.vertices)}")
    print(f"blender mesh tris: {len(obj.data.polygons)}")
    print("bbox (game axes, x right / y up / z forward):")
    print(f"  x [{mn[0]:.5f}, {mx[0]:.5f}]  size {size[0]:.5f}")
    print(f"  y [{mn[1]:.5f}, {mx[1]:.5f}]  size {size[1]:.5f}")
    print(f"  z [{mn[2]:.5f}, {mx[2]:.5f}]  size {size[2]:.5f}")
    print(f"materials: {', '.join(mtls)}")
    print(f"material count: {len(mtls)}")
    print("=== END REPORT ===\n")

    report = os.path.join(PREVIEW_DIR, "bazookoid_hd_report.txt")
    with open(report, "w") as f:
        f.write("Red Dwarf Bazookoid HD\n")
        f.write("======================\n\n")
        f.write(f"OBJ: {out_obj}\n")
        f.write(f"MTL: {out_mtl}\n\n")
        f.write(f"Objects: {len(objects)} ({objects[0]})\n")
        f.write(f"Triangles: {tris}\n")
        f.write(f"Exported vertices: {len(verts)}\n")
        f.write(f"Materials: {len(mtls)} ({', '.join(mtls)})\n\n")
        f.write("Game-axis bbox (x right, y up, z forward):\n")
        f.write(f"  X: {mn[0]:.5f} .. {mx[0]:.5f} (width {size[0]:.5f} m)\n")
        f.write(f"  Y: {mn[1]:.5f} .. {mx[1]:.5f} (height {size[1]:.5f} m)\n")
        f.write(f"  Z: {mn[2]:.5f} .. {mx[2]:.5f} (length {size[2]:.5f} m)\n\n")
        f.write("Design: thick rectangular receiver, reinforced barrel cage over\n")
        f.write("four exposed cyan energy coils, flared muzzle, fixed stock,\n")
        f.write("rear pistol grip and forward vertical grip. Hazard-yellow\n")
        f.write("accents use the canary_yellow palette with canary_yellow_dark\n")
        f.write("shadow stripes; charge bars and the muzzle emitter use\n")
        f.write("amber/red emissive materials.\n\n")
        f.write("Origin: (0, 0, 0), at the base of the rear pistol grip,\n")
        f.write("under the stock. Blender axes: +X right, +Y muzzle, +Z up.\n")
        f.write("Exported with forward=NEGATIVE_Z, up=Y (muzzle -Z, up +Y).\n\n")
        f.write("Source: tools/build_bazookoid.py\n")
        f.write("Regenerate: blender --background --python tools/build_bazookoid.py\n")
        f.write("The first-person preview uses the game gun transform:\n")
        f.write("0.28 right, 0.27 down, 0.72 forward, 0.68 scale and a\n")
        f.write("74-degree vertical FOV, so the stock/optic sit at the right\n")
        f.write("edge of frame and the muzzle converges on screen centre.\n\n")
        f.write("Previews: bazookoid_hd_hero.png, bazookoid_hd_side.png,\n")
        f.write("bazookoid_hd_firstperson.png\n")
    return mn, mx, tris, len(verts), mtls


# ----------------------------------------------------------------------------
# preview renders
# ----------------------------------------------------------------------------

def setup_render(res_x=1200, res_y=900, samples=32):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = True
    scene.cycles.denoiser = "OPENIMAGEDENOISE"
    scene.cycles.max_bounces = 6
    scene.render.resolution_x = res_x
    scene.render.resolution_y = res_y
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = False
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"

    world = bpy.data.worlds.new("studio_world")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    bg.inputs[0].default_value = (0.018, 0.021, 0.026, 1.0)
    bg.inputs[1].default_value = 1.0

    # Matte floor at the weapon's grip base (local Z = 0).
    bpy.ops.mesh.primitive_plane_add(size=12, location=(0, 0.15, -0.004))
    floor = bpy.context.object
    floor.name = "studio_floor"
    fm = bpy.data.materials.new("studio_floor")
    fm.use_nodes = True
    bsdf = fm.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (0.030, 0.033, 0.038, 1)
    bsdf.inputs["Roughness"].default_value = 0.62
    bsdf.inputs["Metallic"].default_value = 0.0
    floor.data.materials.append(fm)
    floor.hide_render = True

    def area(name, loc, energy, size, color=(1, 1, 1), target=(0, 0.2, 0.13)):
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

    area("key", (1.55, 1.35, 1.30), 420, 2.0, (1.0, 0.95, 0.88))
    area("fill", (-1.75, 0.85, 0.70), 140, 2.4, (0.78, 0.86, 1.0))
    area("rim", (-0.25, -1.60, 1.20), 330, 1.4, (0.85, 0.93, 1.0))
    area("front_fill", (0.20, 1.75, 0.30), 100, 1.6, (1.0, 0.97, 0.92))

    cam_data = bpy.data.cameras.new("preview_camera")
    cam = bpy.data.objects.new("preview_camera", cam_data)
    bpy.context.scene.collection.objects.link(cam)
    scene.camera = cam
    return cam, floor


def look_at(cam, loc, target, up="Y"):
    cam.location = loc
    direction = Vector(target) - Vector(loc)
    cam.rotation_euler = direction.to_track_quat("-Z", up).to_euler()


def render_view(cam, floor, name, loc, target, *, lens=52,
                ortho=None, floor_visible=False, up="Y",
                res_x=1200, res_y=900, samples=32, exposure=0.0):
    scene = bpy.context.scene
    scene.render.resolution_x = res_x
    scene.render.resolution_y = res_y
    scene.cycles.samples = samples
    scene.view_settings.exposure = exposure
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
    wanted = os.environ.get("BAZOOKOID_VIEWS", "all")
    samples = int(os.environ.get("BAZOOKOID_SAMPLES", "32"))

    def want(name):
        return wanted == "all" or name in wanted.split(",")

    if want("hero"):
        # Front-left three-quarter view: this is the flank the player sees in
        # first person, including the amber/red charge-cell window.
        render_view(cam, floor, "bazookoid_hd_hero",
                    (-1.35, 1.30, 0.68), (0.0, 0.21, 0.140),
                    lens=55, floor_visible=True,
                    res_x=1200, res_y=900, samples=samples, exposure=-0.15)
    if want("side"):
        render_view(cam, floor, "bazookoid_hd_side",
                    (1.4, 0.22, 0.148), (0.0, 0.22, 0.148),
                    ortho=1.05, floor_visible=False,
                    res_x=1600, res_y=650, samples=max(16, samples // 2))
    if want("firstperson"):
        render_firstperson(cam, floor, samples=max(16, samples))


def render_firstperson(cam, floor, samples=24):
    """Approximate the game's gun_transform in Blender axes and render it.

    Game camera at the origin looking forward; game axes X right, Y up,
    Z forward become Blender X right, Y forward, Z up.  The game transform
    puts the gun origin 0.255 right, 0.54 forward and 0.235 down, with a
    0.82 scale, a -0.035 yaw and a 0.025 roll.
    """
    scene = bpy.context.scene
    gun = bpy.data.objects.get("RedDwarf_Bazookoid_HD")
    assert gun is not None

    # A neutral deck-like space so silhouettes and scale can be judged.
    backdrop = bpy.data.materials.new("fp_backdrop")
    backdrop.use_nodes = True
    bsdf = backdrop.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (0.012, 0.016, 0.020, 1)
    bsdf.inputs["Roughness"].default_value = 0.85
    bpy.ops.mesh.primitive_plane_add(size=30, location=(0, 9.0, 0.0),
                                     rotation=(D(90), 0, 0))
    wall = bpy.context.object
    wall.name = "fp_wall"
    wall.data.materials.append(backdrop)
    # floor at 1.55 m below the eye
    bpy.ops.mesh.primitive_plane_add(size=40, location=(0, 0.0, -1.55))
    fp_floor = bpy.context.object
    fp_floor.name = "fp_floor"
    fp_floor.data.materials.append(backdrop)

    # A few emissive deck strips for depth and rim light.
    strip_mat = bpy.data.materials.new("fp_strip")
    strip_mat.use_nodes = True
    sbsdf = strip_mat.node_tree.nodes.get("Principled BSDF")
    sbsdf.inputs["Base Color"].default_value = (0.02, 0.02, 0.02, 1)
    sbsdf.inputs["Roughness"].default_value = 0.5
    sbsdf.inputs["Emission Color"].default_value = (1.0, 0.32, 0.08, 1)
    sbsdf.inputs["Emission Strength"].default_value = 2.4
    for i, x in enumerate((-2.3, 2.3)):
        bpy.ops.mesh.primitive_cube_add(size=1.0, location=(x, 8.9, 0.2))
        strip = bpy.context.object
        strip.scale = (0.02, 0.03, 2.0)
        strip.data.materials.append(strip_mat)

    # Promote the studio lights and add camera-side fills for the
    # first-person framing (the camera sees the weapon's left flank).
    for name, energy in (("key", 500), ("fill", 170), ("rim", 420)):
        light = bpy.data.objects.get(name)
        if light:
            light.data.energy = energy

    def fp_area(name, loc, energy, size, color, target):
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

    fp_area("fp_key", (-1.15, -0.10, 0.55), 55, 1.8,
            (1.0, 0.92, 0.82), (0.255, 0.54, -0.10))
    fp_area("fp_fill", (-0.55, 1.20, -0.10), 18, 2.0,
            (0.72, 0.83, 1.0), (0.255, 0.54, -0.12))
    fp_area("fp_rim", (1.25, 0.15, 0.45), 35, 1.5,
            (0.72, 0.88, 1.0), (0.255, 0.54, -0.06))
    scene.view_settings.exposure = 0.0

    gun.location = (0.255, 0.54, -0.235)
    gun.rotation_mode = "XYZ"
    gun.rotation_euler = (D(0.025), 0.0, D(-0.035))
    gun.scale = (0.82, 0.82, 0.82)

    cam.data.type = "PERSP"
    cam.data.sensor_fit = "VERTICAL"
    cam.data.sensor_height = 36.0
    cam.data.lens = 18.0 / math.tan(D(74.0) / 2.0)
    scene.render.resolution_x = 1280
    scene.render.resolution_y = 720
    scene.cycles.samples = samples
    look_at(cam, (0.0, 0.0, 0.0), (0.0, 1.0, 0.0))
    floor.hide_render = True
    scene.render.filepath = os.path.join(PREVIEW_DIR, "bazookoid_hd_firstperson")
    bpy.ops.render.render(write_still=True)
    print(f"rendered {scene.render.filepath}.png")


# ----------------------------------------------------------------------------
# main
# ----------------------------------------------------------------------------

def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    try:
        bpy.context.preferences.addons["cycles"].module
    except Exception:
        bpy.ops.preferences.addon_enable(module="cycles")

    obj = build_bazookoid()
    export_and_report(obj)

    if os.environ.get("BAZOOKOID_NO_RENDER") == "1":
        print("skipping preview renders (BAZOOKOID_NO_RENDER=1)")
        return

    cam, floor = setup_render()
    render_previews(cam, floor)
    print("DONE")


if __name__ == "__main__":
    main()
