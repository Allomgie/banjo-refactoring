# Plan: bt_game::session::game_select::services (from overlays/ch/gameselect.c, block F; decomp dd255b2)

Shared questions and the group report: `controller.md`.

## 1. Summary

The small functions the game select's kinds call: the save files (scan,
erase, copy, select, clear, the cache, used tests, a file's summary and
the front-end entry it starts with), the timed starts of a file or a
replay entry, the multiplayer presets and the tournament's starts, five
jingles (one of them the fanfare the board plays), the camera move, the
slots' open tests and texts, the count of connected controllers, and the
two text builders (`format_text`, `join_texts`). Three items are
`GameSelectWorld` targets (5c-6): `play_fanfare`, `format_text`,
`join_texts`, in the trait's form. Shape: free functions over the world,
most a single call to their owner.

## 2. Contract (ids C-S…)

No stop points. Wraps: none (C-S29's shift is U8's). "Set k" means 6-1's
`session::multiplayer` setter of statusDll entry point k (6-0 F3 names:
2 `set_joined_player_count`, 3 `set_character`, 4 `set_game_kind`, 5
`set_designated_player`, 6 `set_team`, 7 `set_time_limit`, 8
`set_score_limit`, 9 `set_weapon_set`); 6-1's setters take `i32` and
store the low byte.

| C | Original → callers | r / w | Calls (in order) | Raw / domain | Adapter / not observable |
|---|---|---|---|---|---|
| C-S1 | `80803638` `scan_files` → U1 C2 | – | 4d `scan_slots` (`glsavegame` ep0) | – | – |
| C-S2 | `80803658` `erase_file(file)` → U7 | – | 4d `erase_file` (ep9); its `Result` dropped as the C drops the int | files 0..2 | the error path is not observable here |
| C-S3 | `80803678` `select_file(file)` → U1 C7 | – | 6-1 `select_file` (C-S2) | – | **[D]**: the C calls with no argument; the slot is the caller's register (U1 passes it) |
| C-S4 | `80803698` `copy_file(from, to)` → U7 | – | 4d `copy_file` (ep10) | – | as C-S2 |
| C-S5 | `808036B8` `clear_file` → U1 C7 | – | 6-1 `clear_file` | – | – |
| C-S6 | `808036D8` `free_file_cache` → U1 C5 | – | 4d `SaveSlots::free_cache` (ep1) | – | – |
| C-S7 | `808036F8` `file_used(slot)` | – | `SaveSlots::file_used` (ep2) | – | – |
| C-S8 | `80803718` `any_file_used` | – | `any_file_used` (ep3) | – | – |
| C-S9 | `80803738` `file_summary(slot)` → U4 | – | C-S7; used: `cached(slot)` (ep4), `saved_total_time` (4b `func_800DB7C0`), 5a-5 `count_in_save(save, category 1)` (`func_800D04A0`) | time < 0 → `None`; unused → `None` | the C's out-parameters become the `Option` (O6 exception: the two outputs are written only on the used path and read only when the answer is true) |
| C-S10 | `808037C0` `file_start_entry(slot)` → U7 C-M4 | – | C-S7; used: `cached`, `saved_flag` ×2 and 5a-5 `collected_in_save` in the C's order, `saved_level_time` | five front-end entries (N-5), chosen by two flags, one collected test and one level time > 0; unused file: the new-game entry | the flags and the level are literals of the code (named constants, K6) |
| C-S11 | `80803888` `start_front_end_later(actor, entry, bottles_revenge)` | – | `polled_pad_count(2 or 1)`, timed call after 1.5 s of 6-1 `start_front_end_item(entry, bottles_revenge)`, U1 `switch_state(LEAVING)` | – | the timed call's hook value is 6-1's function (R-hook) |
| C-S12 | `808038EC` `start_replay_later(actor, entry, option)` | – | `polled_pad_count(1)`, timed call after 1.5 s of `start_replay_entry(entry, option)`, `switch_state(LEAVING)` | – | – |
| C-S13 | `80803940` `reset_teams` | – | set 6 for players 0..3 with teams 0..3 | – | – |
| C-S14 | `80803988` `reset_characters` | – | set 3 for players 0..3 with character 1 | – | – |
| C-S15 | `808039D0`, `80803A18`, `80803A58`, `80803A88` presets | – | each a fixed list of sets 4, 8, 7, 9 then C-S13, C-S14 (not `80803A88`) | – | the rows of the tournament's preset tables (C-S18) |
| C-S16 | `80803AB0` `preset_teams_by_kind` | – | `game_kind`: 4 or 5 → set 6 for players 0..3: team 5 for the designated player, 4 else; other kinds → C-S13 | kinds 4, 5 (Q-62-2) | `designated_player` read per player (four reads, as the C) |
| C-S17 | `80803B3C` `start_tournament_game(actor)` | – | `polled_pad_count(joined_player_count)`, timed call after 1.5 s of 5c-6's `start_next_round` (`func_800AA1A0`, Q-62-4), `switch_state(LEAVING)` | – | – |
| C-S18 | `80803B84` `start_next_entry(actor)` → U9 | – | `next_entry`; the preset of that entry from the first preset table (6 rows), when found; C-S17 | Q-62-8 | the search stops at the first row with the key |
| C-S19 | `80803BE8` `start_chosen_entry(actor)` → U8 | r `chosen_entry` | `clear_selection`, `select(chosen_entry)`, `next_entry`; the preset from the second table (5 rows); C-S17 | Q-62-8 | **[D]** the C passes an extra pointer to the preset; the presets declare no parameter: dropped (5-0 K5 point 9) |
| C-S20 | `80803C60` `play_denied`, `80803C80` `play_chosen`, `80803CA0` `play_fanfare`, `80803CC0` `play_switch_on`, `80803CE0` `play_switch_off` | – | `MusicWorld`'s jingle start (`func_800FC660`) with five literal jingles (N-6) | – | `play_fanfare` is a `GameSelectWorld` target (5c-6) |
| C-S21 | `80803D00` `move_camera(node, mode)` | – | `MOVE_CAMERA` to the rig's id with (node, mode) packed; unanswered (no rig): `select` node, `node_position`, `node_rotation`, `set_position_and_rotation` | the packing as the rig unpacks it (U10 C-R4) | the two out vectors of `cadbfunc` become the `Option<Vec3>` answers (4d L1); `None` (no node) leaves the C's stack garbage: the port passes zero vectors and says so (O9 not needed: no stop) |
| C-S22 | `80803D60` `slot_open(slot)` | – | files: C-S7; multiplayer (5): `replay_group_unlocked(3)`; replays (7): `story_replays_unlocked`; others true | slots 0..7 | – |
| C-S23 | `80803DCC` `slot_text(slot)` | – | slot 5: group 3 unlocked → 1 else 0; slot 7: story replays → 1 else 0; others 0 | – | the info text of a slot |
| C-S24 | `80803E40` `connected_controllers` | – | `pad_responding(i)` for i 0..3 until one is not | 0..4 | the index of the first missing pad |
| C-S25 | `80803E94` `format_text(text, numbers)` → U4, 5c-6 | – | the menu strings asset acquired, `find_string(asset, text)`, per byte: '~' → `append_int(next number)` and on at the end, else the byte; the asset released | **[D]** the C passes the strings id to the acquire in a register (K&R): the port acquires the menu strings constant (`MENU_STRINGS`) | the C writes into the caller's buffer; the port answers the bytes (callers store them). Numbers beyond the slice: a panic where the C reads past its array (domain: as many numbers as '~'s; the file panel passes one) |
| C-S26 | `80803F90` `join_texts(texts)` → U9, 5c-6 | – | per pair: acquire the pair's strings, when present append `find_string(strings, text)`, release | – | **[D]** the C clears the buffer with a call without argument (`func_800E73D4`) and tests its non-null buffer three times: the port starts from an empty `Vec` |

## 3. State

None of its own. ROM content: the two preset tables (Q-62-8), the jingle
numbers and the menu strings id are literals of the code (constants).

## 4. Types

- **T-8 `CameraMove`** [fixed, O2]: `Cut` 0, `Move` 1, `Swing` 2, `Slow`
  3 (U10's four modes).
- **`FileSummary { seconds: i32, count: i32 }`** [preferred]: C-S9's
  answer.
- Uses `SaveFile` (4d L4), `ReplayEntry` (6-0 T), `TextRef`/`AssetData`
  (4d L3 / bt_assets).

## 5. Functions

All 33 in `workers/p6/g6_2/src/game_select/services.rs` with their
aliases; `pub` only the three `GameSelectWorld` targets, the rest
`pub(crate)`.

| F | Original | Rust item | C |
|---|---|---|---|
| F-S1 | `80803638` … `80803718` (8) | `scan_files`, `erase_file`, `select_file`, `copy_file`, `clear_file`, `free_file_cache`, `file_used`, `any_file_used` | C-S1–S8 |
| F-S2 | `80803738`, `808037C0` | `file_summary`, `file_start_entry` | C-S9, S10 |
| F-S3 | `80803888`, `808038EC` | `start_front_end_later`, `start_replay_later` | C-S11, S12 |
| F-S4 | `80803940` … `80803AB0` (7) | `reset_teams`, `reset_characters`, `preset_kind_2`, `preset_kind_6_limited`, `preset_kind_6`, `preset_three_minutes`, `preset_teams_by_kind` | C-S13–S16 |
| F-S5 | `80803B3C`, `80803B84`, `80803BE8` | `start_tournament_game`, `start_next_entry`, `start_chosen_entry` | C-S17–S19 |
| F-S6 | `80803C60` … `80803CE0` (5) | `play_denied`, `play_chosen`, `play_fanfare` (pub), `play_switch_on`, `play_switch_off` | C-S20 |
| F-S7 | `80803D00`, `80803D60`, `80803DCC`, `80803E40` | `move_camera`, `slot_open`, `slot_text`, `connected_controllers` | C-S21–S24 |
| F-S8 | `80803E94`, `80803F90` | `format_text` (pub), `join_texts` (pub) | C-S25, S26 |

## 6. The cut

One file. The preset names (F-S4) are provisional by content until
Q-62-2 names the game kinds.

## 7. Idioms

- C-S25: the C rebuilds its write pointer from the buffer's length after
  each number; the port appends.
- C-S21: the camera is moved directly only when no rig answers (the
  rig is gone during the board).

## 8. Names

| N | Name | For |
|---|---|---|
| N-5 | `file_start_entry` | the five front-end entries a file can start (new game, intro variants): named as 6-1's `replay.md` names those entries (porter takes its constants) |
| N-6 | `play_denied` 0xF, `play_chosen` 0xE, `play_fanfare` 0x10, `play_switch_on` 0x96, `play_switch_off` 0x97 | by use: refused choice, chosen slot or value, the fanfare, a row switched on, off |
| N-10 | `MENU_STRINGS` | the strings asset the game select's texts come from |

## 9. For the specification and the adapter

- C-S9/C-S10 with a used and an unused file, the time at -1, 0, 1; the
  flags in all combinations C-S10 tests; the level time at 0 and 1.
- C-S21 with the rig answering and not.
- C-S25 with no '~', one, two; C-S26 with a missing strings asset
  (skipped) and two pairs.
- Stubs: 4d saves, 4b progress, 5a-5 counts, 6-1 session, 5c-6
  tournament, the camera database, the music.

## 10. Considered and rejected

- `format_text(buffer: &mut Vec<u8>, …)` as the C: the trait's form
  answers a `Vec`; the C's buffer is always cleared first (its callers
  clear or the function overwrites), so the answer is the same bytes.
- Keeping the preset tables as ROM rows of function pointers: R-hook
  makes the association code (Q-62-8 for the keys).

## 11. Open questions

- **Q-62-4 (against 5c-6 `minigame.md`).** 5c-6 says `func_800AA1A0`
  (`start_next_round`) has no caller in the game; the game select passes
  it to the timed queue (C-S17). Options: (a) 5c-6's item public and of
  the timed-call hook's type; (b) a wrapper in 6-2 that calls it.
  Recommendation (a) if the hook type fits, else (b); meanwhile (b).
  **Answered (2026-12-19):** (a) if the hook type fits, else (b); 5c-6's `minigame.md` carries an erratum (`d7d7321`).
- **Q-62-8 (the preset tables' keys).** `D_80808370` (6 rows) and
  `D_808083A0` (5 rows) pair a tournament entry with a preset. Options:
  (a) a `match` on the entry with the rows' keys as named constants (the
  table as code, R-hook); (b) ROM rows of (entry, preset index) with the
  presets in a code array. Recommendation (a): the rows are function
  pointers, which R-hook makes code; the keys are entries 6-1 names.
  **Answered (2026-12-19):** (a), a `match` with the keys as named constants.

## 12. Checks

- [x] 33 functions read, each once.
- [x] Stops/wraps: none; C-S9's O6 exception with its reason.
- [x] O14: the preset rows; the literals as constants; no values here.
- [x] No duplicate type: `SaveFile`, `ReplayEntry`, `Vec3` from owners
  (grep: live `progress/save_slots.rs`, 6-0 crate, bt_core).
- [x] Declarations compiled.
- Not checked: the front-end entries' names (6-1's table) and the five
  presets' meaning (Q-62-2).
