# High-detail Romulan patrols

The Romulan scout and commander are Blender-authored models embedded at compile
time, like the phaser, tribbles and crates. They replace the old procedural
Romulan meshes in `EnemyKind::RomulanScout` and `EnemyKind::RomulanCommander`.

## Design

The models are a TOS-era Romulan patrol:

- A dark olive helmet with a raised central crest, bronze brow band, side seams,
  rivets, back vents and a flared neck guard.
- A narrow face opening with a strong brow, amber eyes, a straight nose and a
  thin mouth.
- **Large, angled pointed ears.** Each ear is a tapered leaf mesh mounted on the
  helmet side and rotated outward by 24°, with a raised helix and a recessed
  dark inner ear. The ears are deliberately outside the helmet shell so they
  read from the front as well as the side.
- A layered olive tunic with bronze chest ribs, collar, belt, skirt panels,
  shoulder pauldrons, bracers and boots.
- A compact Romulan disruptor with a flared muzzle and green emitter.
- The commander adds a floor-length cape with a bronze hem, a shoulder mantle,
  a helmet gem and a taller crest.

The origin is at the feet, centred in X/Y, facing game +Z. The model is 1.84 m
tall including the helmet crest.

## LODs

| Asset | Game triangles | Imported vertices | Use |
|---|---:|---:|---|
| `romulan_scout_hd.obj` | 49,907 | 25,670 | scout within 7.5 m |
| `romulan_scout_lod.obj` | 8,292 | 4,432 | scout beyond 7.5 m |
| `romulan_commander_hd.obj` | 54,763 | 28,108 | commander within 7.5 m |
| `romulan_commander_lod.obj` | 9,396 | 4,978 | commander beyond 7.5 m |

The LODs keep the helmet silhouette, the pointed ears and the uniform colour
blocks. All four meshes are well under the 65,535-vertex `u16` limit.

## Materials

The palette is mapped in `src/obj.rs`:

`romulan_uniform`, `romulan_uniform_light`, `romulan_uniform_dark`,
`romulan_bronze`, `romulan_bronze_dark`, `romulan_leather`,
`romulan_helmet`, `romulan_helmet_light`, `romulan_helmet_dark`,
`romulan_skin`, `romulan_skin_dark`, `romulan_shadow`, `romulan_hair`,
`romulan_eye`, `romulan_iris`, `romulan_pupil`, `romulan_lip`,
`romulan_cape`, `romulan_cape_trim`, and emissive `romulan_energy`.

## Regenerate

```bash
blender --background --python tools/build_romulan.py
```

The script writes the four OBJ/MTL pairs into `assets/` and previews into
`target/romulan_preview/`. Set `ROMULAN_NO_RENDER=1` for an export-only pass,
or `ROMULAN_VIEWS=hero,front,ears,side,commander` to choose previews.

## Validation

```bash
cargo test obj::tests::embedded_romulans_fit_budget_and_have_pointed_ears
```

The test enforces:

- the HD and LOD triangle budgets and the `u16` vertex limit,
- the feet-at-zero origin and 1.78–1.92 m height,
- skin-coloured geometry beyond `|x| = 0.105 m` and above `y = 1.70 m`, which is
  the pointed-ear zone (a build that loses the ears fails CI),
- at least one emissive disruptor/helmet-gem vertex.

## In-game showcase

Set `RD_ROMULAN_TEST=1` with autoplay idle to spawn a scout, a commander and a
second scout in front of the player, facing the camera and holding fire:

```bash
RD_ROMULAN_TEST=1 RD_AUTOPLAY=1 RD_AUTOPLAY_IDLE=1 RD_AUTOPLAY_GOD=1 \
  RD_ARENA=observation prime-run cargo run --release
```
