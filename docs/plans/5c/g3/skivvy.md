# Plan: `actors::npc::skivvy` (from `ch/factory/workerdirty.c`, `ch/factory/workerwear.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-3 (2026-12-22):** checked against main (`PC_5c-3.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 39 of 39). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. Renamed in the rows to main's names: `talk_latched` (behaviour bit 30), `vec3::set_xz_direction` (was `func_800EEB9C`), `dialog_active`, `keep_out_of_cylinder` (was `deflect_projectiles`), `create_from_script` (was `emit_particles`), `step_timer` (was `countdown`), `main_player_set_control_lock_at` (was `set_main_player_control_lock_at`), `main_player_send_interrupt_from(InterruptId::WASH_WORKER, …)` (was `main_player_interrupt_with_marker`), `TrackedActor::track` (was `kit::link`), `of_marker` (was `actor_of_marker`), `MessageReplies::set_value`/`value` (were `set_float`/`float`), `ExpressionBlock::set_look_pause` (was `expression_entrypoint_18`, P2-24: 4a's name wins), `markers::set_draw_layer` (was `set_target_class`), message `DIALOG_AIM_YOURSELF`. Hooks and services follow rules 19/19a and D-W5-52 (the erratum above); game flags take gameflags.h's names where it has one (T8, 5-0 §4.3): N1. On main: `SkivvyWorld` (4d, `washing_machine::states`, with `not_ported!` bodies in `bt_game` that this unit fills), `InterruptId::WASH_WORKER`, `Message::OWNER_GONE`. The clothing 0x239 (spawned by C15) is an `actor_ids` constant (T7, 5-0 §4.3; as 5c-2).

Group 5c-3, unit 4 of 7. Group conventions, flag views, messages and
demand: `oogle_boogles.md` §0.

## 1. Summary

The six Skivvies of Grunty Industries (kind 0x170, placement variants
0x32..0x37 give the worker index) and their clothing (0x239). Washer
Banjo (form 0x40) talks a dirty Skivvy into the washing machine (4d T1
`washing_machine.md`), which drives the Skivvy through `SkivvyWorld`
(P2-169: entry points 1 to 3); the Skivvy passes the commands on to its
clothing by message 0x21. Washed Skivvies sparkle; when all six are
washed (flag 0x433) the last one's dialog 0x1350 gives jiggy 0x36. 39
functions: the Skivvy 30, the clothing 9.

## 2. Contract (ids C)

The Skivvy's data block 0 is `SkivvyBlock` (T2): the clothing's link
(word 0, the marker), the sparkle time (+8) and carry (+0xC), the stage
byte (+0x10, T1). Block 1 is the expression. The clothing's block 0 is
`ClothingBlock` (T5).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chfactoryworkerdirty_entrypoint_0`, `chfactoryworkerwear_entrypoint_0` | – | – | descriptors (the Skivvy: update C9, first update C6, on remove C7, message C14; the clothing: update C33, first update C31, on remove C32, message C37) | – | registry rows | – |
| C2 | `func_8080000C_chfactoryworkerdirty` (request clothing) | – | `defer_message(actor, 1)` (→ `AFTER_LOOP`) | – | – | – | – |
| C3 | `func_8080002C_chfactoryworkerdirty` (release clothing) | block link | `send_to_marker(link, OWNER_GONE, 0)`; link := none | the link sent without a test (a zero marker: the framework's own test) | – | – | – |
| C4 | `func_80800068_chfactoryworkerdirty` (command clothing) | – | link some → `send_to_marker(link, CLOTHING_COMMAND, command << 16 \| value as u16)` | the argument is two `s16` read as one word (big-endian: the command high; checked in the assembly) | – | – | – |
| C5 | `func_808000AC_chfactoryworkerdirty` (set stage) | block, `talk_latched` (behaviour bit 30) | **3** C2; `set_model_keeping_animation(0x83B, marker's)`; `play_animation(2)`; `play_one_shot`. **4, 5, 6** C4(1, 1 / 2 / 3). **7, 8** `play_animation(4)`; `set_model_keeping_animation(0x803)`; by the old stage: **6** C3, sparkle time := 8, carry := 0, C23, bit 30 := false; **1** ending → time 8, carry 0, else time 0; bit 30 := true; model 0x803 again. Then stage := the new one | K&R | stages of T1 | – | – |
| C6 | `func_8080025C_chfactoryworkerdirty` (first update) | block, target yaw | stage := 1; link := none; C18 and C20 and not ending and `collected_state(jiggy 0x36)` = 0 → point := position + 100 along the yaw (`vec3::set_xz_direction`; the yaw and 100 passed as bits [D]), `spawn_collectible(jiggy 0x36, point, 3, None)`; ending → C5(8); else C22 → C5(7); target yaw := yaw | – | – | – | – |
| C7 | `func_80800340_chfactoryworkerdirty` (on remove) | – | block 0 read (unused); C30 | – | – | – | – |
| C8 | `func_8080036C_chfactoryworkerdirty` | – | `play_one_shot` | – | – | – | – |
| C9 | `func_80800394_chfactoryworkerdirty` (update) | block, state | C28; state 2 → `play_one_shot` at 0.5 [D: bits]; stopped → `play_animation(3)`. Stage **1** not `dialog_active()` → at 0.13, 0.215, 0.27 or 0.34 C8; one-shot at 0.4 [D]; `keep_out_of_cylinder(position, 120, 0, 70, 0xA)`; C10. **2** deflect. **3** C5(4). **7, 8** no dialog and `has_passed(0.46)` → one-shot; time > 0 → carry += `remap_clamped(time, 0, 8, 0, 5)`; n := `truncate_to_i32(carry)` (§6.1 stop point); `create_from_script(position, None, 1, n, sparkle)`; carry −= n; `step_timer(time)`; deflect; C16; C11 | – | – | – | – |
| C10 | `func_8080061C_chfactoryworkerdirty` (talk, dirty) | Content T4, `talk_latched` | form 0x40 → record washer; C17 ≠ 0 → T4 washer's first dialog := its second; bit 30 := false. Else the plain record. `approach(position, record)`: 0x134C, 0x134D → `main_player_set_control_lock_at(1, position)`, C5(2); other some → lock at (1, position); none → nothing | the bit cleared as a byte mask on +0x74 (bit 30 of the word) | – | – | – |
| C11 | `func_80800700_chfactoryworkerdirty` (talk, clean) | Content T4 | T4 clean's first dialog := C18 ? 0x1350 : C21 = 1 ? 0x134F : 0x134E; `approach(position, record)` some → lock at (1, position) | – | – | – | – |
| C12 | `func_80800788_chfactoryworkerdirty` (dialog ended) | – | 0x134C, 0x134D → `set_main_player_control_lock(0)`, `main_player_send_interrupt_from(InterruptId::WASH_WORKER, own)`. 0x1350 → C24, lock 0, `spawn_collectible(jiggy 0x36, position, 0, None)`. Others lock 0 | – | – | – | – |
| C13 | `func_80800828_chfactoryworkerdirty` (dialog choice) | – | 0x134E → C21; else 0 | – | – | – | – |
| C15 | `func_80800864_chfactoryworkerdirty` (spawn clothing) | block link | `spawn_at_actor(0x239, actor)` (re-read [O8]); link := its marker (`TrackedActor::track`) | – | – | – | – |
| C14 | `func_808008A4_chfactoryworkerdirty` (message) | – | `AFTER_LOOP` → C15, → 0. `DIALOG_AIM_YOURSELF` → animation 0x35E ? framing 0 : 1 → `set_shot_scaled(framing, scale)`, 1. `DIALOG_ENDED` → C12, 1. `DIALOG_CHOICE` → C13. `RESOURCES_ACQUIRED` → C29, 1; `RELEASED` → C30, 1. Others 0 | – | – | – | – |
| C16 | `func_80800994_chfactoryworkerdirty` | – | `turn_yaw(0.3, 3, 300)` [D: bits] | `int` without `return` | – | – | – |
| C17 | `func_808009C0_chfactoryworkerdirty` | – | `progress_counter(0x42D, 6)` | no `return` in the C; the assembly returns the counter (checked) | – | – | – |
| C18 | `func_808009E4_chfactoryworkerdirty` | – | `progress_flag(0x433)` | – | – | – | – |
| C19 | `func_80800A04_chfactoryworkerdirty` | – | `placement_value()` − 0x32 | – | 0..5 | – | – |
| C20 | `func_80800A14_chfactoryworkerdirty` | – | `progress_counter(0x42D, 6)` = C19 + 1 | – | – | – | – |
| C21 | `func_80800A54_chfactoryworkerdirty` | – | the flags 0x42D..0x432 clear, counted (six reads in order) | – | – | – | – |
| C22 | `func_80800AB4_chfactoryworkerdirty` | – | C18 or flag 0x42D + C19 | – | – | – | – |
| C23 | `func_80800AF8_chfactoryworkerdirty` (mark washed) | – | set 0x42D + C19 (called without the actor [D]); counter (0x42D, 6) = 0x3F → set 0x433 | `int` without `return` | – | – | – |
| C24 | `func_80800B40_chfactoryworkerdirty` | – | `set_progress_counter(0x42D, C19 + 1, 6)` (the actor missing [D]) | overwrites the six flags with the reward worker's number (as the C; 0x433 stays set) | – | – | – |
| C25 | `chfactoryworkerdirty_entrypoint_1` (`set_wash_phase`) | – | `of_marker(worker)`; phase 1 → C5(3); 2 → C5(5); 3 → C5(6); 4 → C5(7); others nothing | worker `None`: the C reads through a null marker (O3: `expect`, the machine always passes its worker) | – | – | – |
| C26 | `chfactoryworkerdirty_entrypoint_2` (`pull_worker`) | – | `MessageReplies::set_vector(origin)`; `set_value(amount)`; C4(3, 0) | – | – | – | – |
| C27 | `chfactoryworkerdirty_entrypoint_3` (`spin_worker`) | – | `MessageReplies::set_value(speed)`; C4(2, 0) | – | – | – | – |
| C28 | `func_80800C98_chfactoryworkerdirty` (expression) | block 1 | present → animation 0x35D: `timer_within(0.4, 0.75)` [D: bits] → `ExpressionBlock::set_look_pause(1)`; other animations → the same call; `update_expression(own, None)` | – | – | – | – |
| C29 | `func_80800D48_chfactoryworkerdirty` | block 1 | none → `acquire_expression(1, 0x8F)`, `set_look_limits(60, 15)`, `set_range(1200)` [D: bits] | `s32` without `return` | – | – | – |
| C30 | `func_80800DB4_chfactoryworkerdirty` | block 1 | present → `release_expression(1)` | – | – | – | – |
| C31 | `func_80800100_chfactoryworkerwear` (first update) | block stage | stage := 0 | the C's comment calls it the despawn hook; the descriptor's slot is the first update | – | – | – |
| C32 | `func_80800124_chfactoryworkerwear` (on remove) | – | – (empty) | – | – | – | – |
| C33 | `func_8080012C_chfactoryworkerwear` (update) | block | mode **2** position := `lerp(start, target, progress)`; scale := `lerp(progress, start scale, 0.4)`. **3** roll += spin × frame. **4** `create_from_script(position, None, 1, 5, sparkle)`; as 2, y += `sin_degrees(progress × 180)` × 30 | – | modes of T6 | – | – |
| C34 | `func_8080000C_chfactoryworkerwear` (set mode) | block | **2** start scale := scale; start := position; `markers::set_draw_layer(1)`. **3** position := target; yaw := `normalize_degrees(yaw + 180)`; scale := 1. **4** roll := 0; scale := 0.4; `set_model_keeping_animation(0x83C)`. Then `play_animation(mode)` | K&R | – | – | – |
| C35 | `func_80800260_chfactoryworkerwear` (stage command) | block stage | stage := value; 1 → C34(2); 2 → C34(3); 3 → C34(4) | `int` without `return` | – | – | – |
| C36 | `func_808002E4_chfactoryworkerwear`, `func_80800320_chfactoryworkerwear` | block | target := `MessageReplies::vector()`; progress := `MessageReplies::value()` / spin := `value()` | – | – | – | – |
| C37 | `func_80800350_chfactoryworkerwear` (message) | – | `CLOTHING_COMMAND`: high half 1 → C35(low); 2 → C36 spin; 3 → C36 path. `OWNER_GONE` → `mark_marker_for_deletion(own)`. → 0 always | – | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random:
none.

### 2.1 Main items of the calls (plan check 5c-3, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the existing world-trait method's name, or a name main's services traits already use with the same parameters, or the port item's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item. The clothing's rows are the same table (both TUs). `set_wash_phase`, `pull_worker` and `spin_worker` (C25..C27) are main's world trait `washing_machine::states::SkivvyWorld`: `bt_game`'s `world/forward/actors_transformations.rs` holds `not_ported!` bodies that this unit replaces with calls to F25..F27.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800EFE50` | `bt_core::math::geometry::lerp` | no world | direct |
| `func_800F1214` | `bt_core::math::scalar::lerp` | no world | direct |
| `func_800F10B4` | `bt_core::math::scalar::remap_clamped` | no world | direct |
| `func_800136E4` | `bt_core::math::trig::normalize_degrees` | no world | direct |
| `func_80013970` | `bt_core::math::trig::sin_degrees` | no world | direct |
| `func_800EF04C` | `bt_core::math::vec3::add_assign` | no world | direct |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | no world | direct |
| `func_800EEB9C` | `bt_core::math::vec3::set_xz_direction` | no world | direct |
| `func_80100094` | `bt_game_core::actors::framework::array::Actor::local_data` | method of `Actor` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| `func_80106790` | `bt_game_core::actors::framework::array::ActorArray::of_marker` | method of `ActorArray` | direct (through `ActorWorld`) |
| `_subaddielink_entrypoint_1` | `bt_game_core::actors::framework::kit::link::TrackedActor::track` | method of `TrackedActor` | direct (a method of the kind's `TrackedActor` over the `Framework`) |
| `func_800FFA88` | `bt_game_core::actors::framework::manager::Framework::mark_marker_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `func_8010A800` | `bt_game_core::actors::framework::markers::set_draw_layer` | `&mut Framework` | direct (through `ActorWorld`) |
| `func_8010105C` | `bt_game_core::actors::framework::messages::MessageReplies::set_value` | method of `MessageReplies` | direct (through `ActorWorld`) |
| `func_80101010` | `bt_game_core::actors::framework::messages::MessageReplies::set_vector` | method of `MessageReplies` | direct (through `ActorWorld`) |
| `func_80101068` | `bt_game_core::actors::framework::messages::MessageReplies::value` | method of `MessageReplies` | direct (through `ActorWorld`) |
| `func_80101038` | `bt_game_core::actors::framework::messages::MessageReplies::vector` | method of `MessageReplies` | direct (through `ActorWorld`) |
| `func_8010114C` | `bt_game_core::actors::framework::messages::send_to_marker` | `ActorWorld` | direct |
| `func_80102BF8` | `bt_game_core::actors::framework::rotation::Actor::turn_yaw` | method of `Actor` | direct (through `ActorWorld`) |
| `func_801084B0` | `bt_game_core::actors::framework::spawn::spawn_at_actor` | `ActorWorld` | direct |
| `func_800D8FF8` | `bt_core::time::FrameTime::delta` | method of `FrameTime` | services: `DialogCameraWorld::frame_delta(&mut self) -> f32`; `EngineWorld::frame_time(&self) -> &FrameTime` |
| `func_800D9078` | `bt_core::time::FrameTime::step_timer` | method of `FrameTime` | services: `step_timer(&mut self, timer: &mut f32) -> bool` (the port item's name over `EngineWorld::frame_time`; not `StateMachineWorld::step_timer`, the player's) |
| `func_801022E4` | `bt_game_core::actors::framework::animation::playback::animation_id` | `AnimationWorld` | services: `animation_id(&mut self, actor: ActorIndex) -> i32` (as main's `AnimSlotServices`, `BeehiveServices`, `CharacterServices`) |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed(&mut self, actor: ActorIndex, time: f32) -> bool` (as main's `BeehiveServices`, `StatueServices`, `SwitchServices`) |
| `func_80101DDC` | `bt_game_core::actors::framework::animation::playback::is_stopped` | `AnimationWorld` | services: `is_stopped(&mut self, actor: ActorIndex) -> bool` (as main's `StatueServices`, `SwitchServices`, `TntServices`) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as main's `BatteryServices`, `BeehiveServices`, `CannonServices`) |
| `func_80102320` | `bt_game_core::actors::framework::animation::playback::timer_within` | `AnimationWorld` | services: `timer_within` (the port item's name) |
| `_suexpression_entrypoint_7` | `bt_game_core::actors::framework::expression::Actor::acquire_expression` | method of `Actor` | services: `acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16, yaw_limit: f32, pitch_limit: f32)` with `_12` (5a `jinjo`'s method, D-W5-52: the block is the handle table's); `set_range` (`_17`) on the block the services hand back, or one more method |
| `_suexpression_entrypoint_8` | `bt_game_core::actors::framework::expression::Actor::release_expression` | method of `Actor` | services: `release_expression(&mut self, actor: ActorIndex, slot: usize)` (5a `jinjo`, D-W5-52) |
| `_suexpression_entrypoint_12` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_limits` | method of `ExpressionBlock` | with `_7` (above); alone: services `set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32)` (5a `jinjo`) |
| `_suexpression_entrypoint_18` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_pause` | method of `ExpressionBlock` | services `set_expression_look_pause(&mut self, actor: ActorIndex, pause: u32)` (D-W5-52, as `set_expression_limits`) |
| `_suexpression_entrypoint_17` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_range` | method of `ExpressionBlock` | services `set_expression_range(&mut self, actor: ActorIndex, range: u32)` (D-W5-52, as `set_expression_limits`) |
| `_suexpression_entrypoint_10` | `bt_game_core::actors::framework::expression::update_expression` | `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` | services: `update_expression(&mut self, actor: ActorIndex, target: Option<&Vec3>)` (as main's `JinjoServices`) |
| `_subaddieaudioquick_entrypoint_3` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, time: f32, ) -> bool` (as main's `BatteryServices`, `FootwearServices`) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc)` (as main's `Area51GateServices`, `DumbwaiterServices`, `WallCrusherServices`) |
| `_subaddiedialog_entrypoint_7` | `bt_game_core::actors::framework::kit::talk::approach` | `ApproachWorld` | services: `approach(&mut self, actor: ActorIndex, point: &Vec3, dialog: &ApproachDialog) -> Option<u32>` (as main's `LobbyDoorServices`, `TempleDoorsServices`) |
| `func_801032B0` | `bt_game_core::actors::framework::model::set_model_keeping_animation` | `ResourceWorld` | services: `set_model_keeping_animation(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16` (as main's `DinoSwitchesServices`) |
| `func_80108B04` | `bt_game_core::actors::framework::spawn::defer_message` | `DeferredWorld` | services: `defer_message(&mut self, actor: ActorIndex, argument: u32)` (as main's `BillDrillServices`, `FlightPadServices`, `JiggyServices`) |
| `func_80090178` | `bt_game_core::actors::player::api::main_player::main_player_has_transformation_in` | `PlayersState` | services: `PlayerWorld::main_player_has_transformation_in(&mut self, transformations: TransformationMask) -> bool` |
| `func_800904F4` | `bt_game_core::actors::player::api::main_player::main_player_send_interrupt_from` | `PartyWorld + StateMachineWorld` | services: `PlayerWorld::main_player_send_interrupt_from( &mut self, interrupt: InterruptId, marker: Option<MarkerId>, ) -> InterruptReply` |
| `func_80090734` | `bt_game_core::actors::player::api::main_player::main_player_set_control_lock_at` | `PartyWorld + PlayerWorld` | services: `PlayerWorld::main_player_set_control_lock_at(&mut self, lock: ControlLock, target: Option<&Vec3>)` |
| `func_80090708` | `bt_game_core::actors::player::api::main_player::set_main_player_control_lock` | `PartyWorld + PlayerWorld` | services: `PlayerWorld::set_main_player_control_lock(&mut self, lock: ControlLock)` |
| `func_800D0B68` | `bt_game_core::collectibles::registry::collected_state` | `CollectibleServices` | services: `CollectiblesWorld::collected_state(&mut self, item: CollectibleRef) -> i32` |
| `func_800D1000` | `bt_game_core::collectibles::registry::spawn_collectible` | `CollectibleServices` | services: `CollectiblesWorld::spawn_collectible( &mut self, item: CollectibleRef, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>, )` |
| `_glcutDll_entrypoint_20` | `bt_game_core::subsystems::cutscene::director::ending_cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| `func_800C0638` | `bt_game_core::subsystems::dialog::Conversation::active` | method of `Conversation` | services: `DialogWorld::dialog_active(&mut self) -> bool` |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | services: `set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32)` (as main's `SignpostServices`, `StopNSwopServices`) |
| `_sudeflect_entrypoint_1` | `bt_game_core::subsystems::physics::deflect::keep_out_of_cylinder` | `DeflectWorld` | services: `keep_out_of_cylinder( &mut self, centre: &Vec3, y_max: f32, y_min: f32, radius: f32, mask: KeepOutMask, ) -> KeepOutMask` (as main's `BobPanelServices`, `SplitUpPadsServices`, `SwappyServices`) |
| `func_800DA564` | `bt_game_core::subsystems::progress::GameFlags::counter` | method of `GameFlags` | services: `ProgressWorld::progress_counter(&mut self, first: GameFlag, bits: i32) -> i32` |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800DA7A8` | `bt_game_core::subsystems::progress::GameFlags::set_counter` | method of `GameFlags` | services: `ProgressWorld::set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32)` |
| `func_800DA544` | `bt_game_core::subsystems::progress::GameFlags::set` | method of `GameFlags` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `func_800BBCB8` | `bt_render::particles::script::create_from_script` | no world | services: `create_from_script( &mut self, position: &Vec3, point: Option<&Vec3>, scale: f32, count: i32, script: ParticleScriptRef, )` (as main's `BreakServices`, `LinkGrillsServices`, `WashingMachineSwitchServices`) |


## 3. State (ids T)

T4 `SkivvyState { washer_talk, clean_talk }` in `Content::npc`: the two
approach records whose first dialog C10 and C11 write (K6; initial value
the ROM's).

## 4. Types (ids T)

Declared in `workers/p5/g5c3/src/npc/skivvy.rs`: T1 `SkivvyStage`
(DIRTY 1, IN_WASHER 2, UNDRESSING 3, CLOTHES_OFF 4, CLOTHES_PULLED 5,
CLOTHES_SPUN 6, WASHED 7, CREDITS 8), T2 `SkivvyBlock`, T3 `SkivvyData`,
T4 (§3), T5 `clothing::ClothingBlock`, T6 `clothing::modes` (HANGING 1,
FLYING 2, SPINNING 3, CLEAN 4), `messages::CLOTHING_COMMAND` (P1-01);
`Message::OWNER_GONE` (catalogue) and `InterruptId::WASH_WORKER`
(`washing_machine::states`) are on main.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chfactoryworkerdirty_entrypoint_0` | `skivvy_info` | ported | C1 | fixed |
| F2 | `func_8080000C_chfactoryworkerdirty` | `request_clothing` | ported | C2 | fixed |
| F3 | `func_8080002C_chfactoryworkerdirty` | `release_clothing` | ported | C3 | fixed |
| F4 | `func_80800068_chfactoryworkerdirty` | `command_clothing(link, command, value)` | ported | C4 | fixed |
| F5 | `func_808000AC_chfactoryworkerdirty` | `set_stage` | ported | C5 | fixed |
| F6 | `func_8080025C_chfactoryworkerdirty` | `first_update` | ported | C6 | fixed |
| F7 | `func_80800340_chfactoryworkerdirty` | `on_remove` | ported | C7 | fixed |
| F8 | `func_8080036C_chfactoryworkerdirty` | `step_sound` | ported | C8 | fixed |
| F9 | `func_80800394_chfactoryworkerdirty` | `update` | ported | C9 | fixed |
| F10 | `func_8080061C_chfactoryworkerdirty` | `talk_dirty` | ported | C10 | fixed |
| F11 | `func_80800700_chfactoryworkerdirty` | `talk_clean` | ported | C11 | fixed |
| F12 | `func_80800788_chfactoryworkerdirty` | `dialog_ended` | ported | C12 | fixed |
| F13 | `func_80800828_chfactoryworkerdirty` | `dialog_choice -> i32` | ported | C13 | fixed |
| F14 | `func_80800864_chfactoryworkerdirty` | `spawn_clothing` | ported | C15 | fixed |
| F15 | `func_808008A4_chfactoryworkerdirty` | `on_message` | ported | C14 | fixed |
| F16 | `func_80800994_chfactoryworkerdirty` | `turn_to_target` | ported | C16 | fixed |
| F17 | `func_808009C0_chfactoryworkerdirty` | `washed_mask -> i32` | ported | C17 | fixed |
| F18 | `func_808009E4_chfactoryworkerdirty` | `all_washed -> bool` | ported | C18 | fixed |
| F19 | `func_80800A04_chfactoryworkerdirty` | `worker_index -> i32` | ported | C19 | fixed |
| F20 | `func_80800A14_chfactoryworkerdirty` | `is_reward_worker -> bool` | ported | C20 | fixed |
| F21 | `func_80800A54_chfactoryworkerdirty` | `unwashed_count -> i32` | ported | C21 | fixed |
| F22 | `func_80800AB4_chfactoryworkerdirty` | `is_washed -> bool` | ported | C22 | fixed |
| F23 | `func_80800AF8_chfactoryworkerdirty` | `mark_washed` | ported | C23 | fixed |
| F24 | `func_80800B40_chfactoryworkerdirty` | `mark_reward_worker` | ported | C24 | fixed |
| F25 | `chfactoryworkerdirty_entrypoint_1` | `set_wash_phase(worker, phase)` | ported | C25 | fixed |
| F26 | `chfactoryworkerdirty_entrypoint_2` | `pull_worker(worker, origin, amount)` | ported | C26 | fixed |
| F27 | `chfactoryworkerdirty_entrypoint_3` | `spin_worker(worker, speed)` | ported | C27 | fixed |
| F28 | `func_80800C98_chfactoryworkerdirty` | `update_expression` | ported | C28 | fixed |
| F29 | `func_80800D48_chfactoryworkerdirty` | `acquire_expression` | ported | C29 | fixed |
| F30 | `func_80800DB4_chfactoryworkerdirty` | `release_expression` | ported | C30 | fixed |
| F31 | `chfactoryworkerwear_entrypoint_0` | `clothing::clothing_info` | ported | C1 | fixed |
| F32 | `func_8080000C_chfactoryworkerwear` | `clothing::set_mode` | ported | C34 | fixed |
| F33 | `func_80800100_chfactoryworkerwear` | `clothing::first_update` | ported | C31 | fixed |
| F34 | `func_80800124_chfactoryworkerwear` | `clothing::on_remove` (empty) | ported | C32 | fixed |
| F35 | `func_8080012C_chfactoryworkerwear` | `clothing::update` | ported | C33 | fixed |
| F36 | `func_80800260_chfactoryworkerwear` | `clothing::on_stage` | ported | C35 | fixed |
| F37 | `func_808002E4_chfactoryworkerwear` | `clothing::take_path` | ported | C36 | fixed |
| F38 | `func_80800320_chfactoryworkerwear` | `clothing::take_spin` | ported | C36 | fixed |
| F39 | `func_80800350_chfactoryworkerwear` | `clothing::on_message` | ported | C37 | fixed |

39 originals, 39 entries. 4d T1's `SkivvyWorld` (on main,
`washing_machine::states`) is implemented by `bt_game`'s world with
F25..F27 (the unit replaces the `not_ported!` bodies in
`world/forward/actors_transformations.rs`) (signatures as T5 of `washing_machine.md`:
`Option<MarkerId>`, `&Vec3`, `f32`).

## 6. The cut

`skivvy.rs` (the mapping's one target for both TUs) declares
`clothing`, the clothing's own kind in `skivvy/clothing.rs` (a file, as
`bovina/flies.rs`: Q-PC3-4, D-W5-96; the mapping puts both TUs on
`skivvy`: the child module keeps the two kinds' hooks apart, no other
change). `SkivvyData` and T4 in `Content::npc`. 696
lines of C.

## 7. Idioms

- C4's packed argument as `(command as i32) << 16 | (value as u16) as
  i32` in one place; C37 splits it the same way (the adapter checks the
  word).
- The worker flags as `GameFlag(0x42D + index)` with the index from
  C19; the six-bit counter over the same flags is 4b's
  `progress_counter` (C17, C20, C23, C24).

## 8. Names (ids N)

N1 flags 0x42D..0x432 (T8: gameflags.h's `PROGRESS_GI_SKIVVY_WASHED_OUTSIDE`,
`_FLOOR_5`, `_FLOOR_2_PATH`, `_BOILER`, `_QUARTERS`, `_NEAR_CRUSHER`; the
code uses the first as the base), 0x433 (`GI_ALL_SKIVVIES_WASHED`; none in
gameflags.h).
N2 jiggy 0x36. N3 models 0x803 (clean), 0x83B (undressed), 0x83C (the
clean clothing). N4 messages `skivvy::messages::CLOTHING_COMMAND` 0x21
(a module constant of the sending module, P1-01; 5c-1's
`jamjars::messages::MOVE_TABLE` is its own), `Message::OWNER_GONE` 0x2C (the
catalogue, P1-03). N5 `InterruptId::WASH_WORKER` (on main, 4d T1).
Form 0x40 (Washer) as 4c's constant.

## 9. For the specification and the adapter

- C9: the sparkle count is a stop point (float to int); the adapter
  records n per frame.
- C24 overwrites the six flags with a number (the C's behaviour); the
  specification keeps it, the save shows it.
- C31/C32: the descriptor slots decide (first update clears the stage).

## 10. Considered and rejected

- Merging C29/C30 with the guard's and 5c-2's `boggy_kids::common` (N-12
  across groups): the release is an exact copy, the acquire differs by
  literals (model 0x8F, range 1200); kept per kind (group report).
- A separate `skivvy_clothing` module path outside `skivvy`: the
  mapping names one target.

## 11. Open questions

- **Q-5c3-7** (message ids, with 5c-1, 5c-2, 5c-5): 0x21 and 0x2C named per
  receiver.
  **Answered (2026-12-12, P1-01):** module constants per meaning,
  declared by the defining module: 0x21 is
  `skivvy::messages::CLOTHING_COMMAND` (the sender's), 0x11
  `bovina::messages::FLY_NEAR` (the flies' module is Bovina's), 0x0C
  `piglets::messages::LINE_REQUEST` (the receiver's: the sender is
  outside the group); 0x2C keeps the global `OWNER_GONE` (P1-03).
- **Q-5c3-10** (D-items): `MessageReplies` float pair `func_8010105C` /
  `func_80101068` and `_suexpression_entrypoint_18` have no plan name;
  provisional `set_float`, `float`, `hold_look`.
  **Answered (2026-12-12, P2-24):** the names go into 4a's blocks as (P)
  (wave-4 change: part A's work item); 4a's names win where its plans
  have them.
- **Q-PC3-4** (plan check 5c-3): the clothing in an inline module, or a
  file? Main has no inline kind modules.
  **Answered (provisional, D-W5-96, 2026-12-22):** a file:
  `skivvy.rs` declares `clothing`, which lives in `skivvy/clothing.rs`
  (as `bovina/flies.rs`; the module path and the mapping stay as they
  are).

## 12. Checks

- [x] 39 functions, 39 entries
- [x] random draws: none
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/skivvy.rs`); `cargo check` passes
