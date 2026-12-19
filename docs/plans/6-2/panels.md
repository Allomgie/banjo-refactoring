# Plan: bt_game::session::game_select::panels (from overlays/ch/gameselect.c, block D; decomp dd255b2)

Shared questions and the group report: `controller.md`.

## 1. Summary

Two kinds that each own one dialog box (4d L3 zoombox): the **file
panel** (entry point 3, 0x4A9) shows the highlighted file's summary (two
lines built with `format_text` and the clock time) and closes while a
strings asset is set on it; the **info panel** (entry point 4, 0x4AA)
shows one text of a strings asset and tells the controller when its box
has settled. Both share the local block (T16 `Panel`), the draw, the
message hook (the slot under the cursor) and the box's free. The three
setters `set_panel_strings`, `set_panel_text`, `set_panel_string` are
`GameSelectWorld` targets that the board (5c-6) calls with a panel's
marker. Shape: hooks plus three public setters; the box an owned
`Zoombox` (4d's R-object), the lines owned buffers.

## 2. Contract (ids C-P…)

No wraps. Stop points: none. "box" is the panel's `zoombox`.

| C | Original → callers | r / w | Calls (in order) | Raw / domain | Adapter / not observable |
|---|---|---|---|---|---|
| C-P1 | ep3, ep4 → registry | – | – | – | file panel: first update C-P3, update C-P4, on remove C-P5, draw C-P9, message C-P10; info panel: C-P6, C-P7, C-P8 and the same draw and message |
| C-P3 | `808021E4` file panel first update | w box, both lines | `new_zoombox(200, portrait 12, voice 2, left, no listener)` (literals of the code), `withdraw_reset`; two empty 0x40-byte lines | – | the lines are owned buffers (D-20) |
| C-P4 | `80802248` file panel update | r slot, `kind_latch`, `strings`, `shown_file`; w lines, `shown_file`, T14 `file_lines` | with `kind_latch` set: file = slot + 1 for slots 0..2, else 0. A strings asset set: the box withdrawn and closed (`withdraw_close`, `withdraw_slide_out`, `request_slide_in`, `request_open` — the C's four calls, in order); else a file ≠ `shown_file`: the same four calls, both lines cleared, U6 `file_summary(slot)`: present → line 1 := `format_text(text 1, [slot + 1])`, the clock (`append_clock_time`), a comma; line 2 := `format_text(text 3 or 2 by count = 1, [count])`; absent → line 1 := `format_text(text 0, [slot + 1])`; `clear`; line 2 not empty → T14 `file_lines` := both, `set_strings(file_lines)`; else `set_string(line 1)`. Without the latch: `withdraw_slide_in`, `withdraw_open`, `request_close`, `request_slide_out`. Always: `shown_file` := file (inside the latch arm), `advance_zoombox(box)` | text numbers literals; file 1..3 | **[D]** the C passes `format_text` a strings id and a count it does not use (C-S25); the adapter compares the lines' bytes to the terminator |
| C-P5 | `80802480` file panel on remove | lines, box | free line 1, line 2, then C-P11 | – | order kept |
| C-P6 | `808024D4` info panel first update | w box, `text` | `new_zoombox(28, portrait 13, voice 2, right, none)`, `request_slide_in`, `request_open`; `text` := -1 | – | – |
| C-P7 | `80802530` info panel update | r/w `seen_status` | `advance_zoombox`, `status`; changed → stored; settled (status 3) → U1 `info_panel_ready(partner)` | status 3 (4d's `ZoomboxStatus`) | **[D]** the C passes the actor as an extra argument to both box calls: dropped |
| C-P8 | `80802588` info panel on remove | `held` | held → release the strings asset `strings`, `held` := none; C-P11 | – | – |
| C-P9 | `808025CC` draw | – | `draw_zoombox(box, list)` | – | – |
| C-P10 | `808025EC` message | w slot | `SLOT_HIGHLIGHTED` → slot := argument, answers 1; else 0 | – | – |
| C-P11 | `80802620` `free_panel_box` | box | `free_zoombox(box)` | – | – |
| C-P12 | `80802640` `set_panel_strings(panel, strings)` → U1, U5, U8, U9, 5c-6 | r/w `strings`, `held`, `text` | panel's actor by marker; strings ≠ `strings`: held → release, none; `strings` := strings; ≠ 0 → acquire it into `held`; `text` := -1; `clear(box)` | 0 = none (O4: kept raw, the board passes the C's ints) | **[D]** the C's acquire gets the asset id through a register (K&R); the third argument is never read (dropped, 5c-6's trait) |
| C-P13 | `808026C8` `set_panel_text(panel, text)` | r/w `text`; w `seen_status` | text ≠ `text`: stored; `clear`; `set_string(find_string(held, text as i16))`; `seen_status` := -1 | the halfword of the word (O3: low 16 bits) | `find_string` with no asset held: 4d/bt_assets answer `None` where the C reads address 0 (domain: callers set strings first) |
| C-P14 | `80802730` `set_panel_string(panel, text)` → U9, 5c-6 | w `text` := -1, `seen_status` := -1 | `clear`, `set_string(text)` | – | the bytes become a text block (Q-62-9) |
| C-P15 | `80802780` `set_panel_busy(panel, busy)` → U1 | w the panel's `kind_latch` (bit 20) | – | – | – |

## 3. State

| What | Original | Port |
|---|---|---|
| strings, text, status, lines, box, file, held | local +0x18..+0x34 | `Panel` (T16) |
| the two lines for the box | `B_80808558` | T14 `file_lines` |

## 4. Types

**T16 `Panel`** (`panels.rs`): `strings: i32` (+0x18, O4 0 = none),
`text: i32` (+0x1C, -1 none), `seen_status: i32` (+0x20, -1 none),
`first_line`, `second_line: Option<AssetData>` (+0x24, +0x34; owned
buffers shared with the box's `TextRef`), `zoombox: Option<Box<Zoombox>>`
(+0x28), `shown_file: u32` (+0x2C), `held: Option<AssetData>` (+0x30).
Both kinds use the same type (the C's layout is one).

## 5. Functions

| F | Original | Rust item | C |
|---|---|---|---|
| F-P1 | ep3, ep4 | `file_panel_info`, `info_panel_info` | C-P1 |
| F-P2 | `808021E4`, `80802248`, `80802480` | `file_panel_first_update`, `file_panel_update`, `file_panel_on_remove` | C-P3–P5 |
| F-P3 | `808024D4`, `80802530`, `80802588` | `info_panel_first_update`, `info_panel_update`, `info_panel_on_remove` | C-P6–P8 |
| F-P4 | `808025CC`, `808025EC`, `80802620` | `panel_draw`, `panel_on_message`, `free_panel_box` | C-P9–P11 |
| F-P5 | `80802640`, `808026C8`, `80802730` | `set_panel_strings`, `set_panel_text`, `set_panel_string` (pub, `GameSelectWorld`) | C-P12–P14 |
| F-P6 | `80802780` | `set_panel_busy` | C-P15 |

## 6. The cut

One file; C-P4 (61 lines) gets one helper `rebuild_file_lines(world,
actor)` for the used/unused summary (the four box calls stay inline: O7,
they are the same calls in two arms of one test and one helper
`restart_box` holds them).

## 7. Idioms

- The C's "clear the buffer" calls write a terminator; owned buffers are
  emptied.
- C-P4 sets `shown_file` only inside the latch arm.

## 8. Names

`Panel`, `first_line`/`second_line` (the summary's lines), `held` (the
acquired strings asset), `seen_status`.

## 9. For the specification and the adapter

- C-P4 per slot 0..7, with and without the latch, the same and another
  file, a used file with count 1 and 2, an unused file, strings set.
- C-P12/13 with the same and a new value (no work for the same).
- Adapter: the box through 4d L3's model; the lines as bytes to the
  terminator; `held` as "an asset of this id is held".

## 10. Considered and rejected

- Two local-block types (file panel, info panel): the board and U5 call
  the setters on both through one marker type; one layout.

## 11. Open questions

- **Q-62-9 (against 4d L3).** The file panel's lines and the round
  caption are built text, not asset texts; 4d's `TextRef` points into an
  `AssetData` block. Options: (a) the built bytes in an
  `AssetData::from_vec` block, `TextRef { offset: 0 }` (5c-6's board does
  the same for its lines); (b) a `set_string_bytes` on the record.
  Recommendation (a), no change to 4d; meanwhile (a).
  **Answered (2026-12-19):** (a), `AssetData::from_vec`; no change to 4d.

## 12. Checks

- [x] 15 functions read, each once.
- [x] Stops/wraps: none; O3 at C-P13; O4 at C-P12.
- [x] No duplicate type (`Zoombox`, `TextRef`, `AssetData`, `Portrait`
  from 4d L3 and bt_assets, live code).
- [x] Declarations compiled; the three setters in the trait's form
  (`forwarding.rs`).
- Not checked: 4d's `ZoomboxStatus` value for "settled" (the porter takes
  4d's constant for 3).
