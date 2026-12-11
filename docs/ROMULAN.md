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

## Rigid-body rig

Macroquad meshes have no skeleton or skin weights, so each variant is exported
as one OBJ containing a named object per rigid body part. Vertices stay in
model space and the game rotates each part around a joint pivot:

```text
pelvis ─┬─ torso ─┬─ head
        │         ├─ arm_l_upper ─ arm_l_fore
        │         ├─ arm_r_upper ─ arm_r_fore ─ gun_r
        │         └─ cape_upper ─ cape_mid ─ cape_lower (commander)
        ├─ leg_l_upper ─ leg_l_lower
        └─ leg_r_upper ─ leg_r_lower
```

`src/romulan.rs` owns the part IDs, pivots and pose math. The walk stride is
driven by actual ground distance, so the feet cannot slide on the spot; torso
roll, head look, arm swing, knee bend, idle breathing and a three-band cape
trail are layered on top. Aiming raises the right arm while the wrist keeps
the disruptor level, firing adds a recoil kick, and hits flinch the torso.
The disruptor bolts spawn from the transformed muzzle rather than a fixed
offset.

The scout has 12 parts. The commander has 15 on HD (cape split into three
overlapping bands) and 13 on LOD (one low-poly cape).

## LODs

| Asset | Parts | Game triangles | Imported vertices | Use |
|---|---:|---:|---:|---|
| `romulan_scout_hd.obj` | 12 | 49,907 | 25,670 | scout within 7.5 m |
| `romulan_scout_lod.obj` | 12 | 8,014 | 4,234 | scout beyond 7.5 m |
| `romulan_commander_hd.obj` | 15 | 56,091 | 28,860 | commander within 7.5 m |
| `romulan_commander_lod.obj` | 13 | 9,426 | 4,956 | commander beyond 7.5 m |

The LODs keep the helmet silhouette, the pointed ears and the uniform colour
blocks. Each part is well under the 65,535-vertex `u16` limit, and the game
merges the transformed parts into one batched draw per Romulan.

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
or `ROMULAN_VIEWS=hero,front,ears,side,commander` to choose previews. Every
variant export also checks the part names, triangle budgets, feet-at-zero
origin and that each joint pivot lies inside its part's bounding box; the
per-part table is written to `target/romulan_preview/parts_report.txt`.

## Validation

```bash
cargo test romulan::                     # rig math and the export contract
cargo test obj::                         # grouped OBJ parser
```

The tests enforce:

- the HD and LOD triangle budgets and the `u16` vertex limit,
- the expected part sets (12 / 12 / 15 / 13) with every joint pivot inside its
  part's bounding box,
- the feet-at-zero origin and 1.78–1.92 m height,
- skin-coloured geometry beyond `|x| = 0.105 m` and above `y = 1.70 m`, which is
  the pointed-ear zone (a build that loses the ears fails CI),
- at least one emissive disruptor/helmet-gem vertex,
- rest-pose rig identity, walk/aim motion, and the transformed muzzle.

## In-game showcase

Set `RD_ROMULAN_TEST=1` with autoplay idle to spawn a scout, a commander and a
second scout in front of the player, facing the camera and holding fire:

```bash
RD_ROMULAN_TEST=1 RD_AUTOPLAY=1 RD_AUTOPLAY_IDLE=1 RD_AUTOPLAY_GOD=1 \
  RD_ARENA=observation prime-run cargo run --release
```

Add `RD_ROMULAN_POSE=walk` or `RD_ROMULAN_POSE=aim` to force a readable walk or
aiming/recoil pose for captures:

```bash
RD_ROMULAN_TEST=1 RD_ROMULAN_POSE=walk RD_WINDOWED=1 \
  RD_WINDOW_SIZE=1280x720 cargo run --release
```
