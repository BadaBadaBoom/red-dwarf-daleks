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

FPS sampled every 2 seconds during a 26-second god-mode autoplay run.

| GPU | Cargo Bay | Drive Room |
| --- | --- | --- |
| Intel HD 620 | 33–40 FPS | 32–38 FPS |
| NVIDIA 940MX via `prime-run` | 60 FPS (vsync cap) | 60 FPS (vsync cap) |

## Windowed 1280×720 (NVIDIA, vsync disabled)

Three-second combat samples through `prime-run`:

| Arena | FPS range |
| --- | --- |
| Cargo Bay | 122–151 FPS |
| Drive Room | 116–147 FPS |

The 940MX has substantial headroom at 1080p; it is normally limited by the
60 Hz presentation interval. The HD 620 is the limiting part at native
resolution. Playing windowed at 1280×720 gives the integrated GPU comfortable
headroom.

## How to check on your machine

1. Open **Settings** and turn **FPS Display** on (it is also visible in the
   playing HUD at the top right).
2. On hybrid-graphics laptops, launch through the discrete GPU:

   ```bash
   prime-run cargo run --release
   ```

3. For automated runs, the bot prints FPS telemetry:

   ```bash
   RD_AUTOPLAY=1 RD_AUTOPLAY_GOD=1 RD_AUTOPLAY_SECS=60 \
     prime-run cargo run --release
   ```

   Each sample includes `fps=`, and the final `AUTO RESULT` line reports
   min/median/max FPS.

The high-detail Dalek and phaser meshes are transformed on the CPU each frame,
so model-heavy scenes are CPU-bound on the integrated GPU. Models behind the
camera are culled before vertex transformation to keep combat frame rates up.
