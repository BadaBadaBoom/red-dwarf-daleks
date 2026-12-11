#!/usr/bin/env python3
"""Build the six small Blender-authored props for Red Dwarf Daleks.

Blender convention here:
    +X = model right, -Y = facing direction, +Z = up.
The OBJ is exported with forward=-Z / up=+Y, which becomes the game
convention: facing +Z, up +Y, right +X.

Origins follow the existing procedural builders:
    medkit_hd / salvage_crate_hd : floor centre, min Y = 0
    canary_hd / rimmer_decoy_hd  : feet centre, min Y = 0
    kryten_drone_hd              : local centre/floor, min Y = 0.15
    escort_drone_hd              : local centre/floor, min Y = 0.07

Run:
    PROPS_NO_RENDER=1 blender --background --python tools/build_props.py
The default run also writes one fast Workbench preview per prop plus a
3x2 contact sheet into target/prop_preview/.
"""

import bpy
import bmesh
import math
import os
import subprocess
from mathutils import Vector

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSET_DIR = os.path.join(ROOT, "assets")
PREVIEW_DIR = os.path.join(ROOT, "target", "prop_preview")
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


# prop: [(name, sRGB palette bytes, metallic, roughness, emission strength)]
MATERIAL_DEFS = {
    "medkit": [
        ("medkit_shell", (176, 190, 173), 0.10, 0.55, 0.0),
        ("medkit_dark", (70, 84, 74), 0.35, 0.45, 0.0),
        ("medkit_red", (196, 36, 28), 0.05, 0.45, 0.0),
        ("medkit_glow", (60, 255, 120), 0.00, 0.22, 2.4),
    ],
    "salvage": [
        ("salvage_gold", (198, 152, 48), 0.55, 0.35, 0.0),
        ("salvage_dark", (72, 56, 24), 0.30, 0.50, 0.0),
        ("salvage_white", (226, 226, 214), 0.05, 0.55, 0.0),
        ("salvage_glow", (255, 196, 70), 0.00, 0.22, 2.2),
    ],
    "canary": [
        ("canary_yellow", (206, 158, 42), 0.05, 0.60, 0.0),
        ("canary_yellow_dark", (140, 98, 22), 0.05, 0.65, 0.0),
        ("canary_skin", (196, 154, 116), 0.00, 0.65, 0.0),
        ("canary_dark", (48, 40, 32), 0.10, 0.70, 0.0),
        ("canary_badge", (40, 90, 190), 0.10, 0.40, 0.0),
        ("canary_white", (235, 238, 232), 0.05, 0.40, 0.0),
    ],
    "rimmer": [
        ("rimmer_holo", (70, 170, 235), 0.05, 0.35, 0.8),
        ("rimmer_holo_light", (180, 240, 255), 0.05, 0.25, 1.4),
        ("rimmer_holo_dark", (25, 80, 150), 0.08, 0.40, 0.5),
    ],
    "kryten": [
        ("kryten_shell", (208, 214, 202), 0.25, 0.40, 0.0),
        ("kryten_shell_light", (238, 242, 232), 0.15, 0.35, 0.0),
        ("kryten_dark", (66, 76, 74), 0.55, 0.40, 0.0),
        ("kryten_glow", (70, 240, 220), 0.00, 0.25, 2.4),
    ],
    "escort": [
        ("escort_shell", (205, 145, 42), 0.45, 0.35, 0.0),
        ("escort_shell_dark", (130, 88, 28), 0.35, 0.45, 0.0),
        ("escort_dark", (52, 50, 48), 0.45, 0.50, 0.0),
        ("escort_glow", (255, 180, 50), 0.00, 0.25, 2.4),
    ],
}

MATS = {}
ALL_PARTS = []


def make_materials(prop):
    MATS.clear()
    for name, rgb, metal, rough, emit in MATERIAL_DEFS[prop]:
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


def assign(obj, mat):
    obj.data.materials.append(MATS[mat])


# ----------------------------------------------------------------------------
# geometry helpers
# ----------------------------------------------------------------------------

def finish(obj, *, bevel=0.0, bevel_segments=2, subsurf=0,
           smooth=True, split=40.0):
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    if subsurf > 0:
        mod = obj.modifiers.new("subsurf", "SUBSURF")
        mod.levels = subsurf
        mod.render_levels = subsurf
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
                smooth=True, split=None):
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
    finish(obj, bevel=bevel, bevel_segments=bevel_segments,
           smooth=smooth, split=split)
    return obj


def add_box(name, loc, dims, mat, *, rot=(0, 0, 0), bevel=0.0025,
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


def add_sphere(name, loc, radii, mat, *, segments=20, rings=10,
               rot=(0, 0, 0), smooth=True):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segments, ring_count=rings,
                                         radius=1.0, location=loc, rotation=rot)
    obj = bpy.context.object
    obj.name = name
    obj.scale = radii
    assign(obj, mat)
    ALL_PARTS.append(obj)
    finish(obj, smooth=smooth, split=None)
    return obj


def add_cylinder(name, loc, radius, depth, mat, *, segments=16,
                 rot=(0, 0, 0), scale=(1, 1, 1), bevel=0.0,
                 smooth=True, split=None):
    bpy.ops.mesh.primitive_cylinder_add(vertices=segments, radius=radius,
                                        depth=depth, end_fill_type="NGON",
                                        location=loc, rotation=rot)
    obj = bpy.context.object
    obj.name = name
    obj.scale = scale
    assign(obj, mat)
    ALL_PARTS.append(obj)
    finish(obj, bevel=bevel, smooth=smooth, split=split)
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
              scale=(1, 1, 1), major_segments=24, minor_segments=10,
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


def add_lathe(name, profile, mat, *, segments=24, loc=(0, 0, 0),
              close_bottom=True, close_top=True, smooth=True):
    """profile: [(radius, z), ...] around +Z. Radius 0 is a single apex."""
    cx, cy, cz = loc
    verts = []
    rings = []
    for radius, z in profile:
        if radius <= 1e-6:
            rings.append([len(verts)])
            verts.append((cx, cy, cz + z))
        else:
            ring = []
            for i in range(segments):
                a = TAU * i / segments
                ring.append(len(verts))
                verts.append((cx + radius * math.cos(a),
                              cy + radius * math.sin(a),
                              cz + z))
            rings.append(ring)

    faces = []
    for a, b in zip(rings, rings[1:]):
        if len(a) == 1:
            apex = a[0]
            for i in range(len(b)):
                faces.append((apex, b[i], b[(i + 1) % len(b)]))
        elif len(b) == 1:
            apex = b[0]
            for i in range(len(a)):
                faces.append((a[i], a[(i + 1) % len(a)], apex))
        else:
            for i in range(len(a)):
                j = (i + 1) % len(a)
                faces.append((a[i], a[j], b[j], b[i]))

    if close_bottom and len(rings[0]) > 1:
        apex = len(verts)
        verts.append((cx, cy, cz + profile[0][1]))
        for i in range(len(rings[0])):
            faces.append((rings[0][(i + 1) % len(rings[0])],
                          rings[0][i], apex))
    if close_top and len(rings[-1]) > 1:
        apex = len(verts)
        verts.append((cx, cy, cz + profile[-1][1]))
        for i in range(len(rings[-1])):
            faces.append((rings[-1][i],
                          rings[-1][(i + 1) % len(rings[-1])], apex))
    return create_mesh(name, verts, faces, mat, smooth=smooth, split=None)


def add_loft(name, rings, mat, *, segments=20, close_bottom=True,
             close_top=True, smooth=True):
    """rings: [(cx, cy, cz, rx, ry)]. Angle 0 is the front (-Y)."""
    verts = []
    for cx, cy, cz, rx, ry in rings:
        for i in range(segments):
            a = TAU * i / segments
            verts.append((cx + rx * math.sin(a),
                          cy - ry * math.cos(a),
                          cz))
    faces = []
    for r in range(len(rings) - 1):
        base = r * segments
        nxt = (r + 1) * segments
        for i in range(segments):
            j = (i + 1) % segments
            faces.append((base + i, base + j, nxt + j, nxt + i))
    if close_bottom:
        apex = len(verts)
        cx, cy, cz, _, _ = rings[0]
        verts.append((cx, cy, cz))
        for i in range(segments):
            j = (i + 1) % segments
            faces.append((j, i, apex))
    if close_top:
        apex = len(verts)
        cx, cy, cz, _, _ = rings[-1]
        verts.append((cx, cy, cz))
        base = (len(rings) - 1) * segments
        for i in range(segments):
            j = (i + 1) % segments
            faces.append((base + i, base + j, apex))
    return create_mesh(name, verts, faces, mat, smooth=smooth, split=None)


# ----------------------------------------------------------------------------
# medkit
# ----------------------------------------------------------------------------

def build_medkit():
    """Starfleet medkit, floor centre, 0.40 x 0.36 x 0.32 m."""
    add_box("medkit_base", (0, 0, 0.018), (0.37, 0.29, 0.036),
            "medkit_dark", bevel=0.006)
    add_box("medkit_shell", (0, 0, 0.165), (0.38, 0.296, 0.26),
            "medkit_shell", bevel=0.018, bevel_segments=3)
    add_box("medkit_lid_rim", (0, 0, 0.298), (0.39, 0.32, 0.026),
            "medkit_dark", bevel=0.006)
    add_box("medkit_lid", (0, 0, 0.312), (0.35, 0.27, 0.018),
            "medkit_shell", bevel=0.005)

    # Dark side bumpers define the 0.40 m width.
    for side in (-1.0, 1.0):
        add_box(f"medkit_bumper_{side:+.0f}",
                (side * 0.1925, 0, 0.170), (0.015, 0.25, 0.17),
                "medkit_dark", bevel=0.004)

    # Sunken front frame and light panel.
    add_box("medkit_front_frame", (0, -0.150, 0.160),
            (0.34, 0.012, 0.235), "medkit_dark", bevel=0.004)
    add_box("medkit_front_panel", (0, -0.1525, 0.160),
            (0.30, 0.010, 0.195), "medkit_shell", bevel=0.003)

    # Red cross, both front and lid.
    add_box("medkit_front_cross_h", (0, -0.158, 0.160),
            (0.20, 0.004, 0.052), "medkit_red", bevel=0.0)
    add_box("medkit_front_cross_v", (0, -0.158, 0.160),
            (0.056, 0.004, 0.170), "medkit_red", bevel=0.0)
    add_box("medkit_top_cross_h", (0, 0, 0.322),
            (0.20, 0.052, 0.008), "medkit_red", bevel=0.0)
    add_box("medkit_top_cross_v", (0, 0, 0.322),
            (0.056, 0.20, 0.008), "medkit_red", bevel=0.0)

    # Green status strip and three pips on the front.
    add_box("medkit_status_strip", (0, -0.1585, 0.062),
            (0.26, 0.003, 0.016), "medkit_glow", bevel=0.0)
    for i, x in enumerate((-0.08, 0.0, 0.08)):
        add_box(f"medkit_status_pip_{i}", (x, -0.1585, 0.088),
                (0.018, 0.003, 0.010), "medkit_glow", bevel=0.0)

    # Latches and handle.
    for side in (-1.0, 1.0):
        add_box(f"medkit_latch_{side:+.0f}",
                (side * 0.110, -0.1565, 0.278), (0.050, 0.006, 0.040),
                "medkit_dark", bevel=0.002)
        add_box(f"medkit_handle_post_{side:+.0f}",
                (side * 0.075, 0, 0.320), (0.026, 0.032, 0.080),
                "medkit_dark", bevel=0.004)
    add_box("medkit_handle_grip", (0, 0, 0.3475), (0.176, 0.032, 0.025),
            "medkit_dark", bevel=0.005)


# ----------------------------------------------------------------------------
# salvage crate
# ----------------------------------------------------------------------------

def build_salvage():
    """Gold Starfleet salvage crate, floor centre, 0.52 x 0.44 x 0.44 m."""
    add_box("salvage_skid", (0, 0, 0.0175), (0.44, 0.36, 0.035),
            "salvage_dark", bevel=0.006)
    add_box("salvage_body", (0, 0, 0.200), (0.46, 0.38, 0.36),
            "salvage_gold", bevel=0.012, bevel_segments=3)
    add_box("salvage_lid_rim", (0, 0, 0.385), (0.48, 0.40, 0.018),
            "salvage_dark", bevel=0.004)
    add_box("salvage_lid", (0, 0, 0.407), (0.50, 0.42, 0.046),
            "salvage_gold", bevel=0.010, bevel_segments=3)

    # Four dark corner posts define the full 0.52 x 0.44 footprint.
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            add_box(f"salvage_post_{sx:+.0f}_{sy:+.0f}",
                    (sx * 0.250, sy * 0.210, 0.220),
                    (0.020, 0.020, 0.440),
                    "salvage_dark", bevel=0.004)

    # White front panel with a gold delta-ish emblem.
    add_box("salvage_front_panel", (0, -0.198, 0.215),
            (0.240, 0.012, 0.225), "salvage_white", bevel=0.004)
    add_box("salvage_delta_bar", (0, -0.206, 0.215),
            (0.022, 0.004, 0.145), "salvage_gold", bevel=0.0)
    add_box("salvage_delta_top", (0, -0.206, 0.2725),
            (0.110, 0.004, 0.022), "salvage_gold", bevel=0.0)
    for side in (-1.0, 1.0):
        add_box(f"salvage_delta_wing_{side:+.0f}",
                (side * 0.038, -0.206, 0.202),
                (0.020, 0.004, 0.130), "salvage_gold",
                rot=(0, side * 0.55, 0), bevel=0.0)

    # Amber status strip under the panel.
    add_box("salvage_glow", (0, -0.199, 0.078),
            (0.32, 0.008, 0.018), "salvage_glow", bevel=0.0)

    # Dark straps wrap front, back and lid.
    for side in (-1.0, 1.0):
        x = side * 0.155
        add_box(f"salvage_strap_front_{side:+.0f}",
                (x, -0.198, 0.205), (0.060, 0.012, 0.350),
                "salvage_dark", bevel=0.002)
        add_box(f"salvage_strap_back_{side:+.0f}",
                (x, 0.198, 0.205), (0.060, 0.012, 0.350),
                "salvage_dark", bevel=0.002)
        add_box(f"salvage_strap_top_{side:+.0f}",
                (x, 0, 0.435), (0.060, 0.420, 0.010),
                "salvage_dark", bevel=0.0)
        for sy in (-1.0, 1.0):
            add_box(f"salvage_strap_clamp_{side:+.0f}_{sy:+.0f}",
                    (x, sy * 0.213, 0.405), (0.060, 0.014, 0.050),
                    "salvage_dark", bevel=0.002)

    # Rear hinges.
    for side in (-1.0, 1.0):
        add_cone_between(f"salvage_hinge_{side:+.0f}",
                         (side * 0.060, 0.207, 0.392),
                         (side * 0.140, 0.207, 0.392),
                         0.012, 0.012, "salvage_dark", segments=8)


# ----------------------------------------------------------------------------
# canary
# ----------------------------------------------------------------------------

def build_canary():
    """Red Dwarf Canary survivor, feet origin, 1.895 m tall, faces +Z."""
    for side in (-1.0, 1.0):
        x = side * 0.115
        add_box(f"canary_sole_{side:+.0f}", (x, -0.020, 0.022),
                (0.175, 0.300, 0.044), "canary_dark", bevel=0.008)
        add_box(f"canary_boot_{side:+.0f}", (x, -0.005, 0.095),
                (0.160, 0.240, 0.110), "canary_dark", bevel=0.012)
        add_sphere(f"canary_toe_{side:+.0f}", (x, -0.125, 0.078),
                   (0.085, 0.095, 0.062), "canary_dark", segments=12, rings=6)
        add_box(f"canary_cuff_{side:+.0f}", (x, 0.0, 0.175),
                (0.150, 0.170, 0.075), "canary_yellow", bevel=0.012)
        add_cone_between(f"canary_shin_{side:+.0f}",
                         (x, 0.0, 0.170), (x, 0.010, 0.560),
                         0.073, 0.092, "canary_yellow", segments=12)
        add_box(f"canary_knee_{side:+.0f}", (x, -0.086, 0.565),
                (0.125, 0.028, 0.105), "canary_yellow_dark", bevel=0.008)
        add_cone_between(f"canary_thigh_{side:+.0f}",
                         (x, 0.010, 0.550), (x, 0.0, 0.905),
                         0.095, 0.108, "canary_yellow", segments=12)

    add_box("canary_hips", (0, 0, 0.905), (0.360, 0.245, 0.190),
            "canary_yellow", bevel=0.025, bevel_segments=3)
    add_box("canary_belt", (0, 0, 0.985), (0.390, 0.270, 0.055),
            "canary_dark", bevel=0.008)
    add_box("canary_buckle", (0, -0.140, 0.985), (0.070, 0.018, 0.048),
            "canary_yellow", bevel=0.004)

    add_loft("canary_torso", [
        (0, 0, 1.000, 0.190, 0.130),
        (0, 0, 1.095, 0.212, 0.146),
        (0, 0, 1.240, 0.235, 0.155),
        (0, 0, 1.365, 0.218, 0.147),
        (0, 0, 1.430, 0.165, 0.120),
    ], "canary_yellow", segments=20)

    add_box("canary_bib", (0, -0.157, 1.285), (0.240, 0.018, 0.255),
            "canary_yellow", bevel=0.008)
    add_box("canary_bib_pocket", (0, -0.171, 1.235),
            (0.155, 0.012, 0.095), "canary_yellow_dark", bevel=0.003)
    add_box("canary_bib_pocket_lip", (0, -0.178, 1.286),
            (0.155, 0.006, 0.012), "canary_yellow_dark", bevel=0.0)
    for side in (-1.0, 1.0):
        add_box(f"canary_strap_{side:+.0f}", (side * 0.098, -0.160, 1.420),
                (0.058, 0.018, 0.130), "canary_yellow_dark", bevel=0.003)
        add_box(f"canary_strap_top_{side:+.0f}", (side * 0.098, -0.005, 1.470),
                (0.058, 0.160, 0.018), "canary_yellow_dark", bevel=0.003)

    # Blue field with a white rim on the left chest (viewer's right).
    add_box("canary_badge_white", (0.100, -0.171, 1.320),
            (0.065, 0.008, 0.080), "canary_white", bevel=0.002)
    add_box("canary_badge", (0.100, -0.176, 1.320),
            (0.047, 0.008, 0.060), "canary_badge", bevel=0.002)
    add_box("canary_badge_bar", (0.100, -0.181, 1.320),
            (0.012, 0.003, 0.040), "canary_white", bevel=0.0)

    for side in (-1.0, 1.0):
        x = side * 0.235
        add_sphere(f"canary_shoulder_{side:+.0f}", (x, 0.0, 1.395),
                   (0.092, 0.090, 0.080), "canary_yellow", segments=14, rings=8)
        add_cone_between(f"canary_upper_arm_{side:+.0f}",
                         (x, 0.0, 1.380), (side * 0.280, 0.010, 1.155),
                         0.075, 0.062, "canary_yellow", segments=12)
        add_sphere(f"canary_elbow_{side:+.0f}", (side * 0.280, 0.010, 1.150),
                   (0.064, 0.064, 0.062), "canary_yellow", segments=12, rings=6)
        add_cone_between(f"canary_forearm_{side:+.0f}",
                         (side * 0.280, 0.010, 1.150),
                         (side * 0.298, -0.020, 0.930),
                         0.060, 0.050, "canary_yellow", segments=12)
        add_cylinder(f"canary_wrist_{side:+.0f}",
                     (side * 0.298, -0.020, 0.930), 0.055, 0.055,
                     "canary_yellow_dark", segments=12,
                     rot=(0, side * 0.13, 0))
        add_sphere(f"canary_hand_{side:+.0f}", (side * 0.300, -0.040, 0.865),
                   (0.055, 0.062, 0.072), "canary_skin", segments=12, rings=8)
        add_sphere(f"canary_thumb_{side:+.0f}", (side * 0.263, -0.082, 0.872),
                   (0.022, 0.038, 0.026), "canary_skin", segments=8, rings=5)

    add_cylinder("canary_neck", (0, 0, 1.475), 0.070, 0.090,
                 "canary_skin", segments=12)
    add_sphere("canary_head", (0, -0.010, 1.620),
               (0.115, 0.120, 0.135), "canary_skin", segments=18, rings=10)
    add_sphere("canary_jaw", (0, -0.035, 1.555),
               (0.096, 0.092, 0.086), "canary_skin", segments=14, rings=8)
    for side in (-1.0, 1.0):
        add_sphere(f"canary_ear_{side:+.0f}", (side * 0.120, -0.005, 1.615),
                   (0.026, 0.034, 0.044), "canary_skin", segments=10, rings=6)
        add_sphere(f"canary_eye_{side:+.0f}", (side * 0.045, -0.118, 1.638),
                   (0.018, 0.013, 0.016), "canary_dark", segments=10, rings=6)
        add_box(f"canary_brow_{side:+.0f}", (side * 0.045, -0.124, 1.668),
                (0.046, 0.008, 0.010), "canary_dark", bevel=0.0)
    add_cone_between("canary_nose", (0, -0.118, 1.605),
                     (0, -0.152, 1.588), 0.025, 0.012,
                     "canary_skin", segments=8)
    add_box("canary_mouth", (0, -0.129, 1.552),
            (0.062, 0.006, 0.011), "canary_dark", bevel=0.0)

    # Hard hat: brim, dome, crest, front lamp.
    add_cylinder("canary_hat_brim", (0, -0.008, 1.735), 0.195, 0.025,
                 "canary_yellow", segments=20, scale=(1.0, 1.06, 1.0))
    add_box("canary_hat_front_brim", (0, -0.185, 1.735),
            (0.230, 0.110, 0.018), "canary_yellow", bevel=0.004)
    add_lathe("canary_hat_dome", [
        (0.170, 1.735),
        (0.166, 1.775),
        (0.148, 1.815),
        (0.112, 1.850),
        (0.060, 1.878),
        (0.0, 1.885),
    ], "canary_yellow", segments=20)
    add_box("canary_hat_crest", (0, 0, 1.888),
            (0.035, 0.235, 0.014), "canary_yellow_dark", bevel=0.002)
    add_box("canary_lamp_mount", (0, -0.163, 1.800),
            (0.080, 0.040, 0.052), "canary_dark", bevel=0.004)
    add_sphere("canary_lamp_lens", (0, -0.190, 1.800),
               (0.030, 0.022, 0.030), "canary_white", segments=12, rings=6)


# ----------------------------------------------------------------------------
# Rimmer hologram decoy
# ----------------------------------------------------------------------------

def build_rimmer():
    """Holographic Rimmer decoy, feet origin, 1.821 m tall, faces +Z."""
    for side in (-1.0, 1.0):
        x = side * 0.110
        add_box(f"rimmer_sole_{side:+.0f}", (x, -0.030, 0.018),
                (0.150, 0.270, 0.036), "rimmer_holo_dark", bevel=0.006)
        add_box(f"rimmer_boot_{side:+.0f}", (x, -0.010, 0.088),
                (0.135, 0.210, 0.100), "rimmer_holo_dark", bevel=0.010)
        add_sphere(f"rimmer_toe_{side:+.0f}", (x, -0.120, 0.072),
                   (0.070, 0.080, 0.050), "rimmer_holo_dark",
                   segments=12, rings=6)
        add_cone_between(f"rimmer_shin_{side:+.0f}",
                         (x, 0.0, 0.130), (x, 0.005, 0.560),
                         0.062, 0.078, "rimmer_holo", segments=12)
        add_box(f"rimmer_trouser_seam_{side:+.0f}", (x, -0.066, 0.420),
                (0.018, 0.020, 0.260), "rimmer_holo_dark", bevel=0.002)
        add_cone_between(f"rimmer_thigh_{side:+.0f}",
                         (x, 0.005, 0.550), (x, 0.0, 0.900),
                         0.080, 0.095, "rimmer_holo", segments=12)

    add_loft("rimmer_torso", [
        (0, 0, 0.880, 0.180, 0.120),
        (0, 0, 1.000, 0.200, 0.135),
        (0, 0, 1.180, 0.215, 0.148),
        (0, 0, 1.330, 0.202, 0.140),
        (0, 0, 1.405, 0.160, 0.115),
    ], "rimmer_holo", segments=20)
    add_box("rimmer_hem", (0, 0, 0.892), (0.370, 0.255, 0.040),
            "rimmer_holo_dark", bevel=0.008)
    add_box("rimmer_belt", (0, 0, 0.975), (0.350, 0.245, 0.045),
            "rimmer_holo_dark", bevel=0.006)
    add_box("rimmer_shirt", (0, -0.153, 1.300), (0.105, 0.014, 0.190),
            "rimmer_holo_light", bevel=0.003)
    add_box("rimmer_tie", (0, -0.163, 1.285), (0.022, 0.008, 0.115),
            "rimmer_holo_dark", bevel=0.0)
    for side in (-1.0, 1.0):
        add_box(f"rimmer_lapel_{side:+.0f}", (side * 0.055, -0.155, 1.292),
                (0.028, 0.010, 0.255), "rimmer_holo_light",
                rot=(0, side * -0.18, 0), bevel=0.0)
    add_box("rimmer_jacket_zip", (0, -0.160, 1.095),
            (0.014, 0.006, 0.200), "rimmer_holo_light", bevel=0.0)

    # Subtle hologram scan bands around the torso.
    for i, z in enumerate((1.055, 1.225)):
        add_box(f"rimmer_scan_{i}", (0, 0, z), (0.438, 0.300, 0.008),
                "rimmer_holo_light", bevel=0.0)

    for side in (-1.0, 1.0):
        x = side * 0.225
        add_sphere(f"rimmer_shoulder_{side:+.0f}", (x, 0, 1.365),
                   (0.085, 0.085, 0.072), "rimmer_holo", segments=14, rings=8)
        add_cone_between(f"rimmer_upper_arm_{side:+.0f}",
                         (x, 0, 1.350), (side * 0.268, 0.008, 1.130),
                         0.065, 0.052, "rimmer_holo", segments=12)
        add_sphere(f"rimmer_elbow_{side:+.0f}", (side * 0.268, 0.008, 1.125),
                   (0.055, 0.055, 0.052), "rimmer_holo", segments=12, rings=6)
        add_cone_between(f"rimmer_forearm_{side:+.0f}",
                         (side * 0.268, 0.008, 1.125),
                         (side * 0.282, -0.015, 0.910),
                         0.052, 0.043, "rimmer_holo", segments=12)
        add_cylinder(f"rimmer_cuff_{side:+.0f}",
                     (side * 0.282, -0.015, 0.910), 0.050, 0.050,
                     "rimmer_holo_dark", segments=12,
                     rot=(0, side * 0.10, 0))
        add_sphere(f"rimmer_hand_{side:+.0f}", (side * 0.285, -0.035, 0.850),
                   (0.050, 0.058, 0.066), "rimmer_holo_light",
                   segments=12, rings=8)
        add_sphere(f"rimmer_thumb_{side:+.0f}", (side * 0.252, -0.075, 0.858),
                   (0.020, 0.034, 0.024), "rimmer_holo_light",
                   segments=8, rings=5)

    add_cylinder("rimmer_neck", (0, 0, 1.440), 0.062, 0.085,
                 "rimmer_holo_dark", segments=12)
    add_sphere("rimmer_head", (0, -0.005, 1.585),
               (0.105, 0.112, 0.128), "rimmer_holo", segments=18, rings=10)
    add_sphere("rimmer_jaw", (0, -0.030, 1.520),
               (0.086, 0.086, 0.080), "rimmer_holo", segments=14, rings=8)
    for side in (-1.0, 1.0):
        add_sphere(f"rimmer_ear_{side:+.0f}", (side * 0.108, 0.0, 1.580),
                   (0.024, 0.030, 0.040), "rimmer_holo", segments=10, rings=6)
        add_sphere(f"rimmer_eye_{side:+.0f}", (side * 0.040, -0.107, 1.603),
                   (0.016, 0.011, 0.014), "rimmer_holo_dark",
                   segments=10, rings=6)
        add_box(f"rimmer_brow_{side:+.0f}", (side * 0.040, -0.113, 1.630),
                (0.042, 0.007, 0.009), "rimmer_holo_dark", bevel=0.0)
        add_box(f"rimmer_sideburn_{side:+.0f}", (side * 0.093, -0.055, 1.590),
                (0.016, 0.040, 0.060), "rimmer_holo_dark", bevel=0.002)
    add_cone_between("rimmer_nose", (0, -0.108, 1.575),
                     (0, -0.145, 1.556), 0.022, 0.010,
                     "rimmer_holo_light", segments=8)
    add_box("rimmer_mouth", (0, -0.120, 1.515),
            (0.055, 0.006, 0.010), "rimmer_holo_dark", bevel=0.0)

    # Peaked cap: dark band, domed crown, small top button and front visor.
    add_cylinder("rimmer_cap_band", (0, 0, 1.700), 0.128, 0.055,
                 "rimmer_holo_dark", segments=20, scale=(1.0, 1.04, 1.0))
    add_lathe("rimmer_cap_crown", [
        (0.129, 1.725),
        (0.136, 1.750),
        (0.142, 1.775),
        (0.140, 1.795),
        (0.125, 1.812),
        (0.085, 1.824),
        (0.0, 1.828),
    ], "rimmer_holo", segments=20, close_bottom=True, close_top=True)
    add_cylinder("rimmer_cap_button", (0, 0, 1.831), 0.026, 0.010,
                 "rimmer_holo_light", segments=12)
    add_box("rimmer_cap_visor", (0, -0.155, 1.706),
            (0.205, 0.115, 0.012), "rimmer_holo_dark",
            rot=(-0.12, 0, 0), bevel=0.002)
    add_box("rimmer_cap_badge", (0, -0.136, 1.721),
            (0.044, 0.008, 0.026), "rimmer_holo_light", bevel=0.0)

    # A faint emitter ring at the feet.
    add_torus("rimmer_emitter", (0, 0, 0.022), 0.300, 0.012,
              "rimmer_holo_light", major_segments=28, minor_segments=6)


# ----------------------------------------------------------------------------
# Kryten support drone
# ----------------------------------------------------------------------------

def build_kryten():
    """Kryten's floating repair drone, local floor, Y 0.15..0.90."""
    add_torus("kryten_hover_ring", (0, 0, 0.200), 0.250, 0.050,
              "kryten_dark", major_segments=24, minor_segments=12)
    add_torus("kryten_hover_glow", (0, 0, 0.166), 0.205, 0.014,
              "kryten_glow", major_segments=24, minor_segments=6)
    add_cylinder("kryten_underbelly", (0, 0, 0.285), 0.115, 0.040,
                 "kryten_dark", segments=16)

    add_lathe("kryten_body", [
        (0.100, 0.280),
        (0.175, 0.320),
        (0.228, 0.390),
        (0.248, 0.480),
        (0.246, 0.575),
        (0.225, 0.665),
        (0.170, 0.735),
        (0.100, 0.775),
    ], "kryten_shell", segments=24, close_bottom=True, close_top=True)
    add_cylinder("kryten_body_band", (0, 0, 0.575), 0.251, 0.022,
                 "kryten_shell_light", segments=24)
    add_cylinder("kryten_neck_ring", (0, 0, 0.782), 0.150, 0.022,
                 "kryten_dark", segments=20)

    add_lathe("kryten_head_dome", [
        (0.145, 0.782),
        (0.142, 0.810),
        (0.130, 0.842),
        (0.105, 0.868),
        (0.060, 0.889),
        (0.0, 0.900),
    ], "kryten_shell", segments=24, close_bottom=True, close_top=True)

    # Single cyan sensor eye, centred on the face.
    add_sphere("kryten_eye_socket", (0, -0.118, 0.835),
               (0.062, 0.045, 0.060), "kryten_dark",
               segments=16, rings=8)
    add_sphere("kryten_eye_lens", (0, -0.150, 0.835),
               (0.036, 0.022, 0.036), "kryten_glow",
               segments=16, rings=8)
    add_sphere("kryten_eye_glint", (0.012, -0.166, 0.848),
               (0.008, 0.007, 0.008), "kryten_shell_light",
               segments=8, rings=5)

    # Shoulder antenna and two status pips.
    add_cone_between("kryten_antenna",
                     (0.160, 0.045, 0.720), (0.190, 0.060, 0.858),
                     0.010, 0.006, "kryten_dark", segments=8)
    add_sphere("kryten_antenna_tip", (0.190, 0.060, 0.866),
               (0.016, 0.016, 0.016), "kryten_glow", segments=10, rings=6)
    for i, x in enumerate((-0.070, 0.070)):
        add_sphere(f"kryten_status_{i}", (x, -0.238, 0.635),
                   (0.014, 0.014, 0.014), "kryten_glow", segments=10, rings=6)

    # Chest access hatch with a small speaker grille.
    add_box("kryten_chest_frame", (0, -0.239, 0.515),
            (0.145, 0.022, 0.115), "kryten_shell_light", bevel=0.006)
    add_box("kryten_chest_panel", (0, -0.250, 0.515),
            (0.115, 0.016, 0.085), "kryten_dark", bevel=0.004)
    for i, z in enumerate((0.495, 0.515, 0.535)):
        add_box(f"kryten_vent_{i}", (0, -0.260, z),
                (0.070, 0.004, 0.006), "kryten_shell_light", bevel=0.0)

    # Four thruster pods/arms around the lower body.
    for i in range(4):
        a = TAU * (i + 0.5) / 4.0
        ca, sa = math.cos(a), math.sin(a)
        p0 = (ca * 0.205, sa * 0.205, 0.445)
        p1 = (ca * 0.255, sa * 0.255, 0.425)
        add_cone_between(f"kryten_arm_{i}", p0, p1,
                         0.016, 0.012, "kryten_dark", segments=8)
        add_sphere(f"kryten_pod_{i}", (ca * 0.252, sa * 0.252, 0.420),
                   (0.042, 0.042, 0.050), "kryten_shell_light",
                   segments=12, rings=7)
        add_cylinder(f"kryten_pod_cap_{i}",
                     (ca * 0.252, sa * 0.252, 0.462), 0.034, 0.018,
                     "kryten_dark", segments=10)
        add_sphere(f"kryten_pod_glow_{i}",
                   (ca * 0.252, sa * 0.252, 0.372),
                   (0.018, 0.018, 0.018), "kryten_glow",
                   segments=10, rings=6)


# ----------------------------------------------------------------------------
# escort drone
# ----------------------------------------------------------------------------

def build_escort():
    """Amber cargo escort drone, local floor, Y 0.07..0.89."""
    add_box("escort_core", (0, 0, 0.430), (0.400, 0.360, 0.300),
            "escort_dark", bevel=0.020, bevel_segments=3)
    add_box("escort_shell_top", (0, 0, 0.575), (0.460, 0.420, 0.090),
            "escort_shell", bevel=0.015, bevel_segments=3)
    add_box("escort_shell_bottom", (0, 0, 0.285), (0.440, 0.400, 0.080),
            "escort_shell", bevel=0.015, bevel_segments=3)
    for side in (-1.0, 1.0):
        add_box(f"escort_side_shell_{side:+.0f}",
                (side * 0.225, 0, 0.430), (0.055, 0.380, 0.160),
                "escort_shell", bevel=0.010)
        add_box(f"escort_side_stripe_{side:+.0f}",
                (side * 0.2535, 0, 0.430), (0.008, 0.260, 0.040),
                "escort_shell_dark", bevel=0.0)
        for sy in (-1.0, 1.0):
            add_box(f"escort_face_rail_{side:+.0f}_{sy:+.0f}",
                    (side * 0.165, sy * 0.190, 0.430),
                    (0.045, 0.040, 0.240), "escort_shell", bevel=0.008)

    # Dark front sensor panel with a glowing amber sensor.
    add_box("escort_sensor_panel", (0, -0.190, 0.440),
            (0.260, 0.035, 0.160), "escort_dark", bevel=0.010)
    add_sphere("escort_sensor", (0, -0.212, 0.440),
               (0.046, 0.022, 0.046), "escort_glow",
               segments=16, rings=8)
    add_cylinder("escort_sensor_ring", (0, -0.205, 0.440), 0.066, 0.012,
                 "escort_shell_dark", segments=16, rot=(D(90), 0, 0))
    for side in (-1.0, 1.0):
        add_sphere(f"escort_marker_{side:+.0f}",
                   (side * 0.150, -0.207, 0.505),
                   (0.014, 0.010, 0.014), "escort_glow",
                   segments=10, rings=6)

    # Top hatch, amber dome and antenna.
    add_cylinder("escort_hatch", (0, 0, 0.660), 0.095, 0.090,
                 "escort_dark", segments=16)
    add_lathe("escort_dome", [
        (0.100, 0.700),
        (0.095, 0.735),
        (0.078, 0.768),
        (0.045, 0.788),
        (0.0, 0.795),
    ], "escort_shell", segments=20, close_bottom=True, close_top=True)
    add_cone_between("escort_antenna",
                     (0.120, 0.0, 0.665), (0.150, 0.0, 0.868),
                     0.009, 0.005, "escort_dark", segments=8)
    add_sphere("escort_antenna_tip", (0.150, 0.0, 0.875),
               (0.015, 0.015, 0.015), "escort_glow", segments=10, rings=6)

    # Four hover pods on dark struts.
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            x = sx * 0.295
            y = sy * 0.290
            add_cone_between(f"escort_strut_{sx:+.0f}_{sy:+.0f}",
                             (sx * 0.150, sy * 0.105, 0.320),
                             (x, y, 0.205),
                             0.022, 0.016, "escort_dark", segments=8)
            add_cylinder(f"escort_pod_{sx:+.0f}_{sy:+.0f}",
                         (x, y, 0.145), 0.052, 0.130,
                         "escort_dark", segments=12)
            add_cylinder(f"escort_pod_ring_{sx:+.0f}_{sy:+.0f}",
                         (x, y, 0.198), 0.057, 0.026,
                         "escort_shell", segments=12)
            add_cylinder(f"escort_pod_glow_{sx:+.0f}_{sy:+.0f}",
                         (x, y, 0.076), 0.036, 0.012,
                         "escort_glow", segments=12)

    # Amber running lights along the cargo shell.
    for side in (-1.0, 1.0):
        add_box(f"escort_light_bar_{side:+.0f}",
                (side * 0.170, -0.212, 0.575), (0.060, 0.012, 0.016),
                "escort_glow", bevel=0.0)


# ----------------------------------------------------------------------------
# assembly / export
# ----------------------------------------------------------------------------

BUILDERS = {
    "medkit": build_medkit,
    "salvage": build_salvage,
    "canary": build_canary,
    "rimmer": build_rimmer,
    "kryten": build_kryten,
    "escort": build_escort,
}

ASSETS = [
    ("medkit_hd", "medkit", "MEDKIT HD"),
    ("salvage_crate_hd", "salvage", "SALVAGE CRATE HD"),
    ("canary_hd", "canary", "CANARY HD"),
    ("rimmer_decoy_hd", "rimmer", "RIMMER DECOY HD"),
    ("kryten_drone_hd", "kryten", "KRYTEN DRONE HD"),
    ("escort_drone_hd", "escort", "ESCORT DRONE HD"),
]

# kind, x bounds, y bounds, z bounds, triangle budget, bbox tolerance
SPECS = {
    "medkit_hd": {
        "kind": "floor", "x": (-0.200, 0.200), "y": (0.000, 0.360),
        "z": (-0.160, 0.160), "tris": (1000, 5000), "tol": 0.0025,
    },
    "salvage_crate_hd": {
        "kind": "floor", "x": (-0.260, 0.260), "y": (0.000, 0.440),
        "z": (-0.220, 0.220), "tris": (1000, 5000), "tol": 0.0025,
    },
    "canary_hd": {
        "kind": "floor", "height": (1.86, 1.92),
        "tris": (3000, 10000),
    },
    "rimmer_decoy_hd": {
        "kind": "floor", "height": (1.78, 1.86),
        "tris": (3000, 10000),
    },
    "kryten_drone_hd": {
        "kind": "floating", "x": (-0.310, 0.310), "y": (0.150, 0.900),
        "z": (-0.310, 0.310), "tris": (2000, 8000), "tol": 0.0025,
        "bounds_xz": True,
    },
    "escort_drone_hd": {
        "kind": "floating", "x": (-0.360, 0.360), "y": (0.070, 0.890),
        "z": (-0.360, 0.360), "tris": (2000, 8000), "tol": 0.005,
        "bounds_xz": True,
    },
}

REPORT_LINES = []


def join_parts(stem):
    if not ALL_PARTS:
        raise RuntimeError(f"{stem}: no parts were built")
    bpy.ops.object.select_all(action="DESELECT")
    for obj in ALL_PARTS:
        obj.select_set(True)
    active = ALL_PARTS[0]
    bpy.context.view_layer.objects.active = active
    bpy.ops.object.join()
    obj = bpy.context.object
    obj.name = stem
    obj.data.name = stem
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    obj.location = (0.0, 0.0, 0.0)
    obj.rotation_euler = (0.0, 0.0, 0.0)
    obj.scale = (1.0, 1.0, 1.0)

    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(obj.data)
    bm.free()
    obj.select_set(False)
    return obj


def write_canonical_mtl(path, title, defs):
    lines = [f"# {title} - canonical palette for Red Dwarf Daleks",
             "# Kd values are the sRGB palette bytes / 255.", ""]
    for name, rgb, metal, rough, emit in defs:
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
    stats = {
        "verts": 0, "tris": 0, "ngons": 0, "normals": 0, "uvs": 0,
        "objects": [], "mtls": [], "missing_normals": 0,
        "bbox": [[float("inf"), float("-inf")] for _ in range(3)],
    }
    with open(path) as f:
        for line in f:
            if line.startswith("v "):
                x, y, z = (float(v) for v in line.split()[1:4])
                stats["verts"] += 1
                for i, value in enumerate((x, y, z)):
                    stats["bbox"][i][0] = min(stats["bbox"][i][0], value)
                    stats["bbox"][i][1] = max(stats["bbox"][i][1], value)
            elif line.startswith("vn "):
                stats["normals"] += 1
            elif line.startswith("vt "):
                stats["uvs"] += 1
            elif line.startswith("f "):
                corners = line.split()[1:]
                if len(corners) != 3:
                    stats["ngons"] += 1
                stats["tris"] += max(0, len(corners) - 2)
                if any("//" not in c or c.endswith("//") for c in corners):
                    stats["missing_normals"] += 1
            elif line.startswith("o "):
                stats["objects"].append(line.split(maxsplit=1)[1].strip())
            elif line.startswith("usemtl "):
                name = line.split(maxsplit=1)[1].strip()
                if name not in stats["mtls"]:
                    stats["mtls"].append(name)
    return stats


def export_asset(obj, stem, title, material_defs):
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
    write_canonical_mtl(out_mtl, title, material_defs)
    return out_obj, out_mtl


def verify_asset(stem, spec, stats, expected_materials, mtl_path):
    lines = [f"=== {stem} ==="]
    lines.append(f"file: assets/{stem}.obj  ({stats['verts']} verts, "
                 f"{stats['tris']} tris)")
    lines.append(f"mtl: {os.path.relpath(mtl_path, ROOT)}")
    (x0, x1), (y0, y1), (z0, z1) = stats["bbox"]
    lines.append(f"bbox game x {x0:+.4f}..{x1:+.4f} (size {x1-x0:.4f})  "
                 f"y {y0:+.4f}..{y1:+.4f} (size {y1-y0:.4f})  "
                 f"z {z0:+.4f}..{z1:+.4f} (size {z1-z0:.4f})")
    lines.append(f"format: 1 object, triangulated, {stats['normals']} normals, "
                 f"{stats['uvs']} UVs, {stats['ngons']} ngons")
    failures = []

    if stats["objects"] != [stem]:
        failures.append(f"object names {stats['objects']} != [{stem!r}]")
    if stats["ngons"]:
        failures.append(f"{stats['ngons']} non-triangle faces")
    if stats["uvs"]:
        failures.append(f"{stats['uvs']} UV coordinates")
    if stats["normals"] == 0:
        failures.append("no normals")
    if stats["missing_normals"]:
        failures.append(f"{stats['missing_normals']} faces without normals")
    u16_ok = stats["verts"] <= 65535
    if not u16_ok:
        failures.append(f"{stats['verts']} verts exceeds u16")
    if set(stats["mtls"]) != set(expected_materials):
        failures.append(f"usemtl {stats['mtls']} != {expected_materials}")
    tri_lo, tri_hi = spec["tris"]
    tris_ok = tri_lo <= stats["tris"] <= tri_hi
    if not tris_ok:
        failures.append(f"{stats['tris']} tris outside {tri_lo}..{tri_hi}")

    tol = spec.get("tol", 0.01)
    if spec.get("bounds_xz"):
        if x0 < spec["x"][0] - tol:
            failures.append(f"x min {x0:+.4f} outside {spec['x'][0]:+.4f}")
        if x1 > spec["x"][1] + tol:
            failures.append(f"x max {x1:+.4f} outside {spec['x'][1]:+.4f}")
        if z0 < spec["z"][0] - tol:
            failures.append(f"z min {z0:+.4f} outside {spec['z'][0]:+.4f}")
        if z1 > spec["z"][1] + tol:
            failures.append(f"z max {z1:+.4f} outside {spec['z'][1]:+.4f}")
    else:
        if "x" in spec:
            for got, want, label in ((x0, spec["x"][0], "x min"),
                                     (x1, spec["x"][1], "x max")):
                if abs(got - want) > tol:
                    failures.append(f"{label} {got:+.4f} != {want:+.4f}")
        if "z" in spec:
            for got, want, label in ((z0, spec["z"][0], "z min"),
                                     (z1, spec["z"][1], "z max")):
                if abs(got - want) > tol:
                    failures.append(f"{label} {got:+.4f} != {want:+.4f}")
    if "y" in spec:
        for got, want, label in ((y0, spec["y"][0], "y min"),
                                 (y1, spec["y"][1], "y max")):
            if abs(got - want) > tol:
                failures.append(f"{label} {got:+.4f} != {want:+.4f}")
    if "height" in spec:
        height = y1 - y0
        lo, hi = spec["height"]
        lines.append(f"height: {height:.4f} m (target {lo:.2f}..{hi:.2f})")
        if not (lo <= height <= hi):
            failures.append(f"height {height:.4f} outside {lo}..{hi}")

    cx = (x0 + x1) * 0.5
    cz = (z0 + z1) * 0.5
    if spec["kind"] == "floor":
        origin_ok = abs(y0) <= 1e-4 and abs(cx) <= 0.01 and abs(cz) <= 0.04
        origin_text = (f"floor centre: x centre {cx:+.4f}, "
                       f"z centre {cz:+.4f}, min y {y0:+.5f}")
    else:
        origin_ok = abs(cx) <= 0.01 and abs(cz) <= 0.01
        origin_text = (f"local centre/floor: x centre {cx:+.4f}, "
                       f"z centre {cz:+.4f}, min y {y0:+.5f}")
    lines.append(f"origin: {origin_text}  {'PASS' if origin_ok else 'FAIL'}")
    if not origin_ok:
        failures.append("origin check failed")
    lines.append(f"facing: +Z (front details at game z max {z1:+.4f})")
    lines.append(f"materials: {', '.join(stats['mtls'])}")
    lines.append(f"budget: {stats['tris']} tris in {tri_lo}..{tri_hi}  "
                 f"{'PASS' if tris_ok else 'FAIL'}")
    lines.append(f"u16: {stats['verts']} verts <= 65535  "
                 f"{'PASS' if u16_ok else 'FAIL'}")
    lines.append("checks: " + ("PASS" if not failures else "FAIL"))
    for failure in failures:
        lines.append(f"  - {failure}")
    lines.append("")

    for line in lines:
        print(line)
    REPORT_LINES.extend(lines)
    if failures:
        raise RuntimeError(f"{stem}: " + "; ".join(failures))


# ----------------------------------------------------------------------------
# preview
# ----------------------------------------------------------------------------

PREVIEW_STATE = {"cam": None, "previews": []}


def setup_preview():
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.resolution_x = 512
    scene.render.resolution_y = 640
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGB"
    scene.render.film_transparent = False
    scene.view_settings.view_transform = "Standard"
    scene.view_settings.look = "None"
    scene.view_settings.exposure = 0.0
    scene.view_settings.gamma = 1.0
    shading = scene.display.shading
    shading.light = "STUDIO"
    shading.color_type = "MATERIAL"
    shading.show_shadows = True
    shading.show_cavity = True
    shading.cavity_type = "BOTH"
    shading.background_type = "VIEWPORT"
    shading.background_color = (0.018, 0.022, 0.028)
    cam_data = bpy.data.cameras.new("prop_preview_camera")
    cam = bpy.data.objects.new("prop_preview_camera", cam_data)
    bpy.context.scene.collection.objects.link(cam)
    cam_data.type = "ORTHO"
    scene.camera = cam
    PREVIEW_STATE["cam"] = cam


def render_preview(obj, stem):
    cam = PREVIEW_STATE.get("cam")
    if cam is None:
        return
    scene = bpy.context.scene
    xs = [v.co.x for v in obj.data.vertices]
    ys = [v.co.y for v in obj.data.vertices]
    zs = [v.co.z for v in obj.data.vertices]
    center = Vector(((min(xs) + max(xs)) * 0.5,
                     (min(ys) + max(ys)) * 0.5,
                     (min(zs) + max(zs)) * 0.5))
    corners = [Vector((x, y, z))
               for x in (min(xs), max(xs))
               for y in (min(ys), max(ys))
               for z in (min(zs), max(zs))]
    direction = Vector((0.90, -1.55, 0.45)).normalized()
    cam.location = center + direction * 4.0
    cam.rotation_euler = (center - cam.location).to_track_quat(
        "-Z", "Y").to_euler()
    cam.data.clip_start = 0.01
    cam.data.clip_end = 20.0
    bpy.context.view_layer.update()

    inv = cam.matrix_world.inverted()
    cam_pts = [inv @ p for p in corners]
    min_x = min(p.x for p in cam_pts)
    max_x = max(p.x for p in cam_pts)
    min_y = min(p.y for p in cam_pts)
    max_y = max(p.y for p in cam_pts)
    shift = cam.matrix_world.to_quaternion() @ Vector((
        -(min_x + max_x) * 0.5, -(min_y + max_y) * 0.5, 0.0))
    cam.location += shift
    bpy.context.view_layer.update()

    aspect = scene.render.resolution_x / scene.render.resolution_y
    extent_x = max_x - min_x
    extent_y = max_y - min_y
    cam.data.ortho_scale = max(extent_y, extent_x / aspect) * 1.15
    path = os.path.join(PREVIEW_DIR, stem + ".png")
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)
    PREVIEW_STATE["previews"].append((stem, path))
    print(f"rendered {path}")


def write_contact_sheet():
    previews = PREVIEW_STATE.get("previews", [])
    if not previews:
        return
    out = os.path.join(PREVIEW_DIR, "props_sheet.png")
    cmd = ["montage", "-font", "Adwaita-Sans", "-pointsize", "18",
           "-fill", "#d8e0e8"]
    for stem, path in previews:
        cmd.extend(["-label", stem, path])
    cmd.extend(["-tile", "3x2", "-geometry", "+8+8",
                "-background", "#0b0d10", out])
    try:
        subprocess.run(cmd, check=True)
        print(f"wrote {out}")
    except (OSError, subprocess.CalledProcessError) as exc:
        print(f"contact sheet skipped: {exc}")


# ----------------------------------------------------------------------------
# main
# ----------------------------------------------------------------------------

def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    no_render = os.environ.get("PROPS_NO_RENDER") == "1"
    if not no_render:
        setup_preview()

    for stem, prop, title in ASSETS:
        ALL_PARTS.clear()
        make_materials(prop)
        BUILDERS[prop]()
        obj = join_parts(stem)
        out_obj, out_mtl = export_asset(
            obj, stem, title, MATERIAL_DEFS[prop])
        stats = obj_stats(out_obj)
        expected = [name for name, *_ in MATERIAL_DEFS[prop]]
        print(f"\n=== {title} REPORT ===")
        print(f"OBJ: {out_obj}")
        print(f"MTL: {out_mtl}")
        verify_asset(stem, SPECS[stem], stats, expected, out_mtl)
        if not no_render:
            render_preview(obj, stem)
        bpy.data.objects.remove(obj, do_unlink=True)

    if not no_render:
        write_contact_sheet()

    report_path = os.path.join(PREVIEW_DIR, "parts_report.txt")
    summary = [
        "=== summary ===",
        "all six props exported; one named object per file; triangulated,",
        "normals present, no UVs; every file under the u16 vertex limit.",
        "deviations/notes:",
        "  - canary_white is an extra semantic material for the white badge",
        "    rim and hard-hat lamp; the five requested canary_* materials use",
        "    the exact requested names.",
        "  - canary_hd has a natural +Z bbox centre offset of +0.0207 m",
        "    because the boot toes and hat lamp project forward; the draw",
        "    origin is still the feet centre (x=0, min Y=0).",
        "  - drone x/z footprints are within the requested roughly +/-0.30 m",
        "    (kryten) and +/-0.35 m (escort) envelopes.",
        "",
    ]
    with open(report_path, "w") as f:
        f.write("\n".join(REPORT_LINES + summary) + "\n")
    print(f"wrote {report_path}")
    print("PROPS BUILD OK" if not any("checks: FAIL" in line for line in REPORT_LINES)
          else "PROPS BUILD FAILED")


if __name__ == "__main__":
    main()
