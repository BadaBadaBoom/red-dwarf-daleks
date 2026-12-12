# RED DWARF // DALEK INCURSION

[![CI](https://github.com/BadaBadaBoom/red-dwarf-daleks/actions/workflows/ci.yml/badge.svg)](https://github.com/BadaBadaBoom/red-dwarf-daleks/actions/workflows/ci.yml)

A small first-person 3D shooter written in Rust with [macroquad](https://macroquad.rs/).
You are the last crew member on the mining ship *Red Dwarf*. A Dalek boarding pod has
breached the ship, and you must hold one of four arenas for five assault waves
before the drive room can vent the incursion. In the Drive Room, the Daleks converge
on the navigation console during the second wave — hold it for 32 seconds or lose the
ship's guidance system.

Almost everything is generated in code at startup: the arena geometry, wall
textures, particle effects, the custom dot-matrix display typeface, the 1970s
hard-rock soundtrack and all sound effects. The first-person phaser and Channel
01 Bazookoid, the fuzzy tribbles, the three high-tech crate variants, the Romulan
patrols, all eight Daleks, the Klingon and Gorn warriors and the prop set are
authored in Blender,
exported to OBJ, and embedded into the binary at compile time. No runtime asset
files are needed. (Paragraph body copy uses macroquad's embedded UI font.)

![Welcome screen](screenshots/welcome.jpg)

## Features

- **Wave-based FPS combat** across four procedural arenas: the cargo bay, the
  Drive Room, the Observation Deck and the Engine Room.
- **Channel 01 — The Diesel Decks**: the first playable multiverse level, rebuilt
  as a layered vertical slice. Seven authored spaces with signature landmarks,
  catwalks and service loops: the Cargo Bay container cathedral, the four-bunk
  warren, the starfield Observation Deck, the working Laundry, the Galley curry
  kitchen, the Drive Room holdout and the reactor Engine Room. Three decoder
  fuses, a marked Holly install pad, the Inquisitor boss, a reality-door exit,
  15 tracked secrets and a Hull/SECRETS HUD. Polymorph, Simulant, GELF, Wax Droid,
  Rogue Skutter and Inquisitor enemies, with no cross-show spawns.
- **Style Lab with semantic surfaces**: two alternate art passes for Channel 01 —
  a Doom-inspired **Tech Base** and a Portal-inspired **Test Chamber** — picked
  from the title menu or `RD_DECK_STYLE`. Geometry is authored by semantic
  `SurfaceRole` and room, not mesh index, so all three passes share collision,
  doors, fuses, secrets, boss and exit while changing materials, palette, glow
  colour and non-blocking accent geometry. The original Diesel Decks pass is the
  default.
- **Mini-Season campaign**: choose a crew member, follow a five-node deck map and
  complete Rescue, Defend, Repair, Escort, Salvage, Hack and Escape missions
  before the Engine Room finale. Checkpoints save between nodes, and the route branches at node two.
- **Crew select**: Lister, Rimmer, the Cat and Kryten are all playable.
  Lister brings hull and fire rate; Rimmer brings damage resistance and a **Q**
  hologram decoy; the Cat brings speed and a **Q** claw swipe; Kryten brings hull
  and a **Q** repair drone. Each starts with a free class upgrade and calls out
  when the hull is critical.
- **Starfleet Salvage**: a TOS-inspired layer with Klingon, Romulan and Gorn
  patrols, a “STARFLEET SURPLUS” placard in the cargo bay, and a **Faction
  Presence** setting (Off / Cameo / Full Cold War) in Settings. Patrols trade
  fire with nearby Daleks first, then turn on you once the Daleks are gone.
  Fight beside a patrol to build a truce; a truce patrol fires faster and is
  marked green on the HUD. Shoot one and its whole faction turns hostile for the
  rest of the run. Faction kills sometimes leave a gold Starfleet salvage crate
  worth 150 points.
- **Between-wave upgrade draft**: choose one of three stacked field upgrades (damage,
  fire rate, piercing, explosive rounds, speed, armour, damage resistance, crits,
  repair-on-kill, plus class-specific cards for each crew member) to shape each run.
- **Dalek enemies**: bronze drones, silver Daleks, Special Weapons Daleks, fast
  self-destructing Recon Daleks, mortar-lobbing Heavy Weapons Daleks, shield-bearing
  Sentinel Daleks and laser-sighting Marksman Daleks, plus a Supreme Dalek boss that
  deploys escorts and enrages as its hull degrades.
- **Tribbles**: a harmless furry infestation that rolls out of the vents, breeds up
  to a cap, soaks the occasional Dalek bolt, and can be petted for a small score
  bonus. A wave-3 tide event announces the infestation.
- **Canary rescue**: the campaign opens with a trapped Canary pinned in Cargo Bay 3.
  Hold the rescue zone for 14 seconds while Daleks contest it; freeing them scores
  300 points, patches 15 hull and drops a medkit.
- **Console defence objective**: in the Drive Room, wave 2 becomes a 32-second holdout
  around the navigation console. Daleks push the point, progress pauses while they
  contest it, and reinforcements arrive until the console is secured.
- **Engine Room hazards**: Holly warns before coolant vents erupt during the finale.
  Steam bursts scald anything standing on the vent.
- **Cargo salvage**: once the escort drone reaches the bay door, three Starfleet
  salvage crates are scattered across the cargo bay. Recover all three before the
  drone extracts; a 60-second window prevents a stall if one is unreachable.
- **Reactor meltdown escape**: completing the Hack objective starts a 20-second
  meltdown. Run across the Engine Room to the lift, hold it for 3 seconds, and get
  out before the reactor blows.
- **Combo scoring**: chain kills quickly to build a score multiplier; taking damage
  cuts it back down.
- **Proximity scanner**: the bottom-centre HUD radar tracks nearby hostiles, the
  navigation console and the current objective.
- **Objective navigation**: the top-centre objective panel shows a live bearing
  arrow and distance, and active objectives project a tall world-space beacon
  over the actual console or lift. The Engine Room reactor controls, Observation
  Deck gallery desk and Drive Room navigation console are real, reachable
  anchors rather than player-relative guesses.
- **High-detail TOS-style Type-II phaser**: a Blender-authored hard-surface view
  model with panel lines, emitter rings, trigger and energy cell, embedded at
  compile time. Hitscan beam, recoil, muzzle flash and an eyestalk damage bonus;
  missed beams ricochet off walls, posts and crates with tracer deflection.
- **Level-specific weapons**: Channel 01 replaces the phaser with the
  Blender-authored **Bazookoid**, a heavy two-handed energy rifle with a slower
  cadence, stronger recoil, splash damage and its own discharge report.
  `PlayerWeapon::for_channel` is the per-level weapon hook for later channels.
- **Rigged Red Dwarf guards**: the Simulant and Inquisitor are exported as eight
  rigid parts with hip, shoulder, head, gun-grip and muzzle pivots. Both walk,
  track the player, raise their weapon and kick the gun or staff on every shot.
  The other four Red Dwarf creatures remain single-mesh whole-body animations.
- **Six enemy attack voices**: Polymorph, Simulant, GELF, Wax Droid, Rogue Skutter
  and Inquisitor each have a distinct synthesized attack sound.
- **Readable Channel 01 HUD**: small level text is 25% larger, the Holly install
  pad is marked on the floor, and the objective changes from “MOVE WITHIN 4 M OF
  HOLLY” to “INSTALLING” with a countdown once you are in range.
- **Fuzzy high-res tribbles**: Blender-authored fur geometry with high/mid/low LODs,
  tinted per tribble and drawn with a close-range detail budget.
- **High-tech cargo crates**: three Blender-authored armored/server/hazmat variants
  with emissive status strips, replacing the old box crates across the arenas.
- **High-detail Romulan patrols**: Blender-authored helmeted scouts and caped
  commanders with large pointed ears, bronze trim and disruptors, plus high/low
  LODs and a close-range detail budget. A rigid part rig drives a distance-based
  walk cycle, aimed disruptor fire, recoil, hit flinches and a trailing cape.
- **Blender-authored Dalek roster**: all eight Daleks — Drone, Silver, Special,
  Supreme, Recon, Heavy, Sentinel and Marksman — now use five-part HD meshes
  with rotating domes, tracking eyestalks, recoiling gun arms and the existing
  procedural low-detail meshes at range.
- **Blender-authored Klingon and Gorn**: HD/LOD warriors with a shared humanoid
  rig for walking, disruptor aim, bat'leth carry, claws, tail sway and hit
  reactions, replacing the old 2–3k-triangle procedural meshes.
- **Blender-authored props**: detailed medkits, salvage crates, the Canary,
  Rimmer's hologram, Kryten's drone and the escort drone.
- **Living arenas**: partitioned side bays, short service runs, extra terminals,
  lockers, barrels, cable runs, vents, extinguishers and painted maintenance
  decals, with small references to Red Dwarf, Star Trek, Doctor Who and other
  science-fiction shows.
- **Performance controls**: an optional render scale (100/75/50%) for integrated
  GPUs, plus automatic behind-camera culling and a capped tribble population.
- **Code-generated world and effects**: procedural arena geometry, pixel-painted
  textures, animated glow billboards, generated rock music and synthesized SFX.
- **Resolution-independent UI**: the interface is authored on a 1920×1080 canvas and
  scales to the window, from 720p laptops to 4K desktops.
- **A complete screen flow**: Welcome, Mini-Season Crew Select, Deck Map, Mission Briefing,
  Field Manual, Settings, Service Record, Playing, Pause, Wave Intermission, Game Over
  and Victory.
- **Persistent settings and a local top-8 score table** in the platform config folder.
- **Optional on-screen FPS counter**, toggled from Settings.
- **Three difficulties**: Cadet, Standard and Exterminate.
- Cross-platform: Linux, Windows and macOS wherever macroquad can run.

## Build and run

Rust stable is required.

```bash
cargo run --release
```

The first full build takes a few minutes; later launches are fast. The game starts
fullscreen. To play windowed, press `Esc`, open **Settings**, and turn **Fullscreen**
off. The same screen has an **FPS Display** toggle if you want a live counter while
playing, a **Render Scale** option (100/75/50%) if you need more frame rate on an
integrated GPU, and a **Faction Presence** setting for the TOS cameo layer. 75% is a
good starting point at 1080p.

The title screen offers two ways to play:

- **MINI-SEASON** — the campaign prototype: choose a crew member, follow the deck
  map through Cargo Bay (rescue the Canary) → Drive Room or Observation Deck →
  Escort + Salvage → Hack + Escape → Engine Room → Supreme Dalek finale, and
  complete the missions. Checkpoints save between nodes; select MINI-SEASON again
  to continue.
- **FREE PLAY** — the original five-wave arena rotation.
- **STEALTH RUN** — press `T` at the title screen: infiltrate the Observation Deck,
  stay out of the Sentinel's searchlight, and slice the data core. If the detection
  meter fills, the alarm turns the run into a normal fight.

To install it as a desktop app for the current user:

```bash
./packaging/install.sh
```

That builds the release binary and installs the binary, desktop entry and icon under
`~/.local`. Override `BIN_DIR`, `APP_DIR` or `ICON_DIR` if you use a different prefix.

On hybrid-graphics laptops, launch through `prime-run` to use the discrete GPU:

```bash
prime-run cargo run --release
```

Measured frame rates and the test method are in
[docs/PERFORMANCE.md](docs/PERFORMANCE.md). Campaign pacing and the crew/route
matrix are in [docs/BALANCE.md](docs/BALANCE.md).

### Platform notes

- **Linux**: the audio backend needs ALSA headers at build time. On Arch install
  `alsa-lib`; Debian/Ubuntu `libasound2-dev`; Fedora `alsa-lib-devel`. If you use a
  tiling window manager, keep fullscreen enabled or float the window to a 16:9 tile;
  the UI scales to any window but looks best in widescreen.
- **Windows/macOS**: install Rust with rustup and the usual platform C/C++ build
  tools; no extra libraries or asset files are needed.
- **Audio** is generated into memory at launch, so the first frame may take a fraction
  of a second longer than later frames.

## Controls

| Input | Action |
| --- | --- |
| `W A S D` | Move / strafe |
| Mouse | Look |
| Left mouse button | Fire phaser |
| `Shift` | Sprint |
| `Space` | Jump |
| `Esc` | Pause / back |
| Arrow keys | Look in combat; navigate menus |
| `Enter` / `Space` | Confirm menus; install the highlighted upgrade |
| `1` `2` `3` between waves | Install that field upgrade |
| `Q` | Class ability: Rimmer decoy, Cat claw swipe, Kryten repair drone |
| `T` at title | Start a Stealth run |
| `←` / `→` in Settings | Adjust values |

Mouse look uses relative movement and is the primary way to aim; the arrow keys are a
fallback if pointer capture is unavailable. Aim for the Dalek eyestalk for double damage.
Plasma bolts can be strafed and blocked by cargo crates. Recon Daleks close in and
detonate, while Heavy Weapons Daleks lob arcing mortars. Sentinel Daleks shield their
front — flank them or hit the eyestalk. Marksman Daleks paint a red laser before
firing; keep moving. Phaser misses leave a visible ricochet tracer and sparks. Tribbles
are harmless: pet them for a small score bonus, and they can soak a stray Dalek bolt.
Klingon, Romulan and Gorn patrols shoot the Daleks first; when the Daleks are gone,
they turn their guns on you.
Hull patches restore 28 integrity; the bay restores 22 between waves. Choose an
upgrade after every wave and survive all five to win. In the Drive Room, keep Daleks
out of the navigation console's 5 m capture ring during wave 2 for 32 seconds; progress
slows while they contest it.

## Screenshots

| | |
| --- | --- |
| ![Observation Deck](screenshots/gameplay.jpg) | ![Starfleet Salvage](screenshots/salvage.jpg) |
| ![Crew select](screenshots/crew_select.jpg) | ![Deck map](screenshots/deck_map.jpg) |
| ![Engine Room](screenshots/engine_room.jpg) | ![Hologram decoy](screenshots/hologram_decoy.jpg) |
| ![Canary rescue](screenshots/rescue.jpg) | ![Console defence](screenshots/objective.jpg) |
| ![Field manual](screenshots/help.jpg) | ![Intermission draft](screenshots/intermission.jpg) |
| ![Victory](screenshots/victory.jpg) | ![Settings](screenshots/settings.jpg) |
| ![Cargo salvage](screenshots/salvage_mission.jpg) | ![Escape meltdown](screenshots/escape.jpg) |
| ![Faction truce](screenshots/truce.jpg) | ![Stealth run](screenshots/stealth.jpg) |
| ![High-detail phaser](screenshots/phaser_hd.jpg) | ![Blender phaser source](screenshots/phaser_blender.jpg) |
| ![High-tech crates](screenshots/high_tech_crates.jpg) | ![Fuzzy tribbles](screenshots/fuzzy_tribbles.jpg) |
| ![Fuzzy tribble source](screenshots/tribble_blender.jpg) | ![Crate source](screenshots/crates_blender.jpg) |
| ![Romulan source](screenshots/romulan_blender.jpg) | ![Pointed ears](screenshots/romulan_ears.jpg) |
| ![Romulan commander](screenshots/romulan_commander.jpg) | ![Romulan walk cycle](screenshots/romulan_ingame.jpg) |
| ![Romulan disruptor aim](screenshots/romulan_aim.jpg) | ![Faction lineup](screenshots/factions_lineup.jpg) |
| ![Faction aim pose](screenshots/factions_aim.jpg) | ![Cargo Bay side bay](screenshots/arena_alcove.jpg) |
| ![Observation Deck terminal](screenshots/arena_terminal.jpg) | ![Drive Room service run](screenshots/arena_corridor.jpg) |
| ![Cargo Bay 3 loading cathedral](screenshots/channel01_cargo.jpg) | ![Cargo claw and gantry](screenshots/channel01_cargo_claw.jpg) |
| ![Bunk Room](screenshots/channel01_bunk.jpg) | ![Observation Deck](screenshots/channel01_observation.jpg) |
| ![Laundry](screenshots/channel01_laundry.jpg) | ![Galley](screenshots/channel01_galley.jpg) |
| ![Drive Room](screenshots/channel01_drive.jpg) | ![Engine Room reactor](screenshots/channel01_engine.jpg) |
| ![Channel 01 HUD](screenshots/channel01_hud.jpg) | ![Channel 01 enemies](screenshots/channel01_enemies.jpg) |
| ![Rigged Simulant and Inquisitor](screenshots/channel01_guards.jpg) | ![Bazookoid](screenshots/bazookoid.jpg) |
| ![Style Lab](screenshots/style_lab.jpg) | ![Doom-inspired Tech Base](screenshots/channel01_style_doom.jpg) |
| ![Portal-inspired Test Chamber](screenshots/channel01_style_portal.jpg) | |
| ![Game over](screenshots/game_over.jpg) | |

## How it is put together

| File | Purpose |
| --- | --- |
| `src/main.rs` | Screen state machine, 2D UI, menu navigation, capture/autoplay helpers |
| `src/campaign.rs` | Mini-Season crew, deck-map route, mission definitions and checkpoint save |
| `src/game.rs` | Player, enemy AI, projectiles, ricochets, waves, upgrades, objectives, Channel 01 state, crew abilities, scoring, HUD |
| `src/upgrades.rs` | Field-upgrade definitions and card presentation data |
| `src/world.rs` | Procedural arena layouts, the authored seven-room Diesel Decks with semantic surface roles, catwalks/stairs, secrets, side bays/corridors, crate instances, layered collision, raycasting, pathfinding and spawn markers |
| `src/models.rs` | EnemyKind/Faction taxonomy, procedural Dalek LODs, Klingon/Gorn fallbacks and legacy prop builders |
| `src/tribbles.rs` | Fuzzy tribble LOD system, spawning, petting, fluff and bolt absorption |
| `src/obj.rs` | Dependency-free grouped-OBJ importer and material palette for all embedded assets |
| `src/dalek.rs` | Dalek rigid-part IDs, pivots, dome/eyestalk/arm pose math and muzzle transform |
| `src/humanoid.rs` | Shared Klingon/Gorn part rig, walk/aim/recoil/tail pose math and muzzle transform |
| `src/romulan.rs` | Romulan rigid-part IDs, joint pivots, walk/aim/recoil pose math and muzzle transform |
| `src/rdguard.rs` | Simulant/Inquisitor eight-part rig, joint pivots, walk/aim/recoil pose math and muzzle transform |
| `assets/phaser_hd.obj` | Blender-authored high-detail phaser, embedded at compile time |
| `assets/bazookoid_hd.obj` | Blender-authored Channel 01 Bazookoid view model, embedded at compile time |
| `assets/dalek_*_hd.obj` | Eight Blender-authored Dalek variants, five named parts each |
| `assets/rd_*_hd.obj` | Six Blender-authored Channel 01 Red Dwarf enemies, HD/LOD; Simulant/Inquisitor are multi-part rigs |
| `assets/klingon_*.obj`, `assets/gorn_*.obj` | Blender-authored Klingon and Gorn HD/LOD part meshes |
| `assets/*_hd.obj` | Blender-authored Romulan, tribble, crate and prop meshes |
| `tools/build_daleks.py` | Blender 5.3 generator for the eight Dalek variants |
| `tools/build_klingon.py`, `tools/build_gorn.py` | Blender 5.3 generators for the faction warriors |
| `tools/build_props.py` | Blender 5.3 generator for the medkit, salvage crate, Canary, Rimmer decoy and drones |
| `tools/build_rd_creatures.py` | Blender 5.3 generator for the Polymorph, GELF and Rogue Skutter |
| `tools/build_rd_guards.py` | Blender 5.3 generator for the multi-part Simulant/Inquisitor rigs and the Wax Droid |
| `tools/build_phaser.py` | Blender 5.3 generator for the phaser asset |
| `tools/build_bazookoid.py` | Blender 5.3 generator for the Channel 01 Bazookoid |
| `tools/build_romulan.py` | Blender 5.3 generator for the Romulan patrol models |
| `src/gfx.rs` | Mesh builder, vertex lighting, transformed model drawing, baked static crates, billboards |
| `src/textures.rs` | Pixel-generated metal, grating, crates, signage, starfield, engine-room textures, glow and vignette maps |
| `src/audio.rs` | Procedural 1970s rock loop, ambient engine loop, all SFX, WAV encoding, and the recovering Linux ALSA mixer |
| `src/font.rs` | Hand-drawn 5×7 stencil/dot-matrix font and in-texture stamping |
| `src/ui.rs` | Menu widget, panels, scanlines, starfield, 2D Dalek schematic |
| `src/settings.rs` | Cross-platform config paths, persisted settings and score table |
| `src/rng.rs` | Small deterministic PRNG used by every generator |

The phaser, Bazookoid, tribbles, crates, Romulan patrols, all eight Daleks, the
Klingon and Gorn warriors, the rigged Simulant/Inquisitor guards and the prop set
are embedded Blender assets; the arena geometry remains procedural. All textures are painted pixel-by-pixel into
`Image` buffers. The complete asset/pivot tables are in
[assets/README.md](assets/README.md), the phaser pipeline in
[docs/PHASER.md](docs/PHASER.md), the tribble/crate assets in
[docs/TRIBBLES_CRATES.md](docs/TRIBBLES_CRATES.md), the Romulan models in
[docs/ROMULAN.md](docs/ROMULAN.md), and the side bays/terminals/reference
labels in [docs/ARENAS.md](docs/ARENAS.md). The 12-level, franchise-isolated
campaign proposal is in
[docs/FRANCHISE_CAMPAIGN.md](docs/FRANCHISE_CAMPAIGN.md): six-section levels,
show-specific procedural dressing and a physical transition plus story thread
between each reality. The first-level implementation milestones are in
[docs/MILESTONES_LEVEL01.md](docs/MILESTONES_LEVEL01.md). The music is synthesized
sample-by-sample (two distorted guitar layers, bass, drums, organ stabs, lead
with slapback delay), written into WAV bytes in memory and handed to
macroquad's audio backend as a looping sound.

The UI is drawn through a virtual 1920×1080 camera, so layout and input hit-testing stay
consistent at every window size. The 3D world renders at the window's native resolution.
Settings are stored in `$XDG_CONFIG_HOME/red-dwarf-daleks/settings.cfg` on Linux,
`%APPDATA%\red-dwarf-daleks` on Windows and
`~/Library/Application Support/red-dwarf-daleks` on macOS; the top-8 scores live beside
them.

## Developer flags

These are optional diagnostics and are not needed to play.

```bash
# Write all procedural WAVs to a folder and exit.
RD_DUMP_AUDIO=/tmp/rd-audio cargo run --release

# Capture the main screens into PNGs and exit (forces fullscreen).
RD_CAPTURE_DIR=/tmp/rd-shots cargo run --release

# Launch in a specific window size instead of fullscreen.
RD_WINDOWED=1 RD_WINDOW_SIZE=1280x720 cargo run --release

# Force a run to start in a specific arena.
RD_ARENA=drive cargo run --release
RD_ARENA=cargo cargo run --release
RD_ARENA=observation cargo run --release
RD_ARENA=engine cargo run --release

# Show the in-game FPS counter without changing the saved setting.
RD_SHOW_FPS=1 cargo run --release

# Force a 3D render scale for a performance test (0.5-1.0).
RD_RENDER_SCALE=0.75 cargo run --release

# Disable vsync for headroom/FPS testing, and pin the arena RNG.
RD_NO_VSYNC=1 RD_SEED=1234 cargo run --release

# Spawn a ring of ten tribbles in front of the player for asset/FPS checks.
RD_ARENA=cargo RD_AUTOPLAY_IDLE=1 RD_TRIBBLE_TEST=1 cargo run --release

# Start Channel 01 directly (also available from the first menu item).
RD_CHANNEL01=1 cargo run --release
RD_CHANNEL01=1 RD_AUTOPLAY=1 RD_AUTOPLAY_GOD=1 cargo run --release

# Pick a Channel 01 art pass (original, doom or portal).
RD_CHANNEL01=1 RD_DECK_STYLE=doom cargo run --release
RD_CHANNEL01=1 RD_DECK_STYLE=portal cargo run --release

# Walk every Channel 01 room and doorway with the real player collider.
RD_CHANNEL01=1 RD_CHANNEL01_PATROL=1 cargo run --release

# Capture every redesigned Channel 01 room. By default the room shots hide the
# HUD; set RD_SHOT_HUD=1 to include it. PNGs are written with the style name.
RD_CHANNEL01_SHOTS=/tmp/channel01_shots RD_CHANNEL01=1 RD_DECK_STYLE=original cargo run --release

# Pose the rigged Simulant and Inquisitor for animation checks.
RD_CHANNEL01=1 RD_RD_GUARD_TEST=1 RD_RD_GUARD_POSE=walk cargo run --release
RD_CHANNEL01=1 RD_RD_GUARD_TEST=1 RD_RD_GUARD_POSE=fire cargo run --release

# Show the three-Romulan patrol, optionally posed for walk/aim captures.
RD_ROMULAN_TEST=1 RD_AUTOPLAY=1 RD_AUTOPLAY_IDLE=1 cargo run --release
RD_ROMULAN_TEST=1 RD_ROMULAN_POSE=walk cargo run --release
RD_ROMULAN_TEST=1 RD_ROMULAN_POSE=aim cargo run --release

# Show all eight Daleks plus the Klingon and Gorn, optionally posed.
RD_MODEL_TEST=1 RD_AUTOPLAY=1 RD_AUTOPLAY_IDLE=1 cargo run --release
RD_MODEL_TEST=1 RD_MODEL_POSE=walk cargo run --release
RD_MODEL_TEST=1 RD_MODEL_POSE=aim cargo run --release

# Place the first-person camera for arena screenshots: x,y,z,yaw,pitch.
RD_ARENA=observation RD_CAMERA_AT="14.5,0,3.0,1.5708,0" cargo run --release
RD_CHANNEL01=1 RD_CAMERA_AT="0,1.7,18,1.5708,0" RD_SKIP_INTRO=1 cargo run --release
RD_CHANNEL01=1 RD_AUTOPLAY_TRACE=1 RD_AUTOPLAY=1 cargo run --release

# Mute only the game's audio; other system audio is unaffected.
RD_MUTE_AUDIO=1 cargo run --release

# Let a simple bot play and print wave/score telemetry (god mode optional).
RD_AUTOPLAY=1 RD_AUTOPLAY_GOD=1 RD_AUTOPLAY_SECS=90 cargo run --release

# Let the bot play the Mini-Season; force the Observation/Repair route if desired.
RD_AUTOPLAY=1 RD_CAMPAIGN=1 RD_CAMPAIGN_BRANCH=observation cargo run --release

# Force a crew member for the Mini-Season bot.
RD_AUTOPLAY=1 RD_CAMPAIGN=1 RD_CAMPAIGN_CREW=rimmer cargo run --release
RD_AUTOPLAY=1 RD_CAMPAIGN=1 RD_CAMPAIGN_CREW=cat cargo run --release
RD_AUTOPLAY=1 RD_CAMPAIGN=1 RD_CAMPAIGN_CREW=kryten cargo run --release

# Jump straight to the Engine Room finale (steps 0-4).
RD_AUTOPLAY=1 RD_CAMPAIGN=1 RD_CAMPAIGN_STEP=4 cargo run --release

# Start directly in the Engine Room escape phase, or let its timer expire.
RD_AUTOPLAY=1 RD_CAMPAIGN=1 RD_ESCAPE_TEST=1 cargo run --release
RD_AUTOPLAY=1 RD_AUTOPLAY_IDLE=1 RD_CAMPAIGN=1 RD_ESCAPE_TEST=1 cargo run --release

# Start directly in the Cargo Bay salvage phase.
RD_AUTOPLAY=1 RD_CAMPAIGN=1 RD_SALVAGE_TEST=1 cargo run --release

# Start directly in the stealth run (or press T at the title screen).
RD_STEALTH=1 cargo run --release

# Control the TOS faction cameo without changing saved settings.
RD_FACTION_PRESENCE=off cargo run --release
RD_FACTION_PRESENCE=full cargo run --release

# Resume the last Mini-Season checkpoint in autoplay.
RD_AUTOPLAY=1 RD_CAMPAIGN=1 RD_CAMPAIGN_RESUME=1 cargo run --release
```

## Fan project

This is a non-commercial fan tribute. *Red Dwarf* and *Doctor Who* and their associated
characters and designs belong to their respective rights holders. This project is not
affiliated with or endorsed by the BBC or the estate of Terry Nation. All code and
original assets in this repository are original.
