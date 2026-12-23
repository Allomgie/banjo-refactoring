# Reconciliation of wave 5a, part B (batches 4, 6 and 8; 51 units)

Date: 2026-12-23. Reviewed commit: `85e32609`. Criteria: `docs/reviews/CRITERIA.md` §9a and §7.
Paths are short: `interactables/` stands for `crates/bt-game-content/src/interactables/`.

Result: 10 findings withdrawn (8 minor, 2 nit), 10 narrowed, no bug and no major withdrawn.
Three file grades moved, one module grade moved (`shock_pad_switch` 1.5 to 1.0).
Nothing was built or run; the pass is reading only.

## Withdrawals

"5-0" is `docs/plans/5-0/INTERFACE.md`. "Amendment" is its §3.5, "Amendment (2026-12-20): the
narrow services trait", which records the author's own answer.

| Unit | File:line | Old tag | Decision and source | File grade before | after |
|---|---|---|---|---:|---:|
| `ice_key_vault_door` | `interactables/ice_key_vault_door.rs:71` | minor | Amendment (signature of the port item); P2-01 (`QUESTIONS_W5.md`, one signed amount, 0 shows) | 2.0 | 2.0 |
| `breakables` | `interactables/breakables.rs:227` | minor | Amendment (the bundle with a blanket implementation) | 2.0 | 2.0 |
| `trash_can_lid` | `interactables/trash_can_lid.rs:63` | nit | Amendment (the bundle with a blanket implementation) | 1.5 | 1.5 |
| `signpost` | `interactables/signpost.rs:129` | minor | Amendment (signature of the port item) | 2.5 | 2.5 |
| `beehive` | `interactables/beehive.rs:396` | minor | Amendment (signature of the port item) | 2.0 | 2.0 |
| `beehive` | `interactables/beehive/walking.rs:293` | minor | Amendment (signature of the port item) | 2.5 | 2.5 |
| `shock_pad_switch` | `interactables/shock_pad_switch.rs:124` | minor | Amendment (signature of the port item) | 1.5 | **1.0** |
| `tnt` | `interactables/tnt.rs:112` | minor | Amendment (signature of the port item); D23 (`wave3/DECISIONS_CATALOG.md`) | 2.0 | **1.5** |
| `tnt` | `interactables/tnt/detonator.rs:179` | minor | 5-0 §3.2 with Q-5-4 (`QUESTIONS_W4_W5.md` §E: accepted): a kind's own float in `target_pitch` is used under the field's name | 2.0 | 2.0 |
| `tnt_demolition` | `interactables/tnt_demolition.rs:3` | nit | 5-0 §3.3, "Module" (the path is the mapping's target) | 1.5 | **1.0** |

Module grades: `shock_pad_switch` 1.5 to 1.0; all others stay (`tnt` 2.0, `tnt_demolition` 1.5).

For the six withdrawals by signature, the port item was read in the snapshot
(`collectibles.rs:700` and `:711`, `kit/talk.rs:462`, `framework/world.rs:702`, `:734`, `:854` and
`:1109`, `kit/marker.rs:89`). Exception: the renderer's `set_keep_small` was read in the port
checkout, because I did not find the `bt-render` file in the snapshot.

## The two rules applied to all units alike

**States of a kind (5-0 §3.3, "The state number").** I count the paragraph as accepted. The section
is marked fixed and is under no question, O2 is the author's rule, the author's answers of
2026-11-16, 2026-11-18 and 2026-12-12 build on the plan and leave the paragraph as it is, and the
brief of this pass names it as a source. Rule:

- Ruled out: a request for an enum in place of `AnimationIndex` constants, and criticism of the
  empty last arm of a `match` on the actor's state number.
- Not ruled out: `u32` instead of `AnimationIndex` (the paragraph asks for the newtype), bare
  numbers beside declared names, one state under two names, comparison by order.
- Not covered: fields that are not the actor's state number (`footwear.rs:127`, the pair's own
  words; `colosseum_portcullis.rs:503`, the action of a rule).

No finding fell away completely by it. Unchanged and supported by it: `wall_crusher.rs:101`,
`gold_snakehead.rs:72`, `canary_mary_cage.rs:280` (major), `signpost.rs:62`,
`bill_drill_plate.rs:73` (major), `bill_drill_boulder.rs:89`, `dirt_pile.rs:67`, `ice_cube.rs:81`,
`tnt/targets.rs:50`, `colosseum_portcullis.rs:188`.

**Signatures of service methods (the amendment).** A finding that asks only for another type in a
kind's service method is ruled out where the port item has the same type. It stays where the port
item has the better type (`breakables.rs:163`: `start_shake` takes a `ShakeAxis` in the core).

## Narrowed findings (severity and grade unchanged)

| Unit | File:line | What was taken out | Decision |
|---|---|---|---|
| `ice_key_vault_door` | `interactables/ice_key_vault_door.rs:69` | "each kind is bound by methods it never calls" | Amendment (one services trait for a family) |
| `ice_key_vault_door` | `interactables/ice_key_vault_door.rs:143` | the `VaultState` enum and the idle states in the match; the comparison by order at line 520 stays | 5-0 §3.3 |
| `kickball_stadium_doors` | `interactables/kickball_stadium_doors.rs:34` | the enum and the empty last arm; `u32` instead of `AnimationIndex` stays | 5-0 §3.3 |
| `wasp_statue` | `interactables/wasp_statue.rs:64` | "ignores unknown ones" | 5-0 §3.3 |
| `beehive` | `interactables/beehive/walking.rs:387` (major) | the mention of the empty last arm; the bare numbers stay | 5-0 §3.3 |
| `beehive` | `interactables/beehive.rs:81` | the service `section_of`; the state's field stays | Amendment |
| `bill_drill_boulder` | `interactables/bill_drill_boulder.rs:106` | "uses about a dozen" of the methods; the trait's place stays | Amendment |
| `targitzan_temple` | `interactables/targitzan_temple/statue_doors.rs:98` | a change of `make_sliding`'s signature; a type for the kinds' constants stays | 5-0 §5.2, F1 |
| `breakables` | `interactables/breakables.rs:241` | the constants' place (`actor_ids`, not each kind's module) | 5-0 §4.3, Q-5-7 (a) |
| `tnt` | `interactables/tnt.rs:133` | the constants' place, as above | 5-0 §4.3, Q-5-7 (a) |

## Units without a changed finding

Only a line "After reconciliation" in a note or in "Across the module" (8):
`cauldron_keep_entry_door`, `colosseum_doors`, `colosseum_portcullis`, `main_entrance`,
`pine_grove_door`, `small_trex_door`, `bill_drill_plate`, `exploding_chain_links`.

No change besides the `Reconciled:` line (31):

- Batch 4: `battery_door`, `ufo_exterior_door`, `madame_grunty_tent_door`, `cave_of_horrors_doors`,
  `code_chamber_door`, `davy_jones_locker_doors`, `lift_doors`, `old_king_coal_door`.
- Batch 6: `switch`, `drawbridge_switches`, `flight_pad_switch`, `dino_switches`, `wall_crusher`,
  `mermaid_statue_puzzle`, `gold_snakehead`, `canary_mary_cage`, `footwear`, `perspex_box`,
  `bounce`, `deflector`, `crash_mat`.
- Batch 8: `loggo_breakable`, `roof_breakables`, `cracked_arch_wall`, `talon_torpedo_boulder`,
  `talon_torpedo_wall`, `poster`, `bob_panel`, `crates`, `dirt_pile`, `ice_cube`.

## Decisions that touch these units but change no finding

- 5-0 §3.5, "content calls content directly": supports `dino_switches.rs:260`,
  `gold_snakehead.rs:158` and `wasp_statue.rs:209`. The modules state their forwarding as `[D]`, but
  no source records an author's answer for it.
- Amendment, "an existing services trait is used, not declared again": supports
  `wasp_statue.rs:137`, `ice_key_vault_door.rs:69` and the notes on repeated methods.
- Amendment, "the name of the port item", and `canary_mary_cage.rs:160` (major): `PlayerWorld` in the
  core has the same offset names, but R-5.1 is not waived by it, and the core's `Drone` has names
  by meaning. The finding stays.
- 5-0 §3.2, R-zero (the descriptor function fills `data_blocks`): supports the bug
  `wall_crusher.rs:283`.
- 5-0 §5.1 (the original's block fetch becomes the block accessors): supports
  `cauldron_keep_entry_door.rs:149`.
- O12 (hooks for the verification have an empty default body) does not cover
  `cauldron_keep_entry_door.rs:149`: the method there has no default.
- P1-08 (`QUESTIONS_W5.md`): the dirt pile's ninth record is never taken; `DEVIATIONS.md` has the
  row. `dirt_pile.rs:263` respects it and is about how the code says it.
- P1-09: no landing for the Bill Drill plate without a floor; `DEVIATIONS.md` has the row, no finding.
- P1-10 and Q-5a1-15: the panics for unplaced variants of the statue door and the colosseum door;
  `DEVIATIONS.md` has the rows, no finding.
- `ROM_CONTENT_EXCEPTIONS.md` has no entry for the table at `signpost.rs:81`; the major stays.
- D-W5-8 and D-W5-9 (provisional) name the neutral accessors of flag bits. They do not answer
  `battery_door.rs:21`, `small_trex_door.rs:98` and `ice_cube.rs:109`, which ask for a name by
  meaning in the kind.
- D-W5-19 (provisional) adds `play_packed_sound`; it does not decide the type `crash_mat.rs:38`
  asks for in the core.

## Covered by a provisional decision

| Unit | File:line | Decision | Grade if the author confirms it |
|---|---|---|---|
| `cauldron_keep_entry_door` | `interactables/cauldron_keep_entry_door.rs:149` (minor) | D-W5-52: `fetch_data_block` may stay a services method, because a narrow case cannot hold the handle table | finding withdrawn; file and module stay 2.0 (one minor, two nits) |

D-W5-22 and D-W5-23 (the core keeps `i32` for items, and the name `add_to_counter`) concern the port
item behind `ice_key_vault_door.rs:71`. That withdrawal rests on the amendment and P2-01, not on
them. If the author wants `ItemId` in the core's trait, the kind's trait follows.

## Open questions of the author that touch a finding

Numbers of `OPEN_QUESTIONS_W5A.md`. "Without the bug" means repaired, or accepted by the author.

| No. | Finding | Grade now | Grade after an answer |
|---|---|---:|---|
| 1 | `bill_drill_boulder.rs:439` (bug, marker one slot too high) | 3.0 | 2.0 without the bug |
| 1 | `bill_drill_plate.rs:445` (bug) | 3.0 | 3.0 without the bug (two majors) |
| 1 | `dirt_pile.rs:305` (bug) | 3.0 | 2.5 without the bug (one major) |
| 2 | `wall_crusher.rs:283` (bug, `data_blocks` missing) | 3.0 | file and module 2.0 without the bug |
| 6 | `signpost.rs:81` (major, R-1.10) | 2.5 | 2.0 with an exception entry or the table loaded from the ROM |
| 7 | `cauldron_keep_entry_door.rs:5` (nit) and `ufo_exterior_door.rs:21` (minor), docs and names against the code | 2.0, 2.0 | no change |

Question 4 (descriptors without their standard hooks) meets only notes here (`switch`,
`canary_mary_cage`, `wasp_statue`, `bounce`), not a finding. If the answer makes an empty slot a
bug, every descriptor of these units with an empty slot has to be graded again, with a cap of 3.0
where it changes game behaviour.
