## Findings: the exit lift, the room, the batteries and the follower of Hag 1's arena (wave 5, unit 5b-4 U2 exit_lift)

`bt_game_content::actors::bosses::hag1::{exit_lift, interior, battery, follower}`: all 20 functions of four overlays, four actor kinds. Plan: `docs/plans/5b/g4/exit_lift.md`.

| TU | Rust | Functions | Kinds |
|---|---|---|---|
| `overlays/ch/digger/bossdoor.c` | `hag1::exit_lift` | 7 | 1 (`HAG1_EXIT_LIFT`) |
| `overlays/ch/digger/bossinterior.c` | `hag1::interior` | 5 | 1 (`HAG1_INTERIOR`) |
| `overlays/ch/digger/bossbattery.c` | `hag1::battery` | 4 | 1 (`HAG1_BATTERY`) |
| `overlays/ch/digger/bossdeflect.c` | `hag1::follower` | 4 | 1 (`HAG1_FOLLOWER`) |

### The port

- **The lift's vertex callback** (`chdiggerbossdoor_entrypoint_1`) is the mesh kernel `MeshKernel::AddPositionY(i16)`, executed by `bt_render::model::mesh_kernels::raise_vertices`. The original hands the callback the lift's marker, and it reads the height itself; the port hands over the height, truncated to an `i16` as the callback does. The sum wraps.
- **Hunks outside the modules:** `actors/bosses.rs` (bounds, kinds), `hag1.rs` (modules, `messages::RAISE_LIFT`), `state.rs` (`Bosses::{hag1_battery, hag1_exit_lift, hag1_interior}`), `actor_ids.rs` (four ids), core `world/mesh_fx.rs` (the kernel's variant), `bt-render` `model/mesh_kernels.rs`, core `kit/audio.rs` and `ai/walker.rs` (below).
- **`kit::audio::{update_loop_sound, update_source}`** take `impl Into<Option<&Vec3>>` (D-W5-112): the interior's loop sound has no position. No caller changed. The two `_in_range` functions keep `&Vec3`.
- **`ai::walker::{lift_sight_limit, target_main_player}`** are bound by `ActorWorld` instead of `WalkerWorld` (D-W5-114), so the interior does not need the walker's services.
- **The descriptors' standard slots** (the spawn) are left `None` and named in the module docs (D-W5-111).

### Differences to the plan

- **The lift's direction** (D-W5-113): the ride's timer runs down from 6 to 0. In state 2 the lift comes up from 500 below the floor, after the fight; in state 4 it sinks with the player on it, and the warp is at its end. The plan, `hag1.md`, the mapping's summary and the decompilation's comments say the opposite. Hence `RAISE_LIFT` and the states IDLE, RISING, READY, SINKING.
- `MeshKernel::Offset(_, Axis::Y)` is not the lift's kernel (it interpolates over time), so there is a new one.
- `InteriorWorld` is `InteriorServices + ContentWorld`, without the walker's world (D-W5-114).
- **Open, for the coordinator:** the mapping's entry of `bossdeflect.c` still names the kind and the module `deflector`; the port's module is `follower`. Until then `rest_fns.py` names it.

### Services (rule 19a)

Each line names the original callee, the port item and its bound: none can be called with `ActorWorld` alone. 41 methods.

- `ExitLiftServices::frame_time`: `func_800D9078`: the timers step by the time of the last frame (`EngineWorld::frame_time`; bound `EngineWorld`).
- `ExitLiftServices::map_entrance`: `func_800EA090`: the entrance the map was entered at (`ManagerWorld::map_entrance`; bound `ManagerWorld`).
- `ExitLiftServices::progress_flag`: `func_800DA298`: whether a progress flag is set (`ProgressWorld::progress_flag`; bound `ProgressWorld`).
- `ExitLiftServices::main_player`: `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
- `ExitLiftServices::place_player`: `func_800F8294`: puts a player at a place (`player::lifecycle::place`; bound `PlayersState + LifecycleWorld + CameraWorld`).
- `ExitLiftServices::floor_flags_of`: `func_800F55FC`: the flags of the floor a player stands on (`PartyWorld::floor_flags_of`; bound `PartyWorld`).
- `ExitLiftServices::hold_frames`: `func_80016B30`: the frames a button of a pad has been held (`Controller::hold_frames`; the controller is the host's).
- `ExitLiftServices::can_talk_on_button`: `func_800F4BB8`: whether the player can talk now, for a talk with the button (`lifecycle::queries::can_talk_on_button`; bound `PlayersState + PlayerWorld + PlayerStatesWorld + SessionWorld`).
- `ExitLiftServices::main_enter_pod_with_fixed_camera`: `_capod_entrypoint_21`: enters the main camera's pod with a fixed camera (`pod::main_enter_pod_with_fixed_camera`; bound `PodWorld`).
- `ExitLiftServices::main_release_pod`: `_capod_entrypoint_22`: releases the main camera's pod (`pod::main_release_pod`; bound `PodWorld`).
- `ExitLiftServices::warp_to`: `_gcgoto_entrypoint_1`: goes to an exit of a map (`transit::goto::warp_to`; bound `GotoServices`).
- `ExitLiftServices::start_animation`: `func_80101FDC`: starts an animation, which is also the state (`playback::start_animation`; bound `AnimationWorld + EngineWorld`).
- `ExitLiftServices::update_loop_sound`: `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
- `ExitLiftServices::map_layer_mesh_groups`: `func_800BEA88`: the mesh groups of a layer of the map (`SceneWorld::map_layer_mesh_groups`; bound `SceneWorld`).
- `ExitLiftServices::run_mesh_kernel`: `_glid_entrypoint_0`: runs a kernel over the vertices of a mesh group (`ModelRenderWorld::run_mesh_kernel`; bound `ModelRenderWorld`).
- `ExitLiftServices::set_standard_draw`: `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound `DrawWorld + ManagerWorld`).
- `InteriorServices::keep_theme_phase`: `func_800FE850`: keeps the theme's phase across the next map change (`Music::keep_theme_phase`; the music is the host's).
- `InteriorServices::show_counter`: `func_800D2498`: shows a counter (`ui::show_counter`; bound `UiState + UiWorld`).
- `InteriorServices::count_progress_flags`: `func_800DA980`: how many of a row of progress flags are set (`ProgressWorld::count_progress_flags`; bound `ProgressWorld`).
- `InteriorServices::update_loop_sound`: `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound, here one without a position (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
- `InteriorServices::start_animation`: `func_80101FDC`: starts an animation, which is also the state (`playback::start_animation`; bound `AnimationWorld + EngineWorld`).
- `InteriorServices::props_of_id_and_selector`: `_subaddiemarker_entrypoint_1`: the props with an id and a selector (`kit::marker::props_of_id_and_selector`; bound `ActorWorld + SpatialWorld`).
- `InteriorServices::set_lighting_options`: `func_80108658`: the lighting options of an actor (`spawn::set_lighting_options`; bound `ResourceWorld`).
- `InteriorServices::set_standard_draw`: `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound `DrawWorld + ManagerWorld`).
- `Hag1BatteryServices::frame_time`: `func_800D9078`: the timers step by the time of the last frame (`EngineWorld::frame_time`; bound `EngineWorld`).
- `Hag1BatteryServices::next_float_in`: `func_800DC178`: a random number in a range (`GameRng::next_float_in`; bound `EngineWorld`).
- `Hag1BatteryServices::chance`: `func_800DC298`: true with a probability (`GameRng::chance`; bound `EngineWorld`).
- `Hag1BatteryServices::progress_flag`: `func_800DA298`: whether a progress flag is set (`ProgressWorld::progress_flag`; bound `ProgressWorld`).
- `Hag1BatteryServices::set_progress_flag`: `func_800DA544`: sets a progress flag (`ProgressWorld::set_progress_flag`; bound `ProgressWorld`).
- `Hag1BatteryServices::update_loop_sound`: `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
- `Hag1BatteryServices::electric_zap`: `_chelectricfence_entrypoint_1`: a zap at a point (`electric_sparks::electric_zap`; bound `ElectricSparkBounds`).
- `Hag1BatteryServices::explode`: `_chexploder_entrypoint_3`: starts an explosion of an actor (`exploder::explode`; bound `ExploderBounds`).
- `Hag1BatteryServices::exploder_of_message`: `func_80101080` and `func_80106790`: the exploder the message in flight came from (`ActorArray::of_marker` of the reply register's marker).  # Panics  If the message names none (the original reads through the null pointer).
- `Hag1BatteryServices::set_exploder_section`: `_chexploder_entrypoint_9`: the shown state of a section of the exploded model (`exploder::set_exploder_section`; bound `ExploderBounds`).
- `Hag1BatteryServices::set_exploder_dust`: `_chexploder_entrypoint_15`: the dust of an impact and its scale (`exploder::set_exploder_dust`; bound `ExploderBounds`).
- `Hag1BatteryServices::set_exploder_impact_sound`: `_chexploder_entrypoint_13`: the pieces' impact sound (`exploder::set_exploder_impact_sound`; bound `ExploderBounds`).
- `Hag1BatteryServices::start_track`: `func_800FC660`: starts a music track (`MusicWorld::start_track`; bound `MusicWorld`).
- `Hag1BatteryServices::set_model`: `func_80103140`: gives the actor another model (`model::set_model`; bound `ResourceWorld`).
- `Hag1BatteryServices::standard_pre_draw`: `func_801015D0`: prepares the actor's draw (`model_draw::standard_pre_draw`; bound `DrawWorld`).
- `Hag1BatteryServices::set_part_selector`: `func_800DF744`: chooses what a part of the model shows (`DrawSettings::set_part_selector`; the settings are the host's).
- `Hag1BatteryServices::draw_with_message_setup`: `func_801018A4`: the draw that asks the actor's message hook to prepare it (`model_draw::draw_with_message_setup`; bound `DrawWorld + ManagerWorld`).

### Rule 18: world forwarding

- `gen_world_forwarding.py --check` is clean. No override rows, no config edit. It changed two files of `crates/bt-game/src/world/forward/`: `content_actors_bosses.rs` and `mod.rs`.

### For W2b (data with decomp symbols)

- `ExitLiftData`: `motor` is `D_80800478_chdiggerbossdoor`.
- `InteriorData`: `ambience` is `D_80800278_chdiggerbossinterior`.
- `Hag1BatteryData`: `models` is `D_808002E8` (four words), `hum` `D_80800338`, both `_chdiggerbossbattery`.

### Integration notes

- `integration/lib_rs.txt`: one adapter, `content_actors_bosses_hag1_arena`. **MODULES entries** (in my `port_tests/src/lib.rs`): `content_actors_bosses_hag1_arena_{battery, exit_lift, follower, interior}`.
- **Shared adapters changed:** `world_mesh_fx/world.rs` (two arms for the new kernel, which the mesh controller never runs); `actors_framework_presentation_sound_shadow.rs` and its test (the position of `update_loop_sound` and `update_source` may be a null pointer).
- `integration/mapping.toml`: four `[[tu]]` blocks, all `ported`. `integration/types.toml`: 5 types; `BatteryData` and `BatteryLocal` are taken by `interactables::battery`, hence the prefix.
- `integration/deviations.md`: three rows, a spawn that gives nothing, a message without an exploder, a battery's number beyond its four models.

### Verification

- Unit tests: `raise_vertices` (its axis, the wrap, vertices beyond the source); `update_source` without a position; the interior's minion that does not spawn.
- Oracle, five tickets (w4-o0001 to o0005; o0003 was withdrawn):
  - o0001 and o0002: the build stopped at two import paths, two missing `KindState` impls and an outdated forwarding file.
  - o0004: the lift and the follower without a mismatch. In the room, the battery and the loop sound without a position the harness was wrong: how a null pointer is spelled, a callee missing in `allow`, a table without a symbol. The port was not changed.
  - o0005: all 20 functions, 32800 cases, the null-position runs of `update_loop_sound` and `update_source` (400 cases each) and `ai::walker`'s 76 entries: 0 mismatches.
- **Directed cases:** every state of the lift and one beyond; the ride's timer before, at and after its end; the fight's entrance and others, the flag both ways; the three conditions of the ride down on their own; heights beyond an `i16`; the countdown at 0, 1 and 15 in both states; none, one and several minions, awake and asleep, and a prop that is not found; the battery's messages with and without another of its id, each number, its flag both ways; both sides of the chance.
- `ai::walker` was run again for its two changed bounds, `presentation_sound_shadow` for the two changed positions.
- Mutation: w4-0001, the whole job in one ticket: 223 mutants, 223 caught; none survived, no build errors, none flagged equivalent. `exit_lift` 95, `battery` 62, `interior` 49, `follower` 8, `mesh_kernels` (`raise_vertices`) 5, `kit::audio` (the two positions) 4. Baseline of all 35 targets green; "source hash of the result = source hash of the final tree: yes" (`6b46d89a7b02`).
- `rest_fns.py` for the plan: 0 open; `follower` has no mapping target yet (see above).
