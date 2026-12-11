#!/usr/bin/env python3
"""Build three high-tech cargo crates for Red Dwarf Daleks.

Variants
    A  armoured cargo pod      - blue status ring, bumper armour, top latches
    B  server / tech crate     - louvred grilles, amber cable ports, screen
    C  hazmat / rugged crate   - hazard bands, corner castors, pressure valve

Every crate is authored in Blender as a unit cube:
    footprint 1.0 x 1.0, height 1.0, origin at bottom centre (0, 0, 0)
    +X / +Y are the footprint axes, +Z is up.

The OBJ exporter maps Blender (+X, +Y, +Z) to game (+X, +Z, -Y) with
forward_axis='NEGATIVE_Z', up_axis='Y', so the exported mesh has the
required footprint 1.0 x 1.0 in X/Z, height 1.0 in Y and its bottom at Y=0.

Run:
    blender --background --python tools/build_crates.py

Environment:
    CRATE_NO_RENDER=1       build and export only
    CRATE_SAMPLES=64        Cycles samples for preview renders
    CRATE_VIEWS=hero,detail limit which previews are rendered
    CRATE_NO_EXPORT=1       preview only (keeps the existing OBJ files)

Renders are written to target/crate_preview.
"""

import bpy
import bmesh
import math
import os
import re
from mathutils import Vector

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSET_DIR = os.path.join(ROOT, "assets")
PREVIEW_DIR = os.path.join(ROOT, "target", "crate_preview")
os.makedirs(ASSET_DIR, exist_ok=True)
os.makedirs(PREVIEW_DIR, exist_ok=True)

D = math.radians
TAU = math.tau


# ---------------------------------------------------------------------------
# materials
# ---------------------------------------------------------------------------

def srgb_to_linear(c):
    c = c / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def rgba(rgb, a=1.0):
    return tuple(srgb_to_linear(c) for c in rgb) + (a,)


# name: (sRGB, metallic, roughness, emission strength)
MAT_DEFS = {
    "crate_body":       ((37, 45, 55),    0.82, 0.36, 0.0),
    "crate_dark":       ((10, 12, 15),    0.38, 0.56, 0.0),
    "crate_metal":      ((182, 194, 204), 1.00, 0.20, 0.0),
    "crate_glow_blue":  ((0, 164, 255),   0.00, 0.55, 1.35),
    "crate_glow_amber": ((255, 118, 8),   0.00, 0.55, 1.55),
    "crate_warning":    ((255, 38, 8),    0.00, 0.62, 0.60),
    "crate_rubber":     ((7, 8, 9),       0.00, 0.90, 0.0),
}
MATS = {}


def make_materials():
    for name, (rgb, metal, rough, emit) in MAT_DEFS.items():
        mat = bpy.data.materials.new(name)
        mat.use_nodes = True
        bsdf = mat.node_tree.nodes.get("Principled BSDF")
        bsdf.inputs["Base Color"].default_value = rgba(rgb)
        bsdf.inputs["Metallic"].default_value = metal
        bsdf.inputs["Roughness"].default_value = rough
        if emit > 0.0:
            ecol = bsdf.inputs.get("Emission Color") or bsdf.inputs.get("Emission")
            if ecol:
                ecol.default_value = rgba(rgb)
            estr = bsdf.inputs.get("Emission Strength")
            if estr:
                estr.default_value = emit
        mat.diffuse_color = rgba(rgb)
        MATS[name] = mat


# ---------------------------------------------------------------------------
# primitive helpers
# ---------------------------------------------------------------------------

PARTS = []


def assign(obj, mat):
    obj.data.materials.append(MATS[mat] if isinstance(mat, str) else mat)


def finish(obj, *, bevel=0.0, segments=2, smooth=True, split=35.0):
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)

    if bevel and bevel > 0.0:
        mod = obj.modifiers.new("edge_bevel", "BEVEL")
        mod.width = bevel
        mod.segments = segments
        mod.limit_method = "ANGLE"
        mod.angle_limit = D(26.0)
        mod.miter_outer = "MITER_ARC"
        mod.use_clamp_overlap = True
        bpy.ops.object.modifier_apply(modifier=mod.name)

    if smooth:
        for poly in obj.data.polygons:
            poly.use_smooth = True
        mod = obj.modifiers.new("edge_split", "EDGE_SPLIT")
        mod.use_edge_angle = True
        mod.split_angle = D(split)
        mod.use_edge_sharp = True
        bpy.ops.object.modifier_apply(modifier=mod.name)
    else:
        for poly in obj.data.polygons:
            poly.use_smooth = False
    obj.select_set(False)
    PARTS.append(obj)
    return obj


def add_box(name, loc, dims, mat, *, bevel=0.003, segments=2,
            rot=(0.0, 0.0, 0.0), smooth=True, split=35.0):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc)
    obj = bpy.context.object
    obj.name = name
    obj.dimensions = dims
    obj.rotation_euler = rot
    assign(obj, mat)
    min_dim = min(dims)
    if bevel:
        bevel = min(bevel, min_dim * 0.42)
    return finish(obj, bevel=bevel, segments=segments, smooth=smooth, split=split)


AXIS_ROT = {
    "X": (0.0, D(90), 0.0),
    "Y": (D(90), 0.0, 0.0),
    "Z": (0.0, 0.0, 0.0),
}


def add_cylinder(name, loc, radius, depth, axis, mat, *,
                 verts=20, bevel=0.0015, segments=1, smooth=True):
    bpy.ops.mesh.primitive_cylinder_add(
        vertices=verts, radius=radius, depth=depth, end_fill_type="NGON",
        location=loc, rotation=AXIS_ROT[axis])
    obj = bpy.context.object
    obj.name = name
    assign(obj, mat)
    return finish(obj, bevel=bevel, segments=segments, smooth=smooth, split=30.0)


def add_torus(name, loc, major, minor, axis, mat, *, major_segments=24,
              minor_segments=8):
    bpy.ops.mesh.primitive_torus_add(
        major_radius=major, minor_radius=minor,
        major_segments=major_segments, minor_segments=minor_segments,
        location=loc, rotation=AXIS_ROT[axis])
    obj = bpy.context.object
    obj.name = name
    assign(obj, mat)
    return finish(obj, bevel=0.0, smooth=True, split=40.0)


def add_sphere(name, loc, radius, mat, *, segments=16, rings=8, scale_z=1.0):
    bpy.ops.mesh.primitive_uv_sphere_add(
        segments=segments, ring_count=rings, radius=radius, location=loc)
    obj = bpy.context.object
    obj.name = name
    obj.scale.z = scale_z
    assign(obj, mat)
    return finish(obj, bevel=0.0, smooth=True, split=55.0)


def fbox(name, axis, sign, offset, u, z, w, thickness, h, mat, *,
         bevel=0.002, segments=2, smooth=True, rot_extra=None):
    """A box on a vertical face.

    axis 'Y' faces front/back.  axis 'X' faces left/right.
    offset is the outward distance of the box centre from the origin.
    u is the horizontal coordinate on that face, z is world height.
    """
    if axis == "Y":
        loc = (u, sign * offset, z)
        dims = (w, thickness, h)
        rot = (0.0, 0.0, 0.0)
    else:
        loc = (sign * offset, u, z)
        dims = (thickness, w, h)
        rot = (0.0, 0.0, 0.0)
    if rot_extra is not None:
        rot = rot_extra
    return add_box(name, loc, dims, mat, bevel=bevel, segments=segments,
                   rot=rot, smooth=smooth)


def face_frame(prefix, axis, sign, offset, u, z, w, h, bar, thickness,
               mat, *, bevel=0.002, segments=2):
    half_w, half_h = w * 0.5, h * 0.5
    fbox(f"{prefix}_top", axis, sign, offset, u, z + half_h - bar * 0.5,
         w, thickness, bar, mat, bevel=bevel, segments=segments)
    fbox(f"{prefix}_bottom", axis, sign, offset, u, z - half_h + bar * 0.5,
         w, thickness, bar, mat, bevel=bevel, segments=segments)
    inner_h = max(0.01, h - 2.0 * bar)
    fbox(f"{prefix}_left", axis, sign, offset, u - half_w + bar * 0.5, z,
         bar, thickness, inner_h, mat, bevel=bevel, segments=segments)
    fbox(f"{prefix}_right", axis, sign, offset, u + half_w - bar * 0.5, z,
         bar, thickness, inner_h, mat, bevel=bevel, segments=segments)


def hex_bolt(prefix, loc, axis, *, radius=0.008, depth=0.008, mat="crate_metal"):
    return add_cylinder(prefix, loc, radius, depth, axis, mat,
                        verts=6, bevel=0.0, segments=1, smooth=True)


def face_bolt(prefix, axis, sign, offset, u, z, *, radius=0.008, depth=0.008,
              mat="crate_metal"):
    if axis == "Y":
        loc = (u, sign * (offset + depth * 0.5), z)
    else:
        loc = (sign * (offset + depth * 0.5), u, z)
    return hex_bolt(prefix, loc, axis, radius=radius, depth=depth, mat=mat)


def clip_halfplane(poly, c, keep_above=True):
    """Clip a 2D polygon against u-z = c; robust Sutherland-Hodgman."""
    out = []
    n = len(poly)
    for i in range(n):
        a = poly[i]
        b = poly[(i + 1) % n]
        fa = a[0] - a[1] - c
        fb = b[0] - b[1] - c
        ain = fa >= -1e-9 if keep_above else fa <= 1e-9
        bin_ = fb >= -1e-9 if keep_above else fb <= 1e-9
        if ain:
            out.append(a)
        if ain != bin_:
            t = fa / (fa - fb)
            out.append((a[0] + (b[0] - a[0]) * t,
                        a[1] + (b[1] - a[1]) * t))
    return out


def add_face_prism(name, points, axis, sign, offset, thickness, mat):
    """Extrude a 2D (u,z) polygon a small distance out of a crate face."""
    pts = list(points)
    if len(pts) < 3:
        return None
    n = len(pts)
    verts = []
    for layer in (-1, 1):
        d = sign * (offset + layer * thickness * 0.5)
        for u, z in pts:
            if axis == "Y":
                verts.append((u, d, z))
            else:
                verts.append((d, u, z))
    faces = [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))]
    for i in range(n):
        j = (i + 1) % n
        faces.append((i, j, n + j, n + i))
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
    return finish(obj, bevel=0.0, smooth=False)


def hazard_placard(prefix, axis, sign, face_offset, z, width, height,
                   *, bars=5, band=0.070, hd=True):
    """Recessed orange hazard plate with cleanly clipped black diagonal bands."""
    # dark recessed surround
    fbox(f"{prefix}_back", axis, sign, face_offset, 0.0, z,
         width + 0.030, 0.014, height + 0.030, "crate_dark",
         bevel=0.003, segments=1)
    # emissive orange warning field
    fbox(f"{prefix}_field", axis, sign, face_offset + 0.009, 0.0, z,
         width, 0.006, height, "crate_warning",
         bevel=0.0015, segments=1)
    # clipped diagonal black bands (stay exactly inside the orange field)
    rect = [(-width * 0.5, z - height * 0.5),
            (width * 0.5, z - height * 0.5),
            (width * 0.5, z + height * 0.5),
            (-width * 0.5, z + height * 0.5)]
    cx0 = -(width + height) * 0.5 + band * 0.6
    span = width + height - band * 1.2
    for j in range(bars):
        c = cx0 + span * (j / max(1, bars - 1))
        poly = clip_halfplane(rect, c - band * 0.5, keep_above=True)
        poly = clip_halfplane(poly, c + band * 0.5, keep_above=False)
        if len(poly) >= 3:
            add_face_prism(f"{prefix}_stripe_{j}", poly, axis, sign,
                           face_offset + 0.015, 0.004, "crate_dark")
    # outer metal pinch rails
    for k, dz in enumerate((-0.5 * height - 0.014, 0.5 * height + 0.014)):
        fbox(f"{prefix}_rail_{k}", axis, sign, face_offset + 0.011, 0.0,
             z + dz, width + 0.025, 0.008, 0.012, "crate_metal",
             bevel=0.0015, segments=1)
    if hd:
        for j, (u, dz) in enumerate(((-width * 0.46, -height * 0.40),
                                     (width * 0.46, -height * 0.40),
                                     (-width * 0.46, height * 0.40),
                                     (width * 0.46, height * 0.40))):
            face_bolt(f"{prefix}_bolt_{j}", axis, sign, face_offset + 0.007,
                      u, z + dz, radius=0.0075, depth=0.006)


# ---------------------------------------------------------------------------
# Variant A - armoured cargo pod
# ---------------------------------------------------------------------------

def build_crate_a(lod=False):
    if lod:
        return build_crate_a_low()
    global PARTS
    PARTS = []
    hd = True
    seg = 1

    def B(name, loc, dims, mat, bevel=0.004, s=None, rot=(0, 0, 0)):
        return add_box(name, loc, dims, mat, bevel=bevel,
                       segments=seg if s is None else s, rot=rot)

    def C(name, loc, radius, depth, axis, mat, verts=None, bevel=0.0015):
        return add_cylinder(name, loc, radius, depth, axis, mat,
                            verts=(16 if hd else 10) if verts is None else verts,
                            bevel=bevel, segments=1)

    # ---- base / body -----------------------------------------------------
    B("A_skid", (0, 0, 0.040), (0.94, 0.94, 0.080), "crate_dark", 0.015, s=2)
    B("A_skid_plate", (0, 0, 0.086), (0.90, 0.90, 0.035), "crate_body", 0.010)
    B("A_hull", (0, 0, 0.485), (0.86, 0.86, 0.735), "crate_body", 0.030, s=3 if hd else 2)
    B("A_lower_belt", (0, 0, 0.135), (0.89, 0.89, 0.045), "crate_dark", 0.009)
    B("A_mid_rib", (0, 0, 0.510), (0.905, 0.905, 0.036), "crate_dark", 0.007)
    B("A_top_lid", (0, 0, 0.917), (0.92, 0.92, 0.100), "crate_body", 0.020, s=2)
    B("A_lid_plate", (0, 0, 0.966), (0.885, 0.885, 0.018), "crate_dark", 0.005)
    B("A_top_inset", (0, 0, 0.977), (0.68, 0.68, 0.024), "crate_dark", 0.006)

    # corner bumper assemblies: dark post, three armoured collars, rubber
    # inserts and exposed hex hardware.  The collars define the 1.0 footprint.
    corners = [(-1, -1), (1, -1), (-1, 1), (1, 1)]
    for i, (sx, sy) in enumerate(corners):
        cx, cy = sx * 0.430, sy * 0.430
        B(f"A_corner_post_{i}", (cx, cy, 0.490),
          (0.110, 0.110, 0.790), "crate_dark", 0.012)
        for j, cz in enumerate((0.185, 0.505, 0.805)):
            B(f"A_corner_collar_{i}_{j}", (cx, cy, cz),
              (0.140, 0.140, 0.135), "crate_body", 0.014, s=2)
            # outer face hardware, one per exposed side
            face_bolt(f"A_corner_bolt_f_{i}_{j}", "Y", sy, 0.430 + 0.070,
                      cx, cz, radius=0.0075, depth=0.007)
            face_bolt(f"A_corner_bolt_s_{i}_{j}", "X", sx, 0.430 + 0.070,
                      cy, cz, radius=0.0075, depth=0.007)
        for j, cz in enumerate((0.345, 0.665)):
            B(f"A_corner_rubber_{i}_{j}", (cx, cy, cz),
              (0.102, 0.102, 0.155), "crate_rubber", 0.010)
        # vertical polished wear strip on the outward corner
        B(f"A_corner_wear_{i}", (cx + sx * 0.060, cy + sy * 0.060, 0.500),
          (0.024, 0.024, 0.600), "crate_metal", 0.004)

    # ---- recessed panels -------------------------------------------------
    for axis, sign, prefix in (("Y", -1, "front"), ("Y", 1, "back"),
                               ("X", -1, "left"), ("X", 1, "right")):
        face_frame(f"A_frame_{prefix}", axis, sign, 0.446, 0.0, 0.485,
                   0.600, 0.500, 0.032, 0.024, "crate_body",
                   bevel=0.004, segments=1)
        fbox(f"A_panel_{prefix}", axis, sign, 0.441, 0.0, 0.485,
             0.540, 0.012, 0.440, "crate_dark", bevel=0.003, segments=1)
        # outer silver pinch rails make the recess read as a separate plate
        if hd:
            fbox(f"A_panel_rail_t_{prefix}", axis, sign, 0.456, 0.0, 0.712,
                 0.555, 0.012, 0.018, "crate_metal", bevel=0.002, segments=1)
            fbox(f"A_panel_rail_b_{prefix}", axis, sign, 0.456, 0.0, 0.258,
                 0.555, 0.012, 0.018, "crate_metal", bevel=0.002, segments=1)

    # front / back: heat-sink stack above, stamped access plate below
    for axis, sign, prefix, tag in (("Y", -1, "front", "f"), ("Y", 1, "back", "b")):
        for j, z in enumerate((0.610, 0.646, 0.682)):
            fbox(f"A_sink_{tag}_{j}", axis, sign, 0.453, 0.0, z,
                 0.300, 0.014, 0.016, "crate_metal", bevel=0.002, segments=1)
        fbox(f"A_access_{tag}", axis, sign, 0.452, 0.0, 0.350,
             0.255, 0.014, 0.125, "crate_body", bevel=0.005, segments=2)
        fbox(f"A_access_slot_{tag}_0", axis, sign, 0.461, 0.0, 0.375,
             0.165, 0.006, 0.017, "crate_dark", bevel=0.001, segments=1)
        fbox(f"A_access_slot_{tag}_1", axis, sign, 0.461, 0.0, 0.345,
             0.110, 0.006, 0.014, "crate_dark", bevel=0.001, segments=1)
        for j, (bu, bz) in enumerate(((-0.238, 0.282), (0.238, 0.282),
                                      (-0.238, 0.688), (0.238, 0.688))):
            face_bolt(f"A_panel_bolt_{tag}_{j}", axis, sign, 0.450,
                      bu, bz, radius=0.009, depth=0.008)

    # left / right: vertical ribs and a circular service port
    for axis, sign, prefix, tag in (("X", -1, "left", "l"), ("X", 1, "right", "r")):
        for j, u in enumerate((-0.150, 0.0, 0.150)):
            fbox(f"A_rib_{tag}_{j}", axis, sign, 0.452, u, 0.625,
                 0.032, 0.016, 0.175, "crate_metal", bevel=0.003, segments=1)
        port_u = 0.120
        C(f"A_port_ring_{tag}", (sign * 0.455, port_u, 0.360),
          0.077, 0.024, "X", "crate_metal", verts=20)
        C(f"A_port_cap_{tag}", (sign * 0.466, port_u, 0.360),
          0.052, 0.014, "X", "crate_dark", verts=20)
        C(f"A_port_glow_{tag}", (sign * 0.475, port_u, 0.360),
          0.011, 0.008, "X", "crate_glow_blue", verts=12)
        for j, (bu, bz) in enumerate(((-0.238, 0.282), (0.238, 0.282),
                                      (-0.238, 0.688), (0.238, 0.688))):
            face_bolt(f"A_panel_bolt_{tag}_{j}", axis, sign, 0.450,
                      bu if False else bu, bz, radius=0.009, depth=0.008)

    # armoured top guard rail, recessed into the lid perimeter
    B("A_top_rail_xf", (0.0, -0.404, 0.982), (0.840, 0.036, 0.034),
      "crate_metal", 0.006, s=2)
    B("A_top_rail_xb", (0.0, 0.404, 0.982), (0.840, 0.036, 0.034),
      "crate_metal", 0.006, s=2)
    B("A_top_rail_yf", (-0.404, 0.0, 0.982), (0.036, 0.800, 0.034),
      "crate_metal", 0.006, s=2)
    B("A_top_rail_yb", (0.404, 0.0, 0.982), (0.036, 0.800, 0.034),
      "crate_metal", 0.006, s=2)
    for i, (sx, sy) in enumerate(corners):
        B(f"A_top_rail_corner_{i}", (sx * 0.404, sy * 0.404, 0.985),
          (0.060, 0.060, 0.042), "crate_dark", 0.008, s=2)
        C(f"A_top_rail_bolt_{i}", (sx * 0.404, sy * 0.404, 1.007),
          0.009, 0.012, "Z", "crate_metal", verts=6, bevel=0.0)
    for sx in (-1, 1):
        for sy in (-1, 1):
            C(f"A_top_rail_bolt_x_{sx}_{sy}", (sx * 0.300, sy * 0.404, 1.000),
              0.006, 0.010, "Z", "crate_metal", verts=6, bevel=0.0)
            C(f"A_top_rail_bolt_y_{sx}_{sy}", (sx * 0.404, sy * 0.300, 1.000),
              0.006, 0.010, "Z", "crate_metal", verts=6, bevel=0.0)

    # paired lid vents flanking the central hatch
    for i, sx in enumerate((-1, 1)):
        B(f"A_lid_vent_plate_{i}", (sx * 0.300, 0.0, 0.986),
          (0.090, 0.160, 0.018), "crate_dark", 0.004, s=1)
        for j, y in enumerate((-0.055, 0.0, 0.055)):
            B(f"A_lid_vent_fin_{i}_{j}", (sx * 0.300, y, 0.997),
              (0.066, 0.012, 0.010), "crate_metal", 0.002, s=1)
        for j, y in enumerate((-0.060, 0.060)):
            hex_bolt(f"A_lid_vent_bolt_{i}_{j}",
                     (sx * 0.300, y, 1.001), "Z",
                     radius=0.006, depth=0.006)

    # blue status ring: dark channel on all four faces, recessed glow lens
    for axis, sign, prefix in (("Y", -1, "front"), ("Y", 1, "back"),
                               ("X", -1, "left"), ("X", 1, "right")):
        fbox(f"A_ring_channel_{prefix}", axis, sign, 0.450, 0.0, 0.795,
             0.700, 0.020, 0.045, "crate_dark", bevel=0.004, segments=1)
        fbox(f"A_ring_glow_{prefix}", axis, sign, 0.461, 0.0, 0.795,
             0.650, 0.008, 0.020, "crate_glow_blue", bevel=0.002, segments=1)
    for i, (sx, sy) in enumerate(corners):
        face_bolt(f"A_ring_cap_f_{i}", "Y", sy, 0.430 + 0.070,
                  sx * 0.344, 0.795, radius=0.013, depth=0.009,
                  mat="crate_metal")
        face_bolt(f"A_ring_cap_s_{i}", "X", sx, 0.430 + 0.070,
                  sy * 0.344, 0.795, radius=0.013, depth=0.009,
                  mat="crate_metal")

    # ---- top: lid, latch clamps, lift handles ---------------------------
    B("A_top_crown", (0, 0, 0.947), (0.760, 0.760, 0.038), "crate_body", 0.009)
    for i, (sx, sy) in enumerate(corners):
        B(f"A_lid_cap_{i}", (sx * 0.390, sy * 0.390, 0.966),
          (0.108, 0.108, 0.028), "crate_metal", 0.008, s=2)
        face_bolt(f"A_lid_cap_bolt_f_{i}", "Y", sy, 0.446,
                  sx * 0.390, 0.966, radius=0.007, depth=0.006)

    # four heavy over-centre latches around the central hatch
    for i, (sx, sy) in enumerate(corners):
        lx, ly = sx * 0.292, sy * 0.292
        B(f"A_latch_base_{i}", (lx, ly, 0.978),
          (0.098, 0.068, 0.024), "crate_dark", 0.005)
        B(f"A_latch_arm_{i}", (lx - sx * 0.018, ly, 0.995),
          (0.060, 0.042, 0.020), "crate_metal", 0.005, s=2)
        C(f"A_latch_pivot_{i}", (lx + sx * 0.028, ly, 0.990),
          0.014, 0.078, "Y", "crate_dark", verts=12, bevel=0.001)
        C(f"A_latch_pin_{i}", (lx - sx * 0.040, ly, 0.984),
          0.007, 0.030, "Z", "crate_metal", verts=8, bevel=0.001)

    # central hatch ring and cross bar
    C("A_hatch_ring", (0, 0, 0.984), 0.120, 0.018, "Z", "crate_metal",
      verts=24, bevel=0.003)
    C("A_hatch_recess", (0, 0, 0.994), 0.094, 0.013, "Z", "crate_dark",
      verts=20, bevel=0.002)
    B("A_hatch_bar_x", (0, 0, 1.001), (0.170, 0.028, 0.014), "crate_metal", 0.003)
    B("A_hatch_bar_y", (0, 0, 1.001), (0.028, 0.170, 0.014), "crate_metal", 0.003)
    C("A_hatch_hub", (0, 0, 1.008), 0.026, 0.016, "Z", "crate_dark", verts=16)

    # folding lift handles (metal bow with rubber grip)
    for i, sy in enumerate((-1, 1)):
        y = sy * 0.252
        for sx in (-1, 1):
            B(f"A_handle_mount_{i}_{sx}", (sx * 0.105, y, 0.988),
              (0.038, 0.055, 0.040), "crate_dark", 0.006, s=2)
            B(f"A_handle_upright_{i}_{sx}", (sx * 0.090, y, 1.012),
              (0.026, 0.038, 0.060), "crate_metal", 0.005, s=2)
        C(f"A_handle_bar_{i}", (0, y, 1.042), 0.014, 0.235, "X",
          "crate_metal", verts=12, bevel=0.002)
        C(f"A_handle_grip_{i}", (0, y, 1.042), 0.018, 0.125, "X",
          "crate_rubber", verts=12, bevel=0.001)
        for sx in (-1, 1):
            face_bolt(f"A_handle_bolt_{i}_{sx}", "Y", sy, 0.285,
                      sx * 0.105, 0.986, radius=0.006, depth=0.006)

    # recessed forklift notches in the front skirt
    for j, u in enumerate((-0.185, 0.185)):
        fbox(f"A_fork_channel_{j}", "Y", -1, 0.474, u, 0.050,
             0.165, 0.016, 0.050, "crate_dark", bevel=0.004, segments=1)
        fbox(f"A_fork_glow_{j}", "Y", -1, 0.483, u, 0.050,
             0.130, 0.006, 0.010, "crate_glow_blue", bevel=0.001, segments=1)

    if hd:
        for i, (sx, sy) in enumerate(corners):
            for j in range(2):
                face_bolt(f"A_top_bolt_{i}_{j}", "X", sx, 0.446,
                          sy * (0.300 + 0.055 * j), 0.960,
                          radius=0.006, depth=0.005)

    return finalize(f"Crate_A_{'HD' if hd else 'LOD'}")


# ---------------------------------------------------------------------------
# Variant B - server / technology crate
# ---------------------------------------------------------------------------

def build_crate_b(lod=False):
    if lod:
        return build_crate_b_low()
    global PARTS
    PARTS = []
    hd = True
    seg = 1

    def B(name, loc, dims, mat, bevel=0.004, s=None):
        return add_box(name, loc, dims, mat, bevel=bevel,
                       segments=seg if s is None else s)

    def C(name, loc, radius, depth, axis, mat, verts=None, bevel=0.0015):
        return add_cylinder(name, loc, radius, depth, axis, mat,
                            verts=(16 if hd else 10) if verts is None else verts,
                            bevel=bevel, segments=1)

    # ---- stacked chassis -------------------------------------------------
    B("B_base_skid", (0, 0, 0.028), (0.990, 0.990, 0.056), "crate_dark", 0.009, s=2)
    B("B_base_band", (0, 0, 0.082), (0.955, 0.955, 0.060), "crate_body", 0.014)
    B("B_lower", (0, 0, 0.220), (0.900, 0.900, 0.200), "crate_body", 0.022)
    B("B_waist", (0, 0, 0.365), (0.850, 0.850, 0.115), "crate_dark", 0.012)
    B("B_upper", (0, 0, 0.575), (0.940, 0.940, 0.290), "crate_body", 0.026, s=2)
    B("B_rim", (0, 0, 0.745), (0.985, 0.985, 0.062), "crate_dark", 0.014, s=2)
    B("B_deck", (0, 0, 0.812), (0.890, 0.890, 0.075), "crate_body", 0.012)
    B("B_connector_base", (0, 0, 0.883), (0.590, 0.530, 0.072), "crate_dark", 0.012)

    # recessed amber identification band around the waist
    for axis, sign, prefix in (("Y", -1, "f"), ("Y", 1, "b"),
                               ("X", -1, "l"), ("X", 1, "r")):
        fbox(f"B_waist_channel_{prefix}", axis, sign, 0.427, 0.0, 0.365,
             0.520, 0.012, 0.062, "crate_dark", bevel=0.002, segments=1)
        fbox(f"B_waist_amber_{prefix}", axis, sign, 0.435, 0.0, 0.365,
             0.420, 0.007, 0.016, "crate_glow_amber", bevel=0.001, segments=1)
        fbox(f"B_waist_slot_{prefix}", axis, sign, 0.437, 0.0, 0.345,
             0.250, 0.007, 0.010, "crate_dark", bevel=0.001, segments=1)

    # corner load rails with banded clamps
    for i, (sx, sy) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
        B(f"B_corner_rail_{i}", (sx * 0.482, sy * 0.482, 0.500),
          (0.040, 0.040, 0.720), "crate_metal", 0.007)
        for j, cz in enumerate((0.200, 0.490, 0.762)):
            B(f"B_corner_clamp_{i}_{j}", (sx * 0.482, sy * 0.482, cz),
              (0.062, 0.062, 0.034), "crate_dark", 0.006, s=2)
            face_bolt(f"B_corner_bolt_{i}_{j}", "Y", sy, 0.509,
                      sx * 0.482, cz, radius=0.0065, depth=0.005,
                      mat="crate_metal")

    # rail feet and top braces make the exposed corner rails structural
    for i, (sx, sy) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
        B(f"B_rail_foot_{i}", (sx * 0.482, sy * 0.482, 0.118),
          (0.070, 0.070, 0.040), "crate_metal", 0.007, s=2)
        B(f"B_rail_brace_{i}", (sx * 0.470, sy * 0.470, 0.842),
          (0.078, 0.078, 0.048), "crate_dark", 0.007, s=2)
        face_bolt(f"B_rail_foot_bolt_{i}", "Y", sy, 0.518,
                  sx * 0.482, 0.118, radius=0.006, depth=0.005)

    # deck service plates either side of the connector block
    for i, sx in enumerate((-1, 1)):
        B(f"B_deck_plate_{i}", (sx * 0.360, 0.0, 0.853),
          (0.085, 0.260, 0.014), "crate_dark", 0.003, s=1)
        for j, y in enumerate((-0.080, 0.0, 0.080)):
            B(f"B_deck_fin_{i}_{j}", (sx * 0.360, y, 0.862),
              (0.060, 0.012, 0.008), "crate_metal", 0.0015, s=1)
        for j, y in enumerate((-0.105, 0.105)):
            C(f"B_deck_bolt_{i}_{j}", (sx * 0.360, y, 0.864),
              0.006, 0.008, "Z", "crate_metal", verts=6, bevel=0.0)
        fbox(f"B_deck_amber_{i}", "Y", -1 if sx < 0 else 1, 0.462,
             0.0, 0.823, 0.280, 0.006, 0.010, "crate_glow_amber",
             bevel=0.001, segments=1)

    # ---- side vent modules ----------------------------------------------
    for axis, sign, prefix in (("X", -1, "left"), ("X", 1, "right")):
        face_frame(f"B_vent_frame_{prefix}", axis, sign, 0.480, 0.0, 0.560,
                   0.660, 0.415, 0.030, 0.026, "crate_dark",
                   bevel=0.004, segments=1)
        fbox(f"B_vent_back_{prefix}", axis, sign, 0.469, 0.0, 0.560,
             0.600, 0.010, 0.355, "crate_dark", bevel=0.002, segments=1)
        slats = 11 if hd else 4
        z0, z1 = 0.410, 0.710
        for j in range(slats):
            z = z0 + (z1 - z0) * (j / max(1, slats - 1))
            fbox(f"B_vent_slat_{prefix}_{j}", axis, sign, 0.486, 0.0, z,
                 0.570 if hd else 0.550, 0.014, 0.014,
                 "crate_metal", bevel=0.0015, segments=1)
        for j, u in enumerate((-0.210, 0.210)):
            fbox(f"B_vent_divider_{prefix}_{j}", axis, sign, 0.492, u, 0.560,
                 0.020, 0.016, 0.350, "crate_dark", bevel=0.002, segments=1)
        for j, (uu, zz) in enumerate(((-0.295, 0.750), (0.295, 0.750),
                                      (-0.295, 0.370), (0.295, 0.370))):
            face_bolt(f"B_vent_bolt_{prefix}_{j}", axis, sign, 0.495,
                      uu, zz, radius=0.008, depth=0.006)
        # amber status slits at the top and bottom of each vent
        for j, zz in enumerate((0.765, 0.355)):
            fbox(f"B_vent_glow_{prefix}_{j}", axis, sign, 0.498, 0.0, zz,
                 0.520, 0.006, 0.009, "crate_glow_amber",
                 bevel=0.001, segments=1)

    # small service hatch under each vent stack
    for axis, sign, prefix in (("X", -1, "left"), ("X", 1, "right")):
        fbox(f"B_lower_hatch_{prefix}", axis, sign, 0.455, 0.0, 0.205,
             0.420, 0.014, 0.090, "crate_dark", bevel=0.004, segments=1)
        fbox(f"B_lower_hatch_in_{prefix}", axis, sign, 0.464, 0.0, 0.205,
             0.350, 0.008, 0.060, "crate_body", bevel=0.002, segments=1)
        for j, u in enumerate((-0.135, -0.045, 0.045, 0.135)):
            fbox(f"B_lower_hatch_slot_{prefix}_{j}", axis, sign, 0.470,
                 u, 0.205, 0.048, 0.006, 0.014, "crate_dark",
                 bevel=0.001, segments=1)

    # ---- front service stack --------------------------------------------
    # three protruding equipment drawers on the left half of the front
    for j, z in enumerate((0.170, 0.265, 0.360)):
        B(f"B_drawer_{j}", (-0.130, -0.485, z), (0.460, 0.050, 0.076),
          "crate_body", 0.008, s=2)
        # local face detail: wide dark slot, amber LEDs, pale index plate
        add_box(f"B_drawer_slot_{j}", (-0.230, -0.514, z),
                (0.165, 0.010, 0.030), "crate_dark", bevel=0.002, segments=1)
        add_box(f"B_drawer_slot_in_{j}", (-0.230, -0.521, z),
                (0.135, 0.005, 0.012), "crate_metal", bevel=0.001, segments=1)
        for k in range(3):
            add_box(f"B_drawer_led_{j}_{k}", (0.010 + 0.032 * k, -0.516, z),
                    (0.012, 0.009, 0.012), "crate_glow_amber",
                    bevel=0.001, segments=1)
        add_box(f"B_drawer_label_{j}", (-0.095, -0.515, z),
                (0.070, 0.007, 0.018), "crate_metal", bevel=0.001, segments=1)

    # amber cable bay, right of the drawers
    B("B_port_bay", (0.300, -0.468, 0.300), (0.160, 0.050, 0.330),
      "crate_dark", 0.007, s=2)
    for j, z in enumerate((0.175, 0.290, 0.405)):
        C(f"B_port_ring_{j}", (0.300, -0.503, z), 0.057, 0.024, "Y",
          "crate_metal", verts=16, bevel=0.003)
        C(f"B_port_boot_{j}", (0.300, -0.519, z), 0.041, 0.018, "Y",
          "crate_rubber", verts=14, bevel=0.003)
        C(f"B_port_inner_{j}", (0.300, -0.528, z), 0.034, 0.008, "Y",
          "crate_dark", verts=16, bevel=0.002)
        C(f"B_port_amber_{j}", (0.300, -0.535, z), 0.021, 0.010, "Y",
          "crate_glow_amber", verts=12, bevel=0.001)
    fbox("B_port_bay_glow", "Y", -1, 0.506, 0.300, 0.447,
         0.135, 0.006, 0.010, "crate_glow_amber", bevel=0.001, segments=1)

    # screen / control module above the drawers
    B("B_screen_bezel", (0.0, -0.480, 0.610), (0.520, 0.040, 0.235),
      "crate_dark", 0.010, s=2)
    B("B_screen_frame_top", (0.0, -0.503, 0.714), (0.500, 0.014, 0.020),
      "crate_metal", 0.003, s=1)
    add_box("B_screen_glass", (0.0, -0.504, 0.616), (0.395, 0.008, 0.135),
            "crate_glow_blue", bevel=0.002, segments=1)
    for j, z in enumerate((0.573, 0.616, 0.659)):
        add_box(f"B_screen_scan_{j}", (0.0, -0.510, z), (0.390, 0.005, 0.007),
                "crate_dark", bevel=0.001, segments=1)
    for j, u in enumerate((-0.215, 0.215)):
        add_box(f"B_screen_side_{j}", (u, -0.508, 0.616),
                (0.012, 0.007, 0.135), "crate_glow_amber",
                bevel=0.001, segments=1)
    for j, (u, z) in enumerate(((-0.235, 0.720), (0.235, 0.720),
                                (-0.235, 0.500), (0.235, 0.500))):
        add_box(f"B_screen_bolt_{j}", (u, -0.508, z),
                (0.022, 0.012, 0.022), "crate_metal", bevel=0.002, segments=1)

    # indicator row under the screen
    B("B_indicator_strip", (0.0, -0.472, 0.460), (0.470, 0.024, 0.036),
      "crate_body", 0.005)
    for j, u in enumerate((-0.180, -0.110, -0.040, 0.030, 0.100, 0.170)):
        add_box(f"B_indicator_{j}", (u, -0.489, 0.460),
                (0.038, 0.010, 0.012), "crate_glow_amber" if j % 3 else "crate_glow_blue",
                bevel=0.001, segments=1)

    # ---- rear service panel ---------------------------------------------
    fbox("B_back_panel", "Y", 1, 0.474, 0.0, 0.560,
         0.570, 0.018, 0.390, "crate_dark", bevel=0.006, segments=2)
    fbox("B_back_panel_plate", "Y", 1, 0.486, 0.0, 0.560,
         0.510, 0.008, 0.330, "crate_body", bevel=0.003, segments=1)
    rear_slats = 8 if hd else 3
    for j in range(rear_slats):
        z = 0.420 + (0.280 * j / max(1, rear_slats - 1))
        fbox(f"B_back_slat_{j}", "Y", 1, 0.494, 0.0, z,
             0.400, 0.008, 0.012, "crate_metal", bevel=0.001, segments=1)
    for j, u in enumerate((-0.185, 0.0, 0.185)):
        C(f"B_back_port_{j}", (u, 0.492, 0.255), 0.050, 0.024, "Y",
          "crate_metal", verts=14, bevel=0.002)
        C(f"B_back_port_glow_{j}", (u, 0.505, 0.255), 0.022, 0.010, "Y",
          "crate_glow_amber", verts=12, bevel=0.001)
    fbox("B_back_glow", "Y", 1, 0.500, 0.0, 0.742,
         0.430, 0.006, 0.009, "crate_glow_blue", bevel=0.001, segments=1)

    # ---- top connector / heat exchanger ---------------------------------
    B("B_connector_plinth", (0.0, 0.0, 0.930), (0.470, 0.400, 0.026),
      "crate_metal", 0.006, s=2)
    # central fin stack
    B("B_heatsink_base", (0.0, 0.045, 0.949), (0.330, 0.200, 0.028),
      "crate_dark", 0.005)
    fin_count = 9 if hd else 4
    for j in range(fin_count):
        x = -0.132 + 0.264 * (j / max(1, fin_count - 1))
        add_box(f"B_heatsink_fin_{j}", (x, 0.045, 0.974),
                (0.014, 0.185, 0.055), "crate_metal", bevel=0.002, segments=1)
    # corner connectors and data spires
    for j, (sx, sy) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
        C(f"B_top_connector_{j}", (sx * 0.170, sy * 0.135, 0.953),
          0.050, 0.050, "Z", "crate_dark", verts=16, bevel=0.003)
        C(f"B_top_connector_ring_{j}", (sx * 0.170, sy * 0.135, 0.978),
          0.038, 0.012, "Z", "crate_metal", verts=16, bevel=0.002)
        if j < 2:
            C(f"B_top_connector_glow_{j}", (sx * 0.170, sy * 0.135, 0.987),
              0.019, 0.008, "Z", "crate_glow_amber", verts=12, bevel=0.001)
    for j, sx in enumerate((-1, 1)):
        C(f"B_data_spire_base_{j}", (sx * 0.160, -0.120, 0.925),
          0.044, 0.060, "Z", "crate_dark", verts=16, bevel=0.002)
        C(f"B_data_spire_{j}", (sx * 0.160, -0.120, 0.966),
          0.026, 0.085, "Z", "crate_metal", verts=12, bevel=0.002)
        C(f"B_data_spire_glow_{j}", (sx * 0.160, -0.120, 1.012),
          0.020, 0.014, "Z", "crate_glow_blue", verts=12, bevel=0.001)
    # cyan trim around the top deck
    for axis, sign, prefix in (("Y", -1, "f"), ("Y", 1, "b"),
                               ("X", -1, "l"), ("X", 1, "r")):
        fbox(f"B_deck_glow_{prefix}", axis, sign, 0.447, 0.0, 0.846,
             0.560, 0.006, 0.010, "crate_glow_blue", bevel=0.001, segments=1)

    if hd:
        # small labels, corner vents, extra cable clips
        for i, (sx, sy) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
            B(f"B_top_corner_pad_{i}", (sx * 0.305, sy * 0.305, 0.838),
              (0.055, 0.055, 0.018), "crate_dark", 0.004, s=1)
        for j, z in enumerate((0.095, 0.120)):
            fbox(f"B_base_vent_f_{j}", "Y", -1, 0.487, 0.0, z,
                 0.620, 0.010, 0.012, "crate_dark", bevel=0.001, segments=1)

    return finalize(f"Crate_B_{'HD' if hd else 'LOD'}")


# ---------------------------------------------------------------------------
# Variant C - hazmat / rugged crate
# ---------------------------------------------------------------------------

def build_crate_c(lod=False):
    if lod:
        return build_crate_c_low()
    global PARTS
    PARTS = []
    hd = True
    seg = 1

    def B(name, loc, dims, mat, bevel=0.004, s=None, rot=(0, 0, 0)):
        return add_box(name, loc, dims, mat, bevel=bevel,
                       segments=seg if s is None else s, rot=rot)

    def C(name, loc, radius, depth, axis, mat, verts=None, bevel=0.0015):
        return add_cylinder(name, loc, radius, depth, axis, mat,
                            verts=(16 if hd else 10) if verts is None else verts,
                            bevel=bevel, segments=1)

    # ---- heavy hull ------------------------------------------------------
    B("C_skid", (0, 0, 0.040), (0.980, 0.980, 0.080), "crate_dark", 0.018, s=2)
    B("C_skid_rim", (0, 0, 0.088), (0.940, 0.940, 0.030), "crate_body", 0.008)
    B("C_lower_band", (0, 0, 0.135), (0.930, 0.930, 0.105), "crate_dark", 0.018)
    B("C_hull", (0, 0, 0.485), (0.900, 0.900, 0.620), "crate_body", 0.030,
      s=3 if hd else 2)
    B("C_upper_band", (0, 0, 0.810), (0.930, 0.930, 0.075), "crate_dark", 0.014)
    B("C_lid", (0, 0, 0.885), (0.900, 0.900, 0.085), "crate_body", 0.025, s=2)
    B("C_lid_rim", (0, 0, 0.925), (0.860, 0.860, 0.030), "crate_dark", 0.008)

    # ---- hazard placards around the lower hull --------------------------
    for axis, sign, prefix in (("Y", -1, "front"), ("Y", 1, "back"),
                               ("X", -1, "left"), ("X", 1, "right")):
        hazard_placard(f"C_hazard_{prefix}", axis, sign, 0.454,
                       0.235, 0.590, 0.135, bars=5, band=0.075, hd=hd)

    # ---- reinforced corners ---------------------------------------------
    for i, (sx, sy) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
        cx, cy = sx * 0.438, sy * 0.438
        B(f"C_corner_core_{i}", (cx, cy, 0.510),
          (0.120, 0.120, 0.780), "crate_dark", 0.012)
        for j, cz in enumerate((0.165, 0.510, 0.850 if hd else 0.815)):
            B(f"C_corner_cast_{i}_{j}", (cx, cy, cz),
              (0.155, 0.155, 0.110), "crate_body", 0.010, s=2)
            face_bolt(f"C_corner_bolt_f_{i}_{j}", "Y", sy, 0.514,
                      cx, cz, radius=0.008, depth=0.007)
            face_bolt(f"C_corner_bolt_s_{i}_{j}", "X", sx, 0.514,
                      cy, cz, radius=0.008, depth=0.007)
        for j, cz in enumerate((0.330, 0.680)):
            B(f"C_corner_rubber_{i}_{j}", (cx, cy, cz),
              (0.100, 0.100, 0.145), "crate_rubber", 0.010)
        B(f"C_corner_edge_{i}", (cx + sx * 0.059, cy + sy * 0.059, 0.510),
          (0.026, 0.026, 0.650), "crate_metal", 0.004)

    # ---- side lifting handles -------------------------------------------
    for axis, sign, prefix in (("X", -1, "left"), ("X", 1, "right")):
        for j, u in enumerate((-0.175, 0.175)):
            fbox(f"C_handle_mount_{prefix}_{j}", axis, sign, 0.462, u, 0.565,
                 0.115, 0.035, 0.165, "crate_metal", bevel=0.005, segments=2)
            fbox(f"C_handle_arm_{prefix}_{j}", axis, sign, 0.486, u, 0.565,
                 0.055, 0.070, 0.185, "crate_body", bevel=0.007, segments=2)
            face_bolt(f"C_handle_bolt_{prefix}_{j}", axis, sign, 0.499,
                      u, 0.565, radius=0.009, depth=0.006)
        C(f"C_handle_grip_{prefix}", (sign * 0.491, 0.0, 0.565),
          0.028, 0.355, "Y", "crate_metal", verts=14, bevel=0.003)
        C(f"C_handle_rubber_{prefix}", (sign * 0.491, 0.0, 0.565),
          0.033, 0.220, "Y", "crate_rubber", verts=14, bevel=0.003)

    # ---- circular pressure valve on the front ---------------------------
    C("C_valve_flange", (0.0, -0.461, 0.550), 0.195, 0.036, "Y",
      "crate_metal", verts=28, bevel=0.005)
    C("C_valve_recess", (0.0, -0.484, 0.550), 0.165, 0.018, "Y",
      "crate_dark", verts=28, bevel=0.003)
    add_torus("C_valve_wheel", (0.0, -0.508, 0.550), 0.138, 0.019, "Y",
              "crate_metal", major_segments=28 if hd else 16,
              minor_segments=8 if hd else 6)
    for j in range(6 if hd else 4):
        angle = j * (math.pi / (6 if hd else 4))
        add_box(f"C_valve_spoke_{j}", (0.0, -0.506, 0.550),
                (0.250, 0.020, 0.030), "crate_metal",
                bevel=0.003, segments=1, rot=(0.0, angle, 0.0))
    C("C_valve_hub", (0.0, -0.517, 0.550), 0.056, 0.034, "Y",
      "crate_metal", verts=20, bevel=0.004)
    C("C_valve_hub_glow", (0.0, -0.537, 0.550), 0.024, 0.012, "Y",
      "crate_warning", verts=16, bevel=0.002)
    for j in range(8 if hd else 4):
        angle = TAU * j / (8 if hd else 4)
        u = math.cos(angle) * 0.178
        z = 0.550 + math.sin(angle) * 0.178
        face_bolt(f"C_valve_bolt_{j}", "Y", -1, 0.478, u, z,
                  radius=0.010, depth=0.008)
    # small pressure gauge beside the valve
    C("C_gauge_ring", (0.262, -0.454, 0.575), 0.062, 0.028, "Y",
      "crate_metal", verts=16, bevel=0.003)
    C("C_gauge_face", (0.262, -0.471, 0.575), 0.044, 0.010, "Y",
      "crate_dark", verts=16, bevel=0.002)
    add_box("C_gauge_needle", (0.262, -0.478, 0.590),
            (0.008, 0.006, 0.044), "crate_warning", bevel=0.001,
            segments=1, rot=(0.0, D(28), 0.0))
    C("C_gauge_hub", (0.262, -0.480, 0.575), 0.012, 0.010, "Y",
      "crate_metal", verts=12, bevel=0.001)

    # ---- top hatch, beacon and pressure canister ------------------------
    C("C_hatch_rim", (0.0, 0.0, 0.941), 0.205, 0.030, "Z",
      "crate_metal", verts=28, bevel=0.004)
    C("C_hatch_plate", (0.0, 0.0, 0.954), 0.176, 0.020, "Z",
      "crate_dark", verts=24, bevel=0.003)
    for j in range(8 if hd else 4):
        angle = TAU * j / (8 if hd else 4)
        u = math.cos(angle) * 0.184
        v = math.sin(angle) * 0.184
        hex_bolt(f"C_hatch_bolt_{j}", (u, v, 0.960), "Z",
                 radius=0.010, depth=0.010)
    add_box("C_hatch_bar", (0.0, 0.0, 0.971), (0.235, 0.030, 0.022),
            "crate_metal", bevel=0.003, segments=2)
    C("C_hatch_hub", (0.0, 0.0, 0.980), 0.040, 0.020, "Z",
      "crate_dark", verts=16, bevel=0.002)

    # red/orange warning beacon, caged
    C("C_beacon_base", (-0.300, -0.250, 0.944), 0.060, 0.040, "Z",
      "crate_dark", verts=16, bevel=0.003)
    C("C_beacon_stem", (-0.300, -0.250, 0.966), 0.035, 0.025, "Z",
      "crate_metal", verts=12, bevel=0.002)
    add_sphere("C_beacon_dome", (-0.300, -0.250, 0.984), 0.041,
               "crate_warning", segments=16 if hd else 10,
               rings=8 if hd else 5, scale_z=0.80)
    add_torus("C_beacon_cage", (-0.300, -0.250, 1.024), 0.052, 0.005, "Z",
              "crate_metal", major_segments=16 if hd else 10,
              minor_segments=6 if hd else 4)
    for j in range(3 if hd else 2):
        angle = TAU * j / (3 if hd else 2)
        u = -0.300 + math.cos(angle) * 0.052
        v = -0.250 + math.sin(angle) * 0.052
        add_box(f"C_beacon_guard_{j}", (u, v, 0.998),
                (0.008, 0.008, 0.072), "crate_metal", bevel=0.001, segments=1)

    # upright pressure canister on the rear deck: dark bottle, metal clamp
    # bands, warning collar, domed cap and a small hand-wheel valve
    C("C_canister", (0.265, 0.225, 0.978), 0.103, 0.105, "Z",
      "crate_body", verts=24 if hd else 12, bevel=0.006)
    C("C_canister_foot", (0.265, 0.225, 0.932), 0.110, 0.018, "Z",
      "crate_metal", verts=24 if hd else 12, bevel=0.003)
    C("C_canister_top", (0.265, 0.225, 1.025), 0.108, 0.018, "Z",
      "crate_metal", verts=24 if hd else 12, bevel=0.003)
    C("C_canister_band", (0.265, 0.225, 0.974), 0.108, 0.016, "Z",
      "crate_dark", verts=24 if hd else 12, bevel=0.003)
    C("C_canister_ring_glow", (0.265, 0.225, 1.002), 0.110, 0.012, "Z",
      "crate_warning", verts=24 if hd else 12, bevel=0.001)
    add_sphere("C_canister_dome", (0.265, 0.225, 1.041), 0.100,
               "crate_metal", segments=20 if hd else 12,
               rings=8 if hd else 5, scale_z=0.26)
    add_torus("C_canister_guard", (0.265, 0.225, 1.059), 0.072, 0.006, "Z",
              "crate_metal", major_segments=20 if hd else 12,
              minor_segments=6 if hd else 4)
    add_torus("C_canister_wheel", (0.265, 0.225, 1.073), 0.047, 0.008, "Z",
              "crate_metal", major_segments=20 if hd else 12,
              minor_segments=6 if hd else 4)
    for j in range(3):
        add_box(f"C_canister_wheel_spoke_{j}", (0.265, 0.225, 1.072),
                (0.088, 0.012, 0.010), "crate_metal",
                bevel=0.001, segments=1, rot=(0.0, 0.0, D(60 * j)))
    C("C_canister_wheel_hub", (0.265, 0.225, 1.073), 0.017, 0.022, "Z",
      "crate_dark", verts=12, bevel=0.001)
    C("C_canister_valve", (0.265, 0.148, 1.014), 0.030, 0.040, "Y",
      "crate_metal", verts=12, bevel=0.002)
    C("C_canister_valve_cap", (0.265, 0.122, 1.014), 0.018, 0.016, "Y",
      "crate_dark", verts=12, bevel=0.001)
    for j, (u, v) in enumerate(((0.330, 0.225), (0.200, 0.225),
                                 (0.265, 0.290), (0.265, 0.160))):
        hex_bolt(f"C_canister_bolt_{j}", (u, v, 1.036), "Z",
                 radius=0.006, depth=0.006)

    # piping from canister into the lid, plus deck hardware
    add_box("C_canister_pipe_a", (0.265, 0.225, 0.914),
            (0.034, 0.150, 0.020), "crate_metal", bevel=0.003, segments=1)
    add_box("C_canister_pipe_b", (0.320, 0.300, 0.914),
            (0.140, 0.034, 0.020), "crate_metal", bevel=0.003, segments=1)
    for j, (u, v) in enumerate(((-0.360, 0.300), (0.360, -0.300),
                                (-0.360, -0.300))):
        C(f"C_deck_port_{j}", (u, v, 0.934), 0.035, 0.026, "Z",
          "crate_dark", verts=12, bevel=0.002)
        C(f"C_deck_port_glow_{j}", (u, v, 0.949), 0.017, 0.008, "Z",
          "crate_warning" if j % 2 else "crate_glow_amber",
          verts=10, bevel=0.001)

    # lower warning thresholds on all four faces
    for axis, sign, prefix in (("Y", -1, "f"), ("Y", 1, "b"),
                               ("X", -1, "l"), ("X", 1, "r")):
        fbox(f"C_lower_glow_{prefix}", axis, sign, 0.472, 0.0, 0.135,
             0.540, 0.006, 0.010, "crate_warning", bevel=0.001, segments=1)

    if hd:
        # extra reinforcing gussets between corners and hull
        for i, (sx, sy) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
            for j, z in enumerate((0.285, 0.735)):
                B(f"C_gusset_{i}_{j}", (sx * 0.390, sy * 0.390, z),
                  (0.120, 0.095, 0.032), "crate_body", 0.006, s=1)

        # recessed warning trim along the lid cheeks
        for axis, sign, prefix in (("Y", -1, "front"), ("Y", 1, "back")):
            fbox(f"C_lid_trim_channel_{prefix}", axis, sign, 0.449, 0.0, 0.915,
                 0.640, 0.010, 0.036, "crate_dark", bevel=0.002, segments=1)
            fbox(f"C_lid_trim_glow_{prefix}", axis, sign, 0.457, 0.0, 0.915,
                 0.540, 0.006, 0.012, "crate_warning",
                 bevel=0.001, segments=1)
            for j, u in enumerate((-0.295, 0.295)):
                face_bolt(f"C_lid_trim_bolt_{prefix}_{j}", axis, sign, 0.454,
                          u, 0.915, radius=0.006, depth=0.005)

        # triangular hazmat plaques above the side handles
        for axis, sign, prefix in (("X", -1, "left"), ("X", 1, "right")):
            fbox(f"C_side_plate_{prefix}", axis, sign, 0.452, 0.0, 0.735,
                 0.230, 0.012, 0.105, "crate_dark", bevel=0.003, segments=1)
            triangle = [(-0.040, 0.730), (0.040, 0.730), (0.0, 0.785)]
            add_face_prism(f"C_side_triangle_{prefix}", triangle,
                           axis, sign, 0.460, 0.004, "crate_warning")
            fbox(f"C_side_triangle_bar_{prefix}", axis, sign, 0.464, 0.0, 0.748,
                 0.010, 0.004, 0.030, "crate_dark", bevel=0.0005, segments=1)
            for j, u in enumerate((-0.085, 0.085)):
                face_bolt(f"C_side_plate_bolt_{prefix}_{j}", axis, sign, 0.459,
                          u, 0.712, radius=0.0055, depth=0.005)

        # rear exhaust grille
        fbox("C_back_vent_plate", "Y", 1, 0.452, 0.0, 0.520,
             0.350, 0.014, 0.250, "crate_dark", bevel=0.004, segments=1)
        for j, z in enumerate((0.435, 0.478, 0.521, 0.564, 0.607)):
            fbox(f"C_back_vent_slat_{j}", "Y", 1, 0.462, 0.0, z,
                 0.300, 0.008, 0.014, "crate_metal", bevel=0.001, segments=1)
        for j, (u, z) in enumerate(((-0.145, 0.420), (0.145, 0.420),
                                     (-0.145, 0.620), (0.145, 0.620))):
            face_bolt(f"C_back_vent_bolt_{j}", "Y", 1, 0.459,
                      u, z, radius=0.0065, depth=0.005)

    return finalize(f"Crate_C_{'HD' if hd else 'LOD'}")


# ---------------------------------------------------------------------------
# low-LOD variants - distinct, readable silhouettes at 500-1500 triangles
# ---------------------------------------------------------------------------

def low_box(name, loc, dims, mat, **kw):
    kw.setdefault("bevel", 0.0)
    kw.setdefault("segments", 1)
    kw.setdefault("smooth", False)
    return add_box(name, loc, dims, mat, **kw)


def build_crate_a_low():
    global PARTS
    PARTS = []
    corners = [(-1, -1), (1, -1), (-1, 1), (1, 1)]

    add_box("A_L_skid", (0, 0, 0.040), (0.940, 0.940, 0.080),
            "crate_dark", bevel=0.010, segments=1, smooth=False)
    add_box("A_L_hull", (0, 0, 0.485), (0.860, 0.860, 0.735),
            "crate_body", bevel=0.026, segments=1, smooth=False)
    add_box("A_L_lower_belt", (0, 0, 0.135), (0.890, 0.890, 0.045),
            "crate_dark", bevel=0.006, segments=1, smooth=False)
    add_box("A_L_lid", (0, 0, 0.917), (0.920, 0.920, 0.100),
            "crate_body", bevel=0.016, segments=1, smooth=False)
    low_box("A_L_lid_inset", (0, 0, 0.975), (0.700, 0.700, 0.026), "crate_dark")
    low_box("A_L_crown", (0, 0, 0.948), (0.760, 0.760, 0.038), "crate_body")

    for i, (sx, sy) in enumerate(corners):
        cx, cy = sx * 0.430, sy * 0.430
        low_box(f"A_L_post_{i}", (cx, cy, 0.490),
                (0.110, 0.110, 0.790), "crate_dark")
        add_box(f"A_L_collar_{i}", (cx, cy, 0.510),
                (0.140, 0.140, 0.140), "crate_body",
                bevel=0.010, segments=1, smooth=False)
        low_box(f"A_L_topcap_{i}", (cx, cy, 0.840),
                (0.148, 0.148, 0.070), "crate_metal")
        low_box(f"A_L_rubber_{i}", (cx, cy, 0.330),
                (0.100, 0.100, 0.150), "crate_rubber")
        low_box(f"A_L_topcap_bolt_{i}", (cx, cy - sy * 0.077, 0.840),
                (0.024, 0.012, 0.024), "crate_metal")
        low_box(f"A_L_collar_bolt_{i}", (cx, cy - sy * 0.077, 0.510),
                (0.022, 0.012, 0.034), "crate_metal")

    for axis, sign, prefix in (("Y", -1, "front"), ("Y", 1, "back"),
                               ("X", -1, "left"), ("X", 1, "right")):
        fbox(f"A_L_panel_{prefix}", axis, sign, 0.441, 0.0, 0.485,
             0.540, 0.012, 0.440, "crate_dark", bevel=0.0, segments=1,
             smooth=False)
        for j, z in enumerate((0.258, 0.712)):
            fbox(f"A_L_panel_rail_{prefix}_{j}", axis, sign, 0.456, 0.0, z,
                 0.555, 0.012, 0.020, "crate_metal", bevel=0.0, segments=1,
                 smooth=False)
        fbox(f"A_L_ring_channel_{prefix}", axis, sign, 0.450, 0.0, 0.795,
             0.700, 0.020, 0.045, "crate_dark", bevel=0.0, segments=1,
             smooth=False)
        fbox(f"A_L_ring_{prefix}", axis, sign, 0.462, 0.0, 0.795,
             0.650, 0.008, 0.020, "crate_glow_blue", bevel=0.0, segments=1,
             smooth=False)

    # top handles
    for i, sy in enumerate((-1, 1)):
        y = sy * 0.252
        for sx in (-1, 1):
            low_box(f"A_L_handle_up_{i}_{sx}", (sx * 0.090, y, 0.992),
                    (0.030, 0.042, 0.075), "crate_metal")
        add_cylinder(f"A_L_handle_{i}", (0, y, 1.030), 0.016, 0.230, "X",
                     "crate_metal", verts=8, bevel=0.0, smooth=True)
        add_cylinder(f"A_L_handle_grip_{i}", (0, y, 1.030), 0.020, 0.115, "X",
                     "crate_rubber", verts=8, bevel=0.0, smooth=True)

    # four clamp latches
    for i, (sx, sy) in enumerate(corners):
        low_box(f"A_L_latch_{i}", (sx * 0.292, sy * 0.292, 0.990),
                (0.100, 0.068, 0.038), "crate_metal")
        low_box(f"A_L_latch_base_{i}", (sx * 0.292, sy * 0.292, 0.972),
                (0.110, 0.080, 0.018), "crate_dark")

    add_cylinder("A_L_hatch_ring", (0, 0, 0.988), 0.118, 0.020, "Z",
                 "crate_metal", verts=16, bevel=0.0, smooth=True)
    low_box("A_L_hatch_x", (0, 0, 1.001), (0.170, 0.030, 0.014), "crate_metal")
    low_box("A_L_hatch_y", (0, 0, 1.001), (0.030, 0.170, 0.014), "crate_metal")

    for j, u in enumerate((-0.185, 0.185)):
        fbox(f"A_L_fork_{j}", "Y", -1, 0.476, u, 0.050,
             0.165, 0.016, 0.050, "crate_dark", bevel=0.0, segments=1,
             smooth=False)
    return finalize("Crate_A_LOD")


def build_crate_b_low():
    global PARTS
    PARTS = []
    corners = [(-1, -1), (1, -1), (-1, 1), (1, 1)]

    low_box("B_L_base_skid", (0, 0, 0.028), (0.990, 0.990, 0.056), "crate_dark")
    low_box("B_L_base_band", (0, 0, 0.082), (0.955, 0.955, 0.060), "crate_body")
    low_box("B_L_lower", (0, 0, 0.220), (0.900, 0.900, 0.200), "crate_body")
    low_box("B_L_waist", (0, 0, 0.365), (0.850, 0.850, 0.115), "crate_dark")
    add_box("B_L_upper", (0, 0, 0.575), (0.940, 0.940, 0.290),
            "crate_body", bevel=0.020, segments=1, smooth=False)
    low_box("B_L_rim", (0, 0, 0.745), (0.985, 0.985, 0.062), "crate_dark")
    low_box("B_L_deck", (0, 0, 0.812), (0.890, 0.890, 0.075), "crate_body")
    low_box("B_L_connector_base", (0, 0, 0.883), (0.590, 0.530, 0.072),
            "crate_dark")

    for i, (sx, sy) in enumerate(corners):
        low_box(f"B_L_corner_{i}", (sx * 0.482, sy * 0.482, 0.500),
                (0.040, 0.040, 0.720), "crate_metal")
        low_box(f"B_L_corner_clamp_{i}", (sx * 0.482, sy * 0.482, 0.490),
                (0.064, 0.064, 0.040), "crate_dark")
        low_box(f"B_L_corner_top_{i}", (sx * 0.482, sy * 0.482, 0.780),
                (0.064, 0.064, 0.040), "crate_dark")

    for axis, sign, prefix in (("Y", -1, "f"), ("Y", 1, "b"),
                               ("X", -1, "l"), ("X", 1, "r")):
        fbox(f"B_L_waist_channel_{prefix}", axis, sign, 0.427, 0.0, 0.365,
             0.520, 0.012, 0.062, "crate_dark", bevel=0.0, segments=1,
             smooth=False)
        fbox(f"B_L_waist_amber_{prefix}", axis, sign, 0.435, 0.0, 0.365,
             0.420, 0.007, 0.016, "crate_glow_amber", bevel=0.0, segments=1,
             smooth=False)

    for axis, sign, prefix in (("X", -1, "left"), ("X", 1, "right")):
        fbox(f"B_L_vent_back_{prefix}", axis, sign, 0.469, 0.0, 0.560,
             0.600, 0.010, 0.355, "crate_dark", bevel=0.0, segments=1,
             smooth=False)
        face_frame(f"B_L_vent_frame_{prefix}", axis, sign, 0.480, 0.0, 0.560,
                   0.660, 0.415, 0.030, 0.026, "crate_dark",
                   bevel=0.0, segments=1)
        for j, z in enumerate((0.420, 0.500, 0.580, 0.660)):
            fbox(f"B_L_vent_slat_{prefix}_{j}", axis, sign, 0.486, 0.0, z,
                 0.550, 0.014, 0.016, "crate_metal", bevel=0.0, segments=1,
                 smooth=False)
        for j, z in enumerate((0.762, 0.360)):
            fbox(f"B_L_vent_glow_{prefix}_{j}", axis, sign, 0.498, 0.0, z,
                 0.520, 0.006, 0.010, "crate_glow_amber", bevel=0.0,
                 segments=1, smooth=False)

    # front stacked modules and cable bay
    for j, z in enumerate((0.170, 0.265, 0.360)):
        low_box(f"B_L_drawer_{j}", (-0.130, -0.485, z),
                (0.460, 0.050, 0.076), "crate_body")
        low_box(f"B_L_drawer_slot_{j}", (-0.130, -0.514, z),
                (0.240, 0.010, 0.030), "crate_dark")
        low_box(f"B_L_drawer_led_{j}", (0.020, -0.515, z),
                (0.040, 0.008, 0.016), "crate_glow_amber")
    low_box("B_L_port_bay", (0.300, -0.462, 0.300), (0.160, 0.032, 0.330),
            "crate_dark")
    for j, z in enumerate((0.175, 0.285, 0.395)):
        add_cylinder(f"B_L_port_ring_{j}", (0.300, -0.480, z), 0.052, 0.022,
                     "Y", "crate_metal", verts=10, bevel=0.0, smooth=True)
        add_cylinder(f"B_L_port_led_{j}", (0.300, -0.496, z), 0.026, 0.011,
                     "Y", "crate_glow_amber", verts=8, bevel=0.0, smooth=True)

    low_box("B_L_screen_bezel", (0.0, -0.480, 0.610), (0.520, 0.040, 0.235),
            "crate_dark")
    low_box("B_L_screen_glass", (0.0, -0.504, 0.616), (0.395, 0.008, 0.135),
            "crate_glow_blue")
    for j, u in enumerate((-0.215, 0.215)):
        low_box(f"B_L_screen_side_{j}", (u, -0.508, 0.616),
                (0.012, 0.007, 0.135), "crate_glow_amber")
    low_box("B_L_indicator_strip", (0.0, -0.472, 0.460), (0.470, 0.024, 0.036),
            "crate_body")
    for j, u in enumerate((-0.150, -0.050, 0.050, 0.150)):
        low_box(f"B_L_indicator_{j}", (u, -0.489, 0.460),
                (0.042, 0.010, 0.012),
                "crate_glow_amber" if j % 2 else "crate_glow_blue")

    fbox("B_L_back_panel", "Y", 1, 0.474, 0.0, 0.560,
         0.570, 0.018, 0.390, "crate_dark", bevel=0.0, segments=1,
         smooth=False)
    for j, z in enumerate((0.440, 0.530, 0.620)):
        fbox(f"B_L_back_slat_{j}", "Y", 1, 0.486, 0.0, z,
             0.410, 0.008, 0.014, "crate_metal", bevel=0.0, segments=1,
             smooth=False)

    # top connectors
    low_box("B_L_connector_plinth", (0.0, 0.0, 0.930), (0.470, 0.400, 0.026),
            "crate_metal")
    low_box("B_L_heatsink_base", (0.0, 0.045, 0.949), (0.330, 0.200, 0.028),
            "crate_dark")
    for j, x in enumerate((-0.120, -0.040, 0.040, 0.120)):
        low_box(f"B_L_fin_{j}", (x, 0.045, 0.978),
                (0.015, 0.185, 0.055), "crate_metal")
    for j, (sx, sy) in enumerate(corners):
        add_cylinder(f"B_L_connector_{j}", (sx * 0.170, sy * 0.135, 0.960),
                     0.047, 0.054, "Z", "crate_dark", verts=8, bevel=0.0,
                     smooth=True)
    for j, sx in enumerate((-1, 1)):
        add_cylinder(f"B_L_spire_{j}", (sx * 0.160, -0.120, 0.966),
                     0.026, 0.090, "Z", "crate_metal", verts=8, bevel=0.0,
                     smooth=True)
        add_cylinder(f"B_L_spire_glow_{j}", (sx * 0.160, -0.120, 1.012),
                     0.020, 0.014, "Z", "crate_glow_blue", verts=8,
                     bevel=0.0, smooth=True)
    for axis, sign, prefix in (("Y", -1, "f"), ("Y", 1, "b"),
                               ("X", -1, "l"), ("X", 1, "r")):
        fbox(f"B_L_deck_glow_{prefix}", axis, sign, 0.447, 0.0, 0.846,
             0.560, 0.006, 0.010, "crate_glow_blue", bevel=0.0, segments=1,
             smooth=False)
    return finalize("Crate_B_LOD")


def build_crate_c_low():
    global PARTS
    PARTS = []
    corners = [(-1, -1), (1, -1), (-1, 1), (1, 1)]

    low_box("C_L_skid", (0, 0, 0.040), (0.980, 0.980, 0.080), "crate_dark")
    low_box("C_L_skid_rim", (0, 0, 0.088), (0.940, 0.940, 0.030), "crate_body")
    low_box("C_L_lower_band", (0, 0, 0.135), (0.930, 0.930, 0.105),
            "crate_dark")
    add_box("C_L_hull", (0, 0, 0.485), (0.900, 0.900, 0.620),
            "crate_body", bevel=0.032, segments=1, smooth=False)
    low_box("C_L_upper_band", (0, 0, 0.810), (0.930, 0.930, 0.075),
            "crate_dark")
    add_box("C_L_lid", (0, 0, 0.885), (0.900, 0.900, 0.085),
            "crate_body", bevel=0.018, segments=1, smooth=False)
    low_box("C_L_lid_rim", (0, 0, 0.925), (0.860, 0.860, 0.030),
            "crate_dark")

    for i, (sx, sy) in enumerate(corners):
        cx, cy = sx * 0.438, sy * 0.438
        low_box(f"C_L_corner_core_{i}", (cx, cy, 0.510),
                (0.120, 0.120, 0.780), "crate_dark")
        for j, cz in enumerate((0.165, 0.815)):
            low_box(f"C_L_corner_cast_{i}_{j}", (cx, cy, cz),
                    (0.155, 0.155, 0.110), "crate_body")
        low_box(f"C_L_corner_rubber_{i}", (cx, cy, 0.500),
                (0.100, 0.100, 0.180), "crate_rubber")
        low_box(f"C_L_corner_edge_{i}", (cx + sx * 0.059, cy + sy * 0.059, 0.510),
                (0.026, 0.026, 0.650), "crate_metal")

    for axis, sign, prefix in (("Y", -1, "front"), ("Y", 1, "back"),
                               ("X", -1, "left"), ("X", 1, "right")):
        fbox(f"C_L_hazard_plate_{prefix}", axis, sign, 0.454, 0.0, 0.235,
             0.640, 0.014, 0.170, "crate_dark", bevel=0.0, segments=1,
             smooth=False)
        for j in range(3):
            u = -0.210 + j * 0.210
            if axis == "Y":
                loc, dims, rot = ((u, sign * 0.464, 0.235),
                                  (0.120, 0.008, 0.034), (0.0, D(38), 0.0))
            else:
                loc, dims, rot = ((sign * 0.464, u, 0.235),
                                  (0.008, 0.120, 0.034), (D(-38), 0.0, 0.0))
            add_box(f"C_L_hazard_bar_{prefix}_{j}", loc, dims,
                    "crate_warning", bevel=0.0, segments=1, rot=rot,
                    smooth=False)

    for axis, sign, prefix in (("X", -1, "left"), ("X", 1, "right")):
        for j, u in enumerate((-0.175, 0.175)):
            fbox(f"C_L_handle_mount_{prefix}_{j}", axis, sign, 0.462, u, 0.565,
                 0.115, 0.035, 0.165, "crate_metal", bevel=0.0, segments=1,
                 smooth=False)
            fbox(f"C_L_handle_arm_{prefix}_{j}", axis, sign, 0.486, u, 0.565,
                 0.055, 0.070, 0.185, "crate_body", bevel=0.0, segments=1,
                 smooth=False)
        add_cylinder(f"C_L_handle_{prefix}", (sign * 0.491, 0.0, 0.565),
                     0.030, 0.355, "Y", "crate_rubber", verts=8, bevel=0.0,
                     smooth=True)

    # lower-resolution pressure valve
    add_cylinder("C_L_valve_flange", (0.0, -0.461, 0.550), 0.195, 0.036,
                 "Y", "crate_metal", verts=12, bevel=0.0, smooth=True)
    add_cylinder("C_L_valve_recess", (0.0, -0.484, 0.550), 0.165, 0.018,
                 "Y", "crate_dark", verts=12, bevel=0.0, smooth=True)
    add_torus("C_L_valve_wheel", (0.0, -0.508, 0.550), 0.138, 0.019, "Y",
              "crate_metal", major_segments=12, minor_segments=4)
    for j in range(4):
        angle = j * (math.pi / 4)
        add_box(f"C_L_valve_spoke_{j}", (0.0, -0.506, 0.550),
                (0.250, 0.020, 0.030), "crate_metal",
                bevel=0.0, segments=1, rot=(0.0, angle, 0.0), smooth=False)
    add_cylinder("C_L_valve_hub", (0.0, -0.517, 0.550), 0.056, 0.034, "Y",
                 "crate_metal", verts=12, bevel=0.0, smooth=True)
    add_cylinder("C_L_valve_glow", (0.0, -0.537, 0.550), 0.024, 0.012, "Y",
                 "crate_warning", verts=8, bevel=0.0, smooth=True)

    add_cylinder("C_L_hatch_rim", (0.0, 0.0, 0.941), 0.205, 0.030, "Z",
                 "crate_metal", verts=16, bevel=0.0, smooth=True)
    add_cylinder("C_L_hatch_plate", (0.0, 0.0, 0.954), 0.176, 0.020, "Z",
                 "crate_dark", verts=12, bevel=0.0, smooth=True)
    low_box("C_L_hatch_bar", (0.0, 0.0, 0.971), (0.235, 0.030, 0.022),
            "crate_metal")

    add_cylinder("C_L_beacon_base", (-0.300, -0.250, 0.944), 0.060, 0.040,
                 "Z", "crate_dark", verts=8, bevel=0.0, smooth=True)
    add_sphere("C_L_beacon_dome", (-0.300, -0.250, 0.984), 0.041,
               "crate_warning", segments=10, rings=5, scale_z=0.80)

    add_cylinder("C_L_canister", (0.265, 0.225, 0.978), 0.105, 0.095, "Z",
                 "crate_metal", verts=10, bevel=0.0, smooth=True)
    add_cylinder("C_L_canister_band", (0.265, 0.225, 0.990), 0.110, 0.020,
                 "Z", "crate_dark", verts=10, bevel=0.0, smooth=True)
    add_sphere("C_L_canister_dome", (0.265, 0.225, 1.040), 0.098,
               "crate_body", segments=10, rings=4, scale_z=0.45)

    for axis, sign, prefix in (("Y", -1, "f"), ("Y", 1, "b"),
                               ("X", -1, "l"), ("X", 1, "r")):
        fbox(f"C_L_lower_glow_{prefix}", axis, sign, 0.472, 0.0, 0.135,
             0.540, 0.006, 0.010, "crate_warning", bevel=0.0, segments=1,
             smooth=False)
    return finalize("Crate_C_LOD")


# ---------------------------------------------------------------------------
# finalize / export / verification
# ---------------------------------------------------------------------------

def finalize(name):
    """Join, triangulate, normalise to the exact unit cube, return the object."""
    bpy.ops.object.select_all(action="DESELECT")
    meshes = [o for o in PARTS if o.name in bpy.data.objects and o.type == "MESH"]
    for obj in meshes:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = meshes[0]
    bpy.ops.object.join()
    obj = bpy.context.object
    obj.name = name
    obj.data.name = name
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

    # clean accidental duplicate vertices, but only within a tiny tolerance so
    # separate shells never weld together
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-7)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(obj.data)
    bm.free()

    # normalise each axis independently: exactly unit bbox, bottom centre origin
    coords = [v.co for v in obj.data.vertices]
    mn = Vector((min(v.x for v in coords), min(v.y for v in coords),
                 min(v.z for v in coords)))
    mx = Vector((max(v.x for v in coords), max(v.y for v in coords),
                 max(v.z for v in coords)))
    size = mx - mn
    scale = Vector((1.0 / size.x, 1.0 / size.y, 1.0 / size.z))
    centre = Vector(((mn.x + mx.x) * 0.5, (mn.y + mx.y) * 0.5, mn.z))
    for v in obj.data.vertices:
        v.co = Vector(((v.co.x - centre.x) * scale.x,
                       (v.co.y - centre.y) * scale.y,
                       (v.co.z - centre.z) * scale.z))

    mod = obj.modifiers.new("triangulate", "TRIANGULATE")
    mod.quad_method = "BEAUTY"
    mod.ngon_method = "BEAUTY"
    bpy.ops.object.modifier_apply(modifier=mod.name)
    obj.data.update()
    obj.location = (0.0, 0.0, 0.0)
    obj.rotation_euler = (0.0, 0.0, 0.0)
    obj.scale = (1.0, 1.0, 1.0)
    obj.select_set(False)
    return obj


def write_canonical_mtl(path, title):
    lines = [f"# {title} - canonical material palette for Red Dwarf Daleks",
             "# No textures: flat palette + emissive material groups.", ""]
    for name, (rgb, metal, rough, emit) in MAT_DEFS.items():
        r, g, b = [c / 255.0 for c in rgb]
        lines.append(f"newmtl {name}")
        lines.append("Ka 0.000 0.000 0.000")
        lines.append(f"Kd {r:.6f} {g:.6f} {b:.6f}")
        ks = 0.50 if metal > 0.8 else (0.28 if metal > 0.4 else 0.08)
        lines.append(f"Ks {ks:.3f} {ks:.3f} {ks:.3f}")
        lines.append(f"Ns {max(8.0, (1.0 - rough) * 240.0):.1f}")
        lines.append("d 1.000000")
        lines.append("illum 2" if metal > 0.8 else "illum 1")
        if emit > 0.0:
            lum = min(1.0, 0.28 + emit * 0.12)
            lines.append(f"Ke {r * lum:.6f} {g * lum:.6f} {b * lum:.6f}")
        lines.append("")
    with open(path, "w") as f:
        f.write("\n".join(lines))


def obj_stats(path):
    """Return raw counts, imported-vertex count and game-axis bounds."""
    positions = []
    normals = []
    mtls = []
    faces = 0
    import_keys = set()
    current = "default"
    with open(path) as f:
        for line in f:
            line = line.strip()
            if line.startswith("v "):
                positions.append(tuple(float(x) for x in line.split()[1:4]))
            elif line.startswith("vn "):
                normals.append(tuple(float(x) for x in line.split()[1:4]))
            elif line.startswith("usemtl "):
                current = line.split(maxsplit=1)[1].strip()
                if current not in mtls:
                    mtls.append(current)
            elif line.startswith("f "):
                corners = line.split()[1:]
                faces += max(0, len(corners) - 2)
                for token in corners:
                    bits = token.split("/")
                    vi = bits[0]
                    ni = bits[2] if len(bits) > 2 and bits[2] else "-"
                    import_keys.add((vi, ni, current))
    mn = [min(v[i] for v in positions) for i in range(3)]
    mx = [max(v[i] for v in positions) for i in range(3)]
    return {
        "exported_verts": len(positions),
        "exported_normals": len(normals),
        "imported_verts": len(import_keys),
        "tris": faces,
        "materials": mtls,
        "min": mn,
        "max": mx,
    }


def export_crate(obj, stem):
    out_obj = os.path.join(ASSET_DIR, f"{stem}.obj")
    out_mtl = os.path.join(ASSET_DIR, f"{stem}.mtl")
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
    write_canonical_mtl(out_mtl, stem)

    st = obj_stats(out_obj)
    print(f"\n=== {stem.upper()} REPORT ===")
    print(f"OBJ: {out_obj}")
    print(f"MTL: {out_mtl}")
    print(f"exported vertices: {st['exported_verts']}")
    print(f"exported triangles: {st['tris']}")
    print(f"imported vertices (v/vn/mtl key): {st['imported_verts']}")
    print(f"blender mesh verts: {len(obj.data.vertices)}")
    print(f"blender mesh tris: {len(obj.data.polygons)}")
    print("bbox (game axes: x right, y up, z forward):")
    for i, axis in enumerate("xyz"):
        print(f"  {axis} [{st['min'][i]:.6f}, {st['max'][i]:.6f}]  "
              f"size {st['max'][i] - st['min'][i]:.6f}")
    print(f"materials ({len(st['materials'])}): {', '.join(st['materials'])}")
    print("=== END REPORT ===")
    assert abs(st["min"][0] + 0.5) < 2e-4 and abs(st["max"][0] - 0.5) < 2e-4
    assert abs(st["min"][1]) < 2e-4 and abs(st["max"][1] - 1.0) < 2e-4
    assert abs(st["min"][2] + 0.5) < 2e-4 and abs(st["max"][2] - 0.5) < 2e-4
    assert st["imported_verts"] < 65535, "imported vertex limit exceeded"
    return st


# ---------------------------------------------------------------------------
# studio previews
# ---------------------------------------------------------------------------

def make_preview_material():
    mat = bpy.data.materials.new("studio_floor")
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (0.035, 0.041, 0.049, 1.0)
    bsdf.inputs["Metallic"].default_value = 0.10
    bsdf.inputs["Roughness"].default_value = 0.52
    return mat


def area_light(name, loc, energy, size, color, target=(0, 0, 0.48)):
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


def setup_studio():
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = int(os.environ.get("CRATE_SAMPLES", "48"))
    scene.cycles.use_denoising = True
    scene.cycles.denoiser = "OPENIMAGEDENOISE"
    scene.cycles.max_bounces = 6
    scene.cycles.use_adaptive_sampling = True
    scene.render.resolution_x = 1200
    scene.render.resolution_y = 900
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = False
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.view_settings.look = "AgX - Medium High Contrast"

    world = bpy.data.worlds.new("crate_studio_world")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    bg.inputs[0].default_value = (0.014, 0.018, 0.024, 1.0)
    bg.inputs[1].default_value = 0.52

    # seamless dark floor with a subtle large-scale sheen
    bpy.ops.mesh.primitive_plane_add(size=30, location=(0, 0, -0.003))
    floor = bpy.context.object
    floor.name = "studio_floor"
    floor.data.materials.append(make_preview_material())

    # a large soft box is the main shape-defining reflection
    area_light("key_softbox", (2.4, -2.8, 3.3), 950, 3.2,
               (1.0, 0.95, 0.88))
    area_light("fill_cool", (-3.2, -1.6, 1.5), 200, 3.8,
               (0.70, 0.82, 1.0))
    area_light("rim_cool", (-0.6, 3.4, 2.6), 800, 2.2,
               (0.72, 0.87, 1.0))
    area_light("top_strip", (0.0, 0.2, 3.8), 280, 2.0,
               (1.0, 0.98, 0.94))

    cam_data = bpy.data.cameras.new("preview_camera")
    cam = bpy.data.objects.new("preview_camera", cam_data)
    scene.collection.objects.link(cam)
    scene.camera = cam
    return cam, floor


def look_at(cam, loc, target):
    cam.location = loc
    direction = Vector(target) - Vector(loc)
    cam.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()


def render_view(cam, name, loc, target, lens=60, res=(1200, 900)):
    scene = bpy.context.scene
    scene.render.resolution_x, scene.render.resolution_y = res
    cam.data.type = "PERSP"
    cam.data.lens = lens
    look_at(cam, loc, target)
    scene.render.filepath = os.path.join(PREVIEW_DIR, name)
    bpy.ops.render.render(write_still=True)
    print(f"rendered {scene.render.filepath}.png")


def render_previews(objects):
    wanted = os.environ.get("CRATE_VIEWS", "all")
    def want(name):
        return wanted == "all" or name in [s.strip() for s in wanted.split(",")]

    cam, floor = setup_studio()
    obj_a, obj_b, obj_c = objects
    all_objs = [obj_a, obj_b, obj_c]
    for o in all_objs:
        o.hide_render = True
    floor.hide_render = False

    shots = [
        ("crate_a_preview", obj_a, (1.72, -2.05, 1.36), (0.0, 0.0, 0.48), 58),
        ("crate_a_detail", obj_a, (1.02, -1.42, 1.42), (0.06, -0.08, 0.76), 58),
        ("crate_b_preview", obj_b, (1.72, -2.05, 1.36), (0.0, 0.0, 0.50), 58),
        ("crate_b_detail", obj_b, (1.18, -1.58, 1.10), (0.06, -0.12, 0.56), 58),
        ("crate_c_preview", obj_c, (1.72, -2.05, 1.36), (0.0, 0.0, 0.50), 58),
        ("crate_c_detail", obj_c, (0.92, -1.38, 1.25), (0.0, -0.14, 0.63), 60),
    ]
    for name, obj, loc, target, lens in shots:
        if not want(name):
            continue
        for o in all_objs:
            o.hide_render = (o is not obj)
        render_view(cam, name, loc, target, lens)
    for o in all_objs:
        o.hide_render = False


# ---------------------------------------------------------------------------
# main
# ---------------------------------------------------------------------------

def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    make_materials()

    hd_objs = []
    for builder, stem in ((build_crate_a, "crate_a_hd"),
                          (build_crate_b, "crate_b_hd"),
                          (build_crate_c, "crate_c_hd")):
        obj = builder(lod=False)
        if os.environ.get("CRATE_NO_EXPORT") != "1":
            export_crate(obj, stem)
        hd_objs.append(obj)

    lod_objs = []
    for builder, stem in ((build_crate_a, "crate_a_lod"),
                          (build_crate_b, "crate_b_lod"),
                          (build_crate_c, "crate_c_lod")):
        obj = builder(lod=True)
        if os.environ.get("CRATE_NO_EXPORT") != "1":
            export_crate(obj, stem)
        lod_objs.append(obj)

    # the LODs are only for export; keep the preview stage clean
    for obj in lod_objs:
        obj.hide_render = True

    if os.environ.get("CRATE_NO_RENDER") == "1":
        print("skipping preview renders (CRATE_NO_RENDER=1)")
        return

    render_previews(hd_objs)
    print("DONE")


if __name__ == "__main__":
    main()
