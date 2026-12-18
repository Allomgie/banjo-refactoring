# Follow-up N4: direct calls instead of redeclared services (wave 4d)

Worker w4 (W4_P04), author's go 2026-12-17. Brief: `claude-workspace/wave4/coord/4d/msg_fu-direct-calls.txt`. This report covers the first commit: (b) the clockwork bound plus the pilot (carry, ledge_hang). Later stages (own-trait families, the solo-table families after N3, the 38 `PlayerStatesWorld` impls) add their own sections below.

## What changed

### (b) first_person calls the clockwork Kazooie's functions directly

- `transformations::clockwork_kazooie::states`: new `ClockworkSessionServices` (the 8 session methods moved out of `ClockworkServices`: `set_zoom_scales`, `skip_in_map_b8`, `floor_surface_kind`, `key_bone_overrides`, `set_bone_weight`, `add_bone_rotation`, `explode_clockwork_egg`, `waits_for_clockwork`); `ClockworkSessionBounds = FuseBounds + ClockworkSessionServices` (blanket impl); `ClockworkBounds = DetonatorBounds + ClockworkSessionBounds + ClockworkServices`. The five functions have narrow bounds (`leave/enter_clockwork_session`, `explode_clockwork_kazooie`: `PlayersState + ClockworkSessionServices`; `update_clockwork_session`, `turn_key`: `ClockworkSessionBounds`; `reset_key_angle`: `PlayersState`). Bodies unchanged.
- `first_person.rs`: `FirstPersonRestServices` lost `update_clockwork_session`, `leave_clockwork_session`, `explode_clockwork_kazooie`, `stop_clockwork_fuse_music`; `clockwork_wait_exit`, `clockwork_exit`, `clockwork_update`, `detonate_exit`, `detonate_enter` call `leave/update_clockwork_session`, `explode_clockwork_kazooie`, `stop_fuse_music` directly; `FirstPersonRestBounds` also requires `ClockworkSessionBounds`.
- **One seam stays** (agreed with the coordinator, option B): `FirstPersonRestServices::enter_clockwork_session` (`_bsbabykaz_entrypoint_4`). Its body calls `func_8009E4E0` (the hit-sphere anchor), which first_person's own combat code reaches through a stub; a callee is a stub or real for the whole file, so the original cannot run real in one function and stubbed in another. Follow-up **A10** ("first_person's own hit-sphere anchor call as a `HitSpheres` data call, then `_bsbabykaz_4` direct") is named in the method's doc comment.

### Pilot: carry and ledge_hang call `states::rest::*` directly

- `CarryBounds = RestBounds + CarryServices`; `LedgeBounds = RestBounds + LedgeServices + LedgeTablesWorld` (`RestBounds` = `PlayersState + AttackServices + WalkServices + RestServices`). The redeclared `enter_rest`, `leave_rest`, `update_rest` (carry) and `leave_rest`, `enter_rest_with`, `update_rest_with` (ledge) are gone from `CarryServices`/`LedgeServices`; `carry_rest_*` and `ledge_rest_*` call `rest::enter_rest`, `leave_rest`, `update_rest`, `enter_rest_with(…, false)`, `update_rest_with(…, false)`. `rest.rs` is unchanged.
- Duplicates that became ambiguous (the same callee under two names) were removed from the families' traits: `CarryServices::step_at_frame` (= `WalkServices`), `LedgeServices::dynamic_camera` and `set_expression_after` (= `RestServices`/`AttackServices`).

## Specs

| file | before | after |
|---|---|---|
| `first_person_drone_clockwork.toml` | 163 KB | 201 KB |
| `carry.toml` | 33 KB | 58 KB |
| `ledge_hang_rest.toml` | 28 KB | 40 KB |
| `rest_helpers.toml` (untouched, the source) | 60 KB | 60 KB |

Merged by script (below), the sources' real-function blocks copied into the family's functions with a layout prefix (`Rt…` for rest, `Kz…` for the clockwork), overlays added (`bsbabykaz`, `bababykaz`; `bsrest`, and `batimer` for carry), stubs of the un-stubbed callee replaced by the real function's own stubs.

Per function (stubs / `allow` entries, before → after):

| function | stubs | allow |
|---|---|---|
| `carry_rest_enter` | 1 → 14 | 7 → 231 |
| `carry_rest_exit` | 1 → 4 | 6 → 231 |
| `carry_rest_update` | 2 → 13 | 18 → 238 |
| `ledge_rest_enter` | 12 → 25 | 222 → 234 |
| `ledge_rest_exit` | 10 → 13 | 222 → 234 |
| `ledge_rest_update` | 2 → 13 | 222 → 234 |
| `clockwork_wait_exit` | 20 → 21 | 61 → 63 |
| `clockwork_exit` | 16 → 17 | 30 → 45 |
| `clockwork_update` | 37 → 51 | 162 → 190 |
| `detonate_exit` | 16 → 17 | 31 → 46 |
| `detonate_enter` | 19 → 19 | 88 → 94 |

No new kind of `allow` was needed (the `bsrest:*`-style overlay entries and the callee names the sources already carry). The cost of a family that un-stubs a rest helper: `bsrest` (+ `batimer`) loaded beside its own overlay, a spec 12 to 25 KB larger, about 220 more `allow` entries in the affected functions, 3 to 14 more stubs per function (the helper's leaf callees).

**Other functions of `first_person_drone_clockwork.toml`:** checked by comparing the function blocks with the pristine file: 14 of the 22 are byte-identical; three (`func_80806E0C`, `func_80807024`, `func_80807264`) differ only in one stub callee renamed to the non-underscore form (`_bsbabykaz_entrypoint_4/13` → `bsbabykaz_entrypoint_4/13`, `_bababykaz_entrypoint_4` → `bababykaz_entrypoint_4`; required once the overlay is loaded: a stub of an overlay function must carry the name without the underscore, else the runner reports `LeftAllowedCode`); the five un-stubbed functions are the ones above.

### Narrowed domains

- `func_800D3948` (fuse in multiplayer) stays 0 in `clockwork_update`, `func_800EA068` (fuse map has MINIGAME) stays 0 in `detonate_enter`; both are covered with random values in the `bsbabykaz`/`bababykaz` specs.
- The state machine's previous/current/next of the five clockwork functions are limited to 0..400 (the state table has 401 rows); specials union kept.
- `clockwork_exit`, `detonate_exit`: the player's stick has `saved_count` 1..2 (the original's `bastick_popZone` with nothing saved is an error outside the domain; first_person's earlier spec never reached it because the call was a stub).
- First-person StepTimers/StateTimers ranges win over the clockwork's where the two overlap (the fuse timer's specials are not covered here; the clockwork specs cover them).
- **`func_8009CC68` (the top control lock): `returns = "u8"` in `carry.toml` and `ledge_hang_rest.toml`.** The real function returns the lock's byte; the spec's `returns = "i32", value = "random"` draws any word (a quarter of the draws are in −1000..1000), and the port's `ControlLock(u8)` truncates the word (257 → 1, 259 → 3, 256 → 0). With the helper behind a stub nothing read the lock; with the real helper the first ledge run showed 27 + 10 mismatches (table choice `_badata_9/10/11` and the done test). Fixed by the `u8` return (domain: 0..255, the real range). `rest_helpers.toml` still declares the same stub as `returns = "i32", value = "random"` in its 9 functions and is green; I did not touch it (the coordinator's note: `rest.rs` and its spec stay as they are). A stage that un-stubs the rest helpers in another family must use `returns = "u8"` as well.

## Shared-file edits (outside the unit)

- `port_tests/src/actors_player_states_first_person_world.rs` (`FpWorld`, shared by all first-person adapters): new field `time: FrameTime` (`FrameTime::from_parts(frame_delta, 0)`); `frame_time()` returns it instead of `unreachable!` (the real clockwork update reads the time step).
- `port_tests/src/actors_player_states_first_person_states.rs`: `states_player` made `pub(crate)`.
- Dropped trait impls (methods that no longer exist): `CarryServices` in `AtkWorld` (flight_and_carry adapter), `AttackProbe` (carry.rs tests) and `HookWorld` (`actors_player_states_state_hook_world.rs`); `LedgeServices` in `AtkWorld` (ledge adapter), `AttackProbe` (ledge_hang/tests.rs) and `HookWorld`; `FirstPersonRestServices` in `HookWorld` (four methods); `ClockworkServices`/`ClockworkSessionServices` split in the clockwork adapter and in `HookWorld`.
- `ledge_hang/tests.rs`: the rest family now runs for real on `AttackProbe` (rest's own probe answers its callees, `rest/tests.rs` thread-locals, unreachable from the ledge tests): `the_rest_wraps_the_rest_family` asserts the real rest calls; the `done = false` update case (needs a lock, the probe has none) and `the_pull_up_without_a_dynamic_camera_panics` (needs rest's `no_camera` key) were removed; the oracle covers both (lock random, camera answers 0 or not).
- One `cargo check -p port_tests --lib --tests` (all test targets, check only, no run) was issued by mistake instead of a single `--test`; no effect.

## Oracle runs (final state)

15 runs in total (`w4-o0001` … `w4-o0015`; failures on the way are in the history below). The runs on the final tree:

| test | ticket | result | time |
|---|---|---|---|
| `actors_player_states_first_person_part2` | `w4-o0007` | 5 tests, 62 entries, 0 mismatches, 62000 cases | 36 s |
| `actors_transformations_clockwork_kazooie` | `w4-o0008` | 61 entries, 0 mismatches | 7.4 s |
| `actors_player_states_flight_and_carry` | `w4-o0014` | 54 entries, 0 mismatches, 205000 cases | 58 s (43 s in `w4-o0010`) |
| `actors_player_states_ledge_hang` | `w4-o0013` | 40 entries, 0 mismatches, 68120 cases | 21 s |
| `actors_player_states_state_hook` | `w4-o0015` | 4 tests, 8 entries, 0 mismatches, 9600 cases | 0.4 s |

History: `w4-o0001` (wrong stub names after loading an overlay: `LeftAllowedCode`), `o0002`–`o0004` (spec layout errors, then the non-deterministic merge fixed), `o0005`/`o0006` the clockwork exits and the six entries green, `o0010` carry green (before the `u8` fix), `o0011` ledge build error (leftover impls in `HookWorld`), `o0012` ledge 37 mismatches (the lock truncation above), `o0013` ledge green, `o0014` carry rerun with `u8`. "Before" run times were not measured (no baseline run of the old specs).  No oracle store alarm.

## Merge scripts (reusable)

`claude-workspace/wave4/coord/4d/tools_fu_direct_calls/` (the coordinator's archive, outside the repositories; copies of the worker's scratch): `merge_generic.py <config.json> [write]` un-stubs helper callees in a spec from a source spec (`rest_helpers.toml`): config keys `target`, `before` (a pristine copy of the target), `source`, `prefix` (layout names), `functions {rust_name: {real: {stubbed callee: source original}, layout: source layout}}`; prints STUB CONFLICT / ALLOW-vs-STUB / TYPE CONFLICT / OVERLAP logs for review and is deterministic (always reads `before`). `carry_cfg.json`, `ledge_cfg.json` are the two configs of the pilot. `merge_spec.py` is the special-purpose script of (b) (clockwork functions, per-function merged layouts `PlayerKaz`, `PlayerKazPop`). `gen_mutants.py` generates `scripts/mutants.toml`.

## Mutation

`scripts/mutants.toml`: 71 mutants (frozen; round 1 had 70, the build-error copy was appended), generated by `gen_mutants.py` on the changed bodies only: every statement of the five first_person bodies and the six carry/ledge bodies removed, adjacent statements swapped, plus the conditions and the face flag (`false` → `true`), the next states, the velocity, the rest update skipped. No hook rows changed (no pointer-swap mutants). Targets: `first-person`, `carry-rest`, `ledge-rest` (the changed entries only, via the `*_ONLY` switches), units for survivors.

Round 1 `w4-0001`: 62 caught, 7 survived, 1 build-error (`ledge-enter-velocity-some`, mismatched types: compiling copy `ledge-enter-velocity-some2` appended). The seven survivors are order swaps of statements on disjoint state; each judged equivalent with its reason in the job file (`expect = "equivalent"`): `fp-wait-exit-swap2`, `fp-wait-exit-swap3`, `fp-det-exit-swap0`, `carry-exit-swap0`, `carry-enter-swap0`, `ledge-enter-swap0`, `ledge-enter-swap1`. Round 2 `w4-0002` (same counts, source hash `adc7ed49b130`) and the final round 3 `w4-0003` (after a doc-comment-only fix of two rustdoc links that the gate found; source hash `3c4dc61698ee`): 71 mutants, 63 caught, 7 expected-equivalent, 1 build-error (the frozen original `ledge-enter-velocity-some`, whose compiling copy `…-some2` is among the caught), 0 survivors, 0 timeouts. `mut.sh result w4-0003` ends: "source hash of the result = source hash of the final tree: yes (banjo-refactoring/reports/ excluded from the comparison)". Result: `workers/w4/mut/w4-0003/result.md`.

# Stage 2: talon_trot with wonderwing, first_person; `func_8009CC68` as `u8`

Worker w4 (W4_P04), go 2026-12-17; scope fixed by the coordinator on 2026-12-17 (detonator and trex, with their cross-family consumers, move to stage 2b after stage 3). Brief: `claude-workspace/wave4/coord/4d/msg_fu-direct-calls-2.txt`.

## What changed

- `TalonTrotBounds`, `FirstPersonStatesBounds`: `+ RestBounds`. The talon trot (movement, situations, shoes), wonderwing and first_person call `rest::{enter_rest, enter_rest_pose, update_rest, leave_rest, state_after_rest}` directly; `rest.rs`, `kazooie.rs` and `states.rs` are untouched.
- Removed from the families' own traits (the same callee under the same signature as in `AttackServices`/`WalkServices`/`RestServices`/`CombatServices`, which became ambiguous otherwise): `set_state`, `answer_interrupt`, `about_to_land`, `is_stable`, `play_voice`, `enter_rest`, `leave_rest`, `update_rest` (first_person), and the talon trot's duplicate signatures of the same services. `answer_interrupt` is called as `<W as AttackServices>::answer_interrupt(world, player)` because `WalkServices: StateAnswers` gives a world two such methods. `*world.animation_settings()` became `world.animation_settings()` (the `AttackServices` method returns the value).
- First-person look flag: `rest_enter`/`rest_update`/`locked_*` read byte 0x18 of the player; the first_person adapter loads and stores it now (it was only 0x3B before).
- **`func_8009CC68` returns `u8`** in `rest_helpers.toml` (all 7 occurrences) and in every merged spec: the domain narrows from "any word" to the original's real range 0..255 (the port's `ControlLock(u8)` truncates a word; with the real helper the pilot saw 37 mismatches from this). The rest oracle is green with it (`w4-o0003`, 3 tests, 21 entries, 54060 cases).
- Not in this commit (stage 2b, after stage 3): detonator (`DetonatorStates` is used by 15 families, three of them call the four rest methods through UFCS: stony, vehicle_swim, submarine) and trex (`TrexServices`' four rest methods are called by golden_goliath, W4_P03's stage 3). Both files are byte-identical to main.

## Specs: cost per family

| spec (file) | size before → after | function | stubs | allow |
|---|---|---|---|---|
| `talon_trot_situations.toml` | 35 → 60 KB | `talon_trot_rest_exit` | 3 → 4 | 27 → 241 |
| | | `talon_trot_rest_enter` | 2 → 11 | 42 → 237 |
| | | `talon_trot_rest_update` | 5 → 17 | 6 → 230 |
| `wonderwing_states.toml` | 50 → 76 KB | `wonderwing_rest_exit` | 3 → 4 | 8 → 232 |
| | | `wonderwing_rest_enter` | 1 → 14 | 0 → 225 |
| | | `wonderwing_rest_update` | 16 → 28 | 12 → 230 |
| `first_person_rest.toml` | 143 → 178 KB | `rest_exit` | 17 → 19 | 30 → 248 |
| | | `rest_enter` | 21 → 31 | 107 → 292 |
| | | `rest_update` | 55 → 66 | 180 → 335 |
| | | `locked_exit` | 16 → 18 | 30 → 248 |
| | | `locked_enter` | 18 → 28 | 109 → 293 |
| | | `locked_update` | 53 → 59 | 176 → 333 |

Oracle run times (final trees, tests only): talon_trot_situations 27 s, wonderwing 94 s, talon_trot 21 s, talon_trot_shoes 15 s, first_person_part2 97 s (before the stage about 36 s: the spec's real rest code is the cost), first_person_states 7.6 s, state_hook 1.0 s, rest 25 s. Build of the adapters: 1 to 3 s warm, 167 s once for `bt_game_core` + `port_tests` (state_hook).

Everything merged by script (`merge_generic.py`, the pilot's merger extended with the config keys below); the families without an own world (talon trot's `TrotWorld`, first_person's `FpWorld`) need about 80 stub-calling service methods each for `AttackServices`/`WalkServices`/`StateAnswers`/`RestServices`; written once as the macro `impl_rest_bound_services!` (in `port_tests/src/actors_player_states_talon_trot_world.rs`, module `rest_bound`; kept there to avoid a new `lib.rs` module, the coordinator may move it) and used by both worlds. That cost (one macro, ~80 methods, a few hand-written data hooks) is the real price of un-stubbing the helpers in a family with its own oracle world.

### Spec changes beyond the merge (all deliberate)

- **Real vs stub (ALLOW-vs-STUB):** when the family's own functions already ran a callee as real (it is in their `allow`) and the helper spec stubs it, the merged spec would stub it on both sides and the port's data-reading code would make no stub call. Resolved by dropping the stub (callee real, added to `allow`) and making the adapter read the player's data: `func_8009CC68` (control lock top: `rest_control_lock_top`), the player position callee (`rest_position`), and in the talon trot's exits `func_8009BF5C`/`baroll_setIdeal` (session exit real; `rest_pitch_ideal`/`rest_roll_ideal` write the player's data). In first_person these two stay stubs. Also logged and green: `func_8008CFF0`, `bastick_getY`, `func_8009B4FC`; STUB CONFLICT `func_800A4CA8` (first_person's value 1 kept).
- **`func_8009CC18` fixed to 1** (`value = 1`) in the enter/update functions of the talon trot, wonderwing and first_person: with 0 the original follows an unwritten local (the documented panic "the first-person look has no lock target" in `rest.rs`); that branch stays covered by the rest spec.
- **B-10** (the console flushes subnormals, the port keeps them): `b10 = "..."` on `talon_trot_rest_enter`/`_update` (`face_lock_target`'s yaw ideal -0.0 vs 0.0); precedent talon `knocked_enter`.
- Stub names of overlay functions renamed to the non-underscore form where an overlay is loaded (`bsrest`, `badata`, `bsbtrot`, `bsbwhirl`, `bsfirstp`, ...), as in the pilot.
- `rest_enter`'s `align_to_floor` maps to `RestServices::align_to_floor(player, reversed)`: `true` for the talon trot.

## Shared-file edits (outside the unit)

- `port_tests/src/actors_player_states_state_hook_world.rs`: the removed methods deleted from the `HookWorld` impls of the talon trot, wonderwing, first_person (local hunks).
- `port_tests/src/actors_player_states_talon_trot_world.rs`: the `rest_bound` macro module and `TrotWorld` helpers; `actors_player_states_talon_trot.rs`: `ask/ask_with/ask_out`, `settings`/`frame_delta` `pub(crate)`.
- `actors_player_states_first_person_states.rs` (`FpWorld`): helpers, `load_player`/`store_player` byte 0x18; `actors_player_states_first_person_part2.rs`: removed the four rest methods of `impl FirstPersonRestServices for FpWorld`.
- Test worlds: `talon_trot/test_world.rs`, `situations_tests.rs` (`rest_enter_enters_the_rest_pose_before_the_idle_loop` asserts the call order of the direct helper), `first_person` tests.
- Four new unit tests (`talon_trot/tests.rs`): the thin interrupt hooks of the movement states ask the shared answer (they were not covered: the mutants that removed the call survived round 1).

## Oracle runs

28 runs by the end of the oracle part (`w4-o0001` … `w4-o0028`). Failures on the way: o0001/o0002 talon situations (stub names with an overlay; B-10), o0007/o0008 (the documented panic counted as a mismatch: `func_8009CC18` fixed to 1), o0010 wonderwing (BF5C real in the session exit), o0014–o0016/o0019 first_person_part2 (flag byte 0x18 missing; CC68 and C128 stubbed vs real; panic); o0004–o0006/o0017/o0018 were single-entry debug runs. Green on the final trees: `actors_player_states_rest` (o0003), `talon_trot_situations` (o0009), `wonderwing` (o0011), `talon_trot` (o0012), `talon_trot_shoes` (o0013), `first_person_part2` (o0020, 62 entries, 0 mismatches), `first_person_states` (o0021), `first_person_aim` (o0022), `first_person_camera` (o0023), `first_person_combat_rest` (o0024), `first_person_movement` (o0025), `first_person_viewmodel_rest` (o0026), `first_person` (o0027), `state_hook` (o0028, 8 entries). After the last oracle run only a doc link (comment, `talon_trot.rs`) and four unit tests were added. No ORACLE STORE ALARM.

## Mutation

`scripts/mutants.toml`: 298 mutants (generated by `scratch/gen_mutants2.py`: every statement and adjacent pair of the changed function bodies; the swaps of a multi-line statement's closing line and the deletion of closing lines produced build errors that are not mutations, and 7 of the copies needed hand-made replacements). Round 1 (`w4-0001`…`w4-0003`, 264 mutants, before the new unit tests and the equivalence flags): 176 caught/caught-unit, 58 survivors (the four movement interrupt hooks, 42 order swaps of independent writes or of the empty `hold_nothing`, 12 in `reset_view_state`, see below), 30 build errors; I added the four unit tests, `expect = "equivalent"` with reasons for 42 swap survivors, and `-whole` compiling copies (26) for the build errors. Final round (every ticket on the final tree, "source hash of the result = source hash of the final tree: yes"): `w4-0004`…`w4-0007` (the 264 originals + copies, 73 per chunk), `w4-0008` (the 7 hand-made replacements for copies that still did not compile and the 4 surviving copies, now flagged), `w4-0009` (`update_landing`'s replacement `…-no-align-trot`, caught: the first copy `…-no-align` in `w4-0008` had been aimed at the drone-walk entries by my target table and survived there, so it is superseded, not equivalent). Results of the final round: 0004: 40 caught, 4 caught-unit, 21 expected-equivalent, 8 build errors (frozen originals, replaced by copies); 0005: 41 caught, 12 survivors (all `reset_view_state`, see the correction above: they were aimed at the wrong tests); 0006: 54 caught, 4 caught-unit; 0007: 47 caught, 4 caught-unit, 4 survivors (the copies flagged and re-run in 0008), 11 build errors (frozen originals and copies replaced in 0008); 0008: 6 caught, 4 expected-equivalent, 1 superseded survivor; 0009: 1 caught.

**Open (reported, not hidden):**

- **The 12 `first_person-reset_view_state-*` mutants are not an oracle gap (correction, follow-up A12).** `reset_view_state` and `answer_damage` have byte-identical bodies to main (my generator took them because the diff's nearest preceding `fn` was theirs). The 12 survived because I aimed them at the wrong tests: the stage's targets `fp-states` and `fp-part2` do not contain the function's entry; it is `func_80807D70_bsfirstp` in `first_person_core.toml`, run by `actors_player_states_first_person` (`states_first_person_match_the_original`). Probe `w4-0001` (A12 worker, the same 12 mutants against that test, source hash yes): the 7 deletions caught (359 to 400 mismatches of 400 cases), the 5 swaps survive. Final ticket `w4-0002` (unchanged tree, source hash yes): 7 caught, 5 expected-equivalent. The swaps are real equivalences, each pair writes disjoint state (view-model script/posing vs the automatic pitch's state and latch; that state vs `reset_pitch`, which only reads `auto_pitch.target`; pitch vs cursor; cursor vs `fire_state`; `set_casts_shadow` vs `init_invulnerability`). `answer_damage`'s one mutant was a build error on a body that is not changed in the stage (no copy).
- Four swaps on a `block` that holds the `world` borrow (`wonderwing_start_enter-swap6`, `wonderwing_jump_enter-swap13`, `wonderwing_end_enter-swap8`, `first_person-init_memory-swap3`) do not compile because the borrow checker fixes that order; no copy exists (they are not mutations of the code, they are not expressible).
- `first_person-answer_damage-del0` (unchanged body) and the like: no copy.
- `controller.reset(&settings)` swapped with `set_animation_index(0x1B)` in `wonderwing_jump_enter`: equivalent on disjoint state. `AnimationController::reset` (bt-render animation/controller.rs, `anctrl_reset`) writes the playback type, default start, timer, start position, smooth transition, subrange, duration, transition duration, direction and timing mode, never `animation_index`; `set_animation_index` writes only `animation_index` (checked in the coordinator's review).

## Lints (before the last mutation round)

`cargo fmt --check`, clippy `-D warnings` (workspace, all targets), `cargo doc --workspace --no-deps` with `-D warnings`, `lint_port.py` (928 files, 0 findings), `check_mapping.py tree|coverage` (0 problems), `spec_skeleton.py --check` on the four specs: clean in `banjo-refactoring`. `mips-runner`: fmt and clippy of my port_tests targets clean; `cargo doc` there has errors in files that are not mine (`runner/src/spec.rs:829`, `actors_framework_animation.rs`, `…autospawn_snapshot_store.rs`, and others) and was red before this stage.

# Stage 3: (worker w3, W4_P03, author's go 2026-12-17)

Brief: `claude-workspace/wave4/coord/4d/msg_fu-direct-calls-3.txt`. Twelve families now call `states::rest::{enter_rest, leave_rest, update_rest, state_after_rest}` directly instead of through a service method of their own trait. Their bounds take `RestBounds` where they call the helpers (no new trait); with `RestBounds` in a bound the names `answer_interrupt` and `set_state` of `AttackServices`, `KazooieServices` and `DetonatorStates` are ambiguous, so those calls are written `<W as AttackServices>::answer_interrupt(world, player)`, `<W as KazooieServices>::set_state(...)` and `DetonatorStates::set_state(...)`.

### Per-family cost

| family (file) | rest bodies | what the direct call needed |
|---|---|---|
| banjo/snooze_pack.rs | exit, enter, update | `+ RestBounds`; unit tests of the old wrapper removed |
| banjo/shack_pack.rs | exit, enter, update | same; adapter loader reads the flags block |
| banjo/sack_pack.rs | exit, enter, update | same; wrapper test renamed (`the_drone_wraps_its_callees_in_the_session`), rest part removed |
| kazooie/idle.rs | exit, enter, update | `<W as KazooieServices>::set_state` |
| kazooie/swim.rs | exit, enter, update | yaw b10 and a lock target (below) |
| kazooie/talon_torpedo.rs | exit, enter, update | real position in the world (below) |
| states/swim.rs | exit, enter, update | b10, lock target; two wrapper tests removed |
| van/states.rs | exit, enter, update | `DetonatorStates::set_state`; real position |
| bee/states/ground.rs, fly.rs | exit, enter, update each | real position and members; hook getters take `RestBounds` |
| mumbo/states/swim.rs | exit, enter, update | `DetonatorStates` import |
| clockwork_kazooie/states.rs | exit, enter, update | real control lock in enter/update |

Not done in this stage (agreed with the coordinator): `transformations/golden_goliath.rs` (its adapter world is the T-Rex adapter's `TrexWorld`) goes to W4_P04's stage 2b together with trex; the callers of `KazooieServices::{enter_rest, leave_rest, update_rest, state_after_rest}` in `states/wading_boots.rs` and `states/kazooie/wading_boots.rs` are deferred to stage 2b as well, so `kazooie.rs` keeps those four methods until then.

### Crate edits

- New test-only `kazooie/rest_stubs.rs` (`#[cfg(test)]`): marker `UnreachableRestWorld` with blanket impls of `AttackServices`, `WalkServices`, `StateAnswers`, `RestServices` that are `unreachable!`; the test worlds of shack, sack, swim, kazooie hook tests and the bee hook tests implement the marker (their tests never reach a rest body).
- Hook getters of the rest rows carry `+ RestBounds`.

### Specs (merged by script)

Twelve specs got the rest helper's un-stubbed code merged into the family's `rest_exit/enter/update` functions (overlays += bsrest/batimer; leaf callees stubbed): snooze_pack_states, shack_pack_states, sack_pack_spin, kazooie_still, kazooie_swim, kazooie_talon_torpedo_cruise, swim, bsvan, bsbeemain, bsbeefly, bsmumswim, bsbabykaz. Every merged function has `func_8009CC68` (control lock) with `returns = "u8"`.

Narrowed domains and realisations (each merged function, by reason):

- **Real pitch/roll ideal in the exits** (all twelve): the exit's spec stubbed `func_8009BF5C`/`baroll_setIdeal` as well as the merged code calling them for real; the stub wins and the candidate's member access diverged. The exit functions drop the stub (callees move to `allow`), the adapter sets the ideal on the member.
- **Real position** (torpedo enter/update, van update, bee enter/update, fly enter/update): same for `func_8009C128`; the adapter returns `player.position` (`rest_position_is_real`).
- **Real expression/stable** (bee/fly enter): `func_800A0CF4`, `player_isStable` dropped from the stubs, adapter acts on the members (`rest_members_are_real`).
- **Real control lock** (clockwork enter/update): `func_8009CC68` moved to `allow`, the candidate reads `control_locks.top()`.
- **b10** (flush-to-zero of subnormals, `docs/VERIFICATION.md`) on kazooie_swim, swim and torpedo enter/update: yaw ideal came out -0.0 against 0.0 for subnormal position/target values.
- **Lock target always present** (kazooie_swim, swim, torpedo update; bee/fly update): `rest.rs` has an `expect` on the first-person lock target while the original ignores the stub's value; the stub `func_8009CC18` is narrowed to a non-zero value there. Finding for the author: this `expect` is a place where a random stub value panics the candidate.
- **First-person mode** (`_bafpctrl_entrypoint_4`, `returns = "u8"` in the merged functions): `rest.rs` compares the answer as `FirstPersonMode(u8)`; with the source spec's i32 stub a random value whose low byte is 3 took the other branch. Narrowed to u8. The bee specs name the callee `bafpctrl:bafpctrl_entrypoint_4` (overlay-qualified).
- **Camera word**: the stub answer of `func_800A4CA8` is a full word; the world keeps it in a thread-local (`CAMERA_WORD`) and hands it back as the argument of the camera calls (the `CameraRef` token is a u8).

### Shared-file edits

- `port_tests/src/lib.rs`: `pub mod actors_player_states_kazooie_world_rest;`.
- `actors_player_states_kazooie_world.rs`: `pub fn ask_out`, field `real_position` (default false). New `actors_player_states_kazooie_world_rest.rs` (inherent `rest_*` helpers for `KzWorld`) plus the shared text `actors_transformations_rest_services.inc` (the four service impls for `RestWorld`), included by the kazooie world and by the van, bee, mumbo and clockwork adapters (each in a `mod rest_services`).
- shack/sack adapters: the flags block (0x80) is loaded and stored when the object is the `KzFlags` struct.
- torpedo adapter: `world.real_position = true`.
- Specs by the merge script (`scratch/tools_fu`, my copies of the N4 merge scripts, patched for qualified callees and empty stub lists).

### Oracle runs

28 oracle tickets (w3-o0001 .. w3-o0028; the failing ones were fixes of the adapter or of the merged specs, none a defect of a port). Final state, all green on the final specs: snooze, shack, sack, kazooie (idle/still), kazooie_swim, torpedo, swim, mumbo_states (o0026); van (o0021); bee states (o0024); clockwork (o0025); mumbo swim (o0028). Finding on the way: the mumbo swim rest functions are covered by `actors_transformations_mumbo_swim` (which uses the mumbo_states candidate), not by `actors_transformations_mumbo_states`; the first mutation round showed it (10 mumbo survivors against the wrong target), the spec then needed b10 on enter/update and the lock target always present like the other swims. Unit tests: `cargo test -p bt_game_core --lib actors::` 2509 passed.

### Mutation

Job file `w3/scripts/mutants.toml` (generated by `scratch/gen_mutants_s3.py`, frozen, appended only): per family the three rest bodies (statement deletions, swaps of adjacent statements, inverted/skipped/never `update_rest`, the hand-on state replaced by none) plus appended fixes. Final round on one unchanged tree (every ticket: source hash of the result = source hash of the final tree: yes), tickets w3-0004 .. w3-0007:

| ticket | families | mutants | caught | other |
|---|---|---|---|---|
| w3-0004 | snooze, shack, sack, kazooie idle | 49 | 45 | 4 build-error (the `};` deletion and swap in snooze/shack `rest_update`; compiling copies `-c-set-state-removed`, `-c-branches-swapped` are in the same ticket and caught) |
| w3-0005 | kazooie swim, torpedo, swim | 38 | 37 | 1 survivor: `torp-talon_torpedo_rest_enter-swap1` |
| w3-0006 | van, bee ground, bee fly, clockwork | 54 | 51 | 3 survivors: `beeg-rest_enter-swap0`, `beeg-rest_exit-swap0`, `beef-fly_rest_enter-swap3` |
| w3-0007 | mumbo (against the right test) + the equivalents | 14 | 10 | 4 expected-equivalent |

The four survivors are equivalent mutants (swaps of independent statements) and run again as `-eq` copies with `expect = "equivalent"` and the reason in the job file: `enter_rest` reads no velocity (it writes the same value the wrapper writes), `enter_bee_session`/`leave_bee_session` write members only and make no call while `enter_rest`/`leave_rest` act through stubs and the look flag (leave: both set the ideals to 0), `set_gravity`/`set_velocity` write different members. The ten `mumbo-*` mutants of the first round ran against the wrong test (`mumbo-oracle`, mumbo_states) and survived there; they are not part of the final round and are replaced by `mumbo2-*` against `actors_transformations_mumbo_swim` (all caught).

### Domain corrections of the merged specs (table)

Every merged spec: `func_8009CC68` has `returns = "u8"`, the callee `_bafpctrl_entrypoint_4` has `returns = "u8"` (see below).

| spec | functions | narrowed / made real | why |
|---|---|---|---|
| all twelve | `*rest_exit` | `func_8009BF5C` / `baroll_setIdeal` stubs dropped (callees in `allow`), adapter sets pitch/roll ideal on the member | the exit's own allow list had them real, the merged stub shadowed the real use and the candidate's member access diverged |
| kazooie_swim, swim, kazooie_talon_torpedo_cruise, bsmumswim | `rest_enter`, `rest_update` | b10 (flush-to-zero of subnormals) | the yaw ideal came out -0.0 on the original against 0.0 on the candidate for subnormal position/target values; the console flushes subnormals |
| kazooie_swim, swim, kazooie_talon_torpedo_cruise, bsmumswim, bsbeemain, bsbeefly | `rest_update` | `func_8009CC18` (lock target) always present | `rest.rs` `expect`s a lock target for the first-person look (named panic "the first-person look has no lock target") while the original ignores the stub's value; with a random stub the candidate panics |
| bsvan, bsbeemain, bsbeefly, kazooie_talon_torpedo_cruise | `rest_update` (bee, fly, torpedo also `rest_enter`) | `func_8009C128` (position) stub dropped, adapter returns the member | allow-and-stub overlap: the stub shadowed the real position |
| bsbeemain, bsbeefly | `rest_enter` | `func_800A0CF4`, `player_isStable` stubs dropped, adapter acts on the members | same overlap |
| bsbabykaz | `rest_enter`, `rest_update` | `func_8009CC68` moved to `allow`, candidate reads `control_locks.top()` | the control lock is also read for real by the clockwork session code |
| bsvan, kazooie_still, bsbeemain, bsbeefly, bsmumswim, bsbabykaz | rest functions | `_bafpctrl_entrypoint_4` `returns = "u8"` | `rest.rs` compares `FirstPersonMode(u8)`; with the source spec's i32 a random value whose low byte is 3 took the other branch (call `_badrone_entrypoint_24` against `_badata_entrypoint_34`) |
| bsmumswim | `rest_enter`, `rest_update` | b10 and lock target (rows above) | found because `actors_transformations_mumbo_swim`, not `mumbo_states`, covers these functions; the first mutation round exposed the missing coverage |

### Adapter helpers

- **Camera word as a thread-local** (`CAMERA_WORD` in `actors_transformations_rest_services.inc`): the stub of `func_800A4CA8` answers a full word (an address), but `CameraRef` is a one-byte token and the camera calls must hand the whole word back as argument. The value is not a field of the world because the shared text implements the traits for five different world structs (one per adapter; a field would have to be added to each, and the kazooie world is shared with other tests); the thread-local keeps the one text independent of the worlds' fields. Each oracle case runs on one thread, so no case sees another's word.
- **KzFlags block**: the shack/sack adapters (shared adapter edit) load and store the flags block at 0x80 only for specs that declare an object of struct `KzFlags`; other specs are untouched.
- **`rest_stubs.rs`** is `#[cfg(test)]` (`#[cfg(test)] pub(crate) mod rest_stubs;`); `check_mapping.py tree` has no finding for it.
- **The `.inc` file**: `actors_transformations_rest_services.inc` is included by `include!` in five adapters. Turning it into a `macro_rules!` helper module of port_tests (the coordinator's wish) is not done: the impls are for a different world type in each adapter (orphan rule: a blanket impl for a marker trait is not allowed in port_tests), so a macro would be needed anyway, but the change touches port_tests sources and would have invalidated the finished final mutation round. Follow-up for the integration step.

# Stage 2b-1: trex, golden goliath, wading boots; `TrexServices` and `KazooieServices` lose their rest methods (worker w4, W4_P04)

Brief `msg_fu-direct-calls-2b.txt`, split by the coordinator on 2026-12-18: 2b-1 (this section) is trex small/large, golden goliath, both wading-boots families and the roar consts; the seven `DetonatorStates` families (detonator, stony, vehicle_swim, submarine, mumbo rest, snowball rest, washing_machine rest) and the four methods of `DetonatorStates` are 2b-2 (W4_P02, w2). The detonator-family edits made before the split were reverted to main (crate, specs, adapters); the shared `state_hook_world` keeps only the 2b-1 hunks (the four rest methods of its `KazooieServices` and `TrexServices` impls).

### Per-family cost

| family (file) | rest bodies | what the direct call needed |
|---|---|---|
| trex/states/small.rs | exit, enter, update, hook getter | `W: TrexBounds + RestBounds`; `TrexServices::set_state(...)` (ambiguous with `AttackServices` otherwise) |
| trex/states/large.rs | same | `TrexLargeBounds + RestBounds`; same UFCS; doc link of the module head tidied (`TrexServices` is imported now) |
| golden_goliath.rs | same | `GoliathBounds + RestBounds`; UFCS; the adapter world is the trex adapter's `TrexWorld` |
| states/wading_boots.rs | exit, enter, update, hook getter | `WadingBootsBounds + RestBounds`; `WadingBootsServices::align_to_floor(...)` (ambiguous with `RestServices`); `KazooieServices::set_state` |
| states/kazooie/wading_boots.rs | kazooie_rest_exit, kazooie_rest_enter, hook getter | `+ RestBounds`; import only `RestBounds, enter_rest, leave_rest` (its update is Banjo's) |

`TrexServices` and `KazooieServices` lost `enter_rest`, `leave_rest`, `update_rest`, `state_after_rest` with every impl (trex/states.rs DecisionWorld and RowWorld, golden_goliath/test_world.rs, swim, swim_underwater, crouch, banjo swim/sack_pack/shack_pack worlds, wading_boots test_world, kazooie hook_tests and glide tests, plus the adapter worlds in port_tests).

### Crate edits

- Roar consts: `LARGE_ROAR` (0x1B), `SMALL_ROAR_SHORT` (0x1D), `SMALL_ROAR_LONG` (0x1E) moved from `trex/states/small.rs` into `actors/framework/messages.rs` with doc lines. Reason: the receivers are other kinds (`ch/smalltrexdoor.c`, `ch/dino/roargrill.c`) and `bs/trexlarge.c` sends 0x1B; none of them is ported yet. The unit test `the_roars_messages_are_the_props_codes` stays. Renames need no mutants.
- Test worlds whose tests never reach a rest body opt in with `rest_stubs::UnreachableRestWorld` (golden_goliath TestWorld, trex RowWorld, wading_boots TestWorld).
- Unit tests removed (the old wrapper ordering through the service methods no longer exists; the rest ordering is now covered by the oracle only): `the_rest_asks_for_the_state_after_it_only_when_it_is_over` in states/wading_boots/tests.rs; the rest part of `the_rest_and_the_drone_order…` (now `the_drone_orders_the_session_and_its_own_calls`) in both wading_boots test files.

### Specs (merged by script, `scratch/merge_generic.py` with the `drop`/`fix`/`extra` keys)

trexsmall, trexlarge, statue, wading_boots, wading_boots_kazooie, kazooie_wading_boots. Every merged function: `func_8009CC68` and `_bafpctrl_entrypoint_4` return `u8`; the lock target `func_8009CC18` is fixed to 1 in enter/update.

| spec | functions | narrowed / made real | why |
|---|---|---|---|
| all six | `*rest_exit` | `func_8009BF5C`/`baroll_setIdeal` stubs dropped (callees in `allow`); adapter sets the ideal on the member | allow-vs-stub overlap (as stage 3) |
| trexsmall, trexlarge, statue | `rest_enter`, `rest_update` | b10 | yaw ideal -0.0 against 0.0 for subnormal values (console flushes subnormals) |
| wading_boots | `rest_enter`, `rest_update` | b10 | same |
| wading_boots_kazooie | `rest_update` | b10 | same |
| kazooie_wading_boots | `kazooie_rest_enter` | b10 | same |
| all six | rest functions | `func_8009CC68` and `_bafpctrl_entrypoint_4` `returns = "u8"` | `rest.rs` compares `FirstPersonMode(u8)` |

Adapter modules: `mod rest_services` for the trex adapter's `TrexWorld` (`logged`, shared by trex_large, golden_goliath and statue); the wading-boots adapters use the stage-3 helper of `KzWorld`.

### Shared-file edits (local hunks only)

- `actors_player_states_state_hook_world.rs`: four rest methods deleted from the `KazooieServices` and `TrexServices` impls of `HookWorld`.
- `actors_player_states_kazooie_world.rs`: four rest methods of the `KazooieServices` impl deleted.
- Adapter worlds of other families whose `KazooieServices` impls lost the methods: swim, swim_underwater, crouch, banjo swim/sack/shack worlds (crate side).

### Oracle runs

22 tickets in w4 for stage 2b (w4-o0001 .. w4-o0022); o0001..o0010 were the detonator-family trials before the split (findings handed to 2b-2: exits need the `BF5C`/`baroll` drop and b10 in enter/update, submarine needs `func_8009C128` real in enter/update and `rest_position_is_real`, washer/snowball fp callee is named `bafpctrl_entrypoint_4`, and vehicle_swim's test must go through `golden_goliath::run_group` so the arcsine index is installed). Final green on the final specs: trex o0012, trex_large o0014, golden_goliath o0016, golden_goliath_statue o0017, wading_boots o0019, kazooie_wading_boots o0021, state_hook o0022. Failures on the way were all spec domain (b10), none a defect of a port.

### Mutation

Job `w4/scripts/mutants.toml` (`scratch/gen_mutants_2b1.py`, 82 mutants, frozen): per rest body statement deletions and swaps of adjacent statements, inverted/skipped/never `update_rest`, `state_after_rest` replaced by none, `align_to_floor` not reversed, and on the hook getters row swaps and the interrupt row replaced; each aimed at the test that reaches the function (`ACTORS_*_ONLY` lists the rest entries and the row). First round w4-0001: 80 caught, 2 survived, both equivalent: `ts-rest_enter-swap0` (`enter_small_trex_session` writes scratch, stick, shadow, hit spheres and collision only, `enter_rest` touches none of them) and `tl-rest_update-swap0` (`update_large_trex_session` only counts down a scratch byte, `set_state` is a logged call that does not read it). Final round w4-0002 (same tree, both with `expect = "equivalent"` and the reasons): 80 caught, 2 expected-equivalent, source hash of the result = source hash of the final tree: yes (e6dfead8e5bd). No build-error mutants.

# Stage 2b-2: the seven detonator families call the rest helpers directly

Worker w2 (W4_P02), author's go 2026-12-17, brief `claude-workspace/wave4/coord/4d/msg_fu-direct-calls-2b2.txt`, on main 452a525 / runner e9e9562.

## What changed

- `detonator/states.rs` (`rest_exit`/`rest_enter`/`rest_update`/`rest_hook`), `stony.rs`, `vehicle_swim.rs` (the generic rest bodies and the three row functions), `submarine/states.rs`, `mumbo/states/rest.rs`, `snowball/states/rest.rs`, `washing_machine/states/rest.rs`: the bodies call `states::rest::{enter_rest, leave_rest, update_rest, state_after_rest}` directly; their bounds are `<Family>Bounds + RestBounds` (on the rest bodies and the hook getters only, `DetonatorBounds` is unchanged). `set_state` (ambiguous with `AttackServices::set_state` under `RestBounds`) is `DetonatorStates::set_state(world, player, next)`; the submarine's `resting_state` (ambiguous with `RestServices`) is `SubmarineStateServices::resting_state(world, player)`.
- `DetonatorStates` lost `leave_rest`, `enter_rest`, `update_rest` and `state_after_rest`; every impl of them is gone: the crate's test worlds (`stony/hook_tests.rs`, `submarine/states/hook_tests.rs`, `bee/states/hook_tests.rs`, `vehicle_swim/tests.rs`, `mumbo/states/idle.rs`) and the adapters (`HookWorld` in `state_hook_world`, and the worlds of detonator, stony, snowball, mumbo_states, submarine_states, van, bee_states, clockwork_kazooie, washing_machine). The test worlds of stony, submarine and vehicle_swim opt into `kazooie/rest_stubs.rs` (`UnreachableRestWorld`), their tests never reach a rest body.
- No unit test was removed or added (5204 pass before and after: no test of the crate asserted the four removed methods).

## Specs: cost per family (`merge_generic.py`, configs `scratch/cfg/*.json`; `bsrest` added to `overlays`)

| spec | size before → after | function | stubs | allow |
|---|---|---|---|---|
| `detonator_states.toml` | 96 → 124 KB | `rest_exit` / `rest_enter` / `rest_update` | 1 → 2 / 1 → 14 / 3 → 16 | 15 → 239 / 14 → 233 / 30 → 248 |
| `stony.toml` | 389 → 408 KB | `bsstonehead_entrypoint_32/33/34` | 2 → 3 / 2 → 15 / 3 → 16 | 292 → 408 / 408 / 410 |
| `vanswim.toml`, `tntswim.toml` (each) | 46 → 74 KB | exit / enter / update | 5 → 6 / 3 → 16 / 3 → 14 | 3 → 230 / 5 → 228 / 0 → 225 |
| `bssub.toml` | 434 → 453 KB | `func_80801490/808014B8/80801518_bssub` | 34 → 35 / 34 → 45 / 28 → 37 | 293 → 415 each |
| `mumbo/bsmum.toml` | 64 → 90 KB | `func_80800DC0/DE8/E10_bsmum` | 2 → 3 / 2 → 15 / 3 → 16 | 13 → 234 / 18 → 238 / 2 → 227 |
| `bssnowball.toml` | 285 → 309 KB | `func_80800D00/D28/D50_bssnowball` | 3 → 4 / 6 → 18 / 26 → 38 | 225 → 359 / 359 / 361 |
| `bswasher.toml` | 240 → 264 KB | `func_8080137C/808013A4/808013CC_bswasher` | 1 → 2 / 1 → 14 / 6 → 19 | 149 → 290 / 290 / 295 |

(the subs' and snowball's stub counts are after the position stub was dropped, below.)

### Domain table (what differs from the plain merge)

| spec | functions | change | why |
|---|---|---|---|
| all eight | `rest_exit` | `func_8009BF5C` and `baroll_setIdeal` stubs moved to `allow` | the shared `set_pitch_ideal`/`set_roll_ideal` of the rest bound write the member (as in stage 3); a stub would shadow the real call |
| all eight | `rest_enter`, `rest_update` | `func_8009CC18` (lock target) `value = 1` | `rest.rs` `expect`s a lock target for the first-person look (stage 2 finding) |
| all eight | rest functions | `func_8009CC68` and `_bafpctrl_entrypoint_4` return `u8` | the lock is a byte and `FirstPersonMode(u8)` compares the low byte (stages 2, 3); `rest_helpers.toml` already has the lock as `u8`, the mode callee was `i32` |
| snowball, washing machine (overlays `badrone`, `bafpctrl` loaded) | `rest_update` | stub names without the underscore (`bafpctrl_entrypoint_4`, `badrone_entrypoint_24`); the adapters' `REST_DRONE_LOOK` and first-person-mode callee carry the same names | a stub of a loaded overlay's function carries the name without the underscore (stage 1) |
| detonator, `vanswim`, `tntswim` | `rest_enter`, `rest_update` | `b10` (the standing B-10 reason of the stage-3 swim specs: the yaw ideal -0.0 against 0.0 for subnormal differences) | found by the oracle, 9 and 1 mismatches (detonator), 14 to 23 per function (swims) |
| `bssub.toml`, `bssnowball.toml` | `rest_enter`, `rest_update` | `func_8009C128` (position) dropped from the stubs, `rest_position_is_real` true in their adapters | the family's own code runs `func_8009C128` for real (it is in the function's `allow`), the merged stub shadowed it: 500 of 500 (submarine) and 19 (snowball) mismatches, first difference "func_8009C128 (original) vs no call (candidate)" |

Stony, the washing machine, mumbo and the detonator also carry `func_8009C128`/`func_8009CC68`/`player_isStable` both in `allow` and as stubs after the merge; their oracles are green with the stubs and the code never runs those calls for real there, so they are left as merged.

## Shared-file edits (outside the unit, local hunks)

- `actors_transformations_rest_services.inc`: the drone's stub name `_badrone_entrypoint_24` became the associated const `Self::REST_DRONE_LOOK`; the five existing includers (`actors_transformations_van.rs`, `_bee_states.rs`, `_mumbo_states.rs`, `_clockwork_kazooie.rs`, `actors_player_states_kazooie_world_rest.rs`) define it with the old value; mine define `badrone_entrypoint_24` where the overlay is loaded. Needed because a world cannot override a trait method of the included text.
- `actors_framework_g3_support.rs`: new `run_oracle_with_tables` (`run_oracle` plus the sine table and the arcsine index installed after each reset, `run_oracle` itself unchanged), used by `tests/actors_transformations_vehicle_swim.rs`: the real rest helper takes the arcsine of a difference ("the arcsine index is not installed", D-18), which the vehicle_swim test never installed because nothing read it before.
- Adapters: the worlds of detonator (also used by the vehicle_swim tests), stony, snowball, washing machine and submarine got the `rest_services` module of the van/bee adapters (`RestBounds` through the shared text; the position real for the submarine and the snowball).

## Oracle runs

6 tickets, `w2-o0001` … `w2-o0006`. `o0001` detonator: 2 mismatches in `rest_enter`/`rest_update` (b10), `o0002` green. `o0003` (six tests): stony, mumbo_states, washing_machine green; vehicle_swim (1470+ mismatches per function: arcsine index not installed in the test), submarine (500, the position stub) and snowball (19, same) failed; `o0004` a debugging run with temporary prints of the stub-call names (removed); `o0005` submarine_states, snowball and vehicle_swim green after the fixes above (vehicle_swim after the b10 switches); `o0006` van, bee_states, clockwork_kazooie, state_hook, mumbo_swim, kazooie_swim and kazooie green (the shared text and adapters changed under them). Final trees: detonator (o0002), stony and mumbo_states and washing_machine (o0003), submarine, snowball, vehicle_swim (o0005), the rest o0006: 0 mismatches. The specs were unchanged between those runs and the final tree. No ORACLE STORE ALARM.

## Lints (before the final round)

`cargo fmt --check` in both repositories, clippy `-D warnings` (`bt_game_core --lib --tests`, and every touched `port_tests` test target), `cargo doc -p bt_game_core --no-deps` (0 warnings), `lint_port.py` (930 files, 0 findings), `check_mapping.py tree|coverage` (0 problems), `spec_skeleton.py --check` on the eight specs (0 TODO markers). Not run: `cargo doc` of mips-runner (red before this stage in files that are not mine).

## Mutation

`scripts/mutants.toml`: 103 mutants (generated by `scratch/gen_mutants_b2.py`, frozen, then appended): every statement and every adjacent pair of the 21 changed rest bodies (statement deletions, swaps), plus for the three updates the done test inverted / skipped / never done and the next state NONE. Targets: the test of each family with `*_ONLY` set to the family's three originals (vehicle_swim: all six). Final round, every ticket on the final tree ("source hash of the result = source hash of the final tree: yes"):

| ticket | mutants | result |
|---|---|---|
| `w2-0001` | 93 | 84 caught, 8 survived, 1 build-error |
| `w2-0002` | 9 (`--only`) | 8 expected-equivalent (the survivors re-run as `-eq` copies), 1 survived (the compiling copy `sub-rest_enter-swap4-c` of the build-error) |
| `w2-0003` | 1 (`--only`) | 1 expected-equivalent (`sub-rest_enter-swap4-c-eq`) |

The eight survivors are swaps of statements on disjoint state, each with its reason in the job file (`expect = "equivalent"`): `tnt-rest_exit-swap0`, `tnt-rest_enter-swap0`, `tnt-rest_update-swap0`, `sub-rest_enter-swap0`, `sub-rest_enter-swap1`, `sub-rest_enter-swap3`, `wash-rest_exit-swap0`, `wash-rest_enter-swap0` (the washer's two exits set the pitch and roll ideals to 0 on both sides, the same value; the others write different fields and the stub calls come from one side only). The build-error `sub-rest_enter-swap4` (a borrow of `physics`) got the compiling copy, equivalent as well (the physics velocity against a scratch word). `mut.sh result w2-0003` ends with "source hash of the result = source hash of the final tree: yes".

# Stage 4: `PlayerStatesWorld` loses its five rest methods (worker w4, W4_P04)

Brief `msg_fu-direct-calls-4.txt`, on main 23cb723 / runner 162fda3 (2b-1 and 2b-2 are on main as 470 and 471). No survey round.

### What was done

- Grep and compile first: no caller of `state_after_rest`, `leave_rest`, `enter_rest`, `enter_rest_pose`, `update_rest` as a method of `PlayerStatesWorld` is left (removing the five from the trait compiles in `bt_game_core --lib --tests`; the only definitions of these names outside `states/rest.rs` were the trait and its impls).
- Removed (only those methods and their doc lines, local hunks, no reformatting):

| file | what |
|---|---|
| `actors/player/states.rs` | the five declarations of `PlayerStatesWorld` |
| `subsystems/dialog.rs` | the five methods of its test world |
| `actors/framework/test_stubs.rs` | the five `unreachable!` methods inside the macro `k0d_player_states_world_stubs` (35 invokers in the crate and in port_tests, they compile through the macro and are covered by the gate) |
| `port_tests/src/framework_stubs.rs` | the same macro of port_tests |
| `port_tests/src/actors_player_lifecycle_player.rs`, `actors_player_queries_rest.rs` | the five methods of their worlds |
| `actors/transformations/submarine/states.rs` | `SubmarineStateServices::resting_state` (duplicate of `RestServices::resting_state`, both `_badata_entrypoint_34`); the call in `rest_update` is plain `world.resting_state(player)` now (unambiguous with the duplicate gone) |
| `submarine/states/hook_tests.rs`, `port_tests/src/actors_transformations_submarine_states.rs`, `port_tests/src/actors_player_states_state_hook_world.rs` | the impls of the duplicate |

No impl other than those existed (the "about 38 worlds" are the 35 macro invokers plus these files).

### Oracle runs

4 tickets (w4-o0001 .. w4-o0004), all green first time: `actors_player_lifecycle_player` (o0001), `actors_player_queries_rest` (o0002), `actors_player_states_state_hook` (o0003, the shared HookWorld), `actors_transformations_submarine_states` (o0004, covers the changed call). The macro invokers are compile-only changes (unreachable stubs) and are built by the gate. Unit tests: `actors::` and `subsystems::dialog` 2667 passed.

### Mutation

Pure removals (every file but one) need none. The only changed body is `submarine::states::rest_update` (the call became plain): 6 mutants (statement deletions and swap, inverted/never/always `update_rest`, resting state replaced by none), aimed at `actors_transformations_submarine_states` with `ACTORS_TRANSFORMATIONS_SUBMARINE_STATES_ONLY=func_80801518_bssub`. Ticket w4-0001: 6 caught, source hash of the result = source hash of the final tree: yes. No build-error mutants.

# N4 summary: the end of the rest seams

Gone (stages 1 to 4): every family's own rest wrapper trait method (`enter_rest`, `leave_rest`, `update_rest`, `state_after_rest`, `enter_rest_pose` on `DetonatorStates`, `TrexServices`, `KazooieServices`, the stage-1/2/3 family traits) and now the common seam on `PlayerStatesWorld`. Every rest state calls `states::rest::{enter_rest, enter_rest_pose, update_rest, leave_rest, state_after_rest}` directly with `RestBounds` on the calling function; the real world implements only `RestServices` (the leaf callees of the original's `bsrest` code). `SubmarineStateServices::resting_state` is gone too.

What stays (same original callees declared again by other traits, none a rest wrapper; they are the callee seams of those families and not in N4's scope): `resting_state`/`first_person_mode`/`leave_first_person` in `drone.rs` (`DroneServices`) and `climb`/`swim_underwater`/`first_person` abilities (`control_lock_top`, `head_anchor`), `dynamic_camera` in `first_person/camera.rs`, `align_to_floor` in `fly`, `die`, `kazooie/die`, `taxi_pack`, `wading_boots`, `trex/states.rs` and `detonator/states.rs` (family-local signatures), `set_pitch_ideal` in `jump.rs` and `drone/transform.rs`, `set_expression_after` in `feathery_flap.rs`. Folding these into `RestServices` would need a spec merge per family like the stages; nothing in N4 requires it.
