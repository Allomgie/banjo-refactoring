# Plan: bt_game_core::world::transit::chuffy (with ::timetable) (from overlays/ch/uffy.c (part), ch/uffycont.c, ch/timetable.c, decomp dd255b2)

Group L8, unit U5. Progress note and group-wide questions: `spline_follower.md`.

## 1. Summary

Leaves of 4b-1's `transit` root (R-leaf) around Chuffy's train. Three
parts:

- **The engine's station table** (four functions of `ch/uffy.c`; the rest
  of that TU is wave 5's `actors::npc::chuffy`, their only caller): the
  map of each of the seven stations, decoded from two halfwords of the
  ROM's first 64 KiB plus 0xA0 (a check against altered ROMs, ARCHITECTURE
  §4.9), the station found by flag or map, the arrival's flags.
- **The cab's controls** (`ch/uffycont.c`, an actor kind): at the talk
  button the controls open a menu of the reachable stations (an
  `OptionMenu` of L4 in the actor's block 1) or say why not; a choice sets
  the station's destination flag and starts the cutscene from Chuffy's
  station into the cab. Two entry points are the map exits' conditions 1
  and 2 (U7): where leaving or entering the cab and the wagon leads. One
  gives the level Chuffy stands in (4d F14 `chuffy_level`, the pause menu).
- **The timetable boards** (`ch/timetable.c`, an actor kind): a board
  speaks when the player steps onto the tracks before it and at the talk
  button tells where Chuffy is; at a station that is open it offers to
  call the train and starts the arrival cutscene.

The leaves' state is ROM content only (T4); the actors keep theirs in
their own fields (stage F).

## 2. Contract (ids C)

Unless a row says otherwise: no wrap, nothing not observable, the
tables from the ROM (T4).

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Argument domain | Adapter |
|---|---|---|---|---|---|---|---|
| C1 | `func_8080000C_chchuffy` (wave 5 chuffy) | r `station_map_offsets` | `RomSource` halfword reads (Q-4dL8-22) | none | the sum in 32 bits, compared as `int`; a zero second offset is skipped | `station` 0..7 (the callers' indices; one passes `station_index(DESTINATION)` unchecked: note for wave 5, §11) | the oracle's ROM read is a stub that writes nothing: not checkable there (§12) |
| C2 | `func_80800110_chchuffy` (wave 5 chuffy) | r `station_flags` | 4b-1 `current_map`; C1; 4b `progress_flag` | none | the halfword flags | O5: the search is one of 0, 1, 4 (the callers in `ch/uffy.c` pass only these literals); another value reads an undefined index in the original | `None` for -1 (O4) |
| C3 | `func_808001DC_chchuffy` (wave 5) | w flags | `current_map`; C1; `set_progress_flag`, `clear_progress_flag` | none | – | – | – |
| C4 | `func_80800264_chchuffy` (wave 5) | – | `current_map`; C1; `progress_flag` | none | – | – | – |
| C5 | `func_80800000_chchuffycont` (C6, C7, C10) | r/w the actor's state; the actor's block 1 (the menu) | L4 `destroy_option_menu`, `create_option_menu` (hook `message_option_owner`, strings 0x184B), T18's `set_option_count`, `set_word_04`, `set_mode`, `set_layout`, `set_float_18`, `start`, `set_box_layout` (`_gcnewoption_entrypoint_40`; Q-4dL8-21, P3-16); C9, C29, C30; 4c `set_main_player_control_lock`; 4a `set_target_classes`, the state setter `func_80102424`; 4a talk `start_dialog` | none | the option count `min(count, 5)` (the original's `>= 6 ? 5`) | `state` one of `ControlsState` (the callers' literals) | – |
| C6 | `func_808001F8_chchuffycont` (the descriptor's message hook) | w the talk request (lifecycle bit 19) | 4a `MessageReplies::pointer`; C5, C11, C29 | none | 0x20's argument as `(index, OptionEvent)`: the high half the option index, the low half L4's event (Q-4dL4-6, P2-139) | messages 0x91, 0x20, 0x2E; others 0 | the pointer is the menu of block 1 |
| C7 | `func_808002C4_chchuffycont` (update) | r/w flags 0x66D; the talk request; behaviour bit 30 | C15; 4b progress; 4a `player_within(position, 250)`, `talk_button(Some(position), 100, 0)`, talk `start_dialog` (no camera target, Q-4dL8-19); C5, C30; L4 `update_option_menu` | none | – | – | – |
| C8 | `func_80800440_chchuffycont` (first update) | w the scale (+0x38) | `set_target_classes` | none | – | – | – |
| C9, C29 | `func_8080046C_chchuffycont`, `func_80800494_chchuffycont` (C5, C6) | the menu | L4 `set_title_portrait(0x42)` (L4's name for ep32); C12; `set_option_value`, `set_option_text` | none | the value `index + 10` as a halfword | – | C9 [D] no result |
| C10 | `func_80800540_chchuffycont` (C11) | r `stations`; w flags | `progress_flag`, `set_progress_flag`; C5; L2 `reset_cutscene_director`, `set_cutscene_map`, `set_cutscene_return_map(0xD0)`, `set_cutscene_id(0x6F)`, `request_cutscene_map` | **G1** | – | `station` 0..7 | – |
| C11 | `func_80800620_chchuffycont` (C6) | – | C12, C10 | none | – | any selection | – |
| C12, C30 | `func_808006A4_chchuffycont`, `func_8080070C_chchuffycont` | r `stations` | `progress_flag` | none | unlock -1: always | `station` 0..7 | – |
| C13 | `func_80800768_chchuffycont` (draw hook) | the menu | 4b-1 `current_draw_layer`; L4 `draw_option_menu`; 4a standard draw (`func_80101870`) | none | – | – | – |
| C14, C31 | `_chchuffycont_entrypoint_0`, `_1` (U7: conditions 1, 2) | r `stations`; w flag 0x66B | `current_map`, `progress_flag`, `store_progress_flag`; 4b-1 `reload_level_on_next_warp`, `set_keep_level`, `current_level`; L7 `map_level` | **G2, G3** | – | – | O6: the target or `None` |
| C15 | `func_80800A7C_chchuffycont` (C7) | r `engine_sound_position`, `engine_sound` | `_subaddieaudioloop_entrypoint_4`: 4a group 1's `kit::audio::update_loop_sound` (F25; Q-4dL8-16 (b), P1-16) | none | – | – | – |
| C16 | `_chchuffycont_entrypoint_2` (the kinds' registry) | – | – (the descriptor: update C7, alternative update 4a's `func_80105834`, draw C13, first update C8, spawn 4a's `construct_actor`, message C6) | none | – | – | the descriptor's data words: ROM content by symbol (O14) |
| C17 | `_chchuffycont_entrypoint_3` (4d F14 `chuffy_level`; `subsystems::ui::pause_menu`) | r `stations` | `progress_flag`; `map_level` | **G1** | – | – | [D] declared `void`: the value is `map_level`'s |
| C18 | `func_80800000_chtimetable` (C19) | – | L7 `first_prop_with_id_near(0x51F + index, position)`; 4a `gspropctrl` position | **G4** | – | `index` 0, 1 | – |
| C19 | `func_80800058_chtimetable` (first update) | w the scale; the actor's block (+0x28 the marker 0, +0x18 the marker 1) | 4a `Actor::set_scale`; C18 | none | – | – | – |
| C20 | `func_808000B0_chtimetable` (C21, C22, C23) | r `timetable` | – | **G5** | – | any map | – |
| C21 | `func_8080016C_chtimetable` (C27) | r `timetable` | `progress_flag`; C20 | G5 | unlock -1: none | – | the unused actor and Chuffy's map arguments dropped (unused) |
| C22 | `func_8080025C_chtimetable` (C27) | w flags | C20; `set_progress_flag` (row, 0x6B7); L2 director (map: Chuffy's, return map: `map`, id 0x72, request) | G5 | – | – | the unused actor dropped |
| C23 | `func_808002D4_chtimetable` (C25) | r `timetable` | C20 | G5 | – | – | [D] the map through the register |
| C24 | `func_80800308_chtimetable` (C25, C27) | r `timetable` | `progress_flag` | **G5** | – | – | – |
| C25 | `func_80800364_chtimetable` (C26, C27) | w behaviour bit 30 | `progress_flag(0x95)`; C24; `current_map`; C23; 4a talk `start_dialog(marker, dialog, options, Some(position), 0x42)` | none (G5 through C23, C24) | options `| 6` | – | [D] returns 1 |
| C26 | `func_80800404_chtimetable` (update) | r/w lifecycle bits 19, 20; behaviour bit 30; the block's marker positions | 4a `player_sense::position`; bt_core `vec3::set`, `add_assign`, `geometry::is_point_in_box`; C25; 4a talk `talk_button_facing(position, 250, 60, 0)` | none | – | – | – |
| C27 | `func_808005B8_chtimetable` (message hook) | w behaviour bit 30 | C22, C24, `current_map`, C21, C25; 4b-4 `func_800C0850`; 4b-4 dialog camera (`_gcdialogcamera_entrypoint_3`) with the actor's scale | G5 | the argument's halves: high the dialog, low the choice | 0x2E, 0x52; others 0 | – |
| C28 | `_chtimetable_entrypoint_0` (the registry) | – | – (the descriptor: update C26, draw 4a's standard draw `func_80101870`, first update C19, spawn `construct_actor`, message C27) | none | – | – | as C16 |

**Exceptions.** O6: C14, C31 return the target (the original writes map
and exit through pointers). O7: C5's order (leave the menu, the state,
the line or the menu's set-up in the original's order of calls), C10's
(flag before the search), C26's (box of marker 0 before box of marker 1,
then the talk button) are the original's. O8: none.

**G rows** (panic with a unique message, a DEVIATIONS row each; Q-4dL8-5):
- **G1** C10, C17: no station of the controls' table has Chuffy's here
  flag: the original reads an eighth row behind the table (two padding
  bytes and the engine sound's descriptor). Reachability unknown (needs
  every here flag clear while the cab or the pause menu asks); a glitch
  candidate.
- **G2** C14 (cab exit): in the cab with no here flag set, or at a map
  that is no station: the same read of an eighth row. Glitch candidate.
- **G3** C31 (wagon exit): the scan ends at the table's end and reads the
  row there (flag 0x95 set and no here flag, or a map that is no
  station). Glitch candidate.
- **G4** C18: no node prop 0x51F or 0x520 in the map: the original
  converts the position at address 0. Reachability: the maps' props (ROM
  data); a glitch candidate.
- **G5** C20, C24: the scans run over eleven rows, of which the table has
  seven; rows 7 to 10 are the board's dialog camera and its descriptor.
  The port panics on reaching row 7 (a map without a board row; no here
  flag set). Reachability unknown; glitch candidates.

Domain (the case checks, Q-4dL8-5, P1-22): G4 unsettled (the maps'
node props 0x51F and 0x520; one check of the maps that hold them would
settle it); G1 to G3 and G5 unsettled (the station here flags at run
time; a play test or a trace of every flag writer would settle them).

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| `D_80800B20_chchuffycont` (7 rows) | initialised data | `ChuffyTables::stations` (T1) |
| `D_8080247C_chchuffy` (7 rows) | initialised data | `station_flags` (T2) |
| `D_808024B4_chchuffy` | initialised data | `station_map_offsets` |
| `D_80800730_chtimetable` to `D_808007BB` (7 rows) | initialised data | `timetable` (T3) |
| `D_808007BC_chtimetable` | initialised data | `board_camera` |
| `D_80800B68`, `D_80800B78_chchuffycont` | initialised data | `engine_sound`, `engine_sound_position` |
| `D_80800B84_chchuffycont`, `D_808007CC`/`D_8080080C_chtimetable` | descriptors | C16, C28 (hooks named; data words ROM content, O14) |
| the actors' fields (state, flags, scale, block, marker) | stage F's actor | read and written through stage F's accessors |

`ChuffyTables` (T4) is a field of 4b-1's `Transit` (Q-4dL8-15), filled by
`bt_game`'s loader (R-1.10; no values here).

## 4. Types (ids T)

As compiled in `workers/p4d/l8/src/chuffy.rs`:

- **T1 `ChuffyStation { map, here_flag, destination_flag, unlock_flag, menu_text }`**
  [fixed]: `map: MapId`, the flags `GameFlag` (4b), `unlock_flag:
  Option<GameFlag>` (the ROM's -1 is `None`, decoded by the loader).
- **T2 `StationFlags { here_flag, destination_flag, camera_pods }`**
  [fixed]: two `GameFlag`s and the row's two further halfwords
  (`[i16; 2]`, read by wave 5's chuffy only).
- **T3 `TimetableRow { map, here_flag, dialog, destination_flag, unlock_flag }`**
  [fixed]: `MapId`, `GameFlag`, the dialog `i32`, `GameFlag`,
  `Option<GameFlag>`. F20, F21, F23, F24 take or return `MapId`.
- **Named literals** [preferred; REVIEW_CRITERIA §4.1, names after
  `maps.h` and `gameflags.h`, the header's `_UNK` flags by their use]:
  `CHUFFYS_CAB`, `CHUFFY_WAGON`, `GGM_TRAIN_STATION`, `WW_TRAIN_STATION`,
  `ICE_TRAIN_STATION` (`MapId`); `OLD_KING_COAL_DEFEATED`,
  `CHUFFY_RAISED`, `CHUFFYS_ENGINE_COOLED`, `RELOAD_LEVEL_FROM_CAB`,
  `CONTROLS_INTRODUCED`, `TRAIN_CALLED`, `SENT_FROM_WW_STATION`
  (`GameFlag`). §7's numbers are these. Code literals, not ROM content
  (R-1.10).
- **T4 `ChuffyTables`** [fixed].
- **T5 `StationSearch`** [fixed; O5] `Here` (0), `Destination` (1), `CurrentMap` (4).
- **T6 `ControlsState(i32)`** [fixed newtype; names preferred] `IDLE` 1,
  `NOT_YET` 2, `NO_STATION` 3, `MENU` 5, `ENGINE_TOO_HOT` 6.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_8080000C_chchuffy` | `station_map` | ported | C1 | fixed |
| F2 | `func_80800110_chchuffy` | `station_index` | ported (O5) | C2 | fixed |
| F3 | `func_808001DC_chchuffy` | `arrive_at_current_station` | ported | C3 | fixed |
| F4 | `func_80800264_chchuffy` | `sent_elsewhere` | ported | C4 | fixed |
| F5 | `func_80800000_chchuffycont` | `set_controls_state` | ported | C5 | fixed |
| F6 | `func_808001F8_chchuffycont` | `controls_message` (`MessageHook`) | ported | C6 | fixed |
| F7 | `func_808002C4_chchuffycont` | `controls_update` (`ActorHook`) | ported | C7 | fixed |
| F8 | `func_80800440_chchuffycont` | `controls_first_update` | ported | C8 | fixed |
| F9 | `func_8080046C_chchuffycont` | `set_menu_title` | ported | C9 | fixed |
| F10 | `func_80800540_chchuffycont` | `send_to_station` | ported | C10 | fixed |
| F11 | `func_80800620_chchuffycont` | `send_to_selection` | ported | C11 | fixed |
| F12 | `func_808006A4_chchuffycont` | `station_reachable` | ported | C12 | fixed |
| F13 | `func_80800768_chchuffycont` | `controls_draw` (`DrawHook`) | ported | C13 | fixed |
| F14 | `_chchuffycont_entrypoint_0` | `cab_exit` | ported (O6) | C14 | fixed |
| F15 | `func_80800A7C_chchuffycont` | `engine_sound` | ported | C15 | fixed |
| F16 | `_chchuffycont_entrypoint_2` | `controls_kind` | ported | C16 | fixed |
| F17 | `_chchuffycont_entrypoint_3` | `chuffy_level` | ported | C17 | fixed |
| F18 | `func_80800000_chtimetable` | `track_marker_position` | ported | C18 | fixed |
| F19 | `func_80800058_chtimetable` | `board_first_update` | ported | C19 | fixed |
| F20 | `func_808000B0_chtimetable` | `board_row` | ported | C20 | fixed |
| F21 | `func_8080016C_chtimetable` | `can_call_train` | ported | C21 | fixed |
| F22 | `func_8080025C_chtimetable` | `call_train` | ported | C22 | fixed |
| F23 | `func_808002D4_chtimetable` | `station_dialog` | ported | C23 | fixed |
| F24 | `func_80800308_chtimetable` | `chuffy_map` | ported | C24 | fixed |
| F25 | `func_80800364_chtimetable` | `board_speak` | ported | C25 | fixed |
| F26 | `func_80800404_chtimetable` | `board_update` (`ActorHook`) | ported | C26 | fixed |
| F27 | `func_808005B8_chtimetable` | `board_message` (`MessageHook`) | ported | C27 | fixed |
| F28 | `_chtimetable_entrypoint_0` | `board_kind` | ported | C28 | fixed |
| F29 | `func_80800494_chchuffycont` | `fill_station_menu` | ported | C29 | fixed |
| F30 | `func_8080070C_chchuffycont` | `reachable_count` | ported | C30 | fixed |
| F31 | `_chchuffycont_entrypoint_1` | `wagon_exit` | ported (O6) | C31 | fixed |

Counts: 31 originals (uffy 4, uffycont 16, timetable 11); planned 31,
merged 0, split 0, deferred 0, dropped 0.

Forwarders (R-object): 4d F14's `chuffy_level` to F17; U7's
`chuffy_cab_exit`, `chuffy_wagon_exit` call F14, F31 directly (same
crate, sibling leaves of one root: allowed by R-leaf through the root;
named on 4b-1's `TransitWorld` if the root prefers, Q-4dL8-15). Wave 5's
chuffy calls F1 to F4 (R-up: public functions of the leaf). The two
descriptors join the kinds' registry (stage F's A4).

## 6. The cut

Files `world/transit/chuffy.rs` (F1 to F17, F29 to F31) and
`world/transit/chuffy/timetable.rs` (F18 to F28). No function over 80
lines (F5 and F26 are the longest, about 45 each).

## 7. Idioms

- **F1.** The station's word: low halfword the first offset, high the
  second. Each offset names a halfword of the ROM's first 64 KiB; the
  original reads the aligned word and takes its low half for an offset
  with bit 1 clear, its high half otherwise, so the halfword read is the
  one at the offset with bit 1 flipped (`RomSource`, big-endian). The
  second is added only when its offset is not 0. Result: the sum plus
  0xA0 (32 bits).
- **F2.** `CurrentMap`: the first station whose F1 map is the current map;
  `Here`, `Destination`: the first station whose flag of that column is
  set. None: `None`.
- **F5.** If the state was `MENU`: the menu destroyed (block 1), the main
  player's control lock popped (0), the target classes 2. Then the state
  setter. By the new state: `NOT_YET` line 0xF96, `NO_STATION` 0xD80,
  `ENGINE_TOO_HOT` 0x12C5 (each options 0xE, the actor's position, 0x42);
  `MENU`: the count of reachable stations, the menu in block 1, the
  main player's control lock 2, the option count (at most 5), the word
  +0x04 the full count, mode 0, F9, the layout (0, 1, 3, 4.0), the
  box layout (0x41, 0x22, 0x20, 0.8, 1.0; Q-4dL8-21, P3-16), the float +0x18 0.1,
  start, the target classes 10.
- **F6.** 0x91: the talk request. 0x20 (`(index, OptionEvent)`, P2-139):
  event 3: F11 with the index, then `IDLE`; 0: F29; 2: `IDLE`. 0x2E: `IDLE`. Others: 0.
- **F7.** F15 first. `IDLE`: flags 0x66D and 0x86 clear and the player
  within 250: line 0xFAC without a camera target, flag 0x66D set. With
  the talk request and the talk button (100): flag 0x86 clear: talking
  off, `NOT_YET`; no reachable station: talking off, `NO_STATION`; else
  `MENU`. `MENU`: the menu's frame. The talk request is cleared.
- **F10.** The ice station (map 0x12A) without flag 0x171: `ENGINE_TOO_HOT`
  only. Else the station's destination flag; the station with Chuffy's
  here flag (G1); at map 0xEC the flag 0x6E7; the director: reset, the map
  of Chuffy's station, the return map 0xD0, id 0x6F, the request.
- **F14 (cab).** In map 0xD0: Chuffy's station (G2) with exit 2; flag
  0x66B set: the level is reloaded on the next warp; else the level kept
  when the station's level differs from the cab's; the flag 0x66B stored
  0; the target. Elsewhere: the station of the current map (G2); with
  Chuffy there: map 0xD0, exit 1, the level kept when the cab's level
  differs from the current; else `None`.
- **F31 (wagon).** In map 0x121: without flag 0x95 map 0xD7, exit 3; else
  Chuffy's station (G3), exit 3; the level kept when it differs from the
  wagon's; the target. Elsewhere: the station of the current map (G3);
  with Chuffy there, or in map 0xD7 without flag 0x95: map 0x121, exit 1,
  the level kept when the wagon's differs from the current; else `None`.
- **F26.** While not talking: the player's position; box one from
  (−500, 0, −700) to (0, 1500, 700) around marker 0, box two from
  (0, 0, −700) to (500, 1500, 700) around marker 1; on entering a box
  (its lifecycle bit 20 or 19 clear) F25 with 0xD07 and options 1 and
  the bit set; outside the bit cleared. Then in state 1 with the facing
  talk button (250, 60): F25 with 0 and options 9.
- **F25.** Dialog 0: with flag 0x95, Chuffy here: 0xCF4, elsewhere F23;
  without: 0xCF3. Talking on; 1.
- **F27.** 0x2E: talking off; the dialog 0xD06 with choice 1: F22 with
  Chuffy's map and the current; the station dialogs 0xCF5 to 0xCFB: if
  F21, F25 with 0xD06 and options 0x48 and 1 (no clearing); then (and
  for 0xCF4) the dialog's choice cleared. 0x52: the dialog camera.

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N1 | the station tables | `ChuffyStation`, `StationFlags`, `TimetableRow`, `ChuffyTables` |
| N2 | `func_80800110`'s modes | `StationSearch` |
| N3 | the controls' states 1, 2, 3, 5, 6 | `ControlsState` constants [preferred] |
| N4 | the functions | as §5 |
| N5 | lifecycle bits 19, 20 (the board), behaviour bit 30 | the board's "in box two", "in box one", "talking" (the controls: bit 19 "talk requested") [preferred; stage F's flags stay raw] |

## 9. For the specification and the adapter

- **ROM content:** the six tables and the two descriptors' data from the
  build's data; F1 reads the ROM itself (the adapter serves the ROM).
- **Cases:** each station with and without each flag; every here flag
  clear (G1 to G3, G5 as unit tests); the cab, the wagon, map 0xD7 with
  and without flag 0x95; levels equal and different; the menu's count 0,
  1, 5, 6, 7; the replies 0, 2, 3 and others; the board's boxes on their
  edges (`is_point_in_box`'s bounds), entering twice, talking on; every
  dialog of F27, choice 0 and 1.
- **Stubs and allowed callees:** the progress flags, the warp's level
  calls, the director, the menu, the talk kit, the dialog, the player's
  position and the sound are stubs recording their arguments; the actor's
  fields are the case's actor; bt_core's math runs.

## 10. Considered and rejected

- **Port rows 7 to 10 of the board's scans** (reading the camera and the
  descriptor as rows): the rule for reads beside a block is a panic (G5).
- **One table for the controls and the boards:** the TUs hold different
  rows (the boards' have dialogs, the controls' menu texts), in different
  orders; kept as the ROM has them.
- **Decoding F1's maps at load:** F1 reads the ROM at each call; the
  values are equal, but the reads are the original's (and a check the
  oracle cannot serve); kept as calls.
- **The mapping's `rust_notes` for `ch/uffy.c`: plain `MapId` constants
  for F1's ROM-read maps (a DEVIATIONS row):** F1 is ARCHITECTURE §4.9's
  check and its reads are observable calls; the maps are ROM content
  (R-1.8, R-1.10). Kept as reads (above).
- **The mapping's `rust_notes` for `ch/timetable.c`: the rows as a
  `const` array:** ROM content (R-1.10); the loader fills T4. Only the
  literals the code itself compares are constants (§4).
- **One `ChuffyStation` table for `uffy.c` and `uffycont.c`** (the
  mapping's `ch/uffy.c` note): the ROM holds two tables with different
  columns (T1's menu texts and unlock flag, T2's camera pods); one table
  would make the loader build rows the ROM does not have.
- **Raw `i32` flags and maps in the rows** (this plan's first form):
  `GameFlag`, `MapId` exist (REVIEW_CRITERIA §4.1, §4.10).

## 11. Open questions (ids Q)

- **Q-4dL8-21 (against L4, T18 `OptionMenu`).** `_gcnewoption_entrypoint_40`
  is not in T18: proposed `OptionMenu::set_colours(&mut self, first: i32,
  second: i32, third: i32, fourth: f32, fifth: f32)` (L4 names the
  fields).
  **Settled (2026-11-18, P3-16):** L4, the owner, read the fields: ep40 is `OptionMenu::set_box_layout(x, y, spacing, scale, open_extent)`, not `set_colours`.
- **Q-4dL8-22 (against stage F / ARCHITECTURE §4.9).** F1 needs a
  big-endian halfword at a byte offset of the ROM: proposed
  `RomSource::halfword(offset: u32) -> u16` through the world.
  **Answered (2026-11-18, P2-17):** accepted: `RomSource::halfword(offset) -> u16` (ARCHITECTURE §4.9).
- **Q-4dL8-16 (up-calls, continued).** (b) `_subaddieaudioloop_entrypoint_4`:
  the mapping gives it to 4a's `kit::audio`, the interface's table of
  wave-5 callees to `actors::enemies::gargoyle`; which owner, and its
  name.
  **Answered (2026-11-18, P1-16):** the audio loop goes to its mapped owner, 4a's `kit::audio`, not to the gargoyle; the call stays one per callee module (no `TransitUpcalls`; `warps.md` §11).
- **Q-4dL8-19 (continued).** 4a's talk `start_dialog` with
  `camera_target: Option<&Vec3>` (F7's first-visit line passes none).
  **Answered (2026-11-18, P2-57):** `camera_target: Option<&Vec3>`; the original tests it for null.
- **Note for wave 5 (`actors::npc::chuffy`).** It passes
  `station_index(Destination)` to `station_map` without a test; for
  `None` the original reads before the table (a G row of that caller).
- Shared: Q-4dL8-15 (`ChuffyTables`), Q-4dL8-5 (G1 to G5), Q-4dL8-6 (the
  O5 of F2).
- **The mapping entries (`ch/uffy.c` part, `ch/uffycont.c`,
  `ch/timetable.c`), answered here:** flag 0x86 is
  `OLD_KING_COAL_DEFEATED` (gameflags.h); 0x66B, 0x6B7, 0x6E7 are named
  by their use (§4); 0x6E4 is read only in wave 5's part of `uffy.c`. The
  ROM-read maps are ARCHITECTURE §4.9's anti-tamper check (the same code
  as the warp pads'), kept as calls (Q-4dL8-22). The exits' out-pointers
  become a returned target (O6); the descriptor written as C in
  `uffycont.c` is C16's data (O14). The timetable TU belongs under
  `world::transit::chuffy` (§6). The boards' eleven-row scans are G5.

## 12. Checks

- [x] The C of all 31 functions read in full; each appears once in §5.
- [x] Contract complete; G1 to G5 named with reachability.
- [x] Thresholds: the boxes, the ranges 100 and 250, the option count in §9.
- [x] Pointers into tables: station indices checked (G rows); `None` for -1.
- [x] Flags and closed sets: `StationSearch` (O5), `ControlsState`.
- [x] No `&mut` output (F14, F31 return the target).
- [x] O9: no stop inside a store sequence.
- [x] No duplicate type (grepped `ChuffyStation`, `TimetableRow`,
      `StationSearch` in `types.toml` and the crates); the flags and maps
      use the existing `GameFlag`, `MapId`.
- [x] No function over 80 lines.
- [x] No placeholder name.
- [x] Initialised data: six tables and two descriptors, ROM content, no values.
- [x] No body, formula or quoted C.
- [x] Declarations compile (`src/chuffy.rs`, `ChuffyCalls` and the kind stand-ins in `src/iface4d.rs`).
- [ ] Not checked: F1 against the oracle (its ROM read writes nothing);
      G1 to G5's reachability (flags and props at run time, ROM data).
