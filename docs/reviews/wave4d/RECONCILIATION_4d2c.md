# Reconciliation 4d-2, part C (wave 4d, second stage)

Date: 2026-12-22   Commit reviewed: `f0988b4`   Units: 49 (`bt_game_core::actors::player::states::*`, banjo through kazooie::swim)
Brief: `reviews/briefs/wave4d_reconcile.md`

Sources read for decisions: `wave4/QUESTIONS_W4_OPUS.md` (answer and Parts 1 to 4), `porter/planner_brief.md` §4.3 (rules O1 to O14), `wave4/QUESTIONS_W4_W5.md` (A to E), `DECISIONS_CATALOG.md`, `APPLY_DECISIONS.md`, `STAGE_F_RECORD.md`, the decision log of `docs/ARCHITECTURE.md`, `docs/DEVIATIONS.md`, and the plan `plans/4d/s2/crouch_cluster.md`. Item docs of the snapshot were read where a finding relied on them.

Reading of the `Reconciled:` line: a sheet names a source only where a decision withdrew or narrowed one of its findings; every other sheet says "no decision applies", and decisions that touch such a unit without changing a finding are listed in section 3 below.

## 1. Withdrawals

| Unit | Finding | Old tag | Decision (source) | File grade before → after | Module grade before → after |
|---|---|---|---|---|---|
| drone | `crates/bt-game-core/src/actors/player/states/drone.rs:61` | minor | O3, shared storage stays the original's bytes read through views (`porter/planner_brief.md` §4.3) | 2.0 → 2.0 | 2.0 → 2.0 (line-weighted 2.05 → 2.03) |
| drone | `crates/bt-game-core/src/actors/player/states/drone/jump.rs:45` | minor | O3 (`porter/planner_brief.md` §4.3) | 2.0 → 1.5 | (same module) |
| kazooie::crouch | `crates/bt-game-core/src/actors/player/states/kazooie/crouch.rs:45` | minor | P2-148 / Q-4dS4-2 (`wave4/QUESTIONS_W4_OPUS.md`); Q-4d-4, R-states (`wave4/QUESTIONS_W4_W5.md` §E) | 2.0 → 1.5 | 2.0 → 1.5 |

In the changed sheets the file tables, the `Findings:` counts and the `Grade:` lines were updated, with one "Regraded after reconciliation" line under each regraded file. The drone sheet also has one line under its `DroneScratch` note in "Notes for the author", saying that O3 rules out the per-mode scratch structs it proposed.

No bug was withdrawn. No partial coverage was found, so no finding was narrowed.

## 2. Units with no change

Only the `Reconciled:` line was added to these sheets:

banjo, banjo::flip, banjo::pack_whack, banjo::sack_pack, banjo::shack_pack, banjo::snooze_pack, banjo::swim, beak_barge, beak_buster, bill_drill, breegull_bash, carry, choke_die, claw_swipe, climb, crash_out, crouch, die, egg_fire, feathery_flap, first_person, first_person::aim, first_person::camera, first_person::combat, first_person::movement, first_person::viewmodel, flamethrower, flap_flip, fly, jiggy_dance, jump, kazooie, kazooie::claw_clamber_boots, kazooie::die, kazooie::egg_fire, kazooie::feathery_flap, kazooie::flamethrower, kazooie::fly, kazooie::glide, kazooie::hatch, kazooie::idle, kazooie::jump, kazooie::leg_spring, kazooie::ow, kazooie::shock_jump, kazooie::springy_step_shoes, kazooie::swim (47 units).

## 3. Decisions that touch these units but change no finding

These decisions shape code that no finding objects to:

- P2-148 / Q-4dS4-2 (QUESTIONS_W4_OPUS): `states::kazooie` is one family with one bound aggregate (`KazooieBounds`). The adapter finding `kazooie.rs:400` asks for narrower bounds on single adapters, and the decision does not forbid that, so the finding stays.
- Q-4dS5-9 (P2-150) and Q-4dS5-10 (P2-151) (QUESTIONS_W4_OPUS): first_person keeps the control-scheme branches and the single field, as its field docs cite.
- P2-120 (QUESTIONS_W4_OPUS): the first-person memory's `clockwork_child`/`owner` names.
- Q-4d-7 (QUESTIONS_W4_W5 §E, accepted under a condition): first_person's `memory`/`memory_mut` panic. The sheet mentions it only in its notes.
- P2-145 (QUESTIONS_W4_OPUS): climb's surfaces 1 to 3 and the documented panic outside them.
- P1-02 (QUESTIONS_W4_OPUS): `StateScratch` byte views (`byte`/`set_byte`), used by beak_buster, bill_drill and the drone modes.
- P1-07 (QUESTIONS_W4_OPUS): the `slip_requested` name used by the states.
- P2-118 (QUESTIONS_W4_OPUS): the drone transform and vanish memory names.
- P2-146 (QUESTIONS_W4_OPUS): typed views over scratch handles, the form that kazooie::hatch (`egg_of_word`) and kazooie::shock_jump (`shock_source`) use.
- P2-172 (QUESTIONS_W4_OPUS): egg_fire as its own module.
- P3-06 (QUESTIONS_W4_OPUS): the flame ray's source stays with the pair's flamethrower.
- P2-90 (QUESTIONS_W4_OPUS): `SwimStroke` in banjo::swim.
- P2-98 / P2-99 (QUESTIONS_W4_OPUS): `ShoesMode` for the Kazooie shoes (claw_clamber_boots, springy_step_shoes).
- P2-71 (QUESTIONS_W4_OPUS): the backpack pose record. It backs the direction of the banjo::swim minor at `swim.rs:56` and does not rule it out.

These decisions support kept findings:

- O2 (closed sets as enum or newtype, never a bare integer with `_ => {}`): the phase majors at `beak_barge.rs:168`, `beak_buster.rs:62`, `bill_drill.rs:242`, `feathery_flap.rs:273`, `flap_flip.rs:73`, `jump.rs:165`, `drone/transform.rs:324` and `drone/vanish.rs:111`, and the memory major at `first_person.rs:154`.
- O1 / O13 (flags written 0/1 become `bool`): the `i32` flag findings at `viewmodel.rs:438`, `camera.rs:83` and `drone.rs:289`.
- P1-04 (state and interrupt names into the 4c-3 block): the duplicated state-id minors across the states (for example `jump.rs:143`, `flap_flip.rs:49`, `fly.rs:253`, `kazooie.rs:69`).
- P1-05 (owners declare their constants, including `PlayerPhysicsMode`): the bare-mode findings (for example `flap_flip.rs:97`, `flamethrower.rs:180`) and the note in the kazooie root sheet.
- P2-18 (message names): the `Message` part of `first_person/combat.rs:307`.
- P4-17 (Part 4: `bs/kaz/spring` is the leg spring, not the feathery flap): `kazooie/feathery_flap.rs:1`.

## 4. Open questions that touch a finding

1. `first_person.rs:164` (major, `unknown_*` placeholder fields of `FirstPersonMemory`). P2-152 keeps `MumboForm::unknown_00` because the block comparison needs the bytes (T2 only). STAGE_F Q-F5 covers placeholders in `Actor` only. Neither names the first-person memory, and its item doc cites no decision. If the author extends P2-152 to this memory's gaps (that is, if the oracle adapter needs them), the major is withdrawn: `first_person.rs` goes from 3.5 to 3.0, and so does the module.
2. `crouch.rs:625` (minor, `spend_item`'s `&mut i32` state). The plan `s2/crouch_cluster.md` says the state word goes in and out, as fixed by 4c-6's plan (I16, R-up form). The item doc says only "the original takes the state word by pointer" and cites no O6/D7 exception. If the author counts this in/out word as a decided out-parameter, the out-parameter half of the finding is withdrawn. The bare item `0x47` and failure state `-1` remain, so the minor narrows and the grade stays at 2.0.
3. `first_person.rs:770` (minor, sentinels). `wait_clockwork_kazooie.rs` cites O4 for its `PlayerSlot::NONE` test, but `first_person.rs` cites nothing for its clockwork links. If the author holds that O4 covers them too, the `PlayerSlot` part narrows. `walk_zone` and `applied_cursor_aim` remain, so the minor stays and the grade stays at 3.5.
4. `claw_swipe.rs:100` (bug, three window bounds one `f32` step below the original's). No decision or DEVIATIONS row covers it. It stays, and the sheet's request that the coordinator confirm it against the compiled original's constants still applies.
