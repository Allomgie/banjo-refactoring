# Plan: bt_game::session::game_select::option_panel (from overlays/ch/gameselect.c, block E; decomp dd255b2)

Shared questions and the group report: `controller.md`.

## 1. Summary

The option panel (entry point 5, 0x4AC) shows 4d L4's option menu, kept
in its data block 0, in one of three modes (its state number): a plain
list, an item list (rows with an id, texts and a portrait in data block
1) or a toggle list (rows switched on or off). Its update runs the menu,
reports a frame to the controller while busy (`Tick`), updates the file
panel's text in item mode, and in toggle mode handles START (confirm
when a row is on) and Z (all off). Its message hook takes the menu's
events (`OPTION_EVENT`): item and toggle lists handle theirs and report
the outcome; a plain list passes every event to the controller. The
builders the menu states call create and fill the lists. Shape: hooks,
builders, two event handlers, all over the panel's marker.

## 2. Contract (ids C-O…)

No wraps; no stop points. "menu" is `OptionMenuAt::Block { owner: the
panel, block: 0 }`; "items" data block 1 (T-6); "busy" flag 20.

| C | Original → callers | r / w | Calls (in order) | Raw / domain | Adapter / not observable |
|---|---|---|---|---|---|
| C-O1 | ep5 → registry | – | – | – | update C-O3, draw C-O4, on remove C-O5, message C-O6; first update `func_808027D4` is empty: merged into 4a's empty hook |
| C-O3 | `808027DC` update | r menu, busy, state, items, `count` | no menu block → return. Busy and menu open (`is_open`): U1 `send_menu_event(partner, menu, -1, Tick)`; then by mode: `ITEMS`: the selected row's file text ≥ 0 → `set_panel_text(controller's file_panel, it)`; `TOGGLES`: START pressed (`start_hold_frames_when_ready(0)` = 1): the first selected row (I-1) ends the search; found → `close(menu, cancelled = false)`, none → U6 `play_denied`; else Z (`shoulder_button_hold_frames(0, 0)` = 1): every row C-O26(not selected, no sound), U6 `play_switch_off`. Always `update_option_menu(menu)` | "selected" is 4d's `is_off` bit (I-1) | the file panel is the partner's local `file_panel` |
| C-O4 | `80802994` draw | – | with a menu block: `draw_option_menu(menu, list)` | – | – |
| C-O5 | `808029D8` on remove (and C-O8) | – | with a menu block: `destroy_option_menu(panel, 0)` | – | – |
| C-O6 | `80802A0C` message | – | `OPTION_EVENT`(argument → index, event): `ITEMS` → C-O20; `TOGGLES` → C-O25; else `send_menu_event(partner, reply menu, index, Option(event))`; answers 1; others 0 | the argument's halves (Q-62-5) | the reply's menu is stage F's reply pointer (`MessageReplies::pointer`) as the `OptionMenuAt` |
| C-O7 | `80802AD4` `open_list(panel, strings, count, toggles, max_rows)` | w state | `create_option_menu(panel, 0, MessageOwner, none, strings)`, `set_no_title`, `set_visible_count(min(count, rows))` (rows ≤ 0 → 5), `set_option_count(count)`, `set_mode(2 or 3)`, `set_box_layout(65, 34, 32, 0.8, 1.0)`, `set_open_delay(0.1)`, `start`; `start_animation(LIST)` | – | the menu calls are 4d L4's `OptionMenu` methods through `option_menu()` (P1-15) |
| C-O8 | `80802BE8` `close_option_panel(panel)` | – | C-O5 on the panel's actor | – | **[D]** marker passed in a register (K&R) |
| C-O9 | `80802C10` `hide_other_options(panel)` | – | `hide_others(slow = true)` | – | – |
| C-O10 | `80802C48` `show_other_options(panel)` | – | `show_others` | – | [D] as C-O8 |
| C-O11 | `80802C7C`, `80802CC0` `close_back`, `close_done` | w busy := 0 | `close(true)`, `close(false)` | – | [D] as C-O8 |
| C-O13 | `80802D04` `set_option_panel_busy(panel, busy)` | w busy | – | – | – |
| C-O14 | `80802D40` `begin_items(panel, count, strings)` | w `capacity`, `count` := 0, items resized | `set_panel_strings(controller's file_panel, strings)`; items sized `count` rows (`or_default`, R-zero); `start_animation(ITEMS)` | – | – |
| C-O15 | `80802DB4` `add_item(panel, item)` | w items[`count`], `count` += 1 | – | `count` < `capacity` (no test in the C: a panic beyond) | – |
| C-O16 | `80802E38` `open_items(panel, strings, selected, max_rows)` | w `selected` | as C-O7 with `set_mode(0)` and per row `set_option_portrait(row, portrait)` before the layout | – | – |
| C-O17 | `80802F8C` `try_close_back(panel)` | busy := 0 when closed | `close(true)` → its answer | – | [D] as C-O8 |
| C-O18 | `80802FE4` `end_items(actor)` | items := none, `count` := `capacity` := 0, busy := 0 | `destroy_option_menu(actor, 0)`, `set_panel_strings(controller's file_panel, 0)` | – | – |
| C-O19 | `80803048` `fill_items(menu)` | r items | per row `set_option_text(row, text)` and, info text ≥ 0 (the C tests the third byte), U7 `disable_row(row, no sound)`; `select_option(selected)` | – | – |
| C-O20 | `808030EC` `items_event(menu, index, event)` | – | `Opened` → C-O19; `Chosen`: unselectable → `play_denied`, `set_panel_text(controller's info panel, the row's info text)`; `Cancelled`: the row's id, C-O18, `send_menu_event(partner, none, id, Cancelled)` | other events: nothing | **the C's `Chosen` test**: the unselectable row (`is_unselectable` true) is the refused one |
| C-O21 | `808031F4` `begin_toggles(panel, count)` | as C-O14 without strings | `start_animation(TOGGLES)` | – | – |
| C-O22 | `80803248` `add_toggle(panel, item)` | as C-O15, info text −1 | – | – | – |
| C-O23 | `808032CC` `open_toggles` | as C-O16 with `set_mode(2)` | – | – | – |
| C-O24 | `80803420` `fill_toggles(menu)` | r items | per row `set_option_text`, C-O26(row, on = the row's state, no sound); `select_option(selected)` | – | – |
| C-O25 | `808034BC` `toggles_event(menu, index, event)` | – | `Opened` → C-O24; `Confirmed` → C-O26(index, `value(index)`, sound); `Back` → `close(true)`; `Cancelled`/`Chosen`: `send_menu_event(partner, menu, -1, TogglesBegin)`, per row (selected, i.e. `is_off` → `ToggleOn`, else `ToggleOff`) with the row's id, C-O18, `send_menu_event(partner, none, -1, event)` | – | – |
| C-O26 | `80803604` `show_toggle(menu, row, selected, sound)` | – | selected → U7 `light_row` (`func_8080407C`: 4d's `set_off`), else U7 `dim_row` (`func_808040DC`: 4d's `set_on`) | – | I-1 |

## 3. State

`OptionPanel` (T16): `capacity` (+0x28), `count` (+0x2C), `selected`
(+0x30). Data block 0: 4d L4's `OptionMenu` (its owner's state type);
data block 1: `MenuItems` (T-6). Actor: busy flag 20, mode = state.

## 4. Types

- **T-6 `MenuItem { id: u8, text: u8, info_text: i8, extra: i8,
  portrait: Portrait }`** and `MenuItems(Vec<MenuItem>)` [fixed]; O1 raw
  for `id`; O4 for the negative "none" in `info_text`/`extra`.
- **T-7 `mode`**: `LIST` 1, `ITEMS` 2, `TOGGLES` 3.

## 5. Functions

| F | Original | Rust item | C |
|---|---|---|---|
| F-O1 | ep5 (+ `808027D4` merged) | `option_panel_info` | C-O1 |
| F-O2 | `808027DC`, `80802994`, `808029D8`, `80802A0C` | `option_panel_update`, `option_panel_draw`, `option_panel_on_remove`, `option_panel_on_message` | C-O3–O6 |
| F-O3 | `80802AD4` … `80802D04` (7) | `open_list`, `close_option_panel`, `hide_other_options`, `show_other_options`, `close_back`, `close_done`, `set_option_panel_busy` | C-O7–O13 |
| F-O4 | `80802D40` … `808030EC` (7) | `begin_items`, `add_item`, `open_items`, `try_close_back`, `end_items`, `fill_items`, `items_event` | C-O14–O20 |
| F-O5 | `808031F4` … `80803604` (6) | `begin_toggles`, `add_toggle`, `open_toggles`, `fill_toggles`, `toggles_event`, `show_toggle` | C-O21–O26 |

## 6. The cut

One file. C-O7, C-O16, C-O23 share the menu set-up: one helper
`create_menu(world, panel, strings, count, mode, portraits: bool)` (O7:
the three differ only in mode and the portraits).

## 7. Idioms

- **I-1.** The game select marks a chosen toggle row with 4d's "off"
  bit (`set_off`, `is_off`) and an unchosen one with "on": the C's
  calls are kept, the game select's helpers are named by its meaning
  (`light_row`, `dim_row`, `row_lit` over `is_off`), so
  the inversion sits in one place. C-O25 reports `ToggleOn` for an
  `is_off` row.
- The builders take the panel's marker; the controller passes its child.
- C-O25's `Cancelled` and `Chosen` share one arm in the C.

## 8. Names

`OptionPanel`, `MenuItem`, `MenuItems`, `mode::{LIST, ITEMS, TOGGLES}`,
`busy`.

## 9. For the specification and the adapter

- C-O3 per mode with busy and the menu open or not; START with no row
  on, one on; Z.
- C-O20/C-O25 per event; C-O15 at the capacity.
- Adapter: block 1's rows; block 0 through 4d L4's model.

## 10. Considered and rejected

- Two kinds (item list, toggle list): one actor switches modes.

## 11. Open questions

- **Q-62-5 (against 4d L4).** The option menu sends its owner
  `OPTION_EVENT` with the index and the event packed into the argument
  (4d's `send_option_event`). Options: (a) 4d L4 exposes the unpacking
  next to the packing; (b) 6-2 declares a private decoder. The events
  0xFC–0xFF are the game select's own (T-4), not 4d's. Recommendation
  (a); meanwhile (b).
  **Answered (2026-12-19):** (a): 4d L4 exposes the unpacking; until then 6-2's private decoder.

## 12. Checks

- [x] 26 functions read (one empty, merged).
- [x] O1/O4 on the row fields; no stop points.
- [x] [D] cases (C-O8, C-O10, C-O11, C-O17).
- [x] Declarations compiled.
- Not checked: 4d's handler variant name for `gcnewoption_entrypoint_35`
  (live: `OptionHandler::MessageOwner`).
