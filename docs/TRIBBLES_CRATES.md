# Fuzzy tribbles and high-tech crates

These are Blender-authored assets embedded at compile time, like the phaser.
The rest of the character and prop set is also Blender-authored; the arena
geometry remains procedural.

## Tribble LODs

`tools/build_tribble.py` generates a centered furry ball with layered, tapered
hair strands, small eyes and a nose.

| LOD | Triangles | Imported vertices | Use |
|---|---:|---:|---|
| `tribble_hd.obj` | 15,947 | 30,683 | nearest tribble within 12 m |
| `tribble_mid.obj` | 4,340 | 7,862 | next four tribbles |
| `tribble_lod.obj` | 1,495 | 2,087 | remaining/distant tribbles |

The meshes are near-white so the existing per-tribble cream/brown/gray tint
colors the fur. Eyes and glints stay dark/white under the tint. The origin is
the body center, preserving the existing draw offset and petting radius.

## Crate variants

`tools/build_crates.py` generates three unit-sized crates (1.0 x 1.0 x 1.0,
origin at the bottom center):

| Variant | Style | High tris | LOD tris |
|---|---|---:|---:|
| A | armored cargo pod, blue status strips | 13,016 | 1,220 |
| B | server/tech crate, vents and amber ports | 14,712 | 1,444 |
| C | hazmat crate, warning strips and pressure valve | 13,876 | 1,440 |

The cargo bay and the fixed arena crates use `World.crate_instances` with the
original collision AABBs. High meshes are pre-shaded once (`gfx::bake_model`)
and drawn through a model matrix (`gfx::draw_model_baked`), so the CPU does not
re-transform every crate vertex each frame. Crates within 10 m use the high
mesh; the rest use the LOD.

## Regenerate

```bash
blender --background --python tools/build_tribble.py
blender --background --python tools/build_crates.py
```

Both scripts write into `assets/` and render previews into `target/` (or the
configured preview directory).

## Validation

```bash
cargo test tribbles::tests::embedded_tribble_budgets
cargo test obj::tests::embedded_crates_fit_budget_and_bounds
```

The tribble test enforces the three LOD budgets; the crate test enforces the
unit bbox, triangle budgets and u16 limits.
