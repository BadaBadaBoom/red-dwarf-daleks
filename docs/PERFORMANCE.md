# Performance notes

These numbers were measured on the development laptop used for this project.
They are a reference point, not a guaranteed minimum.

## Test machine

| Part | Model |
| --- | --- |
| CPU | Intel Core i7-7500U (2 cores / 4 threads) |
| Integrated GPU | Intel HD Graphics 620 |
| Discrete GPU | NVIDIA GeForce 940MX (2 GB) |
| Display | 1920×1080, 60 Hz |
| OS | Arch Linux, Hyprland/Wayland |

## Fullscreen 1920×1080 (normal gameplay)

FPS sampled during god-mode autoplay runs.

| GPU | FPS |
| --- | --- |
| Intel HD 620 (render scale 75%) | 22–40 FPS, median 35 across a full five-wave run |
| NVIDIA 940MX via `prime-run` | 55–60 FPS, median 60 across a full five-wave run |

With vsync disabled, the 940MX reaches roughly 166–196 FPS. The HD 620 is
GPU-bound at native 1080p early in a run and becomes CPU-bound in the busiest
late waves.

## Render scale (Intel HD 620, fullscreen 1080p)

The **Settings → Render Scale** option renders the 3D scene at a lower internal
resolution and upscales it while keeping the HUD sharp.

| Render scale | FPS (median of three 3-second early-wave samples) |
| --- | --- |
| 100% | 36 FPS |
| 75% | 43 FPS |
| 50% | 43 FPS |

75% is the sweet spot on this machine: it recovers about 20% frame rate in the
early waves without the blur of 50%. Later waves are CPU-bound, so the gain is
smaller there. The 940MX is CPU-bound at these frame rates, so render scale
does not change its performance much.

## Windowed 1280×720

Under a fixed 1280×720 output, the HD 620 settles around 60 FPS in combat
after the first wave; the 940MX is vsync-capped at 60. A full five-node
Mini-Season run on the 940MX (Kryten, Observation/Repair route, Engine Room
finale) finished at a 61 FPS median with 61 kills. With vsync disabled the
940MX reaches 120–150 FPS depending on the arena.

## High-detail Blender phaser

The first-person phaser is now a Blender-authored OBJ embedded at compile time:
**36,636 triangles**, 19,004 exported vertices, 30,296 imported vertices and
3,162 emissive vertices. The source OBJ is 2.1 MB and parses once at startup in
about 40–100 ms.

The existing `draw_model` path transforms and shades every vertex on the CPU
each frame, then flushes the batch. A/B runs on the 940MX at 1920×1080, Engine
Room, seed `1234`, god-mode autoplay, compared the old 1,140-triangle
procedural gun with the high-detail gun:

| | Old 1,140-tri gun | High-detail 36,636-tri gun |
|---|---:|---:|
| Vsync on | 59–60 FPS | 59–60 FPS |
| Vsync off, median | 92 FPS | 75 FPS |
| Vsync off, max | 154 FPS | 107 FPS |

The high-detail gun costs roughly **2.4 ms/frame** in the uncapped test, about
17% of the headroom, but remains well above 60 FPS and is invisible at the 60 Hz
cap. On the integrated HD 620, expect a few FPS lower; if a 60 FPS target there
needs more room, bake the viewmodel shading or decimate to about 20k triangles.
The 36k gun is the current shipping choice.

## Fuzzy tribbles and high-tech crates

The tribble and crate assets are Blender-authored OBJs embedded at compile time.
The tribble ships as three LODs (15,947 / 4,340 / 1,495 triangles); the nearest
tribble within 12 m uses the high mesh, the next four use the mid mesh, and the
rest use the low mesh. The four tint variants are pre-shaded once at startup, so
drawing is a GPU model-matrix push per tribble.

The three crate variants are 13,016–14,712 triangles each with a 1,220–1,444
triangle LOD. Crates within 10 m use the high mesh and the rest use the LOD.
Crate shading is baked once (`gfx::bake_model`) and drawn through a model matrix,
so the CPU does not re-transform or re-shade every crate vertex per frame.

Combined stress test: cargo bay, ten tribbles, high-tech crates, god-mode
autoplay, seed `1234`, 1920×1080 on the 940MX:

| Mode | FPS |
| --- | --- |
| Vsync on | 57–63, median 61 |
| Vsync off | 60–78, median 62 |

At 1280×720 with vsync off the same scene runs at a 93 FPS median (71–135).
That is a modest cost over the phaser-only scene and stays at the 60 Hz cap.

## Rigged faction roster

All twelve enemy kinds now use Blender-authored HD geometry and a rigid part
rig. The eight Daleks are five-part meshes (23.4k triangles for the common
variants, 20.4k–31.4k for the specialists) with procedural low-detail meshes
used at range. The Klingon is 33.9k triangles / 18.0k imported vertices on HD
and 4.9k / 2.9k on LOD; the Gorn is 25.7k / 27.2k on HD and 4.9k / 5.1k on LOD.
The Romulan figures remain 49.9k / 56.1k triangles on HD and 8.0k / 9.4k on LOD.

Each model's parts are transformed on the CPU, then merged into one batched
mesh and one draw call. The rigs drive distance-based walk cycles, dome and
eyestalk tracking, gun/claw aim, recoil, hit flinches, head tracking, the
Romulan cape and the Gorn tail.

Gameplay autoplay (`RD_FACTION_PRESENCE=full`, 1280×720 windowed, 940MX via
PRIME/XWayland, vsync off, 20–30 s runs):

| Arena | FPS |
| --- | --- |
| Observation Deck | 55–78, median 69 |
| Cargo Bay | 50–70, median 60 |

Shorter default-cameo runs measured a 53 FPS median in the Drive Room and 51 in
the Engine Room.

Developer model stress test (`RD_MODEL_TEST=1`, eight HD Daleks + Klingon +
Gorn in one frame) measures 38–47 FPS at the same resolution uncapped. That is
a deliberately extreme all-HD lineup, not a gameplay load. The three-Romulan
showcase (`RD_ROMULAN_TEST=1`) still measures 69–80 FPS, median 74.

Vsync-on frame pacing in the current Hyprland/XWayland session caps even a bare
scene at roughly a 56 FPS median, so the uncapped rows are the useful GPU
comparison. The previous static Romulan build measured 58 FPS uncapped and 38
FPS windowed-vsynced under the same conditions, so the rigged, batched path is
faster as well as animated.

## Channel 01 — The Diesel Decks (redesign)

The rebuilt Red Dwarf vertical slice has seven authored rooms, layered
catwalks/stairs, service loops and 15 secrets. The static deck is **28,496
triangles**, 243 obstacle AABBs and 90 glow billboards; style accents stay under
the +4k triangle / +48 glow parity test budget. Four single-mesh Red Dwarf
creatures, two eight-part guard rigs and the 16.3k-triangle Bazookoid view model
remain.

Final verification used a 1600×900 window with `RD_RENDER_SCALE=0.8` (a
1280×720 3D scene target), the 940MX via `prime-run`, vsync off, and
`RD_AUTOPLAY_GOD=1`. Three full runs (three fuses, Holly holdout, Inquisitor,
reality door) measured:

| Style | FPS min / median / max |
|---|---|
| Original | 52 / 90 / 104 |
| Doom Tech Base | 48 / 74 / 105 |
| Portal Test Chamber | 53 / 77 / 102 |

The medians are above 60 in every style and the final all-style run held
74–90 FPS medians. The minima are boss-transition bursts with several rigged
enemies and particle effects; on this 2 GB 940MX they can dip into the 40s
during a bad burst, so the frame-time target is documented as **median 60+**,
with `RD_RENDER_SCALE=0.7` available for a locked-60 worst-case profile. GPU
clock/thermal state still dominates run-to-run numbers.

To capture the new room set, use `RD_CHANNEL01_SHOTS=<dir>`; it writes nine
HUD-free room PNGs per style. `RD_SHOT_HUD=1` keeps the HUD for gameplay shots.

Linux playback now uses the game’s own ALSA mixer thread, which recovers
underruns and retries a missing device instead of letting quad-snd kill audio.
macroquad’s private audio context is disabled on Linux. The Linux backend adds
no per-frame mesh work; a 15-second autoplay stress run connected the output
device and continued without a quad-snd panic.

## What the renderer does to keep up

- **Automatic model LOD.** Daleks beyond 9.5–12 m (further for the Supreme) use a
  low-detail silhouette mesh; close enemies keep the full Blender-authored
  model. The LOD set is about 9,500 triangles for all eight Dalek variants.
- **Humanoid faction LODs** for the Klingon and Gorn, plus the Romulan HD/LOD
  handoff at 7.5 m.
- **Batched part draws.** Every rigged model's parts are merged into one mesh
  and one draw call per frame.
- **Tribble LODs** (high/mid/low) with a 10-tribble population cap.
- **Crate LODs** and pre-baked static shading.
- **Arena dressing** is appended to the existing static floor/wall/detail/
  emissive meshes; the decal atlas adds one static textured mesh per arena.
- **Channel 01 section culling/LOD:** seven rooms share a 23.5k-triangle static
  set. Polymorph, GELF, Skutter and Wax Droid use HD within 6.5 m; Simulant and
  Inquisitor use their rigged HD parts within 9 m and 20 m respectively. The
  Bazookoid adds one 16.3k-triangle view-model draw.
- **Behind-camera culling** for enemy models.
- **Render scale** for the integrated GPU.

## How to check on your machine

1. Open **Settings** and turn **FPS Display** on (also visible in the playing
   HUD at the top right).
2. If the frame rate is low, set **Render Scale** to 75%.
3. On hybrid-graphics laptops, launch through the discrete GPU:

   ```bash
   prime-run cargo run --release
   ```

4. For automated runs, the bot prints FPS telemetry:

   ```bash
   RD_AUTOPLAY=1 RD_AUTOPLAY_GOD=1 RD_AUTOPLAY_SECS=60 \
     prime-run cargo run --release
   ```

   Each sample includes `fps=`, and the final `AUTO RESULT` line reports
   min/median/max FPS. Set `RD_RENDER_SCALE=0.75` to force a scale for a test
   without changing saved settings.
