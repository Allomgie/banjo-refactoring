# Plan: bt_game::session::game_select::menus (from overlays/ch/gameselect.c, block G part 1; decomp dd255b2)

Shared questions and the group report: `controller.md`.

## 1. Summary

The handlers of five controller states (records of T-3): `START_FILE`
(start the highlighted file after a delay), `COPY_FILE` and `ERASE_FILE`
(pick a source and a target slot with the cursor, then copy or erase
when the info box has settled), `OPTIONS` (three settings: screen
adjust, widescreen, sound mode, edited in the option panel) and
`REPLAYS` (the replay groups, then a group's unlocked entries, then
start one). Plus the three row helpers every list uses (`disable_row`,
`light_row`, `dim_row`). Shape: one free function per record slot;
`Controller::step`, `first`, `second` hold each state's progress.

## 2. Contract (ids C-M…)

No stop points. Wraps: C-M29's entry number stored as the row's byte id
(O3, low 8 bits; entries fit). Text numbers are literals of the code
(the info strings); `-1` = none. "info", "file panel", "options", "cursor"
are the controller's children.

| C | Original → record slot | r / w | Calls (in order) | Raw / domain | Adapter / not observable |
|---|---|---|---|---|---|
| C-M1 | `8080401C` `disable_row(menu, row, sound)` → U5, U8 | – | not unselectable (K&R `is_unselectable`): `set_unselectable(row)`, `set_option_colour(row, DISABLED)`, sound → U6 `play_switch_off` | – | **[D]** the C calls the menu's test with no arguments: menu and row reach it in the registers |
| C-M2 | `8080407C` `light_row` | – | not `is_off` [D]: `set_off(row)`, colour LIT, sound → `play_switch_on` | – | I-1 of U5: "lit" is 4d's off bit |
| C-M3 | `808040DC` `dim_row` | – | not `is_on` [D]: `set_on(row)`, colour DIM, sound → `play_switch_off` | – | the three colours are ROM rows (O14) |
| C-M4 | `8080413C` START_FILE.enter | – | U3 `send_slot_shown(slot, true)`, U2 `set_cursor_hidden(cursor, true)`, U6 `move_camera(slot + 8, Move)`, progress flag 0xD69 := `any_file_used`, U6 `start_front_end_later(file_start_entry(slot), false)` (switches to `LEAVING`) | slot 0..2 | answers -1 |
| C-M5 | `808041C8` COPY_FILE.enter | – | U2 tint green, files only, `jump_cursor(0)`, `move_camera(1, Move)` | – | text 1 |
| C-M6 | `80804220` COPY_FILE.exit | r `first`, `second` | `send_slot_shown(first, slot_open(first))`, the same for `second`, U2 `skip_slot(-1)`, not hidden, tint white, not files only, `jump_cursor(3)` | `first`/`second` −1 when unset (slot −1: `slot_open` answers true, no slot object answers the message) | – |
| C-M7 | `808042A8` COPY_FILE.slot_confirmed(slot, &text) | r/w `step`, `first`, `second`, busy (the controller's flag 20) | step 0: used → text 2, step 1, `first` := slot, `skip_slot(slot)`, `send_slot_shown(slot, false)`; unused → text 6, handled. Step 1: used → text 8, handled; unused → text 3, step 2, `second` := slot, cursor hidden, busy := 1. Step 2: not busy → text 4, step 3, U6 `copy_file(second, first)` (the C's order: target first), U2 `pick_with_cursor` | answers "handled" | – |
| C-M8 | `80804404` COPY_FILE.info_ready | r `step` | step ≥ 3 → `switch_state(MAIN)`; else busy := 0 | – | – |
| C-M9 | `8080444C` ERASE_FILE.enter | – | tint red, files only, `jump_cursor(0)`, `move_camera(1, Move)` | – | text 1 |
| C-M10 | `808044A4` ERASE_FILE.exit | r `first` | `send_slot_shown(first, slot_open(first))`, not hidden, tint white, not files only, `jump_cursor(4)` | – | – |
| C-M11 | `8080450C` ERASE_FILE.slot_confirmed | as C-M7 | step 0: used → text 2, step 1, `first` := slot, cursor hidden, busy := 1; unused → text 5, handled. Step 1: not busy → text 3, step 2, `erase_file(first)`, `pick_with_cursor` | – | – |
| C-M12 | `808045E4` ERASE_FILE.info_ready | – | step ≥ 2 → `MAIN`; else busy := 0 | – | – |
| C-M13 | `8080462C` OPTIONS.enter | – | cursor hidden, U5 `open_list(options, SLOT_ROWS[slot].strings, 3, toggles, rows 0)`, `move_camera(5, Move)` | – | text 1 |
| C-M14 | `80804694` OPTIONS.exit | – | cursor shown, `close_option_panel`, `save_settings_if_changed` (its `Result` dropped) | – | – |
| C-M15 | `808046D0` OPTIONS.opened(menu) | – | rows 0..2: C-M21(row, C-M19(row)), `set_option_portrait(row, OPTION_PORTRAITS[row])` | – | ROM rows |
| C-M16 | `80804750` OPTIONS.confirmed(menu, row) → text | r/w `step`, `screen_adjust` | step −2: C-M22. Step ≠ 0 (editing): value := `value(row)`, `play_chosen`, C-M20(row, value); row 1 → text 6 or 7 by value, step −2; other rows → C-M22. Step 0: `hide_other_options`; row 0 → text 2, step −1, `defer_message(SCREEN_ADJUST)`; row 1 → text 3, step 2; row 2 → text 4, step 4 | step: −2 confirm pending, −1 screen adjust, 0 none, 2/4 the row's choice count (O1 raw, each value documented) | – |
| C-M17 | `80804878` OPTIONS.back(menu, row) | – | step ≠ 0: C-M22; row 0 → `set_screen_offset(0, 0)`; else C-M21(row, C-M19(row)) (the stored value again). Step 0: U5 `close_back(options)` | – | – |
| C-M18 | `808048F8` OPTIONS.info_ready(&text) | – | step < −1: `show_other_options`, step 0, text 1 | – | **[D]** the C passes the text pointer to `show_other_options` as an extra argument: dropped |
| C-M19 | `80804948` `setting_value(row)` | – | row 1 `widescreen_enabled`, row 2 `sound_mode`, else 0 | – | – |
| C-M20 | `8080499C` `set_setting(row, value)` | – | row 1 `set_widescreen(value ≠ 0)`, row 2 `set_sound_mode(value)` | – | – |
| C-M21 | `808049E8` `show_choice(menu, row, choice)` | – | `set_value(row, choice)` [D: K&R, row and choice in registers], `set_option_text(row, row × 5 + choice + 10)` | text index in `i16` | – |
| C-M22 | `80804A38` `end_option_edit` | w step 0, `screen_adjust` | `show_other_options`, `set_panel_text(info, 1)`; screen adjust present → `mark_marker_for_deletion`, cleared | – | – |
| C-M23 | `80804A8C`, `80804AF0` OPTIONS.right / left | r step | step > 0: the next / previous choice wrapping within 0..step−1, C-M21 | – | – |
| C-M24 | `80804B4C` REPLAYS.enter | – | cursor hidden, `move_camera(6, Move)`, C-M28(0) | – | −1 |
| C-M25 | `80804B90` REPLAYS.exit | – | cursor shown | – | – |
| C-M26 | `80804BB4` REPLAYS.chosen(menu, id) | – | id < 3 → C-M29(id); else `start_replay_later(id, 1)` | ids 0..2 are groups, ≥ 3 entries | – |
| C-M27 | `80804BF4` REPLAYS.cancelled(menu, id) | r step | id < 3 → `switch_state(MAIN)`; else C-M28(step) | – | [D] (U1 C13): the id arrives in a register |
| C-M28 | `80804C30` `list_replay_groups(mode)` | – | `begin_items(options, 3, 0)`; per row i of GROUP_ROWS with `replay_group_unlocked(row.group)`: `add_item(id i, text i + 10, none, none, row.portrait)`, the row of `mode` selected; `open_items(options, SLOT_ROWS[slot].strings, selected, 0)`, `set_panel_text(info, 2)` | – | GROUP_ROWS: ROM (3 rows: strings, group, portrait) |
| C-M29 | `80804D30` `list_replay_entries(group)` | w step := the group's mode | mode := GROUP_ROWS[group].group; `replay_group_size(mode)`, `first_replay_entry(mode)`; `begin_items(count, 0)`; per entry unlocked (`replay_entry_unlocked`): `add_item(id entry, text i, none, none, portrait replay_entry_value(entry))`; `open_items(GROUP_ROWS[group].strings, 0, 0)`; `set_panel_text(info, group + 3)` | O3 at the byte id | – |

(C-M28/C-M29 are listed in the C's order: `80804C30` before `80804D30`;
the record slots of the five states are in U1 T-3.)

## 3. State

Per state the controller's three words (O1 raw, documented above);
ROM: `GROUP_ROWS` (`D_808083E8`), `OPTION_PORTRAITS` (`D_808083E0`), the
three row colours (`D_808083C8`, `D0`, `D8`) in `GameSelectData`.

## 4. Types

No new state types. `GroupRow { strings, group, portrait }` (ROM row).

## 5. Functions

| F | Original | Rust item | C |
|---|---|---|---|
| F-M1 | `8080401C`, `8080407C`, `808040DC` | `disable_row`, `light_row`, `dim_row` | C-M1–M3 |
| F-M2 | `8080413C` | `start_file_enter` | C-M4 |
| F-M3 | `808041C8`, `80804220`, `808042A8`, `80804404` | `copy_enter`, `copy_exit`, `copy_slot_confirmed`, `copy_info_ready` | C-M5–M8 |
| F-M4 | `8080444C`, `808044A4`, `8080450C`, `808045E4` | `erase_enter`, `erase_exit`, `erase_slot_confirmed`, `erase_info_ready` | C-M9–M12 |
| F-M5 | `8080462C` … `80804AF0` (12) | `options_enter`, `options_exit`, `options_opened`, `options_confirmed`, `options_back`, `options_info_ready`, `setting_value`, `set_setting`, `show_choice`, `end_option_edit`, `options_right`, `options_left` | C-M13–M23 |
| F-M6 | `80804B4C` … `80804D30` (6) | `replays_enter`, `replays_exit`, `replays_chosen`, `replays_cancelled`, `list_replay_groups`, `list_replay_entries` | C-M24–M29 |

## 6. The cut

One file, sections per state. C-M23's two functions share one helper
`cycle_choice(world, actor, menu, row, delta)` (O7 checked: same body
but the direction).

## 7. Idioms

- C-M16 returns the text through the return value (the record's
  `confirmed` type).
- Copy's `copy_file(second, first)`: destination first, as 4d's
  `copy_file` takes it (porter matches the parameter order).

## 8. Names

States' steps: `COPY_PICK_SOURCE` 0, `COPY_PICK_TARGET` 1,
`COPY_WAIT` 2, `COPY_DONE` 3; `ERASE_PICK` 0, `ERASE_WAIT` 1,
`ERASE_DONE` 2; options: `CONFIRM_PENDING` −2, `SCREEN_ADJUSTING` −1,
`NOT_EDITING` 0. `GROUP_ROWS`, `OPTION_PORTRAITS`, `DISABLED`, `LIT`,
`DIM`.

## 9. For the specification and the adapter

- Each handler as one call with a set-up controller block (6-0 §6.1):
  every step value, used and unused slots, busy both ways.
- C-M16/17 per row and step; C-M23 at the choice range's ends.
- C-M28/29 with groups and entries locked and unlocked.
- Stubs: saves, settings, session (6-1), the children (U2–U5 real under
  `allow`).

## 10. Considered and rejected

- One function per state with a `match` on the slot: the record's
  function pointers are the C's shape (T-3).

## 11. Open questions

None of its own.

## 12. Checks

- [x] 30 functions read, each once.
- [x] O1 on the steps with their values; O3 at C-M29.
- [x] [D] cases (C-M1–M3, C-M18, C-M21, C-M27).
- [x] Declarations compiled.
- Not checked: 4d's `copy_file` parameter order (live signature has
  `world` then the files; porter matches).
