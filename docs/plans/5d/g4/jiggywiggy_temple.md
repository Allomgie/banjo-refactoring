# Plan: `world::environments::isle_o_hags::{jiggywiggy_temple::{disciple, door, opening_ritual, beam, post}, jiggywiggy_world_open_effect}` (from `ch/jiggy/temple.c`, `ch/jiggy/beam.c`, `ch/jiggy/post.c`, `ch/masterjiggy.c` (the glow's part); decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Progress note (group 5d-4).** Cut: six units (§0.1). Done: all six
> plans; declarations compiled (`workers/p5/g5d4`, `cargo check` clean);
> group report at the end of this file. Next: nothing (the coordinator's
> questions, §0.4). TUs read in full: the 18 of the group (`ch/dippy.c`,
> `ch/lakemonster.c`, `ch/masterjiggy.c` whole, the shared TUs).
> Answers applied (2026-12-12): Q-5d4-1 to Q-5d4-9 (P1-23, P1-16, P1-21,
> P1-17, P1-19, P1-09, P4-04, P2-05, P1-03), P1-02 (`MAP_LOADED`), P4-08
> (`OffsetField`), P2-25 (`clear_activity_radius`); `cargo check` of
> `g5d4`: see `wave5/APPLY_A.md`. Open: none.

> **Plan check 5d-4 (2026-12-23):** tool 37 = plan 37, names in full; the
> callees are main's items (new §0.5: the group's map and the reach of
> each); rows C5, C11, C12, C16, C22 to C24, C28, C32, C34, C35 corrected
> against the C. Record: `PC_5d-4.md`.

## 0. Group sections (5d-4)

### 0.1 The cut

| Unit (plan) | Modules | TUs (C lines) | Functions |
|---|---|---|---|
| `jiggywiggy_temple.md` | `isle_o_hags::jiggywiggy_temple::{disciple, door, opening_ritual, beam, post}`, `isle_o_hags::jiggywiggy_world_open_effect` | `jiggy/temple.c` 361, `jiggy/beam.c` 61, `jiggy/post.c` 141, `masterjiggy.c` (glow, ~380 of 692) | 37 |
| `isle_o_hags.md` | `isle_o_hags::{bottles_party, hfp_entrance_bridge, jingaling_story}` | `bottles/party.c` 185, `lava/entrancebridge.c` 99, `lava/entrancebridgeswitch.c` 53, `kingjinjobits.c` 296 | 25 |
| `crushing_shed.md` | `glitter_gulch_mine::crushing_shed` | `crusher.c` 473, `crusherboulder.c` 558 | 36 |
| `mine_lights.md` | `glitter_gulch_mine::{power_hut_lights, prop_lights}` | `mine/light.c` 198, `mine/lightswitch.c` 63, `mine/proplight.c` 99 | 12 |
| `terry_eggs.md` | `terrydactyland::terry_eggs` | `terryegg.c` 690 | 27 |
| `terrydactyland.md` | `terrydactyland::{bonfire, dippy_pool, lake_rising_platform, wumba_wigwam}` | `bonfirecavern.c` 111, `dippy.c` (pool, ~250 of 692), `lakemonster.c` (platform, ~330 of 1,059), `wumbawigwam.c` 445 | 30 |

167 functions; every module path is under `world::environments::`.

### 0.2 Group conventions (as 5c-4 `chuffy.md` §0 and 5c-5 `jolly_roger.md` §0)

- **Neutral views** (P3-19, 5c-4/5c-5's names): lifecycle +0x64 bit 20
  `kind_latch` (here "drawn / glow on", "pod shot running"), bit 19
  `kind_latch_2` (P1-17's name; was `kind_flag_19`), bit 16 `visible`; ids +0x6C bits 8..0 `kind_value`;
  behaviour +0x74 bits 15..7 the variant (`placement_value`); activity
  +0x7C bit 12 `drawn_this_frame` (main's name; the plans' `frame_flag`).
  Q-5d4-4's bits on main: behaviour 27 `animates`, 29
  `kind_behaviour_bit_29`, 30 `talk_latched` (private view, D-W5-56);
  activity 14 (+0x7E bit 6) `set_active`; +0x5F `Actor::loop_sound`;
  +0x79's high nibble `kind_index`.
- **State number** written without an animation: main's
  `TerritoryFlags::set_kind_state` (Q-5c4-3's answer said
  `set_state_number`); with: 4a g1 `start_animation` (`func_80101FDC`),
  `play_animation` (`func_80102424`).
- **Messages** (stage F's `Message`, names of 5a-1, 5a-2, 5c-5; P1-01,
  P1-03): 0x07/0x08 the module constants `door::messages::{OPEN, CLOSE}`
  (to doors and the platform), `switch::messages::{SWITCH_PRESSED,
  SWITCH_RELEASED}` (to switches); 0x0B `SHOT_END`
  (replies 3/4); 0x1F `PRE_DRAW`; 0x29 `RESOURCES_ACQUIRED`; 0x2E
  `DIALOG_ENDED`, 0x2F `DIALOG_STEP` (high half the dialog, low half the
  answer, as `i16`); 0x30 `DIALOG_CHOICE`; 0x31
  `jiggywiggy_world_open_effect::messages::DIALOG_CLOSED`, the glow's
  module constant (it sends 0x31 to Master Jiggywiggy, C32; P1-01 rule 2;
  5c-5's `master_jiggywiggy` imports it); 0x32 `PLAYER_NOTICE`; 0x3E `TOUCHED`; 0x3F
  `STRUCK`; 0x40 `SHOT`; 0x44 `PASSENGER_ID` (main's name; was `TAXI_EVENT`); 0x49 `MAP_LOADED` (4a g2, P1-02); 0x4B
  `MUMBO_SPELL`; 0x52 `DIALOG_AIM_YOURSELF` (main's name; was `DIALOG_CAMERA`); 0x90 `EXPLODED` (4d L5's, the
  exploder's report to its source; the eggs receive it, APPLY_ROUND2 D2);
  0x92 `Message::IGNITED_BY` (global on main; the bonfire sends
  it, APPLY_ROUND2 D3); 0x95 `ACTIVATED`. This group's
  names (Q-5d4-9, P1-03): global 0x60 `BRIDGE_EXTEND` and 0xA0
  `TALK_QUERY` (as named; both not on main yet, D-W5-78); by D-W5-103 0x18
  is the global `Message::DONE_WITH_EGG` (was the module constant
  `HATCH_STEP`) and 0xBB to the Mumbo pad is 5a-2's
  `mumbo_pad::messages::MUMBO_PAD_FREE` (was `WIGWAM_SPELL`).
- **Callees** by their owners' names (cited in the rows): the pod as
  4d L1 (`pod::main_enter_pod_with_node_camera` ep13,
  `main_release_pod` ep14/15), the dialog camera as 4d L3
  (`set_shot_scaled` ep3, `set_shot_position` ep4, `place_at_player`
  ep8), the shakes as 4b-3 (`start_shake`, `start_shake_at`,
  `set_amplitude`, `stop`), the world table as 4d L4 (`opened_worlds`,
  `WorldTable::row(world).cost`, `play_opening_cutscene`,
  `jiggies_needed`, `enough_jiggies`), the Mumbo effect as 4d L5
  (`mumbo_magic`), the fire as 4d L5 (`fire`), the taxi pack as 4c g6,
  the palette as 4a g1, the particles as main (`add_emitter`,
  `run_particle_script`, `spawn_particles`, `spawn_in_box`,
  `create_from_script`, `set_min_y`, `set_last_bounce_callback`).
  §0.5 maps every callee; it wins over `standin_5d4.rs`.
- **K&R calls** pass float bits as floats; a missing argument is the
  register's value [D] (5c-4 §0.2).
- **Tannoy**: no TU of this group calls `_chmrtannoy_entrypoint_0`.

### 0.3 Shared TUs (5-0 §7.2)

- `ch/masterjiggy.c`: Master Jiggywiggy (5c-5) and the world-open
  effect (this unit). The two parts share no state; the glow calls 5c-5's
  `master_jiggywiggy::say(world, actor, Line(6))` (5c-5 F5) with **its
  own** actor (the C passes the glow; neither is on main yet, D-W5-82 breaks
  the cycle by a stub module with `DIALOG_CLOSED` alone), and sends `DIALOG_CLOSED` to
  Master Jiggywiggy (actor 0x1E1) when it ends. The glow's bundle
  includes `MasterJiggywiggyWorld` (K3). Consistent with 5c-5's plan.
- `ch/dippy.c`, `ch/lakemonster.c`: `terrydactyland.md` §0.

### 0.4 Group questions

Q-5d4-1 to Q-5d4-9 (each in the unit that raises it; list in the group
report). Answers to other groups: Q-5c4-6 (`terrydactyland.md` §11).

### 0.5 Main items of the group's callees (plan check 5d-4, 2026-12-23)

Every callee of the six plans, by area, with main's item. Where a row's word
differs, this table wins. Reach (rule 19, 19a): **D** called directly (the
item's bound lies inside `ActorWorld`, or it is a method of `Actor`,
`Actors`, `Markers`, `MessageReplies`, or pure maths); **L** a library with
its own services trait, which is a supertrait of the unit's; **S** a method of
the unit's narrow services trait, with the main item's name and signature,
whose blanket impl calls the item. Every hook is bound by the unit's trait
(`<Unit>Services: ActorWorld`), plus `ContentWorld` where it has content
state or ROM rows, plus `SwitchWorld` (switches), `DoorWorld` (temple door),
`MumboPadWorld` (boulder, wigwam) where they apply. "No world method" means
that main has the port item in `bt_render`, `bt_audio` or `bt_input` but no
method on a world trait: the unit's services trait declares one with the
item's name (as 5c-4's `dippy.md` §2.1).

| Area | Main items (originals where the plan's word differs) | Reach |
|---|---|---|
| actor, blocks | `Actor::{local_data, set_scale, set_active}`, `Actor::loop_sound` (+0x5F), `vertex_radius` (+0x62), `alpha` (+0x9B); `Actors::of_marker`; `Framework::mark_for_deletion` | D |
| flag views | `LifecycleFlags::{visible 16, kind_latch_2 19, kind_latch 20}`; `BehaviourFlags::{placement_value, has_blob_shadow 20, animates 27, kind_behaviour_bit_29, talk_latched 30}`; `TerritoryFlags::{sounds_are_positional 0, kind_state, set_kind_state}`; `PresentationFlags::{kind_index, render_mode, overlay_resident 5}`; `ActivityFlags::drawn_this_frame`; `ActorIds::kind_value` | D |
| markers, messages, spawn | `markers::{set_collidable(actor, on)` (`func_8010A570` off, `func_8010A590` on)`, clear_prop_flag, set_draw_layer` (`func_8010A800`)`}`; `Marker::has_actor`; `messages::{send_message, send_to_marker, send_to_actor_id}`; `MessageReplies::pointer`; `spawn::{spawn_at_point, reset_lighting_options, copy_lighting_options}` | D |
| kit | `kit::util::{assign_territory_here, reset_activity_radius(actor, everywhere)}`; `kit::find::target_nearest`; `kit::fade::set_alpha_and_stop_fade`; `kit::marker::props_of_id_and_selector`; `kit::palette::{load_palette, update_palette, start_palette_fade, upload_palette, ActorPalette::request_upload}`; `manager::run_first_update` | D where the bound fits, else S |
| animation, body, metrics | `animation::playback::{start_animation, play_animation, set_duration, set_timer, is_stopped, has_passed}`; `rotation::{turn_yaw, yaw_towards}`; `body::{sync_marker_rotation, do_nothing}`; `model::set_model`; `metrics::{model_centre, scaled_model_radius, scaled_model_height}` | S |
| sensed player | `PlayerSense::{present, position, player_within, noticeable_player_within_cylinder}`; `player_sense::{forward_player_notice, yaw_to_player}` D; `player_in_territory` S | D / S |
| player | main player: `api::main_player::{main_player_push_out_of_box, main_player_anchor, main_player_noticeable, main_player_send_interrupt, main_player_hit(kind, HitSource), main_player_stable, main_player_move_to, main_player_transformation}`; by slot: `roster::{main, slot_standing_on}`, `requests::{send_interrupt_from, throw_from}`, `lifecycle::{set_control_lock, set_control_lock_at}`, `actions::push_out_of_sphere`, `queries::{has_transformation_in, position}`, `drone::{reset_walk, set_pass_through, set_on_arrival, walk_to(player, target, WalkPace)}` | S |
| dialog, talk | `kit::talk::{start_dialog(owner, dialog, options, camera_target, argument), approach(actor, point, &ApproachDialog), talk_button_facing}` (`start_dialog`'s target becomes `Option<&Vec3>`, D-W5-67, -82); `Dialog::active`, `dialog::{set_dialog_camera, start_dialog_without_choice, clear_dialog_choice}`; `dialog::camera::{set_shot_scaled, set_shot_position, place_at_player}` | S |
| pod | `camera::pod::{main_enter_pod_with_node_camera, main_release_pod(keep_view)` (ep14 false, ep15 true)`, main_enter_pod, main_leave_pod, main_set_dialog_shot, main_set_pod_camera_kind}` | S |
| cutscenes | `cutscene::director::{start_cutscene, end_cutscene, cutscene_runs, ending_cutscene_runs, in_cutscene_map, cutscene_id, set_cutscene_id, set_cutscene_map, suppress_theme_hold, request_cutscene_map, reset_cutscene_director}`; `cutscene::in_cutscene` | S |
| progress, counters | `progress_flag`, `set_progress_flag`, `clear_progress_flag`, `replace_progress_flag`, `progress_counter`, `set_progress_counter`; `ui::show_counter(HudItem, …)`; `registry::{collected_count, collected_state}`; `cheats::cheat_active`; `goto::{warp_to, warp_with_camera_at_player_height}` | S |
| world unlocks | `subsystems::progress::world_unlocks::{opened_worlds, play_opening_cutscene(WorldIndex, short), jiggies_needed, enough_jiggies -> Option<bool>}`, `WorldTable::row(world).cost` | L `WorldUnlockServices` |
| world, map, zones | `WorldManager::{current_map, map_entrance, previous_map}`; `SceneWorld::{set_map_part, map_layer_mesh_groups, current_draw_layer}`; `ZoneWorld::open_territory_group_at`; `prop_search::{nearest_prop(…, SearchKind, radius), props_with_id}`; `props::tables::prop_model`; `CubePropFlags::{set_replaced, set_enabled}` | S |
| mesh effects | `MeshFxWorld::{find_map_controller, map_controller_mut, create_mesh_effect_as, find_map_wibble, set_wibble_height_offset}`; `ControllerEffect::{hold_offset(Axis::Z, amount)` (`func_800EDCEC`)`, start_fade(from, to, duration, scale_colors true)` (`func_800EDDDC`)`}`; `ModelRenderWorld::run_mesh_kernel(groups, mesh, MeshKernel)` | S |
| draw | `model_draw::{standard_pre_draw, set_standard_draw` (`func_80101870`)`, draw_with_message_setup` (`func_801018A4`)`}`, `draw::{draw_nothing, set_target_classes}`; `ModelRenderWorld::{set_env_colour, set_fade_color, set_extra_scale, set_render_mode, set_anim_texture_slot, draw_model}`; `ModelWorld::{cached_asset, texture_slot_of}`; `ViewWorld::{camera_position, current_view_rotation}` | S |
| screen flash | `ScreenFlashQueue::push(alpha, colour)` (`_sufade_entrypoint_0`) | S, no world method |
| actor sounds | `kit::audio::{play_one_shot, play_one_shot_at, play_one_shot_at_any, update_loop_sound, set_loop_volume, stop_loop_sound, update_source, stop_source}` | S |
| other sounds, music | `SoundWorld::{run_sound_script, play_sound_script, play_packed_positional_sound, set_source_volume, set_source_pitch, finish_source}`; `MusicWorld::{start_track, stop_track, fade_track(track, volume, step)}`; the channel pool's `play` (`func_8010D930`): no world method | S |
| particles | `ParticleWorld::{add_emitter, run_particle_script` (emitter 0 is `EmitterId(0)`, as `world_entry_doors::barrier`)`, create_from_script, spawn_particles, set_emitter_asset, configure_emitter(Flags)}`; no world method: `keep_when_finished` (`func_800B5534`), `remove` (`func_800B5450`), `set_min_y` (`func_800BA4D0`), `set_max_y` (`func_800BA568`), `set_last_bounce_callback` (`func_800BA544`; `fn(&mut EmitterSettings, &Vec3)`), `set_sphere_radius_range` (`func_800BA714`), `spawn_in_box` (`func_800BA1D0`) | S |
| lights | `effects::lights::LightServices::{allocate_light, set_light_position, set_light_radii_pair, set_light_colour, light_position, light_colour` (`func_800C8900`)`}` | L `LightServices` |
| shake, rumble | `CameraWorld::{start_shake(axis, amplitude, decay), start_shake_at, set_shake_amplitude, stop_shake}`; `request_constant(channel, intensity, duration)` (`func_80018820`), ramp `request(channel, start, end, duration)` (`func_800187B4`), `schedule_curve(channel, points, time_scale, intensity_scale)` (`func_800189A8`) | S |
| Mumbo effect | `mumbo_magic::effect::{create_magic_effect, free_magic_effect, reset_magic_effect, fade_in_magic_effect, update_magic_column, update_magic_sphere, update_magic_effect, draw_magic_effect, apply_magic_tint, create_magic_light, set_magic_light_position}`, `MagicEffect::{alpha, intensity, time_left, is_finished, randomise, fill, set_scale, set_tint, begin_fade_in, begin_fade_out, begin_steady, begin_held}` | L `MagicServices` |
| Mumbo pad, glowbo | `interactables::mumbo_pad::MumboPadWorld::spell_target(MumboPad)`; `collectibles::glowbo::queue_reward` | L `MumboPadWorld`; L `GlowboServices` |
| fire, exploder, ripple | `effects::fire::fire::{init_fire, update_fire, draw_fire, fire_on_message, set_fire_sound_range}` (`FireBounds`); `effects::exploder::api::{explode, set_exploder_speed, set_exploder_radius, set_exploder_section}` (`ExploderBounds`); `effects::water::ripple::spawn_ripple` | S |
| taxi pack | `player::abilities::taxi_pack::{claim, can_pick_up, start_flight, fly, start_drop(motion), drop(motion), landed(motion), restore, store_position, start_fade_in, fade_in, spawn_passenger}`, `TaxiPack::{state, set_state}`, `PassengerHandlers { pick, place }` | S (as 5c-2 and 5c-4's passengers) |
| paths | `paths::find::find_path_at_node_prop`; `paths::follower::{follow_path, start_path, at_path_end, set_path_speed}`; `physics::deflect::keep_out_of_sphere`; `physics::push_out::{push_players_out_of_actor_scaled, push_main_player_out_of_actor_sphere}` | S |
| 5a libraries | `interactables::switch::{update, on_message, bind_flag, bind_linked, on_message_linked, LinkedSwitch, deactivate_when_pressed, update_timed, bind_timed, toggle_handlers}`; `interactables::door::{update, on_message, make_sliding, set_move_time, set_open_delay, set_close_delay, use_sound_preset, set_event}` | L `SwitchWorld`, `DoorWorld` |
| time, random, maths | `frame_delta`, `step_timer`, `step_timer_or_expire`, `frame_masked`, `frame_count`; `next_unit`, `next_int_in`, `next_float_in`, `chance` S; `scalar::{lerp, remap_clamped, remap_cosine_eased` (`func_800F12D4`)`, fraction_of_period, max_f32}`, `angle::{signed_angle_difference, yaw_towards_point, yaw_between_points}`, `curve_lookup::evaluate`, `color::lerp_int_rgb`, `geometry::is_point_in_cylinder`, `vec3::rotate_xyz` D | S / D |

**Not on main** (added by the first unit that needs them, D-W5-78):
`Message::BRIDGE_EXTEND` (0x60), `Message::TALK_QUERY` (0xA0),
`GameFlag::FLAG_0` (D-W5-82), `MeshKernel::AddPositionY` (D-W5-72),
`impl KindState for Motion` (D-W5-60, -78), `start_dialog`'s `Option` target,
the stub module with `DIALOG_CLOSED` (D-W5-82), and the two kernels of
PC-5d4-1 (D-W5-103; each by its own unit). Flags 0x327, 0x360, 0x3B, 0x1A5 become public `GameFlag`s by
D-W5-95.

## 1. Summary

Jiggywiggy's temple on Isle o' Hags and the world-opening effects.

- **Disciple** (0x1E6): talks on approach; shows the jiggy counters
  outside cutscenes; after a dialog picks a text by the jiggies needed,
  starts the temple's first-entry flow (flag 0x532, a pod shot, opens
  the door by message) and frames the dialog camera.
- **Temple door** (0x1E7): a door-library member (N-1) that slides up;
  closes itself on entry unless a world-opening cutscene runs.
- **Opening ritual** (0x4B2) and **world-open glow** (0x4B1): two
  copies that differ of one effect (local block alike): a blend over a
  duration drives glow and fade curves, an emitter, a camera shake by
  the glow, two loop sounds, a vertex-colour pass over the map mesh (the
  glow only), a screen fade, and at the end the world's opening cutscene
  (`play_opening_cutscene(opened − 1, …)`). The glow also waits, rumbles,
  plays a track, says Master Jiggywiggy's line 6 and tells him when done.
- **Beam** (0x4B3): a drawn model with no behaviour.
- **Post** (0x4AF): one per world (variant − 0x33); says the world's
  cost, sells the opening for jiggies (warp to the temple on yes).

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls, in order | Stops, raw | Domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | `chjiggytemple_entrypoint_0` (F1) | – | – | – | – | registry row |
| C2 | `func_8080000C_chjiggytemple` (F2) | – | `kit::talk::approach(actor, position, the module's ApproachDialog row)` (`_subaddiedialog_entrypoint_7`) | – | – | – |
| C3 | `func_80800034_chjiggytemple` (F3, update) | – | `push_players_out_of_actor_scaled(actor, position)` [`func_8010C908`, D: 4b-2's own]; C2; `in_cutscene` false → `show_counter(0x10E, collected_count(1), 0)`, `show_counter(0x106, row(opened_worlds()).cost, 0)` | – | cutscene or not | – |
| C4 | `func_808000A8_chjiggytemple` (F4, on remove) | – | nothing | – | – | – |
| C5 | `func_808000B0_chjiggytemple` (F5, message) | – | `DIALOG_ENDED` (halves): 0x1505/0x1506 → text by `enough_jiggies`: `None` 0x1509; `Some(false)` → `jiggies_needed` 1 ? 0x154A : 0x1508; `Some(true)` 0x1507 → `start_dialog(marker, text, 0xF, position, 0x98)`; 0x1507 → 0x532 clear → set it, `main_release_pod`; else `set_dialog_camera(0x6B, 0)` [`func_800C01A8`]. `DIALOG_CHOICE` → `jiggies_needed()` as the reply. `DIALOG_STEP` → 0x532 clear → `send_to_actor_id(0x1E7, door::messages::OPEN, 0)`, `set_dialog_camera(0x6B, 0)`, pod shot 5 / 0x2020. `ACTIVATED` → `play_animation(2)` when `enough_jiggies` is not `Some(false)` (`None` counts, the C tests the word), else 1. `DIALOG_AIM_YOURSELF` → framing := [180 / scale, r, r × 2.5, 120 / scale] with r = `scaled_model_radius` × 2.5; `set_shot_position(position)`, then `set_shot_scaled(framing, scale)`. Others 0, else 1 | – | each message, each dialog, `None` | – |
| C6 | `chjiggytemple_entrypoint_1` (F6) | – | – | – | – | descriptor: update `door::update`, message `door::on_message` (F8 merged) |
| C7 | `func_80800320_chjiggytemple` (F7, first update) | state | 0x532 and (entrance 1 or `enough_jiggies` non-zero) → `start_animation(4)`; door: `make_sliding(0, 90, scaled_model_height, options 2, None)`, `set_move_time(1.0)`, `set_open_delay(0.5)`, `set_close_delay(0.5)`, `use_sound_preset(5)`, `set_event(1, 0x12, 0x10)`; 0x532 and `enough_jiggies` zero and `cutscene_id()` neither 0x67 nor 0x7A → `send_message(self, CLOSE, 0)` | – | the branches; `None` counts as non-zero (the C tests the word) | – |
| C8 | `func_80800438_chjiggytemple` (F8) | – | both arms `door::on_message` with the hook's own registers [D: K&R, one argument written, the message and the argument pass in their registers; the function returns nothing: the reply is the library's] | – | – | **merged**: the descriptor names `door::on_message` |
| C9 | `chjiggytemple_entrypoint_2` (F9) | – | – | – | – | descriptor (update F11, draw F12, on remove F13, message F14) |
| C10 | `func_8080047C_chjiggytemple` (F10) | local loop handle | `update_loop_sound(actor, position, on, loop A)`; handle := `update_source(handle, position, on, loop B, 0)` | – | – | – |
| C11 | `func_808004D8_chjiggytemple` (F11, update) | local | H1 (blend); the emitter as F34 without its condition: none → `add_emitter(50)`, `keep_when_finished`, `run_particle_script(emitter, position, position + offset row, 1.0, script)`; then every frame `spawn_particles(emitter, 4)`. `cutscene_runs(0x67)` → shake: none → `start_shake(axis 0, 0, 1)`; `set_shake_amplitude(10)`. State 1: only while 0x67 runs: `request_constant(0, 0.75, 0.5)` (rumble) and C10. State 2: fade := `curve_lookup::evaluate(blend, row, 4)`; blend done → `main_release_pod`, `play_opening_cutscene(opened_worlds() − 1, false)`; C10 | – | states 1, 2, other | – |
| C12 | `func_80800688_chjiggytemple` (F12, draw) | yaw | rotation y := `current_view_rotation().y`; `set_standard_draw`; fade > 0 → screen flash (`screen_flash::push((i32)(fade × 255), colour)`); `yaw_towards_point(position, camera position)` answers and f := abs(`signed_angle_difference`(it, the view's yaw)) / 25 < 1 → a flash of `(i32)((1 − f) × 100)` (**no** glow factor here, unlike C30) | **Stop**: the two float→int conversions | – | – |
| C13 | `func_80800784_chjiggytemple` (F13, on remove) | local | H2 without the yaw | – | – | – |
| C14 | `func_808007F4_chjiggytemple` (F14, message) | local, state | `ACTIVATED`: neither 0x67 nor 0x7A runs → `mark_for_deletion`; else pod shot 20 / 0x2820. `SHOT_END` → `start_animation(2)`, blend 0, rate 2.0, reply 3. Others 0 | – | each | – |
| C15 | `chjiggybeam_entrypoint_0` (F15) | – | – | – | – | descriptor (update F17, draw F18, first update F16, message F19) |
| C16 | `func_8080000C_chjiggybeam` (F16) | local word 0 | writes 1.0 to local word 0 (**not** the scale; nothing reads it): a small local type | – | – | – |
| C17 | `func_8080001C_chjiggybeam` (F17) | – | nothing | – | – | – |
| C18 | `func_80800024_chjiggybeam` (F18, draw) | – | `current_view_rotation()` (unused), `set_standard_draw` | – | – | – |
| C19 | `func_80800058_chjiggybeam` (F19) | – | reply 0 | – | – | – |
| C20 | `chjiggypost_entrypoint_0` (F20) | – | – | – | – | descriptor (update F23, alternative update the empty `func_80102EC0`, standard draw, first update F21, message F25) |
| C21 | `func_8080000C_chjiggypost` (F21) | – | nothing | – | – | – |
| C22 | `func_80800014_chjiggypost` (F22, say) | – | `start_dialog(marker, text, 0x4E for 0x1515 else 0xF, position, 0x97)`; `start_animation(2)` [`func_80101FDC`; was `play_animation`] | – | – | – |
| C23 | `func_80800068_chjiggypost` (F23, update) | state | `dialog_active` false → `show_counter(0x10E, collected_count(1), 0)`; world := variant − 0x33; world ≥ `opened_worlds` → missing := cost(world) − collected; > 0 → `show_counter(0x106, missing, 0)`. State 1: 0x4E8 clear → C22(0x1512), return; `talk_button_facing(position, 250, 60, 0)` [`_subaddiedialog_entrypoint_5`] non-zero → C22(world < opened: 0x1517; `cheat_active(11)`: 0x155A; cost 1: 0x1513; else 0x1514) | – | world below, at, above the opened count; cost 1 and not | – |
| C24 | `func_808001C4_chjiggypost` (F24, dialog ended) | state | 0x1513/0x1514: 0x35B set → (`collected_count(1)` ≥ cost: transformation 1 → C22(0x1515), else C22(0x152E); not enough → C22(0x1516)); 0x35B clear → `clear_dialog_choice`, `set_dialog_camera(0x64, 0)`, `start_animation(1)`. 0x1512 → set 0x4E8, `start_animation(1)`. Every other text → `start_animation(1)`. Then 0x1515 with answer 1 → `warp_to(0x151, 4)` | – | each text, answer 0/1 | – |
| C25 | `func_808002DC_chjiggypost` (F25, message) | – | `DIALOG_ENDED` → C24 (falls into `ACTIVATED`'s break); `DIALOG_CHOICE` → the world's cost; `DIALOG_AIM_YOURSELF` → `set_shot_scaled(PostData.framing, scale)`; else 0 | – | – | – |
| C26 | `chmasterjiggy_entrypoint_1` (F26) | – | – | – | – | descriptor (update F29, alternative update the empty `func_80102EC0`, draw F30, on remove F31, first update F27, message F33) |
| C27 | `func_8080095C_chmasterjiggy` (F27) | scale | scale := 1 | – | – | – |
| C28 | `func_8080096C_chmasterjiggy` (F28) | local | loop A (`update_loop_sound`) on while glow > 0 **and** the latch; `set_loop_volume((i32) lerp(glow, 5000, 13000))` [`func_800F1214`]; loop B (`update_source`, handle byte) on while glow > 0 alone | **Stop**: the volume's conversion (O9) | – | – |
| C29 | `func_80800A40_chmasterjiggy` (F29, update) | local, state | H1; F34(Glow); F36; F37; F28; by state: 2 delay −= dt, ≤ 0 → F32(3); 3 glow := curve, done → F32(4); 4 glow := curve, the constant rumble `request_constant`, done → `master_jiggywiggy::say(actor, Line(6))`; 5 fade := curve, done → `main_release_pod`, `play_opening_cutscene(opened − 1, true)`; 6 fade := curve, glow := fade | – | states 1..7 | – |
| C30 | `func_80800C08_chmasterjiggy` (F30, draw) | yaw, alpha (+0x9B) | yaw := `current_view_rotation().y`; alpha := `(u32)(glow × 255)`; latch → `set_standard_draw`; fade > 0 → the screen flash; glow > 0 and latch → C12's camera-angle flash × glow | **Stop**: the three conversions | – | – |
| C31 | `func_80800DDC_chmasterjiggy` (F31, on remove) | local, target_yaw | H2; target_yaw := 0 | – | – | – |
| C32 | `func_80800E58_chmasterjiggy` (F32, set state) | state, local, latch | `start_animation`; blend 0; state > 0: rate := 1/d for the state's duration d > 0, else 0; 2: pod shot 9 / 0x6030, latch off, delay 7.5; 3: latch off, `schedule_curve(channel 0, the glow curve's 7 points, duration, 2.0)` [`func_800189A8`], target_yaw 0; 4: latch on, `start_track(0x1C)`; 5: latch on; 6: pod shot 0x17 / 0x2030, latch on, `schedule_curve(channel 0, the closing curve's 2 points, duration, 2.0)`, `fade_track(0x1C, 0, 0x1BC)`; 7: latch off, `send_to_actor_id(0x1E1, DIALOG_CLOSED, 0)`, `mark_for_deletion`, `stop_loop_sound`, `stop_track(0x1C)` | – | states 2..7, other | – |
| C33 | `func_80801030_chmasterjiggy` (F33, message) | – | `ACTIVATED` → F32(state 1 ? 2 : 6); `DIALOG_ENDED` → F32(5); `SHOT_END` 0x17 → `main_release_pod`, F32(7), reply 4; other shots 3; others 0; else 1 | – | – | – |
| C34 | `func_808010E4_chmasterjiggy` (F34, shared) | local emitter | glow > 0 and the latch (the ritual's copy: always): none → point := position + the offset row; `add_emitter(0x32)`; `keep_when_finished` [`func_800B5534`]; `run_particle_script(emitter, position, point, 1.0, script)`; then `spawn_particles(emitter, 4)`, inside the condition | – | – | – |
| C35 | `chmasterjiggy_entrypoint_2` (F35) | – | the vertex-colour callback: per vertex each of red, green, blue := the **source** vertex's red + glow × (255 − its own source channel), written to the destination; alpha is not written [D: red is the base of all three]; `u32` conversions | – | – | **merged** into F36 as `MeshKernel::BrightenFromRed(glow)` (Q-5d4-3; PC-5d4-1) |
| C36 | `func_80801448_chmasterjiggy` (F36) | – | `run_mesh_kernel(map_layer_mesh_groups(0), 1, MeshKernel::BrightenFromRed(glow))` | – | – | the kernel's value |
| C37 | `func_80801488_chmasterjiggy` (F37) | local shake | glow > 0: none → `start_shake(axis 0, 0, 1)`; `set_shake_amplitude(shake, glow × 10)`; glow 0 and a shake → `stop_shake`, none | – | – | – |
| H1 | – (the blend step both updates repeat) | local | blend < 1 → += dt × rate, clamp at 1 → "done" | – | – | helper (O7: same order) |
| H2 | – (both on-removes) | local | emitter → `remove` [`func_800B5450`]; shake → `stop_shake`; loop → `stop_loop_sound`, `stop_source` | – | – | helper |

Exceptions: O9 at C12, C30 (the conversions: a NaN or out-of-range glow
stops, §6). None of O6, O7.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| local block of 0x4B1 and 0x4B2 | game state | T1 `OpenEffectLocal` (R-local; both kinds) |
| lifecycle 20 | game state | `kind_latch` (glow on / drawn) |
| alpha +0x9B, target_yaw | game state | stage F's fields |
| curves, durations, emitter offset and script, loops, colours (two copies, one per overlay) | ROM | T2 `OpenEffectData` twice in `Content::environments` |
| disciple's approach row; post framing | ROM | `DiscipleData`, `PostData` |

## 4. Types (ids T)

Declarations: `workers/p5/g5d4/src/environments/isle_o_hags.rs`.

- **T1 `OpenEffectLocal`** { glow, fade, blend: f32; loop_handle:
  `LoopHandle`; unused_25: [u8; 3]; blend_rate: f32; emitter:
  `Option<EmitterRef>` (O4: 0 none); shake: `Option<ShakeRef>` (the C
  keeps handle + 1); delay: f32 }.
- **T2 `OpenEffectData`** (the rows); **T3** `state::{IDLE 1, WAITING 2,
  RISING 3, SHINING 4, OPENING 5, CLOSING 6, ENDED 7}` (glow); the
  ritual's states 1 and 2 as numbers of its own `state` module.
- `Copy_ { Glow, Ritual }`: the differences of F34 (R-param).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1–F5 | disciple's five | `disciple::{disciple_info, talk_on_approach, update, on_remove, on_message}` | ported | C1–C5 |
| F6, F7 | `chjiggytemple_entrypoint_1`, `func_80800320_chjiggytemple` | `door::{door_info, first_update}` | ported | C6, C7 |
| F8 | `func_80800438_chjiggytemple` | – | merged into `door::on_message` | C8 |
| F9–F14 | ritual's six | `opening_ritual::{ritual_info, update_loops, update, draw, on_remove, on_message}` | ported | C9–C14 |
| F15–F19 | beam's five | `beam::{beam_info, first_update, update, draw, on_message}` | ported | C15–C19 |
| F20–F25 | post's six | `post::{post_info, first_update, say, update, dialog_ended, on_message}` | ported | C20–C25 |
| F26–F33 | glow's | `jiggywiggy_world_open_effect::{world_open_effect_info, first_update, update_loops, update, draw, on_remove, set_state, on_message}` | ported | C26–C33 |
| F34 | `func_808010E4_chmasterjiggy` | `ensure_emitter(world, actor, Copy_)` (pub, the ritual's copy is inline in its update) | ported (shared) | C34 |
| F35 | `chmasterjiggy_entrypoint_2` | – | merged into F36 (Q-5d4-3) | C35 |
| F36, F37 | `func_80801448_chmasterjiggy`, `func_80801488_chmasterjiggy` | `brighten_mesh`, `update_shake` | ported | C36, C37 |
| H1, H2 | – | `step_blend`, `release_effects` | helpers | – |

All fixed except the helper names (preferred).

## 6. The cut

Six modules (K2). The glow's module holds the shared type and helpers;
the ritual calls them (content to content, R-reach). The ritual's
update copies the emitter block (always on): F34 with `Copy_::Ritual`.
The temple door is an N-1 member with its own first update only.

## 7. Idioms

- K5 in every hook; the glow's update re-reads the actor after `say`
  (5c-5's module may start a dialog) and after F32(7) (deleted: no
  further access).
- Conversions: `(i32)`/`(u32)` of floats through `truncate_to_i32` with
  the stop of §2.

## 8. Names (ids N)

N1 flags 0x532 (`TEMPLE_ENTERED`, p), 0x4E8, 0x35B; N2 texts 0x1505–0x1517,
0x152E, 0x155A, 0x1512; N3 actors 0x1E1 (Master Jiggywiggy), 0x1E6, 0x1E7,
0x4AF, 0x4B1, 0x4B2, 0x4B3; N4 cutscenes 0x67, 0x7A; track 0x1C; HUD items
0x10E, 0x106 (as 5c-5).

## 9. For the specification and the adapter

- The glow's and the ritual's call order per frame (C11, C29) and the
  kernel's value (C36).
- The adapter compares `OpenEffectLocal`'s bytes 0x25..0x27 only if the
  original writes them (it does not: O10 not needed).

## 10. Considered and rejected

- 5c-5's `dialog_shot` for the disciple and the post: they have no
  phase; `set_shot_scaled` / `set_shot_position` directly (as 5c-5's
  `DIALOG_AIM_YOURSELF` rows).
- One module for glow and ritual: the mapping gives them two targets.

## 11. Open questions

- **Q-5d4-1** (5a-1, N-1; [D]): the temple door's message hook
  (`80800438`) calls `door::on_message` in both arms with its own
  registers and returns nothing, so the reply is the library's. Planned
  merged: the descriptor names `door::on_message` directly (no hook of
  its own). Needs 5a-1's agreement that `door::on_message` is usable as
  a descriptor hook unchanged; the porter checks the assembly (no
  register is changed before the jump).
  **Answered (2026-12-12, P1-23):** as planned: the descriptor names
  `door::on_message` directly, 5a-1 agreeing (its `door.md` §11), if the
  assembly shows no register change before the jump.
- **Q-5d4-7** (coordinator; demand R-up): this group needs services no
  wave-4 plan names yet, declared provisionally in
  `workers/p5/g5d4/src/standin_5d4.rs`: the particle emitter calls
  beyond 5c-4's (`set_floor_height`, `set_sphere_radius_range`,
  `set_flags`), the sound sources (`start_source`, `move_source`,
  `set_source_volume`, `set_source_pitch`, `finish_source`), the mesh
  offset and fade (`hold_mesh_offset` F192, `set_mesh_fade` F193 by
  4b-4's ids), the map lights (`new_light`, `light_position`,
  `set_light_color`, `light_color_or_black`, `set_light_radii`,
  `light_layer`) and the `MiscWorld` items (`frame_parity`,
  `rumble_burst`, `rumble_fading`, `screen_fade`, `set_track_volume`,
  `nearest_static_prop`, `zone_group_at`, …). Recommendation: the
  owners' names win at port time; the porter renames.
  **Answered (2026-12-12, P4-04):** as recommended: the coordinator
  names the owner of each stand-in service; the owner's name wins at
  port time (work item W-20).
- **Q-5d4-3** (4d L6 / bt_render, joins Q-5b4-7): the three vertex
  callbacks of the group (`chmasterjiggy_entrypoint_2`,
  `chkingjinjobits_entrypoint_1`, `chdippy_entrypoint_3`) as
  `LeafKernel` variants with the owner's values read before the call:
  `BrightenFromRed { glow }`, `FadeOutsideRadius { centre, radius }`,
  `OffsetField { amount: i16 }` (5b-4's variant, was `OffsetY`; P4-08)
  (= Q-5b4-7 (a)). Alternative: 4d L6's
  `MeshVisitor` (the kernel reads the owner through the world).
  Recommendation: the variants (nothing runs between the read and the
  callback in the original).
  **Answered (2026-12-12, P1-21):** as planned: `LeafKernel` variants
  (G3: only values read before the call); the dippy pool's is 5b-4's
  `OffsetField` (P4-08). Wave-4 change: work item W-4.

- **PC-5d4-1** (plan check 5d-4): the form of the two kernels as core
  `MeshKernel` variants (C35; `isle_o_hags.md` C25): see `PC_5d-4.md` §6.
  **Answered (provisional, D-W5-103, 2026-12-23):** `MeshKernel::BrightenFromRed(f32)`
  here (the value is the glow, read by `brighten_mesh`, which carries the
  callback's alias) and `FadeOutsideRadius { centre: Vec3, radius: f32 }`
  in `isle_o_hags.md`; each unit adds its own. Local hunk on main, made by
  this unit: `crates/bt-game-core/src/world/mesh_fx.rs` (the variant, its
  kernel function and tests).

## 12. Checks

`cargo check` of `workers/p5/g5d4` clean. Not checked: the assembly of
C8's K&R pass-through (the coordinator's case check).

## Group report (5d-4)

**Done.** All 167 functions of the group's 18 TUs (about 4,825 C lines)
are planned in six units; the declarations compiled.

### Units

| Plan | Functions | Ported | Merged | Split | Deferred | Dropped | O6 / O7 | Open questions |
|---|---|---|---|---|---|---|---|---|
| `5d-4/jiggywiggy_temple.md` | 37 | 35 | 2 (C8 → `door::on_message`; C35 → kernel) | 0 | 0 | 0 | none (O9 at C12, C30) | Q-5d4-1, -3, -7 |
| `5d-4/isle_o_hags.md` | 25 | 24 | 1 (C25 → kernel) | 0 | 0 | 0 | none | Q-5d4-2 |
| `5d-4/crushing_shed.md` | 36 | 36 | 0 | 0 (F27 cut by state into helpers) | 0 | 0 | none (O9 at C4) | Q-5d4-4, -6 |
| `5d-4/mine_lights.md` | 12 | 12 | 0 | 0 | 0 | 0 | none (O9 at C3) | Q-5d4-5 |
| `5d-4/terry_eggs.md` | 27 | 27 | 0 | 0 | 0 | 0 | none (O9 at C7) | – |
| `5d-4/terrydactyland.md` | 30 | 29 | 1 (C11 → kernel) | 0 | 0 | 0 | none (O9 at C8, C16, C18, C26) | Q-5d4-8, -9 |

Declarations: `workers/p5/g5d4/src/environments/{mod, isle_o_hags,
glitter_gulch_mine, terrydactyland}.rs` with the stand-ins in
`src/standin_5d4.rs`; `cargo check` clean. Not checked: the assembly
behind the [D] rows (C8 here, C17 of `isle_o_hags.md`, C30 of
`crushing_shed.md`, C6/C15 of `terrydactyland.md`); F27 of the crushing
shed and the wigwam's arms 5..9 are planned by arm, not row by row.

### Documents read

In full: the three briefs; the 18 TUs (the shared `ch/dippy.c`,
`ch/lakemonster.c`, `ch/masterjiggy.c` whole); 5c-4 `dippy.md`, 5c-5
`master_jiggywiggy.md`, 5a-2 `switch.md`, `switch_sets.md`, 5a-1
`door.md`, `arch_grill.md`. The parts naming this group: 5a-5
`glowbo.md`, 5b-3 `chompa.md`, `anemone.md`, 5c-4 `chuffy.md`, 5c-5
`jolly_roger.md`. 5-0 `INTERFACE.md` K1–K6, N-1 to N-3, T5, T6, T9,
T25, T26 and §5.2; the wave-4 plans cited in §0.2 by their F lists.

### Shared types and the interface plan

- Uses T9 `MumboPad` (crusher boulder, wigwam: `spell_target`), T25
  `Actor::timer`, T26 `word_of`, N-1 (temple door), N-2 (the light
  switch, the HFP bridge switch, the lake switch as own hooks), 5a-5's
  `queue_glowbo_reward`, 4d L5's `MagicEffect` and `fire`.
- New content state under `Content::environments`: the wigwam's ghost
  ring (Q-5d4-8). Two copies of `OpenEffectData` (glow and ritual).
- Against the interface plan: Q-5d4-2 (N-3's F23 order does not fit the
  slab-type switches), Q-5d4-8 (K6 state for `.bss`).

### Answers to other groups

- **Q-5c4-6**: agreed as 5c-4 planned (`terrydactyland.md` §0).
- **`ch/lakemonster.c`**: 5b-3's split holds; no shared function or
  state, only the data section (`terrydactyland.md` §0).
- **`ch/masterjiggy.c`**: consistent with 5c-5; the glow calls `say`
  with its own actor (the C passes the glow) and sends `DIALOG_CLOSED`
  (0x31, provisional per Q-5c5-4) to 0x1E1 (§0.3).
- **Tannoy**: none of the group's TUs calls `_chmrtannoy_entrypoint_0`;
  nothing depends on 5d-1.

### Open questions (all; all answered 2026-12-12, each unit's §11)

Q-5d4-1 temple door hook = `door::on_message` (5a-1); Q-5d4-2 slab-type
switches vs `on_message_linked` (5a-2); Q-5d4-3 vertex callbacks as
`LeafKernel` variants (4d L6, joins Q-5b4-7); Q-5d4-4 unnamed actor bits
(stage F); Q-5d4-5 raw state-number writes (stage F, joins Q-5c4-3);
Q-5d4-6 boulder loop handle's junk bytes (adapter); Q-5d4-7 demand names
(coordinator); Q-5d4-8 wigwam ghost ring as content state (5-0 K6);
Q-5d4-9 new message names (stage F).

### Not done

Nothing of the scope. The assembly checks above are left to the porter
and the coordinator's case check.
