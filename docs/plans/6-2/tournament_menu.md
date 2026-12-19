# Plan: bt_game::session::game_select::tournament_menu (from overlays/ch/gameselect.c, block G part 3; decomp dd255b2)

Shared questions and the group report: `controller.md`.

## 1. Summary

The tournament's steps of the `MULTIPLAYER` state: the list of the
unlocked multiplayer games (group 3 of the replay menu) to play one, the
toggle list to choose the tournament's games (the toggles' outcome
selects or clears entries of 5c-6's tournament), "all games", the board
(5c-6's kind 0x4B6, spawned with a camera move), its end (next round or
the results' list) and the round's caption ("round n: game") shown in the
info panel before the next game starts. Shape: free functions; the
caption's two text pairs in T14 and the buffer in `GameSelect::caption`.

## 2. Contract (ids C-T…)

No stop points. Wraps: the caption's second text is `next_entry −
first_replay_entry(3)` stored as `i16` (O3; entries fit).

| C | Original → callers | r / w | Calls (in order) | Raw / domain | Adapter / not observable |
|---|---|---|---|---|---|
| C-T1 | `80805BFC` `list_tournament_games(selected)` → U8 | w step := `TOURNAMENT_GAMES` | `replay_group_size(3)`, `first_replay_entry(3)`; `begin_items(options, count, 0)`; per entry i (unlocked): `add_item(id entry, text i, none, none, portrait replay_entry_value(entry))`; `open_items(GAMES_STRINGS, selected, 0)`; `set_panel_text(info, 4)` | the id as a byte (O3) | i and entry advance for locked entries too |
| C-T2 | `80806408` `list_tournament_selection` → U8 | w step := `TOURNAMENT_SELECTION` | as C-T1 with `begin_toggles`, `add_toggle(id entry, text i, lit = is_selected(entry), portrait)`, `open_toggles(GAMES_STRINGS, 0, 0)`, text 5 | – | **[D]** 5c-6's `is_selected` gets the entry through a register (5c-6 `minigame.md` C8 notes it) |
| C-T3 | `808064E8` MULTIPLAYER.toggle(menu, entry, event) | – | `TogglesBegin`: nothing; `ToggleOn` → `select(entry)`; `ToggleOff` → `clear_selection` | – | **the C's `ToggleOff` clears every selection** (5c-6's `clear_selection` takes no entry; the C's argument is dropped, [D]): an unlit row after lit rows undoes them; kept as the C (the spec's case list has it) |
| C-T4 | `80806540` `select_all_games` → U8 | – | `clear_selection`; per unlocked entry of group 3 `select(entry)`; C-T8 | – | – |
| C-T5 | `808065C0` `open_board` → U8 C-U1 | – | `move_camera(7, Move)`, `defer_message(TOURNAMENT_BOARD)` (the controller's `AFTER_LOOP` makes it the `partner`) | – | – |
| C-T6 | `808065F4` `board_done` → U1 C4 (`BOARD_DONE`) | – | `set_panel_strings(info, SLOT_ROWS[slot].strings)`; `in_last_round`: outcome by `selected_count`: 1 → 0 and `clear_selection`; equal to C-T7 → 2 and `clear_selection`; else 1; `Tournament::reset`; U8 `list_games(outcome)`; `move_camera(4, Move)`. Not last: C-T8 | – | the outcome selects the games list's row |
| C-T7 | `808066CC` `unlocked_game_count` | – | per entry of group 3: `replay_entry_unlocked` counted | – | – |
| C-T8 | `80806744` `show_round_caption` → U8, C-T4, C-T6 | w T14 `caption_parts`, `caption`; step := `WAITING` | round := `Tournament::round` + 1; part 1 := (ROUND_STRINGS, `selected_count` = round + 1 → the final round's text, else round); part 2 := (GAMES_STRINGS, `next_entry` − `first_replay_entry(3)`); `caption` := `join_texts(caption_parts)` with '!' appended; `set_panel_string(info, caption)` | the round as an `i16` text (O3) | the adapter compares the caption's bytes |
| C-T9 | `80806800` MULTIPLAYER.info_ready(&text) | r step | `WAITING` → U6 `start_next_entry` | – | – |

## 3. State

T14 `caption_parts` (`B_80808550`) and `caption` (Q-62-3); the
controller's `step`.

## 4. Types

None new.

## 5. Functions

| F | Original | Rust item | C |
|---|---|---|---|
| F-T1 | `80805BFC`, `80806408`, `808064E8`, `80806540` | `list_tournament_games`, `list_tournament_selection`, `tournament_toggle`, `select_all_games` | C-T1–T4 |
| F-T2 | `808065C0`, `808065F4`, `808066CC`, `80806744`, `80806800` | `open_board`, `board_done`, `unlocked_game_count`, `show_round_caption`, `multiplayer_info_ready` | C-T5–T9 |

## 6. The cut

One file. C-T1, C-T2, C-T4, C-T7 walk group 3's entries: one helper
`group_entries(world) -> impl Iterator<(index, entry, unlocked)>` (O7:
the walk repeats, the bodies differ).

## 7. Idioms

- 5c-6's tournament functions are called directly (bt_game calls the
  core's tournament, 5c-6).

## 8. Names

`ROUND_STRINGS`, `GAMES_STRINGS` (the two strings assets of the caption
and the lists), `WAITING`.

## 9. For the specification and the adapter

- C-T3: a sequence of toggles lit/unlit in each order (the clearing).
- C-T6: last round with 1, all, some games selected; not last.
- C-T8: the final round's caption (`selected_count` = round + 1) and an
  earlier one.

## 10. Considered and rejected

- Deselecting one entry on `ToggleOff`: changes behaviour (C-T3).

## 11. Open questions

None of its own (Q-62-3 for the caption's home, Q-62-4 for the board's
round start in U6).

## 12. Checks

- [x] 9 functions read, each once.
- [x] O3 at the byte ids and the caption's texts.
- [x] [D] at C-T2, C-T3.
- [x] Declarations compiled.
- Not checked: 5c-6's final function names for `select`,
  `clear_selection`, `is_selected` (scratch crate names used).
