# Port report: `actors::player` — plan `g5/animation` (wave 4c, the rest)

## Wave 4c rest

Ports the player's animation block of `core2/baanim.c` into `appearance/animation.rs`: 33 of the TU's 37 originals. Two are dropped (the heap becomes Rust ownership, D-20: `baanim_get_size`, `baanim_defrag`; assumption \[A\] in the module doc) and two wait (see "Deferred entries"). No function of the TU had a `#[doc(alias)]` on main before this step.

### Functions (33 of 33 oracle-green, 0 mismatches)

Specification `verification/specs/bt_game_core/actors/player/animation.toml` (34 entries; `baanim_update` has two: the mode 4 with a second controller is its own entry), adapter `port_tests/src/actors_player_animation.rs`, test `port_tests/tests/actors_player_animation.rs`. The controller functions of `core2/anctrl.c`, the pose pool, the heap and the physics getters run for real (`allow`); the pose library, the asset cache, the intro-sync step and `func_800DF41C` are stubs.

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `baanim_free` | `free_animation` | 300 | 0 | 0 |
| `baanim_update` (two entries) | `update_animation` | 300 + 300 | 0 + 1 | 0 |
| `__baanim_update_scaleToHorizontalVelocity` | `scale_to_horizontal_speed` | 300 | 4 | 0 |
| `__baanim_update_scaleToVerticalVelocity` | `scale_to_vertical_speed` | 300 | 9 | 0 |
| `__baanim_oscillateScale` | `oscillating_scale` | 354 | 0 | 0 |
| `func_8008C958` | `PlayerAnimation::root_offset` | 308 | 0 | 0 |
| `func_8008C984` | `set_root_bone` | 306 | 0 | 0 |
| `func_8008C990` | `set_animation_timer` | 306 | 0 | 0 |
| `baanim_setDurationRange` | `set_duration_range` | 325 | 0 | 0 |
| `func_8008C9D8` | `set_pose_hook` | 302 | 0 | 0 |
| `func_8008C9E4` | `set_pins_root_bone` | 305 | 0 | 0 |
| `func_8008C9F0` | `set_speed_range` | 1900 | 0 | 0 |
| `func_8008CA30` | `set_duration_scale` | 306 | 0 | 0 |
| `func_8008CA4C` | `set_update_mode` | 307 | 0 | 0 |
| `func_8008CA74` / `func_8008CA98` | `current_pose` / `evaluate_animation` | 300 each | 0 | 0 |
| `baanim_getAnimCtrlPtr`, `baanim_getTimer`, `baanim_isStopped`, `baanim_isAt` | `controller`, `timer`, `is_stopped`, `is_at` | 300–307 | 0 | 0 |
| the seven `baanim_playForDuration_*` | `play_loop_smooth`, `play_loop`, `play_loop_smooth_from`, `play_once_smooth`, `play_once_smooth_from`, `play_once`, `play_once_from` | 309–354 | 0 | 0 |
| `baanim_setEnd`, `baanim_setEndAndDuration` | `set_end`, `set_end_and_duration` | 306, 318 | 0 | 0 |
| `func_8008CF7C` / `func_8008CFF0` | `add_secondary` / `remove_secondary` | 300 each | 0 | 0 |
| `func_8008D04C` | `PlayerAnimation::secondary` | 300 | 0 | 0 |
| `func_8008D058` | `evaluate_secondary` | 300 | 0 | 0 |

Traps and mismatches found on the way (all fixed in the specification or adapter, none in the port):

- The first full run was green for 27 of 33 entries. The six red ones: `allow` lacked the in-module callees (`func_8008CFF0` of `baanim_free`, `func_800F13C4` under the wrap of `__baanim_oscillateScale`); `baanim_update` and `func_8008D058` with a NULL second controller (original `BadAddress`, port panic: outside the domain, the layouts `PlayerStateDual` and `PlayerStateSecond` carry it as non-null; only the update's main entry draws the modes 0 to 3, 5 and 6, every other function draws -1 to 6); the update and the two scaling functions stop on a float trap when a duration is zero (random inputs; the game's durations come from `baanim_setDurationRange`, 0.01 and up): `traps = "float_to_int"`, and the controller keeps the words it stored before the trap (`with_player_controller` puts it back on a panic; the adapter stores the state also after a trap).
- `__baanim_oscillateScale`: a phase just above the smallest normal float (B-10) makes the sine's float-to-int conversion differ from the console (flush to zero). The phase is the game timer: DEVIATIONS §5 row (`deviations_sec5.md`), `b10` with the reason in the specification.

### Deviations from the plan

| Plan id | What I did | Why, evidence |
|---|---|---|
| C3, §7 (the dual arm) | The dual mode updates the primary controller first, then the second | The C: `func_8008ADE4(anctrl)` then `func_8008ADE4(unk3C)`; the plan's text names the other order. Visible only through a trap in the first update (state at the trap is compared) |
| F1, F7 | Deferred (instruction of the coordinator, 2026-11-28) | `__baanim_applyBottlesBonus` calls `func_80098218` first (`g5/pose`, not on main); `baanim_init` registers the post-process |
| T5 | `AnimationBounds` = `PlayersState + EngineWorld + ControllerTiming`; `evaluate_secondary` adds `ModelRenderWorld` | the named PoseAccess, SessionWorldAdditions, CameraWorldAdditions and BoneOverrideBounds belong to F7 only |
| F4, F5, F6 | `pub` instead of private | the oracle enters at their own addresses; F6's only caller (F7) waits |
| F33 | `with_player_controller` puts the controller and the pose cache back when the call panics | the original's controller stays in its block with the words a float trap left; the oracle compares them |
| F10–F16, F23–F31 | the block methods take `i32`/`f32` as the plan lists; the play helpers take `animation: i32` and keep its low half (`as i16`) | as the plan; the original's `AssetId` is passed to `anctrl_setIndex` (a short) |

### C lookups

`core2/baanim.c`, whole file once (421 lines), kind "plan unclear / the TU is small": the plan's C3 row names the dual order the other way round (shown above); the C also shows that `baanim_init` writes no `root_offset` (the port keeps the field, not the whole block as the plan's C1 says: not ported now, so no effect yet; the follow-up should write only the fields the C writes). No other lookup.

### Glitch candidates and narrowed domains

- A reader or an update on a player without a primary controller (before the init): the original reads through NULL; the port panics "player animation: the block has no controller" (F18, readers, play helpers) or "player animation: the player has no Primary controller" (world functions). O5, Q-4c-9: no DEVIATIONS row (plan).
- Mode 4 (dual) and `func_8008D058` without a second controller: the original reads through NULL; the port panics "player animation: the player has no Secondary controller". Same rule.
- B-10 row for `__baanim_oscillateScale`: `deviations_sec5.md`.
- The switch word +0x38 is 0 or 1 in the specification \[A\] (the writers store 0 and 1; the port keeps a `bool`).

### Declarations added

`ControllerChoice` (T4), `AnimationBounds` (T5, narrower, see above). Block methods and world functions listed in the table. No service method and no new trait on main (the coordinator's answer: `PoseAccess::bone_pose_mut` and `game_timer` come with the follow-up).

### Deferred entries

Opened (`integration/deferred.toml`): `baanim_init`, `__baanim_applyBottlesBonus`, waiting for `func_80098218` (`g5/pose`, `core2/1E71B00.c`, layer L3). Questions for the follow-up: Q-4c5-5 (`PoseAccess::bone_pose_mut` on the `PoseBuffers` implementor, answered P2-05) and Q-4c5-8 (`SessionWorld::game_timer() -> f32`, answered P2-14; the coordinator's answer here was to prefer a new narrow trait). Closed: none.

### Unit tests

Eight in `appearance::animation`: the setters (low half, low byte, the speed range and the scale switch), the dual conversion, the reader before the init (panic), the play helpers' effects, the end helpers, the readers. The sine needs the build's table, so `oscillating_scale` is covered by the oracle only; `with_player_controller`'s restore on a panic by the oracle's trap cases.

### Gate and oracle runs

`gate_full.sh 2 --no-stamp`: one run, green (352 s). Oracle test: four full runs (the first with six red entries, then the layouts and `allow` list, then the trap handling, last after the mutation round's gap below) and about ten single-entry runs. No rustc ICE.

### Mutation

Round 1 (ticket w2-0001, `mut/w2-0001/result.md`): 86 mutants, 84 caught, 2 survived: `anim-82`, `anim-83` (the conversion of the dual mode back to normal in `remove_secondary`). A gap in the specification: the layout of every entry but the update drew the mode 0 to 3 only, so `func_8008CFF0` never saw the mode 4. Closed: the layout `PlayerState` draws -1 to 6 (the update's main entry keeps `PlayerStateNoDual`).

Round 2 (`--only anim-82,anim-83`): both caught by the oracle (`func_8008CFF0`). No survivor is left; no mutant is judged equivalent. `build-error` and `not-applied` are zero.
