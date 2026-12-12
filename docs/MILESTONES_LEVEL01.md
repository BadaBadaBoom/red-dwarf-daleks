# Milestones — Level 1: Red Dwarf, “The Diesel Decks”

**Status:** implementation plan for the first vertical slice of the multiverse
campaign.

This is the smallest complete level that proves the new structure: seven
distinct Red Dwarf sections, a multi-room objective, a boss, and a physical
reality-door exit carrying the thread to Star Trek. It deliberately uses the
four existing Red Dwarf arenas plus three new rooms, and the P0+P1 Red Dwarf
enemies. The other eleven levels, P2 joke enemies and final art for other shows
are out of scope.

## Level at a glance

| Item | Decision |
|---|---|
| Series | Red Dwarf |
| Level title | “The Diesel Decks” |
| Role | Tutorial / campaign level 1 |
| Sections | 7 |
| Objective | Recover three decoder fuses, install them in the Drive Room, survive the Inquisitor |
| Boss | The Inquisitor |
| Exit | Engine Room maintenance lift becomes a reality door |
| Thread to level 2 | Inquisitor’s reality-key fragment carries a Starfleet distress call from a Tholian border station |
| P0+P1 enemies | Polymorph, Simulant, GELF, Wax Droid, Rogue Skutter, Inquisitor |
| Deferred enemies | Mr. Flibble hallucination |
| Target length | 15–20 minutes |
| Target performance | 60 FPS at 1280×720 on the 940MX with vsync; no worse than the current Cargo Bay median |

## Implementation status

- [x] M0 scope locked: seven sections, three-fuse hunt, P0+P1 roster, reality door.
- [x] M1 series/section/exit framework and `LevelCleared` via victory.
- [x] M2 seven-section Diesel Decks arena, 23.5k triangles, reachability test.
- [x] M3 six Red Dwarf enemies: Polymorph, Simulant, GELF, Wax Droid, Rogue Skutter, Inquisitor.
- [x] M4 fuse → Holly holdout → Inquisitor → reality-door loop; autoplay victory.
- [x] M5 Channel 01 menu entry, channel banner, objective/exit HUD, Channel 02 thread card.
- [x] M6 Red Dwarf room dressing, signs, holo door, enemy effects and Linux ALSA recovery.
- [x] M7 final screenshots, docs, clean performance pass and release CI.

Current verification: 86 tests pass. The fuse → Holly → Inquisitor → reality-door
loop completes in autoplay with a victory, and a 21-waypoint patrol walks every
room and doorway with the real player collider. Post-rig 1280×720 windowed
uncapped runs measured 27–155 FPS depending on GPU power state (cool-state
medians 50–68, warm medians 129); earlier pre-rig runs reached 134 FPS.
Fullscreen 1080p remains heavier.

Vertical-slice notes: Polymorph, GELF, Wax Droid and Rogue Skutter remain
single-mesh whole-body animations. Simulant and Inquisitor are eight-part rigid
rigs with walking, aiming and gun-recoil poses. Death/retry restarts Channel 01
from the Cargo Bay; the reality map and codex are deferred. The checklists below
preserve the original full-milestone plan.

## Redesign — Channel 01: The Diesel Decks 2.0

The original seven decorated boxes were rebuilt as a layered vertical slice. The
canonical design bible, room-by-room maps, encounter/secret tables, semantic
material map and budgets live in
[`docs/CHANNEL01_REDESIGN.md`](CHANNEL01_REDESIGN.md).

What changed:

- The flat 4.8 m shell is now a 9.2 m diesel deck. Cargo, Drive and Engine carry
  gantries, ring catwalks and two-level stairs; low rooms hang their own
  ceilings. Channel-only layered collision supports steps, drops and catwalks;
  other arenas keep their original flat collision.
- The seven rooms keep their identities and objective anchors but gain authored
  landmarks, service loops, vertical routes and 15 tracked secrets with health,
  score, weapon-mod and lore rewards.
- The Style Lab now remaps **semantic surface roles** (`Floor`, `Wall`,
  `Ceiling`, `Trim`, `Hazard`, `Prop`, `Glass`, `Emissive`, `Sign`, `Decal`,
  `Reactor`, `Service`) rather than mesh indices. All three styles share the
  same layout, doors, enemies, fuses, secrets, boss and exit.
- Autoplay has a collision-aware ground-plane pathfinder; spawns are filtered to
  local markers; the Inquisitor has a three-phase director; hull caches were
  added before the holdout and boss.
- New checks: layered connectivity to all rooms, fuses, install pad, exit and
  all 15 secrets; doorway clearance with the real player radius; landmark
  visibility; patrol legs; style parity; geometry/glow budgets.

Current verification for the redesign:

- `cargo test --locked`: **88 tests**, green.
- Autoplay victory with `RD_AUTOPLAY_GOD=1` in Original, Doom and Portal.
- `RD_CHANNEL01_PATROL=1`: **21/21** waypoints in Original, Doom and Portal.
- Static deck: **28,496 triangles**, 243 obstacle AABBs and 90 glow billboards;
  style accents stay inside the +4k triangle / +48 glow test budget.
- Performance (1600×900 window, `RD_RENDER_SCALE=0.8` = 1280×720 scene target,
  940MX, vsync off): Original 43/84/104, Doom 46/89/100, Portal 41/78/103 FPS
  (min/median/max). See `docs/PERFORMANCE.md`.
- Screenshots: nine HUD-free room shots per style plus a HUD gameplay shot,
  captured by `RD_CHANNEL01_SHOTS`.

Documented cuts: dynamic crane-container collision, destructible gas-line
geometry, the laundry chute as a one-way physical drop, and a physically moving
boss lift. Their authored visual/encounter consequences remain; see the cut
table in the design bible.

## Post-release polish

- [x] Level 1 small HUD labels are 25% larger; large headings and other modes
      are unchanged.
- [x] Observation bench and Cargo barrel moved out of doorway lanes; a
      doorway-corridor test now covers all 13 openings.
- [x] Holly install guidance points at a walkable pad at `(0,0,-4.2)`, accepts a
      4 m radius, shows a floor marker and changes the objective text to
      `INSTALLING` once the player is in range.
- [x] Six distinct synthesized enemy attack sounds replace the shared Dalek shot.
- [x] Simulant and Inquisitor exported as eight rigid parts and wired to walk,
      aim and gun/staff recoil; `RD_RD_GUARD_TEST` captures both poses.
- [x] Channel 01 replaces the phaser with the Blender-authored Bazookoid:
      `PlayerWeapon::for_channel(1)` selects it, with heavier damage, splash,
      recoil and its own discharge sound.
- [x] Channel 01 no longer enters the five-wave loop or spawns Daleks; its
      `wave` stays at 1 through the boss and exit.
- [x] `RD_CHANNEL01_PATROL=1` walks Cargo → Observation → Bunk → Galley →
      Drive → Engine → exit → Observation → Laundry → service hall → Galley.
- [x] The purple Channel 01 blob is the Polymorph mimic; the intro and Field
      Manual now call it out explicitly.
- [x] Tall guard hit spheres, gun-recoil muzzle ordering, the Boss-stage HUD
      layout, the scaled scanner label and install-hold reset were fixed after
      the review pass.
- [x] The doorway test now checks the actual install pad, the door threshold
      bands and the proximity exit trigger.
- [x] Style Lab pilot: Doom-inspired Tech Base and Portal-inspired Test Chamber
      art passes for Channel 01, selected from the title menu or
      `RD_DECK_STYLE=doom|portal`. Palette, procedural materials, glow colour
      and non-blocking accent geometry change; collision, doorways, objectives
      and the original Diesel Decks pass are untouched. A test compares every
      obstacle bound, spawn marker and the geometry/glow budget.

## Section graph

```text
Cargo Bay (entry)
   ├── Bunk Room (fuse 1) ──────────────── Galley (fuse 3)
   └── Observation Deck ── Laundry (fuse 2) ── service hall ── Galley
                                                                │
                                                          Drive Room (install, holdout)
                                                                │
                                                          Engine Room (Inquisitor, reality door)
```

The Bunk Room has a direct doorway into the Galley. The Observation, Laundry and
service hall form a loop back into the Galley. All seven sections are connected
by visible halls, doors or service passages. The player can backtrack, but the
objective and exit are forward-driven.

## Milestone summary

| Milestone | Deliverable | Exit criteria | Rough effort |
|---|---|---|---:|
| M0 | Scope lock and level spec | Section graph, enemy list, objective, exit and thread signed off | 0.5–1 day |
| M1 | Level/section framework | Level loads, sections have metadata, objective unlocks exit, `LevelCleared` fires | 2–3 days |
| M2 | Seven-section Red Dwarf arena | All seven sections reachable, visually distinct, collision-safe, exit gate present | 4–6 days |
| M3 | P0+P1 Red Dwarf enemies | All six enemies playable with stats, LODs and boss phases | 7–10 days |
| M4 | Mission flow | Full start-to-finish objective loop, fuses, holdout, boss, exit | 2–3 days |
| M5 | UI/UX and story handoff | Level select, channel card, objective/exit HUD, thread card | 2 days |
| M6 | Art/audio/polish | Red Dwarf-only dressing, effects, audio, performance pass | 3–4 days |
| M7 | Test, balance and release | Full playtest, tests, CI, screenshots and docs | 2–3 days |

Rough total: **3–5 working weeks for one developer**, assuming the existing
Blender/rig pipeline and current arena geometry. M2 and M3 can run in parallel
with subagents.

## M0 — Scope lock and level spec

**Goal:** freeze the vertical slice before writing code or modelling.

Tasks:

- [ ] Confirm the seven sections and their visual identities.
- [ ] Confirm the three fuses are in Bunk Room, Laundry and Galley.
- [ ] Confirm the Drive Room holdout and Engine Room boss/exit.
- [ ] Confirm the P0+P1 roster: Polymorph, Simulant, GELF, Wax Droid,
      Rogue Skutter and Inquisitor.
- [ ] Confirm no Daleks, Klingons, Xenomorphs or other series assets appear.
- [ ] Write the level’s one-line channel card and the Star Trek handoff line.
- [ ] Decide placeholder vs final assets for each section.
- [ ] Agree the definition of done and performance target.

Deliverable: this document plus a signed-off section graph.

## M1 — Level and section framework

**Goal:** make the game understand a series-tagged, multi-section level and an
exit gate.

Tasks:

- [ ] Add `Series::RedDwarf` and a minimal `LevelDef`/`SectionDef`.
- [ ] Add `ExitGate` and `TransitionKind::Lift`/`RealityDoor`.
- [ ] Add a section-aware world wrapper: section id, bounds, spawn points,
      obstacles, theme and mesh list.
- [ ] Add a debug entry point (`RD_LEVEL=red_dwarf` or level-select stub).
- [ ] Add objective states: `InProgress`, `ObjectiveComplete`, `ExitUnlocked`,
      `Cleared`.
- [ ] Add `Outcome::LevelCleared` when the player enters the unlocked exit.
- [ ] Add tests: at least 7 sections, every section reachable, exit locked
      until objective complete, no cross-series spawns.

Acceptance:

- The level loads into the Cargo Bay.
- Walking into a placeholder exit before the objective does nothing.
- Completing a debug objective unlocks the exit.
- Entering it logs/loads the next-level placeholder.
- Tests pass.

## M2 — Seven-section Red Dwarf arena

**Goal:** build the level as seven distinct spaces, not one room.

Tasks:

- [ ] Keep Cargo Bay, Observation Deck, Drive Room and Engine Room geometry.
- [ ] Add **Bunk Room**: bunks, lockers, posters, warm sodium light, fuse 1.
- [ ] Add **Laundry / Service Corridor**: drums, steam, pipes, blue emergency
      light, fuse 2.
- [ ] Add **Galley / Curry Kitchen**: steel counters, vats, extractor hoods,
      red-orange firelight, fuse 3.
- [ ] Add connecting halls/doors between the sections with collision continuity.
- [ ] Red Dwarf-only decal pass: remove TARDIS/HAL/42/Serenity/etc. from these
      arenas and move them to their future levels.
- [ ] Build the Engine Room **maintenance lift / reality door**: animated holo
      screen, locked state, unlocked state, exit trigger.
- [ ] Add section culling and per-section mesh batching.
- [ ] Add spawn points and patrol routes for each section.
- [ ] Verify no gaps, soft-locks, or unreachable props.

Acceptance:

- Seven sections are reachable in one run.
- Each section reads as a different Red Dwarf room.
- The exit gate is visible, locked, then unlocked.
- Collision and line-of-sight work in every doorway.
- No cross-show labels or props remain.

## M3 — Red Dwarf enemies (P0+P1)

**Goal:** six complete enemies, including the boss.

### Polymorph

- [ ] Blender model + LOD, blob/creature rig.
- [ ] Mimic a crate/medkit/prop; reveal when the player gets close or shoots.
- [ ] Briefly disable the phaser or invert controls on contact.
- [ ] Spawn in Bunk Room and Laundry.
- [ ] Death effect: morph collapse and goo.

### GELF

- [ ] Blender model + LOD, lanky creature.
- [ ] Fast melee, acid contact, climbs crates.
- [ ] Spawn in Observation Deck and Galley.
- [ ] Death effect: acid splash.

### Wax Droid

- [ ] Blender model + LOD, waxy humanoid.
- [ ] Slow armoured melee; softens/slows when hit.
- [ ] Spawn in Observation Deck and Drive Room approach.
- [ ] Death effect: wax melt.

### Rogue Skutter

- [ ] Blender model + LOD, small robot.
- [ ] Fast weak swarm; repairs other enemies.
- [ ] Spawn in Bunk Room, Laundry and Engine Room.
- [ ] Death effect: sparks and a tool arm.

### Simulant

- [ ] Humanoid model + LOD, shared humanoid rig, armour and shotgun kit.
- [ ] Armoured, slow, shotgun bursts; taunts.
- [ ] Spawn in Observation Deck and Galley.
- [ ] Death effect: armour break and shotgun drop.

### The Inquisitor

- [ ] Large boss model + boss arena dressing.
- [ ] Boss bar, intro line, phase 1 melee/teleport, phase 2 duplicates/time
      loop.
- [ ] Summons Simulant echoes or Polymorph copies (Red Dwarf-only).
- [ ] Drops the reality-key fragment on death.
- [ ] Boss music/SFX and arena lighting change.

Acceptance:

- All six enemies are playable, balanced and visually distinct.
- Asset contract tests pass (parts, pivots, budgets, origins).
- Boss can be defeated and drops the thread item.
- No non-Red Dwarf enemy spawns.

## M4 — Mission flow

**Goal:** the level plays as a complete 15–20 minute mission.

Tasks:

- [ ] Act 1: Cargo Bay intro, Holly explains the decoder fault.
- [ ] Act 2: recover fuse 1 (Bunk), fuse 2 (Laundry), fuse 3 (Galley),
      with combat waves in each section.
- [ ] Act 3: return to Drive Room, install fuses, survive a 20–30 second
      holdout while Holly reboots the decoder.
- [ ] Act 4: Inquisitor arrives; fight in the Engine Room.
- [ ] Act 5: reality door unlocks; player enters it.
- [ ] Add checkpoint/restart at each act boundary.
- [ ] Add fail states: player death, holdout failure, boss wipe.
- [ ] Add level-complete summary and thread handoff.

Acceptance:

- A player can finish the level from the menu without debug commands.
- Restarting a checkpoint preserves the correct objective state.
- The exit only unlocks after the Inquisitor and the objective.
- The level ends with the Star Trek thread card.

## M5 — UI/UX and story handoff

**Goal:** make the new structure readable and shippable.

Tasks:

- [ ] Add a minimal reality map with Red Dwarf unlocked and the other 11 nodes
      locked/static.
- [ ] Add the channel card: “CHANNEL 01 // RED DWARF // THE DIESEL DECKS”.
- [ ] Objective panel supports multi-stage text:
      “RECOVER DECODER FUSES 2/3”, “RETURN TO HOLLY”, “REACH THE REALITY DOOR”.
- [ ] Existing bearing/distance arrow retargets from fuse to Holly to boss to
      exit.
- [ ] Add the locked-exit prompt and unlocked-exit prompt.
- [ ] Add the post-level thread card: “STARFLEET DISTRESS SIGNAL ACQUIRED //
      CHANNEL 02 LOCKED”.
- [ ] Add a codex entry for Polymorph, Simulant and Inquisitor.

Acceptance:

- A new player always knows the current objective and where to go.
- The exit is unmistakable when unlocked.
- The level is replayable from the reality map.

## M6 — Art, audio and polish

**Goal:** make it feel like Red Dwarf, not a greybox.

Tasks:

- [ ] Final Red Dwarf palette, lighting, fog, steam and practical lamps.
- [ ] Bunk/laundry/galley set dressing and readable props.
- [ ] Holly hologram, ship signage, curry stains, laundry drums and galley vats.
- [ ] Inquisitor arena lighting, time-loop/teleport effects.
- [ ] Polymorph morph/reveal effect; Simulant shotgun and armour break.
- [ ] Red Dwarf industrial/comedy music layer and SFX.
- [ ] LODs, culling, section batching and performance pass.
- [ ] Screenshots/GIF of the seven sections and boss.

Acceptance:

- The level passes the “recognisable Red Dwarf” test without captions.
- Performance target met; no section causes a frame-time spike.
- No placeholder textures or props.

## M7 — Test, balance and release

**Goal:** prove it is shippable and ready to be the template for levels 2–12.

Tasks:

- [ ] Playtest on Easy, Standard and Hard.
- [ ] Balance fuse waves, ammo/health, holdout duration and boss phases.
- [ ] Test backtracking, death/restart, pause, level select and quit.
- [ ] Test all doors, collision, spawn points and exit gating.
- [ ] `cargo fmt --check`, `cargo check`, `cargo test`.
- [ ] Release build; headless/autoplay run; performance capture.
- [ ] Update `docs/FRANCHISE_CAMPAIGN.md`, README and screenshots.
- [ ] Commit, push and green CI.

Acceptance:

- The level is completable, replayable and free of soft-locks.
- CI is green.
- The same `LevelDef`/`SectionDef`/`ExitGate` pattern can carry level 2.

## Critical path and parallel work

```text
M0 ─→ M1 ─→ M2 ─→ M4 ─→ M5 ─→ M7
          └─→ M3 ─┘
                         └─→ M6 ─┘
```

- M2 (arena) and M3 (enemies) can run in parallel after M0/M1.
- M4 needs both M2 and M3.
- M5 can start once M4’s state machine is stable.
- M6 overlaps M4/M5 once the layout and enemy list are locked.
- M7 is last and should be treated as a real gate, not a formality.

## Risks

| Risk | Mitigation |
|---|---|
| Section refactor becomes an engine rewrite | Keep the existing `World` and add section metadata around it; ship only seven sections |
| Polymorph mimic logic is hard to read | Limit it to three prop types and a clear shimmer outline |
| Inquisitor boss over-scoped | Two phases, one summon type and one arena hazard for the vertical slice |
| New rooms break collision/navigation | Build door seams first; test every doorway with player and enemy radii |
| Red Dwarf dressing still looks generic | Use the seven visual identities in the campaign doc as acceptance criteria |
| Performance drops with seven sections | Section culling, per-section batching, no all-room draw |
| Scope creep into other levels | Hard gate: no Star Trek/Firefly/etc. assets in this milestone |

## Definition of done

- Seven Red Dwarf sections, each visually distinct.
- Six Red Dwarf enemies (P0+P1), including the Inquisitor boss.
- Multi-stage fuse objective, Drive Room holdout, boss and reality-door exit.
- No cross-series enemies, props or decals.
- Level intro, objective arrow, exit prompt and Star Trek thread card.
- 60 FPS target met; tests and CI green.
- Screenshots/docs updated.
- The level is replayable from the reality map.

## Suggested first action

Start with **M0 + M1**: freeze this level spec and build the `Series` /
`SectionDef` / `ExitGate` skeleton around the existing Cargo Bay. Do not model
the new enemies or new rooms until the level can be loaded, walked through and
completed with placeholder exit logic.
