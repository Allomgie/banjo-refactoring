# Plan 5d-3 U1: `bt_game_content::world::environments::jolly_rogers_lagoon::ufo_interior`, `bt_game_content::world::environments::jolly_rogers_lagoon::ufo_exterior` (from `ch/lagoon/ufoint.c` (the controller), `ch/lagoon/ufoext.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-3 (2026-12-23):** heading and originals named in full
> (tool 14 = plan 14); §0.4 (new) gives main's items for the whole group
> and §2.1 this unit's. Corrected against the original: the level check
> of C8 (it starts a cutscene, the reply is 4 either way), the "ambient"
> of C11 and C13 (a region group of the zones, no sound), the music calls
> (`start_track_at`), the order in C2, C6 and C12. The new mesh kernels
> are closed `MeshKernel` variants (D-W5-27, -72, -100). The sub game is
> 5c-6's (not on main). Record:
> `claude-workspace/wave5/coord/plancheck/PC_5d-3.md`.

> **Progress note (group planner 5d-3; updated at clean points).**
> - **The cut (fixed):** U1 `ufo_interior.md` (`ufo_interior` 7,
>   `ufo_exterior` 7: 14), U2 `jukebox.md` (`jukebox` 17,
>   `jukebox::dancer` 2: 19), U3 `big_fish.md` (`big_fish` 19,
>   `fish_school` 12: 31), U4 `breakables.md` (`breakables` 26,
>   `jollys_inn` 7: 33), U5 `piglets_pool.md` (`piglets_pool` 6,
>   `map_sections` 6: 12), U6 `oil_drill.md` (`oil_drill` 12,
>   `oil_drill::switch` 3: 15), U7 `volcano.md` (23), U8 `hot_pool.md`
>   (`hot_pool` 23, `icy_wind` 4, `boggy_fish` 4: 31), U9
>   `rising_columns.md` (`rising_columns` 8, `ice_train_station` 6,
>   `icicles` 4, `lava_fall` 3: 21). 199 functions.
> - **Read in full:** all 24 TUs of the group (`ufoint.c`, `ufoext.c`,
>   `musicmenu.c`, `toothyfish.c`, `lagoon/fish.c`, `lagoon/bits.c`,
>   `lagoon/billdrillcover.c`, `jollyroger.c`, `jrinnlight.c`,
>   `poolkids.c`, `gc/mapsects/_lagoonbot.c`, `_lagoonmid.c`,
>   `_lagoontop.c`, `oildrill.c`, `volcanobits.c`, `hot/waterpoolbits.c`,
>   `hot/watersteam.c`, `icywind.c`, `boggy/fish.c`, `lava/columns.c`,
>   `lava/columnswitch.c`, `icestationbits.c`, `iciclebits.c`,
>   `lava/fall.c`), the shared TUs whole (the piglets, Jolly and Maggie,
>   the aliens and generators read where they touch this group).
> - **Done:** the declarations of all nine units (`workers/p5/g5d3/src/`,
>   `cargo check` clean, 199 `doc(alias)` originals); the nine plans
>   (U1 to U9); the group report (last section of this file). Open
>   questions Q-5d3-1 to Q-5d3-17.
> - **State: done.**
> - **Answers applied (2026-12-12):** Q-5d3-1 to Q-5d3-17 (P1-21, P2-23,
>   P2-13, P2-27, P1-03, P2-31, P2-28, P2-08, P1-17, P1-16, P2-26, P2-06,
>   P2-03, P2-25), P1-02 (`MAP_LOADED`), P1-24, P4-01; `cargo check` of
>   `g5d3`: see `wave5/APPLY_A.md`. Open: none (the one name of the four
>   shared flags is given at T8, work item W-9).

## 0. Group conventions (all nine units)

- **Modules.** As the mapping says, in `bt-game-content`:
  `world::environments::jolly_rogers_lagoon::*` and
  `world::environments::hailfire_peaks::*`; submodules only where a TU
  holds a second family member (`jukebox::dancer`, `oil_drill::switch`).
  Declarations: `workers/p5/g5d3/src/jolly_rogers_lagoon/`,
  `.../src/hailfire_peaks/`; the stand-ins of other plans in `src/ext5d3.rs`
  (door, sub game, collect, breakables, map sections, wave-4 traits).
- **N1 (preferred).** K2's getter in a module with one kind is `info()`
  (the original's alias) with `entry()`; a module with several kinds
  names them `<kind>_info()` (5a-3's form).
- **N2 (fixed).** State numbers are `AnimationIndex` constants in a
  `states` module per kind (5-0 K1); a `match` on them ends with a
  do-nothing arm. Kinds whose C writes the state field without starting an
  animation (the UFO controller) say so (`set_state_raw`).
- **T0 (fixed).** ROM tables are K6 content types
  (`Content::environments.<module>`): `JukeboxData`,
  `LagoonBreakablesData`, `MapSectionsData`, `OilDrillData`,
  `VolcanoData`, `HotPoolData`, `IciclesData`. No values in the plans.
- **Libraries (fixed by their plans).** Doors: 5a-1 (`make_yaw`,
  `make_sliding`, the setters, `update`, `on_message`). Switches: 5a-2
  (`bind_flag`, `set_pressers`, `deactivate_when_pressed`, `update`,
  `on_message`); none of the group's five switches matches the
  `LinkedSwitch` R-param (the order of steps differs, O7), so each calls
  the steps itself (K4; Q-5d3-10). Breakables: 5a-3's library (N-16).
  Jiggies: 5a-5's `collect::start`. Sub game: 5c-6 (`SubGame` read,
  called, written back, K5; `subsystems::minigame::sub_game`, lands with
  5c-6). Option menu: 4d L4. Map sections: 4d L7.
  Map vertices: main has no `MeshVisitor`; its closed `MeshKernel` enum is
  run by `ModelRenderWorld::run_mesh_kernel(groups, mesh, kernel)` over
  `SceneWorld::map_layer_mesh_groups(layer)` (D-W5-27). The state is read
  by the caller and passed in the variant; the `doc(alias)` of the
  original's callback stays on the content function that builds the kernel
  (D-W5-100).
- **Messages.** The group uses the names of their owners: 0x0B
  `SHOT_END`, 0x1F `PRE_DRAW`, 0x20 `OPTION_EVENT` (4d L4, provisional in
  5c-5), 0x2E `DIALOG_ENDED`, 0x32 `PLAYER_NOTICE`, 0x3D `AFTER_LOOP`,
  0x3E `TOUCHED`, 0x40 `SHOT`, 0x49 `MAP_LOADED` (4a g2, P1-02; was `CUTSCENE_STEP`), 0x57
  `DIALOG_FRAME_SHOT` (main's name; was `DIALOG_SHOT`), 0x90 `EXPLODED`,
  0x91 `STOOD_ON_TALK` (main's name; was `PLAYER_ON`), 0x95 `ACTIVATED`,
  0x9D `DOOR_OPENED`: all `Message` constants on main. 7 / 8 are
  `switch::messages::{SWITCH_PRESSED, SWITCH_RELEASED}` and, sent to a
  door, `door::messages::OPEN`. Senders of this group name their own: 0x6E `DANCE`
  (U2, Q-5d3-5; agreed in P1-03; `Message::DANCE`, global, added by the
  first of U2 and 5c-5's Jolly, D-W5-82), 0x0A per receiver (`RISE` U7, `START` U6, `CHANGE` U8,
  as 5a-3 and 5c-5 do; module constants of the sending modules, P1-01
  rule 2), 0x43 `ASK_FALLEN` (U9).
- **Tannoy.** No TU of 5d-3 calls the tannoy (5-0 §5.2's `announce`);
  nothing is planned for it.
- **Demand.** The `…Calls` and `…World` bundles of the declarations are
  not made: each unit has one `<Unit>Services: ActorWorld` trait with the
  callees §0.4 marks S, under main's names (rule 19, 19a; 5-0 §3.5).

### 0.4 Main items of the group's callees (plan check 5d-3, 2026-12-23)

Every callee of the nine plans, by area, with main's item. Where a row's
word differs, this table and the unit's §2.1 win. Reach (rule 19, 19a):
**D** called directly (the item's bound lies inside `ActorWorld`, or it is
a method of `Actor`, `Actors`, `Markers`, `MessageReplies`, or pure
maths); **S** a method of the unit's narrow services trait, with the main
item's name and signature, whose blanket impl calls the item. Every hook
is bound by the unit's trait, plus `SwitchWorld` or `DoorWorld` where the
unit uses those libraries, plus `ContentWorld` where it has ROM rows. An
existing trait that already has the callee gives the name and signature
(`BreakServices`, `BillDrillServices`, `JiggyServices`, `LightServices`).

| Area | Main items (originals where the plan's word differs) | Reach |
|---|---|---|
| actor fields, blocks | `Actor::{local_data, resize_local_data, set_scale, set_active, set_marker_fixed, start_fade_out_and_delete, turn_yaw_by, turn_pitch_by, facing_target, pitch_within}`; `Actors::of_marker(markers, marker)`; `Framework::{mark_for_deletion, mark_marker_for_deletion}` | D |
| flag views | `LifecycleFlags::{visible (16), kind_latch_2 (19), kind_latch (20)}`; `BehaviourFlags::{placement_value (15..7), talk_latched (30), kind_behaviour_bit_29}`; `PresentationFlags::{kind_index (23..20), render_mode (15..14)}`; `ActivityFlags::{active (14), drawn_this_frame (12)}`; `ActorIds::kind_value` (the ids word's low nine bits: the "section" and the "count" of the plans); `TerritoryFlags::{sounds_are_positional (0), territory_volume (9..4), territory_group (31..25)}`; `Marker::model` | D |
| markers | `markers::{set_collidable(world, actor, on) (func_8010A570 off, func_8010A590 on), set_prop_flag, clear_prop_flag, set_draw_layer(framework, actor, DrawLayer)}`; `draw::set_target_classes(framework, actor, DrawLayerMask)` | D |
| kit | `kit::util::{reset_activity_radius(actor, everywhere)` (was `keep_active`: `true`)`, shake(actor, amount), leave_cube_grid(actor)` (was `keep_updating`)`, is_drilled_by(actor, other: MarkerId) -> bool` (was `drill_attack`)`, shake_if_drilled(actor, amount) -> bool` (was `drilled_through`)`}`; `kit::section::{section_of(actor) -> i32, follow_section(actor, section, SectionOptions) -> bool, probe_section_floor(actor, section, snap_to_floor) -> bool}`; `kit::skeleton::{bone_position, drawn_point(marker, point) -> Option<Vec3>, drawn_point_or_position(marker, point) -> (Vec3, bool)}`; `kit::probe::height_between(point, above, below, ProbeFilter) -> Option<f32>` | S |
| find | `kit::find::{first_of_id(framework, id), target_instance(framework, actor, id, instance) -> bool}` (was `find_actor`, `link_partner`); `kit::marker::props_of_id(world, id) -> Vec<FoundProp>`; `spatial::prop_search::{props_with_id(id, &mut found, max) -> i32, nearest_prop_position_by_id(id, reference) -> Option<Vec3>}` | D; the prop searches S |
| player sense | `PlayerSense::{player_within(centre, radius: u32), noticeable_player_within(centre, radius: i32)}` | D; `player_sense::player_in_territory(actor)` S |
| messages | `messages::{send_to_marker, send_to_actor_id(actor_id, message, arg) -> i32}`; `messages::broadcast(message, arg)` | D |
| spawn | `spawn::{spawn_at_point(id, position, yaw: i32) -> Option<ActorIndex>, spawn_at_actor(id, actor) -> Option<ActorIndex>}` | D; `spawn::defer_message(actor, argument: u32)` S |
| animation | `animation::playback::{play_animation, start_animation}(actor, AnimationIndex)`, `has_passed(actor, time)`, `timer_within(actor, start, end)`, `set_playback_type(actor, PlaybackType)` (`func_80101D4C` is `PlaybackType::Once`); `animation::posing::bone_overrides_of(marker, capacity)`, `ModelRenderWorld::add_bone_override(overrides, kind, bone, weight, value)` | S |
| model, body | `model::set_model(actor, model: u16, animation: u16)`, `metrics::model_centre(actor)`, `body::sync_marker_rotation(actor)` | S |
| paths, movement | `paths::follower::{place_and_orient(actor, t), follow_path(actor), set_path_speed(actor, speed)}`; `physics::steps::move_actor(actor, &mut Motion, MoveSteps) -> MoveResult` with `Motion { anchor, speed, velocity, vertical }` (the local block's words 0..7); `physics::deflect::keep_out_of_sphere(centre, y_offset, radius, KeepOutMask)` | S |
| actor sounds | `kit::audio::{play_one_shot(actor, position: Option<&Vec3>, sound), play_one_shot_at_any(actor, position, sound, times) -> bool, update_loop_sound(actor, position: Option<&Vec3>, enable, sound) -> bool` (D-W5-104; `&Vec3` on main until volcano or 5d-2's `stone_pillars` lands)`, update_loop_sound_in_range(actor, position, enable, range: Option, sound), update_source(source, position, enable, sound, positional) -> Option<SourceId>, stop_source(source), stop_loop_sound(actor), set_loop_pitch(actor, pitch), set_loop_volume(actor, volume: u32)}` | S |
| other sounds | `SoundWorld::{set_default_volume, play_packed_sound(packed: u32), play_packed_positional_sound(packed: i32, position, packed_distances: i32), play_sound_with_pitch_and_volume(sound, pitch, volume: i32)}` (`func_800C4140`, `func_800C3FC0`), `finish_source(source)` (`func_800C2FDC`) | S |
| music | `MusicWorld::{start_track(track)` (`func_800FC660`)`, start_track_at(track, volume)` (`func_800FC63C`)`, start_track_if_free(track), fade_track(track, volume, step)}` | S |
| draw | `ModelRenderWorld::{set_render_mode, set_part_selector, set_draw_distance, set_frustum_test(on), set_pre_draw_hook, draw_model, mesh_group_bounds(groups, mesh) -> MeshBounds, run_mesh_kernel}`; `ModelWorld::{cached_asset, texture_slot_of}`; `model_draw::{standard_pre_draw, draw_with_hook, set_standard_draw}`; `set_texture_frame(slot: u8, entry, frame)` (name as `FireTorchServices`) | S |
| map | `SceneWorld::{set_map_part(part, value), map_layer_mesh_groups(layer: MapLayer), current_draw_layer()}`; `ZoneWorld::set_region_group_enabled(group, enabled)`; `ZoneBounds::{region_group_at(position, height, kinds) -> i32, territory_group_at(position) -> i32, territory_volume_at(position, group, first_try) -> i32, territory_volume(group, volume) -> ZoneVolume}`; `zones::random_point_in_territory(group) -> Vec3`; `map_query::{map_segment_hit(from, &mut to, &mut normal, skip) -> Option<TriangleHit>, in_map_bounds(position) -> bool}`; `collision::floor_height_or_default(position, above, below, skip) -> f32`; `spatial::map_sections::{section_at(point) -> i32, section_holds_point(section) -> bool}`; `mesh_fx::registry::create_mesh_effect_as(owner, range_id, mesh, host)`, `MapMeshEffects::find_controller(mesh) -> Option<MapEffectIndex>` with `ControllerEffect::hold_offset(axis, amount)` | S |
| camera | `ViewWorld::{current_view_position, current_view_rotation, current_view_sees_sphere(centre, radius)}`, `short_box_is_visible(&ShortVec3, &ShortVec3) -> bool` (was `box_in_view`; name as `TwinkleWorld`); `shakes::{acquire_shake(axis), set_defaults, set_amplitude, ramp}` | S |
| lights | `LightServices::{allocate_light() -> LightId, set_light_position, set_light_radii(light, [f32; 2]), set_light_colour(light, &IntRgb), set_light_flags(light, i32), free_light}` (a supertrait of the unit's; `LightId`, not `LightRef`); `fader::fade_out_light(light, duration, flags) -> i32` | S |
| particles | `ParticleWorld::{add_emitter(capacity), slot_emitter(slot), run_particle_script(emitter, position, point, scale, script), create_from_script(position, point, scale, count, script), spawn_particles(emitter, count), configure_emitter(emitter, EmitterSetting)}`; `SharedEmitterCache::move_slot_emitter(slot)` (`func_800B5BE4`) has no world method; `generic_presets::explosion_script()`; `sparkle::{spawn_gold_twinkle(position), spawn_slow_twinkle(position, sprite)}` | S |
| time, random, frame, input | `frame_delta()`, `step_timer(&mut f32)`, `step_timer_or_expire(&mut f32)`, `count_up_to_limit(&mut f32, limit)`; `next_unit`, `next_int_in`, `next_float_in`, `chance`; `frame_masked(mask) -> i32`; `hold_frames(pad, button)`; `request(channel, start, end, duration)`, `request_constant(channel, intensity, duration)` (rumble) | S |
| maths | `bt_math::scalar::{remap_clamped, remap_cosine_eased}` (`func_800F12D4`: the eased one), `vec3::*`, `angle::*`, `trig::{normalize_degrees, normalize_degrees_signed, sin_degrees}`, `color::{copy_int_rgb, scale_int_rgb, lerp_int_rgb}` | D |
| progress | `progress_flag(GameFlag)`, `set_progress_flag`, `clear_progress_flag`, `store_progress_flag(flag, value: i32)`, `replace_progress_flag(flag, on) -> bool`, `progress_counter(first, bits)`, `set_progress_counter(first, value, bits)`; `current_map() -> MapId`, `map_entrance() -> i16`, `current_level() -> LevelId` (the byte `D_8012762C`), `level_is_open(LevelId) -> bool`; `cheat_active(Cheat)` | S |
| collectibles | `CollectibleRef { index, category }`: `collected_state(item) -> i32` (1 collected, 0 not, −1 no flag), `is_spawned(item)`, `mark_collected(item)`, `spawn_collectible(item, position, mode, parent)`, `spawn_collectible_now(item, position, mode, parent)`; `inventory::add_items(item, delta)` | S |
| pod, cutscenes | `main_enter_pod_with_node_camera(track: Option<MarkerId>, target: Option<MarkerId>, node: i32, flags: PodFlags) -> bool` (was a shot or `frame_marker`), `main_enter_pod_with_fixed_camera(…)`, `main_release_pod(keep_view) -> i32` (was `end_shot`, `close_framing`); `start_cutscene(MapId, i32)`, `cutscene_runs(i32)`, `ending_cutscene_runs()`; `goto::warp_with_camera_at_player_height(map, exit, yaw)` | S |
| timers | `timers::{start_timer(slot, time, display: i16), enable_timer(slot, enable), timer_expired(slot)}` | S |
| talk | `kit::talk::start_dialog(owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16) -> u32` (was `say`); `DialogId(pub u32)` for the constants (D-W5-84) | S |
| player | `main_player() -> PlayerSlot`; `api::main_player::{player_position, main_player_velocity, main_player_has_transformation_in(TransformationMask), main_player_reset_drone_walk, main_player_set_drone_byte_04, main_player_set_drone_byte_05, main_player_set_drone_on_arrival(hook, argument), main_player_walk_to(target, WalkPace), main_player_drone_walk_sequence}`; per slot `Drone::{reset_walk, set_pass_through, set_on_arrival, set_rest_on_arrival}`, `Player::{retarget_walk, set_rotation}`, `drone::walk_to(player, target, WalkPace)`, `lifecycle::place(player, position)`, `requests::{force_state(player, way), hit_from_marker(player, kind, Option<MarkerId>) -> bool, send_interrupt_at_with_word}`, `set_control_lock(player, ControlLock)`, `set_control_lock_at(player, lock, Option<&Vec3>)`, `strong_snowball(player)` (was `may_press`), `in_climb_state(player)`, `swimming_at_surface`, `movement_class`, `medium_class`, `has_transformation_in`, `health`, `max_health`, `floor_flags`, `floor_height`, `position`, `item_word(player, item) -> i32`; `Party::mode() -> PartyMode`; `air::{enter_water(WaterType), leave_water()}`; the arrival hook `ArrivalHook<W> = fn(&mut W, i32, PlayerSlot)` is `player_sense`'s notice (`func_8010D5DC`), as `ice_key_vault_door`'s `notice_on_arrival` | S |
| effects | `exploder::api::{explode(source, Option<&Vec3>, ExploderOptions), set_exploder_speed, set_exploder_gravity, set_exploder_radius}`; `breakables::destroyed_exploder(world) -> ActorIndex` (5a-3) | S |
| 5a libraries | `interactables::switch::{update, on_message, bind_flag -> bool, set_pressers(TransformationMask), deactivate_when_pressed}`; `interactables::door::{update, on_message}`, `door::build::{make_yaw, make_sliding, set_move_time, set_open_delay, use_sound_preset(usize), set_event(index, shot: u8, shot_options: u16), set_event_cutscene(index, cutscene: u8)}`; `collectibles::jiggy::collect::start(spawner, CollectibleRef, territory_bit0)` | the bounds `SwitchWorld`, `DoorWorld`; `collect::start` S |

## 1. Summary

The UFO in the lagoon. `ufo_interior` is the controller (kind 0x1C5) of
the repair inside the UFO: each generator that reaches its hits (5a-4)
calls `generator_powered`; the first one talks once and starts a 20-second
round; four within the round power the UFO for good (flag `UFO_POWERED`,
shot and talk), the timer running out resets the generators and ramps the
power down. The power level (word 3) drives the hum, the room's glow and
the aliens' brightness; the module gives the read views other groups need
(Q-5a4-15, Q-5c3-6). `ufo_exterior` (0x1C2) is the UFO outside: powered,
it walks the arriving player in, gives its jiggy and plays its leaving
cutscene, then is gone for good (flag 0xB6). Both hold the sub game's
block (5c-6) as data block 0. The aliens (5c-3) and generators (5a-4) of
`ufoint.c` are planned there.

## 2. Contract (ids C…)

No float wrap; no random draw. One stop point: C5 converts the remapped
hum volume (`truncate_to_i32`) for `set_default_volume`, after the ramp's
stores. No other division or conversion.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chlagoonufoint_entrypoint_0` | – | – | none | – | none | – | – | – |
| C2 | `func_8080000C_chlagoonufoint` (K&R `(actor, state)`; F3, F5, F6, F7) | w state (raw, last), the count (`kind_index`), words 4, 5, the actor's timer | 1: clear flag 0. 2: `start_timer(slot 0, 20 s, display 0x14)`, then `enable_timer(0, true)`. 4: `enable_timer(0, false)`, `start_track_at(0x10, 0x6D60)`, `run_shot(8, 0x30, None)`, `start_dialog` 0xFF5, set `UFO_POWERED`. 3: count 0, `start_track_at(0x17, 0x6D60)`, set flag 0, target 0, rate −1/3, unless 0x9EF heard: `run_shot(4, 0x30, None)` and `start_dialog` 0xFF4; timer 3. Then the state is stored (all four) | none | state stored as given | none | 1 to 4 (callers' literals) | the sub game block (data block 0) | the music, talk text |
| C3 | `func_808001A0_chlagoonufoint` (first update) | w words 3 to 6 (0); the count and word 3 when powered | flag 0x9F0 or `ending_cutscene_runs` → count 4, power 1; else C2(1); then always `sub_game::start(options 0)`, `hide_timer(0)` | none | – | none | – | the block | – |
| C4 | `func_80800240_chlagoonufoint` (on remove) | – | `is_open` → `close`; then `hide_timer(0)` | none | – | none | – | – | – |
| C5 | `func_80800294_chlagoonufoint` (update) | r/w words 3–6, the actor's timer; r state, the count | ramp (word 5 not 0: step, clamp at word 4, rate 0); power not 0: `set_default_volume(remap(target …))`, `update_loop_sound` at the actor, hum beat (countdown ≤ 0: `play_sound_with_pitch_and_volume(0x67A, remap(target), 0x4650)`, new countdown by the target; else count down); state 2: count 4 → C2(4), else timer slot 0 expired → C2(3); state 3: timer down, below 0 → C2(1); then `run_mesh_kernel(layer 0 groups, 0x11, ScaleRgb(power × 0.8 + 0.2))` (5a-4's glow callback with the controller's own power, D-W5-104) | `truncate_to_i32` of the volume remap (after the ramp's stores) | – | none | power and target in 0..1 | – | the sound calls |
| C6 | `func_808004D8_chlagoonufoint` (5a-4's generator, F-hit) | r/w the controller's count (+1), words 4 (count / 4), 5 (1/3) | count 1: unless 0x9EE heard `run_shot(0, 0x38, Some(generator))` and `start_dialog` 0xFF3 (options 0); else C2(2) | none | the 4-bit count | the count's 4-bit field (at most 4 reach it; a fifth would wrap: not reachable, the generators stop at reset) | `controller` from 5a-4's `controller_marker` (`None` → panic: the C reads through it, §9) | the marker → actor | – |
| C7 | `func_808005D0_chlagoonufoint` (message) | – | `SHOT_END`: argument not 0 (4 → first `store_progress_flag(0x9EF, 1)`), `frame_players(5, 1, 0)`, reply 4; 0 → 3. `DIALOG_ENDED` by text (high half): 0xFF4, 0xFF5 → `close`; 0xFF3 → store 0x9EE, C2(2), `close`; `DIALOG_FRAME_SHOT` → `show_intro(low, high)`'s reply; other messages 0; handled 1 | none | the argument's halves as i16 / u16 | none | the pod's and the dialog's arguments | – | – |
| C8 | `func_80800000_chlagoonufoext` (message) | w the main player's drone walk; flags | `SHOT_END` argument 0x32: set 0xB6, `close`, `level_is_open(0x17)` → `start_cutscene(0x128, 0x4A)`, reply 4 in both cases; other `SHOT_END` → 3; `PLAYER_NOTICE` → C12, 1; `ACTIVATED`: 0x9F0 and `main_player_has_transformation_in(mask 1)` and `map_entrance() == 9` → `force_state(main, 1)`, `reset_walk`, `set_on_arrival(notice hook, own marker)`, `walk_to(walk_target, WalkPace::SpeedAsDuration(300))`, `run_shot(0x42, 0x60, None)`, `play_animation(BOARDING)`; replies 1 with or without; others 0 | none | – | none | – | – | – |
| C9 | `func_80800168_chlagoonufoext` (on remove) | w `leaving_loop` | `stop_source(leaving_loop)` and its answer stored; `is_open` → `close` | none | the handle byte as the kit returns it | none | – | – | – |
| C10 | `chlagoonufoext_entrypoint_0` | – | – | none | – | none | – | – | – |
| C11 | `func_808001D8_chlagoonufoext` (first update) | w `region_group`, `walk_target`; `kind_value` (the section) | `region_group_at(position, 0x64, 6)`; 0xB6 → `set_region_group_enabled(group, false)` if there is one, delete; else `section_of`; then in both cases the position of the prop 0x1C0 (`props_of_id`, first; none: `walk_target` stays) and `sub_game::start(0)` | none | `region_group`'s −1 | none | – | – | – |
| C12 | `func_808002A4_chlagoonufoext` (take-off) | state | `start_animation(LEAVING)`, `set_playback_type(Once)`, `spawn_collectible(UFO_JIGGY, None, 3, None)`, `run_shot(0x32, 0x30, None)`, `start_dialog` 0x1047 (options 0x40, at the actor) | none | – | none | – | – | – |
| C13 | `func_8080032C_chlagoonufoext` (update) | `sounds_are_positional`, `region_group`, `leaving_loop` | 1: `follow_section(kind_value, options 4)`; 3: `has_passed(0.49)` → `set_sounds_are_positional(false)`; `timer_within(0.53, 0.7)` → active, else the loop sound at `engine_point`; the second loop by `update_source(leaving_loop, engine_point, active, …, sounds_are_positional)`; `play_one_shot_at_any` at `engine_point`; 0xB6 → the region group off if there is one, delete | none | – | none | – | – | sound timing |
| C14 | `func_8080047C_chlagoonufoext` (draw) | w `engine_point` | state ≠ 3: `set_draw_distance(9000)`; else `set_frustum_test(false)`; `draw_with_hook(standard_pre_draw)`; `engine_point` := `drawn_point_or_position(4)` | none | – | none | – | – | the draw |

### 2.1 Main items of the calls (plan check 5d-3, 2026-12-23)

Trait `UfoServices: ActorWorld + SubGameServices` for both modules. The
rest is §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the sub game (C2 to C4, C6 to C9, C11, C12) | `_susubgame_entrypoint_0`, `_2`, `_3`, `_4`, `_5`, `_6`, `_11` | 5c-6's `subsystems::minigame::sub_game::{start(world, game, options), step(), show_intro(world, game, host, text, argument) -> i32, close(world, game) -> bool, frame_players(world, game, host, shot, argument, flags), run_shot(world, game, host, shot, flags, target), hide_timer(world, slot)}`; `is_open` is "the step is not `CLOSED`". **Not on main** (5c-6 U2) | `SubGameServices` |
| the flag `UFO_POWERED` (0x9F0) | – | one `GameFlag` constant (P2-27): added by the first of this unit, 5a-4 and 5c-3; not on main | – |
| the walk (C8) | `func_800F497C`, `func_800F49D4`, `func_800F4AC0`, `func_800F608C` | `Drone::reset_walk`, `Drone::set_on_arrival(hook, argument)`, `drone::walk_to(player, target, WalkPace)`, `requests::force_state(player, 1)` | S |
| the leaving loop (C9, C13) | `_subaddieaudioloop_entrypoint_3`, `_7` | `kit::audio::{stop_source, update_source}` | S |
| the glow (C5) | `_chlagoonufoint_entrypoint_5` | `MeshKernel::ScaleRgb(f32)` (D-W5-100, -104; not on main yet: the first lander of 5d-2's `power_huts`, 5a-4 U5 and this unit adds it, a hunk in `world/mesh_fx.rs`); the callback itself is 5a-4's | S |

## 3. State

Controller (0x1C5): the local block (T1), data block 0 the sub game
(5c-6's `SubGame`), the actor's timer (+0x58, TIME_UP's 3 seconds), the
powered count in `PresentationFlags::kind_index` (shared with 5a-4's
generators, which keep their hits there). UFO (0x1C2): the local block
(T4), data block 0 the sub game. Flags: `GENERATORS_RESET` (0; main's name is `GameFlag::FLAG_0`, D-W5-82),
0x9EE, 0x9EF, `UFO_POWERED` (0x9F0), `JRL_UFO_LEFT` (0xB6).

## 4. Types (ids T…)

- **T1** `UfoInteriorState { power, power_target, rate, hum_countdown }`:
  words 3 to 6; words 0 to 2 and 7 are not touched (O10, the adapter
  derives them).
- **T2** `ufo_interior::states::{WAITING, ROUND, TIME_UP, POWERED}` (1–4).
- **T3** the module's flags and literals (`ROUND_TIMER`, `ROUND_SECONDS`,
  `GENERATORS`).
- **T4** `UfoExteriorState { engine_point, region_group: Option<i32> [O4],
  walk_target, leaving_loop: Option<SourceId> [O3, O4: the kit's handle
  byte] }`.
- **T5** `ufo_exterior::states::{WAITING, BOARDING, LEAVING}`; literals
  `UFO_POWERED`, `WALK_TARGET_PROP`, `UFO_JIGGY`, `LEAVING_SHOT`; 0xB6 is
  main's `world::transit::map_exits::JRL_UFO_LEFT` (no second constant).

## 5. Functions (ids F…)

Declarations: `workers/p5/g5d3/src/jolly_rogers_lagoon/ufo_interior.rs`,
`ufo_exterior.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chlagoonufoint_entrypoint_0` | `ufo_interior::info` / `entry` | pub fn | C1 | fixed |
| F2 | `func_8080000C_chlagoonufoint` | `enter_state(world, actor, state)` | fn | C2 | fixed |
| F3 | `func_808001A0_chlagoonufoint` | `first_update` | hook | C3 | fixed |
| F4 | `func_80800240_chlagoonufoint` | `on_remove` | hook | C4 | fixed |
| F5 | `func_80800294_chlagoonufoint` | `update`, helpers `ramp_power`, `hum` | hook | C5 | fixed |
| F6 | `func_808004D8_chlagoonufoint` | `pub fn generator_powered(world, controller: Option<MarkerId>, generator: MarkerId)` | pub fn | C6 | preferred (Q-5d3-2) |
| F7 | `func_808005D0_chlagoonufoint` | `on_message -> i32` | hook | C7 | fixed |
| F8 | – (NEW) | `pub fn power_level(world, marker) -> f32` | pub fn | – | preferred (Q-5d3-2) |
| F9 | – (NEW) | `pub fn controller_power(world, controller: MarkerId) -> f32` | pub fn | – | preferred (Q-5d3-2; D-W5-96: added by the first of this unit and 5c-3's aliens) |
| F10 | `func_80800000_chlagoonufoext` | `ufo_exterior::on_message -> i32` | hook | C8 | fixed |
| F11 | `func_80800168_chlagoonufoext` | `on_remove` | hook | C9 | fixed |
| F12 | `chlagoonufoext_entrypoint_0` | `ufo_exterior::info` / `entry` | pub fn | C10 | fixed |
| F13 | `func_808001D8_chlagoonufoext` | `first_update` | hook | C11 | fixed |
| F14 | `func_808002A4_chlagoonufoext` | `take_off` | fn | C12 | fixed |
| F15 | `func_8080032C_chlagoonufoext` | `update` | hook | C13 | fixed |
| F16 | `func_8080047C_chlagoonufoext` | `draw` | hook | C14 | fixed |

Trait: `UfoServices` (§2.1; the bundles `UfoInteriorWorld`,
`UfoExteriorWorld` are not made). F6 is called by 5a-4's generator
directly (K4): the `generator_destroyed` method of 5a-4's stand-in
becomes this function.

## 6. The cut

Two files. F5 has two helpers (`ramp_power`, `hum`, O7: ramp first, then
the hum, then the state step, then the glow). F2 is the only enter_state;
the sub game block is read, called and written back around each call
(K5). `ufo_exterior`'s draw keeps the standard draw with its pre-draw hook
(`func_801015D0`) as 4a gives it.

## 7. Idioms

- **The state without its animation.** The controller writes the state
  field and never starts an animation (the kind has none): `set_state_raw`.
- **The powered count is the generator's field.** The same 4 bits on the
  controller count powered generators, on a generator its hits (5a-4).
- **`DIALOG_ENDED`'s text is the high half** of the argument (an `i16`),
  `DIALOG_FRAME_SHOT`'s shot the low half and its variant the high half (5c-5's
  reading).

## 8. Names (ids N…)

- **N3** `generator_powered` (not "destroyed": the generator is repaired;
  5a-4's stand-in name is replaced, Q-5d3-2). `power`, `power_target`,
  `rate`, `hum_countdown`; `take_off`, `engine_point`, `walk_target`,
  `leaving_loop`, `region_group`.
- **N4** States: `WAITING`, `ROUND`, `TIME_UP`, `POWERED`; `WAITING`,
  `BOARDING`, `LEAVING`.

## 9. For the specification and the adapter

- C5: the ramp's band: rate > 0 and power past the target; rate < 0 and
  power below; rate 0 (no step). The hum: countdown at 0 and below.
- C6: count 1 with 0x9EE clear / set; counts 2 to 4. `None` controller:
  panic (§9 of the brief: the C reads through null).
- C7: `SHOT_END` with 0, 4 and another argument; `DIALOG_ENDED` with the
  three texts and another.
- C8: `level_is_open` false / true: the reply is 4 either way, only the
  cutscene differs; each of `ACTIVATED`'s three conditions failing.
- The adapter derives the controller's untouched words (O10) and maps the
  sub game block (5c-6's adapter rows).

## 10. Considered and rejected

- A trait method `UfoInteriorWorld::generator_destroyed` (5a-4's stand-in):
  K4 has content call content directly.
- `power_level` as a cast of whichever block the marker's actor holds by
  each reader (5a-4, 5c-3): typed blocks panic on the wrong type (K1); one
  view here.
- An `enum` for the controller's state carried in the block: the state is
  the actor's field (5-0 K1).

## 11. Open questions (ids Q-5d3-…)

Group-wide questions (they concern several units) are here.

- **Q-5d3-1 (against 4d L6 T9, as Q-5a4-11).** New `MeshVisitor` variants:
  `PoolLayer(MarkerId)` (U5), `HotPoolSurface(MarkerId)` (U8),
  `VolcanoPlatform(MarkerId)` (U7). (a) Three variants in L6's closed enum
  (recommended); (b) one content visitor trait object. Also: 5a-4's stand-in
  comments swap ep5 and ep6 of `ufoint.c` (ep5 is the glow, ep6 the scroll);
  the controller visits group 0x11 with ep5, i.e. `UfoGeneratorGlow(own)`.
  **Answered (2026-12-12, P1-21):** (a): the three variants in L6's
  closed `MeshVisitor` enum (G3: they read the world during the run);
  5a-4's stand-in comments are corrected (P4-08: ep5 the glow, ep6 the
  scroll). Wave-4 change: work item W-4.
- **Q-5d3-2 (answers Q-5a4-15 and Q-5c3-6).** `func_8080078C` stays 5c-3's
  `ufo_aliens::controller_marker` (`pub`). `func_808004D8` is this
  module's `pub fn generator_powered`, called by 5a-4 directly (K4).
  The power: `controller_power` (5c-3's `UfoPowerView::controller_power`,
  as a free function) for the aliens, `power_level` (controller or
  generator, whichever state the marker's actor holds) for 5a-4's visitor
  ep5. Options: (a) so (recommended); (b) a `UfoPowerView` trait
  implemented by `bt_game`.
  **Answered (2026-12-12, P2-23):** (a) as planned: `controller_marker`
  stays 5c-3's (`pub`); `generator_powered` is this module's, called by
  5a-4 directly; the power as `controller_power` and `power_level`. This
  answers Q-5a4-15 and Q-5c3-6.
- **Q-5d3-3 (against 5a-1 door.md T2).** The inn door (U4) passes door
  option 0x8000, which 5a-1 leaves unnamed. The plan passes
  `DOOR_OPTION_8000` as a raw `DoorOptions`; recommended: 5a-1 names it
  when its reader is known.
  **Answered (2026-12-12, P2-13):** as planned: a raw `DoorOptions` value
  now; 5a-1 names it when its reader is known.
- **Q-5d3-4 (against 5c-3 N1, 5a-4, 5c-5).** One flag, several module
  constants: 0x167 (`piglets::shared::POOL_WARMED`, `hot_pool`'s
  `DRAINED`), 0x166 (`POOL_CLEANED`), 0x9F0 (5a-4's `POWERED_FLAG`, 5c-3's
  `UFO_POWERED`, this group's), 0xC0 (5c-5's `MAGGIE_RESCUED`, U2). (a) T8
  constants beside `GameFlag` with the `gameflags.h` names, modules
  re-export (recommended); (b) the first owner's constant, the others
  import it. **5c-3 unit 7's N1 is confirmed** for the cutscenes
  (`CLEANING_CUTSCENE` 0x2A fades the dirty layer, `WARMING_CUTSCENE` 0x29
  the cold one), `CONTROLLER`, `UFO_POWERED` and `controller_marker`; the
  pool does not touch `POOL_CUE_A` / `POOL_CUE_B`.
  **Answered (2026-12-12, P2-27):** (a): one constant per flag (0x166,
  0x167, 0x9F0, 0xC0) beside `GameFlag` (T8) with one name; the modules
  (5c-3's `piglets::shared`, `hot_pool`, `ufo_interior`, 5a-4, 5c-5)
  re-export it, their names as aliases. Wave-4 change: work item W-9
  (the T8 constants and their one name).
- **Q-5d3-5 (against 5c-5 Q-5c5-4).** 0x6E is sent by the jukebox (U2) to
  every actor with "the dance on / off" (argument 1 / 0); Jolly hides and
  the dancers show themselves. The sender names it: `DANCE`
  (recommended) rather than `SET_HIDDEN`.
  **Answered (2026-12-12, P1-03):** agreed: `DANCE` (the jukebox is the
  sender, P2-18); 5c-5's `SET_HIDDEN` was a receiver's name.
- **Q-5d3-6 (against 4d L6 twinkle.md, vp.md stubs).** `func_800E3DC0`
  takes a mesh layer's two bound corners and answers whether they are in
  view; L6's stub notes call it `random_bool`. Planned as
  `ViewWorld::box_in_view` (U5). Recommended: L6 renames.
  **Answered (2026-12-12, P2-31):** as planned: `box_in_view`; L6
  renames its stub (wave-4 change: work item W-15).
- **Q-5d3-7 (against 4c, R-up).** `hot_pool::burn` (ep5 of
  `waterpoolbits.c`, U8) is called by the player's control
  (`ch/banjoctrl.c`, strength 1.0) and the fire effects (`ch/fire/fx.c`,
  0.75). Core cannot call content: (a) a `HotWaterWorld::burn` method
  that `bt_game` implements by calling this function (recommended); (b)
  move it to 4c.
  **Answered (2026-12-12, P2-28):** (a): `HotWaterWorld::burn`, which
  `bt_game` implements by calling this function (R-up); the function
  `pub` (wave-4 change: work item W-10).
- **Q-5d3-8 (against 4a, O3).** Two kinds keep a light handle in a float
  word: the inn light in the actor's timer (+0x58, U4), the lava rock in
  local word 0 (U7). Planned as views returning `Option<LightRef>` over
  the word's bits. Recommended: 4a gives the timer a bits view.
  **Answered (2026-12-12, P2-08):** as planned: O3 views over the
  owners' fields; 4a gives the timer a bits view (T25/T26) (wave-4
  change: work item W-3).
- **Q-5d3-9 (against 4a `PresentationFlags`).** The lava fall (U9) writes
  presentation bits 15..14 (+0x7A bits 7..6) to 2 once; no reader in the
  group. Named here `set_draw_pass` [A]; recommended: 4a names the field.
  **Answered (2026-12-12, P1-17):** 4a's neutral accessor of
  presentation bits 15..14 (one field with 5a-2's and 5c-2's shadow
  mode); `set_draw_pass` is the lava fall's private view over it (W-3).
- **Q-5d3-10 (against 5a-2 `LinkedSwitch`).** The group's five switches
  (hot pool drain, ice station, lava columns, oil drill, volcano) bind,
  set pressers and deactivate in other orders or with conditions; each
  calls the steps (K4). Recommended: no new R-param.
  **Answered (2026-12-12, P1-16):** as planned: the five switches call
  the steps; no new R-param (`library_on_press` is for three other
  switches).

- **Q-PC5d3-1** (plan check): the glow (C5) as a kernel variant of its own
  (P1-21) or the shared one.
  **Answered (provisional, D-W5-104, 2026-12-23):** `MeshKernel::ScaleRgb`,
  with the factor power × 0.8 + 0.2 computed by the caller. The first
  lander adds it (hunk in `world/mesh_fx.rs`); the second checks that its
  callback rounds alike.

Unit questions are in the unit plans (Q-5d3-11 onwards).

## 12. Checks

- [x] The C of all 14 functions read in full; each appears once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Bands for the specification (§9).
- [x] No table pointer; O4 for `ambient`, O1 for `leaving_loop`.
- [x] No duplicate type (looked in `services.rs`, `demand.rs`, `ext.rs`,
      5a-4's `ufo_power_generator.rs`, 5c-6's sub game).
- [x] No function over 80 lines (F5 is the longest, 45, two helpers).
- [x] No body, no formula, no quoted C, no data values.
- [x] Declarations compile (`cargo check`, todo bodies).
- [ ] Not checked: the assembly of `func_8080032C`'s timed-sound table use.

## Group report

**State: done.** 199 functions of 5d-3 in nine plans; all declarations
compiled (`cargo check` clean in `workers/p5/g5d3`, todo bodies, 199
`doc(alias)` originals counted).

### The cut

| Unit | Plan | Modules (functions) | TUs (lines of C, the group's part) | Functions |
|---|---|---|---|---|
| U1 | `ufo_interior.md` | `ufo_interior` (7), `ufo_exterior` (7) | `lagoon/ufoint.c` (controller, about 160 of 687), `lagoon/ufoext.c` (175) | 14 |
| U2 | `jukebox.md` | `jukebox` (17), `jukebox::dancer` (2) | `musicmenu.c` (661) | 19 |
| U3 | `big_fish.md` | `big_fish` (19), `fish_school` (12) | `toothyfish.c` (714), `lagoon/fish.c` (327) | 31 |
| U4 | `breakables.md` | `breakables` (26), `jollys_inn` (7) | `lagoon/bits.c` (428), `lagoon/billdrillcover.c` (133), `jollyroger.c` (the door, about 60 of 655), `jrinnlight.c` (66) | 33 |
| U5 | `piglets_pool.md` | `piglets_pool` (6), `map_sections` (6) | `poolkids.c` (the pool, about 150 of 636), `gc/mapsects/_lagoonbot.c` (84), `_lagoonmid.c` (84), `_lagoontop.c` (214) | 12 |
| U6 | `oil_drill.md` | `oil_drill` (12), `oil_drill::switch` (3) | `oildrill.c` (533) | 15 |
| U7 | `volcano.md` | `volcano` (23) | `volcanobits.c` (604) | 23 |
| U8 | `hot_pool.md` | `hot_pool` (23), `icy_wind` (4), `boggy_fish` (4) | `hot/waterpoolbits.c` (395), `hot/watersteam.c` (127), `icywind.c` (119), `boggy/fish.c` (109) | 31 |
| U9 | `rising_columns.md` | `rising_columns` (8), `ice_train_station` (6), `icicles` (4), `lava_fall` (3) | `lava/columns.c` (103), `lava/columnswitch.c` (52), `icestationbits.c` (129), `iciclebits.c` (153), `lava/fall.c` (73) | 21 |

All plans in `claude-workspace/wave5/plans/5d-3/`; declarations in
`workers/p5/g5d3/src/jolly_rogers_lagoon/` and `src/hailfire_peaks/`.

### Per unit (§12 of the planner brief)

- **U1** (14): planned 14, new 2 (`power_level`, `controller_power`), merged
  0, split 1 (F5's two helpers), deferred 0, dropped 0. O6/O7 exceptions:
  none. Questions Q-5d3-1 to -10 (group-wide). Compiled. Not checked: the
  level check's answers beyond 0 / not 0.
- **U2** (19): planned 19, split 2 (F12: `leave_state`, `begin_state`,
  `open_menu`; F19: `pick_dance`). O7: `open_menu` serves both menus (same
  order). Questions Q-5d3-5, -4, -11. Compiled.
- **U3** (31): planned 30 items, merged 1 (`func_80800264`, the on-remove
  wrapper, into `free_school`), split 3 (F8, F18, F25). K&R: C2's missing
  arguments passed (category D), C6's extra ones dropped. Wrap: the tooth
  damage (`wrapping_add`). Questions Q-5d3-12, -13. Compiled.
- **U4** (33): planned 32 items, merged 1 (the two empty first updates),
  new helpers 2 (`start_drilling`, `drilling_done`, O7 checked), dropped
  argument 1 (F31's unused K&R parameter). O7: the five breaks stay
  separate (their orders differ). Questions Q-5d3-3, -8, -14. Compiled.
- **U5** (12): planned 10 items, merged 2 (the bottom and middle maps'
  ep0 and ep1: R-param over `LagoonPart`), split 2 (F8, F10 helpers).
  Questions Q-5d3-1, -4, -6. Compiled.
- **U6** (15): planned 15, split 1 (F2, 117 lines: three helpers). O6:
  F4's unused first argument dropped. Q-5a5-7 answered (agreed). Question
  Q-5d3-15. Compiled.
- **U7** (23): planned 23, split 2 (`throw_rock`, `rock_impact`). O6:
  F16 and F22 declare returns they never write (dropped). Questions
  Q-5d3-1, -8, -10, -16. Compiled.
- **U8** (31): planned 31. O6: F5's undeclared return dropped. `burn` is
  `pub` for callers in 4c (Q-5d3-7). Compiled.
- **U9** (21): planned 21. Question Q-5d3-9, -10, -17. Compiled.

### For the group

- **Shared types used across units:** 5a-2's `Switch` (U6..U9), 5a-1's
  door (U4, U8, U9), 5a-3's breakables (U4, U7's exploder set-up), 5c-6's
  `SubGame` (U1), 4d L4's option menu (U2), 4d L6's `MeshVisitor` with
  three new variants (U5, U7, U8), 4d L7's sections and the
  `JollyRogersLagoonWorld` dispatch (U5), `LightRef` views (U4, U7).
- **Answers to other plans:** Q-5a5-7 (agreed, U6); Q-5a4-15 and Q-5c3-6
  (Q-5d3-2: `controller_marker` stays 5c-3's; `generator_powered`,
  `controller_power`, `power_level` here); 5c-3 unit 7's N1 confirmed
  (Q-5d3-4 for the flags' one home). Tannoy: no call in the group.
- **Questions against interface plans:** Q-5d3-1, -6 (4d L6), -7, -16
  (4c), -8, -9, -15, -17 (4a), -11 (4d L4), -12 (4b / 4a demand rows).
  **Against written group plans:** Q-5d3-2 (5a-4, 5c-3), -3 (5a-1), -4
  (5c-3, 5a-4, 5c-5), -5 (5c-5's Q-5c5-4), -10 (5a-2), -13 (5c-5), -14
  (5a-3).
- **Documents of §3 read in full:** `planner_brief.md`,
  `group_b3_common.md`, `group_5d_3.md`; 5-0 `INTERFACE.md`; the stage F
  record; PORTING_GUIDE §3 and §6 to §8; REVIEW_CRITERIA §4 and §5. Read
  in part: VERIFICATION §3 (from "Callees" to "Outcomes"; §4 only its
  start), ARCHITECTURE §4.3, §4.12, §4.14, §4.16 and the decision log's
  headings. Written plans consulted for their rows: 5a-1 `door.md`, 5a-2
  (switch), 5a-3 (breakables), 5a-4 `battery.md`, `beanstalk_patch.md`,
  5a-5 `collectibles.md`, 5c-3 `piglets_and_ufo_aliens.md`, 5c-5
  `jolly_roger.md`, 5c-6 (sub game); 4a `INTERFACE.md` rows, 4c air rows,
  4d L4, L6, L7 rows.
- **Not done:** nothing of the scope. One deviation from the boundaries:
  a single `sed -i` from Git Bash on the scratch crate's
  `map_sections.rs` (alias spelling); all later edits ran from scripts
  inside WSL.
