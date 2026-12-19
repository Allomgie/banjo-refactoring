# Plan: bt_game::session::game_select::multiplayer_menu (from overlays/ch/gameselect.c, block G part 2; decomp dd255b2)

Shared questions and the group report: `controller.md`.

## 1. Summary

The `MULTIPLAYER` state's record (all slots but `slot_confirmed`) and
its set-up steps: the player count (rows lit by the controllers plugged
in), the game menu (one game, a tournament of chosen games, all games),
a game's settings (game kind, limits, weapons), the score or time limit
lists, the characters (each player picks with their own stick and A/B,
the controller's data block 1 holding the per-player phases), the teams
and the designated player. The settings are 6-1's statusDll setters
(`session::multiplayer`). The tournament's steps are U9. Shape: one free
function per record slot plus the steps' list builders and the value
helpers; `Controller::step` is the step (N-6), `second` the limit choice,
`first` the row being edited in `TEAMS`.

## 2. Contract (ids C-U…)

Stop points: none. Wraps: C-U31's shift amount taken modulo 32 (MIPS
`sllv`): `wrapping_shl`. "Set k" / getters as in U6's header (6-1's
`session::multiplayer`, `i32` in and out). "busy" = the controller's
flag 20 here meaning "start requested" (C-U7, C-U8); the option panel's
busy is U5's. Text numbers are literals; −1 none.

| C | Original → record slot | r / w | Calls (in order) | Raw / domain | Adapter / not observable |
|---|---|---|---|---|---|
| C-U1 | `80804E34` enter | w `second`, busy := 0 | cursor hidden; `second` := 0, 1, 2, 3 by score limit 10, score limit 20, time limit 5, time limit 10 (tested in this order), else 0; `Tournament::started` → U9 `open_board`, else C-U5; `move_camera(4, Move)` | – | −1 |
| C-U2 | `80804F14` exit | – | cursor shown | – | – |
| C-U3 | `80804F38` chosen(menu, row) | r/w step, `chosen_entry` | `PLAYERS`: `close_option_panel`, set 2(row + 2), C-U29(C-U28()), C-U33(C-U32()); fewer than 3 joined and game kind 4 → set 4(1); C-U7(0). `GAME`: row 0 → U9 `list_tournament_games(0)`, 1 → U9 `list_tournament_selection`, 2 → U9 `select_all_games`. `TOURNAMENT_GAMES`: `chosen_entry` := row; by `replay_entry_kind(row)`: 1 → C-U14(0), 2 → C-U6(10, 0), 3 → C-U6(11, 0), else U6 `start_chosen_entry`. `SCORE_LIMITS`: C-U17(row), `start_chosen_entry`; `TIME_LIMITS`: C-U18(row), `start_chosen_entry`. `WAITING`: U9 `show_round_caption`. `SETTINGS`: row 0 → C-U19, row 2 → C-U25, else C-U6(row + 4, C-U15(row)). Rows being chosen (5..7): C-U18b(step − 4, row), C-U4. Other steps: `switch_state(MAIN)` | entry kinds 1..3 (6-1's values, Q-62-2) | the steps 8 (`TOURNAMENT_SELECTION`) reach the default arm (the toggles report through C-U… of U9) |
| C-U4 | `808051B4` cancelled(menu, row) | r step, busy | `PLAYERS`: `close_option_panel`, `MAIN`. `GAME`: C-U5. `TOURNAMENT_GAMES`: C-U7(0). `TOURNAMENT_SELECTION`: C-U7(1). `SETTINGS`: busy → `start_chosen_entry`, else U9 `list_tournament_games(0)`. Limits: U9 `list_tournament_games(0)`. Rows 5, 6 (`TEAMS`), 7: C-U14(1), C-U27 then C-U14(2), C-U14(3). `CHARACTERS`: C-U24(menu), C-U14(0). Other: `MAIN` | – | [D] the menu reaches C-U24 in a register (K&R) |
| C-U5 | `80805310` `list_player_counts` | w step := `PLAYERS` | U5 `open_list(options, SLOT_ROWS[slot].strings, 3, toggles, 0)`, option panel busy, `set_panel_text(info, 2)` | – | – |
| C-U6 | `8080537C` `show_layout(layout, selected)` | w step := layout | row := LAYOUTS[layout] (ROM, T-10); `begin_items(options, row.count, row.title)`; per i: `add_item(id i, text row.first_text + i, info none, extra row.file_text + i or none, portrait row.portraits[i] or DEFAULT_PORTRAIT)`; `open_items(row.strings, selected, 4)`; `set_panel_text(info, row.info_text)` | the row's pointer to a portrait list: O14 typed reference (a `Vec` in the row) | layouts used: 1, 5..7, 10, 11 |
| C-U7 | `80805474` `list_games(selected)` | – | C-U6(1, selected) | – | – |
| C-U8 | `80805498` opened(menu) | r step | `PLAYERS`: rows 0..2 text row + 12, portrait PLAYER_PORTRAITS[row], C-U13(row, no sound); `select_option(joined ≥ 2 ? joined − 2 : 0)`. `CHARACTERS`: per joined player C-U20(player, C-U21(player), no voice). `TEAMS`: rows 0..2 texts 0..2; C-U35(4, C-U32()); fewer than 3 joined: row 3 text 0xC and `disable_row(3)`; else C-U35(3, C-U28()); rows 0..4 portraits TEAM_PORTRAITS; `select_option(C-U15(2))` | – | – |
| C-U9 | `8080569C` tick(menu) | r/w the controller's data block 1 (`CharacterChoice`), busy | `PLAYERS`: rows 0..2 C-U13(row, sound). `CHARACTERS`: per joined player: `stick(p)`, `face_and_c_hold_frames(p)`; phase 1: `step_timer(delay[p])` expired → 0; phase 0: A (frames = 1) → phase 2, `set_option_box_lit(p, true)`, `play_switch_on`; else stick x > 0.8 → C-U23(p, +1), phase 1, delay 0.5; < −0.8 → C-U23(p, −1), likewise; phase 2: B (frames = 1) → phase 0, box unlit, `play_switch_off`. Then all phases 2 and U5 `try_close_back(options)` → busy := 1. `TEAMS`: `set_panel_text(file_panel, selected() + 0x1E)`. Other steps: START (`start_hold_frames_when_ready(0)` ≠ 0) and `try_close_back` → busy := 1 | stick band ±0.8; phases O1 raw (0, 1, 2) | the six hold counts are bt_input's; two are read |
| C-U10 | `8080595C` confirmed(menu, row) → text | r/w `first` | `PLAYERS`: unselectable → `play_denied`, text row + 0x23; else U5 `close_done`. `TEAMS`: rows 3, 4: an edit pending → C-U29 (row 3) or C-U33 (row 4) with `value(row)`, `first` := −1, then `close_done`, `play_chosen`; none pending: unselectable → `play_denied`, text 0x1E; else `hide_other_options`, `first` := row, text 0x1F (row 3) or 0x20; other rows: `close_done`, `play_chosen`. Other steps: nothing | – | −1 when no text |
| C-U11 | `80805AC0` back(menu, row) | r/w `first` | `PLAYERS`: U5 `close_back`. `TEAMS`: the pending row → `show_other_options`, `set_panel_text(info, 9)`, `first` := −1, C-U35(row, row 3 ? C-U28() : C-U32()); else `close_back` | – | – |
| C-U13 | `80805BA0` `show_player_count_row(menu, row, sound)` | – | `connected_controllers` ≥ row + 2 → U7 `light_row`, else `disable_row` | – | – |
| C-U14 | `80805CD8` `list_settings(selected)` | w step := `SETTINGS` | C-U18b(1, `second`); game kind 6 → set 4(1); C-U18b(2, game kind − 1); kind choice := C-U15(2); extras when it is 2 or 4; its text: 3 → C-U28() + 10, 4 → C-U32() + 20, else choice + 5; `begin_items(options, 4, 0)`; four `add_item`s (rows game, limit (text C-U15(1) + 0x23, info 0x26 with extras), kind (the text above), weapons (text C-U15(3) + 0x1B, info 0x27 with extras)) with SETTING_PORTRAITS; `open_items(SETTINGS_STRINGS, selected, 4)`; `set_panel_text(info, 6)`; option panel busy | info ≥ 0 makes U5 disable the row | – |
| C-U15 | `80805ECC` `setting_choice(setting)` | r `second` | 1 → `second`; 2 → game kind − 1; 3 → weapon set − 2; else 0 | – | – |
| C-U17 | `80805F30` `set_score_or_time(choice)` | – | four (score, time) pairs by choice: sets 8 then 7 | choices 0..3; others: nothing | literals |
| C-U18 | `80805FCC` `set_score_or_time_long(choice)` | – | as C-U17 with the other four pairs | – | – |
| C-U18b | `80806068` `apply_setting(setting, value)` | w `second` | 1: `second` := value; four (score, time) pairs (sets 8, 7). 2: set 4(value + 1); value 2 or 4 → C-U18b(1, 2), set 9(0); else when the weapon set is 0 → set 9(2). 3: set 9(value + 2) | – | the recursion is one level deep |
| C-U19 | `808061A8` `list_characters` | w step := `CHARACTERS`, block 1 | `open_list(options, CHARACTER_STRINGS, joined, plain, 0)`, option panel busy, `set_panel_text(info, 7)`, the controller's data block 1 made (`CharacterChoice`, zeroed: R-zero) | – | the C sizes it 0x14 bytes |
| C-U20 | `80806218` `show_character(menu, row, choice, voice)` | – | `set_value(row, choice)` [D], `set_option_text(row, row × 10 + choice)`, `set_option_portrait(row, CHARACTER_PORTRAITS[choice])`; voice → 4d `play_portrait_voice(portrait)` | choices 0..4 | – |
| C-U21 | `808062A8` `character_choice(player)` | – | `character_of(player)` − 1 | – | **[D]** the C passes no player: the caller's register |
| C-U22 | `808062CC` `set_character_choice(player, choice)` | – | set 3(player, choice + 1) | – | – |
| C-U23 | `808062EC` `step_character(menu, row, delta)` | – | choice := `value(row)` + delta; choice 2 while progress flag 0xC0B is clear → + delta again; ≥ 5 → 0, < 0 → 4; C-U20(…, voice) | – | the locked character 2 (flag 0xC0B: a literal of the code) |
| C-U24 | `80806370` `store_characters(menu)` | busy := 0, block 1 dropped | per joined player C-U22(p, `value(p)`); `close_option_panel` | – | – |
| C-U25 | `80806834` `list_teams` | w step := `TEAMS`, `first` := −1 | `open_list(options, TEAM_STRINGS, 5, toggles, 4)`, option panel busy, `set_panel_text(info, 9)`, `set_panel_strings(file_panel, TEAM_STRINGS)` | – | – |
| C-U27 | `808068AC` `close_teams` | – | `close_option_panel`, `set_panel_strings(file_panel, 0)` | – | – |
| C-U28 | `808068E8` `team_choice()` | – | per joined player `team_of`: the first below 4 stops the walk; 4 sets the player's bit. Stopped early → teams reset to (4, 5, 5, 5) and mask 1. Mask ≤ 0 → 1; above C-U31 → C-U31; answers mask − 1 | teams 4, 5 (O1 raw values of 6-1) | the reset writes the session (side effect of a getter, as the C) |
| C-U29 | `808069C8` `set_team_choice(choice)` | – | players 0..3: team 4 when bit p of choice + 1 is set, else 5 | – | – |
| C-U32 | `80806A30` `designated_choice()` | – | `designated_player` clamped into 0..joined − 1 | – | – |
| C-U33 | `80806A88` `set_designated_choice(choice)` | – | set 5(choice) | – | **[D]** no argument in the C: the caller's register |
| C-U31 | `80806AA8` `team_choice_count()` | – | one shifted by joined + 31, minus one | **wrap**: shift mod 32 | – |
| C-U34 | `80806AD4` `designated_choice_count()` | – | joined | – | – |
| C-U35 | `80806AF4` `show_team_row(menu, row, choice)` | – | `set_value(row, choice)`, `set_option_text(row, (row 3 ? 5 : 15) + choice)` | – | – |
| C-U36 | `80806B5C`, `80806BD4` right / left(menu, row) | – | next / previous choice wrapping within the row's count (row 3: C-U31, else C-U34); C-U35 | – | – |

## 3. State

The controller's `step` (N-6), `first`, `second` (O1 raw, values above);
the controller's data block 1 during `CHARACTERS`: `CharacterChoice`
(T-9); +0x54 through the `chosen_entry` view (U1 §3). ROM: `LAYOUTS`
(`D_80808424`, T-10), `PLAYER_PORTRAITS` (`D_808083FC`), `TEAM_PORTRAITS`
(`D_8080840C`), `SETTING_PORTRAITS` (`D_80808404`..`07`),
`CHARACTER_PORTRAITS` (`D_8080841C`).

## 4. Types

- **T-9 `CharacterChoice { phase: [u8; 4], delay: [f32; 4] }`** (data
  block 1, 0x14 bytes; R-block, R-zero).
- **T-10 `Layout { count, first_text, info_text, file_text, strings,
  title, portraits: Option<Vec<Portrait>> }`** (ROM row, P2-07).
- `step` constants (N-6) in `multiplayer_menu::step`.

## 5. Functions

| F | Original | Rust item | C |
|---|---|---|---|
| F-U1 | `80804E34`, `80804F14`, `80804F38`, `808051B4` | `multiplayer_enter`, `multiplayer_exit`, `multiplayer_chosen`, `multiplayer_cancelled` | C-U1–U4 |
| F-U2 | `80805310`, `8080537C`, `80805474` | `list_player_counts`, `show_layout`, `list_games` | C-U5–U7 |
| F-U3 | `80805498`, `8080569C`, `8080595C`, `80805AC0` | `multiplayer_opened`, `multiplayer_tick`, `multiplayer_confirmed`, `multiplayer_back` | C-U8–U11 |
| F-U4 | `80805BA0`, `80805CD8`, `80805ECC`, `80805F30`, `80805FCC`, `80806068` | `show_player_count_row`, `list_settings`, `setting_choice`, `set_score_or_time`, `set_score_or_time_long`, `apply_setting` | C-U13–U18b |
| F-U5 | `808061A8` … `80806370` (6) | `list_characters`, `show_character`, `character_choice`, `set_character_choice`, `step_character`, `store_characters` | C-U19–U24 |
| F-U6 | `80806834`, `808068AC`, `808068E8`, `808069C8`, `80806A30`, `80806A88`, `80806AA8`, `80806AD4`, `80806AF4` | `list_teams`, `close_teams`, `team_choice`, `set_team_choice`, `designated_choice`, `set_designated_choice`, `team_choice_count`, `designated_choice_count`, `show_team_row` | C-U25–U35 |
| F-U7 | `80806B5C`, `80806BD4` | `multiplayer_right`, `multiplayer_left` | C-U36 |

34 functions.

## 6. The cut

One file. C-U9 (81 lines) gets `step_character_choice(world, menu,
player)` (one player's phase machine) and `all_ready`; C-U3 (75 lines)
one helper per step group (`choose_players`, `choose_game`,
`choose_setting`). C-U36's two share `cycle_team_row` (O7).

## 7. Idioms

- C-U9 reads the per-player block through the controller's data block 1
  (5-0 `block_mut`), re-read after each call that can reach the menu.
- The limit pairs of C-U17, C-U18, C-U18b are three different tables of
  four in the code: three `match`es (the C's literals).

## 8. Names

N-6 steps (`PLAYERS` … `TIME_LIMITS`), `CharacterChoice`, `Layout`,
`LAYOUTS`, `team_choice` (the team mask's index), `designated_choice`,
the portrait tables. The game kinds stay numbers until Q-62-2.

## 9. For the specification and the adapter

- Each slot handler as one call per step value with a set-up controller
  block and session (6-0 §6.1).
- C-U9: per player each phase, the stick at ±0.8 ± ulp, A/B frames 0, 1,
  2; all ready with the close accepted and refused.
- C-U28: teams all 4, all 5, one below 4; joined 2..4; C-U31 at joined
  1..4 (the wrap at 0 is outside the domain: joined ≥ 2 here).
- Stubs: 6-1 session getters/setters, U5 builders real under `allow`.

## 10. Considered and rejected

- A `GameKind` newtype now: Q-62-2.
- Merging C-U17/C-U18 into C-U18b: three different tables, O7 says the
  repeated shape is not a repeated behaviour.

## 11. Open questions

- **Q-62-2 (Q-61-6, `GameKind`).** 6-1 asks 6-2 to declare `GameKind(u8)`
  with the menu's names. The code tests kinds 1, 2, 4, 5, 6 (C-U1 limits
  imply kinds by score/time, C-U14 kinds 2 and 4 have extras, 4 and 5
  have a designated player, 6 is reset to 1) and `replay_entry_kind` 1..3;
  the names are the menu's strings in the ROM. Options: (a) declare
  `GameKind(u8)` in `session::multiplayer` (6-1's home) with constants
  for the tested values, named by the porter from the strings asset's
  texts (read in the ROM at port time); (b) keep `i32` and defer.
  Recommendation (a), the porter of U8 adds the constants; meanwhile raw
  `i32` as 6-1's setters take it. The same for `replay_entry_kind`'s
  three values (6-1: "6-2 names the values").
  **Answered (2026-12-19):** (a): `GameKind(u8)` in `session::multiplayer`, constants for the tested values named by U8's porter from the menu texts; the same for `replay_entry_kind`'s three values.

## 12. Checks

- [x] 34 functions read, each once.
- [x] Bands: stick ±0.8; wrap at C-U31 (shift mod 32).
- [x] O1 on steps, phases, teams; O14 on the layouts' portrait lists.
- [x] [D] cases (C-U4, C-U20, C-U21, C-U33).
- [x] Declarations compiled.
- Not checked: the names of the game kinds (Q-62-2).
