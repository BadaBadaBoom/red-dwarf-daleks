# Release checklist

Current version: **0.9.0** (pre-1.0).

## Required before a public 1.0

- [ ] Choose and add a license. The repository currently has no `LICENSE` file.
- [ ] Green CI on the release commit (`cargo fmt`, `cargo check`, `cargo test`).
- [ ] Full five-node campaign victory on the target machine, including Rescue,
      Defend/Repair, Escort + Salvage, Hack + Escape and the Supreme Dalek.
- [ ] High-detail Blender phaser loads, muzzle flash aligns, and the game holds
      60 FPS with vsync on (75 FPS uncapped on the 940MX at 1080p).
- [ ] Fuzzy tribble high/mid/low LODs and all three high-tech crate variants
      load, render and hold 60 FPS with vsync on.
- [ ] All eight Blender Daleks, the Klingon/Gorn warriors, Romulan patrols and
      props load; domes, eyestalks, arms, walk cycles, cape and tail animate;
      HD/LOD handoffs hold the target frame rate with vsync on.
- [ ] Arena side bays, service runs, terminals and decals render without
      blocking spawns, routes or objectives.
- [x] Channel 01 "The Diesel Decks" starts from the menu, all three fuses and
      the Inquisitor can be completed, the reality door ends the level, and
      the Channel 02 thread card appears. Verified by the 21-waypoint patrol and
      autoplay victory runs.
- [ ] Linux audio survives an ALSA underrun or missing output device without
      permanently silencing the game.
- [ ] Objective bearing/distance and the world beacon point at the real
      navigation console, reactor controls or lift in every mission.
- [ ] Stealth run verified: successful data-core slice and alarm/fail-forward path.
- [ ] Faction presence Off / Cameo / Full all boot and complete a run.
- [ ] Settings, scores and campaign save tested with a clean and an existing config.
- [ ] Performance spot-check at 1080p on the HD 620 and 940MX; render scale tested.
- [ ] README, field manual and screenshots match the release build.
- [ ] Desktop entry and icon install correctly via `packaging/install.sh`.
- [ ] Tag the release and attach a Linux binary or source archive.

## Packaging

```bash
./packaging/install.sh
```

Installs the release binary to `~/.local/bin`, the launcher to
`~/.local/share/applications`, and the icon to the hicolor theme. Override
`BIN_DIR`, `APP_DIR` or `ICON_DIR` for a different prefix.

On hybrid-graphics laptops, change the desktop entry's `Exec` line to:

```ini
Exec=prime-run red-dwarf-daleks
```

## Explicitly post-1.0

- Co-op.
- Any online score service or workshop/mod support.
