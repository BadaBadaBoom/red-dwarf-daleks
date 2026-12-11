# Blender weapon asset

`phaser_hd.obj` / `phaser_hd.mtl` are the optional high-detail first-person
phaser. They are the only external model files in the project; everything else
is built procedurally in `src/models.rs`.

The mesh is embedded into the binary with `include_str!` and parsed by
`src/obj.rs`. It should be triangulated, have normals, and use material names
that map onto the game palette (`body`, `body_dark`, `silver`, `grip`, `tip`,
`amber`, `energy`). Keep the vertex count below 65,535 because macroquad meshes
use `u16` indices.

Current asset: 36,636 triangles, 19,004 exported vertices, 30,296 imported
vertices after normal/material splitting, and 3,162 emissive vertices. The
front-ring center is local `(0.0, 0.058, -0.352)`, matching the game's muzzle
flash anchor. The source OBJ is 2.1 MB; the importer adds about 40-100 ms of
startup parse time.

Regenerate with Blender 5.3+:

```bash
blender --background --python tools/build_phaser.py
```

The script exports the mesh and material file into this directory. No runtime
asset path is needed: `src/assets.rs` reads the OBJ at compile time.
