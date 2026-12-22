# Plan: `actors::npc::boggy_kids::groggy` (from `ch/boggy/fatboy.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-2 (2026-12-22):** checked against main (`PC_5c-2.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 20 of 20). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. Renamed in the rows to main's names: `keep_out_of_sphere`, `keep_out_of_cylinder`, `create_from_script`, `ItemExchange::init`/`update`, `play_positional_sound_later`, `set_dialog_camera`, `start_dialog` (was `say`), `PASSENGER_ID` (was `TAXI_EVENT`), `DIALOG_AIM_YOURSELF`, `overlay_resident` (presentation bit 5, D-W5-56). Hooks and services follow rules 19/19a and D-W5-52 (the erratum above); game flags take gameflags.h's names where it has one (T8, 5-0 §4.3; list in `PC_5c-2.md` §4). The taxi calls are 5a `battery`'s services (`taxi_state`, `taxi_claim`, `taxi_start_drop`, `taxi_drop`, `taxi_start_flight`, `taxi_fly`, `taxi_can_pick_up`, `taxi_restore`, `taxi_store_position`, `queue_spawn_passenger(&[u32; 6])`); the handlers are `groggy::passenger_handlers<W>() -> PassengerHandlers<W>` with `pick: fn(&mut W, i32, &Vec3, &mut Vec3) -> i32`, `place: fn(&mut W, i32, &Vec3, f32, i16)`, `PassengerRef` the actor id (battery's form). Groggy's local block is main's `Motion` (D14 not on main); `face_point_damped` returns nothing on main (D15).

Group 5c-2, unit 5 of 7. Group conventions: `alien_family.md` §0; the
family's shared items: `boggy_kids.md` §0.

## 1. Summary

Groggy (actor id 0x142), Boggy's fat son, lost in Witchyworld: he
wants food (item 0x3CA), eats it, then rides home with the player as a
taxi passenger (4c g6's taxi pack, slot 1) and reports to Mrs Boggy.
20 functions; four of them are `boggy_kids::common`'s copies.

## 2. Contract (ids C)

Data block 0 is `GroggyState` (T1): the home point and path (taken from
Mrs Boggy when he has eaten), the "eaten" bit, the item exchange, a
sound timer. Local word 3 is the walking speed. `partner` is Mrs
Boggy's marker. The taxi pack calls use slot 1.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chboggyfatboy_entrypoint_0` | – | – | the passenger handlers: pick C14, place C13 (4c g6 `PassengerHandlers`) | – | the table's two words | – |
| C2 | `chboggyfatboy_entrypoint_1` | – | – | the descriptor (no first update; the spawn hook `func_80107C2C`) | – | registry row | – |
| C3 | `func_80800018_chboggyfatboy` (exists?) | local speed | `is_chosen_spot` false → delete, → false; speed 270; → not flag 0x8E | – | – | – | – |
| C4 | `func_80800078_chboggyfatboy` | block exchange | `ItemExchange::init(block exchange, 0x3CA, 400, 1)` | – | – | – | – |
| C5 | `func_808000AC_chboggyfatboy` (update) | state, block, behaviour bit 30, latch, target yaw | deflect := true; expression → `update_expression(None)`. **1** flag 0xBA: flag 0xBB → bit 30 := true; else `can_give(0x3CA)` and not `player_within(position, 800)` → bit 30 := false; `approach_by_form(rules, texts, 4)`. **5** `step_to_home_point`. **6** `step_home`. **9** deflect := false. **10** target yaw := `yaw_towards(partner's position)`; `turn_yaw(0.2, 30, 180)`; deflect := false; `fly(1)` → set 0x8E, state 12. **11** `drop(1)` and `restore(1)` → `start_fade_in(1)`, state 13; deflect := `landed(1)`. **12** face the partner as 10; not latch and `send_message(partner's actor, ARRIVED, actor id)` > 0 → latch. **13** `fade_in(1)` → state 1, `set_collidable(true)`. **14** C16; stopped → C10, state 5, reset true. **15** `ItemExchange::update` → dialog := `has_transformation_in(main, 0x200)` ? 0x1111 : 0x1095; set 0xBB; `start_dialog(dialog, 0xE, position, 0x3B)`; state 4. Tail: eaten and `count_down_repeating(sound timer, 1.4)` → `play_one_shot`; C17; `store_position(1)`; deflect → `keep_out_of_cylinder(position, 100, 0, 70, 10)` | the partner read without a check in 10, 12 (panic "Groggy: no Mrs Boggy") | states listed | – | – |
| C6 | `func_8080052C_chboggyfatboy` (alternative update) | – | `follow_path` [D: called without the actor]; `play_footsteps(0)`; `keep_out_of_sphere(100, 50, 10)` [D bits]; `at_path_end` → count ≠ 3 → `send_to_actor_id(MRS_BOGGY, DISMISS, 0)`; delete | K&R; a dead test of the actor [D] | – | – | – |
| C7 | `func_808005AC_chboggyfatboy` (message) | behaviour bit 30 | `TOUCHED` → C12. `PASSENGER_ID` → C15. `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`. `RESOURCES_ACQUIRED` → C18. `ACTIVATED` → C11, bit 30 := flag 0xBA. `DIALOG_ENDED` → C8. `RESOLVE_DIALOG` low half 1: flag 0xBA → C20 ? 0x1093 : 0x1092; else form 0x200 ? 0x110F : 0x1091; 2: flag 0xBB → 0x1096; else C20 ? 0x1093 : 0x1092; others → 1. `ITEM_RECEIVED` → `play_one_shot`, `play_positional_sound_later` (as the boy). `DIALOG_CHOICE` → 3 − count. `RESOURCES_RELEASED` → C19. Others 0; handled 1 | K&R | – | – | – |
| C8 | `func_80800808_chboggyfatboy` (dialog ended) | state | 0x1093 → `start_dialog(0x108B, 0x4E, position, 0x3D)`. 0x1095, 0x1111 → state 1. 0x108B → answer > 0: state 0xF, `item_exchange_start`; else `start_dialog(0x1094, 0xE, …, 0x3D)`. Else `role_of_dialog(texts, 4)` = 1 → set 0xBA; C20 → `start_dialog(0x1093, …)`; else `set_dialog_camera(100, 0)`, 4b g4 F103, state 1; else state 1 | – | – | – | – |
| C9 | `func_80800978_chboggyfatboy` (on remove) | – | C19 | – | – | – | – |
| C10 | `func_80800998_chboggyfatboy` (take Mrs Boggy's path) | block | the partner's actor; (path, point) := `mrs_boggy::home_path(world, partner)` (P2-21); block path := path (as `i16`); block home := `float_to_short(point)` | the cross-kind read of her local block goes through her module's `pub fn home_path` (Q-5c2-9) | – | – | – |
| C11 | `func_808009E0_chboggyfatboy` (activation) | block, scale, partner | C3 false → delete, return. `claim(1, passenger: GROGGY_PASSENGER, events 7)` → C4, `set_scale(1)`; else presentation bit 5 → delete, return; else C4, `set_scale(1)`. partner := `first_of_id(MRS_BOGGY)`'s marker or none. `can_give(0x3CA)` and not 0xBB → clear 0xBA. `reset_lighting_options(0x10002000, None)` | presentation bit 5: main's `PresentationFlags::overlay_resident()`, read through the kind's private view (D-W5-56; P1-18) | claimed or not | – | – |
| C12 | `func_80800AF0_chboggyfatboy` (touched) | state | flag 0xBB and `can_pick_up(1)` → state 9 | `s32` without `return` | – | – | – |
| C13 | `func_80800B38_chboggyfatboy` (passenger: place) | – | flag 0x8E clear → `defer(spawn_passenger, [slot, the three words of the point, a, b])` | K&R words | – | the taxi's call shape (4c g6) | – |
| C14 | `func_80800BA0_chboggyfatboy` (passenger: pick) | – | (`PassengerHandlers::pick` takes `out: &mut Vec3`, P2-28) Mrs Boggy found and `territory_group_at(where) + 1` = her `territory_group()` → out := her position + xz(her yaw − 45, 180), → 2; else 4b g4's text call (0x1097, mode 1), → 1 | – | – | – | – |
| C15 | `func_80800C5C_chboggyfatboy` (taxi event) | state, latch | `set_scale(1)`; `TaxiPack::state(argument)` (4c g6 F1, P4-02): 1 → state 1, `set_collidable(true)`; 3 → `start_drop(argument, 11)`; 4 → point := Mrs Boggy's position + xz(yaw − 45, 180), `set_collidable(false)`, `start_flight(argument, point, 10)`; 6 → `first_of_id(MRS_BOGGY)` (unused), state 12, `set_collidable(false)`, latch := true | Mrs Boggy unchecked in 4 (panic) | events 1, 3, 4, 6; others nothing | – | – |
| C16 | `func_80800D84_chboggyfatboy` (eating) | block eaten bit | `has_passed(0.8)` → eaten := true; `play_one_shot_at_any(rows, times)` **or** `play_one_shot_at(row, 0.64)` (short-circuit) → `create_from_script(position + 120 up, that − 30, 1, 8, ROM)` | – | – | – | – |
| C17 | `func_80800E80_chboggyfatboy` → `common::play_walk_sounds(GROGGY rows)` | – | as `boggy_kids.md` C28 | – | – | – | – |
| C18 | `func_80800F40_chboggyfatboy` → `common::acquire_expression(0x3D)` | – | as `boggy_kids.md` C11 | – | – | – | – |
| C19 | `func_80800FAC_chboggyfatboy` → `common::release_expression` | – | as C12 there | – | – | – | – |
| C20 | `func_80800FE0_chboggyfatboy` → `common::can_give` | – | as C21 there | – | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random: C17 (one draw).


### 2.1 Main items of the calls (plan check 5c-2, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the port item's name, or the existing world-trait method's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800F0064` | `bt_core::math::geometry::is_point_in_circle_xz` | no world | direct |
| `func_800EF1B8` | `bt_core::math::vec3::add_assign_xz_direction` | no world | direct |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | no world | direct |
| `func_800EE940` | `bt_core::math::vec3::float_to_short` | no world | direct |
| `func_800EE88C` | `bt_core::math::vec3::short_to_float` | no world | direct |
| `func_80100094` | `bt_game_core::actors::framework::array::Actor::local_data` | method of `Actor` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| `func_80106790` | `bt_game_core::actors::framework::array::ActorArray::of_marker` | method of `ActorArray` | direct (through `ActorWorld`) |
| `func_80102FDC` | `bt_game_core::actors::framework::body::Actor::set_scale` | method of `Actor` | direct (through `ActorWorld`) |
| `_subaddiefind_entrypoint_2` | `bt_game_core::actors::framework::kit::find::first_of_id` | no world | direct (through `ActorWorld`) |
| `_subaddieitem_entrypoint_0` | `bt_game_core::actors::framework::kit::item_exchange::ItemExchange::init` | method of `ItemExchange` | direct (a method of the `ItemExchange` the kind's block holds; no world) |
| `_subaddieDll_entrypoint_4` | `bt_game_core::actors::framework::kit::util::reset_activity_radius` | `ActorWorld` | direct; a services method `reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool)` where the case cannot hold the kind's descriptor (D-W5-52, 5a `jinjo`, `bubble_elevator`) |
| `func_800FFAB0` | `bt_game_core::actors::framework::manager::Framework::mark_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `func_8010A570` | `bt_game_core::actors::framework::markers::set_collidable` | `ActorWorld` | direct |
| `func_8010A590` | `bt_game_core::actors::framework::markers::set_collidable` | `ActorWorld` | direct |
| `func_8010108C` | `bt_game_core::actors::framework::messages::MessageReplies::send_message` | method of `MessageReplies` | direct (through `ActorWorld`) |
| `func_80101180` | `bt_game_core::actors::framework::messages::send_to_actor_id` | `ActorWorld` | direct |
| `func_8010CAC0` | `bt_game_core::actors::framework::player_sense::PlayerSense::player_within` | method of `PlayerSense` | direct (through `ActorWorld`) |
| `func_801028C4` | `bt_game_core::actors::framework::rotation::Actor::face_point_damped` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80102BF8` | `bt_game_core::actors::framework::rotation::Actor::turn_yaw` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80102D78` | `bt_game_core::actors::framework::rotation::yaw_towards` | no world | direct (a pure function of the `Actor`) |
| `_subaddietaxi_entrypoint_12` | `bt_game_core::actors::player::abilities::taxi_pack::landed` | no world | direct (a pure function of the `Motion`) |
| `func_800C4B7C` | `bt_audio::sfx::SoundSources::set_default_sound` | method of `SoundSources` | services: `SoundWorld::set_default_sound(&mut self, sound: u32)` |
| `func_80105230` | `bt_audio::sfx::footsteps::play_footsteps` | no world | services: `play_footsteps(&mut self, actor: ActorIndex)` (the name of 5d's `LunchServices`; `bt_audio::sfx::footsteps::play_footsteps` over the actor's footstep data) |
| `func_800DC128` | `bt_core::math::rng::Rng::next_int_in` | method of `Rng` | services: `next_int_in` (the port item's name) |
| `func_800D9154` | `bt_core::time::FrameTime::count_down_repeating` | method of `FrameTime` | services: `count_down_repeating` (the port item's name) |
| `func_801022E4` | `bt_game_core::actors::framework::animation::playback::animation_id` | `AnimationWorld` | services: `animation_id` (the port item's name) |
| `func_80101E4C` | `bt_game_core::actors::framework::animation::playback::first_passed` | `AnimationWorld` | services: `first_passed` (the port item's name) |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed` (the port item's name) |
| `func_80101DDC` | `bt_game_core::actors::framework::animation::playback::is_stopped` | `AnimationWorld` | services: `is_stopped` (the port item's name) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation` (the port item's name) |
| `_chbaddiesetup_entrypoint_6` | `bt_game_core::actors::framework::deferred::DeferredCalls::push` | method of `DeferredCalls` | services: `queue_spawn_passenger(&mut self, words: &[u32; 6])` (5a `battery`'s name: `DeferredWorld::deferred_mut().push(spawn_passenger::<Self>, words)`, bound `DeferredWorld + TaxiServices`) |
| `_suexpression_entrypoint_7` | `bt_game_core::actors::framework::expression::Actor::acquire_expression` | method of `Actor` | services: `acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16, yaw_limit: f32, pitch_limit: f32)` with `_12` (5a `jinjo`'s method, D-W5-52: the block is the handle table's); `set_range` (`_17`) on the block the services hand back, or one more method |
| `_suexpression_entrypoint_8` | `bt_game_core::actors::framework::expression::Actor::release_expression` | method of `Actor` | services: `release_expression(&mut self, actor: ActorIndex, slot: usize)` (5a `jinjo`, D-W5-52) |
| `_suexpression_entrypoint_12` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_limits` | method of `ExpressionBlock` | with `_7` (above); alone: services `set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32)` (5a `jinjo`) |
| `_suexpression_entrypoint_17` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_range` | method of `ExpressionBlock` | services `set_expression_range(&mut self, actor: ActorIndex, range: u32)` (D-W5-52, as `set_expression_limits`) |
| `_suexpression_entrypoint_10` | `bt_game_core::actors::framework::expression::update_expression` | `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` | services: `update_expression` (the port item's name) |
| `_subaddieaudioquick_entrypoint_4` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at_any` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at_any` (the port item's name) |
| `_subaddieaudioquick_entrypoint_3` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at` (the port item's name) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot` (the port item's name) |
| `_subaddieitem_entrypoint_2` | `bt_game_core::actors::framework::kit::item_exchange::ItemExchange::begin` | method of `ItemExchange` | services: `item_exchange_begin(&mut self, exchange: &mut ItemExchange)` (bound `PlayerWorld`) |
| `_subaddieitem_entrypoint_3` | `bt_game_core::actors::framework::kit::item_exchange::ItemExchange::update` | method of `ItemExchange` | services: `item_exchange_update(&mut self, exchange: &mut ItemExchange, receiver: ActorIndex, hand_over_point: Option<&Vec3>) -> bool` (bound `ExchangeWorld`) |
| `_subaddiedialog_entrypoint_8` | `bt_game_core::actors::framework::kit::talk::approach_by_form` | `ApproachWorld` | services: `approach_by_form` (the port item's name) |
| `_subaddiedialog_entrypoint_9` | `bt_game_core::actors::framework::kit::talk::role_of_dialog` | `ActorWorld + PlayerWorld + PartyWorld` | services: `role_of_dialog` (the port item's name) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog` (the port item's name) |
| `func_801088A8` | `bt_game_core::actors::framework::spawn::reset_lighting_options` | `ResourceWorld + SceneWorld` | services: `reset_lighting_options` (the port item's name) |
| `func_800F640C` | `bt_game_core::actors::player::abilities::item_count` | `AbilityActionsWorld` | services: `PlayerWorld::item_count(&mut self, player: PlayerSlot, item: i32) -> i32` (D9) |
| `func_800CB3E0` | `bt_game_core::actors::player::abilities::taxi_pack::TaxiPack::state` | method of `TaxiPack` | services: `taxi_state(&mut self, slot: usize) -> TaxiState` (5a `battery`'s name; `TaxiPack::state`) |
| `_subaddietaxi_entrypoint_2` | `bt_game_core::actors::player::abilities::taxi_pack::can_pick_up` | `TaxiServices` | services: `taxi_can_pick_up(&mut self, actor: ActorIndex, slot: usize) -> bool` (5a `battery`) |
| `_subaddietaxi_entrypoint_13` | `bt_game_core::actors::player::abilities::taxi_pack::claim` | `PassengersWorld + ActorWorld + ManagerWorld` | services: `taxi_claim(&mut self, actor: ActorIndex, slot: usize, passenger: PassengerRef, events: TaxiEvents) -> bool` (5a `battery`) |
| `_subaddietaxi_entrypoint_11` | `bt_game_core::actors::player::abilities::taxi_pack::drop` | `TaxiServices` | services: `taxi_drop(&mut self, actor: ActorIndex, motion: &mut Motion, slot: usize) -> bool` (5a `battery`) |
| `_subaddietaxi_entrypoint_15` | `bt_game_core::actors::player::abilities::taxi_pack::fade_in` | `TaxiServices` | services: `taxi_fade_in(&mut self, actor: ActorIndex) -> bool` |
| `_subaddietaxi_entrypoint_1` | `bt_game_core::actors::player::abilities::taxi_pack::fly` | `TaxiServices` | services: `taxi_fly(&mut self, actor: ActorIndex, slot: usize) -> bool` (5a `battery`) |
| `_subaddietaxi_entrypoint_5` | `bt_game_core::actors::player::abilities::taxi_pack::restore` | `TaxiServices + ManagerWorld` | services: `taxi_restore(&mut self, actor: ActorIndex, slot: usize) -> bool` (5a `battery`) |
| `_subaddietaxi_entrypoint_10` | `bt_game_core::actors::player::abilities::taxi_pack::start_drop` | `TaxiServices` | services: `taxi_start_drop(&mut self, actor: ActorIndex, motion: &mut Motion, animation: i32)` (5a `battery`) |
| `_subaddietaxi_entrypoint_14` | `bt_game_core::actors::player::abilities::taxi_pack::start_fade_in` | `TaxiServices` | services: `taxi_start_fade_in(&mut self, actor: ActorIndex)` (`taxi_` as 5a `battery`: `start_fade_in` is also the kit's fade) |
| `_subaddietaxi_entrypoint_0` | `bt_game_core::actors::player::abilities::taxi_pack::start_flight` | `TaxiServices` | services: `taxi_start_flight(&mut self, actor: ActorIndex, target: &Vec3, animation: i32)` (5a `battery`'s name) |
| `_subaddietaxi_entrypoint_9` | `bt_game_core::actors::player::abilities::taxi_pack::store_position` | `PassengersWorld + ActorWorld + ManagerWorld` | services: `taxi_store_position(&mut self, actor: ActorIndex, slot: usize)` (5a `battery`) |
| `func_800F64A4` | `bt_game_core::actors::player::api::queries::has_transformation_in` | `PlayersState` | services: `PlayerWorld::has_transformation_in( &mut self, player: PlayerSlot, transformations: TransformationMask, ) -> bool` |
| `func_800F54E4` | `bt_game_core::actors::player::party::roster::Players::main` | method of `Players` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `func_800C9C70` | `bt_game_core::subsystems::cutscene::play_positional_sound_later` | `EngineWorld + SoundWorld` | services: `CutsceneWorld::play_positional_sound_later(&mut self, delay: f32, sound: DelayedSound)` |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | services: `set_shot_scaled` (the port item's name) |
| `func_800C0850` | `bt_game_core::subsystems::dialog::clear_dialog_choice` | `DialogState + DialogWorld` | services: `DialogWorld::clear_dialog_choice(&mut self)` |
| `func_800C01A8` | `bt_game_core::subsystems::dialog::set_dialog_camera` | `DialogWorld` | services: `DialogWorld::set_dialog_camera(&mut self, shot: i16, argument: i32)` |
| `func_800C05B8` | `bt_game_core::subsystems::dialog::start_dialog_without_choice` | `DialogState + DialogWorld` | services: `DialogWorld::start_dialog_without_choice( &mut self, dialog: i16, options: u32, camera_target: Option<&Vec3>, owner: Option<MarkerId>, on_close: Option<DialogHook<Self>>, on_page: Option<DialogHook<Self>>, argument: i16,` |
| `func_80105A5C` | `bt_game_core::subsystems::paths::follower::at_path_end` | `ActorWorld + PathState` | services: `at_path_end` (the port item's name) |
| `func_80105834` | `bt_game_core::subsystems::paths::follower::follow_path` | `PathsEnv` | services: `follow_path` (the port item's name) |
| `func_80105BAC` | `bt_game_core::subsystems::paths::follower::set_snap_to_floor` | `ActorWorld + PathState` | services: `set_snap_to_floor` (the port item's name) |
| `func_801058C4` | `bt_game_core::subsystems::paths::follower::start_path` | `ActorWorld + PathState + EngineWorld` | services: `start_path` (the port item's name) |
| `_sudeflect_entrypoint_1` | `bt_game_core::subsystems::physics::deflect::keep_out_of_cylinder` | `DeflectWorld` | services: `keep_out_of_cylinder` (the port item's name) |
| `_sudeflect_entrypoint_0` | `bt_game_core::subsystems::physics::deflect::keep_out_of_sphere` | `DeflectWorld` | services: `keep_out_of_sphere` (the port item's name; D-W5-18's `DeflectWorld`) |
| `func_8010B990` | `bt_game_core::subsystems::physics::steps::move_actor` | `StepsEnv` | services: `move_actor` (the port item's name) |
| `func_800DA524` | `bt_game_core::subsystems::progress::GameFlags::clear` | method of `GameFlags` | services: `ProgressWorld::clear_progress_flag(&mut self, flag: GameFlag)` |
| `func_800DA980` | `bt_game_core::subsystems::progress::GameFlags::count_set` | method of `GameFlags` | services: `ProgressWorld::count_progress_flags(&mut self, first: GameFlag, count: i32) -> i32` |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800DA544` | `bt_game_core::subsystems::progress::GameFlags::set` | method of `GameFlags` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `func_800CBC3C` | `bt_game_core::world::spatial::zones::ZoneBounds::territory_group_at` | method of `ZoneBounds` | services: `ZoneWorld::territory_group_at(&mut self, position: &Vec3) -> i32` |
| `func_800BBCB8` | `bt_render::particles::script::create_from_script` | no world | services: `create_from_script` (the port item's name) |

## 3. State

None in `Content`.

## 4. Types

```rust
/// T1. Data block 0 (R-block).
pub struct GroggyState {
    pub home: ShortVec3,           // +0x00
    pub path: i16,                 // +0x06
    pub eaten: bool,               // +0x08 bit 7 (read as the word's top bit [D])
    pub unread_09: [u8; 3],
    pub exchange: ItemExchange,    // +0x0C (4a g3)
    pub sound_timer: f32,          // +0x20
}
pub mod groggy_states { /* WAITING 1, TO_HOME_POINT 5, WALK_HOME 6, ON_PATH 7, PICKED_UP 9, FLYING 10,
    DROPPING 11, ARRIVED 12, FADING_IN 13, EATING 14, GIVEN 15 */ }
pub fn passenger_handlers<W: GroggyWorld>() -> PassengerHandlers<W>;   // C1 (4c g6)
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chboggyfatboy_entrypoint_0` | `passenger_handlers` | ported | C1 | fixed |
| F2 | `chboggyfatboy_entrypoint_1` | `groggy_info` (with `groggy_entry`) | ported | C2 | fixed |
| F3 | `func_80800018_chboggyfatboy` | `may_exist -> bool` | ported | C3 | preferred |
| F4 | `func_80800078_chboggyfatboy` | `init_exchange` | ported | C4 | preferred |
| F5 | `func_808000AC_chboggyfatboy` | `update` | ported | C5 | fixed |
| F6 | `func_8080052C_chboggyfatboy` | `alternative_update` | ported | C6 | fixed |
| F7 | `func_808005AC_chboggyfatboy` | `on_message` | ported | C7 | fixed |
| F8 | `func_80800808_chboggyfatboy` | `dialog_ended` | ported | C8 | fixed |
| F9 | `func_80800978_chboggyfatboy` | `on_remove` | ported | C9 | fixed |
| F10 | `func_80800998_chboggyfatboy` | `take_mrs_boggys_path` | ported | C10 | preferred |
| F11 | `func_808009E0_chboggyfatboy` | `activate` | ported | C11 | fixed |
| F12 | `func_80800AF0_chboggyfatboy` | `touched` | ported | C12 | preferred |
| F13 | `func_80800B38_chboggyfatboy` | `place_passenger` | ported | C13 | fixed |
| F14 | `func_80800BA0_chboggyfatboy` | `pick_passenger_point` | ported | C14 | fixed |
| F15 | `func_80800C5C_chboggyfatboy` | `taxi_event` | ported | C15 | fixed |
| F16 | `func_80800D84_chboggyfatboy` | `eat` | ported | C16 | preferred |
| F17 | `func_80800E80_chboggyfatboy` | `play_walk_sounds` → common | merged | C17 | fixed |
| F18 | `func_80800F40_chboggyfatboy` | `acquire_expression` → common (0x3D) | merged | C18 | fixed |
| F19 | `func_80800FAC_chboggyfatboy` | `release_expression` → common | merged | C19 | fixed |
| F20 | `func_80800FE0_chboggyfatboy` | `can_give` → common | merged | C20 | fixed |

20 originals, 20 items. Bundle `GroggyWorld` = the boy's bundle plus
`TaxiWorld` (4c g6) and `PlayerWorld` (forms).

## 6. The cut

One file `boggy_kids/groggy.rs`.

## 7. Idioms

- C5's `deflect` flag as a local `bool`; state 11 assigns `landed(1)`.
- C13: the taxi's place hook defers 4c g6's `spawn_passenger` through
  `defer` with the hook's words in the original order (5c-5's `defer`
  form).

## 8. Names

N1 `GROGGY` (0x142), `MRS_BOGGY` (0x13F) from `bt_game_content::actor_ids` (T7). N2 flags
0xBA (`GROGGY_FOUND`), 0xBB (`GROGGY_FED`), 0x8E (`GROGGY_HOME`). N3 the
taxi slot `GROGGY_SLOT` (1), events mask 7. N4 dialogs by meaning
(`ASK_FOOD` 0x1091, …). N5 C5's `ARRIVED` (0x31) is
`boggy_kids::common::messages::ARRIVED` (P1-01); C6's `DISMISS` is the global
(W4, P1-03 0x4F).

## 9. For the specification and the adapter

- C1: the handler table's words are function addresses; the adapter
  maps them to `PassengerHandlers` (4c g6's convention).
- C10: Mrs Boggy's local block read by Groggy through
  `mrs_boggy::home_path`; the adapter reads her block through the partner.

## 10. Considered and rejected

- Planning Groggy inside `boggy_kids.md`: the taxi pack and the eating
  make him half the size of the other two together; one file of his
  own, the shared items in `common`.

## 11. Open questions

- **Q-5c2-9** (R-local, 5-0 §5): C10 reads another kind's local block
  (Mrs Boggy's path and point) through the partner. (a) Mrs Boggy's
  module exposes a `pub fn home_path(world, actor) -> (i16, Vec3)`
  reading her `MrsBoggyLocal` (recommended: the owner reads her own
  block); (b) a typed read of `MrsBoggyLocal` from Groggy's module.
  Assumed (a).
  **Answered (2026-12-12, P2-21):** (a): `pub fn home_path(world, actor)
  -> (i16, Vec3)` in Mrs Boggy's module reads her `MrsBoggyLocal`; Groggy
  calls it (C10).

## 12. Checks

- [x] 20 functions, 20 items
- [x] no stop points; no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/boggy_kids.rs`, module `groggy`; `mrs_boggy::home_path` for Q-5c2-9); `cargo check` passes
