# Plan 5a-4 U3: the rides that launch or carry the player — `interactables::bubble_elevator`, `::cannon`, `::onion_platform` (from `ch/bubbleelevator.c`, `ch/fantasy/cannon.c`, `ch/fantasy/onion.c`, decomp `dd255b2`)

## 1. Summary

Three kinds that take the player and change the frame pacing while they
do (ARCHITECTURE §4.8: the VI retrace count, `func_80015178` /
`func_80015184`, through 4d L1's `PacingWorld`):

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
| C1 | bubble `func_80800000` (first update) | base height, prop point, warp row, flag 0x399, state, `target_pitch`/`target_yaw` := 0 | `first_prop_with_id_near_actor(0x299)`, `prop_position`; `current_map`; `world_opening_due(7)` → set 0x399; `cheat_active(0xB)` and not `cutscene_runs(0x81)`; C3 (8, 1 or 4) | none | – | the two maps; elsewhere the row stays as constructed |
| C2 | bubble `func_80800124` | state, timer, block | C4 first; by state (§7) | none | – | states 1 to 9 (8: nothing) |
| C3 | bubble `func_808004DC` | timer, block, `target_pitch`, scale, ids bits 8..0 (saved retraces), flags 0x6CA | by state (§7); `start_animation` | none | the retrace count's low nine bits stored | 1, 3 to 9 |
| C4 | bubble `func_808008A8` | position y | `remap_cosine_eased(timer, 0, 5, 0, rise)` + base | none | – | the row 0 or 1 (O5: a row ≥ 2 panics on the index; the field holds 0 or 1) |
| C5 | bubble `func_8080090C` | block (duration ← argument), state | 7 → C3(9); 11 → the row's shot → C3(3); on Cloud Cuckooland with the shot and 0x504 clear: `send_to_actor_id(0x383, 11, shot)`'s result; else 2 | none | the duration converted int→float | other messages 0 |
| C6 | bubble `func_80800A10` (draw) | `target_pitch` (wobble timer, stepped), `target_yaw` (phase), activity bit 12 | `step_timer_or_expire`; `frame_delta`, `remap_clamped`; `camera_position`; `pitch_and_yaw_between_points`; `set_direction_from_angles`; `sin_degrees`, `cos_degrees`; `draw_bubble` | none | – | state 8: nothing |
| C7 | `chbubbleelevator_entrypoint_0` | – | – | none | – | – |
| C8 | cannon `func_80800000` [D] | – | `progress_flag(0x55D + variant)`: its result passes (asm checked) | none | – | variants as placed |
| C9 | cannon `func_80800028` [D] | – | `set_progress_flag(0x55D + variant)` | none | no result | – |
| C10 | cannon `func_80800050` [D] | – | `in_territory(actor)` (the caller's actor passes, asm checked); `ready_to_fire(main)` | none | – | – |
| C11 | cannon `func_808000A4` | – | `slot_emitter(0x1A)`, `player_position_of`, `run_particle_script` | none | – | – |
| C12 | cannon `func_8080010C` (first update) | aim, lifecycle bit 19 | `props_with_id(0x47E, 20)`; `route_at_position` false → delete by marker; the prop whose variant matches: point, move 70 back along the yaw, 60 up; none → delete; C16 | none | – | up to 20 props |
| C13 | cannon `func_80800228` | state, `target_yaw` (timer), bit 20 | by state (§7) | none | – | 1 to 6 |
| C14 | cannon `func_80800544` | block 0, aim, player start, `target_pitch` (retraces, word), bit 19 | by state (§7); `play_animation` | **4: `sqrtf` of a positive value only** | the retrace count in `target_pitch`'s bits | first use and not |
| C15 | cannon `func_808008B0` | block 0 | `used_before`; `set_pod_view` from the block or the player's position along the line | **the ratio of two squared distances (the divisor 0 when the cannon stands on its aim point: NaN → the `lerp`'s arithmetic, then the camera)** | – | Q-5a4-9 |
| C16 | cannon `func_808009B8` [D: no result] | block 0 | per pair: `next_unit`, `set_direction`, `add`, `map_segment_hit` ×2 until one misses | none | the loop runs on while every ray hits (the step's `i32` wraps after 2³¹ pairs) | the map's geometry |
| C17, C21 | cannon `entrypoint_0`, `_1` | – | – | none | – | – |
| C18 | target `func_80800B84` [D] | – | `standard_draw` with the hook's own arguments (asm: they pass through) | none | – | – |
| C19 | target `func_80800BA4` [D] | rotation z := 0 | variant 0x38: `mark_for_deletion` (the actor passes through) | none | – | – |
| C20 | target `func_80800BDC` | timer, bit 20 | `player_standing_on(marker)`; off and timer expired and bit 20 clear: sound, timer 0.5; bit 20 := off | none | – | – |
| C22 | onion `func_80800000` | word 0 (probe) | two copies; `map_segment_hit`; no probe → `new_probe`, tolerance 300; `set_probe_position(ground)` | none | the probe's low byte is the handle | no hit: the point below stays 1400 down |
| C23 | onion `func_808000BC` (first update) | behaviour bit 4, bits 19, 20, words 3, 4, 7 | `has_path_follower(0)` → `release_path_follower`; `fmod`, `remap_clamped`; `path_near`; `path_position` ×2; `is_near(200)` → `close_path`; `start_animation(2)`; always C22; `set_animation_timer(next_unit)` | **`(s32)` of word 7 twice** (finite: an index) | the variant divided as integers by 10 | no follower: only C22 and the timer |
| C24 | onion `func_80800254` | words 3 to 7, bits 19, 20, `target_yaw`, position, presentation bits 23..20 (saved retraces) | `player_standing_on`; first landing: save retraces, `set_min_retraces(4)`, bob 3 s; `movement_class` ≠ 0xC → `hit_from_actor(4)`; rider: offset; left: restore; state 2: the spline step (§7); bob; rider's yaw and position; word 5 := rider as a float; word 4 := C22 | **`(s32)` of word 7** | – | rider −1 or a slot |
| C25 | onion `func_80800624` (draw) | words 0, 4 | `probe_visibility` → `draw_model_at(0x637, …)`; `standard_draw` | none | – | – |
| C26 | onion `func_808006E0` (on_remove) | word 0 | `release_probe(low byte)`; word := 0 | none | – | – |
| C27 | `chfantasyonion_entrypoint_0` | – | – | none | – | – |

## 3. State

- Bubble: local block `BubbleElevatorState` (T3, the header's struct);
  `target_pitch` (wobble timer) and `target_yaw` (wobble phase) as
  floats; `timer`; ids bits 8..0 (`kind_value`: saved retraces);
  presentation bits 23..20 (`kind_index`: the warp row); activity bit 12
  (`frame_flag`, stage F) := drawn; flags 0x399, 0x6CA, 0x6EA, 0x504.
- Cannon: local `CannonState` (T6), data block 0 `CannonCamera` (T7,
  0x24 bytes, the descriptor's size); `target_pitch` (saved retraces as a
  word, Q-5-4 (a)); `target_yaw` (timer); lifecycle bits 19 (holds the
  pod camera, Q-5a4-7) and 20 (`kind_latch`). Target pad: `timer`, bit 20,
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
(7, a module constant, P1-01 rule 2) and 0x0B as 4a's `SHOT_END`
(P1-03; was `POD_SHOT_DONE`) [fixed]. The cannon's and the onion's states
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
activity radius (`KitActivityWorld`), and nothing else.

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
  (`KitActivityWorld::clear_activity_radius(true)`, Q-5a4-10); entering 4
  restores the descriptor's (`false`).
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
  direction; the yaw target from the step; `turn_yaw` (5a: `func_80102BAC`,
  4a g1). The bob after a landing: 3 s of a damped sine.
- R-motion does not apply: none of the three moves by the physics steps.

## 8. Names (ids N…)

- **N1** private views: bubble `warp_row` (`kind_index`),
  `saved_retraces` (`kind_value`); cannon `holds_camera` (bit 19),
  `latch` (bit 20; the pad reads it as "nobody stood on me"),
  `saved_retraces` (`target_pitch`'s word); onion `saved_retraces`
  (`kind_index`), `loops` (bit 19), `forwards` (bit 20).
- **N2** `KitActivityWorld::clear_activity_radius(actor, clear)` stands
  for `subaddieDll_entrypoint_4` (5-0: `kit::util`; read in the decomp:
  `clear` zeroes the activity word's radius halfword, else the kind
  descriptor's radius is restored). The one name of the entry point
  (P2-25; 4a's `kit::util`, wave-4 change: work item W-7). Declared in
  `src/ext.rs`.
- **N3** flags and ids as constants beside the kinds (0x299, 0x383,
  0x399, 0x504, 0x6CA, 0x6EA, 0x55D, 0x1E1, 0x40E, 0x47E, 0x637).

## 9. For the specification and the adapter

- Spec: the three rides' state machines, the pacing they set and
  restore, the bubble's appearance with the world, the cannon's two throws.
- Adapter: the three local blocks; the cannon's block 0; the saved
  retraces in three different fields (by kind).
- The VI pacing: `PacingWorld` (4d L1 `outside.rs`; ARCHITECTURE §4.8's
  frame-pacer hook is that trait).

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
  U4, names `KitActivityWorld`.)

## 12. Checks

- [x] 27 functions; three [D] K&R helpers read in the assembly (C8, C10).
- [x] Pacing through `PacingWorld`; the shadow's probe through
  `OcclusionWorld` (ARCHITECTURE §4.8).
- [x] No data values quoted (the warp rows are T1).
- [x] Compiled: `cargo check` of `workers/p5/g5a4` (the three files), no errors.
- [ ] Not checked: `_gspropctrl_entrypoint_11`'s point when the bubble's
  prop is missing (the block keeps its zeroed point: no stop).
