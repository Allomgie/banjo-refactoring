# Findings report: `bt_game::world` (wave 6, unit `6-W W1`, early cut)

The concrete `World` of `bt_game` in the narrow cut of the erratum at the top of `plans/6-W/world.md` (2026-12-19). The unit has no original function: no translation unit,
no mapping row, no oracle entry, no specification, no adapter (the plan's §9). Plan: `plans/6-W/world.md`. Files: `crates/bt-game/src/world.rs` (the struct, the state impls,
`ActorWorld`, the stand-ins, `SessionDraw`, 32 unit tests) and `crates/bt-game/src/world/host.rs` (`QuietHost`, the `PlatformWorld` impls); `lib.rs` has `pub mod world;`. Both
files are port-only trees (`PORT_ONLY_TREES`); `check_mapping.py tree` passes (84 modules required, 0 problems).

## What is in the cut

| Item | Where |
|---|---|
| `World` (T-W1) without `tables` and `kinds` | `world.rs` |
| `EngineState` (T-W2, the 13 fields behind `EngineWorld`'s accessors), `RenderState`, `AudioState`, `AssetState` (T-W3, empty until W3a), `FrameInput` (T-W5) | `world.rs` |
| `World::blank(host)` (F-W2, C5) | `world.rs` |
| The 22 state impls by field access (F-W4): the plan's 18 (`ManagerState`, `PlayersState`, `CameraState`, `CollisionState`, `CombatState`, `CutsceneState`, `DialogState`, `EffectsState`, `MeshFxState`, `PathState`, `PhysicsState`, `ProgressState`, `SceneState`, `SpatialState`, `TimerState`, `TransitState`, `TriggerState`, `UiState`), `ContentWorld`, `SessionState`, and two that main has and the plan does not (`CollectiblesState`, `InventoryState`) | `world.rs` (one macro `state_accessors!`) |
| `ActorWorld` (F-W5), `AnimationWorld`, `DeferredWorld` accessors | `world.rs` |
| `PlatformWorld` for `World` (to `host`) and for `QuietHost` (F-W6, T-W7); the framework's `PlatformWorld` the same | `world/host.rs` |
| `SessionDraw` for `World` (F-W7): nothing, by Q-6-13 | `world.rs` |

## Decisions

- **The real-time count is the frame's input.** `World::real_time_count` answers `frame_input.real_time_count`; the host is not asked (C4, Q-6-15). `QuietHost` answers 0 as T-W7 says; a test pins that the host is not asked.
- **`SessionDraw::draw_frame` does nothing** until the `bt_render::gfx` follow-up ports `func_800A7840`: the plan's fixed decision (F-W7, Q-6-13 answered), not a silent default.
- **The accessors are one macro.** `state_accessors!` writes the 22 impls of the table: each is two accessors that name the field and nothing else (§7 of the plan).
- **`EngineState::blank` and the rumble.** The rumble's replace threshold is ROM content (`D_80041730`); `blank` uses `Rumble::new(0.0)` and says so. W2a's loader sets it.
- **`EngineState` has no derives.** `TimedQueue<World>` is neither `Clone` nor `Debug`, and `World` is neither `Clone` nor `Default` either (the host is a device).

## Stand-ins (all `unimplemented!`, each naming the unit that replaces it)

The last two rows are **W1 stand-ins outside the erratum's list**, for the author's attention.

| Stand-in | Replaced by |
|---|---|
| `ActorWorld::kind_info`, `ActorWorld::kind_of` | W4 (the field `kinds`) |
| `AnimationWorld::animation_table` | W2a (ROM table, the field `tables`) |
| `bt_render::animation::PoseBuffers` for `World` (`Buffer = PoseHandle`) | W3a (the pose cache) |
| `bt_render::animation::AnimationEvaluator` for `World` (`Asset = i16`) | W3a (the animation assets) |

The last two are not in the plan: `Players<W>` and `ActorAnimations<W>` carry the bound `W: AnimationEvaluator`, so `World` cannot name its own fields without them. Their `Buffer`
and `Asset` types are the stand-ins' choice (the handle type of the pose cache and the animation id); W3a chooses the real ones.

## Alignment of the plan (snapshot `af49620`) with main

1. Two more state traits than the plan's 18: `CollectiblesState` and `InventoryState` (wave 5). They get the fields `collectibles` and `inventory`.
2. `W: AnimationEvaluator` on `Players` and `ActorAnimations`: the two stand-in impls above.
3. `Session` is `bt_game::session::Session` (6-1 U1).
4. `EngineWorld` has 17 methods, among them `age_pose_buffers`, `release_pose_buffers` and the model point store (`add_model_points`, `remove_model_points`): not accessors, so W3a's. The unit fixes only the field set (the point buffers as `Vec<Option<ModelPoints>>`).
5. `PropertyDefaultsAccess` and `MovementDataAccess` are accessors of ROM tables: they go with the field `tables` (W2a).

## Tests and checks

- Unit tests: 32 in `world.rs`. 25 pointer-identity tests (each state trait reaches its own field for reading and for changing; the table in the macro `reaches!`), the actors and their animations
  together, the blank world's start values, the stand-in `kind_of` panicking with W4's name, `draw_frame` changing nothing, every platform call (16 plus the two of the framework's trait) reaching a
  recording host in the order called, the real-time count taken from the frame's input without asking the host, the quiet host's answers.
- Mutation: **not run.** `mut.sh` refuses a mutant without an oracle target ("needs at least one target"), and this unit has no original function, so no oracle test and no specification. The
  tests are written to catch the mutants the tool would make: the pointer-identity tests catch a field swapped for another of the same type only where the types differ, and the host test names
  every call, so a swapped call is caught.
- Lints: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo doc -D warnings` for `bt_game`; `lint_port.py` (0 findings), `check_mapping.py tree`, `types_classify.py --check` (0 problems).
- Gate: `gate_full.sh 3 --no-stamp`, see the final message.

## Declarations added

`integration/types.toml`: `World`, `EngineState`, `RenderState`, `AudioState`, `AssetState`, `FrameInput` (module `bt_game::world`) and `QuietHost` (`bt_game::world::host`), all `origin = []`; no field table (no C
struct behind them). No `lib_rs.txt` (no adapter), no deviation row, no mapping change. No edit outside the unit's files (`lib.rs` gets one line).
