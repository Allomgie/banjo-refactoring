# Plan: `subsystems::minigame::jiggywiggy_challenge` (the challenge part of `su/jiggy.c` and the board controller of `ch/jiggy/gamenew.c`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `session_prepare` → `prepare_special_sequence`; `set_trip_return` → `set_special_sequence_return`; `start_trip` → `start_special_sequence`; `end_trip` → `return_from_special_sequence`.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Answers applied (2026-12-12):** Q-5c11-1 to Q-5c11-17 (P2-35,
> P2-36, P2-37, P1-03, P2-31, P4-04, P1-08, P1-11 in this plan; P1-13,
> P1-05, P2-22, P1-10 in `multiplayer_fps.md`; P1-17, P2-10 in
> `mr_fit.md`; P2-10 in `cactus_of_strength.md`; P4-04 in
> `jiggywiggy_board.md`), with P1-02, P1-24 and P4-01 in the rows;
> open: none.

> **Progress note (group planner 5c-11, updated 2026-12-12).**
> - Cut into 5 units (§0.1): `jiggywiggy_challenge` (this),
>   `jiggywiggy_board`, `mr_fit`, `multiplayer_fps`, `cactus_of_strength`.
>   All five written; the group report is the last section of this
>   file. **Done.**
> - TUs read in full: `su/jiggy.c` (all 26 entry points, the challenge's
>   15 planned here, the rest checked against 4d L4), `ch/jiggy/gamenew.c`,
>   `ch/fantasy/athlete.c`, `ch/fpsgame.c`, `sc/radar.c`,
>   `su/deathmatch.c`, `ch/cactusofstrength.c`; every function. Callees in
>   no plan were read in `core2` where a name depended on it
>   (`func_800A9B84`..`func_800A9CD0`, `func_800FE844`, `func_800FE734`,
>   `func_800FCD14`, `func_800C082C`).
> - Scratch crate `workers/p5/g5c11`: 5c-10's stand-ins copied, `group.rs`
>   and the four modules declared; `cargo check` clean (§12, group report).

## 0. The group (5c-11, puzzle, sport and multiplayer games)

141 functions in seven TUs (one shared), about 5,260 lines of C: the
Jiggywiggy challenge (a timed jigsaw on an off-screen picture), Mr. Fit's
two sports events, the multiplayer first-person shooter with its radar
and spawn points, and Witchyworld's Cactus of Strength. None of them uses
5c-6's sub game; the shooter uses 5c-6's scoreboard.

### 0.1 The cut

| Unit (plan) | Modules (mapping targets) | TU | Functions | Lines (C) |
|---|---|---|---|---|
| `jiggywiggy_challenge.md` (this) | `jiggywiggy_challenge` (files `jiggywiggy_challenge.rs`, `pieces.rs`, `board.rs`) | `su/jiggy.c` (15 of 26), `ch/jiggy/gamenew.c` (20 of 42) | 35 | ~1,100 |
| `jiggywiggy_board.md` | `jiggywiggy_challenge` (files `pieces.rs`, `board.rs` draw, `cursor.rs`, `highlight.rs`) | `ch/jiggy/gamenew.c` (22 of 42) | 22 | ~820 |
| `mr_fit.md` | `mr_fit` | `ch/fantasy/athlete.c` | 20 | 1,238 |
| `multiplayer_fps.md` | `multiplayer_fps` (+ `::radar`, `::spawn_points`) | `ch/fpsgame.c`, `sc/radar.c`, `su/deathmatch.c` | 44 | ~1,600 |
| `cactus_of_strength.md` | `cactus_of_strength` | `ch/cactusofstrength.c` | 20 | 502 |

Sum: 141. The mapping puts `su/jiggy.c`'s challenge functions and the
whole of `gamenew.c` into one module (`jiggywiggy_challenge`); the module
is split into two plans because `gamenew.c`'s 42 functions do two jobs:
the game's rules (this plan) and the picture, cursor and highlight (the
board plan). Both plans share §0 and one F numbering (F1..F53; the
`cargo check`ed declarations carry the ids). `sc/radar.c` and
`su/deathmatch.c` are the shooter's (their callers are `ch/fpsgame.c`
and the shooter's respawn in `bs/firstp`) and become submodules of
`multiplayer_fps` (ARCHITECTURE §4.14). Every module is
`bt_game_content::subsystems::minigame::<module>` (D-14).

### 0.2 Conventions (as 5c-9 §0.2 and 5c-10 §0.2)

The group takes 5c-9's §0.2 as written (kinds by K2, hooks by K3/K5,
states as `AnimationIndex` constants in `states`, blocks by K1, ROM tables
as `<Module>Data` in `Content::minigames` (K6), T26 for integers in
floats, literals in `names::`, every random draw named in order) and
5c-10's two additions (4b g2's timer names: `start_timer`,
`enable_timer` = `func_800CE88C`, `set_timer_time` = `func_800CE980`,
`timer_running` = `func_800CEAA8`, `timer_expired` = `func_800CEAD0`).
Three additions of this group:

- **Controller phases that are not animation states.** The Jiggywiggy
  board and the shooter keep their phase in a word of their own block
  (board: local +0x28; shooter: data block 0 +0x550) and never set the
  animation state. They get an O7 newtype (`BoardPhase`, `Phase`), not
  `AnimationIndex` constants.
- **ROM reads at run time** (ARCHITECTURE §4.9, 4d L4 §7): the piece
  programs (C25) read one ROM word by bus address, as
  `func_80800000_sujiggy` does: `rom_word(offset)` through
  `bt_rom::read::RomSource::read_word`, the stub with I27's `base`
  (Q-4dL4-35 (a)). The offsets are code literals (`PieceProgram`).
- **Delayed calls with a function** (QUESTIONS_W4_W5 D1, 5a-1's
  `DelayedCall`): `func_800C9DE4(seconds, func_800FC6B0, track)` and
  `func_800C9E20(seconds, func_800FC63C, a, b)` become
  `schedule(seconds, DelayedCall::StartJingle(track))` and
  `DelayedCall::StartTrackAt(a, b)`; `bt_game` maps them (two new arms,
  declared in the scratch crate's `services.rs`).

### 0.3 Flag views and fields the group touches (R-bit, L1)

- Board: `kind_latch` (`unk64_20`) "untimed run" (C17); `kind_value`
  (`unk6C_0`) the elapsed seconds of a solved run (C18, read by C15).
- Highlight: `kind_latch` "colours set" (board plan C14).
- Mr. Fit: `unk79_4` the talk phase (`TalkPhase`, 0..3), `unk64_19`
  "lost", `unk64_20` "won"; states 12 and 26 also clear bit 3 of the
  byte +0x65, lifecycle bit 19 (4a's neutral `kind_latch_2`, P1-17,
  Q-5c11-14); `target_yaw` +0x54 and the saved yaw
  +0x50, `timer` +0x58; the speeds +0x24, +0x30 and the crossing values
  +0x2C, +0x34 are local words.
- Cactus puck: the hit bits in the word at +0x50 (T26 `word_of`, the
  slot of `target_pitch`), `partner` +0x3C, `kind_value` the pad's
  countdown, `unk64_16`.
- Shooter: `placement_value` of the spawned pickups := 0x33 (5-0's
  accessor).

### 0.4 Messages the group reads or sends (P1-03's table, P1-01's rule; Q-5c11-4)

| Id | Name (this group) | Receiver | Sender |
|---|---|---|---|
| 0x2E, 0x30 | `DIALOG_ENDED`, `DIALOG_CHOICE` (5c-9) | board, Mr. Fit | dialog |
| 0x52, 0x57, 0x1F | `DIALOG_CAMERA`, `DIALOG_SHOT`, `PRE_DRAW` (5c-5, 4a) | Mr. Fit | dialog camera, framework |
| 0x40 | `SHOT` (5c-9) | cactus pad; the shooter's eggs (sent) | eggs; shooter |
| 0x0A | mod: `cactus_of_strength::messages::LAUNCH` (P) (0x0A has no global, P1-01; 5c-9's `WARN` is another module's) | cactus puck | cactus pad |
| 0x0B | `SHOT_END` (5a-1's global, P1-03; argument 2) | cactus puck | outside the TU |
| 0x90 | `EXPLODED` (4d L5's global, W4; the exploder's report; P1-03, round 2's D2) | cactus bell | the exploder (`ch/exploder.c`, 4d L5), the only sender |
| 0x95 | `ACTIVATED` (global, P1-03) | puck, bell | outside the TU |
| 0x45 | mod: `multiplayer_fps::messages::REMOVE_EGG` (P) (P1-03: 0x45 a module constant per sender; 5c-9's `GAME_OVER` is the Zubbas') | the shooter's eggs | shooter |
| 0x4F | `DISMISS` (4d L9; P1-03: the receiver ends) | the oldest egg | shooter |
| 0x49 | `MAP_LOADED` (4a g2 N47, P1-02) | shooter | framework |
| 0x70..0x75 | `KILL`, `DOWN`, `SHOW_EGG_POPUP`, `EGG_PLACED`, `EGG_GONE`, `SET_TIMED_PICTURE` (P) (P1-03: as planned) | shooter | `bs/firstp`, `bs/sub`, `bs/beemain`, `ch/egg/proximity` (0x72: no literal sender found) |
| 0x78 | `ROUND_OVER` (P) (P1-03: as planned) | the actors of the id (`func_80101238(0x78, 0)`) | shooter phase 4 |

### 0.5 Shared helpers

- **G1. No shell helper of 5c-9/5c-10 is used** (F-H1..F-H5): the
  shooter's results (`multiplayer_fps.md` C13, phase 6) rank by
  `highlight_result`, not by F-H3's flash and sort, and write the
  tournament in phase 7: its own function. No fourth copy.
- **G2. The guarded line** (`set_side_flag(0)`, say, `set_side_flag(1)`;
  4b g4 F100, whose bit 3 `RESULT_LINE_GUARD` names this game): one
  private helper `board::say_guarded` for the board's seven calls.
- **G3. Mr. Fit's shot helpers** have heggy's and the saucer's shape
  (phase 1 framed, 2 node shot), not 5c-5's `dialog_shot` (Q-5c9-7).
- **G4. The colour fade of a cell part** (`func_800EDE54` on
  `func_8010649C(actor, 0x190 + i)`): board C4 and highlight C14 share
  `highlight::fade_part`.

### 0.6 Demand of the group (R-up)

Declared in `group.rs` (`GroupStandins`) with the original in the doc:

- `bt_rom`: `rom_word` (4d L4's), `reflight_tamper_value` (4d L4's name
  in `bt_rom::verify`).
- Platform: `cpu_count` (`osGetCount`; stubbed in the oracle).
- Session trips (`core2/1E831D0`, in no plan; read): `func_800A9B84`
  (empty), `func_800A9B8C` (the return map and entrance),
  `func_800A9BA0` (start a trip: kind, map, entrance), `func_800A9C50`
  (end it), `func_800A9CD0` (the trip's kind; the board draws in kind 1).
- Music: `func_800FE844`, `func_800FE734` (store a byte of the music
  state), `func_800FCD14` (a playing track's tempo).
- 4b: `increment_progress_counter` (F17 `func_800DA944`),
  `set_side_flag` (g4 F100), `dialog_active` (`func_800C0638`).
- Strings: `_gldbstring_entrypoint_0..2` (4d's `bt_assets::text::strings`
  `acquire`, `find_string`, `release`, unchanged; the puzzle's own world
  method `puzzle_world_string`, Q-5c11-8, P1-11).
- Multiplayer: `_gcstatusDll_entrypoint_11`, `_13`..`_19`,
  `_gcfrontend_entrypoint_10`, `_badeathmatch_entrypoint_7/9/10/11`,
  `_bsfirstp_entrypoint_3/4/5`, `_bainvisible_entrypoint_3/8`,
  `func_800A18C8`, `func_800A1870`, `func_800A38F0`, `func_80093370`,
  `func_8009337C`, `func_800F44DC`, the view fades `func_800C968C`,
  `func_800C96CC`, `func_800C9714`.
- The post-frame hook (`PostFrameHook`, Q-5c11-3).

All of these: Q-5c11-6 (P4-04: the coordinator names the owners, the
owner's name wins at port time; wave-4 change: work item W-20).

### 0.7 The group's questions

Q-5c11-1 to Q-5c11-8 are in §11 of this plan; the units continue the
numbers (Q-5c11-9 to -13 `multiplayer_fps.md`, Q-5c11-14, -15
`mr_fit.md`, Q-5c11-16 `cactus_of_strength.md`, Q-5c11-17
`jiggywiggy_board.md`). Answers to questions addressed to this group are
in the group report (end of this file).

## 1. Summary

In the temple, Jiggywiggy (5c-5's `master_jiggywiggy`) starts a run
(`start_challenge`); the game goes to the puzzle room of the next world,
where the **board** deals 20 pieces of a picture into a tray (some held
back, some turned once every world is open), explains the rules and
starts a clock. The player picks pieces from the tray, turns them (only
once every world is open) and places them on the board's cells; a wrong
piece stays on its cell until picked again. When every piece is right,
the board says the result (with the best time once every world is open)
and offers another try; when the time runs out it says so. The run then
ends (`end_challenge`) or restarts (`retry_challenge`); back in the
temple the Master asks `challenge_result_pending` and
`finish_challenge`.

This plan: the 15 progress functions of `su/jiggy.c` (flags and
counters), the board's controller (entry 0, first update, update,
message hook, on-remove), the run's start, solved and time-up paths, and
the piece rules (shuffle, pick, drop, place, turn, show home).

## 2. Contract (ids C)

The board's local block (+0x18, `BoardLocal`, T13): remaining time
(+0x18; the deal timer before), the count register (+0x1C), hovered
(+0x20, written by the draw), held piece (+0x24, −1 none), the phase
(+0x28), the world (+0x2C), the limit (+0x30), the highlight's marker
(+0x34). `partner` (+0x3C) is the cursor's marker. Data block 0 is
`PuzzleState` (T8). Flags and counters: N1.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `sujiggy_entrypoint_3` | – | `reflight_tamper_value() & row.time_limit & 0x7F`, as `f32` | the mask (Q-5c11-2) | world 0..10 (4d panics beyond) | reflight stub | – |
| C2 | `_4`, `_5` | – | `row.picture.read(rom)` (4d F4); `row.challenge` | – | 0..10 | ROM stub (I27) | – |
| C3 | `_8` start | flags, counters | `opened_worlds`; 0x3E9 clear → best := 0 (8 bits), failed := 0 (4); clear 0xD4D; set 0xD4E; 0xD49 := (opened ≥ 10 ? 0x589 : 0x3E9); 0xD74 := 0x57B; run world := opened (4); clear 0xD73; `set_music_byte_ce(2)`, `set_music_byte_d7(1)`; `start_jingle(0x2E)`; `session_prepare`; `set_trip_return(0x151, 3)`; `start_trip(1, C2's map, C2's entrance)` (map before entrance) | – | opened 0..15 (4-bit counter; ≥ 11 panics in C2, 4d) | – | – |
| C4 | `_9` | 0xD4D | set | – | – | – | – |
| C5 | `_10` end | flags | music bytes (2, 1); set 0xD4F; 0xD4D ? failed := 0 : failed := C7 + 1; `end_trip` | the 4-bit store keeps the low bits (4b F17) | – | – | – |
| C6 | `_11(world)` retry | – | `start_jingle(0x2E)`; music bytes; failed := C7 + 1; `start_trip(1, C2(world))` | as C5 | 0..10 | – | – |
| C7 | `_12`, `_13`, `_19`, `_24` | counters | run world (0xD50, 4), 0xD4F, failed (0xD57, 4), best (0xC0D, 8) | – | – | – | – |
| C8 | `_14` finish | flags | result by C9 and 0xD4D (T2); opened := run world; C9 again → 0x589 := 0xD49, else 0x3E9 := 0xD49; 0x57B := 0xD74; result `WON` → `increment_progress_counter(0x35C, 4)`; clear 0xD4F, 0xD4E; 0xD73 set → `set_record(1, 0x96, best)` (`func_800D2054`, 5c-6), clear 0xD73 | C9's second read sees the run world (0xD4E still set) | – | – | – |
| C9 | `_21` | flags | 0xD4E ? run world : `opened_worlds`; ≥ 10 | – | – | – | – |
| C10 | `_18` | – | not (C7 failed < 3) | the C's `^ 1` | – | – | – |
| C11 | `_25(seconds)` | best | 0 → NONE; best 0 or seconds < best → store (8 bits), NEW_BEST; equal → EQUALLED; else NONE | – | 0..127 (C18's `kind_value` within the limit) | – | the result (no caller reads it) |
| C12 | `chjiggygamenew_entrypoint_0` | – | descriptor `D_80803D44`: actor 0x1DF, update C14, alternative update `func_80102EC0`, draw (board plan C3), on-remove C16, data block 0 of 0x278 bytes, first update C13, spawn `func_80107C2C`, message C15 | – | – | the registry row | – |
| C13 | `80801EE8` first update | local, block | world := C7's run world; phase := OPENING; the world's line: `puzzle_world_string(0x186D, world as i16)` (the length byte and the text; panics on `None`, P1-11) split at newlines into up to 3 lines of 30 bytes at block +0x21C; the remaining lines cleared; `release_string_table(0x186D)` | the byte before the string (4d's `StringRef::len`, the entry's length byte) is tested first; each terminator is written one past the line, a write past the block panics (Q-5c11-8, P1-11); the world word read as its low halfword | ROM strings (worlds 0..10; the longest line 25 bytes, `P1-11_CHECKS.md` §5) | string stub | – |
| C14 | `80802030` update | local, `timer`, block | (I1) board C4; `timer` += dt; by phase: **OPENING**: `timer` > 0.1 → `start_jingle(0x31)`; track 0x2E playing → `fade_track(0x2E, 0, 0x1D3)`, `stop_track_now(0x2E)`; phase DEALING; remaining := 2.0; C19. **DEALING**: `count_down(remaining)` → C20; `stop_jingle(0x31)`; `start_jingle(0x83)`; `stop_track_now(0x83)`; then all open (C9): 0xD49 clear → G2(0x155F, 0x4C7), TALKING; best set → G2(0x1560, 0x4C7), TALKING; else C17(timed). Not all open: 0xD49 clear → G2(0x14F9), TALKING; C10 → G2(0x1554), TALKING; else C17(timed). **TURN_HINT**: G2(0x1555, 0x4C6), TALKING. **PLAYING**: C27 all solved → C18, cursor `set_state(CHEERING)`; else timed: elapsed (I3), remaining −= it; last := `cpu_count()`; `timer` > 2 → `set_track_tempo(0x83, (131538 × remaining / limit + 330000) as i32)`; remaining < −0.1 → C19b(0xD4B, TIME_UP), else `set_timer_time(4, remaining, 0)`. **RETRY, LEAVE**: all solved and not `dialog_active` → RETRY: `retry_challenge(world)`, LEAVE: `end_challenge`; phase RESULT. Then board plan C1 | **stop point**: the tempo's float-to-int (O9); two `cpu_count` reads per frame, in order | phases 1..8; timed or not | count stub | – |
| C15 | `80802858` message | local, flags | `DIALOG_ENDED` (high half the text, low the answer): INTRO, INTRO_ALL_OPEN, INTRO_WITH_BEST → C17(timed); UNTIMED_OFFER: answer 1 → 0xD74 clear → say(TURN_HINT, 0x4C7) unguarded, set 0xD74; else C17(untimed); other answers → C17(timed); TURN_HINT → C17(untimed); SOLVED → `mark_challenge_won`, C21, then as TIME_UP and 0x150B (I4): answer 1 → RETRY, else LEAVE; TIME_UP_ALL_OPEN, NEW_BEST, EQUALLED_BEST, SLOWER, FIRST_TIME → C21, `record_time(kind_value)`, then the same. Reply 1. `DIALOG_CHOICE` (text in the high half): SOLVED, TIME_UP, 0x14FC → world + 1; UNTIMED_OFFER → failed tries; INTRO → best; NEW_BEST, FIRST_TIME → answer ≠ 0 ? best : `kind_value`; SLOWER, INTRO_WITH_BEST, EQUALLED_BEST → best; others 1. Other messages 0 | the halves `i16` | each text; answers 0, 1, other | – | – |
| C16 | `8080245C` | – | nothing | – | – | – | – |
| C17 | `80801E4C(untimed)` | local, flags | set 0xD49; timed: limit := C1(world); remaining, limit := it; `start_timer(4, limit, limit as i32)`; `enable_timer(4, true)`; last := `cpu_count()`; phase PLAYING; `kind_latch` := untimed | the display's conversion: 0..127, no stop | – | – | – |
| C18 | `808004E0(board)` solved | local, `kind_value` | timed and `timer_running(4)` → `enable_timer(4, false)`; cursor F47 (`cheer`); all open: best := C7; `kind_value` := (limit − remaining) as i32; text by `verdict(best, kind_value)`: FirstTime 0x1564 (jingle 0x10), Slower 0x1563 (0x17), Equalled 0x1562 (0x17), NewBest 0x1561 (0x10); not all open: 0x14FA (0x10); each arm `fade_music(0.25, 0x83, 0, 2000)` (`func_800C9C34`), `schedule(0.3, StartJingle(jingle))`; G2(text, 0x4C6); phase RESULT | **stop point**: the elapsed seconds' conversion (O9); the verdict's tests in the C's order (best 0, best < elapsed, equal) | untimed with all open: limit and remaining 0 | – | – |
| C19 | `80800834` shuffle (I5) | block, local | per piece: tray place −1, rotation 0, deal 0, C25(RESET), taken 0, tray[i] −1, wrong[i] −1; order: for i < 20 − counts[0], draw until untaken; place: for the same count, draw a piece until its tray place is −1, tray place := order[i], C25(DEAL), timer 2.0, tray[order[i]] := piece; turns: for i < counts[1], rotation := `random_int_in(1, 3)`, negated unless `random_f32() < 0.5`, draw a piece until unturned, store; deal: for n in 1..=20, draw until undealt, deal := n; held := −1 | **random**, in order: `random_int_in(0, 20)` per try (order, place, turn target, deal), `random_int_in(1, 3)` and `random_f32` per turn (before its target's tries) | counts 0..20 (4d's `puzzle_counts`) | random stub | – |
| C19b | `808006E0(board, unused, text)` | local | timed and running → `enable_timer(4, false)`; cursor F46 (`sulk`); `fade_music(0.25, 0x83, 0, 2000)`; `schedule(0.3, StartJingle(0x17))`; phase RESULT; text := all open ? TIME_UP_ALL_OPEN : the argument; G2(text, 0x4C6); C21 | the second argument is never read (kept: the original's signature) | – | – | – |
| C20 | `80800AF8` | block | each piece in DEALING → timer 0, C25(SKIP_DEAL) | – | – | – | – |
| C21 | `80800B88` | block | the first piece neither SOLVED nor SHOWN_HOME: point := the cursor's tip (F48) in states 0, TURNING_LEFT, TURNING_RIGHT; else the wrong cell's point (WRONG_CELL, by its wrong cell) or its tray place's point; C25(SHOW_HOME); timer 1.5; stop | ROM points (board plan T1) | – | – | – |
| C22 | `80800030(board, index)` pick | block, local | index < 20: the piece at tray[index] in IN_TRAY or IN_TRAY_SETTLED → timer 0, C25(PICK_FROM_TRAY), held := it, tray[index] := −1, `FromTray`; else `None`. index ≥ 20: wrong[index − 20] ≠ −1 → timer 0, C25(PICK_FROM_WRONG), held := it, −1, `FromWrongCell`; else `None` | an empty tray place (tray[index] −1): the original reads the record before the block; the port answers `None` without the read (Q-5c11-7, P1-08; DEVIATIONS row, §9) | index 0..39 | – | – |
| C23 | `80800158` drop | block, local | held's timer 0; C25(DROP); its point := tip; tray[held's tray place] := held; held := −1 | – | a held piece | – | – |
| C24 | `8080020C(board, cell)` place | block | wrong[cell] = −1: cell = held and its rotation 0 → timer 0, C25(PLACE_RIGHT), point := tip, `Right`; else the cell's piece not SOLVED → timer 0, C25(PLACE_WRONG), point := tip, its wrong cell := cell, wrong[cell] := held, `Wrong`; else `Refused` | (I6) | cells 0..19 | – | – |
| C25 | `808007E4(block, offset, piece)` | block | `rom_word(offset)` (bus address of the offset); the low halfword → the piece's state | I27's `base` | the `PieceProgram` offsets | ROM stub | – |
| C26 | `80800368`, `80800424` turn | block | the held piece: TURNING_LEFT → rotation + 1, TURNING_RIGHT → − 1; < 0 → + 4; ≥ 4 → − 4; timer 0; C25(TURN_LEFT / TURN_RIGHT) | one wrap step (a shuffled −3 turned back gives 0) | rotation −3..3 | – | – |
| C27 | `80801C20`, `808007BC`, `8080000C` | block, local | all 20 SOLVED; phase = PLAYING (by marker); hovered (by marker) | – | – | – | – |

Exceptions to O6/O7: none (C22 returns `Picked`, C24 `Placement`). O9:
C14 (tempo), C18 (elapsed seconds).

## 3. State (ids T)

- **T1 `JiggywiggyData`** (`Content::minigames.jiggywiggy_challenge`,
  ROM, read-only): the board plan's tables (points, parts, hover
  rectangles, pixel patches, cursor tips and sound, colours, view).
- The board's blocks (T8, T13); no module state. The spawn point that
  entry 1 zeroes (`D_80803DCC`) becomes a local of F16.

## 4. Types (ids T)

Declared in `jiggywiggy_challenge.rs`, `pieces.rs`, `board.rs`:

- T2 `ChallengeOutcome(i32)`: `LOST` 0, `WON` 1, `WON_ALL_OPEN` 2,
  `LOST_ALL_OPEN` 3. T3 `TimeRecord(i32)`: `NONE`, `EQUALLED`, `NEW_BEST`.
- T4 `PieceState(u16)`: the codes the TU tests (SOLVED 0x18, IN_TRAY
  0x6B54, IN_TRAY_SETTLED 0xC, SHOWN_HOME 0x2A1, DEALING 0x3000,
  TURNING_LEFT 0x800, TURNING_RIGHT 0x1FFF, WRONG_CELL 0xA000; the board
  plan's step adds its codes). O7 newtype: the values come from the ROM.
- T5 `PieceProgram(u32)`: the ROM offsets the TU passes (code literals).
- T6 `Slot = Option<u8>` (the tables' −1).
- T7 `Piece` (0x18 bytes): rotation `i8` (+0), tray place (+1), deal
  (+2), wrong cell (+3), state (+4), timer (+8), point (+0xC).
- T8 `PuzzleState`: 20 pieces, highlight bytes (+0x1E0), tray (+0x1F4),
  wrong (+0x208), three lines (+0x21C).
- T10 `Hover` (`Nothing`, `Tray(n)`, `Cell(n)`; the word 0, 1..20,
  21..40), T11 `Picked`, T12 `Placement`, T13 `BoardLocal`, T15
  `BestTimeVerdict`, T19 `BoardPhase(i32)` (OPENING 1 .. LEAVE 8).

## 5. Functions (ids F)

| Id | Original | Rust item | fixed / pref |
|---|---|---|---|
| F1 | `sujiggy_entrypoint_3` | `time_limit(world, of)` | fixed |
| F2, F3 | `_4`, `_5` | `challenge_map`, `challenge_entrance` | pref (Q-5c11-5) |
| F4 | `_8` | `start_challenge` | fixed (Q-5c11-1) |
| F5..F7 | `_9`, `_10`, `_11` | `mark_challenge_won`, `end_challenge`, `retry_challenge(of)` | pref |
| F8, F9 | `_12`, `_13` | `challenge_world`, `challenge_result_pending` | F9 fixed |
| F10 | `_14` | `finish_challenge -> ChallengeOutcome` | fixed |
| F11, F12 | `_18`, `_19` | `may_play_untimed`, `failed_tries` | pref |
| F13 | `_21` | `all_worlds_opened` | fixed |
| F14, F15 | `_24`, `_25` | `best_time`, `record_time(seconds) -> TimeRecord` | pref |
| F18..F24 | `808007E4`, `80800834`, `80800AF8`, `80800B88`, `80800030`, `80800158`, `8080020C` | `pieces::load_program`, `shuffle`, `skip_deal`, `show_next_home`, `pick_up`, `drop_held`, `place` | pref |
| F25a, F25b | `80800368`, `80800424` | `pieces::turn_held_left`, `turn_held_right` over one private `finish_turn_then(program)` | pref |
| F26, F29 | `80801C20`, `8080000C` | `pieces::all_solved`, `hovered_of` | pref |
| – | `chjiggygamenew_entrypoint_0` | `board::board_entry`, `board_info` | fixed (K2) |
| F30..F33 | `80801EE8`, `80802030`, `8080245C`, `80802858` | `board::first_update`, `update`, `on_remove`, `message` | fixed (5-0 §3.3) |
| F35..F38 | `80801E4C`, `808004E0`, `808006E0`, `808007BC` | `board::start_run`, `solved`, `time_up`, `is_playing` | pref |

The two turns differ in the program only: two public functions with one
alias each over one private body (not a merge of copies that differ).
F31 is split by phase (`update_opening`, `update_dealing`,
`update_playing`, `update_leaving`) to stay under 80 lines; G2 is
`say_guarded`. Bundle `ChallengeWorld: GroupWorld`.

## 6. The cut

`jiggywiggy_challenge.rs` (F1..F15, T1..T3, N1; F16, F17 the board
plan's), `jiggywiggy_challenge/pieces.rs` (T4..T12, F18..F29),
`jiggywiggy_challenge/board.rs` (T13..T15, T19, the hooks, F35..F42),
`cursor.rs`, `highlight.rs` (board plan). The 15 `su/jiggy.c` functions
are free functions of the module, not a trait (R-reach: their callers
`master_jiggywiggy` and the board are content; Q-5c11-1).

## 7. Idioms

- **I1.** C14's first test reads `local_0` of a dialog-event union laid
  over the actor, i.e. the actor's first word (its marker pointer):
  non-zero for a live actor, so board C4 runs every frame. The port
  calls it unconditionally; [D] the porter confirms the test in the
  compiled original.
- **I2.** C13 reads the world word as its low halfword (+0x2E):
  `world as i16`.
- **I3.** The real-time step: `now.wrapping_sub(last) as i32 as f32 *
  0.021333333 / 1e6` in that order. The C's two branches of its wrap
  test both give the modular difference.
- **I4.** C15's SOLVED arm falls into TIME_UP's: a helper
  `leave_by_answer(answer)` called at the end of both arms.
- **I5.** The shuffle's loops are do-while (`loop { draw; if free
  { break } }`, the draw first). The C calls entries 6 and 7 on every
  loop test; the row is ROM and has no side effect, so one read before
  each loop is allowed (preferred).
- **I6.** C24's second `wrong[cell] == −1` test is true on its path
  (O10, dropped).
- **I7.** An untimed run leaves remaining and limit at 0: with every
  world open, C18 records 0 seconds' elapsed (`record_time(0)` answers
  NONE). Faithful.

## 8. Names (ids N)

N1 flags `INTRO_HEARD` (0x3E9), `INTRO_HEARD_ALL_OPEN` (0x589),
`TURN_HINT_HEARD` (0x57B); the run's copies `RUN_INTRO_HEARD` (0xD49),
`RUN_TURN_HINT_HEARD` (0xD74), `RUN_WON` (0xD4D), `RUN_ACTIVE` (0xD4E),
`RUN_ENDED` (0xD4F), `RUN_TIME_TO_SUBMIT` (0xD73); counters `BEST_TIME`
(0xC0D, 8), `FAILED_TRIES` (0xD57, 4), `RUN_WORLD` (0xD50, 4),
`OPENED_WORLDS` (0x35C, 4); `RETURN_MAP` 0x151 / 3, `TIME_RECORD` 0x96.
N2 the board's texts (`board::texts`), voices 0x4C6 / 0x4C7, speaker
0x97. N3 tracks 0x2E (temple), 0x31 (deal), 0x83 (puzzle); jingles 0x10,
0x17. N4 timer slot 4.

## 9. For the specification and the adapter

- `PuzzleState` and `BoardLocal` as `[[state]]` (the board's blocks).
- C3, C5, C6, C8: flags by `random_bool`, counters by value; the session
  and music stubs record their arguments.
- C14 PLAYING: `cpu_count` with two values per frame (one case with
  `now` below `last`); `limit` 0 (the tempo's division); a remaining
  below −0.1.
- C19: the draw order; counts 0 and 20.
- C22: an empty tray place answers `None` (Q-5c11-7). **DEVIATIONS row**
  (a G finding, P1-08): "C22 `pick_up` on an empty tray place answers
  `None` without reading the 0x18 bytes before data block 0. The read is
  runtime memory (before the actor's data block 0), which cannot be
  reproduced, and it is reached in normal play (every tray pick), so a
  panic would stop a run the original survives; the value that would
  make the original act differently is not expected there."
- C13: worlds 0..10 (the length byte non-zero, lines ≤ 25 bytes, so the
  terminator stays in the block); `puzzle_world_string` panics on `None`
  ("jiggywiggy_challenge: no string for the run world", unreachable for
  0..10, P1-11).
- C25: the ROM stub with I27's `base`.

## 10. Considered and rejected

- A trait `JiggywiggyChallengeWorld` (5c-5's provisional, Q-5c5-7): all
  callers are content (R-reach).
- The board's phase as `AnimationIndex`: the board never sets its
  animation state (§0.2).
- Reading the reflight value once at load ("plain values", the mapping's
  `rust_notes`): the mask is the anti-tamper result (D-11, D-21;
  Q-5c11-2).
- Testing `local_0` as the C writes it (I1): a pointer read as a flag.
- Per-receiver names `REMOVE` (0x0B), `RING` (0x90), `FIND_PARTNER`
  (0x95) (Q-5c11-4): P1-03 gives them the globals `SHOT_END`,
  `EXPLODED`, `ACTIVATED`.
- `table_string -> (u8, Vec<u8>)` as a change of 4d's string service
  (Q-5c11-8 (a)): P1-11 keeps 4d's `find_string` (its `StringRef::len`
  is the byte); the puzzle's own `puzzle_world_string` returns the pair.

## 11. Open questions

- **Q-5c11-1 (answers Q-5c5-7; against 5c-5's D5).** Names: entry 8
  `start_challenge`, 13 `challenge_result_pending`, 14
  `finish_challenge`, 21 `all_worlds_opened` (confirmed; 21 reads the
  run's frozen count while a run is active). Type of 14:
  `ChallengeOutcome(i32)` with `LOST` 0, `WON` 1, `WON_ALL_OPEN` 2,
  `LOST_ALL_OPEN` 3. Shape: free functions of `jiggywiggy_challenge`,
  no trait. Recommended: 5c-5 calls them directly.
  **Answered (2026-12-12, P2-35):** free functions of
  `jiggywiggy_challenge` with these names and `ChallengeOutcome`, called
  by 5c-5 directly; 5c-5's D5 trait is dropped.
- **Q-5c11-2 (against the mapping's `rust_notes`; ARCHITECTURE §4.9).**
  The time limit is masked with the reflight value. Options: (a) keep
  the mask with `bt_rom::verify::reflight_tamper_value`; (b) the table's
  value only. Recommended (a) (D-11, D-21).
  **Answered (2026-12-12, P2-36):** (a) the mask stays, through
  `bt_rom::verify::reflight_tamper_value`; the mapping's `rust_notes` are
  corrected (wave-4 change: work item W-18).
- **Q-5c11-3 (against ARCHITECTURE §4.8; owners 4b, `bt_render`,
  `bt_platform`).** (i) Entry 2 (`patch_frame_pixels`) edits the frame
  buffer after the frame: a `PostFrameHook` id registered with the core
  and mapped by `bt_game` (Q-5a1-9's pattern); its registration is
  outside the TU. (ii) `osGetCount` as `cpu_count()` of a platform
  service. (iii) The off-screen buffer (`func_800E81D0`) and the
  segment-6 command (board plan C3). Recommended: (i) a core hook slot,
  (ii) `bt_platform`, (iii) `bt_render`'s render-to-texture.
  **Answered (2026-12-12, P2-37):** as planned: (i) a `PostFrameHook` id
  mapped by `bt_game`, (ii) `cpu_count()` a `bt_platform` service that
  the specification and the adapter treat as an input, (iii)
  `bt_render`'s render-to-texture.
- **Q-5c11-4 (messages; with Q-5c9-2, Q-5c10-5).** Provisional
  per-receiver names for 0x0A, 0x0B, 0x45, 0x70..0x75, 0x78, 0x90, 0x95
  (§0.4); 0x0A and 0x45 already carry 5c-9's names for other receivers.
  Recommended: per-receiver constants.
  **Answered (2026-12-12, P1-03):** 0x0A `LAUNCH` and 0x45 `REMOVE_EGG`
  are module constants, 0x0B `SHOT_END`, 0x90 `EXPLODED`, 0x95
  `ACTIVATED` and 0x49 `MAP_LOADED` the globals, 0x70..0x75 and 0x78 as
  planned (P); the per-receiver names to §10.
- **Q-5c11-5 (against 4d L4, names only).** 4d's `WorldRow::picture` and
  `.challenge` are the map and the entrance of the puzzle room (the
  trip's arguments). Recommended: 4d keeps its field names and adds the
  meaning to their doc; this module names its functions
  `challenge_map`, `challenge_entrance`.
  **Answered (2026-12-12, P2-31):** 4d L4's `WorldRow::picture` and
  `.challenge` keep their names with the puzzle room's map and entrance
  in their doc (wave-4 change: work item W-15); this module's names stand.
- **Q-5c11-6 (demand; callees in no plan).** §0.6. Recommended: the
  owners name them; the stand-ins' names are provisional.
  **Answered (2026-12-12, P4-04):** the coordinator names the owner of
  each; the owner's name wins at port time, the porter renames (wave-4
  change: work item W-20).
- **Q-5c11-7 (fidelity; PORTING_GUIDE "out of bounds").** C22 on an
  empty tray place reads the 0x18 bytes before data block 0 (piece
  "−1"); the cursor calls C22 a second time after each successful pick
  (board plan C6), which reads there on every tray pick. If the bytes
  matched a tray code, the console would write there and hold piece −1.
  Options: (a) the port answers `None` without the read, with a
  DEVIATIONS row (a G finding); (b) panic (it would stop every tray
  pick). Recommended (a).
  **Answered (2026-12-12, P1-08):** (a) `None` without the read, with a
  DEVIATIONS row (§9) giving P1-08's reason: runtime memory before the
  data block cannot be reproduced and the read is reached in normal play.
- **Q-5c11-8 (against 4d's strings; fidelity).** C13 tests the byte
  before the world's string before the first line, and writes each
  line's terminator one past its end (the last byte of a line stays from
  before; a line over 30 bytes runs into the next). Options: (a) the
  string service returns the byte before (`table_string -> (u8,
  Vec<u8>)`) and the port keeps both quirks, panicking past the block;
  (b) drop the test. Recommended (a).
  **Answered (2026-12-12, P1-11):** (a) with the API part changed: the
  byte before is the entry's length byte, 4d's `find_string` stays (its
  `StringRef::len`); the puzzle's own world method `puzzle_world_string`
  returns (length byte, text) and panics on `None`; there is no
  `table_string`; the terminator one past the line is kept, the longest
  line is 25 bytes (`P1-11_CHECKS.md` §5).

## 12. Checks

- [x] every function has a row and an F id (35: 15 + 20)
- [x] stop points: C14, C18; wraps: C5, C6 (4-bit stores)
- [x] random draws named in order (C19)
- [x] raw values named (halves, elapsed ticks, the masked limit)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate; `cargo check` clean

## Group report (5c-11; planner brief §12)

### Per unit

| Unit | Functions | Planned (F ids) | Merged | Split (helpers) | Deferred | Dropped | O6/O7 exceptions | Stop points (O9) | Questions | Declarations compiled |
|---|---|---|---|---|---|---|---|---|---|---|
| `jiggywiggy_challenge.md` | 35 | 35 (F1–F15, F18–F26, F29–F33, F35–F38, entry 0) | 0 (the two turns: two aliases over one private body) | 5 (`update_*` ×4, `say_guarded`) | 0 | 0 | none | C14, C18 | Q-5c11-1..8 | yes |
| `jiggywiggy_board.md` | 22 | 22 (F16, F17, F27, F28, F34, F39–F53, entries 3, 4) | 0 | F28 by state group, F44 into five helpers | 0 | 0 | none (tip, tip on screen returned) | C2, C3 | Q-5c11-17 | yes |
| `mr_fit.md` | 20 | 20 (F1–F19, entry 0) | 0 (F17 behaves as 5c-5's F-S1; kept, Q-5c9-7 (b)) | F2 into three, F5 by event | 0 | 0 | none | none | Q-5c11-14, -15 | yes |
| `multiplayer_fps.md` | 44 | 44 (F1–F43, entry 0) | 0 | 0 (C41 may get two helpers) | 0 | 0 | none (`Option<SpawnPoint>` for the out-parameters) | C23, C25, C39, C40, C45 | Q-5c11-9..13 | yes |
| `cactus_of_strength.md` | 20 | 20 (F1–F17, three entries) | 0 | 0 | 0 | 0 | none | none in reach | Q-5c11-16 | yes |

Not checked per unit (the porter's [D] items): C14's `local_0` test
(challenge I1), the radar's cosine without an argument (fps I3), the
K&R extra arguments (Mr. Fit C16, cactus C4, C7, C10); the meanings of
the callees in no plan (§0.6, named by their call sites); the int
functions without a return (no caller reads them).

### For the group

- **Done.** 5 units, 4 modules (`jiggywiggy_challenge` in five files,
  `mr_fit`, `multiplayer_fps` with `::radar` and `::spawn_points`,
  `cactus_of_strength`), 141 functions (35 + 22 + 20 + 44 + 20). Plans:
  `claude-workspace/wave5/plans/5c-11/jiggywiggy_challenge.md`,
  `jiggywiggy_board.md`, `mr_fit.md`, `multiplayer_fps.md`,
  `cactus_of_strength.md`; about a tenth of the C in lines plus §0.
- **§3 documents read:** the planner, group and common briefs;
  PORTING_GUIDE §3, §6–§8; REVIEW_CRITERIA §4, §5; ARCHITECTURE §4.8 to
  the decision log; QUESTIONS_W4_W5 D1, D2; VERIFICATION §3 read up to
  its oracle-store part and §4 by keyword (callbacks I19, `float_to_int`
  traps, stubs), not line by line; 5c-6 `minigame.md` and
  `scoreboard.md` (the parts naming the group, the scoreboard's layout
  and methods); 5c-5 `master_jiggywiggy.md` (Q-5c5-7), `jolly_roger.md`
  §0.5 and D5; 5c-9 `balloon_burst.md` §0, §11 and its report,
  `saucer_of_peril.md` (Q-5c9-7); 5c-10 `chompas_belly.md` (whole),
  `chris_p_bacon.md` (Q-5c10-11); 5c-2 `alien_family.md` §0.5
  (Q-5c2-1); 4d L4 `world_unlocks.md` (whole); 4b g2 `timers.md` (F
  table), 4b g4 `dialog.md` (F100). Siblings 5c-7 and 5c-8 were not
  compared row by row (no shared helper or callee found by name).
- **Answers to questions addressed to this group:**
  - Q-5c5-7 → Q-5c11-1: names confirmed (`start_challenge`,
    `challenge_result_pending`, `finish_challenge`, `all_worlds_opened`),
    `finish_challenge -> ChallengeOutcome(i32)` (LOST 0, WON 1,
    WON_ALL_OPEN 2, LOST_ALL_OPEN 3), free functions instead of 5c-5's
    trait (all callers are content).
  - Q-5c6-9: `HEALTH` (kind 1, added by game types 1 and 4 only) and
    `TIMED_PICTURE` (kind 4, set by message 0x75 from `bs/firstp`, the
    player in the low half and the picture in the high half, fading on
    its hold) fit the shooter's use: confirmed.
  - Q-5c9-1, Q-5c10-1: the group uses none of F-H1..F-H5; the shooter's
    results are its own function (§0.5 G1).
  - Q-5c10-11: progress flag 0 is not used by this group.
  - Q-5c10-6: this group uses 4b's names (`enable_timer`,
    `timer_running` `func_800CEAA8`, `timer_expired` `func_800CEAD0`).
  - Q-5c9-7: Mr. Fit's helpers are the second (heggy/saucer) shape
    (phase 1 framed, 2 node shot; framing by `focus_on_marker` and
    `place_at_player`; a framing from phase 0 or 2 forces shot (2, 1);
    the node shot's pod flags constant 0x10). Supports (a) with Mr. Fit
    as a third user; (b) copies per kind, as P1-04 answers Q-5c9-7.
  - Q-5c2-1: Mr. Fit's node shot always tracks its own marker; no
    `speaker` needed; no objection.
  - Tannoy: no call in the group (none of 5-0 §5.2's entry points).
- **Questions for the coordinator** (17): against owners and the
  interface: Q-5c11-1 (5c-5), -2 (the mapping's notes; reflight), -3
  (ARCHITECTURE §4.8: post-frame hook, count register, off-screen
  buffer), -4 (messages), -5 (4d L4 field names), -6 (callees in no
  plan), -11 (5c-6: the board's card layer), -12 (game type names),
  -14 (a flag bit without a view), -15, -16 (K&R extra arguments),
  -17 (model part and view functions). Fidelity (DEVIATIONS
  candidates): -7 (the pick's read before the block, on every tray
  pick), -8 (the string's byte before and the terminator), -9, -10
  (BSS as content state), -13 (the shooter's unset pickup id and oldest
  egg, egg counts below 0).
- **Shared types used:** 5c-6's `Scoreboard`, `CardKind`, `set_record`,
  `set_tournament_score`; 5c-5's `ShotPhase` (with the second shape's
  meanings); 4d L4's `WorldTable`, `HiddenRomValue`, `opened_worlds`;
  4b's timers and F17; `DelayedCall` gains `StartJingle`,
  `StartTrackAt`; `PostFrameHook` (new, Q-5c11-3).
- **Scratch crate:** `workers/p5/g5c11` (`group.rs`, the four modules
  with their files, copies of 5c-10's stand-ins); `cargo check` clean,
  no warnings.
