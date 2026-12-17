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
