# Plan: `actors::npc::styracosaurus_family::{fx, missing_kid, mother}` (from `ch/dino/familyfx.c`, `ch/dino/familymissing.c`, `ch/dino/familymother.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-2 (2026-12-22):** checked against main (`PC_5c-2.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 18 of 18). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. Renamed in the rows to main's names: `keep_out_of_cylinder`, `push_players_out_of_actor`, `create_from_script`, `run_script`, `play_packed_positional`, `parameter_passed`, `playback::timer`/`animation_id`, `approach`/`ApproachDialog` (were `talk_on_approach`/`ApproachTalk`), `start_dialog` (was `say`), `DIALOG_AIM_YOURSELF`, `DIALOG_FRAME_SHOT`. Hooks and services follow rules 19/19a and D-W5-52 (the erratum above); game flags take gameflags.h's names where it has one (T8, 5-0 §4.3; list in `PC_5c-2.md` §4). N1's flags were misread: 0x15E is main's `GameFlag::CHILD_HEALED` (the heal spell sets it), 0x15F the small child's "grown", 0x189 main's `GameFlag::HEAL_SPELL_LEARNT`, which this unit (or `styracosaurus_children`, whichever lands first) renames `GameFlag::SICK_CHILD_CARRIED` with `heal.rs`'s users (Q-PC2-3, D-W5-89 provisional). 0x33 is the catalogue's `Message::CHILD_HELPED`, added by this unit (or `styracosaurus_children`, whichever lands first) and used by `heal.rs` too (Q-PC2-2, D-W5-89 provisional). `mod.rs` declares modules only; `fx` holds `messages` and the maps (§6).

Group 5c-2, unit 6 of 7. Group conventions, flag views, messages and
demand: `alien_family.md` §0.

## 1. Summary

Terrydactyland's Styracosaurus family. The **mother** (Scrotty, actor
id 0x290) in the family cave talks according to how many of her three
children are back and well, calls the sick child, and gives the jiggy
0x2B. The **missing kid** (0x293) appears at the train station, walks
home through the cave on a path and then stays as a talking family
member. **fx** is the footstep sound and dust kit the whole family
(and the baby dinosaur, `styracosaurus_children.md`) calls. 18
functions.

## 2. Contract (ids C)

The mother's local block: the talk point at +0x18 (her position, y
forced to 0), the shot phase at word 7 (+0x34). The missing kid has no
block. fx reads bones with `bone_position`; a missing bone leaves the
original's buffer unset (the family's models have the bones: panic
"family fx: no bone").

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chdinofamilyfx_entrypoint_0` (the family's footsteps) | – | by `playback::animation_id`: **0x3F7** `has_passed(0.04)` → packed sound A; else (0.17) → B; (0.37) → `bone_position(0x2B)`, C2(bone, yaw, 2, ROM dust A), sound; (0.4) → in cave := map 0x118; four feet (bones 0x10, 6, 0x14, 0x1E at yaw + 45, 135, 225, 315): C2(foot, angle, 1, dust B), in the cave also C2(…, 1, dust C); sound. **0x14D** (0.34) or (0.64) → sound, done; (0.76) → sound with pitch **`(u16)(u32)(next_float_in(1.0, 1.1) × 1023)`** << 21 (O9). **0x14C** cave := 0x118; dusty := 0x114 or cave; first of (0.49) bone 0x1E, (0.72) 0x14, (0.55) 0x10, (0.6) 6: dusty → C2(foot, yaw + 180, 1, dust B); cave → C2(…, 3, dust C); the first two play a sound at the foot. **0x3F8** (0.19) or (0.46) → variant 0x44B, count 1; else (0.8) → 0x44A, 2; a variant → the four feet as 0x3F7 with that count (cave: 3, dust C), sound built from the variant; then (0.65) → sound. All sounds `play_packed_positional(word, point, range word)` | the packed sound words are code constants; the 0x14D case copies a ROM time list into a local that is never read [D] | the four animations; others nothing | – | – |
| C2 | `func_80800A28_chdinofamilyfx` (a dust burst) | – | emitter := `particles.add(count)`; a := `set_direction(10, yaw, 200)`; b := `set_direction(25, yaw, 300)`; `set_velocity_box(emitter, a as (i16 via i32) ×3, b as i32 ×3)`; a, b `scale_assign(−0.5)`; `set_acceleration_range(emitter, a.x as i16, −200, a.z as i16, b.x as i32, −400, b.z as i32)`; `run_script(emitter, point, None, 1, script)`; `spawn(emitter, count)` | **O9**: ten float → integer conversions (truncation; the `i16` keeps the low 16 bits of the `i32`) | – | – | – |
| C3 | `func_80800000_chdinofamilymissing` (first update) | state | by `current_map`: 0x114 → not `cutscene_runs(0x35)` → delete. 0x118 → `ending_cutscene_runs`: `path_focus` → delete, else state 7; else (not 0x35 or not on a path) → (flag 0x8A and not on a path → state 5) else delete. Others → delete | `int` without `return` | three maps | – | – |
| C4 | `func_80800104_chdinofamilymissing` (update and alternative update) | state, draw mode | `keep_out_of_cylinder(position, scaled height, 0, scaled radius, 10)`; **1** C6, `follow_path`, `parameter_passed(0.15)` → `start_dialog(0x17CD, 0xF, position, 0x39)`; `at_path_end` → `start_cutscene_keeping_music(0x118, None, 0x35)`, delete; `play_one_shot_at(0.47)`. **2** `at_path_end` → clear 0x588, state 3, `set_draw_mode(0)` (the low four bits cleared); else C6, `follow_path`; `play_one_shot_at(0.47)`. **3** `at_path_end` → set 0x8A, `send_to_actor_id(MOTHER, CHILD_HELPED, 2)`, state 4. **5** `keep_out_of_cylinder(scale × 235, 0, scale × 179, 30)`; `talk_button(position, 600, 0)` → `start_dialog(0x17CE, 0xF, …, 0x39)`. C1 | – | states 1..5 | – | – |
| C5 | `func_80800324_chdinofamilymissing` (cutscene step) | state | map 0x114: cutscene 0x35 → state 1, `main_enter_pod_with_node_camera(own, 0, 5, 0x2831)` → 1. 0x118: 0x35 and on a path → state 2, node 0xC → 1; 0x38 and on a path → delete → 1. → 0 | `current_map` called with an extra argument [D] | – | – | – |
| C6 | `func_80800418_chdinofamilymissing` (walk speed) | – | `set_path_speed(evaluate(playback::timer, ROM curve, 4) × 1200 × (state 1 ? 0.75 : 1))` | – | – | – | – |
| C7 | `func_808004A4_chdinofamilymissing` (message) | – | `MAP_LOADED` → C5. `PRE_DRAW` → `standard_pre_draw`; the descriptor's animation for the state = 0x14D → part (3, 1); else parts (1, 0), (2, 1), (3, 2) → 1. `DIALOG_AIM_YOURSELF` → `set_shot_position(position)`, `set_shot_scaled(framing, scale)` → 3. `SHOT_END` 12 and cutscene 0x35: flags 0x189 and 0x15E → `start_cutscene_keeping_music(0x114, None, 0x38)` → 3; not 0x15E or 0x189 or not 0x15F → `end_cutscene`; → 3. Others 0 | the animation row read from the descriptor's table by state (ROM) | – | – | – |
| C8 | `chdinofamilymissing_entrypoint_0` | – | – | the descriptor | – | registry row | – |
| C9 | `func_80800000_chdinofamilymother` (first update) | local, state | `ending_cutscene_runs` → C12(10); else flags 0x15E, not 0x189, 0x15F, 0x8A → C12(9). Local point := position; phase 0; local point y := 0 | K&R | – | – | – |
| C10 | `func_808000A0_chdinofamilymother` (update) | **`Content` state** (the two talk records' first dialog) | **1** flag 0x8A: `transformation_of(main)` = 11 → home record's dialog := 0x1814; `approach(local point, home record)` → C16(2, 0, 0). Else: form 10 → missing record's dialog := 0x1812; 11 → 0x1813; `approach(missing record)` → C16(2, 0, 0). **9** `talk_button(local point, 1200, 0)` → `start_dialog(0x17C6, 12, local point, 0x65)`. Then C13, C14 | the records are initialised data the code writes: `Content` state (T2) | states 1, 9 (2, 7, 8 nothing) | – | – |
| C11 | `func_80800218_chdinofamilymother` (message) | – | `PRE_DRAW` → `standard_pre_draw`; the state's animation ≠ 0x3AC → parts (2, 1), (3, 2); else (3, 1) → 1. `DIALOG_ENDED` (dialog half): 0x17BA, 0x17BB, 0x1812..0x1814 → C12(2); 0x17BC, 0x1815 → C12(3); 0x17BD → C12(4); 0x17BE, 0x1816, 0x1817 → C12(5); 0x17BF, 0x17C0, 0x17C3..0x17C5 → C12(1); 0x17C1, 0x180A → C12(7); 0x17C2, 0x17C6, 0x1818 → C12(9), `in_cutscene_map` → `end_cutscene`; others and 0x1208 → C17 → 1. `SHOT_END` 9 → C12(9); 0, 2, 4 → C16(2, 1, 0) → 4. `DIALOG_AIM_YOURSELF` → `set_shot_position(ROM point)`, `set_shot_scaled(framing, scale)` → 3. `DIALOG_FRAME_SHOT` → `dialog_camera_takes(low, high)` → C16(low, high, 0) → 2; → 1. `CHILD_HELPED` → all four flags → C12(6); else C12(8) and by argument 0 → `start_dialog(0x17C3)`; 1 → `start_dialog(0x17C4)`, C16(3, 1, 0x2000); 2 → `start_dialog(0x17C5)` → 1. Others 0 | the high half unsigned; this answer frames with the message's shot (not jolly's fixed one) | – | – | – |
| C12 | `func_808005EC_chdinofamilymother` (enter a talk state) | state | **1**, **9** C17. **2** the wagon (0x52D) or the sick child (0x291) exists → C15(own, 0, 0x10); `start_dialog(form 10 ? 0x1815 : 0x17BC, 0xC, local point, 0x65)`; `send_to_actor_id(SICK, MOTHER_CALLS, 0)`; else falls to 3. **3** state := 3; flag 0x15F clear → `start_dialog(0x17BD)`, C15(2, 0x10); else falls. **4** state := 4; flag 0x8A clear → dialog by form (1 → 0x17BE, 10 → 0x1816, 11 → 0x1817), `start_dialog`, C15(4, 0x10); else falls. **5** `start_dialog(0x17BF)`. **6** `start_dialog(0x17C1)`, C15(0x1D, 0x30). **7** form 0x1000 → `spawn_collectible(JIGGY 0x2B, 1, None, 1)`, C15(9, 0x10), `start_dialog(0x1818)`; else `collect_jiggy(0x2B, 1)`, `start_dialog(0x17C2)`. Then `play_animation(state)` | **[D] uninitialised**: in 4 a form other than 1, 10, 11 leaves the dialog unset: panic "mother: no dialog for this form" (P1-10, Q-5c2-10); the fall-through updates `state` | states 1..10 (8, 10: the animation only) | – | – |
| C13 | `func_808008E4_chdinofamilymother` | – | `push_players_out_of_actor(ROM point A, 0.1)`; (point B, 0.3) | the two points are ROM (copied to locals) | – | – | – |
| C14 | `func_8080096C_chdinofamilymother` (stomp effects) | – | state's animation 0x3AC: any of five times → two emitters (2, 3), bones 0x35, 0x37, `run_script`, `spawn_in_box(a, b, 2)`, `set_asset_type_from(next_unit() < 0.5 ? 0x8A2 : 0x8A3)` (**one draw**), `set_velocity_radial(100, 200)`, script, `spawn(3)`, packed sound; (0.92) → emitter 6, bone 0x10, probe 300 down (`map_segment_hit`), asset by a draw, velocity box, acceleration range, script, `spawn(6)`, `create_from_script(…, 3)`, sound; else any of three times → probe, `create_from_script(1)`, sound; (0.42), (0.772) → bone 0x2B, sound with pitch **`(u16)(u32)(next_float_in(…) × 1023)`** (O9). Otherwise: any of six times → bone 0x37, `create_from_script(1)`, sound; (0.5) or (0.7) → probe, box, range, script, `spawn(6)`, `create_from_script(1)`, sound | the probe's hit is not used (its end point is) | the two animations | – | – |
| C15 | `func_80801118_chdinofamilymother` (her node shot) | phase | 0 → `main_enter_pod(own, 0x27, flags | 0x10)`; 0, 1 → phase := 2; 0..2 → `main_start_node_camera(speaker, node, flags)` | the phases are not `dialog_shot`'s (2 = node) | phases 0..2 (3: nothing) | – | – |
| C16 | `func_8080119C_chdinofamilymother` (frame for dialog) | phase | 0 → `main_enter_pod(own, 0x27, flags | 0x10)`; 0, 2 → `main_set_pod_camera_kind(1)`, phase := 1, `aim_at(own marker)`, `place_at_player`; 0..2 → `main_set_dialog_shot(shot, argument)` | – | – | – | – |
| C17 | `func_80801228_chdinofamilymother` (end the shot) | phase | phase ≠ 0 → `main_leave_pod(0, actor)`, phase := 0 | `int` without `return` | – | – | – |
| C18 | `chdinofamilymother_entrypoint_0` | – | – | the descriptor | – | registry row | – |

Exceptions: none to O6/O7. **O9**: C1 (the pitch conversion), C2 (ten
conversions), C14 (two pitch conversions; the velocity and range
arguments there are integer literals). Random: C1 (one draw in 0x14D),
C14 (`next_unit` per asset choice, `next_float_in` per pitch).


### 2.1 Main items of the calls (plan check 5c-2, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the port item's name, or the existing world-trait method's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800F3780` | `bt_core::math::curve_lookup::CurvePoint::evaluate` | no world (a table and a value) | direct |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | no world | direct |
| `func_800EF334` | `bt_core::math::vec3::scale_assign` | no world | direct |
| `func_800EEC30` | `bt_core::math::vec3::set_direction` | no world | direct |
| `_subaddiefind_entrypoint_2` | `bt_game_core::actors::framework::kit::find::first_of_id` | no world | direct (through `ActorWorld`) |
| `func_800FFAB0` | `bt_game_core::actors::framework::manager::Framework::mark_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `func_80101180` | `bt_game_core::actors::framework::messages::send_to_actor_id` | `ActorWorld` | direct |
| `func_800C4140` | `bt_audio::sfx::SoundSources::play_packed_positional` | method of `SoundSources` | services: `SoundWorld::play_packed_positional_sound( &mut self, packed_sound: i32, position: &Vec3, packed_distances: i32, )` |
| `func_800DC178` | `bt_core::math::rng::Rng::next_float_in` | method of `Rng` | services: `next_float_in` (the port item's name) |
| `func_800DC0C0` | `bt_core::math::rng::Rng::next_unit` | method of `Rng` | services: `next_unit` (the port item's name) |
| `func_801022E4` | `bt_game_core::actors::framework::animation::playback::animation_id` | `AnimationWorld` | services: `animation_id` (the port item's name) |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed` (the port item's name) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation` (the port item's name) |
| `func_80101F24` | `bt_game_core::actors::framework::animation::playback::timer` | `AnimationWorld` | services: `timer` (the port item's name) |
| `_subaddieaudioquick_entrypoint_3` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at` (the port item's name) |
| `_subaddieskeleton_entrypoint_0` | `bt_game_core::actors::framework::kit::skeleton::bone_position` | `ResourceWorld` | services: `bone_position` (the port item's name) |
| `_subaddiedialog_entrypoint_7` | `bt_game_core::actors::framework::kit::talk::approach` | `ApproachWorld` | services: `approach` (the port item's name) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog` (the port item's name) |
| `_subaddiedialog_entrypoint_4` | `bt_game_core::actors::framework::kit::talk::talk_button` | `ActorWorld + PlayerWorld + PartyWorld + EngineWorld` | services: `talk_button` (the port item's name) |
| `func_80103EF4` | `bt_game_core::actors::framework::metrics::scaled_model_height` | `ActorWorld + ModelWorld` | services: `scaled_model_height` (the port item's name) |
| `func_80103EAC` | `bt_game_core::actors::framework::metrics::scaled_model_radius` | `ActorWorld + ModelWorld` | services: `scaled_model_radius` (the port item's name) |
| `func_801015D0` | `bt_game_core::actors::framework::model_draw::standard_pre_draw` | `DrawWorld` | services: `standard_pre_draw` (the port item's name) |
| `func_800F64A4` | `bt_game_core::actors::player::api::queries::has_transformation_in` | `PlayersState` | services: `PlayerWorld::has_transformation_in( &mut self, player: PlayerSlot, transformations: TransformationMask, ) -> bool` |
| `func_800F5410` | `bt_game_core::actors::player::lifecycle::common::CommonState::transformation` | method of `CommonState` | services: `PlayerWorld::transformation_of(&mut self, player: PlayerSlot) -> TransformationId` |
| `func_800F54E4` | `bt_game_core::actors::player::party::roster::Players::main` | method of `Players` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `func_800D0C78` | `bt_game_core::collectibles::registry::collect_jiggy` | `CollectibleServices` | services: `CollectiblesWorld::collect_jiggy(&mut self, jiggy: CollectibleRef, silent: bool)` |
| `func_800D1000` | `bt_game_core::collectibles::registry::spawn_collectible` | `CollectibleServices` | services: `CollectiblesWorld::spawn_collectible( &mut self, item: CollectibleRef, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>, )` |
| `_capod_entrypoint_13` | `bt_game_core::subsystems::camera::pod::main_enter_pod_with_node_camera` | `PodWorld` | services: `main_enter_pod_with_node_camera` (the port item's name) |
| `_capod_entrypoint_2` | `bt_game_core::subsystems::camera::pod::main_enter_pod` | `PodWorld` | services: `main_enter_pod` (the port item's name) |
| `_capod_entrypoint_3` | `bt_game_core::subsystems::camera::pod::main_leave_pod` | `PodWorld` | services: `main_leave_pod` (the port item's name) |
| `_capod_entrypoint_7` | `bt_game_core::subsystems::camera::pod::main_set_dialog_shot` | `PodWorld` | services: `main_set_dialog_shot` (the port item's name) |
| `_capod_entrypoint_8` | `bt_game_core::subsystems::camera::pod::main_set_pod_camera_kind` | `PodWorld` | services: `main_set_pod_camera_kind` (the port item's name) |
| `_capod_entrypoint_6` | `bt_game_core::subsystems::camera::pod::main_start_node_camera` | `PodWorld` | services: `main_start_node_camera` (the port item's name) |
| `_glcutDll_entrypoint_19` | `bt_game_core::subsystems::cutscene::director::cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::cutscene_runs(&mut self, cutscene: i32) -> bool` |
| `_glcutDll_entrypoint_17` | `bt_game_core::subsystems::cutscene::director::end_cutscene` | `DirectorBounds` | services: `CutsceneWorld::end_cutscene(&mut self)` |
| `_glcutDll_entrypoint_20` | `bt_game_core::subsystems::cutscene::director::ending_cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| `_glcutDll_entrypoint_23` | `bt_game_core::subsystems::cutscene::director::in_cutscene_map` | `DirectorBounds` | services: `in_cutscene_map` (the port item's name) |
| `_glcutDll_entrypoint_24` | `bt_game_core::subsystems::cutscene::director::start_cutscene_keeping_music` | `DirectorBounds` | services: `CutsceneWorld::start_cutscene_keeping_music( &mut self, cutscene_map: crate::world::manager::MapId, return_map: Option<crate::world::manager::MapId>, cutscene: Option<i32>, )` |
| `_gcdialogcamera_entrypoint_0` | `bt_game_core::subsystems::dialog::camera::ShotCode::dialog_camera_takes` | method of `ShotCode` | services: `dialog_camera_takes` (the port item's name) |
| `_gcdialogcamera_entrypoint_6` | `bt_game_core::subsystems::dialog::camera::aim_at` | `DialogCameraBounds` | services: `aim_at` (the port item's name) |
| `_gcdialogcamera_entrypoint_8` | `bt_game_core::subsystems::dialog::camera::place_at_player` | `DialogCameraBounds` | services: `DialogWorld::place_dialog_camera_at_player(&mut self)` |
| `_gcdialogcamera_entrypoint_4` | `bt_game_core::subsystems::dialog::camera::set_shot_position` | `DialogCameraBounds` | services: `set_shot_position` (the port item's name) |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | services: `set_shot_scaled` (the port item's name) |
| `func_80105A5C` | `bt_game_core::subsystems::paths::follower::at_path_end` | `ActorWorld + PathState` | services: `at_path_end` (the port item's name) |
| `func_80105834` | `bt_game_core::subsystems::paths::follower::follow_path` | `PathsEnv` | services: `follow_path` (the port item's name) |
| `func_80105494` | `bt_game_core::subsystems::paths::follower::follower` | `ActorWorld + PathState` | services: `follower` (the port item's name) |
| `func_80105998` | `bt_game_core::subsystems::paths::follower::parameter_passed` | `ActorWorld + PathState` | services: `parameter_passed` (the port item's name) |
| `func_80105A9C` | `bt_game_core::subsystems::paths::follower::set_path_speed` | `ActorWorld + PathState` | services: `set_path_speed` (the port item's name) |
| `_sudeflect_entrypoint_1` | `bt_game_core::subsystems::physics::deflect::keep_out_of_cylinder` | `DeflectWorld` | services: `keep_out_of_cylinder` (the port item's name) |
| `func_8010C93C` | `bt_game_core::subsystems::physics::push_out::push_players_out_of_actor` | `PhysicsEnv` | services: `push_players_out_of_actor` (the port item's name) |
| `func_800DA524` | `bt_game_core::subsystems::progress::GameFlags::clear` | method of `GameFlags` | services: `ProgressWorld::clear_progress_flag(&mut self, flag: GameFlag)` |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800DA544` | `bt_game_core::subsystems::progress::GameFlags::set` | method of `GameFlags` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `func_800EA05C` | `bt_game_core::world::manager::WorldManager::current_map` | method of `WorldManager` | services: `ManagerWorld::current_map(&mut self) -> MapId` |
| `func_800BEF00` | `bt_game_core::world::spatial::map_query::map_segment_hit` | `MapQueryWorld` | services: `map_segment_hit` (the port item's name) |
| `func_800DF744` | `bt_render::model::settings::DrawSettings::set_part_selector` | method of `DrawSettings` | services: `set_part_selector` (the port item's name) |
| `func_800BA1D0` | `bt_render::particles::emitter::Emitter::spawn_in_box` | method of `Emitter` | services: `spawn_in_box` (the port item's name) |
| `func_800BA22C` | `bt_render::particles::emitter::Emitter::spawn` | method of `Emitter` | services: `spawn` (the port item's name) |
| `func_800BA450` | `bt_render::particles::emitter::EmitterSettings::set_acceleration_range` | method of `EmitterSettings` | services: `set_acceleration_range` (the port item's name) |
| `func_800BA670` | `bt_render::particles::emitter::EmitterSettings::set_asset_type_from` | method of `EmitterSettings` | services: `set_asset_type_from` (the port item's name) |
| `func_800BA930` | `bt_render::particles::emitter::EmitterSettings::set_velocity_box` | method of `EmitterSettings` | services: `set_velocity_box` (the port item's name) |
| `func_800BAA60` | `bt_render::particles::emitter::EmitterSettings::set_velocity_radial` | method of `EmitterSettings` | services: `set_velocity_radial` (the port item's name) |
| `func_800B53A4` | `bt_render::particles::manager::EmitterManager::add` | method of `EmitterManager` | services: `add` (the port item's name) |
| `func_800BBCB8` | `bt_render::particles::script::create_from_script` | no world | services: `create_from_script` (the port item's name) |
| `func_800BABB8` | `bt_render::particles::script::run_script` | no world | services: `run_script` (the port item's name) |

## 3. State (`Content::npc.mother`)

The mother's two approach-talk records (ROM, `ApproachDialog` as 5c-5's
stand-in) have their first dialog written by C10 by the player's form;
the write persists for the session (it is never restored). Planned as
`MotherState { missing: ApproachDialog, home: ApproachDialog }` in
`Content::npc`, initialised from the ROM (the conventions' "initialised
data the code writes").

## 4. Types

```rust
// mother.rs
/// T1. Local block.
pub struct MotherLocal { pub talk_point: Vec3 /* +0x18 */, pub unread_24: [u32; 4], pub shot: i32 /* +0x34: 0 none, 1 framed, 2 node */ }
/// T2. `Content` state (R-state).
pub struct MotherState { pub missing: ApproachDialog, pub home: ApproachDialog }
pub struct MotherData { pub framing: [f32; 4], pub camera_point: Vec3, pub box_points: [Vec3; 2],
    pub dust: [ParticleScriptRef; 2], pub animations: [AnimationRow; 10] }
pub mod mother_states { /* TALK 1, CALLING 2, ASK_SMALL 3, ASK_MISSING 4, NONE_BACK 5, ALL_BACK 6, REWARD 7,
    WAITING 8, DONE 9, ENDING 10 */ }
// missing_kid.rs
pub mod missing_states { /* HOME_WALK 1, CAVE_WALK 2, ARRIVING 3, HOME 4, TALKING 5, ENDING 7 */ }
// fx.rs
pub struct FamilyFxData { pub dust: [ParticleScriptRef; 3], pub times: [f32; 4] /* copied, unread */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chdinofamilyfx_entrypoint_0` | `fx::update_footsteps(world, actor)` (pub: five kinds call it) | ported | C1 | fixed |
| F2 | `func_80800A28_chdinofamilyfx` | `fx::dust_burst(world, point, yaw, count, script)` | ported | C2 | preferred |
| F3 | `func_80800000_chdinofamilymissing` | `missing_kid::first_update` | ported | C3 | fixed |
| F4 | `func_80800104_chdinofamilymissing` | `missing_kid::update` (both slots) | ported | C4 | fixed |
| F5 | `func_80800324_chdinofamilymissing` | `missing_kid::cutscene_step` | ported | C5 | fixed |
| F6 | `func_80800418_chdinofamilymissing` | `missing_kid::set_walk_speed` | ported | C6 | preferred |
| F7 | `func_808004A4_chdinofamilymissing` | `missing_kid::on_message` | ported | C7 | fixed |
| F8 | `chdinofamilymissing_entrypoint_0` | `missing_kid::missing_kid_info` | ported | C8 | fixed |
| F9 | `func_80800000_chdinofamilymother` | `mother::first_update` | ported | C9 | fixed |
| F10 | `func_808000A0_chdinofamilymother` | `mother::update` | ported | C10 | fixed |
| F11 | `func_80800218_chdinofamilymother` | `mother::on_message` | ported | C11 | fixed |
| F12 | `func_808005EC_chdinofamilymother` | `mother::enter_talk_state(world, actor, state: AnimationIndex)` | ported | C12 | fixed |
| F13 | `func_808008E4_chdinofamilymother` | `mother::push_players_out` | ported | C13 | preferred |
| F14 | `func_8080096C_chdinofamilymother` | `mother::stomp_effects` | ported | C14 | preferred |
| F15 | `func_80801118_chdinofamilymother` | `mother::start_node_shot` | ported (not `dialog_shot`: §10) | C15 | preferred |
| F16 | `func_8080119C_chdinofamilymother` | `mother::frame_for_dialog` | ported | C16 | preferred |
| F17 | `func_80801228_chdinofamilymother` | `mother::end_shot` | ported | C17 | preferred |
| F18 | `chdinofamilymother_entrypoint_0` | `mother::mother_info` | ported | C18 | fixed |

18 originals, 18 items.

## 6. The cut

`styracosaurus_family/fx.rs`, `missing_kid.rs`, `mother.rs`;
`styracosaurus_family/mod.rs` only declares the modules (**Plan check 5c-2 (placement rule 2026-12-19, D-W5-88; T7):** was: it holds the ids and the maps); `fx.rs` holds `messages` and the maps, the actor ids are `bt_game_content::actor_ids` constants (the wagon's 0x52D is main's `heal::SICK_DINOSAUR`): the ids (`MOTHER` 0x290, `SICK`
0x291, `SMALL` 0x292, `MISSING` 0x293, `WAGON` 0x52D) and the maps
(`FAMILY_CAVE` 0x118, `STATION` 0x114).

## 7. Idioms

- C1's four-feet blocks: one private helper `four_feet(world, actor,
  base_yaw, count, cave)` called in the original's order (bones 0x10,
  6, 0x14, 0x1E); the 0x14C case keeps its first-match chain.
- C12's fall-through: a `loop`-free `match` that computes the next
  state explicitly (2 → 3 → 4 → 5), keeping each test's order.

## 8. Names

N1 flags: main's `GameFlag::CHILD_HEALED` (0x15E, set by the heal spell), `GameFlag::SICK_CHILD_CARRIED` (0x189, main's `HEAL_SPELL_LEARNT` renamed by the first family unit, D-W5-89; the sick child sets it when carried), `SMALL_GROWN`
(0x15F; the small child sets it when grown), `MISSING_HOME` (0x8A), `MISSING_WALKING` (0x588). N2 cutscenes
`MISSING_ARRIVES` (0x35), `MISSING_SEEN` (0x38). N3 the jiggy 0x2B
(`SCROTTY_JIGGY`); pod owner `MOTHER_SHOT` (0x27). N4 forms 1, 10, 11,
0x1000 as 4c's `TransformationId` / mask constants. N5 messages:
`CHILD_HELPED` (0x33) is the catalogue's `Message::CHILD_HELPED` (D-W5-89);
`MOTHER_CALLS` is a `styracosaurus_family::fx::messages`
constant (P1-01; `alien_family.md` §0.4); `MAP_LOADED` (0x49, P1-02),
`DIALOG_FRAME_SHOT` (0x57) global.

## 9. For the specification and the adapter

- C10, T2: the specification compares the two records in `Content`
  after each update.
- C2: ten conversions; entries at half-integers and past the `i16`
  range for the `(i16)(i32)` pair.
- C12 state 4 with an unknown form: the oracle reads stack garbage; the
  adapter excludes forms other than 1, 10, 11 for this entry
  (Q-5c2-10).
- DEVIATIONS (P1-10): C12 state 4 panics "mother: no dialog for this
  form" where the original reads an uninitialised dialog id; row marked
  as a glitch candidate (P1-22). Before the port, the placement check
  (the ROM walk, as Q-5a1-14) confirms that only forms 1, 10 and 11 reach
  the family cave; were another form reachable, the answer is a fixed
  value with a DEVIATIONS row instead (P1-10), which goes back to the
  coordinator.

## 10. Considered and rejected

- Merging the mother's shot helpers into 5c-5's `dialog_shot`: her
  phases are numbered differently (1 framed, 2 node), the enter call
  adds 0x10 to the flags, and the framing aims the camera at her
  marker (`aim_at`) instead of a framing table; F15 to F17 stay hers.
- One update for the missing kid's two slots: the descriptor names
  the same function twice; one function, two registry slots.

## 11. Open questions

- **Q-5c2-10** (O-uninit): C12 state 4 reads an uninitialised dialog id
  when the player's form is not 1, 10 or 11. (a) panic "mother: no
  dialog for this form" (recommended: the forms possible in the cave
  are the three); (b) skip the `say`. Assumed (a).
  **Answered (2026-12-12, P1-10):** (a): panic with the unique message,
  a DEVIATIONS row marked as a glitch candidate, the placement walk first
  (§9).
- **Q-PC2-2** (plan check 5c-2; `PC_5c-2.md` §6): 0x33. The family's `CHILD_HELPED` (missing, sick, small to the mother) and main's heal spell, which sends 0x33 to the wagon (0x52D) as its private `DINOSAUR_MESSAGE`. Recommended: a catalogue entry (the senders are in core and content).
  **Answered (provisional, D-W5-89, 2026-12-22):** 0x33 is the catalogue's `Message::CHILD_HELPED`; `heal.rs` and the family use it; the first Styracosaur family unit to land (`styracosaurus_family`, else `styracosaurus_children`) adds it and switches `heal.rs` (a local hunk).
- **Q-PC2-3** (plan check 5c-2; `PC_5c-2.md` §6): flag 0x189. Main names it `GameFlag::HEAL_SPELL_LEARNT`; its only setter in the decomp is the sick child when carried away, its wagon clears it at home. Recommended: rename to the setter's meaning.
  **Answered (provisional, D-W5-89, 2026-12-22; for the author: renames a landed core flag):** renamed `GameFlag::SICK_CHILD_CARRIED` by the first Styracosaur family unit to land (`styracosaurus_family`, else `styracosaurus_children`), with `heal.rs`'s users (D-W5-84's form).

## 12. Checks

- [x] 18 functions, 18 items
- [x] stop points C1, C2, C14; random draws named
- [x] `Content` state named (T2)
- [x] no values of initialised data quoted (packed sound words are code constants, not listed)
- [x] declarations in the scratch crate (`src/npc/styracosaurus_family.rs`); `cargo check` passes
