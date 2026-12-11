## Findings: bt_game_core::world::transit::{chuffy, chuffy::timetable} (wave 4d, l8/chuffy, TUs `overlays/ch/uffycont.c`, `overlays/ch/timetable.c` and four functions of `overlays/ch/uffy.c`)

The 31 functions (5320 bytes) of Chuffy the train's travel logic: the engine's station table (4 functions of `ch/uffy.c`, overlay `chchuffy`), the cab's controls and the stations' exits (16 of `ch/uffycont.c`, overlay `chchuffycont`) and the station boards (11 of `ch/timetable.c`, overlay `chtimetable`). The 8-byte loader stubs `_ch..._entrypoint_N` are not ported. `ch/uffy.c` stays partly ported (the rest of it is wave 5's); the other two TUs are complete.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_8080000C_chchuffy` | `station_map` | 1200 | 0 | 0 |
| `func_80800110_chchuffy` | `station_index` | 1200 | 0 | 0 |
| `func_808001DC_chchuffy`, `func_80800264_chchuffy` | `arrive_at_current_station`, `sent_elsewhere` | 1200 each | 0 | 0 |
| `func_808006A4_chchuffycont`, `func_8080070C_chchuffycont` | `station_reachable`, `reachable_count` | 800 each | 0 | 0 |
| `chchuffycont_entrypoint_3` | `chuffy_level` | 792 (8 glitch cases left out, G1) | 0 | 0 |
| `chchuffycont_entrypoint_0` / `_1` | `cab_exit` / `wagon_exit` | 655 / 644 (145 / 156 left out, G2 / G3) | 0 | 0 |
| `func_80800000_chchuffycont` | `set_controls_state` | 2000 | 0 | 0 |
| `func_808001F8_chchuffycont` | `controls_message` | 2000 | 0 | 0 |
| `func_808002C4_chchuffycont` | `controls_update` | 2000 | 0 | 0 |
| `func_80800440_chchuffycont`, `func_8080046C_chchuffycont`, `func_80800494_chchuffycont` | `controls_first_update`, `set_menu_title`, `fill_station_menu` | 2000 each | 0 | 0 |
| `func_80800540_chchuffycont` / `func_80800620_chchuffycont` | `send_to_station` / `send_to_selection` | 1982 / 1995 (18 / 5 left out, G1) | 0 | 0 |
| `func_80800768_chchuffycont`, `func_80800A7C_chchuffycont` | `controls_draw`, `engine_sound` | 2000 each | 0 | 0 |
| `chchuffycont_entrypoint_2` | `controls_kind` | 20 | 0 | 0 |
| `func_80800000_chtimetable`, `func_80800058_chtimetable` | `track_marker_position`, `board_first_update` | 1500 each | 0 | 0 |
| `func_808000B0_chtimetable`, `func_808002D4_chtimetable` | `board_row`, `station_dialog` | 1500 each | 0 | 0 |
| `func_8080016C_chtimetable`, `func_8080025C_chtimetable` | `can_call_train`, `call_train` | 1500 each | 0 | 0 |
| `func_80800308_chtimetable` | `chuffy_map` | 1491 (9 left out, G5) | 0 | 0 |
| `func_80800364_chtimetable`, `func_80800404_chtimetable` | `board_speak`, `board_update` | 1500 each | 0 | 0 |
| `func_808005B8_chtimetable` | `board_message` | 1497 (3 left out, G5) | 0 | 0 |
| `chtimetable_entrypoint_0` | `board_kind` | 20 | 0 | 0 |

### Design

Free functions over two narrow service traits, as `restart.rs` does: `StationServices: TransitState` (the cartridge word read, the current map, the game flags, the maps' levels, the two level-change requests) for the station functions and the exits, and `ChuffyServices: StationServices + ActorWorld` (the dialog and talk kit, the option menu's methods one per original entrypoint, the cutscene director, the node-prop search, the target classes, the animation state, the control lock, the loop sound, the dialog camera) for the actors. One method per original callee, so the oracle compares the order of the calls. The tables are the case state `Transit::chuffy_tables` (`ChuffyTables`, replacing wave 4b's empty declaration): the controls' stations (`D_80800B20_chchuffycont`), the engine's flags and map offsets (`D_8080247C_chchuffy`, `D_808024B4_chchuffy`), the boards' rows and dialog camera (`D_80800730_chtimetable`, `D_808007BC_chtimetable`), the engine's sound position and loop sound (`D_80800B78_chchuffycont`, `D_80800B68_chchuffycont`); only symbols and sizes are named, never values. The two descriptors (`controls_kind`, `board_kind`) set only the unit's own hooks over `..ActorInfo::default()`; the actor id, model, flags and generic hooks are ROM content (O14) and the loader's. `chuffy.rs` holds F1 to F17 and F29 to F31, `chuffy/timetable.rs` F18 to F28; the unit tests share a probe world (`chuffy/probe.rs`, test only).

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F1 (accepted `RomSource::halfword`) | the service is the original's word read, `StationServices::rom_word`, and `station_map` takes the half itself | the original reads one word per call (the aligned word for an offset with bit 1 set, taking its high half); the oracle compares those reads | oracle (`station_map`) and the unit tests |
| `ExitTarget` of unit U7 for F14, F31 | an own `ChuffyExit { map, exit }`, returned as `Option` | U7 is not on main; the original writes the map and exit through two pointers and returns whether it did (O6) | adapter writes them into the out objects |
| the plan's per-function `Option<NodePropRef>` for G4 | `first_prop_with_id_near` returns `None`, the port panics with the message of G4 | the original converts a position at address 0 | unit test |
| the scans of F20, F24 over eleven rows | the port scans the table's seven rows and panics at the end (G5) | the original reads the four rows behind the table (the camera and the descriptor) | unit tests; the oracle leaves the cases out |
| the plan's F27 argument order question (`F24()` first, then the current map) | confirmed: `call_train(chuffy_map, map)` | the oracle's call log matches over 1497 cases | oracle |

### C lookups

All three TUs are asm-only in the decomp: the order of the calls, the registers of the arguments (the exits take two out pointers `a0`, `a1`; the board's functions take an unused actor and Chuffy's map in `a0`/`a1` and the map in `a2`; the track marker function takes the out vector in `a2`), the literals (maps `0xD0`, `0x121`, `0xD7`, `0xEC`, `0x12A`, flags `0x86`, `0x95`, `0x171`, `0x66B`, `0x66D`, `0x6B7`, `0x6E7`, the lines, the boxes) and the byte tests of the lifecycle and behaviour bits come from the disassembly of the ELF in `oracle_build/us` (dumps of the three overlays in `scratch/`), and the oracle's stub logs confirmed them. A finding of the unit tests, not of the C: the local block of the board (the two track markers) is native-endian bytes in the port and big-endian words in the original's memory; the adapter swaps them.

### Glitch candidates and narrowed domains

- **G1** (`send_to_station`, `send_to_selection`, `chuffy_level`): no station has its here flag set; the original reads an eighth row behind the table. The port panics with "glitch candidate G1".
- **G2** (`cab_exit`): in the cab with no here flag set, or at a map that is no station (the scan runs behind the table). Panics ("G2").
- **G3** (`wagon_exit`): the same for the wagon (flag 0x95 set and no here flag set) and for a map that is no station. Panics ("G3").
- **G4** (`track_marker_position`): no node prop 0x51F or 0x520 near the board: the original converts a position at address 0. Panics ("G4"); the oracle's stub always finds a prop.
- **G5** (`board_row`, `chuffy_map` and with them `station_dialog`, `can_call_train`, `call_train`, `board_speak`, `board_message`): the scans run over eleven rows where the table has seven. Panics ("G5").
- The oracle's test leaves a case out when the port ends with a panic that names a glitch candidate (counted: 8, 145, 156, 18, 5, 9, 3 above); every other case is compared.
- Domains narrowed by the test's populate step: `station_index`'s search is 0, 1 or 4 (the callers' values; plan O5); the player's position read by `board_update` is finite (a NaN makes the console's box comparisons trap, the port does not); the current map and the maps handed to the board's functions are drawn from the build's table in most cases (read at run time, never written down).
- No glitch candidate that the game can reach was found: the stations' flags are set by the game's own sequence.

### Declarations

`integration/mapping.toml`: `ch/timetable.c` and `ch/uffycont.c` set to ported (every function is on main), `ch/uffy.c` to in progress (four of its 37 functions are ported); the old `rust_notes` kept plus one sentence each. `integration/types.toml`: `ChuffyStation`, `StationFlags`, `TimetableRow`, a full `ChuffyTables` replacing the provisional entry, `StationSearch`, `ControlsState`, `ChuffyExit` (origins only where a C typedef exists: `ChuffyStationRecord`, `TimetableEntry`). `integration/lib_rs.txt`: the adapter's `pub mod` line.

### Deferred (what other units replace)

No deferred entries. The callers of the exits (unit U7's section skip, the pause menu's level hook) and wave 5's chuffy (which calls F1 to F4) use the public functions; the descriptors join the kinds' registry in stage F.

### Helpers

None beyond the adapter's own (`pub const SPEC`, `SPECS`, `candidate`).

### Oracle and gate runs

9 oracle runs (`w2-o0001` to `w2-o0009`); the last passed (31 entries in 6 specifications, 0 mismatches, 17 s; o0009 only after the adapter's clippy fixes). Earlier runs failed on: an out-of-domain search value (2, 3) of `station_index`; specification typos (an undefined layout, an unsigned special for a signed word); the node-prop search's pointer arguments and the out pointer into the actor's block; the actor's scale not written back by the shared actor writer; the board's local block's byte order; and a NaN player position (the console's box test traps). Gate runs: two (`gate_full.sh 2 --no-stamp`); the first was red on `lint_port.py` (hash-ordered containers in the test probe, now ordered maps) and on the release clippy of `port_tests` (`field_reassign_with_default`, `option_map_unit_fn` in the adapter); the second is quoted in the final message.

### Unit tests

75 tests under `chuffy::tests` (47) and `chuffy::timetable::tests` (28), over a probe world that logs every service call: the word reads of the station map, the three searches, arrival and sent-elsewhere, reachability, every state of the controls and its menu (counts 4 to 7 around the five boxes), every message and menu event, the update's three paths, the sends (the ice station, the witchyworld flag), both exits with their level logic, G1 to G5, the board's boxes at their edges, the speak and message paths with every line, and `fn_addr_eq` for each hook of both descriptors.

### Mutation check

`scripts/gen_chuffy_mutants.py` generated 322 mutants of `chuffy.rs` and `chuffy/timetable.rs` (everything before `#[cfg(test)]`: comparisons, boolean and arithmetic operators, constants, deleted statements, hand-written swaps of arguments, dialog targets and cutscene maps, swapped and dropped hook pointers of the two descriptors), once; the file was not regenerated, three copies were appended (chuffy-322 to -324, see below). Rounds: `w2-0002` (000 to 064), `w2-0003` (065 to 189), `w2-0004` (190 to 321), then the final round `w2-0005` on the final tree (every mutant except the eight that do not compile or duplicate another; its result is quoted in the final message and lies at `workers/w2/mut/w2-0005/result.md`).

Non-caught mutants of the rounds before the last tree edit, and what became of them:

- **caught-unit (the oracle did not catch them, a unit test did):** the descriptors' hook swaps (chuffy-294, -295, -300, -301: the oracle's descriptor getters return one fixed pointer, so hook identity is checked by the `fn_addr_eq` unit tests, as planned); constants whose value the specs' stubs do not constrain: the menu's five-box limit (chuffy-024, `the_menu_shows_at_most_five_boxes`), the draw hook's layer (chuffy-151, -153, `the_draw_hook_draws_the_menu_in_its_layer`), the line 0xCFB (chuffy-195, `other_lines_do_nothing`), the box edges of the second box (chuffy-222, -224, -225, `the_boxes_are_strict_and_around_the_markers`) and the two flag stores of `arrive_at_current_station` (chuffy-059, -060, `arriving_sets_the_here_flag_and_clears_the_destination`). Each is a gap of the specs' random draws, not of the port; they stay unit-test-only.
- **survived, equivalent:** chuffy-042 (`address & 2` to `& 3` in `rom_halfword`; only halfword-aligned offsets are ever passed, so bit 0 is never set); flagged on the original entry.
- **survived, gap closed:** chuffy-212, -214, -216, -217 (the first box's edges: -500, -700, 1500, 700). The unit tests only probed box two; the new test `box_one_is_strict_and_left_of_its_marker` does the same for box one.
- **build-error:** chuffy-155 (`||` of a closure), -210, -211, -218, -219 (the array length of a `[f32; 3]` type), -229 and -254 (`||` in a let chain). -155, -229 and -254 have appended copies that compile (chuffy-322, -324 and the equal chuffy-255); the array lengths are a type, there is nothing to mutate and no copy.
