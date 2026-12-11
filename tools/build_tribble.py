#!/usr/bin/env python3
"""Build fuzzy tribble assets for Red Dwarf Daleks.

Three LODs share the same body, face and fur language:

  assets/tribble_hd.obj   12k-16k tris, nearest 1-2 tribbles (hard max 18k)
  assets/tribble_mid.obj   3k-4.5k tris, the next few tribbles
  assets/tribble_lod.obj   0.8k-1.5k tris, distant tribbles

The soft silhouette comes from two layers:
  * thousands of very short 3-sided underfur tufts that lie along the body,
  * a smaller number of longer 4-sided hairs, grown in clumps, that arch
    outward and then droop back down along the surface.

No textures and no alpha cards.  Every part is triangulated, carries normals,
and uses the six game material names (fur, fur_light, fur_dark, eye, glint,
nose).

Blender convention:
    +X = right, -Y = front, +Z = up.
OBJ export uses forward=-Z / up=+Y, giving the game's +X right, +Y up, +Z front
(same as the phaser).  The body centre is the object origin.

Run:
    blender --background --python tools/build_tribble.py
    TRIBBLE_NO_RENDER=1 blender --background --python tools/build_tribble.py
    TRIBBLE_RES=900x675 TRIBBLE_SAMPLES=32 TRIBBLE_VIEWS=hero,closeup \
        blender --background --python tools/build_tribble.py
"""

import math
import os
import random
import sys
from collections import OrderedDict

import bmesh
import bpy
from mathutils import Vector

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSET_DIR = os.path.join(ROOT, "assets")
PREVIEW_DIR = os.path.join(ROOT, "target", "tribble_preview")
os.makedirs(ASSET_DIR, exist_ok=True)
os.makedirs(PREVIEW_DIR, exist_ok=True)

SEED = 731_946
TAU = math.tau
GOLDEN = math.pi * (3.0 - math.sqrt(5.0))
DOWN = Vector((0.0, 0.0, -1.0))

# ---------------------------------------------------------------------------
# palette / materials
# ---------------------------------------------------------------------------

# name: (sRGB 0-255, roughness, metallic, sheen)
MAT_DEFS = OrderedDict([
    ("fur",       ((226, 217, 198), 0.84, 0.00, 0.55)),
    ("fur_light", ((247, 242, 229), 0.80, 0.00, 0.65)),
    ("fur_dark",  ((163, 143, 113), 0.88, 0.00, 0.45)),
    ("eye",       ((13, 11, 9),     0.16, 0.00, 0.05)),
    ("glint",     ((252, 250, 242), 0.30, 0.00, 0.10)),
    ("nose",      ((92, 49, 47),    0.50, 0.00, 0.20)),
])

MAT_NAMES = list(MAT_DEFS.keys())
MAT_INDEX = {name: i for i, name in enumerate(MAT_NAMES)}
MATS = {}


def srgb_to_linear(c):
    c = c / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def srgb_rgba(rgb):
    return tuple(srgb_to_linear(c) for c in rgb) + (1.0,)


def set_input(node, name, value):
    socket = node.inputs.get(name)
    if socket is not None:
        socket.default_value = value


def make_materials():
    for name, (rgb, roughness, metallic, sheen) in MAT_DEFS.items():
        mat = bpy.data.materials.new(name)
        mat.use_nodes = True
        mat.use_backface_culling = False
        bsdf = mat.node_tree.nodes.get("Principled BSDF")
        color = srgb_rgba(rgb)
        set_input(bsdf, "Base Color", color)
        set_input(bsdf, "Roughness", roughness)
        set_input(bsdf, "Metallic", metallic)
        set_input(bsdf, "Sheen Weight", sheen)
        set_input(bsdf, "Sheen Roughness", 0.55)
        if name.startswith("fur"):
            set_input(bsdf, "Specular IOR Level", 0.22)
        elif name == "eye":
            set_input(bsdf, "Coat Weight", 0.45)
            set_input(bsdf, "Coat Roughness", 0.08)
            set_input(bsdf, "Specular IOR Level", 0.55)
        elif name == "nose":
            set_input(bsdf, "Coat Weight", 0.20)
            set_input(bsdf, "Coat Roughness", 0.30)
        mat.diffuse_color = color
        MATS[name] = mat


# ---------------------------------------------------------------------------
# geometry accumulator
# ---------------------------------------------------------------------------

class MeshData:
    def __init__(self):
        self.verts = []
        self.faces = []
        self.mats = []
        self.face_normals = []

    def add_vert(self, p):
        self.verts.append((float(p[0]), float(p[1]), float(p[2])))
        return len(self.verts) - 1

    def face(self, indices, mat_name, normals=None):
        self.faces.append(tuple(indices))
        self.mats.append(MAT_INDEX[mat_name])
        self.face_normals.append(normals)


def orthonormal_basis(n):
    """Two unit tangents around n. u x v = n."""
    ref = Vector((0.0, 0.0, 1.0))
    if abs(n.dot(ref)) > 0.92:
        ref = Vector((1.0, 0.0, 0.0))
    u = n.cross(ref).normalized()
    v = n.cross(u).normalized()
    return u, v


def add_uv_sphere(md, center, radii, seg, rings, mat_name, deform=None):
    """Ellipsoid with top/bottom pole, quads and triangle caps."""
    cx, cy, cz = center
    a, b, c = radii
    top = Vector((cx, cy, cz + c))
    bottom = Vector((cx, cy, cz - c))
    if deform is not None:
        top = deform(Vector((0.0, 0.0, 1.0)), top)
        bottom = deform(Vector((0.0, 0.0, -1.0)), bottom)
    top_i = md.add_vert(top)
    ring_indices = []
    for i in range(1, rings):
        phi = math.pi * i / rings
        sp, cp = math.sin(phi), math.cos(phi)
        row = []
        for j in range(seg):
            theta = TAU * j / seg
            d = Vector((sp * math.cos(theta), sp * math.sin(theta), cp))
            p = Vector((cx + a * d.x, cy + b * d.y, cz + c * d.z))
            if deform is not None:
                p = deform(d, p)
            row.append(md.add_vert(p))
        ring_indices.append(row)
    bottom_i = md.add_vert(bottom)

    first = ring_indices[0]
    for j in range(seg):
        jn = (j + 1) % seg
        md.face((top_i, first[j], first[jn]), mat_name)
    for i in range(len(ring_indices) - 1):
        hi = ring_indices[i]
        lo = ring_indices[i + 1]
        for j in range(seg):
            jn = (j + 1) % seg
            md.face((hi[j], lo[j], lo[jn], hi[jn]), mat_name)
    last = ring_indices[-1]
    for j in range(seg):
        jn = (j + 1) % seg
        md.face((last[j], bottom_i, last[jn]), mat_name)


# ---------------------------------------------------------------------------
# body shape and face placement
# ---------------------------------------------------------------------------

BODY_A = 0.225   # Blender X, game X
BODY_B = 0.223   # Blender Y, game -Z
BODY_C = 0.204   # Blender Z, game Y (slightly squashed)

EYE_X = 0.071
EYE_Z = 0.034
EYE_Y = -0.2145
EYE_RADII = (0.0275, 0.0310, 0.0270)
NOSE_CENTER = Vector((0.0, -0.2320, -0.0080))
NOSE_RADII = (0.0135, 0.0120, 0.0105)
GLINT_CENTER_L = Vector((-EYE_X - 0.0060, -0.2432, EYE_Z + 0.0085))
GLINT_CENTER_R = Vector((EYE_X - 0.0060, -0.2432, EYE_Z + 0.0085))
GLINT_RADII = (0.0052, 0.0048, 0.0050)


def body_lumps(p):
    """Small deterministic lumps; amplitude stays under ~1.2 cm."""
    x, y, z = p
    h = 0.0040 * math.sin(10.5 * x + 0.4) * math.cos(8.0 * y - 0.7)
    h += 0.0030 * math.sin(12.0 * z + 2.2) * math.cos(7.5 * x + 1.3)
    h += 0.0025 * math.cos(9.0 * y + 0.1) * math.sin(6.0 * z - 1.0)
    h += 0.0048 * math.sin(2.4 * x + 1.1) * math.cos(2.1 * z - 0.3)
    return h


def body_surface(d):
    """Return (surface point, outward normal) for a unit direction."""
    d = d.normalized()
    n = Vector((
        d.x / (BODY_A * BODY_A),
        d.y / (BODY_B * BODY_B),
        d.z / (BODY_C * BODY_C),
    )).normalized()
    base = Vector((BODY_A * d.x, BODY_B * d.y, BODY_C * d.z))
    p = base + n * body_lumps(base)
    return p, n


def body_deform(d, p):
    n = Vector((
        d.x / (BODY_A * BODY_A),
        d.y / (BODY_B * BODY_B),
        d.z / (BODY_C * BODY_C),
    )).normalized()
    return p + n * body_lumps(p)


def in_face_patch(p):
    for ex in (-EYE_X, EYE_X):
        if (p - Vector((ex, EYE_Y, EYE_Z))).length < 0.050:
            return True
    if (p - NOSE_CENTER).length < 0.031:
        return True
    return False


def push_outside(p, margin=0.003):
    """Keep a hair tip from dipping through the lumpy body."""
    d = p.normalized()
    surf, n = body_surface(d)
    gap = (p - surf).dot(n)
    if gap < margin:
        return p + n * (margin - gap)
    return p


def fib_directions(count, rng):
    out = []
    for i in range(count):
        z = 1.0 - 2.0 * (i + 0.5) / count
        z += rng.uniform(-0.28, 0.28) / max(1, count)
        z = max(-0.9995, min(0.9995, z))
        r = math.sqrt(max(0.0, 1.0 - z * z))
        theta = GOLDEN * i + rng.uniform(-0.16, 0.16)
        out.append(Vector((r * math.cos(theta), r * math.sin(theta), z)))
    return out


def flow_for(normal, rng, coherence=0.75):
    """A downward-combed tangent direction with random variation.

    Around the lower rim the combing turns horizontal, so the bottom reads as
    an even outward halo instead of a handful of hanging locks.
    """
    u, v = orthonormal_basis(normal)
    a = rng.uniform(0.0, TAU)
    random_t = u * math.cos(a) + v * math.sin(a)
    down_t = DOWN - normal * DOWN.dot(normal)

    if normal.z < -0.30:
        swirl = Vector((-normal.y, normal.x, 0.0))
        if swirl.length < 1e-4:
            swirl = random_t
        else:
            swirl = swirl - normal * swirl.dot(normal)
        if swirl.length < 1e-4:
            swirl = random_t
        else:
            swirl.normalize()
        flow = swirl * 0.95 + random_t * 0.30
        if down_t.length > 1e-4:
            flow += down_t.normalized() * 0.15
    else:
        if down_t.length < 0.12:
            down_t = random_t
        else:
            down_t.normalize()
        flow = down_t * coherence + random_t * (1.15 - coherence)

    if flow.length < 1e-4:
        flow = random_t
    return flow.normalized()


def limit_extent(p, limit=0.268):
    """Clamp rare overlong hair tips to the agreed ±0.27-ish volume."""
    return Vector((
        max(-limit, min(limit, p.x)),
        max(-limit, min(limit, p.y)),
        max(-limit, min(limit, p.z)),
    ))


# ---------------------------------------------------------------------------
# fur pieces
# ---------------------------------------------------------------------------

def add_under_tuft(md, base, normal, flow, length, radius, rng,
                   mat_name, sides=3):
    """Very short 3-sided tuft lying along the pelt (3 triangles)."""
    outward = rng.uniform(0.30, 0.62)
    along = rng.uniform(0.80, 1.05)
    direction = (normal * outward + flow * along).normalized()
    if base.z < -0.04:
        direction = (direction + DOWN * rng.uniform(0.00, 0.05)).normalized()

    p0 = base - normal * rng.uniform(0.004, 0.007)
    tip = p0 + direction * length
    tip = push_outside(tip, 0.002)

    u, v = orthonormal_basis(direction)
    spin = rng.uniform(0.0, TAU)
    ring = []
    for k in range(sides):
        a = spin + TAU * k / sides
        ring.append(md.add_vert(
            p0 + u * (math.cos(a) * radius) + v * (math.sin(a) * radius)
        ))
    tip_i = md.add_vert(tip)
    for k in range(sides):
        kn = (k + 1) % sides
        md.face((ring[k], ring[kn], tip_i), mat_name)


def add_hair_card(md, base, normal, flow, length, width, rng,
                  root_mat, tip_mat, droop_scale=1.0, embed_scale=1.0):
    """One tapered, curved, double-sided fur card (3 triangles).

    Macroquad's default pipeline disables backface culling, so a thin card is
    visible from both sides.  This buys the density needed for a soft pelt at
    the lower triangle budget.  Width rolls around the hair axis: most cards
    face outward for coverage, some turn edge-on to fuzz the silhouette.
    """
    outward = rng.uniform(0.20, 0.36)
    along = rng.uniform(0.78, 1.02)
    droop = rng.uniform(0.42, 0.72) * droop_scale
    if base.z < -0.04:
        droop += rng.uniform(0.00, 0.04)
    side = normal.cross(flow).normalized()

    p0 = base - normal * (rng.uniform(0.004, 0.007) * embed_scale)
    mid = p0 + normal * (length * outward * 0.55)
    mid += flow * (length * along * 0.28)
    mid += DOWN * (length * droop * 0.18)
    mid += side * (length * rng.uniform(-0.03, 0.03))

    tip = p0 + normal * (length * outward)
    tip += flow * (length * along)
    tip += DOWN * (length * droop)
    tip += side * (length * rng.uniform(-0.08, 0.08))

    mid = limit_extent(push_outside(mid, 0.0015))
    tip = limit_extent(push_outside(tip, 0.0025))

    d0 = (mid - p0).normalized()
    d1 = (tip - mid).normalized()
    w0 = d0.cross(normal)
    if w0.length < 1e-5:
        w0, _ = orthonormal_basis(d0)
    w0.normalize()
    v0 = d0.cross(w0).normalized()
    if rng.random() < 0.72:
        roll = rng.uniform(-0.55, 0.55)
    else:
        roll = rng.uniform(-1.5, 1.5)
    w0 = (w0 * math.cos(roll) + v0 * math.sin(roll)).normalized()
    if w0.cross(d0).dot(normal) < 0.0:
        w0 = -w0
    w1 = w0 - d1 * w0.dot(d1)
    if w1.length < 1e-5:
        w1, _ = orthonormal_basis(d1)
    w1.normalize()
    if w1.cross(d1).dot(normal) < 0.0:
        w1 = -w1

    n0 = w0.cross(d0).normalized()
    n1 = w1.cross(d1).normalized()
    theta0 = rng.uniform(0.48, 0.78)
    theta1 = rng.uniform(0.48, 0.78)
    nl0 = (n0 * math.cos(theta0) - w0 * math.sin(theta0)).normalized()
    nr0 = (n0 * math.cos(theta0) + w0 * math.sin(theta0)).normalized()
    nl1 = (n1 * math.cos(theta1) - w1 * math.sin(theta1)).normalized()
    nr1 = (n1 * math.cos(theta1) + w1 * math.sin(theta1)).normalized()
    n_tip = (nl1 + nr1).normalized()

    half0 = width * 0.5
    half1 = width * rng.uniform(0.20, 0.28)
    bl = md.add_vert(p0 - w0 * half0)
    br = md.add_vert(p0 + w0 * half0)
    ml = md.add_vert(mid - w1 * half1)
    mr = md.add_vert(mid + w1 * half1)
    tip_i = md.add_vert(tip)

    # All card faces are triangles; custom normals make the strip shade like a
    # rounded strand instead of a flat shard.
    md.face((bl, br, mr), root_mat, (nl0, nr0, nr1))
    md.face((bl, mr, ml), root_mat, (nl0, nr1, nl1))
    md.face((ml, mr, tip_i), tip_mat, (nl1, nr1, n_tip))


def add_long_hair(md, base, normal, flow, length, radius, rng,
                  root_mat, tip_mat, sides=4):
    """Long thin hair that arches out and then droops along the body."""
    outward = rng.uniform(0.24, 0.42)
    along = rng.uniform(0.65, 0.95)
    droop = rng.uniform(0.35, 0.62)
    if base.z < -0.04:
        droop += rng.uniform(0.00, 0.04)
    side = normal.cross(flow).normalized()

    p0 = base - normal * rng.uniform(0.004, 0.007)
    mid = p0 + normal * (length * outward * 0.55)
    mid += flow * (length * along * 0.26)
    mid += DOWN * (length * droop * 0.18)
    mid += side * (length * rng.uniform(-0.04, 0.04))

    tip = p0 + normal * (length * outward)
    tip += flow * (length * along)
    tip += DOWN * (length * droop)
    tip += side * (length * rng.uniform(-0.13, 0.13))

    mid = limit_extent(push_outside(mid, 0.0025))
    tip = limit_extent(push_outside(tip, 0.0035))

    # Parallel-transported ring frames keep the bent tube round.
    d0 = (mid - p0).normalized()
    d1 = (tip - mid).normalized()
    u0 = flow - d0 * flow.dot(d0)
    if u0.length < 1e-5:
        u0, _ = orthonormal_basis(d0)
    u0.normalize()
    v0 = d0.cross(u0).normalized()
    u1 = u0 - d1 * u0.dot(d1)
    if u1.length < 1e-5:
        u1, _ = orthonormal_basis(d1)
    u1.normalize()
    v1 = d1.cross(u1).normalized()

    spin = rng.uniform(0.0, TAU)
    r1 = radius * rng.uniform(0.44, 0.56)
    ring0 = []
    ring1 = []
    for k in range(sides):
        a = spin + TAU * k / sides
        ca, sa = math.cos(a), math.sin(a)
        ring0.append(md.add_vert(p0 + u0 * (ca * radius) + v0 * (sa * radius)))
        ring1.append(md.add_vert(mid + u1 * (ca * r1) + v1 * (sa * r1)))
    tip_i = md.add_vert(tip)
    for k in range(sides):
        kn = (k + 1) % sides
        md.face((ring0[k], ring0[kn], ring1[kn], ring1[k]), root_mat)
        md.face((ring1[k], ring1[kn], tip_i), tip_mat)


def under_material(d, rng):
    r = rng.random()
    if r < 0.32:
        return "fur_dark"
    if r < 0.96:
        return "fur"
    return "fur_light"


def long_materials(d, rng):
    r = rng.random()
    if r < 0.50:
        root = "fur"
    elif r < 0.90:
        root = "fur_dark"
    else:
        root = "fur_light"
    r2 = rng.random()
    if r2 < 0.58:
        tip = "fur_light"
    elif r2 < 0.98:
        tip = "fur"
    else:
        tip = "fur_dark"
    return root, tip


# ---------------------------------------------------------------------------
# variant builder
# ---------------------------------------------------------------------------

def add_undercoat(md, rng, cfg):
    dirs = fib_directions(cfg["under_count"], rng)
    added = 0
    skipped = 0
    lo, hi = cfg["under_len"]
    rlo, rhi = cfg["under_radius"]
    for d in dirs:
        p, n = body_surface(d)
        if in_face_patch(p):
            skipped += 1
            continue
        flow = flow_for(n, rng, coherence=0.62)
        length = rng.uniform(lo, hi)
        if d.z > 0.55:
            length *= 0.90
        if d.z < -0.35:
            length *= 1.08
        if d.y < -0.55 and d.z > -0.25:
            length *= 0.88
        radius = rng.uniform(rlo, rhi)
        add_under_tuft(md, p, n, flow, length, radius, rng,
                       under_material(d, rng))
        added += 1
    return added, skipped


def add_long_cluster(md, md_rng, center, cfg, lower=False):
    p0, n0 = body_surface(center)
    if in_face_patch(p0):
        return 0
    u, v = orthonormal_basis(n0)
    flow0 = flow_for(n0, md_rng, coherence=0.9)
    spread = cfg["lower_spread"] if lower else cfg["cluster_spread"]
    if lower:
        base_len = md_rng.uniform(*cfg["lower_len"])
        base_rad = md_rng.uniform(*cfg["lower_radius"])
    else:
        base_len = md_rng.uniform(*cfg["long_len"])
        base_rad = md_rng.uniform(*cfg["long_radius"])

    count = 0
    for _ in range(cfg["hairs_per_cluster"]):
        off = u * md_rng.uniform(-spread, spread)
        off += v * md_rng.uniform(-spread, spread)
        d = (center + off).normalized()
        p, n = body_surface(d)
        if in_face_patch(p):
            continue
        flow = flow0 + u * md_rng.uniform(-0.14, 0.14)
        flow += v * md_rng.uniform(-0.14, 0.14)
        if flow.length < 1e-4:
            flow = flow_for(n, md_rng, coherence=0.8)
        flow.normalize()
        length = base_len * md_rng.uniform(0.82, 1.18)
        radius = base_rad * md_rng.uniform(0.85, 1.15)
        root_mat, tip_mat = long_materials(d, md_rng)
        add_long_hair(md, p, n, flow, length, radius, md_rng,
                      root_mat, tip_mat, sides=4)
        count += 1
    return count


def add_long_fur(md, rng, cfg):
    added = 0
    # Uniform clumps of long guard hairs, each with several nearby roots.
    centers = fib_directions(cfg["regular_clusters"], rng)
    for center in centers:
        added += add_long_cluster(md, rng, center, cfg, lower=False)

    # A shaggy fringe around the lower edge.
    for c in range(cfg["lower_clusters"]):
        theta = TAU * c / cfg["lower_clusters"] + rng.uniform(-0.09, 0.09)
        z = rng.uniform(-0.66, -0.22)
        r = math.sqrt(max(0.0, 1.0 - z * z))
        center = Vector((r * math.cos(theta), r * math.sin(theta), z))
        added += add_long_cluster(md, rng, center, cfg, lower=True)

    # A small bottom fan for low LODs, where the sparse coat otherwise leaves
    # the underside noticeably shorter than the high-detail mesh.
    for c in range(cfg.get("bottom_clusters", 0)):
        theta = TAU * c / max(1, cfg["bottom_clusters"]) + 0.4
        z = -0.90
        r = math.sqrt(max(0.0, 1.0 - z * z))
        center = Vector((r * math.cos(theta), r * math.sin(theta), z))
        added += add_long_cluster(md, rng, center, cfg, lower=True)

    # Single longer hairs fill any obvious gaps between clumps.
    centers = fib_directions(cfg["individuals"], rng)
    for center in centers:
        p, n = body_surface(center)
        if in_face_patch(p):
            continue
        flow = flow_for(n, rng, coherence=0.85)
        length = rng.uniform(*cfg["long_len"]) * rng.uniform(0.90, 1.10)
        radius = rng.uniform(*cfg["long_radius"]) * rng.uniform(0.85, 1.15)
        root_mat, tip_mat = long_materials(center, rng)
        add_long_hair(md, p, n, flow, length, radius, rng,
                      root_mat, tip_mat, sides=4)
        added += 1
    return added


def add_card_coat(md, rng, cfg):
    """Layered tapered cards: dense short/medium/long fur in one pelt."""
    dirs = fib_directions(cfg["card_count"], rng)
    added = 0
    skipped = 0
    for d in dirs:
        p, n = body_surface(d)
        if in_face_patch(p):
            skipped += 1
            continue
        flow = flow_for(n, rng, coherence=0.64)
        r = rng.random()
        if r < 0.42:
            length = rng.uniform(*cfg["card_short"])
        elif r < 0.80:
            length = rng.uniform(*cfg["card_mid"])
        else:
            length = rng.uniform(*cfg["card_long"])
        if d.z > 0.55:
            length *= 0.92
        if d.z < -0.55:
            length *= 0.88
        if d.y < -0.55 and d.z > -0.25:
            length *= 0.88
        width = rng.uniform(*cfg["card_width"])
        root_mat, tip_mat = long_materials(d, rng)
        add_hair_card(md, p, n, flow, length, width, rng,
                      root_mat, tip_mat)
        added += 1

    # Extra crown cards close the small bare patch at the top pole.
    for _ in range(cfg.get("top_extra", 0)):
        z = rng.uniform(0.55, 0.98)
        theta = rng.uniform(0.0, TAU)
        r = math.sqrt(max(0.0, 1.0 - z * z))
        d = Vector((r * math.cos(theta), r * math.sin(theta), z))
        p, n = body_surface(d)
        if in_face_patch(p):
            skipped += 1
            continue
        flow = flow_for(n, rng, coherence=0.70)
        r2 = rng.random()
        if r2 < 0.70:
            length = rng.uniform(*cfg["card_short"])
        else:
            length = rng.uniform(*cfg["card_mid"])
        width = rng.uniform(*cfg["card_width"])
        root_mat, tip_mat = long_materials(d, rng)
        add_hair_card(md, p, n, flow, length, width, rng,
                      root_mat, tip_mat)
        added += 1

    # A short patch right at the top pole closes the bald crown where the
    # surrounding cards lean away from the body.  The first cards share the
    # pole root so their bases overlap and hide the cap.
    pole_count = cfg.get("pole_extra", 0)
    for k in range(pole_count):
        if k < 8:
            d = Vector((0.0, 0.0, 1.0))
        else:
            z = rng.uniform(0.992, 0.9997)
            theta = rng.uniform(0.0, TAU)
            r = math.sqrt(max(0.0, 1.0 - z * z))
            d = Vector((r * math.cos(theta), r * math.sin(theta), z))
        p, n = body_surface(d)
        p = p + n * 0.001
        flow = flow_for(n, rng, coherence=0.25)
        if k < 8:
            # Radial whorl of cards lying on the crown.
            theta = TAU * k / 8.0 + 0.2
            u, v = orthonormal_basis(n)
            flow = (u * math.cos(theta) + v * math.sin(theta)).normalized()
        length = rng.uniform(*cfg["card_short"]) * 0.90
        width = rng.uniform(*cfg["card_width"])
        root_mat, tip_mat = long_materials(d, rng)
        add_hair_card(md, p, n, flow, length, width, rng,
                      root_mat, tip_mat,
                      droop_scale=0.12 if k < 8 else 0.22,
                      embed_scale=0.0)
        added += 1

    # Extra lower-band cards make the bottom halo as dense as the top,
    # without lengthening individual strands.
    for _ in range(cfg.get("bottom_extra", 0)):
        z = rng.uniform(-0.96, -0.10)
        theta = rng.uniform(0.0, TAU)
        r = math.sqrt(max(0.0, 1.0 - z * z))
        d = Vector((r * math.cos(theta), r * math.sin(theta), z))
        p, n = body_surface(d)
        if in_face_patch(p):
            skipped += 1
            continue
        flow = flow_for(n, rng, coherence=0.62)
        r2 = rng.random()
        if r2 < 0.35:
            length = rng.uniform(*cfg["card_short"])
        elif r2 < 0.78:
            length = rng.uniform(*cfg["card_mid"])
        else:
            length = rng.uniform(*cfg["card_long"])
        if z < -0.55:
            length *= 0.88
        width = rng.uniform(*cfg["card_width"])
        root_mat, tip_mat = long_materials(d, rng)
        add_hair_card(md, p, n, flow, length, width, rng,
                      root_mat, tip_mat)
        added += 1
    return added, skipped


def build_variant(name, cfg):
    md = MeshData()
    add_uv_sphere(md, (0.0, 0.0, 0.0),
                  (BODY_A, BODY_B, BODY_C),
                  cfg["body_seg"], cfg["body_rings"], "fur", body_deform)
    add_uv_sphere(md, (-EYE_X, EYE_Y, EYE_Z), EYE_RADII,
                  cfg["eye_seg"], cfg["eye_rings"], "eye")
    add_uv_sphere(md, (EYE_X, EYE_Y, EYE_Z), EYE_RADII,
                  cfg["eye_seg"], cfg["eye_rings"], "eye")
    add_uv_sphere(md, GLINT_CENTER_L, GLINT_RADII,
                  cfg["glint_seg"], cfg["glint_rings"], "glint")
    add_uv_sphere(md, GLINT_CENTER_R, GLINT_RADII,
                  cfg["glint_seg"], cfg["glint_rings"], "glint")
    add_uv_sphere(md, NOSE_CENTER, NOSE_RADII,
                  cfg["nose_seg"], cfg["nose_rings"], "nose")

    rng = random.Random(SEED + cfg["seed_offset"])
    cards, skipped = add_card_coat(md, rng, cfg)
    print(f"{name}: {cards} fur cards ({skipped} face-skipped)")
    return md


HD_CFG = dict(
    seed_offset=0,
    body_seg=32, body_rings=22,
    eye_seg=16, eye_rings=10,
    glint_seg=8, glint_rings=5,
    nose_seg=12, nose_rings=7,
    card_count=4400,
    card_short=(0.024, 0.036),
    card_mid=(0.036, 0.052),
    card_long=(0.052, 0.078),
    card_width=(0.0015, 0.0026),
    top_extra=40,
    pole_extra=30,
    bottom_extra=250,
)

MID_CFG = dict(
    seed_offset=101,
    body_seg=22, body_rings=14,
    eye_seg=10, eye_rings=6,
    glint_seg=6, glint_rings=4,
    nose_seg=8, nose_rings=5,
    card_count=1100,
    card_short=(0.028, 0.042),
    card_mid=(0.042, 0.060),
    card_long=(0.060, 0.084),
    card_width=(0.0022, 0.0038),
    top_extra=8,
    pole_extra=8,
    bottom_extra=60,
)

LOW_CFG = dict(
    seed_offset=202,
    body_seg=20, body_rings=12,
    eye_seg=8, eye_rings=5,
    glint_seg=6, glint_rings=4,
    nose_seg=8, nose_rings=4,
    card_count=270,
    card_short=(0.032, 0.050),
    card_mid=(0.050, 0.070),
    card_long=(0.070, 0.094),
    card_width=(0.0036, 0.0058),
    pole_extra=3,
    bottom_extra=2,
)


# ---------------------------------------------------------------------------
# object creation / export / verification
# ---------------------------------------------------------------------------

def make_object(name, md):
    me = bpy.data.meshes.new(name)
    me.from_pydata(md.verts, [], md.faces)
    me.validate(verbose=False)
    for mat_name in MAT_NAMES:
        me.materials.append(MATS[mat_name])
    for poly, mat_i in zip(me.polygons, md.mats):
        poly.material_index = mat_i
        poly.use_smooth = True
    me.update()

    # Cards get fake rounded cross-section normals; body/eyes keep their
    # normal smooth normals.  Blender preserves these through triangulation.
    custom = [me.corner_normals[i].vector.copy() for i in range(len(me.loops))]
    for poly in me.polygons:
        face_normals = md.face_normals[poly.index]
        if face_normals is None:
            continue
        for loop_i, normal in zip(poly.loop_indices, face_normals):
            custom[loop_i] = Vector(normal)
    me.normals_split_custom_set(custom)
    print(f"{name}: custom normals set on card loops")

    obj = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)

    mod = obj.modifiers.new("triangulate", "TRIANGULATE")
    mod.quad_method = "BEAUTY"
    mod.ngon_method = "BEAUTY"
    bpy.ops.object.modifier_apply(modifier=mod.name)

    for poly in obj.data.polygons:
        poly.use_smooth = True
    obj.data.update()
    obj.location = (0.0, 0.0, 0.0)
    obj.rotation_euler = (0.0, 0.0, 0.0)
    obj.scale = (1.0, 1.0, 1.0)
    bpy.context.view_layer.update()
    return obj


def write_mtl(path):
    lines = [
        "# Fuzzy tribble - canonical palette for Red Dwarf Daleks",
        "# Kd values are sRGB bytes / 255; no textures are used.",
        "",
    ]
    for name, (rgb, roughness, metallic, _sheen) in MAT_DEFS.items():
        r, g, b = [c / 255.0 for c in rgb]
        lines.append(f"newmtl {name}")
        lines.append("Ka 0.000000 0.000000 0.000000")
        lines.append(f"Kd {r:.6f} {g:.6f} {b:.6f}")
        ks = 0.18 if metallic > 0.5 else 0.06
        lines.append(f"Ks {ks:.3f} {ks:.3f} {ks:.3f}")
        lines.append(f"Ns {max(4.0, (1.0 - roughness) * 180.0):.1f}")
        lines.append("d 1.000000")
        lines.append("illum 2" if metallic > 0.5 else "illum 1")
        lines.append("")
    with open(path, "w") as f:
        f.write("\n".join(lines))


def parse_obj_for_stats(path):
    positions = []
    normals = []
    tris = 0
    materials = []
    material_faces = OrderedDict()
    current_mat = "fur"
    imported_keys = set()
    per_material_bbox = {}

    with open(path) as f:
        for line in f:
            if line.startswith("v "):
                positions.append(tuple(float(x) for x in line.split()[1:4]))
            elif line.startswith("vn "):
                normals.append(tuple(float(x) for x in line.split()[1:4]))
            elif line.startswith("usemtl "):
                current_mat = line.split(maxsplit=1)[1].strip()
                if current_mat not in materials:
                    materials.append(current_mat)
                material_faces.setdefault(current_mat, 0)
            elif line.startswith("f "):
                corners = []
                for token in line.split()[1:]:
                    parts = token.split("/")
                    vi = int(parts[0]) - 1
                    vn = int(parts[2]) - 1 if len(parts) >= 3 and parts[2] else None
                    corners.append((vi, vn))
                n = len(corners)
                for k in range(1, n - 1):
                    tri = (corners[0], corners[k], corners[k + 1])
                    tris += 1
                    material_faces[current_mat] = material_faces.get(current_mat, 0) + 1
                    for vi, vn in tri:
                        key = (vi, vn, normals[vn] if vn is not None else None,
                               current_mat)
                        imported_keys.add(key)
                mb = per_material_bbox.setdefault(
                    current_mat,
                    [[float("inf")] * 3, [float("-inf")] * 3],
                )
                for vi, _vn in corners:
                    p = positions[vi]
                    for axis in range(3):
                        mb[0][axis] = min(mb[0][axis], p[axis])
                        mb[1][axis] = max(mb[1][axis], p[axis])

    all_min = [min(p[i] for p in positions) for i in range(3)]
    all_max = [max(p[i] for p in positions) for i in range(3)]
    return {
        "positions": positions,
        "normals": normals,
        "tris": tris,
        "materials": materials,
        "material_faces": material_faces,
        "bbox_min": all_min,
        "bbox_max": all_max,
        "per_material_bbox": per_material_bbox,
        "imported_keys": imported_keys,
    }


def export_and_report(obj, stem):
    out_obj = os.path.join(ASSET_DIR, f"{stem}.obj")
    out_mtl = os.path.join(ASSET_DIR, f"{stem}.mtl")
    bpy.context.view_layer.update()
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
    write_mtl(out_mtl)

    stats = parse_obj_for_stats(out_obj)
    mn, mx = stats["bbox_min"], stats["bbox_max"]
    size = [mx[i] - mn[i] for i in range(3)]
    center = [(mn[i] + mx[i]) * 0.5 for i in range(3)]
    print(f"\n=== {stem.upper()} REPORT ===")
    print(f"OBJ: {out_obj}")
    print(f"MTL: {out_mtl}")
    print(f"blender mesh verts: {len(obj.data.vertices)}")
    print(f"blender mesh tris: {len(obj.data.polygons)}")
    print(f"exported vertices (v lines): {len(stats['positions'])}")
    print(f"exported triangles: {stats['tris']}")
    print(f"simulated imported vertices (macroquad dedupe): "
          f"{len(stats['imported_keys'])}")
    print("bbox in game axes (x right, y up, z front):")
    for axis, label in enumerate("xyz"):
        print(f"  {label} [{mn[axis]:+.5f}, {mx[axis]:+.5f}] "
              f"size {size[axis]:.5f} center {center[axis]:+.5f}")
    print(f"materials: {', '.join(stats['materials'])}")
    print("faces by material: " + ", ".join(
        f"{name}={count}" for name, count in stats["material_faces"].items()))
    print("=== END REPORT ===\n")
    return stats


# ---------------------------------------------------------------------------
# studio previews
# ---------------------------------------------------------------------------

def setup_render():
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = int(os.environ.get("TRIBBLE_SAMPLES", "64"))
    scene.cycles.use_denoising = True
    scene.cycles.denoiser = "OPENIMAGEDENOISE"
    scene.cycles.max_bounces = 8
    scene.cycles.diffuse_bounces = 4
    scene.cycles.glossy_bounces = 4
    scene.cycles.transmission_bounces = 2
    res = os.environ.get("TRIBBLE_RES", "1200x900")
    w, h = (int(v) for v in res.lower().split("x"))
    scene.render.resolution_x = w
    scene.render.resolution_y = h
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = False
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.view_settings.exposure = -0.45
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"

    world = bpy.data.worlds.new("tribble_studio_world")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    bg.inputs[0].default_value = (0.024, 0.028, 0.036, 1.0)
    bg.inputs[1].default_value = 0.30

    bpy.ops.mesh.primitive_plane_add(size=10.0, location=(0.0, 0.0, -0.265))
    floor = bpy.context.object
    floor.name = "studio_floor"
    fmat = bpy.data.materials.new("studio_floor")
    fmat.use_nodes = True
    fbsdf = fmat.node_tree.nodes.get("Principled BSDF")
    set_input(fbsdf, "Base Color", (0.050, 0.053, 0.060, 1.0))
    set_input(fbsdf, "Roughness", 0.72)
    set_input(fbsdf, "Specular IOR Level", 0.25)
    floor.data.materials.append(fmat)
    floor.hide_render = True

    def area(name, loc, energy, size, color, target=(0.0, 0.0, 0.0)):
        data = bpy.data.lights.new(name, "AREA")
        data.energy = energy
        data.shape = "DISK"
        data.size = size
        data.color = color
        obj = bpy.data.objects.new(name, data)
        scene.collection.objects.link(obj)
        obj.location = loc
        direction = Vector(target) - obj.location
        obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
        return obj

    area("key", (0.95, -1.05, 1.15), 62.0, 1.5, (1.0, 0.96, 0.90))
    area("fill", (-1.25, -0.80, 0.55), 20.0, 2.0, (0.80, 0.87, 1.0))
    area("rim", (0.10, 1.20, 0.95), 48.0, 1.25, (0.92, 0.96, 1.0))
    area("front_fill", (0.0, -1.90, 0.18), 7.0, 1.6, (1.0, 1.0, 1.0))

    cam_data = bpy.data.cameras.new("preview_camera")
    cam = bpy.data.objects.new("preview_camera", cam_data)
    scene.collection.objects.link(cam)
    scene.camera = cam
    cam.data.lens = 58.0
    cam.data.sensor_width = 36.0
    cam.data.sensor_fit = "AUTO"
    return cam, floor


def look_at(cam, loc, target, up="Y"):
    cam.location = loc
    direction = Vector(target) - Vector(loc)
    cam.rotation_euler = direction.to_track_quat("-Z", up).to_euler()


def render_view(cam, floor, name, loc, target, *, lens=58.0,
                ortho=None, floor_visible=False, up="Y",
                dof_focus=None, fstop=8.0):
    scene = bpy.context.scene
    cam.data.lens = lens
    cam.data.dof.use_dof = dof_focus is not None
    if dof_focus is not None:
        cam.data.dof.focus_distance = dof_focus
        cam.data.dof.aperture_fstop = fstop
    if ortho:
        cam.data.type = "ORTHO"
        cam.data.ortho_scale = ortho
    else:
        cam.data.type = "PERSP"
    if name == "tribble_top":
        cam.location = loc
        cam.rotation_euler = (0.0, 0.0, 0.0)
    else:
        look_at(cam, loc, target, up)
    floor.hide_render = not floor_visible
    scene.render.filepath = os.path.join(PREVIEW_DIR, name)
    bpy.ops.render.render(write_still=True)
    print(f"rendered {scene.render.filepath}.png")


def render_previews(cam, floor):
    wanted = os.environ.get("TRIBBLE_VIEWS", "all")

    def want(name):
        return wanted == "all" or name in wanted.split(",")

    if want("hero"):
        render_view(cam, floor, "tribble_hero",
                    (0.70, -1.13, 0.46), (0.0, 0.0, -0.005),
                    lens=58.0, floor_visible=True)
    if want("side"):
        render_view(cam, floor, "tribble_side",
                    (1.55, 0.00, 0.02), (0.0, 0.0, 0.0),
                    ortho=0.72, floor_visible=False)
    if want("top"):
        render_view(cam, floor, "tribble_top",
                    (0.0, 0.0, 1.55), (0.0, 0.0, 0.0),
                    ortho=0.72, floor_visible=False)
    if want("closeup"):
        render_view(cam, floor, "tribble_fur_closeup",
                    (-0.52, -0.42, 0.22), (-0.160, -0.080, 0.020),
                    lens=45.0, floor_visible=False, dof_focus=None)


# ---------------------------------------------------------------------------
# main
# ---------------------------------------------------------------------------

def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    try:
        bpy.context.preferences.addons["cycles"].module
    except Exception:
        bpy.ops.preferences.addon_enable(module="cycles")

    make_materials()
    themes = [
        ("tribble_hd", "Tribble_HD", HD_CFG, (12_000, 18_000), 16_000),
        ("tribble_mid", "Tribble_MID", MID_CFG, (3_000, 4_500), 4_500),
        ("tribble_lod", "Tribble_LOD", LOW_CFG, (800, 1_500), 1_500),
    ]

    objects = {}
    all_stats = {}
    for stem, obj_name, cfg, (lo_tris, hi_tris), target in themes:
        md = build_variant(obj_name, cfg)
        obj = make_object(obj_name, md)
        stats = export_and_report(obj, stem)
        objects[stem] = obj
        all_stats[stem] = stats
        tris = stats["tris"]
        imported = len(stats["imported_keys"])
        print(f"{stem}: tris={tris} (target {lo_tris}-{hi_tris}, "
              f"aim<={target}), imported={imported}")
        if not (lo_tris <= tris <= hi_tris):
            raise RuntimeError(f"{stem} triangle count out of range: {tris}")
        if imported >= 65_535:
            raise RuntimeError(f"{stem} imported vertex count over u16: {imported}")
        mn, mx = stats["bbox_min"], stats["bbox_max"]
        center_x = (mn[0] + mx[0]) * 0.5
        center_z = (mn[2] + mx[2]) * 0.5
        if abs(center_x) > 0.030 or abs(center_z) > 0.030:
            raise RuntimeError(
                f"{stem} is not centred in game X/Z ({center_x:+.4f}, {center_z:+.4f})"
            )
        if mx[2] < 0.18:
            raise RuntimeError(f"{stem} face does not point toward +Z")

    # All LODs should occupy the same approximate volume.
    base = all_stats["tribble_hd"]
    for stem in ("tribble_mid", "tribble_lod"):
        s = all_stats[stem]
        for axis in range(3):
            base_size = base["bbox_max"][axis] - base["bbox_min"][axis]
            size = s["bbox_max"][axis] - s["bbox_min"][axis]
            if abs(size - base_size) > 0.045:
                print(f"warning: {stem} axis {axis} size differs by "
                      f"{size - base_size:+.4f}")

    for stem in ("tribble_mid", "tribble_lod"):
        objects[stem].hide_render = True

    print("FINAL COUNTS")
    for stem, _obj_name, _cfg, _range, _target in themes:
        s = all_stats[stem]
        print(f"  {stem}: {s['tris']} tris, "
              f"{len(s['positions'])} exported verts, "
              f"{len(s['imported_keys'])} imported verts")

    if os.environ.get("TRIBBLE_NO_RENDER") == "1":
        print("skipping preview renders (TRIBBLE_NO_RENDER=1)")
        return

    cam, floor = setup_render()
    render_previews(cam, floor)
    print("DONE")


if __name__ == "__main__":
    main()
