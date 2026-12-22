# Plan: `actors::npc::bovina`, `actors::npc::bovina::flies` (from `ch/mayafarmer.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-3 (2026-12-22):** checked against main (`PC_5c-3.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 19 of 19). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. Renamed in the rows to main's names: `talk_latched` (behaviour bit 30, was `kind_behaviour_bit`), `start_dialog` (was `say`), `set_dialog_camera` (was `set_dialog_camera_shot`), `dialog_side_bit` (was `func_800C07F4`), `random_territory_point` (was `random_point_in_group`; it returns the point), `next_float_in`/`next_unit` (were `random_f32_in`/`random_f32`), `PlayerSense::position` (was `sensed_player_position`), `keep_out_of_cylinder` (was `deflect_projectiles`), `prop_position_f32` (was `marker_position`), `set_xz_direction_keep_y` and `yaw_between_points` (were `set_velocity_from_yaw`, `yaw_towards_point`), `pitch_between_points`, `Actor::pitch_within` (was `pitch_facing_target`), `of_marker` (was `actor_of_marker`), `is_point_in_sphere` (was `point_within`), `territory_volume` (was `territory_node`), `territory_volume_at` (was `territory_point_at`), `vec3::set_direction` (was `func_800EEC30`), `body::in_territory` (was `func_80102EC8`), messages `DIALOG_AIM_YOURSELF`. Hooks and services follow rules 19/19a and D-W5-52 (the erratum above); game flags take gameflags.h's names where it has one (T8, 5-0 §4.3): 0x4D is `FTT_MT_BOVINA` (N1). C2..C4 wrap 5c-5's `actors::npc::jolly_roger::dialog_shot` (D-W5-80) with its §8 API (`PC_5c-5.md`): F-S3 with `speaker`. `flies` is the file `bovina/flies.rs` beside `bovina.rs` (main's form for a mapped child, as `beehive/walking.rs`). The fly 0x2F8 (spawned by C7) is an `actor_ids` constant (T7, 5-0 §4.3; as 5c-2).

Group 5c-3, unit 6 of 7. Group conventions, flag views, messages and
demand: `oogle_boogles.md` §0.

## 1. Summary

Bovina (Mayahem Temple) asks Banjo-Kazooie (form 1) to shoot the flies
(0x2F8) that bother her cow; she spawns up to eight of them in a
territory group, each shot fly reports to her, and when none is left
she thanks the player and jiggy 4 appears (flag 0x4D marks the first
talk). The flies wander between territory points above a floor height
and fall when shot. 19 functions: `bovina` 10, `flies` 9.

## 2. Contract (ids C)

Bovina keeps her dialog-shot phase in `kind_value` (ids 8..0) and the
number of flies left in `placement_value()` (behaviour bits 15..7). A
fly's local block is `FlyLocal` (T3: target point, speed, velocity at
+0x28); its timer (+0x58) is the floor height; its territory keys are
`territory_group()` (bits 31..25) and `territory_volume()` (bits 9..4),
both stored plus one; `partner` is Bovina.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chmayafarmer_entrypoint_0`, `chmayafarmer_entrypoint_1` | – | – | descriptors: Bovina (update C9, on remove C8, first update C10, message C7); fly (update C12, alternative update the path step, first update C13, message C11, the standard `func_80108ED0` slot) | – | registry rows | – |
| C2 | `func_80800000_chmayafarmer` (focus) | phase | 5c-5's F-S2: owner 8, framing, scale, position, rotation; no arm for 3 | – | – | – | – |
| C3 | `func_808000B0_chmayafarmer` (node shot) | phase | 5c-5's F-S3 **with a speaker** (the fourth argument, a marker; `speaker: Option<MarkerId>`, P1-04); `main_enter_pod(own, 8, flags)`; no arm for 3 | – | – | – | – |
| C4 | `func_80800138_chmayafarmer` (end the shot) | phase | 5c-5's F-S1 (leave call with an unread second argument [D]) | `int` without `return` | – | – | – |
| C5 | `func_80800180_chmayafarmer` (say) | `talk_latched` | `start_dialog(own, dialog, options \| 4, position, 0x2A)`; behaviour bit 30 := true | – | – | – | – |
| C6 | `func_808001CC_chmayafarmer` (set state) | state, timer | `play_animation(state)` (called without arguments: the registers still hold the actor and the state [D]); the state is now 4 → `start_track(0x10)`, C5(0xF07, 0xB), timer := 0 | K&R; callers pass a state the declaration lacks [D] | – | – | – |
| C7 | `func_80800228_chmayafarmer` (message) | flags, count, Content T2 | `ACTIVATED` → `acquire_expression(1, 0x2A)`, `set_look_limits(80, 30)`, `defer_message(actor, 0)`. `FLY_NEAR` → state 1 → C6(3). `DIALOG_ENDED` → bit 30 := false; 0xF07 → `set_dialog_camera(100, 0)`, C3(4, 0x2010, own), `spawn_collectible(jiggy 4, None, 1, None)`; 0xF06 → C4. `DIALOG_STEP` 0xF06 and not `dialog_side_bit()` → set flag 5. `SHOT_END` 0xF → C2(2, 1), 4; 4 → C4, 4; others 3. `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`. `SHOT` (a fly's, forwarded) → count −= 1; ≤ 0 → C6(4). `AFTER_LOOP` → group := `territory_group_at(T2)`; count ≥ 9 → 8; count times: T2 := `random_territory_point(group)`, `spawn_at_point(0x2F8, T2, truncate_to_i32(next_float_in(0, 360)))` (**one draw** each; §6.1 stop point), its partner := own marker (re-read [O8]). Others 0; handled 1 | the count as `placement_value()` / `set_placement_value` | – | – | – |
| C8 | `func_80800520_chmayafarmer` (on remove) | – | `release_expression(1)` | – | – | – | – |
| C9 | `func_80800540_chmayafarmer` (update) | visible, flags, state, target yaw, timer | `PlayerSense::position`: not `kind_latch_2` and y < 2000 → `visible` := false, return. `visible` := true; expression update; `keep_out_of_cylinder(position, 140, 0, 110, 14)`. Not bit 30 and `main_player_has_transformation_in(1)` and not `is_spawned(jiggy 4)` → `can_talk_face_to_face(position, yaw as i32, 350, 70, 6)` and not `replace_progress_flag(0x4D, true)` → C2(2, 0), C5(0xF06, 11); else `talk_button_face_to_face(…)` → C5(0xF08, 11). **1** count ≤ 0 → C6(4); return. **3** target yaw × 0.9; `has_passed(0.06)` or `(0.8)` → one-shot; `has_passed(0.999)` → `set_look_limits(80, 30)`; count ≤ 0 → C6(4), return; C6(1). **4** timer += 1; > 120 → C6(5); `has_passed(0.75)` → one-shot. **5** the same one-shot | the yaw truncated to `i32` for d3/d6 (§6.1 stop point) | – | – | – |
| C10 | `func_8080085C_chmayafarmer` (first update) | scale, count, flag 19 | scale := 0.375; jiggy 4 collected → count 0, C6(5); ending → count 0, C6(5), `kind_latch_2` := true | – | – | – | – |
| C11 | `func_808008F8_chmayafarmer` (fly message) | local velocity, state | `SHOT` → hit := `prop_position_f32(hitter)`; `set_xz_direction_keep_y(velocity, yaw_between_points(hit, position), 25)`; one-shot; `play_animation(3)`; collidable off; `send_to_marker(partner, SHOT, hitter)`; 1. Others 0 | – | – | – | – |
| C12 | `func_808009A0_chmayafarmer` (fly update) | visible, state, position, timer | `PlayerSense::position` y < 2000 → states 1, 2 → C18; `visible` := false. Else `visible` := true; Bovina := `of_marker(partner)`; within 500 of her (`is_point_in_sphere(position, 500, her position)`) → `send_to_marker(partner, FLY_NEAR, 0)`. **1, 2** `replace_progress_flag(5, false)` → C3(Bovina, 0xF, 0x418, own); C16(Bovina); position += velocity; C18. **3** timer < y → C17, C18; else velocity y := 0, position += velocity, one-shot, `play_animation(4)`. **4** `has_passed(0.75)` → `start_fade_out_and_delete`. Then the shadow at (x, 2608, z), scale × 1.4 | – | – | – | – |
| C13 | `func_80800B9C_chmayafarmer` (fly first update) | position, timer, scale | node := `territory_volume(group − 1, volume − 1)` (`ZoneBounds::territory_volume`); position := node's point; angle := `next_float_in(0, 360)`, distance := `next_float_in(radius × 0.3, radius)` (**two draws**); position += along angle, distance; timer := 2605; scale := 0.5 | – | – | – | – |
| C14 | `func_80800C58_chmayafarmer` (pick the next point) | volume key | target := position + (pitch, yaw) × 200 (`vec3::set_direction`); target y < timer + 250 → false; i := `territory_volume_at(target, group − 1, volume − 1)`; ≠ −1 → volume := i + 1, true; else false | – | – | – | – |
| C15 | `func_80800D18_chmayafarmer` (aim at the point) | local target | target := node(group − 1, volume − 1)'s point | the keys read as one word (R-bit: through the two views) | – | – | – |
| C16 | `func_80800D60_chmayafarmer` (wander) | local, target pitch/yaw, rotation | **1** speed < 8 → + 1; C14 false → C15, `play_animation(2)`; `next_unit()` < 0.05 → target pitch := `next_float_in(−25, 25)`; `next_unit()` < 0.05 → target yaw += `next_float_in(−90, 90)` (**two draws, plus one per hit**). **2** C14 → `play_animation(1)`; speed > 6 → − 2; target yaw := `yaw_between_points(position, target)`; target pitch := − `pitch_between_points(…)`. Then not `facing_target(16)` → roll ± 1 towards ± 15 (by yaw < target yaw); else roll × 0.75. `bovina::shot_phase(Bovina)` = `SHOT` → speed 2, yaw += roll × 0.02, pitch 0; else not `pitch_within(2)` → `turn_pitch_by(2)`; yaw += roll × 0.2. velocity := `rotate_x_then_y((0, 0, speed), pitch, yaw)` | K&R | – | – | – |
| C17 | `func_80801040_chmayafarmer` (fall) | local velocity, position | `in_territory(actor, position)` false → velocity x, z := 0; position += velocity; velocity y −= 5; y < timer → y := timer; not `facing_target(6)` → `turn_yaw_by(4)` | – | – | – | – |
| C18 | `func_808010DC_chmayafarmer` (buzz) | – | `update_loop_sound(position, true, buzz)` | – | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random:
C7 (one per fly), C13 (two), C16 (two per frame in state 1, plus one
per hit).

### 2.1 Main items of the calls (plan check 5c-3, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the existing world-trait method's name, or a name main's services traits already use with the same parameters, or the port item's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item. The pod and dialog-camera calls are made only in the merged shot wrappers (C2..C4) and C7's `DIALOG_AIM_YOURSELF` arm: they are 5c-5's `DialogShotServices` methods (`PC_5c-5.md` §8), which `BovinaServices` extends.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800F1828` | `bt_core::math::angle::pitch_between_points` | no world | direct |
| `func_800F1DF4` | `bt_core::math::angle::yaw_between_points` | no world | direct |
| `func_800EFFB4` | `bt_core::math::geometry::is_point_in_sphere` | no world | direct |
| `func_800EF1B8` | `bt_core::math::vec3::add_assign_xz_direction` | no world | direct |
| `func_800EF04C` | `bt_core::math::vec3::add_assign` | no world | direct |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | no world | direct |
| `func_800EF4E4` | `bt_core::math::vec3::rotate_x_then_y` | no world | direct |
| `func_800EEC30` | `bt_core::math::vec3::set_direction` | no world | direct |
| `func_800EFCD8` | `bt_core::math::vec3::set_xz_direction_keep_y` | no world | direct |
| `func_80100094` | `bt_game_core::actors::framework::array::Actor::local_data` | method of `Actor` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| `func_80106790` | `bt_game_core::actors::framework::array::ActorArray::of_marker` | method of `ActorArray` | direct (through `ActorWorld`) |
| `_subaddiefade_entrypoint_3` | `bt_game_core::actors::framework::kit::fade::Actor::start_fade_out_and_delete` | method of `Actor` | direct (through `ActorWorld`) |
| `func_800EC398` | `bt_game_core::actors::framework::markers::prop_position_f32` | `ActorWorld` | direct |
| `func_8010A570` | `bt_game_core::actors::framework::markers::set_collidable` | `ActorWorld` | direct |
| `func_8010114C` | `bt_game_core::actors::framework::messages::send_to_marker` | `ActorWorld` | direct |
| `func_8010D254` | `bt_game_core::actors::framework::player_sense::PlayerSense::position` | method of `PlayerSense` | direct (through `ActorWorld`) |
| `func_80102CF4` | `bt_game_core::actors::framework::rotation::Actor::facing_target` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80102D4C` | `bt_game_core::actors::framework::rotation::Actor::pitch_within` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80102B6C` | `bt_game_core::actors::framework::rotation::Actor::turn_pitch_by` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80102B2C` | `bt_game_core::actors::framework::rotation::Actor::turn_yaw_by` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80108528` | `bt_game_core::actors::framework::spawn::spawn_at_point` | `ActorWorld` | direct |
| `func_800FC660` | `bt_audio::music::tracks::Music::start_track_at` | method of `Music` | services: `MusicWorld::start_track(&mut self, track: i32)` |
| `func_800DC178` | `bt_core::math::rng::Rng::next_float_in` | method of `Rng` | services: `next_float_in(&mut self, low: f32, high: f32) -> f32` (as main's `BatteryServices`, `BreakServices`, `FireTorchServices`) |
| `func_800DC0C0` | `bt_core::math::rng::Rng::next_unit` | method of `Rng` | services: `next_unit(&mut self) -> f32` (as main's `BillDrillServices`, `CannonServices`, `ClimbServices`) |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed(&mut self, actor: ActorIndex, time: f32) -> bool` (as main's `BeehiveServices`, `StatueServices`, `SwitchServices`) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as main's `BatteryServices`, `BeehiveServices`, `CannonServices`) |
| `func_80102EC8` | `bt_game_core::actors::framework::body::in_territory` | `ActorWorld + SpatialWorld` | services: `in_territory` (the port item's name) |
| `_suexpression_entrypoint_7` | `bt_game_core::actors::framework::expression::Actor::acquire_expression` | method of `Actor` | services: `acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16, yaw_limit: f32, pitch_limit: f32)` with `_12` (5a `jinjo`'s method, D-W5-52: the block is the handle table's); `set_range` (`_17`) on the block the services hand back, or one more method |
| `_suexpression_entrypoint_8` | `bt_game_core::actors::framework::expression::Actor::release_expression` | method of `Actor` | services: `release_expression(&mut self, actor: ActorIndex, slot: usize)` (5a `jinjo`, D-W5-52) |
| `_suexpression_entrypoint_12` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_limits` | method of `ExpressionBlock` | with `_7` (above); alone: services `set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32)` (5a `jinjo`) |
| `_suexpression_entrypoint_10` | `bt_game_core::actors::framework::expression::update_expression` | `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` | services: `update_expression(&mut self, actor: ActorIndex, target: Option<&Vec3>)` (as main's `JinjoServices`) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc)` (as main's `Area51GateServices`, `DumbwaiterServices`, `WallCrusherServices`) |
| `_subaddieaudioloop_entrypoint_4` | `bt_game_core::actors::framework::kit::audio::update_loop_sound` | `ActorWorld + SoundWorld` | services: `update_loop_sound( &mut self, actor: ActorIndex, position: &Vec3, enable: bool, sound: SoundDesc, ) -> bool` (as main's `BatteryServices`, `DumbwaiterServices`, `SpellServices`) |
| `_subaddiedialog_entrypoint_3` | `bt_game_core::actors::framework::kit::talk::can_talk_face_to_face` | `ActorWorld + PlayerWorld + PartyWorld` | services: `can_talk_face_to_face` (the port item's name) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog( &mut self, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16, ) -> u32` (as main's `BatteryDoorServices`, `BubbleElevatorServices`, `JiggyServices`) |
| `_subaddiedialog_entrypoint_6` | `bt_game_core::actors::framework::kit::talk::talk_button_face_to_face` | `ActorWorld + PlayerWorld + PartyWorld + EngineWorld` | services: `talk_button_face_to_face( &mut self, point: &Vec3, yaw: i32, range: i32, angle: i32, classes: TalkClasses, ) -> i32` (as main's `SignpostServices`) |
| `_chbadshad_entrypoint_1` | `bt_game_core::actors::framework::shadow::place_shadow` | `ShadowWorld` | services: `place_shadow` (the port item's name) |
| `func_80108B04` | `bt_game_core::actors::framework::spawn::defer_message` | `DeferredWorld` | services: `defer_message(&mut self, actor: ActorIndex, argument: u32)` (as main's `BillDrillServices`, `FlightPadServices`, `JiggyServices`) |
| `func_80090178` | `bt_game_core::actors::player::api::main_player::main_player_has_transformation_in` | `PlayersState` | services: `PlayerWorld::main_player_has_transformation_in(&mut self, transformations: TransformationMask) -> bool` |
| `func_800D0A9C` | `bt_game_core::collectibles::registry::is_spawned` | `CollectibleServices` | services: `CollectiblesWorld::is_spawned(&mut self, item: CollectibleRef) -> bool` |
| `func_800D1000` | `bt_game_core::collectibles::registry::spawn_collectible` | `CollectibleServices` | services: `CollectiblesWorld::spawn_collectible( &mut self, item: CollectibleRef, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>, )` |
| `_capod_entrypoint_2` | `bt_game_core::subsystems::camera::pod::main_enter_pod` | `PodWorld` | `DialogShotServices::main_enter_pod` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_3` | `bt_game_core::subsystems::camera::pod::main_leave_pod` | `PodWorld` | `DialogShotServices::main_leave_pod` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_7` | `bt_game_core::subsystems::camera::pod::main_set_dialog_shot` | `PodWorld` | `DialogShotServices::main_set_dialog_shot` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_8` | `bt_game_core::subsystems::camera::pod::main_set_pod_camera_kind` | `PodWorld` | `DialogShotServices::main_set_pod_camera_kind` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_6` | `bt_game_core::subsystems::camera::pod::main_start_node_camera` | `PodWorld` | `DialogShotServices::main_start_node_camera` (PC_5c-5 §8; the unit's services trait extends it) |
| `_glcutDll_entrypoint_20` | `bt_game_core::subsystems::cutscene::director::ending_cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| `func_800C07F4` | `bt_game_core::subsystems::dialog::Conversation::side_bit` | method of `Conversation` | services: `DialogWorld::dialog_side_bit(&mut self) -> bool` |
| `_gcdialogcamera_entrypoint_8` | `bt_game_core::subsystems::dialog::camera::place_at_player` | `DialogCameraBounds` | `DialogShotServices::place_at_player` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_5` | `bt_game_core::subsystems::dialog::camera::set_shot_direction` | `DialogCameraBounds` | `DialogShotServices::set_shot_direction` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_4` | `bt_game_core::subsystems::dialog::camera::set_shot_position` | `DialogCameraBounds` | `DialogShotServices::set_shot_position` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | `DialogShotServices::set_shot_scaled` (PC_5c-5 §8; the unit's services trait extends it) |
| `func_800C01A8` | `bt_game_core::subsystems::dialog::set_dialog_camera` | `DialogWorld` | services: `DialogWorld::set_dialog_camera(&mut self, shot: i16, argument: i32)` |
| `_sudeflect_entrypoint_1` | `bt_game_core::subsystems::physics::deflect::keep_out_of_cylinder` | `DeflectWorld` | services: `keep_out_of_cylinder( &mut self, centre: &Vec3, y_max: f32, y_min: f32, radius: f32, mask: KeepOutMask, ) -> KeepOutMask` (as main's `BobPanelServices`, `SplitUpPadsServices`, `SwappyServices`) |
| `func_800DA9E4` | `bt_game_core::subsystems::progress::GameFlags::replace` | method of `GameFlags` | services: `ProgressWorld::replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool` |
| `func_800DA544` | `bt_game_core::subsystems::progress::GameFlags::set` | method of `GameFlags` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `func_800CBC3C` | `bt_game_core::world::spatial::zones::ZoneBounds::territory_group_at` | method of `ZoneBounds` | services: `ZoneWorld::territory_group_at(&mut self, position: &Vec3) -> i32` |
| `func_800CC338` | `bt_game_core::world::spatial::zones::ZoneBounds::territory_volume_at` | method of `ZoneBounds` | services: `ZoneWorld::territory_volume_at(&mut self, position: &Vec3, group: i32, first_try: i32) -> i32` |
| `func_800CC63C` | `bt_game_core::world::spatial::zones::ZoneBounds::territory_volume` | method of `ZoneBounds` | services: `ZoneWorld::territory_volume(&mut self, group: i32, volume: i32) -> ZoneVolume` |
| `func_800CD08C` | `bt_game_core::world::spatial::zones::random_point_in_territory` | `SpatialState + EngineWorld` | services: `random_territory_point(&mut self, group: i32) -> Vec3` (as main's `AmbientServices`) |


## 3. State (ids T)

T2 `BovinaState { fly_spawn_point: Vec3 }` in `Content::npc`: the ROM
vector C7 overwrites with each fly's spawn point (K6; initial value the
ROM's).

## 4. Types (ids T)

Declared in `workers/p5/g5c3/src/npc/bovina.rs`: T1 `BovinaData`, T2
(§3), T3 `flies::FlyLocal`, T4 `states` (WAITING 1, SWATS 3, THANKS 4,
CONTENT 5), T5 `flies::states` (CRUISING 1, TURNING 2, FALLING 3, DOWN
4), `BOVINA_SHOT` (owner 8), `messages::FLY_NEAR` (P1-01), `shot_phase`
(pub(crate)).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_80800000_chmayafarmer` | `frame_for_dialog` → F-S2 | merged | C2 | fixed |
| F2 | `func_808000B0_chmayafarmer` | `start_node_shot(…, speaker)` → F-S3(…, Some(speaker)) | merged | C3 | fixed |
| F3 | `func_80800138_chmayafarmer` | `end_shot` → F-S1 | merged | C4 | fixed |
| F4 | `func_80800180_chmayafarmer` | `say(dialog, options)` | ported | C5 | fixed |
| F5 | `func_808001CC_chmayafarmer` | `set_state` | ported | C6 | fixed |
| F6 | `func_80800228_chmayafarmer` | `on_message` | ported | C7 | fixed |
| F7 | `func_80800520_chmayafarmer` | `on_remove` | ported | C8 | fixed |
| F8 | `func_80800540_chmayafarmer` | `update` | ported | C9 | fixed |
| F9 | `func_8080085C_chmayafarmer` | `first_update` | ported | C10 | fixed |
| F10 | `chmayafarmer_entrypoint_0` | `bovina_info` | ported | C1 | fixed |
| F11 | `func_808008F8_chmayafarmer` | `flies::on_message` | ported | C11 | fixed |
| F12 | `func_808009A0_chmayafarmer` | `flies::update` | ported | C12 | fixed |
| F13 | `func_80800B9C_chmayafarmer` | `flies::first_update` | ported | C13 | fixed |
| F14 | `func_80800C58_chmayafarmer` | `flies::pick_next_point -> bool` | ported | C14 | fixed |
| F15 | `func_80800D18_chmayafarmer` | `flies::aim_at_point` | ported | C15 | fixed |
| F16 | `func_80800D60_chmayafarmer` | `flies::wander(bovina)` | ported | C16 | fixed |
| F17 | `func_80801040_chmayafarmer` | `flies::fall` | ported | C17 | fixed |
| F18 | `func_808010DC_chmayafarmer` | `flies::buzz` | ported | C18 | fixed |
| F19 | `chmayafarmer_entrypoint_1` | `flies::fly_info` | ported | C1 | fixed |

19 originals, 19 entries. F1..F3 read the phase from Bovina's
`kind_value` and write it back (K5); the flies call F2 on Bovina.

## 6. The cut

`bovina.rs` (Bovina's hooks; declares `flies`) and `bovina/flies.rs`
(the mapping's two targets, main's form as `beehive/walking.rs`);
`BovinaData` and T2 in `Content::npc`. 560 lines of C.

## 7. Idioms

- The flies read Bovina's phase through `bovina::shot_phase` (one
  reader of another kind's bits, in the same file; no raw read).
- Flag 5 is a one-shot trigger between Bovina's dialog step (set) and
  the first fly that reads it (`replace_progress_flag(5, false)`).

## 8. Names (ids N)

N1 flags 0x4D (T8: gameflags.h's `FTT_MT_BOVINA`; the use "talked"), 5
(`MT_BOVINA_SHOT_FLY`; kept, the author may rename: P2-22). N2 jiggy 4.
N3 the fly 0x2F8, voice 0x2A, track 0x10. N4 `bovina::messages::FLY_NEAR`
0x11 (a module constant of the defining module: the flies are Bovina's;
P1-01).

## 9. For the specification and the adapter

- C7's yaw and C9's yaw for the talk tests are float-to-int stop points.
- C12 reads Bovina through `partner` each frame; a fly whose Bovina is
  gone reads a stale marker in the C (O3 note: `expect`, the flies are
  spawned by her and leave with the map).

## 10. Considered and rejected

- A private copy of F-S3 for Bovina: F-S3's `speaker` (P1-04) covers
  it.
- The fly's keys as one raw word (C15): through `territory_group()` and
  `territory_volume()` (4a g3 views).

## 11. Open questions

- Q-5c3-7 (message ids): 0x11 `FLY_NEAR` per receiver.
  **Answered (2026-12-12, P1-01):** `bovina::messages::FLY_NEAR`, a
  module constant (`skivvy.md` §11).
- Provisional names (§0.6): `func_800EFCD8`, `func_800CC63C`,
  `func_800CC338`, `func_800CD08C`, `func_80102EC8`, `func_80102D4C`,
  `func_80102B6C`, `func_800C07F4`.

## 12. Checks

- [x] 19 functions, 19 entries
- [x] random draws named (C7, C13, C16)
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/bovina.rs`); `cargo check` passes
