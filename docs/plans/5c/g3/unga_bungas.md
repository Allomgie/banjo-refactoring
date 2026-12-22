# Plan: `actors::npc::unga_bungas`, `actors::npc::unga_bungas::door_guard` (from `ch/nastycavemen.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-3 (2026-12-22):** checked against main (`PC_5c-3.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 18 of 18). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. Renamed in the rows to main's names: `slot_of_transformation` (was `slot_of`), `main_player_use_held_item` (was `func_800900D0`/`take_item`), `main_player_send_interrupt` (was `main_player_interrupt`), `main_player_transformation`, `stands_still`, `on_floor_or_flag_26`, `surface_kind` (were `func_800F651C`, `func_800F72DC`, `func_800F56AC`), `main_enter_pod_with_node_camera` (was `start_node_camera(own, None, …)`), `main_release_pod` (was `release_pod_camera`), `start_dialog` (was `say`), `follow_path` (the path step), `signed_angle_difference` (was `angle_diff`), `BoneOverrideList::add`, `main_player_push_out_of_cylinder` (was `set_talk_cylinder`), `floor_flags`, `vec3::short_to_float` of `NodeProp::position` and `NodeParameter::high` (were `prop_position`, `prop_yaw`), `set_standard_draw`, `keep_out_of_cylinder` (was `deflect_projectiles`), `CurvePoint::evaluate`, `main_player_movement_class`, `talk_latched` (behaviour bit 30; bit 29 is main's `kind_behaviour_bit_29`, D-W5-87). Hooks and services follow rules 19/19a and D-W5-52 (the erratum above); game flags take gameflags.h's names where it has one (T8, 5-0 §4.3): 0x5A is `PHYSICAL_MT_GOLD_RELIC_RETURNED` (main's `collectibles::pickups` has it as a private constant, `PC_5c-3.md` §5). Interrupt 0x97 is a private `InterruptId` constant (main names none; precedent `warp_silo::HOLD_INTERRUPT`). `door_guard` is the file `unga_bungas/door_guard.rs` beside `unga_bungas.rs` (main's form for a mapped child, as `beehive/walking.rs`). The relic 0x1D9 (spawned by C12) moves from main's `collectibles::pickups::THROWN_1D9` to `actor_ids` (T7) in this unit's commit; `pickups` imports it (Q-PC3-3, D-W5-96).

Group 5c-3, unit 2 of 7. Group conventions, flag views, messages and
demand: `oogle_boogles.md` §0.

## 1. Summary

The Unga Bungas (the nasty cavemen). The **sleeper** (kind 0x1DA,
`entrypoint_0`) sleeps in his cave; a player who wakes
him (C6's test) is shouted at and thrown out to a map chosen by the
entrance the player came in by (C4, C5); in the cutscene 0x34 he wakes,
walks off on a path and is gone. Before that he hides the relic (0x1D9)
at node prop 0x1C0 unless flag 0x5A ("relic returned") is set. The
**door guard** (0x1DB, `entrypoint_1`) talks to the player at a door
and steps aside after flag 0x184. 18 functions: `unga_bungas` 13,
`door_guard` 5.

## 2. Contract (ids C)

The sleeper's local block is `SleeperLocal` (T1, the relic's spawn
point); his data block 0 is `SleeperWalk` (T2, four vectors). The door
guard's data block 1 is the expression.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chnastycavemen_entrypoint_0`, `chnastycavemen_entrypoint_1` | – | – | descriptors | – | registry rows | – |
| C2 | `func_8080000C_chnastycavemen` | – | `main_player_has_transformation_in(0x10000)` and `slot_of_transformation(1)` = −1 and `slot_of_transformation(0xB)` = −1 (short-circuit) | – | – | – | – |
| C3 | `func_80800060_chnastycavemen` | – | `held_item()` = 0x1D9 or `item_count(main, 0x1D9)` ≠ 0 | – | – | – | – |
| C4 | `func_808000AC_chnastycavemen` | – | entrance 2 → (0x112, 5); 5 → (0x112, 0xD); 1 and others → (0xC5, 3); the C writes two out-words and returns 1 (O6: the pair; the constant result dropped, its one caller ignores it) | O6 | maps `MT_TREASURE_CHAMBER`, `TDL_TERRYDACTYLAND` (`maps.h`) | – | – |
| C5 | `func_8080010C_chnastycavemen` (throw out) | T3 | C3 → `main_player_use_held_item(0x1D9)`; `main_player_transformation()` 0xA, 0xB → `main_player_send_interrupt(0x97)`; 0x11 → nothing; others → `warp_to(C4(entered_by))`; → true | the unused argument (the actor) dropped [D] | – | – | – |
| C6 | `func_80800194_chnastycavemen` (wakes for) | – | the five queries **in this order**: not `has_transformation_in(p, 0x10000)`, `stands_still(p)`, `is_stable(p)`, `on_floor_or_flag_26(p)`, `surface_kind(p)` = 0x10; then `is_noticeable(p)` and the rest (`&&`, `||` as the C) | the unused first argument dropped | – | – | – |
| C7 | `func_80800268_chnastycavemen` (set state) | state, block 0, `kind_latch` | state unchanged → nothing. **2** cutscene → `main_enter_pod_with_node_camera(own, None, 5, 0x2830)`, else `(own, None, 1, 0x30)`. **4** `play_one_shot`; `start_dialog(0x17EE, 8, position, 0x96)`. **3** `start_dialog(transformation 0xB ? 0x1805 : C3 ? 0x17DB : 0x17DA, 0x6C, …)`. **5** start := position, rotation; walk := start. **6** `kind_latch` := true. Then `play_animation(state)` | K&R | – | – | – |
| C8 | `func_808003FC_chnastycavemen` (walk off) | block 0 | position, rotation := walk; `set_snap_to_floor`; `play_footsteps(None)`; `follow_path`; walk := position, rotation; position, rotation := start; `at_path_end` → C7(6, true), `end_cutscene` | – | – | – | – |
| C9 | `func_808004C4_chnastycavemen` (pose the walking body) | block 0 | state < 5 or the marker has no bone matrices (+0x10) → nothing; overrides := `bone_overrides_of(marker, 6)`; bone 3: translation (walk − position) × 0.1, rotation the three `signed_angle_difference(walk rotation, rotation)` (`BoneOverrideList::add`); bones 0x56 and 0x5A: fixed translations and rotations (code literals) | the overrides `Option` unwrapped: the bone-matrix test makes `None` unreachable (§9) | – | – | – |
| C10 | `func_8080067C_chnastycavemen` (update) | state, behaviour bits 29, 30, latch, position | cutscene := `cutscene_runs(0x34)`; state ≠ 6 → `main_player_push_out_of_cylinder(position, 150, 0, 100)`, `floor_flags(main)` bit 0x08000000 → `offers_item(position, −1, 0x1D9, own)` (result unused). **1** two one-shots at 0.6, 0.05; C6(main) → one-shot, C7(2, false). **2** one-shot at 0.01; stopped → C7(cutscene ? 4 : 3, cutscene). **3** one-shot at any mark; bits 30 and 29 → C5 false → `main_release_pod` (dead: C5 is always true; kept); both bits cleared. **4** one-shot at any; `has_passed(0.0367)` → latch; stopped → C7(5, cutscene). **5** C8. **6** y := −5000. Then C9; shadow: state 5 → `place_shadow(walk position, 1)`, other states but 6 → at the position | `offers_item`'s receiver is the address of the caller's actor variable (as 5c-2's Q-5c2-7): the own marker (P2-28) [D] | – | – | – |
| C11 | `func_80800968_chnastycavemen` (note the entrance) | T3 | e := `map_entrance()`; T3 = 0 or (e ≠ 0 and not in form 0x10000) → T3 := e | the `s16` of 4d's block: `Content::npc` state T3 (P2-05, Q-5c3-4) | – | – | – |
| C12 | `func_808009BC_chnastycavemen` (message) | local, flags | `ACTIVATED`: cutscene := `cutscene_runs(0x34)`; C11; `set_path_speed(440)`; `set_shadow_at_spawn(true)`; no cutscene → flag 0x5A → `mark_marker_for_deletion(own)`; else relic not held → prop := `first_prop_with_id_near(0x1C0, position)`, relic point := `short_to_float(prop.position)` (`NodeProp::position`), `defer_spawn(0x1D9, relic point, prop yaw, 0)` (the yaw is the prop's word +0xC bits 31..23 as a float: `NodeParameter::high`); cutscene → C7(2, cutscene). `SHOT_END` → behaviour bit 29 := true, → 3. `DIALOG_ENDED` → `talk_latched` := true. Others 0; handled 1 | the prop `Option` unwrapped (the prop is placed with the kind) | – | – | – |
| C13 | `func_80800B10_chnastycavemen` (draw) | latch, state | `clear_part_selectors`; parts 5, 6 := 2; 8 := 1; 4 := latch ? 0 : 2; 7 := latch ? 2 : 0; state 5 → `set_frustum_test(false)`; `set_standard_draw` | – | – | – | – |
| C14 | `func_80800BE0_chnastycavemen` (door guard update) | state | `keep_out_of_cylinder(position, scale × 300, 0, scale × 150, 14)`; `update_expression(block 1, own, None)`. **1** `noticeable_player_within_cylinder(position, 400, 400, −200)` and not form 0x10000 → `start_dialog(C3 ? 0x17EF : `main_player_movement_class()` 0xF ? 0x17F0 : 0x17F1, 10, position, 150)`, state 2. **3** speed := `CurvePoint::evaluate(speeds, timer)` × 150 × scale → `set_path_speed`; `set_snap_to_floor`; `follow_path`; `play_footsteps(None)`; yaw := `signed_angle_difference(yaw, 180)`; `at_path_end` → `set_main_player_control_lock(0)`, state 4. **4** within (600, 400, −200) and not form 0x10000 → C3 ? 0x17EF : class 0xF ? 0x17F0 : `talk_button_facing(position, 400, 45, 0)` ? 0x1804 : none; some → say, state 2 | – | – | – | – |
| C15 | `func_80800E68_chnastycavemen` (door guard draw) | – | `draw_with_hook(message pre-draw)` (4a g1 F35 with F34) | – | – | – | – |
| C16 | `func_80800E90_chnastycavemen` (door guard message) | state, yaw | `ACTIVATED`: block 1 read (unused); C11; C2 → state 1; else flag 0x184 → `place_and_orient(1.0)`, yaw := `signed_angle_difference(yaw, 180)`, state 4; else `map_entrance()` = 5 → state 1; `acquire_expression(1, 150)`, `set_look_limits(60, 15)`, `set_range(800)`. `DIALOG_ENDED`: 0x17EF, 0x17F0 → C5; others → `set_main_player_control_lock(2)`, state 3. `PRE_DRAW` → `standard_pre_draw`, `clear_part_selectors`, parts 5, 6, 8 := 2, 4 := 3. Others 0; handled 1 | – | – | – | – |
| C17 | `func_8080103C_chnastycavemen` (door guard on remove) | – | `release_expression(1)` | `s32` without `return` | – | – | – |

Exceptions: **O6** C4 (out-words). No O7. **O9**: none. Random: none.

### 2.1 Main items of the calls (plan check 5c-3, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the existing world-trait method's name, or a name main's services traits already use with the same parameters, or the port item's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item. The sleeper's pod calls (C7, C10) are main's `main_enter_pod_with_node_camera` and `main_release_pod`, not 5c-5's `dialog_shot`.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800F1DCC` | `bt_core::math::angle::signed_angle_difference` | no world | direct |
| `func_800F3780` | `bt_core::math::curve_lookup::CurvePoint::evaluate` | no world (a table and a value) | direct |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | no world | direct |
| `func_800EF334` | `bt_core::math::vec3::scale_assign` | no world | direct |
| `_gspropctrl_entrypoint_11` | `bt_core::math::vec3::short_to_float` | no world | direct |
| `func_800EFB24` | `bt_core::math::vec3::subtract` | no world | direct |
| `func_80100094` | `bt_game_core::actors::framework::array::Actor::local_data` | method of `Actor` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| `func_800FFA88` | `bt_game_core::actors::framework::manager::Framework::mark_marker_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `func_8010C9FC` | `bt_game_core::actors::framework::player_sense::PlayerSense::noticeable_player_within_cylinder` | method of `PlayerSense` | direct (through `ActorWorld`) |
| `func_800E0C20` | `bt_render::model::bone_overrides::BoneOverrideList::add` | method of `BoneOverrideList` | direct (a method of the `BoneOverrideList` that `bone_overrides_of` returns; reached through that services method's handle: services `add_bone_override` where the case cannot hold the list) |
| `func_8010262C` | `ClearBoneMatrixVariant::bone_overrides_of` | ClearBoneMatrixVariant (world trait) | services: `bone_overrides_of(&mut self, marker: MarkerId, capacity: u32) -> Option<BoneOverridesRef>` (as main's `SuperstashServices`) |
| `func_80105230` | `bt_audio::sfx::footsteps::play_footsteps` | no world | services: `play_footsteps(&mut self, actor: ActorIndex)` (the name of 5d's `LunchServices`; `bt_audio::sfx::footsteps::play_footsteps` over the actor's footstep data) |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed(&mut self, actor: ActorIndex, time: f32) -> bool` (as main's `BeehiveServices`, `StatueServices`, `SwitchServices`) |
| `func_80101DDC` | `bt_game_core::actors::framework::animation::playback::is_stopped` | `AnimationWorld` | services: `is_stopped(&mut self, actor: ActorIndex) -> bool` (as main's `StatueServices`, `SwitchServices`, `TntServices`) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as main's `BatteryServices`, `BeehiveServices`, `CannonServices`) |
| `func_80101F24` | `bt_game_core::actors::framework::animation::playback::timer` | `AnimationWorld` | services: `animation_timer(&mut self, actor: ActorIndex) -> f32` (as main's `BatteryServices`, `BeehiveServices`, `CannonServices`) |
| `_suexpression_entrypoint_7` | `bt_game_core::actors::framework::expression::Actor::acquire_expression` | method of `Actor` | services: `acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16, yaw_limit: f32, pitch_limit: f32)` with `_12` (5a `jinjo`'s method, D-W5-52: the block is the handle table's); `set_range` (`_17`) on the block the services hand back, or one more method |
| `_suexpression_entrypoint_8` | `bt_game_core::actors::framework::expression::Actor::release_expression` | method of `Actor` | services: `release_expression(&mut self, actor: ActorIndex, slot: usize)` (5a `jinjo`, D-W5-52) |
| `_suexpression_entrypoint_12` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_limits` | method of `ExpressionBlock` | with `_7` (above); alone: services `set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32)` (5a `jinjo`) |
| `_suexpression_entrypoint_17` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_range` | method of `ExpressionBlock` | services `set_expression_range(&mut self, actor: ActorIndex, range: u32)` (D-W5-52, as `set_expression_limits`) |
| `_suexpression_entrypoint_10` | `bt_game_core::actors::framework::expression::update_expression` | `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` | services: `update_expression(&mut self, actor: ActorIndex, target: Option<&Vec3>)` (as main's `JinjoServices`) |
| `_subaddieaudioquick_entrypoint_4` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at_any` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at_any( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, times: &[f32], ) -> bool` (as main's `FootwearServices`) |
| `_subaddieaudioquick_entrypoint_3` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, time: f32, ) -> bool` (as main's `BatteryServices`, `FootwearServices`) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc)` (as main's `Area51GateServices`, `DumbwaiterServices`, `WallCrusherServices`) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog( &mut self, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16, ) -> u32` (as main's `BatteryDoorServices`, `BubbleElevatorServices`, `JiggyServices`) |
| `_subaddiedialog_entrypoint_5` | `bt_game_core::actors::framework::kit::talk::talk_button_facing` | `ActorWorld + PlayerWorld + PartyWorld + EngineWorld` | services: `talk_button_facing(&mut self, point: &Vec3, range: i32, angle: i32, classes: u32) -> i32` (as main's `ChuffyServices`) |
| `func_80101808` | `bt_game_core::actors::framework::model_draw::draw_with_hook` | `DrawWorld` | services: `draw_with_hook` (the port item's name) |
| `func_80101870` | `bt_game_core::actors::framework::model_draw::set_standard_draw` | `DrawWorld + ManagerWorld` | services: `standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList)` (as main's `CannonServices`, `DumbwaiterServices`, `MovePadsServices`) |
| `func_801015D0` | `bt_game_core::actors::framework::model_draw::standard_pre_draw` | `DrawWorld` | services: `standard_pre_draw` (the port item's name) |
| `_chbadshad_entrypoint_1` | `bt_game_core::actors::framework::shadow::place_shadow` | `ShadowWorld` | services: `place_shadow` (the port item's name) |
| `func_80108A30` | `bt_game_core::actors::framework::spawn::defer_spawn` | `DeferredWorld` | services: `defer_spawn(&mut self, actor_id: ActorId, position: &Vec3, yaw: f32, placement_value: u32)` (as main's `JinjoServices`) |
| `func_800F640C` | `bt_game_core::actors::player::abilities::item_count` | `AbilityActionsWorld` | services: `PlayerWorld::item_count(&mut self, player: PlayerSlot, item: i32) -> i32` (D9) |
| `func_8008FE14` | `bt_game_core::actors::player::api::main_player::held_item` | `PartyWorld + PlayersState + BySlotServices` | services: `PlayerWorld::held_item(&mut self) -> i32` |
| `func_80090178` | `bt_game_core::actors::player::api::main_player::main_player_has_transformation_in` | `PlayersState` | services: `PlayerWorld::main_player_has_transformation_in(&mut self, transformations: TransformationMask) -> bool` |
| `func_8008FF6C` | `bt_game_core::actors::player::api::main_player::main_player_movement_class` | `PartyWorld + LifecycleWorld` | services: `PlayerWorld::main_player_movement_class(&mut self) -> MovementClass` |
| `func_8008FB10` | `bt_game_core::actors::player::api::main_player::main_player_push_out_of_cylinder` | `PartyWorld + PlayerWorld` | services: `PlayerWorld::main_player_push_out_of_cylinder( &mut self, centre: &Vec3, top: f32, bottom: f32, radius: f32, ) -> bool` |
| `func_800904C8` | `bt_game_core::actors::player::api::main_player::main_player_send_interrupt` | `PartyWorld + StateMachineWorld` | services: `PlayerWorld::main_player_send_interrupt(&mut self, interrupt: InterruptId) -> InterruptReply` |
| `func_8008FD48` | `bt_game_core::actors::player::api::main_player::main_player_transformation` | `PlayersState` | services: `PlayerWorld::main_player_transformation(&mut self) -> TransformationId` |
| `func_800900D0` | `bt_game_core::actors::player::api::main_player::main_player_use_held_item` | `PartyWorld + AbilitiesWorld` | services: `PlayerWorld::main_player_use_held_item(&mut self, item: i32)` |
| `func_800902E4` | `bt_game_core::actors::player::api::main_player::offers_item` | `PartyWorld + PlayersState + BySlotServices` | services: `PlayerWorld::offers_item(&mut self, position: &Vec3, radius: f32, item: i32, receiver: MarkerId) -> bool` |
| `func_80090708` | `bt_game_core::actors::player::api::main_player::set_main_player_control_lock` | `PartyWorld + PlayerWorld` | services: `PlayerWorld::set_main_player_control_lock(&mut self, lock: ControlLock)` |
| `func_800F64A4` | `bt_game_core::actors::player::api::queries::has_transformation_in` | `PlayersState` | services: `PlayerWorld::has_transformation_in( &mut self, player: PlayerSlot, transformations: TransformationMask, ) -> bool` |
| `func_800F72DC` | `bt_game_core::actors::player::api::state::on_floor_or_flag_26` | `PlayersState` | services: `PlayerWorld::on_floor_or_flag_26(&mut self, player: PlayerSlot) -> bool` |
| `func_800F651C` | `bt_game_core::actors::player::api::state::stands_still` | `PlayersState` | services: `PlayerWorld::stands_still(&mut self, player: PlayerSlot) -> bool` |
| `func_800F56AC` | `bt_game_core::actors::player::collision::queries::Player::surface_kind` | method of `Player` | services: `medium_of(&mut self, player: PlayerSlot) -> i32` (as main's `ControlZoneServices`) |
| `func_800F55FC` | `bt_game_core::actors::player::collision::queries::PlayerCollision::floor_flags` | method of `PlayerCollision` | services: `floor_flags` (the port item's name) |
| `func_800F6C5C` | `bt_game_core::actors::player::input::conditions::Player::is_stable` | method of `Player` | services: `PlayerWorld::is_stable(&mut self, player: PlayerSlot) -> bool` |
| `func_800F6478` | `bt_game_core::actors::player::lifecycle::queries::is_noticeable` | `PlayersState + PlayerWorld + PlayerCollisionWorld + ManagerWorld` | services: `PlayerWorld::is_noticeable(&mut self, player: PlayerSlot) -> bool` |
| `func_800F54E4` | `bt_game_core::actors::player::party::roster::Players::main` | method of `Players` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `_plsu_entrypoint_1` | `bt_game_core::actors::player::party::roster::Players::slot_of` | method of `Players` | services: `PartyWorld::slot_of_transformation(&mut self, transformation: TransformationId) -> PlayerSlot` |
| `_capod_entrypoint_13` | `bt_game_core::subsystems::camera::pod::main_enter_pod_with_node_camera` | `PodWorld` | services: `main_enter_pod_with_node_camera( &mut self, track: Option<MarkerId>, target: Option<MarkerId>, node: i32, flags: PodFlags, ) -> bool` (as main's `JinjoServices`, `SpellServices`, `WaspStatueServices`) |
| `_capod_entrypoint_14` | `bt_game_core::subsystems::camera::pod::main_release_pod` | `PodWorld` | services: `main_release_pod(&mut self, keep_view: bool) -> i32` (as main's `WashingMachineSwitchServices`) |
| `_glcutDll_entrypoint_19` | `bt_game_core::subsystems::cutscene::director::cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::cutscene_runs(&mut self, cutscene: i32) -> bool` |
| `_glcutDll_entrypoint_17` | `bt_game_core::subsystems::cutscene::director::end_cutscene` | `DirectorBounds` | services: `CutsceneWorld::end_cutscene(&mut self)` |
| `func_80105A5C` | `bt_game_core::subsystems::paths::follower::at_path_end` | `ActorWorld + PathState` | services: `at_path_end` (the port item's name) |
| `func_80105834` | `bt_game_core::subsystems::paths::follower::follow_path` | `PathsEnv` | services: `PathWorld::follow_path(&mut self, actor: ActorIndex)` |
| `func_8010573C` | `bt_game_core::subsystems::paths::follower::place_and_orient` | `ActorWorld + PathState` | services: `place_and_orient` (the port item's name) |
| `func_80105A9C` | `bt_game_core::subsystems::paths::follower::set_path_speed` | `ActorWorld + PathState` | services: `set_path_speed(&mut self, actor: ActorIndex, speed: f32)` (as main's `LightDemonServices`) |
| `func_80105BAC` | `bt_game_core::subsystems::paths::follower::set_snap_to_floor` | `ActorWorld + PathState` | services: `set_snap_to_floor` (the port item's name) |
| `_sudeflect_entrypoint_1` | `bt_game_core::subsystems::physics::deflect::keep_out_of_cylinder` | `DeflectWorld` | services: `keep_out_of_cylinder( &mut self, centre: &Vec3, y_max: f32, y_min: f32, radius: f32, mask: KeepOutMask, ) -> KeepOutMask` (as main's `BobPanelServices`, `SplitUpPadsServices`, `SwappyServices`) |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800EA090` | `bt_game_core::world::manager::WorldManager::map_entrance` | method of `WorldManager` | services: `ManagerWorld::map_entrance(&mut self) -> i16` |
| `_gccubesearch_entrypoint_1` | `bt_game_core::world::spatial::prop_search::first_prop_with_id_near` | `SpatialState + ActorWorld` | services: `GridWorld::first_prop_with_id_near( &mut self, id: i32, position: &bt_core::math::vec3::Vec3, ) -> Option<crate::actors::framework::props::node::NodePropRef>` |
| `_gcgoto_entrypoint_1` | `bt_game_core::world::transit::goto::warp_to` | `GotoServices` | services: `warp_to(&mut self, map: MapId, entrance: i32)` (as main's `BubbleElevatorServices`, `DumbwaiterServices`, `WarpsServices`) |
| `func_800E0AFC` | `bt_render::model::bone_overrides::BoneOverrideList::add` | method of `BoneOverrideList` | services: `rotate_bone(&mut self, overrides: BoneOverridesRef, bone: u8, weight: f32, angles: Vec3)` (as main's `SubmarineServices`, `TrexLargeServices`) |
| `func_800DF3E0` | `bt_render::model::settings::DrawSettings::clear_part_selectors` | method of `DrawSettings` | services: `ModelRenderWorld::clear_part_selectors(&mut self)` |
| `func_800DF440` | `bt_render::model::settings::DrawSettings::set_frustum_test` | method of `DrawSettings` | services: `ModelRenderWorld::set_frustum_test(&mut self, on: bool)` |
| `func_800DF744` | `bt_render::model::settings::DrawSettings::set_part_selector` | method of `DrawSettings` | services: `ModelRenderWorld::set_part_selector(&mut self, part: i32, value: i32)` |


## 3. State (ids T)

T3 `UngaBungaState { entered_by: i16 }` in `Content::npc`: the only
reader and writer of 4d's block at +0x436 (grep of the decomp's C:
`nastycavemen.c` alone); game lifetime. Decided (P2-05, **Q-5c3-4** (a)):
content state by K6's rule for written data outside an actor block.

## 4. Types (ids T)

Declared in `workers/p5/g5c3/src/npc/unga_bungas.rs`: T1
`SleeperLocal`, T2 `SleeperWalk`, T3 (§3), T4 `UngaBungaData` (the
sounds and marks by symbol, the door guard's speed curve), `states`
(ASLEEP 1, WAKING 2, THROWS_OUT 3, CUTSCENE_WAKE 4, WALKS_OFF 5, GONE
6), `door_guard::states` (WATCHING 1, TALKING 2, STEPS_ASIDE 3, ASIDE
4), `RELIC` (the `actor_ids` constant for 0x1D9: this unit moves it there
from `collectibles::pickups::THROWN_1D9`, `pickups` imports it;
Q-PC3-3, D-W5-96).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chnastycavemen_entrypoint_0` | `sleeper_info` | ported | C1 | fixed |
| F2 | `func_8080000C_chnastycavemen` | `alone_in_form -> bool` | ported | C2 | fixed |
| F3 | `func_80800060_chnastycavemen` | `holds_relic -> bool` | ported | C3 | fixed |
| F4 | `func_808000AC_chnastycavemen` | `warp_target(entered_by) -> (MapId, i32)` | ported (O6) | C4 | fixed |
| F5 | `func_8080010C_chnastycavemen` | `throw_out -> bool` | ported | C5 | fixed |
| F6 | `func_80800194_chnastycavemen` | `wakes_for(player) -> bool` | ported | C6 | fixed |
| F7 | `func_80800268_chnastycavemen` | `set_state(state, cutscene)` | ported | C7 | fixed |
| F8 | `func_808003FC_chnastycavemen` | `walk_off` | ported | C8 | fixed |
| F9 | `func_808004C4_chnastycavemen` | `pose_walking_body` | ported | C9 | fixed |
| F10 | `func_8080067C_chnastycavemen` | `update` | ported | C10 | fixed |
| F11 | `func_80800968_chnastycavemen` | `note_entrance` | ported | C11 | fixed |
| F12 | `func_808009BC_chnastycavemen` | `on_message` | ported | C12 | fixed |
| F13 | `func_80800B10_chnastycavemen` | `draw` | ported | C13 | fixed |
| F14 | `chnastycavemen_entrypoint_1` | `door_guard::door_guard_info` | ported | C1 | fixed |
| F15 | `func_80800BE0_chnastycavemen` | `door_guard::update` | ported | C14 | fixed |
| F16 | `func_80800E68_chnastycavemen` | `door_guard::draw` | ported | C15 | fixed |
| F17 | `func_80800E90_chnastycavemen` | `door_guard::on_message` | ported | C16 | fixed |
| F18 | `func_8080103C_chnastycavemen` | `door_guard::on_remove` | ported | C17 | fixed |

18 originals, 18 entries. F2, F3, F5, F11 are used by both kinds (the
door guard calls them through `super`).

## 6. The cut

`unga_bungas.rs` (the sleeper; declares `door_guard`) and
`unga_bungas/door_guard.rs` (the mapping's two targets, main's form as
`beehive/walking.rs`); `UngaBungaData` and T3 in `Content::npc`. 543 lines of C.

## 7. Idioms

- C6: the five queries are bound to locals first, then combined (the
  call order is observable through 4c's player).
- C10 state 3: `if !throw_out(world) { main_release_pod }` kept (§6.6
  spirit: faithful dead branch, preferred over dropping it).
- Behaviour bits 29 and 30 as two private views of the sleeper
  (`shot_ended`, `dialog_ended`) over main's `kind_behaviour_bit_29`
  and `talk_latched` (bit 30) (P1-17, Q-5c3-8; main's names, D-W5-87).

## 8. Names (ids N)

N1 flags 0x5A (T8: gameflags.h's `PHYSICAL_MT_GOLD_RELIC_RETURNED`),
0x184 (`TDL_DOOR_GUARD_ASIDE`; kept, the author may rename: P2-22). N2 states (T). N3 the relic
0x1D9 (actor and item), node prop 0x1C0, cutscene 0x34. N4 the
interrupt 0x97 (`THROWN_OUT`, a private `InterruptId` constant: main
names none; precedent `warp_silo::HOLD_INTERRUPT`). N5 forms 0x10000, 0xA, 0xB, 0x11, movement class 0xF (4c's names).

## 9. For the specification and the adapter

- C9: `bone_overrides_of` returns `None` only without bone matrices,
  which C9 tests first; ported with `expect` and the reason (O3 note).
- C4: the adapter compares the pair with the two out-words.
- T3 lives at 4d's block +0x436; the adapter maps it there.

## 10. Considered and rejected

- Dropping C5's constant result and the dead branch: the C's caller
  tests it; kept as `bool` (always true) so the branch stays visible.
- A separate module for the shared helpers (C2, C3, C5, C11): both
  kinds share the parent module; `super::` suffices.

## 11. Open questions

- **Q-5c3-4** (state owner): the `i16` at 4d's block `D_80127194`
  +0x436 (C5, C11) has no owner in 4d's plans (L8 owns +0x42C, L2
  +0x43C). (a) `Content::npc` state `UngaBungaState` (recommended: the
  only reader and writer); (b) a field of 4d L8's `Warps` (the
  neighbour in the block). Assumed (a).
  **Answered (2026-12-12, P2-05):** (a): `Content::npc` state
  `UngaBungaState`, the `i16` as content state (K6).
- **Q-5c3-8** (L1, with `oogle_boogles`): behaviour bit 29 (C10, C12)
  has no view; placeholder `kind_behaviour_bit_29()` / `set_…` beside
  5-0's bit 30.
  **Answered (2026-12-12, P1-17):** a neutral accessor named by position
  in 4a's flag table, `kind_behaviour_bit_29` with its setter (wave-4
  change: part A's work item); the sleeper's `shot_ended` is its private
  view (§7).
- Names of the 4c player queries `func_800F651C`, `func_800F72DC`,
  `func_800900D0` and the interrupt 0x97: provisional (§0.6 D-items).
- **Q-PC3-3** (plan check 5c-3): the sleeper spawns 0x1D9 (C12); T7 puts
  ids another kind spawns into `actor_ids`, but main has the kind's own
  public `collectibles::pickups::THROWN_1D9`.
  **Answered (provisional, D-W5-96, 2026-12-22):** 0x1D9 moves to
  `actor_ids` (5-0 §4.3) in this unit's commit; `pickups` imports it
  from there (as D-W5-89's `LANDING_END_ACTOR`), `RELIC` is that
  constant.

## 12. Checks

- [x] 18 functions, 18 entries
- [x] random draws: none
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/unga_bungas.rs`); `cargo check` passes
