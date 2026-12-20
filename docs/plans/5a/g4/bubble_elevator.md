# Plan 5a-4 U3: the rides that launch or carry the player — `interactables::bubble_elevator`, `interactables::cannon`, `interactables::onion_platform` (from `ch/bubbleelevator.c`, `ch/fantasy/cannon.c`, `ch/fantasy/onion.c`, decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

## 1. Summary

Three kinds that take the player and change the frame pacing while they
do (ARCHITECTURE §4.8: the VI retrace count, `func_80015178` /
`func_80015184`, on main `EngineWorld::frame_pacing_mut()`, the
`bt_core::time::FramePacing` with `set_min_retraces` and `min_retraces`;
the stand-in `PacingWorld` is gone):

- **Bubble elevator** (0x356 marker, 7 functions): between the Isle's
  Wasteland and Cloud Cuckooland; only Banjo-Kazooie may enter; it pulls
  the player in, rises with a pod shot and warps; it appears once the
  world opens (message 7) and repels everyone else.
- **Cannon** (0x47D, with its target pad 0x47E; 14 functions): fires the
  player along an arc to the pad of the same variant, with a camera that
  differs on the first use (flag `0x55D + variant`).
- **Onion platform** (0x47F, 6 functions): moves along a spline, carries
  and turns its rider, bobs when landed on, draws a z-probed shadow.

27 functions, all planned.

## 2. Contract (ids C…)

Random draws: C12/C16 (two `next_unit` per ray pair, the loop's order),
C23 (one `next_unit`).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Argument domain |
|---|---|---|---|---|---|---|
| C1 | bubble `func_80800000` (first update) | base height, prop point, warp row, flag 0x399, state, `target_pitch`/`target_yaw` := 0 | `first_prop_with_id_near_actor(0x299)`, `prop_position`; `current_map`; `world_unlocks::entrance_may_open(world, WorldIndex(7))` (`sujiggy_entrypoint_20`) → set 0x399; `cheat_active(0xB)` and not the director's `cutscene_runs(0x81)` (`glcutDll_entrypoint_19`); C3 (8, 1 or 4) | none | – | the two maps; elsewhere the row stays as constructed |
| C2 | bubble `func_80800124` | state, timer, block | C4 first; by state (§7) | none | – | states 1 to 9 (8: nothing) |
| C3 | bubble `func_808004DC` | timer, block, `target_pitch`, scale, ids bits 8..0 (saved retraces), flags 0x6CA | by state (§7); `start_animation` | none | the retrace count's low nine bits stored | 1, 3 to 9 |
| C4 | bubble `func_808008A8` | position y | `remap_cosine_eased(timer, 0, 5, 0, rise)` + base | none | – | the row 0 or 1 (O5: a row ≥ 2 panics on the index; the field holds 0 or 1) |
| C5 | bubble `func_8080090C` | block (duration ← argument), state | 7 → C3(9); 11 → the row's shot → C3(3); on Cloud Cuckooland with the shot and 0x504 clear: `send_to_actor_id(0x383, 11, shot)`'s result; else 2 | none | the duration converted int→float | other messages 0 |
| C6 | bubble `func_80800A10` (draw) | `target_pitch` (wobble timer, stepped), `target_yaw` (phase), activity bit 12 | `step_timer_or_expire`; `frame_delta`, `remap_clamped`; `camera_position`; `pitch_and_yaw_between_points`; `set_direction_from_angles`; `sin_degrees`, `cos_degrees`; `draw_bubble` | none | – | state 8: nothing |
| C7 | `chbubbleelevator_entrypoint_0` | – | – | none | – | – |
| C8 | cannon `func_80800000` [D] | – | `progress_flag(0x55D + variant)`: its result passes (asm checked) | none | – | variants as placed |
| C9 | cannon `func_80800028` [D] | – | `set_progress_flag(0x55D + variant)` | none | no result | – |
| C10 | cannon `func_80800050` [D] | – | `player_sense::player_in_territory(world, actor)` (`func_8010C500`; the caller's actor passes, asm checked); `PlayerWorld::in_state_traits_400000(main)` (`func_800F64DC`) | none | – | – |
| C11 | cannon `func_808000A4` | – | `slot_emitter(0x1A)`, `player_position_of`, `run_particle_script` | none | – | – |
| C12 | cannon `func_8080010C` (first update) | aim, lifecycle bit 19 | `props_with_id(0x47E, 20)`; `kit::util::assign_territory_here` (`subaddieDll_entrypoint_1`) false → delete by marker; the prop whose variant matches: point, move 70 back along the yaw, 60 up; none → delete; C16 | none | – | up to 20 props |
| C13 | cannon `func_80800228` | state, `target_yaw` (timer), bit 20 | by state (§7) | none | – | 1 to 6 |
| C14 | cannon `func_80800544` | block 0, aim, player start, `target_pitch` (retraces, word), bit 19 | by state (§7); `play_animation` | **4: `sqrtf` of a positive value only** | the retrace count in `target_pitch`'s bits | first use and not |
| C15 | cannon `func_808008B0` | block 0 | `used_before`; `pod::main_set_pod_pose` (`capod_entrypoint_1`; not on `CameraWorld` yet, see the record of the plan check) from the block or the player's position along the line | **the ratio of two squared distances (the divisor 0 when the cannon stands on its aim point: NaN → the `lerp`'s arithmetic, then the camera)** | – | Q-5a4-9 |
| C16 | cannon `func_808009B8` [D: no result] | block 0 | per pair: `next_unit`, `set_direction`, `add`, `map_segment_hit` ×2 until one misses | none | the loop runs on while every ray hits (the step's `i32` wraps after 2³¹ pairs) | the map's geometry |
| C17, C21 | `chfantasycannon_entrypoint_0`, `chfantasycannon_entrypoint_1` | – | – | none | – | – |
| C18 | target `func_80800B84` [D] | – | `standard_draw` with the hook's own arguments (asm: they pass through) | none | – | – |
| C19 | target `func_80800BA4` [D] | rotation z := 0 | variant 0x38: `mark_for_deletion` (the actor passes through) | none | – | – |
| C20 | target `func_80800BDC` | timer, bit 20 | `PartyWorld::player_standing_on(marker) -> PlayerSlot` (`_plsu_entrypoint_3`); off and timer expired and bit 20 clear: sound, timer 0.5; bit 20 := off | none | – | – |
| C22 | onion `func_80800000` | word 0 (probe) | two copies; `map_segment_hit`; no probe → `OcclusionWorld::register_probe`, `set_probe_tolerance(300)`; `set_probe_position(ground)` | none | the probe's low byte is the handle | no hit: the point below stays 1400 down |
| C23 | onion `func_808000BC` (first update) | behaviour bit 4, bits 19, 20, words 3, 4, 7 | `paths::follower::has_path(world, actor, false)` (`func_8010568C`) → `release_path_follower`; `fmod`, `remap_clamped`; `paths::find::find_path_at_point` (`glsplinefind_entrypoint_3`); `path_position` ×2; `is_near(200)` → `paths::registry::set_path_start` (`func_800D8648`); `start_animation(2)`; always C22; `set_animation_timer(next_unit)` | **`(s32)` of word 7 twice** (finite: an index) | the variant divided as integers by 10 | no follower: only C22 and the timer |
| C24 | onion `func_80800254` | words 3 to 7, bits 19, 20, `target_yaw`, position, presentation bits 23..20 (saved retraces) | `player_standing_on`; first landing: save retraces, `EngineWorld::frame_pacing_mut().set_min_retraces(4)` (`func_80015178`), bob 3 s; `movement_class` ≠ 0xC → `StateMachineWorld::hit` with 4 from the marker (`func_800F79DC`); rider: offset; left: restore; state 2: the spline step (§7); bob; rider's yaw and position; word 5 := rider as a float; word 4 := C22 | **`(s32)` of word 7** | – | rider −1 or a slot |
| C25 | onion `func_80800624` (draw) | words 0, 4 | `OcclusionWorld::probe_visibility` → `draw_model_at(0x637, …)`; `standard_draw` | none | – | – |
| C26 | onion `func_808006E0` (on_remove) | word 0 | `OcclusionWorld::unregister_probe(low byte)`; word := 0 | none | – | – |
| C27 | `chfantasyonion_entrypoint_0` | – | – | none | – | – |

## 3. State

- Bubble: local block `BubbleElevatorState` (T3, the header's struct);
  `target_pitch` (wobble timer) and `target_yaw` (wobble phase) as
  floats; `timer`; ids bits 8..0 (`kind_value`: saved retraces);
  presentation bits 23..20 (`kind_index`: the warp row; not on main,
  W-3); activity bit 12 (`ActivityFlags::drawn_this_frame`) := drawn; flags 0x399, 0x6CA, 0x6EA, 0x504.
- Cannon: local `CannonState` (T6), data block 0 `CannonCamera` (T7,
  0x24 bytes, the descriptor's size); `target_pitch` (saved retraces as a
  word, Q-5-4 (a)); `target_yaw` (timer); lifecycle bits 19 (holds the
  pod camera, Q-5a4-7; `LifecycleFlags::kind_latch_2` (PS-1; provisional, D-W5-8)) and 20 (PS-1's
  `kind_latch`). Target pad: `timer`, bit 20,
  rotation z.
- Onion: local `OnionState` (T8); presentation bits 23..20 (saved
  retraces, 4 bits: the count is 1 to 4 in practice — the store keeps the
  low 4 bits, O1-like); lifecycle bits 19 (loops) and 20 (forwards);
  behaviour bit 4 (`alternative_update`, stage F) := 0; `target_yaw`.
- ROM: `BubbleElevatorData` (T1, T2). The cannon's and onion's tables
  are code constants or the descriptor's.

## 4. Types (ids T…)

T1 `BubbleWarp`, T2 `BubbleElevatorData` [fixed K6]; T3
`BubbleElevatorState`, T6 `CannonState`, T7 `CannonCamera`, T8
`OnionState` [fixed]; T4 the bubble's `states`, T5 `messages::APPEAR`
(7, a module constant, P1-01 rule 2) and 0x0B as `Message::SHOT_END`
(P1-03; was `POD_SHOT_DONE`; not in main's catalogue yet: added by 5a-2
U2 or K0c) [fixed]. The cannon's and the onion's states
are literals of `AnimationIndex` (1 to 6, 2).

## 5. Functions (ids F…)

Declarations: `src/bubble_elevator.rs`, `src/cannon.rs`,
`src/onion_platform.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1–F7 | bubble `_0000`, `_0124`, `_04DC`, `_08A8`, `_090C`, `_0A10`, `entrypoint_0` | `first_update`, `update`, `enter_state`, `raise`, `on_message`, `draw`, `bubble_elevator_entry`/`_info` | hooks, fn, kind | C1–C7 | fixed |
| F8–F11 | cannon `_0000`, `_0028`, `_0050`, `_00A4` | `used_before`, `mark_used`, `player_ready`, `smoke_at_player` | fn | C8–C11 | fixed |
| F12–F16 | cannon `_010C`, `_0228`, `_0544`, `_08B0`, `_09B8` | `first_update`, `update`, `enter_state`, `update_camera`, `find_free_view` | hooks, fn | C12–C16 | fixed |
| F17 | `chfantasycannon_entrypoint_0` | `cannon_entry`/`_info` | kind | C17 | fixed |
| F18–F21 | `_0B84`, `_0BA4`, `_0BDC`, `entrypoint_1` | `target_draw`, `target_first_update`, `target_update`, `target_entry`/`_info` | hooks, kind | C18–C21 | fixed |
| F22–F27 | onion `_0000`, `_00BC`, `_0254`, `_0624`, `_06E0`, `entrypoint_0` | `probe_ground`, `first_update`, `update`, `draw`, `on_remove`, `onion_platform_entry`/`_info` | fn, hooks, kind | C22–C27 | fixed |

27 planned; none merged, split, deferred or dropped. O6: F16 and F9
return nothing (the C's missing results); F22 returns the height (as the
C). O7: the C's order everywhere.

## 6. The cut

Three files, one per module of the mapping (about 250, 330 and 200 lines
of Rust). One plan: the three share the pacing, the pod and the
activity radius (`kit::util::reset_activity_radius`), and nothing else.

## 7. Idioms

- **Bubble (C2, C3):** 1 ride up (5 s; the loop's volume eased by the
  row; the player placed at the bubble every frame) → 2 at the top; 3
  the exit (flag 0x6CA cleared, the player fired up from the prop point,
  repel 2 s, wobble 3 s, music off) → 4; 4 waits: inside the territory a
  Banjo-Kazooie pair enters (5), anyone else is warned once (flag 0x6EA,
  text 0x1229) and repelled; 5 waits for the player within 50 → 6; 6 the
  entry (flag 0x6CA set, the entry shot, pacing 3) counts up to 4.75 → 7;
  7 warps by the row (`warp_to`), sound and music off, then 1 at once; 9
  grows in over the duration, then sets 0x399 and waits. Entering 1 and 6
  saves the retrace count and sets 3; entering 4 restores it when saved.
  Entering 1, 5 and 9 clears the activity radius
  (`kit::util::reset_activity_radius(world, actor, true)`, Q-5a4-10);
  entering 4 restores the descriptor's (`false`).
- **Cannon (C13, C14):** 1 idle (ready → 3; else repel); 2 a short wait
  → 3; 3 the firing animation: the player pulled along an arc from its
  start to the barrel until 0.3 of the animation, the control mask pushed
  at 0.16, sounds at 0.01 and 0.47, at 0.47 → 4; 4 the flight (smoke past
  half, the mask popped once, interrupt 140 each frame) until the
  animation stops → 5; 5 landing until the player is stable → 6; 6 a
  quarter second, restores the pacing, marks the cannon used, restores
  0x40E's prop flag → 1. Entering 1 restores the activity radius
  (Q-5a4-10), leaves the pod camera when held. Entering 3 clears 0x40E's
  prop flag (flag 0x1E1), clears the activity radius, takes the pod
  camera (first use: from the player's camera), freezes input, saves the
  pacing and sets 4. Entering 4 fires
  the player: first use a fixed throw to the aim plus 1250 at 45°; later
  the speed from the height (`sqrtf`) with gravity −800.
- **Onion (C24):** state 2: the move timer counts down; at 0 the
  direction flips unless the path loops; the spline parameter eased by
  direction; the yaw target from the step; `Rotation::turn_yaw_damped` (`func_80102BAC`). The bob after a landing: 3 s of a damped sine.
- R-motion does not apply: none of the three moves by the physics steps.

## 8. Names (ids N…)

- **N1** private views: bubble `warp_row` (`kind_index`),
  `saved_retraces` (`kind_value`); cannon `holds_camera` (bit 19),
  `latch` (bit 20; the pad reads it as "nobody stood on me"),
  `saved_retraces` (`target_pitch`'s word); onion `saved_retraces`
  (`kind_index`), `loops` (bit 19), `forwards` (bit 20).
- **N2** `kit::util::reset_activity_radius(world, actor, everywhere)`
  (main's name; was the stand-in `KitActivityWorld::clear_activity_radius`)
  is `subaddieDll_entrypoint_4` (5-0: `kit::util`; read in the decomp:
  `clear` zeroes the activity word's radius halfword, else the kind
  descriptor's radius is restored). The one name of the entry point
  (P2-25; 4a's `kit::util`, W-7, on main).
- **N3** flags and ids as constants beside the kinds (0x299, 0x383,
  0x399, 0x504, 0x6CA, 0x6EA, 0x55D, 0x1E1, 0x40E, 0x47E, 0x637).

## 9. For the specification and the adapter

- Spec: the three rides' state machines, the pacing they set and
  restore, the bubble's appearance with the world, the cannon's two throws.
- Adapter: the three local blocks; the cannon's block 0; the saved
  retraces in three different fields (by kind).
- The VI pacing: `EngineWorld::frame_pacing_mut()` (`FramePacing`; was
  4d L1's `PacingWorld`, which main does not have).
- Main's items for calls §2 names only by state (plan check 2026-12-19):
  the pod (`capod`): `pod::main_enter_pod(target, PodOwner, PodFlags)`
  (2), `main_leave_pod(keep_view)` (3), `main_set_pod_camera_kind` (8),
  `main_enter_pod_with_node_camera` (13), `main_set_pod_pose` (1);
  `CameraWorld` has 8 and 13 in main's shape, 2 and 3 only as the
  provisional `enter_pod(i32, i32, u32)` and `leave_pod(bool)`, and no
  method for 1 (missing, see the record). The player: `fire_to`,
  `send_interrupt`, `set_input_frozen_of`, `is_stable`, `place`, the
  control mask `PartyWorld::push_control_mask` / `pop_control_mask`.
  Sounds: `play_packed` (`func_800C3F48`) is not on `SoundWorld` yet
  (5a-1's M5). `warp_to` is `world::transit::goto::warp_to(world, MapId,
  exit)`; the bubble's draw `bt_render::effects::bubble::draw_bubble`.

## 10. Considered and rejected

- One shared "ride" helper for the save/restore of the pacing: the three
  kinds keep the count in three fields and restore under different tests.
- The cannon's `used_before` returning `GameFlag`: the C tests the flag.

## 11. Open questions

- **Q-5a4-9 (DEVIATIONS candidate).** C15 divides two squared distances;
  a cannon whose aim point equals its position makes 0/0 (NaN) and the
  camera gets NaN coordinates (no stop: the oracle traps only on ordered
  compares with NaN, which `lerp` does not do). Recommend: keep the
  arithmetic (IEEE), no panic; the specification states it.
  **Answered (2026-12-12, P1-13):** as planned: reproduced (IEEE), no
  panic; the specification states it.
- (Q-5a4-7, raised in U2, covers bit 19 here too; Q-5a4-10, raised in
  U4, names the activity radius's entry point, main's
  `kit::util::reset_activity_radius`.)

## 12. Checks

- [x] 27 functions; three [D] K&R helpers read in the assembly (C8, C10).
- [x] Pacing through `FramePacing`; the shadow's probe through
  `OcclusionWorld` (ARCHITECTURE §4.8).
- [x] No data values quoted (the warp rows are T1).
- [x] Compiled: `cargo check` of `workers/p5/g5a4` (the three files), no errors.
- [ ] Not checked: `_gspropctrl_entrypoint_11`'s point when the bubble's
  prop is missing (the block keeps its zeroed point: no stop).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: K0a, PS-1, PS-2.
- **PC-5a4-2 (D-W5-28).** This unit adds `CameraWorld::main_set_pod_pose` and realigns the provisional `enter_pod`, `leave_pod`, `start_fixed_camera` to `pod.rs`'s `main_enter_pod`, `main_leave_pod`, `main_enter_pod_with_fixed_camera`, with their call sites.
- **M8 (D-W5-19).** `play_packed_sound` is PS-2's. 0x0B is `Message::SHOT_END` (PS-1).
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
