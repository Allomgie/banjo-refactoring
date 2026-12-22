# Plan: `bt_game_content::world::environments::witchyworld::power_huts` (from `ch/powerhut.c`, `ch/powerhutwity.c` (the huts' part), decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `POINT_QUERY` → `Message::ATTACH_POINT` (0x97). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-2 (2026-12-22):** all functions of 5d-2's part named in full (tool 23 = plan 23; the
> other three of `powerhutwity.c` are 5c-8's); §0.4 (new) gives main's
> items for the whole group and §2.1 this unit's; D1 is a set of
> `MeshKernel` variants (D-W5-27, -72; D-W5-100); D2 is
> on main; row C3 asks the asset cache for the model (the row's old word
> named another function of that alias); record `claude-workspace/wave5/coord/plancheck/PC_5d-2.md`.

> **Progress note (group 5d-2; updated at each clean point)**
>
> - Cut (10 units, 235 functions): `power_huts.md` (23), `star_spinner.md`
>   (28), `bouncy_castle.md` (16), `food_stands.md` (47), `cable_spark.md`
>   (13), `saucer_delivery.md` (14), `hellter_skelter.md` (19),
>   `small_kinds.md` (pump room, tents, the lair's window: 19),
>   `stone_pillars.md` (32), `prison_compound.md` (code lock, jade statues,
>   the temple's warp: 24).
> - Read in full: all 22 TUs of the group (both shared TUs whole); 5-0
>   `INTERFACE.md`; the stage F record; PORTING_GUIDE §3, §6 to §8;
>   ARCHITECTURE §4.3, §4.12, §4.14 and D-1 to D-27; VERIFICATION §3, §4;
>   REVIEW_CRITERIA §4, §5; the plans `5c-5/bill_and_dilberta.md`,
>   `5c-5/jolly_roger.md` §0.3 to §0.5, `5c-8/dodgem_lights_and_doors.md`
>   (the dome doors), `5a-2/pads.md` (F3), `5a-2/mumbo_pad.md` §4.
> - Done: the cut; the callee table (`workers/p5/g5d2/tmp/callees.txt`);
>   all ten plans with their declarations (`cargo check` passed after
>   each); the group report below.
> - Next: nothing (the group is done).
> - Answers applied (2026-12-12): Q-5d2-1 to Q-5d2-8 (P1-01, P1-21,
>   P1-17, P2-34, P2-28, P2-24), P1-03 and P1-02 (message names), P1-23
>   (the three `void` hooks), P1-24 (`collected_state`), P2-25
>   (`clear_activity_radius`), P3-03 (Q-5c5-8); `cargo check` of `g5d2`:
>   see `wave5/APPLY_A.md`. Round 2 (2026-12-13, `APPLY_ROUND2.md`):
>   Q-5d2-6's D5 settled (L6 names the free function, W-4; D6 of the
>   round); the switch senders of 0x0A declare `SWITCH_PRESSED` (D5 of the
>   round; now `SWITCH_REPORTED`, D-W5-100). Open: none.

Shared sections of the group: §0 below (every unit of 5d-2 refers to it).

## 0. The group (5d-2)

### 0.1 Conventions

- Hooks, bundles, entries as 5-0 K2/K3 and 5c-5 `jolly_roger.md` §0.2:
  `<kind>_entry` / `<kind>_info`, one narrow services trait per unit (blanket impl; §0.4), the
  hook pattern K5. Callees by the names of their plans
  (`workers/p5/g5d2/tmp/callees.txt` lists each with its plan row).
- Message names as 5c-5 §0.4 and the owners' plans; additions of this
  group are settled by P1-01 and P1-03 (§0.2; Q-5d2-1 answered). Flags, actor ids,
  maps and texts are named constants of the module (`flags::…`,
  `actor_ids::…` (5-0 T7), `maps::…`) with the owners' types.
- Neutral bits (5c-5 §0.3, P3-19): lifecycle bit 20 `kind_latch`, bit 19
  `kind_latch_2` (P1-17's name; was `kind_flag_19`), the ids word's nine bits `kind_value`, the variant
  (behaviour bits 15..7, 4a g2 `placement_value`).
- No TU of the group calls the tannoy (5-0 §5.2's `announce`): nothing is
  planned against 5d-1.

### 0.2 Messages the group adds or uses under another's name (Q-5d2-1; P1-01, P1-03)

| Id | Name | Owner | Users in 5d-2 |
|---|---|---|---|
| 0x07 | module constants (P1-03): 5a-1's `door::messages::OPEN`; the switches' press is 5a-2's `switch::messages::SWITCH_PRESSED` | 5a-1, 5a-2 | the food stands, the saucer door, Hell Ter Skelter, the pump room, the code lock, the dome hut |
| 0x0A | no global name (P1-01, against this plan's one name): the huts receive the pad's `mumbo_pad::messages::MUMBO_CAST` (5a-2, the sender) and pass it on to the cable spark; the group's own switches that send 0x0A when their switch reports a press (the fries and burger stands, Hell Ter Skelter, the pump room, the code lock) declare `messages::SWITCH_REPORTED` (P) in their sending module (rule 2; D-W5-100, was `SWITCH_PRESSED`; not `MUMBO_CAST`) | 5a-2; the sending modules | the power huts (received from the pad; sent on to the cable spark), the stands' switches (sent to the vendor), the code lock |
| 0x0B | `SHOT_END` | 5a-1 | the dome hut, the saucer door, the pump |
| 0x1F | `PRE_DRAW` | 4a g1 | the star |
| 0x3D | `AFTER_LOOP` | 4a g2 | the bouncy castle, the saucer crate |
| 0x3E, 0x40 | `TOUCHED`, `SHOT` | 4a g3 | the jade statue; the egg target, the window, the grill |
| 0x90, 0x91 | `EXPLODED`, `STOOD_ON_TALK` (main's name; was `PLAYER_ON`) | 4d L5, 4a | the window, the grill; the star, the code lock |
| 0x95 | `ACTIVATED` | 4a | every kind with a spawn-time choice |
| 0x0E | `POD_NODE_REACHED`, global, on main (P1-03; was `NODE_CAMERA_STEP`) | pod (4d) | Hell Ter Skelter's controller |
| 0x29, 0x2A, 0x2E, 0x2F, 0x32, 0x52 | `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED`, `DIALOG_ENDED`, `DIALOG_STEP`, `PLAYER_NOTICE`, `DIALOG_AIM_YOURSELF` (0x52; was `DIALOG_CAMERA`) | 4a | the food stands' vendors, the saucer crate, the food warning |
| 0x2C | `OWNER_GONE` (the written plans' name) | 4a | the jade statues |
| 0x3F | `STRUCK` (the written plans' name) | 4a g3 | the switch pillars |
| 0x97 | `Message::ATTACH_POINT`, global (erratum; not on main yet: the first unit that needs it adds it, D-W5-70) | 4a | the cable spark |
| 0xB8 | `RESOLVE_DIALOG` (4a g3, W4; P1-03; was `TEXT_QUERY`) | 4a g3 | the food stands' vendors |

### 0.3 Shared types of the group

- `power_huts::PowerHut` (T3 below), the part of the three kinds built on
  the library (the two huts here, the star spinner's controller).
- `power_huts::flags::{SAUCER_POWERED, DOME_POWERED}`: the cable spark
  reads both; `DOME_POWERED` is `dodgems::dome_doors::POWERED` (5c-8 N7),
  re-exported, not a second constant.
- The map's vertex colours (§5, D1): main runs closed `MeshKernel`
  variants (`ModelRenderWorld::run_mesh_kernel` over
  `SceneWorld::map_layer_mesh_groups`; D-W5-27, D-W5-72) in place of the
  `for_each_map_run` the answers of 2026-12-12 describe. The new variants
  are added here and used again by the star spinner.

### 0.4 Main items of the group's callees (plan check 5d-2, 2026-12-22)

Every callee of the ten plans, by area, with main's item. Where a row's
word differs, this table and the unit's §2.1 win. Reach (rule 19, 19a):
**D** called directly (the item's bound lies inside `ActorWorld`, or it is
a method of `Actor`, `Actors`, `Markers`, `MessageReplies`, or pure
maths); **S** a method of the unit's narrow services trait, with the main
item's name and signature, whose blanket impl calls the item. Every hook
is bound by the unit's trait (`<Unit>Services: ActorWorld`), plus
`SwitchWorld` or `DoorWorld` where the unit uses those libraries, plus
`ContentWorld` where it has content state or ROM rows.

| Area | Main items (originals where the plan's word differs) | Reach |
|---|---|---|
| actor fields, blocks | `Actor::{local_data, set_scale, set_active, set_marker_fixed, start_fade_in, start_fade_out, tint_as, turn_yaw_by, turn_pitch_by}`; `Actors::of_marker(markers, marker)`; `Framework::{mark_for_deletion, mark_marker_for_deletion}` | D |
| flag views | `LifecycleFlags::{set_ignored_hit_sources, kind_latch (20), kind_latch_2 (19), visible (16), lifecycle_bit_24, player_driven (29)}`; `TerritoryFlags::{sounds_are_positional (0), has_single_buffer (21), alternates (24), kind_state}`; `BehaviourFlags::{placement_value, talk_latched (30)}`; `PresentationFlags::kind_index (23..20)`; `ActivityFlags::drawn_this_frame (12)`; `ActorIds::kind_value`; `MarkerPacked::kind()`; `Marker::{model, animation}` | D |
| markers, kit | `markers::{set_collidable(world, actor, on), clear_prop_flag}`; `kit::util::reset_activity_radius(world, actor, everywhere)` (was `clear_activity_radius`; `false` may stay S, D-W5-52); `kit::fade::{set_tint, set_tint_components}`; `player_sense::forward_player_notice`; `messages::send_to_actor_id`; `MessageReplies::set_vector` | D |
| find kit | `kit::find::{first_of_id(framework, id) -> Option<(ActorIndex, ActorCursor)>, next_of_id(framework, id, &mut cursor), nearest_to_point(framework, point, id: Option<ActorId>, excluded_state: Option<u32>) -> Nearest, target_instance(framework, actor, id, instance) -> bool}`; `rotation::yaw_towards(&Actor, &Vec3)` | D |
| sensed player | `PlayerSense::{position, transformation, player_within, noticeable_player_within}` | D; `player_sense::player_in_territory` S |
| spawn | `spawn::{spawn_at_point(world, id, position, yaw: i32) -> Option<ActorIndex>, spawn_at_actor(world, id, actor) -> Option<ActorIndex>}` | D |
| spawn, deferred | `spawn::{defer_spawn(world, id, position, yaw: f32, placement_value: u32)` (was `queue_spawn`)`, defer_message(world, actor, argument: u32), spawn_pitched(world, id, position, pitch, yaw) -> ActorIndex}` | S |
| animation | `animation::playback::{play_animation, start_animation}(actor, AnimationIndex)`, `is_stopped`, `has_passed`, `first_passed`, `timer_within`, `set_timer`, `animation_id` | S |
| body, floor, model height | `body::sync_marker_rotation`; `floor::probe_floor_ahead`; `metrics::{scaled_model_height, prepare_model_override}` | S |
| actor sounds | `kit::audio::{play_one_shot(actor, position: Option<&Vec3>, sound: SoundDesc), new_one_shot, play_one_shot_at, play_one_shot_at_any, update_loop_sound(actor, position, enable, sound), update_loop_sound_in_range, update_source, set_loop_pitch}` | S |
| other sounds | `SoundWorld::{run_sound_script(Option<SourceId>, Option<&Vec3>, Option<SoundScriptRef>) -> Option<SourceId>` (was `run_script` on a source)`, play_sound_script(position, script)` (was `play_script`)`, set_source_pitch` (was `set_pitch`)`, set_default_pitch, play_packed_sound(u32)` (was `play_packed`)`}`; `SoundSources::set_pitch_curve` and `ChannelPool::play` have no world method | S |
| music | `MusicWorld::start_track(track)` (`func_800FC660`); `start_track_at(track, volume)` (`func_800FC63C`) only in the jade statues | S |
| draw | `ModelRenderWorld::{set_render_mode(u32), set_part_selector(i32, i32), set_pre_draw_hook(hook, actor), set_vertex_block, set_bone_matrix_variant, draw_model(list, position, rotation, scale, offset, model) -> bool, new_mesh_groups, free_mesh_groups, run_mesh_kernel}`; `ModelWorld::{cached_asset(id: u16), texture_slot_of(id: u16) -> u8}`; `model_draw::{standard_pre_draw, draw_with_hook, set_standard_draw, draw_with_message_setup}` | S |
| map parts, props, zones | `SceneWorld::{set_map_part(part, value), map_layer_mesh_groups(layer: MapLayer)}`; `ZoneWorld::set_region_group_enabled`, `ZoneBounds::region_group_at`; `spatial::prop_search::{first_prop_with_id_near_actor, first_prop_with_id_near, prop_with_id_and_value_nearby}`; `kit::marker::props_of_id(world, id) -> Vec<FoundProp>`; `spatial::map_query::map_segment_hit(from, to: &mut, normal: &mut, skip: SurfaceFlags) -> Option<TriangleHit>` (was `floor_below`) | S |
| lights | `subsystems::effects::lights::LightServices::{allocate_light() -> LightId, set_light_position, set_light_radii(light, [f32; 2]), set_light_colour(light, &IntRgb), set_light_flags(light, i32), set_light_lit(light, i32), free_light}` (existing trait, a supertrait of the unit's); `LightList::set_directional_light(color, direction)` has no world method | S |
| particles | `ParticleWorld::{add_emitter(capacity), run_particle_script(emitter, position, point, scale, script: ParticleScriptRef)` (was `run_script` on an emitter)`, create_from_script(position, point, scale, count, script), spawn_particles(emitter, count), configure_emitter(emitter, EmitterSetting)}` | S |
| time, random, frame | `frame_delta()`, `step_timer(&mut f32)`, `step_timer_or_expire(&mut f32)`, `seconds_to_frames`; `next_int_in`, `next_float_in`, `next_unit`, `chance`; `frame_masked(mask) -> i32` (was `masked`) | S |
| progress | `progress_flag(GameFlag)`, `set_progress_flag`, `clear_progress_flag`, `replace_progress_flag(flag, on: bool) -> bool`, `store_progress_flag(flag, value: i32)` (was `set_progress_flag_to`), `progress_counter(first, bits)`, `set_progress_counter(first, value, bits)`; `current_map() -> MapId`; `ui::set_counter(world, HudItem, value, extra) -> bool` (was `set_counter_value`) | S |
| collectibles | `CollectibleRef { index, category }`: `collected_state(item) -> i32`, `mark_collected(item)`, `collected_count(category)`, `spawn_collectible(item, position, mode, parent)`, `collectible_position(item) -> Option<Vec3>`, `move_collectible(item, &Vec3)`; `inventory::add_items(world, item: i32, delta: i32)`, `item_count(item: i32) -> i32` | S |
| pod, cutscenes | `main_enter_pod_with_node_camera(track: Option<MarkerId>, target: Option<MarkerId>, node: i32, flags: PodFlags) -> bool`, `main_release_pod(keep_view) -> i32`, `main_node_camera_passed`; `start_cutscene(MapId, i32)`, `end_cutscene()`, `cutscene_runs(i32)`, `ending_cutscene_runs()`; `dialog::camera::set_shot_scaled(&[f32; 4], f32)` | S |
| shake, rumble, pads | `start_shake(axis: ShakeAxis, amplitude, decay)`, `start_shake_at(axis, amplitude, decay, position)`; `request_constant(channel: usize, intensity, duration)` (was `rumble`); `hold_frames(pad: usize, button)`; `kit::joy::button_frames(actor, button)` | S |
| player | `main_player() -> PlayerSlot`; `api::main_player::{main_player_set_control_lock_at(lock, target)` (`func_80090734`)`, set_main_player_control_lock, main_player_rest_and_lock, main_player_reset_drone_walk, main_player_set_drone_on_arrival(Option<ArrivalHook<W>>, i32), main_player_walk_to(target, WalkPace), main_player_can_talk_on_button(TransformationMask, classes)` (`func_8008FA60`)`, main_player_push_out_of_centred_box}`; `push_out_of_cylinder`, `push_out_of_sphere`, `has_transformation_in(player, TransformationMask)`, `is_noticeable`, `hit_sphere(player, index)`, `send_interrupt(player, InterruptId) -> InterruptReply`, `set_input_frozen_of`, `is_busy`, `state_lacks_trait_20000` | S |
| talk kit | `kit::talk::{start_dialog(owner: Option<MarkerId>, dialog, options, camera_target, argument), approach(actor, position, &ApproachDialog) -> Option<u32>, approach_by_form(actor, position, &ApproachRules, &[FormDialog]) -> Option<u32>, role_of_dialog -> DialogRole}` (`ApproachDialog { rules, first_dialog, repeat_dialog, transformations, other_form_dialog }`) | S |
| effects | `appear_fx::appear_effect(target, AppearFlags, AppearKind, size_scale)`; `exploder::explode(source, Option<&Vec3>, ExploderOptions)`; `sparkle::spawn_sparkle(&Vec3, SparkleKind)`; `electric_sparks::electric_zap(actor, position)`; `physics::deflect::keep_out_of_cylinder(centre: &Vec3, y_max, y_min, radius, KeepOutMask)`; `generic_presets::pillar_debris_script()`; `mesh_fx::{registry::create_mesh_effect_as, rebind_mesh_fx, MeshFx::groups_of}` | S |
| 5a libraries | `interactables::switch::{update, update_timed, on_message, bind_flag, bind_timed, set_pressers, deactivate_when_pressed, toggle_handlers}`, `switch::messages::SWITCH_PRESSED` (0x07); `interactables::door::{update, on_message}`, `door::build::{make_sliding(yaw, pitch, distance, DoorOptions, Option<GameFlag>) -> DoorStart, make_yaw(angle, DoorOptions, Option<GameFlag>), set_event(index, shot: u8, shot_options: u16), use_sound_preset(usize), set_move_time(f32)}`, `door::messages::OPEN` | the bounds `SwitchWorld`, `DoorWorld` |

## 1. Summary

A **power hut** is a kind that Mumbo's spell powers: the pad's
`MUMBO_CAST` starts a magic column above the hut (4d L5's Mumbo magic in
data block 1) and a node shot; when the column has charged, the glowbo
reward is queued, the hut switches on (flag, rumble, shake, a light turns
from dark to lit, `MUMBO_CAST` to the cable spark), flickers, and the
column fades. `powerhut.c` is the **library** (five entry points over a
hut's ROM row); `powerhutwity.c` has two **members**: the Saucer of Peril
hut (0x39C) and the Dodgem Dome hut (0x39D). Each switches map parts and
recolours map vertices as its light comes up; the dome hut also opens the
two dome doors (5c-8) at the end of its shot and adds the dome's mesh
effect. 23 functions: library 10, members 13.

## 2. Contract (ids C)

Local block (T2 `PowerHutLocal`): the anchor (+0x18, the hut's prop
position), word 4 (+0x28) **shared** (O3): the light handle from
`ACTIVATED` until the switch-on, then the members' light progress as a
float (T26 `word_of` / `float_of_word`). Data block 0: the member's state
with the `PowerHut` part at offset 0. Data block 1: 4d L5's `MagicEffect`.
Views: the state number; territory bit 0
(`TerritoryFlags::sounds_are_positional`, D2).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chpowerhut_entrypoint_0` (`first_update`) | anchor; part: timer, delay, phase, hum, light | `first_prop_with_id_near_actor(0x154, actor)` → anchor (`short_to_float` of its position); timer := row charge time; delay := `seconds_to_frames(1.5)`; phase 1, no hum, light 0; row flag or `ending_cutscene_runs` → `start_animation(POWERED)`, phase `LIT`, light 1, true; else false | none | the frames stored as `i16` | none | prop found (no prop: outside the domain, the C reads through null) | – | elapsed and flicker timer stay as the zeroed block has them |
| C2 | `chpowerhut_entrypoint_1` (`update`) | state | `update_loop_sound_in_range(position, flag or ending, 0x708, hum script)`; state `BEAM_RISING`: C6; `CHARGING`: C6, C8; `BEAM_FADING`: C6, C7 true → `reset_activity_radius(false)`, true. Else false | none | – | none | states 1..5 | – | – |
| C3 | `chpowerhut_entrypoint_2` (draw hook of both members) | part phase; block 1 | block 1 present → `draw_magic_effect`. Phase `FLICKERING` → `next_int_in(0, 4)` the lit part; parts 1..4 `set_part_selector(i + 1, lit == i)`; `set_render_mode(2)`; model `draw(anchor, zero rotation row, 2.5, 0, cached_asset(0x742))` | none | the list parameter passed through as an int [D] | none | phases | RNG in the draw: stub | – |
| C4 | `chpowerhut_entrypoint_3` (`on_message`) | local word 4; part hum | `MUMBO_CAST`: row flag or ending → 0; else `start_animation(BEAM_RISING)`, `reset_activity_radius(true)`, `set_active(true)`, C5, `main_enter_pod_with_node_camera(own marker, None, row node, row shot flags)`, 1. `ACTIVATED`: hum := none; light := `allocate_light()` into word 4; `set_light_radii`, `set_light_position(anchor)`, colour lit (flag or ending) or dark, `set_active(progress_flag(row flag))`, 1. Others 0 | none | the row's halfwords read unsigned | none | messages | – | – |
| C5 | `func_80800400_chpowerhut` (`start_beam`) | block 1 | `create_magic_effect(actor, 1, 20, spell_target(MumboPad(3)) as i16)`; on the effect: `reset_magic_effect`, `set_scale(2.25)`, `begin_fade_in(3.0)`, `set_duration(3.0)` | none | K&R | none | – | – | – |
| C6 | `func_8080047C_chpowerhut` (`update_beam`) | part timer, elapsed; block 1 | flag `MUMBO_SPELL_ASKED` set: `update_magic_column(500, row radius as f32, 0, 20, zero, position, column row)`; `BEAM_RISING`: `time_left == 0` and `fade_in_magic_effect(1.85)` → `begin_steady(row charge time)`, `start_animation(CHARGING)`; `CHARGING`: elapsed := charge time − timer; `step_timer(timer)` expired → `queue_glowbo_reward`, `begin_fade_out(1.5)`, `start_animation(BEAM_FADING)`; then `update_magic_effect`. Flag clear: nothing | none | K&R; declared `int` without a return [D] | none | the flag; the states | – | the result |
| C7 | `func_808005F4_chpowerhut` (`finish_beam`) | part delay; block 1 | `intensity < 0.05`: delay ≠ 0 → delay − 1, false; else `free_magic_effect(actor, 1)`, `start_animation(POWERED)`, clear `MUMBO_SPELL_ASKED`, set `MUMBO_SPELL_DONE`, true. Else false | none | the delay read as `u16` here, `i16` in C1 (the values are small: one view, `i16`) | none | intensity at 0.05 (band) | – | – |
| C8 | `func_80800698_chpowerhut` (`update_power`) | part phase, hum, flicker timer, light; local word 4 | hum := `update_source(hum, anchor, phase == FLICKERING, hum script, sounds_are_positional())`. `WAITING`: row power-on time < charge time − timer → `SWITCHING_ON`. `SWITCHING_ON`: `play_one_shot(anchor, switch-on sound)`, `FLICKERING`, flicker timer := row flicker time, `set_light_colour(word 4 as light, lit)`, `request_constant(0, 2.0, 1.0)`, `start_shake(0, 20, 0.9)`, set row flag, `send_to_actor_id(CABLE_SPARK, MUMBO_CAST, 0)`. `FLICKERING`: expired := `step_timer(flicker)`; light := 1; `chance(0.8)` and flicker > 0.15 → light ×= `next_float_in(0.25, 0.5)`; expired → `LIT`, light 1; C9 | none | K&R; the light handle read as `i32` from word 4 | none | phases; the thresholds (band at 0.15; the power-on time exactly reached) | chance, random: stubs | – |
| C9 | `func_80800870_chpowerhut` (`emit_sparks`) | anchor | `frame_masked(3) == 0` → `create_from_script(anchor, anchor, 1.0, 2, spark script)` | none | 1.0 passed as its bits in an integer argument [D]; the actor as a word | none | the frame counter | – | the result |
| C10 | `chpowerhut_entrypoint_4` (`passed_this_frame`, the star spinner's) | part elapsed, timer | elapsed ≤ t < row charge time − timer | none | – | none | t at both ends (bands) | – | – |
| C11 | `chpowerhutwitchy_entrypoint_0`, `chpowerhutwitchy_entrypoint_1` | – | – | – | – | the descriptors: saucer hut (update C13, `follow_path`, draw C3, first update C12, spawn hook, message C14); dome hut (C18, `follow_path`, C3, C17, spawn hook, C19) | – | registry rows | – |
| C12 | `func_80800030_chpowerhutwitchy` (saucer: first update) | layers byte | C1(saucer row); layers switched := false | none | K&R | none | – | – | C1's result |
| C13 | `func_80800068_chpowerhutwitchy` (saucer: update) | layers byte; word 4 | C2(saucer row); state `CHARGING`: phase `SWITCHING_ON` → map parts 1, 3, 7 off and 2, 4, 8 on (`set_map_part`), layers switched; phase `FLICKERING` → word 4 := light (float), C15 | none | – | none | states, phases | – | C2's result |
| C14 | `func_80800168_chpowerhutwitchy` (saucer: message hook) | word 4 | `ACTIVATED`: powered := flag `SAUCER_POWERED` or ending; parts 1, 3, 7 := not powered, 2, 4, 8 := powered; word 4 := light (float); not powered → C15. Then always C4(saucer row) | none | declared `void`: the hook's reply is C4's, left in the result register [D]; the reply is returned in the port (P1-23: checked against the assembly at port time) | none | messages | – | – |
| C15 | `func_8080024C_chpowerhutwitchy` (recolour the saucer's map) | – | `map_layer_mesh_groups(0)`: groups 1, 2, 3, 6; layer 1: groups 1, 2, 6; each group `run_mesh_kernel(groups, mesh, C16's kernel for the group and the actor's progress)` | none | K&R; the actor's marker as the callback's argument | none | – | – | – |
| C16 | `chpowerhutwitchy_entrypoint_4` (saucer's vertex callback) | the hut's word 4 through the marker | per vertex of the run: group 1 `scale_rgb8(to, from, progress)`; 2 `lerp_rgb8(to, dim colour row, from, progress)`; 3 alpha := from alpha × `remap_clamped(progress, 0, 1, 0.3, 1)`; 6 alpha := from alpha × progress; others nothing | the alpha conversions `(f32 → u32)`: in the domain (0..255) none | the progress read through `of_marker` per run (one value per call: read once) | none | groups 1, 2, 3, 6, others | – | – |
| C17 | `func_808005C8_chpowerhutwitchy` (dome: first update) | bytes 0x18, 0x19 | C1(dome row); both false | none | K&R | none | – | – | – |
| C18 | `func_80800610_chpowerhutwitchy` (dome: update) | bytes; word 4 | C2(dome row); state `CHARGING` or `BEAM_FADING`: phase `SWITCHING_ON` → parts 5 off, 6 on, layers switched; effect not added: progress := light; phase `LIT` → C21; phase `FLICKERING` → word 4 := `remap_clamped(progress, 0, 1, 0.3, 1)`, C20 | none | – | none | states, phases | – | – |
| C19 | `func_8080073C_chpowerhutwitchy` (dome: message hook) | word 4 | `SHOT_END`: argument `POWER_ON_SHOT` → `main_release_pod(false)`, `main_enter_pod_with_node_camera(own marker, None, 0x35, 0x2010)`, `door::messages::OPEN` to `FIRST_DOOR` and `SECOND_DOOR` (`send_to_actor_id`), reply 4; other shots reply 3 (the library is not called). `ACTIVATED`: powered := flag `DOME_POWERED` or ending; parts 5 := not, 6 := powered; word 4 := `remap_clamped(light, 0, 1, 0.3, 1)`; not powered → C20, else C21. Then (and for others) C4(dome row)'s reply | none | – | none | messages; shots | – | – |
| C20 | `func_80800890_chpowerhutwitchy` (recolour the dome's map) | – | layers 0 and 1, groups 4, 5: `run_mesh_kernel(groups, mesh, C22's kernel)` | none | – | none | – | – | – |
| C21 | `func_808009FC_chpowerhutwitchy` (add the dome's effect) | byte 0x19 | `current_map() == WITCHYWORLD` → `create_mesh_effect_as(map_layer_mesh_groups(0), 0x89D, 4, host 1)`; effect added := true | none | K&R | none | the map | – | – |
| C22 | `chpowerhutwitchy_entrypoint_5` (dome's vertex callback) | as C16 | groups 4 and 5: `scale_rgb8(to, from, progress)` per vertex; others nothing | none | – | none | groups | – | – |

Exceptions to O6/O7: none (the part is read into a local and written back
around each call, K5). O9: none.

### 2.1 Main items of the calls (plan check 5d-2, 2026-12-22)

Trait `PowerHutServices: ActorWorld + LightServices + MagicServices` with
`MumboPadWorld` for the pad's target; the star spinner's trait extends it.
The library is generic over `S: Embeds<PowerHut>`. The rest is §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the column's effect (C2, C3, C5 to C7) | `_sumumbofx_entrypoint_0`, `_1`, `_2`, `_5`, `_6`, `_8`, `_14` | `subsystems::effects::mumbo_magic::effect::{create_magic_effect(world, actor, block: u32, count: i32, sprite: i16), free_magic_effect(world, actor, block), reset_magic_effect(world, &mut MagicEffect), fade_in_magic_effect(…, spawn_time) -> bool, update_magic_column(…, max_height, radius, first, last, centre, offset, rotation), draw_magic_effect, update_magic_effect}` | `MagicBounds` / `MagicServices` (existing) |
| the effect's values (C5 to C7) | `_sumumbofx_entrypoint_15`, `_16`, `_17`, `_20`, `_21`, `_22`, `_24` | `MagicEffect::{begin_fade_in, begin_fade_out, begin_steady, set_duration, time_left, intensity, set_scale}` | D |
| `spell_target` (C5) | `_chmumbopad_entrypoint_0` | `interactables::mumbo_pad::MumboPadWorld::spell_target(MumboPad(3)) -> i16` | existing trait |
| `queue_glowbo_reward` (C6) | `_chglowbo_entrypoint_6` | `collectibles::glowbo::queue_reward` (`GlowboServices`) | S, as `SpellServices::queue_glowbo_reward` |
| the spell's flags (C6, C7) | – | `GameFlag::{MUMBO_SPELL_ASKED, MUMBO_SPELL_DONE}` | – |
| `cached_asset` (C3) | `func_800D674C` | `ModelWorld::cached_asset(0x742)` | S |
| map vertices (C15, C16, C20, C22) | `func_800BEA88`, `_glid_entrypoint_0` | `SceneWorld::map_layer_mesh_groups`, `ModelRenderWorld::run_mesh_kernel`; the new kernels `ScaleRgb`, `LerpRgb`, `ScaleAlpha` (§5 D1) | S |
| `create_mesh_effect_as` (C21) | `_idworldmake_entrypoint_1` | `world::mesh_fx::registry::create_mesh_effect_as(world, owner: MeshGroupsRef, range_id, mesh, host: MeshEffectHost)` | S |
| the dome's doors (C19) | `func_80101180` | 5c-8's `dodgems::dome_doors::{FIRST_DOOR, SECOND_DOOR, POWERED}`: not on main; whichever of this unit and 5c-8 U6 lands first adds the module with the constants (D-W5-78) | – |

## 3. State (ids T)

T1 the hut rows are ROM: `PowerHutsData { saucer: PowerHutRow, dome:
PowerHutRow, radii, dark, lit, hum, column, switch_on, sparks, dim }` (the
library's sound, particle and light rows and the saucer's dim colour; O14).
No content state.

## 4. Types (ids T)

```rust
/// T1. A hut's row (ROM; O14): `D_80800B00`, `D_80800B14`, and the star
/// spinner controller's `D_80800918_chstarspinnerctrl`.
pub struct PowerHutRow { pub flag: GameFlag, pub shot_node: u16, pub shot_flags: u16,
    pub beam_radius: u16, pub charge_time: f32, pub power_on_after: f32, pub flicker_time: f32 }
/// T2. The local block (R-local).
pub struct PowerHutLocal { pub anchor: Vec3, pub unread_24: u32, pub light_or_progress: u32, pub unread_2c: [u32; 3] }
/// T3. The library's part (R-embed; data block 0 offset 0, 0x18 bytes).
pub struct PowerHut { pub delay: i16, pub charge_timer: f32, pub elapsed: f32, pub phase: PowerPhase,
    pub hum: Option<SourceId>, pub flicker_timer: f32, pub light: f32 }
/// T4. O2: the phase (`i16`); WAITING 1, SWITCHING_ON 2, FLICKERING 3, LIT 4.
pub struct PowerPhase(pub i16);
/// T5, T6. The members' states (data block 0, size 0x1C).
pub struct SaucerHut { pub hut: PowerHut, pub layers_switched: bool }
pub struct DomeHut { pub hut: PowerHut, pub layers_switched: bool, pub dome_effect_added: bool }
pub mod states { /* UNPOWERED 1, BEAM_RISING 2, CHARGING 3, BEAM_FADING 4, POWERED 5 */ }
```

`light_or_progress` (O3): `light()` (`LightId` from the word), `progress()`
(T26 `float_of_word`), `set_progress(f32)`, `set_light(LightId)`. L1: the
local block's words 0..3 and 4 are named; territory bit 0 through D2.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chpowerhut_entrypoint_0` | `first_update<W, S: Embeds<PowerHut>>(world, actor, row: &PowerHutRow) -> bool` | pub (library) | C1 | fixed |
| F2 | `chpowerhut_entrypoint_1` | `update<W, S>(world, actor, row) -> bool` | pub | C2 | fixed |
| F3 | `chpowerhut_entrypoint_2` | `draw<W, S>(world, actor, list)` | pub draw hook | C3 | fixed |
| F4 | `chpowerhut_entrypoint_3` | `on_message<W, S>(world, actor, message, argument, row) -> i32` | pub | C4 | fixed |
| F5 | `func_80800400_chpowerhut` | `start_beam` | private | C5 | preferred |
| F6 | `func_8080047C_chpowerhut` | `update_beam<W, S>(…, row)` | private | C6 | preferred |
| F7 | `func_808005F4_chpowerhut` | `finish_beam<W, S>(…) -> bool` | private | C7 | preferred |
| F8 | `func_80800698_chpowerhut` | `update_power<W, S>(…, row)` | private | C8 | preferred |
| F9 | `func_80800870_chpowerhut` | `emit_sparks` | private | C9 | preferred |
| F10 | `chpowerhut_entrypoint_4` | `passed_this_frame<W, S>(world, actor, time: f32, row) -> bool` | pub (star spinner) | C10 | fixed |
| F11 | `chpowerhutwitchy_entrypoint_0`, `chpowerhutwitchy_entrypoint_1` | `saucer_hut_info`, `dome_hut_info` (with the entries) | kind | C11 | fixed |
| F12 | `func_80800030_chpowerhutwitchy` | `saucer_first_update` | hook | C12 | fixed |
| F13 | `func_80800068_chpowerhutwitchy` | `saucer_update` | hook | C13 | fixed |
| F14 | `func_80800168_chpowerhutwitchy` | `saucer_on_message -> i32` | hook | C14 | fixed |
| F15 | `func_8080024C_chpowerhutwitchy` | `recolour_saucer_map` | private | C15 | preferred |
| F16 | `chpowerhutwitchy_entrypoint_4` | `saucer_mesh_kernel(group, progress) -> Option<MeshKernel>` | private (chooses the kernel) | C16 | preferred |
| F17 | `func_808005C8_chpowerhutwitchy` | `dome_first_update` | hook | C17 | fixed |
| F18 | `func_80800610_chpowerhutwitchy` | `dome_update` | hook | C18 | fixed |
| F19 | `func_8080073C_chpowerhutwitchy` | `dome_on_message -> i32` | hook | C19 | fixed |
| F20 | `func_80800890_chpowerhutwitchy` | `recolour_dome_map` | private | C20 | preferred |
| F21 | `func_808009FC_chpowerhutwitchy` | `add_dome_effect` | private | C21 | preferred |
| F22 | `chpowerhutwitchy_entrypoint_5` | `dome_mesh_kernel(group, progress) -> Option<MeshKernel>` | private (chooses the kernel) | C22 | preferred |

23 originals, 23 items (F11 holds two). Trait `PowerHutServices` (§2.1), over: 4a g1
(model, animation, presentation, sound), 4a g3 kit (util, audio), 4b
progress, scene, lighting, time, 4d L1 pod, L2 director, L5 Mumbo magic
and particles, L6 mesh effects, 5a-2 `MumboPadWorld`, 5a-5 `GlowboWorld`.

**Demand:** D1 main has no `for_each_map_run`; a content callback over
mesh vertices is a closed variant of core's `world::mesh_fx::
MeshKernel` (its function in `bt_render::model::mesh_kernels`) that `ModelRenderWorld::run_mesh_kernel(groups:
MeshGroupsRef, mesh: i16, kernel: MeshKernel)` runs, on the groups of
`SceneWorld::map_layer_mesh_groups(layer: MapLayer) ->
Option<MeshGroupsRef>` (D-W5-27, D-W5-72). No variant on main fits C16 and
C22 (`ScaleColors` scales all four channels, `LerpAlpha` lerps): this unit
adds three (D-W5-100; §6): `ScaleRgb(f32)` (the saucer's group 1, the
dome's groups 4 and 5), `LerpRgb { from, t }` (group 2, `from` the dim
colour row), `ScaleAlpha(f32)` (group 3 with the remapped progress, group
6 with the progress). The aliases of C16 and C22 stay on F16 and F22,
which choose the kernel. D2 is on main:
`TerritoryFlags::sounds_are_positional` (bit 0).

## 6. The cut

One file `power_huts.rs` with `mod library` (F1 to F10, generic over the
host state `S: Embeds<PowerHut>`), `mod saucer_hut`, `mod dome_hut`.
The dome doors' three functions are 5c-8's (`dodgems::dome_doors`).

Local hunks on main (D-W5-100), made by this unit: `world/mesh_fx.rs` gets
the variants `MeshKernel::{ScaleRgb, LerpRgb, ScaleAlpha}`, `bt_render`'s
`model/mesh_kernels.rs` the three functions with their tests. `bt_game`'s
`run_mesh_kernel` is still `not_ported!`, so it has no arms to extend.

## 7. Idioms

- The vertex callbacks read the progress through the marker per run; the
  port reads it once and puts it into the kernel (nothing
  writes it between the runs).
- C14's `void` hook returns the library's reply (the C leaves it in the
  result register; the framework reads it; P1-23, checked against the
  assembly at port time).
- The members read the part's phase after the library's update (C13,
  C18): K5, look the part up again after C2.

## 8. Names (ids N)

N1 flags: `SAUCER_POWERED` (0xEB), `DOME_POWERED` (= 5c-8's
`dome_doors::POWERED`), `GameFlag::MUMBO_SPELL_ASKED` 0x9DE and
`GameFlag::MUMBO_SPELL_DONE` 0x9DF (main, `transformations::mumbo::
states::cast_spell`; D-W5-13). N2: `HUT_PROP` 0x154, `CABLE_SPARK` 0x33D
(`cable_spark.md`), `FIRST_DOOR`, `SECOND_DOOR` (5c-8), `SPARK_MODEL`
0x742, `DOME_MESH` 0x89D, map `WITCHYWORLD` 0xD6, `POWER_ON_SHOT` 0x31,
`DOOR_SHOT` 0x35. N3: library, member, part (5-0 N5, N6).

## 9. For the specification and the adapter

- C3, C8: the draw's and the flicker's random draws as stubs.
- C7: intensity at 0.05; C8: flicker timer at 0.15; C10: both ends.
- C1: no prop 0x154 outside the domain.
- The light handle: the adapter compares word 4 as the C leaves it (a
  handle, then a float's bits).

## 10. Considered and rejected

- A typed `Option<LightId>` field plus a separate progress field for word
  4: the members overwrite the handle (O3); two fields would make a
  difference the oracle sees in the block.
- The library as a trait the members implement: the members call the
  entry points with a row (R-lib: functions over a part).

## 11. Open questions

- **Q-5d2-1** (coordinator; 5a-1, 5a-2, 5c-5): the message names of §0.2;
  0x0A is `MUMBO_CAST` (5a-2) where 5b-4 has `CAST` and 5b-2
  `PROJECTILE_LANDED`. Recommendation: one name, 5a-2's.
  **Answered (2026-12-12, P1-01):** against the planner: no global name
  for 0x0A; the huts import 5a-2's `mumbo_pad::messages::MUMBO_CAST`
  (the pad is their sender); the group's own senders declare module
  constants (§0.2). With P1-03: 0x0E `POD_NODE_REACHED`, 0xB8
  `RESOLVE_DIALOG`, 0x97 a module constant (§0.2).
- **Q-5d2-2** (4d L6, 4b): D1. Options: (a) the demand as written; (b) a
  closed `MeshVisitor` per content callback. Recommendation (a).
  **Answered (2026-12-12, P1-21):** (a): L6 adds `for_each_map_run` as
  demanded (§5, W-4).
- **Q-5d2-3** (4a g1): D2, territory bit 0 (the sound's "positional" flag
  of `update_source`). Recommendation: a named view beside the state.
  **Answered (2026-12-12, P1-17):** a neutral accessor of territory bit 0
  in 4a's flag table, wrapped by the kind as `positional_sound()` (§5,
  W-3).

- **Q-PC5d2-1** (plan check): the form and names of the new mesh kernels.
  **Answered (provisional, D-W5-100, 2026-12-22):** three closed variants of core's
  `MeshKernel`: `ScaleRgb(f32)`, `LerpRgb { from, t }`, `ScaleAlpha(f32)`;
  the callbacks' aliases stay on the content functions that choose them
  (§5 D1, §6).
- **Q-PC5d2-2** (plan check): the group's 0x0A constant had the name of
  the switch library's `switch::messages::SWITCH_PRESSED` (0x07), and the
  units' switch hooks use both.
  **Answered (provisional, D-W5-100, 2026-12-22):** the 0x0A constant is
  `messages::SWITCH_REPORTED` (replaces the name of APPLY_ROUND2 D5; for
  the author); the value and P1-01 rule 2 stay.

## 12. Checks

- [x] every function has a row and an F id (23)
- [x] stop points: none (C16's conversions inside the domain)
- [x] raw values named (K&R calls, the `void` hook's reply, word 4)
- [x] no values of initialised data, no quoted C
- [x] declarations in `workers/p5/g5d2/src/witchyworld/power_huts.rs`; `cargo check`: see the group report

## Group report

Group 5d-2 is done: ten plans, 235 functions, every one with a row and
an F id. All declarations compile (`cargo check` on
`workers/p5/g5d2`, crate `plan_5d_2`, after each unit and again at the
end, with `src/lib.rs` touched). No unit is deferred or dropped; no
function is split.

### Per unit

| Plan | Planned | Merged | O6 / O7 / O9 exceptions | Open questions | Compiled |
|---|---|---|---|---|---|
| `5d-2/power_huts.md` | 23 | 0 | none | Q-5d2-1, -2, -3 | yes (`witchyworld/power_huts.rs`) |
| `5d-2/star_spinner.md` | 28 | 0 | O6 C27 | Q-5d2-4, -5 | yes (`star_spinner.rs`) |
| `5d-2/bouncy_castle.md` | 16 | 0 | O9 C6 | Q-5d2-6 | yes (`bouncy_castle.rs`) |
| `5d-2/food_stands.md` | 47 | 18 (nine near-copy pairs into `food_stands::common`, R-param `StandParams`) | O9 C6, C6f | Q-5d2-1 (0xB8) | yes (`food_stands.rs`, `burger_stand.rs`) |
| `5d-2/cable_spark.md` | 13 | 0 | O6 C7 | Q-5d2-6 (D6), Q-5d2-7 | yes (`cable_spark.rs`) |
| `5d-2/saucer_delivery.md` | 14 | 0 | none | Q-5d2-6 (D8) | yes (`saucer_delivery.rs`) |
| `5d-2/hellter_skelter.md` | 19 | 0 | none | Q-5d2-1 (0x0E) | yes (`hellter_skelter.rs`) |
| `5d-2/small_kinds.md` | 19 | 0 | none | Q-5d2-8 | yes (`crazy_castle_pump_room.rs`, `tents.rs`, `cutscenes/grunty_lair_tower_window.rs`) |
| `5d-2/stone_pillars.md` | 32 | 0 | O6 C11, O9 C25 | Q-5d2-6 (D9) | yes (`mayahem_temple/stone_pillars.rs`) |
| `5d-2/prison_compound.md` | 24 | 0 | O6 C18 | Q-5c5-8 (answered) | yes (`prison_compound.rs`, `jade_statues.rs`, `targitzan_temple.rs`) |

Not checked, per unit: the bodies (all `todo!()`); the bundles are
declared against `PowerHutWorld` as a stand-in supertrait, the exact
trait lists are in each plan's §5 prose; the ROM row layouts (O14) are
not checked against the bytes; the stand-ins of `standin.rs`,
`npc_standin.rs` and `services.rs` are not the owners' declarations
(their signatures follow the owners' plans as read).

### For the group

- **Shared types:** `power_huts::PowerHut` (the part of both huts and the
  star spinner's controller) with `PowerHutRow`; `power_huts::flags::
  {SAUCER_POWERED, DOME_POWERED}` (the cable spark reads both;
  `DOME_POWERED` re-exports 5c-8's `dodgems::dome_doors::POWERED`);
  `food_stands::{StandParams, common}` (both stands); `bouncy_castle::
  CRAZY_CASTLE` (the map) and `GameFlag::CASTLE_INFLATED` (D-W5-100; the
  pump room);
  `food_stands`' map `SAUCER_OF_PERIL` (the tents, the stand doors).
- **Questions against the interface plan and the owners** (all answered
  2026-12-12, each unit's §11): Q-5d2-1
  (message names, §0.2: 0x0A one name; provisional 0x0E, 0x97, 0xB8);
  Q-5d2-2 (D1 `SceneWorld::for_each_map_run`, 4d L6 / 4b); Q-5d2-3 (D2
  territory bit 0, 4a g1); Q-5d2-5 (D3 the marker's model id, 4a g2);
  Q-5d2-6 (named views D4, D6, D8, D9 and D5 the free function, 4a and
  4d L6); Q-5d2-7 (D7 `interrupt_player`'s reply, 4c). Two `void`
  message hooks (Hell Ter Skelter's switch C6, the pump room's switch
  C6) return what `switch::on_message` left in the register: the plans
  return its reply (5-0 K5 has no case for it; noted as raw values).
- **Coordinator actions (mapping):** Q-5d2-4 (move the egg target's
  getter `chstarspinnerctrl_entrypoint_1` to `slow_switch`; P2-34, P4-05);
  Q-5c5-8 settled (P3-03: `chprisonbits_entrypoint_4` moves to
  `dilberta::in_prison`, P4-05); Q-5d2-8 (the grill descriptor's slot 15 is
  symbolised as `_bsbtrot_entrypoint_10` in the decomp: a flag word,
  no port change).
- **Flag 0xEC:** kept as 5c-8's constant (`DOME_POWERED`), not a second
  one. **Tannoy:** no TU calls it (§0.1).

### The cut (modules, functions, lines of C as files)

| Module(s) | Functions | TUs (lines) |
|---|---|---|
| `witchyworld::power_huts` | 23 | `powerhut.c` (308), `powerhutwity.c` (the huts' part of 367) |
| `witchyworld::star_spinner` (+ `slow_switch`, `planet`, `star`) | 28 | `starspinner/ctrl.c` (339), `planet.c` (122), `star.c` (209) |
| `witchyworld::bouncy_castle` | 16 | `bouncycastle.c` (390) |
| `witchyworld::{food_stands, burger_stand}` | 47 | `burgerstand.c` (487), `friesstand.c` (520), `foodwarn.c` (104) |
| `witchyworld::cable_spark` | 13 | `cablespark.c` (356) |
| `witchyworld::saucer_delivery` | 14 | `flysaucercrate.c` (386), `flysaucerdoor.c` (102) |
| `witchyworld::hellter_skelter` (+ `mouth`) | 19 | `hellterskelter.c` (333), `hellterskeltermouth.c` (137) |
| `witchyworld::{crazy_castle_pump_room, tents}`, `cutscenes::grunty_lair_tower_window` | 19 | `pumproomgrill.c` (75), `pumproomswit.c` (153), `witchy/tents.c` (65), `grunty/lairexttowerwindow.c` (79) |
| `mayahem_temple::stone_pillars` | 32 | `stonepillar.c` (683) |
| `mayahem_temple::{prison_compound, jade_statues, targitzan_temple}` | 24 | `prisonbits.c` (its first 14 functions of 552 lines), `jadestatue.c` (154), `su/templeboss.c` (62) |

Plan paths: `claude-workspace/wave5/plans/5d-2/{power_huts, star_spinner,
bouncy_castle, food_stands, cable_spark, saucer_delivery,
hellter_skelter, small_kinds, stone_pillars, prison_compound}.md`.

**Documents read in full:** see the progress note at the top (all 22 TUs
of the group, the shared TUs whole; 5-0 `INTERFACE.md`; the stage F
record; the guide, architecture, verification and review sections
named there; the 5c-5, 5c-8 and 5a-2 plans named there).

**Not done:** nothing in the scope. Outside it: the names marked
provisional (kinds 0x4C4/0x4C5, 0x2B4, maps 0xCA, 0x177/0x178/0x17A,
flag 0x680, the three messages) wait for the owners' answers.
