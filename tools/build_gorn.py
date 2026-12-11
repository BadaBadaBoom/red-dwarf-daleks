#!/usr/bin/env python3
"""Build the high-detail TOS Gorn warrior and its low-poly LOD.

The model is authored in Blender using the same rigid-part contract as the
Romulan patrol assets:

    pelvis ─┬─ torso ─── head
            ├─ arm_l_upper ─ arm_l_fore
            ├─ arm_r_upper ─ arm_r_fore
            ├─ leg_l_upper ─ leg_l_lower
            ├─ leg_r_upper ─ leg_r_lower
            ├─ tail_1 ─ tail_2
            └─ (belt, harness and loincloth live on the pelvis/torso)

Blender convention:
    +X = model right, -Y = facing direction, +Z = up.
OBJ export uses forward=-Z / up=+Y, which maps this to the game convention:
    +X right, +Y up, +Z forward.
The origin is at the feet, centred in X, facing +Z. Vertices stay in model
space; nothing is rebased onto the joint pivots.

Run:
    GORN_NO_RENDER=1 blender --background --python tools/build_gorn.py
    blender --background --python tools/build_gorn.py   # + one Workbench preview

Outputs:
    assets/gorn_hd.obj / gorn_hd.mtl
    assets/gorn_lod.obj / gorn_lod.mtl
    target/gorn_preview/parts_report.txt
    target/gorn_preview/gorn_hero.png (unless GORN_NO_RENDER=1)
"""

import math
import os
from collections import OrderedDict

import bmesh
import bpy
from mathutils import Euler, Vector

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSET_DIR = os.path.join(ROOT, "assets")
PREVIEW_DIR = os.path.join(ROOT, "target", "gorn_preview")
os.makedirs(ASSET_DIR, exist_ok=True)
os.makedirs(PREVIEW_DIR, exist_ok=True)

TAU = math.tau
D = math.radians


# ---------------------------------------------------------------------------
# palette / materials
#
# These are the exact sRGB bytes of gorn_palette() in src/models.rs. The
# procedural palette uses different field names; the mapping is recorded in
# the generated parts report. The palette has no energy colour, so gorn_energy
# reuses the eye amber and is deliberately non-emissive.
# ---------------------------------------------------------------------------

PALETTE = {
    "hide":       (74, 98, 60),
    "hide_light": (104, 128, 78),
    "hide_dark":  (44, 60, 38),
    "belly":      (120, 124, 88),
    "scale":      (88, 112, 66),
    "harness":    (52, 40, 28),
    "bronze":     (140, 112, 60),
    "claw":       (214, 206, 176),
    "eye":        (255, 184, 56),     # Color::new(1.0, 0.72, 0.22)
    "mouth":      (46, 15, 13),       # Color::new(0.18, 0.06, 0.05)
}

# name: (sRGB bytes from gorn_palette, metallic, roughness, emission strength)
MAT_DEFS = OrderedDict([
    ("gorn_scale",       (PALETTE["scale"],       0.02, 0.74, 0.0)),
    ("gorn_scale_light", (PALETTE["hide_light"],  0.02, 0.68, 0.0)),
    ("gorn_scale_dark",  (PALETTE["hide_dark"],   0.03, 0.82, 0.0)),
    ("gorn_belly",       (PALETTE["belly"],       0.01, 0.66, 0.0)),
    ("gorn_leather",     (PALETTE["harness"],     0.02, 0.88, 0.0)),
    ("gorn_leather_dark", (PALETTE["harness"],    0.01, 0.93, 0.0)),
    ("gorn_metal",       (PALETTE["bronze"],      0.78, 0.30, 0.0)),
    ("gorn_metal_dark",  (PALETTE["bronze"],      0.66, 0.48, 0.0)),
    ("gorn_claw",        (PALETTE["claw"],        0.04, 0.38, 0.0)),
    ("gorn_eye",         (PALETTE["eye"],         0.00, 0.16, 0.0)),
    ("gorn_mouth",       (PALETTE["mouth"],       0.00, 0.74, 0.0)),
    ("gorn_energy",      (PALETTE["eye"],         0.00, 0.28, 0.0)),
])

MAT_NAMES = list(MAT_DEFS.keys())
MAT_INDEX = {name: i for i, name in enumerate(MAT_NAMES)}
MATS = {}

PALETTE_MAPPING = [
    "gorn_scale        <- palette scale      (88,112,66)",
    "gorn_scale_light  <- palette hide_light  (104,128,78)",
    "gorn_scale_dark   <- palette hide_dark   (44,60,38)",
    "gorn_belly        <- palette belly       (120,124,88)",
    "gorn_leather      <- palette harness     (52,40,28)",
    "gorn_leather_dark <- palette harness     (52,40,28) reused, rougher",
    "gorn_metal        <- palette bronze      (140,112,60)",
    "gorn_metal_dark   <- palette bronze      (140,112,60) reused, rougher",
    "gorn_claw         <- palette claw        (214,206,176)",
    "gorn_eye          <- palette eye         (255,184,56) from (1.0,0.72,0.22)",
    "gorn_mouth        <- palette mouth       (46,15,13) from (0.18,0.06,0.05)",
    "gorn_energy       <- palette eye         (255,184,56) reused, no emission",
    "unused            -> palette hide        (74,98,60)",
]


def srgb_to_linear(c):
    c = c / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def rgba(rgb):
    return tuple(srgb_to_linear(c) for c in rgb) + (1.0,)


def set_input(node, name, value):
    socket = node.inputs.get(name)
    if socket is not None:
        socket.default_value = value


def make_materials():
    MATS.clear()
    for name, (rgb, metal, rough, emit) in MAT_DEFS.items():
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        m.use_backface_culling = False
        bsdf = m.node_tree.nodes.get("Principled BSDF")
        set_input(bsdf, "Base Color", rgba(rgb))
        set_input(bsdf, "Metallic", metal)
        set_input(bsdf, "Roughness", rough)
        if name in ("gorn_eye",):
            set_input(bsdf, "Coat Weight", 0.45)
            set_input(bsdf, "Coat Roughness", 0.08)
        if emit > 0:
            emis = bsdf.inputs.get("Emission Color") or bsdf.inputs.get("Emission")
            if emis:
                emis.default_value = rgba(rgb)
            strength = bsdf.inputs.get("Emission Strength")
            if strength:
                strength.default_value = emit
        m.diffuse_color = rgba(rgb)
        MATS[name] = m


# ---------------------------------------------------------------------------
# direct triangle/quad mesh accumulator
# ---------------------------------------------------------------------------

CANONICAL_PART_ORDER = [
    "pelvis", "torso", "head",
    "arm_l_upper", "arm_l_fore", "arm_r_upper", "arm_r_fore",
    "leg_l_upper", "leg_l_lower", "leg_r_upper", "leg_r_lower",
    "tail_1", "tail_2",
]
PART_SET = set(CANONICAL_PART_ORDER)

# Game-space pivots (x right, y up, z forward), exactly as requested.
# Blender space is (x right, z up, -y forward).
PART_PIVOTS = {
    "pelvis":       (0.000, 1.080, 0.000),
    "torso":        (0.000, 1.220, 0.000),
    "head":         (0.000, 1.820, 0.000),
    "arm_l_upper":  (-0.300, 1.650, 0.000),
    "arm_l_fore":   (-0.380, 1.400, 0.020),
    "arm_r_upper":  (0.300, 1.650, 0.000),
    "arm_r_fore":   (0.380, 1.400, 0.020),
    "leg_l_upper":  (-0.160, 1.050, 0.000),
    "leg_l_lower":  (-0.180, 0.560, 0.020),
    "leg_r_upper":  (0.160, 1.050, 0.000),
    "leg_r_lower":  (0.180, 0.560, 0.020),
    "tail_1":       (0.000, 1.020, -0.220),
    "tail_2":       (0.000, 0.720, -0.450),
}


class Accum:
    def __init__(self):
        self.verts = []
        self.faces = []
        self.mats = []
        self.smooth = []

    def vert(self, p):
        self.verts.append((float(p[0]), float(p[1]), float(p[2])))
        return len(self.verts) - 1

    def face(self, indices, mat, smooth=True):
        idx = tuple(int(i) for i in indices)
        if len(idx) < 3 or len(set(idx)) != len(idx):
            return
        self.faces.append(idx)
        self.mats.append(MAT_INDEX[mat])
        self.smooth.append(bool(smooth))


PARTS = {}
CURRENT_PART = "torso"


def set_part(name):
    global CURRENT_PART
    if name not in PART_SET:
        raise RuntimeError(f"unknown Gorn part {name!r}")
    CURRENT_PART = name
    PARTS.setdefault(name, Accum())


def cur():
    return PARTS[CURRENT_PART]


def tri_count(a):
    return sum(max(0, len(f) - 2) for f in a.faces)


# ---------------------------------------------------------------------------
# primitive helpers (all write into the current part)
# ---------------------------------------------------------------------------

def _place(center, rot, x, y, z):
    v = Vector((x, y, z))
    if rot is not None and any(abs(c) > 1e-9 for c in rot):
        v.rotate(Euler(rot, "XYZ"))
    return Vector(center) + v


def add_box(center, dims, mat, *, rot=(0.0, 0.0, 0.0), bevel=0.0,
            smooth=False):
    """Cuboid with an optional 45-degree chamfer on all edges."""
    a = cur()
    hx, hy, hz = dims[0] * 0.5, dims[1] * 0.5, dims[2] * 0.5
    c = min(abs(bevel), hx * 0.45, hy * 0.45, hz * 0.45)
    if c <= 1e-6:
        corners = []
        for sx in (-1, 1):
            for sy in (-1, 1):
                for sz in (-1, 1):
                    corners.append(a.vert(_place(center, rot, sx * hx,
                                                 sy * hy, sz * hz)))
        # key -> index: (sx, sy, sz)
        idx = {(sx, sy, sz): corners[(sx > 0) * 4 + (sy > 0) * 2 + (sz > 0)]
               for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)}
        quads = [
            [(1, -1, -1), (1, -1, 1), (1, 1, 1), (1, 1, -1)],
            [(-1, -1, -1), (-1, 1, -1), (-1, 1, 1), (-1, -1, 1)],
            [(-1, 1, -1), (1, 1, -1), (1, 1, 1), (-1, 1, 1)],
            [(-1, -1, -1), (-1, -1, 1), (1, -1, 1), (1, -1, -1)],
            [(-1, -1, 1), (-1, 1, 1), (1, 1, 1), (1, -1, 1)],
            [(-1, -1, -1), (1, -1, -1), (1, 1, -1), (-1, 1, -1)],
        ]
        for q in quads:
            a.face([idx[k] for k in q], mat, smooth)
        return

    v = {}
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (-1, 1):
                v[("x", sx, sy, sz)] = a.vert(_place(
                    center, rot, sx * hx, sy * (hy - c), sz * (hz - c)))
                v[("y", sx, sy, sz)] = a.vert(_place(
                    center, rot, sx * (hx - c), sy * hy, sz * (hz - c)))
                v[("z", sx, sy, sz)] = a.vert(_place(
                    center, rot, sx * (hx - c), sy * (hy - c), sz * hz))

    for sx in (-1, 1):
        a.face([v[("x", sx, sy, sz)]
                for sy, sz in ((-1, -1), (-1, 1), (1, 1), (1, -1))],
               mat, smooth)
    for sy in (-1, 1):
        a.face([v[("y", sx, sy, sz)]
                for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1))],
               mat, smooth)
    for sz in (-1, 1):
        a.face([v[("z", sx, sy, sz)]
                for sx, sy in ((-1, -1), (-1, 1), (1, 1), (1, -1))],
               mat, smooth)

    # 12 chamfer strips, each spanning one varying axis.
    for sx in (-1, 1):
        for sy in (-1, 1):
            a.face([v[("x", sx, sy, -1)], v[("x", sx, sy, 1)],
                    v[("y", sx, sy, 1)], v[("y", sx, sy, -1)]], mat, smooth)
    for sx in (-1, 1):
        for sz in (-1, 1):
            a.face([v[("x", sx, -1, sz)], v[("x", sx, 1, sz)],
                    v[("z", sx, 1, sz)], v[("z", sx, -1, sz)]],
                   mat, smooth)
    for sy in (-1, 1):
        for sz in (-1, 1):
            a.face([v[("y", -1, sy, sz)], v[("y", 1, sy, sz)],
                    v[("z", 1, sy, sz)], v[("z", -1, sy, sz)]],
                   mat, smooth)

    # 8 corner triangles.
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (-1, 1):
                a.face([v[("x", sx, sy, sz)], v[("y", sx, sy, sz)],
                        v[("z", sx, sy, sz)]], mat, smooth)


def add_ellipsoid(center, radii, mat, *, seg=20, rings=10,
                  rot=(0.0, 0.0, 0.0), smooth=True):
    a = cur()
    cx, cy, cz = center
    rx, ry, rz = radii
    top = a.vert(_place(center, rot, 0.0, 0.0, rz))
    rows = []
    for r in range(1, rings):
        phi = math.pi * r / rings
        rad = math.sin(phi)
        z = math.cos(phi) * rz
        row = []
        for i in range(seg):
            th = TAU * i / seg
            row.append(a.vert(_place(center, rot,
                                     math.cos(th) * rad * rx,
                                     math.sin(th) * rad * ry, z)))
        rows.append(row)
    bottom = a.vert(_place(center, rot, 0.0, 0.0, -rz))
    for i in range(seg):
        j = (i + 1) % seg
        a.face([top, rows[0][i], rows[0][j]], mat, smooth)
    for r in range(len(rows) - 1):
        for i in range(seg):
            j = (i + 1) % seg
            a.face([rows[r][i], rows[r + 1][i],
                    rows[r + 1][j], rows[r][j]], mat, smooth)
    for i in range(seg):
        j = (i + 1) % seg
        a.face([bottom, rows[-1][j], rows[-1][i]], mat, smooth)


def _superellipse(a, rx, ry, exponent):
    s = math.sin(a)
    c = math.cos(a)
    p = 2.0 / max(1.2, exponent)
    sx = math.copysign(abs(s) ** p, s)
    sy = math.copysign(abs(c) ** p, c)
    return rx * sx, ry * sy


def add_loft(rings, mat, *, seg=24, exponent=2.0, smooth=True,
             cap_bottom=True, cap_top=True):
    """rings: (cx, cy, cz, rx, ry); angle 0 is the front (-Y)."""
    a = cur()
    grid = []
    for (cx, cy, cz, rx, ry) in rings:
        row = []
        for i in range(seg):
            th = TAU * i / seg
            dx, dy = _superellipse(th, rx, ry, exponent)
            row.append(a.vert((cx + dx, cy - dy, cz)))
        grid.append(row)
    for r in range(len(grid) - 1):
        for i in range(seg):
            j = (i + 1) % seg
            a.face([grid[r][i], grid[r][j], grid[r + 1][j],
                    grid[r + 1][i]], mat, smooth)
    if cap_bottom:
        c = a.vert((rings[0][0], rings[0][1], rings[0][2]))
        for i in range(seg):
            j = (i + 1) % seg
            a.face([c, grid[0][j], grid[0][i]], mat, False)
    if cap_top:
        c = a.vert((rings[-1][0], rings[-1][1], rings[-1][2]))
        for i in range(seg):
            j = (i + 1) % seg
            a.face([c, grid[-1][i], grid[-1][j]], mat, False)
    return grid


def add_loft_y(rings, mat, *, seg=20, exponent=2.0, smooth=True,
               cap_start=True, cap_end=True):
    """Rings stacked along Y: (cx, cy, cz, rx, rz), ring in the XZ plane."""
    a = cur()
    grid = []
    for (cx, cy, cz, rx, rz) in rings:
        row = []
        for i in range(seg):
            th = TAU * i / seg
            dx, dz = _superellipse(th, rx, rz, exponent)
            row.append(a.vert((cx + dx, cy, cz + dz)))
        grid.append(row)
    for r in range(len(grid) - 1):
        for i in range(seg):
            j = (i + 1) % seg
            a.face([grid[r][i], grid[r][j], grid[r + 1][j],
                    grid[r + 1][i]], mat, smooth)
    if cap_start:
        c = a.vert((rings[0][0], rings[0][1], rings[0][2]))
        for i in range(seg):
            j = (i + 1) % seg
            a.face([c, grid[0][i], grid[0][j]], mat, False)
    if cap_end:
        c = a.vert((rings[-1][0], rings[-1][1], rings[-1][2]))
        for i in range(seg):
            j = (i + 1) % seg
            a.face([c, grid[-1][j], grid[-1][i]], mat, False)
    return grid


def _basis(t):
    ref = Vector((0.0, 0.0, 1.0))
    if abs(t.dot(ref)) > 0.92:
        ref = Vector((0.0, 1.0, 0.0))
    n = t.cross(ref).normalized()
    b = n.cross(t).normalized()
    return n, b


def add_tube(points, radii, mat, *, sides=10, smooth=True, caps=True,
             closed=False):
    pts = [Vector(p) for p in points]
    if len(pts) < 2:
        return
    a = cur()
    rings = []
    for i, p in enumerate(pts):
        if closed:
            t = (pts[(i + 1) % len(pts)] - pts[(i - 1) % len(pts)]).normalized()
        elif i == 0:
            t = (pts[1] - pts[0]).normalized()
        elif i == len(pts) - 1:
            t = (pts[-1] - pts[-2]).normalized()
        else:
            t = (pts[i + 1] - pts[i - 1]).normalized()
        n, b = _basis(t)
        rr = radii[i]
        rn, rb = (rr if isinstance(rr, (tuple, list)) else (rr, rr))
        ring = []
        for s in range(sides):
            ang = TAU * s / sides
            ring.append(a.vert(p + n * (math.cos(ang) * rn)
                               + b * (math.sin(ang) * rb)))
        rings.append(ring)
    spans = len(rings) if closed else len(rings) - 1
    for i in range(spans):
        r0 = rings[i]
        r1 = rings[(i + 1) % len(rings)]
        for s in range(sides):
            t = (s + 1) % sides
            a.face([r0[s], r0[t], r1[t], r1[s]], mat, smooth)
    if caps and not closed:
        c0 = a.vert(pts[0])
        for s in range(sides):
            t = (s + 1) % sides
            a.face([c0, rings[0][t], rings[0][s]], mat, False)
        c1 = a.vert(pts[-1])
        for s in range(sides):
            t = (s + 1) % sides
            a.face([c1, rings[-1][s], rings[-1][t]], mat, False)


def add_cone(p0, p1, r0, r1, mat, *, sides=12, smooth=True):
    p0 = Vector(p0)
    p1 = Vector(p1)
    axis = p1 - p0
    if axis.length < 1e-7:
        return
    a = cur()
    t = axis.normalized()
    n, b = _basis(t)
    ring = []
    for s in range(sides):
        ang = TAU * s / sides
        ring.append(a.vert(p0 + n * (math.cos(ang) * r0)
                           + b * (math.sin(ang) * r0)))
    tip_r = max(0.0, r1)
    if tip_r <= 1e-6:
        tip = a.vert(p1)
        for s in range(sides):
            t2 = (s + 1) % sides
            a.face([ring[s], ring[t2], tip], mat, smooth)
    else:
        ring1 = []
        for s in range(sides):
            ang = TAU * s / sides
            ring1.append(a.vert(p1 + n * (math.cos(ang) * tip_r)
                                + b * (math.sin(ang) * tip_r)))
        for s in range(sides):
            t2 = (s + 1) % sides
            a.face([ring[s], ring[t2], ring1[t2], ring1[s]], mat, smooth)
        c1 = a.vert(p1)
        for s in range(sides):
            t2 = (s + 1) % sides
            a.face([c1, ring1[s], ring1[t2]], mat, False)
    c0 = a.vert(p0)
    for s in range(sides):
        t2 = (s + 1) % sides
        a.face([c0, ring[t2], ring[s]], mat, False)


def add_strap(points, normals, width, thickness, mat):
    """Flat leather ribbon lying on a body surface."""
    pts = [Vector(p) for p in points]
    nrms = [Vector(n) for n in normals]
    if len(pts) < 2:
        return
    a = cur()
    outs = []
    ins = []
    for i, p in enumerate(pts):
        if i == 0:
            t = (pts[1] - pts[0]).normalized()
        elif i == len(pts) - 1:
            t = (pts[-1] - pts[-2]).normalized()
        else:
            t = (pts[i + 1] - pts[i - 1]).normalized()
        n = nrms[i] - t * nrms[i].dot(t)
        if n.length < 1e-6:
            n = Vector((0.0, -1.0, 0.0))
        n.normalize()
        side = t.cross(n)
        if side.length < 1e-6:
            side = Vector((1.0, 0.0, 0.0))
        side.normalize()
        outs.append([a.vert(p + n * (thickness * 0.5) - side * (width * 0.5)),
                     a.vert(p + n * (thickness * 0.5) + side * (width * 0.5))])
        ins.append([a.vert(p - n * (thickness * 0.5) - side * (width * 0.5)),
                    a.vert(p - n * (thickness * 0.5) + side * (width * 0.5))])
    for i in range(len(pts) - 1):
        a.face([outs[i][0], outs[i][1], outs[i + 1][1], outs[i + 1][0]],
               mat, False)
        a.face([ins[i][0], ins[i + 1][0], ins[i + 1][1], ins[i][1]],
               mat, False)
        a.face([outs[i][0], outs[i + 1][0], ins[i + 1][0], ins[i][0]],
               mat, False)
        a.face([outs[i][1], ins[i][1], ins[i + 1][1], outs[i + 1][1]],
               mat, False)
    a.face([outs[0][0], outs[0][1], ins[0][1], ins[0][0]], mat, False)
    n = len(pts) - 1
    a.face([outs[n][0], ins[n][0], ins[n][1], outs[n][1]], mat, False)


def add_slab(rows_out, rows_in, mat, smooth=False):
    a = cur()
    nr = len(rows_out)
    nc = len(rows_out[0])
    oi = [[a.vert(p) for p in row] for row in rows_out]
    ii = [[a.vert(p) for p in row] for row in rows_in]
    for r in range(nr - 1):
        for c in range(nc - 1):
            a.face([oi[r][c], oi[r][c + 1], oi[r + 1][c + 1],
                    oi[r + 1][c]], mat, smooth)
            a.face([ii[r][c], ii[r + 1][c], ii[r + 1][c + 1],
                    ii[r][c + 1]], mat, smooth)
    for c in range(nc - 1):
        a.face([oi[0][c], oi[0][c + 1], ii[0][c + 1], ii[0][c]],
               mat, smooth)
        a.face([oi[-1][c], ii[-1][c], ii[-1][c + 1], oi[-1][c + 1]],
               mat, smooth)
    for r in range(nr - 1):
        a.face([oi[r][0], ii[r][0], ii[r + 1][0], oi[r + 1][0]],
               mat, smooth)
        a.face([oi[r][-1], oi[r + 1][-1], ii[r + 1][-1], ii[r][-1]],
               mat, smooth)


def add_panel(rows, normal, thickness, mat, smooth=False):
    """Thin cloth/plate panel; rows are (x,y,z) grids, normal is outward."""
    n = Vector(normal).normalized()
    out = [[Vector(p) + n * (thickness * 0.5) for p in row] for row in rows]
    inn = [[Vector(p) - n * (thickness * 0.5) for p in row] for row in rows]
    add_slab(out, inn, mat, smooth)


def add_loop(center, normal, radius, tube_r, mat, *, sides=8, major=16):
    n = Vector(normal).normalized()
    u = Vector((0.0, 0.0, 1.0)).cross(n)
    if u.length < 1e-5:
        u = Vector((1.0, 0.0, 0.0)).cross(n)
    u.normalize()
    v = n.cross(u).normalized()
    pts = []
    for i in range(major):
        a = TAU * i / major
        pts.append(Vector(center) + u * (math.cos(a) * radius)
                   + v * (math.sin(a) * radius))
    add_tube(pts, [tube_r] * len(pts), mat, sides=sides, closed=True,
             smooth=True)


def add_ring_band(center, tangent, radius, width, mat, *, sides=12,
                  smooth=False):
    t = Vector(tangent).normalized()
    p0 = Vector(center) - t * (width * 0.5)
    p1 = Vector(center) + t * (width * 0.5)
    add_tube([p0, p1], [radius, radius], mat, sides=sides, smooth=smooth)


# ---------------------------------------------------------------------------
# body ring profiles
# ---------------------------------------------------------------------------

PELVIS_RINGS = [
    (0.0,  0.000, 0.900, 0.200, 0.155),
    (0.0, -0.005, 0.960, 0.245, 0.185),
    (0.0, -0.010, 1.020, 0.260, 0.205),
    (0.0, -0.005, 1.080, 0.252, 0.195),
    (0.0,  0.000, 1.140, 0.225, 0.175),
]

TORSO_RINGS = [
    (0.0,  0.000, 1.030, 0.250, 0.195),
    (0.0, -0.015, 1.100, 0.285, 0.225),
    (0.0, -0.030, 1.200, 0.320, 0.255),
    (0.0, -0.045, 1.320, 0.345, 0.255),
    (0.0, -0.040, 1.430, 0.355, 0.245),
    (0.0, -0.020, 1.520, 0.335, 0.225),
    (0.0,  0.000, 1.600, 0.285, 0.195),
    (0.0,  0.010, 1.660, 0.205, 0.155),
]

NECK_RINGS = [
    (0.0,  0.012, 1.620, 0.175, 0.160),
    (0.0,  0.018, 1.690, 0.158, 0.150),
    (0.0,  0.018, 1.760, 0.140, 0.138),
    (0.0,  0.012, 1.825, 0.126, 0.128),
]


def ring_at(rings, z):
    if z <= rings[0][2]:
        r = rings[0]
        return r[0], r[1], r[3], r[4]
    if z >= rings[-1][2]:
        r = rings[-1]
        return r[0], r[1], r[3], r[4]
    for i in range(len(rings) - 1):
        a, b = rings[i], rings[i + 1]
        if a[2] <= z <= b[2]:
            t = (z - a[2]) / max(1e-6, b[2] - a[2])
            return (a[0] + (b[0] - a[0]) * t,
                    a[1] + (b[1] - a[1]) * t,
                    a[3] + (b[3] - a[3]) * t,
                    a[4] + (b[4] - a[4]) * t)
    r = rings[-1]
    return r[0], r[1], r[3], r[4]


def body_point(rings, z, angle, offset=0.0):
    cx, cy, rx, ry = ring_at(rings, z)
    s = math.sin(angle)
    c = math.cos(angle)
    p = Vector((cx + (rx + offset) * s, cy - (ry + offset) * c, z))
    n = Vector((s / max(rx, 1e-5), -c / max(ry, 1e-5), 0.0)).normalized()
    return p, n


def add_body_patch(rings, z0, z1, a0, a1, cols, rows, mat, *,
                   offset=0.012, thickness=0.008, smooth=False):
    out = []
    inn = []
    for r in range(rows):
        tz = r / max(1, rows - 1)
        z = z0 + (z1 - z0) * tz
        ro = []
        ri = []
        for c in range(cols):
            ta = c / max(1, cols - 1)
            ang = a0 + (a1 - a0) * ta
            p, n = body_point(rings, z, ang)
            ro.append(p + n * (offset + thickness * 0.5))
            ri.append(p + n * (offset - thickness * 0.5))
        out.append(ro)
        inn.append(ri)
    add_slab(out, inn, mat, smooth)


# ---------------------------------------------------------------------------
# pelvis: hips, belt, buckle, loincloth, pouches
# ---------------------------------------------------------------------------

def build_pelvis(hd):
    set_part("pelvis")
    seg = 28 if hd else 12
    add_loft(PELVIS_RINGS, "gorn_scale", seg=seg, exponent=2.25,
             smooth=True)

    # Lower abdomen and buttock masses.
    add_ellipsoid((0.0, -0.130, 1.010), (0.200, 0.105, 0.140),
                  "gorn_scale", seg=20 if hd else 10,
                  rings=10 if hd else 5)
    if hd:
        for sx in (-1, 1):
            add_ellipsoid((sx * 0.120, 0.095, 0.985),
                          (0.115, 0.105, 0.115), "gorn_scale",
                          seg=16, rings=8)

    # Hip scale plates.
    add_body_patch(PELVIS_RINGS, 0.930, 0.995, -0.90, -0.25, 4 if hd else 3,
                   2, "gorn_scale_dark", offset=0.010, thickness=0.010)
    add_body_patch(PELVIS_RINGS, 0.930, 0.995, 0.25, 0.90, 4 if hd else 3,
                   2, "gorn_scale_dark", offset=0.010, thickness=0.010)

    # Broad leather belt.
    belt_rings = [
        (0.0, 0.0, 1.045, 0.272, 0.212),
        (0.0, 0.0, 1.058, 0.286, 0.226),
        (0.0, 0.0, 1.098, 0.286, 0.226),
        (0.0, 0.0, 1.112, 0.272, 0.212),
    ]
    add_loft(belt_rings, "gorn_leather", seg=seg, exponent=2.25,
             smooth=False)
    for z in (1.047, 1.110):
        pts = []
        for i in range(28 if hd else 14):
            a = TAU * i / (28 if hd else 14)
            pts.append((0.283 * math.sin(a), -0.223 * math.cos(a), z))
        add_tube(pts, [0.006] * len(pts), "gorn_metal_dark",
                 sides=6 if hd else 4, closed=True, smooth=True)

    # Buckle and amber inlay.
    add_box((0.0, -0.232, 1.080), (0.105, 0.035, 0.078), "gorn_metal",
            bevel=0.008 if hd else 0.0, smooth=False)
    add_box((0.0, -0.252, 1.080), (0.062, 0.012, 0.044),
            "gorn_leather_dark", bevel=0.004 if hd else 0.0)
    add_ellipsoid((0.0, -0.260, 1.080), (0.022, 0.008, 0.030),
                  "gorn_energy", seg=12 if hd else 6, rings=6 if hd else 3)

    # Belt studs and hanging plates.
    angles = [-2.65, -2.15, -1.65, 1.65, 2.15, 2.65]
    for a in angles:
        x = 0.283 * math.sin(a)
        y = -0.223 * math.cos(a)
        nx = math.sin(a) / 0.283
        ny = -math.cos(a) / 0.223
        rotz = math.atan2(nx, -ny)
        add_box((x, y, 1.080), (0.050, 0.024, 0.058), "gorn_metal_dark",
                rot=(0.0, 0.0, rotz), bevel=0.005 if hd else 0.0)
    if hd:
        for a in (-2.95, -2.40, -1.90, -1.40, 1.40, 1.90, 2.40, 2.95):
            x = 0.290 * math.sin(a)
            y = -0.230 * math.cos(a)
            add_ellipsoid((x, y, 1.085), (0.011, 0.008, 0.011),
                          "gorn_metal", seg=8, rings=4)

    # Loincloth front and back panels.
    rows_front = []
    rows_back = []
    nrows = 7 if hd else 3
    ncols = 5 if hd else 3
    for r in range(nrows):
        t = r / (nrows - 1)
        z = 1.060 - 0.300 * t
        half = 0.165 + 0.050 * t
        yf = -0.242 - 0.018 * t
        yb = 0.225 + 0.018 * t
        rf = []
        rb = []
        for c in range(ncols):
            u = -1.0 + 2.0 * c / (ncols - 1)
            rf.append((half * u, yf + 0.012 * (1.0 - u * u) * t, z))
            rb.append((half * u, yb - 0.012 * (1.0 - u * u) * t, z))
        rows_front.append(rf)
        rows_back.append(rb)
    add_panel(rows_front, (0.0, -1.0, 0.0), 0.016, "gorn_leather",
              smooth=False)
    add_panel(rows_back, (0.0, 1.0, 0.0), 0.014, "gorn_leather_dark",
              smooth=False)
    # Bronze hem and side trim.
    for row, nm in ((rows_front[-1], -1.0), (rows_back[-1], 1.0)):
        pts = [(x, y + nm * 0.012, z) for (x, y, z) in row]
        add_tube(pts, [0.006] * len(pts), "gorn_metal_dark",
                 sides=6 if hd else 4)
    for sign in (-1, 1):
        edge = [(sign * (0.215 + 0.001 * i), -0.250 - 0.006 * i,
                 1.055 - 0.295 * i / 6.0) for i in range(7 if hd else 3)]
        add_tube(edge, [0.005] * len(edge), "gorn_metal_dark",
                 sides=6 if hd else 4)
        edge_b = [(sign * (0.215 + 0.001 * i), 0.238 + 0.006 * i,
                   1.055 - 0.285 * i / 6.0) for i in range(7 if hd else 3)]
        add_tube(edge_b, [0.005] * len(edge_b), "gorn_metal_dark",
                 sides=6 if hd else 4)

    # Side pouches.
    for sx in (-1, 1):
        add_box((sx * 0.272, -0.050, 0.995), (0.080, 0.078, 0.105),
                "gorn_leather", rot=(0.0, 0.0, sx * D(8)),
                bevel=0.010 if hd else 0.0, smooth=False)
        add_box((sx * 0.272, -0.092, 1.030), (0.072, 0.018, 0.036),
                "gorn_leather_dark", rot=(0.0, 0.0, sx * D(8)),
                bevel=0.005 if hd else 0.0)
        if hd:
            add_ellipsoid((sx * 0.272, -0.104, 1.030), (0.010, 0.005, 0.010),
                          "gorn_metal", seg=8, rings=4)
            add_tube([(sx * 0.272 - 0.035, -0.095, 0.958),
                      (sx * 0.272 + 0.035, -0.095, 0.958)],
                     [0.006, 0.006], "gorn_metal_dark", sides=5)

    if hd:
        # Central seam and hanging tabs on the loincloth.
        add_tube([(0.0, -0.259, 1.040), (0.0, -0.268, 0.900),
                  (0.0, -0.271, 0.772)],
                 [0.006, 0.006, 0.006], "gorn_metal_dark", sides=5)
        for z in (1.020, 0.940, 0.860):
            add_ellipsoid((0.0, -0.273, z), (0.011, 0.006, 0.011),
                          "gorn_metal", seg=8, rings=4)
        for sx in (-1, 1):
            x = sx * 0.135
            add_tube([(x, -0.257, 0.775), (x, -0.261, 0.704)],
                     [0.008, 0.007], "gorn_leather", sides=6)
            add_box((x, -0.263, 0.696), (0.026, 0.018, 0.026),
                    "gorn_metal_dark", bevel=0.004)
        # Scale plates on the front of the loincloth.
        for i, z in enumerate((0.990, 0.910, 0.830)):
            add_box((0.0, -0.263, z), (0.245 - 0.025 * i, 0.016, 0.050),
                    "gorn_leather_dark", bevel=0.005)

    # Crotch scale wedge.
    add_box((0.0, -0.050, 0.925), (0.170, 0.100, 0.085),
            "gorn_scale_dark", bevel=0.018 if hd else 0.0, smooth=True)


# ---------------------------------------------------------------------------
# torso: barrel chest, belly scutes, dorsal plates, crossed harness
# ---------------------------------------------------------------------------

def build_torso(hd):
    set_part("torso")
    seg = 32 if hd else 16
    add_loft(TORSO_RINGS, "gorn_scale", seg=seg, exponent=2.3, smooth=True)

    # Ventral scute bands follow the belly ellipse.
    band_zs = (1.105, 1.190, 1.275, 1.360, 1.445) if hd else (1.140, 1.300)
    for z in band_zs:
        add_body_patch(TORSO_RINGS, z - 0.032, z + 0.032,
                       -1.08, 1.08, 11 if hd else 5, 2, "gorn_belly",
                       offset=0.010, thickness=0.010, smooth=False)
    if hd:
        for z in (1.215, 1.300, 1.385):
            add_body_patch(TORSO_RINGS, z - 0.018, z + 0.018,
                           -0.55, 0.55, 5, 2, "gorn_scale_light",
                           offset=0.022, thickness=0.007, smooth=False)

    # Chest scales.
    chest_specs = [
        (1.485, -0.72, -0.18, "gorn_scale_light"),
        (1.535, -0.66, -0.12, "gorn_scale_dark"),
        (1.485, 0.18, 0.72, "gorn_scale_light"),
        (1.535, 0.12, 0.66, "gorn_scale_dark"),
    ]
    if hd:
        chest_specs += [
            (1.410, -1.05, -0.60, "gorn_scale_light"),
            (1.410, 0.60, 1.05, "gorn_scale_light"),
            (1.575, -0.42, 0.05, "gorn_scale_dark"),
            (1.575, -0.05, 0.42, "gorn_scale_dark"),
        ]
    for z, a0, a1, m in chest_specs:
        add_body_patch(TORSO_RINGS, z - 0.024, z + 0.024, a0, a1,
                       4 if hd else 3, 2, m, offset=0.014,
                       thickness=0.008, smooth=False)

    # Dorsal scute ridge and side plates.
    back_specs = []
    if hd:
        for i in range(6):
            t = i / 5.0
            back_specs.append((1.100 + 0.090 * i, 0.150, 0.050,
                               "gorn_scale_dark" if i % 2 else "gorn_scale_light"))
        for sx in (-1, 1):
            for i in range(4):
                back_specs.append((1.135 + 0.105 * i, sx * 0.185, 0.042,
                                   "gorn_scale_dark"))
    else:
        for i in range(3):
            back_specs.append((1.150 + 0.150 * i, 0.155, 0.045,
                               "gorn_scale_dark"))
    for z, xo, h, m in back_specs:
        cx, cy, rx, ry = ring_at(TORSO_RINGS, z)
        yy = cy + ry + 0.018
        add_box((xo, yy, z), (0.115 if abs(xo) < 0.05 else 0.085,
                              0.050, h), m,
                rot=(D(-18), 0.0, 0.0), bevel=0.006 if hd else 0.0)

    # Shoulder seam / collar harness band.
    collar = [
        (0.0, 0.010, 1.625, 0.212, 0.168),
        (0.0, 0.010, 1.660, 0.204, 0.160),
    ]
    add_loft(collar, "gorn_leather", seg=24 if hd else 12, exponent=2.2,
             smooth=False)
    if hd:
        for a in (-1.9, -1.2, -0.4, 0.4, 1.2, 1.9):
            p, _ = body_point(TORSO_RINGS, 1.642, a, 0.020)
            add_ellipsoid((p.x, p.y, 1.642), (0.012, 0.008, 0.012),
                          "gorn_metal", seg=8, rings=4)

    # Crossed front straps, left shoulder to right waist and mirror.
    for side in (-1, 1):
        pts = []
        nrms = []
        for i in range(8 if hd else 4):
            t = i / (7.0 if hd else 3.0)
            z = 1.585 - 0.455 * t
            a = side * 0.56 * (1.0 - 2.0 * t)
            p, n = body_point(TORSO_RINGS, z, a, offset=0.018)
            pts.append(p)
            nrms.append(n)
        add_strap(pts, nrms, 0.056, 0.014, "gorn_leather")
        # Back run.
        pts_b = []
        nrms_b = []
        for i in range(8 if hd else 4):
            t = i / (7.0 if hd else 3.0)
            z = 1.585 - 0.455 * t
            a = math.pi - side * 0.56 * (1.0 - 2.0 * t)
            p, n = body_point(TORSO_RINGS, z, a, offset=0.018)
            pts_b.append(p)
            nrms_b.append(n)
        add_strap(pts_b, nrms_b, 0.052, 0.012, "gorn_leather_dark")
        if hd:
            for tt in (0.18, 0.42, 0.68, 0.88):
                i = int(tt * 7)
                p = pts[i] + nrms[i] * 0.010
                add_ellipsoid((p.x, p.y, p.z), (0.012, 0.012, 0.012),
                              "gorn_metal", seg=8, rings=4)

    # Central harness ring at the crossing.
    p, n = body_point(TORSO_RINGS, 1.370, 0.0, offset=0.042)
    add_loop((p.x, p.y, p.z), n, 0.052, 0.011, "gorn_metal",
             sides=8 if hd else 5, major=18 if hd else 10)
    add_ellipsoid((p.x, p.y - 0.012, p.z), (0.020, 0.010, 0.026),
                  "gorn_energy", seg=12 if hd else 6, rings=6 if hd else 3)

    # Waist buckles where the straps meet the belt.
    for sx in (-1, 1):
        p, n = body_point(TORSO_RINGS, 1.145, sx * 0.55, offset=0.030)
        add_box((p.x, p.y, p.z), (0.060, 0.026, 0.052), "gorn_metal",
                rot=(0.0, 0.0, sx * D(22)),
                bevel=0.006 if hd else 0.0)
        if hd:
            add_ellipsoid((p.x, p.y - 0.016, p.z), (0.010, 0.006, 0.010),
                          "gorn_metal_dark", seg=8, rings=4)

    # Small back buckles.
    for sx in (-1, 1):
        p, n = body_point(TORSO_RINGS, 1.360, math.pi - sx * 0.50,
                          offset=0.026)
        add_box((p.x, p.y, p.z), (0.048, 0.022, 0.040), "gorn_metal_dark",
                rot=(0.0, 0.0, sx * D(18)),
                bevel=0.004 if hd else 0.0)

    # A few raised flank scales.
    if hd:
        for sx in (-1, 1):
            for z in (1.180, 1.280, 1.380, 1.480):
                p, n = body_point(TORSO_RINGS, z, sx * 1.22, offset=0.012)
                yaw = math.atan2(n.x, -n.y)
                add_box((p.x, p.y, p.z), (0.075, 0.026, 0.040),
                        "gorn_scale_light", rot=(0.0, 0.0, yaw),
                        bevel=0.005)

        # Broad back scute bands and shoulder-blade plates.
        for z, m in ((1.235, "gorn_scale_dark"),
                     (1.345, "gorn_scale_light"),
                     (1.455, "gorn_scale_dark"),
                     (1.545, "gorn_scale_light")):
            add_body_patch(TORSO_RINGS, z - 0.028, z + 0.028,
                           math.pi - 1.06, math.pi + 1.06, 9, 2, m,
                           offset=0.009, thickness=0.008)
        for sx in (-1, 1):
            add_body_patch(TORSO_RINGS, 1.470, 1.600,
                           math.pi + sx * 0.16, math.pi + sx * 0.60,
                           4, 3, "gorn_scale_light", offset=0.016,
                           thickness=0.009)
            p, n = body_point(TORSO_RINGS, 1.420, math.pi + sx * 0.82,
                              offset=0.016)
            add_box((p.x, p.y, p.z), (0.085, 0.032, 0.060),
                    "gorn_scale_dark", rot=(D(-14), 0.0, 0.0),
                    bevel=0.006)


# ---------------------------------------------------------------------------
# head: neck, crocodilian skull, snout, jaw, teeth, eyes, crest
# ---------------------------------------------------------------------------

def build_head(hd):
    set_part("head")
    seg = 24 if hd else 10
    add_loft(NECK_RINGS, "gorn_scale_dark", seg=seg, exponent=2.15,
             smooth=True, cap_top=False)
    # Throat scutes.
    for z in (1.650, 1.710, 1.765):
        add_body_patch(NECK_RINGS, z - 0.022, z + 0.022, -0.72, 0.72,
                       5 if hd else 3, 2, "gorn_belly", offset=0.010,
                       thickness=0.008)

    # Cranium.
    add_ellipsoid((0.0, -0.010, 1.925), (0.156, 0.195, 0.148),
                  "gorn_scale", seg=30 if hd else 14,
                  rings=15 if hd else 7)
    # Heavy brow shelf.
    add_ellipsoid((0.0, -0.145, 1.992), (0.150, 0.098, 0.056),
                  "gorn_scale_dark", seg=24 if hd else 10,
                  rings=10 if hd else 5)
    # Cheek / jowl masses.
    for sx in (-1, 1):
        add_ellipsoid((sx * 0.108, -0.075, 1.870),
                      (0.064, 0.120, 0.078), "gorn_scale",
                      seg=16 if hd else 8, rings=8 if hd else 4)

    # Long upper snout.
    snout_rings = [
        (0.0, -0.070, 1.912, 0.132, 0.104),
        (0.0, -0.160, 1.904, 0.124, 0.094),
        (0.0, -0.250, 1.894, 0.110, 0.082),
        (0.0, -0.330, 1.882, 0.096, 0.070),
        (0.0, -0.400, 1.866, 0.078, 0.055),
        (0.0, -0.450, 1.850, 0.056, 0.040),
    ]
    add_loft_y(snout_rings, "gorn_scale", seg=24 if hd else 10,
               exponent=2.15, smooth=True)
    # Snout top scales.
    if hd:
        for i in range(5):
            t = i / 4.0
            y = -0.13 - 0.245 * t
            z = 1.996 - 0.067 * t
            add_box((0.0, y, z), (0.105 - 0.045 * t, 0.050, 0.024),
                    "gorn_scale_light" if i % 2 else "gorn_scale_dark",
                    rot=(D(-12), 0.0, 0.0), bevel=0.005)

    # Lower jaw.
    jaw_rings = [
        (0.0, -0.075, 1.806, 0.120, 0.060),
        (0.0, -0.175, 1.798, 0.112, 0.052),
        (0.0, -0.280, 1.794, 0.096, 0.045),
        (0.0, -0.370, 1.796, 0.076, 0.036),
        (0.0, -0.430, 1.804, 0.052, 0.026),
    ]
    add_loft_y(jaw_rings, "gorn_scale_dark", seg=20 if hd else 9,
               exponent=2.1, smooth=True)
    # Dark mouth line between the jaws.
    mouth_rings = [
        (0.0, -0.090, 1.836, 0.108, 0.014),
        (0.0, -0.230, 1.832, 0.096, 0.012),
        (0.0, -0.360, 1.830, 0.068, 0.010),
        (0.0, -0.425, 1.834, 0.042, 0.007),
    ]
    add_loft_y(mouth_rings, "gorn_mouth", seg=16 if hd else 8,
               exponent=2.0, smooth=True)
    # Lower-lip / throat scale.
    add_ellipsoid((0.0, -0.205, 1.774), (0.105, 0.095, 0.033),
                  "gorn_belly", seg=18 if hd else 8,
                  rings=8 if hd else 4)

    # Teeth: upper row points down, lower row points up.
    n_teeth = 5 if hd else 2
    for sx in (-1, 1):
        for i in range(n_teeth):
            t = i / max(1, n_teeth - 1)
            y = -0.145 - 0.235 * t
            x = sx * (0.094 - 0.030 * t)
            z = 1.845 - 0.010 * t
            add_cone((x, y, z), (x, y, z - 0.038), 0.014, 0.0,
                     "gorn_claw", sides=6 if hd else 4)
        for i in range(max(1, n_teeth - 1)):
            t = i / max(1, n_teeth - 2)
            y = -0.180 - 0.195 * t
            x = sx * (0.076 - 0.020 * t)
            z = 1.790 + 0.004 * t
            add_cone((x, y, z), (x, y, z + 0.030), 0.011, 0.0,
                     "gorn_claw", sides=6 if hd else 4)

    # Eyes: dark socket, amber iris, vertical slit pupil.
    for sx in (-1, 1):
        add_ellipsoid((sx * 0.096, -0.168, 1.962),
                      (0.048, 0.038, 0.042), "gorn_scale_dark",
                      seg=16 if hd else 8, rings=8 if hd else 4)
        add_ellipsoid((sx * 0.098, -0.192, 1.962),
                      (0.032, 0.026, 0.036), "gorn_eye",
                      seg=18 if hd else 8, rings=9 if hd else 4)
        add_ellipsoid((sx * 0.100, -0.215, 1.962),
                      (0.008, 0.010, 0.022), "gorn_mouth",
                      seg=10 if hd else 5, rings=5 if hd else 3)
        # Brow ridge boxes, tilted inward for a scowl.
        add_box((sx * 0.093, -0.150, 2.012), (0.125, 0.150, 0.046),
                "gorn_scale_dark", rot=(D(4), 0.0, sx * D(-10)),
                bevel=0.010 if hd else 0.0)
        if hd:
            add_box((sx * 0.108, -0.110, 2.032), (0.080, 0.090, 0.030),
                    "gorn_scale_light", rot=(D(8), 0.0, sx * D(-6)),
                    bevel=0.006)
            # Nostril bumps and dark nostril.
            add_ellipsoid((sx * 0.036, -0.438, 1.878),
                          (0.019, 0.024, 0.014), "gorn_scale_dark",
                          seg=10, rings=5)
            add_ellipsoid((sx * 0.036, -0.456, 1.882),
                          (0.008, 0.009, 0.005), "gorn_mouth",
                          seg=8, rings=4)
            # Small cheek spines.
            add_cone((sx * 0.142, -0.020, 1.900),
                     (sx * 0.235, 0.035, 1.870), 0.036, 0.0,
                     "gorn_scale_dark", sides=8)
            add_cone((sx * 0.125, 0.055, 1.940),
                     (sx * 0.205, 0.105, 1.915), 0.028, 0.0,
                     "gorn_scale_dark", sides=8)

    # Dorsal head crest: overlapping plates rising above the skull.
    if hd:
        for i in range(7):
            t = i / 6.0
            y = -0.020 + 0.190 * t
            z = 2.060 + 0.030 * math.sin(math.pi * t) - 0.006 * t
            w = 0.105 - 0.040 * t
            h = 0.050 + 0.015 * math.sin(math.pi * t)
            add_box((0.0, y, z), (w, 0.066, h),
                    "gorn_scale_light" if i % 2 else "gorn_scale",
                    rot=(D(-20), 0.0, 0.0), bevel=0.007, smooth=True)
        # Tallest central crest blade.
        add_box((0.0, 0.075, 2.078), (0.060, 0.072, 0.078),
                "gorn_scale_dark", rot=(D(-14), 0.0, 0.0),
                bevel=0.006, smooth=True)
        for sx in (-1, 1):
            add_box((sx * 0.095, 0.105, 2.035), (0.040, 0.080, 0.040),
                    "gorn_scale_dark", rot=(D(-18), sx * D(-10), 0.0),
                    bevel=0.005, smooth=True)
    else:
        for i in range(3):
            t = i / 2.0
            y = -0.015 + 0.155 * t
            z = 2.055 + 0.030 * math.sin(math.pi * t) - 0.012 * t
            w = 0.115 - 0.045 * t
            h = 0.075 - 0.020 * t
            add_box((0.0, y, z), (w, 0.052, h),
                    "gorn_scale_light" if i % 2 else "gorn_scale",
                    rot=(D(-22), 0.0, 0.0), bevel=0.0)
        add_box((0.0, 0.065, 2.068), (0.070, 0.060, 0.095),
                "gorn_scale_dark", rot=(D(-16), 0.0, 0.0), bevel=0.0)

    # Back-of-head scales.
    back_plates = 3 if hd else 1
    for i in range(back_plates):
        t = i / max(1, back_plates - 1)
        add_box((0.0, 0.125 + 0.018 * t, 2.000 - 0.050 * t),
                (0.150 - 0.030 * t, 0.032, 0.045),
                "gorn_scale_dark", rot=(D(-20), 0.0, 0.0),
                bevel=0.006 if hd else 0.0)
    if hd:
        for sx in (-1, 1):
            add_box((sx * 0.145, 0.070, 1.968), (0.040, 0.095, 0.045),
                    "gorn_scale", rot=(D(-14), sx * D(-16), 0.0),
                    bevel=0.006)


# ---------------------------------------------------------------------------
# arms: shoulder + upper arm, forearm + hand + claws
# ---------------------------------------------------------------------------

def build_arms(hd):
    for side in (-1, 1):
        upper = "arm_l_upper" if side < 0 else "arm_r_upper"
        fore = "arm_l_fore" if side < 0 else "arm_r_fore"
        sh = (side * 0.385, 0.000, 1.600)
        el = (side * 0.400, -0.020, 1.400)
        wr = (side * 0.452, -0.135, 1.120)

        set_part(upper)
        add_ellipsoid(sh, (0.155, 0.155, 0.150), "gorn_scale",
                      seg=22 if hd else 10, rings=11 if hd else 5)
        add_cone((side * 0.410, 0.000, 1.575), el, 0.126, 0.085,
                 "gorn_scale", sides=16 if hd else 8)
        # Shoulder cap and layered scutes.
        if hd:
            # Overlapping plates wrapping the top of the deltoid.
            for i in range(3):
                yy = -0.082 + 0.082 * i
                zz = 1.600 + math.sqrt(max(0.0, 0.155 ** 2 - yy ** 2)) + 0.006
                add_box((side * 0.385, yy, zz), (0.210, 0.074, 0.032),
                        "gorn_scale_light" if i % 2 == 0
                        else "gorn_scale_dark",
                        rot=(-math.atan2(yy, zz - 1.600), 0.0,
                             side * D(-4)),
                        bevel=0.008, smooth=True)
            # Leather strap over the shoulder ties into the chest harness.
            pts = []
            nrms = []
            for i in range(5):
                t = i / 4.0
                yy = -0.130 + 0.260 * t
                zz = 1.600 + math.sqrt(max(0.001,
                                           0.155 ** 2 - yy ** 2)) + 0.018
                pts.append((side * 0.385, yy, zz))
                nrms.append((0.0, yy, zz - 1.600))
            add_strap(pts, nrms, 0.080, 0.014, "gorn_leather")
            for yy in (-0.070, 0.0, 0.070):
                zz = 1.600 + math.sqrt(0.155 ** 2 - yy ** 2) + 0.026
                add_ellipsoid((side * 0.385, yy, zz),
                              (0.011, 0.011, 0.008), "gorn_metal",
                              seg=8, rings=4)
            for i in range(3):
                t = i / 2.0
                add_box((side * (0.505 - 0.025 * t), -0.070 + 0.070 * t,
                         1.620 - 0.070 * t),
                        (0.035, 0.090, 0.070), "gorn_scale_light",
                        rot=(0.0, side * D(-22), 0.0), bevel=0.008)
            add_cone((side * 0.492, 0.030, 1.660),
                     (side * 0.545, 0.075, 1.700), 0.032, 0.0,
                     "gorn_scale_dark", sides=8)
            # Upper-arm bracer / scale band.
            tangent = (Vector(el) - Vector(sh)).normalized()
            add_ring_band(Vector(sh).lerp(Vector(el), 0.68), tangent,
                          0.108, 0.052, "gorn_leather", sides=12)
            add_ellipsoid((side * 0.480, -0.020, 1.485),
                          (0.012, 0.012, 0.012), "gorn_metal",
                          seg=8, rings=4)
        else:
            add_box((side * 0.400, 0.000, 1.690), (0.175, 0.205, 0.055),
                    "gorn_scale_dark", rot=(0.0, side * D(-10), 0.0),
                    bevel=0.0)

        set_part(fore)
        add_ellipsoid(el, (0.098, 0.110, 0.098), "gorn_scale_dark",
                      seg=18 if hd else 8, rings=9 if hd else 4)
        add_cone(el, wr, 0.088, 0.064, "gorn_scale",
                 sides=16 if hd else 8)
        # Leather bracer.
        axis = (Vector(wr) - Vector(el)).normalized()
        bc = Vector(el).lerp(Vector(wr), 0.48)
        add_ring_band(bc, axis, 0.092, 0.075, "gorn_leather",
                      sides=12 if hd else 8)
        if hd:
            for i in range(3):
                ang = -0.9 + 0.9 * i
                p = bc + Vector((math.sin(ang) * 0.092, -math.cos(ang) * 0.092,
                                 0.0))
                add_ellipsoid((p.x, p.y, p.z), (0.010, 0.010, 0.010),
                              "gorn_metal", seg=8, rings=4)
        # Palm.
        palm = (side * 0.462, -0.170, 1.035)
        add_ellipsoid(palm, (0.078, 0.095, 0.112), "gorn_scale",
                      seg=18 if hd else 8, rings=9 if hd else 4)
        # Knuckle scutes.
        for i in range(3 if hd else 1):
            u = (i - 1) * 0.043
            add_box((side * 0.462 + u, -0.238, 1.065),
                    (0.036, 0.040, 0.050), "gorn_scale_dark",
                    rot=(D(-16), 0.0, 0.0), bevel=0.005 if hd else 0.0)
        # Three long finger claws plus a thumb.
        for i in (-1, 0, 1):
            x = side * 0.462 + i * 0.045
            base = (x, -0.242, 0.985)
            tip = (x + i * 0.006, -0.282, 0.885)
            add_cone(base, tip, 0.027, 0.0, "gorn_claw",
                     sides=8 if hd else 5)
        add_cone((side * 0.400, -0.188, 1.015),
                 (side * 0.355, -0.235, 0.935), 0.026, 0.0,
                 "gorn_claw", sides=7 if hd else 4)


# ---------------------------------------------------------------------------
# legs: thigh, knee, shin, broad three-clawed foot
# ---------------------------------------------------------------------------

def build_legs(hd):
    for side in (-1, 1):
        upper = "leg_l_upper" if side < 0 else "leg_r_upper"
        lower = "leg_l_lower" if side < 0 else "leg_r_lower"
        hip = (side * 0.195, 0.000, 1.040)
        knee = (side * 0.190, -0.020, 0.570)

        set_part(upper)
        add_ellipsoid(hip, (0.150, 0.160, 0.150), "gorn_scale",
                      seg=20 if hd else 10, rings=10 if hd else 5)
        add_cone((side * 0.200, 0.000, 1.010), knee, 0.142, 0.100,
                 "gorn_scale", sides=16 if hd else 8)
        add_ellipsoid((side * 0.205, -0.010, 0.830),
                      (0.135, 0.150, 0.200), "gorn_scale",
                      seg=16 if hd else 8, rings=8 if hd else 4)
        # Thigh scutes down the front.
        for i in range(4 if hd else 2):
            t = i / max(1, (3 if hd else 1))
            z = 0.720 + 0.110 * i
            add_box((side * 0.205, -0.142 + 0.012 * t, z),
                    (0.115, 0.040, 0.050), "gorn_scale_light",
                    rot=(D(-10), 0.0, 0.0), bevel=0.006 if hd else 0.0)
        if hd:
            for sx2 in (-1, 1):
                add_box((side * 0.205 + sx2 * 0.125, -0.010, 0.835),
                        (0.030, 0.095, 0.105), "gorn_scale_dark",
                        rot=(0.0, sx2 * D(-12), 0.0), bevel=0.006)
        # Leather thigh band.
        add_ring_band((side * 0.198, -0.010, 0.665),
                      (0.0, 0.0, 1.0), 0.117, 0.052, "gorn_leather",
                      sides=12 if hd else 8)
        if hd:
            for a in (-0.7, 0.7):
                add_ellipsoid((side * 0.198 + math.sin(a) * 0.117,
                               -0.010 - math.cos(a) * 0.117, 0.665),
                              (0.010, 0.010, 0.010), "gorn_metal",
                              seg=8, rings=4)

        set_part(lower)
        add_ellipsoid(knee, (0.110, 0.120, 0.110), "gorn_scale_dark",
                      seg=18 if hd else 8, rings=9 if hd else 4)
        add_cone(knee, (side * 0.190, -0.010, 0.150), 0.096, 0.075,
                 "gorn_scale", sides=16 if hd else 8)
        # Knee cap.
        add_box((side * 0.190, -0.132, 0.575), (0.150, 0.045, 0.120),
                "gorn_scale_dark", rot=(D(6), 0.0, 0.0),
                bevel=0.010 if hd else 0.0)
        # Shin scales.
        for i in range(3 if hd else 1):
            z = 0.470 - 0.090 * i
            add_box((side * 0.190, -0.118, z), (0.105, 0.032, 0.055),
                    "gorn_scale_light" if i % 2 == 0 else "gorn_scale_dark",
                    rot=(D(-8), 0.0, 0.0), bevel=0.005 if hd else 0.0)
        if hd:
            add_ellipsoid((side * 0.190, 0.055, 0.360),
                          (0.070, 0.065, 0.160), "gorn_scale",
                          seg=12, rings=6)

        # Ankle and broad foot.
        add_ellipsoid((side * 0.190, -0.040, 0.120),
                      (0.105, 0.130, 0.110), "gorn_scale",
                      seg=16 if hd else 8, rings=8 if hd else 4)
        add_box((side * 0.190, -0.105, 0.050), (0.235, 0.330, 0.100),
                "gorn_scale_dark", bevel=0.030 if hd else 0.0,
                smooth=hd)
        if hd:
            for i in range(2):
                add_box((side * 0.190, -0.145 - 0.085 * i, 0.108),
                        (0.195 - 0.020 * i, 0.088, 0.026),
                        "gorn_scale_light" if i == 0 else "gorn_scale_dark",
                        rot=(D(-5), 0.0, 0.0), bevel=0.007, smooth=True)
        # Heel spur.
        add_cone((side * 0.190, 0.055, 0.085),
                 (side * 0.190, 0.145, 0.035), 0.040, 0.0,
                 "gorn_claw", sides=7 if hd else 4)
        # Three toes and claws.
        for i in (-1, 0, 1):
            x = side * 0.190 + i * 0.072
            add_ellipsoid((x, -0.265, 0.048), (0.053, 0.090, 0.043),
                          "gorn_scale", seg=14 if hd else 7,
                          rings=7 if hd else 4)
            add_cone((x, -0.330, 0.045), (x, -0.400, 0.020),
                     0.030, 0.0, "gorn_claw", sides=7 if hd else 4)
        # Ankle leather strap.
        add_ring_band((side * 0.190, -0.035, 0.185),
                      (0.0, 0.0, 1.0), 0.112, 0.045, "gorn_leather",
                      sides=12 if hd else 8)
        if hd:
            for a in (-0.8, 0.0, 0.8):
                add_ellipsoid((side * 0.190 + math.sin(a) * 0.112,
                               -0.035 - math.cos(a) * 0.112, 0.185),
                              (0.009, 0.009, 0.009), "gorn_metal",
                              seg=8, rings=4)


# ---------------------------------------------------------------------------
# tail: two rigid segments with scute ridges and a claw tip
# ---------------------------------------------------------------------------

def build_tail(hd):
    set_part("tail_1")
    path1 = [
        (0.0, 0.185, 1.005),
        (0.0, 0.265, 0.955),
        (0.0, 0.345, 0.885),
        (0.0, 0.420, 0.805),
    ]
    radii1 = [0.145, 0.130, 0.118, 0.108]
    add_tube(path1, radii1, "gorn_scale", sides=14 if hd else 8)
    if hd:
        for i in (1, 2):
            tangent = (Vector(path1[i + 1]) - Vector(path1[i - 1])).normalized()
            add_ring_band(path1[i], tangent, radii1[i] + 0.008, 0.045,
                          "gorn_scale_dark", sides=14)
        for i in range(3):
            t = i / 2.0
            add_box((0.0, 0.285 + 0.070 * t, 0.835 - 0.075 * t),
                    (0.090 - 0.020 * t, 0.080, 0.026), "gorn_belly",
                    rot=(D(38), 0.0, 0.0), bevel=0.005)
    # Dorsal scutes on the upper tail.
    for i in range(4 if hd else 2):
        t = i / max(1, (3 if hd else 1))
        y = 0.235 + 0.170 * t
        z = 0.980 - 0.145 * t
        add_box((0.0, y, z + 0.090), (0.100 - 0.018 * t, 0.045, 0.050),
                "gorn_scale_dark" if i % 2 else "gorn_scale_light",
                rot=(D(32), 0.0, 0.0), bevel=0.006 if hd else 0.0)
    if hd:
        for sx in (-1, 1):
            for i in range(3):
                t = i / 2.0
                add_box((sx * 0.110, 0.280 + 0.110 * t, 0.930 - 0.110 * t),
                        (0.045, 0.080, 0.070), "gorn_scale_dark",
                        rot=(D(26), sx * D(-18), 0.0), bevel=0.006)

    set_part("tail_2")
    path2 = [
        (0.0, 0.405, 0.820),
        (0.0, 0.490, 0.735),
        (0.0, 0.575, 0.625),
        (0.0, 0.655, 0.495),
        (0.0, 0.725, 0.360),
        (0.0, 0.785, 0.230),
        (0.0, 0.825, 0.140),
    ]
    radii2 = [0.108, 0.100, 0.086, 0.070, 0.052, 0.034, 0.018]
    add_tube(path2, radii2, "gorn_scale", sides=14 if hd else 8)
    if hd:
        for i in (2, 4):
            tangent = (Vector(path2[i + 1]) - Vector(path2[i - 1])).normalized()
            add_ring_band(path2[i], tangent, radii2[i] + 0.007, 0.040,
                          "gorn_scale_dark", sides=12)
    for i in range(5 if hd else 2):
        t = i / max(1, (4 if hd else 1))
        y = 0.470 + 0.300 * t
        z = 0.740 - 0.540 * t
        add_box((0.0, y, z + 0.070 - 0.030 * t),
                (0.080 - 0.050 * t, 0.035, 0.040),
                "gorn_scale_dark" if i % 2 else "gorn_scale_light",
                rot=(D(48), 0.0, 0.0), bevel=0.005 if hd else 0.0)
    if hd:
        for i in range(3):
            t = i / 2.0
            y = 0.540 + 0.220 * t
            z = 0.670 - 0.300 * t
            add_box((0.0, y, z - 0.048), (0.070 - 0.030 * t, 0.030, 0.030),
                    "gorn_belly", rot=(D(48), 0.0, 0.0), bevel=0.004)
    # Tail claw.
    add_cone((0.0, 0.820, 0.155), (0.0, 0.845, 0.045),
             0.028, 0.0, "gorn_claw", sides=7 if hd else 4)


# ---------------------------------------------------------------------------
# model assembly / export
# ---------------------------------------------------------------------------

def build_model(hd):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    make_materials()
    PARTS.clear()
    build_pelvis(hd)
    build_torso(hd)
    build_head(hd)
    build_arms(hd)
    build_legs(hd)
    build_tail(hd)

    missing = [p for p in CANONICAL_PART_ORDER
               if p not in PARTS or not PARTS[p].faces]
    if missing:
        raise RuntimeError(f"missing or empty Gorn parts: {missing}")
    extra = sorted(set(PARTS) - PART_SET)
    if extra:
        raise RuntimeError(f"unexpected Gorn parts: {extra}")

    # One global floor snap keeps every part aligned with the pivots.
    min_z = min(v[2] for a in PARTS.values() for v in a.verts)
    for a in PARTS.values():
        for i in range(len(a.verts)):
            x, y, z = a.verts[i]
            a.verts[i] = (x, y, z - min_z)

    parts = []
    for name in CANONICAL_PART_ORDER:
        a = PARTS[name]
        me = bpy.data.meshes.new(name)
        me.from_pydata(a.verts, [], a.faces)
        me.validate(verbose=False)
        if len(me.polygons) != len(a.faces):
            raise RuntimeError(f"{name}: validate removed faces "
                               f"({len(a.faces)} -> {len(me.polygons)})")
        obj = bpy.data.objects.new(name, me)
        bpy.context.scene.collection.objects.link(obj)
        for mname in MAT_NAMES:
            me.materials.append(MATS[mname])
        for p, mi, sm in zip(me.polygons, a.mats, a.smooth):
            p.material_index = mi
            p.use_smooth = sm
        bm = bmesh.new()
        bm.from_mesh(me)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bm.to_mesh(me)
        bm.free()
        me.update()
        obj.location = (0.0, 0.0, 0.0)
        obj.rotation_euler = (0.0, 0.0, 0.0)
        obj.scale = (1.0, 1.0, 1.0)
        parts.append(obj)
    return parts


def game_bbox(obj):
    xs = [v.co.x for v in obj.data.vertices]
    ys = [v.co.z for v in obj.data.vertices]
    zs = [-v.co.y for v in obj.data.vertices]
    return (min(xs), max(xs), min(ys), max(ys), min(zs), max(zs))


PART_REPORT_LINES = []


def write_parts_report():
    path = os.path.join(PREVIEW_DIR, "parts_report.txt")
    with open(path, "w") as f:
        f.write("\n".join(PART_REPORT_LINES) + "\n")


def verify_parts(stem, parts, hd):
    names = [p.name for p in parts]
    expected = list(CANONICAL_PART_ORDER)
    if names != expected:
        raise RuntimeError(f"{stem}: part order/names {names} != {expected}")
    if len(set(names)) != len(names):
        raise RuntimeError(f"{stem}: duplicate part names {names}")

    lines = [f"=== {stem} ===",
             f"{'part':<14} {'tris':>7} {'verts':>7}  "
             f"{'bbox game x/y/z (min..max)':<58} {'pivot':<26} "
             f"{'clear':>6} ok"]
    total_tris = 0
    total_verts = 0
    whole = [float("inf"), float("-inf"), float("inf"), float("-inf"),
             float("inf"), float("-inf")]
    failed = []
    worst_out = 0.0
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
        margins = []
        for i in range(0, 6, 2):
            margins.append(pivot[i // 2] - bb[i])
            margins.append(bb[i + 1] - pivot[i // 2])
        clear = min(margins)
        out = max(0.0, -clear)
        worst_out = max(worst_out, out)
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
            f"{clear:+.3f}  {'ok' if ok else 'FAIL'}")
    lines.append(f"parts: {len(parts)}  tris: {total_tris}  verts: {total_verts}")
    lines.append(f"bbox x {whole[0]:+.4f}..{whole[1]:+.4f}  "
                 f"y {whole[2]:+.4f}..{whole[3]:+.4f}  "
                 f"z {whole[4]:+.4f}..{whole[5]:+.4f}")
    height = whole[3] - whole[2]
    lines.append(f"height: {height:.4f}  min y: {whole[2]:+.6f}  "
                 f"widest out-of-bbox pivot: {worst_out:.4f} m")
    lines.append(f"pivot check (bbox + 0.05): "
                 f"{'PASS' if not failed else 'FAIL ' + ','.join(failed)}")
    lines.append("")

    for line in lines:
        print(line)
    PART_REPORT_LINES.extend(lines)
    write_parts_report()

    if failed:
        raise RuntimeError(f"{stem}: pivots outside expanded bbox: {failed}")
    if total_tris < (20000 if hd else 2000) or total_tris > (40000 if hd else 5000):
        raise RuntimeError(f"{stem}: triangle total {total_tris} out of range")
    if total_verts >= 65535 or any(len(p.data.vertices) >= 65535 for p in parts):
        raise RuntimeError(f"{stem}: a part exceeds the u16 vertex limit")
    if abs(whole[2]) > 1e-4:
        raise RuntimeError(f"{stem}: min y is {whole[2]:.6f}, expected 0")
    if not (2.02 <= height <= 2.20):
        raise RuntimeError(f"{stem}: height {height:.3f} out of range")
    if not (-0.60 <= whole[0] and whole[1] <= 0.60):
        raise RuntimeError(f"{stem}: bbox x {whole[0]:.3f}..{whole[1]:.3f}")
    if not (-0.90 <= whole[4] and whole[5] <= 0.55):
        raise RuntimeError(f"{stem}: bbox z {whole[4]:.3f}..{whole[5]:.3f}")
    return total_tris, total_verts, whole, height, worst_out


def write_canonical_mtl(path, title):
    lines = [f"# {title} - canonical Gorn palette for Red Dwarf Daleks",
             "# Kd values are the exact sRGB palette bytes / 255.",
             "# Mapping: gorn_palette() in src/models.rs. The palette has",
             "# no energy colour, so gorn_energy reuses eye amber, non-emissive.",
             ""]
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
    current = None
    object_tris = OrderedDict()
    object_names = []
    with open(path) as f:
        for line in f:
            if line.startswith("v "):
                verts.append(tuple(float(x) for x in line.split()[1:4]))
            elif line.startswith("o "):
                current = line.split(maxsplit=1)[1].strip()
                object_names.append(current)
                object_tris[current] = 0
            elif line.startswith("f "):
                n = max(0, len(line.split()) - 3)
                tris += n
                if current is not None:
                    object_tris[current] += n
            elif line.startswith("usemtl "):
                m = line.split(maxsplit=1)[1].strip()
                if m not in mtls:
                    mtls.append(m)
    mn = [min(v[i] for v in verts) for i in range(3)]
    mx = [max(v[i] for v in verts) for i in range(3)]
    return len(verts), tris, mn, mx, mtls, object_names, object_tris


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

    nv, nt, mn, mx, mtls, names, object_tris = obj_stats(out_obj)
    expected = [p.name for p in parts]
    if len(names) != len(expected):
        raise RuntimeError(f"{stem}: exported {len(names)} objects, "
                           f"expected {len(expected)}: {names}")
    if sorted(names) != sorted(expected):
        raise RuntimeError(f"{stem}: exported object names {names} do not "
                           f"match parts {expected}")
    if len(set(names)) != len(names):
        raise RuntimeError(f"{stem}: duplicate exported object names {names}")
    if any(n.endswith(tuple(f".{i:03d}" for i in range(1, 10)))
           for n in names):
        raise RuntimeError(f"{stem}: exported object name has a suffix: {names}")
    for name in expected:
        if object_tris.get(name, 0) <= 0:
            raise RuntimeError(f"{stem}: exported object {name} has no faces")

    print(f"\n=== {title} REPORT ===")
    print(f"OBJ: {out_obj}")
    print(f"MTL: {out_mtl}")
    print(f"objects ({len(names)}): {', '.join(names)}")
    print(f"exported vertices: {nv}")
    print(f"exported triangles: {nt}")
    print("bbox (game axes, x right / y up / z forward):")
    print(f"  x [{mn[0]:.5f}, {mx[0]:.5f}]  size {mx[0]-mn[0]:.5f}")
    print(f"  y [{mn[1]:.5f}, {mx[1]:.5f}]  size {mx[1]-mn[1]:.5f}")
    print(f"  z [{mn[2]:.5f}, {mx[2]:.5f}]  size {mx[2]-mn[2]:.5f}")
    print(f"materials: {', '.join(mtls)}")
    print("=== END REPORT ===\n")
    return nt, nv, mn, mx, names, mtls


# ---------------------------------------------------------------------------
# optional fast preview
# ---------------------------------------------------------------------------

def render_preview():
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
    shading.background_color = (0.022, 0.028, 0.032)
    scene.render.resolution_x = 720
    scene.render.resolution_y = 960
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = False
    scene.render.image_settings.file_format = "PNG"

    bpy.ops.mesh.primitive_plane_add(size=8.0, location=(0.0, 0.0, -0.002))
    floor = bpy.context.object
    floor.name = "gorn_preview_floor"
    fm = bpy.data.materials.new("gorn_preview_floor")
    fm.diffuse_color = (0.035, 0.045, 0.040, 1.0)
    floor.data.materials.append(fm)

    bpy.ops.object.camera_add(location=(1.55, -3.85, 1.90))
    cam = bpy.context.object
    cam.name = "gorn_preview_camera"
    cam.data.lens = 68
    target = Vector((0.0, 0.0, 1.08))
    cam.rotation_euler = (target - cam.location).to_track_quat(
        "-Z", "Y").to_euler()
    scene.camera = cam
    scene.render.filepath = os.path.join(PREVIEW_DIR, "gorn_hero.png")
    bpy.ops.render.render(write_still=True)
    print(f"rendered {scene.render.filepath}")


# ---------------------------------------------------------------------------
# main
# ---------------------------------------------------------------------------

def main():
    no_render = os.environ.get("GORN_NO_RENDER") == "1"

    PART_REPORT_LINES.extend([
        "GORN WARRIOR EXPORT REPORT",
        "Blender convention: +X right, -Y front, +Z up.",
        "Game convention: +X right, +Y up, +Z front.",
        "Materials (exact gorn_palette() sRGB bytes):",
        *[f"  {line}" for line in PALETTE_MAPPING],
        "",
    ])
    write_parts_report()

    parts = build_model(hd=True)
    hd_tris, hd_verts, hd_bbox, hd_height, hd_worst = verify_parts(
        "gorn_hd", parts, hd=True)
    hd_nt, hd_nv, hd_mn, hd_mx, hd_names, hd_mtls = export_model(
        parts, "gorn_hd", "GORN WARRIOR HD")

    if not no_render:
        try:
            render_preview()
        except Exception as exc:
            print(f"preview render skipped: {exc}")

    parts = build_model(hd=False)
    lod_tris, lod_verts, lod_bbox, lod_height, lod_worst = verify_parts(
        "gorn_lod", parts, hd=False)
    lod_nt, lod_nv, lod_mn, lod_mx, lod_names, lod_mtls = export_model(
        parts, "gorn_lod", "GORN WARRIOR LOD")

    summary = [
        "=== EXPORT SUMMARY ===",
        f"HD:  {hd_nt} tris, {hd_nv} OBJ verts, {hd_tris} mesh tris, "
        f"{hd_verts} mesh verts, height {hd_height:.4f} m",
        f"LOD: {lod_nt} tris, {lod_nv} OBJ verts, {lod_tris} mesh tris, "
        f"{lod_verts} mesh verts, height {lod_height:.4f} m",
        f"HD bbox:  x {hd_bbox[0]:+.4f}..{hd_bbox[1]:+.4f}  "
        f"y {hd_bbox[2]:+.4f}..{hd_bbox[3]:+.4f}  "
        f"z {hd_bbox[4]:+.4f}..{hd_bbox[5]:+.4f}",
        f"LOD bbox: x {lod_bbox[0]:+.4f}..{lod_bbox[1]:+.4f}  "
        f"y {lod_bbox[2]:+.4f}..{lod_bbox[3]:+.4f}  "
        f"z {lod_bbox[4]:+.4f}..{lod_bbox[5]:+.4f}",
        f"pivot out-of-bbox distance: HD {hd_worst:.4f} m, "
        f"LOD {lod_worst:.4f} m (allowed 0.05 m)",
        f"HD objects: {', '.join(hd_names)}",
        f"LOD objects: {', '.join(lod_names)}",
        f"HD materials: {', '.join(hd_mtls)}",
        f"LOD materials: {', '.join(lod_mtls)}",
        "=== END SUMMARY ===",
        "",
    ]
    for line in summary:
        print(line)
    PART_REPORT_LINES.extend(summary)
    write_parts_report()
    print("DONE")


if __name__ == "__main__":
    main()
