# Multiverse Campaign — 12 isolated franchise levels

**Status:** design proposal, not implemented.

The current game mixes Red Dwarf, Star Trek, Doctor Who and other references in
the same arenas. This proposal keeps the shows separate: one reality per level,
one enemy ecology per level, and no cross-franchise spawns during play. The Red
Dwarf ship is the framing device and hub, not a melting pot.

The aim is a 12-level campaign where each level feels like a self-contained
episode of its show, with its own arena, enemy roster, boss, hazard, music and
jokes.

## 1. Design pillars

1. **One reality at a time.** A level only spawns enemies from its own
   franchise. No Daleks in the Firefly level, no Xenomorphs on Skaro.
2. **The Red Dwarf crew are the constant.** Lister, Rimmer, Cat and Kryten keep
   their existing abilities; the player’s phaser, pickups, HUD and scoring stay
   consistent.
3. **Every level has a signature enemy, a boss and a hazard.** The signature
   enemy defines the level; the hazard changes how the player moves.
4. **Existing assets are re-homed, not wasted.** Daleks move to Doctor Who;
   Klingons, Gorn and Romulans move to Star Trek; the current arenas become the
   Red Dwarf level and the hub.
5. **Tone is per-level.** Red Dwarf/Futurama/Hitchhiker’s are comedy;
   Alien/Blake’s 7 are grim; Doctor Who/Babylon 5 are cosmic horror; Firefly is
   a western; Star Trek is a cold-war adventure.
6. **Reuse before modelling.** Shared humanoid/robot/creature rigs and armour
   kits make 12 levels affordable. The minimum campaign needs 22–24 new models,
   not 85.
7. **Every level is a journey of six distinct spaces.** Entry, combat room,
   service corridor, side room/lore beat, boss arena and exit chamber — each
   with its own palette, lighting and props.
8. **The exit is part of the story.** A physical door, lift, portal, gate,
   transporter or ship interface must be reached to finish the level. It
   carries the clue that connects the next reality.

## 2. Story frame

Holly installs a “reality decoder” to fix a fault in the ship’s scanners. It
locks onto twelve alternate realities and starts pulling pieces of them into
Red Dwarf’s corridors. The crew cannot simply unplug it: the decoder is now the
only thing holding the ship together. They have to enter each reality, stabilise
its “channel”, and recover a fragment of the reset code.

The framing keeps the comedy and the stakes:

- The hub is the Red Dwarf ship. Between levels, Holly, Kryten and the crew
  comment on the last episode.
- Each level opens with a short channel card: show name, reality number,
  interference level, a one-line mission.
- Each level ends at a physical transition — a door, lift, portal, gate or
  transporter — that only opens after the objective and boss are complete. The
  transition carries a concrete clue into the next reality.
- The final channel is Skaro. The Daleks are using the decoder to find their
  way into Red Dwarf’s reality. The last level is a Dalek finale, not a
  crossover battle.
- After the finale, the hub returns to normal and the 12 levels remain
  replayable from the reality map.

## 3. Campaign structure

- **12 levels, 4 acts of 3.** Each level is a 15–25 minute mission with at least
  six distinct sections, 2–4 combat waves, one objective, a boss/elite and an
  exit transition.
- **Each level is a journey, not a room.** Entry → combat room → service
  corridor → side room/lore beat → boss arena → exit chamber. Every section has
  its own series-specific palette, lighting, props and ambience.
- **The exit matters.** Clearing the objective and boss unlocks a physical
  door/lift/portal/gate/transporter. The player must reach it to finish the
  level; it is also where the next reality’s clue is found.
- **Difficulty curve by order**, not by show chronology:
  1. Red Dwarf — tutorial, familiar arenas.
  2. Star Trek — existing Klingon/Gorn/Romulan assets.
  3. Firefly — human enemies, ranged cover.
  4. Alien — claustrophobic melee/ceiling threat.
  5. Futurama — bright robots and chaotic swarms.
  6. Hitchhiker’s — absurd hazards and puzzle enemies.
  7. Babylon 5 — space-station factions and a shadow boss.
  8. Battlestar Galactica — military corridors and resurrection.
  9. Stargate — gate-room defence and replicator swarm.
  10. Farscape — living ship and heat weapons.
  11. Blake’s 7 — low-ammo, teleport ambushes.
  12. Doctor Who — Dalek finale, the campaign’s hardest roster.
- **Level select:** a “reality map” of 12 channel nodes, grouped by act. Replay
  any completed level; the next act unlocks after the previous one is cleared.
- **One mission type per level** to keep scope sane: defend, hack, escape,
  rescue, survive or boss. The existing objective system already covers these.

## 4. Level anatomy: six-plus sections, six looks, one exit

Every level is a small multi-room mission, not one arena. The minimum structure
is:

1. **Entry / airlock** — the transition in from the previous reality.
2. **First combat room** — establishes the level’s signature enemy.
3. **Service corridor / connective tissue** — pipes, cable runs, Jefferies
   tubes, maintenance shafts or organic ship veins.
4. **Side room / puzzle or lore beat** — a terminal, survivor, codex fragment
   or optional cache.
5. **Boss or set-piece room** — the level’s elite encounter.
6. **Exit chamber** — a door, lift, portal, gate, transporter or ship interface
   that opens only after the objective and boss are complete.

Levels may branch or loop one section, but they must contain at least these six
distinct spaces. Each section gets its own **visual identity**:

- palette and material set
- lighting temperature and practical lights
- wall/floor/ceiling motif
- signage, decals and props
- ambient sound and music layer

The shared corridor/door/console geometry is a structural kit. The skin,
dressing and lighting are always series-specific. A Red Dwarf corridor must not
appear in the Firefly level, and a Star Trek console must not be reused on
Skaro.

**Completion flow:** clear the level objective (defend, hack, rescue, escape,
etc.), defeat or bypass the boss/elite, then reach the exit. The exit is locked
until the objective is complete; once unlocked it is highlighted by the
objective beacon. Entering it plays a short transition and loads the next
channel.

**Connecting thread:** every level carries one concrete object, signal or clue
that points to the next reality. The thread is visible in the level’s exit
description and is picked up by Holly at the start of the next level. This is
what makes the 12 separate stories one campaign.

## 5. The 12 levels

Priority key: **P0** = required for the first playable version of the level;
**P1** = second-pass variety; **P2** = optional/easter egg.

### 5.1 Red Dwarf — “The Diesel Decks” (tutorial)

> **Implemented as the Channel 01 vertical slice:** seven sections, the
> three-fuse hunt, P0+P1 Red Dwarf enemies, the Inquisitor boss and the reality
> door are playable. See `docs/MILESTONES_LEVEL01.md`.

- **Arena:** the existing Cargo Bay, Drive Room, Observation Deck and Engine
  Room, plus a new bunk-room/laundry set. This is the only level that reuses the
  current arenas wholesale.
- **Existing assets:** Rimmer decoy, Kryten drone, Canary, medkit, salvage
  crate, tribbles (as a nuisance, not a faction), the four current arenas.
- **Tone:** grimy, funny, low-stakes until the Inquisitor arrives.
- **Visual identity:** Oil-stained industrial browns, yellow hazard stripes, blue Holly holograms, sodium work lamps and curry-stained steel.
- **Sections (7):**
  1. **Entry: Cargo Bay docking cradle / airlock** — yellow hazard stripes, Starbug under repair, cold work lamps.
  2. **Bunk room** — cramped bunks, lockers, faded posters, warm sodium light and curry stains.
  3. **Observation Deck / crew lounge** — benches, starfield window, Holly terminal and blue gallery light.
  4. **Laundry / service corridor** — steam, rotating drums, exposed pipes and blue emergency lighting.
  5. **Galley / curry kitchen** — steel counters, bubbling vats, extractor hoods and red-orange firelight.
  6. **Drive Room / Holly hub** — the familiar navigation console, blue hologram and ship cabling.
  7. **Engine Room / maintenance lift / reality door** — reactor light, a flickering holo-door and the Inquisitor boss arena.
- **Exit:** the maintenance lift becomes a **reality door** showing a Starfleet distress signal.
- **Connecting thread:** the Inquisitor’s **reality-key fragment** contains a Starfleet distress call from a Tholian border station. Holly routes the lift to that reality.

- **Missing enemies:**

| Enemy | Archetype | Role / mechanic | Priority |
|---|---|---|---|
| Polymorph | blob/creature | Mimics props, briefly disables the phaser; feeds on negative emotions | P0 |
| Simulant | heavy humanoid | Armoured mercenary, shotgun bursts, taunts | P0 |
| GELF | lanky creature | Fast melee, spits acid, climbs crates | P1 |
| Wax Droid | humanoid | Slow armoured killer; softens/slows when hit | P1 |
| Rogue Skutter | small robot | Swarm repair bot; repairs other enemies | P2 |
| The Inquisitor | tall robot boss | Time-loop judge; teleports, summons duplicates | P0 boss |

- **Optional joke boss:** Mr. Flibble hallucination (P2).
- **Hazard/gimmick:** curry-night fire vents and a zero-gravity laundry room.
- **References:** SMEG, STARBUG, HOLLY, vindaloo, gazpacho soup, “everybody’s
  dead, Dave”.

### 5.2 Star Trek — “The Cold War”

- **Arena:** a TOS neutral station on the Klingon/Romulan border: round-cornered
  corridors, a conference room, a shuttlebay and a burning ambassadorial deck.
- **Existing assets:** Klingon warrior, Gorn warrior, Romulan scout/commander
  (all Blender-authored, rigged).
- **Tone:** TOS cold-war episode; factions distrust each other, then a third
  force attacks everyone.
- **Visual identity:** TOS primary-colour panels, red/orange alert lighting, wood-and-brass conference deck, white Jefferies tubes, Tholian blue crystal.
- **Sections (6):**
  1. **Entry: TOS transporter room** — red/orange wall panels, glowing pad, Starfleet signage.
  2. **Conference deck** — wood and brass, round table, drinks, a huge viewscreen.
  3. **Jefferies tube / service crawl** — white ribbed tubes, blinking junction boxes and tight corners.
  4. **Klingon forward base** — bronze banners, red alert lighting, disruptor racks and armour.
  5. **Tholian crystal lab** — blue-white crystal growths, web beams and cold laboratory light.
  6. **Tholian web-gate airlock** — a lattice ring opening onto space; Tholian Web-Master boss arena.
- **Exit:** the **Tholian web-gate** folds into a wormhole.
- **Connecting thread:** the web-gate catches a **Reaver distress beacon**; the decoder locks onto it as the Web-Master dies.

- **Missing enemies:**

| Enemy | Archetype | Role / mechanic | Priority |
|---|---|---|---|
| Tholian | crystalline humanoid/robot | Web-beam slows the player; immune to frontal shots while braced | P0 |
| Orion pirate | humanoid | Green-skinned ambusher; smoke, knives, stolen phasers | P0 |
| Tholian Web-Master | large crystalline boss | Spins web traps, summons Tholian guards | P0 boss |
| Klingon commander | humanoid variant | Existing Klingon rig with cape/blade kit; elite | P1 |
| Romulan centurion | humanoid variant | Existing Romulan rig with helmet/plasma kit; elite | P1 |
| Tribble swarm | small creature hazard | Multiplies, absorbs shots, distracts enemies | P2 |

- **Hazard/gimmick:** the conference-room force field cycles; web traps restrict
  movement.
- **References:** Jefferies tube, Kobayashi Maru, tea Earl Grey hot, Rura Penthe,
  self-sealing stem bolt.

### 5.3 Firefly — “The Black”

- **Arena:** Serenity’s cargo hold and dining area, then a derelict transport
  with Reaver graffiti; a short spacewalk corridor.
- **Existing assets:** crates, medkit, salvage, Rimmer decoy (as a holographic
  distraction), the industrial arena kit.
- **Tone:** western-in-space; quiet, then savage.
- **Visual identity:** Browncoat earth tones, warm practical lamps, wooden galley, clean Alliance white/blue, Reaver blood-red strobes.
- **Sections (6):**
  1. **Entry: Serenity cargo hold** — brown/red cargo nets, strapped crates and warm work lights.
  2. **Dining area / galley** — wooden table, mismatched chairs, hanging lamps and lived-in clutter.
  3. **Alliance checkpoint** — clean white/blue panels, scanners, barricades and polished floors.
  4. **Reaver derelict** — blood-smeared corridors, red emergency strobes and claw marks on the walls.
  5. **Engine room / salvage bay** — steam, a rotating engine, cables and Blue Sun crates.
  6. **Reaver bridge / airlock** — a stripped bridge, Reaver captain boss fight and the cargo airlock.
- **Exit:** Serenity’s **cargo airlock** opens onto a Weyland-Yutani distress signal.
- **Connecting thread:** the Reaver captain carries a **Blue Sun cortex chip** containing a Weyland-Yutani biohazard code from the Nostromo.

- **Missing enemies:**

| Enemy | Archetype | Role / mechanic | Priority |
|---|---|---|---|
| Reaver | feral humanoid | Sprinting melee, ignores cover, gains speed when wounded | P0 |
| Alliance Federal trooper | humanoid | Cover-based rifle fire, flashbangs, armour | P0 |
| Reaver captain | heavy humanoid boss | Cleaver charge, summons a pack | P0 boss |
| Blue Sun operative | humanoid | Silent ranged agent, sonic stun, retreats | P1 |
| Bounty hunter | humanoid | Nets and tracking drones; targets the player’s last position | P1 |
| Security drone | small robot | Patrols, raises alarms, weak laser | P2 |

- **Hazard/gimmick:** Reavers ignore the “hold position” rule and break cover;
  Alliance patrols can be avoided or triggered.
- **References:** “I aim to misbehave”, “shiny”, Serenity, Blue Sun, Reaver
  graffiti.

### 5.4 Alien — “Hadley’s Hope”

- **Arena:** colony corridors, medlab, nest, loading bay; steam, strobes and
  low ceilings.
- **Existing assets:** crates, salvage, medkit, industrial arena kit.
- **Tone:** survival horror; fewer enemies, much higher tension.
- **Visual identity:** Cold blue-grey colony industrial, white medlab tiles, amber emergency strobes, black resin nest, red reactor glow.
- **Sections (6):**
  1. **Entry: landing pad / colony airlock** — dust, floodlights, wind and the Hadley’s Hope sign.
  2. **Medlab** — white tiles, surgical lights, specimen jars and an autodoc.
  3. **Colony corridors / service tunnels** — steam, failing strobes, wall grates and a motion tracker.
  4. **Nest / reactor room** — resin, eggs, fog and red emergency lighting.
  5. **Operations / control room** — colony maps, monitors and smashed consoles.
  6. **Queen’s chamber / escape umbilical** — Queen boss arena and a shuttle docking collar.
- **Exit:** the **escape shuttle umbilical** connects to a Pluto-bound freighter.
- **Connecting thread:** a fossilised **Planet Express delivery tag** in the nest is centuries old but still active; the decoder routes to the 31st century.

- **Missing enemies:**

| Enemy | Archetype | Role / mechanic | Priority |
|---|---|---|---|
| Xenomorph Drone | ceiling/quadruped creature | Crawls on walls/ceiling, acid blood, hisses before lunging | P0 |
| Facehugger | small swarm creature | Leaps at the camera, temporarily blinds/grabs | P0 |
| Xenomorph Queen | large boss | Tail sweep, egg sacs, summons drones | P0 boss |
| Xenomorph Warrior | creature variant | Faster, more aggressive, crest variant | P1 |
| Runner | quadruped creature | Fast quadruped, charges from side corridors | P1 |
| Colonial Marine | humanoid | Pulse rifle, sentry turret, panic fire | P1 |
| Weyland-Yutani Android | humanoid | Disguised as a survivor; grapples and shocks | P2 |
| Chestburster | small creature spawn | Bursts from eggs/hosts; short-lived | P2 |

- **Hazard/gimmick:** acid pools, motion tracker pings, eggs that hatch if
  ignored.
- **References:** Nostromo, Weyland-Yutani, “game over, man”, “in space no one
  can hear you scream”.

### 5.5 Futurama — “Robot Hell”

- **Arena:** Planet Express hangar, then Robot Hell’s carnival corridor and a
  robot disco.
- **Existing assets:** crates, medkit, salvage, decoy, drones.
- **Tone:** bright, fast, cartoon violence.
- **Visual identity:** Saturated teal/orange/red cartoon palette, neon signage, chrome, fire jets and disco lasers.
- **Sections (6):**
  1. **Entry: Planet Express hangar** — bright teal/orange, the ship, delivery tubes and cartoon signage.
  2. **Crew lounge / kitchen** — Slurm machine, couch, TV and aggressively cheerful colours.
  3. **Robot Hell carnival** — red/black neon, fire jets, carnival games and hanging cages.
  4. **Robot disco** — mirror ball, laser floor and funk lighting.
  5. **Robot Mafia back room** — green felt, gold trim, cigar smoke and money piles.
  6. **Robot Santa’s workshop / exit chute** — candy-cane machinery, Krampus cages and the boss arena.
- **Exit:** Robot Santa’s **gift chute** is a delivery tube that punches into a Vogon mailroom.
- **Connecting thread:** Santa’s **naughty list** is actually a Vogon demolition order; the decoder follows its bureaucratic routing code.

- **Missing enemies:**

| Enemy | Archetype | Role / mechanic | Priority |
|---|---|---|---|
| Robot Mafia enforcer | robot humanoid | Tommy-gun bursts, cigar smoke, “clamps” melee | P0 |
| Omicronian | large alien | Stomps, energy staff, demands the player kneel | P0 |
| Robot Santa | robot boss | Naughty-list barrage, gift bombs, Krampus summon | P0 boss |
| Killbot | robot | “Please enter kill mode”; exploding kamikaze variant | P1 |
| Decapodian | crab-like humanoid | Pincer melee, ink blind, shells | P1 |
| DOOP trooper | humanoid | Space UN rifle, fragile morale | P1 |
| Hypnotoad | hazard creature | Screen distortion; forces the player to stop firing while visible | P2 |
| Space wasp | small swarm | Fast flyers, poison sting | P2 |

- **Hazard/gimmick:** Robot Hell’s moving platforms and fire jets; Hypnotoad
  screen effect.
- **References:** “Good news, everyone”, Slurm, Robot Hell, Omicron Persei 8,
  “bite my shiny metal ass”.

### 5.6 The Hitchhiker’s Guide to the Galaxy — “The Vogon Constructor Fleet”

- **Arena:** Vogon ship bureaucracy deck, then the Heart of Gold’s infinite
  corridor and a Magrathean workshop.
- **Existing assets:** crates, medkit, salvage, decoy, drones.
- **Tone:** absurd bureaucracy and cosmic whimsy.
- **Visual identity:** Bureaucratic grey-beige, fluorescent light, white organic Heart of Gold curves, impossible pastel corridors, brass/blue Magrathean machinery.
- **Sections (6):**
  1. **Entry: Vogon reception** — grey bureaucracy, forms, queue barriers and “have you read the notice?” signs.
  2. **Vogon poetry chamber** — beige walls, speakers, warning placards and a tiny stage.
  3. **Heart of Gold bridge** — white organic curves, impossible controls and Marvin in the corner.
  4. **Infinite corridor** — impossible angles, personality doors and knitted wall panels.
  5. **Magrathean workshop** — planet-scale machinery, blueprints and catacombs.
  6. **Vogon captain’s bridge / exit hatch** — Vogon Captain boss arena and a demolition pod.
- **Exit:** the **Vogon demolition pod** launches toward a station.
- **Connecting thread:** the demolition order lists **Babylon 5** as the next planet to be demolished; the decoder tags the station.

- **Missing enemies:**

| Enemy | Archetype | Role / mechanic | Priority |
|---|---|---|---|
| Vogon guard | stout humanoid | Slow, armoured, clipboard bash; calls for backup | P0 |
| Krikkit war robot | robot | Fast cricket-bat melee, explosive overs | P0 |
| Vogon Captain | humanoid boss | Poetry reading stuns the player; summons guards | P0 boss |
| Ravenous Bugblatter Beast of Traal | large beast | Blind charge; stops if the player covers their eyes/towel | P1 |
| Sirius Cybernetics robot | robot | Annoying door/valet bot; opens paths or blocks them | P1 |
| Golgafrinchan | humanoid | Middle-management swarm; buffs other enemies | P2 |
| Magrathean | humanoid | Builder drone; repairs the arena | P2 |

- **Hazard/gimmick:** Vogon poetry stun; the towel is a usable blind/counter;
  the Heart of Gold’s doors have personalities.
- **References:** Don’t Panic, 42, towel, Vogon poetry, Heart of Gold, “so long
  and thanks for all the fish”.

### 5.7 Babylon 5 — “The Shadow War”

- **Arena:** Babylon 5’s Zocalo, docking bay and command level; then a Shadow
  vessel’s organic interior.
- **Existing assets:** industrial/station arena kit, crates, medkit, salvage.
- **Tone:** 90s space opera; diplomatic tension, ancient horror.
- **Visual identity:** 90s station greys and blues, Zocalo neon, EarthForce blue, Shadow black/red organic interiors.
- **Sections (6):**
  1. **Entry: Babylon 5 docking bay** — yellow/grey industrial, Starfury racks and station signage.
  2. **Zocalo market / promenade** — alien bazaar, neon signs, stalls and crowded walkways.
  3. **Command level / CIC** — blue/grey command centre, wall screens and EarthForce consoles.
  4. **Grey sector / Shadow corridor** — dark organic walls, red/black lighting and phasing shadows.
  5. **Shadow vessel interior** — living ship, pulsing veins and organic doors.
  6. **Battlecrab core / exit gate** — Shadow battlecrab boss arena and a jump gate.
- **Exit:** the **jump gate** opens onto a Cylon resurrection signal.
- **Connecting thread:** the battlecrab’s **resurrection signal** is on a Cylon frequency; the decoder follows it to the Twelve Colonies.

- **Missing enemies:**

| Enemy | Archetype | Role / mechanic | Priority |
|---|---|---|---|
| Shadow warrior | phased humanoid | Cloaks, phases through cover, slices with energy claws | P0 |
| Centauri guard | humanoid | Sword and pistol, honour duels, calls for support | P0 |
| Narn warrior | humanoid | Heavy shotgun, scarred, berserk when wounded | P0 |
| Shadow battlecrab | large boss | Phase cloak, beam cuts across the arena, spawns warriors | P0 boss |
| Minbari warrior | humanoid | Stealth, pike, honour guard | P1 |
| Drazi | humanoid | Fast knife fighter, pack tactics | P1 |
| Psi Cop | humanoid | Telepathic stun, psi shield | P2 |
| Raider | humanoid | Zero-g pirate, grappling hook | P2 |

- **Hazard/gimmick:** station alarms lock doors; Shadow warriors are invisible
  unless the player uses a scanner pulse.
- **References:** Zocalo, Vorlon, “the Shadows are back”, ISN, “what do you
  want?”.

### 5.8 Battlestar Galactica — “Thirty-Three”

- **Arena:** Galactica’s hangar deck, CIC and a basestar’s organic corridor.
- **Existing assets:** industrial/military arena kit, crates, medkit, salvage.
- **Tone:** military survival; scarce ammo, constant alarms.
- **Visual identity:** Battlestar grey/amber military, DRADIS blue, Cylon white/red organic corridors.
- **Sections (6):**
  1. **Entry: Galactica hangar deck** — grey flight deck, Viper, deck crew and warning lights.
  2. **CIC** — blue/amber map table, DRADIS and military consoles.
  3. **Crew quarters** — cramped bunks, lockers, photos and dim strip lights.
  4. **Cylon basestar corridor** — white/red organic walls, red eye sweeps and resurrection fluid.
  5. **Resurrection hub / Hybrid chamber** — glowing tanks, cables and a Hybrid.
  6. **Jump core / exit portal** — Hybrid boss arena and a Cylon jump portal.
- **Exit:** the **Cylon jump portal** opens onto a Stargate address.
- **Connecting thread:** the Hybrid’s jump coordinates are a **Stargate address**; the decoder translates the chevrons.

- **Missing enemies:**

| Enemy | Archetype | Role / mechanic | Priority |
|---|---|---|---|
| Cylon Centurion | robot humanoid | Marching rifle fire, red eye sweep, resistant to stun | P0 |
| Humanoid Cylon | humanoid | Disguised as crew; reveals, hacks doors, resurrects | P0 |
| Basestar Hybrid | boss | Commands raiders, floods the arena with Cylon code | P0 boss |
| Cylon Raider | flying robot | Strafing runs, missiles, rebuilds after death | P1 |
| Cylon Centurion commander | robot variant | Gold/elite, shield, orders | P2 |

- **Hazard/gimmick:** resurrection: dead Cylons respawn once unless their
  resurrection node is destroyed; raider strafing runs.
- **References:** “frak”, “so say we all”, “thirty-three”, basestar,
  resurrection ship.

### 5.9 Stargate SG-1 — “Chevron Seven”

- **Arena:** SGC gate room, Abydos pyramid and a Goa’uld mothership corridor.
- **Existing assets:** military arena kit, crates, medkit, salvage.
- **Tone:** adventure/military; gate dialling, staff weapons, weird gods.
- **Visual identity:** SGC concrete/olive, Abydos ochre, Chulak forest green, Goa’uld gold/black.
- **Sections (6):**
  1. **Entry: SGC gate room** — concrete bunker, Stargate, ramp and blast door.
  2. **SGC corridors / briefing room** — military grey, maps and a dialling computer.
  3. **Abydos pyramid** — sand, hieroglyphs, ring platform and an orange sky.
  4. **Chulak forest / Jaffa camp** — pine trees, tents, staff-weapon racks and a campfire.
  5. **Goa’uld mothership** — gold/black corridors, hieroglyphs and a ring transporter.
  6. **Anubis throne / gate exit** — Anubis boss arena and an active Stargate.
- **Exit:** the **active Stargate** dials a wormhole to the Uncharted Territories.
- **Connecting thread:** Anubis’s **wormhole research** points to a Farscape wormhole; the Stargate connects to Moya’s location.

- **Missing enemies:**

| Enemy | Archetype | Role / mechanic | Priority |
|---|---|---|---|
| Jaffa | humanoid | Staff weapon, zat stun, honour challenge | P0 |
| Kull warrior | heavy humanoid | Armoured, energy repeater, immune to frontal stun | P0 |
| Replicator | small robot swarm | Blocks, consumes metal, reforms; must be disintegrated | P0 |
| Anubis | Goa’uld boss | Energy shield, ring teleport, summons Jaffa | P0 boss |
| Wraith | humanoid | Life drain, regenerates, feeds on downed enemies | P1 |
| Ori warrior | humanoid | Staff of light, fanatic charge | P1 |
| Goa’uld guard | humanoid variant | Gold armour, zat, elite | P2 |

- **Hazard/gimmick:** the Stargate iris cycles; ring transporters reposition
  enemies; Replicator swarm consumes cover.
- **References:** “chevron seven locked”, Jaffa, “kree”, naquadah, puddle
  jumper.

### 5.10 Farscape — “The Uncharted Territories”

- **Arena:** Moya’s living corridors and a Peacekeeper command carrier.
- **Existing assets:** industrial arena kit, crates, medkit, salvage, decoy.
- **Tone:** weird, colourful, practical-effect aliens.
- **Visual identity:** Warm organic browns/purples, Peacekeeper white/black, Scarran red/orange, Scorpius cold blue.
- **Sections (6):**
  1. **Entry: Moya’s hangar** — living organic ship, warm brown/purple and Pilot’s den.
  2. **Moya’s corridors** — pulsing walls, soft bioluminescence and DRDs.
  3. **Peacekeeper command carrier** — stark white/black military corridors and commandos.
  4. **Scarran dreadnought heat deck** — red/orange, heat vents and Scarran soldiers.
  5. **Scorpius’s laboratory / Aurora Chair** — cold blue, neural chair and wormhole diagrams.
  6. **Wormhole gate / starburst exit** — Scorpius boss arena and Moya’s starburst.
- **Exit:** **Moya’s starburst** opens a wormhole into a Federation pursuit ship’s path.
- **Connecting thread:** Scorpius’s wormhole research carries a **Federation homing beacon**; the decoder follows it to Blake’s 7.

- **Missing enemies:**

| Enemy | Archetype | Role / mechanic | Priority |
|---|---|---|---|
| Peacekeeper commando | humanoid | Coordinated rifle fire, riot shield, neural stun | P0 |
| Scarran soldier | reptilian humanoid | Heat breath, heavy armour, berserk | P0 |
| Scorpius | humanoid boss | Neuro-chip shocks, wormhole pull, summons Peacekeepers | P0 boss |
| Nebari | humanoid | Pale saboteur, stealth, gas grenades | P1 |
| Luxan | humanoid | Tentacle dreadlocks, heavy blade, battle rage | P1 |
| Hynerian | small humanoid | Fast, annoying, steals pickups | P2 |
| Sheyang | alien | Fire breath, fragile | P2 |

- **Hazard/gimmick:** Moya’s living ship shifts corridors; heat vents; wormhole
  pull.
- **References:** “frell”, Moya, Peacekeeper, Scorpius, wormhole.

### 5.11 Blake’s 7 — “Liberator”

- **Arena:** Liberator’s white corridors and a Federation pursuit ship.
- **Existing assets:** industrial arena kit, crates, medkit, salvage.
- **Tone:** gritty 70s dystopia; low ammo, teleport ambushes.
- **Visual identity:** 1970s white plastic Liberator, grey Federation corridors, red/black ops room, harsh studio lighting.
- **Sections (6):**
  1. **Entry: Liberator teleport bay** — white plastic corridors and a teleport dais.
  2. **Liberator flight deck** — white console, starfield and crew stations.
  3. **Federation pursuit ship** — grey/black corridors, troopers and security checkpoints.
  4. **Federation detention block** — bars, interrogation room and red lights.
  5. **Servalan’s command centre** — red/black ops room, maps and guards.
  6. **Federation teleport / exit pad** — Servalan boss arena and a teleport pad.
- **Exit:** the **Federation teleport pad** locks onto the Dalek signal.
- **Connecting thread:** Servalan’s files identify the **Dalek signal** that damaged the reality decoder; the teleport sends the crew to Skaro.

- **Missing enemies:**

| Enemy | Archetype | Role / mechanic | Priority |
|---|---|---|---|
| Federation trooper | humanoid | Rifle, gas grenade, squad advance | P0 |
| Mutoid | pale cyborg humanoid | Silent, ignores pain, self-destructs | P0 |
| Servalan | humanoid boss | Teleport, pistol, summons troopers, taunts | P0 boss |
| Security robot | robot | Slow, shielded, laser arm | P1 |
| Travis | humanoid elite | Cybernetic arm, blade, ambush | P1 |
| Federation officer | humanoid variant | Buffs troopers, calls reinforcements | P2 |

- **Hazard/gimmick:** teleport ambushes; limited pickups; ship alarms.
- **References:** Liberator, Servalan, Travis, teleport, Federation.

### 5.12 Doctor Who — “The Skaro Protocol” (finale)

- **Arena:** Dalek saucer, Skaro wasteland and the Emperor’s chamber.
- **Existing assets:** all eight Daleks, the phaser, crates, medkit, salvage.
- **Tone:** cosmic horror, camp, “exterminate”.
- **Visual identity:** Bronze/black Dalek saucer, Skaro grey/brown wasteland, green/cyan Emperor chamber.
- **Sections (6):**
  1. **Entry: Dalek saucer airlock** — dark bronze, roundels and “EXTERMINATE” stencils.
  2. **Dalek corridor / detention cells** — sliding doors, energy bars and Dalek patrols.
  3. **Skaro wasteland / petrified forest** — grey/brown, dead trees, ruins and a red sky.
  4. **Dalek control room** — bronze/black consoles, screens and a Supreme Dalek.
  5. **Emperor’s chamber / throne** — a huge Emperor Dalek, energy shield and green/cyan light.
  6. **Reality door / Red Dwarf return** — the decoder gate, Emperor boss arena and the way home.
- **Exit:** the **reality door** returns to Red Dwarf, closing the campaign.
- **Connecting thread:** the Emperor’s signal caused the decoder fault; the final fragment restores the ship. This is the end of the chain.

- **Missing enemies:**

| Enemy | Archetype | Role / mechanic | Priority |
|---|---|---|---|
| Cyberman | humanoid | Marching rifle, armour, upgrade/adapt | P0 |
| Sontaran | stout humanoid | Short-range blaster, headbutt, clone wave | P0 |
| Ice Warrior | reptilian humanoid | Slow armoured melee, sonic weapon | P0 |
| Emperor Dalek | large Dalek boss | Summons Daleks, energy shield, saucer beams | P0 boss |
| Weeping Angel | statue | Only moves when unobserved; instant lunge | P1 |
| Auton | humanoid | Disguised as props; plastic hands | P1 |
| Judoon | rhino humanoid | Bounty hunter; stun and arrest | P1 |
| Silurian | reptilian humanoid | Heat weapon, underground ambush | P2 |
| Zygon | humanoid | Mimics other enemies | P2 |
| Clockwork Droid | robot | Masked, blade, slow but relentless | P2 |
| Vashta Nerada | shadow swarm | Particle hazard; lights repel it | P2 |

- **Hazard/gimmick:** Weeping Angels freeze when observed; the Emperor’s shield
  cycles; Dalek saucer doors lock.
- **References:** “exterminate”, TARDIS, Gallifrey, jelly baby, “reverse the
  polarity of the neutron flow”.

### 5.13 Transition and thread summary

| From → To | Exit gate | Carry-over clue | Payoff in next level |
|---|---|---|---|
| Red Dwarf → Star Trek | Maintenance lift becomes a reality door | Inquisitor’s reality-key fragment with a Starfleet distress call | Tholian border station |
| Star Trek → Firefly | Tholian web-gate | Reaver distress beacon caught in the web | Reaver derelict |
| Firefly → Alien | Serenity cargo airlock | Blue Sun cortex chip with Weyland-Yutani biohazard code | Hadley’s Hope |
| Alien → Futurama | Escape shuttle umbilical | Fossilised Planet Express delivery tag | 31st-century delivery route |
| Futurama → Hitchhiker’s | Robot Santa’s gift chute | Vogon demolition order hidden in the naughty list | Vogon fleet |
| Hitchhiker’s → Babylon 5 | Vogon demolition pod | Demolition target: Babylon 5 | Station under threat |
| Babylon 5 → Battlestar Galactica | Jump gate | Cylon resurrection signal | Basestar |
| Battlestar Galactica → Stargate | Cylon jump portal | Stargate address in the Hybrid’s jump coordinates | SGC gate room |
| Stargate → Farscape | Active Stargate | Anubis’s wormhole research points to Moya | Uncharted Territories |
| Farscape → Blake’s 7 | Moya’s starburst | Federation homing beacon in Scorpius’s research | Liberator pursuit |
| Blake’s 7 → Doctor Who | Federation teleport pad | Servalan’s files identify the Dalek signal | Skaro |
| Doctor Who → Red Dwarf | Reality door | Final decoder fragment | Campaign complete |

## 6. Existing assets and re-homing

| Current asset | New home |
|---|---|
| 8 Daleks | Doctor Who |
| Klingon, Gorn, Romulan scout/commander | Star Trek |
| Rimmer decoy, Kryten drone, Canary, medkit, salvage crate | Red Dwarf only; other levels get their own pickup props |
| Four Red Dwarf arenas | Red Dwarf level (four of its seven sections) and hub |
| Tribbles | Star Trek (neutral hazard) |
| Phaser, crates, effects, HUD | Global player kit |

No current enemy is deleted. The existing enemy kinds are re-tagged by series
and only spawned in that series’ level. The four existing arenas keep their
geometry but get a Red Dwarf-only decal pass: the current cross-show labels
(TARDIS, HAL 9000, 42, etc.) move to their own levels. Add the bunk room,
laundry and galley sections; the existing four arenas cover cargo, observation,
drive and engine, with the reality door in the Engine Room.

## 7. Missing enemy master list

This is the full roster, including optional P2 enemies. The “new models” count
assumes one mesh per enemy (variants may share a rig/mesh).

| Series | New enemies | Boss | P0 | P1 | P2 |
|---|---|---:|---:|---:|---:|
| Red Dwarf | Polymorph, Simulant, GELF, Wax Droid, Rogue Skutter | Inquisitor | 3 | 2 | 1 |
| Star Trek | Tholian, Orion pirate | Tholian Web-Master | 3 | 2 | 1 |
| Firefly | Reaver, Alliance trooper, Blue Sun, Bounty hunter, Security drone | Reaver captain | 3 | 2 | 1 |
| Alien | Xenomorph Drone, Facehugger, Warrior, Runner, Colonial Marine, Android, Chestburster | Queen | 3 | 3 | 2 |
| Futurama | Robot Mafia, Omicronian, Killbot, Decapodian, DOOP trooper, Hypnotoad, Space wasp | Robot Santa | 3 | 3 | 2 |
| Hitchhiker’s | Vogon guard, Krikkit robot, Bugblatter, Sirius robot, Golgafrinchan, Magrathean | Vogon Captain | 3 | 2 | 2 |
| Babylon 5 | Shadow warrior, Centauri, Narn, Minbari, Drazi, Psi Cop, Raider | Shadow battlecrab | 4 | 2 | 2 |
| Battlestar Galactica | Cylon Centurion, Humanoid Cylon, Raider, Hybrid, Centurion commander | Basestar Hybrid | 3 | 1 | 1 |
| Stargate | Jaffa, Kull warrior, Replicator, Wraith, Ori warrior, Goa’uld guard | Anubis | 4 | 2 | 1 |
| Farscape | Peacekeeper, Scarran, Nebari, Luxan, Hynerian, Sheyang | Scorpius | 3 | 2 | 2 |
| Blake’s 7 | Federation trooper, Mutoid, Security robot, Travis, Officer | Servalan | 3 | 2 | 1 |
| Doctor Who | Cyberman, Sontaran, Ice Warrior, Weeping Angel, Auton, Judoon, Silurian, Zygon, Clockwork Droid, Vashta Nerada | Emperor Dalek | 4 | 3 | 4 |

Totals: **39 P0**, **26 P1**, **20 P2** — about **85 new enemy models** for the
full roster, plus variants that reuse kits.

### Scope tiers

- **Minimum campaign (22–24 new models):** one signature enemy and one boss per
  level. Star Trek and Doctor Who can use their existing Klingon/Gorn/Romulan
  and Dalek rosters as the signature slot, so each only needs a new boss; the
  other ten levels need a new signature plus a boss. This is the recommended
  first target.
- **Core campaign (~39 models):** all P0 enemies, enough for 3–4 enemy types per
  level.
- **Full campaign (~85 models):** all P1/P2 enemies and variants.

## 8. Shared archetypes and production strategy

Do not model every enemy from scratch. Build five modular families:

1. **Humanoid soldier kit** — one base body, shared `humanoid` rig, per-faction
   armour/head/weapon kits. Covers Alliance, Jaffa, Peacekeeper, Federation,
   Centauri, Narn, Minbari, Ori, Vogon guard, etc.
2. **Robot kit** — one segmented robot rig; kits for Cylon, Krikkit, Killbot,
   Security robot, Rogue Skutter, Clockwork Droid, Robot Mafia.
3. **Creature kit** — quadruped/ceiling rig for Xenomorph, Runner, Bugblatter,
   GELF, Polymorph.
4. **Boss kit** — large base with bespoke silhouette: Queen, Inquisitor,
   Emperor Dalek, Shadow battlecrab, Robot Santa, Scorpius, Servalan, Anubis.
5. **Swarm kit** — Facehugger, Replicator, Space wasp, Brain Slug, Vashta
   Nerada particles.

Variants use palette swaps and one or two attachment meshes, exactly like the
current eight Daleks. This is how 39 P0 enemies stay affordable.

Asset rules:

- Keep the existing export contract: one OBJ per variant, named rigid parts,
  feet/base origin, +Y up, +Z forward, u16-safe, HD/LOD pairs where practical.
- Reuse the `humanoid` and `dalek` rig modules; add `creature.rs` and `boss.rs`
  for the new families.
- Every enemy gets a `Series` tag; spawn tables only select enemies from the
  current level’s series.
- Bosses may use bespoke part sets, but still expose the same `Enemy` interface.

## 9. Technical integration

### Data model

```rust
enum Series {
    RedDwarf, StarTrek, Firefly, Alien, Futurama, Hitchhikers,
    Babylon5, Battlestar, Stargate, Farscape, Blakes7, DoctorWho,
}

enum TransitionKind {
    Door, Lift, Portal, Stargate, Transporter, Starburst, JumpGate, RealityDoor,
}

struct SectionDef {
    name: &'static str,
    motif: &'static str,
    palette: SeriesPalette,
    lighting: LightingPreset,
    props: &'static [PropKind],
    waves: &'static [SpawnTable],
}

struct ExitGate {
    kind: TransitionKind,
    position: Vec3,
    locked_label: &'static str,
    transition_text: &'static str,
}

struct LevelDef {
    series: Series,
    title: &'static str,
    intro: &'static str,
    music: MusicTheme,
    sections: &'static [SectionDef], // at least 6
    boss: Option<EnemyKind>,
    objective: ObjectiveKind,
    exit: ExitGate,
    thread: &'static str, // concrete clue carried to the next level
}
```

- Add `Series` to `EnemyKind`; keep `Faction` for Star Trek’s internal
  Klingon/Romulan/Gorn alliances and for neutral/hostile logic.
- `kind_stats()` gains the new enemy kinds.
- `World` becomes section-based. Each level builds at least six sections
  connected by halls/airlocks; the player spawns in the entry section and the
  exit gate is in the final section. The four existing generators become the
  Red Dwarf section set, and new generators share a modular corridor/hangar/
  planet kit.
- Each section is a self-contained module with its own bounds, obstacle list,
  mesh batches, glows, spawn points and `SeriesPalette`. Sections join through
  portal/door seams; the level is a graph of modules, not one large rectangle.
  Cull and batch per section so adding rooms does not blow up frame cost.
- Every `MeshBuilder` call receives a `SeriesPalette` and prop kit. Wall
  panels, floors, ceilings, lights, consoles, crates and decals are all
  series-specific. There is no default Red Dwarf texture in another level.
- Spawn tables are section-local and series-local; `spawn_position` and AI
  targeting never pull from another series.
- The level is complete only when the objective is done, the boss/elite is
  cleared and the player enters the exit gate. Add
  `Outcome::LevelCleared` and a short transition state that loads the next
  `LevelDef`.
- Validate the section graph in tests: at least six sections, one entry, one
  exit, every section reachable, every exit gate triggerable, no enemy from a
  different series.

### Asset loading

The full roster would make the current all-at-startup `Assets` struct too large.
Split it:

- `CoreAssets` — player phaser, HUD, effects, pickups, Red Dwarf hub.
- `SeriesAssets` — loaded on level entry from embedded `include_str!`/bytes,
  cached for replay.
- Drop the previous series’ meshes when leaving a level (or keep a small LRU
  cache). This keeps startup and memory bounded as the roster grows.

### UI

- **Reality map:** 12 nodes in 4 acts, with channel static, show icon/colour and
  completion state.
- **Channel card:** show name, level name, enemy ecology, one-line objective.
- **Codex:** unlocked enemies, bosses and references, grouped by series.
- **HUD:** existing objective panel and beacon work unchanged; after the
  objective and boss are complete the beacon retargets to the exit gate and the
  panel switches to “REACH THE [DOOR/LIFT/PORTAL]”.
- **Transition card:** a short in-engine wipe with the next show’s channel
  number, title and the carry-over clue.

### Audio

- Keep the existing synth engine. Use four base loops (industrial, military,
  eerie, cartoon) with per-series instrumentation, rather than 12 bespoke
  tracks.
- Per-series stingers: Dalek screech, Vogon poetry, Reaver scream, Cylon
  eye-sweep, Stargate dialling.

## 10. Production phases

| Phase | Levels | New models | Notes |
|---|---|---:|---|
| 0 | Red Dwarf, Star Trek, Doctor Who | 6–8 | Re-home existing assets; prove the series data model and boss framework |
| 1 | Firefly, Alien, Futurama | 6–9 | Humanoid, creature and robot kits |
| 2 | Hitchhiker’s, Babylon 5, Battlestar | 6–9 | Weird hazards, Shadow/phase enemy, resurrection |
| 3 | Stargate, Farscape, Blake’s 7 | 6–9 | Swarm, heat, teleport ambushes |
| 4 | P1/P2 variants | 20–30 | Full roster, codex, balance, challenge modes |

Each phase ships three complete levels, which means at least 18 distinct
sections. A phase is not done until its sections have unique palettes,
lighting, props, ambience, exits and story threads.

Phase 0 is the critical slice: it proves that a level can be completely
series-isolated while reusing the existing Daleks, Star Trek factions and Red
Dwarf arenas. Every phase must ship complete six-section levels with their own
palette, lighting, props, music layer and exit gate; greybox rooms and shared
Red Dwarf dressing are not shippable.

## 11. Risks and caveats

- **Scope:** 85 enemies and 12 arenas is a large fan project. Start with the
  22–24-model minimum and ship one act at a time. The revised scope is 12 levels ×
  at least 6 sections = 72+ distinct spaces; kit-bash geometry, but give every
  section a show-specific palette, lighting, props and sound.
- **Licensing:** this is a non-commercial fan tribute. Keep the existing
  disclaimer; do not use official logos or imply endorsement. The current game
  already uses show names directly, so this is a continuation of that posture.
- **Tone whiplash:** separate intros, palettes and music are essential. Alien
  should not feel like Futurama.
- **Performance:** 4–6 enemy types per level, with LODs and the existing batch
  renderer. Do not load all 12 series at once.
- **References:** keep them as painted decals and props, not cross-franchise
  enemy spawns.

## 12. Suggested next step

1. Approve the 12-show slate and the order.
2. Build Phase 0: series data model, reality map, Red Dwarf hub, Star Trek
   level and Doctor Who level using existing assets.
3. Model the six Phase 0 missing enemies: Polymorph, Inquisitor, Cyberman,
   Emperor Dalek, Tholian and Tholian Web-Master.
4. Playtest the Red Dwarf tutorial and the Skaro finale before committing to
   the remaining nine levels.

The detailed first-level plan is in
[MILESTONES_LEVEL01.md](MILESTONES_LEVEL01.md).

## Appendix: alternate show suggestions

If any of the chosen six do not fit, these are strong substitutes:

- **The Expanse** — protomolecule hybrids, Martian power armour, ring gates.
- **Space: 1999** — Eagle pilots, alien probes, Maya’s transformations.
- **Lost in Space** — robot, Dr. Smith, alien jungle.
- **The Orville** — Krill, Kaylon, quantum weapons.
- **Lexx** — Mantrid drones, Cluster lizards, Divine Shadow.
- **The Fifth Element** — Mangalores, Zorg’s mercenaries, Diva stage (film, not
  TV).
