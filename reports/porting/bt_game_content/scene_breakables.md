## Findings: bt_game_content::interactables::{roar_grill, lagoon_inn_blocked_wall, gold_snakehead, canary_mary_cage, ice_cube} (wave 5, unit 5a-3 U5 scene_breakables)

The five scene kinds that break, open or release something: Roar Grill (small T-Rex roars), the Jolly's inn wall and its rubble, the golden snakeheads with their gate and top door, the Canary Mary cage and the Mr. Ice cube (Mildred's and the plain one). All 42 functions of the five translation units are ported; the oracle compares every one of them (800 cases each, 0 mismatches).

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/dino/roargrill.c` | `interactables::roar_grill` | 4 | 4 | 3200 | 0 | 0 |
| `overlays/ch/LagoonInnBlockedWall.c` | `interactables::lagoon_inn_blocked_wall` | 7 | 7 | 5600 | 0 | 0 |
| `overlays/ch/gold/snakehead.c` | `interactables::gold_snakehead` | 10 | 10 | 8000 | 0 | 0 |
| `overlays/ch/canarymarycage.c` | `interactables::canary_mary_cage` | 7 | 7 | 5600 | 0 | 0 |
| `overlays/ch/mrsicecube.c` | `interactables::ice_cube` | 14 | 14 | 11200 | 0 | 0 |

### The port

- Files: `crates/bt-game-content/src/interactables/{roar_grill,lagoon_inn_blocked_wall,gold_snakehead,canary_mary_cage,ice_cube}.rs`; `interactables.rs` got five `pub mod`, the services bounds in the supertrait list and the blanket impl, and the `kinds.extend(..)` calls; `state.rs` got the five `Interactables` fields.
- Kind pattern: `KindEntry { data: kind_data(OVERLAY, address), info }` with a real `KindDataRef` per descriptor (D-W5-42; the `pub const *_DATA` items name the overlay and the descriptor's symbol address), `ActorInfo` hooks with `..ActorInfo::default()`, typed state through `KindState` (`local`/`local_mut`; the cage's `ExploderLink` and the cube's `Trapped` as the data block 0 behind `fetch_data_block`).
- Every original function has `#[doc(alias = "<original name>")]`; `rest_fns.py` shows 0 open for the plan.
- `ice_cube::draw` fetches the data block 0 in the branch where the view sees the sphere, exactly as the original (`func_80100094(actor, 0)` in `_subaddielink_entrypoint_4(..)`).
- No hunk outside the plan's modules except the five `Interactables` fields in `state.rs` and the module/bound lines in `interactables.rs`; no new `HandlersRef` or `TimerExpiry`.
- Door forwarders (agreed with the coordinator): the Roar Grill's and the snakeheads' `make_sliding`, `use_sound_preset`, `set_event`, `set_event_cutscene` have the exact name and signature of `DinoSwitchesServices`' methods (`set_event` also `WaspDoorServices`'); `door_update` and `set_open_delay` are new and named after their port items (`door::update`, `door::set_open_delay`). `DoorWorld` appears as a bound only on `gold_snakehead_kinds`, `gate_info` and `top_door_info`, where the descriptors hold `door::update` and `door::on_message`.
- Small pure helpers carry the boundaries the oracle's random cases cannot land on: `roar_grill::forgotten`, `gold_snakehead::behind_plane` and `gold_snakehead::faded_out`; the unit tests pin them and the original's numbers and descriptor addresses.

#### `RoarGrillServices`

- `start_animation`: `func_80101FDC`: Starts the animation of a state (`playback::start_animation`, `AnimationWorld + EngineWorld`). **reused (same name as SwappyServices's, SignpostServices's).**
- `start_track_at`: `func_800FC63C`: Starts a track with a volume of its own (`MusicWorld::start_track_at`). **reused (same name as CollectServices's).**
- `make_sliding`: `_chdoormake_entrypoint_3`: Builds the actor as a sliding door (`door::make_sliding`, `DoorWorld`). **reused (same name as DinoSwitchesServices's).**
- `use_sound_preset`: `_chdoormake_entrypoint_8`: Gives the door a sound preset (`door::use_sound_preset`, `DoorWorld`). **reused (same name as DinoSwitchesServices's).**
- `door_update`: `_chdoor_entrypoint_0`: The door library's update (`door::update`, `DoorWorld`). **new.**

#### `LagoonInnBlockedWallServices`

- `start_animation`: `func_80101FDC`: Starts the animation of a state (`playback::start_animation`, `AnimationWorld + EngineWorld`). **reused (same name as SwappyServices's, SignpostServices's).**
- `step_timer`: `func_800D9078`: Counts a timer down by the frame's time; true when it runs out (`FrameTime::step_timer`, behind `EngineWorld::frame_time`). **reused (same name as SwitchServices's, ElectricFenceServices's).**
- `set_control_lock`: `func_800F82D4`: Pushes a control lock on a player, or lets the top one go for none (`Player::set_control_lock`, `PlayerWorld`). **reused (same name as WarpSiloServices's, PickupKindsServices's).**
- `start_cutscene`: `_glcutDll_entrypoint_6`: Starts a cutscene (`cutscene::director::start_cutscene`, `DirectorBounds`). **reused (same name as BillDrillServices's, DinoSwitchesServices's).**
- `cutscene_runs`: `_glcutDll_entrypoint_19`: Whether the cutscene of an id runs (`cutscene::director::cutscene_runs`, `DirectorBounds`). **reused (same name as BillDrillServices's, DinoSwitchesServices's).**
- `spawn_debris_column_at`: `func_80109704`: A column of debris at the actor's position (`effects::spawn_debris_column_at`, `EngineWorld + ParticleWorld + EffectTablesQuery + ActorPositionQuery`). **new.**

#### `GoldSnakeheadServices`

- `start_animation`: `func_80101FDC`: Starts the animation of a state (`playback::start_animation`, `AnimationWorld + EngineWorld`). **reused (same name as SwappyServices's, SignpostServices's).**
- `start_track_at`: `func_800FC63C`: Starts a track with a volume of its own (`MusicWorld::start_track_at`). **reused (same name as CollectServices's).**
- `progress_counter`: `func_800DA564`: A counter of `bits` flag bits from `first` (`ProgressWorld::progress_counter`). **reused (same name as MumboPadServices's, JinjoServices's).**
- `set_progress_counter`: `func_800DA7A8`: Stores a counter of `bits` flags (`ProgressWorld::set_progress_counter`). **reused (same name as JinjoServices's).**
- `first_prop_with_id_near`: `_gccubesearch_entrypoint_1`: The first prop with an id near a point (`prop_search::first_prop_with_id_near`, `SpatialState + ActorWorld`). **reused (same name as WarpSiloServices's, MumboPadServices's).**
- `prop_position`: `_gspropctrl_entrypoint_11`: A node prop's position (`NodeProps::position`, `SpatialState`). **reused (same name as CannonServices's, WarpSiloServices's).**
- `frame_delta`: `func_800D8FF8`: The time of the last frame in seconds (`FrameTime::delta`). **reused (same name as SwitchServices's, TntServices's).**
- `cutscene_runs`: `_glcutDll_entrypoint_19`: Whether the cutscene of an id runs (`cutscene::director::cutscene_runs`, `DirectorBounds`). **reused (same name as BillDrillServices's, DinoSwitchesServices's).**
- `make_sliding`: `_chdoormake_entrypoint_3`: Builds the actor as a sliding door (`door::make_sliding`, `DoorWorld`). **reused (same name as DinoSwitchesServices's).**
- `set_open_delay`: `_chdoormake_entrypoint_6`: Sets the seconds a door waits before it opens (`door::set_open_delay`, `DoorWorld`). **new.**
- `use_sound_preset`: `_chdoormake_entrypoint_8`: Gives the door a sound preset (`door::use_sound_preset`, `DoorWorld`). **reused (same name as DinoSwitchesServices's).**
- `set_event`: `_chdoormake_entrypoint_9`: Sets a door event's camera shot and its options (`door::set_event`, `DoorWorld`). **reused (same name as DinoSwitchesServices's, WaspDoorServices's).**
- `set_event_cutscene`: `_chdoormake_entrypoint_12`: Sets the cutscene whose running step starts a door event's motion (`door::set_event_cutscene`, `DoorWorld`). **reused (same name as DinoSwitchesServices's).**

#### `CanaryMaryCageServices`

- `start_animation`: `func_80101FDC`: Starts the animation of a state (`playback::start_animation`, `AnimationWorld + EngineWorld`). **reused (same name as SwappyServices's, SignpostServices's).**
- `fetch_data_block`: `func_80100094`: Fetches the actor's data block `slot`; the typed block is then read with [`block`](bt_game_core::actors::framework::block) (as the beehives' `fetch_data_block`: the block is memory the original hands out). **reused (same name as CannonServices's, BeehiveServices's).**
- `reset_drone_walk`: `func_800F497C`: Lets a player's drone walk start again (`Drone::reset_walk`, `PartyWorld`). **reused (same name as WarpPadServices's).**
- `set_drone_byte_04`: `func_800F49A8`: Sets a player's drone's pass-through byte (`Drone::set_pass_through`, `PlayerWorld::set_drone_byte_04`). **new.**
- `set_drone_byte_05`: `func_800F4A00`: Sets a player's drone's rest-on-arrival byte (`Drone::set_rest_on_arrival`, `PlayerWorld::set_drone_byte_05`). **new.**
- `set_drone_on_arrival`: `func_800F49D4`: Sets the hook a player's drone calls on arrival and its argument (`Drone::set_on_arrival`, `PlayerWorld::set_drone_on_arrival`). **new.**
- `walk_to`: `func_800F4AC0`: Has a player's drone walk to a target (`drone::walk_to`, `DroneBounds + PlayerPositionWorld`). **new.**
- `main_player_push_out_of_cylinder`: `func_8008FB10`: Pushes the main player out of a cylinder (`main_player_push_out_of_cylinder`, `PartyWorld + PlayerWorld`). **new.**
- `main_player_push_out_of_centred_box`: `func_8008FAC8`: Pushes the main player out of a box given by its centre and half extents (`main_player_push_out_of_centred_box`, `PartyWorld + PlayerWorld`). **new.**
- `main_player_busy`: `func_80090270`: Whether the main player cannot be shot at now (`main_player_busy`, `PartyWorld + PlayerWorld`). **new.**
- `in_cutscene`: `func_800DB9B0`: Whether a cutscene runs (`cutscene::in_cutscene`, `ProgressWorld`). **reused (same name as SuperstashServices's).**
- `explode_at`: `chexploder_entrypoint_4`: Starts an explosion of `source` centred on a prop's position (`exploder::api::explode_at`, `ExploderBounds`). **reused (same name as CratesServices's, Area51GateServices's).**
- `standard_pre_draw`: `func_801015D0`: The pre-draw step of the standard draw (`model_draw::standard_pre_draw`, `DrawWorld`). **reused (same name as BatteryServices's, BobPanelServices's).**
- `draw_with_message_list`: `func_801018A4`: Draws the actor's model with the list in the message register (`model_draw::draw_with_message_setup`, `DrawWorld + ManagerWorld`). **new.**

#### `IceCubeServices`

- `play_animation`: `func_80102424`: Starts the animation of a state and makes it the actor's state (`playback::play_animation`, `AnimationWorld + EngineWorld`). **reused (same name as SwitchServices's, TntServices's).**
- `is_stopped`: `func_80101DDC`: Whether the actor's animation has stopped (`playback::is_stopped`, `AnimationWorld`). **reused (same name as SwitchServices's, TntServices's).**
- `fetch_data_block`: `func_80100094`: Fetches the actor's data block `slot`; the typed block is then read with [`block`](bt_game_core::actors::framework::block) (). **reused (same name as CannonServices's, BeehiveServices's).**
- `shake_if_drilled`: `_subaddieDll_entrypoint_6`: False, after shaking the actor, if the main player drills it (`kit::util::shake_if_drilled`, `ActorWorld + PlayerWorld + PartyWorld + EngineWorld`). **reused (same name as BillDrillServices's).**
- `is_drilled_by`: `_subaddieDll_entrypoint_5`: Whether the player behind a marker drills the actor while standing on it (`kit::util::is_drilled_by`, `ActorWorld + PlayerWorld`). **reused (same name as BillDrillServices's).**
- `reset_activity_radius`: `_subaddieDll_entrypoint_4`: Sets the radius the actor is active in back to the kind's, or to everywhere (`kit::util::reset_activity_radius`, `ActorWorld`). **reused (same name as SwappyServices's, TntServices's).**
- `role_of_dialog`: `_subaddiedialog_entrypoint_9`: The role of a dialog among a kind's texts for the main player (`talk::role_of_dialog`, `ActorWorld + PlayerWorld + PartyWorld`). **new.**
- `approach_by_form`: `_subaddiedialog_entrypoint_8`: The approach dialogs of a player by form (`talk::approach_by_form`, `ApproachWorld`). **reused (same name as SuperstashServices's).**
- `start_dialog`: `_subaddiedialog_entrypoint_11` into `func_800C0534`: Starts a dialog and answers the word the dialog system answers (`DialogWorld::start_dialog`). **reused (same name as TempleDoorsServices's, SuperstashServices's).**
- `set_shot_scaled`: `_gcdialogcamera_entrypoint_3`: Puts the scaled framing into the dialog camera's participant box (`dialog::camera::set_shot_scaled`, `DialogCameraBounds`). **reused (same name as SignpostServices's, StopNSwopServices's).**
- `start_bounce`: `_chbounce_entrypoint_5`: Starts the bounce of a row for an actor (`physics::bounce::start_bounce`, `BounceEnv`). **reused (same name as BillDrillServices's, StopNSwopServices's).**
- `current_view_sees_sphere`: `func_800E3E8C`: Whether the current view sees a sphere (`ViewWorld::current_view_sees_sphere`). **new.**
- `scaled_draw_radius`: `func_80103FB8`: The actor's model radius times its scale for drawing (`metrics::scaled_draw_radius`, `ActorWorld + ModelWorld`). **new.**
- `bone_position`: `_subaddieskeleton_entrypoint_0`: The position of a bone of the actor's skeleton (`kit::skeleton::bone_position`, `ResourceWorld`). **reused (same name as TntServices's, FireTorchServices's).**
- `nearest_prop_with_ids_nearby`: `_gccubesearch_entrypoint_6`: The node prop of the ids that is nearest to a position, over the cubes around it (`prop_search::nearest_prop_with_ids_nearby`, `SpatialState + ActorWorld`). **new.**
- `prop_position`: `_gspropctrl_entrypoint_11`: A node prop's position (`NodeProps::position`, `SpatialState`). **reused (same name as CannonServices's, WarpSiloServices's).**
- `prop_placement`: `NodeLinks::placement`, `SpatialState`: A node prop's placement number, the top 11 bits of its word +0x10 (). **new.**
- `play_one_shot_at`: `_subaddieaudioquick_entrypoint_3`: Plays a sound once at a point of the actor, when the actor's animation has passed a time (`kit::audio::play_one_shot_at`, `AnimationWorld + SoundWorld`). **reused (same name as BatteryServices's, FootwearServices's).**
- `spawn_hit_flash`: `func_801094E0`: A flash of sparks at a point (`effects::spawn_hit_flash`, `ParticleWorld + EffectTablesQuery`). **new.**

### Coverage gaps (rule 20)

- The cage's open branch (a cage in the gathering state with no arrival) cannot run in the oracle: the animation stub does not change the actor's state, so the original and the port would both recurse for ever. The cases steer the arrival count above zero; the port's branch is the one line the original has.
- The calls the services forward to the door library (`door_update`, `make_sliding`, ...) are stubs in the oracle; the library itself has its own spec.
- The kit functions run for real (`allow` lists in the specs), the callbacks `kind_a.info` and `a.on_message` are stubs.

### ROM data for W2b

- `RoarGrillData` (`D_80800250_chdinoroargrill`), `BlockedWallData` (the two descriptors of `LagoonInnBlockedWall.c`), `SnakeheadData` (`D_808004F0_chgoldsnakehead`), `CageData` (`canarymarycage.c`), `IceCubeData` (the table of 17 rows, the texts, the framing and the rules of `mrsicecube.c`): all in `Interactables`; world forwarding was regenerated (`gen_world_forwarding.py`, one file changed: the five services impls), no stand-in changed.

### Verification

- Specs: `verification/specs/bt_game_content/interactables/{roar_grill,lagoon_inn_blocked_wall,gold_snakehead,canary_mary_cage,ice_cube}.toml` (generated by a script in the worker's scratch; `SPEC` consts in the five adapters).
- Adapters: `port_tests/src/content_interactables_{roar_grill,lagoon_inn_blocked_wall,gold_snakehead,canary_mary_cage,ice_cube}.rs` (one `SPEC` each) and two helper modules without SPEC: `content_interactables_scene_world` (the shared `SceneCase` world) and `content_interactables_scene_cases` (the shared case builders). `lib.rs` MODULES entries: the five adapters (before the `content_interactables_door_turn` area); `pub mod` lines for all seven are in `integration/lib_rs.txt`.
- Oracle: 28 tickets in the unit (o0001-o0028; two cancelled); the first-time failures were test and spec set-up (missing callback stubs, allow lists, harness-made marker objects, state-3 recursion, NaN local words) plus three port fixes (the `ice_cube::draw` data-block fetch, the `on_message` data of the cube's dialog end as `(argument >> 16) as i16`, the typed block kept across fetches). No `ORACLE STORE ALARM`.
- Unit tests: one `tests` module per kind (descriptor addresses, original numbers, boundaries).
- Self-reported slip: one read-only `git status` was run at ~06:34 (nothing changed; noted in NOTES.md).

### Mutation

- Final round: ticket `w5-0010` (all 247 mutants of the five modules, one job; "source hash of the result = source hash of the final tree: yes"): 226 caught by the oracle, 15 caught by unit tests, 5 build errors, 1 survivor. Earlier rounds (`w5-0002`, `w5-0003`, `w5-0005`..`w5-0009`) led to the changes below; two tickets were cancelled while waiting (`w5-0001`, `w5-0004`).
- The 5 build errors are mutations that do not compile (`||` in a let chain: `canary_mary_cage-162`, `ice_cube-206`; a `-` in a `where` bound of the descriptor functions: `gold_snakehead-079..081`), not missing coverage.
- Survivor `canary_mary_cage-144` (`yaw + BEHIND_YAW` to `yaw - BEHIND_YAW` at the point behind the cage): equivalent, a half turn either way gives the same direction; no input can tell them apart.
- The unit tests added for the oracle's blind spots: the descriptor addresses and the original's numbers of every module; the exact boundaries `roar_grill::forgotten`, `gold_snakehead::behind_plane`, `gold_snakehead::faded_out` and `ice_cube::too_far`.
- Oracle-side fixes that mutation exposed: the captive was never reachable in the ice cube's cases (the links stored no running number and the other actors were not live); with it reachable the oracle found a real port bug (`release` took the whole `had_shadow` word instead of its low bit, the original stores it into a one-bit field), and the model now decodes the kind flags (+0x24, +0x3C) of `kind_a.info`.
- The mutants job file was patched by hand where the ported text changed after its first generation (ids kept): `roar_grill-014`, `gold_snakehead-085/097/098`, `ice_cube-225`, `ice_cube-240`, `lagoon_inn_blocked_wall-042/043`.

### Coverage gaps (additional)

- `ice_cube::draw` with a captive: the captive would be drawn through its kind's draw hook, which the oracle's callback kinds do not have; the cases give the draw no link (the captive-less branch is compared, the captive branch is read against the original).

### Oracle runs

28 oracle tickets for the unit (o0001..o0028; two cancelled); the last full run of all five tests is `w5-o0027` (0 mismatches, 800 cases per function), `w5-o0028` re-ran the cube after the last spec change.

