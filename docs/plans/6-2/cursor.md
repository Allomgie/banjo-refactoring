# Plan: bt_game::session::game_select::cursor (from overlays/ch/gameselect.c, block B; decomp dd255b2)

Shared questions and the group report: `controller.md`.

## 1. Summary

The cursor (entry point 1, 0x4AB) moves over the main menu's eight slots
laid out as two rows of four: the stick steps it between columns and
rows, A and B send `SLOT_CONFIRMED` / `SLOT_BACK` to the controller (only
while progress flag 0x64A is set: Q-6-7, ported as is), and it glides to
the slot's point on a plane in front of the camera. The slot objects
report their positions (`REGISTER_SLOT`), the rig the view's changes
(`VIEW_CHANGED`); the cursor projects each slot's position onto its plane
along the ray from the camera. It fades out while hidden. Moving to a
slot broadcasts `SLOT_HIGHLIGHTED`. The other kinds steer it with small
functions (tint, hidden, files only, jump, pick, skip). Shape: hooks,
helpers, the targets in data block 0.

## 2. Contract (ids C-C…)

No wraps. Stop points: none. "slot" is the cursor's 4-bit kind field
(N-7); "flag 19/20" are `kind_latch_2` / `kind_latch` (5-0).

| C | Original → callers | r / w | Calls (in order) | Raw / domain | Adapter / not observable |
|---|---|---|---|---|---|
| C-C1 | ep1 → registry | – | – | – | first update C-C2, update C-C3, draw C-C5, message C-C4 |
| C-C2 | `80800D74` first update | w position := 0, rotation (45, 60, 45), flag 20 := 0, `shown` := 1, plane normal (0, 0, 1) normalised, distance 200 | C-C10 (white) | – | the C's literals |
| C-C3 | `80800E24` update | r timer, flags, slot, block 0; w timer, `shown` | `frame_time`; when U1 `intro_over(partner)`: timer ≥ 0 → timer −= dt; not hidden and timer ≤ 0: `stick(0)`, the smaller axis zeroed, sideways beyond ±0.1 within the row → C-C6(∓1), up/down beyond ±0.1 to the other row → C-C7(slot ± 4); flag 0x64A set: B pressed (hold frames 1 of button 1) → `SLOT_BACK`, else A → `SLOT_CONFIRMED`, to the partner with the slot. Then `kind_value` = 1 and `unk7C_12` set and the slot registered: C-C9 to its target; there → timer := 0. Hidden and not files-only: `shown` down by dt to 0; else below 1: up by dt to 1 | thresholds ±0.1 on the stick (band for the spec); the shown fraction clamped [0, 1] | `mlAbsF` is `f32::abs`; the button test is "hold frames = 1" (just pressed) |
| C-C4 | `808011B4` message | block 0; w `kind_value` := 1 | `VIEW_CHANGED`: C-C8 for each registered slot; `REGISTER_SLOT`(slot): with lifecycle bit 21 set: the reply vector into `reported[slot]`, registered, C-C8 for it, answers 1; else 0 | slots 0..7 (no test) | `VIEW_CHANGED` answers 1 |
| C-C5 | `808012E4` draw | r `shown` | alpha := 255 × shown; non-zero: `set_alpha_clamped(alpha)` (subaddiefade ep8), standard draw | the float to the `i32` alpha (O3, truncation as the C) | 6-0 §5.9: ep8 = `set_alpha_clamped` (live) |
| C-C6 | `80801338` `step_column(step)` | r slot, `skipped_slot` | target := slot + step; the skipped slot: one further (step 0: towards the row's inside); within the row → C-C7(target) | – | – |
| C-C7 | `808013C8` `move_to_slot(slot)` | w slot, `kind_value` := 1, timer := 0.5 | files-only and slot ≥ 3: nothing; else broadcast `SLOT_HIGHLIGHTED`(slot), `play_animation(1)` | – | – |
| C-C8 | `8080145C` `project_onto_plane` | – | camera position (`ViewWorld`), the ray, two dots, `add_scaled` | ray parallel (dot 0): `out` unchanged | O6 exception: `&mut out` kept, the output is written on one path only |
| C-C9 | `808014F0` `approach(target)` | r/w position, `speed` | `model_point(actor, 5)` (subaddieskeleton ep1), difference, length; not 0: `motion_profile_step(length, &speed, 4000, −4000, 3000, frame_time)`, `add_assign_scaled(position, delta, step / length)` | there: length 0 or speed < 0.01 | 6-0 §5.9: ep1 = `model_point` (live) |
| C-C10 | `808015DC` `set_cursor_tint(cursor, tint)` | – | `set_tint_components` white / red / green (subaddiefade ep12) | O2: `CursorTint` | the C's other values all mean white |
| C-C11 | `80801658` `set_cursor_hidden(cursor, hidden)` | w flag 19 | – | – | – |
| C-C12 | `808016A0` `set_files_only(cursor, on)` | w flag 20 | – | – | – |
| C-C13 | `808016E8` `jump_cursor(cursor, slot)` | – | C-C7 | – | – |
| C-C14 | `80801714` `pick_with_cursor(cursor)` | w flag 19 := 1 | `play_animation(2)`, U6 `play_chosen` | – | **[D]** the C's second argument is never read |
| C-C15 | `80801758` `skip_slot(cursor, slot)` | w `skipped_slot` := slot + 1 | C-C6(0) | – | – |

## 3. State

`Cursor` (T16, local): `skipped_slot: i32` (+0x18), `speed: f32` (+0x24),
`shown: f32` (+0x34). `CursorTargets` (T-5, data block 0, 0xD8 bytes):
`reported: [Vec3; 8]`, `targets: [Vec3; 8]`, `registered: [u8; 8]` (O1),
`plane_normal: Vec3`, `plane_distance: f32`. Actor: timer (+0x58), the
two latches, `kind_value`, `unk7C_12` (4a's bit at +0x7C; L1: named by
its owner or here as `drawn_once`, Q to 4a with Q-62-7).

## 4. Types

`Cursor`, `CursorTargets`, `CursorTint` (`cursor.rs`).

## 5. Functions

| F | Original | Rust item | C |
|---|---|---|---|
| F-C1 | ep1 | `cursor_info` | C-C1 |
| F-C2 | `80800D74`, `80800E24`, `808011B4`, `808012E4` | `cursor_first_update`, `cursor_update`, `cursor_on_message`, `cursor_draw` | C-C2–C5 |
| F-C3 | `80801338`, `808013C8`, `8080145C`, `808014F0` | `step_column`, `move_to_slot`, `project_onto_plane`, `approach` | C-C6–C9 |
| F-C4 | `808015DC` … `80801758` (6) | `set_cursor_tint`, `set_cursor_hidden`, `set_files_only`, `jump_cursor`, `pick_with_cursor`, `skip_slot` | C-C10–C15 |

## 6. The cut

One file. C-C3 (65 lines) gets two helpers: `read_stick_step` (the
stick's step and the two buttons) and `step_shown` (the fade).

## 7. Idioms

- The 2 × 4 grid: column = slot's low two bits, row = bit 2 (the C's
  masks); named helpers `column_of`, `row_of`.
- C-C3 decrements the timer by hand (not `step_timer`).

## 8. Names

`skipped_slot`, `shown`, `targets`, `reported`, `registered`,
`CursorTint`, `files_only` (flag 20 on the cursor), `hidden` (flag 19).

## 9. For the specification and the adapter

- C-C3: stick at ±0.1 ± ulp per axis, both axes equal; each slot at the
  row and column edges; flag 0x64A both ways; the two buttons; the timer
  at 0.
- C-C9: speed at 0.01; distance 0.
- Adapter: block 0 field by field; the reply vector through stage F's
  registers.

## 10. Considered and rejected

- An enum for the slots (8 values): the slot is arithmetic (± 1, ± 4);
  O1 raw with the grid helpers.

## 11. Open questions

None of its own (the bit at +0x7C with Q-62-7).

## 12. Checks

- [x] 15 functions read, each once.
- [x] Bands: stick ±0.1, speed 0.01, shown [0, 1].
- [x] O6 exception C-C8 with its reason; O3 at C-C5.
- [x] Declarations compiled.
- Not checked: lifecycle bit 21's owner name (4a's lifecycle table).
