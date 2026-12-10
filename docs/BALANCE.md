# Balance notes

These runs use the autoplay bot in god mode, so they measure route completion,
pacing, score and kill counts rather than human survivability. They were run
headless at 640×360, so frame rates are not meaningful performance numbers.

## Full campaign matrix

| Crew | Route | Faction presence | Result | Game time | Score | Kills |
| --- | --- | --- | --- | ---: | ---: | ---: |
| Lister | Observation / Repair | Cameo | Victory | 124.7 s | 25,259 | 60 |
| Rimmer | Observation / Repair | Cameo | Victory | 158.8 s | 20,635 | 58 |
| Cat | Observation / Repair | Cameo | Victory | 128.8 s | 21,197 | 58 |
| Kryten | Observation / Repair | Cameo | Victory | 183.1 s | 19,874 | 58 |
| Lister | Drive Room / Defend | Cameo | Victory | 127.0 s | 25,512 | 61 |
| Rimmer | Drive Room / Defend | Cameo | Victory | 169.0 s | 20,707 | 62 |
| Cat | Drive Room / Defend | Cameo | Victory | 150.9 s | 21,760 | 63 |
| Kryten | Drive Room / Defend | Cameo | Victory | 171.2 s | 21,035 | 62 |
| Cat | Observation / Repair | Full Cold War | Victory | 148.7 s | 28,604 | 60 |
| Lister | Observation / Repair | Off | Victory | 112.7 s | 21,007 | 56 |

## Current tuning targets

- Rescue hold: 14 s.
- Repair / Hack hold: 18 s.
- Drive Room console defence: 24 s in the campaign (32 s in free play), 5 m ring.
- Contested objectives progress at 35% speed instead of stalling.
- Cargo salvage: 3 crates, 60 s fallback extraction.
- Reactor meltdown: 20 s timer, 3 s lift hold.
- Supreme Dalek: 640 HP, two escort phases.
- Faction truce: 5.0 favor, supporting fire interval ×0.72; provoking a patrol
  resets its favor and makes it hostile.
- Stealth: 18 m searchlight, 40° half-angle, 8 s data-core slice; 100% detection
  or 25% Sentinel damage triggers the alarm and turns the run into free play.

## Watch items

- Lister's fire-rate/hull package produces the highest scores; he is the
  straightforward damage class, so a modest lead is expected.
- Rimmer and Kryten finish slower because their kits are defensive/utility.
  Their kill counts are comparable, so this is a pacing difference rather than a
  missing-power problem.
- Full faction presence inflates score because it adds extra enemies and salvage
  opportunities. That is intended for the "Cold War" mode.
- Re-run this matrix after any change to the salvage crate count, escape timer,
  defend ring, boss health or faction aggression.
