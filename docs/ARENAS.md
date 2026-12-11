# Arena dressing and sci-fi references

The four arenas keep their existing rectangular bounds, collision contract and
spawn/objective markers. A shared dressing pass adds side bays, short service
runs, terminals and old-spaceship clutter inside those bounds.

## Cargo Bay

- Salvage alcove on the left wall (`x -18.5..-14.4`, `z -0.3..4.7`) with a
  2.2 m doorway, terminal, lockers, cable spool, barrel, extinguisher and work
  lamp.
- Front-right service crawl (`x 11.6..18.5`, `z 10.42..12.5`) with a central
  opening and an open east end, cable trays, conduit drops, a vent and junction
  boxes.
- Three extra terminals: bay terminal, right-wall duty console and a rear-left
  salvage desk.
- Painted labels: **SMEG** and **STARBUG** (Red Dwarf), **JEFFERIES TUBE**
  (Star Trek) and **42** (The Hitchhiker's Guide to the Galaxy).

## Drive Room

- Forward bay on the right (`x 13.0..17.4`, `z 10.2..12.5`) with a 2.0 m
  doorway, terminal, lockers, vent, extinguisher, junction box and lamp.
- Enclosed front-left service run (`x -17.4..-12.4`, `z 10.55..12.5`) with two
  1.5 m doorways, ribs, cable run, vents, junction boxes and a warning placard.
- Three extra terminals: bay terminal, starboard-wall tech console and a
  free-standing port-deck console.
- The free-standing gallery desk at `(8.6, 0, 7.4)` is the navigation/repair
  anchor for objectives that need a console.
- Painted labels: **HOLLY** (Red Dwarf), **KOBAYASHI MARU** (Star Trek),
  **TARDIS** (Doctor Who) and **NOSTROMO** (Alien).

## Observation Deck

- Starboard chart bay between the two right-hand benches
  (`x 17.1..21.9`, `z 1.85..4.15`) with a 1.7 m doorway, terminal, two shallow
  lockers, barrel, vent and work lamp.
- Front-right recessed passage (`x 12.9..17.0`, `z 8.75..10.5`) with an inner
  opening and an open east end, junction boxes, vent, cable run and a floor
  guide strip.
- Three extra terminals: bay terminal, port-wall console in the bench gap and a
  free-standing gallery desk.
- The gallery desk at `(8.6, 0, 7.4)` is also the Observation Deck navigation
  anchor.
- Painted labels: **TEA. EARL GREY. HOT.** (Star Trek: The Next Generation),
  **RURA PENTHE** (Star Trek), **GALLIFREY** (Doctor Who) and **SERENITY**
  (Firefly).

## Engine Room

- Right-front tool bay (`x 13.0..17.4`, `z 11.7..14.0`) with a 2.0 m doorway,
  terminal, two lockers, barrel, vent, extinguisher, junction box and lamp.
- Reactor controls console at `(6.8, 0, 4.2)` on the starboard reactor approach,
  marked with a cyan holo ring, a dedicated glow and the objective beacon. This
  is the real anchor for the Engine Room Hack mission, so the "return to the
  console" step is no longer an arbitrary point near the player.
- Enclosed front-left service conduit (`x -17.4..-12.6`, `z 11.2..14.0`) with
  two 1.5 m doorways, barrel, tool cart, vent, junction boxes, cable run and a
  warning placard.
- Three extra terminals: bay terminal, port coolant-tank console and a
  starboard reactor-approach console.
- Painted labels: **SELF-SEALING STEM BOLT** (Star Trek: Deep Space Nine),
  **JELLY BABY** (Doctor Who), **HAL 9000** (2001: A Space Odyssey) and
  **FHLOSTON PARADISE** (Futurama).

## Implementation notes

- The labels are a single 4×4 painted decal atlas in `src/textures.rs`; each
  arena adds one static, textured decal mesh, so there is no per-frame mesh
  creation.
- Solid consoles, lockers, partitions and barrels add AABBs to
  `World.obstacles`; wall pipes/cables are non-blocking detail. Walkable routes
  stay at least 1.2 m wide.
- Added static geometry stays under roughly 25k triangles per arena. The
  renderer batches it through the existing floor/wall/detail/emissive meshes.
- The existing crate instances, nav console, star map, reactor, vents, rescue
  centre, objective anchors and enemy spawn markers were left intact.
