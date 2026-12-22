# Plan: `actors::npc::tiptup` (from `ch/tiptup.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-3 (2026-12-22):** checked against main (`PC_5c-3.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 25 of 25). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. Renamed in the rows to main's names: `keep_out_of_cylinder` (was `deflect_projectiles`), `reset_activity_radius`, `FrameCounter::masked` (was `func_8001210C`), `follower_parameter` (was `path_progress`), `follow_path` (the path step), `kit::audio::stop_source`, `KitScripts::new_one_shot`, `run_sound_script` (was `play_row_at`), `add_emitter`/`spawn_particles` (were `particle_emitter`/`release_emitter`), `drawn_point_or_position` (was `skeleton_3`), `set_collidable`, `ActorArray::of_marker` (was `actor_of_marker`), `start_dialog` (was `say`), `CurvePoint::evaluate`, `player_standing_on`, `send_interrupt_from`, `throw_from` (was `func_800F77E8`), messages `DIALOG_AIM_YOURSELF`, `DIALOG_FRAME_SHOT`, `DONE_WITH_EGG` (was `HATCH`, D-W5-26). Hooks and services follow rules 19/19a and D-W5-52 (the erratum above); game flags take gameflags.h's names where it has one (T8, 5-0 §4.3; 0xBC..0xBE have none, `PC_5c-3.md` §4). C11..C15 wrap 5c-5's `actors::npc::jolly_roger::dialog_shot` (D-W5-80) with its §8 API (`PC_5c-5.md`): `DialogShotServices`, `ShotPhase`, `ShotParams`, F-S3 with `speaker`, F-S4 with `after`. Interrupt 0x53 has no public constant on main (kazooie `hatch.rs` uses the number, 5a-5's `stop_n_swop` eggs a private constant): the first lander of this unit and 5c-2 `alien_kids` adds P2-29's `INTERRUPT_LIFT` (D-W5-78 form; `PC_5c-3.md` §5). Actor ids another kind spawns, sends to or searches for are `actor_ids` constants (T7, 5-0 §4.3; as 5c-2): Tiptup 0x358 and the baby 0x359 (`first_of_id` in C3, C18, C23).

Group 5c-3, unit 5 of 7. Group conventions, flag views, messages and
demand: `oogle_boogles.md` §0.

## 1. Summary

Tiptup (0x358) in Jolly Roger's Lagoon asks for his egg to be hatched;
the egg (0x35A) asks the player standing on it to hatch it (interrupt
0x53, answered by Kazooie's hatch state, which sends `DONE_WITH_EGG`); the baby
turtle (0x359) comes out, Tiptup frames the scene, the player shoots
the baby with an egg, Tiptup dives and swims off along a path and jiggy
0x20 appears on the dialog step. 25 functions in one module (the
mapping's target `tiptup`), with the baby's and the egg's hooks in the
modules `baby` and `egg` (files `tiptup/baby.rs`, `tiptup/egg.rs`).

## 2. Contract (ids C)

Tiptup's local block is `TiptupLocal` (T1): the loop sound's source
(byte +0x28) and the shot phase (+0x2C). The baby's and the egg's local
block is `DrawnPointLocal` (T2: bone 4's drawn point). All three keep
their section in `kind_value` (ids 8..0) and link by `partner` (+0x3C):
Tiptup → baby, baby → Tiptup, egg → baby.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chtiptup_entrypoint_0`, `chtiptup_entrypoint_1`, `chtiptup_entrypoint_2` | – | – | descriptors: Tiptup (update the standard, alternative update C2, on remove C4, first update C3, message C5); baby (standard update, alternative update C16, first update C17, message C18, the standard `func_80108ED0` slot); egg (update and alternative update C21, first update C22, message C23) | – | registry rows | – |
| C2 | `func_80800024_chtiptup` (Tiptup alternative update) | state, timer | `keep_out_of_cylinder(position, 250, 0, 70, 0xE)`; C10. **1** C6. **4** one-shot at 0.7 → C9(position, position, 8, 1.5, row); stopped → `play_animation(5)`, `reset_activity_radius(actor, true)`. **5** not `at_path_end` and `count_down_repeating(timer, 2.4)` → one-shot; `frame_counter().masked(3)` zero → extra := `follower_parameter` < 0.45 ? none : row; point := position + 50 along the yaw, y − 40; C9(position, point, 3, 1, extra); `follow_path`; `update_loop_sound(position, not at_path_end, row)` | – | states of T4 | – | – |
| C3 | `func_80800200_chtiptup` (Tiptup first update) | `kind_value`, partner | `is_spawned(jiggy 0x20)` and not ending → `mark_for_deletion`, return; section := `section_of`; `probe_section_floor(section, false)`; baby := `first_of_id(0x359)` → partner := its marker; `set_path_speed(400)`; ending → `play_animation(6)` | – | – | – | – |
| C4 | `func_808002C8_chtiptup` (on remove) | local source | source := `kit::audio::stop_source(source)` | `s32` without `return` | – | – | – |
| C5 | `func_808002F4_chtiptup` (Tiptup message) | local | `DIALOG_ENDED` → C8. `DIALOG_STEP` → C7. `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`. `DIALOG_FRAME_SHOT` → C11. `SHOT_END` arg 4 → C12, `mark_marker_for_deletion(partner)`, `mark_for_deletion(own)`, → 4; other args → 3. `ACTIVATED` → source := 0. `RESOLVE_DIALOG` low half 1, 3 → flag 0xBD ? 0xFF8 : 0xFF7; 2 → 0xBD ? 0xFF8 : 0x104F; others → 0. `RESOURCES_ACQUIRED`, `_RELEASED` → 1. Others 0; handled 1 | – | – | – | – |
| C6 | `func_808004C4_chtiptup` (talk on approach) | – | `approach_by_form(position, rules, texts)` some and role ≠ `OTHER_FORM` → C13(2, 0) | – | – | – | – |
| C7 | `func_80800534_chtiptup` (dialog step) | – | C15(0x40, 0); `spawn_collectible(jiggy 0x20, None, 0, None)` (on every step: no dialog test, as the C) | `s32` without `return` | – | – | – |
| C8 | `func_80800578_chtiptup` (dialog ended) | state | 0xFFA → `set_control_lock(main, 0)` (`main_player` gets the actor, unread [D]), `play_animation(4)`, C14(4, 0x30). Others → phase ≠ 0 → C12; `play_animation(flag 0xBE ? 3 : 1)` | K&R `int` without `return` | – | – | – |
| C9 | `func_80800614_chtiptup` (bubbles) | – | emitter := `add_emitter(capacity)` (`EmitterManager::add`); `run_particle_script(emitter, from, to, speed, bubbles)`; extra some → the same with extra; `spawn_particles(emitter, count)` (`Emitter::spawn`) | – | – | – | – |
| C10 | `func_80800694_chtiptup` (animation sounds) | local source | `animation_id()` (the actor missing [D]): 0x18A → one-shots at 0.7, 0.35; one at any. 0x189 → `first_passed(marks)` → source := source or a new one (`KitScripts::new_one_shot`); `run_sound_script(source, position, row)` | – | – | – | – |
| C11..C15 | `func_80800774_chtiptup`, `func_808007CC_chtiptup`, `func_80800808_chtiptup`, `func_808008B4_chtiptup`, `func_80800934_chtiptup` | local shot | 5c-5's F-S5, F-S1, F-S2, F-S3, F-S4 with jolly's phase-3 arms; owner 0x16; F-S3 with `speaker: None`; the pod calls with an unread extra argument [D]. **F-S4 stores 3 (`HELD`) where jolly's stores 1**: Tiptup passes `after: HELD` (P1-04, Q-5c3-1 (a)) | – | – | – | – |
| C16 | `func_808009B4_chtiptup` (baby alternative update) | state, flags, local | bone 4's point (`drawn_point_or_position`) found → `place_shadow(point, 0.8)`. **1** return (no tail). **2** C19; stopped → `play_animation(3)`, collidable on (`set_collidable`), Tiptup := `of_marker(partner)`, `set_control_lock(main, 0)`, `start_dialog(Tiptup, 0xFF9, 0xC, Tiptup's position, 0x54)`. **3, 7** `has_passed(0.2)` → `kind_latch_2` toggled; set → one-shot. **4** one-shot at 0.4; stopped → `play_animation(5)`, `reset_activity_radius(actor, true)`, set flag 0xBE, Tiptup: `play_animation(3)`, one-shot, C13(Tiptup, 3, 1), `start_dialog(0xFFA, 0x46, …, 0x54)`, `reset_activity_radius(actor, true)`. **5** C20; `set_path_speed(CurvePoint::evaluate(speeds, timer) × 200)`; `follow_path_to_end`. **6** C19; stopped → 7. Tail: `attack_on(main, own)` ≠ 1 → `push_out_of_sphere(main, point, 0, 30)` | – | – | – | – |
| C17 | `func_80800C70_chtiptup` (baby first update) | `kind_value`, visible | flag 0xBE and not ending → `mark_for_deletion`; else section, probe floor; ending → 6; flag 0xBD → 3, collidable on; else 1, `set_active(false)`, `visible` := false; `set_snap_to_floor`; `set_shadow_at_spawn(true)` | K&R | – | – | – |
| C18 | `func_80800D78_chtiptup` (baby message) | partner | `SHOT` → `set_control_lock_at(main, 2, position)`, collidable off, `play_animation(4)`, `reset_activity_radius(actor, true)`, `start_track(0xE)`, 1. `ACTIVATED` → Tiptup found → partner := its marker; 1. Others 0 | – | – | – | – |
| C19 | `func_80800E2C_chtiptup` | – | one-shots at the point at 0.02, 0.14; one at any | `int` without `return` | – | – | – |
| C20 | `func_80800E9C_chtiptup` (swim effects) | timer | `count_down_repeating(timer, 2.2)` → one-shot at the point; one-shot at 0.1 → three points (the point's x, z with the position's y): mid + 20 along the yaw, y − 10; left and right + 10 along yaw ± 70; C9(left, mid, 1, 0.5, row), C9(right, mid, …) | – | – | – | – |
| C21 | `func_80800FE8_chtiptup` (egg update) | state | bone 4's point (`drawn_point`) → `place_shadow(point, 1)`. **1** slot := `player_standing_on(own)`; ≠ −1 → `send_interrupt_from(slot, INTERRUPT_LIFT, own)` (P2-29's name; not on main, §4); return. **2** stopped → `play_animation(3)`, set flag 0xBD. **3** `push_out_of_sphere(main, point, 30, 80)` | – | – | – | – |
| C22 | `func_808010CC_chtiptup` (egg first update) | `kind_value` | section := `section_of` (called without the actor [D]); probe floor; ending → 4, return; flag 0xBD → collidable off, 3; else `set_prop_flag`, 1 | – | – | – | – |
| C23 | `func_80801180_chtiptup` (egg message) | partner | `DONE_WITH_EGG` → target := position + 150 along yaw + 40; `throw_from(main, target, …)` (`state_machine::requests::throw_from`); `set_control_lock_at(main, 2, position)`; `play_animation(2)`; collidable off; baby := `of_marker(partner)`, Tiptup := baby's partner; `clear_prop_flag`; baby: `play_animation(2)`, `set_active(true)`, `visible` := true; set flag 0xBC; C14(Tiptup, 0xB, 0x820). `ACTIVATED` → partner := the baby's marker or none. `SHOT` → Tiptup found in state 1 → `start_dialog(Tiptup, 0x1045, 0xE, …, 0x54)`, `play_animation(Tiptup, 2)`. Others 0; handled 1 | the partner unwrapped: the baby is placed with the egg (O3 note) | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random: none (C2's
`FrameCounter::masked(3)` is a frame test, no draw).

### 2.1 Main items of the calls (plan check 5c-3, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the existing world-trait method's name, or a name main's services traits already use with the same parameters, or the port item's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item. The pod and dialog-camera calls are made only in the merged shot wrappers (C11..C15) and C5's `DIALOG_AIM_YOURSELF` arm: they are 5c-5's `DialogShotServices` methods (`PC_5c-5.md` §8), which `TiptupServices` extends.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800F3780` | `bt_core::math::curve_lookup::CurvePoint::evaluate` | no world (a table and a value) | direct |
| `func_800EF1B8` | `bt_core::math::vec3::add_assign_xz_direction` | no world | direct |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | no world | direct |
| `func_800EFA4C` | `bt_core::math::vec3::set` | no world | direct |
| `func_80106790` | `bt_game_core::actors::framework::array::ActorArray::of_marker` | method of `ActorArray` | direct (through `ActorWorld`) |
| `func_80103110` | `bt_game_core::actors::framework::body::Actor::set_active` | method of `Actor` | direct (through `ActorWorld`) |
| `_subaddiefind_entrypoint_2` | `bt_game_core::actors::framework::kit::find::first_of_id` | no world | direct (through `ActorWorld`) |
| `_subaddieDll_entrypoint_4` | `bt_game_core::actors::framework::kit::util::reset_activity_radius` | `ActorWorld` | direct; a services method `reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool)` where the case cannot hold the kind's descriptor (D-W5-52, 5a `jinjo`, `bubble_elevator`) |
| `func_800FFAB0` | `bt_game_core::actors::framework::manager::Framework::mark_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `func_800FFA88` | `bt_game_core::actors::framework::manager::Framework::mark_marker_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `func_8010A624` | `bt_game_core::actors::framework::markers::clear_prop_flag` | `ActorWorld` | direct |
| `func_8010A570` | `bt_game_core::actors::framework::markers::set_collidable` | `ActorWorld` | direct |
| `func_8010A590` | `bt_game_core::actors::framework::markers::set_collidable` | `ActorWorld` | direct |
| `func_8010A63C` | `bt_game_core::actors::framework::markers::set_prop_flag` | `ActorWorld` | direct |
| `func_800FC660` | `bt_audio::music::tracks::Music::start_track_at` | method of `Music` | services: `MusicWorld::start_track(&mut self, track: i32)` |
| `func_800C4350` | `bt_audio::sfx::script::SoundSources::run_script` | method of `SoundSources` | services: `SoundWorld::run_sound_script( &mut self, source: Option<SourceId>, position: Option<&Vec3>, script: Option<SoundScriptRef>, ) -> Option<SourceId>` |
| `func_8001210C` | `bt_core::time::FrameCounter::masked` | method of `FrameCounter` | services: `EngineWorld::frame_counter(&self) -> &FrameCounter` |
| `func_800D9154` | `bt_core::time::FrameTime::count_down_repeating` | method of `FrameTime` | services: `count_down_repeating(&mut self, timer: &mut f32, period: f32) -> bool` (the port item's name over `EngineWorld::frame_time`) |
| `func_801022E4` | `bt_game_core::actors::framework::animation::playback::animation_id` | `AnimationWorld` | services: `animation_id(&mut self, actor: ActorIndex) -> i32` (as main's `AnimSlotServices`, `BeehiveServices`, `CharacterServices`) |
| `func_80101E4C` | `bt_game_core::actors::framework::animation::playback::first_passed` | `AnimationWorld` | services: `first_passed(&mut self, actor: ActorIndex, times: &[f32]) -> Option<usize>` (as main's `BeehiveServices`, `PickupKindsServices`) |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed(&mut self, actor: ActorIndex, time: f32) -> bool` (as main's `BeehiveServices`, `StatueServices`, `SwitchServices`) |
| `func_80101DDC` | `bt_game_core::actors::framework::animation::playback::is_stopped` | `AnimationWorld` | services: `is_stopped(&mut self, actor: ActorIndex) -> bool` (as main's `StatueServices`, `SwitchServices`, `TntServices`) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as main's `BatteryServices`, `BeehiveServices`, `CannonServices`) |
| `func_80101F24` | `bt_game_core::actors::framework::animation::playback::timer` | `AnimationWorld` | services: `animation_timer(&mut self, actor: ActorIndex) -> f32` (as main's `BatteryServices`, `BeehiveServices`, `CannonServices`) |
| `_subaddieaudioquick_entrypoint_1` | `bt_game_core::actors::framework::kit::audio::KitScripts::new_one_shot` | method of `KitScripts` | services: `new_one_shot` (the port item's name) |
| `_subaddieaudioquick_entrypoint_4` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at_any` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at_any( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, times: &[f32], ) -> bool` (as main's `FootwearServices`) |
| `_subaddieaudioquick_entrypoint_3` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, time: f32, ) -> bool` (as main's `BatteryServices`, `FootwearServices`) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc)` (as main's `Area51GateServices`, `DumbwaiterServices`, `WallCrusherServices`) |
| `_subaddieaudioloop_entrypoint_3` | `bt_game_core::actors::framework::kit::audio::stop_source` | `SoundWorld` | services: `stop_source` (the port item's name) |
| `_subaddieaudioloop_entrypoint_4` | `bt_game_core::actors::framework::kit::audio::update_loop_sound` | `ActorWorld + SoundWorld` | services: `update_loop_sound( &mut self, actor: ActorIndex, position: &Vec3, enable: bool, sound: SoundDesc, ) -> bool` (as main's `BatteryServices`, `DumbwaiterServices`, `SpellServices`) |
| `_subaddiesect_entrypoint_2` | `bt_game_core::actors::framework::kit::section::probe_section_floor` | `ActorWorld + SpatialWorld` | services: `probe_section_floor(&mut self, actor: ActorIndex, section: i32, snap_to_floor: bool) -> bool` (as main's `BeehiveServices`, `MovePadsServices`, `NestsServices`) |
| `_subaddiesect_entrypoint_1` | `bt_game_core::actors::framework::kit::section::section_of` | `ActorWorld + SpatialWorld` | services: `section_of(&mut self, actor: ActorIndex) -> i32` (as main's `BeehiveServices`, `GlowboServices`, `MovePadsServices`) |
| `_subaddieskeleton_entrypoint_3` | `bt_game_core::actors::framework::kit::skeleton::drawn_point_or_position` | `ActorWorld + EngineWorld` | services: `drawn_point_or_position` (the port item's name) |
| `_subaddieskeleton_entrypoint_2` | `bt_game_core::actors::framework::kit::skeleton::drawn_point` | `ActorWorld + EngineWorld` | services: `drawn_point(&mut self, actor: ActorIndex, point: i32) -> Option<Vec3>` (as main's `BatteryServices`) |
| `_subaddiedialog_entrypoint_8` | `bt_game_core::actors::framework::kit::talk::approach_by_form` | `ApproachWorld` | services: `approach_by_form( &mut self, actor: ActorIndex, point: &Vec3, rules: &ApproachRules, texts: &[FormDialog], ) -> Option<u32>` (as main's `SuperstashServices`) |
| `_subaddiedialog_entrypoint_9` | `bt_game_core::actors::framework::kit::talk::role_of_dialog` | `ActorWorld + PlayerWorld + PartyWorld` | services: `role_of_dialog` (the port item's name) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog( &mut self, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16, ) -> u32` (as main's `BatteryDoorServices`, `BubbleElevatorServices`, `JiggyServices`) |
| `_chbadshad_entrypoint_1` | `bt_game_core::actors::framework::shadow::place_shadow` | `ShadowWorld` | services: `place_shadow` (the port item's name) |
| `func_800F52B8` | `bt_game_core::actors::player::abilities::attack_on` | `PlayersState + AbilityActionsWorld` | services: `PlayerWorld::attack_on(&mut self, player: PlayerSlot, target: Option<MarkerId>) -> AttackKind` |
| `func_800F4F34` | `bt_game_core::actors::player::api::actions::push_out_of_sphere` | `PlayersState + BySlotServices` | services: `PlayerWorld::push_out_of_sphere( &mut self, player: PlayerSlot, centre: &Vec3, height: f32, radius: f32, ) -> bool` |
| `func_800F8300` | `bt_game_core::actors::player::lifecycle::Player::set_control_lock_at` | method of `Player` | services: `PlayerWorld::set_control_lock_at(&mut self, player: PlayerSlot, lock: ControlLock, target: Option<&Vec3>)` |
| `func_800F82D4` | `bt_game_core::actors::player::lifecycle::Player::set_control_lock` | method of `Player` | services: `PlayerWorld::set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock)` |
| `func_800F54E4` | `bt_game_core::actors::player::party::roster::Players::main` | method of `Players` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `_plsu_entrypoint_3` | `bt_game_core::actors::player::party::roster::Players::slot_standing_on` | method of `Players` | services: `PartyWorld::player_standing_on(&mut self, marker: MarkerId) -> PlayerSlot` |
| `func_800F7BC8` | `bt_game_core::actors::player::state_machine::requests::send_interrupt_from` | `SendBounds` | services: `StateMachineWorld::send_interrupt_from( &mut self, player: PlayerSlot, interrupt: InterruptId, marker: Option<MarkerId>, ) -> InterruptReply` |
| `func_800F77E8` | `bt_game_core::actors::player::state_machine::requests::throw_from` | `SendBounds` | services: `StateMachineWorld::throw_from( &mut self, player: PlayerSlot, point: &Vec3, speed: f32, fall: f32, strong: bool, ) -> bool` |
| `func_800D0A9C` | `bt_game_core::collectibles::registry::is_spawned` | `CollectibleServices` | services: `CollectiblesWorld::is_spawned(&mut self, item: CollectibleRef) -> bool` |
| `func_800D1000` | `bt_game_core::collectibles::registry::spawn_collectible` | `CollectibleServices` | services: `CollectiblesWorld::spawn_collectible( &mut self, item: CollectibleRef, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>, )` |
| `_capod_entrypoint_2` | `bt_game_core::subsystems::camera::pod::main_enter_pod` | `PodWorld` | `DialogShotServices::main_enter_pod` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_3` | `bt_game_core::subsystems::camera::pod::main_leave_pod` | `PodWorld` | `DialogShotServices::main_leave_pod` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_7` | `bt_game_core::subsystems::camera::pod::main_set_dialog_shot` | `PodWorld` | `DialogShotServices::main_set_dialog_shot` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_8` | `bt_game_core::subsystems::camera::pod::main_set_pod_camera_kind` | `PodWorld` | `DialogShotServices::main_set_pod_camera_kind` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_20` | `bt_game_core::subsystems::camera::pod::main_start_fixed_camera` | `PodWorld` | `DialogShotServices::main_start_fixed_camera` (PC_5c-5 §8; the unit's services trait extends it) |
| `_capod_entrypoint_6` | `bt_game_core::subsystems::camera::pod::main_start_node_camera` | `PodWorld` | `DialogShotServices::main_start_node_camera` (PC_5c-5 §8; the unit's services trait extends it) |
| `_glcutDll_entrypoint_20` | `bt_game_core::subsystems::cutscene::director::ending_cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| `_gcdialogcamera_entrypoint_0` | `bt_game_core::subsystems::dialog::camera::ShotCode::dialog_camera_takes` | method of `ShotCode` | `DialogShotServices::dialog_camera_takes` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_8` | `bt_game_core::subsystems::dialog::camera::place_at_player` | `DialogCameraBounds` | `DialogShotServices::place_at_player` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_5` | `bt_game_core::subsystems::dialog::camera::set_shot_direction` | `DialogCameraBounds` | `DialogShotServices::set_shot_direction` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_4` | `bt_game_core::subsystems::dialog::camera::set_shot_position` | `DialogCameraBounds` | `DialogShotServices::set_shot_position` (PC_5c-5 §8; the unit's services trait extends it) |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | `DialogShotServices::set_shot_scaled` (PC_5c-5 §8; the unit's services trait extends it) |
| `func_80105A5C` | `bt_game_core::subsystems::paths::follower::at_path_end` | `ActorWorld + PathState` | services: `at_path_end` (the port item's name) |
| `func_80105854` | `bt_game_core::subsystems::paths::follower::follow_path_to_end` | `PathsEnv` | services: `follow_path_to_end` (the port item's name) |
| `func_80105834` | `bt_game_core::subsystems::paths::follower::follow_path` | `PathsEnv` | services: `PathWorld::follow_path(&mut self, actor: ActorIndex)` |
| `func_80105AE8` | `bt_game_core::subsystems::paths::follower::follower_parameter` | `ActorWorld + PathState` | services: `follower_parameter` (the port item's name) |
| `func_80105A9C` | `bt_game_core::subsystems::paths::follower::set_path_speed` | `ActorWorld + PathState` | services: `set_path_speed(&mut self, actor: ActorIndex, speed: f32)` (as main's `LightDemonServices`) |
| `func_80105BAC` | `bt_game_core::subsystems::paths::follower::set_snap_to_floor` | `ActorWorld + PathState` | services: `set_snap_to_floor` (the port item's name) |
| `_sudeflect_entrypoint_1` | `bt_game_core::subsystems::physics::deflect::keep_out_of_cylinder` | `DeflectWorld` | services: `keep_out_of_cylinder( &mut self, centre: &Vec3, y_max: f32, y_min: f32, radius: f32, mask: KeepOutMask, ) -> KeepOutMask` (as main's `BobPanelServices`, `SplitUpPadsServices`, `SwappyServices`) |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800DA544` | `bt_game_core::subsystems::progress::GameFlags::set` | method of `GameFlags` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `func_800BA22C` | `bt_render::particles::emitter::Emitter::spawn` | method of `Emitter` | services: `spawn_particles(&mut self, emitter: EmitterId, count: i32)` (as main's `AmbientServices`, `BillDrillServices`, `BreakServices`) |
| `func_800B53A4` | `bt_render::particles::manager::EmitterManager::add` | method of `EmitterManager` | services: `add_emitter(&mut self, capacity: i32) -> EmitterId` (as main's `AmbientServices`, `BreakServices`, `DroneSparkleServices`) |
| `func_800BABB8` | `bt_render::particles::script::run_script` | no world | services: `run_particle_script( &mut self, emitter: EmitterId, position: Option<&Vec3>, point: Option<&Vec3>, scale: f32, script: ParticleScriptRef, ) -> EmitterId` (as main's `BreakServices`, `JiggyServices`, `PerspexBoxServices`) |

## 3. State (ids T)

None in `Content`.

## 4. Types (ids T)

Declared in `workers/p5/g5c3/src/npc/tiptup.rs`: T1 `TiptupLocal`, T2
`DrawnPointLocal`, T3 `TiptupData`, T4 `states` (WAITING 1, EGG_SHOT 2,
PROUD 3, DIVES 4, SWIMS_OFF 5, CREDITS 6), `baby::states` (IN_EGG 1,
HATCHING 2, HATCHED 3, SHOT 4, SWIMS 5, CREDITS 6, CREDITS_IDLE 7),
`egg::states` (WHOLE 1, HATCHING 2, SHELL 3, CREDITS 4), `TIPTUP_SHOT`
(owner 0x16). Interrupt 0x53 is P2-29's `INTERRUPT_LIFT`, not on main:
the first lander of this unit and 5c-2 `alien_kids` adds it beside
kazooie `hatch.rs` (the receiver; `PC_5c-3.md` §5), the other imports it.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1..F3 | `chtiptup_entrypoint_0`, `chtiptup_entrypoint_1`, `chtiptup_entrypoint_2` | `tiptup_info`, `baby_info`, `egg_info` | ported | C1 | fixed |
| F4 | `func_80800024_chtiptup` | `alternative_update` | ported | C2 | fixed |
| F5 | `func_80800200_chtiptup` | `first_update` | ported | C3 | fixed |
| F6 | `func_808002C8_chtiptup` | `on_remove` | ported | C4 | fixed |
| F7 | `func_808002F4_chtiptup` | `on_message` | ported | C5 | fixed |
| F8 | `func_808004C4_chtiptup` | `talk_on_approach` | ported | C6 | fixed |
| F9 | `func_80800534_chtiptup` | `dialog_step` | ported | C7 | fixed |
| F10 | `func_80800578_chtiptup` | `dialog_ended` | ported | C8 | fixed |
| F11 | `func_80800614_chtiptup` | `emit_bubbles` | ported | C9 | fixed |
| F12 | `func_80800694_chtiptup` | `animation_sounds` | ported | C10 | fixed |
| F13 | `func_80800774_chtiptup` | `answer_dialog_shot` → F-S5 | merged | C11 | fixed |
| F14 | `func_808007CC_chtiptup` | `end_shot` → F-S1 | merged | C12 | fixed |
| F15 | `func_80800808_chtiptup` | `frame_for_dialog` → F-S2 | merged | C13 | fixed |
| F16 | `func_808008B4_chtiptup` | `start_node_shot` → F-S3(…, None) | merged | C14 | fixed |
| F17 | `func_80800934_chtiptup` | `start_fixed_shot` → F-S4(…, after: `HELD`) (P1-04) | merged | C15 | fixed |
| F18 | `func_808009B4_chtiptup` | `baby::alternative_update` | ported | C16 | fixed |
| F19 | `func_80800C70_chtiptup` | `baby::first_update` | ported | C17 | fixed |
| F20 | `func_80800D78_chtiptup` | `baby::on_message` | ported | C18 | fixed |
| F21 | `func_80800E2C_chtiptup` | `baby::hatch_sounds` | ported | C19 | fixed |
| F22 | `func_80800E9C_chtiptup` | `baby::swim_effects` | ported | C20 | fixed |
| F23 | `func_80800FE8_chtiptup` | `egg::update` (both update slots) | ported | C21 | fixed |
| F24 | `func_808010CC_chtiptup` | `egg::first_update` | ported | C22 | fixed |
| F25 | `func_80801180_chtiptup` | `egg::on_message` | ported | C23 | fixed |

25 originals, 25 entries. The shot wrappers take Tiptup's index (the
baby and the egg call them with their partner).

## 6. The cut

`tiptup.rs` (the mapping's one target; declares `baby` and `egg`) with
`tiptup/baby.rs` and `tiptup/egg.rs` for the two other kinds' hooks
(files, as `bovina/flies.rs`: Q-PC3-4, D-W5-96); `TiptupData` in
`Content::npc`. 638 lines of C.

## 7. Idioms

- Partners resolved with `ActorArray::of_marker` each time (as the C), no
  cached index.
- The egg's two update slots name one function (one `fn` in both fields,
  as 5c-5's jolly).

## 8. Names (ids N)

N1 flags 0xBC (`JRL_TIPTUP_EGG_HATCHED`), 0xBD (`JRL_TIPTUP_BABY_OUT`),
0xBE (`JRL_TIPTUP_BABY_SHOT`) (by the code's use; kept, the author may
rename: P2-22). N2 jiggy 0x20. N3 dialogs 0xFF7..0xFFA, 0x104F, 0x1045.
N4 voice 0x54. N5 interrupt 0x53: `INTERRUPT_LIFT`, provisional
(P2-29, Q-5c3-5); not on main (§4).

## 9. For the specification and the adapter

- C11..C15: Tiptup's phase reaches 3 (C15), so the phase-3 arms of
  jolly's copies are observable here; the adapter covers phases 0..3.
- C16 state 1 returns before the push-out tail (kept).

## 10. Considered and rejected

- A private copy of F-S4 for Tiptup: one stored constant differs; the
  shared helper with a parameter (Q-5c3-1 (a)) keeps one body.
- Separate modules `tiptup_baby`, `tiptup_egg` outside the mapping's
  target: child modules below `tiptup` (files) suffice.
- `HATCH_REQUEST` for interrupt 0x53 (the planner's name, by the egg's
  reason): P2-29 names it by the player's reaction, `INTERRUPT_LIFT`.

## 11. Open questions

- **Q-5c3-1** (against 5c-5's F-S4): Tiptup's fixed shot stores phase 3
  where jolly's stores 1. (a) F-S4 gains `after: ShotPhase` (jolly
  passes `SHOT`, Tiptup `HELD`; recommended); (b) Tiptup keeps a
  private copy. Also: 5c-5's note "no kind writes 3" no longer holds.
  **Answered (2026-12-12, P1-04):** (a): 5c-5's F-S4 gains
  `after: ShotPhase` (jolly passes `SHOT`, Tiptup `HELD`); 5c-5's note
  is corrected.
- **Q-5c3-5** (name, with 5c-2): interrupt 0x53 is the egg's request to
  the player standing on it; 5c-2 names it `INTERRUPT_LIFT`
  (provisional) for its own sender. Planned `HATCH_REQUEST`; one name
  for 4c's interrupt table.
  **Answered (2026-12-12, P2-29):** against the planner: one name in 4c's
  interrupt table by the player's reaction, provisional `INTERRUPT_LIFT`
  (the player is the only receiver; wave-4 change: part A's work item);
  `HATCH_REQUEST` moves to §10.
- `func_800F77E8` (C23, 4c g3 row C18), `func_8001210C` (C2),
  `func_800B53A4`/`func_800BA22C` (C9): provisional names (§0.6).
- **Q-PC3-4** (plan check 5c-3): the baby's and the egg's hooks in
  inline modules, or files? Main has no inline kind modules.
  **Answered (provisional, D-W5-96, 2026-12-22):** files:
  `tiptup.rs` declares `baby` and `egg`, which live in `tiptup/baby.rs`
  and `tiptup/egg.rs` (as `bovina/flies.rs`; the module paths and the
  mapping stay as they are).

## 12. Checks

- [x] 25 functions, 25 entries
- [x] random draws: none
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/tiptup.rs`); `cargo check` passes
