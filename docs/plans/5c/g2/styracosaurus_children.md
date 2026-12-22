# Plan: `actors::npc::styracosaurus_family::{sick_child, small_child}`, `actors::npc::dino_family::baby` (from `ch/dino/familysick.c`, `ch/dino/familysmall.c`, `ch/babydino.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-2 (2026-12-22):** checked against main (`PC_5c-2.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 28 of 28). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. Renamed in the rows to main's names: modules `sick_child`, `small_child` (the mapping's targets; were `sick`, `small`), `keep_out_of_sphere`, `keep_out_of_cylinder`, `reset_activity_radius`, `parameter_passed`, `playback::timer`/`set_timer`, `set_cutscene_unlock` (was `unlock_player`), `main_enter_pod_with_fixed_camera` (was `main_start_fixed_camera_for_player`), `approach`, `start_dialog` (was `say`), `set_target_classes`, `sprite_asset` (services, 5a `tnt`), `LightList::set_color` (D10, on main), `PASSENGER_ID`, `DIALOG_AIM_YOURSELF`, `overlay_resident` (presentation bit 5), `GameFlag::MUMBO_SPELL_ASKED`/`_DONE` (0x9DE/0x9DF, D-W5-13). Hooks and services follow rules 19/19a and D-W5-52 (the erratum above); game flags take gameflags.h's names where it has one (T8, 5-0 §4.3; list in `PC_5c-2.md` §4). The baby dinosaur calls `start_dialog` without a camera target: main's `kit::talk::start_dialog` takes `&Vec3`, the `Option<&Vec3>` change is `PC_5c-5.md` M4 (first lander). The sick child's taxi calls and handlers follow 5a `battery` (as `groggy.md`'s header); its local block is main's `Motion` (D14 not on main). The wagon (0x52D) is main's `heal::SICK_DINOSAUR`. 0x33 (`CHILD_HELPED`) is the catalogue's `Message::CHILD_HELPED` and flag 0x189 is `GameFlag::SICK_CHILD_CARRIED` (main's `HEAL_SPELL_LEARNT` renamed): both added by `styracosaurus_family`, or by this unit if it lands first, with `heal.rs`'s users (Q-PC2-2, Q-PC2-3 in `styracosaurus_family.md` §11; D-W5-89 provisional).

Group 5c-2, unit 7 of 7. Group conventions, flag views, messages and
demand: `alien_family.md` §0; the family's ids and `fx`:
`styracosaurus_family.md`.

## 1. Summary

The Styracosaurus children and the baby dinosaur. The **sick child**
lies ill at the train station (0x291, a taxi passenger in Chuffy's
wagon, slot 2) and has a second kind (0x52D) for the cutscenes at the
station, the cave and the wagon, with a green light; the **small
child** (0x292) is made big by Humba's (Mumbo's) magic; the **baby
dinosaur** (0x138) is lost in the Terrydactyland maps and goes home on
a path in a cutscene. 28 functions.

## 2. Contract (ids C)

The sick variant keeps a light id in `target_yaw` (T26). The small
child's local block: words 4..6 the extra scale, word 7 its home
height; its data block 1 is the Mumbo magic effect (4d L5). The baby's
lifecycle bits 19 and 20 are `kind_latch_2` ("shot taken") and
`kind_latch` ("talked").

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chdinofamilysick_entrypoint_0` | – | – | the passenger handlers: pick C6, place C5 (4c g6) | – | the table's words | – |
| C2 | `func_8080000C_chdinofamilysick` (update of 0x291) | state | **1** `talk_button(position, 600, 0)` → `start_dialog(0x17C7, 15, position, 0x39)`; `keep_out_of_cylinder(position, scale × 235, 0, scale × 179, 30)`. **3** `fly(2)` → set 0x189, state 5. **4** `drop(2)` and `restore(2)` → state 1; deflect. **5** talk → `start_dialog(0x17C8)`; deflect. `store_position(2)`; `fx::update_footsteps` | the extra pointer to the position is a no-op [D] | states 1, 3..5 | – | – |
| C3 | `func_808001FC_chdinofamilysick` (the wagon's pose) | – | `props_with_id(0x52D, 1)` → prop; `prop_position(prop)` into the out point; → `prop_yaw(prop)` | the prop assumed found (the original reads an unset id otherwise: panic "sick child: no wagon prop") | – | – | – |
| C4 | `func_80800244_chdinofamilysick` (taxi event) | state, yaw | `TaxiPack::state(argument)` (4c g6 F1, P4-02): 1 → state 1; 3 → `start_drop(argument, 4)`; 4 → yaw := C3(point), state 3, `start_flight(argument, point, −1)`; 6 → state 5 | – | 1, 3, 4, 6 | – | – |
| C5 | `func_8080030C_chdinofamilysick` (passenger: place) | – | `defer(spawn_passenger, [slot, the point's three words, a, b])` | a dead test [D] | – | 4c g6's call shape | – |
| C6 | `func_80800368_chdinofamilysick` (passenger: pick) | – | `current_map` [D: an extra argument] = 0x121 → C3(out point), → 2; → 1 | – | – | – | – |
| C7 | `func_808003B0_chdinofamilysick` (message of 0x291) | – | `TOUCHED` in states 1, 2, 4: flag 0x15D and `can_pick_up(2)` → state 2; → 1; other states → 0. `PASSENGER_ID` → C4 → 1. `PRE_DRAW` → `standard_pre_draw`; animation 0x3F7 → part (3, 1); else (1, 0), (2, 1), (3, 2) → 1. `MOTHER_CALLS` → `playback::set_timer(0)` → 1. `ACTIVATED`: ending → delete; presentation bit 5 → flags 0x189 or 0x15E → delete; `claim(2, SICK_PASSENGER, 7)` false → delete; bit 5 clear → `state(2)` (the same 4c g6 F1, P4-02) = 6 or 0x189 or 0x15E → delete; → 1. `DIALOG_AIM_YOURSELF` → `set_shot_position(position)`, `set_shot_scaled(framing, scale)` → 3. Others 0 | presentation bit 5: main's `PresentationFlags::overlay_resident()`, read through the kind's private view (D-W5-56; P1-18) | – | – | – |
| C8 | `chdinofamilysick_entrypoint_1`, `chdinofamilysick_entrypoint_2` | – | – | the descriptors (0x291; 0x52D with the same update in both slots) | – | registry rows | – |
| C9 | `func_808005F8_chdinofamilysick` (first update of 0x52D) | state | by `current_map`: 0x114: not `cutscene_runs(0x38)` → `mark_marker_for_deletion(own marker)`. 0x118: ending → on a path → delete, else state 7; not 0x38: not on a path → (not 0x189 and 0x15E → state 6), else delete; on a path → delete. 0x121: 0x189 → (0x15E → 3, else 1); else mark the marker. Others: mark the marker | the marker deletion and the actor deletion are two calls (both kept) | three maps | – | – |
| C10 | `func_80800768_chdinofamilysick` (update of 0x52D) | state, the light | **1** talk → `start_dialog(0x17C8)`. **2** colour := `lerp_int_rgb(ROM green, ROM white, playback::timer)`; `lighting.set_color(light, colour)`. **3** talk → `start_dialog(0x17C9)`; deflect. **4** `at_path_end` → `start_cutscene_keeping_music(0x118, None, 0x38)`, mark the marker; else `parameter_passed(0.15)` → `start_dialog(0x180D)`; C11. **5** `at_path_end` → clear 0x189, `send_to_actor_id(MOTHER, CHILD_HELPED, 0)`, state 6, draw mode 0; else C11. **6** talk → `start_dialog(0x17CA)`. Deflect; `fx::update_footsteps` | the light id from `target_yaw` (T26) | states 1..6 | – | – |
| C11 | `func_80800A1C_chdinofamilysick` (walk) | – | `evaluate(playback::timer [D: no argument], ROM curve, 4)`; `set_path_speed((state 4 ? 0.75 : 1) × curve × 1200)`; `follow_path` | – | – | – | – |
| C12 | `func_80800AB0_chdinofamilysick` (message of 0x52D) | state, draw mode, light | `MAP_LOADED` by map: 0x114, cutscene 0x38 → state 4, node (5, 0x2831), draw mode 0 → 1. 0x118, 0x38: on a path → state 5, node (0xC, flags 0x8A and 0x15F ? 0x2831 : 0x2931), draw mode 0 → 1; else delete. 0x121, cutscene 0x71 → light := `lighting.allocate` into `target_yaw`; `set_radii_pair(radius × 1.5, radius × 2)`; `func_800C8FB0(light, 0, 0xFF, 0)` (a lighting colour call without a planned name, D10); `set_flags(light, 3)`; point := position + `set_direction(45, yaw, radius × 2)`; `set_position(light, point)`; state 2 → 1. → 0. `PRE_DRAW` as C7. `CHILD_HELPED` → state 3 → 1. `DIALOG_AIM_YOURSELF` as C7 → 3. Others 0 | the light id stored as a word in `target_yaw`: an O3 view, T26's `word_of` / `float_of_word` (P2-08, Q-5c2-11) | – | – | – |
| C13 | `func_80800000_chdinofamilysmall` (first update) | state, local | `ending_cutscene_runs` → state 10; flag 0x15F clear → 1; else 9; local word 7 := y; local words 4..6 := (1, 1, 1) | – | – | – | – |
| C14 | `func_80800090_chdinofamilysmall` (update) | state, scale, local, latches, behaviour bit 30 | **1, 9** `talk_button(600)` → `start_dialog(0x17CB / 0x17CC, 0xF, position, 0x39)`; `keep_out_of_cylinder(scale × 235, 0, scale × 179, 0x1E)`. **2** flag 0x9DE → state 3. **3..7** the magic effect (block 1): `update_magic_sphere(model_centre, scaled_model_radius, 0, 0x28)`; `update_magic_effect`; `is_finished` → next state. **5, 7** y := `remap_cosine_eased(progress, …)` × 800 + local word 7. **6** scale and the extra scale (words 4..6) wobble by `cos_degrees` of the effect's progress; two one-shots once each, latched by `kind_latch_2` / `kind_latch`. **7** time left in [1.05, 1.65] → y by `cos_degrees(remap_clamped(time, 1.65, 1.05, 0, 90))`; time left < 1.05 and not behaviour bit 30 → `play_positional`, bit 30 := true, `start_shake_at(3, 100, 0.6, position)` (once per landing). **8** → state 9. **10** nothing. `fx::update_footsteps` | – | states 1..10 | – | – |
| C15 | `func_808008B4_chdinofamilysmall` (enter a state) | state, block 1, flags | **1** scale 0.5. **3** `create_magic_effect(actor, 1, 0x28, spell_target(7))`, `reset_magic_effect`, `set_tint(0x7D, zero)`, `set_scale(0.2)`, `fade_in_magic_effect(3)`, `main_start_node_camera(own, 0, 0x15, 0x210)`, `set_target_classes(2)`. **4** `begin_magic_held(2)`, `queue_glowbo_reward`. **5** `begin_magic_steady(3)`. **6** both latches false, `set_duration(4)`, y := word 7 + 800. **7** bit 30 := false (re-arms the landing), `begin_magic_fade_out(3)`, draw mode 0, scale 1. **8** `free_magic_effect`, `set_target_classes(0)`, y := word 7, clear 0x9DE, set 0x9DF and 0x15F. **9, 10** scale 1. Then `play_animation(state)` | – | states 1..10 | – | – |
| C16 | `func_80800AF4_chdinofamilysmall` (message) | – | `SHOT_END` → `main_release_pod`, `send_to_actor_id(MOTHER, CHILD_HELPED, 1)` → 4. `MUMBO_SPELL` → `start_animation(2)` → 1. `DIALOG_AIM_YOURSELF` → `set_shot_position`, `set_shot_scaled` → 3. `PRE_DRAW` → `standard_pre_draw`, part selectors by the state's ROM animation row. Others 0 | – | – | – | – |
| C17 | `func_80800C10_chdinofamilysmall` (draw) | **module state**: the ghost trail (two BSS arrays) | `apply_magic_tint`; state 6: the trail's four entries shifted by one (`set` copies), the current pose stored; for i in 0..4: an extra model at the stored pose with `set_env_alpha(160 − 30 i)`, `set_render_mode(2)`, the model `sprite_asset(marker kind)`; the extra scale from words 4..6 when all ≠ 0 (`set_extra_scale`); `draw_with_message_setup`; `draw_magic_effect` | BSS written by the code: `Content::npc.small_child_trail`, zero at load (P2-05, Q-5c2-12) | state 6 or not | – | – |
| C18 | `chdinofamilysmall_entrypoint_0` | – | – | the descriptor (update C14, alternative update `follow_path`, draw C17, first update C13, message C16) | – | registry row | – |
| C19 | `chbabydino_entrypoint_0` | – | – | the descriptor | – | registry row | – |
| C20 | `func_8080000C_chbabydino` (first update) | state, `kind_latch` | on a path → `set_path_speed(500)` [D: passed as its bits]; by `current_map`: 0xEA: flag 0x98 → `kind_latch` := true; 0x8A or 0x588 → delete; else state 2. 0xEC: not `cutscene_runs(0x1F)` → delete. 0x121: 0x588 → state 5, else delete | the latch written as byte +0x65 bit 4 [D] | three maps; others nothing | – | – |
| C21 | `func_8080011C_chbabydino` (update) | state | `keep_out_of_sphere(position, scale × 100, scale × 150, 0xA)`; `update_expression(None)`. **2** C25. **3** C26(true) false → `main_release_pod`; cutscene 0x1F → `start_cutscene_keeping_music(0xEC, None, 0x1F)`, else `start_cutscene(0xEC, 0x1F)`. **4** C26(false) false → set 0x588, state 5, delete, `set_cutscene_unlock(1)`, `end_cutscene`, release. **5** `approach(position, ROM talk)`. `fx::update_footsteps` | – | states 2..5 | – | – |
| C22 | `func_8080028C_chbabydino` (on remove) | – | `release_expression(1)` | – | – | – | – |
| C23 | `func_808002AC_chbabydino` (message) | – | `DIALOG_ENDED` → C24(halves). `MAP_LOADED` → C27. `ACTIVATED` → `acquire_expression(1, 0x39)`, limits 50/20, range 1000. `PRE_DRAW` → `standard_pre_draw`, part (3, 1). `RESOLVE_DIALOG` low half 1 → flag 0x98 ? 0x107F : 0x107D. Handled → 1; others 0 | – | – | – | – |
| C24 | `func_808003BC_chbabydino` (dialog ended) | `kind_latch_2`, state | `kind_latch_2` → `main_release_pod`, flag false; dialog not 0x107E and not 0x1080 → state 0x588 ? 5 : 2 | K&R | – | – | – |
| C25 | `func_80800448_chbabydino` (talk) | `kind_latch`, `kind_latch_2` | flag 0x98 and not `kind_latch` and not `in_cutscene`: set 0x89, latch, `set_control_lock(main, 0)`; flag 0x4EE → state 3, `reset_activity_radius`, `start_dialog(0x107E, 12, None, 0x39)`, `main_enter_pod_with_node_camera(own, 0, 3, 0x31)`; else `start_dialog(0x107F, 14, None, 0x39)`, state 1; started := true. Else started := `approach_by_form(position, ROM rules, ROM texts, 5)` ≠ none. Started → `main_enter_pod_with_fixed_camera(own, 0, 11, 0)` (pod 21), `kind_latch_2` := true | – | – | – | – |
| C26 | `func_808005A0_chbabydino` (walk the path) | – | `follow_path`; `at_path_end` → delete when asked, → false; → true | K&R `int` | – | – | – |
| C27 | `func_808005F0_chbabydino` (cutscene step) | state | map 0xEA and cutscene 0x1F → state 3, reset, `start_dialog(0x1080, 0xC, None, 0x39)`, node (3, 0x2821) → 1; map 0xEC and 0x1F → state 4, reset, node (7, 0x2821) → 1; → 0 | K&R | – | – | – |

Exceptions: none to O6/O7. **O9**: none in this unit (the pitch
conversions are `fx`'s). Random: none.


### 2.1 Main items of the calls (plan check 5c-2, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the port item's name, or the existing world-trait method's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800F3214` | `bt_core::math::color::lerp_int_rgb` | no world | direct |
| `func_800F3780` | `bt_core::math::curve_lookup::CurvePoint::evaluate` | no world (a table and a value) | direct |
| `func_800F10B4` | `bt_core::math::scalar::remap_clamped` | no world | direct |
| `func_800F12D4` | `bt_core::math::scalar::remap_cosine_eased` | no world | direct |
| `func_800138D0` | `bt_core::math::trig::cos_degrees` | no world | direct |
| `func_80013970` | `bt_core::math::trig::sin_degrees` | no world | direct |
| `func_800EF04C` | `bt_core::math::vec3::add_assign` | no world | direct |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | no world | direct |
| `func_800EEC30` | `bt_core::math::vec3::set_direction` | no world | direct |
| `func_800EFA4C` | `bt_core::math::vec3::set` | no world | direct |
| `_gspropctrl_entrypoint_11` | `bt_core::math::vec3::short_to_float` | no world | direct |
| `func_80100094` | `bt_game_core::actors::framework::array::Actor::local_data` | method of `Actor` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| `_subaddieDll_entrypoint_4` | `bt_game_core::actors::framework::kit::util::reset_activity_radius` | `ActorWorld` | direct; a services method `reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool)` where the case cannot hold the kind's descriptor (D-W5-52, 5a `jinjo`, `bubble_elevator`) |
| `func_800FFAB0` | `bt_game_core::actors::framework::manager::Framework::mark_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `func_800FFA88` | `bt_game_core::actors::framework::manager::Framework::mark_marker_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `func_8010A800` | `bt_game_core::actors::framework::markers::set_draw_layer` | `&mut Framework` | direct (through `ActorWorld`) |
| `func_80101180` | `bt_game_core::actors::framework::messages::send_to_actor_id` | `ActorWorld` | direct |
| `_gspropctrl_entrypoint_12` | `bt_game_core::actors::framework::props::node::NodeParameter::high` | method of a value | direct |
| `_chmumbopad_entrypoint_0` | `MumboPadWorld::spell_target` | MumboPadWorld (world trait) | services: `spell_target` (the port item's name) |
| `func_800D674C` | `bt_assets::cache::aged::get` | `RomSource` | services: `sprite_asset(&mut self, id: u16) -> Option<AssetRef>` (5a `tnt`'s name, `bt_assets::cache::aged::get`) |
| `func_800C4244` | `bt_audio::sfx::SoundSources::play_positional` | method of `SoundSources` | services: `SoundWorld::play_positional_sound( &mut self, sound: i32, pitch: f32, volume: i32, position: &Vec3, near: f32, far: f32, )` |
| `_chglowbo_entrypoint_6` | `bt_game_content::collectibles::glowbo::queue_reward` | `GlowboServices` | services: `queue_reward` (the port item's name) |
| `func_801022E4` | `bt_game_core::actors::framework::animation::playback::animation_id` | `AnimationWorld` | services: `animation_id` (the port item's name) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation` (the port item's name) |
| `func_80101EE4` | `bt_game_core::actors::framework::animation::playback::set_timer` | `AnimationWorld` | services: `set_timer` (the port item's name) |
| `func_80101FDC` | `bt_game_core::actors::framework::animation::playback::start_animation` | `AnimationWorld + EngineWorld` | services: `start_animation` (the port item's name) |
| `func_80101F24` | `bt_game_core::actors::framework::animation::playback::timer` | `AnimationWorld` | services: `timer` (the port item's name) |
| `_chbaddiesetup_entrypoint_6` | `bt_game_core::actors::framework::deferred::DeferredCalls::push` | method of `DeferredCalls` | services: `queue_spawn_passenger(&mut self, words: &[u32; 6])` (5a `battery`'s name: `DeferredWorld::deferred_mut().push(spawn_passenger::<Self>, words)`, bound `DeferredWorld + TaxiServices`) |
| `_suexpression_entrypoint_7` | `bt_game_core::actors::framework::expression::Actor::acquire_expression` | method of `Actor` | services: `acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16, yaw_limit: f32, pitch_limit: f32)` with `_12` (5a `jinjo`'s method, D-W5-52: the block is the handle table's); `set_range` (`_17`) on the block the services hand back, or one more method |
| `_suexpression_entrypoint_20` | `bt_game_core::actors::framework::expression::Actor::expression` | method of `Actor` | services `has_expression(&mut self, actor: ActorIndex) -> bool` (D-W5-52: the block is the handle table's) |
| `_suexpression_entrypoint_8` | `bt_game_core::actors::framework::expression::Actor::release_expression` | method of `Actor` | services: `release_expression(&mut self, actor: ActorIndex, slot: usize)` (5a `jinjo`, D-W5-52) |
| `_suexpression_entrypoint_12` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_limits` | method of `ExpressionBlock` | with `_7` (above); alone: services `set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32)` (5a `jinjo`) |
| `_suexpression_entrypoint_17` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_range` | method of `ExpressionBlock` | services `set_expression_range(&mut self, actor: ActorIndex, range: u32)` (D-W5-52, as `set_expression_limits`) |
| `_suexpression_entrypoint_10` | `bt_game_core::actors::framework::expression::update_expression` | `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` | services: `update_expression` (the port item's name) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot` (the port item's name) |
| `_subaddiedialog_entrypoint_8` | `bt_game_core::actors::framework::kit::talk::approach_by_form` | `ApproachWorld` | services: `approach_by_form` (the port item's name) |
| `_subaddiedialog_entrypoint_7` | `bt_game_core::actors::framework::kit::talk::approach` | `ApproachWorld` | services: `approach` (the port item's name) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog` (the port item's name) |
| `_subaddiedialog_entrypoint_4` | `bt_game_core::actors::framework::kit::talk::talk_button` | `ActorWorld + PlayerWorld + PartyWorld + EngineWorld` | services: `talk_button` (the port item's name) |
| `func_80103DFC` | `bt_game_core::actors::framework::metrics::model_centre` | `ActorWorld + ModelWorld` | services: `model_centre` (the port item's name) |
| `func_80103EAC` | `bt_game_core::actors::framework::metrics::scaled_model_radius` | `ActorWorld + ModelWorld` | services: `scaled_model_radius` (the port item's name) |
| `func_801018A4` | `bt_game_core::actors::framework::model_draw::draw_with_message_setup` | `DrawWorld + ManagerWorld` | services: `draw_with_message_setup` (the port item's name) |
| `func_801015D0` | `bt_game_core::actors::framework::model_draw::standard_pre_draw` | `DrawWorld` | services: `standard_pre_draw` (the port item's name) |
| `func_800CB3E0` | `bt_game_core::actors::player::abilities::taxi_pack::TaxiPack::state` | method of `TaxiPack` | services: `taxi_state(&mut self, slot: usize) -> TaxiState` (5a `battery`'s name; `TaxiPack::state`) |
| `_subaddietaxi_entrypoint_2` | `bt_game_core::actors::player::abilities::taxi_pack::can_pick_up` | `TaxiServices` | services: `taxi_can_pick_up(&mut self, actor: ActorIndex, slot: usize) -> bool` (5a `battery`) |
| `_subaddietaxi_entrypoint_13` | `bt_game_core::actors::player::abilities::taxi_pack::claim` | `PassengersWorld + ActorWorld + ManagerWorld` | services: `taxi_claim(&mut self, actor: ActorIndex, slot: usize, passenger: PassengerRef, events: TaxiEvents) -> bool` (5a `battery`) |
| `_subaddietaxi_entrypoint_11` | `bt_game_core::actors::player::abilities::taxi_pack::drop` | `TaxiServices` | services: `taxi_drop(&mut self, actor: ActorIndex, motion: &mut Motion, slot: usize) -> bool` (5a `battery`) |
| `_subaddietaxi_entrypoint_1` | `bt_game_core::actors::player::abilities::taxi_pack::fly` | `TaxiServices` | services: `taxi_fly(&mut self, actor: ActorIndex, slot: usize) -> bool` (5a `battery`) |
| `_subaddietaxi_entrypoint_5` | `bt_game_core::actors::player::abilities::taxi_pack::restore` | `TaxiServices + ManagerWorld` | services: `taxi_restore(&mut self, actor: ActorIndex, slot: usize) -> bool` (5a `battery`) |
| `_subaddietaxi_entrypoint_10` | `bt_game_core::actors::player::abilities::taxi_pack::start_drop` | `TaxiServices` | services: `taxi_start_drop(&mut self, actor: ActorIndex, motion: &mut Motion, animation: i32)` (5a `battery`) |
| `_subaddietaxi_entrypoint_0` | `bt_game_core::actors::player::abilities::taxi_pack::start_flight` | `TaxiServices` | services: `taxi_start_flight(&mut self, actor: ActorIndex, target: &Vec3, animation: i32)` (5a `battery`'s name) |
| `_subaddietaxi_entrypoint_9` | `bt_game_core::actors::player::abilities::taxi_pack::store_position` | `PassengersWorld + ActorWorld + ManagerWorld` | services: `taxi_store_position(&mut self, actor: ActorIndex, slot: usize)` (5a `battery`) |
| `func_800F82D4` | `bt_game_core::actors::player::lifecycle::Player::set_control_lock` | method of `Player` | services: `PlayerWorld::set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock)` |
| `func_800F54E4` | `bt_game_core::actors::player::party::roster::Players::main` | method of `Players` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `_capod_entrypoint_21` | `bt_game_core::subsystems::camera::pod::main_enter_pod_with_fixed_camera` | `PodWorld` | services: `main_enter_pod_with_fixed_camera` (the port item's name) |
| `_capod_entrypoint_13` | `bt_game_core::subsystems::camera::pod::main_enter_pod_with_node_camera` | `PodWorld` | services: `main_enter_pod_with_node_camera` (the port item's name) |
| `_capod_entrypoint_14` | `bt_game_core::subsystems::camera::pod::main_release_pod` | `PodWorld` | services: `main_release_pod` (the port item's name) |
| `_capod_entrypoint_22` | `bt_game_core::subsystems::camera::pod::main_release_pod` | `PodWorld` | services: `main_release_pod` (the port item's name) |
| `func_800E1610` | `bt_game_core::subsystems::camera::shakes::start_shake_at` | `CameraState + EngineWorld` | services: `start_shake_at` (the port item's name) |
| `_glcutDll_entrypoint_19` | `bt_game_core::subsystems::cutscene::director::cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::cutscene_runs(&mut self, cutscene: i32) -> bool` |
| `_glcutDll_entrypoint_17` | `bt_game_core::subsystems::cutscene::director::end_cutscene` | `DirectorBounds` | services: `CutsceneWorld::end_cutscene(&mut self)` |
| `_glcutDll_entrypoint_20` | `bt_game_core::subsystems::cutscene::director::ending_cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| `_glcutDll_entrypoint_15` | `bt_game_core::subsystems::cutscene::director::set_cutscene_unlock` | `DirectorBounds` | services: `set_cutscene_unlock` (the port item's name) |
| `_glcutDll_entrypoint_24` | `bt_game_core::subsystems::cutscene::director::start_cutscene_keeping_music` | `DirectorBounds` | services: `CutsceneWorld::start_cutscene_keeping_music( &mut self, cutscene_map: crate::world::manager::MapId, return_map: Option<crate::world::manager::MapId>, cutscene: Option<i32>, )` |
| `_glcutDll_entrypoint_6` | `bt_game_core::subsystems::cutscene::director::start_cutscene` | `DirectorBounds` | services: `CutsceneWorld::start_cutscene(&mut self, cutscene_map: crate::world::manager::MapId, cutscene: i32)` |
| `func_800DB9B0` | `bt_game_core::subsystems::cutscene::in_cutscene` | `ProgressWorld` | services: `CutsceneWorld::in_cutscene(&mut self) -> bool` |
| `_gcdialogcamera_entrypoint_4` | `bt_game_core::subsystems::dialog::camera::set_shot_position` | `DialogCameraBounds` | services: `set_shot_position` (the port item's name) |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | services: `set_shot_scaled` (the port item's name) |
| `_sumumbofx_entrypoint_15` | `bt_game_core::subsystems::effects::mumbo_magic::effect::MagicEffect::begin_fade_in` | method of `MagicEffect` | services: `begin_fade_in` (the port item's name) |
| `_sumumbofx_entrypoint_16` | `bt_game_core::subsystems::effects::mumbo_magic::effect::MagicEffect::begin_fade_out` | method of `MagicEffect` | services: `begin_fade_out` (the port item's name) |
| `_sumumbofx_entrypoint_18` | `bt_game_core::subsystems::effects::mumbo_magic::effect::MagicEffect::begin_held` | method of `MagicEffect` | services: `begin_held` (the port item's name) |
| `_sumumbofx_entrypoint_17` | `bt_game_core::subsystems::effects::mumbo_magic::effect::MagicEffect::begin_steady` | method of `MagicEffect` | services: `begin_steady` (the port item's name) |
| `_sumumbofx_entrypoint_27` | `bt_game_core::subsystems::effects::mumbo_magic::effect::MagicEffect::is_finished` | method of `MagicEffect` | services: `is_finished` (the port item's name) |
| `_sumumbofx_entrypoint_26` | `bt_game_core::subsystems::effects::mumbo_magic::effect::MagicEffect::progress` | method of `MagicEffect` | services: `progress` (the port item's name) |
| `_sumumbofx_entrypoint_20` | `bt_game_core::subsystems::effects::mumbo_magic::effect::MagicEffect::set_duration` | method of `MagicEffect` | services: `set_duration` (the port item's name) |
| `_sumumbofx_entrypoint_24` | `bt_game_core::subsystems::effects::mumbo_magic::effect::MagicEffect::set_scale` | method of `MagicEffect` | services: `set_scale` (the port item's name) |
| `_sumumbofx_entrypoint_25` | `bt_game_core::subsystems::effects::mumbo_magic::effect::MagicEffect::set_tint` | method of `MagicEffect` | services: `set_tint` (the port item's name) |
| `_sumumbofx_entrypoint_21` | `bt_game_core::subsystems::effects::mumbo_magic::effect::MagicEffect::time_left` | method of `MagicEffect` | services: `time_left` (the port item's name) |
| `_sumumbofx_entrypoint_9` | `bt_game_core::subsystems::effects::mumbo_magic::effect::apply_magic_tint` | `MagicServices` | services: `apply_magic_tint` (the port item's name) |
| `_sumumbofx_entrypoint_0` | `bt_game_core::subsystems::effects::mumbo_magic::effect::create_magic_effect` | `MagicBounds` | services: `create_magic_effect` (the port item's name) |
| `_sumumbofx_entrypoint_8` | `bt_game_core::subsystems::effects::mumbo_magic::effect::draw_magic_effect` | `MagicServices` | services: `draw_magic_effect` (the port item's name) |
| `_sumumbofx_entrypoint_5` | `bt_game_core::subsystems::effects::mumbo_magic::effect::fade_in_magic_effect` | `MagicServices` | services: `fade_in_magic_effect` (the port item's name) |
| `_sumumbofx_entrypoint_1` | `bt_game_core::subsystems::effects::mumbo_magic::effect::free_magic_effect` | `MagicBounds` | services: `free_magic_effect` (the port item's name) |
| `_sumumbofx_entrypoint_2` | `bt_game_core::subsystems::effects::mumbo_magic::effect::reset_magic_effect` | `MagicBounds` | services: `reset_magic_effect` (the port item's name) |
| `_sumumbofx_entrypoint_14` | `bt_game_core::subsystems::effects::mumbo_magic::effect::update_magic_effect` | `MagicServices` | services: `update_magic_effect` (the port item's name) |
| `_sumumbofx_entrypoint_7` | `bt_game_core::subsystems::effects::mumbo_magic::effect::update_magic_sphere` | `MagicServices` | services: `update_magic_sphere` (the port item's name) |
| `func_80105A5C` | `bt_game_core::subsystems::paths::follower::at_path_end` | `ActorWorld + PathState` | services: `at_path_end` (the port item's name) |
| `func_80105834` | `bt_game_core::subsystems::paths::follower::follow_path` | `PathsEnv` | services: `follow_path` (the port item's name) |
| `func_80105494` | `bt_game_core::subsystems::paths::follower::follower` | `ActorWorld + PathState` | services: `follower` (the port item's name) |
| `func_80105998` | `bt_game_core::subsystems::paths::follower::parameter_passed` | `ActorWorld + PathState` | services: `parameter_passed` (the port item's name) |
| `func_80105A9C` | `bt_game_core::subsystems::paths::follower::set_path_speed` | `ActorWorld + PathState` | services: `set_path_speed` (the port item's name) |
| `_sudeflect_entrypoint_1` | `bt_game_core::subsystems::physics::deflect::keep_out_of_cylinder` | `DeflectWorld` | services: `keep_out_of_cylinder` (the port item's name) |
| `_sudeflect_entrypoint_0` | `bt_game_core::subsystems::physics::deflect::keep_out_of_sphere` | `DeflectWorld` | services: `keep_out_of_sphere` (the port item's name; D-W5-18's `DeflectWorld`) |
| `func_800DA524` | `bt_game_core::subsystems::progress::GameFlags::clear` | method of `GameFlags` | services: `ProgressWorld::clear_progress_flag(&mut self, flag: GameFlag)` |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800DA544` | `bt_game_core::subsystems::progress::GameFlags::set` | method of `GameFlags` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `func_800EA05C` | `bt_game_core::world::manager::WorldManager::current_map` | method of `WorldManager` | services: `ManagerWorld::current_map(&mut self) -> MapId` |
| `_gccubesearch_entrypoint_9` | `bt_game_core::world::spatial::prop_search::props_with_id` | `SpatialState + ActorWorld` | services: `props_with_id` (the port item's name) |
| `func_800C8A98` | `bt_render::lighting::light_list::LightList::allocate` | method of `LightList` | services: `allocate` (the port item's name) |
| `func_800C8E84` | `bt_render::lighting::light_list::LightList::set_color` | method of `LightList` | services: `set_color` (the port item's name) |
| `func_800C8FB0` | `bt_render::lighting::light_list::LightList::set_color` (the alias beside `func_800C8E84`) | method of `LightList` | services: `set_color` (the port item's name) |
| `func_800C8F64` | `bt_render::lighting::light_list::LightList::set_flags` | method of `LightList` | services: `set_flags` (the port item's name) |
| `func_800C8CB8` | `bt_render::lighting::light_list::LightList::set_position` | method of `LightList` | services: `set_position` (the port item's name) |
| `func_800C8E54` | `bt_render::lighting::light_list::LightList::set_radii_pair` | method of `LightList` | services: `set_radii_pair` (the port item's name) |
| `func_800DE498` | `bt_render::model::draw::ModelDraw::draw` | method of `ModelDraw` | services: `draw` (the port item's name) |
| `func_800DF410` | `bt_render::model::settings::DrawSettings::set_env_alpha` | method of `DrawSettings` | services: `set_env_alpha` (the port item's name) |
| `func_800DF500` | `bt_render::model::settings::DrawSettings::set_extra_scale` | method of `DrawSettings` | services: `set_extra_scale` (the port item's name) |
| `func_800DF744` | `bt_render::model::settings::DrawSettings::set_part_selector` | method of `DrawSettings` | services: `set_part_selector` (the port item's name) |
| `func_800DF830` | `bt_render::model::settings::DrawSettings::set_render_mode` | method of `DrawSettings` | services: `set_render_mode` (the port item's name) |

## 3. State (`Content::npc`)

- **`SmallChildTrail`** (C17): the two BSS arrays the small child's draw
  shifts and reads each frame (four poses: positions and rotations).
  BSS is zero at load; the code writes it: `Content::npc.small_child_trail`,
  zeroed at load (K6; P2-05, Q-5c2-12).

## 4. Types

```rust
// styracosaurus_family/sick_child.rs
pub mod sick_states { /* LYING 1, PICKED_UP 2, FLYING 3, DROPPED 4, HOME 5 */ }
pub mod wagon_states { /* TALK 1, LIGHT 2, IN_WAGON 3, STATION_WALK 4, CAVE_WALK 5, HOME 6, ENDING 7 */ }
pub fn passenger_handlers<W: SickWorld>() -> PassengerHandlers<W>;   // C1
// styracosaurus_family/small_child.rs
pub struct SmallChildLocal { pub unread_18: [u32; 4], pub extra_scale: [f32; 3] /* +0x28 */, pub home_y: f32 /* +0x34 */ }
pub struct SmallChildTrail { pub positions: [Vec3; 4], pub rotations: [Vec3; 4] }   // R-state, zero at load
pub mod small_states { /* SMALL 1, WAITING 2, SPELL 3, HELD 4, RISING 5, GROWING 6, LANDING 7, DONE 8, BIG 9, ENDING 10 */ }
// dino_family/baby.rs
pub mod baby_states { /* TALKED 1, LOST 2, LEAVING 3, ARRIVING 4, HOME 5 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chdinofamilysick_entrypoint_0` | `sick_child::passenger_handlers` | ported | C1 | fixed |
| F2 | `func_8080000C_chdinofamilysick` | `sick_child::update` | ported | C2 | fixed |
| F3 | `func_808001FC_chdinofamilysick` | `sick_child::wagon_pose(world, point: &mut Vec3) -> f32` | ported | C3 | preferred |
| F4 | `func_80800244_chdinofamilysick` | `sick_child::taxi_event` | ported | C4 | fixed |
| F5 | `func_8080030C_chdinofamilysick` | `sick_child::place_passenger` | ported | C5 | fixed |
| F6 | `func_80800368_chdinofamilysick` | `sick_child::pick_passenger_point` | ported | C6 | fixed |
| F7 | `func_808003B0_chdinofamilysick` | `sick_child::on_message` | ported | C7 | fixed |
| F8 | `chdinofamilysick_entrypoint_1` | `sick_child::sick_info` | ported | C8 | fixed |
| F9 | `func_808005F8_chdinofamilysick` | `sick_child::wagon_first_update` | ported | C9 | fixed |
| F10 | `func_80800768_chdinofamilysick` | `sick_child::wagon_update` (both slots) | ported | C10 | fixed |
| F11 | `func_80800A1C_chdinofamilysick` | `sick_child::walk` | ported | C11 | preferred |
| F12 | `func_80800AB0_chdinofamilysick` | `sick_child::wagon_on_message` | ported | C12 | fixed |
| F13 | `chdinofamilysick_entrypoint_2` | `sick_child::wagon_info` | ported | C8 | fixed |
| F14 | `func_80800000_chdinofamilysmall` | `small_child::first_update` | ported | C13 | fixed |
| F15 | `func_80800090_chdinofamilysmall` | `small_child::update` | ported | C14 | fixed |
| F16 | `func_808008B4_chdinofamilysmall` | `small_child::enter_state` | ported | C15 | fixed |
| F17 | `func_80800AF4_chdinofamilysmall` | `small_child::on_message` | ported | C16 | fixed |
| F18 | `func_80800C10_chdinofamilysmall` | `small_child::draw` | ported | C17 | fixed |
| F19 | `chdinofamilysmall_entrypoint_0` | `small_child::small_info` | ported | C18 | fixed |
| F20 | `chbabydino_entrypoint_0` | `dino_family::baby::baby_info` | ported | C19 | fixed |
| F21 | `func_8080000C_chbabydino` | `baby::first_update` | ported | C20 | fixed |
| F22 | `func_8080011C_chbabydino` | `baby::update` | ported | C21 | fixed |
| F23 | `func_8080028C_chbabydino` | `baby::on_remove` | ported | C22 | fixed |
| F24 | `func_808002AC_chbabydino` | `baby::on_message` | ported | C23 | fixed |
| F25 | `func_808003BC_chbabydino` | `baby::dialog_ended` | ported | C24 | fixed |
| F26 | `func_80800448_chbabydino` | `baby::talk` | ported | C25 | preferred |
| F27 | `func_808005A0_chbabydino` | `baby::walk_path(world, actor, delete_at_end: bool) -> bool` | ported | C26 | preferred |
| F28 | `func_808005F0_chbabydino` | `baby::cutscene_step` | ported | C27 | fixed |

28 originals, 28 items. The mapping puts the baby in
`dino_family::baby` (not under `styracosaurus_family`); kept.

## 6. The cut

`styracosaurus_family/sick_child.rs`, `small_child.rs` (the mapping's targets `sick_child`, `small_child`); `dino_family/baby.rs`
(calls `styracosaurus_family::fx`).

## 7. Idioms

- The small child's states as a two-function pair (`enter_state` sets,
  `update` steps), as the original.
- C17's trail: a ring of four poses shifted by copy each frame in the
  original's order (the oracle's BSS addresses are the adapter's).

## 8. Names

N1 ids from `bt_game_content::actor_ids` (T7; the wagon 0x52D is main's `transformations::mumbo::spells::heal::SICK_DINOSAUR`); `BABY_DINO` (0x138). N2 flags:
`SICK_TAXI_READY` (0x15D), main's `GameFlag::MUMBO_SPELL_ASKED`
(0x9DE), `GameFlag::MUMBO_SPELL_DONE` (0x9DF) (D-W5-13), `BABY_MET` (0x98), `BABY_HOME` (0x588), `BABY_SPOKEN` (0x89),
`BABY_CAN_LEAVE` (0x4EE). N3 cutscenes `BABY_LEAVES` (0x1F),
`SICK_LIGHT` (0x71). N4 maps 0xEA, 0xEC, 0x121 (`STATION_WAGON`).

## 9. For the specification and the adapter

- C12: the light allocated in the wagon map is not freed by this TU
  (the lighting kit's map reset frees it: not checked).
- C17: the trail is per kind (one BSS for all small children; only one
  exists).
- C9: `mark_marker_for_deletion` on the own marker (not the actor).

## 10. Considered and rejected

- Planning the sick child's two kinds as two modules: they share the
  wagon pose, the walk and the passenger handlers; one module.

## 11. Open questions

- **Q-5c2-11** (T26): the sick variant stores a light id (an integer)
  in `target_yaw` and reads it back in state 2. Planned with T26's
  `word_of` / `float_of_word`; (a) as planned (recommended); (b) a
  kind-local field (the local block is unused by this kind). Assumed
  (a).
  **Answered (2026-12-12, P2-08):** (a): an O3 view over the owner's
  field, T26's `word_of` / `float_of_word` for the light id in
  `target_yaw` (C10, C12).
- **Q-5c2-12** (R-state for BSS): the small child's draw keeps a ghost
  trail in two BSS arrays. (a) `Content::npc.small_child_trail`, zero
  at load (recommended: the conventions' rule for written data,
  extended to BSS); (b) the kind's local block (it has no room: 0x20
  bytes against 96). Assumed (a).
  **Answered (2026-12-12, P2-05):** (a): content state (K6),
  `Content::npc.small_child_trail`, zeroed at load (§3).

## 12. Checks

- [x] 28 functions, 28 items
- [x] `Content` state named (§3)
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/styracosaurus_family.rs`, `src/npc/dino_family.rs`); `cargo check` passes
