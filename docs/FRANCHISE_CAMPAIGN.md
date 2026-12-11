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
   kits make 12 levels affordable. The minimum campaign needs 24 new models,
   not 74.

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
- The final channel is Skaro. The Daleks are using the decoder to find their
  way into Red Dwarf’s reality. The last level is a Dalek finale, not a
  crossover battle.
- After the finale, the hub returns to normal and the 12 levels remain
  replayable from the reality map.

## 3. Campaign structure

- **12 levels, 4 acts of 3.** Each level is a 15–25 minute mission with 2–4
  combat waves, one objective and a boss/elite finish.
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

## 4. The 12 levels

Priority key: **P0** = required for the first playable version of the level;
**P1** = second-pass variety; **P2** = optional/easter egg.

### 4.1 Red Dwarf — “The Diesel Decks” (tutorial)

- **Arena:** the existing Cargo Bay, Drive Room, Observation Deck and Engine
  Room, plus a new bunk-room/laundry set. This is the only level that reuses the
  current arenas wholesale.
- **Existing assets:** Rimmer decoy, Kryten drone, Canary, medkit, salvage
  crate, tribbles (as a nuisance, not a faction), the four current arenas.
- **Tone:** grimy, funny, low-stakes until the Inquisitor arrives.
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

### 4.2 Star Trek — “The Cold War”

- **Arena:** a TOS neutral station on the Klingon/Romulan border: round-cornered
  corridors, a conference room, a shuttlebay and a burning ambassadorial deck.
- **Existing assets:** Klingon warrior, Gorn warrior, Romulan scout/commander
  (all Blender-authored, rigged).
- **Tone:** TOS cold-war episode; factions distrust each other, then a third
  force attacks everyone.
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

### 4.3 Firefly — “The Black”

- **Arena:** Serenity’s cargo hold and dining area, then a derelict transport
  with Reaver graffiti; a short spacewalk corridor.
- **Existing assets:** crates, medkit, salvage, Rimmer decoy (as a holographic
  distraction), the industrial arena kit.
- **Tone:** western-in-space; quiet, then savage.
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

### 4.4 Alien — “Hadley’s Hope”

- **Arena:** colony corridors, medlab, nest, loading bay; steam, strobes and
  low ceilings.
- **Existing assets:** crates, salvage, medkit, industrial arena kit.
- **Tone:** survival horror; fewer enemies, much higher tension.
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

### 4.5 Futurama — “Robot Hell”

- **Arena:** Planet Express hangar, then Robot Hell’s carnival corridor and a
  robot disco.
- **Existing assets:** crates, medkit, salvage, decoy, drones.
- **Tone:** bright, fast, cartoon violence.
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

### 4.6 The Hitchhiker’s Guide to the Galaxy — “The Vogon Constructor Fleet”

- **Arena:** Vogon ship bureaucracy deck, then the Heart of Gold’s infinite
  corridor and a Magrathean workshop.
- **Existing assets:** crates, medkit, salvage, decoy, drones.
- **Tone:** absurd bureaucracy and cosmic whimsy.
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

### 4.7 Babylon 5 — “The Shadow War”

- **Arena:** Babylon 5’s Zocalo, docking bay and command level; then a Shadow
  vessel’s organic interior.
- **Existing assets:** industrial/station arena kit, crates, medkit, salvage.
- **Tone:** 90s space opera; diplomatic tension, ancient horror.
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

### 4.8 Battlestar Galactica — “Thirty-Three”

- **Arena:** Galactica’s hangar deck, CIC and a basestar’s organic corridor.
- **Existing assets:** industrial/military arena kit, crates, medkit, salvage.
- **Tone:** military survival; scarce ammo, constant alarms.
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

### 4.9 Stargate SG-1 — “Chevron Seven”

- **Arena:** SGC gate room, Abydos pyramid and a Goa’uld mothership corridor.
- **Existing assets:** military arena kit, crates, medkit, salvage.
- **Tone:** adventure/military; gate dialling, staff weapons, weird gods.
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

### 4.10 Farscape — “The Uncharted Territories”

- **Arena:** Moya’s living corridors and a Peacekeeper command carrier.
- **Existing assets:** industrial arena kit, crates, medkit, salvage, decoy.
- **Tone:** weird, colourful, practical-effect aliens.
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

### 4.11 Blake’s 7 — “Liberator”

- **Arena:** Liberator’s white corridors and a Federation pursuit ship.
- **Existing assets:** industrial arena kit, crates, medkit, salvage.
- **Tone:** gritty 70s dystopia; low ammo, teleport ambushes.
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

### 4.12 Doctor Who — “The Skaro Protocol” (finale)

- **Arena:** Dalek saucer, Skaro wasteland and the Emperor’s chamber.
- **Existing assets:** all eight Daleks, the phaser, crates, medkit, salvage.
- **Tone:** cosmic horror, camp, “exterminate”.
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

## 5. Existing assets and re-homing

| Current asset | New home |
|---|---|
| 8 Daleks | Doctor Who |
| Klingon, Gorn, Romulan scout/commander | Star Trek |
| Rimmer decoy, Kryten drone, Canary, medkit, salvage crate | Red Dwarf (props can also appear as neutral pickups in other levels) |
| Four Red Dwarf arenas | Red Dwarf level/hub |
| Tribbles | Star Trek (neutral hazard) |
| Phaser, crates, effects, HUD | Global player kit |

No current enemy is deleted. The existing enemy kinds are re-tagged by series
and only spawned in that series’ level.

## 6. Missing enemy master list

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

- **Minimum campaign (24 new models):** one signature enemy and one boss per
  level, with existing Daleks/Klingon/Gorn/Romulan covering Doctor Who and Star
  Trek’s signature slots. This is the recommended first target.
- **Core campaign (~39 models):** all P0 enemies, enough for 3–4 enemy types per
  level.
- **Full campaign (~85 models):** all P1/P2 enemies and variants.

## 7. Shared archetypes and production strategy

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
current eight Daleks. This is how 33 P0 enemies stay affordable.

Asset rules:

- Keep the existing export contract: one OBJ per variant, named rigid parts,
  feet/base origin, +Y up, +Z forward, u16-safe, HD/LOD pairs where practical.
- Reuse the `humanoid` and `dalek` rig modules; add `creature.rs` and `boss.rs`
  for the new families.
- Every enemy gets a `Series` tag; spawn tables only select enemies from the
  current level’s series.
- Bosses may use bespoke part sets, but still expose the same `Enemy` interface.

## 8. Technical integration

### Data model

```rust
enum Series {
    RedDwarf, StarTrek, Firefly, Alien, Futurama, Hitchhikers,
    Babylon5, Battlestar, Stargate, Farscape, Blakes7, DoctorWho,
}

struct LevelDef {
    series: Series,
    title: &'static str,
    arena: ArenaKind,
    intro: &'static str,
    music: MusicTheme,
    waves: &'static [SpawnTable],
    boss: Option<EnemyKind>,
    objective: ObjectiveKind,
}
```

- Add `Series` to `EnemyKind`; keep `Faction` for Star Trek’s internal
  Klingon/Romulan/Gorn alliances and for neutral/hostile logic.
- `kind_stats()` gains the new enemy kinds.
- `World` gains per-series arena dressing; the four existing generators become
  the Red Dwarf set, and new generators share a modular corridor/hangar/planet
  kit.
- Spawn tables are level-local; `spawn_position` and AI targeting never pull
  from another series.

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
- **HUD:** existing objective panel and beacon work unchanged; the only change
  is the series palette and music.

### Audio

- Keep the existing synth engine. Use four base loops (industrial, military,
  eerie, cartoon) with per-series instrumentation, rather than 12 bespoke
  tracks.
- Per-series stingers: Dalek screech, Vogon poetry, Reaver scream, Cylon
  eye-sweep, Stargate dialling.

## 9. Production phases

| Phase | Levels | New models | Notes |
|---|---|---:|---|
| 0 | Red Dwarf, Star Trek, Doctor Who | 6–8 | Re-home existing assets; prove the series data model and boss framework |
| 1 | Firefly, Alien, Futurama | 6–9 | Humanoid, creature and robot kits |
| 2 | Hitchhiker’s, Babylon 5, Battlestar | 6–9 | Weird hazards, Shadow/phase enemy, resurrection |
| 3 | Stargate, Farscape, Blake’s 7 | 6–9 | Swarm, heat, teleport ambushes |
| 4 | P1/P2 variants | 20–30 | Full roster, codex, balance, challenge modes |

Phase 0 is the critical slice: it proves that a level can be completely
series-isolated while reusing the existing Daleks, Star Trek factions and Red
Dwarf arenas.

## 10. Risks and caveats

- **Scope:** 74 enemies and 12 arenas is a large fan project. Start with the
  24-model minimum and ship one act at a time.
- **Licensing:** this is a non-commercial fan tribute. Keep the existing
  disclaimer; do not use official logos or imply endorsement. The current game
  already uses show names directly, so this is a continuation of that posture.
- **Tone whiplash:** separate intros, palettes and music are essential. Alien
  should not feel like Futurama.
- **Performance:** 4–6 enemy types per level, with LODs and the existing batch
  renderer. Do not load all 12 series at once.
- **References:** keep them as painted decals and props, not cross-franchise
  enemy spawns.

## 11. Suggested next step

1. Approve the 12-show slate and the order.
2. Build Phase 0: series data model, reality map, Red Dwarf hub, Star Trek
   level and Doctor Who level using existing assets.
3. Model the six Phase 0 missing enemies: Polymorph, Inquisitor, Cyberman,
   Emperor Dalek, Tholian and Tholian Web-Master.
4. Playtest the Red Dwarf tutorial and the Skaro finale before committing to
   the remaining nine levels.

## Appendix: alternate show suggestions

If any of the chosen six do not fit, these are strong substitutes:

- **The Expanse** — protomolecule hybrids, Martian power armour, ring gates.
- **Space: 1999** — Eagle pilots, alien probes, Maya’s transformations.
- **Lost in Space** — robot, Dr. Smith, alien jungle.
- **The Orville** — Krill, Kaylon, quantum weapons.
- **Lexx** — Mantrid drones, Cluster lizards, Divine Shadow.
- **The Fifth Element** — Mangalores, Zorg’s mercenaries, Diva stage (film, not
  TV).
