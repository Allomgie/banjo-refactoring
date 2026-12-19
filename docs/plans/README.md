# Plans

The design plans of waves 4 and 5 of the game core (`bt-game-core`) and of
wave 6, the session and the concrete `World` of the game (`bt-game`). A
plan fixes the shape of the code before it is ported: the types, the
signatures, the cut into files and the names, under the oracle's contract
(`VERIFICATION.md`) and the rules (`RULES.md`). The porter of a unit writes
the bodies from the decompiled C and the plan; the code review checks the
code against the plan's ids first.

## What is here

The **interface plan** of each sub-wave: what more than one group of
units shares (the state pattern, the shared types and ids, the service
traits between modules, the vocabulary). The group plans of a sub-wave
are planned against it and may not redefine what it fixes.

| Sub-wave | Plan | Scope |
|---|---|---|
| 4a | [4a/INTERFACE.md](4a/INTERFACE.md) | the actor framework (`actors::framework`) |
| 4b | [4b/INTERFACE.md](4b/INTERFACE.md) | the world and the subsystem core (`world::*`, `subsystems::*`) |
| 4c | [4c/INTERFACE.md](4c/INTERFACE.md) | the player's core (`actors::player`) |
| 4d | [4d/INTERFACE.md](4d/INTERFACE.md) | the leaves of the game core (the modules below the core modules) |
| 5-0 | [5-0/INTERFACE.md](5-0/INTERFACE.md) | wave 5, the actor kinds and the level content |
| 6-0 | [6-0/INTERFACE.md](6-0/INTERFACE.md) | wave 6, the session (`bt_game::session`) and the concrete `World` |

Each plan is final: its last section holds the author's answers to its
open questions, and where an answer differs from the text above it, the
answer holds.

The **group plans** follow in `<sub-wave>/g<n>/` (4d's leaf groups in
`4d/l<n>/`), one file per unit; the first unit's plan holds the group's
progress note and its open questions. Wave 5's group plans are named by
the group of 5-0's cut (`5a/g1` is 5a-1, the doors; `5b/g1` the shared
enemy AI; `5c/g6` the minigame shell). All 28 group plans of wave 5
are here (5a/g1..g5, 5b/g1..g8, 5c/g1..g11, 5d/g1..g4), with the author's
answers to wave 5's question catalog applied (December 2026). Wave 6's
four group plans are in `6-1/` (the session core and the front ends),
`6-W/` (the concrete `World`), `6-2/` (the game select) and `6-3/`
(Bottles' revenge), with the author's answers applied; where they change
a wave-5 plan, that plan carries an erratum line under its title. Group 7-L (`7-L/`) plans the rest of the lower crates (three units) and holds the check of the mapping's `none::*` targets (`none_check.md`). Questions
that wave 4's catalog left to the plan check before porting are still
open in their plans.

## Reading them

- The plans were written in the coordinator's workspace outside this
  repository and are copied unchanged. Paths in them (`B/…`,
  `claude-workspace/…`, `workers/…`, the scratch crates where the
  declarations were compiled, the progress notes at the top) refer to that
  workspace; the repository state they were planned against is commit
  `af49620`.
- Other documents they cite (stage F's decision record, the planner brief,
  the list of open questions) live in that workspace too. Decisions that
  change the architecture are recorded in `ARCHITECTURE.md` when they are
  ported.
- The plans name the original symbols and describe what the C does; they
  quote no C and no assembly, and they contain no ROM content (R-1.1,
  R-1.9, R-1.10). Numbers in them are offsets, sizes and literals of the
  code.
