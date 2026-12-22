# Plan: `actors::npc::mumbo` (from `ch/newmumbo.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-1 (2026-12-22):** flags over main's `draw_mode`, `blink_state`, `blink_step`; 0x9F3 is main's `CAST_CUE`; `spell_bag::spawn_spell_bag_effect`; `PAID_GLOWBO` imported from `collectibles::glowbo`; interrupts as private constants; §2.1 the main item of every call. Missing on main: `territory_bit_22`, `GameFlag::FLAG_0` (D-W5-82; record PC_5c-1 §5).

Unit U5 of group 5c-1. Conventions, flag views, messages and demand:
`jamjars.md` §0 (the dialog shot: §0.4, the mumbo row).

## 1. Summary

Mumbo in his skull. Once per world he asks for a Glowbo (the player holds
it out, Mumbo takes it: the paid Glowbo of 5a-5 flies to his hand), sets
the world's "Mumbo paid" flag, and from then on offers the character
swap: on yes the player becomes Mumbo (Banjo is held with a control
lock), and when the player as Mumbo comes back into the skull's box, the
swap returns and the NPC eases back to his rest point. Around it: the
dialogs, the pod camera, parts of the model shown per state, a glow
level animated in state 6, and sound cues per animation.

Shape: one K2 module; the state number with named constants and a state
setter with entry actions (C-U6); the dialog callback as its own
function (C-U14); data block 0 as `MumboBlock`, the local block as
`MumboLocal` (R-local); ROM points, framings and sound tables as
`MumboData` (K6); the world's paid flag by map as a code `match`
(literals).

## 2. Contract

| Id | Original | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C-U1 | `func_80800000` (frame) | r/w block `shot_phase` | phase 0: `main_enter_pod(own marker, owner 0xA, 0)`; ≤ 1: `main_set_pod_camera_kind(1)`, phase := 2, `aim_at(own marker)`, `place_at_player`; always: `main_set_dialog_shot(shot, variant)` | none | the phases fall through (as F-S2's shape, §0.4) | – | – | – | – |
| C-U2 | `func_8080009C` (end shot) | r/w `shot_phase` | = F-S1 (merged, §0.4) | none | – | – | – | – | – |
| C-U3 | `func_808000DC` (say) | w behaviour 30 | `start_dialog(own marker, dialog, options, position, 0x10)` | none | – | – | – | – | – |
| C-U4 | `func_8080011C` (paid flag) | – | `progress_flag(0x9C5)`, `current_map` | none | `NO_PAID_FLAG` for none: the module's alias of `GameFlag::FLAG_0` (D-W5-82) (P1-06, Q-5c1-17) | – | – | `GameFlag` | – |
| C-U5 | `func_80800210` | – | drone walk: reset, byte 04, byte 05, on arrival (4a's notice hook, own marker), `walk_to(rest walk point, 200)` | none | **[D]** the pace travels as the float's bits in an integer register (no prototype): the same value | – | – | – | – |
| C-U6 | `func_80800264` (set state) | r/w state; behaviour 3..0; presentation 13..12, 11..9; ids 8..0; territory 22; block parts, `away`; position | leaving 6: draw mode 1. Only with flag 0x9C6: `play_animation`, then entry by state: 1, 10, 11, 18, 19 parts; 2..4 C-U5; 5 C-U8(has_transformation_in(1)), C-U1(2, 1); 6 the glow fields; 7 `replace_progress_flag(0x7D)` → say 0x11D6 / 0x11E4, look limits (60, 0); 8 `item_count(0x48) > 0` → say 0x11D7 / 0x11DA; 14 C-U2, `main_player_send_interrupt(0x8D)`, `main_player_send_interrupt_at(0x3C, position)`, `away`, `replace_progress_flag(0x429)` → C-U1(5, 1) + say 0x11E6; 18 position := ROM point; 10, 11 C-U2 | none | – | – | **[D]** one caller passes a third argument (K&R) | – | – |
| C-U7 | `func_808004E8` (message) | r state | 0x32 by state 2, 3, 4 (paid: C-U8, C-U1, say 0x11DB; not: C-U1, C-U8, state 7); 0x2E → C-U14(high half, low half); 0x52: `set_shot_scaled(row, scale)`, state < 14: `set_shot_position(row)`; 0x57: `dialog_camera_takes` → C-U1(low, high); 0x1F: standard pre-draw, parts 5 and 4 | none | answers 1 / 0 | – | – | – | – |
| C-U8 | `func_8080073C`, `func_808007B0` | r/w lifecycle 19 (swap lock) | not locked: interrupt 0x8D to the slot of transformation 1 (when asked), `set_control_lock_at(main player, 2, position)`; locked: `set_control_lock(main player, 0)` | none | – | – | – | – | – |
| C-U9 | `func_808007FC` (draw) | r block `away`, parts; activity 12; w block `hand_point` | `draw_with_hook(pre_draw_by_message)`; part 5 shown and drawn: `ModelPoints::get(0xB)` of the marker's model | none | – | – | – | – | – |
| C-U10 | `func_80800878`, `func_80800898` | position, yaw, pitch | C-U6(14); ease towards the ROM rest point by a quarter per axis when different; yaw and pitch × 0.25 when non-zero | none | – | – | – | – | – |
| C-U11 | `func_8080092C` (update) | local `dialog_hold`; block; partner; state; position, rotation | the hold (1.5 while a dialog runs, else − frame delta); unpaid and run out: `add_items(0x48, 0)` (shows the count); player is Mumbo (0xD): `is_locked(banjo)` → `set_lock_target(banjo, sense position)`; not `away`: `main_player_push_out_of_cylinder(position, scaled 150, −75, 100)`; `update_expression`; states 19, 11 (by form mask: talk face to face 750/90), 1, 2, 5, 6, 7, 8 (C-U12), 13, 17, 18, 14 (`noticeable_player_within_cylinder`), 15 (`is_point_in_box`, `main_player_stable`, interrupt 0x3D), 16 (yaw and pitch from the main player), 9, 10; sound cues | the yaw to `i32` for the talk test (O9) | – | – | – | – | the unused copied table (a local), state 10's unused position |
| C-U12 | C-U11 state 8 (`data[3]` steps) | block `glowbo_step`, `hand_point`; partner | unpaid only: 1 release, input frozen, 2; 2 drawn and `offers_item(position, 750, 0x29F, own marker)` and held 0x29F and ready: partner := held item's marker, `hand_over_to(hand_point)`, 3; 3 `glowbo::release_to_host(world, glowbo, hand_point)` (5a-5, P2-17, Q-5c1-16), C-U8(true), input free, 4; 4 state 13, 0 | none | – | – | – | – | – |
| C-U13 | C-U11 states 13, 17 | – | 13 at 0.7: sound, `spell_bag::spawn_spell_bag_effect` (`_chjujubagfx_entrypoint_2`); at 0.999: `start_track_if_free(0x10)`, state 17, C-U1(2, 1), `set_progress_flag(paid)`, `add_items(0x48, −1)`; 17: `set_progress_flag(0x9F3)` at 0.05, stopped → 18, cues | none | – | – | – | – | – |
| C-U14 | `func_808014FC` (dialog ended) | w behaviour 30 := 0; local `left_at` | by dialog 0x11D7, 0x11D8, 0x11D9/0x11DA (left_at := position, C-U8 release, state 10), 0x11DB (by state 3/4 and the answer), 0x11EA, 0x11E6/0x11EB (C-U2) | none | – | – | – | – | – |
| C-U15 | `chnewmumbo_entrypoint_0` | r block `hand_point` | – | none | **[D]** `s32` without a return | – | – | `hand_point(world, mumbo) -> Vec3` | the return register |
| C-U16 | `func_8080172C`, `func_80801760` (on remove, first update) | position, scale, rotation x; block `away` | `release_expression(1)`; position := rest point, scale 0.5, `acquire_expression(1, 0x10)`; Mumbo player → `away`, 15; else paid or `ending_cutscene_runs` → ROM point, 19; flag 0x7D → 10; else 1 | none | – | – | – | – | – |
| C-U17 | `chnewmumbo_entrypoint_1` | – | – | – | the descriptor | – | – | `ActorInfo<W>` | – |


### 2.1 Main items of the calls (plan check 5c-1, 2026-12-22)

Every callee outside the group, with the item main holds for it (checkout
`29b3c97`). Reach by rule 19a (5-0 §3.5, amendment 2026-12-20): **direct**
where the item's bound fits inside `ActorWorld` (or it is a pure function
or a method of a block reached through `ActorWorld`); otherwise a
**services** method of the unit's narrow `<Family>Services` trait, with the
name and signature given: an existing world trait's where main has one,
else the port item's name and signature without the world parameter. The
host's impl calls the item. Where §2's rows above name a callee
differently, this table wins.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800EFED0` | `bt_core::math::geometry::is_point_in_box` | no world | direct |
| `func_80013728` | `bt_core::math::trig::normalize_degrees_signed` | no world | direct |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | no world | direct |
| `func_80100094` | `bt_game_core::actors::framework::array::Actor::local_data` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80106790` | `bt_game_core::actors::framework::array::ActorArray::of_marker` | method of `ActorArray` | direct (through `ActorWorld`) |
| `_suexpression_entrypoint_7` | `bt_game_core::actors::framework::expression::Actor::acquire_expression` | method of `Actor` | direct (through `ActorWorld`) |
| `_suexpression_entrypoint_8` | `bt_game_core::actors::framework::expression::Actor::release_expression` | method of `Actor` | direct (through `ActorWorld`) |
| `func_8010C9FC` | `bt_game_core::actors::framework::player_sense::PlayerSense::noticeable_player_within_cylinder` | method of `PlayerSense` | direct (through `ActorWorld`) |
| `func_8010D254` | `bt_game_core::actors::framework::player_sense::PlayerSense::position` | method of `PlayerSense` | direct (through `ActorWorld`) |
| `func_8010D278` | `bt_game_core::actors::framework::player_sense::PlayerSense::transformation` | method of `PlayerSense` | direct (through `ActorWorld`) |
| `func_8008FD70` | `BySlotWorld::main_player_transformation_mask` | BySlotWorld (world trait) | services: `PlayerWorld::main_player_transformation_mask(&mut self) -> TransformationMask` |
| `func_801015D0` | `DrawWorld::standard_pre_draw` | DrawWorld (world trait) | services: `standard_pre_draw` (the port item's name) |
| `func_800FC6B0` | `bt_audio::music::tracks::Music::start_track_if_free` | method of `Music` | services: `MusicWorld::start_track_if_free(&mut self, track: i32)` |
| `func_800DC298` | `bt_core::math::rng::Rng::chance` | method of `Rng` | services: `chance` (the port item's name) |
| `func_800D8FF8` | `bt_core::time::FrameTime::delta` | method of `FrameTime` | services: `DialogCameraWorld::frame_delta(&mut self) -> f32`; `EngineWorld::frame_time(&self) -> &FrameTime` |
| `func_80101E4C` | `bt_game_core::actors::framework::animation::playback::first_passed` | `AnimationWorld` | services: `first_passed` (the port item's name) |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed` (the port item's name) |
| `func_80101DDC` | `bt_game_core::actors::framework::animation::playback::is_stopped` | `AnimationWorld` | services: `is_stopped` (the port item's name) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation` (the port item's name) |
| `_suexpression_entrypoint_12` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_limits` | method of `ExpressionBlock` | services: `set_look_limits` (the port item's name) |
| `_suexpression_entrypoint_10` | `bt_game_core::actors::framework::expression::update_expression` | `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` | services: `update_expression` (the port item's name) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot` (the port item's name) |
| `_subaddiedialog_entrypoint_3` | `bt_game_core::actors::framework::kit::talk::can_talk_face_to_face` | `ActorWorld + PlayerWorld + PartyWorld` | services: `can_talk_face_to_face` (the port item's name) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog` (the port item's name) |
| `_subaddiedialog_entrypoint_6` | `bt_game_core::actors::framework::kit::talk::talk_button_face_to_face` | `ActorWorld + PlayerWorld + PartyWorld + EngineWorld` | services: `talk_button_face_to_face` (the port item's name) |
| `func_80101808` | `bt_game_core::actors::framework::model_draw::draw_with_hook` | `DrawWorld` | services: `draw_with_hook` (the port item's name) |
| `func_80090768` | `bt_game_core::actors::player::api::main_player::hand_over_to` | `PlayersState` | services: `PlayerWorld::hand_over_to(&mut self, position: &Vec3)` |
| `func_8008FDEC` | `bt_game_core::actors::player::api::main_player::held_item_marker` | `PlayersState` | services: `PlayerWorld::held_item_marker(&mut self) -> Option<MarkerId>` |
| `func_8008FE14` | `bt_game_core::actors::player::api::main_player::held_item` | `PartyWorld + PlayersState + BySlotServices` | services: `PlayerWorld::held_item(&mut self) -> i32` |
| `func_80090178` | `bt_game_core::actors::player::api::main_player::main_player_has_transformation_in` | `PlayersState` | services: `PlayerWorld::main_player_has_transformation_in(&mut self, transformations: TransformationMask) -> bool` |
| `func_80090818` | `bt_game_core::actors::player::api::main_player::main_player_held_item_ready` | `PartyWorld + StateMachineWorld` | services: `PlayerWorld::held_item_ready(&mut self) -> bool` |
| `func_8008FEF0` | `bt_game_core::actors::player::api::main_player::main_player_pitch` | `PlayersState` | services: `PlayerWorld::main_player_pitch(&mut self) -> f32` |
| `func_8008FB10` | `bt_game_core::actors::player::api::main_player::main_player_push_out_of_cylinder` | `PartyWorld + PlayerWorld` | services: `PlayerWorld::main_player_push_out_of_cylinder( &mut self, centre: &Vec3, top: f32, bottom: f32, radius: f32, ) -> bool` |
| `func_8008F8B0` | `bt_game_core::actors::player::api::main_player::main_player_reset_drone_walk` | `PartyWorld + BySlotWorld` | services: `PlayerWorld::main_player_reset_drone_walk(&mut self)` |
| `func_80090590` | `bt_game_core::actors::player::api::main_player::main_player_send_interrupt_at` | `PartyWorld + StateMachineWorld` | services: `PlayerWorld::main_player_send_interrupt_at( &mut self, interrupt: InterruptId, position: &Vec3, ) -> InterruptReply` |
| `func_800904C8` | `bt_game_core::actors::player::api::main_player::main_player_send_interrupt` | `PartyWorld + StateMachineWorld` | services: `PlayerWorld::main_player_send_interrupt(&mut self, interrupt: InterruptId) -> InterruptReply` |
| `func_8008F8D8` | `bt_game_core::actors::player::api::main_player::main_player_set_drone_byte_04` | `PartyWorld + PlayerWorld` | services: `PlayerWorld::main_player_set_drone_byte_04(&mut self, value: u8)` |
| `func_8008F938` | `bt_game_core::actors::player::api::main_player::main_player_set_drone_byte_05` | `PartyWorld + PlayerWorld` | services: `PlayerWorld::main_player_set_drone_byte_05(&mut self, value: u8)` |
| `func_8008F904` | `bt_game_core::actors::player::api::main_player::main_player_set_drone_on_arrival` | `PartyWorld + PlayerWorld` | services: `PlayerWorld::main_player_set_drone_on_arrival(&mut self, hook: Option<ArrivalHook<Self>>, argument: i32)` |
| `func_80090248` | `bt_game_core::actors::player::api::main_player::main_player_stable` | `PlayersState` | services: `PlayerWorld::main_player_stable(&mut self) -> bool` |
| `func_8008F990` | `bt_game_core::actors::player::api::main_player::main_player_walk_to` | `PartyWorld + StateMachineWorld` | services: `PlayerWorld::main_player_walk_to(&mut self, target: &Vec3, pace: WalkPace)` |
| `func_80090010` | `bt_game_core::actors::player::api::main_player::main_player_yaw` | `PlayersState` | services: `PlayerWorld::main_player_yaw(&mut self) -> f32` |
| `func_800902E4` | `bt_game_core::actors::player::api::main_player::offers_item` | `PartyWorld + PlayersState + BySlotServices` | services: `PlayerWorld::offers_item(&mut self, position: &Vec3, radius: f32, item: i32, receiver: MarkerId) -> bool` |
| `func_80090658` | `bt_game_core::actors::player::api::main_player::set_input_frozen` | `PartyWorld + PlayerWorld` | services: `PlayerWorld::set_input_frozen(&mut self, frozen: bool)` |
| `func_800F6D24` | `bt_game_core::actors::player::input::conditions::Player::is_locked` | method of `Player` | services: `PlayerWorld::is_locked(&mut self, player: PlayerSlot) -> bool` |
| `func_800F8300` | `bt_game_core::actors::player::lifecycle::Player::set_control_lock_at` | method of `Player` | services: `PlayerWorld::set_control_lock_at(&mut self, player: PlayerSlot, lock: ControlLock, target: Option<&Vec3>)` |
| `func_800F82D4` | `bt_game_core::actors::player::lifecycle::Player::set_control_lock` | method of `Player` | services: `PlayerWorld::set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock)` |
| `func_800F54E4` | `bt_game_core::actors::player::party::roster::Players::main` | method of `Players` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `_plsu_entrypoint_1` | `bt_game_core::actors::player::party::roster::Players::slot_of` | method of `Players` | services: `PartyWorld::slot_of_transformation(&mut self, transformation: TransformationId) -> PlayerSlot` |
| `func_800F8804` | `bt_game_core::actors::player::state_machine::control_locks::ControlLocks::set_target` | method of `ControlLocks` | services: `set_target` (the port item's name) |
| `func_800F7B9C` | `bt_game_core::actors::player::state_machine::send_interrupt` | `PlayersState + StateTableWorld` | services: `send_interrupt` (the port item's name) |
| `func_800D1A04` | `bt_game_core::collectibles::inventory::Inventory::count` | method of `Inventory` | services: `CollectiblesWorld::item_count(&mut self, item: i32) -> i32` (5a `stop_n_swop`) |
| `func_800D175C` | `bt_game_core::collectibles::inventory::add_items` | `InventoryServices` | services: `CollectiblesWorld::add_to_counter(&mut self, counter: i32, amount: i32)` |
| `func_800D1824` | `bt_game_core::collectibles::inventory::add_items` | `InventoryServices` | services: `CollectiblesWorld::add_to_counter(&mut self, counter: i32, amount: i32)` with amount 0 |
| `_capod_entrypoint_2` | `bt_game_core::subsystems::camera::pod::main_enter_pod` | `PodWorld` | services: `main_enter_pod` (the port item's name) |
| `_capod_entrypoint_3` | `bt_game_core::subsystems::camera::pod::main_leave_pod` | `PodWorld` | services: `main_leave_pod` (the port item's name) |
| `_capod_entrypoint_7` | `bt_game_core::subsystems::camera::pod::main_set_dialog_shot` | `PodWorld` | services: `main_set_dialog_shot` (the port item's name) |
| `_capod_entrypoint_8` | `bt_game_core::subsystems::camera::pod::main_set_pod_camera_kind` | `PodWorld` | services: `main_set_pod_camera_kind` (the port item's name) |
| `_glcutDll_entrypoint_20` | `bt_game_core::subsystems::cutscene::director::ending_cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| `func_800C0638` | `bt_game_core::subsystems::dialog::Conversation::active` | method of `Conversation` | services: `DialogWorld::dialog_active(&mut self) -> bool` |
| `_gcdialogcamera_entrypoint_0` | `bt_game_core::subsystems::dialog::camera::ShotCode::dialog_camera_takes` | method of `ShotCode` | services: `dialog_camera_takes` (the port item's name) |
| `_gcdialogcamera_entrypoint_6` | `bt_game_core::subsystems::dialog::camera::aim_at` | `DialogCameraBounds` | services: `aim_at` (the port item's name) |
| `_gcdialogcamera_entrypoint_8` | `bt_game_core::subsystems::dialog::camera::place_at_player` | `DialogCameraBounds` | services: `DialogWorld::place_dialog_camera_at_player(&mut self)` |
| `_gcdialogcamera_entrypoint_4` | `bt_game_core::subsystems::dialog::camera::set_shot_position` | `DialogCameraBounds` | services: `set_shot_position` (the port item's name) |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | services: `set_shot_scaled` (the port item's name) |
| `_chjujubagfx_entrypoint_2` | `bt_game_core::subsystems::effects::mumbo_magic::spell_bag::spawn_spell_bag_effect` | `BagBounds` | services: `spawn_spell_bag_effect` (the port item's name) |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800DA9E4` | `bt_game_core::subsystems::progress::GameFlags::replace` | method of `GameFlags` | services: `ProgressWorld::replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool` |
| `func_800DA544` | `bt_game_core::subsystems::progress::GameFlags::set` | method of `GameFlags` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `func_800EA05C` | `bt_game_core::world::manager::WorldManager::current_map` | method of `WorldManager` | services: `ManagerWorld::current_map(&mut self) -> MapId` |
| `func_800DBEFC` | `bt_render::model::points::ModelPoints::get` | method of `ModelPoints` | services: `get` (the port item's name) |
| `func_800DF744` | `bt_render::model::settings::DrawSettings::set_part_selector` | method of `DrawSettings` | services: `set_part_selector` (the port item's name) |

## 3. State

State number; behaviour 30 (`talking`), 3..0 (`draw_mode`: main's `BehaviourFlags::draw_mode`/`set_draw_mode`);
presentation 13..12 `glow_command` over main's `blink_state`, 11..9
`glow_level` over main's `blink_step` (D2; plan check 2026-12-22, were
`behaviour_bits_3_0`, `presentation_bits_13_12`, `presentation_bits_11_9`); ids 8..0 (`glow_count`, `kind_value`);
territory 22 (over `territory_bit_22`); lifecycle 19 (`swap_locked`,
over `kind_latch_2`) — the neutral accessors of 4a's flag table, the
views private (P1-17, Q-5c1-2, Q-5c1-3); activity 12; `partner` (the paid Glowbo); position,
rotation, scale. Local block: `left_at` (words 0..2, written only),
`dialog_hold` (word 3). Data block 0, block 1 (the expression).

## 4. Types

| Id | Rust | Notes |
|---|---|---|
| T-U1 | `mumbo::state` constants 1..11, 13..19 (12 unused) | 1 `SLEEPING`, 2 `WAKE_WALK_IN`, 3 `RETURN_WALK_IN`, 4 `SWAP_WALK_IN`, 5 `WAKING`, 6 `WAKE_GLOW`, 7 `INTRODUCING`, 8 `WANTS_GLOWBO`, 9 `SWAPPED_BACK`, 10 `RETURNED`, 11 `WAITING`, 13 `TAKING_GLOWBO`, 14 `SWAP_STARTED`, 15 `SWAP_AWAY`, 16 `SWAP_RETURN`, 17 `PAID`, 18 `THANKING`, 19 `IN_PLACE` (provisional, preferred) |
| T-U2 | `MumboBlock { away: bool, show_part_5: bool, show_part_4: bool, glowbo_step: GlowboStep, hand_point: Vec3, shot_phase: ShotPhase }` | data block 0; bytes 0x10..0x23 not touched (L1 `unknown_0x10`) |
| T-U3 | `MumboLocal { left_at: Vec3, dialog_hold: f32 }` | R-local |
| T-U4 | `GlowboStep(u8)` [O2] | 0..4 |
| T-U5 | `MumboData { rest_point, walk_point, in_place_point: Vec3, swap_box: (Vec3, Vec3), framing: [f32; 4], shot_position: Vec3, sounds: [SoundScriptRef; 8], cue_times: [Vec<f32>; 2] }` | ROM |

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F-U1 | `func_80800000` | private `frame_for_dialog` | ported (differs from F-S2) | C-U1 | fixed |
| F-U2 | `func_8080009C` | `dialog_shot::end_shot` | merged | C-U2 | fixed |
| F-U3 | `func_808000DC`, `func_8080011C`, `func_80800210` | private `say`, `paid_flag`, `walk_player_in` | ported | C-U3 to C-U5 | preferred |
| F-U4 | `func_80800264` | private `set_state` + `entry_action` | ported | C-U6 | fixed |
| F-U5 | `func_808004E8` | `on_message` (hook) | ported | C-U7 | fixed |
| F-U6 | `func_8080073C`, `func_808007B0` | private `lock_for_swap`, `release_swap` | ported | C-U8 | preferred |
| F-U7 | `func_808007FC` | `draw` (hook) | ported | C-U9 | fixed |
| F-U8 | `func_80800878`, `func_80800898` | private `start_swap`, `ease_to_rest` | ported | C-U10 | preferred |
| F-U9 | `func_8080092C` | `update` (hook) + private `take_glowbo` (C-U12), `sound_cues` | ported | C-U11 to C-U13 | fixed |
| F-U10 | `func_808014FC` | private `dialog_ended` | ported | C-U14 | fixed |
| F-U11 | `chnewmumbo_entrypoint_0` | `hand_point(world, mumbo) -> Vec3` | ported | C-U15 | fixed |
| F-U12 | `func_8080172C`, `func_80801760` | `on_remove`, `first_update` (hooks) | ported | C-U16 | fixed |
| F-U13 | `chnewmumbo_entrypoint_1` | `mumbo_entry`, `mumbo_info` | K2 | C-U17 | fixed |

18 functions. Repeated: the two talk-face-to-face arms (states 19 and
11; the same statements but the next state): one private
`offer_talk(world, actor, next)`.

## 6. The cut

One module `npc::mumbo`. Its caller outside the group: `ch/jujubagfx.c`
calls F-U11 (`hand_point`), owned by its own group.

## 7. Idioms

- `set_state` keeps the original's order: the leaving-6 draw mode before
  the flag test, the animation, then the entry `match` with a do-nothing
  last arm. Without flag 0x9C6 nothing but the leaving-6 store happens.
- The update's state `match` keeps the C's early returns (several arms
  `return` before the end of the function; no code follows the switch,
  so the returns are plain arms).
- Block access: a copy of `MumboBlock` read, the calls, written back (K5)
  around every call that can reach Mumbo again (dialog, pod).

## 8. Names

Dialogs `ASK_GLOWBO` (0x11D7), `GLOWBO_YES` (0x11D8), …, `SWAP_OFFER`
(0x11DB); flags `PAID_ANYWHERE` (0x9C5), `ANIMATED` (0x9C6), `MET`
(0x7D), `FIRST_SWAP` (0x429), `CAST_CUE` (0x9F3: the spell bag's cue, main's name in `subsystems/effects/mumbo_magic/spell_bag.rs` and `actors/transformations/mumbo/states/cast_spell.rs`; plan check 2026-12-22, was `PAID_ONCE`); items `GLOWBOS` (0x48),
`PAID_GLOWBO` (0x29F: main's `collectibles::glowbo::PAID_GLOWBO`, imported, no own constant; plan check 2026-12-22); interrupts 0x8D, 0x3C, 0x3D as private `InterruptId` constants of the module (main names none of them; precedent `warp_silo::HOLD_INTERRUPT`; plan check 2026-12-22, was "by 4c's names"); the
transformation 0xD `MUMBO`; the form masks by 4c's constants.

## 9. Spec & adapter

Equivalence on the state, the flag views, both blocks, position and
rotation, the progress flags and item counts, and the calls into 4b to
4d in order. Adapter: block 0 bytes ↔ `MumboBlock` (the hand point as
three floats at byte 4); the dialog argument's halves (high = dialog,
low = answer).

## 10. Considered and rejected

- The paid flag as a ROM table by map: rejected, it is a code `switch`
  (literals in code).
- Merging C-U1 with 5c-5's F-S2: rejected (`aim_at` and `place_at_player`
  instead of the participants; §0.4).

## 11. Open questions

- **Q-5c1-16** (C-U12, against 5a-5 `glowbo.md`): Mumbo writes the paid
  Glowbo's fields itself: its target (5a-5's `GlowboMotion::target`), the
  `released` bit (+0x74 bit 30) and `ends_at_host` (+0x64 bit 19). 5a-5
  plans no host function. Options: (a) demand on 5a-5:
  `glowbo::release_to_host(world, glowbo, point)` (D10), Humba (U6) uses
  it too; (b) write 5a-5's public views from here. Recommendation (a);
  the plan assumes (a).
  **Answered (2026-12-12, P2-17):** (a): 5a-5 gives
  `glowbo::release_to_host(world, glowbo, point)`; Mumbo and Humba call it.
- **Q-5c1-17** (C-U4): without flag 0x9C5 or on another map, `paid_flag`
  is 0, and the callers test and set progress flag 0 with it (state 13
  sets it). Options: (a) keep `GameFlag(0)` passed on (the original's
  reads and writes of flag 0); (b) `Option<GameFlag>` and skip.
  Recommendation (a), the behaviour stays; the plan assumes (a) with a
  named constant `NO_PAID_FLAG`.
  **Answered (2026-12-12, P1-06):** (a): flag 0 kept as the original uses
  it; `NO_PAID_FLAG` is the module's alias of the neutral
  `progress::FLAG_0`, whose doc lists every reader.

## 12. Checks

- Every state's entry with and without flag 0x9C6, and the leaving-6
  store.
- C-U4 on every map of the `match`, both 0x13E and 0x13F, another map,
  flag 0x9C5 clear.
- The Glowbo hand-over steps 0..4 (unpaid / paid; not drawn; another
  held item); C-U13 at its times.
- C-U7's messages; 0x52 below and from state 14; 0x57 taken / not.
- The swap: state 14 out of the cylinder; 15 inside the box, stable or
  not; 16, 9, 10 the ease (each axis equal and different, zero yaw).
