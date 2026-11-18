# Plan: `player::states::first_person::aim` (from `overlays/bs/firstp.c`, decomp `dd255b2`)

Group S5, unit 2 of 6. Progress note, group decisions and group questions:
`first_person.md`. Declarations: `workers/p4d/s5/src/first_person/aim.rs`.

## 1. Summary

Aiming: the egg cursor's state machine (off, on, suspended; a toggle of
six steps opening and closing the cursor through 4c-6's `EggCursor`), the
cursor's movement from the stick trends with two presets and its edge
push, the cursor's angles; four trend records of the stick and two key
axes; the pitch (free, fixed, automatic) and the yaw (from the stick or
the cursor) through the movement unit's integrators; the automatic pitch
from two floor probes (under the player and ahead). 48 functions, 717
lines by the index (the four functions it misses, `_1FD0`, `_23A0`,
`_2438`, `_4848`, add about 125). The mapping's asm review of
`func_80801FD0`, `_9F74`, `_A03C`, `_A194` describes an older state: all
four have C at `dd255b2`.

## 2. Contract (ids C) [fixed]

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `_1AC4`, `_1AEC`, `_1B64`, `_1BDC`, `_1C18`, `_1C74`, `_1D30`, `_1D70`, `_2438`, `_2444` | rw `cursor_aim`, `saved_cursor_aim`, `cursor_state`, `saved_cursor_state`, `cursor_toggle`, `cursor`, `cursor_blend`, `edge_push` | `set_egg_cursor_mode`, `EggCursor::set_position` | none | – | none | request 0..3 (literals) | – | – |
| C2 | `_1B0C`, `_1DC0`, `_1E18`, `_1FD0`, `_222C`, `_2304`, `_23A0` | rw cursor fields, `cursor_angles`; r trends | `is_noticeable`, input I7, `EggCursor::is_active`, the mode getter, sfx `play(12, …)` with the toggle sound rows, `unclamped_delta`, `vi_frames` (×5), `clamp`, `abs_f32`, pane aspect, `player_pane`, atan2, angle wrap | `_2304`: `1 / margin` guarded by margin ≠ 0 | – | none | preset: `control_scheme` (only 0 stored) | – | – |
| C3 | `_4488`, `_45FC`, `_47EC`, `_483C`, `_4848` | rw `key_axes`, `trends`, `stick_swap` | `button_held` (keys 10 to 13), stick x, y, `sign_or_zero` | none | – | none | mode −1, 0, 1 | `_4488`: O6, the pair in and out | – |
| C4 | `_67B0`, `_67E8`, `_682C`, `_68E8`, `_6928`, `_69BC`, `_69FC`, `_6AD0` | rw `pitch`, `target_pitch`, `pitch_rate`, `pitch_params` | profile word block +0x54 (8 floats), `spring_travel`, `halve_into_carry`, `remap`, angle wrap, `unclamped_delta` | none | – | none | `control_scheme` 0, 1 (other values leave the step undefined: unreachable, only 0 stored) | `_69FC` has no `return`: the result is `_6AD0`'s, left in `$f0` [D] | – |
| C5 | `_8DB0`, `_99A8`, `_99B4`, `_9A10`, `_9A7C`, `_9AF8` | rw `applied_cursor_aim`, `yaw_mode`, `yaw_rate`; r `turn_params`, trends, `edge_push` | `set_movement_mode`, `set_auto_pitch`, `set_stick_swap`, `spring_travel`, `halve_into_carry`, `Yaw::set_ideal`, `Yaw::set`, angle wrap | none | – | none | yaw mode 0..2 | `_99B4` calls `_9A10`, `_9A7C` without arguments [D] | – |
| C6 | `_9CD8`, `_9CF8`, `_9D24`, `_9D6C`, `_9D94`, `_9DA0`, `_9DD0`, `_9EF8`, `_9F74`, `_A03C`, `_A194`, `_A250` | rw `auto_pitch` | `floor_flags` (bits 27, 28), `floor_normal`, `slope_pitch_and_roll`, `position`, `add_scaled`, `map_segment_hit(…, 0x8020020)`, atan2, `length`, `clamp` | none | – | none | – | `_9EF8`: the end and normal pass on to `map_segment_hit` (O6 exception: a pointer to a stub); `_9CD8` calls `_9CF8` without an argument [D] | – |

**Undefined locals.** `_222C`: the last step is read after a loop that
runs `vi_frames * 5` times; with zero frames it is unset (G-4, a panic
"first_person: cursor step without a frame"); `vi_frames` ≥ 1 is
expected [D].

## 3. State

Memory: the cursor block (+0xA0 to +0xCC), `applied_cursor_aim`,
`control_scheme`, `auto_pitch_enabled`, `stick_swap`, `key_axes`,
`trends`, `pitch_params`, `target_pitch`, `pitch`, `pitch_rate`,
`turn_params` (read), `yaw_mode`, `yaw_rate`, `auto_pitch` (T6).

## 4. Types (ids T)

- **T1 `AimTables`** [fixed ROM]: the two cursor presets (12 floats
  each), the two toggle sound rows (passed to sfx `play` by reference,
  O14).
- **T2 `CursorRequest`** [preferred, O2].
- `StickTrend::push` and `AutoPitch`'s two methods are block methods
  (level 1).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | f/p |
|---|---|---|---|---|---|
| F1 | `func_80801AC4`, `_1AEC` | `enter_cursor`, `leave_cursor` | ported | C1 | preferred |
| F2 | `func_80801B64` | `request_cursor(CursorRequest)` | ported | C1 | preferred |
| F3 | `func_80801BDC`, `_1C18`, `_1C74`, `_1D30`, `_1D70` | `reset_cursor`, `suspend_cursor`, `resume_cursor`, `start_cursor`, `recentre_cursor` | ported | C1 | preferred |
| F4 | `func_80802438`, `_2444` | `set_cursor_aim(bool)`, `cursor_aim -> bool` | ported | C1 | preferred |
| F5 | `func_80801B0C` | `aim_buttons -> (i32, i32)` | ported, O6 | C2 | preferred |
| F6 | `func_80801DC0`, `_1E18`, `_1FD0` | `update_cursor`, `step_cursor_toggle`, `move_cursor(preset)` | ported | C2 | preferred |
| F7 | `func_8080222C`, `_2304` | `approach_cursor(…, steps)`, `edge_push` | ported (pure) | C2 | preferred |
| F8 | `func_808023A0` | `project_cursor` | ported | C2 | preferred |
| F9 | `func_80804488` | `step_key_axis -> [f32;2]` | ported, O6 | C3 | preferred |
| F10 | `func_808045FC` | `StickTrend::push` | ported (block method) | C3 | preferred |
| F11 | `func_808047EC`, `_483C`, `_4848` | `reset_trends`, `set_stick_swap`, `update_trends(mode)` | ported | C3 | preferred |
| F12 | `func_808067B0`, `_67E8`, `_682C` | `reset_pitch`, `init_pitch`, `update_pitch` | ported | C4 | preferred |
| F13 | `func_808068E8`, `_6928`, `_69BC`, `_69FC`, `_6AD0` | `pitch_step`, `pitch_step_fixed`, `pitch_step_auto`, `pitch_step_input`, `integrate_pitch` | ported | C4 | preferred |
| F14 | `func_80808DB0` | `apply_cursor_aim_mode` | ported | C5 | preferred |
| F15 | `func_808099A8`, `_99B4`, `_9A10`, `_9A7C`, `_9AF8` | `set_yaw_mode`, `update_yaw`, `yaw_from_stick`, `yaw_from_cursor`, `integrate_yaw` | ported | C5 | preferred |
| F16 | `func_80809CD8`, `_9CF8` | `reset_look_ahead` | merged (wrapper) | C6 | preferred |
| F17 | `func_80809D24`, `_9D6C`, `_9D94`, `_9DA0`, `_9DD0` | `update_auto_pitch`, `auto_pitch_engaged`, `auto_pitch_target`, `set_auto_pitch`, `step_auto_pitch_state` | ported | C6 | preferred |
| F18 | `func_80809EF8` | `probe_vertical` | ported (O6 exception) | C6 | preferred |
| F19 | `func_80809F74`, `_A03C` | `floor_slope`, `look_ahead` | ported | C6 | preferred |
| F20 | `func_8080A194`, `_A250` | `AutoPitch::choose_target`, `AutoPitch::update_distance` | ported (block methods) | C6 | preferred |

48 originals: 48 planned; merged 2 into 1 (F16); split 0; deferred 0;
dropped 0.

## 6. The cut

One file `aim.rs`. No function over 80 lines (`_1E18` 57, `_1FD0` 56).

## 7. Idioms

- The steps that read `vi_frames` take the count as a parameter read
  first by the caller (the original reads it first; nothing between).
- The trends are four `StickTrend` records in an array; the callers name
  them by index (0 forward keys, 1 forward stick, 2 side stick, 3 the
  vertical).

## 8. Names (ids N)

N1 cursor (4c-6's egg cursor); N2 toggle (the six-step open/close);
N3 trend; N4 automatic pitch; N5 look-ahead (the probe in front).

## 9. For the specification and the adapter

Level-1 tests: `StickTrend::push`, `approach_cursor`, `edge_push`,
`AutoPitch` methods. [D]: `_69FC`'s missing return, `_99B4`'s and
`_9CD8`'s argumentless calls, `_222C`'s unset step.

## 10. Considered and rejected

- `probe_vertical` returning end and normal by value: the stub
  `map_segment_hit` (4b) takes them as `&mut` (rejected by O6's rule for
  pointers passed on).
- Collapsing the `control_scheme` 1 branches: only 0 is stored, but the
  branches are defined code (kept, G rule: reproduce).

## 11. Open questions

- **Q-4dS5-9**, **Q-4dS5-12** (group, `first_person.md`).
  **Answered (2026-11-18, P2-150; P2-01):** Q-4dS5-9: the scheme-1 branches are kept; Q-4dS5-12: the missing return returns the callee's result (per site in `oracle_build/us`).

## 12. Checks

- [x] Every original planned once; the four index-missed functions too.
- [x] O6 exception named with its rule (F18).
- [x] Declarations compile.
- [ ] Not checked: [D] items (porter, `oracle_build/us`).
