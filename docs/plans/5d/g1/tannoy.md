# Plan: world::environments::grunty_industries::tannoy (from ch/mrtannoy.c, decomp FORK)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-1 (2026-12-22):** U1 is **done**: `announce` and
> `TannoyWorld` are on main (pre-step PS-2, D-W5-20); no unit work is left
> here but the group's sections. §0.2's words brought to main's names; new
> §0.4: every callee of the group with main's item and its reach. The
> plan check's questions are answered in §11 (D-W5-101). Record:
> `claude-workspace/wave5/coord/plancheck/PC_5d-1.md`.

> **Progress note (group 5d-1).** Cut: U1 `tannoy` (this plan, with the
> group's shared sections §0), U2 `electromagnet`, U3 `wall_crushers` (+
> `conveyor_belt`), U4 `quality_control` (+ `quality_control_sparks`), U5
> `lamps` (+ `fans`, `smoke`), U6 `toxic_pools` (+ `trash_compactor`), U7
> `cloud_cuckooland` (`lake`, `rainbow`; the jelly castle is 5a-2's).
> Read in full: all 15 TUs of the group (166 functions); the mapping
> entries; the planner brief, the common and the group brief; 5-0 (§3 to
> §8, the answers); 5a-1 `door.md`, `lobby_door.md`; 5a-2 `switch.md`,
> `switch_sets.md`, `mumbo_pad.md` (the parts named); 5d-4
> `isle_o_hags.md` (Q-5d4-2, Q-5d4-3); 5c-10 `twinkly_packing.md` (Q-5c10-13);
> 4d L5 `mumbo_magic.md` (the table, §1, §7); the documents of the brief's
> §3. Done (2026-12-12): U1 to U7, plans and declarations;
> `cargo check` of `workers/p5/g5d1` clean; the group report (§13).
> Nothing left in scope.
> Answers applied (2026-12-12): Q-5d1-1 to Q-5d1-5 (P1-07, P1-03,
> P1-16, P2-16, P1-10), P1-01/P1-02 (the message names), P1-17 (the L1
> demands), P1-21 with P4-08 (`OffsetField`, `ScaleAlpha`), P4-04 (the
> stand-ins' owners), P1-24; `cargo check` of `g5d1`: see
> `wave5/APPLY_A.md`. Open: none.

## 0. The group's shared sections

### 0.1 The cut into units (preferred)

| Unit | Plan | Modules | TUs | Functions | Lines of C |
|---|---|---|---|---:|---:|
| U1 (landed, PS-2) | `tannoy.md` | `grunty_industries::tannoy` | `mrtannoy.c` | 1 | 11 |
| U2 | `electromagnet.md` | `grunty_industries::electromagnet` | `factory/magnet.c` | 30 | 1,158 |
| U3 | `wall_crushers.md` | `grunty_industries::wall_crushers`, `::conveyor_belt` | `factory/empspell.c`, `factory/trashbelt.c` | 22 | 1,090 |
| U4 | `quality_control.md` | `grunty_industries::quality_control`, `::quality_control_sparks` | `toxicroombits.c`, `toxicroomprops.c`, `factory/sparkroom.c` | 39 | 1,273 |
| U5 | `lamps.md` | `grunty_industries::lamps`, `::fans`, `::smoke` | `factory/light.c`, `factory/prop.c`, `factory/smoke.c` | 26 | 808 |
| U6 | `toxic_pools.md` | `grunty_industries::toxic_pools`, `::trash_compactor` | `factory/toxicpools.c`, `trashcompactor.c` | 25 | 773 |
| U7 | `cloud_cuckooland.md` | `cloud_cuckooland::lake`, `::rainbow` | `fantasy/lakebits.c`, `rainbow.c` | 21 | 752 |
| – | (5a-2 `small_triggers.md` F22, F23) | `interactables::crash_mat` (N-6, Q-5-8) | `jellycastle.c` | 2 | 52 |

Why: U3 holds both belts (the vertex-instance set they share, F-B1);
U4 is one room (flags 0x1BD, 0xA04, 0x1BC, cutscene 0x41); U5 the
room-less machinery; U6 the two GI rooms with a switch of the library
and a door; U7 the other world. The tannoy is its own module (5-0 §5.2).

### 0.2 Conventions of all units (fixed unless marked)

- **Kinds** as 5-0 K1 to K7: `kind!` entries per getter (`<kind>_entry`,
  `<kind>_info`), hooks generic over one narrow `<Family>Services`-based world per
  module (rule 19), R-reach (K4, rule 19a: §0.4): the kit and the framework direct, spawns through
  `FrameworkWorld`, other core modules through their service traits.
  Hooks follow K5 (read into locals, call, write back in a short borrow;
  look the actor up again after a send, a spawn, a delete).
- **State numbers** are `AnimationIndex` constants in a `<kind>_state`
  module per kind [O2]; a `match` over them ends in an arm that does
  nothing, as the C's `switch` without `default`.
- **Integers kept in float fields** (Q-5-4, T26): the electromagnet's
  and the spark room's loop handles in the top byte of `target_yaw` or
  `target_pitch` are read and written through `word_of` /
  `float_of_word` with a byte view per kind (`loop_handle_in_target_yaw`),
  never as a float.
- **Neutral views** (main's names, `framework::flags`): lifecycle bit 20
  `kind_latch`, bit 19 `kind_latch_2`, bit 16 `visible`; +0x6C bits 8..0
  `kind_value`; behaviour bits 15..7 `placement_value` (the variant),
  bit 30 `talk_latched`; +0x7C bit 12 `drawn_this_frame`; +0x78
  bits 31..24 the environment zone (4a N21). Both
  former L1 demands are on main: +0x79 bits 7..4 (the belt's spawn
  countdown, U4) is `PresentationFlags::kind_index` (was
  `presentation_nibble`, D-W5-8/-9), activity +0x7C bit 15 (the lamp's
  set-up latch, U5) is `ActivityFlags::activated` (was `activity_bit_15`;
  D-W5-101).
- **Messages** (P1-01, P1-03): the owners' names (5d-4 §0.2, 5a-2);
  0x0E is the global `POD_NODE_REACHED` (was `SHOT_STEP`), 0x49 4a
  group 2's `MAP_LOADED` (P1-02; was `CUTSCENE_STEP`), 0x9F
  `PARTY_DEFEATED` (was `SHOT_CANCELLED`: its sender is the player's
  death, `ba/sudie.c`, the same sender), 0x2A `RESOURCES_RELEASED` as
  is, 0x07 5a-2's `switch::messages::SWITCH_PRESSED`; this group's
  module constants (rule 2, this group the defining plan):
  `grunty_industries::messages::{SET_POWER (0x0A), PRODUCT_RESULT
  (0x34)}` (0x4F is the catalogue's `Message::DISMISS`, D-W5-101),
  `cloud_cuckooland::messages::
  START_DRAINING` (0x36) and the lake's own 0x0C
  `lake::messages::POD_SHOT_STEP` (P) (not 5a-2's `DEFER_QUERY`).
- **Timer expiry hooks** (APPLY_DECISIONS #15): `FACTORY_MAGNET` (6) and
  `FACTORY_EMP_SPELL` (7), declared in U2 and U3; the hooks take only
  `world` (5a-1's `waterfall_timer_expired`).
- **The Mumbo effect** (4d L5, R-object): the kind keeps `MagicEffect` in
  data block 0 (`KindBlock`), takes it out per call and stores it back;
  `create_magic_effect` / `free_magic_effect` work on the block (U2, U3).
- **Vertex kernels** (`_glid_entrypoint_0` with an overlay callback) are
  core `MeshKernel` variants run by `ModelRenderWorld::run_mesh_kernel`
  (D-W5-27, D-W5-101), joining 5d-4's Q-5d4-3: `ScaleAlpha(f32)` (U5
  lamp; the same variant as 5d-2's, D-W5-100), `SetAlpha(u8)` (U5 fan;
  shared with 5a-4's `chlinkpipefan`), `YellowAtHeight(i32)` (U7 lake),
  `FadeAlphaAlongX(f32, f32)` (U7 rainbow); the callers compute the
  values, the aliases stay on those functions, the first unit to land
  adds a shared variant (D-W5-78). U6's valve uses 5b-4's `MeshKernel::AddPositionY(i16)`
  (D-W5-72; was `OffsetField`, P4-08). As planned (P1-21: callbacks that need
  only values read before the call). P4-08 is settled: the
  fan's callback and 5a-4's fan blade callback are the one `SetAlpha`.
- **ROM content** (R-1.10): every particle script, sound script, point
  and colour of initialised data is a field of the module's
  `<Module>Data` (K6); overlay data the code writes is content state
  (U3's bolt points, U4's flash centre).

### 0.3 Shared items

- F1 `tannoy::announce` (this plan), called by U2, U3, U4, U6 and by
  5a-1, 5a-2, 5a-4, 5b-2, 5c-9, 5c-10.
- F-B1 `conveyor_belt::BeltSegments<const N>` (U3), used by U3 twice.
- `TimerExpiry` constants (U2, U3); messages (§0.2, P1-03).

### 0.4 Main's names (plan check 5d-1, 2026-12-22)

Every callee of the group's fourteen open TUs, by its original, with the
item on main (`167f00aa`) that carries its alias. Where a row of a unit
says another word, this table wins. **Reach** (rule 19a): **D** called
directly (bound inside `ActorWorld`, a `Framework` or record method,
`bt_core`); **L** a library called directly, its narrow services trait a
supertrait of the unit's services trait; **S** a method of the unit's
narrow `<Family>Services` trait with the main item's name and signature
less the world (where an existing trait has the callee, that trait's exact
name, given in the table). `bt_render` and `bt_audio` items are always
reached through a world or services method, never directly.

| Subject | Originals | Main item | Reach |
|---|---|---|---|
| the chime (was the plans' tannoy) | `_chmrtannoy_entrypoint_0` | content `grunty_industries::tannoy::announce(world)` | L `TannoyWorld` |
| dialogs (were `say`) | `_subaddiedialog_entrypoint_11`; `func_800C0534`; `func_800C05B8` | `kit::talk::start_dialog(world, owner, dialog, options, camera_target, argument)`; the two timer hooks: `subsystems::dialog::start_dialog(world, DialogId, options, Option<&Vec3>, owner, …)` (U3 C6), `start_dialog_without_choice(world, dialog, options, Option<&Vec3>, owner, …)` (U2 C11) | S |
| Mumbo's effect | `_sumumbofx_entrypoint_0` … `_9`, `_14` … `_18`, `_20`, `_24` … `_28` | `effects::mumbo_magic::effect`: `create_magic_effect(world, actor, block, count, sprite: i16)`, `free_magic_effect(world, actor, block)`, `with_magic_effect` (the take-out form), `reset_magic_effect`, `fade_in_magic_effect`, `update_magic_effect`, `update_magic_column`, `update_magic_sphere`, `draw_magic_effect`, `apply_magic_tint`; `MagicEffect::{randomise, fill, progress, begin_steady, begin_fade_in, begin_fade_out, begin_held, set_duration, set_scale, set_tint(TintStrength, &IntRgb), is_finished, fade_with_distance}` | L `MagicServices`; methods D |
| the pad's sprite | `_chmumbopad_entrypoint_0` | content `interactables::mumbo_pad::MumboPadWorld::spell_target(&self, MumboPad) -> i16`; ids and message `mumbo_pad::{MUMBO_PAD, messages::MUMBO_PAD_FREE}` | L `MumboPadWorld` |
| the glowbo reward (was `queue_glowbo_reward`) | `_chglowbo_entrypoint_6` | content `collectibles::glowbo::queue_reward(world)` | L `GlowboServices` |
| the crushers | 5a-2 | content `interactables::wall_crusher::{WALL_CRUSHER, crusher_blend, set_crusher_blend, set_crusher_state, messages::{CAUGHT 0xB9, RELEASED 0xBA}}` (the rows' `CRUSHER_CAUGHT`, `CRUSHER_RELEASED`); the timer is the public `Actor::timer` | D |
| switch library | `_chswitch_entrypoint_6` … `_10`, `_13`, `_14` | content `interactables::switch::{update, bind_flag, set_pressers, deactivate_when_pressed, on_message, update_timed, bind_timed, LinkedSwitch, bind_linked, on_message_linked, messages::SWITCH_PRESSED}` | L `SwitchWorld` |
| door library | `_chdoormake_entrypoint_3`, `_6`, `_8`, `_9`, `_12` | content `interactables::door::{make_sliding(actor, yaw, pitch, distance, DoorOptions, Option<GameFlag>) -> DoorStart, set_open_delay, use_sound_preset, set_event(…, shot, shot_options: u16), set_event_cutscene}` | L `DoorWorld` |
| the exploder | `_chskeletonexplode_entrypoint_3`, `_4`, `_7`; `func_80101080` | `effects::exploder::skeleton::{set_skeleton_section, set_skeleton_sound_set, explode_skeleton_at}`; `MessageReplies::pointer` | L `ExploderServices`; D |
| the electric zap | `_chelectricfence_entrypoint_1` | `effects::electric_sparks::electric_zap(world, actor, &Vec3)` | L `ElectricSparkServices` |
| bubbles | `_fxairbub_entrypoint_1` | `effects::water::air_bubbles::spawn_air_bubbles(position, half_size, ceiling, scale) -> EmitterId` | L `WaterServices` |
| the gas | – | `actors::hazards::gas_fog::FogLocal` (`timer` is local word 7), `FogLocal::{of, store}` | D |
| finds | `_subaddiefind_entrypoint_2`, `_3`, `_4` | `kit::find::{first_of_id, next_of_id, actors_of_id(id, limit)}` | D |
| props | `_gccubesearch_entrypoint_9`, `_gspropctrl_entrypoint_8`, `_11` | `prop_search::props_with_id(id, &mut found, max)` S; `NodeProp::radius`, `vec3::short_to_float` D | S / D |
| paths (was `spline_at`, `SplineRef`) | `_glsplinefind_entrypoint_3`, `func_800D7520`, `func_800C7A68` | `subsystems::paths::find::find_path_at_point(&Vec3) -> PathId`, `paths::registry::path(…, PathId)`, `spline_path::position` | S (the vectors D) |
| pod and shots | `_capod_entrypoint_13`, `_14`, `_19` | `camera::pod::{main_enter_pod_with_node_camera(track, target, node, PodFlags), main_release_pod(keep_view), main_set_node_camera_look_point}` | S |
| cutscenes | `_glcutDll_entrypoint_6`, `_17`, `_19`, `_20`, `func_800DB9B0` | `cutscene::director::{start_cutscene(MapId, i32), end_cutscene, cutscene_runs, ending_cutscene_runs}`, `cutscene::in_cutscene` | S |
| flags and counter | `func_800DA298`, `func_800DA3B8`, `func_800DA524`, `func_800DA544`, `func_800DA564`, `func_800DA7A8` | `ProgressWorld::{progress_flag, store_progress_flag, clear_progress_flag, set_progress_flag}`, `GameFlags::{counter, set_counter}` | S |
| timers | `func_800CE88C`, `func_800CE8D8`, `func_800CE928`, `func_800CEA84`, `func_800CEAA8` | `subsystems::timers::{enable_timer, start_timer, set_timer_expiry(TimerSlot, Option<TimerExpiryCall>), timer_display, timer_running}` | S |
| time and chance | `func_800D8FF8`, `func_800D9078`, `func_800D90A4`, `func_800D90F8`, `func_800D9154`, `func_800D91B8`, `func_800D91EC`, `func_8001210C`, `func_800DC090`, `func_800DC0C0`, `func_800DC128`, `func_800DC178` | `FrameTime::{delta, step_timer, step_timer_or_expire, count_down_to_limit, count_down_repeating, count_up, count_up_to_limit}`, `FrameCounter::masked`, `Rng::{next_u32, next_unit, next_int_in, next_float_in}` | S |
| arithmetic | `func_800F10B4`, `func_800F12D4`, `func_800F1214`, `func_800F13C4`, `func_800F15F8`, `func_800F0D50`, `mlAbsF`, `func_800136E4`, `func_800138D0`, `func_80013970`, `func_800F1828`, `func_800F18FC`, `func_800F1DF4`, `func_800F1E6C`, `func_800EFE50`, `func_800EFED0`, `func_800F2E60`, `func_800F3214`, `func_800EE…`, `func_800EF…` | `scalar::{remap_clamped, remap_cosine_eased, lerp(t, min, max), fmod, approach, clamp_f32, abs_f32}`, `trig::{normalize_degrees, cos_degrees, sin_degrees}`, `angle::{pitch_between_points, pitch_and_yaw_between_points, yaw_between_points, yaw_towards_point}`, `geometry::{lerp, is_point_in_box}`, `color::{copy_int_rgb, lerp_int_rgb}`, `vec3::*` | D |
| the main player | `func_8008FCC8`, `func_8008FDC4`, `func_8008FE68`, `func_80090150`, `func_80090178`, `func_80090248`, `func_800904C8`, `func_80090658`, `func_80090708`, `func_80090794`, `func_800907C0` | `player::api::main_player::{main_player_attack_on, main_player_floor_flags, player_position, main_player_noticeable, main_player_has_transformation_in(TransformationMask), main_player_stable, main_player_send_interrupt, set_input_frozen, set_main_player_control_lock, main_player_next_position, main_player_move_to}` | S |
| a player | `func_800F48BC`, `func_800F4D74`, `func_800F4EC8`, `func_800F54E4`, `func_800F5578`, `func_800F55FC`, `func_800F5628`, `func_800F581C`, `func_800F5A00`, `func_800F5A2C`, `func_800F5C94`, `func_800F5D18`, `func_800F6438`, `func_800F6478`, `func_800F64A4`, `func_800F6A38`, `func_800F6C5C`, `func_800F796C`, `func_800F7D90`, `func_800F82D4`, `func_800F8300`, `func_800F8418`, `func_800F9C38`, `func_800CF2D4` | `actions::{advance_by_velocity, push_out_of_centred_box, push_out_of_cylinder(centre, top, bottom, radius)}`, `main_player`, `vitals::health`, `PlayerCollision::{floor_flags, floor_height}`, `queries::floor_contact`, `position`, `anchor_position(AnchorId)`, `movement_class`, `medium_class`, `is_present`, `is_noticeable`, `has_transformation_in`, `swimming_at_surface`, `is_stable`, `requests::{hit(kind, side), send_interrupt_at_with_word}`, `set_control_lock`, `set_control_lock_at`, `move_to`, `Party::request_rejoin` (was `hold_for_cutscene`), `vitals::air::enter_water(WaterType)` (was `release_dialog_hold`) | S |
| rumble | `func_80018820`; `func_800187B4` | the constant form `start_rumble(channel, intensity, duration)` (the services name of `wall_crusher.rs`, `breakables.rs`); the ramp `request(channel, start, end, duration)` of `bt_input` (the rows' `request`) | S |
| messages, spawns, deletion | `func_8010114C`, `func_80101180`, `func_80108474`, `func_80108528`, `func_801084B0`, `func_80108944`, `func_80108B04`, `func_800FFA88`, `func_800FFAB0`, `func_80106790`, `func_80109F08` | `send_to_marker`, `send_to_actor_id`, `spawn::{spawn_at_point, spawn_at_actor, copy_lighting_options, defer_message}`, `Framework::{mark_marker_for_deletion, mark_for_deletion}`, `Actors::of_marker`, `LifecycleFlags::ignore_hit_sources` | D; `defer_message`, `copy_lighting_options` S |
| body, model, animation | `func_80101FDC`, `func_80103014`, `func_80103110`, `func_80103140`, `func_8010347C`, `func_801039E4`, `func_80103EAC`, `func_80103EF4`, `func_80104004`, `func_80105010`, `_subaddieDll_entrypoint_0`, `_4`, `func_80100074` | `playback::start_animation`, `body::sync_marker_rotation`, `metrics::{prepare_model_override, scaled_model_radius, scaled_model_height, scaled_model_bounds}`, `model::{set_model, model_of}`, `floor::probe_floor_ahead`, `kit::util::leave_cube_grid` (S); `ActorBody::set_active`, `kit::util::reset_activity_radius(everywhere)`, `Actor::resize_local_data` (D) | S / D |
| markers | `func_8010A570`, `func_8010A624`, `func_8010A63C`, `func_8010A800` | `markers::{set_collidable(actor, on), clear_prop_flag, set_prop_flag, set_draw_layer(framework, actor, DrawLayer)}` (was `set_target_class`) | D |
| draws | `func_801015D0`, `func_80101808`, `func_80101870`, `func_80101970`, `_subaddieskeleton_entrypoint_2`, `_subaddiezone_entrypoint_1` | `model_draw::{standard_pre_draw, draw_with_hook, set_standard_draw, set_draw_distance_of}`, `kit::skeleton::drawn_point`, `kit::zone::environment_zone_flag` | S |
| the model draw's settings | `func_800DE498`, `func_800DF47C`, `func_800DF500`, `func_800DF5D8`, `func_800DF720`, `func_800DF744`, `func_800DF818`, `func_800DF830`, `func_80100A74`, `func_80100D24`, `func_80100E18`, `func_800D674C` | `ModelRenderWorld::{draw_model, set_pre_draw_hook, set_extra_scale, set_env_colour, set_packed_vertices_of, set_part_selector, set_vertex_block, set_render_mode, instance_buffer, create_vertex_instance, release_vertex_instance}` (the instances were DEMAND); the asset by its id | S |
| the instance's render callbacks | `func_800DF660`; `func_80100AC4` | `set_render_callbacks(callback_set, argument_1, argument_2, env_alpha)` (`bt_render`'s `DrawSettings`; no world trait has it: a services method of `ConveyorBeltServices`, which `WallCrushersServices` has as a supertrait, F-B1); the packed buffer is inside `set_packed_vertices_of` | S |
| sprites | `func_800E2588`, `func_800E2AA4`; `func_800E2594`, `func_800E2720`, `func_800E2A14` | `SpriteWorld::{set_sprite_combine_mode, draw_billboard}`; the batch: `begin_batch`, `draw_batched_billboard`, `end_batch` (`SpriteRenderer`'s names) | S |
| the full-screen tint | `func_800B99CC` | `tint_active_scissor(list, alpha, colour)` (as `world_entry_doors.rs`) | S |
| particles | `func_800B53A4`, `func_800BABB8`, `func_800BBCB8`, `func_800BA22C`, `func_800BA1D0`, `func_800BA3FC`, `func_800BA450`, `func_800BA5B0`, `func_800BA930`, `func_800BAA9C` | `ParticleWorld::{add_emitter, run_particle_script, create_from_script, spawn_particles, set_emitter_asset}`; `Emitter::{spawn_in_box, set_acceleration_range, set_initial_frame_range, set_velocity_box, set_size_range_same}` through `configure_emitter` where `EmitterSetting` has the case, else a services method | S |
| lights (were `new_light`, `LightRef`) | `func_800C8A98`, `func_800C8B84`, `func_800C8CB8`, `func_800C8D4C`, `func_800C8E54`, `func_800C8E84`, `func_800C8FB0`, `func_800C8F64`, `func_800C8FE0`; `func_800C87DC` | `effects::lights::LightServices::{allocate_light -> LightId, free_light, set_light_position, set_light_radii, set_light_radii_pair, set_light_colour(&IntRgb), set_light_channels, set_light_flags, set_light_lit}`; `LightList::map_secondary_color` | L `LightServices`; S |
| fade and tint | `_subaddiefade_entrypoint_0`, `_6`, `_11`, `_14` | `kit::fade::{alpha, add_alpha}` (record methods) D; `set_tint` D, `set_tint_from_ambient` S (was `enable_fade`) | D / S |
| loops and one-shots | `_subaddieaudioloop_entrypoint_0` … `_4`, `_7`, `_8`, `_subaddieaudioquick_entrypoint_1`, `_2` | `kit::audio::{set_loop_pitch, set_loop_volume, stop_loop_sound, stop_source, update_loop_sound, update_source, fade_in_loop_sound, new_one_shot, play_one_shot}` | S |
| sounds, music | `func_800C3058`, `func_800C31DC`, `func_800C4140`, `func_800C4350`, `func_800C4AF0`, `func_800C4B64`, `func_800C4B70`, `func_800FC6B0` | `SoundWorld::{set_source_volume, set_source_pitch, play_packed_positional_sound, run_sound_script, play_sound_script, set_default_pitch, set_default_volume}`, `MusicWorld::start_track_if_free` | S |
| view | `func_800E3980`, `func_800E3E8C` | `View::position` of the current view (services `current_view_position`), `ViewWorld::current_view_sees_sphere` | S |
| shakes, keep-outs | `func_800E15CC`, `func_800E1610`, `func_800E148C`, `_sudeflect_entrypoint_1`, `_2` | `camera::shakes::{start_shake, start_shake_at}`, `Shakes::set_range`; `physics::deflect::{keep_out_of_cylinder, keep_out_of_box}(…, KeepOutMask)` | S |
| world | `func_800EA05C`, `func_800BEA88`, `func_800BEF00`, `func_800BF744`, `func_800CBC3C`, `func_800CC338`, `func_801065A4` | `WorldManager::current_map`, `SceneWorld::{map_layer_mesh_groups, set_map_part}`, `map_query::map_segment_hit`, `SpatialWorld::{territory_group_at, territory_volume_at}`, `MeshFx::groups_of` | S |
| mesh effects and kernels | `_idworldmake_entrypoint_1`, `_idworld_entrypoint_4`, `_idwibble_entrypoint_5`, `_glid_entrypoint_0` | `MeshFxWorld::{create_mesh_effect_as, find_map_wibble, set_wibble_height_offset}`; `ModelRenderWorld::run_mesh_kernel(groups, mesh, MeshKernel)`; the kernels' variants: §0.2 | S |
| rain | `func_800B7C54`, `_fxrain_entrypoint_7`, `_8` | the names of `effects::weather::ZoneWeatherServices::{ensure_rain -> i32, start_rain(handle), stop_rain(handle)}` | S |
| collectibles | `func_800D0A9C`, `func_800D1000`, `func_800D0634` | `collectibles::registry::{is_spawned, spawn_collectible(CollectibleRef, Option<&Vec3>, mode, parent)}`, `Collectibles::marker` | S |

## 1. Summary

The tannoy's jingle: one free function that plays the chime and asks
the cutscene subsystem to play a lower second voice of the same sound a
moment later. No state, no kind. Fourteen GI TUs call it before a
Mr. Tannoy dialog.

## 2. Contract (ids C…)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chmrtannoy_entrypoint_0` (13 TUs, about 30 calls; no argument) | – | `SoundWorld::play_with_pitch_and_volume` (`func_800C3FC0`), then `CutsceneWorld::play_sound_later` (`func_800C9BB4`) | none in F1 (the callee converts its value to thousandths; with the literal the conversion cannot stop) | the literals as code | none | – | – | – |

## 3. State

None.

## 4. Types

`TannoyWorld` (K3 bundle, blanket impl): `SoundWorld + CutsceneWorld`
[fixed: P1-07; 5-0 §5.2 changes].

## 5. Functions

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chmrtannoy_entrypoint_0` | `pub fn announce<W: TannoyWorld>(world: &mut W)` | pub fn | C1 | fixed (5-0 §5.2: path, name, `world` only; the bound `TannoyWorld`, P1-07) |

## 6. The cut

One file `grunty_industries/tannoy.rs`.

## 7. Idioms

None.

## 8. Names

N1 `announce` (5-0); N2 `TannoyWorld`.

## 9. For the specification and the adapter

Two stubs in order, their arguments logged (`i32, f32, i32`;
`f32, i32, f32, i32`); nothing else. The specification of F1 has no
inputs.

## 10. Considered and rejected

- **A `const` sound-cue pair** (the mapping's note): the literals are
  code, the two calls are the function.
- **Keeping `TimerWorld`** (5-0): the callee is not `subsystems::timers`
  but 4b-4's cutscene module (`func_800C9BB4`, F128's method form).
- **5a-2's `CrusherWalls` made public for U3** (Q-5d1-4 (a), the
  planner's recommendation): against P2-16; the owner gives access
  functions and the type stays private.
- **Skipping the depot fan's volume call on other maps** (Q-5d1-5 (a),
  the planner's recommendation): against P1-10; the placement is the
  evidence, and outside it the port stops.

## 11. Open questions

- **Q-5d1-1 (against 5-0 §5.2; touches Q-5c10-13).** 5-0 fixes
  `announce<W: SoundWorld + TimerWorld>`. The delayed voice is
  `func_800C9BB4`, which 4b-4 plans in `subsystems::cutscene` as the R-up
  method `CutsceneWorld::play_sound_later` (the free function F128 takes
  `EngineWorld + SoundWorld`). Blocks F1's bound and every caller's
  bundle. Options: (a) the bound `SoundWorld + CutsceneWorld`, as the
  bundle `TannoyWorld`; callers keep `announce(world)` and name
  `TannoyWorld` (or `CutsceneWorld`) in their bundles; (b) keep 5-0's
  `TimerWorld` and have `TimerWorld` re-export the method. Recommendation
  (a); the call `announce(world)` and the path stay as 5-0 and Q-5c10-13
  ask. Planned as (a).
  **Answered (2026-12-12, P1-07):** (a): the bound `SoundWorld +
  CutsceneWorld` as the bundle `TannoyWorld`; the call and the path stay;
  5-0 §5.2 changes and the callers' bundles name `TannoyWorld`.
- **Q-5d1-2 (message names; joins Q-5a2-5 and 5d-4 §0.2).** Numbers the
  group's kinds receive or send that no plan names, with working names
  by use: 0x0A `SET_POWER` (argument on/off: lamps, the magnet's spark;
  **5a-2 calls 0x0A `MUMBO_CAST`**: one number, two uses, a neutral name
  is needed), 0x0E `SHOT_STEP` (a step of a pod shot, U4), 0x2A
  `RESOURCES_RELEASED` (U3, U4's spark room), 0x34 `PRODUCT_RESULT`
  (U4), 0x36 `START_DRAINING` (U7), 0x4F `POWER_DOWN` (U2, U5), 0x9F
  `SHOT_CANCELLED` (U6). 0x0C is 5a-2's `DEFER_QUERY`; the lake uses it as
  a pod shot's step (U7): the same question. Recommendation: the
  coordinator merges the lists; the plans use the working names.
  **Answered (2026-12-12, P1-03):** by P1-01's rule: 0x0A, 0x34, 0x4F,
  0x36 are this group's module constants (`SET_POWER`, `PRODUCT_RESULT`,
  `POWER_DOWN` in `grunty_industries::messages`, `START_DRAINING` in
  `cloud_cuckooland::messages`); 0x0E the global `POD_NODE_REACHED`; 0x2A
  `RESOURCES_RELEASED`; 0x9F `PARTY_DEFEATED` (sender the player's death,
  `ba/sudie.c`); 0x0C the lake's module constant `POD_SHOT_STEP` (P)
  (§0.2).
- **Q-5d1-3 (against 5a-2 F23, joins Q-5d4-2 and Q-5a2-3).** The trash
  compactor's switch (U6) is a `LinkedSwitch` member except that its
  press arm does not call the library (as the HFP bridge's switch).
  Options as Q-5d4-2: (a) a field `library_on_press: bool`; (b) own hooks.
  Recommendation (a); planned as (b) until 5a-2 adds the field. The spark
  room's light switch (U4) and the toxic water switch (U6) do more than
  N-3 allows: N-2 members with hooks of their own.
  **Answered (2026-12-12, P1-16):** (a): the compactor's switch is a
  `LinkedSwitch` with `library_on_press: false` (5a-2 T4, F23); the
  light switch and the toxic water switch stay N-2 members with hooks of
  their own.
- **Q-5d1-4 (against 5a-2 `switch_sets.md` T2).** The EMP controller (U3)
  reads and writes the wall crushers' `CrusherWalls::blend` (local word 7)
  and sets their state numbers (R-other). Options: (a) 5a-2 makes
  `CrusherWalls` and a `crusher_state` module `pub` and U3 uses them;
  (b) an accessor pair on 5a-2's module (`crusher_blend`, `set_crusher_blend`).
  Recommendation (a), provisional.
  **Answered (2026-12-12, P2-16):** against the planner: (b): 5a-2's
  module gives `crusher_blend`, `set_crusher_blend` and
  `set_crusher_state`; `CrusherWalls` stays private (§10).
- **Q-5d1-5 (behaviour, [G]).** The depot fan's volume (U5 `fans`, C18)
  is set only on maps 0x10F and 0x110; on any other map the C passes an
  uninitialised local to `set_default_volume`. The kind is placed only
  on those two maps as far as the mapping shows. Options: (a) the port
  skips the volume call on other maps and a DEVIATIONS row records it;
  (b) a panic (unreachable). Recommendation (a), provisional; the
  specification draws only the two maps.
  **Answered (2026-12-12, P1-10):** against the planner: the placement
  walk of the ROM first (as Q-5a1-14); when it confirms the fan only on
  0x10F and 0x110, a panic with a unique message and a DEVIATIONS row
  marked as a glitch candidate; were it placed elsewhere, a fixed value
  with a DEVIATIONS row (`lamps.md` C18, §9; §10).

- **Q-PC5d1-1 (plan check; lamps C3, C10, C13, C20; cloud_cuckooland C1,
  C4, C11, C17).** The enum, names and arguments of the group's four
  vertex kernels, planned as `LeafKernel` variants (P1-21).
  **Answered (provisional, D-W5-101, 2026-12-22):** core `MeshKernel::{ScaleAlpha(f32),
  SetAlpha(u8), YellowAtHeight(i32), FadeAlphaAlongX(f32, f32)}`, values
  computed by the caller, the aliases on those functions (§0.2).
- **Q-PC5d1-2 (plan check; electromagnet C4, C23; lamps C15).** 0x4F:
  P1-03's `POWER_DOWN` beside main's `Message::DISMISS`.
  **Answered (provisional, D-W5-101, 2026-12-22):** `Message::DISMISS`, no
  module constant (as D-W5-73; for the author: it replaces the
  `POWER_DOWN` of Q-5d1-2's answer above).
- **Q-PC5d1-3 (plan check; lamps C5).** The lamp's set-up latch, +0x7C
  bit 15, against P1-17's neutral bit name.
  **Answered (provisional, D-W5-101, 2026-12-22):** main's
  `ActivityFlags::activated`, as applied (note for the author).

Addendum to Q-5d1-3: the compactor switch's press arm returns no value
(a [D] reply left in a register); under (a) or (b) the port returns the
library's "handled" value, recorded in DEVIATIONS. (Applied with P1-16:
5a-2's F23 replies 1 on that arm; the row is in `toxic_pools.md` §9.)

## 12. Checks

- [x] 1 function, 1 F id; stop points and wraps filled.
- [x] No type duplicated (grep: `services.rs` stand-ins, 4b-4's `play_sound_later`).
- [x] Declarations compile (`src/environments/grunty_industries/tannoy.rs`).
- [ ] Not checked: 4b-4's final signature of `play_sound_later` (the
      stand-in follows its plan's F128 order: delay, sound, value, extra).

## 13. Group report

**Status: done.** 164 of the group's 166 functions planned in seven
units. The jelly castle's 2 functions are 5a-2's (`small_triggers.md` F22 and F23).
Declarations for all units compile in `workers/p5/g5d1`: `cargo check` is
clean. Plans in `claude-workspace/wave5/plans/5d-1/`.

### Per unit

| Unit | Plan | C lines | Plan lines | Planned | Merged | Split / new helpers | Deferred / dropped | O6 / O7 exceptions | Questions | Compiled | Not checked |
|---|---|---:|---:|---:|---|---|---|---|---|---|---|
| U1 | `tannoy.md` | 11 | 185 (with §0, §13) | 1 | – | – | – | none | Q-5d1-1, -2, -3, -4, -5 (all group questions are kept here) | yes | 4b-4's final `play_sound_later` signature |
| U2 | `electromagnet.md` | 1158 | 193 | 30 | – | `with_effect` (idiom); views F28 | – | none | uses 1, 2 | yes | the ROM tables' row counts |
| U3 | `wall_crushers.md` | 1090 | 196 | 22 | the two belts' segment arms → F-B1 `BeltSegments<N>` | F9a `corner_spark` (4 repeated blocks, O7 checked), `arm_after_dialog`, `crushers` | – | none | uses 2, 4 | yes | which C view of the bolt word the step uses (assembly) |
| U4 | `quality_control.md` | 1273 | 206 | 39 | – | `update_zap`; views F-v1, F-v2 | – | none | uses 2, 3 | yes | implicit float-to-int stores; `paces` row count |
| U5 | `lamps.md` | 808 | 143 | 26 | – (F10 and F20 differ, plan check) | `alarm` | – | none (C7's out-array is returned: O6 applied) | Q-5d1-5; uses 2 | yes | – |
| U6 | `toxic_pools.md` | 773 | 141 | 25 | – | `catch_late_entry`, `move_slab`; views F-v | – | none | uses 2, 3 | yes | implicit stores in the press update |
| U7 | `cloud_cuckooland.md` | 752 | 143 | 21 | – | `height_at` (three repeated conversions, O7) | – | none | uses 2 | yes | that `lakebits` (the `fantasy` overlay) belongs to Cloud Cuckooland only |

U2 and U3 run to about a sixth of their C, not a tenth. The extra length is
their contract tables, which have 27 and 22 rows. U1 is long because it
carries §0.

### For the group

(As planned 2026-12-12; for names on main and for the kernels §0.2 and
§0.4 win, plan check 5d-1.)

- **Cut, modules (all `world::environments`):**
  - `grunty_industries::{tannoy, electromagnet, wall_crushers, conveyor_belt, quality_control, quality_control_sparks, lamps, fans, smoke, toxic_pools, trash_compactor}`
  - `cloud_cuckooland::{lake, rainbow}` (a new directory module)
  - Functions and lines per unit: §0.1.
- **Shared items:**
  - F1 `announce` (bound `TannoyWorld`, Q-5d1-1).
  - F-B1 `conveyor_belt::BeltSegments<const N>` (U3 trash belt, U3 EMP corridor).
  - `TimerExpiry` 6 and 7 (`FACTORY_MAGNET`, `FACTORY_EMP_SPELL`), per APPLY_DECISIONS #15.
  - The group's message names (Q-5d1-2).
  - `MeshKernel` variants: `ScaleAlpha`, `SetAlpha`, `YellowAtHeight`, `FadeAlphaAlongX` (D-W5-101), `AddPositionY` (5b-4's, D-W5-72).
- **Questions against the interface plan and other groups** (all answered 2026-12-12, §11):
  - Q-5d1-1: 5-0 §5.2's `TimerWorld` bound; touches Q-5c10-13 and every caller in 5a-1, 5a-2, 5a-4, 5b-2, 5c-9, 5c-10.
  - Q-5d1-2: message names; the 0x0A clash with 5a-2's `MUMBO_CAST`.
  - Q-5d1-3: the 5a-2 `LinkedSwitch` field, joining Q-5d4-2.
  - Q-5d1-4: 5a-2's `CrusherWalls` made public.
  - Q-5d1-5 is behaviour only.
- **L1 demands on 4a's neutral views:**
  - `activity_bit_15` (the lamp latch);
  - `presentation_nibble` (+0x79 bits 7..4, the QC belt's countdown).
- **DEMAND stand-ins the porters need named by their owners**, all in `src/standin_5d1.rs` (P4-04: the coordinator names each owner, the owner's name wins at port time; work item W-20):
  - `VertexInstanceWorld` (bt_render instances)
  - `SplineRef` / `spline_at`
  - `electric_zap` (5c)
  - `push_out_of_volume`, `floor_height -> Option<f32>`, `hold_for_cutscene` (4c)
  - the kit names (finds, markers, fade, deflect, rain, bubbles)
- **Documents read in full:** the list in the progress note at the top of this plan.
- **Not done:** nothing in scope. Not done by rule: no gate and no test run.
