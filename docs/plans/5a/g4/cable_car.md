# Plan 5a-4 U4: the two lifts that carry the player between maps or ends — `interactables::cable_car`, `interactables::dumbwaiter_lift` (from `ch/cablecar.c`, `ch/dumbwaiterlift.c`, decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

## 1. Summary

- **Cable car** (0x33E, 18 functions with its switch): Witchyworld's car
  on a straight line between two ends. It needs the power (flag 0xD4, set
  by the switch 0x33F it carries: a 5a-2 switch bound to that flag); then
  Banjo-Kazooie may ride it up and down. Each ride is a 5c-6 sub game
  shot; the repeat rides skip the middle of the line by a cut; the car
  sways (`bt_core::math::wave`), creaks, fades in across the middle.
- **Dumbwaiter lift** (0x3E0, 17 functions): Grunty Industries' lift
  between five floors. Only the washing machine may use it (anyone else
  hears the tannoy); a 4d L4 option menu lists the other floors; the lift
  sinks or rises 150 units and warps to the chosen floor's map, where the
  copy there rises or sinks into place.

35 functions, all planned.

## 2. Contract (ids C…)

No random draw but C6's `chance(0.8)` (one per crossing).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Argument domain |
|---|---|---|---|---|---|---|
| C1 | car `func_80800018` (update) | block 0, state, word 4, marker +0x28 bit 12 := 0 | C5, C7; by state (§7); C14(riding); C10 | none | – | states 1 to 7 |
| C2 | car `func_808002E0` (first update) | block 0 (start := position, end := the code's point, progress, sway), word 4 := 0, activity bit 14 on map 0x124 | `sub_game_start(0)` (`susubgame_entrypoint_0`, 5c-6's free function; main's `subsystems/minigame.rs` is still empty); map 0x124: `clear_prop_flag`, inactive (`ActivityFlags::set_active(false)`); `progress_flag(0x67E)`, `(0xD4)`; C8 with 0, 1 or 0.1; state 2 or 3 (3: `kit::util::reset_activity_radius(…, true)`); `Wave::new(100, 15)` | none | the line's end as whole units | the three flag cases |
| C3 | car `func_80800424` (message hook) | marker bit 12 | `AFTER_LOOP` → C15; `DIALOG_ENDED` → C12; `PRE_DRAW` → C4; `ACTIVATED` on map 0xD6 → `defer_message(0)`; `STOOD_ON_TALK` (0x91; was `PLAYER_ON`) → bit 12; reply 1, else 0 | none | – | – |
| C4 | car `func_808004EC` [D] | – | the alpha from the progress (0 below 0.4, 255 above 0.6, else `(s32)remap`); `standard_pre_draw`, then the model settings' `set_fade_color` (`func_800DF6BC`; game-core reaches it today only as the exploder's `set_light_group`) | none (`(s32)` of a value in 0..255) | – | – |
| C5 | car `func_80800598` | sway, pitch | `Wave::update`, `sample(−5, 5)` → pitch | none | – | – |
| C6 | car `func_808005E0` | – | `has_crossed_any(creak_points)` and `chance(0.8)` → `play_one_shot(low or high by progress < 0.5)` | none | – | – |
| C7 | car `func_8080069C` | – | moving (4, 5, 6) or the loop source (+0x5F) → `update_loop_sound(moving)` | none | – | – |
| C8 | car `func_8080070C` | block 0 progress, position | clamp to 0..1 (clamped → true); short→float of both ends; `lerp` | none | – | any float; NaN passes the clamps (no stop: compares with NaN do not trap on the oracle; R-arith) |
| C9 | car `func_808007C8` | word 4, marker +0x28 bit 13 | `reset_activity_radius(…, true)`, `model_of`, `framework::model::set_model_hold(true)` (`func_80103D48`); mode 2 and `replace_progress_flag(0xBF, true)` → 3; 3: `run_group_shot(0x2F, 0x10010)`; 4: `(0x2E, 0x10010)`; else: `frame_pacing_mut().set_min_retraces(3)`, bit 13, `run_shot(0x1D or 0x21, 0x10070)`; `start_animation(next)` | none | – | modes 1 to 4 |
| C10 | car `func_80800914` [D] | lifecycle bit 19, progress | mode 3 past 0.15 / mode 4 below 0.85, once: C8(0.85 / 0.15), bit 19, `run_group_shot` (`susubgame_entrypoint_8`, 5c-6; entry 6 is `run_shot`), `place` at the car + offset, `PlayerWorld::set_ideal_rotation` (`func_800F8444`; was `set_facing`) | none | – | modes 3, 4; others nothing |
| C11 | car `func_80800AF4` | bit 13, word 4, bit 19 | `reset_activity_radius(…, false)`, `set_model_hold(false)` (`func_80103D70`), `start_animation`; bit 13 → `frame_pacing_mut().set_min_retraces(2)` | none | the pacing restored to the literal 2, not a saved count | – |
| C12 | car `func_80800B74` [no result] | – | `progress_flag(0x67E)` → state 3 and `reset_activity_radius(…, true)`, else 2 | none | the C's missing result (O6) | – |
| C13 | car `func_80800BD0` | state, flag 0x67F | `main_player`; `is_present`, bit 12, `is_stable`; 0x67F clear: `kit::talk::start_dialog(0x10BA)` (`subaddiedialog_entrypoint_11`), state 7, set 0x67F; `bt_input` `hold_frames(0, 1) == 1` (`func_80016B30`); `PlayerWorld::looks_in_first_person` (`func_800F6B40`); `can_talk_on_button(all, 0)`; `transformation_of == 1` else `start_dialog(0x10B9)`, state 7 | none | – | – |
| C14 | car `func_80800D14` | the switch's pitch, position | partner set: `actor_of_marker`, copy, `sync_marker_rotation`, `reset_activity_radius(switch, car's radius ≠ 0)`; `PlayerWorld::in_class_2` (`func_800F6C88`), `push_out_of_sphere(…, 0, 80)`, riding → `StateMachineWorld::push` from the marker with 0xA (`func_800F76B0`) | none | the car's raw radius as the argument | partner none: nothing |
| C15 | car `func_80800DC8` [D] | partner | `spawn_at_actor(0x33F)`; `set_scale`; `reset_activity_radius(…)`; pitch | **the spawn returns none: the C writes through a null pointer** | – | Q-5a1-15: panic |
| C16 | `func_80800E30` (switch first update) [no result] | the switch's block | 5a-2 `bind_flag(0xD4)`, `deactivate_when_pressed` (the switch library part, `chswitch_entrypoint_6`, `_7`, `_9`, `_10` in the C: K0c ports it, not on main yet) | none | – | – |
| C17, C18 | `chcablecar_entrypoint_0`, `chcablecar_entrypoint_1` | – | – | none | – | – |
| C19 | lift `func_8080000C` [D] | words 4 to 6 | `set_target_classes(2)` (`func_8010A828`, a `DrawLayerMask`) | none | – | – |
| C20 | lift `func_80800044` (update) | timer, position, kind value | loop sound (states 2, 6); by state (§7) | **6: the floor table at `current_floor()` and at the kind value** | the kind value read as 9 bits | a map that is no floor: panic (O5) |
| C21 | lift `func_80800268` [D, no result] | – | state 6: `start_letterbox_closing(0, 0)` (`func_800C53EC`); block 0: `option_menu::destroy_option_menu` (`gcnewoption_entrypoint_6`) | none | – | – |
| C22 | lift `func_808002C0` (message hook) | state | `DIALOG_ENDED` → C34, state 1; `ACTIVATED` → C24; `OPTION_EVENT` → C27 with the reply's menu | none | – | – |
| C23 | lift `func_8080035C` [D] | – | layer 3: state 4 → `draw_option_menu`; other layers: the standard draw | none | – | layer 3, other states: nothing drawn |
| C24 | lift `func_808003C4` [D] | words 0 to 6, position, timer, state | `main_player`, `map_entrance`, C30; the floor's entrance matches: C31, offset ±150, `force_state(1)`, `place`, `set_rotation`, `pod::main_enter_pod_with_fixed_camera(track, target, node, PodFlags) -> bool` (`capod_entrypoint_21`; `CameraWorld` has only the provisional `start_fixed_camera(i32, i32, i32, u32)`) | **the floor table at `current_floor()`** | – | panic on no floor (O5) |
| C25 | lift `func_808004E8` [D] | the menu | `set_title_cycle`, `set_box_layout`, `set_title_portrait` | none | – | – |
| C26 | lift `func_80800560` | the menu | per floor but this map's: `set_option_text(floor + 10)`, `OptionMenu::set_off` (`gcnewoption_entrypoint_21`), `set_option_portrait(row byte)` | none | – | – |
| C27 | lift `func_80800608` [D] | words, kind value, timer, state | 0: C26; 2: C34, state 5; 3: C32, C30, offset, state 6, `move_to`, `PlayerWorld::set_ideal_rotation`, C34, pod (`main_release_pod`, `capod_entrypoint_22`), `reset_activity_radius(…, true)` | **3: the table at `current_floor()`** | kind value := the floor (−1 stores 0x1FF) | panic on no floor |
| C28 | lift `func_80800770` | state | `talk_button(position, 0x50, 0)` (kit `subaddiedialog_entrypoint_4`) nonzero; not the washing machine (`main_player_has_transformation_in(0x40)`): `announce` (`chmrtannoy_entrypoint_0`, 5d-1's `TannoyWorld`), C33, `start_dialog(0x133F)`, state 7; else state 3 | none | – | – |
| C29 | lift `func_80800804` | block 0 | `option_menu::create_option_menu(world, actor, 0, OptionHandler::ForwardOthers, Some(OptionHandler::MessageOwner), 0x184E)` (`gcnewoption_entrypoint_4`; was the stand-in `create_option_menu_with`), `set_option_count` and `set_visible_count` 4, `set_mode(0)`, C25, `start`; state 4; C33; `set_target_classes(0xA)` | none | – | – |
| C30–C32 | lift `func_808008B4`, `func_8080094C`, `func_808009B8` | flags | `current_map`; `progress_flag` / clear; the selection's floor | none | −1 → `None` | – |
| C33, C34 | lift `func_80800A8C` [D, no result], `func_80800B40` [D] | lifecycle bit 20 (`kind_latch` (provisional, D-W5-8)) | the dialog camera on / off (§7): `pod::main_enter_pod` (2), `main_set_pod_camera_kind` (8), `main_set_dialog_shot` (7), `main_set_dialog_participant_rotation` (11), `dialog::camera::place_at_player`; off: `main_leave_pod` (3) | none | – | – |
| C35 | `chdumbwaiterlift_entrypoint_0` | – | – | none | – | – |

## 3. State

- Car: local `CableCarState` (word 4 the ride's mode); data block 0
  `CableCarBlock` (0x44 bytes: ends at +0, +6; progress +0xC; the sway
  +0x10 is a `bt_core::math::wave::Wave` (28 bytes, the port's type);
  the sub game +0x2C, 5c-6 T16); the marker word +0x28 bits 12
  (`STOOD_ON_TALK` this frame; no view on main) and 13 (the car set the pacing; no view on main
  either); lifecycle
  bit 19 (the cut was done, Q-5a4-7); `partner` (+0x3C, Q-5-5) the switch;
  the activity word's radius (Q-5a4-10); pitch (the sway). The switch: 5a-2's
  `Switch` as its local block.
- Lift: local `DumbwaiterState` (T3: words 0..2 the ride's end, 4..6 its
  start); `timer`; ids bits 8..0 (`kind_value`: the destination floor);
  lifecycle bit 20 (`LifecycleFlags::kind_latch` (PS-1; provisional, D-W5-8): holds the dialog camera); data block 0
  the 4d L4 `OptionMenu` (P1-15); flags `0xA09` to `0xA0D` (the rows').
- ROM: `CableCarData` (T1: crossing points, two creaks, the loop),
  `DumbwaiterData` (T1, T2: the five floor rows, two sounds) [fixed K6].

## 4. Types (ids T…)

Car: T1 `CableCarData`, T2 `CableCarState`, T3 `CableCarBlock`, T4
`states`, T5 `modes`, T6 `messages` (`AFTER_LOOP` 0x3D, `STOOD_ON_TALK`
0x91 (was `PLAYER_ON`), `DIALOG_ENDED` 0x2E, `PRE_DRAW` 0x1F: the earlier plans' names). Lift: T1
`DumbwaiterFloor`, T2 `DumbwaiterData`, T3 `DumbwaiterState`, T4
`states`, T5 `messages` (`DIALOG_ENDED`, `OPTION_EVENT` 0x20, 4d L4 C8's
message). All fixed. The car's creak list drops the C's end marker (a
`Vec<f32>`; `Wave::has_crossed_any` takes a slice).

## 5. Functions (ids F…)

Declarations: `src/cable_car.rs`, `src/dumbwaiter_lift.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1–F3 | car `_0018`, `_02E0`, `_0424` | `update`, `first_update`, `on_message` | hooks | C1–C3 | fixed |
| F4–F8 | `_04EC`, `_0598`, `_05E0`, `_069C`, `_070C` | `pre_draw`, `sway`, `creak`, `motor_sound`, `set_progress` | fn | C4–C8 | fixed |
| F9–F13 | `_07C8`, `_0914`, `_0AF4`, `_0B74`, `_0BD0` | `start_ride`, `mid_ride`, `end_ride`, `after_talk`, `may_ride` | fn | C9–C13 | fixed |
| F14, F15 | `_0D14`, `_0DC8` | `carry_switch`, `spawn_switch` | fn | C14, C15 | fixed |
| F16 | `_0E30` | `switch_first_update` | hook | C16 | fixed |
| F17, F18 | `chcablecar_entrypoint_0`, `_1` | `cable_car_entry`/`_info`, `cable_switch_entry`/`_info` | kind | C17, C18 | fixed |
| F1–F4 (lift) | `_000C`, `_0044`, `_0268`, `_02C0` | `first_update`, `update`, `on_remove`, `on_message` | hooks | C19–C22 | fixed |
| F5–F11 | `_035C`, `_03C4`, `_04E8`, `_0560`, `_0608`, `_0770`, `_0804` | `draw`, `arrive`, `style_menu`, `fill_menu`, `on_menu_event`, `wait_for_player`, `open_menu` | hook, fn | C23–C29 | fixed |
| F12–F14 | `_08B4`, `_094C`, `_09B8` | `current_floor`, `take_origin_floor`, `floor_of_selection` (`Option<usize>`) | fn | C30–C32 | fixed |
| F15, F16 | `_0A8C`, `_0B40` | `take_camera`, `release_camera` | fn | C33, C34 | fixed |
| F17 | `chdumbwaiterlift_entrypoint_0` | `dumbwaiter_lift_entry`/`_info` | kind | C35 | fixed |

35 planned; none merged, split, deferred or dropped. The lift's ids
restart at F1 in its own file; the group report counts them as
F19–F35. O6: F12 (car), F16 (car), F3 and F15 (lift) return nothing
where the C declares a result it never sets; F12–F14 (lift) return
`Option<usize>` for the C's −1. O7: the C's order everywhere.

## 6. The cut

Two files, one per module (about 380 and 330 lines). One plan: both
are rides that hold the player, take a camera, clear the activity
radius and restore it, and both answer `DIALOG_ENDED`.

## 7. Idioms

- **Car (F1):** 1 unpowered (0.1 along the line): the power flag →
  F9(1, down). 2 at the bottom: F13 → F9(2, up). 3 at the top: nobody on
  the car and the player more than 1750 from a point 400 below it →
  clear 0x67E, 6; else F13 → F9(4, down). 4 down and 5 up move by
  0.045 × the frame time; at the end the sub game closes, 0x67E is
  cleared (4) or set (5, and the radius cleared), F11(2 or 3). 6 returns
  empty, then the radius is restored, 2. 7 talking: creaks only;
  `DIALOG_ENDED` → F12. After the state: F14, F10, bit 12 cleared.
- **The cut (F10):** a repeat ride up (mode 3: the first ride up set
  0xBF) or a ride down (mode 4) jumps from 0.15 to 0.85 (or back) once,
  with a group shot and the player put at the car's side, turned.
- **Lift (F2):** 1 F10; 2 arriving (3 s, eased) → arrival sound, 1,
  radius restored, the pod released; 3 F11; 4 the menu runs; 5 the menu
  destroyed, 1; 6 departing → sets this floor's flag (so the next copy
  knows where the lift came from), radius restored, `warp_to`; 7 a talk
  runs. The menu's `Chosen` starts 6, `Cancelled` 5; `ACTIVATED` (on the
  map's start) starts 2 if the map was entered by the floor's entrance.
- **Option menu:** the lift's block 0 holds it (P1-15); `OptionMenuAt`
  names block 0; the handlers are 4d L4's `ForwardOthers` and
  `MessageOwner`, so the events arrive as `OPTION_EVENT` with the reply
  pointing at the menu.
- Both: `kit::util::reset_activity_radius` (Q-5a4-10); pacing only the
  car (`EngineWorld::frame_pacing_mut()`; restored to the literal 2).

## 8. Names (ids N…)

- N1 private views: car `player_on` (marker +0x28 bit 12, Q-5a4-11),
  `paced` (marker bit 13, Q-5a2-8), `turned` (lifecycle 19, Q-5a4-7),
  `carried_switch` (`partner`); lift `holds_camera` (`kind_latch` (provisional, D-W5-8)),
  `destination` (`kind_value`).
- N2 the 4c calls: main's names (plan check 2026-12-19) are
  `PlayerWorld::looks_in_first_person` (`func_800F6B40`; was
  `player_test_6b40`), `PlayerWorld::in_class_2` (`func_800F6C88`; was
  `player_test_6c88`), `PlayerWorld::set_ideal_rotation` (`func_800F8444`;
  was `set_facing`).
- N3 `OPTION_EVENT` (0x20) is 4d L4's (P1-03); `DIALOG_ENDED`
  is 5a-2's.

## 9. For the specification and the adapter

- Spec: the car's power, the three ride kinds and the cut; the lift's
  menu, the washing machine rule, the arrival direction from the
  origin floor's flag.
- Adapter: the car's block 0 (the `Wave` is the port's type, laid out
  as the C's seven floats); the lift's block 0 is the menu (4d L4's
  adapter).
- Assembly read: `_capod_entrypoint_22` reads no argument (releases
  with `false`); `subaddieDll_entrypoint_4` reloads its actor before
  returning.

## 10. Considered and rejected

- The lift's table index as `i32` like the C: the panics name the
  case; `Option<usize>` (O6).
- Merging the car's two creak one-shots into one call with a choice:
  kept as the C (two literal calls).

## 11. Open questions

- **Q-5a4-10 (against 4a / 5-0 `kit::util`).** `subaddieDll_entrypoint_4`
  is not "hold the player": read in the decomp, a true argument zeroes
  the activity word's radius halfword (+0x7C), false restores the kind
  descriptor's radius. Planned as `KitActivityWorld::clear_activity_radius(actor, clear)`
  and `activity_radius(actor) -> u16` (the car hands its raw radius to
  the switch as the argument). 5a-5's `kit::baddie::enable(actor,
  !disabled)` names the same entry point. Recommend: 4a names it once;
  the three plans rename.
  **Answered (2026-12-12, P2-25):** one name by what it does:
  `clear_activity_radius(actor, clear)` (4a's `kit::util`; wave-4
  change: work item W-7); 5a-5's `kit::baddie::enable` and 5c-4's
  `kit::util::enable` rename.
- **Q-5a4-11 (against 5a-2's Q-5a2-8, L1 demand on stage F).** Marker
  word +0x28 bit 12 (set by `PLAYER_ON`, cleared by the car each frame)
  needs the same neutral accessor as bit 13. Recommend: add it to
  Q-5a2-8's list.
  **Answered (2026-12-12, P1-17):** marker +0x28 bit 12 and +0x18 bits
  20..17 (`contact_kind`) are in the merged list of neutral accessors;
  the kinds wrap private views (wave-4 change: work item W-3).
- **Q-5a4-12 (DEMAND on 4c).** `func_800F8444` (sets the player's
  facing from a rotation), `func_800F6B40` and `func_800F6C88` (two
  player tests) have no 4c row. Placeholders as N2.
  **Answered (2026-12-12, P2-28):** as planned: the names go into 4c's
  block as (P), 4c's win at its plan check (wave-4 change: work item
  W-10).

## 12. Checks

- [x] 35 functions; the K&R helpers' arguments read (C4, C10, C19, C21,
  C23–C25, C27, C33, C34 take their declared arguments; C15's spawn takes
  the address of its actor as the C's prototype says).
- [x] No data values quoted (the floor rows and the creak list are T1).
- [x] Compiled: `cargo check` of `workers/p5/g5a4` (`src/cable_car.rs`,
  `src/dumbwaiter_lift.rs`, 5a-2's switch library copied), no errors.
- [x] Assembly checked for the pod release's argument and the activity
  setter's register use.
- [ ] Not checked: whether the lift is placed on any map that is no
  floor (the panics' reach); whether the car's line end (a code literal)
  matches the switch's placement (no consequence for the port).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: **moved (D-W5-29)**: after 5c-6's sub-game unit; also K0c, PS-1, PS-2, 5a-4 U3 (the camera realignment).
- **Place in the order (D-W5-29).** This unit is ported after 5c-6's sub game (`susubgame` 0, 4, 6, 8: the car's ride state is read back), not in layer 5a; no stand-in trait. The tannoy call is PS-2's `tannoy::announce` (D-W5-20). `set_fade_color` is PS-2's (M11). The lift's pod calls follow U3's realignment (D-W5-28).
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
