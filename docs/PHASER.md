# High-detail phaser asset

The first-person Type-II phaser is the one external model in the project. It is
authored in Blender 5.3 by `tools/build_phaser.py`, exported to
`assets/phaser_hd.obj` + `.mtl`, and embedded into the game with `include_str!`.
The other character and prop meshes are also Blender-authored; arena geometry
remains procedural.

## Asset budget

| Metric | Value |
|---|---:|
| Triangles | 36,636 |
| Exported vertices | 19,004 |
| Imported/welded vertices | 30,296 |
| Emissive vertices | 3,162 |
| Source OBJ | 2.1 MB |
| Startup parse | ~40–100 ms |
| Muzzle anchor | local `(0.0, 0.058, -0.352)` |

Macroquad meshes use `u16` indices, so a single mesh must stay below 65,536
vertices. The importer's preflight test enforces this, a 50k triangle budget,
the bounding box, emissive geometry and the muzzle bore centre.

## Regenerate

```bash
blender --background --python tools/build_phaser.py
```

The script writes the OBJ/MTL into `assets/` and preview renders into
`target/phaser_preview/`. It models with Blender Z-up and exports
`forward_axis="NEGATIVE_Z", up_axis="Y"` so the result uses the game frame:
+X right, +Y up, -Z forward.

## Materials

`src/obj.rs` maps material names to the game palette. `tip`, `amber` and `energy`
set `normal.w = 1`, which makes `gfx::draw_model` keep their base colour and skip
normal shading.

| Material | sRGB | Emissive |
|---|---|---|
| `body` | 72,78,84 | no |
| `body_dark` | 40,44,49 | no |
| `silver` | 158,166,172 | no |
| `grip` | 27,28,30 | no |
| `tip` | 255,56,15 | yes |
| `amber` | 255,158,26 | yes |
| `energy` | 64,217,255 | yes |

Material names are matched exactly first, then through ordered fallbacks. Keep
new names in the same family or update `material_style()` in `src/obj.rs`.

## Performance

Measured on the 940MX at 1920×1080, Engine Room, seed 1234, god-mode autoplay:

| | Old 1,140-tri gun | 36,636-tri gun |
|---|---:|---:|
| Vsync on | 59–60 FPS | 59–60 FPS |
| Vsync off, median | 92 FPS | 75 FPS |
| Vsync off, max | 154 FPS | 107 FPS |

The gun costs about 2.4 ms/frame in the uncapped test, but stays above 60 FPS and
is invisible at the 60 Hz cap. If a 60 FPS target on the HD 620 needs more
headroom, either bake the viewmodel shading (draw with a pushed model matrix)
or decimate to roughly 20k triangles.

## Validation

```bash
cargo test obj::tests -- --nocapture
cargo test
```

The preflight test prints the imported vertex/triangle/emissive counts, bbox and
front-ring centre. Re-run it after any Blender export change before committing.
