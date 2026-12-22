# Plan: `actors::npc::bottles::family`, `actors::npc::bottles::dead` (from `ch/bottles/family.c`, `ch/bottles/dead.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-3 (2026-12-22):** checked against main (`PC_5c-3.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 28 of 28). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. Renamed in the rows to main's names: `Actor::expression` (was `expression_of`), `keep_out_of_sphere` (was `deflect_cylinder`), the route kit `SteerResult::reset`, `steer`, `turn_randomly_unless_blocked`, `turn_after_step`, `acquire_route` (were `start_route`, `aim_route`, `pick_route_node`, `steer_on_route`, `reset_route`), `next_float_in` (was `random_f32_in`), `step_timer_or_expire`/`step_timer` (were `count_down`/`countdown`), `approach` (was `step_toward`), `KitScripts::new_one_shot`, `run_sound_script` (was `play_row_at`), `set_part_selector` (was `set_model_part`), `main_player_learn_ability` (was `teach_ability`), `dialog_side_bit` (was `func_800C07F4`), `push_main_player_out_of_actor_sphere` (was `push_players_out`), `set_standard_draw`, main's `Motion` for 0x43C's local block (was `WandererLocal`), messages `DIALOG_AIM_YOURSELF`, `DIALOG_FRAME_SHOT`. Random: C5 state 3 also draws inside main's `turn_randomly_unless_blocked` (added below). Hooks and services follow rules 19/19a and D-W5-52 (the erratum above); game flags take gameflags.h's names where it has one (T8, 5-0 §4.3): 0x3B is main's public `world::transit::map_exits::TOWER_OF_TRAGEDY_FINISHED` (N1). C18, C19, C21 wrap 5c-5's `actors::npc::jolly_roger::dialog_shot` (D-W5-80) with its §8 API (`PC_5c-5.md`). Placement: `bottles` has no TU, so `bottles.rs` only declares `family` and `dead`; the family's types, data and state live in `bottles/family.rs` (placement rule, D-W5-76/-88).

Group 5c-3, unit 3 of 7. Group conventions, flag views, messages and
demand: `oogle_boogles.md` §0.

## 1. Summary

Bottles' family in Jinjo Village: three kinds 0x43B, 0x43C, 0x43D
(`chbottlesfamily_entrypoint_0..2`; the mapping guesses Mrs Bottles,
Speccy and Goggles, unverified: Q-5c3-2). 0x43B and 0x43D stand and talk
on approach; 0x43C wanders a route and talks; the dialog 0x1501 hands
over to the Tower of Tragedy cutscene (map 0x142, cutscene 0x66), the
dialog 0x1503 teaches ability 0x2B. `bottles::dead` is Bottles' body
(0x4BC): a scaled model with one part hidden. 28 functions: `family`
24, `dead` 4.

## 2. Contract (ids C)

The family keeps its dialog-shot phase in the ids word's nine bits
(`kind_value`, as 5c-5's cheato and King Jingaling). 0x43C's data block
0 is `WandererBlock` (T1: the route state, the sound timer at +0xC); its
local block is main's `Motion` (T2: the 0x20 block `move_actor` takes;
the walking speed, local word 3 at +0x24, is `Motion::speed`). Block 1 of each kind is
the expression (`Actor::expression`, `_suexpression_entrypoint_20`).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chbottlesfamily_entrypoint_0`, `chbottlesfamily_entrypoint_1`, `chbottlesfamily_entrypoint_2`, `chbottlesdead_entrypoint_0` | – | – | descriptors: 0x43B (update C3, first update C2, message C11, on remove C12), 0x43C (C5, C4, C6), 0x43D (C10, C9, C11, C12); alternative update the standard path step, draw the standard draw | – | registry rows | – |
| C2 | `func_80800024_chbottlesfamily` (0x43B first update) | scale, `kind_latch` | `set_scale(scale / 3)`; latch := true; `ending_cutscene_runs` → `play_animation(5)` (the call passes the actor, unread [D]) | – | – | – | – |
| C3 | `func_80800080_chbottlesfamily` (0x43B update) | – | `keep_out_of_sphere(position, scale × 50, scale × 50, 10)`; `play_one_shot_at_any(row, marks)`; `update_expression(own, None)` (block 1 from `Actor::expression`); state 1 → C15(talk_43b) | – | – | – | – |
| C4 | `func_80800124_chbottlesfamily` (0x43C first update) | block, timer | `route.reset()` (`SteerResult::reset`; the C's further arguments unread [D]); sound timer := `next_float_in(2.5, 5)`; timer := `next_float_in(5, 10)` (**two draws**); ending → `play_animation(5)` | – | – | – | – |
| C5 | `func_808001B0_chbottlesfamily` (0x43C update) | block, timer, target yaw, speed | deflect (as C3); expression. **1** C8; C7 false and `step_timer_or_expire(timer)` → C25. **2** target yaw := `yaw_to_player`; `turn_yaw(0.1, 4, 120)`. **3** `step_timer(sound timer)` → `play_one_shot`, sound timer := `next_float_in(2.5, 5)`; `play_footsteps(None)`; `steer(route, Headings { wanted: yaw, goal: target yaw }, 200, 0x401, None)`; `turn_randomly_unless_blocked(route's block, 7, 0.7, 8, 12)`; `turn_after_step(next node, route's block, 0.1, 4, 120)`; speed := `approach(speed, 200, frame × 300)`; `move_actor(0x1305)`; C7 false and `step_timer_or_expire(timer)` → `play_animation(1)`, timer := `next_float_in(5, 10)`. **4** `play_footsteps(None)`; `turn_yaw(0.1, 4, 120)`; C7 false and `facing_target(10)` → `play_animation(3)`. **5** C8 | – | states of T5 | – | – |
| C6 | `func_8080046C_chbottlesfamily` (0x43C message) | – | `ACTIVATED` → C11 (called with the actor only: the message and argument registers still hold 0x95 and the argument [D]), `acquire_route`, → 1; others → C11's result [D as before] | – | – | – | – |
| C7 | `func_808004B4_chbottlesfamily` (talk, 0x43C) | Content T4 | flag 0x3B → false; T4's first dialog := flag 0x1A5 ? 0x1539 : 0x1501; → C15(T4's record) | `int` without `return` on this path: the assembly leaves C17's result in v0 (checked) → its result | – | – | – |
| C25 | `func_80800520_chbottlesfamily` (turn around) | target yaw, state, timer, speed | target yaw := yaw; `steer(route, Headings { wanted: yaw, goal: yaw + 180 }, 200, 0x401, None)` false → `play_animation(3)`, else 4; timer := `next_float_in(5, 10)`; speed := 0 | K&R | – | – | – |
| C8 | `func_808005D0_chbottlesfamily` (idle sound) | – | `play_one_shot` at 0.08 (audioquick 3) | – | – | – | – |
| C9 | `func_80800600_chbottlesfamily` (0x43D first update) | – | ending → `play_animation(5)` | `s32` without `return` | – | – | – |
| C10 | `func_80800630_chbottlesfamily` (0x43D update) | `loop_sound` (+0x5F) | deflect (as C3); expression; state 1 → C15(talk_43d); `first_passed(marks)` → source := `loop_sound` or a new one (`KitScripts::new_one_shot`), `run_sound_script(source, position, row)` (`SoundSources::run_script`); `play_one_shot_at_any(row, marks)` | – | – | – | – |
| C11 | `func_80800720_chbottlesfamily` (message, all three) | – | `DIALOG_ENDED` → C13(halves). `DIALOG_STEP` → C14(halves). `DIALOG_AIM_YOURSELF` → C17. `DIALOG_FRAME_SHOT` → C18(low, high unsigned). `ACTIVATED` → `acquire_expression(1, C16 as i16)`, `set_look_limits(60, 20)`, `set_range(1000)`. `PRE_DRAW` → `set_part_selector(3, kind_latch)`, `standard_pre_draw`. Others 0; handled 1 | K&R | – | – | – |
| C12 | `func_8080086C_chbottlesfamily` (on remove) | – | `release_expression(1)` | – | – | – | – |
| C13 | `func_8080088C_chbottlesfamily` (dialog ended) | phase | 0x1503 → C19, `main_player_learn_ability(0x2B)`, `start_track_if_free(0xE)`. 0x1501 → C19, `start_cutscene(0x142, 0x66)`. Others → phase ≠ 0 → C19. Then 0x43C → `chance(0.5)` (**one draw**) → C25; else `start_animation(1)`, timer := `next_float_in(5, 10)` × 0.5. Others → `start_animation(1)` | K&R | – | – | – |
| C14 | `func_8080099C_chbottlesfamily` (dialog step) | – | dialog 0x1501 or 0x1539, step 1 and not `dialog_side_bit()` → C21(4, 0x2020) | `s32` without `return` | – | – | – |
| C15 | `func_808009F0_chbottlesfamily` (talk on approach) | phase | r := `approach(position, record)`; r some and ≠ 0x1208 → C20(3, 0); → r some | K&R | – | – | – |
| C16 | `func_80800A44_chbottlesfamily` (expression model) | – | `actor_id()` 0x43C → 0xB0; 0x43D → 0xB1; others → 0xAF | the id read from the ids word [D: as 5c-2's C27] | – | – | – |
| C17 | `func_80800A84_chbottlesfamily` (frame the dialog camera) | – | 0x43D → `set_shot_scaled(framing 2, scale)`, `set_shot_direction(rotation)`; 0x43C → `set_shot_scaled(framing 1, scale)`, `set_shot_direction((0, yaw_to_player, 0))`; 0x43B → `set_shot_scaled(framing 0, scale × 3)`, `set_shot_direction(rotation)`; then `set_shot_position(position)` | other ids: only the position | – | – | – |
| C18 | `func_80800B64_chbottlesfamily` | phase | 5c-5's F-S5 (frame with 2, 1 unless framed) | K&R `int` | – | – | – |
| C19 | `func_80800BC0_chbottlesfamily` | phase | 5c-5's F-S1 (the leave call with an unread second argument [D]) | – | – | – | – |
| C20 | `func_80800C08_chbottlesfamily` (focus) | phase | phase 0 → `main_enter_pod(own, 0x18, 0)` (fourth argument unread [D]); 0, 1 → `main_set_pod_camera_kind(DIALOG)`, phase := 2, C17, `place_at_player`; 0..2 → `main_set_dialog_shot(shot, variant)`. No arm for 3 | the setters' order: scaled, direction, position (jolly: scaled, position, direction) | – | – | – |
| C21 | `func_80800CA4_chbottlesfamily` | phase | 5c-5's F-S3 without speaker, no arm for 3 | – | – | – | – |
| C22 | `func_80800000_chbottlesdead` (first update) | scale | `set_scale(scale × 0.15)` | – | – | – | – |
| C23 | `func_80800034_chbottlesdead` (update) | – | `push_main_player_out_of_actor_sphere` (called without the actor: the register still holds it [D]) | – | – | – | – |
| C24 | `func_80800054_chbottlesdead` (draw) | – | `set_part_selector(3, 0)`; `set_standard_draw` | `s32` without `return` | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random: C4 (two
`next_float_in`), C5 (one per refill; state 3 also through main's
`turn_randomly_unless_blocked`: a `chance` on the frames its frame test
picks, then a `next_unit` when it passes), C25 (one), C13 (one
`chance`, then one `next_float_in` on the second arm).

### 2.1 Main items of the calls (plan check 5c-3, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the existing world-trait method's name, or a name main's services traits already use with the same parameters, or the port item's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item. The pod and dialog-camera calls are made in the merged shot wrappers (C18, C19, C21), in the family's own focus C20 (P1-04, Q-5c3-9 (a)) and in its framing C17: they are 5c-5's `DialogShotServices` methods (`PC_5c-5.md` §8), which `BottlesFamilyServices` extends.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800F15F8` | `bt_core::math::scalar::approach` | no world | direct |
| `func_800EFA4C` | `bt_core::math::vec3::set` | no world | direct |
| `func_80100094` | `bt_game_core::actors::framework::array::Actor::local_data` | method of `Actor` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| `func_80102FDC` | `bt_game_core::actors::framework::body::Actor::set_scale` | method of `Actor` | direct (through `ActorWorld`) |
| `_subaddierouteDll_entrypoint_3` | `bt_game_core::actors::framework::kit::route::SteerResult::reset` | method of `SteerResult` | direct (a method of the kind's `SteerResult`) |
| `func_8010CD28` | `bt_game_core::actors::framework::player_sense::yaw_to_player` | no world | direct (through `ActorWorld`) |
| `func_80102CF4` | `bt_game_core::actors::framework::rotation::Actor::facing_target` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80102BF8` | `bt_game_core::actors::framework::rotation::Actor::turn_yaw` | method of `Actor` | direct (through `ActorWorld`) |
| `func_800FC6B0` | `bt_audio::music::tracks::Music::start_track_if_free` | method of `Music` | services: `MusicWorld::start_track_if_free(&mut self, track: i32)` |
| `func_80105230` | `bt_audio::sfx::footsteps::play_footsteps` | no world | services: `play_footsteps(&mut self, actor: ActorIndex)` (the name of 5d's `LunchServices`; `bt_audio::sfx::footsteps::play_footsteps` over the actor's footstep data) |
| `func_800C4350` | `bt_audio::sfx::script::SoundSources::run_script` | method of `SoundSources` | services: `SoundWorld::run_sound_script( &mut self, source: Option<SourceId>, position: Option<&Vec3>, script: Option<SoundScriptRef>, ) -> Option<SourceId>` |
| `func_800DC298` | `bt_core::math::rng::Rng::chance` | method of `Rng` | services: `chance(&mut self, probability: f32) -> bool` (as main's `Area51GateServices`, `BeehiveServices`, `BillDrillServices`) |
| `func_800DC178` | `bt_core::math::rng::Rng::next_float_in` | method of `Rng` | services: `next_float_in(&mut self, low: f32, high: f32) -> f32` (as main's `BatteryServices`, `BreakServices`, `FireTorchServices`) |
| `func_800D8FF8` | `bt_core::time::FrameTime::delta` | method of `FrameTime` | services: `DialogCameraWorld::frame_delta(&mut self) -> f32`; `EngineWorld::frame_time(&self) -> &FrameTime` |
| `func_800D90A4` | `bt_core::time::FrameTime::step_timer_or_expire` | method of `FrameTime` | services: `step_timer_or_expire(&mut self, timer: &mut f32) -> bool` (as main's `BillDrillServices`, `CrashMatServices`, `FogServices`) |
| `func_800D9078` | `bt_core::time::FrameTime::step_timer` | method of `FrameTime` | services: `step_timer(&mut self, timer: &mut f32) -> bool` (the port item's name over `EngineWorld::frame_time`; not `StateMachineWorld::step_timer`, the player's) |
| `func_80101E4C` | `bt_game_core::actors::framework::animation::playback::first_passed` | `AnimationWorld` | services: `first_passed(&mut self, actor: ActorIndex, times: &[f32]) -> Option<usize>` (as main's `BeehiveServices`, `PickupKindsServices`) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as main's `BatteryServices`, `BeehiveServices`, `CannonServices`) |
| `func_80101FDC` | `bt_game_core::actors::framework::animation::playback::start_animation` | `AnimationWorld + EngineWorld` | services: `start_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as main's `BillDrillServices`, `BubbleElevatorServices`, `CratesServices`) |
| `_suexpression_entrypoint_7` | `bt_game_core::actors::framework::expression::Actor::acquire_expression` | method of `Actor` | services: `acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16, yaw_limit: f32, pitch_limit: f32)` with `_12` (5a `jinjo`'s method, D-W5-52: the block is the handle table's); `set_range` (`_17`) on the block the services hand back, or one more method |
| `_suexpression_entrypoint_20` | `bt_game_core::actors::framework::expression::Actor::expression` | method of `Actor` | services `has_expression(&mut self, actor: ActorIndex) -> bool` (D-W5-52: the block is the handle table's) |
| `_suexpression_entrypoint_8` | `bt_game_core::actors::framework::expression::Actor::release_expression` | method of `Actor` | services: `release_expression(&mut self, actor: ActorIndex, slot: usize)` (5a `jinjo`, D-W5-52) |
| `_suexpression_entrypoint_12` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_limits` | method of `ExpressionBlock` | with `_7` (above); alone: services `set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32)` (5a `jinjo`) |
| `_suexpression_entrypoint_17` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_range` | method of `ExpressionBlock` | services `set_expression_range(&mut self, actor: ActorIndex, range: u32)` (D-W5-52, as `set_expression_limits`) |
| `_suexpression_entrypoint_10` | `bt_game_core::actors::framework::expression::update_expression` | `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` | services: `update_expression(&mut self, actor: ActorIndex, target: Option<&Vec3>)` (as main's `JinjoServices`) |
| `_subaddieaudioquick_entrypoint_1` | `bt_game_core::actors::framework::kit::audio::KitScripts::new_one_shot` | method of `KitScripts` | services: `new_one_shot` (the port item's name) |
| `_subaddieaudioquick_entrypoint_4` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at_any` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at_any( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, times: &[f32], ) -> bool` (as main's `FootwearServices`) |
| `_subaddieaudioquick_entrypoint_3` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, time: f32, ) -> bool` (as main's `BatteryServices`, `FootwearServices`) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc)` (as main's `Area51GateServices`, `DumbwaiterServices`, `WallCrusherServices`) |
| `_subaddierouteDll_entrypoint_1` | `bt_game_core::actors::framework::kit::route::acquire_route` | `ActorWorld + SpatialWorld` | services: `acquire_route(&mut self, actor: ActorIndex)` (as main's `BatteryServices`, `BeehiveServices`, `RouteServices`) |
| `_subaddierouteDll_entrypoint_7` | `bt_game_core::actors::framework::kit::route::steer` | `SteerWorld` | services: `steer( &mut self, actor: ActorIndex, result: &mut SteerResult, headings: Headings, distance: f32, options: SteerOptions, anchor: Option<&Vec3>, ) -> bool` (as main's `BatteryServices`, `BeehiveServices`, `RouteServices`) |
| `_subaddierouteDll_entrypoint_5` | `bt_game_core::actors::framework::kit::route::turn_after_step` | `ActorWorld + EngineWorld` | services: `turn_after_step( &mut self, actor: ActorIndex, obstacle: &ShortVec3, block: SteerBlock, limit: f32, speed: f32, acceleration: f32, )` (as main's `BatteryServices`, `BeehiveServices`, `RouteServices`) |
| `_subaddierouteDll_entrypoint_6` | `bt_game_core::actors::framework::kit::route::turn_randomly_unless_blocked` | `ActorWorld + EngineWorld` | services: `turn_randomly_unless_blocked( &mut self, actor: ActorIndex, block: SteerBlock, mask: u32, chance: f32, min_offset: i32, max_offset: i32, ) -> bool` (as main's `BatteryServices`, `RouteServices`) |
| `_subaddiedialog_entrypoint_7` | `bt_game_core::actors::framework::kit::talk::approach` | `ApproachWorld` | services: `approach(&mut self, actor: ActorIndex, point: &Vec3, dialog: &ApproachDialog) -> Option<u32>` (as main's `LobbyDoorServices`, `TempleDoorsServices`) |
| `func_80101870` | `bt_game_core::actors::framework::model_draw::set_standard_draw` | `DrawWorld + ManagerWorld` | services: `standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList)` (as main's `CannonServices`, `DumbwaiterServices`, `MovePadsServices`) |
| `func_801015D0` | `bt_game_core::actors::framework::model_draw::standard_pre_draw` | `DrawWorld` | services: `standard_pre_draw` (the port item's name) |
| `func_8009032C` | `bt_game_core::actors::player::api::main_player::main_player_learn_ability` | `PartyWorld + BySlotServices` | services: `PlayerWorld::main_player_learn_ability(&mut self, ability: AbilityId)` |
| `_capod_entrypoint_2` | `bt_game_core::subsystems::camera::pod::main_enter_pod` | `PodWorld` | `DialogShotServices::main_enter_pod` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_3` | `bt_game_core::subsystems::camera::pod::main_leave_pod` | `PodWorld` | `DialogShotServices::main_leave_pod` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_7` | `bt_game_core::subsystems::camera::pod::main_set_dialog_shot` | `PodWorld` | `DialogShotServices::main_set_dialog_shot` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_8` | `bt_game_core::subsystems::camera::pod::main_set_pod_camera_kind` | `PodWorld` | `DialogShotServices::main_set_pod_camera_kind` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_6` | `bt_game_core::subsystems::camera::pod::main_start_node_camera` | `PodWorld` | `DialogShotServices::main_start_node_camera` (PC_5c-5 §8; the unit's services trait extends it) |
| `_glcutDll_entrypoint_20` | `bt_game_core::subsystems::cutscene::director::ending_cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| `_glcutDll_entrypoint_6` | `bt_game_core::subsystems::cutscene::director::start_cutscene` | `DirectorBounds` | services: `CutsceneWorld::start_cutscene(&mut self, cutscene_map: crate::world::manager::MapId, cutscene: i32)` |
| `func_800C07F4` | `bt_game_core::subsystems::dialog::Conversation::side_bit` | method of `Conversation` | services: `DialogWorld::dialog_side_bit(&mut self) -> bool` |
| `_gcdialogcamera_entrypoint_0` | `bt_game_core::subsystems::dialog::camera::ShotCode::dialog_camera_takes` | method of `ShotCode` | `DialogShotServices::dialog_camera_takes` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_8` | `bt_game_core::subsystems::dialog::camera::place_at_player` | `DialogCameraBounds` | `DialogShotServices::place_at_player` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_5` | `bt_game_core::subsystems::dialog::camera::set_shot_direction` | `DialogCameraBounds` | `DialogShotServices::set_shot_direction` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_4` | `bt_game_core::subsystems::dialog::camera::set_shot_position` | `DialogCameraBounds` | `DialogShotServices::set_shot_position` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | `DialogShotServices::set_shot_scaled` (PC_5c-5 §8; the unit's services trait extends it) |
| `_sudeflect_entrypoint_0` | `bt_game_core::subsystems::physics::deflect::keep_out_of_sphere` | `DeflectWorld` | services: `keep_out_of_sphere` (the port item's name; D-W5-18's `DeflectWorld`) |
| `func_8010C964` | `bt_game_core::subsystems::physics::push_out::push_main_player_out_of_actor_sphere` | `PhysicsEnv` | services: `push_main_player_out_of_actor_sphere` (the port item's name) |
| `func_8010B990` | `bt_game_core::subsystems::physics::steps::move_actor` | `StepsEnv` | services: `move_actor( &mut self, actor: ActorIndex, motion: &mut Motion, steps: MoveSteps, ) -> MoveResult` (as main's `GlowboServices`, `LaundryServices`, `TaxiServices`) |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800DF744` | `bt_render::model::settings::DrawSettings::set_part_selector` | method of `DrawSettings` | services: `ModelRenderWorld::set_part_selector(&mut self, part: i32, value: i32)` |


## 3. State (ids T)

T4 `BottlesFamilyState { talk_43c: ApproachDialog }` in `Content::npc`:
0x43C's approach record, whose first dialog C7 writes (K6; initial
value the ROM's).

## 4. Types (ids T)

Declared in `workers/p5/g5c3/src/npc/bottles.rs`: T1 `WandererBlock`,
T2 main's `Motion` (was `WandererLocal`; `impl KindState for Motion`
is not on main: the first lander adds it, D-W5-60/-78), T3 `BottlesFamilyData` (the two other
records, three framings, sounds and marks by symbol), T4 (§3), T5
`states` (IDLE 1, FACE_PLAYER 2, WANDER 3, TURN 4, CREDITS 5),
`FAMILY_SHOT` (owner 0x18).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1..F3 | `chbottlesfamily_entrypoint_0`, `chbottlesfamily_entrypoint_1`, `chbottlesfamily_entrypoint_2` | `family::kind_43b_info`, `kind_43c_info`, `kind_43d_info` | ported | C1 | fixed |
| F4 | `func_80800024_chbottlesfamily` | `family::first_update_43b` | ported | C2 | fixed |
| F5 | `func_80800080_chbottlesfamily` | `family::update_43b` | ported | C3 | fixed |
| F6 | `func_80800124_chbottlesfamily` | `family::first_update_43c` | ported | C4 | fixed |
| F7 | `func_808001B0_chbottlesfamily` | `family::update_43c` | ported | C5 | fixed |
| F8 | `func_8080046C_chbottlesfamily` | `family::on_message_43c` | ported | C6 | fixed |
| F9 | `func_808004B4_chbottlesfamily` | `family::talk_43c -> bool` | ported | C7 | fixed |
| F10 | `func_80800520_chbottlesfamily` | `family::turn_around` | ported | C25 | fixed |
| F11 | `func_808005D0_chbottlesfamily` | `family::idle_sound` | ported | C8 | fixed |
| F12 | `func_80800600_chbottlesfamily` | `family::first_update_43d` | ported | C9 | fixed |
| F13 | `func_80800630_chbottlesfamily` | `family::update_43d` | ported | C10 | fixed |
| F14 | `func_80800720_chbottlesfamily` | `family::on_message` | ported | C11 | fixed |
| F15 | `func_8080086C_chbottlesfamily` | `family::on_remove` | ported | C12 | fixed |
| F16 | `func_8080088C_chbottlesfamily` | `family::dialog_ended` | ported | C13 | fixed |
| F17 | `func_8080099C_chbottlesfamily` | `family::dialog_step` | ported | C14 | fixed |
| F18 | `func_808009F0_chbottlesfamily` | `family::talk_on_approach -> bool` | ported | C15 | fixed |
| F19 | `func_80800A44_chbottlesfamily` | `family::expression_model -> i16` | ported | C16 | preferred |
| F20 | `func_80800A84_chbottlesfamily` | `family::frame_dialog_camera` | ported | C17 | fixed |
| F21 | `func_80800B64_chbottlesfamily` | `family::answer_dialog_shot` → `dialog_shot::answer_dialog_shot` | merged | C18 | fixed |
| F22 | `func_80800BC0_chbottlesfamily` | `family::end_shot` → `dialog_shot::end_shot` | merged | C19 | fixed |
| F23 | `func_80800C08_chbottlesfamily` | `family::frame_for_dialog` (own; Q-5c3-9) | ported | C20 | fixed |
| F24 | `func_80800CA4_chbottlesfamily` | `family::start_node_shot` → `dialog_shot::start_node_shot(…, None)` | merged | C21 | fixed |
| F25 | `func_80800000_chbottlesdead` | `dead::first_update` | ported | C22 | fixed |
| F26 | `func_80800034_chbottlesdead` | `dead::update` | ported | C23 | fixed |
| F27 | `func_80800054_chbottlesdead` | `dead::draw` | ported | C24 | fixed |
| F28 | `chbottlesdead_entrypoint_0` | `dead::dead_info` | ported | C1 | fixed |

28 originals, 28 entries. The wrappers F21, F22, F24 read the phase
from `kind_value`, call the shared helper and write it back (K5).

## 6. The cut

`bottles.rs` declares `family` and `dead` only (`bottles` has no TU:
placement rule, D-W5-76/-88); `bottles/family.rs` holds the three
kinds, T1..T5 and `FAMILY_SHOT`, `bottles/dead.rs` the body (the
mapping's two targets); `BottlesFamilyData` and T4 in `Content::npc`
(the field `bottles_family`). 600 lines of
C.

## 7. Idioms

- Hooks of one kind carry its actor id as a suffix (kept, P2-22: the
  author may name the kinds); the three kinds share C11 and C12.
- C6 forwards to C11 with the message and the argument (the C relies on
  the registers; ported explicitly, [D]).

## 8. Names (ids N)

N1 flags 0x3B (main's public `map_exits::TOWER_OF_TRAGEDY_FINISHED`,
gameflags.h's `PROGRESS_FINISHED_TOWER_OF_TRAGEDY`: imported, T8),
0x1A5 (`JV_FAMILY_SECOND_VISIT`) (kept, the author may rename: P2-22). N2 dialogs
0x1501, 0x1503, 0x1539, 0x1208 (other form). N3 map 0x142
(`JV_JINJO_VILLAGE`), cutscene 0x66, ability 0x2B (4c). N4 expression
models 0xAF..0xB1.

## 9. For the specification and the adapter

- C7: the specification fixes the result from the assembly (C17's
  result), not from the C text.
- C20's setter order differs from 5c-5's F-S2; the dialog camera's
  three fields are independent (no stop between), so the order is not
  observable; kept as the C in the own copy.

## 10. Considered and rejected

- Merging C20 into F-S2 with the framing passed in: the scale (× 3 for
  0x43B) and the direction (towards the player for 0x43C) differ from
  F-S2's actor scale and rotation; P1-04 keeps the copy (Q-5c3-9 (a)).
- One update for 0x43B and 0x43D: they differ in the talk record and
  0x43D's loop sound.

## 11. Open questions

- **Q-5c3-9** (against 5c-5's F-S2): the family's focus (C20) frames
  with its own scale and direction. (a) keep the family's own copy
  (recommended; one original); (b) F-S2 gains `scale: f32` and
  `direction: &Vec3` (every caller passes the actor's).
  **Answered (2026-12-12, P1-04):** (a): the family keeps its own copy of
  the focus (C20, F23); the other shot helpers merge into 5c-5's.
- Q-5c3-2 (names): the three kinds and the flags of N1.
  **Answered (2026-12-12, P2-22):** the provisional names are kept; the
  author renames at will.
- `func_800C07F4` (C14) has no name in 4b g4's plan rows found; provisional
  `dialog_closing()` (§0.6).

## 12. Checks

- [x] 28 functions, 28 entries
- [x] random draws named (C4, C5, C25, C13)
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/bottles.rs`); `cargo check` passes
