# Plan: `actors::npc::piglets`, `actors::npc::ufo_aliens` (from `ch/poolkids.c`, `ch/lagoon/ufoint.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-3 (2026-12-22):** checked against main (`PC_5c-3.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 25 of 25; `poolkids.c` 14 of 20, `ufoint.c` 11 of 26, the rest 5d-3's and 5a-4's). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. Renamed in the rows to main's names: `ActorAnimations::of_actor` (was `animation_of`), `playback::timer`/`set_timer` (were the animation timer, `set_animation_timer`), `draw_mode`/`set_draw_mode` (+0x77 bits 3..0, main's `BehaviourFlags` field; P1-17's neutral name replaced, D-W5-87), `push_main_player_out_of_sphere` (was `push_out_of_sphere(main, …)`), `start_dialog` (was `say`), `MorphSection::apply_weights` with `Model::section_offset`/`unchecked_section_offset` (was `apply_morph`), `main_enter_pod_with_node_camera` (was `start_node_camera(own, None, …)`), `main_release_pod` (was `release_pod_camera`), `add_assign_xz_direction` (was `offset_along_yaw`), `sync_marker_rotation` (was `sync_marker`), `next_float_in`/`next_unit` (were `random_f32_in`/`random_f32`), `collect_jiggy(jiggy, silent)`, `spawn_ripple`, `spawn_flat_splash`, `spawn_splash`, `spawn_air_bubbles`, `EmitterSettings::set_velocity_box`, `spawn_particles` (were `ripple`, `splash25d`, `splash`, `air_bubbles`, `set_velocity_range`, `release_emitter`), `kit::talk::approach` (was `talk_on_approach`), `run_sound_script` (was `play_source`), `play_positional_sound_muffled_underwater` (was `play_sound_at`), `main_player_push_out_of_cylinder` (was `keep_out_of_cylinder`, `func_8008FB10`), the light calls `allocate_light`, `set_light_colour`, `set_light_radii`, `set_light_flags`, `set_light_position`, `set_light_lit` (`LightList`), `drawn_point_or_position` (was `bone_point`), `geometry::lerp`, `set_part_selector` (was `set_model_part`), `PresentationFlags::kind_index` (+0x79 bits 7..4), message `DIALOG_AIM_YOURSELF`. The controller's power is the free function `ufo_interior::controller_power` (P2-23; there is no `UfoPowerView`): whichever of this unit and 5d-3 U1 lands first adds it; if this unit is first, it adds a stub module holding only that function (Q-PC3-2, D-W5-96). Flags 0x166, 0x167, 0x9F0 get one `GameFlag` constant each (P2-27, T8: 0x167 is gameflags.h's `PHYSICAL_HFP_DRAINED_HOT_POOL`), not on main yet: the first lander adds them, `piglets::shared` and `ufo_aliens::shared` re-export them under N1's names (`PC_5c-3.md` §5). `CONTROLLER` 0x1C5 is used by 5d-3's controller and 5a-4's generators too: it goes to `actor_ids` (T7). Hooks and services follow rules 19/19a and D-W5-52 (the erratum above).

Group 5c-3, unit 7 of 7. Group conventions, flag views, messages and
demand: `oogle_boogles.md` §0. Both TUs are shared (§6); this plan names
the variables the parts share (N1), the other parts plan against them.

## 1. Summary

**Piglets** (Jolly Roger's Lagoon, kinds 0x3A3 and 0x3A4): two piglets
by the pool talk on approach; their texts follow two pool flags (toxic
water cleaned, cold water warmed). With both set, the line request gives
jiggy 0x22; 0x3A3 frames the two pool cutscenes; in the ending both
splash in the pool. **UFO aliens** (kinds 0x1C3, 0x1C6, 0x1C7): three
aliens inside the UFO talk (the entry changes once the UFO is powered),
play step sounds, and dance once it is powered; the dancer (0x1C7) has
a flashing antenna light. Their draw dims with the controller's power.
25 functions: `piglets` 14, `ufo_aliens` 11.

## 2. Contract (ids C)

A piglet's local block is `PigletLocal` (T1: the return state +0x28,
the morph weight +0x2C, the section +0x30); the timer (+0x58) its
countdown; the kind index (0 for 0x3A3, 1 for 0x3A4) picks its ROM rows.
An alien's `partner` (+0x3C, Q-5-5) is the controller's marker; the
dancer's two antenna lights are `PresentationFlags::kind_index` (+0x79
bits 7..4, left) and `kind_value` (right); data block 0 holds its light (T2); +0x5F the hum's handle.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chpoolkids_entrypoint_0`, `chpoolkids_entrypoint_1` | – | – | descriptors: 0x3A3 (update C3, alternative update the framework's `follow_path`, draw `draw_with_message_setup`, first update C2, spawn, message C5); 0x3A4 the same with update C4 and the standard draw | – | registry rows | – |
| C2 | `func_80800024_chpoolkids` (first update) | local section | `section_of()` (called without the actor [D]) → section; `probe_section_floor(own, section, true)` | `int` without `return` [D] | – | – | – |
| C3 | `func_80800058_chpoolkids` (0x3A3 update) | morph, `draw_mode` (+0x77 bits 3..0), return state, timer | `ActorAnimations::of_actor` some: `animation_id` = 0x2B9 → t := `playback::timer`; morph := `sin_degrees(remap_clamped(t, 0.75, 0.99, 0, 180))`; `set_draw_mode(2)` for 0.33 < t < 0.52, else 1; other animation → draw mode 1, morph 0. `push_main_player_out_of_sphere(position, 60, 60)`. **1** return := 1; `approach_by_form(own, position, rules[0], waiting texts)` (5 rows, result unread); C12. **2** C12. **3** C12; `step_timer_or_expire(timer)` → `end_cutscene`. **4**, **5** return := state; approach with the clean-only / warm-only texts (4 rows); C12. **6** C10; C11(0.55) | – | – | – | – |
| C4 | `func_80800290_chpoolkids` (0x3A4 update) | return state | push as C3. **1**, **4**, **5** as C3 with row 1 and C13; **2** C13; **6** C9, C10, C11(0.9). No state 3 arm | – | – | – | – |
| C5 | `func_808003DC_chpoolkids` (message) | – | `DIALOG_ENDED` → C8(low half). `LINE_REQUEST` (0x0C) → cleaned and warmed → `start_dialog(own, 0x1022, 6, position, 0xA0)`; cleaned only → 0x1021; else 0x1020; → 3. `PRE_DRAW` → `MorphSection::apply_weights` over the model's morph section (`Model::section_offset`, `unchecked_section_offset`) and `vertices_with(own, model)`, weights `[morph, morph]` (services `apply_morph_weights`, `ModelRenderWorld`'s name); `standard_pre_draw`. `MAP_LOADED`: not 0x3A3 → 0; cleaning cutscene runs → `main_enter_pod_with_node_camera(own, None, 0x1F, 0x2830)`; warming → `(own, None, 0x2A, 0x2830)`; neither → 0. `ACTIVATED` → C7. `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing[kind], scale)`. Others 0; handled 1 | the argument's two halves (`PK2`) | – | – | 0x3A4's `PRE_DRAW` arm: its standard draw sends none |
| C6 | `func_80800618_chpoolkids` (credits) | state, position | `play_animation(6)`; position := `credits_point[kind]` (`vec3::copy`); 0x3A4: `set_smooth_transition(false)`, `set_looping(false)`. Not ending → `add_assign_xz_direction(position, next_float_in(0, 359), next_float_in(0, 200))` (**two draws**, §9); `sync_marker_rotation` | K&R | – | – | – |
| C7 | `func_808006F8_chpoolkids` (activated) | flags | ending → C6. Else cleaning or warming cutscene runs → clear `POOL_CUE_A`, `POOL_CUE_B`. Else cleaned only → `play_animation(4)`; warmed only → 5; both → C6 | K&R | – | – | – |
| C8 | `func_808007F0_chpoolkids` (dialog ended) | timer, state | 0x1020, 0x1021 → `main_release_pod`, `end_cutscene`. 0x1022 → `collect_jiggy(0x22, true)` (main's `silent`; the C's third argument unread), timer := 4.5, `play_animation(3)`. Others → `play_animation(return state)` | K&R; the third parameter unread | – | – | – |
| C9 | `func_80800884_chpoolkids` (face the player) | target yaw | not ending (the call passes the actor, unread [D]) → p := `player_or_camera_position`; target yaw := `yaw_towards(own, p)`; `turn_yaw(0.15, 4, 120)` | – | – | – | – |
| C10 | `func_808008DC_chpoolkids` (ripples) | timer | `step_timer(timer)`; ≤ 0 → `spawn_ripple(3, position)`, timer := `next_float_in(0.6, 1.2)` (**one draw**) | K&R | – | – | – |
| C11 | `func_80800944_chpoolkids` (splash) | – | `has_passed(time)` → p := position; `play_one_shot(p, splash)`; `spawn_ripple(3, p)`; `spawn_flat_splash(p)`; e := `spawn_splash(p, 35)`; `EmitterSettings::set_velocity_box(e, …)`, `spawn_particles(e, 6)` twice (two ranges); p.y −= 30; e := `spawn_air_bubbles(p, 20, position y, 1)`; one range; `spawn_particles(e, 4)` | the ranges are code literals | – | – | – |
| C12 | `func_80800AA0_chpoolkids` (0x3A3's cues) | – | four `play_one_shot_at(own, position, cue_sounds[i], time)` (`_subaddieaudioquick_entrypoint_3`) | the times passed as float bits through `int` [D: bits]; `int` without `return` [D] | – | – | – |
| C13 | `func_80800B38_chpoolkids` (0x3A4's call) | – | `play_one_shot_at_any(own, position, call_sound, call_marks)` | `int` without `return` [D] | – | – | – |
| C14 | `chlagoonufoint_entrypoint_1`, `chlagoonufoint_entrypoint_2`, `chlagoonufoint_entrypoint_3` | – | – | three descriptors alike: update C20, alternative update the standard `func_80102EC0`, draw C21, first update C17, spawn, message C22. `_3` returns the table without `&` (the same address) [D] | – | registry rows | – |
| C15 | `func_80800744_chlagoonufoint` (talk) | – | `UFO_POWERED` → entry 1, else entry 0; `kit::talk::approach(own, position, entry)` (`_subaddiedialog_entrypoint_7`, Q-5a4-13) | the actor as a word | – | – | – |
| C16 | `func_8080078C_chlagoonufoint` (controller's marker) | – | `first_of_id(CONTROLLER, 0)`; its marker | **no controller: a read through null** | – | panic (§9) | – |
| C17 | `func_808007B4_chlagoonufoint` (first update) | partner, state, animation timer | partner := C16; ending → `play_animation(3)`; 0x1C7 → `playback::set_timer(next_unit())` (**one draw**) | the kind read through the ids word | – | – | – |
| C18 | `func_80800820_chlagoonufoint` (hum) | +0x5F | handle 0 → handle := `run_sound_script(None, point, hum)` (`SoundSources::run_script`; the result stored in a byte); `run_sound_script(handle, point, None)` | the `s32` handle truncated to `u8` | – | – | – |
| C19 | `func_80800878_chlagoonufoint` (step sound) | – | `play_positional_sound_muffled_underwater(sound, 1.0, 0x55F0, position, 500, 1000)` | – | – | – | – |
| C20 | `func_808008C8_chlagoonufoint` (update) | state, lights, animation timer | `main_player_push_out_of_cylinder(position, 240, 0, 100)`. **1** C15, then as 2. **2** by kind: `first_passed(step times[k])` → C19(0x5C1 / 0x5BF / 0x5C0 for 0x1C6 / 0x1C7 / others); `UFO_POWERED` → `play_animation(3)`; 0x1C7 → `playback::set_timer(next_unit())` (**one draw**); return. **3** 0x1C7: t := `playback::timer`; left, right := 0; 0.05 < t < 0.12 → left; 0.23 < t < 0.3 → right; in (0.39, 0.45), (0.48, 0.54) or (0.58, 0.64) → both. Light none → `allocate_light`, `set_light_colour`, `set_light_radii`, `set_light_flags(1)` (`LightList`). a, b := `drawn_point_or_position(4)`, `drawn_point_or_position(5)`; point := both → `geometry::lerp(b, a, 0.5)`, left → b, else a; `set_light_position(point)`; `set_light_lit(left or right)`; either → C18(point). Then C15 (all kinds) | the step times and the light's radii as float bits in byte tables [D: bits]; the colour as three words | – | – | – |
| C21 | `func_80800CD4_chlagoonufoint` (draw) | – | `clear_part_selectors`; 0x1C6 → parts 3, 4 := 1; 0x1C7 → parts 6, 7 := 1, part 8 := left, part 9 := right (`set_part_selector`); others → part 5 := 1. Partner some → b := `truncate_to_i32((ufo_interior::controller_power(controller) × 0.8 + 0.2) × 255)` (5d-3 U1's free function, P2-23) (§6.1 stop point); `set_env_colour(b, b, b, 0xFF)`; `set_standard_draw` | the controller's local word 3 (+0x24) through `of_marker` (inside 5d-3's `controller_power`) | – | – | – |
| C22 | `func_80800E00_chlagoonufoint` (message) | state | `DIALOG_ENDED` → `play_animation(1)`. `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)` (the scale passed as a pointer: the same register, o32 [D]). Others 0; handled 1 | – | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random: C6 (two), C10 (one),
C17 (one), C20 (one per powered frame of 0x1C7 in states 1 and 2).

### 2.1 Main items of the calls (plan check 5c-3, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the existing world-trait method's name, or a name main's services traits already use with the same parameters, or the port item's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item. The piglets' and the aliens' rows are one table. No call goes to 5c-5's `dialog_shot`: the pool cutscenes' pod calls (C5, C8) are main's `main_enter_pod_with_node_camera` and `main_release_pod`. The aliens' controller power is not a main item: it is the free function `ufo_interior::controller_power(world, controller) -> f32` (P2-23, `ufo_interior.md` F9), added by whichever of this unit and 5d-3 U1 lands first (a stub module with that one function if this unit is first; Q-PC3-2, D-W5-96).

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800EFE50` | `bt_core::math::geometry::lerp` | no world | direct |
| `func_800F10B4` | `bt_core::math::scalar::remap_clamped` | no world | direct |
| `func_80013970` | `bt_core::math::trig::sin_degrees` | no world | direct |
| `func_800EF1B8` | `bt_core::math::vec3::add_assign_xz_direction` | no world | direct |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | no world | direct |
| `func_80100094` | `bt_game_core::actors::framework::array::Actor::local_data` | method of `Actor` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| `func_80106790` | `bt_game_core::actors::framework::array::ActorArray::of_marker` | method of `ActorArray` | direct (through `ActorWorld`) |
| `_subaddiefind_entrypoint_2` | `bt_game_core::actors::framework::kit::find::first_of_id` | no world | direct (through `ActorWorld`) |
| `func_80102BF8` | `bt_game_core::actors::framework::rotation::Actor::turn_yaw` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80102D78` | `bt_game_core::actors::framework::rotation::yaw_towards` | no world | direct (a pure function of the `Actor`) |
| `func_800B2768` | `bt_assets::model::Model::section_offset` | method of `Model` | services: `section_offset` (the port item's name) |
| `func_800B2840` | `bt_assets::model::Model::unchecked_section_offset` | method of `Model` | services: `ModelWorld::model_bounds(&mut self, model: AssetRef) -> (Vec3, f32)`; `ModelWorld::model_vertices(&mut self, model: AssetRef) -> VertexBufferRef` |
| `func_800C4104` | `bt_audio::sfx::SoundSources::play_positional` | method of `SoundSources` | services: `SoundWorld::play_positional_sound_muffled_underwater( &mut self, sound: i32, pitch: f32, volume: i32, position: &Vec3, near: f32, far: f32, )` |
| `func_800C4350` | `bt_audio::sfx::script::SoundSources::run_script` | method of `SoundSources` | services: `SoundWorld::run_sound_script( &mut self, source: Option<SourceId>, position: Option<&Vec3>, script: Option<SoundScriptRef>, ) -> Option<SourceId>` |
| `func_800DC178` | `bt_core::math::rng::Rng::next_float_in` | method of `Rng` | services: `next_float_in(&mut self, low: f32, high: f32) -> f32` (as main's `BatteryServices`, `BreakServices`, `FireTorchServices`) |
| `func_800DC0C0` | `bt_core::math::rng::Rng::next_unit` | method of `Rng` | services: `next_unit(&mut self) -> f32` (as main's `BillDrillServices`, `CannonServices`, `ClimbServices`) |
| `func_800D9078` | `bt_core::time::FrameTime::step_timer` | method of `FrameTime` | services: `step_timer(&mut self, timer: &mut f32) -> bool` (the port item's name over `EngineWorld::frame_time`; not `StateMachineWorld::step_timer`, the player's) |
| `func_801022E4` | `bt_game_core::actors::framework::animation::playback::animation_id` | `AnimationWorld` | services: `animation_id(&mut self, actor: ActorIndex) -> i32` (as main's `AnimSlotServices`, `BeehiveServices`, `CharacterServices`) |
| `func_80101E4C` | `bt_game_core::actors::framework::animation::playback::first_passed` | `AnimationWorld` | services: `first_passed(&mut self, actor: ActorIndex, times: &[f32]) -> Option<usize>` (as main's `BeehiveServices`, `PickupKindsServices`) |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed(&mut self, actor: ActorIndex, time: f32) -> bool` (as main's `BeehiveServices`, `StatueServices`, `SwitchServices`) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as main's `BatteryServices`, `BeehiveServices`, `CannonServices`) |
| `func_80101DAC` | `bt_game_core::actors::framework::animation::playback::set_looping` | `AnimationWorld` | services: `set_looping` (the port item's name) |
| `func_801020DC` | `bt_game_core::actors::framework::animation::playback::set_smooth_transition` | `AnimationWorld` | services: `set_smooth_transition` (the port item's name) |
| `func_80101EE4` | `bt_game_core::actors::framework::animation::playback::set_timer` | `AnimationWorld` | services: `set_animation_timer(&mut self, actor: ActorIndex, time: f32)` (as main's `SwitchServices`) |
| `func_80101F24` | `bt_game_core::actors::framework::animation::playback::timer` | `AnimationWorld` | services: `animation_timer(&mut self, actor: ActorIndex) -> f32` (as main's `BatteryServices`, `BeehiveServices`, `CannonServices`) |
| `func_80104248` | `bt_game_core::actors::framework::animation::pool::ActorAnimations::of_actor` | method of `ActorAnimations` | services: `play_animation_once(&mut self, actor: ActorIndex)` (as main's `JiggyServices`) |
| `func_80103014` | `bt_game_core::actors::framework::body::sync_marker_rotation` | `ActorWorld + PhysicsWorld + SpatialWorld + TriggerWorld + EngineWorld` | services: `sync_marker_rotation(&mut self, actor: ActorIndex)` (as main's `BreakServices`, `CollectibleServices`) |
| `_subaddieaudioquick_entrypoint_4` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at_any` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at_any( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, times: &[f32], ) -> bool` (as main's `FootwearServices`) |
| `_subaddieaudioquick_entrypoint_3` | `bt_game_core::actors::framework::kit::audio::play_one_shot_at` | `AnimationWorld + SoundWorld` | services: `play_one_shot_at( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, time: f32, ) -> bool` (as main's `BatteryServices`, `FootwearServices`) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc)` (as main's `Area51GateServices`, `DumbwaiterServices`, `WallCrusherServices`) |
| `_subaddiesect_entrypoint_2` | `bt_game_core::actors::framework::kit::section::probe_section_floor` | `ActorWorld + SpatialWorld` | services: `probe_section_floor(&mut self, actor: ActorIndex, section: i32, snap_to_floor: bool) -> bool` (as main's `BeehiveServices`, `MovePadsServices`, `NestsServices`) |
| `_subaddiesect_entrypoint_1` | `bt_game_core::actors::framework::kit::section::section_of` | `ActorWorld + SpatialWorld` | services: `section_of(&mut self, actor: ActorIndex) -> i32` (as main's `BeehiveServices`, `GlowboServices`, `MovePadsServices`) |
| `_subaddieskeleton_entrypoint_3` | `bt_game_core::actors::framework::kit::skeleton::drawn_point_or_position` | `ActorWorld + EngineWorld` | services: `drawn_point_or_position` (the port item's name) |
| `_subaddiedialog_entrypoint_8` | `bt_game_core::actors::framework::kit::talk::approach_by_form` | `ApproachWorld` | services: `approach_by_form( &mut self, actor: ActorIndex, point: &Vec3, rules: &ApproachRules, texts: &[FormDialog], ) -> Option<u32>` (as main's `SuperstashServices`) |
| `_subaddiedialog_entrypoint_7` | `bt_game_core::actors::framework::kit::talk::approach` | `ApproachWorld` | services: `approach(&mut self, actor: ActorIndex, point: &Vec3, dialog: &ApproachDialog) -> Option<u32>` (as main's `LobbyDoorServices`, `TempleDoorsServices`) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog( &mut self, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16, ) -> u32` (as main's `BatteryDoorServices`, `BubbleElevatorServices`, `JiggyServices`) |
| `func_80101870` | `bt_game_core::actors::framework::model_draw::set_standard_draw` | `DrawWorld + ManagerWorld` | services: `standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList)` (as main's `CannonServices`, `DumbwaiterServices`, `MovePadsServices`) |
| `func_801015D0` | `bt_game_core::actors::framework::model_draw::standard_pre_draw` | `DrawWorld` | services: `standard_pre_draw` (the port item's name) |
| `func_8010D600` | `bt_game_core::actors::framework::player_sense::player_or_camera_position` | `ActorWorld + PlayerWorld + ViewWorld` | services: `player_or_camera_position(&mut self) -> Vec3` (as main's `FootwearServices`) |
| `func_80103CB8` | `bt_game_core::actors::framework::vertices::vertices_with` | `ActorWorld + ModelWorld + ModelRenderWorld` | services: `vertices_with` (the port item's name) |
| `func_8008FB10` | `bt_game_core::actors::player::api::main_player::main_player_push_out_of_cylinder` | `PartyWorld + PlayerWorld` | services: `PlayerWorld::main_player_push_out_of_cylinder( &mut self, centre: &Vec3, top: f32, bottom: f32, radius: f32, ) -> bool` |
| `func_8008FB58` | `bt_game_core::actors::player::api::main_player::push_main_player_out_of_sphere` | `PartyWorld + PlayerWorld` | services: `PlayerWorld::push_main_player_out_of_sphere(&mut self, centre: &Vec3, height: f32, radius: f32) -> bool` |
| `func_800D0C78` | `bt_game_core::collectibles::registry::collect_jiggy` | `CollectibleServices` | services: `CollectiblesWorld::collect_jiggy(&mut self, jiggy: CollectibleRef, silent: bool)` |
| `_capod_entrypoint_13` | `bt_game_core::subsystems::camera::pod::main_enter_pod_with_node_camera` | `PodWorld` | services: `main_enter_pod_with_node_camera( &mut self, track: Option<MarkerId>, target: Option<MarkerId>, node: i32, flags: PodFlags, ) -> bool` (as main's `JinjoServices`, `SpellServices`, `WaspStatueServices`) |
| `_capod_entrypoint_14` | `bt_game_core::subsystems::camera::pod::main_release_pod` | `PodWorld` | services: `main_release_pod(&mut self, keep_view: bool) -> i32` (as main's `WashingMachineSwitchServices`) |
| `_glcutDll_entrypoint_19` | `bt_game_core::subsystems::cutscene::director::cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::cutscene_runs(&mut self, cutscene: i32) -> bool` |
| `_glcutDll_entrypoint_17` | `bt_game_core::subsystems::cutscene::director::end_cutscene` | `DirectorBounds` | services: `CutsceneWorld::end_cutscene(&mut self)` |
| `_glcutDll_entrypoint_20` | `bt_game_core::subsystems::cutscene::director::ending_cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | services: `set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32)` (as main's `SignpostServices`, `StopNSwopServices`) |
| `_fxairbub_entrypoint_1` | `bt_game_core::subsystems::effects::water::air_bubbles::spawn_air_bubbles` | `WaterBounds` | services: `EffectsWorld::spawn_air_bubbles( &mut self, position: &bt_core::math::vec3::Vec3, half_size: f32, count: f32, scale: f32, ) -> bt_render::particles::manager::EmitterId` |
| `_fxripple_entrypoint_0` | `bt_game_core::subsystems::effects::water::ripple::spawn_ripple` | `WaterBounds` | services: `EffectsWorld::spawn_ripple(&mut self, size: i32, position: &bt_core::math::vec3::Vec3)` |
| `_fxsplash_entrypoint_2` | `bt_game_core::subsystems::effects::water::splash::spawn_splash` | `WaterBounds` | services: `EffectsWorld::spawn_splash( &mut self, position: &bt_core::math::vec3::Vec3, size: f32, ) -> bt_render::particles::manager::EmitterId` |
| `_fxsplash25d_entrypoint_0` | `bt_game_core::subsystems::effects::water::splash_25d::spawn_flat_splash` | `WaterBounds` | services: `EffectsWorld::spawn_flat_splash(&mut self, position: &bt_core::math::vec3::Vec3)` |
| `func_800DA524` | `bt_game_core::subsystems::progress::GameFlags::clear` | method of `GameFlags` | services: `ProgressWorld::clear_progress_flag(&mut self, flag: GameFlag)` |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800C8A98` | `bt_render::lighting::light_list::LightList::allocate` | method of `LightList` | services: `allocate` (the port item's name) |
| `func_800C8E84` | `bt_render::lighting::light_list::LightList::set_color` | method of `LightList` | services: `set_light_colour(&mut self, light: LightId, colour: &IntRgb)` (as main's `CollectibleServices`, `LightServices`) |
| `func_800C8F64` | `bt_render::lighting::light_list::LightList::set_flags` | method of `LightList` | services: `set_light_flags(&mut self, light: LightId, flags: i32)` (as main's `BillDrillServices`, `CollectibleServices`, `LightServices`) |
| `func_800C8FE0` | `bt_render::lighting::light_list::LightList::set_lit` | method of `LightList` | services: `set_light_lit(&mut self, light: u32, lit: bool)` (as main's `CueLightServices`) |
| `func_800C8CB8` | `bt_render::lighting::light_list::LightList::set_position` | method of `LightList` | services: `set_light_position(&mut self, light: LightId, position: &Vec3)` (as main's `BillDrillServices`, `LightServices`, `TorpedoServices`) |
| `func_800C8D4C` | `bt_render::lighting::light_list::LightList::set_radii` | method of `LightList` | services: `set_light_radii(&mut self, light: LightId, radii: [f32; 2])` (as main's `CollectibleServices`, `LightServices`) |
| `_dbmorph_entrypoint_3` | `bt_render::model::morph::MorphSection::apply_weights` | method of `MorphSection` | services: `ModelRenderWorld::apply_morph_weights( &mut self, morphs: Option<ModelSectionRef>, vertices: VertexBufferRef, source: VertexBufferRef, enabled: u8, weights: &[f32], )` |
| `func_800DF3E0` | `bt_render::model::settings::DrawSettings::clear_part_selectors` | method of `DrawSettings` | services: `ModelRenderWorld::clear_part_selectors(&mut self)` |
| `func_800DF5D8` | `bt_render::model::settings::DrawSettings::set_env_color` | method of `DrawSettings` | services: `ModelRenderWorld::set_env_colour(&mut self, red: u8, green: u8, blue: u8, alpha: i32)` |
| `func_800DF744` | `bt_render::model::settings::DrawSettings::set_part_selector` | method of `DrawSettings` | services: `ModelRenderWorld::set_part_selector(&mut self, part: i32, value: i32)` |
| `func_800BA22C` | `bt_render::particles::emitter::Emitter::spawn` | method of `Emitter` | services: `spawn_particles(&mut self, emitter: EmitterId, count: i32)` (as main's `AmbientServices`, `BillDrillServices`, `BreakServices`) |
| `func_800BA930` | `bt_render::particles::emitter::EmitterSettings::set_velocity_box` | method of `EmitterSettings` | services: `configure_emitter(&mut self, emitter: EmitterId, setting: EmitterSetting)` (as main's `BreakServices`) |


## 3. State (ids T)

None in `Content`: the piglets and the aliens keep everything in their
local blocks; the ROM tables are read-only (`PigletData`,
`UfoAlienData` in `Content::npc`).

## 4. Types (ids T)

Declared in `workers/p5/g5c3/src/npc/piglets.rs` and `ufo_aliens.rs`:
T1 `piglets::PigletLocal`, `PigletTexts`, T3 `PigletData`,
`piglets::states` (WAITING 1, TALKING 2, REWARDED 3, CLEAN_ONLY 4,
WARM_ONLY 5, SPLASHING 6), `piglets::shared` (N1), `LINE_REQUEST`;
`ufo_aliens::UfoAlienData`, T2 `DancerLight`, `TalkEntryRef`,
`SoundRowRef`, `ufo_aliens::states` (WAITING 1, LISTENING 2, DANCING
3), `ufo_aliens::shared` (N1).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chpoolkids_entrypoint_0` | `piglets::piglet_a_info` | ported | C1 | fixed |
| F2 | `chpoolkids_entrypoint_1` | `piglets::piglet_b_info` | ported | C1 | fixed |
| F3 | `func_80800024_chpoolkids` | `piglets::first_update` | ported | C2 | fixed |
| F4 | `func_80800058_chpoolkids` | `piglets::update_a` | ported | C3 | fixed |
| F5 | `func_80800290_chpoolkids` | `piglets::update_b` | ported | C4 | fixed |
| F6 | `func_808003DC_chpoolkids` | `piglets::on_message` | ported | C5 | fixed |
| F7 | `func_80800618_chpoolkids` | `piglets::place_for_credits` | ported | C6 | fixed |
| F8 | `func_808006F8_chpoolkids` | `piglets::on_activated` | ported | C7 | fixed |
| F9 | `func_808007F0_chpoolkids` | `piglets::dialog_ended(dialog)` | ported | C8 | fixed |
| F10 | `func_80800884_chpoolkids` | `piglets::face_player` | ported | C9 | fixed |
| F11 | `func_808008DC_chpoolkids` | `piglets::ripples` | ported | C10 | fixed |
| F12 | `func_80800944_chpoolkids` | `piglets::splash_at(time)` | ported | C11 | fixed |
| F13 | `func_80800AA0_chpoolkids` | `piglets::cue_sounds` | ported | C12 | fixed |
| F14 | `func_80800B38_chpoolkids` | `piglets::call_sound` | ported | C13 | fixed |
| F15 | `chlagoonufoint_entrypoint_1` | `ufo_aliens::alien_info_1` | ported | C14 | fixed |
| F16 | `chlagoonufoint_entrypoint_2` | `ufo_aliens::alien_info_2` | ported | C14 | fixed |
| F17 | `chlagoonufoint_entrypoint_3` | `ufo_aliens::alien_info_3` | ported | C14 | fixed |
| F18 | `func_80800744_chlagoonufoint` | `ufo_aliens::talk` | ported | C15 | fixed |
| F19 | `func_8080078C_chlagoonufoint` | `ufo_aliens::controller_marker` (pub: 5a-4 calls it) | ported | C16 | fixed |
| F20 | `func_808007B4_chlagoonufoint` | `ufo_aliens::first_update` | ported | C17 | fixed |
| F21 | `func_80800820_chlagoonufoint` | `ufo_aliens::hum_at(point)` | ported | C18 | fixed |
| F22 | `func_80800878_chlagoonufoint` | `ufo_aliens::step_sound(sound)` | ported | C19 | fixed |
| F23 | `func_808008C8_chlagoonufoint` | `ufo_aliens::update` | ported | C20 | fixed |
| F24 | `func_80800CD4_chlagoonufoint` | `ufo_aliens::draw` | ported | C21 | fixed |
| F25 | `func_80800E00_chlagoonufoint` | `ufo_aliens::on_message` | ported | C22 | fixed |

25 originals, 25 entries.

## 6. The cut

Two files, the mapping's two targets: `piglets.rs` (14) and
`ufo_aliens.rs` (11); `PigletData`, `UfoAlienData` in `Content::npc`.
The other parts: `poolkids.c`'s pool (6) is 5d-3's
`jolly_rogers_lagoon::piglets_pool`; `ufoint.c`'s controller (7) is
5d-3's `jolly_rogers_lagoon::ufo_interior`, its generators (8) 5a-4's
`interactables::ufo_power_generator`. About 560 lines of C here.

## 7. Idioms

- The aliens read the controller's power through the free function
  `ufo_interior::controller_power` (P2-23), not its local block; if
  this unit lands before 5d-3 U1, it adds that function in a stub
  module `jolly_rogers_lagoon::ufo_interior` holding only it
  (Q-PC3-2, D-W5-96).
- The piglets' kind index (0x3A3 → 0, 0x3A4 → 1) picks the rows; the
  two updates stay two hooks (their arms differ).

## 8. Names (ids N)

N1, shared by the parts of the two TUs (5d-3 and 5a-4 plan against
these, Q-5c3-6): `piglets::shared::POOL_CLEANED` 0x166,
`POOL_WARMED` 0x167 (both re-exports of P2-27's `GameFlag` constants;
0x167 is gameflags.h's `PHYSICAL_HFP_DRAINED_HOT_POOL`), `POOL_CUE_A` 0x168, `POOL_CUE_B` 0x1CE (cleared
here, set elsewhere; kept, the author may rename: P2-22), `CLEANING_CUTSCENE` 0x2A,
`WARMING_CUTSCENE` 0x29 (the pool fades its toxic / cold layer in
them); `ufo_aliens::shared::CONTROLLER` 0x1C5 (a re-export of
`actor_ids`' constant, T7), `UFO_POWERED` 0x9F0 (a re-export of P2-27's
`GameFlag` constant),
`ALIEN_A` 0x1C3, `ALIEN_B` 0x1C6, `DANCER` 0x1C7;
`ufo_aliens::controller_marker`; the controller's power as its local
word 3 (5d-3's `ufo_interior::controller_power`; P2-23). N2 states (§4). N3
`piglets::messages::LINE_REQUEST` 0x0C (a module constant of the
receiver, the sender being outside the group: P1-01; 5a-2's
`DEFER_QUERY` is its own). N4 the piglet kinds as `PIGLET_A` 0x3A3 /
`PIGLET_B` 0x3A4 (kept, P2-22); jiggy 0x22; 0x3A3's
animation 0x2B9 (its dive, the morph's window).

## 9. For the specification and the adapter

- C6: the two draws are two calls in one argument list; the porter takes
  the angle's draw first only after reading their order in the oracle
  build's assembly (`oracle_build/us`), not from the C.
- C16: the controller is part of the UFO's map; without it the C reads
  through null. `controller_marker` panics (`expect`) as 5a-4's C28
  does for the same call.
- C21's brightness is a float-to-int stop point (the power stays in
  0..1: the controller's ramp clamps at its target).
- C3's `+0x77` bits 3..0: main's `BehaviourFlags::draw_mode` /
  `set_draw_mode` (main's framework name replaces P1-17's neutral
  accessor, D-W5-87; 0 plain, 1 blinking, 2 eyes shut).

## 10. Considered and rejected

- One `update` for both piglets with the kind tested inside: the arms
  differ (state 3, the face-the-player call, the sounds); two hooks.
- Reading the controller's local block directly from `ufo_aliens`: the
  block is 5d-3's type; 5d-3's free function instead (P2-23).
- Putting `controller_marker` into 5d-3's module (Q-5a4-15 asks 5d-3):
  the mapping gives `func_8080078C` to `ufo_aliens`; it stays here,
  `pub` (Q-5c3-6).

## 11. Open questions

- **Q-5c3-6** (ownership in `ufoint.c`, with 5a-4 and 5d-3): 5a-4's
  Q-5a4-15 asks 5d-3 to make `func_8080078C` `pub`; the mapping gives it
  to `ufo_aliens` (C16). (a) It stays here as
  `ufo_aliens::controller_marker`, `pub`, and `UfoInteriorWorld`'s
  `controller_marker` calls it; `func_808004D8` stays 5d-3's
  (recommended). The controller's power (its local word 3) is read by
  the aliens' draw and by 5a-4's mesh visitor `_entrypoint_5` (the
  controller's update passes its own marker): 5d-3 gives one read view
  (`UfoPowerView::controller_power`, recommended) rather than each
  reader casting its block. (b) Move `func_8080078C` to 5d-3.
  **Settled (2026-12-12, P3-07):** answered by Q-5d3-2 (P2-23): (a) as
  planned, `controller_marker` stays here (`pub`), `generator_powered`
  is 5d-3's, the power read through `controller_power` and `power_level`.
- Q-5c3-7: 0x0C `LINE_REQUEST` per receiver.
  **Answered (2026-12-12, P1-01):** `piglets::messages::LINE_REQUEST`, a
  module constant (`skivvy.md` §11).
- Q-5c3-8: the `+0x77` bits 3..0 view (C3).
  **Answered (2026-12-12, P1-17):** 4a's neutral accessor by position,
  the piglet's private view (§9).
- Q-5c3-2: the piglet and alien kind names, the pool flags.
  **Answered (2026-12-12, P2-22):** the provisional names are kept; the
  author renames at will.
- Provisional names (§0.6): `func_800C4104` (`play_sound_at`),
  `func_8008FB58` (`push_out_of_sphere`), `_dbmorph_entrypoint_3`
  (`apply_morph`), `func_800B2768`, `func_800B2840`.
- **Q-PC3-2** (plan check 5c-3, with 5d-3 U1): the aliens call 5d-3
  U1's `ufo_interior::controller_power`, and U1 imports
  `ufo_aliens::shared::{CONTROLLER, UFO_POWERED}` and
  `controller_marker`: which lands first, and who adds what?
  **Answered (provisional, D-W5-96, 2026-12-22):** whichever of this
  unit and 5d-3 U1 lands first adds `ufo_interior::controller_power`; if
  this unit is first, it adds a stub module
  `world::environments::jolly_rogers_lagoon::ufo_interior` holding only
  that function (5d-3 U1's F9 signature, D-W5-78/-82), and 5d-3 U1 later
  fills the module around it.

## 12. Checks

- [x] 25 functions, 25 entries
- [x] random draws named (C6, C10, C17, C20)
- [x] no values of initialised data quoted (the ROM tables by name only)
- [x] the shared variables of both TUs named (N1)
- [x] declarations in the scratch crate (`src/npc/piglets.rs`, `src/npc/ufo_aliens.rs`); `cargo check` passes
