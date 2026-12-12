# Blender-authored assets

Every character, prop and weapon mesh in the game is authored in Blender and
embedded into the binary with `include_str!`. There are no runtime model files.
The procedural arena geometry and effects remain in code.

All meshes are triangulated, have normals and no UVs. Material names map onto
the game palette in `src/obj.rs`; vertices use macroquad's `u16` indices, so
every imported mesh must stay below 65,535 vertices.

## Phaser

`phaser_hd.obj` / `phaser_hd.mtl` are the first-person Type-II phaser. It is
36,636 triangles and 19,004 exported vertices (30,296 after normal/material
splitting), with 3,162 emissive vertices. The front-ring centre is local
`(0.0, 0.058, -0.352)`, matching the game's muzzle anchor.

Regenerate with `blender --background --python tools/build_phaser.py`.

## Tribbles

`tools/build_tribble.py` generates a furry ball with layered hair, eyes and a
nose:

| Asset | Triangles | Imported vertices | Use |
|---|---:|---:|---|
| `tribble_hd.obj` | 15,947 | 30,683 | nearest tribble |
| `tribble_mid.obj` | 4,340 | 7,862 | next four |
| `tribble_lod.obj` | 1,495 | 2,087 | distant |

## Crates

`tools/build_crates.py` generates three unit-sized crate variants. Each has a
high and a low mesh:

| Variant | HD triangles | LOD triangles |
|---|---:|---:|
| Armored cargo pod | 13,016 | 1,220 |
| Server/tech crate | 14,712 | 1,444 |
| Hazmat crate | 13,876 | 1,440 |

## Romulan patrol

`tools/build_romulan.py` generates the helmeted scout and caped commander with
large pointed ears. The game rotates the named parts around joint pivots and
batches them into one draw per Romulan.

| Asset | Parts | Game triangles | Imported vertices |
|---|---:|---:|---:|
| `romulan_scout_hd.obj` | 12 | 49,907 | 25,670 |
| `romulan_scout_lod.obj` | 12 | 8,014 | 4,234 |
| `romulan_commander_hd.obj` | 15 | 56,091 | 28,860 |
| `romulan_commander_lod.obj` | 13 | 9,426 | 4,956 |

## Dalek variants

`tools/build_daleks.py` generates the eight HD Dalek variants. Each OBJ has
five named parts: `body`, `dome`, `eyestalk`, `arm_gun`, `arm_plunger`. The
game keeps the small procedural LOD meshes for distant Daleks.

| Asset | Triangles | Imported vertices | Variant tell |
|---|---:|---:|---|
| `dalek_drone_hd.obj` | 23,364 | 19,227 | bronze/gold standard |
| `dalek_silver_hd.obj` | 23,364 | 19,227 | silver, blue eye |
| `dalek_special_hd.obj` | 23,364 | 19,227 | red, orange eye |
| `dalek_supreme_hd.obj` | 23,364 | 19,227 | black/gold, green eye |
| `dalek_recon_hd.obj` | 20,652 | 17,488 | smaller, antenna |
| `dalek_heavy_hd.obj` | 30,472 | 25,633 | heavy armour, twin cannon |
| `dalek_sentinel_hd.obj` | 31,436 | 26,517 | heavy armour, shield |
| `dalek_marksman_hd.obj` | 20,432 | 17,371 | long barrel, scope |

Pivots are in game axes (+Y up, +Z forward), origin at the base:

| Part | Pivot |
|---|---|
| `body` | `(0, 0, 0)` |
| `dome` | `(0, 1.300, 0)` |
| `eyestalk` | `(0, 1.400, 0.070)` |
| `arm_gun` | `(-0.245 × girth, 1.020, 0.110)` |
| `arm_plunger` | `(0.245 × girth, 1.020, 0.110)` |

The gun arm is on the Dalek’s right (the player’s left when facing it), matching
the classic silhouette. The bolt muzzle is the negative-X barrel tip.

## Klingon and Gorn

`tools/build_klingon.py` and `tools/build_gorn.py` generate HD and LOD part
meshes for the TOS faction warriors.

| Asset | Parts | Triangles | Imported vertices | Height |
|---|---:|---:|---:|---:|
| `klingon_hd.obj` | 12 | 33,949 | 18,001 | 1.789 m |
| `klingon_lod.obj` | 12 | 4,895 | 2,914 | 1.788 m |
| `gorn_hd.obj` | 13 | 25,680 | 27,150 | 2.126 m |
| `gorn_lod.obj` | 13 | 4,924 | 5,134 | 2.122 m |

The Klingon holds a disruptor in the right hand and carries a bat'leth on its
back; the Gorn has a two-part tail. Both share the humanoid rig in
`src/humanoid.rs` for walking, aiming, recoil, hit flinches and head tracking.

## Red Dwarf Channel 01 creatures and guards

`tools/build_rd_creatures.py` and `tools/build_rd_guards.py` add the six
Channel 01 enemies. Polymorph, GELF, Rogue Skutter and Wax Droid are single-mesh
HD/LOD models with feet/base origins and +Z forward. Simulant and Inquisitor are
eight-part rigid rigs (`torso`, `head`, `arm_l`, `arm_r`, `gun`, `leg_l`,
`leg_r`, `pelvis`) loaded by `src/rdguard.rs`; their combined bounds and triangle
budgets are unchanged.

| Asset | Triangles | Imported vertices | Height |
|---|---:|---:|---:|
| `rd_polymorph_hd.obj` | 10,852 | 5,650 | 1.18 m |
| `rd_polymorph_lod.obj` | 2,456 | 1,420 | 1.18 m |
| `rd_gelf_hd.obj` | 12,196 | 6,468 | 2.06 m |
| `rd_gelf_lod.obj` | 3,780 | 2,204 | 2.06 m |
| `rd_skutter_hd.obj` | 7,532 | 5,268 | 0.77 m |
| `rd_skutter_lod.obj` | 2,380 | 1,930 | 0.77 m |
| `rd_simulant_hd.obj` | 21,958 | 11,441 | 2.12 m |
| `rd_simulant_lod.obj` | 4,772 | 2,548 | 2.12 m |
| `rd_wax_droid_hd.obj` | 14,702 | 7,663 | 1.88 m |
| `rd_wax_droid_lod.obj` | 3,662 | 1,959 | 1.88 m |
| `rd_inquisitor_hd.obj` | 27,850 | 14,207 | 2.70 m |
| `rd_inquisitor_lod.obj` | 6,848 | 3,558 | 2.70 m |

Materials use the `rd_*` palette mapped in `src/obj.rs`. The Inquisitor is the
Channel 01 boss; the Simulant is ranged; Polymorph, GELF, Wax Droid and Skutter
use close-range/melee behaviour.

### Rigged guard pivots

| Joint | Simulant | Inquisitor |
|---|---|---|
| hip_l | `(-0.152, 1.000, 0.000)` | `(-0.140, 1.390, 0.000)` |
| hip_r | `(+0.152, 1.000, 0.000)` | `(+0.140, 1.390, 0.000)` |
| shoulder_l | `(-0.370, 1.475, 0.010)` | `(-0.470, 1.855, 0.000)` |
| shoulder_r | `(+0.370, 1.475, 0.010)` | `(+0.470, 1.855, 0.000)` |
| neck / head | `(0.000, 1.620, -0.005)` | `(0.000, 1.800, -0.010)` |
| gun grip | `(+0.065, 1.141, 0.300)` | `(+0.535, 1.300, 0.145)` |
| muzzle | `(+0.055, 1.212, 0.843)` | `(+0.535, 2.430, 0.260)` |

The game animates the legs and counter-swinging arms while walking, lifts the
arms when aiming, and rotates/translates the gun or staff around its grip on
recoil. The Simulant fires a shotgun; the Inquisitor fires from the staff head.

## Red Dwarf Bazookoid

`tools/build_bazookoid.py` authors the Channel 01 first-person weapon. It is a
single hard-surface OBJ with a thick receiver, two grips, a reinforced barrel,
glowing energy coils, hazard-yellow accents and a flared muzzle.

| Asset | Triangles | Verts | Length | Bbox x / y / z |
|---|---:|---:|---:|---|
| `bazookoid_hd.obj` | 16,252 | 8,654 | 0.886 m | `-0.0845..+0.0940 / +0.0002..+0.2960 / -0.6595..+0.2260` |

Muzzle direction is -Z and up is +Y, matching `assets/phaser_hd.obj`. The game
mounts it lower and farther right than the phaser, uses a slower fire cadence,
and fires a heavier bolt with splash damage and a dedicated discharge sound.

## Props

`tools/build_props.py` generates six static props. Draw origins and heights are
kept compatible with the existing pickups:

| Asset | Triangles | Imported vertices | Bounds / origin |
|---|---:|---:|---|
| `medkit_hd.obj` | 1,580 | 1,440 | x ±0.20, y 0..0.36, z ±0.16 |
| `salvage_crate_hd.obj` | 2,136 | 1,832 | x ±0.26, y 0..0.44, z ±0.22 |
| `canary_hd.obj` | 5,880 | 3,978 | feet origin, 1.895 m |
| `rimmer_decoy_hd.obj` | 5,080 | 3,288 | feet origin, 1.836 m |
| `kryten_drone_hd.obj` | 4,040 | 2,214 | y 0.15..0.90, x/z ±0.30 |
| `escort_drone_hd.obj` | 2,840 | 1,840 | y 0.07..0.89, x/z ±0.35 |

## Regenerate

```bash
blender --background --python tools/build_phaser.py
blender --background --python tools/build_tribble.py
blender --background --python tools/build_crates.py
blender --background --python tools/build_romulan.py
DALEKS_NO_RENDER=1 blender --background --python tools/build_daleks.py
KLINGON_NO_RENDER=1 blender --background --python tools/build_klingon.py
GORN_NO_RENDER=1 blender --background --python tools/build_gorn.py
PROPS_NO_RENDER=1 blender --background --python tools/build_props.py
RD_CREATURES_NO_RENDER=1 blender --background --python tools/build_rd_creatures.py
RD_GUARDS_NO_RENDER=1 blender --background --python tools/build_rd_guards.py
blender --background --python tools/build_bazookoid.py
```

The scripts write OBJ/MTL pairs into `assets/` and previews/reports into
`target/*_preview/`. Every generator validates part names, triangle budgets,
feet-at-zero origins and that each joint pivot lies inside its part bbox.

## Validation

```bash
cargo test dalek:: humanoid:: obj:: rdguard:: romulan::
```

The tests enforce the part sets, HD/LOD triangle budgets, the `u16` vertex
limit, origins and heights, pivot containment, the grouped-OBJ parser, and the
pointed-ear/emissive geometry checks.
