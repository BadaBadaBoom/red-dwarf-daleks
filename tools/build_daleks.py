#!/usr/bin/env python3
"""Build high-detail, rigid-part TOS Dalek models with Blender.

One OBJ/MTL pair is written per Dalek variant:

    assets/dalek_{drone,silver,special,supreme,recon,heavy,sentinel,marksman}_hd.obj

Each OBJ contains exactly the five game parts ``body``, ``dome``, ``eyestalk``,
``arm_gun`` and ``arm_plunger``.  Vertices stay in model space; the origin is at
the centre of the foot and the game pivots are embedded in the geometry.

Blender convention in this script:
    +X = source left, -Y = facing direction, +Z = up.
The source is mirrored through ``gp()`` so the exported OBJ uses the game's
+X right, +Y up, +Z forward, with the gun arm on the Dalek's right (-X) and the
plunger on its left (+X).  The OBJ export uses forward=-Z / up=+Y and maps
(x, up, forward) -> (-x, -forward, up) in Blender.

Run:
    blender --background --python tools/build_daleks.py
    DALEKS_NO_RENDER=1 blender --background --python tools/build_daleks.py
    DALEKS_PREVIEW=0 blender --background --python tools/build_daleks.py

The normal run also writes fast Workbench previews into
``target/dalek_preview``.  ``DALEKS_NO_RENDER=1`` is the export-only path.
"""

import math
import os
from collections import OrderedDict

import bmesh
import bpy
from mathutils import Matrix, Vector

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSET_DIR = os.path.join(ROOT, "assets")
PREVIEW_DIR = os.path.join(ROOT, "target", "dalek_preview")
os.makedirs(ASSET_DIR, exist_ok=True)
os.makedirs(PREVIEW_DIR, exist_ok=True)

TAU = math.tau
D = math.radians
Z = Vector((0.0, 0.0, 1.0))

# ---------------------------------------------------------------------------
# palette and styles, mirrored from src/models.rs
# ---------------------------------------------------------------------------

# role: (metallic, roughness, emission strength)
MAT_PROPS = {
    "body":          (0.42, 0.40, 0.0),
    "body_light":    (0.62, 0.32, 0.0),
    "dark":          (0.70, 0.44, 0.0),
    "shoulder":      (0.55, 0.36, 0.0),
    "shoulder_dark": (0.62, 0.40, 0.0),
    "eye":           (0.00, 0.18, 4.0),
    "gun":           (0.74, 0.34, 0.0),
}
MAT_ROLES = ("body", "body_light", "dark", "shoulder", "shoulder_dark",
             "eye", "gun")
MAT_INDEX = {name: i for i, name in enumerate(MAT_ROLES)}

PALETTES = {
    "drone": {
        "body": (151, 96, 47),
        "body_light": (184, 128, 68),
        "dark": (48, 40, 34),
        "shoulder": (194, 151, 71),
        "shoulder_dark": (116, 85, 35),
        "eye": (96, 213, 255),
        "gun": (60, 52, 44),
    },
    "silver": {
        "body": (151, 163, 175),
        "body_light": (196, 205, 214),
        "dark": (53, 59, 68),
        "shoulder": (206, 215, 224),
        "shoulder_dark": (101, 112, 125),
        "eye": (82, 183, 255),
        "gun": (45, 49, 58),
    },
    "special": {
        "body": (137, 34, 29),
        "body_light": (176, 60, 43),
        "dark": (46, 20, 18),
        "shoulder": (188, 76, 45),
        "shoulder_dark": (95, 28, 17),
        "eye": (255, 122, 51),
        "gun": (44, 34, 30),
    },
    "supreme": {
        "body": (52, 46, 38),
        "body_light": (79, 69, 52),
        "dark": (26, 25, 22),
        "shoulder": (201, 162, 65),
        "shoulder_dark": (113, 86, 30),
        "eye": (82, 255, 122),
        "gun": (30, 29, 25),
    },
    "recon": {
        "body": (54, 58, 62),
        "body_light": (86, 92, 98),
        "dark": (22, 24, 28),
        "shoulder": (102, 108, 116),
        "shoulder_dark": (52, 56, 62),
        "eye": (255, 96, 40),
        "gun": (30, 32, 36),
    },
    "heavy": {
        "body": (120, 104, 54),
        "body_light": (158, 138, 74),
        "dark": (42, 38, 28),
        "shoulder": (146, 122, 52),
        "shoulder_dark": (88, 72, 30),
        "eye": (255, 60, 40),
        "gun": (52, 46, 34),
    },
    "sentinel": {
        "body": (28, 34, 54),
        "body_light": (58, 70, 104),
        "dark": (10, 12, 20),
        "shoulder": (46, 56, 88),
        "shoulder_dark": (24, 30, 48),
        "eye": (90, 205, 255),
        "gun": (20, 24, 36),
    },
    "marksman": {
        "body": (64, 98, 92),
        "body_light": (104, 138, 112),
        "dark": (28, 36, 34),
        "shoulder": (86, 118, 96),
        "shoulder_dark": (48, 66, 56),
        "eye": (255, 170, 60),
        "gun": (40, 48, 42),
    },
}

# Same tells as DalekStyle in src/models.rs.
BASE_STYLE = {
    "girth": 1.0,
    "shoulder_girth": 1.0,
    "dome_scale": 1.0,
    "hemisphere_count": 14,
    "hemisphere_rows": (0.18, 0.42, 0.66),
    "slat_count": 18,
    "heavy_armor": False,
    "twin_cannon": False,
    "recon_antenna": False,
    "sentinel_shield": False,
    "long_barrel": False,
}

STYLES = {
    "drone": dict(BASE_STYLE),
    "silver": dict(BASE_STYLE),
    "special": dict(BASE_STYLE),
    "supreme": dict(BASE_STYLE),
    "recon": dict(BASE_STYLE, girth=0.88, shoulder_girth=0.82,
                  dome_scale=0.92, hemisphere_count=12,
                  hemisphere_rows=(0.20, 0.56), slat_count=14,
                  recon_antenna=True),
    "heavy": dict(BASE_STYLE, girth=1.08, shoulder_girth=1.12,
                  dome_scale=1.03, hemisphere_count=16,
                  hemisphere_rows=(0.15, 0.34, 0.53, 0.72),
                  slat_count=22, heavy_armor=True, twin_cannon=True),
    "sentinel": dict(BASE_STYLE, girth=1.10, shoulder_girth=1.18,
                     dome_scale=1.02, hemisphere_count=16,
                     hemisphere_rows=(0.15, 0.34, 0.53, 0.72),
                     slat_count=20, heavy_armor=True, sentinel_shield=True),
    "marksman": dict(BASE_STYLE, girth=0.88, shoulder_girth=0.84,
                     dome_scale=0.94, hemisphere_count=12,
                     hemisphere_rows=(0.20, 0.56), slat_count=14,
                     long_barrel=True),
}

# Geometry constants mirrored from src/models.rs.
SKIRT_Y0 = 0.05
SKIRT_Y1 = 0.87
SKIRT_R0 = 0.468
SKIRT_R1 = 0.322

SHOULDER_PROFILE = (
    (0.362, 0.900),
    (0.374, 0.918),
    (0.366, 0.940),
    (0.342, 0.975),
    (0.306, 1.018),
    (0.267, 1.062),
    (0.225, 1.102),
    (0.190, 1.135),
    (0.170, 1.158),
)


def skirt_radius(y):
    t = max(0.0, min(1.0, (y - SKIRT_Y0) / (SKIRT_Y1 - SKIRT_Y0)))
    return SKIRT_R0 + (SKIRT_R1 - SKIRT_R0) * (t ** 0.92)


def profile_radius(profile, y):
    if y <= profile[0][1]:
        return profile[0][0]
    for (r0, y0), (r1, y1) in zip(profile, profile[1:]):
        if y <= y1:
            t = (y - y0) / max(1e-5, y1 - y0)
            return r0 + (r1 - r0) * t
    return profile[-1][0]


def gp(x, up, forward):
    """Game point -> Blender point, mirrored so the gun sits on the Dalek's right."""
    return Vector((-x, -forward, up))


# ---------------------------------------------------------------------------
# mesh accumulator
# ---------------------------------------------------------------------------

class MeshData:
    def __init__(self):
        self.verts = []
        self.faces = []
        self.mats = []
        self.smooth = []

    def add(self, verts, faces, mat, smooth=True):
        base = len(self.verts)
        self.verts.extend(tuple(float(c) for c in v) for v in verts)
        mi = MAT_INDEX[mat]
        for face in faces:
            self.faces.append(tuple(base + i for i in face))
            self.mats.append(mi)
            self.smooth.append(smooth)

    def add_face(self, face, mat, smooth=True):
        self.faces.append(tuple(face))
        self.mats.append(MAT_INDEX[mat])
        self.smooth.append(smooth)

    def extend(self, other, matrix):
        base = len(self.verts)
        self.verts.extend(tuple(matrix @ Vector(v)) for v in other.verts)
        for face in other.faces:
            self.faces.append(tuple(base + i for i in face))
        self.mats.extend(other.mats)
        self.smooth.extend(other.smooth)


def basis_rtu(angle, tilt=0.0):
    """3x3 frame: local X tangent, local Y radial, local Z up, then tilt X."""
    c, s = math.cos(angle), math.sin(angle)
    tangent = Vector((-s, c, 0.0))
    radial = Vector((c, s, 0.0))
    m = Matrix((
        (tangent.x, radial.x, 0.0),
        (tangent.y, radial.y, 0.0),
        (0.0, 0.0, 1.0),
    ))
    return m @ Matrix.Rotation(tilt, 3, "X")


def add_lathe(md, profile, segments, mat, *, close_bottom=False,
              close_top=False, smooth=True, center=(0.0, 0.0, 0.0),
              phase=0.0):
    cx, cy, cz = center
    verts = []
    for (r, z) in profile:
        for i in range(segments):
            a = phase + TAU * i / segments
            verts.append((cx + r * math.cos(a), cy + r * math.sin(a), cz + z))
    faces = []
    for row in range(len(profile) - 1):
        for i in range(segments):
            j = (i + 1) % segments
            a = row * segments + i
            b = row * segments + j
            c = (row + 1) * segments + j
            d = (row + 1) * segments + i
            faces.append((a, b, c, d))
    if close_bottom:
        ci = len(verts)
        verts.append((cx, cy, cz + profile[0][1]))
        for i in range(segments):
            j = (i + 1) % segments
            faces.append((ci, j, i))
    if close_top:
        ci = len(verts)
        verts.append((cx, cy, cz + profile[-1][1]))
        base = (len(profile) - 1) * segments
        for i in range(segments):
            j = (i + 1) % segments
            faces.append((ci, base + i, base + j))
    md.add(verts, faces, mat, smooth)


def add_sphere(md, center, radius, segments, rings, mat, *, phi0=0.0,
               phi1=math.pi, smooth=True):
    cx, cy, cz = center
    verts = []
    rows = []

    def ring(phi):
        row = []
        sp, cp = math.sin(phi), math.cos(phi)
        for i in range(segments):
            a = TAU * i / segments
            row.append(len(verts))
            verts.append((cx + radius * sp * math.cos(a),
                          cy + radius * sp * math.sin(a),
                          cz + radius * cp))
        return row

    top_i = None
    bottom_i = None
    if phi0 <= 1e-8:
        top_i = len(verts)
        verts.append((cx, cy, cz + radius))
    else:
        rows.append(ring(phi0))
    for k in range(1, rings):
        phi = phi0 + (phi1 - phi0) * k / rings
        if phi0 + 1e-6 < phi < phi1 - 1e-6:
            rows.append(ring(phi))
    if phi1 >= math.pi - 1e-8:
        bottom_i = len(verts)
        verts.append((cx, cy, cz - radius))
    else:
        rows.append(ring(phi1))

    faces = []
    if top_i is not None:
        first = rows[0]
        for i in range(segments):
            j = (i + 1) % segments
            faces.append((top_i, first[i], first[j]))
    for row_a, row_b in zip(rows, rows[1:]):
        for i in range(segments):
            j = (i + 1) % segments
            faces.append((row_a[i], row_b[i], row_b[j], row_a[j]))
    if bottom_i is not None:
        last = rows[-1]
        for i in range(segments):
            j = (i + 1) % segments
            faces.append((bottom_i, last[j], last[i]))
    md.add(verts, faces, mat, smooth)


def add_sphere_patch(md, center, radius, phi0, phi1, theta0, theta1,
                     seg_theta, seg_phi, mat, *, smooth=True):
    cx, cy, cz = center
    verts = []
    for r in range(seg_phi + 1):
        phi = phi0 + (phi1 - phi0) * r / seg_phi
        sp, cp = math.sin(phi), math.cos(phi)
        for c in range(seg_theta + 1):
            theta = theta0 + (theta1 - theta0) * c / seg_theta
            verts.append((cx + radius * sp * math.cos(theta),
                          cy + radius * sp * math.sin(theta),
                          cz + radius * cp))
    ncols = seg_theta + 1
    faces = []
    for r in range(seg_phi):
        for c in range(seg_theta):
            a = r * ncols + c
            b = r * ncols + c + 1
            d = (r + 1) * ncols + c
            e = (r + 1) * ncols + c + 1
            faces.append((a, d, e, b))
    md.add(verts, faces, mat, smooth)


def add_cone_between(md, p0, p1, r0, r1, segments, mat, *, cap0=True,
                     cap1=True, smooth=True):
    p0 = Vector(p0)
    p1 = Vector(p1)
    axis = p1 - p0
    length = axis.length
    if length < 1e-7:
        return
    direction = axis / length
    ref = Z if abs(direction.dot(Z)) < 0.92 else Vector((1.0, 0.0, 0.0))
    u = direction.cross(ref).normalized()
    v = direction.cross(u).normalized()
    verts = []
    for (p, r) in ((p0, r0), (p1, r1)):
        for i in range(segments):
            a = TAU * i / segments
            verts.append(tuple(p + u * (r * math.cos(a)) +
                               v * (r * math.sin(a))))
    faces = []
    for i in range(segments):
        j = (i + 1) % segments
        faces.append((i, j, segments + j, segments + i))
    if cap0:
        ci = len(verts)
        verts.append(tuple(p0))
        for i in range(segments):
            j = (i + 1) % segments
            faces.append((ci, j, i))
    if cap1:
        ci = len(verts)
        verts.append(tuple(p1))
        for i in range(segments):
            j = (i + 1) % segments
            faces.append((ci, segments + i, segments + j))
    md.add(verts, faces, mat, smooth)


def add_torus(md, center, major, minor, seg_major, seg_minor, mat, *,
              rotation=None, smooth=True):
    c = Vector(center)
    verts = []
    for i in range(seg_major):
        a = TAU * i / seg_major
        ca, sa = math.cos(a), math.sin(a)
        for j in range(seg_minor):
            b = TAU * j / seg_minor
            r = major + minor * math.cos(b)
            p = Vector((r * ca, r * sa, minor * math.sin(b)))
            if rotation is not None:
                p = rotation @ p
            verts.append(tuple(c + p))
    faces = []
    for i in range(seg_major):
        i2 = (i + 1) % seg_major
        for j in range(seg_minor):
            j2 = (j + 1) % seg_minor
            faces.append((i * seg_minor + j, i2 * seg_minor + j,
                          i2 * seg_minor + j2, i * seg_minor + j2))
    md.add(verts, faces, mat, smooth)


def add_tube(md, points, radius, sides, mat, *, radii=None, cap0=True,
             cap1=True, smooth=True):
    pts = [Vector(p) for p in points]
    if len(pts) < 2:
        return
    verts = []
    for i, p in enumerate(pts):
        if i == 0:
            tangent = (pts[1] - pts[0]).normalized()
        elif i == len(pts) - 1:
            tangent = (pts[-1] - pts[-2]).normalized()
        else:
            tangent = (pts[i + 1] - pts[i - 1]).normalized()
        ref = Z if abs(tangent.dot(Z)) < 0.92 else Vector((1.0, 0.0, 0.0))
        u = tangent.cross(ref).normalized()
        v = tangent.cross(u).normalized()
        r = radius if radii is None else radii[i]
        for k in range(sides):
            a = TAU * k / sides
            verts.append(tuple(p + u * (r * math.cos(a)) +
                               v * (r * math.sin(a))))
    faces = []
    for i in range(len(pts) - 1):
        for k in range(sides):
            k2 = (k + 1) % sides
            faces.append((i * sides + k, i * sides + k2,
                          (i + 1) * sides + k2, (i + 1) * sides + k))
    if cap0:
        ci = len(verts)
        verts.append(tuple(pts[0]))
        for k in range(sides):
            k2 = (k + 1) % sides
            faces.append((ci, k2, k))
    if cap1:
        ci = len(verts)
        verts.append(tuple(pts[-1]))
        base = (len(pts) - 1) * sides
        for k in range(sides):
            k2 = (k + 1) % sides
            faces.append((ci, base + k, base + k2))
    md.add(verts, faces, mat, smooth)


def box_geometry(center, dims, rotation=None, bevel=0.0, bevel_segments=1):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for vert in bm.verts:
        vert.co = Vector((vert.co.x * dims[0],
                          vert.co.y * dims[1],
                          vert.co.z * dims[2]))
    if bevel > 0.0:
        offset = min(bevel, min(dims) * 0.30)
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=offset,
                        offset_type="OFFSET", segments=bevel_segments,
                        profile=0.5, affect="EDGES", clamp_overlap=True)
    mat = Matrix.Translation(Vector(center))
    if rotation is not None:
        mat = mat @ rotation.to_4x4()
    bm.transform(mat)
    bm.verts.index_update()
    verts = [vert.co.copy() for vert in bm.verts]
    faces = [tuple(vert.index for vert in face.verts) for face in bm.faces]
    bm.free()
    return verts, faces


def add_box(md, center, dims, mat, *, rotation=None, bevel=0.003,
            bevel_segments=1, smooth=True):
    verts, faces = box_geometry(center, dims, rotation, bevel,
                                bevel_segments)
    md.add(verts, faces, mat, smooth)


# ---------------------------------------------------------------------------
# materials
# ---------------------------------------------------------------------------

def srgb_to_linear(c):
    c = c / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def srgb_rgba(rgb):
    return tuple(srgb_to_linear(c) for c in rgb) + (1.0,)


def make_materials(variant):
    mats = []
    for role in MAT_ROLES:
        rgb = PALETTES[variant][role]
        metal, rough, emit = MAT_PROPS[role]
        name = f"dalek_{variant}_{role}"
        mat = bpy.data.materials.new(name)
        mat.use_nodes = True
        bsdf = mat.node_tree.nodes.get("Principled BSDF")
        color = srgb_rgba(rgb)
        bsdf.inputs["Base Color"].default_value = color
        bsdf.inputs["Metallic"].default_value = metal
        bsdf.inputs["Roughness"].default_value = rough
        if emit > 0.0:
            emission = bsdf.inputs.get("Emission Color") or \
                bsdf.inputs.get("Emission")
            if emission is not None:
                emission.default_value = color
            strength = bsdf.inputs.get("Emission Strength")
            if strength is not None:
                strength.default_value = emit
        mat.diffuse_color = color
        mats.append(mat)
    return mats


# ---------------------------------------------------------------------------
# body
# ---------------------------------------------------------------------------

def build_body(md, st):
    g = st["girth"]
    sg = st["shoulder_girth"]
    heavy = st["heavy_armor"]

    # ---- base plinth ------------------------------------------------------
    plinth_h = 0.062 if heavy else 0.044
    plinth_r = (0.522 if heavy else 0.500) * g
    add_lathe(md, [
        (plinth_r * 0.965, 0.0),
        (plinth_r, 0.012),
        (plinth_r, plinth_h * 0.62),
        (plinth_r * 0.952, plinth_h),
        (SKIRT_R0 * g, plinth_h + 0.006),
    ], 64, "dark", close_bottom=True)

    accent_z = plinth_h * 0.58
    add_lathe(md, [
        (plinth_r * 0.999, accent_z),
        (plinth_r * 1.005, accent_z + 0.005),
        (plinth_r * 0.999, accent_z + 0.010),
    ], 64, "body_light")

    bolt_count = 16 if heavy else 12
    bolt_z = plinth_h * 0.44
    for i in range(bolt_count):
        a = TAU * i / bolt_count
        p = (math.cos(a) * plinth_r * 0.990, math.sin(a) * plinth_r * 0.990,
             bolt_z)
        add_sphere(md, p, 0.009, 8, 3, "dark")

    # ---- dark skirt core --------------------------------------------------
    add_lathe(md, [
        (SKIRT_R0 * g, SKIRT_Y0),
        (0.445 * g, 0.20),
        (0.415 * g, 0.38),
        (0.382 * g, 0.56),
        (0.350 * g, 0.72),
        (SKIRT_R1 * g, SKIRT_Y1),
    ], 64, "dark")

    # ---- four raised armour bands with bright top trims -------------------
    bands = ((0.062, 0.220), (0.242, 0.400),
             (0.422, 0.580), (0.602, 0.842))
    for (y0, y1) in bands:
        mid = (y0 + y1) * 0.5
        r0 = skirt_radius(y0)
        r1 = skirt_radius(y1)
        add_lathe(md, [
            ((r0 - 0.003) * g, y0),
            ((skirt_radius(y0 + 0.014) + 0.010) * g, y0 + 0.014),
            ((skirt_radius(mid) + 0.012) * g, mid),
            ((skirt_radius(y1 - 0.014) + 0.010) * g, y1 - 0.014),
            ((r1 - 0.003) * g, y1),
        ], 64, "body")
        trim_y = y1 - 0.014
        trim_r = (skirt_radius(trim_y) + 0.0115) * g
        add_lathe(md, [
            (trim_r, trim_y),
            (trim_r + 0.0015 * g, y1),
        ], 64, "body_light")

    # ---- rows of skirt hemispheres ---------------------------------------
    hemi_radius = (0.052 if heavy else 0.047) * g
    for row, y in enumerate(st["hemisphere_rows"]):
        count = st["hemisphere_count"]
        offset = 0.0 if row % 2 == 0 else math.pi / count
        radius = skirt_radius(y) * g + 0.014
        for i in range(count):
            a = TAU * i / count + offset
            color = "body_light" if (i + row) % 2 == 0 else "body"
            add_sphere(md, (math.cos(a) * radius, math.sin(a) * radius, y),
                       hemi_radius, 12, 6, color)

    # ---- shoulder section -------------------------------------------------
    add_lathe(md, [(r * sg, y) for (r, y) in SHOULDER_PROFILE], 64,
              "shoulder")
    add_lathe(md, [
        (0.360 * sg, 0.898),
        (0.372 * sg, 0.910),
        (0.374 * sg, 0.928),
        (0.356 * sg, 0.938),
    ], 64, "shoulder_dark")
    add_lathe(md, [
        (0.170 * sg, 1.148),
        (0.183 * sg, 1.156),
        (0.190 * sg, 1.168),
        (0.174 * sg, 1.178),
    ], 64, "shoulder_dark")

    # vertical slats with inset plates and rivets
    y = 1.022
    radius = profile_radius(SHOULDER_PROFILE, y) * sg
    tilt = -0.46
    for i in range(st["slat_count"]):
        a = TAU * i / st["slat_count"]
        rot = basis_rtu(a, tilt)
        radial = Vector((math.cos(a), math.sin(a), 0.0))
        center = radial * (radius + 0.012) + Z * y
        add_box(md, center, (0.047, 0.032, 0.190), "shoulder_dark",
                rotation=rot, bevel=0.004, bevel_segments=2)
        add_box(md, center + rot @ Vector((0.0, 0.017, 0.0)),
                (0.026, 0.006, 0.148), "body_light", rotation=rot,
                bevel=0.0015, bevel_segments=1)
        for side in (-1.0, 1.0):
            add_sphere(md, center + rot @ Vector((0.0, 0.021,
                                                  side * 0.072)),
                       0.0075, 6, 3, "dark")

    # shoulder indicator lamps
    for i in range(4):
        a = TAU * i / 4.0 + 0.4
        radial = Vector((math.cos(a), math.sin(a), 0.0))
        ly = 0.997
        lr = profile_radius(SHOULDER_PROFILE, ly) * sg + 0.006
        base = radial * lr + Z * ly
        add_cone_between(md, base - radial * 0.006, base + radial * 0.014,
                         0.026, 0.026, 10, "dark")
        add_sphere(md, base + radial * 0.016, 0.016, 10, 5, "eye")

    # ---- open neck cage ---------------------------------------------------
    add_cone_between(md, (0.0, 0.0, 1.152), (0.0, 0.0, 1.300),
                     0.118 * sg, 0.098 * sg, 32, "dark", cap0=False,
                     cap1=False)
    for i in range(10):
        a = TAU * i / 10.0
        rot = basis_rtu(a)
        radial = Vector((math.cos(a), math.sin(a), 0.0))
        center = radial * (0.108 * sg) + Z * 1.228
        add_box(md, center, (0.012, 0.020, 0.124), "shoulder_dark",
                rotation=rot, bevel=0.002, bevel_segments=1)
    for z in (1.184, 1.268):
        add_lathe(md, [
            (0.116 * sg, z - 0.007),
            (0.128 * sg, z - 0.002),
            (0.128 * sg, z + 0.002),
            (0.116 * sg, z + 0.007),
        ], 32, "shoulder_dark")

    # ---- collar and dome rim ---------------------------------------------
    add_lathe(md, [
        (0.144 * sg, 1.282),
        (0.160 * sg, 1.289),
        (0.162 * sg, 1.298),
        (0.148 * sg, 1.306),
    ], 48, "shoulder_dark")
    add_lathe(md, [
        (0.188, 1.298),
        (0.203, 1.305),
        (0.207, 1.313),
        (0.196, 1.322),
    ], 48, "dark")

    if heavy:
        add_heavy_armor(md, st)
    if st["sentinel_shield"]:
        add_sentinel_shield(md, st)


def add_heavy_armor(md, st):
    g = st["girth"]
    sg = st["shoulder_girth"]

    # eight thick skirt plates
    for i in range(8):
        a = TAU * i / 8.0 + math.pi / 8.0
        rot = basis_rtu(a, -0.18)
        radial = Vector((math.cos(a), math.sin(a), 0.0))
        y = 0.36
        radius = skirt_radius(y) * g + 0.020
        center = radial * radius + Z * y
        add_box(md, center, (0.192, 0.040, 0.340), "shoulder_dark",
                rotation=rot, bevel=0.005, bevel_segments=2)
        add_box(md, center + rot @ Vector((0.0, 0.024, 0.142)),
                (0.202, 0.050, 0.042), "body_light", rotation=rot,
                bevel=0.002, bevel_segments=1)
        for side in (-1.0, 1.0):
            add_sphere(md, center + rot @ Vector((0.0, 0.030,
                                                  side * 0.120)),
                       0.008, 6, 3, "body_light")

    # eight armoured pods around the lower shoulder
    for i in range(8):
        a = TAU * i / 8.0 + math.pi / 8.0
        rot = basis_rtu(a, -0.40)
        radial = Vector((math.cos(a), math.sin(a), 0.0))
        y = 0.972
        radius = profile_radius(SHOULDER_PROFILE, y) * sg + 0.018
        center = radial * radius + Z * y
        add_box(md, center, (0.148, 0.046, 0.148), "shoulder_dark",
                rotation=rot, bevel=0.004, bevel_segments=2)
        add_box(md, center + rot @ Vector((0.0, 0.026, 0.064)),
                (0.156, 0.052, 0.030), "body_light", rotation=rot,
                bevel=0.002, bevel_segments=1)
        add_sphere(md, center + rot @ Vector((0.0, 0.034, 0.0)),
                   0.009, 6, 3, "body_light")

    # heavier lip around the foot
    plinth_r = 0.522 * g
    add_lathe(md, [
        (plinth_r * 1.002, 0.024),
        (plinth_r * 1.018, 0.032),
        (plinth_r * 1.018, 0.050),
        (plinth_r * 0.990, 0.058),
    ], 64, "body_light")


def add_sentinel_shield(md, st):
    g = st["girth"]
    sg = st["shoulder_girth"]

    # reinforced lower-front skirt plate
    y = 0.48
    radius = skirt_radius(y) * g + 0.030
    rot = Matrix.Rotation(-0.10, 3, "X")
    center = Vector((0.0, -radius, y))
    add_box(md, center, (0.300, 0.055, 0.340), "shoulder_dark",
            rotation=rot, bevel=0.006, bevel_segments=2)
    add_box(md, center + rot @ Vector((0.0, -0.005, 0.150)),
            (0.310, 0.062, 0.035), "body_light", rotation=rot,
            bevel=0.002, bevel_segments=1)
    for side in (-1.0, 1.0):
        add_sphere(md, center + rot @ Vector((side * 0.100, -0.030, 0.100)),
                   0.008, 6, 3, "body_light")

    # extra bevelled armour across the front of the shoulder
    for i, a in enumerate((-0.34, 0.0, 0.34)):
        c, s = math.cos(a), math.sin(a)
        radial = Vector((s, -c, 0.0))
        tangent = Vector((c, s, 0.0))
        rot = Matrix((
            (tangent.x, radial.x, 0.0),
            (tangent.y, radial.y, 0.0),
            (0.0, 0.0, 1.0),
        )) @ Matrix.Rotation(-0.36, 3, "X")
        y = 1.000
        radius = profile_radius(SHOULDER_PROFILE, y) * sg + 0.026
        center = radial * radius + Z * y
        size = ((0.190, 0.055, 0.260) if i == 1
                else (0.150, 0.050, 0.240))
        add_box(md, center, size, "shoulder_dark", rotation=rot,
                bevel=0.005, bevel_segments=2)
        add_box(md, center + rot @ Vector((0.0, 0.030, 0.130)),
                (size[0] + 0.010, 0.062, 0.035), "body_light",
                rotation=rot, bevel=0.002, bevel_segments=1)

    # shield projector pods either side of the chest
    for side in (-1.0, 1.0):
        a = side * 0.62
        radial = Vector((math.sin(a), -math.cos(a), 0.0))
        y = 1.020
        radius = profile_radius(SHOULDER_PROFILE, y) * sg + 0.020
        base = radial * radius + Z * y
        add_cone_between(md, base, base + radial * 0.055, 0.040, 0.040,
                         12, "dark")
        add_cone_between(md, base + radial * 0.050,
                         base + radial * 0.064, 0.030, 0.030, 12,
                         "shoulder_dark")
        add_sphere(md, base + radial * 0.070, 0.018, 10, 5, "eye")

    # emissive projector arc and central emitter below the eye
    for i in range(-3, 4):
        a = i * 0.20
        radial = Vector((math.sin(a), -math.cos(a), 0.0))
        y = 1.075
        radius = profile_radius(SHOULDER_PROFILE, y) * sg + 0.014
        add_sphere(md, radial * radius + Z * y, 0.013, 8, 4, "eye")
    y = 1.100
    radial = Vector((0.0, -1.0, 0.0))
    radius = profile_radius(SHOULDER_PROFILE, y) * sg + 0.012
    base = radial * radius + Z * y
    add_cone_between(md, base, base + radial * 0.035, 0.045, 0.045, 12,
                     "dark")
    add_sphere(md, base + radial * 0.042, 0.026, 12, 6, "eye")


# ---------------------------------------------------------------------------
# dome
# ---------------------------------------------------------------------------

def build_dome(md, st):
    radius = 0.205 * st["dome_scale"]
    # 1.355 in src/models.rs; lifted 8 mm so even the smaller Recon/Marksman
    # domes land inside the requested 1.55..1.58 body+dome height band.
    center = Vector((0.0, 0.0, 1.363))

    add_sphere(md, center, radius, 48, 18, "shoulder", phi0=0.0,
               phi1=1.82)

    # latitude panel seams
    for phi in (0.58, 0.98, 1.38):
        add_sphere_patch(md, center, radius + 0.0018, phi - 0.014,
                         phi + 0.014, 0.0, TAU, 64, 1, "dark")
    # meridian seams
    for i in range(6):
        theta = TAU * i / 6.0 + 0.18
        add_sphere_patch(md, center, radius + 0.0022, 0.22, 1.54,
                         theta - 0.012, theta + 0.012, 1, 10, "dark")

    # four lamps around the dome
    for i, a in enumerate((0.35, 2.35, 3.85, 5.45)):
        phi = 0.88
        normal = Vector((math.sin(phi) * math.cos(a),
                         -math.sin(phi) * math.sin(a),
                         math.cos(phi))).normalized()
        base = center + normal * (radius - 0.001)
        add_cone_between(md, base - normal * 0.004, base + normal * 0.010,
                         0.018, 0.018, 10, "dark")
        add_sphere(md, base + normal * 0.012, 0.010, 8, 4, "eye")

    # rivets around the lower dome
    for i in range(24):
        a = TAU * i / 24.0
        phi = 1.66
        p = center + Vector((radius * math.sin(phi) * math.cos(a),
                             radius * math.sin(phi) * math.sin(a),
                             radius * math.cos(phi)))
        add_sphere(md, p, 0.0062, 8, 3, "body_light")

    if st["recon_antenna"]:
        add_recon_antenna(md)


def add_recon_antenna(md):
    base = Vector((-0.075, 0.030, 1.480))
    top = Vector((-0.095, 0.060, 1.740))
    add_cone_between(md, base, top, 0.007, 0.004, 8, "dark", cap0=False)
    add_lathe(md, [
        (0.010, 0.0),
        (0.013, 0.004),
        (0.010, 0.008),
    ], 10, "shoulder_dark", center=top)
    add_sphere(md, top, 0.020, 12, 6, "shoulder_dark")
    add_sphere(md, top + Vector((0.0, -0.020, 0.006)), 0.011, 8, 4, "eye")
    add_cone_between(md, top, top + Vector((0.060, -0.012, 0.040)),
                     0.0025, 0.0012, 4, "dark", cap0=False, cap1=False)
    add_cone_between(md, top, top + Vector((-0.055, 0.020, 0.030)),
                     0.0020, 0.0010, 4, "dark", cap0=False, cap1=False)


# ---------------------------------------------------------------------------
# eyestalk
# ---------------------------------------------------------------------------

def build_eyestalk(md, st):
    pivot = Vector((0.0, -0.070, 1.400))
    attach = Vector((0.0, -0.145, 1.402))
    add_cone_between(md, pivot, attach, 0.021, 0.026, 12, "dark")

    local = MeshData()
    add_sphere(local, (0.0, 0.0, 0.0), 0.032, 12, 6, "dark")
    add_cone_between(local, (0.0, 0.0, 0.004), (0.0, 0.0, 0.092),
                     0.018, 0.014, 10, "dark")
    for z in (0.034, 0.064):
        add_lathe(local, [
            (0.019, z),
            (0.023, z + 0.004),
            (0.023, z + 0.008),
            (0.019, z + 0.012),
        ], 10, "shoulder_dark")
    add_sphere(local, (0.0, 0.0, 0.096), 0.027, 12, 6, "dark")

    add_lathe(local, [
        (0.028, 0.104),
        (0.044, 0.112),
        (0.054, 0.122),
        (0.060, 0.132),
        (0.061, 0.140),
        (0.057, 0.146),
    ], 20, "dark")
    add_lathe(local, [
        (0.061, 0.138),
        (0.067, 0.142),
        (0.067, 0.149),
        (0.059, 0.152),
    ], 20, "shoulder_dark")
    add_sphere(local, (0.0, 0.0, 0.139), 0.046, 20, 8, "eye",
               phi0=0.0, phi1=1.48)
    add_sphere(local, (-0.012, 0.010, 0.178), 0.006, 6, 3, "body_light")
    for i in range(6):
        a = TAU * i / 6.0
        p = Vector((math.cos(a) * 0.059, math.sin(a) * 0.059, 0.0))
        add_cone_between(local, p + Vector((0.0, 0.0, 0.145)),
                         p + Vector((0.0, 0.0, 0.153)),
                         0.0055, 0.0055, 6, "dark")

    direction = Vector((0.0, -1.0, 0.16)).normalized()
    rotation = Z.rotation_difference(direction).to_matrix().to_4x4()
    matrix = Matrix.Translation(attach) @ rotation
    md.extend(local, matrix)


# ---------------------------------------------------------------------------
# arms
# ---------------------------------------------------------------------------

def arm_socket(st, side):
    return gp(side * 0.245 * st["girth"], 1.020, 0.110)


def build_arm_plunger(md, st):
    g = st["girth"]
    p0 = arm_socket(st, -1.0)
    l1 = gp(-0.312 * g, 0.958, 0.305)
    l2 = gp(-0.330 * g, 0.932, 0.435)
    cup_end = gp(-0.360 * g, 0.902, 0.595)

    add_sphere(md, p0, 0.042, 12, 6, "dark")
    add_cone_between(md, p0, l1, 0.027, 0.022, 12, "dark")
    add_sphere(md, l1, 0.034, 12, 6, "dark")
    add_cone_between(md, l1, l2, 0.021, 0.018, 12, "dark")

    direction = (l1 - p0).normalized()
    for t in (0.30, 0.58):
        c = p0.lerp(l1, t)
        add_cone_between(md, c, c + direction * 0.012, 0.030, 0.030, 10,
                         "shoulder_dark")
    collar_dir = (l2 - l1).normalized()
    add_cone_between(md, l2 - collar_dir * 0.012,
                     l2 + collar_dir * 0.006, 0.025, 0.025, 10,
                     "shoulder_dark")

    local = MeshData()
    add_lathe(local, [
        (0.020, 0.000),
        (0.030, 0.012),
        (0.046, 0.035),
        (0.070, 0.075),
        (0.092, 0.118),
        (0.102, 0.140),
        (0.096, 0.148),
        (0.086, 0.140),
        (0.060, 0.100),
        (0.034, 0.062),
        (0.022, 0.035),
    ], 20, "dark")
    add_lathe(local, [
        (0.093, 0.132),
        (0.103, 0.140),
        (0.096, 0.148),
    ], 20, "shoulder_dark")
    for i in range(4):
        a = TAU * i / 4.0 + 0.4
        add_sphere(local, (math.cos(a) * 0.090, math.sin(a) * 0.090,
                           0.120), 0.006, 6, 3, "body_light")
    cup_dir = (cup_end - l2).normalized()
    rotation = Z.rotation_difference(cup_dir).to_matrix().to_4x4()
    md.extend(local, Matrix.Translation(l2) @ rotation)


def build_arm_gun(md, st):
    g = st["girth"]
    p0 = arm_socket(st, 1.0)
    r1 = gp(0.292 * g, 1.068, 0.320)
    r2 = gp(0.310, 1.060, 0.470)
    direction = (r2 - r1).normalized()
    right = direction.cross(Z).normalized()
    up = direction.cross(right).normalized()

    def at(t):
        return r1.lerp(r2, t)

    add_sphere(md, p0, 0.044, 12, 6, "dark")
    add_cone_between(md, p0, r1, 0.030, 0.025, 12, "dark")
    add_sphere(md, r1, 0.036, 12, 6, "dark")
    upper_dir = (r1 - p0).normalized()
    for t in (0.30, 0.58):
        c = p0.lerp(r1, t)
        add_cone_between(md, c, c + upper_dir * 0.012, 0.033, 0.033, 10,
                         "shoulder_dark")

    if st["twin_cannon"]:
        add_cone_between(md, at(0.10), at(0.58), 0.054, 0.046, 16, "gun")
        add_cone_between(md, at(0.28), at(0.46), 0.055, 0.055, 16, "dark")
        for side in (-1.0, 1.0):
            offset = right * (side * 0.036)
            add_cone_between(md, at(0.54) + offset, at(0.975) + offset,
                             0.020, 0.017, 10, "gun")
            for t in (0.62, 0.76, 0.90):
                add_cone_between(md, at(t) + offset,
                                 at(t + 0.035) + offset,
                                 0.024, 0.024, 10, "dark")
            add_cone_between(md, at(0.935) + offset,
                             at(0.995) + offset, 0.027, 0.027, 10,
                             "shoulder_dark")
            add_sphere(md, at(0.988) + offset, 0.017, 8, 4, "eye")
        add_box(md, at(0.78), (0.028, 0.088, 0.032), "dark",
                rotation=arm_box_frame(direction, right, up),
                bevel=0.002, bevel_segments=1)
        add_sphere(md, at(1.005), 0.021, 10, 5, "eye")
    elif st["long_barrel"]:
        add_cone_between(md, at(0.18), at(0.52), 0.036, 0.028, 14, "dark")
        for (t, r) in ((0.32, 0.040), (0.44, 0.036)):
            add_cone_between(md, at(t), at(t + 0.050), r, r, 12, "gun")
        add_cone_between(md, at(0.52), at(1.34), 0.018, 0.013, 14, "gun")
        for t in (0.62, 0.80, 0.98, 1.16):
            add_cone_between(md, at(t), at(t + 0.030), 0.024, 0.024, 10,
                             "dark")
        add_cone_between(md, at(1.30), at(1.36), 0.026, 0.026, 12,
                         "shoulder_dark")
        add_sphere(md, at(1.355), 0.019, 10, 5, "eye")
        add_box(md, at(0.86) + Vector((0.0, 0.0, 0.050)),
                (0.020, 0.020, 0.210), "dark",
                rotation=arm_box_frame(direction, right, up),
                bevel=0.0015, bevel_segments=1)
        add_cone_between(md, at(0.76) + Vector((0.0, 0.0, 0.050)),
                         at(1.02) + Vector((0.0, 0.0, 0.050)),
                         0.013, 0.011, 10, "gun")
        add_sphere(md, at(0.96) + Vector((0.0, 0.0, 0.064)),
                   0.014, 8, 4, "eye")
    else:
        add_cone_between(md, at(0.18), at(0.56), 0.042, 0.034, 16, "dark")
        for (t, r) in ((0.34, 0.045), (0.48, 0.042), (0.58, 0.038)):
            add_cone_between(md, at(t), at(t + 0.050), r, r, 14, "gun")
        add_cone_between(md, at(0.56), at(0.965), 0.021, 0.018, 14, "gun")
        for t in (0.62, 0.74, 0.86):
            add_cone_between(md, at(t), at(t + 0.032), 0.028, 0.028, 12,
                             "dark")
        add_cone_between(md, at(0.89), at(0.995), 0.029, 0.029, 14,
                         "shoulder_dark")
        add_sphere(md, at(0.995), 0.023, 10, 5, "eye")

    for t in (0.22, 0.44):
        c = at(t) + right * 0.040
        add_cone_between(md, c, c + right * 0.010, 0.0075, 0.0075, 8,
                         "body_light")


def arm_box_frame(direction, right, up):
    """Frame whose local Z follows the barrel axis."""
    return Matrix((
        (right.x, up.x, direction.x),
        (right.y, up.y, direction.y),
        (right.z, up.z, direction.z),
    ))


# ---------------------------------------------------------------------------
# part assembly, export and verification
# ---------------------------------------------------------------------------

PART_ORDER = ("body", "dome", "eyestalk", "arm_gun", "arm_plunger")


def create_part_object(name, md, materials):
    me = bpy.data.meshes.new(name)
    me.from_pydata(md.verts, [], md.faces)
    removed = me.validate(verbose=False)
    if removed or len(me.polygons) != len(md.faces):
        raise RuntimeError(f"{name}: mesh validation changed face count "
                           f"{len(md.faces)} -> {len(me.polygons)}")
    for mat in materials:
        me.materials.append(mat)
    for poly, mi, smooth in zip(me.polygons, md.mats, md.smooth):
        poly.material_index = mi
        poly.use_smooth = smooth
    me.update()

    obj = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)

    mod = obj.modifiers.new("edge_split", "EDGE_SPLIT")
    mod.use_edge_angle = True
    mod.split_angle = D(40.0)
    mod.use_edge_sharp = True
    bpy.ops.object.modifier_apply(modifier=mod.name)

    mod = obj.modifiers.new("triangulate", "TRIANGULATE")
    mod.quad_method = "BEAUTY"
    mod.ngon_method = "BEAUTY"
    bpy.ops.object.modifier_apply(modifier=mod.name)

    obj.location = (0.0, 0.0, 0.0)
    obj.rotation_euler = (0.0, 0.0, 0.0)
    obj.scale = (1.0, 1.0, 1.0)
    obj.select_set(False)
    return obj


def game_bbox_obj(obj):
    xs = [v.co.x for v in obj.data.vertices]
    ys = [v.co.z for v in obj.data.vertices]
    zs = [-v.co.y for v in obj.data.vertices]
    return (min(xs), max(xs), min(ys), max(ys), min(zs), max(zs))


def game_bbox_mesh(md):
    xs = [v[0] for v in md.verts]
    ys = [v[2] for v in md.verts]
    zs = [-v[1] for v in md.verts]
    return (min(xs), max(xs), min(ys), max(ys), min(zs), max(zs))


def pivot_for(variant, part):
    st = STYLES[variant]
    g = st["girth"]
    if part == "body":
        return (0.0, 0.0, 0.0)
    if part == "dome":
        return (0.0, 1.300, 0.0)
    if part == "eyestalk":
        return (0.0, 1.400, 0.070)
    if part == "arm_gun":
        return (-0.245 * g, 1.020, 0.110)
    if part == "arm_plunger":
        return (0.245 * g, 1.020, 0.110)
    raise KeyError(part)


def obj_object_names(path):
    names = []
    with open(path) as f:
        for line in f:
            if line.startswith("o "):
                names.append(line.split(maxsplit=1)[1].strip())
    return names


def parse_obj(path):
    positions = []
    objects = OrderedDict()
    current = None
    current_mat = None
    with open(path) as f:
        for line in f:
            if line.startswith("o "):
                current = line.split(maxsplit=1)[1].strip()
                objects[current] = {
                    "vert_start": len(positions),
                    "tris": 0,
                    "mats": set(),
                }
            elif line.startswith("v "):
                positions.append(tuple(float(x) for x in line.split()[1:4]))
            elif line.startswith("usemtl "):
                current_mat = line.split(maxsplit=1)[1].strip()
                if current is not None:
                    objects[current]["mats"].add(current_mat)
            elif line.startswith("f "):
                if current is None:
                    continue
                corners = line.split()[1:]
                objects[current]["tris"] += max(0, len(corners) - 2)
    for i, (name, data) in enumerate(objects.items()):
        start = data["vert_start"]
        end = (list(objects.values())[i + 1]["vert_start"]
               if i + 1 < len(objects) else len(positions))
        pts = positions[start:end]
        data["verts"] = len(pts)
        data["points"] = pts
        data["bbox"] = (
            (min(p[0] for p in pts), max(p[0] for p in pts),
             min(p[1] for p in pts), max(p[1] for p in pts),
             min(p[2] for p in pts), max(p[2] for p in pts))
            if pts else (0.0,) * 6
        )
    all_min = [min(p[i] for p in positions) for i in range(3)]
    all_max = [max(p[i] for p in positions) for i in range(3)]
    return {
        "positions": positions,
        "objects": objects,
        "bbox_min": all_min,
        "bbox_max": all_max,
    }


def pivot_ok(bbox, pivot, margin=0.05):
    return all(bbox[i * 2] - margin <= pivot[i] <= bbox[i * 2 + 1] + margin
               for i in range(3))


def write_mtl(path, variant, title):
    lines = [
        f"# {title} - canonical palette for Red Dwarf Daleks",
        "# Kd values are the sRGB palette bytes / 255; no textures are used.",
        "",
    ]
    for role in MAT_ROLES:
        rgb = PALETTES[variant][role]
        metal, rough, emit = MAT_PROPS[role]
        r, g, b = [c / 255.0 for c in rgb]
        lines.append(f"newmtl dalek_{variant}_{role}")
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


def export_model(parts, variant):
    stem = f"dalek_{variant}_hd"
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
    write_mtl(out_mtl, variant, stem.replace("_", " ").upper())
    return stem, out_obj, out_mtl


REPORT_LINES = []
SUMMARY_LINES = []


def write_report():
    path = os.path.join(PREVIEW_DIR, "parts_report.txt")
    with open(path, "w") as f:
        f.write("\n".join(REPORT_LINES + SUMMARY_LINES) + "\n")


def verify_export(stem, variant, out_obj, out_mtl):
    stats = parse_obj(out_obj)
    names = list(stats["objects"].keys())
    expected = list(PART_ORDER)
    if names != expected:
        raise RuntimeError(f"{stem}: objects {names} != {expected}")
    if any(n.endswith(tuple(f".{i:03d}" for i in range(1, 10)))
           for n in names):
        raise RuntimeError(f"{stem}: export has .001 style suffixes: {names}")

    with open(out_mtl) as f:
        mtl_names = [line.split(maxsplit=1)[1].strip()
                     for line in f if line.startswith("newmtl ")]
    expected_mtl = [f"dalek_{variant}_{role}" for role in MAT_ROLES]
    if mtl_names != expected_mtl:
        raise RuntimeError(f"{stem}: MTL names {mtl_names} != {expected_mtl}")
    used = set()
    for data in stats["objects"].values():
        used.update(data["mats"])
    if not used.issubset(set(expected_mtl)):
        raise RuntimeError(f"{stem}: unexpected OBJ materials {used}")

    lines = [
        f"=== {stem} ===",
        f"{'part':<13} {'tris':>7} {'verts':>7}  "
        f"{'bbox game x/y/z (min..max)':<61} {'pivot':<25} ok",
    ]
    total_tris = 0
    total_verts = 0
    whole = [float("inf"), float("-inf")] * 3
    failed = []
    for name in PART_ORDER:
        data = stats["objects"][name]
        bb = data["bbox"]
        tris = data["tris"]
        verts = data["verts"]
        total_tris += tris
        total_verts += verts
        for axis in range(3):
            whole[axis * 2] = min(whole[axis * 2], bb[axis * 2])
            whole[axis * 2 + 1] = max(whole[axis * 2 + 1],
                                      bb[axis * 2 + 1])
        pivot = pivot_for(variant, name)
        ok = pivot_ok(bb, pivot)
        if not ok:
            failed.append(name)
        if verts >= 65536:
            raise RuntimeError(f"{stem}/{name}: {verts} verts exceeds u16")
        lines.append(
            f"{name:<13} {tris:>7} {verts:>7}  "
            f"x {bb[0]:+.3f}..{bb[1]:+.3f}  "
            f"y {bb[2]:+.3f}..{bb[3]:+.3f}  "
            f"z {bb[4]:+.3f}..{bb[5]:+.3f}  "
            f"({pivot[0]:+.3f},{pivot[1]:+.3f},{pivot[2]:+.3f})  "
            f"{'ok' if ok else 'FAIL'}")
    mn, mx = stats["bbox_min"], stats["bbox_max"]
    lines.append(f"parts: {len(PART_ORDER)}  tris: {total_tris}  "
                 f"verts: {total_verts}")
    lines.append(f"bbox x {mn[0]:+.4f}..{mx[0]:+.4f}  "
                 f"y {mn[1]:+.4f}..{mx[1]:+.4f}  "
                 f"z {mn[2]:+.4f}..{mx[2]:+.4f}")
    lines.append(f"pivot check: {'PASS' if not failed else 'FAIL ' + ','.join(failed)}")
    lines.append("")

    for line in lines:
        print(line)
    REPORT_LINES.extend(lines)
    write_report()

    if failed:
        raise RuntimeError(f"{stem}: pivot outside bbox: {failed}")
    # The Recon antenna lives on the dome part, so measure the dome shell
    # itself (below 1.60) for the body+dome silhouette height.
    dome_points = stats["objects"]["dome"]["points"]
    dome_shell_top = max((p[1] for p in dome_points if p[1] < 1.60),
                         default=0.0)
    body_top = max(stats["objects"]["body"]["bbox"][3], dome_shell_top)
    if not (1.52 <= body_top <= 1.59):
        raise RuntimeError(f"{stem}: body+dome top {body_top:.3f} "
                           "outside 1.52..1.59")
    if mx[1] > 1.90 + 1e-6:
        raise RuntimeError(f"{stem}: max height {mx[1]:.3f} > 1.90")
    if abs(mn[1]) > 1e-5:
        raise RuntimeError(f"{stem}: min y is {mn[1]:.6f}, expected 0")
    center_x = (mn[0] + mx[0]) * 0.5
    if abs(center_x) > 0.03:
        raise RuntimeError(f"{stem}: bbox not centred in X ({center_x:+.4f})")
    if not (20000 <= total_tris <= 45000):
        raise RuntimeError(f"{stem}: {total_tris} tris outside 20k..45k")
    return total_tris, total_verts, (mn, mx)


# ---------------------------------------------------------------------------
# fast Workbench previews
# ---------------------------------------------------------------------------

def look_at(obj, target):
    direction = Vector(target) - obj.location
    obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()


def setup_preview():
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
    shading.color_type = "MATERIAL"
    shading.show_shadows = True
    shading.show_cavity = True
    shading.cavity_type = "BOTH"
    shading.background_type = "VIEWPORT"
    shading.background_color = (0.018, 0.022, 0.030)
    scene.display.render_aa = "8"

    cam_data = bpy.data.cameras.new("dalek_preview_camera")
    cam_data.lens = 60.0
    cam = bpy.data.objects.new("dalek_preview_camera", cam_data)
    scene.collection.objects.link(cam)
    cam.location = (1.65, -3.05, 1.55)
    look_at(cam, (0.0, 0.0, 0.82))
    scene.camera = cam
    return cam


def render_preview(stem):
    try:
        setup_preview()
        bpy.context.scene.render.filepath = os.path.join(PREVIEW_DIR,
                                                         stem + "_hero")
        bpy.ops.render.render(write_still=True)
        print(f"preview: {bpy.context.scene.render.filepath}.png")
    except Exception as exc:  # previews are optional
        print(f"preview skipped for {stem}: {exc}")


# ---------------------------------------------------------------------------
# main
# ---------------------------------------------------------------------------

def main():
    no_render = os.environ.get("DALEKS_NO_RENDER") == "1"
    want_preview = (not no_render and
                    os.environ.get("DALEKS_PREVIEW", "1") != "0")
    total_tris = 0
    total_verts = 0
    SUMMARY_LINES.clear()

    for variant in PALETTES:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        st = STYLES[variant]
        materials = make_materials(variant)

        parts = []
        builders = (
            ("body", build_body),
            ("dome", build_dome),
            ("eyestalk", build_eyestalk),
            ("arm_gun", build_arm_gun),
            ("arm_plunger", build_arm_plunger),
        )
        for name, builder in builders:
            md = MeshData()
            builder(md, st)
            obj = create_part_object(name, md, materials)
            parts.append(obj)

        stem, out_obj, out_mtl = export_model(parts, variant)
        tris, verts, (mn, mx) = verify_export(stem, variant, out_obj,
                                              out_mtl)
        total_tris += tris
        total_verts += verts
        SUMMARY_LINES.append(
            f"{stem:<20} tris {tris:>6}  verts {verts:>6}  "
            f"bbox x {mn[0]:+.3f}..{mx[0]:+.3f}  "
            f"y {mn[1]:+.3f}..{mx[1]:+.3f}  "
            f"z {mn[2]:+.3f}..{mx[2]:+.3f}  pivots PASS")
        write_report()
        if want_preview:
            render_preview(stem)

    SUMMARY_LINES.append("")
    SUMMARY_LINES.append(f"TOTAL tris {total_tris}  verts {total_verts}")
    SUMMARY_LINES.append(
        f"TOTAL budget: {'PASS' if total_tris < 300000 else 'FAIL'} "
        f"({total_tris}/300000)")
    write_report()
    for line in SUMMARY_LINES:
        print(line)
    if total_tris >= 300000:
        raise RuntimeError(f"total tri budget exceeded: {total_tris}")
    print(f"report: {os.path.join(PREVIEW_DIR, 'parts_report.txt')}")
    print("DONE")


if __name__ == "__main__":
    main()
