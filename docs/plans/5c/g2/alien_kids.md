# Plan: `actors::npc::alien_family::kids` (from `ch/alienkids.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-2 (2026-12-22):** checked against main (`PC_5c-2.md`, `claude-workspace/wave5/coord/plancheck/`). §2 and §5 name every original in full (rest_fns.py: 32 of 32). Every call's main item, bound and reach is in §2.1 (new); where a row's name differs, §2.1 wins. Renamed in the rows to main's names: `reset_activity_radius`, `run_script`, `set_part_selector`, `start_dialog` (was `say`), `send_interrupt_from` (was `main_player_interrupt_with_marker`), `replace_prop_flag` (was `raise_prop_flag`), `set_target_classes`, `drawn_this_frame`, `DONE_WITH_EGG` (0x18, D-W5-26), `DIALOG_AIM_YOURSELF`. Hooks and services follow rules 19/19a and D-W5-52 (the erratum above); game flags take gameflags.h's names where it has one (T8, 5-0 §4.3; list in `PC_5c-2.md` §4). The kid's local block is main's `Motion` (the 0x20 block `move_actor` takes: T1's `walk_speed` +0x24 is `Motion::speed`, `sound_timer` +0x28 is `velocity.x`, the climb speed +0x34 is `vertical`); `impl KindState for Motion` is not on main (D14 of `alien_family.md` §0.6, first lander, D-W5-60/-78). Messages from `alien_family::dad::messages`, actor ids from `actor_ids`.

Group 5c-2, unit 2 of 7. Group conventions, flag views, messages and
demand: `alien_family.md` §0.

## 1. Summary

The alien dad's three kids in Hailfire Peaks (actor ids 0x456, 0x457,
0x458) and the ice block that holds the first two (0x459). Each kid is
frozen or trapped until the player frees it (blowing up the ice block,
Kazooie's egg hatching in the third kid's case), talks, walks or climbs
home, and is beamed up when the dad calls. Three kinds share one
message hook, one first update and the tails of their updates; the
ice block is a kind of its own. 32 functions.

## 2. Contract (ids C)

Each kid's data block 0 is `AlienKidState` (T2): the home point and yaw
from its placement prop, four ring angles, the life-force spell and the
ice block's marker. The local block: word 3 the walking speed read by
the move steps, word 4 a sound timer, word 7 the climbing speed. Kid
index `k` = actor id − 0x456 (0..2). Calls to a marker's actor read
through the result of `of_marker` without a check unless stated
(panic "alien kid: no ice block").

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chalienkids_entrypoint_0`, `chalienkids_entrypoint_1`, `chalienkids_entrypoint_2`, `chalienkids_entrypoint_3` | – | – | the descriptors of kid 1, kid 2, kid 3, the ice block (the third kid's first word is a pointer-typed variable: same bytes) | – | the registry's rows | – |
| C2 | `func_80800030_chalienkids` (kid 1's first update) | – | C12(selector 0x32, flag 0x372, state 4) | K&R `int` without `return` [D] | – | – | – |
| C3 | `func_80800058_chalienkids` (kid 1's update) | state, position | C24; **2** C21; **3** C14(0x9E5) → `play_animation(4)`, `reset_activity_radius(actor, false)`; **5** `is_stopped` → `drawn_point(own, 4)` into the position, `play_animation(14)`, `start_dialog(0x1284, 6, position, voice 0xB7)`; **15** `move_actor(steps 0x1005)`; **16** C20(texts 1, 4). Then C19, C17, C18 | – | states listed; others only the tails | – | – |
| C4 | `func_8080017C_chalienkids` (kid 2's first update) | draw mode | C12(0x33, 0x373, 6); not flag 0x373 and not `ending_cutscene_runs` → `set_draw_mode(2)` | K&R `int` [D] | – | – | – |
| C5 | `func_808001D0_chalienkids` (kid 2's update) | state, `marker_fixed`, `kind_value` | C24; **2** C21; **3** C14(0x9E5) → `play_animation(6)`, reset false; **7** `step_timer` → `play_animation(8)`, `marker_fixed` := false; **8** `has_passed(0.4)` → `set_draw_mode(1)`; stopped → `drawn_point`, `start_dialog(0x1285, 4, …)`, state 14; **15** steps 5 while `kind_value` ≠ 0 (decremented), then 0x1005; `move_actor`; **16** C20(texts 2, 3). Then C19, C17, C18 | `kind_value` is the 9-bit field (5c-5 D2) | – | – | – |
| C6 | `func_80800370_chalienkids` (kid 2's draw) | block spell | spell → `tint_as` saved, `life_force::tint(spell)` set, C10, restored; else C10 | K&R | spell or none | – | – |
| C7 | `func_80800408_chalienkids` (kid 3's first update) | prop flag | C12(0x34, 0x374, 9); state 9 → `set_prop_flag` | – | – | – | – |
| C8 | `func_80800454_chalienkids` (kid 3's update) | state | C24; **2** C21; **3** C14(0x9E5) → `play_animation(9)`, reset false; **9** `approach_by_form(position, rules A, texts 4, 2)` none → `slot_standing_on(own marker)`; a slot and flag 0x371 → `send_interrupt_from(slot, 0x53, own)`; **0xB** timer → `set_control_lock(main, 0)`, `play_animation(14)`, `start_dialog(0x1286, 6, …)`, `clear_prop_flag`; **0xC** C14(0x9E6) → C16(0x374); **0xD** C14(0x9E6) → `main_release_pod`, reset false, state 0x10, `send_to_actor_id(ALIEN_DAD, ARRIVED, actor id)`; **0x10** C20(texts 3, 3). Then C19, C17 (no shadow) | the slot −1 as none | – | – | – |
| C9 | `func_80800648_chalienkids` (the kids' message hook) | block, partner, state, timer, `marker_fixed` | **`AFTER_LOOP`** 0, 1: `spawn_at_actor(ICE_BLOCK)` → block ice := its marker; its partner := own marker; its yaw 0; its `target_yaw` word := flag 0x6B4 for 1, else 0 (T26); not flag 0x376 → its `set_collidable(false)`, else its `set_visible(false)`. 2: `life_force::spawn(own, position − 120 up, 100, 4.0, 0x12)` → block spell. 3: `spawn_at_point(BEAM, position, 0)` → partner. **`FREED`** kid 1: `throw_from(main, ROM point A)`, `play_animation(5)`, `marker_fixed` := false, `main_enter_pod_with_node_camera(own, 0, 0x60, 0x30)`; kid 2: `throw_from(main, ROM point B)`, `start_dialog(0x12CE, 6, …)`, node 0x5D; then block ice := none. **`DONE_WITH_EGG` (D-W5-26)** point := position + xz(yaw + 40, 150); `throw_from(main, point)`; `set_control_lock_at(main, 2, position)`; node 0x65; state 0xB; timer 2. **`DIALOG_ENDED`** C11(halves). **`SHOT_END`** 0xC → `send_to_actor_id(KID_2, RESCUE_START, 0)` → 4; 0xF → `KID_3` → 4; 0x13, 0x16 → C15(0x372 / 0x373), reset false, state 0x10, release pod, `send_to_actor_id(ALIEN_DAD, ARRIVED, actor id)` → 4; others → **2**. **`RESCUE_START`** state 2, `set_active(true)`, reset true; kid 1: timer 4, node 0xC (0x2030); kid 2: timer 2.5, release, node 0xF (0x2030); kid 3: timer 2, `set_prop_flag`, release, node 0x12 (0x2010). **`MUMBO_SPELL`** `defer_message(2)`, node 0x31 (0x30), reset true, timer 6, state 7. **`SPELL_DONE`** spell := none. **`BEAM_UP`** in state 0x10: reset true, state 0x12, `defer_message(3)`, timer 1.2. **`RESOURCES_*`** C22, C23. **`ACTIVATED`** ice := none; kid 1: not 0x372, not ending → `defer_message(0)`; kid 2: not 0x373, not 0x6B4, not ending → `defer_message(1)`. **`DIALOG_AIM_YOURSELF`** `set_shot_scaled(ROM framing, scale)` [D bits]. Others → 0; handled → 1 | the spawns are not checked (panic "alien kid: spawn failed") | each case | – | – |
| C10 | `func_80800D58_chalienkids` (kid draw) | – | `set_standard_draw`; `drawn_this_frame` and block ice → `draw_with_kind(its actor, gfx)` | K&R | – | – | – |
| C11 | `func_80800DB8_chalienkids` (dialog ended) | local speed, state, `kind_value` | 0x1284: speed 200, state 15, reset true, release pod, node 0x13 (0x2010). 0x1285: `kind_value` 5, then as 0x1284 with node 0x16. 0x1286: `play_one_shot(position, ROM)`, state 12, `start_fade_out`, timer 2. 0x12CE: release pod. Else `role_of_dialog(texts 1, 4)` **and** `role_of_dialog(texts 2, 3)` (both called, in order) → state 16; else texts 3 (3) → 16; else texts 4 (2) → 9 | – | – | – | – |
| C12 | `func_80800FA4_chalienkids` (the kids' first update) | block, components, `visible`, state | flags 0x372..0x374 all set (short-circuit order) and not ending → delete, return. `set_shadow_at_spawn(true)`; `props_of_id_and_selector(0x154, selector, block home, 1)`; ending or the saved flag → `set_draw_mode(1)`, position := home, yaw := home yaw, state 0x10, `sync_marker`, return; not 0x376 → `set_visible(false)`, `set_active(false)`, return; else state := default | K&R | the three cases | – | – |
| C13 | `func_80801138_chalienkids` (on remove) | – | C23 | – | – | – | – |
| C14 | `func_80801158_chalienkids` (the beam's particle ring) | timer, block angles | done := `step_timer`; `bone_position(3)` or the position; `delta`; `particles.add(8)`; height := scaled height; radius := scaled radius × 1.25; target := centre + half height up; two heights and the radius by `remap_cosine_eased(timer, 0, 2, …)`; `set_asset(asset)`; 4 × (90° apart): two `run_script(point, target, 1, ROM)` (point: xz by angle 0 / 1, height + 10 × `sin_degrees(angle 2 / 3)`); angles 0, 1 := `normalize_degrees(∓ 380 × delta)`; angles 2, 3 += 100, 150 × delta; music 0x1C volume (done: 0, else −1) over 500; → done | – | – | – | – |
| C15 | `func_808014B0_chalienkids` (at home) | position, yaw, `marker_fixed` | position := home; yaw := home yaw; `marker_fixed` := true; `sync_marker`; `probe_floor`; `set_progress_flag(flag)` | – | – | – | – |
| C16 | `func_80801520_chalienkids` (climbing done) | timer, state | timer 2; `start_fade_in` [D: no argument, the register holds the actor]; reset true; `set_collision_scale(0.6)` [D bits]; state 0xD; C15 | – | – | – | – |
| C17 | `func_8080158C_chalienkids` (keep the player out) | – | size := `scaled_radius × collision_scale`; `visible` and not `prop_flag` → `bone_position(3)` → `push_main_player_out_of_sphere(point, size / 2, size)` | – | – | – | – |
| C18 | `func_80801628_chalienkids` (shadow) | the ice block's prop flag | `drawn_this_frame` → ice actor (none when no marker); saved := `replace_prop_flag(ice, false)`; `place_shadow_at_bone(3, scale × 1.4)`; restore | K&R | ice or none | – | – |
| C19 | `func_808016D4_chalienkids` (beam-up states) | state, timer, local | 0x12 timer → 0x13; 0x13 stopped → 0x14, timer := **the kid's climb delay (ROM, by `k`)**; 0x14 timer → 0x15, climb speed 50, timer 4, sound timer 0.5; 0x15 done := timer; speed += 100 × delta; y += delta × speed; sound timer → `play_one_shot`; done → `send_to_marker(partner, DISMISS)`, delete | the delay is read through a text address offset by the actor id [D] (Q-5c2-5) | `k` 0..2 | – | – |
| C20 | `func_8080184C_chalienkids` | – | `approach_by_form(position, rules B, texts, count)` | – | – | – | the result |
| C21 | `func_80801884_chalienkids` (appear) | state, `visible`, timer | timer → state 3, `play_one_shot`, `set_visible(true)`, timer 2, `start_fade_in`, `set_target_classes(0)`; ice → its `set_visible(false)`, `set_collidable(true)` | – | – | – | – |
| C22 | `func_8080193C_chalienkids` | block 1 | none → `acquire_expression(1, 0xB7)`, `set_look_limits(60, 15)` [D bits], `set_range(1000)` | `s32` without `return` [D] | – | – | – |
| C23 | `func_80801994_chalienkids` | block 1 | present → `release_expression(1)` | – | – | – | – |
| C24 | `func_808019C8_chalienkids` | – | `visible` and expression → animation not one of five ids → `set_look_pause(1)`; `update_expression(None)` | K&R; `visible` read as a halfword bit [D] | – | – | – |
| C25 | `func_80801A50_chalienkids` (ice first update) | shadow mode | `ignore_hit_sources(0x44)`; shadow mode := 2 | K&R `int` | – | – | – |
| C26 | `func_80801A88_chalienkids` (ice update) | – | state 2 and `shake_if_drilled(10)` → `set_collidable(false)`, `explode(own, position − 100 up, 0)` | – | – | – | – |
| C27 | `func_80801B08_chalienkids` (ice draw) | – | `set_part_selector(3, 1)`; `set_standard_draw` | `s32` without `return` | – | – | – |
| C28 | `func_80801B40_chalienkids` (ice message) | – | `SHOT`: `is_drilled_by(source)` → `set_active(true)`, `start_animation(2)`; `EXPLODED` → C29; all → 0 | – | – | – | – |
| C29 | `func_80801BC4_chalienkids` (ice exploded) | – | `set_exploder_section(reply actor, 3, 2)`; `send_to_marker(partner, FREED)`; `play_one_shot`; `target_yaw` word ≠ 0 → `set_progress_flag`; delete | K&R | – | – | – |

Exceptions: none to O6/O7. **O9**: none (no conversion, no division).
Random: none. The particle ring (C14) calls the renderer per frame in a
fixed order (8 scripts).


### 2.1 Main items of the calls (plan check 5c-2, 2026-12-22)

Every callee of the unit's originals outside the group, with main's item (found by its `#[doc(alias)]`), its bound and how a hook reaches it (rule 19/19a: direct where the bound fits in `ActorWorld`, else a services method with the port item's name, or the existing world-trait method's name). Generated from main and the decomp's call lists; a row of §2 that names a call differently means this item.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800F12D4` | `bt_core::math::scalar::remap_cosine_eased` | no world | direct |
| `func_800136E4` | `bt_core::math::trig::normalize_degrees` | no world | direct |
| `func_80013970` | `bt_core::math::trig::sin_degrees` | no world | direct |
| `func_800EF1B8` | `bt_core::math::vec3::add_assign_xz_direction` | no world | direct |
| `func_800EE780` | `bt_core::math::vec3::add` | no world | direct |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | no world | direct |
| `func_800EEB9C` | `bt_core::math::vec3::set_xz_direction` | no world | direct |
| `func_8010A40C` | `bt_game_core::actors::framework::array::Actor::collision_scale` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80100094` | `bt_game_core::actors::framework::array::Actor::local_data` | method of `Actor` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| `func_8010A3E8` | `bt_game_core::actors::framework::array::Actor::set_collision_scale` | method of `Actor` | direct (through `ActorWorld`) |
| `func_80106790` | `bt_game_core::actors::framework::array::ActorArray::of_marker` | method of `ActorArray` | direct (through `ActorWorld`) |
| `func_80103110` | `bt_game_core::actors::framework::body::Actor::set_active` | method of `Actor` | direct (through `ActorWorld`) |
| `func_8010A764` | `bt_game_core::actors::framework::draw::draw_with_kind` | `ActorWorld` | direct |
| `_subaddiefade_entrypoint_2` | `bt_game_core::actors::framework::kit::fade::Actor::start_fade_in` | method of `Actor` | direct (through `ActorWorld`) |
| `_subaddiefade_entrypoint_5` | `bt_game_core::actors::framework::kit::fade::Actor::start_fade_out` | method of `Actor` | direct (through `ActorWorld`) |
| `_subaddiefade_entrypoint_9` | `bt_game_core::actors::framework::kit::fade::Actor::tint_as` | method of `Actor` | direct (through `ActorWorld`) |
| `_subaddiefade_entrypoint_11` | `bt_game_core::actors::framework::kit::fade::set_tint` | `ActorWorld` | direct |
| `_subaddieDll_entrypoint_4` | `bt_game_core::actors::framework::kit::util::reset_activity_radius` | `ActorWorld` | direct; a services method `reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool)` where the case cannot hold the kind's descriptor (D-W5-52, 5a `jinjo`, `bubble_elevator`) |
| `func_800FFAB0` | `bt_game_core::actors::framework::manager::Framework::mark_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `func_8010A624` | `bt_game_core::actors::framework::markers::clear_prop_flag` | `ActorWorld` | direct |
| `func_8010A698` | `bt_game_core::actors::framework::markers::prop_flag` | `ActorWorld` | direct |
| `func_8010A654` | `bt_game_core::actors::framework::markers::replace_prop_flag` | `ActorWorld` | direct |
| `func_8010A570` | `bt_game_core::actors::framework::markers::set_collidable` | `ActorWorld` | direct |
| `func_8010A590` | `bt_game_core::actors::framework::markers::set_collidable` | `ActorWorld` | direct |
| `func_8010A800` | `bt_game_core::actors::framework::markers::set_draw_layer` | `&mut Framework` | direct (through `ActorWorld`) |
| `func_8010A63C` | `bt_game_core::actors::framework::markers::set_prop_flag` | `ActorWorld` | direct |
| `func_80101080` | `bt_game_core::actors::framework::messages::MessageReplies::pointer` | method of `MessageReplies` | direct (through `ActorWorld`) |
| `func_80101180` | `bt_game_core::actors::framework::messages::send_to_actor_id` | `ActorWorld` | direct |
| `func_8010114C` | `bt_game_core::actors::framework::messages::send_to_marker` | `ActorWorld` | direct |
| `func_801084B0` | `bt_game_core::actors::framework::spawn::spawn_at_actor` | `ActorWorld` | direct |
| `func_80108528` | `bt_game_core::actors::framework::spawn::spawn_at_point` | `ActorWorld` | direct |
| `func_800FCAE0` | `bt_audio::music::tracks::Music::fade_track` | method of `Music` | services: `MusicWorld::fade_track(&mut self, track: i32, volume: i32, step: i32)` |
| `func_800D8FF8` | `bt_core::time::FrameTime::delta` | method of `FrameTime` | services: `DialogCameraWorld::frame_delta(&mut self) -> f32`; `EngineWorld::frame_time(&self) -> &FrameTime` |
| `func_800D9078` | `bt_core::time::FrameTime::step_timer` | method of `FrameTime` | services: `step_timer` (the port item's name) |
| `_chlifeforcespell_entrypoint_1` | `bt_game_content::interactables::mumbo_pad::spells::life_force::spawn` | `SpellWorld` | services: `spawn` (the port item's name) |
| `_chlifeforcespell_entrypoint_2` | `bt_game_content::interactables::mumbo_pad::spells::life_force::tint` | `SpellWorld` | services: `tint` (the port item's name) |
| `func_801022E4` | `bt_game_core::actors::framework::animation::playback::animation_id` | `AnimationWorld` | services: `animation_id` (the port item's name) |
| `func_80101E14` | `bt_game_core::actors::framework::animation::playback::has_passed` | `AnimationWorld` | services: `has_passed` (the port item's name) |
| `func_80101DDC` | `bt_game_core::actors::framework::animation::playback::is_stopped` | `AnimationWorld` | services: `is_stopped` (the port item's name) |
| `func_80102424` | `bt_game_core::actors::framework::animation::playback::play_animation` | `AnimationWorld + EngineWorld` | services: `play_animation` (the port item's name) |
| `func_80101FDC` | `bt_game_core::actors::framework::animation::playback::start_animation` | `AnimationWorld + EngineWorld` | services: `start_animation` (the port item's name) |
| `func_80103014` | `bt_game_core::actors::framework::body::sync_marker_rotation` | `ActorWorld + PhysicsWorld + SpatialWorld + TriggerWorld + EngineWorld` | services: `sync_marker_rotation` (the port item's name) |
| `func_8010A85C` | `bt_game_core::actors::framework::draw::BehaviourFlags::set_draw_mode` | method of `BehaviourFlags` | services: `set_draw_mode` (the port item's name) |
| `_suexpression_entrypoint_7` | `bt_game_core::actors::framework::expression::Actor::acquire_expression` | method of `Actor` | services: `acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16, yaw_limit: f32, pitch_limit: f32)` with `_12` (5a `jinjo`'s method, D-W5-52: the block is the handle table's); `set_range` (`_17`) on the block the services hand back, or one more method |
| `_suexpression_entrypoint_8` | `bt_game_core::actors::framework::expression::Actor::release_expression` | method of `Actor` | services: `release_expression(&mut self, actor: ActorIndex, slot: usize)` (5a `jinjo`, D-W5-52) |
| `_suexpression_entrypoint_12` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_limits` | method of `ExpressionBlock` | with `_7` (above); alone: services `set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32)` (5a `jinjo`) |
| `_suexpression_entrypoint_18` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_look_pause` | method of `ExpressionBlock` | services `set_expression_look_pause(&mut self, actor: ActorIndex, pause: u32)` (D-W5-52, as `set_expression_limits`) |
| `_suexpression_entrypoint_17` | `bt_game_core::actors::framework::expression::ExpressionBlock::set_range` | method of `ExpressionBlock` | services `set_expression_range(&mut self, actor: ActorIndex, range: u32)` (D-W5-52, as `set_expression_limits`) |
| `_suexpression_entrypoint_10` | `bt_game_core::actors::framework::expression::update_expression` | `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` | services: `update_expression` (the port item's name) |
| `func_80104E78` | `bt_game_core::actors::framework::floor::probe_floor` | `ActorWorld + SpatialWorld` | services: `probe_floor` (the port item's name) |
| `func_80109F08` | `bt_game_core::actors::framework::handlers::LifecycleFlags::ignore_hit_sources` | method of `LifecycleFlags` | services: `ignore_hit_sources` (the port item's name) |
| `_subaddieaudioquick_entrypoint_2` | `bt_game_core::actors::framework::kit::audio::play_one_shot` | `ActorWorld + SoundWorld` | services: `play_one_shot` (the port item's name) |
| `_subaddiemarker_entrypoint_1` | `bt_game_core::actors::framework::kit::marker::props_of_id_and_selector` | `ActorWorld + SpatialWorld` | services: `props_of_id_and_selector` (the port item's name) |
| `_subaddieskeleton_entrypoint_0` | `bt_game_core::actors::framework::kit::skeleton::bone_position` | `ResourceWorld` | services: `bone_position` (the port item's name) |
| `_subaddieskeleton_entrypoint_2` | `bt_game_core::actors::framework::kit::skeleton::drawn_point` | `ActorWorld + EngineWorld` | services: `drawn_point` (the port item's name) |
| `_subaddiedialog_entrypoint_8` | `bt_game_core::actors::framework::kit::talk::approach_by_form` | `ApproachWorld` | services: `approach_by_form` (the port item's name) |
| `_subaddiedialog_entrypoint_9` | `bt_game_core::actors::framework::kit::talk::role_of_dialog` | `ActorWorld + PlayerWorld + PartyWorld` | services: `role_of_dialog` (the port item's name) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog` (the port item's name) |
| `_subaddieDll_entrypoint_5` | `bt_game_core::actors::framework::kit::util::is_drilled_by` | `ActorWorld + PlayerWorld` | services: `is_drilled_by` (the port item's name) |
| `_subaddieDll_entrypoint_6` | `bt_game_core::actors::framework::kit::util::shake_if_drilled` | `ActorWorld + PlayerWorld + PartyWorld + EngineWorld` | services: `shake_if_drilled` (the port item's name) |
| `func_80103EF4` | `bt_game_core::actors::framework::metrics::scaled_model_height` | `ActorWorld + ModelWorld` | services: `scaled_model_height` (the port item's name) |
| `func_80103EAC` | `bt_game_core::actors::framework::metrics::scaled_model_radius` | `ActorWorld + ModelWorld` | services: `scaled_model_radius` (the port item's name) |
| `func_80101870` | `bt_game_core::actors::framework::model_draw::set_standard_draw` | `DrawWorld + ManagerWorld` | services: `set_standard_draw` (the port item's name) |
| `_chbadshad_entrypoint_2` | `bt_game_core::actors::framework::shadow::place_shadow_at_bone` | `ShadowWorld + ResourceWorld` | services: `place_shadow_at_bone` (the port item's name) |
| `func_80108B04` | `bt_game_core::actors::framework::spawn::defer_message` | `DeferredWorld` | services: `defer_message` (the port item's name) |
| `func_8008FB58` | `bt_game_core::actors::player::api::main_player::push_main_player_out_of_sphere` | `PartyWorld + PlayerWorld` | services: `PlayerWorld::push_main_player_out_of_sphere(&mut self, centre: &Vec3, height: f32, radius: f32) -> bool` |
| `func_800F8300` | `bt_game_core::actors::player::lifecycle::Player::set_control_lock_at` | method of `Player` | services: `PlayerWorld::set_control_lock_at(&mut self, player: PlayerSlot, lock: ControlLock, target: Option<&Vec3>)` |
| `func_800F82D4` | `bt_game_core::actors::player::lifecycle::Player::set_control_lock` | method of `Player` | services: `PlayerWorld::set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock)` |
| `func_800F54E4` | `bt_game_core::actors::player::party::roster::Players::main` | method of `Players` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `_plsu_entrypoint_3` | `bt_game_core::actors::player::party::roster::Players::slot_standing_on` | method of `Players` | services: `PartyWorld::player_standing_on(&mut self, marker: MarkerId) -> PlayerSlot` |
| `func_800F7BC8` | `bt_game_core::actors::player::state_machine::requests::send_interrupt_from` | `SendBounds` | services: `send_interrupt_from` (the port item's name) |
| `func_800F77E8` | `bt_game_core::actors::player::state_machine::requests::throw_from` | `SendBounds` | services: `throw_from` (the port item's name) |
| `_capod_entrypoint_13` | `bt_game_core::subsystems::camera::pod::main_enter_pod_with_node_camera` | `PodWorld` | services: `main_enter_pod_with_node_camera` (the port item's name) |
| `_capod_entrypoint_14` | `bt_game_core::subsystems::camera::pod::main_release_pod` | `PodWorld` | services: `main_release_pod` (the port item's name) |
| `_glcutDll_entrypoint_20` | `bt_game_core::subsystems::cutscene::director::ending_cutscene_runs` | `DirectorBounds` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| `_gcdialogcamera_entrypoint_3` | `bt_game_core::subsystems::dialog::camera::set_shot_scaled` | `DialogCameraBounds` | services: `set_shot_scaled` (the port item's name) |
| `_chexploder_entrypoint_3` | `bt_game_core::subsystems::effects::exploder::api::explode` | `ExploderBounds` | services: `explode` (the port item's name) |
| `_chexploder_entrypoint_9` | `bt_game_core::subsystems::effects::exploder::api::set_exploder_section` | `ExploderBounds` | services: `set_exploder_section` (the port item's name) |
| `func_8010B990` | `bt_game_core::subsystems::physics::steps::move_actor` | `StepsEnv` | services: `move_actor` (the port item's name) |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800DA544` | `bt_game_core::subsystems::progress::GameFlags::set` | method of `GameFlags` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `func_800DF744` | `bt_render::model::settings::DrawSettings::set_part_selector` | method of `DrawSettings` | services: `set_part_selector` (the port item's name) |
| `func_800BA3FC` | `bt_render::particles::emitter::EmitterSettings::set_asset` | method of `EmitterSettings` | services: `set_asset` (the port item's name) |
| `func_800B53A4` | `bt_render::particles::manager::EmitterManager::add` | method of `EmitterManager` | services: `add` (the port item's name) |
| `func_800BABB8` | `bt_render::particles::script::run_script` | no world | services: `run_script` (the port item's name) |

## 3. State

None in `Content` (no initialised data written).

## 4. Types

```rust
/// T1. Local block (R-local).
pub struct AlienKidLocal { pub unread_18: [u32; 3], pub walk_speed: f32 /* +0x24 */, pub sound_timer: f32 /* +0x28 */,
    pub unread_2c: [u32; 2], pub climb_speed: f32 /* +0x34 */ }
/// T2. Data block 0 (R-block).
pub struct AlienKidState { pub home: Vec3, pub home_yaw: f32 /* +0x10 */, pub unread_14: [u32; 2],
    pub ring: [f32; 4] /* +0x1C */, pub spell: Option<MarkerId> /* +0x2C */, pub ice: Option<MarkerId> /* +0x30 */ }
/// T3. ROM (`Content::npc.alien_kids_data`).
pub struct AlienKidsData { pub texts_1: [FormDialog; 4], pub texts_2: [FormDialog; 3], pub texts_3: [FormDialog; 3],
    pub climb_delays: [f32; 3], pub texts_4: [FormDialog; 2], pub rules_a: ApproachRules, pub rules_b: ApproachRules,
    pub freed_points: [Vec3; 2], pub framing: [f32; 4], pub sounds: AlienKidSounds, pub ring_script: ParticleScriptRef }
pub mod kid_states { /* HIDDEN 2, APPEARING 3, TRAPPED_1 4, THROWN 5, TRAPPED_2 6, SPELL 7, UNFREEZING 8,
    TRAPPED_3 9, HATCHED 0xB, FADING 0xC, CLIMBING 0xD, TALKING 0xE, WALKING 0xF, HOME 0x10,
    BEAM_WAIT 0x12, BEAM_RISE 0x13, BEAM_HOLD 0x14, BEAM_UP 0x15 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1..F4 | `chalienkids_entrypoint_0`, `chalienkids_entrypoint_1`, `chalienkids_entrypoint_2`, `chalienkids_entrypoint_3` | `kid_1_info`, `kid_2_info`, `kid_3_info`, `ice_block_info` (with `_entry`) | ported | C1 | fixed |
| F5 | `func_80800030_chalienkids` | `kid_1_first_update` | ported | C2 | fixed |
| F6 | `func_80800058_chalienkids` | `kid_1_update` | ported | C3 | fixed |
| F7 | `func_8080017C_chalienkids` | `kid_2_first_update` | ported | C4 | fixed |
| F8 | `func_808001D0_chalienkids` | `kid_2_update` | ported | C5 | fixed |
| F9 | `func_80800370_chalienkids` | `kid_2_draw` | ported | C6 | fixed |
| F10 | `func_80800408_chalienkids` | `kid_3_first_update` | ported | C7 | fixed |
| F11 | `func_80800454_chalienkids` | `kid_3_update` | ported | C8 | fixed |
| F12 | `func_80800648_chalienkids` | `on_message` (all three kids) | ported | C9 | fixed |
| F13 | `func_80800D58_chalienkids` | `draw` | ported | C10 | fixed |
| F14 | `func_80800DB8_chalienkids` | `dialog_ended(world, actor, dialog: i32, answer: i32)` | ported | C11 | fixed |
| F15 | `func_80800FA4_chalienkids` | `first_update(world, actor, selector: i32, saved: GameFlag, state: AnimationIndex)` | ported | C12 | fixed |
| F16 | `func_80801138_chalienkids` | `on_remove` | ported | C13 | fixed |
| F17 | `func_80801158_chalienkids` | `update_beam_ring(world, actor, asset: i32) -> bool` | ported | C14 | preferred |
| F18 | `func_808014B0_chalienkids` | `place_at_home(world, actor, saved: GameFlag)` | ported | C15 | preferred |
| F19 | `func_80801520_chalienkids` | `finish_climb` | ported | C16 | preferred |
| F20 | `func_8080158C_chalienkids` | `keep_player_out` | ported | C17 | preferred |
| F21 | `func_80801628_chalienkids` | `place_shadow` | ported | C18 | preferred |
| F22 | `func_808016D4_chalienkids` | `update_beam_up` | ported | C19 | preferred |
| F23 | `func_8080184C_chalienkids` | `approach(world, actor, texts: &[FormDialog])` | ported | C20 | preferred |
| F24 | `func_80801884_chalienkids` | `appear` | ported | C21 | preferred |
| F25 | `func_8080193C_chalienkids` | `acquire_expression` | ported | C22 | preferred |
| F26 | `func_80801994_chalienkids` | `release_expression` | ported | C23 | preferred |
| F27 | `func_808019C8_chalienkids` | `update_expression` | ported | C24 | preferred |
| F28 | `func_80801A50_chalienkids` | `ice_first_update` | ported | C25 | fixed |
| F29 | `func_80801A88_chalienkids` | `ice_update` | ported | C26 | fixed |
| F30 | `func_80801B08_chalienkids` | `ice_draw` | ported | C27 | fixed |
| F31 | `func_80801B40_chalienkids` | `ice_on_message` | ported | C28 | fixed |
| F32 | `func_80801BC4_chalienkids` | `ice_exploded` | ported | C29 | preferred |

32 originals, 32 items. Bundle `AlienKidsWorld` over the dad's set plus
`PhysicsWorld` (`move_actor`), `PlayerWorld` (`throw_from`,
`slot_standing_on`, `send_interrupt_from`,
`push_main_player_out_of_sphere`, control locks), `ExploderWorld`,
`ParticleWorld`, `MusicWorld`, `DllWorld` (drill checks).

## 6. The cut

One file `alien_family/kids.rs` (about 1,000 lines of C; F1 to F32). The
ice block stays here: it exists only for the kids (its message goes to
the kid's marker, its flag is the kid's).

## 7. Idioms

- The three updates keep their own `match` (the states differ per kid);
  the tails are the shared private functions C17 to C19 in the
  original's order.
- C11's two `role_of_dialog` calls run both before the test (the C's
  `||` is over two stored results): keep both calls (the talk kit's
  call has effects on the dialog record).
- `kid index` = `actor_id() - ALIEN_KIDS[0]` as `usize`; out of range
  panics (only the three kids reach C19).

## 8. Names

N1 actor ids and flags shared with `alien_family.md` N1, N2;
`KID_SAVED` (0x372..0x374), `KID_2_FREED` (0x6B4, the ice block's
flag), `KID_3_READY` (0x371). N2 the marker prop 0x154 and its
selectors 0x32..0x34 (`KID_PLACEMENTS`). N3 move steps `WALK` (5),
`WALK_HOME` (0x1005) as `MoveSteps` constants. N4 the player interrupt
0x53: one name in 4c's interrupt table, provisional `INTERRUPT_LIFT`
(P2-29). N5 messages: `FREED`, `ARRIVED`, `RESCUE_START`, `BEAM_UP` are
`alien_family::dad::messages` constants (`alien_family.md` §0.4, P1-01).

## 9. For the specification and the adapter

- C9's `SHOT_END` default returns 2 (not 3 as the other kinds of this
  group): keep.
- C19: the climb delays are three floats at the end of the third kid's
  dialog record, read as `[actor id]` through an address in the text
  section; the adapter must give the floats, not the text words.
- C14: 8 particle scripts per frame; the specification records each
  `run_script` call's arguments.

## 10. Considered and rejected

- Three kid modules: the kids share a message hook, a first update and
  three tails; one module with three thin update functions.
- Planning the climb delays as their own ROM table: they are the tail
  of a dialog record in the ROM; one struct with the record (T3).

## 11. Open questions

- **Q-5c2-5** (O9-like ROM read, for the coordinator): C19 reads a float
  table through `func_80800D68[actor id]`, a text address that lands on
  the last three floats of the third kid's dialog record. Planned as
  the field `climb_delays` indexed by `k`; (a) as planned (recommended);
  (b) a typed adapter row that reads by the computed address. Assumed
  (a).
  **Answered (2026-12-12, P2-07):** (a): the floats extracted from the
  address range the code reads, typed by their rows (`climb_delays`), with
  a module-doc note; the decomp's symbols are aliases only.

## 12. Checks

- [x] 32 functions, 32 rows' entries
- [x] no stop points; the bits passed as integers named [D]
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/alien_family.rs`, module `kids`); `cargo check` passes
