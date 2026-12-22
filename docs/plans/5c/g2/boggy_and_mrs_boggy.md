# Plan: `actors::npc::{boggy, boggy::prop, mrs_boggy, mrs_boggy::home}` (from `ch/boggy.c`, `ch/mrsboggy.c`, `ch/mrsboggyhome.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-2 (2026-12-22):** checked against main (`PC_5c-2.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 31 of 31). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. Renamed in the rows to main's names: `reset_activity_radius`, `keep_out_of_sphere`, `keep_out_of_cylinder`, `set_part_selector`, `count_progress_flags` (was `count_set_flags`), `add_to_counter` (was `add_items`, D-W5-23), `find_glow_alpha` (+ `GlowAlphaEffect::level`), `model_points(shared_points).get(4)` (was `model_point(4)`), `start_dialog` (was `say`), `drawn_this_frame`, `DIALOG_AIM_YOURSELF`, `DIALOG_FRAME_SHOT`. Hooks and services follow rules 19/19a and D-W5-52 (the erratum above); game flags take gameflags.h's names where it has one (T8, 5-0 §4.3; list in `PC_5c-2.md` §4). Mrs Boggy's F-S1..F-S5 wrap 5c-5's `actors::npc::jolly_roger::dialog_shot` (D-W5-80; `PC_5c-5.md` §8: `ShotPhase`, `ShotParams`, F-S3 `speaker`, F-S4 `after`). 0x7D is `collectibles::pickups`' constant `LANDING_END`: this unit makes it public and imports it, and moves `LANDING_END_ACTOR` to `actor_ids::BOGGY` (Q-PC2-1, D-W5-89 provisional). D8 (`bounce_velocity_mut`) and D9 (`item_count`) are on main.

Group 5c-2, unit 3 of 7. Group conventions, flag views, messages and
demand: `alien_family.md` §0.

## 1. Summary

The Boggy parents. **Boggy** (actor id 0x4A5) in Hailfire Peaks takes
the fish the player brings, eats it and spits out the jiggy; his
**prop** (0x530) is a placed object with an init only. **Mrs Boggy**
(0x13F) in Witchyworld walks a path, talks and waits for her three
children (the `boggy_kids` unit); when all three are back she gives the
jiggy and walks off. **Mrs Boggy at home** (0x430) is her talking copy
once the quest is done. 31 functions.

## 2. Contract (ids C)

Boggy's local block: a point at +0x18 (his model's point 4, the hand-
over and spawn point) and a sound point at +0x28 that no function of
the TU writes (Q-5c2-6). Mrs Boggy's local block: a point at word 0
(the path's), the shot phase at word 4 (+0x28), the path at word 5.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chboggy_entrypoint_0`, `chboggy_entrypoint_1`, `chmrsboggy_entrypoint_0`, `chmrsboggyhome_entrypoint_0` | – | – | the descriptors (Boggy, the prop, Mrs Boggy, at home) | – | the registry's rows | – |
| C2 | `func_80800000_chboggy` (first update) | scale | scale := 0.18; flag 0x439 or `ending_cutscene_runs` → `start_animation(3)` | – | – | – | – |
| C3 | `func_80800054_chboggy` (dialog ended) | – | a := `role_of_dialog(dialog, texts A, 7)`, b := `role_of_dialog(dialog, texts B, 7)` (both called); a = 1 → `start_animation(1)`, `set_progress_flag(0x447)`; else b = 1 → `set_control_lock(main, 0)` | – | – | – | – |
| C4 | `func_808000EC_chboggy` (message) | local points | `DIALOG_ENDED` → C3 (halves). `PRE_DRAW` → `clear_part_selectors`, `standard_pre_draw`, `set_part_selector(3, state 1 ? 1 : 2)`. `pickups::LANDING_END` (0x7D, D-W5-89) → `start_animation(2)`. `AFTER_LOOP` 0x22B → `play_one_shot(sound point, ROM)`; the local point's y −= 60; `spawn_collectible_now(JIGGY 0x40, the local point, 1, None)` → its actor's bounce velocity y := 0. Others → 0; handled → 1 | the spawn's marker read without a check (panic "Boggy: jiggy not spawned") | – | – | – |
| C5 | `func_80800220_chboggy` (update) | state, local | `keep_out_of_sphere(position, 175, 175, 0xE)`; C7; **1** `play_one_shot_at` ×3 and `play_one_shot_at_any` ×2 (ROM sounds, times in the ROM's order: at, any, at, at, any) at the sound point; flag 0x447 and (`offers_item(position, 400, FISH 0x4D7, own)` **then** `item_count(main, 0x4D7)` ≠ 0, or `held_item` = 0x4D7) and `held_item_ready` → `hand_over_to(local point)`, `add_to_counter(0x51, 0)` (the show form, P2-01), `set_control_lock_at(main, 2, position)`; flag 0x439 → `set_progress_flag(0x437)`; `approach_by_form(position, rules A, texts A, 7)`. **2** one sound at, two any; `has_passed(0.6)` and not `collected_state(0x40, 1)` and not `is_spawned(0x40, 1)` → `defer_message(0x22B)`; `has_passed(0.99)` → `start_animation(3)`. **3** one at, one any; `approach_by_form(position, rules B, texts B, 7)` | the comma expression: `offers_item`'s result is not used (its effect is) [D]; `&actor` passed as the receiver: the actor's own marker (P2-28, Q-5c2-7) | states 1..3 | – | – |
| C6 | `func_80800504_chboggy` (draw) | local point | the standard draw (`func_801018A4`); `drawn_this_frame` → `model_points(shared_points).get(4)` into the local point | – | – | – | – |
| C7 | `func_80800554_chboggy` (the glow's sound) | – | `find_glow_alpha(0x35C)` found → step := **`(s32)(glow alpha × 32)`** (O9); 0x13 → `set_progress_flag(0xA2E)`; 0x12 and flag 0xA2E → id := `run_script(0, None, ROM)`, `set_countdown(id, 1)`, `start_envelope(id, 1, 1.4, 1)`, `play(id)`, `clear_progress_flag(0xA2E)` | K&R | – | – | – |
| C8 | `func_80800634_chboggy` (the prop's first update) | rotation, scale | pitch := `placement_value()` as `f32`; roll := scale × 100; scale := 2 | – | – | – | – |
| C9 | `func_8080000C_chmrsboggy` (first update) | state | `count_progress_flags(0x8C, 3)` = 3: flag 0x1CD → delete, return; `clear_progress_flag(0x8B)`, state 6. `set_path_speed(350)` [D float]; `set_snap_to_floor` | K&R | – | – | – |
| C10 | `func_80800088_chmrsboggy` (alternative update) | state | `keep_out_of_cylinder(position, 200, 0, 100, 10)`; expression → `update_expression(None)`; **1** C13; **6** `approach_by_form(rules A, texts A, 5)` → a dialog and `role_of_dialog` ≠ 3 → C19(3, 0); **3** stopped → 4; **5** stopped → `set_control_lock(main, 0)`; count 3 → C20(0x4B, 0x10), `start_dialog(0x109E, 0x4E, position, voice 0x3E)`, state 7, return; else C18(0xE, 0x31, speaker: Groggy's marker), state 1. **8** `follow_path`, `play_footsteps(0)`, `at_path_end` → C17, delete | `first_of_id(GROGGY)` unchecked (panic) | – | – | – |
| C11 | `func_80800290_chmrsboggy` (on remove) | – | C12b | – | – | – | – |
| C12 | `func_808002B0_chmrsboggy` (message) | state, local | `DIALOG_ENDED` → C14 → 1. `DIALOG_CHOICE` → C15. `ARRIVED`: state 2 → 0; `set_progress_flag(0x8B)`, state 3, C19(3, 1), `start_dialog(0x109D, 6, position, 0x3E)`, `set_control_lock(main, 2)` → 1. `RESOURCES_*` → C12a, C12b. `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`. `DIALOG_FRAME_SHOT` → C16. `DISMISS` → C17. `RESOLVE_DIALOG` → C21 ≠ 0 ? 0x109C : 0x109B. `ACTIVATED` → local path := `find_path_at_node_prop(0x357, local point)`. `KID_HOME` → count 3 → clear 0x8B, state 6. Others 0 | `DIALOG_FRAME_SHOT`'s high half unsigned | – | – | – |
| C12a | `func_808004F4_chmrsboggy` | block 1 | expression none [D: `_suexpression_entrypoint_20` called without its argument; the register holds the actor] → `acquire_expression(1, 0x3E)`, `set_look_limits(60, 20)` [D bits], `set_range(1000)` | `s32` without `return` | – | – | – |
| C12b | `func_80800548_chmrsboggy` | block 1 | `release_expression(1)` (no check) | – | – | – | – |
| C13 | `func_80800568_chmrsboggy` (talk while walking) | – | `approach_by_form(rules B, texts B, 7)` → a dialog and `role_of_dialog` ≠ 3 → C19(3, 0) | – | – | – | – |
| C14 | `func_808005D8_chmrsboggy` (dialog ended) | state, `marker_fixed` | 0x109D → Groggy `play_animation(0xE)`, state 5, C18(0x99, 0x30, None), return. r := `role_of_dialog(texts A, 5)`; r ≠ 3 and ≠ 0 → `set_marker_fixed(false)`, state 8, `reset_activity_radius(actor, true)`, `spawn_collectible(JIGGY 0x1B, position)`, set 0x1CD, clear 0xB8, 0xB9, 0xBA, 0x8B, C18(0xE, 0x31, None), return. Phase ≠ 0 → C17; state 1 | – | – | – | – |
| C15 | `func_8080070C_chmrsboggy` | – | 3 − C21 | K&R | – | – | – |
| C16 | `func_80800738_chmrsboggy` | phase | F-S5 (frame: C19(2, 1)) | – | – | – | – |
| C17 | `func_80800790_chmrsboggy` | phase | F-S1 (`main_leave_pod(0)`) | K&R | – | – | – |
| C18 | `func_80800878_chmrsboggy` | phase | F-S3 with the speaker (none: own marker) | the K&R calls' unset fourth arguments [D] | – | – | – |
| C19 | `func_808007CC_chmrsboggy` | phase | F-S2 (owner 0x12, her framing, position, rotation) | – | – | – | – |
| C20 | `func_80800910_chmrsboggy` | phase | F-S4 | – | – | – | – |
| C21 | `func_80800990_chmrsboggy` | – | `count_progress_flags(0x8C, 3)` | **[D]** no `return`: the callers read the count left in the result register; ported as returning it | – | – | – |
| C22 | `func_8080000C_chmrsboggyhome` (first update) | state | `ending_cutscene_runs` → `play_animation(3)`; else not flag 0x1CD → delete | `s32` without `return` | – | – | – |
| C23 | `func_8080005C_chmrsboggyhome` (update) | – | `keep_out_of_cylinder(position, 200, 0, 100, 0xA)` [D bits]; `update_expression(expression(), own, None)`; state 1 → C26 | the expression is read without a check (4a g1 `update_expression` with none: check) | – | – | – |
| C24 | `func_808000D0_chmrsboggyhome` (on remove) | – | `release_expression(1)` | – | – | – | – |
| C25 | `func_808000F0_chmrsboggyhome` (message) | state | `DIALOG_ENDED` → `play_animation(1)`; `ACTIVATED` → `acquire_expression(1, 0x3E)`, limits 60/20, range 1000; → 1; others 0 | – | – | – | – |
| C26 | `func_80800174_chmrsboggyhome` | – | `approach_by_form(position, rules, texts, 4)` | K&R `int` | – | – | the result |

Exceptions: none to O6/O7. **O9**: C7 (the glow's alpha × 32 to `s32`).
Random: none.


### 2.1 Main items of the calls (plan check 5c-2, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the port item's name, or the existing world-trait method's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_80106790` | `bt_game_core::actors::framework::array::ActorArray::of_marker` | method of `ActorArray` | direct (through `ActorWorld`) |
| `func_80102FE8` | `bt_game_core::actors::framework::body::Actor::set_marker_fixed` | method of `Actor` | direct (through `ActorWorld`) |
| `_subaddiefind_entrypoint_2` | `bt_game_core::actors::framework::kit::find::first_of_id` | no world | direct (through `ActorWorld`) |
| `_subaddieDll_entrypoint_4` | `bt_game_core::actors::framework::kit::util::reset_activity_radius` | `ActorWorld` | direct; a services method `reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool)` where the case cannot hold the kind's descriptor (D-W5-52, 5a `jinjo`, `bubble_elevator`) |
| `func_800FFAB0` | `bt_game_core::actors::framework::manager::Framework::mark_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `_glsplinefind_entrypoint_0` | `PathFindWorld::find_path_at_node_prop` | PathFindWorld (world trait) | services: `find_path_at_node_prop` (the port item's name) |
| `func_800C3BDC` | `bt_audio::sfx::SoundSources::play` | method of `SoundSources` | services: `SoundWorld::play_source(&mut self, source: Option<SourceId>)` |
| `func_800C36F4` | `bt_audio::sfx::SoundSources::set_countdown` | method of `SoundSources` | services: `set_countdown` (the port item's name) |
| `func_800C3A40` | `bt_audio::sfx::SoundSources::start_envelope` | method of `SoundSources` | services: `start_envelope` (the port item's name) |
| `func_80105230` | `bt_audio::sfx::footsteps::play_footsteps` | no world | services: `play_footsteps(&mut self, actor: ActorIndex)` (the name of 5d's `LunchServices`; `bt_audio::sfx::footsteps::play_footsteps` over the actor's footstep data) |
| `func_800C4350` | `bt_audio::sfx::script::SoundSources::run_script` | method of `SoundSources` | services: `SoundWorld::run_sound_script( &mut self, source: Option<SourceId>, position: Option<&Vec3>, script: Option<SoundScriptRef>, ) -> Option<SourceId>` |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed` (the port item's name) |
| `func_80101DDC` | `bt_game_core::actors::framework::animation::playback::is_stopped` | `AnimationWorld` | services: `is_stopped` (the port item's name) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation` (the port item's name) |
| `func_80101FDC` | `bt_game_core::actors::framework::animation::playback::start_animation` | `AnimationWorld + EngineWorld` | services: `start_animation` (the port item's name) |
| `_suexpression_entrypoint_7` | `bt_game_core::actors::framework::expression::Actor::acquire_expression` | method of `Actor` | services: `acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16, yaw_limit: f32, pitch_limit: f32)` with `_12` (5a `jinjo`'s method, D-W5-52: the block is the handle table's); `set_range` (`_17`) on the block the services hand back, or one more method |
| `_suexpression_entrypoint_20` | `bt_game_core::actors::framework::expression::Actor::expression` | method of `Actor` | services `has_expression(&mut self, actor: ActorIndex) -> bool` (D-W5-52: the block is the handle table's) |
| `_suexpression_entrypoint_8` | `bt_game_core::actors::framework::expression::Actor::release_expression` | method of `Actor` | services: `release_expression(&mut self, actor: ActorIndex, slot: usize)` (5a `jinjo`, D-W5-52) |
| `_suexpression_entrypoint_12` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_limits` | method of `ExpressionBlock` | with `_7` (above); alone: services `set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32)` (5a `jinjo`) |
| `_suexpression_entrypoint_17` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_range` | method of `ExpressionBlock` | services `set_expression_range(&mut self, actor: ActorIndex, range: u32)` (D-W5-52, as `set_expression_limits`) |
| `_suexpression_entrypoint_10` | `bt_game_core::actors::framework::expression::update_expression` | `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` | services: `update_expression` (the port item's name) |
| `_subaddieaudioquick_entrypoint_4` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at_any` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at_any` (the port item's name) |
| `_subaddieaudioquick_entrypoint_3` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at` (the port item's name) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot` (the port item's name) |
| `_subaddiedialog_entrypoint_8` | `bt_game_core::actors::framework::kit::talk::approach_by_form` | `ApproachWorld` | services: `approach_by_form` (the port item's name) |
| `_subaddiedialog_entrypoint_9` | `bt_game_core::actors::framework::kit::talk::role_of_dialog` | `ActorWorld + PlayerWorld + PartyWorld` | services: `role_of_dialog` (the port item's name) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog` (the port item's name) |
| `func_801018A4` | `bt_game_core::actors::framework::model_draw::draw_with_message_setup` | `DrawWorld + ManagerWorld` | services: `draw_with_message_setup` (the port item's name) |
| `func_801015D0` | `bt_game_core::actors::framework::model_draw::standard_pre_draw` | `DrawWorld` | services: `standard_pre_draw` (the port item's name) |
| `func_80108B04` | `bt_game_core::actors::framework::spawn::defer_message` | `DeferredWorld` | services: `defer_message` (the port item's name) |
| `func_80104130` | `bt_game_core::actors::framework::state::BodyState::shared_points` | a field of the framework's state | `EngineWorld::model_points(handle)` with `BodyState::shared_points`, then `ModelPoints::get` (func_800DBEFC): services `model_point(&mut self, points: ModelPointsHandle, index: i32) -> Vec3` (the name `bt_game` forwards) |
| `func_800F640C` | `bt_game_core::actors::player::abilities::item_count` | `AbilityActionsWorld` | services: `PlayerWorld::item_count(&mut self, player: PlayerSlot, item: i32) -> i32` (D9) |
| `func_80090768` | `bt_game_core::actors::player::api::main_player::hand_over_to` | `PlayersState` | services: `PlayerWorld::hand_over_to(&mut self, position: &Vec3)` |
| `func_8008FE14` | `bt_game_core::actors::player::api::main_player::held_item` | `PartyWorld + PlayersState + BySlotServices` | services: `PlayerWorld::held_item(&mut self) -> i32` |
| `func_80090818` | `bt_game_core::actors::player::api::main_player::main_player_held_item_ready` | `PartyWorld + StateMachineWorld` | services: `PlayerWorld::held_item_ready(&mut self) -> bool` |
| `func_800902E4` | `bt_game_core::actors::player::api::main_player::offers_item` | `PartyWorld + PlayersState + BySlotServices` | services: `PlayerWorld::offers_item(&mut self, position: &Vec3, radius: f32, item: i32, receiver: MarkerId) -> bool` |
| `func_800F8300` | `bt_game_core::actors::player::lifecycle::Player::set_control_lock_at` | method of `Player` | services: `PlayerWorld::set_control_lock_at(&mut self, player: PlayerSlot, lock: ControlLock, target: Option<&Vec3>)` |
| `func_800F82D4` | `bt_game_core::actors::player::lifecycle::Player::set_control_lock` | method of `Player` | services: `PlayerWorld::set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock)` |
| `func_800F54E4` | `bt_game_core::actors::player::party::roster::Players::main` | method of `Players` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `func_800D1824` | `bt_game_core::collectibles::inventory::add_items` | `InventoryServices` | services: `CollectiblesWorld::add_to_counter(&mut self, counter: i32, amount: i32)` with amount 0 (D-W5-23) |
| `func_800D0B68` | `bt_game_core::collectibles::registry::collected_state` | `CollectibleServices` | services: `CollectiblesWorld::collected_state(&mut self, item: CollectibleRef) -> i32` |
| `func_800D0A9C` | `bt_game_core::collectibles::registry::is_spawned` | `CollectibleServices` | services: `CollectiblesWorld::is_spawned(&mut self, item: CollectibleRef) -> bool` |
| `func_800D10D4` | `bt_game_core::collectibles::registry::spawn_collectible_now` | `CollectibleServices` | services: `CollectiblesWorld::spawn_collectible_now( &mut self, item: CollectibleRef, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>, ) -> Option<MarkerId>` |
| `func_800D1000` | `bt_game_core::collectibles::registry::spawn_collectible` | `CollectibleServices` | services: `CollectiblesWorld::spawn_collectible( &mut self, item: CollectibleRef, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>, )` |
| `_capod_entrypoint_2` | `bt_game_core::subsystems::camera::pod::main_enter_pod` | `PodWorld` | services: `main_enter_pod` (the port item's name) |
| `_capod_entrypoint_3` | `bt_game_core::subsystems::camera::pod::main_leave_pod` | `PodWorld` | services: `main_leave_pod` (the port item's name) |
| `_capod_entrypoint_7` | `bt_game_core::subsystems::camera::pod::main_set_dialog_shot` | `PodWorld` | services: `main_set_dialog_shot` (the port item's name) |
| `_capod_entrypoint_8` | `bt_game_core::subsystems::camera::pod::main_set_pod_camera_kind` | `PodWorld` | services: `main_set_pod_camera_kind` (the port item's name) |
| `_capod_entrypoint_20` | `bt_game_core::subsystems::camera::pod::main_start_fixed_camera` | `PodWorld` | services: `main_start_fixed_camera` (the port item's name) |
| `_capod_entrypoint_6` | `bt_game_core::subsystems::camera::pod::main_start_node_camera` | `PodWorld` | services: `main_start_node_camera` (the port item's name) |
| `_glcutDll_entrypoint_20` | `bt_game_core::subsystems::cutscene::director::ending_cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| `_gcdialogcamera_entrypoint_0` | `bt_game_core::subsystems::dialog::camera::ShotCode::dialog_camera_takes` | method of `ShotCode` | services: `dialog_camera_takes` (the port item's name) |
| `_gcdialogcamera_entrypoint_8` | `bt_game_core::subsystems::dialog::camera::place_at_player` | `DialogCameraBounds` | services: `DialogWorld::place_dialog_camera_at_player(&mut self)` |
| `_gcdialogcamera_entrypoint_5` | `bt_game_core::subsystems::dialog::camera::set_shot_direction` | `DialogCameraBounds` | services: `set_shot_direction` (the port item's name) |
| `_gcdialogcamera_entrypoint_4` | `bt_game_core::subsystems::dialog::camera::set_shot_position` | `DialogCameraBounds` | services: `set_shot_position` (the port item's name) |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | services: `set_shot_scaled` (the port item's name) |
| `func_80105A5C` | `bt_game_core::subsystems::paths::follower::at_path_end` | `ActorWorld + PathState` | services: `at_path_end` (the port item's name) |
| `func_80105834` | `bt_game_core::subsystems::paths::follower::follow_path` | `PathsEnv` | services: `follow_path` (the port item's name) |
| `func_80105A9C` | `bt_game_core::subsystems::paths::follower::set_path_speed` | `ActorWorld + PathState` | services: `set_path_speed` (the port item's name) |
| `func_80105BAC` | `bt_game_core::subsystems::paths::follower::set_snap_to_floor` | `ActorWorld + PathState` | services: `set_snap_to_floor` (the port item's name) |
| `_chbounce_entrypoint_9` | `bt_game_core::subsystems::physics::bounce::bounce_velocity_mut` | `BounceWorld` | services: `bounce_velocity_mut` (the port item's name) |
| `_sudeflect_entrypoint_1` | `bt_game_core::subsystems::physics::deflect::keep_out_of_cylinder` | `DeflectWorld` | services: `keep_out_of_cylinder` (the port item's name) |
| `_sudeflect_entrypoint_0` | `bt_game_core::subsystems::physics::deflect::keep_out_of_sphere` | `DeflectWorld` | services: `keep_out_of_sphere` (the port item's name; D-W5-18's `DeflectWorld`) |
| `func_800DA524` | `bt_game_core::subsystems::progress::GameFlags::clear` | method of `GameFlags` | services: `ProgressWorld::clear_progress_flag(&mut self, flag: GameFlag)` |
| `func_800DA980` | `bt_game_core::subsystems::progress::GameFlags::count_set` | method of `GameFlags` | services: `ProgressWorld::count_progress_flags(&mut self, first: GameFlag, count: i32) -> i32` |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800DA544` | `bt_game_core::subsystems::progress::GameFlags::set` | method of `GameFlags` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `_idglowa_entrypoint_1` | `bt_game_core::world::mesh_fx::glow::GlowAlphaEffect::level` | method of `GlowAlphaEffect` | services: `level` (the port item's name) |
| `_idworld_entrypoint_0` | `bt_game_core::world::mesh_fx::registry::MapMeshEffects::find_glow_alpha` | method of `MapMeshEffects` | services: `find_glow_alpha` (the port item's name) |
| `func_800DBEFC` | `bt_render::model::points::ModelPoints::get` | method of `ModelPoints` | with `func_80104130` (above) |
| `func_800DF3E0` | `bt_render::model::settings::DrawSettings::clear_part_selectors` | method of `DrawSettings` | services: `clear_part_selectors` (the port item's name) |
| `func_800DF744` | `bt_render::model::settings::DrawSettings::set_part_selector` | method of `DrawSettings` | services: `set_part_selector` (the port item's name) |

## 3. State

None in `Content`.

## 4. Types

```rust
// boggy.rs
/// T1. Boggy's local block.
pub struct BoggyLocal { pub point: Vec3 /* +0x18 */, pub unread_24: u32, pub sound_point: Vec3 /* +0x28, unwritten: Q-5c2-6 */, pub unread_34: u32 }
pub struct BoggyData { pub texts_a: [FormDialog; 7], pub texts_b: [FormDialog; 7], pub rules_a: ApproachRules,
    pub rules_b: ApproachRules, pub sounds: BoggySounds /* the TU's rows and time lists */, pub glow_script: SoundScriptRef }
pub mod boggy_states { /* WAITING 1, EATING 2, FULL 3 */ }
// mrs_boggy.rs
/// T2. Mrs Boggy's local block.
pub struct MrsBoggyLocal { pub point: Vec3, pub unread_24: u32, pub shot: ShotPhase /* +0x28 */, pub path: Option<PathRef> /* +0x2C */, pub unread_30: [u32; 2] }
pub struct MrsBoggyData { pub texts_a: [FormDialog; 5], pub texts_b: [FormDialog; 7], pub rules_a: ApproachRules,
    pub rules_b: ApproachRules, pub framing: [f32; 4], pub home_texts: [FormDialog; 4], pub home_rules: ApproachRules }
pub mod mrs_boggy_states { /* WALKING 1, CALLED 2, GREETING 3, LISTENING 4, KID_BACK 5, WAITING 6, THANKING 7, LEAVING 8 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chboggy_entrypoint_0` | `boggy::boggy_info` | ported | C1 | fixed |
| F2 | `func_80800000_chboggy` | `boggy::first_update` | ported | C2 | fixed |
| F3 | `func_80800054_chboggy` | `boggy::dialog_ended` | ported | C3 | fixed |
| F4 | `func_808000EC_chboggy` | `boggy::on_message` | ported | C4 | fixed |
| F5 | `func_80800220_chboggy` | `boggy::update` | ported | C5 | fixed |
| F6 | `func_80800504_chboggy` | `boggy::draw` | ported | C6 | fixed |
| F7 | `func_80800554_chboggy` | `boggy::glow_sound` | ported | C7 | preferred |
| F8 | `chboggy_entrypoint_1` | `boggy::prop::prop_info` | ported | C1 | fixed |
| F9 | `func_80800634_chboggy` | `boggy::prop::first_update` | ported | C8 | fixed |
| F10 | `chmrsboggy_entrypoint_0` | `mrs_boggy::mrs_boggy_info` | ported | C1 | fixed |
| F11 | `func_8080000C_chmrsboggy` | `mrs_boggy::first_update` | ported | C9 | fixed |
| F12 | `func_80800088_chmrsboggy` | `mrs_boggy::alternative_update` | ported | C10 | fixed |
| F13 | `func_80800290_chmrsboggy` | `mrs_boggy::on_remove` | ported | C11 | fixed |
| F14 | `func_808002B0_chmrsboggy` | `mrs_boggy::on_message` | ported | C12 | fixed |
| F15 | `func_808004F4_chmrsboggy` | `mrs_boggy::acquire_expression` | ported | C12a | preferred |
| F16 | `func_80800548_chmrsboggy` | `mrs_boggy::release_expression` | ported | C12b | preferred |
| F17 | `func_80800568_chmrsboggy` | `mrs_boggy::talk_while_walking` | ported | C13 | preferred |
| F18 | `func_808005D8_chmrsboggy` | `mrs_boggy::dialog_ended` | ported | C14 | fixed |
| F19 | `func_8080070C_chmrsboggy` | `mrs_boggy::kids_missing -> i32` | ported | C15 | preferred |
| F20 | `func_80800738_chmrsboggy` | `mrs_boggy::answer_dialog_shot` → F-S5 | merged | C16 | fixed |
| F21 | `func_80800790_chmrsboggy` | `mrs_boggy::end_shot` → F-S1 | merged | C17 | fixed |
| F22 | `func_808007CC_chmrsboggy` | `mrs_boggy::frame_for_dialog` → F-S2 | merged | C19 | fixed |
| F23 | `func_80800878_chmrsboggy` | `mrs_boggy::start_node_shot(…, speaker)` → F-S3 | merged (Q-5c2-1) | C18 | fixed |
| F24 | `func_80800910_chmrsboggy` | `mrs_boggy::start_fixed_shot` → F-S4 | merged | C20 | fixed |
| F25 | `func_80800990_chmrsboggy` | `mrs_boggy::kids_home -> i32` | ported | C21 | preferred |
| F26 | `chmrsboggyhome_entrypoint_0` | `mrs_boggy::home::home_info` | ported | C1 | fixed |
| F27 | `func_8080000C_chmrsboggyhome` | `home::first_update` | ported | C22 | fixed |
| F28 | `func_8080005C_chmrsboggyhome` | `home::update` | ported | C23 | fixed |
| F29 | `func_808000D0_chmrsboggyhome` | `home::on_remove` | ported | C24 | fixed |
| F30 | `func_808000F0_chmrsboggyhome` | `home::on_message` | ported | C25 | fixed |
| F31 | `func_80800174_chmrsboggyhome` | `home::approach` | ported | C26 | preferred |

31 originals, 31 items; F20 to F24 are thin wrappers over 5c-5's
`dialog_shot` (phase at word 4).

## 6. The cut

`npc/boggy.rs` with `boggy/prop.rs`; `npc/mrs_boggy.rs` with
`mrs_boggy/home.rs`. Mrs Boggy and her children (`boggy_kids.md`,
`groggy.md`) talk through messages (`KID_HOME`, `ARRIVED`, `DISMISS`) and
two direct state writes on Groggy (C10's speaker, C14's
`play_animation(0xE)` on Groggy): the actor ids live in
`bt_game_content::actor_ids` (T7), used by both units.

## 7. Idioms

- C5's sound rows: one `play_one_shot_at` per ROM row in the original's
  order (the rows are `SoundDesc` plus a time or a time list).
- C21's missing `return`: the Rust returns the count (the callers'
  reading).

## 8. Names

N1 `BOGGY` (0x4A5), `BOGGY_PROP` (0x530), `MRS_BOGGY` (0x13F),
`MRS_BOGGY_HOME` (0x430). N2 flags: `FISH_ASKED` (0x447), `BOGGY_FED`
(0x439), 0x437 (`BOGGY_FED_SEEN`), `GLOW_SOUND_ARMED` (0xA2E),
`KIDS_HOME` (0x8C..0x8E, counted), `MRS_BOGGY_GREETED` (0x8B),
`MRS_BOGGY_DONE` (0x1CD), the kids' 0xB8..0xBA. N3 collectibles: the
jiggies 0x40 and 0x1B; the fish 0x4D7; the item shown 0x51. N4 the path
prop 0x357. N5 0x7D is `collectibles::pickups::LANDING_END` (made public here, D-W5-89); Boggy's id is `actor_ids::BOGGY`, which replaces `pickups`' `LANDING_END_ACTOR`.

## 9. For the specification and the adapter

- C4: the bounce velocity's y written through the spawned jiggy's
  actor (4d bounce entry 9; D8 of the group report).
- C5: `offers_item` takes `&actor` in the original: the receiver is the
  actor pointer's address, read by the player code as a marker slot; the
  port passes the own marker (P2-28, Q-5c2-7).
- C21: the specification records the count returned.

## 10. Considered and rejected

- Merging Boggy's two `role_of_dialog` calls into one lookup: both run
  (the talk kit records the role).

## 11. Open questions

- **Q-5c2-6** (Boggy's local +0x28): the sound point of C4 and C5 is
  read but never written by `boggy.c`; the block is zeroed at spawn, so
  the sounds play at the origin unless another TU writes it. (a) keep
  the read of a zero point (recommended: the oracle's behaviour); (b)
  use the local point. Assumed (a); the oracle run on Boggy decides.
  **Answered (2026-12-12, P1-13):** (a): the read of the zero sound point
  is reproduced (defined behaviour).
- **Q-5c2-7** (against 4c `offers_item(…, receiver: MarkerId)`): Boggy
  passes `&actor` (the address of his actor pointer). (a) the receiver
  is the own marker (recommended, if 4c's reading takes a marker);
  (b) 4c's signature takes an `ActorIndex`. Assumed (a).
  **Answered (2026-12-12, P2-28):** (a): `offers_item`'s receiver is the
  own marker (4c's block, as (P); wave-4 side: part A's work item).
- Demand (group report D8, D9): 4d's bounce entry 9 has no planned name
  (`bounce_velocity(actor) -> &mut Vec3`, provisional); `func_800F640C`
  has no planned name in 4c (`item_count(slot, item) -> i32`, provisional;
  the girl and Groggy compare it with 0 too).
- **Q-PC2-1** (plan check 5c-2; `PC_5c-2.md` §6): 0x7D. This plan declared `boggy::messages::FISH_GIVEN` as the receiver's constant ("the sender is outside wave 5"); main's `collectibles::pickups` (5a-5) sends 0x7D to Boggy as its private `LANDING_END` to its private `LANDING_END_ACTOR`. Recommended: one public constant in the sender's module, Boggy imports it.
  **Answered (provisional, D-W5-89, 2026-12-22):** 0x7D is one public constant in `collectibles::pickups` (the sender's name `LANDING_END`, documented "the fish landed"; P1-01); Boggy imports it, `boggy::messages::FISH_GIVEN` goes; `LANDING_END_ACTOR` moves to `actor_ids::BOGGY`. This unit makes both changes (a local hunk in `pickups.rs`).

## 12. Checks

- [x] 31 functions, 31 items
- [x] stop point C7
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/boggy.rs`, `src/npc/mrs_boggy.rs`); `cargo check` passes
