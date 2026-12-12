# Channel 01 Redesign — “The Diesel Decks”

**Status:** implemented vertical slice. This document is the design bible, the
verification record and the cut list for the Channel 01 rebuild.

**One-line pitch:** Red Dwarf’s forgotten mining decks are a cramped, patched-up
industrial sitcom under a dying gantry crane — and the ship is still trying to
finish its shift while the crew’s decoder fuses are scavenged by things with
worse manners than Lister.

The old Channel 01 was seven decorated boxes joined by doors. This rebuild keeps
the seven-section identity and the fuse → Holly → Inquisitor → reality-door
objective, but replaces the flat blockout with a taller, layered deck: a cargo
cathedral, a lived-in bunk warren, a star-gazing lounge, a working laundry, a
grease kitchen, a control-room siege and a reactor descent. Every room has a
landmark, at least two routes, a height change and a secret.

---

## 1. Design pillars in practice

| Pillar | How Channel 01 delivers it |
|---|---|
| A ship with a memory | Every room has evidence of a shift that stopped mid-job: cargo manifest, dropped mug, Rimmer’s inspection line, Lister’s curry ring, a still-running washer, an abandoned chess game. |
| Read the room | One dominant colour, one dominant light and one landmark per room. Room names are diegetic signs, not HUD-only labels. Silhouettes (claw, bunks, drums, pot, viewscreen, reactor) carry identity before textures do. |
| Fight the architecture | Every combat space has a raised route, cover and at least two entries. Cargo container tops and gantry, Observation walkway, Laundry catwalk, Galley raised kitchen, Drive ring catwalk, Engine reactor ring. |
| Reward curiosity | 15 tracked secrets across 7 rooms, all signposted with light spill, cable runs, mismatched panels, vents or wear. Rewards are health, score, weapon mods, lore and shortcuts. |
| Keep moving | Three loops: Cargo ↔ Bunk ↔ Galley ↔ Drive ↔ Observation ↔ Cargo; Cargo ↔ docking spine ↔ Laundry ↔ observation; Laundry ↔ south service gallery/pump room ↔ Drive. Optional catwalk routes shorten backtracking and change sightlines. |
| Comedy in details | Scorched “NO SMOKING”, fridge magnet poetry, a vending machine with a buckshot pattern, Rimmer’s diary, tribble shrine, the menu board that still says CURRY NIGHT. |
| Authored flow, procedural dressing | Macro layout, doors, routes, secrets, landmarks and encounter anchors are hand-placed and deterministic. RNG only chooses crate skins, prop jitter and enemy variants. |

---

## 2. Deck flow

```text
                          +-------------------+
                          |    DOCKING SPINE  |
                          |  (service, secret)|
                          +----+---------+----+
                               |         |
      +--------+          +----+--+   +--+------+          +----------+
      |  BUNK  +----------+ CARGO +---+ LAUNDRY +----------+  SOUTH   |
      |  ROOM  |  hatch   |  BAY  |   |         |  gallery  | SERVICE  |
      +---+----+          +----+--+   +----+----+           | GALLERY  |
          |                    |           |                +----+-----+
          |                 +--+-----------+--+                  |
          |                 | OBSERVATION   |                  |
          |                 +--+-----------+--+                  |
          |                    |           |                     |
      +---+----+          +----+-----------+----+           +----+-----+
      | GALLEY +----------+      DRIVE ROOM     +-----------+ PUMP ROOM|
      +--------+          +----------+----------+           +----------+
                                     |
                                 +---+----+
                                 | ENGINE |
                                 |  ROOM  |
                                 +--------+
```

### Traversal graph and shortcuts

| Edge | Type | Opens | Purpose |
|---|---|---|---|
| Cargo ↔ Observation | Main arch + vestibule | Start | First read of the deck |
| Cargo ↔ Bunk | Main door | Start | Fuse 1 |
| Bunk ↔ Galley | Wide servery door | Start | Fuse 3 short cut |
| Observation ↔ Laundry | Main door | Start | Fuse 2 |
| Observation ↔ Drive | Vestibule | Start | Install route |
| Galley ↔ Drive | Main door | Start | Return route |
| Drive ↔ Engine | Blast door | Start | Boss |
| Cargo ↔ Docking Spine ↔ Laundry | Service loop | Start | Bypasses Observation; one-way feel via crate climb |
| Bunk ↔ Observation | Low service hatch | Start | Secret-ish flank, visible cable run |
| Laundry ↔ South Gallery ↔ Pump Room ↔ Drive | Service loop | Start | Back-of-house shortcut; pump room is a risk/reward dead end |
| Cargo container stairs → office → gantry | Vertical | Start | Height advantage, office secret |
| Observation stairs → walkway/telescope | Vertical | Start | Ranged vantage, telescope secret |
| Laundry stairs → catwalk | Vertical | Start | Above-drum flank, steam hazard read |
| Galley steps → raised kitchen | Vertical | Start | High ground over mess tables |
| Drive stairs → ring catwalk | Vertical | Start | Flank the console, diagnostic secret |
| Engine stairs → reactor ring | Vertical | Start | Boss phase 2 height, ledge cache |
| Bunk loose panel → crawl niche | Secret | Start | Health + Rimmer diary |
| Drive console hatch → crawl | Secret | Start | Holly backup core |

Every corridor has a destination or a story. The two pure connectors
(Cargo↔Observation and Observation↔Drive vestibules) are short threshold
spaces with framed views, cable runs, signage and a maintenance detail — not
long featureless tubes.

---

## 3. Room briefs

### 3.1 Cargo Bay 3 — “The Loading Cathedral”

**Pitch:** a vertical container canyon under a dying gantry crane, with a
grimy loading office overlooking the floor.

- **Silhouette:** container walls left and right, a central aisle, a huge claw
  hanging over the aisle and a stencilled CARGO BAY 3 wall sign.
- **Landmark:** cargo claw at `(0, 6.6, 18)`.
- **Routes:** floor aisle ↔ left container canyon ↔ right container tops ↔
  west staircase ↔ loading office (2.2 m) ↔ east staircase ↔ gantry (4.6 m).
  Docking spine door on the east wall, Observation vestibule on the south,
  Bunk door on the west.
- **Combat:** first Skutter is alone. Later, Skutters spill from the two floor
  vents; Simulant drops from the gantry; Polymorph hides among crates. Floor
  crates are cover; container tops break sightlines; gantry is a ranged
  perch with a fall risk.
- **Set piece:** the hanging container sways with the crane; the claw light
  pulses. Shooting the cradle drops a container (visual set piece; collision
  is authored static for determinism).
- **Secrets:** false container wall → smuggler’s den (weapon mod + Lister
  stash); maintenance hatch above loading office (score cache).
- **Story:** manifest pages, dropped glove, a mug on the forklift, a “NO
  SMOKING” sign beside a scorched bulkhead.

### 3.2 Bunk Room — “Four Lives in Six Square Metres”

**Pitch:** the most human room on the ship: cramped, warm, funny, slightly sad.

- **Silhouette:** four bunk alcoves around a structural column; low warm
  ceiling; hanging lamp; lockers and a tiny kitchenette.
- **Landmark:** central column sign / hanging lamp at `(-18, 3.2, 11)`.
- **Routes:** main Cargo door east; wide Galley door south; low Observation
  service hatch east; wrap-around aisle around the central column; loose panel
  behind Rimmer’s bunk into a crawl niche.
- **Combat:** close-quarters panic. Polymorph mimics a bunk; Skutter bursts
  from the shower; use doorways, furniture and the column as cover. Shooting
  the main lamp drops the room to emergency red.
- **Set piece:** picking up Lister’s mug / personal item triggers a Holly line
  and lights the central lamp; the room smiles before it bites.
- **Secrets:** Rimmer’s loose panel (lore + health); Lister’s hidden bunk
  compartment (score/health).
- **Story:** Rimmer’s bunk is inspection-ready; Lister’s is a nest; the Cat’s
  alcove has a mirror and wardrobe; Kryten’s charging alcove has a neat little
  shelf. A curry ring on the kitchenette never came off.

### 3.3 Observation Deck — “The Long View”

**Pitch:** a curved lounge staring into a starfield, with a broken orrery, a
bar and a chess game no one finished.

- **Silhouette:** the void fills one wall; a central holographic orrery hangs
  over the seating; bar on the east; telescope on the west walkway.
- **Landmark:** orrery / starfield at `(0, 3.2, 8)`.
- **Routes:** Cargo vestibule north; Drive vestibule south; Laundry door east;
  seating pit floor ↔ west walkway (2.6 m) ↔ telescope alcove; bar platform
  (0.9 m) with steps.
- **Combat:** ranged enemies across the lounge. Simulant stalks the walkway
  from the floor; use benches, bar and orrery table as cover. The player can
  fight from the pit or from the walkway.
- **Set piece:** the starfield stutters; the red dwarf pulses; a Dalek saucer
  silhouette slides across the glass. No cutscene.
- **Secrets:** maintenance hatch behind the star map (score); telescope aimed
  at the right point (lore + cache).
- **Story:** abandoned chess, ashtray, half-finished drinks, a planetarium
  that is one planet short of a solar system.

### 3.4 Laundry — “The Spin Cycle”

**Pitch:** a working industrial laundry: hot, loud, wet and genuinely dangerous.

- **Silhouette:** two rows of giant drums around a clear aisle, a conveyor,
  hanging uniforms, an overhead catwalk and a monster drum at the far end.
- **Landmark:** giant “LAUNDRY” drum at `(24, 1.8, 8)`.
- **Routes:** Observation door west; docking-spine door north; south service
  door to gallery; floor loop around machine rows; stairs to catwalk (2.8 m).
- **Combat:** Skutters drop from vents; GELFs ambush from chutes; rotating
  drums block sightlines; steam bursts force movement. Catwalk is a safe-ish
  flank until the steam vents fire.
- **Set piece:** a runaway spin cycle rattles the room, throws loose props and
  triggers steam; the player can trigger a second cycle from a control box.
- **Secrets:** maintenance nest behind the dryers (tribble shrine + health);
  laundry chute note (lore) above the baskets.
- **Story:** uniforms still hang above the drum; nobody came to collect them.

### 3.5 Galley — “Curry Night”

**Pitch:** a cramped British industrial kitchen and mess hall, thick with old
curry, bad lighting and worse decisions.

- **Silhouette:** long mess tables, a raised kitchen line, a glowing menu board
  and a giant curry pot under an extractor.
- **Landmark:** curry pot + hanging menu board at `(-16, 3.4, -1.0)`.
- **Routes:** Bunk door north; Drive door east; serving line → raised kitchen
  (0.7 m) → pantry; freezer sub-room south-west; mess floor with two table
  lanes.
- **Combat:** close brawling. Wax Droid chef optional mini-boss in the kitchen;
  GELFs from the pantry; gas-line and fryer hazards. Tables and prep Islands
  are cover.
- **Set piece:** shooting the gas line turns the kitchen into a brief firestorm;
  the scorched wall and the “NO SMOKING” sign are the evidence. Curry pot can
  be knocked over; slippery floor changes the fight.
- **Secrets:** Lister’s curry recipe in the pantry (lore); false flour bin
  (weapon mod).
- **Story:** the table shows where each crew member sat. The menu board still
  advertises CURRY NIGHT. A vending machine has been shot.

### 3.6 Drive Room — “The Heart of the Ship”

**Pitch:** a navigation cathedral: a raised console under a vast starfield
viewscreen, with the Holly install pad as its altar.

- **Silhouette:** central console island, ring catwalk, huge starfield
  viewscreen and Holly blue hologram.
- **Landmark:** viewscreen + Holly at `(0, 4.8, -11.8)`.
- **Routes:** north vestibule; west Galley door; east service door; south
  Engine blast door; stairs east and west to ring catwalk (2.8 m); console
  crawl.
- **Combat:** the holdout. Waves arrive from both side doors, vents and the
  lower service door. Power conduits arc and force movement. Console island
  and catwalk give different sightlines. The player can use the catwalk to
  break the holdout or drop into the floor for a flank.
- **Set piece:** installing the final fuse restores power in sequence, the
  starfield resolves and the Inquisitor arrives. The room changes from quiet
  control space to siege.
- **Secrets:** Holly backup core crawl (lore); diagnostic terminal on the
  catwalk (score + spawn schematic).
- **Story:** the ship’s closest thing to a church: clean lines, one coffee ring
  on the altar, and a “DO NOT LICK THE CONSOLE” label.

### 3.7 Engine Room — “The Descent”

**Pitch:** a vertical reactor shaft and descent into the ship’s heart, ending
in the Inquisitor’s arena.

- **Silhouette:** pulsing reactor core behind shielding, ring catwalk, coolant
  pipes, a lift recess at the far wall and ENGINE ROOM stencilled above it.
- **Landmark:** reactor core at `(0, 2.8, -16)`.
- **Routes:** north blast door; floor ring around the reactor; east and west
  stairs to catwalk (3.4 m); west control room; south lift/reality door.
- **Combat:** Inquisitor boss, three phases. Phase 1 floor; phase 2 catwalk
  and adds; phase 3 core overload and venting hazards. Adds from vents and
  side doors. Arena changes with phase.
- **Set piece:** the lift descends during the fight (visual) and the reality
  door tears open on victory. The reactor pulses with the music.
- **Secrets:** chief engineer’s log in the west control room (lore);
  maintenance ledge cache on the catwalk (weapon mod).
- **Story:** exposed organs, warning paint, a chief engineer’s last note:
  “If you’re reading this, the core is fine. Probably.”

---

## 4. Encounter table

| Beat | Room | Enemy mix | Entry read | Decision | Exit | Telegraph |
|---|---|---|---|---|---|---|
| 1 Arrival | Cargo | 1 Skutter | Open cargo canyon, claw, gantry | Fight on floor or climb for height | Move to Bunk/Observation | Vent rattle + floor spark |
| 2 First fight | Cargo | Skutter ×3, Simulant drop | Gantry silhouette and container cover | Floor cover vs container tops vs gantry | Fuse route | Crane light pulse, spawn burst |
| 3 Human beat | Bunk | Polymorph mimic, Skutter shower | Warm low room, four bunks | Use furniture/column; shoot lamp for red light | Galley hatch | Bunk “breathing”, shower rattle |
| 4 Ranged escalation | Observation | Simulant + GELF | Long window, orrery, bar | Pit vs walkway; close distance or snipe | Laundry/Drive | Saucer silhouette, light stutter |
| 5 Claustrophobic chaos | Laundry | GELF ×2, Skutter ×2, Polymorph | Drums, catwalk, steam | Floor sprint vs catwalk flank | Galley/service | Drum spin-up, steam hiss |
| 6 Breather with teeth | Galley | Wax Droid chef (optional), GELF | Curry pot, menu board, tables | Use tables, raised kitchen, freezer | Drive | Fryer flare, gas hiss |
| 7 The holdout | Drive | Simulant, Skutter, GELF; 3 waves | Console altar, catwalk, viewscreen | Hold floor, use catwalk, control chokepoints | Engine | Holly power-up, klaxon, arc flash |
| 8 Descent | Engine | Inquisitor + adds ×3 phases | Reactor, ring catwalk, lift | Ground ring vs catwalk; use vents | Reality door | Reactor pulse, floor shake, lift klaxon |

Encounter rules: each spawn has a 0.55 s materialise window, a spawn SFX and a
coloured burst at the marker; Channel 01 also filters spawns to local markers so
no enemy materialises behind the player in a different room. Active enemy caps
are 2 during exploration, 3 during install, and 5 during the boss.

---

## 5. Secret table

| Room | Secret | Clue | Reward | Tier |
|---|---|---|---|---|
| Cargo | Smuggler’s den | False container edge, warm light spill | Weapon mod | 2 |
| Cargo | Office hatch | Cable run ends at ceiling plate | Score 500 | 2 |
| Bunk | Rimmer’s loose panel | Panel screws undone, draft | Lore + health | 2 |
| Bunk | Lister’s compartment | Curry-stained bunk base, loose hatch | Health 25 | 3 |
| Observation | Behind star map | Mismatched panel seam, cool spill | Score 400 | 2 |
| Observation | Telescope log | Eyepiece glow aimed at red dwarf | Lore + score | 3 |
| Laundry | Tribble shrine | Warm nest glow behind dryer | Health 25 | 2 |
| Laundry | Chute note | Laundry chute still humming | Lore | 3 |
| Galley | Curry recipe | Flour bin ajar, recipe card | Lore | 3 |
| Galley | False flour bin | Bin is too heavy, cable behind | Weapon mod | 2 |
| Drive | Holly backup core | Crawl hatch under console, blue spill | Lore | 2 |
| Drive | Diagnostic terminal | Catwalk terminal, arc flicker | Score 500 | 3 |
| Engine | Chief engineer’s log | Control-room door ajar | Lore | 2 |
| Engine | Catwalk cache | Maintenance ledge light | Weapon mod | 3 |
| Pump Room | Stuck pump cache | Dripping pump, warm panel | Health 25 | 2 |

Rewards are tracked as a HUD counter (`SECRETS n/15`), and all 15 positions are
validated as reachable by the connectivity test. Weapon mods grant a permanent
upgrade; lore logs grant score and a toast; health and score caches are
immediate.

---

## 6. Semantic surface roles and style mapping

The old Style Lab remapped textures by mesh index. The rebuild replaces that
with `SurfaceRole`:

| Role | Original Red Dwarf | Doom-inspired Tech Base | Portal-inspired Test Chamber |
|---|---|---|---|
| Floor | Per-room worn deck textures | Dark tech-base floor, warm rust tint | Clean white/grey chamber floor, cyan tint |
| Wall | Per-room painted/riveted walls | Sooted tech-base wall, rust trim | White panel wall, clean cyan trim |
| Ceiling | Per-room panels/trusses | Dark ribbed ceiling | White ceiling panels, cool light |
| Trim | Bare metal, cables, rails | Rusted ribs, hazard boots | White structural trim, cyan edges |
| Hazard | Yellow/black stripes | Red/black danger stripes | Orange/white hazard accents |
| Prop | Coloured machinery, crates | Rusted machinery, nukage | Clean crates, warm accent tops |
| Glass | Starfield | Cracked void glass, red emergency wash | Clean gallery glass, cyan calm |
| Emissive | Warm work lamps, Holly blue | Red beacons, nukage green | Cool light panels, orange status |
| Sign | Room banners | Scorched tech-base signs | Clean test-chamber labels |
| Decal | Oil, curry, handprints | Blood/rust/soot | Removed (pristine chamber) |
| Reactor | Reactor warning panels | Green/red reactor hazard | Cool reactor sphere |
| Service | Grimy back-of-house | Rusted service crawl | White maintenance access |

Every style uses the same collision, doors, enemies, secrets and objective
anchors. Style accents are non-blocking. Tint is baked per role and room, so a
Doom Cargo Bay is warm rust and a Portal Bunk Room is cool white without
changing the layout.

---

## 7. First 10 minutes

1. **0:00–0:40 — Arrival.** Spawn at the Cargo Bay south door. The claw hangs
   over the aisle; CARGO BAY 3 reads across the far wall. A single Skutter
   clatters out of a floor vent. No music sting, just engine hum and a drip.
2. **0:40–2:30 — Loading Cathedral.** The player reads three routes: floor
   aisle, container tops to the west office, gantry to the east. A Simulant
   drops from the crane as the player reaches the first container. Fight
   teaches height and cover. The docking-spine door is visible but the
   smuggler’s niche is not.
3. **2:30–5:00 — Bunk Room.** The door opens on warm amber, four bunks and a
   smell the engine cannot render. Lister’s mug triggers a Holly line. The
   player finds the loose panel, crawls to Rimmer’s diary and a health pickup.
   A Polymorph bunk wakes up.
4. **5:00–7:30 — Observation and Laundry.** The lounge opens into a starfield;
   a saucer slides across the glass. Ranged fire from the bar forces a choice:
   fight from the walkway or drop into the pit. The laundry door leads to
   drums, steam and a catwalk. The fusion fuse sits under the giant drum’s
   eye. Backtracking through the service gallery is faster but louder.
5. **7:30–9:00 — Galley.** CURRY NIGHT is still lit. The kitchen is raised,
   the tables are cover, and the Wax Droid chef is optional. The recipe is in
   the pantry. The gas line is a warning, not a tutorial.
6. **9:00–10:00 — Return to Holly.** With three fuses the objective changes;
   the Drive Room holdout begins. The player has already learned the catwalk,
   the side door and the value of retreat.

---

## 8. Budgets

Targets are for the authored static deck at 1280×720 with all three art passes.
Triangle counts are the CPU-side static budget; meshes are batched by semantic
material slot.

| Room | Static triangles | Glow billboards | Prop budget (approx.) |
|---|---:|---:|---:|
| Cargo Bay 3 | 9,000 | 14 | 90 |
| Bunk Room | 5,000 | 10 | 55 |
| Observation | 5,000 | 10 | 45 |
| Laundry | 6,000 | 12 | 50 |
| Galley | 5,000 | 10 | 55 |
| Drive Room | 6,000 | 12 | 45 |
| Engine Room | 7,000 | 14 | 50 |
| Service loops | 4,000 | 8 | 35 |
| **Total** | **≤ 47,000** | **≤ 90** | **≤ 425** |

Caps: total static triangles < 55,000; total glows < 110; static draw calls
< 30; no per-frame mesh allocation in room draw; dynamic billboards are the
only per-frame vector (already capped by the glow budget). If a room exceeds
its budget, simplify props before adding more.

**Measured (release build):** 28,496 base triangles, 243 obstacle AABBs,
90 glow billboards. Style accents remain within the +4,000 triangle and +48
glow parity test budget. Static material batches are 20–24 meshes, not one per
room prop.

---

## 9. Verification contract

- Connectivity: flood fill from spawn reaches all 7 room centres, all 3 fuses,
  the install pad, the exit and all 15 secrets.
- Doorways: every opening is at least 1.6 m wide, with a clear 0.42 m-radius
  player lane 0.35–2.35 m either side.
- No soft locks: objective anchors, install pad, boss spawn and exit trigger
  are all reachable; the exit only opens after the Inquisitor dies.
- Patrol: 21 waypoints across all rooms and routes.
- Style parity: same obstacles, markers, secrets and objective anchors in
  Original, Doom and Portal; each style has its own material assignment.
- Budgets: triangles and glows under cap; each room has geometry.
- Performance: 60 FPS target at 1280×720; measured numbers recorded in
  `docs/PERFORMANCE.md` and the final report.

---

## 10. Risks, cuts and compromises

| Risk | Mitigation | Status |
|---|---|---|
| Vertical collision in a 2D engine | Added channel-only step/ground sampling; non-channel arenas keep exact old collision | Implemented |
| More doors break autoplay/patrol | Local spawn filtering, authored patrol route and autoplay obstacle steering | Implemented / verified |
| Secrets become wall-humping | Every secret has visible clue geometry and light spill; tests place them in free space | Implemented |
| Style Lab remap regressions | Semantic roles keyed by role + room; style parity test | Implemented |
| Performance with catwalks | Low-poly boxes, explicit glow/prop caps, only 12 material batches | Implemented |
| Moving crane container / destructible gas line | The crane/ claw, suspended load, scorched wall and gas line are authored physical/visual set pieces; no dynamic collision removal | **Cut** (visual set piece only) |
| One-way laundry chute to Galley | Would need a second floor/collision volume; replaced with south service gallery/pump-room loop | **Cut** |
| Lift physically descends in boss phase | Visual lift recess and shake; arena “descent” is represented by phase hazards and catwalk pressure | **Compromise** |
| Full boss arena morph | Phase add waves + coolant hazards + catwalk pressure; geometry is static for determinism | **Compromise** |

The cuts are deliberate. They preserve determinism, the AABB collision
contract and the 60 FPS target while keeping the authored fantasy readable.

---

## 11. Implementation phases

- **Phase 0 — Design bible:** this document.
- **Phase 1 — Blockout:** new shells, catwalks, stairs, doors, service loops,
  objective anchors and traversal tests.
- **Phase 2 — Art pass:** semantic roles, per-room palettes, signage, props,
  glows, decals and three style treatments.
- **Phase 3 — Encounters and secrets:** local spawn filtering, secret rewards,
  HUD counter, pacing.
- **Phase 4 — Boss and polish:** Inquisitor phases, hazards, telemetry.
- **Phase 5 — Verification:** fmt, check, test, release, three-style autoplay,
  21/21 patrol, screenshots and docs.

## 12. Acceptance checklist

- [x] Seven authored rooms with signature landmarks.
- [x] Two or more routes per room, at least one height change per combat space.
- [x] At least one secret per room (15 total), all reachable.
- [x] Service loops and shortcuts that change backtracking.
- [x] Semantic surface roles replacing mesh-index texture remapping.
- [x] Original, Doom and Portal styles remain playable and distinct.
- [x] Existing modes, enemies, HUD, Style Lab and tests preserved.
- [x] Connectivity, doorway, patrol, style, secret and budget tests.
- [x] Three-style autoplay victory + 21/21 patrol.
- [x] Screenshots and measured FPS (recorded at release).

## 13. Verification record

- `cargo test --locked`: **88 passed**.
- Autoplay with `RD_AUTOPLAY_GOD=1`: victory in Original, Doom and Portal.
- Patrol with `RD_CHANNEL01_PATROL=1`: 21/21 in Original, Doom and Portal.
- Layout: 28,496 triangles, 243 obstacle AABBs, 90 glows; all 15 secrets
  reachable through the layered step/catwalk flood fill.
- Performance: 1600×900 window with `RD_RENDER_SCALE=0.8` (1280×720 3D target),
  NVIDIA 940MX, vsync off, god autoplay. Final runs: Original 52/90/104,
  Doom 48/74/105, Portal 53/77/102 FPS (min/median/max). This is the documented
  compromise: median target met, worst-case boss transitions can dip into the
  40s on the 940MX. Drop render scale to 0.7 for more headroom.
- Screenshots: `channel01_cargo`, `cargo_claw`, `cargo_gantry`, `bunk`,
  `observation`, `laundry`, `galley`, `drive`, `engine` (HUD-free) plus
  `channel01_hud` and the Doom/Portal style shots.
