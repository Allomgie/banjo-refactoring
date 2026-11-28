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

## Wave 4c rest, follow-up: `baanim_init` and `__baanim_applyBottlesBonus` (F1, F7)

Ported after the pose unit (`actors_player_pose_rest.md`) brought `func_80098218`. The deferred entry of this report ("Deferred entries") is closed: removed from the worktree's `mapping/deferred.toml` and listed in `integration/deferred.toml` and `integration/deferred_remove.txt`. The module doc of `appearance/animation.rs` no longer says the two wait.

### Functions (2 of 2 oracle-green, 0 mismatches; all 37 entries of the specification green)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `baanim_init` | `animation::init_animation(world, slot)` | 300 | 0 | 0 |
| `__baanim_applyBottlesBonus` | `animation::bottles_bonus_pose(world, pose, slot)` (a `PostProcess`) | 301 | 0 | 0 |

Specification entries appended to `animation.toml` (header updated: 35 of 37 originals), by hand because `gen_spec.py` of the first round no longer exists. New layouts: `PlayerStateInit`/`AnimBlockInit` (controllers nullable, the slot at +0x184), `PlayerStateBonus`/`AnimBlockBonus` (the hook is a `callback` of the case), the roster's slot 0, the timer block `D_80127630`, the pose header over 109 bones. State words: the roster `D_80135490`, the cheat word `D_80126CD0`, the game timer. `func_800A4C88` (returns a word) and `func_8010FFD8` (a drawn submerged flag) and the hook are stubs; `func_800F53D0`, `func_80098218` with its callees, `func_800A8258`, `__baanim_oscillateScale` and the controller functions run for real. Adapter additions in `port_tests/src/actors_player_animation.rs` (the `bonus` function, the `hook_stub`, the `baanim_init` arm, `PoseAccess`/`GameTimer`/`CameraWorld` for `AnimWorld`) and a new file `actors_player_camera_stubs.rs`.

Traps declared for F7 (`float_to_int`, from the strap angles' conversion); none occurred in the cases, the angles' boundary values are covered by the pose unit's `func_80098218` entry. B-10: the same reason as `func_80098218`, one DEVIATIONS §5 row for both (`deviations_sec5.md`).

### Deviations from the plan

| Plan id | What I did | Why, evidence |
|---|---|---|
| F7 bounds | `BottlesBonusBounds` = `AnimationBounds + PoseAccess + GameTimer + CameraWorld` | the C needs the pose, the game timer (`func_800A8258`) and the camera's submersion (`func_8010FFD8` of `func_800A4C88`, which already has `CameraWorld::player_camera_submerged`, Q-4c5-7) |
| Q-4c5-8 | the timer is a narrow trait `GameTimer::game_timer`, declared in `animation.rs`, not a method of `SessionWorld` | one method; the real world implements it by its own timer |
| F7, `D_80117C70` | a constant `LONG_BODY_OFFSET` (0, 5, 0), not a field of `AppearanceData` | ROM content that nothing writes |
| F7, `D_80117C7C` | not ported | the bottles-bonus table has no reader in the decomp (the TU's cheat word is read directly) |
| F1, the state word | `self->anim->state = 0` is not stored | `func_8008CA4C(self, 1)` follows and sets the mode; nothing reads it between |
| F1, old handles | the block's controller and second controller are overwritten without freeing | the original does it too (its handles leak); the port drops the second controller's value, the pool entries stay |
| F1, `root_offset` | not written | as the brief says; the post-process saves it each frame |

### C lookups

`core2/baanim.c`, F1 and F7 (the file was read whole in the first round): the order of the bone-pose calls (`func_800DFC20` reads the root bone's translation into the block's `root_offset`), that `func_800A4C88` takes the player and not a slot (it reads the player's `+0x184`), and that the callback is registered after the first evaluation.

### Glitch candidates and narrowed domains

- The root bone (a halfword the states set) is a bone of the pose (0 to 108 in the specification): a negative or too large value panics at the bone index: "player animation: the root bone is not a bone of the pose". DEVIATIONS §1 row.
- The slot of F7 is a player of the roster (the specification draws slot 0); an empty slot panics as `PlayersState::player`.

### Declarations added

`GameTimer` (trait), `BottlesBonusBounds` (trait with a blanket impl), `init_animation`, `bottles_bonus_pose`, `LONG_BODY_OFFSET` and the private `bonus` bit constants. `PoseAccess` is the one of `bone_overrides.rs`.

### Deferred entries

Closed: `baanim_init`, `__baanim_applyBottlesBonus` (`core2/baanim.c`).

### Unit tests

None new for F1/F7: both need a world with the controller pool, the pose services and the camera; the oracle drives them with the real functions and 300 cases each (the mutation round below checks the specification's reach).

### Mutation

Round 1 is the one of `actors_player_pose_rest.md` (one job over both parts; ticket w2-0001, `mut/w2-0001/result.md`): the 42 mutants of `animation.rs` (26 in `bottles_bonus_pose`, 16 in `init_animation`) were all caught; the survivors of the job lie in the pose unit's modules. Round 2 re-runs only those.
