# Reconciliation of wave 5a, part C (batches 5, 7 and 9; 28 units)

Date: 2026-12-23. Reviewed commit: `85e32609`. Brief:
`claude-workspace/reviews/briefs/wave5a_reconcile.md`. Reading only; nothing was built or run.
Files are named without `crates/bt-game-content/src/interactables/`; units without
`bt_game_content.interactables.`. "5-0" is `docs/plans/5-0/INTERFACE.md`; "Amendment" is its §3.5,
"Amendment (2026-12-20): the narrow services trait", the author's own answer.

Result: 9 findings withdrawn (5 minor, 4 nit), 23 narrowed. Four of the narrowed ones went from
major to minor (see "Difference from parts A and B"). No bug was withdrawn, and no major was
withdrawn whole. 6 file grades and 5 module grades moved.

## Withdrawals

| Unit | File:line | Old tag | Decision and source | File grade before | after |
|---|---|---|---|---:|---:|
| `roof_doors` | `roof_doors.rs:74` | minor | Amendment (the bundle with a blanket implementation) | 2.0 | 2.0 |
| `link_grills` | `link_grills.rs:75` | nit | P1-01 rule 2 and P1-03, row 0x07/0x08 (`QUESTIONS_W5.md`, accepted 2026-12-12): the sending module names the message | 1.5 | 1.5 |
| `mumbo_pad` | `mumbo_pad/spells.rs:62` | minor | 5-0 §3.6 K5.7 (the timer goes in by `&mut`) and Amendment (signature of the port item) | 2.0 | **1.5** |
| `mumbo_pad` | `mumbo_pad/statue.rs:67` | nit | Amendment (signature) | 1.5 | **1.0** |
| `warp_pad` | `warp_pad.rs:265` | minor | Amendment (signature) | 3.0 | 3.0 |
| `warp_silo` | `warp_silo.rs:258` | minor | Amendment (signature) | 2.5 | **2.0** (through `:98`, below) |
| `move_pads` | `move_pads.rs:280` | nit | Amendment (signature) | 2.0 | 2.0 |
| `bubble_elevator` | `bubble_elevator.rs:225` | minor | Amendment (name and signature) | 2.5 | **2.0** (through `:79`, below) |
| `fire_torch` | `fire_torch.rs:361` | nit | Amendment (signature) | 2.5 | **2.0** (through `:411`, below) |

The sixth file grade that moved is `cannon.rs`, 2.5 to 2.0, by a narrowing alone (`:88`, below).

Port items read in the snapshot for the signatures: `actors/framework/world.rs:459` and `:816`,
`kit/talk.rs:426` and `:1079`, `kit/section.rs:143`, `player/state_machine.rs:331`,
`player/api/actions.rs:256`, `player/api/queries.rs:57`, `player/api/state.rs:102`,
`camera/player_camera.rs:208`, `progress.rs:462`, `world/scene.rs:255`. See also "Not checked".

## Module grades that moved

| Unit | before | after | Why |
|---|---:|---:|---|
| `mumbo_pad` | 3.0 | 2.5 | weighted mean 2.77 to 2.73; its worst files stay at 3.0 |
| `warp_silo` | 2.5 | 2.0 | `:98` narrowed to a minor |
| `bubble_elevator` | 2.5 | 2.0 | `:79` narrowed to a minor |
| `cannon` | 2.5 | 2.0 | `:88` narrowed to a minor |
| `fire_torch` | 2.5 | 2.0 | `:411` narrowed to a minor |

## Rules applied to all units alike

**The state number (5-0 §3.3, with O2).** Counted as accepted, as in parts A and B.

- Ruled out: the wish for an enum in place of `AnimationIndex` constants for the actor's state
  number, and criticism of the last arm that does nothing.
- Not ruled out: `u32` instead of `AnimationIndex`, bare numbers beside declared names, one state
  under two names, comparison by order, `==` chains instead of the `match` the paragraph describes.
- Not covered: fields that are not the actor's state number.
- No finding fell whole under it.

**Signatures of service methods (Amendment).** A finding on a service's type or name falls where the
port item has the same form. Findings on the kind's own state, constants or callers stay.

**Floats in `target_pitch` and `target_yaw` (5-0 §3.2 with Q-5-4, accepted).** As part B did at
`tnt/detonator.rs:179`: a float of the kind's own is used under the field's name. Integers there, and
the neutral flag accessors (P1-17), still need a view named by meaning.

## Difference from parts A and B: four majors became minors

Parts A and B kept the severity of every narrowed finding. I agree with their reading of §3.3, but I
lowered four majors: `bubble_elevator.rs:79`, `cannon.rs:88`, `warp_silo.rs:98` and
`fire_torch.rs:411`.

- **Reason.** Their weight was the missing enum and the silent arm. After the narrowing they say
  little more than that well-named constants, used everywhere, are `u32` instead of
  `AnimationIndex`. The same statement is a minor in `kickball_stadium_doors.rs:34` (part B),
  `split_up_pads.rs:68`, `superstash.rs:91`, `swappy.rs:65`, `warp_pad.rs:490`,
  `jade_snake_grove_gate.rs:60` and `lagoon_inn_blocked_wall.rs:65`. The brief asks to treat equal
  cases equally.
- **Majors that stay say more:** `battery.rs:843` (`==` chains), `oxygenate.rs:250` and
  `enlarge_platform.rs:159` (names bypassed by bare numbers); in the other parts
  `bill_drill_plate.rs:73` (two sets of diverging names), `canary_mary_cage.rs:280` (bare numbers).
  Part A applied the same rule to `honeycomb_energy.rs:268` afterwards: two minors, no major.
- **If severity is to stay on narrowing:** the four become majors again, and their files and modules
  go back to 2.5. Nothing else changes.

## Narrowed findings

Severity unchanged unless stated.

| Unit | File:line, tag | What was taken out | Decision |
|---|---|---|---|
| `bubble_elevator` | `bubble_elevator.rs:79`, major to minor | the enum, the silent arm | 5-0 §3.3 |
| `cannon` | `cannon.rs:88`, major to minor | the enum, the silent arm | 5-0 §3.3 |
| `warp_silo` | `warp_silo.rs:98`, major to minor | the enum, the silent arms | 5-0 §3.3 |
| `fire_torch` | `fire_torch.rs:411`, major to minor | the two enums, the silent arms | 5-0 §3.3 |
| `battery` | `battery.rs:843`, major | "better a `BatteryState` enum" | 5-0 §3.3 |
| `mumbo_pad` | `mumbo_pad/spells/oxygenate.rs:250`, major | the enum, the silent arm | 5-0 §3.3 |
| `mumbo_pad` | `mumbo_pad/spells/enlarge_platform.rs:159`, major | the enum, the silent arm | 5-0 §3.3 |
| `mumbo_pad` | `mumbo_pad/spells/life_force.rs:220`, minor | "or a state enum" | 5-0 §3.3 |
| `mumbo_pad` | `mumbo_pad.rs:119`, major | `enum MumboPad` with exhaustive matches; named values for the newtype stay | 5-0 §4.1 T9 with O2 |
| `mumbo_pad` | `mumbo_pad.rs:195`, minor | one shared services trait for all interactables | Amendment, 5-0 §10 |
| `mumbo_pad` | `mumbo_pad.rs:229`, minor | the array as the answer, and calling `hold_frames` instead | Amendment |
| `warp_pad` | `warp_pad.rs:490`, minor | the enum, the silent arms | 5-0 §3.3 |
| `warp_pad` | `warp_pad.rs:735`, minor | the section's number; the chosen pad in the state stays | Amendment |
| `warp_pad` | `warp_pad/shared.rs:26`, minor | the service `current_draw_layer`; the constants stay | Amendment |
| `split_up_pads` | `split_up_pads.rs:68`, minor | the enum, the silent arm | 5-0 §3.3 |
| `superstash` | `superstash.rs:91`, minor | the two enums, the silent arms | 5-0 §3.3 |
| `swappy` | `swappy.rs:65`, minor | the enum | 5-0 §3.3 |
| `electric_fence` | `electric_fence.rs:119`, minor | `is_present` as `bool`; the shared helper stays | Amendment |
| `waterfall_grill` | `waterfall_grill.rs:173`, minor | the name of the message sent to the grill | P1-01, P1-03 |
| `cannon` | `cannon.rs:263`, minor | the name `in_state_traits_400000` | Amendment |
| `bubble_elevator` | `bubble_elevator.rs:386`, minor | the wobble's timer and phase | 5-0 §3.2, Q-5-4 |
| `cannon` | `cannon.rs:423`, minor | the wait timer | 5-0 §3.2, Q-5-4 |
| `fire_torch` | `fire_torch.rs:421`, minor | the loop's pitch | 5-0 §3.2, Q-5-4 |

## Units without a changed finding

- Only a line "After reconciliation" in "Across the module": `area51_gate`.
- No change besides the `Reconciled:` line (12):
  - batch 5: `grill_door`, `roar_grill`, `bottles_plant_grill`, `jade_snake_grove_gate`, `climb_base`,
    `heggy_split_up_cover`, `lagoon_inn_blocked_wall`, `spiral_mountain_egg_grate`,
    `cauldron_energy_bars`;
  - batch 7: `mumbo_skull`;
  - batch 9: `onion_platform`, `dumbwaiter_lift`.

## Decisions that touch these units but change no finding

- 5-0 §3.3 supports `jade_snake_grove_gate.rs:60`, `lagoon_inn_blocked_wall.rs:65` and
  `electric_fence.rs:46`.
- Amendment, "the kit runs directly where its bounds lie inside `ActorWorld`": supports
  `jade_snake_grove_gate.rs:49`.
- Amendment, "one method per callee": supports the part of `cannon.rs:263` on
  `player_start_position`.
- D1, P1-17 and P3-19 (a neutral accessor, a private view named by meaning) support `battery.rs:991`,
  `onion_platform.rs:295` and `dumbwaiter_lift.rs:754`, and what is left of the three findings
  narrowed by Q-5-4.
- P1-01 and P1-03 support `roof_doors.rs:272` (the switch's own message under the switch's name).
- 5-0 §4.3 (ids are named beside their type) supports `split_up_pads.rs:72`, `swappy.rs:69`,
  `move_pads.rs:58` and `mumbo_pad.rs:92`.
- 5-0 §3.2 (R-zero, a state is made on first use) supports the bug `onion_platform.rs:275`.
- APPLY_DECISIONS #15 fixes the number of the waterfall grill's timer expiry; `waterfall_grill.rs:57`
  is about its name beside the actor id and stays.
- P1-03 (0x0A and 0xBB as the pad's module constants) and P2-15 (`spell_target`): followed by
  `mumbo_pad`.
- P1-13: the cannon's 0/0 is reproduced. P2-12: `floor_flag` answers `Option`. P2-28: the battery's
  `pick` takes `&mut Vec3`. P2-145: the climb's surface is 1 to 3. Q-5a1-11: the names of the Jade
  Snake Grove gate. No finding is against any of them.
- `DEVIATIONS.md` has rows for `fire_torch` (the glows without a mesh group), `battery`,
  `dumbwaiter_lift`, `grill_door` and `waterfall_grill`; no finding is about them.
- I found no source that covers the majors `grill_door.rs:106`, `warp_pad.rs:156` and
  `onion_platform.rs:110`.
- `ROM_CONTENT_EXCEPTIONS.md` has no entry for these units, and no finding needs one.

## Covered by a provisional decision

| Unit | File:line | Decision | Grade if the author confirms it |
|---|---|---|---|
| `cannon` | `cannon.rs:263` (minor), the part on `fetch_data_block` | D-W5-52: it may stay a services method where a narrow case cannot hold the handle table | the part on `player_start_position` stays; file and module stay 2.0 |

D-W5-98 (provisional) gives 0x07 and 0x08 the door library's names when 5c-10 sends them to two doors,
and says itself that this narrows P1-01. If the author makes that the rule for every door,
`link_grills.rs:75` comes back as a nit and the clause returns to `waterfall_grill.rs:173`; no grade
moves.

D-W5-52 does not cover `jade_snake_grove_gate.rs:49`: its example is the reset to the kind's own
radius, which reads the descriptor; the gate uses only the reset to "everywhere".

## Open questions of the author that touch a finding

Numbers of `OPEN_QUESTIONS_W5A.md`. "Without the bug" means repaired, or accepted by the author.

| No. | Finding | Grade now | Grade after an answer |
|---|---|---:|---|
| 1 | `cauldron_energy_bars.rs:191` (bug) | 3.0 | file and module 1.5 without the bug |
| 1 | `swappy.rs:330` (bug) | 3.0 | file and module 2.0 without the bug |
| 1 | `heggy_split_up_cover.rs:85` (minor, latent) | 2.0 | no change |
| 3 | `onion_platform.rs:275` (bug) | 3.0 | file and module 2.5 without the bug (one major) |
| 7 | `cannon.rs:137`, `:109`, `heggy_split_up_cover.rs:31` (minors, names against the code) | 2.0, 2.0 | no change |
| 8 | `mumbo_pad/spells/life_force.rs:236` (bug) | 3.0 | file 2.0 without the bug; module stays 2.5 (mean 2.59) |
| 9 | `roar_grill.rs:145` (minor, the bare float cast) | 2.0 | file and module 2.5 if R-4.5b is read strictly |
| 9 | `move_pads.rs:268` (minor, the same case; not yet listed in the question) | 2.0 | file and module 2.5 if R-4.5b is read strictly |

Question 4 (descriptors without their standard hooks) meets no finding here. Several descriptors of
these units leave the `draw` or `spawn` slot empty (for example `area51_gate`, `roof_doors`,
`grill_door`, `cannon`). If the answer makes an empty slot a bug, those files have to be graded again,
with a cap of 3.0 where it changes game behaviour.

## Not checked

`bt_core`, `bt_input` and the music's crate were not found in the snapshot. The answer of
`face_and_c_hold_frames` was read in the port checkout (`bt-input/src/controller.rs:793`), which has
moved on. The signature of `FrameTime::step_timer` was taken from 5-0 §3.6, that of
`suspend_or_resume_zone_music` from the service's doc.
