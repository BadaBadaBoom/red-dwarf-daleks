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

## What the renderer does to keep up

- **Automatic model LOD.** Daleks beyond 9.5–12 m (further for the Supreme) use a
  low-detail silhouette mesh; close enemies keep the full high-detail model.
  The LOD set is about 9,500 triangles for all eight Dalek variants, versus
  roughly 126,000 for the full set.
- **Behind-camera culling** for enemy models.
- **Capped tribble population** (10) with a low-poly mesh.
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
