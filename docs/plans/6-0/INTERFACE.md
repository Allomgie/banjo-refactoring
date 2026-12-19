# Interface plan: wave 6 (6-0), the session (decomp `dd255b2`, port snapshot `af49620`)

> **Erratum (2026-12-19, the group plans' answers):** where the group plans 6-1, 6-W, 6-2 and 6-3 answered against this plan, their answer holds: F3 loses the rows `start_map` (free functions, Q-61-1) and `status_map` (a free function, Q-61-7); `replay_entry_item` is `replay_entry_kind` and `start_special_replay_item(item, option)` is `start_front_end_item(entry, bottles_revenge)` (Q-61-9); T5's `end_requested` is a `bool` (Q-61-5); T8's `save_state` is `snapshot_state` and +0x06 is `snapshot` (Q-61-4); §3.3's "four tables of handler records" are one table of ten records (Q-62-1); §5.5's estimate of about 150 traits and 2,000 methods is about 590 and 7,400, forwarded by a generator (Q-6W-1, Q-6W-2); Q-6-2's order "6-W after 6-1" holds for the group, but W1, W2a and W3a are ported as early as possible, beside wave 5 (Q-6W-3). Messages 1 and 2 of Q-6-5 are `Message::POSSESSED` and `Message::RELEASED` (Q-63-1); the evil spirit also appears in story play, the module name stays.

> **PROGRESS NOTE (keep current; a resumed run starts here)**
>
> - **State (2026-12-12, complete):** all sections written; the
>   declarations of §4 and §5 compile in `workers/p6/scratch` (`cargo
>   check`, no warnings, no errors).
> - **Answers applied (2026-12-19):** the author accepted all fifteen
>   recommendations of §11; each question carries its `Answered` line.
>   Q-6-9's reason is corrected (the assembly beside the CIC routines;
>   §5.2, §5.6). Q-6-12's errata are in the wave-5 plans. Open: none.
> - **Read in full:** the brief and the planner brief; 5-0 §1 to §3.5,
>   §3.8, §4, §5.1 to §5.3, §8 and its answers; 4b INTERFACE (F39, Q-4b-5,
>   the forwarding rule, PL-3, D-4b-11); 4d INTERFACE (S-callers, Q-4d-9,
>   Q-4d-10, the L1 to L4 tables); 5c-6 `tournament.md` and `minigame.md`
>   as far as they name the session; PLAN.md "Waves" (wave 6);
>   VERIFICATION §5, §7; ARCHITECTURE §2, §4.13, §4.14, §4.18, §4.19, D-27;
>   stage F §2, §8 to §11. C read in full: `core1/1E29B60.c`,
>   `core2/1E80A70.c` (the session part), `core2/1E831D0.c`,
>   `core2/1EAD060.c`, `gc/statusDll.c`, `gc/game.c`, `co/section.c`,
>   `gc/frontend.c`, `gs/attract.c`, `ch/attract.c`.
> - **Read only by structure** (outline, entry points, descriptors, callee
>   survey by script): `ch/gameselect.c` (206 functions), `ch/evilspirit.c`
>   (34 functions). The group planners of 6-2 and 6-3 read them in full.
> - **Scripts and outputs:** `workers/p6/scratch/scripts/` (s1 to s70,
>   `calls6.py`, `gsblocks.py`, `demand2.py`, `sessnames.py`,
>   `committed.py`; outputs `out_*.txt`).

## 1. Summary

Wave 6 ports the session: the main loop's frame and modes, the game's
set-up and its command queue, the special sequences (the Jiggywiggy
challenge and the attract mode's demos), the multiplayer set-up, the replay
menu, the attract mode, the game select (the file and mode menus) and
Bottles' revenge's evil spirit. 358 functions, about 5,830 lines of function
bodies (PLAN.md's ~7,200 counts data and headers too).

This plan fixes:

- **The cut** (§3): three porting groups with originals, 6-1 the session
  core and its front ends (130 functions), 6-2 the game select (194), 6-3
  Bottles' revenge (34); and one group without originals, **6-W the
  world**: the concrete `World` of `bt_game` that every earlier plan
  assumes and nobody has written yet (STAGE_F_RECORD, PL-3).
- **The state** (§4): `bt_game::session::Session`, owned by 6-1, a field of
  the concrete `World`, reached through the state trait `SessionState`
  inside `bt_game` and through the service trait `SessionWorld`
  (`bt_game_core::session`, committed with 17 methods) from below.
  `GameCore` stays in `world::manager` (Q-4b-5); the session names its
  three placeholders.
- **The services** (§5): `SessionWorld` grows by 26 methods (R-up from 4c,
  4d, 5b, 5c-6, 5c-11), every name fixed here; a second trait
  `FrontEndWorld` in `bt_game` holds the methods whose callers are all in
  `bt_game`; `PlatformWorld` holds the calls into `bt_platform`.
- **The vocabulary** (§8): "game mode" stays `GameCore::mode`; the
  session's own mode byte becomes the **play mode**; "special sequence"
  is the word (not "trip"); committed names win over plan names, with a
  rename list for the wave-5 plans.
- **The tests** (§6): snapshot tests now for most of 6-1 and the hooks of
  6-2 and 6-3; the main loop, the attract mode's sequencing and the menu
  flows wait for B-4 and B-5; the second test of the actor update loop
  waits for 6-1 and 6-W.

15 open questions (§11), each with a recommendation.

## 2. What is fixed before this plan

- **D-27, stage F:** actors in a `Vec`, `MarkerId`, `ActorInfo<W>`,
  `KindRef`, the kind registry in `bt_game`; per-module world traits,
  implemented by the one concrete `World` that forwards each service
  method to the ported function (4b §5.1 point 4; 4b K0-D; 4d-0).
- **Q-5-2 (accepted):** the concrete `World` lives in `bt_game`, with
  `Content` as a field.
- **5-0 K3:** hooks are generic over the world, with bundles. **K4
  R-reach:** the session and its leaves are reached through `SessionWorld`,
  stubbed in the oracle adapter. **K6:** ROM data as typed tables. **K7:**
  `bt_game` walks the family lists, fills the `KindRegistry`, and the
  `gemarkersDll` comparison is a `bt_game` unit. **§5.3:** `SessionWorld`'s
  methods are named by the unit of `bt_game` that ports them (this plan
  names them for all of wave 6).
- **4b F39 (committed):** `game_mode`, `in_special_sequence`,
  `in_multiplayer`, `player_count` in `SessionWorld`. **Q-4b-5 (a):**
  `GameCore` (`D_80127630`) stays in `world::manager`; the session's
  functions name its bytes. **R-leaf (Q-4d-1):** a leaf's state is a field
  of its root's state, reached through the root's trait.
- **Committed code (live `w4` crates, read only):**
  `bt_game_core::session::SessionWorld` (17 methods, table in §5.2);
  `bt_game::session` (a doc line); `bt_core::time::FrameCounter` behind
  `EngineWorld::frame_counter`; `GameCore` with the placeholders
  `unknown_04`, `unknown_08`, `unknown_19`, `unknown_1d`.
- **5c-6 (planned):** the board of the tournament (12 functions of
  `ch/gameselect.c`) is `bt_game_content::subsystems::minigame::tournament`
  and declares `GameSelectWorld` (7 methods) that `bt_game`'s `World`
  implements (Q-5c6-6, option (a), assumed here).
- **Deferred, not designed here:** waves 4 and 5 (their plans are input);
  `bt_platform`; `none::*`; B-4 (the frame driver) and B-5 (the recording
  tool).

## 3. The cut into groups

### 3.1 The groups [preferred; the order fixed]

| Group | Module(s) (`bt_game::session::…`) | Translation units (part) | Functions | Lines |
|---|---|---|---:|---:|
| **6-1** session core and front ends | `session` (root), `game_init`, `start_maps`, `multiplayer`, `replay`, `attract` | `core1/1E29B60.c` (11), `core2/1E80A70.c` (11), `core2/1E831D0.c` (17), `core2/1EAD060.c` (31), `gc/game.c` (2), `co/section.c` (2), `gc/statusDll.c` (21), `gc/frontend.c` (20), `gs/attract.c` (8), `ch/attract.c` (7) | 130 | ~1,560 |
| **6-2** the game select | `game_select` | `ch/gameselect.c` without the board (blocks A to G, I of §3.3) | 194 | ~3,420 |
| **6-3** Bottles' revenge | `bottles_revenge` (Q-6-5) | `ch/evilspirit.c` | 34 | ~850 |
| **6-W** the world | `bt_game::world` (new), `bt_game::registry` | none | 0 | – |
| **sum** | | | **358** | **~5,830** |

Lines are the function extents (first to last line of each body) by
script; 6-1's parts: the four core TUs 862, `game_init` 39, `start_maps`
13, `multiplayer` 166, `replay` 266, `attract` 215.

**Order [fixed]:** 6-1 first (it declares `Session`, `SessionState`, the
new `SessionWorld` methods and `FrontEndWorld`). Then 6-W (it needs 6-1's
state and traits; it unblocks the second update-loop test and PL-3). 6-2
and 6-3 after 6-1, in parallel with 6-W or after it; their snapshot tests
use test worlds and do not wait for 6-W.

**Group sizes:** 6-2 is large but one overlay with one state and one
controller; its planner cuts units (Q-6-14). 6-1 could be split into
"core" (95 functions, ~1,080 lines: the four core TUs, `game_init`,
`start_maps`, `multiplayer`) and "front ends" (35 functions, ~480 lines:
`replay`, `attract`); not recommended, because `replay` and `attract`
are where the core's state is written (§10 R4).

### 3.2 The count (243 vs 358) [fixed]

The mapping gives wave 6 358 functions:

| Target | Functions |
|---|---:|
| `session` (11 + 11 + 17 + 31 in four TUs) | 70 |
| `session::game_init` | 2 |
| `session::start_maps` | 2 |
| `session::multiplayer` | 21 |
| `session::replay` | 20 |
| `session::attract` (8 + 7) | 15 |
| `session::game_select` | 194 |
| `session::bottles_revenge` | 34 |
| **sum** | **358** |

The count of 243 came from a script that counted the mapping's word "all"
(a whole TU) as three functions (the length of the string). With the TUs
counted by their functions the sum is 358, as PLAN.md says. The other 12
functions of `ch/gameselect.c` (block H) are `subsystems::minigame::tournament`,
wave 5 (5c-6); they are not in the 358.

### 3.3 The game select's blocks [fixed as a map for 6-2's planner]

Address order equals file order. Lines are those of `ch/gameselect.c`
(data from its line 4092 on).

| Block | Lines | Functions | Content |
|---|---|---:|---|
| A | 355–768 | 18 | the controller kind (entry point 0): update, an alternative draw, first update, on remove, message handler |
| B | 769–1036 | 15 | the slot object kind (entry point 1) |
| C | 1037–1255 | 8 | the kind of entry point 2 |
| D | 1256–1468 | 15 | the two panel kinds (entry points 3, 4; zoombox-based; shared draw and message handler); three panel functions are 5c-6's `set_panel_*` (§5.4) |
| E | 1469–1898 | 26 | the option panel kind (entry point 5) and the menu builders |
| F | 1899–2252 | 33 | wrappers of services: files, the session, multiplayer getters, the minigames and the tournament, music (incl. the fanfare 5c-6 calls), the replay menu, text (two of them 5c-6's `format_text`, `join_texts`) |
| G | 2253–3672 | 73 | the menu state handlers, reached through four tables of handler records |
| H | 3673–3989 | 12 | the board (entry point 6): 5c-6, not wave 6 |
| I | 3990–4091 | 6 | the camera rig kind (entry point 7) |

The controller's local block's word +0x2C is the info panel that 5c-6's
`info_panel` returns (§5.4).

### 3.4 Dependencies

- **6-1** uses 4b (`world::manager`: `GameCore`, the map change, the
  warp), 4d (save files, `progress::save_slots`, `progress::save_data`),
  4c (`controller_of`), 4a (the framework, `EngineWorld`), `bt_core`
  (collections, time, memory), `bt_input` (controllers), `bt_rom`
  (verification, decompression), `bt_assets` (cache), `bt_render`
  (`gfx`, effects), and `bt_platform` through `PlatformWorld` (F6).
- **6-2** uses 4a (framework, kit fade and skeleton), 4d L3/L4 (zoombox,
  option menu, saves, global settings), 5a-5 (collectibles), 5c-6
  (minigames, scoreboard), 4b (camera), cutscenes, `bt_assets` text,
  `bt_audio`, `bt_render`, `bt_input`; and 6-1 (`FrontEndWorld`,
  `SessionWorld`).
- **6-3** uses 4a (framework, kit link), 4c (player api), the sub game
  (5-0 N25), the dialog camera, and 6-1 (`in_bottles_revenge`).

## 4. State and types (ids T…)

All in `bt_game::session` (crate `bt_game`, Q-6-1) unless said otherwise.
Declared in `workers/p6/scratch/src/session.rs` and `core_session.rs`.

| Id | Type | Original | Owner | Users | Status |
|---|---|---|---|---|---|
| T1 | `Session` | the session's globals outside `GameCore` | 6-1 | 6-1, 6-2, 6-3, 6-W | fixed |
| T2 | `MainLoop { main_mode, pending_main_mode, start_map }` | `D_80043380`, `D_80043384`, `D_800459CC` | 6-1 | 6-1 | fixed; field names preferred |
| T3 | `MainMode(u8)` (`GAME`) | the main loop's mode | 6-1 | 6-1 | fixed |
| T4 | `GameCore`'s session bytes: `unknown_04` → `memory_purged: i16`, `unknown_08` → `timer: f32` (+0x08) and `pause_delay: f32` (+0x0C) | `D_80127634`, `D_80127638`, `D_8012763C` | 4b (the struct), 6-1 (the names, L1) | 6-1, 4c, 5c-11 | names fixed (Q-6-3 for the method); `unknown_19`, `unknown_1d` stay: no session function touches them |
| T5 | `SpecialSequence { kind, next_kind, end_requested, unknown_03, unknown_04, map, entrance, return_map, return_entrance }` | `D_80127760` (`core2/1E831D0.c`) | 6-1 | 6-1, `bt_input` hook (F7) | fixed; +0x03 and +0x04 named by 6-1 (L1) |
| T6 | `SequenceKind(u8)` (`NONE`, `JIGGYWIGGY_CHALLENGE`, `ATTRACT_DEMO`) | +0x00, +0x01 of T5 | 6-1 | 5c-11, `session::attract` | fixed; **home `bt_game_core::session`** (a `SessionWorld` argument) |
| T7 | `PlayMode(u8)` (`NORMAL`, `BOTTLES_REVENGE`, `REPLAY`, `MULTIPLAYER`) | `D_8012B3F2` | 6-1 | 6-1, 6-2 | fixed (N4) |
| T8 | `GameSetup { pending_file, file, play_mode, start_transformation, replay_entry, replay_option, unknown_06, saved_file, save_state, saved_play_mode, saved_start_transformation }` | `D_8012B3F0` (0x0C bytes) | 6-1 | 6-1, 6-2, 4c (through F2) | the record fixed; field names preferred; +0x06 named by 6-1 |
| T9 | `SessionCommand` (enum: `SetPlayMode`, `SetFlag`, `SetAbility`, `LearnAllAbilities`, `SetItemCount`, `ReseedRandom`) and `Session::commands: Vec<SessionCommand>` | `D_8012B3FC` (a heap vector of records holding an argument count, a function and three arguments) | 6-1 | 6-1 (`replay`'s scripts queue them) | fixed: an enum, one variant per queued function (R-4.3, D-20); variant names preferred |
| T10 | `ReplayEntry(pub i32)` | an index of the replay menu's items | 6-1 | 5b-5, 5c-6, 5c-11, 6-2 | fixed; **home `bt_game_core::session`**; replaces 5c-6's `demand.rs` declaration |
| T11 | `MultiplayerSetup { map, joined_players, characters, game_kind, teams, designated_player, time_limit, score_limit, weapon_set }` | `D_8012B400` (`gc/statusDll.c`; the TU addresses it as `D_8012B3FC` +4) | 6-1 | 4c, 5c-6, 5c-11, 6-2 (through F2, F3) | the record and the names others read fixed |
| T12 | `SessionData` | the session's ROM tables | 6-1 declares; each group adds its tables | 6-1, 6-2, 6-3 | fixed: one struct, filled from ROM by `bt_game` at boot (K6) |
| T13 | `Attract { playlist, demo, timer }` | `D_8013546C` +4 (`D_80135470`) | 6-1 | 6-1 | fixed; the word at +0 is named by 6-1 (L1) |
| T14 | `GameSelect` | the game select's overlay state outside actor blocks (bss `B_80808550`, `B_80808558`) | 6-2 | 6-2 | home fixed; contents 6-2's; the scratch bss `B_80808560`..`90` is 5c-6's board's (5c-6 plan) |
| T15 | `World` (all states as fields: wave 4's, `Content`, `Session`) | – | 6-W | everything | fixed: home `bt_game::world`; one struct |
| T16 | the local blocks of the session's kinds (7 game select kinds, the banner kind of `ch/attract.c`, the evil spirit's kind(s)) | the actors' local blocks | 6-2, 6-1, 6-3 | their groups | per 5-0 N2; named by their groups |

**Placeholders and who names them (L1):** `GameCore` +0x04, +0x08,
+0x0C: named here (T4). `SpecialSequence` +0x03, +0x04: 6-1.
`GameSetup` +0x06: 6-1. `Attract` +0: 6-1. The globals of `core1/1E29B60.c`
outside T2 (`D_80045938`, `D_80045788`, `D_8007E994`, `D_800459D8`,
`D_80043388`, `D_800459D4`, `D_8003C9D0`): 6-1 sorts them into the session,
`PlatformWorld` or `none::*` (most belong to the boot and the platform);
`D_800459D0` (the memory size) goes to the platform. The byte `D_8012762C`
that `gcstatusDll_entrypoint_11` compares with the multiplayer map: 6-1
checks whether 4b names it (it lies just before `GameCore`).

**Shared types with other plans:**

- **Tournament and board (5c-6):** the board stays in 5c-6; the shared
  surface is `GameSelectWorld` (5c-6's, implemented by 6-W with 6-2's
  functions, F4), `ReplayEntry` (T10, moved to `bt_game_core::session`),
  and the controller's info panel (`Option<MarkerId>`).
- **Save files (4d):** `SaveFile` is 4d L4's (`saves.md`); `GameSetup`
  holds `Option<SaveFile>` [O4: the byte −1 is none].
- **Multiplayer set-up:** T11 is 6-1's; readers below `bt_game` reach it
  only through F2's getters, never the struct.
- **Transformation:** `TransformationId` (4c).

## 5. Functions and services (ids F…)

### 5.1 Rules [fixed]

1. **F-R1.** A session method that code below `bt_game` calls
   (`bt_game_core`, `bt_game_content`, or a lower crate) is a method of
   `SessionWorld` (`bt_game_core::session`). A method whose callers are all
   in `bt_game` is a method of `FrontEndWorld` (`bt_game::session`).
2. **F-R2.** A committed name wins over a name in a plan (R-up rule): the
   plans of waves 4 and 5 that use another name for the same original use
   the committed one at port time (§8, rename list N15).
3. **F-R3.** Committed synonyms in other traits (§5.3) stay; the concrete
   `World` forwards each to the one session function. Merging them is a
   polish item (PL list), not a precondition.
4. **F-R4.** Until 6-1 is ported, the stand-in forwarding of 4b K0-D
   applies; the oracle adapter stubs every `SessionWorld` method at the
   original's address (K4).

### 5.2 `SessionWorld` (F2) [fixed]

Declared in `workers/p6/scratch/src/core_session.rs`. "C" = committed in
live code; "6-1" = added by 6-1 (R-up), name fixed here.

| Original | Method | Status | Callers (plans) |
|---|---|---|---|
| `func_800A9C98` | `in_special_sequence() -> bool` | C | 4a, 4c, 5b-6 |
| `func_800A9CD0` | `special_sequence() -> u8` | C | 4a |
| `func_800D3934` | `in_bottles_revenge() -> bool` | C as `in_story_mode`; **rename** (Q-6-3) | 4a `auto_spawn`, 6-3 |
| `func_800D395C` | `in_replay_mode() -> bool` | C | 4d, 5b-4, 5b-5, 5b-6, 5b-7, 5c-6 |
| `_gcfrontend_entrypoint_3` | `replay_entry_unlocked(entry: ReplayEntry) -> bool` | C with `i32`; argument type changes (Q-6-3) | 4c chamber, 4d |
| `func_8001E204` | `population_suppressed() -> bool` | C; hand-written assembly next to the CIC routines (`core1/1E35920`, mapping kind `hasm`), very likely the copy protection: behind `PlatformWorld`, the host answers "genuine cartridge" (Q-6-9) | 4a |
| `func_800D3948` | `in_multiplayer() -> bool` | C | 4a, 4c, 5c-6 |
| `func_800A8184` | `game_mode() -> i16` | C | many |
| `_gcstatusDll_entrypoint_11` | `player_count() -> i32` | C | 4c, 5c-6 |
| `func_800A9CDC` | `end_special_sequence()` | C | 4a, `bt_input` hook |
| `func_800A8178` | `memory_purged() -> i16` | C as `game_sub_mode`; **rename** (Q-6-3) | 4d pause screen |
| `func_800A759C` | `set_game_mode(mode: i16, fade_in: i32)` | C | 4b, 4d |
| `_gcgame_entrypoint_1` | `free_game()` | C | 4b |
| `_gcgame_entrypoint_0` | `init_game(with_fixups: bool)` | C | 4b |
| `func_800A819C` | `game_running() -> bool` | C | 4a, 4d |
| `_gcstatusDll_entrypoint_1` | `set_status_map(map: MapId)` | C | 4b |
| `_gcfrontend_entrypoint_12` | `return_to_replay_menu()` | C | 4d pause menu |
| `func_800A8258` | `game_timer() -> f32` | 6-1 | 4c (P2-14) |
| `func_800D389C` | `flush_saved_game()` | 6-1 | 4d L4 pause menu, L7 map table |
| `func_800D3B60` | `session_start_transformation() -> TransformationId` | 6-1 | 4c handover |
| `func_800D3D04` | `current_replay_entry() -> ReplayEntry` | 6-1 | 5c-6 |
| `func_800D3DA4` | `player_controller(player: i32) -> i32` | 6-1 (Q-6-8) | 5c-6 score popup |
| `_gcstatusDll_entrypoint_10` | `joined_player_count() -> i32` | 6-1 | 5c-6 |
| `_gcstatusDll_entrypoint_13` | `character_of(player: i32) -> i32` | 6-1 | 5c-6 |
| `_gcstatusDll_entrypoint_14` | `game_kind() -> i32` | 6-1 | 4c combat, 5c-11 |
| `_gcstatusDll_entrypoint_15` | `designated_player() -> i32` | 6-1 | 4c combat, 5c-11 |
| `_gcstatusDll_entrypoint_16` | `team_of(player: i32) -> i32` | 6-1 | 5c-11 |
| `_gcstatusDll_entrypoint_17` | `time_limit() -> i32` | 6-1 | 5c-6 |
| `_gcstatusDll_entrypoint_18` | `score_limit() -> i32` | 6-1 | 5c-6 |
| `_gcstatusDll_entrypoint_19` | `weapon_set() -> i32` | 6-1 | 5c-11 |
| `_gcstatusDll_entrypoint_20` | `match_mode() -> i32` | 6-1 | 4c combat |
| `_gcfrontend_entrypoint_5` | `first_replay_entry(group: i32) -> ReplayEntry` | 6-1 | 5c-6 |
| `_gcfrontend_entrypoint_7` | `start_replay_entry(entry: ReplayEntry, mode: i32)` | 6-1 | 5c-6 |
| `_gcfrontend_entrypoint_9` | `unlock_replay_entry(entry: ReplayEntry)` | 6-1 | 5b-5, 4d credits, 4d ticker, bosses |
| `_gcfrontend_entrypoint_10` | `leave_replay_entry()` | 6-1 | 5b-5, 5c-6, 5c-11, 4d ticker, 4d credits |
| `_gcfrontend_entrypoint_11` | `restart_replay_entry()` | 6-1 | 5b-5, 5c-6, 4d pause menu |
| `_gcfrontend_entrypoint_13` | `quit_to_title()` (P) | 6-1 | 4d ticker, 4d pause menu |
| `func_800A9B84` | `prepare_special_sequence()` (empty) | 6-1 | 5c-11 |
| `func_800A9B8C` | `set_special_sequence_return(map: MapId, entrance: i32)` | 6-1 | 5c-11, `session::attract` |
| `func_800A9BA0` | `start_special_sequence(kind: SequenceKind, map: MapId, entrance: i32)` | 6-1 | 5c-11, `session::attract` |
| `func_800A9C50` | `return_from_special_sequence()` | 6-1 | 5c-11, `session::attract` |
| `_gsattract_entrypoint_5` | `start_attract_mode(playlist: i32)` | 6-1 | 4d ticker |
| `_chattract_entrypoint_1` | `show_attract_banner(step: i32)` (P) | 6-1 | 4d ticker, `session::attract` |

43 methods: 17 committed, 26 added. The callers column names the plans
found by script; it is not exhaustive. The argument types marked `i32` are
the original's `s32` [O2]; 6-1 may narrow them to the newtypes of §4 where
a caller passes them through (N-rule of 5-0 §8: no invented ranges).

### 5.3 Committed synonyms in other traits (F-R3)

The concrete `World` forwards each of these to the one function of F2.

| Original | Committed name(s) outside `SessionWorld` |
|---|---|
| `func_800A8184` | `bt_audio` `Environment::scene_mode`; `bt_render` `FrameEnvironment::game_is_paused` (a test of the value); `ZoomboxWorld::game_mode` (`i32`) |
| `func_800A819C` | `ZoomboxWorld::frame_sub_mode` |
| `func_800A8258` | `GameTimer::game_timer` (animation) |
| `func_800A9C98` | `ExecWorld::in_special_sequence`; `FirstPersonServices::cursor_hidden` |
| `func_800A9CAC` | `bt_input` `DemoSession::sequence_active` |
| `func_800A9CDC` | `DemoSession::recorded_input_ended` |
| `func_800D389C` | `MapLoadServices::flush_saved_game` |
| `func_800D3948` | `ContactWorld::in_multiplayer`; `bt_audio` `FootstepEnvironment::game_mode_is_three`; `FootstepServices::is_multiplayer`; `FuseServices::fuse_in_multiplayer`; `ViewModelServices::multiplayer_game` |
| `func_800D395C` | `HelperServices::in_replay_mode` |
| `func_800D3B60` | `HandoverWorld::session_start_transformation` |
| `_gcfrontend_entrypoint_3` | `ChamberServices::frontend_entry_unlocked` |
| `_gcstatusDll_entrypoint_11` | `FlightWorld::player_count`; `MapLoadServices::player_count` |
| `_gcstatusDll_entrypoint_14`, `_15`, `_20` | `CombatServices::game_kind`, `designated_player`, `match_mode` |

### 5.4 `FrontEndWorld` (F3) and `GameSelectWorld` (F4)

**F3 [fixed: name, home, rule; the listed methods fixed].** Declared in
`workers/p6/scratch/src/session.rs`. Its callers are 6-1's front ends,
6-2 and 6-3.

| Original | Method |
|---|---|
| `func_800D37C0` | `select_file(file: SaveFile)` |
| `func_800D37D4` | `clear_file()` |
| `func_800D3A14` | `set_start_transformation(t: TransformationId)` |
| `_gcstatusDll_entrypoint_2` to `_9` | `set_joined_player_count`, `set_character(player, character)`, `set_game_kind`, `set_designated_player`, `set_team(player, team)`, `set_time_limit`, `set_score_limit`, `set_weapon_set` |
| `_gcstatusDll_entrypoint_12` | `status_map() -> MapId` |
| `_gcfrontend_entrypoint_0` | `unlock_last_replay_group()` |
| `_gcfrontend_entrypoint_1` | `replay_group_unlocked(group) -> bool` |
| `_gcfrontend_entrypoint_2` | `story_replays_unlocked() -> bool` |
| `_gcfrontend_entrypoint_4` | `replay_group_size(group) -> u8` |
| `_gcfrontend_entrypoint_6` | `replay_entry_item(entry) -> u8` (P) |
| `_gcfrontend_entrypoint_8` | `start_special_replay_item(item, option: bool)` (P) |
| `_gcfrontend_entrypoint_14` | `replay_entry_value(entry) -> i32` (P) |
| `func_8001253C`, `_cosection_entrypoint_0`, `_1` | `start_map() -> MapId` and the two section starts (6-1 names them) |

Further `bt_game`-internal methods that 6-2 or 6-3 need from 6-1 are added
by R-up to F3 in 6-1's plan, not to F2.

**F4 [fixed].** `GameSelectWorld` is 5c-6's trait (7 methods: the
controller's info panel, the fanfare, two text formatters, three panel
setters). Its implementation is 6-W's `impl GameSelectWorld for World`,
each method forwarding to the 6-2 function named in 5c-6's trait docs.
The info panel is read from the controller's local block; while 6-2 is
not ported, the stand-in rule F-R4 applies and 5c-6's tests use their
own test world.

### 5.5 The concrete `World` (F5, group 6-W) [fixed: home and duties; the unit cut is 6-W's]

6-W writes, in `bt_game`:

1. `struct World` (T15) with every state as a field, `Content` and
   `Session` included; its constructor from the ROM (`SessionData` and
   the other typed tables, K6).
2. The state traits: one `impl XState for World` per state trait (18 in
   `bt_game_core`, plus `bt_game_content`'s and `SessionState`).
3. The forwarding impls of every service trait without a blanket impl
   (about 150 traits, about 2,000 methods): each method calls the ported
   function; a stand-in where its owner is not ported (F-R4).
4. The registry fill (5-0 K7): walk the family lists, fill the
   `KindRegistry`, and the unit that compares it with `gemarkersDll`.
5. The lower crates' hooks (F7) and `GameSelectWorld` (F4).
6. PL-3 (4b POLISH_LATER), which waits for it.

### 5.6 `PlatformWorld` (F6) [fixed: name, home, rule]

The session's calls into `bt_platform` (os, overlay, gfx backend, audio
backend, debug: about 25 originals in `core1/1E29B60.c` alone) go through
`bt_game::session::PlatformWorld`. 6-1 lists the methods in its plan. The
concrete `World` answers them as the phase-1 host does (B-4's driver);
`bt_platform` itself stays deferred. Calls the mapping gives to
`none::replaced_by_std` (heap set-up and the like) vanish (D-13).
`func_8001E204` (`population_suppressed`, Q-6-9) is one of these
methods: it sits in the hand-written assembly beside the CIC routines;
the host answers "genuine cartridge" (not suppressed), and
`SessionWorld::population_suppressed` forwards to it for its 4a callers.
6-1's planner confirms the reading from the assembly.

### 5.7 The lower crates' hooks (F7) [fixed]

6-W implements, with 6-1's functions: `bt_input::controller::DemoSession`
(`sequence_active`, `recorded_input_ended`); `bt_render`'s
`FrameEnvironment::game_is_paused`; `bt_audio`'s `Environment::scene_mode`
and `FootstepEnvironment::game_mode_is_three`. A shape check of one of
them is in `workers/p6/scratch/src/world.rs`.

### 5.8 The frame (F8) [fixed: the entry]

`func_800123F4` (the main loop's step, 6-1) is the top-level step that
B-4 drives as `World::step(dt_retraces, input)`. It advances the frame
counter (`FrameCounter::advance`, skipped in the paused game mode, as the
committed doc says). Its frame draw (`func_800A7840`, `func_800A73F4`) is
the `bt_render::gfx` follow-up (deferred); until then 6-1 calls it
through a hook (Q-6-13).

### 5.9 Demand on waves 4 and 5 (R-up), per target plan

Checked by script (`demand2.py`, exact names) and by hand against the
F-tables of 4d L3/L4 (which abbreviate entry points as "epN").

| Target plan | Demand | From |
|---|---|---|
| 4a g1 `presentation` | `subaddiefade_entrypoint_4` and `_8`, `subaddieskeleton_entrypoint_1`: not found in the plan's F-table; to name or confirm | 6-2 |
| 5a-5 `map_setup` / collectibles | `collectDll` entry point 2 (entry point 3 is empty and not ported: 6-2 drops the call); `func_800D162C`: to confirm | 6-2 |
| 4b `SessionWorld` (committed) | the 26 methods of §5.2 (added by 6-1 itself; listed so 4b's owners know) | 4c, 4d, 5b, 5c |
| 4b `GameCore` (committed) | the names of T4 | 6-1 |
| 4c `HandoverWorld`, `CombatServices` | none: the World forwards (F-R3) | – |
| 5c-6 `demand.rs` | `SessionWorldPlus` dissolves into F2; `ReplayEntry` moves to `bt_game_core::session` | 6-1 |
| 5c-11 `group.rs` | the special sequence and multiplayer methods under F2's names (N15); `cpu_count` (osGetCount) is a platform input, not the session's | 6-1 |

Everything else that the session's code calls is named in its owner's
plan: the framework, the option menu, the zoombox, the save slots, the
progress, the global settings, the minigames, the scoreboard, the camera,
the cutscene, the node database. `func_800A7840`/`func_800A73F4` are
deferred (`bt_render::gfx` follow-up); `bt_platform` is deferred.

## 6. What the tests need

### 6.1 Per module, now (snapshot tests on the oracle; VERIFICATION §7)

| Module | Kind | What |
|---|---|---|
| `session` (1EAD060) | snapshot | the set-up getters and setters, the command queue (queue, run, clear), the saved set-up; the queue compared by contents, not by heap layout |
| `session` (1E831D0) | snapshot | the special sequence's start, return, end request and per-frame update (one frame per case) |
| `session` (1E80A70 part) | snapshot | the game-mode setters and getters on `GameCore`, the queued mode, the timer's step |
| `session::multiplayer` | pure / snapshot | getters, setters, defaults |
| `session::replay` | snapshot | the group lookups, unlocks (progress flags), the setup scripts (they queue T9 commands), the map overrides |
| `session::start_maps`, `game_init` | snapshot | with the callees stubbed |
| `session::attract` | snapshot | the state machine's entry points one call at a time; the banner kind's hooks |
| `session::game_select` | snapshot | each kind's hooks; each menu state handler as one call with a set-up controller block |
| `session::bottles_revenge` | snapshot | the evil spirit's hooks |

The oracle adapter stubs every `SessionWorld` and `FrontEndWorld` method
at its original's address when the function under test is not the
session's (K4); the case state includes `Session`'s fields (as their
original globals) and `GameCore`.

### 6.2 What waits for B-4 and B-5 (trace tests)

- The main loop's frame order (`core1/1E29B60.c`), its modes and the
  pending mode.
- The per-frame update of `core2/1E80A70.c` with the pause delay and the
  timer over frames.
- The attract mode's sequencing over frames (timer thresholds, the
  banner, the next demo), and the demos' recorded input.
- The game select's menu flows (state handler chains across frames).
- The Jiggywiggy challenge's time limit, which reads the real-time count
  (`osGetCount`): B-4's "real-time ticks" input. The command
  `ReseedRandom` reads the same count when queued.

**Needed from B-4:** `World::step(dt_retraces, input)` as the entry
(F8); the real-time count as an input. **From B-5:** per-frame recordings
holding the inputs, the VI retraces and the states of `Session` and
`GameCore`.

### 6.3 The second test of the actor update loop (PLAN.md, after wave 5)

It runs the loop with the real kinds as callees on both sides. It needs:

1. The `KindRegistry` filled with the ported kinds (6-W, F5 item 4).
2. The concrete `World` (6-W), so the hooks' bundles resolve to real
   services.
3. The real `SessionWorld` getters that hooks call every frame
   (`in_special_sequence`, `game_mode`, `in_multiplayer`,
   `in_replay_mode`, `in_bottles_revenge`, `game_running`,
   `player_count`): 6-1.
4. `Session` and `GameCore` in the case state, so the loop's frame starts
   from the original's values.

Placement: a unit of 6-W, after 6-1 (Q-6-11).

## 8. Names (ids N…)

Consistent with 4a to 4d and 5-0 §8 (N1 to N25 there).

| Id | Word | Meaning | Status |
|---|---|---|---|
| N1 | session | `bt_game::session` and its leaves; the state `Session` | fixed |
| N2 | main mode | the main loop's mode (T3) | fixed |
| N3 | game mode | `GameCore::mode` (4b F39, committed) | fixed |
| N4 | play mode | the byte `D_8012B3F2`: normal, Bottles' revenge, replay, multiplayer. ARCHITECTURE §4.18's "game modes" for these four become "play modes" (Q-6-4) | fixed |
| N5 | special sequence | the Jiggywiggy challenge or an attract demo (T5); not "trip" | fixed |
| N6 | replay menu, replay group, replay entry | the front end of `gc/frontend.c`; a group of entries; an entry (T10) | fixed |
| N7 | multiplayer set-up | T11 | fixed |
| N8 | game select, controller | `ch/gameselect.c`; its controller kind (5-0 N16) | fixed |
| N9 | attract mode, playlist, demo, banner | `gs/attract.c` and `ch/attract.c` | fixed; "banner" preferred |
| N10 | Bottles' revenge, evil spirit | the cut two-player mode (Q-15) and its actor | fixed |
| N11 | command, command queue | T9 | fixed |
| N12 | file | a save file (4d's `SaveFile`) | fixed |
| N13 | start map | the map the game starts on | fixed |
| N14 | the world | the concrete `World` (T15) | fixed |
| N15 | **rename list** (F-R2) | wave-5 plan names → fixed names: `replay_active`, `replay_mode` → `in_replay_mode`; `multiplayer_active` → `in_multiplayer`; `game_type` → `game_kind`; `it_player` → `designated_player`; `leave_multiplayer_round` → `leave_replay_entry`; `player_colour` → `player_controller`; `session_prepare` → `prepare_special_sequence`; `set_trip_return` → `set_special_sequence_return`; `start_trip` → `start_special_sequence`; `end_trip` → `return_from_special_sequence`; `unlock_replay_entry(entry: i16 / i32)` → `unlock_replay_entry(entry: ReplayEntry)` | fixed |

## 9. For the specification and the adapter

- **Globals → fields:** the adapter maps each field of T2, T5, T8, T11,
  T13 to its original global and offset; `GameCore` as 4b has it, with
  T4's names. The command queue (T9) is compared by its records'
  contents (kind and arguments), not by the heap vector's layout (D-20).
- **Function pointers → enum:** the queue's function pointers are the
  variants of T9; the adapter maps each queued function address to its
  variant.
- **Overlay data → `SessionData`:** the tables of `gc/frontend.c`,
  `gs/attract.c`, `ch/attract.c`, `gc/statusDll.c` (the defaults),
  `ch/gameselect.c` and `ch/evilspirit.c` are read from ROM (K6); no
  values in plans or code.
- **Stubs:** every F2 and F3 method at its original's address (K4); the
  platform calls (F6) are stubbed at theirs.
- **Spec notes:** the anti-tamper range's flag that gates two game
  select blocks is ported as it is (Q-6-7); `func_800A8178` always answers
  0 in the port (the memory is never purged; `bt_core::memory` doc).

## 10. Considered and rejected

- **R1. A crate `bt_session`.** The session calls into every layer and
  is called through `SessionWorld` only; a crate of its own would need
  the concrete `World` or another trait layer. `bt_game` it is (Q-6-1).
- **R2. `Session` in `bt_game_core`.** Code below reaches it through
  `SessionWorld` anyway; putting the struct there would let wave-4 code
  touch it directly (against K4).
- **R3. `GameCore` moved into `Session`.** Q-4b-5 (a) decided against it;
  4b's map change writes it.
- **R4. 6-1 split in core and front ends.** The front ends write the
  core's state (replay scripts queue commands, attract starts special
  sequences); one planner keeps the state's names whole.
- **R5. The game select's board in wave 6.** 5c-6 planned it with the
  tournament and declared `GameSelectWorld`; moving it would undo a
  planned interface (Q-6-6).
- **R6. One trait for all session methods.** Code below `bt_game` would
  see methods only `bt_game` may call; F-R1 splits them.
- **R7. Merging the committed synonyms now.** Touches many committed
  traits for no test gain; F-R3 keeps them, PL later.
- **R8. The concrete `World` in each group.** Every group would write its
  part of one struct; 6-W writes it once.

## 11. Open questions (ids Q-6-…)

- **Q-6-1 (crate).** Wave 6 in `bt_game`? Recommendation: yes (R1).
  **Answered (2026-12-19):** as recommended: `bt_game`.
- **Q-6-2 (the world).** Who writes the concrete `World`, and when?
  Recommendation: a group 6-W in wave 6, after 6-1, planned by its own
  planner, ported on Sonnet; it includes the registry fill and PL-3.
  **Answered (2026-12-19):** as recommended: group 6-W after 6-1, its own planner, ported on Sonnet; registry fill and PL-3 included.
- **Q-6-3 (renames in committed code).** `in_story_mode` →
  `in_bottles_revenge` (it tests the play mode Bottles' revenge);
  `game_sub_mode` → `memory_purged`; `replay_entry_unlocked` takes
  `ReplayEntry`. Recommendation: 6-1's first unit renames them, with the
  callers (`auto_spawn.rs` and the others).
  **Answered (2026-12-19):** as recommended: 6-1's first unit renames the three with their callers.
- **Q-6-4 (play mode).** The word "play mode" for the session's mode
  byte, and ARCHITECTURE §4.18 updated. Recommendation: yes.
  **Answered (2026-12-19):** as recommended: "play mode" (N4); ARCHITECTURE §4.18 is updated with 6-1's port.
- **Q-6-5 (the evil spirit's module).** The mapping's target is
  `session::bottles_revenge`, its asm review says
  `actors::enemies::evil_spirit`. Recommendation:
  `bt_game::session::bottles_revenge` (the actor exists only in that mode).
  **Answered (2026-12-19):** as recommended: `bt_game::session::bottles_revenge`; messages 1 and 2 are named there (intended `POSSESSED`, `RELEASED`; `wave6/PLANNER_NOTES.md`).
- **Q-6-6 (the board).** Confirm Q-5c6-6 (a): the board stays in 5c-6
  with `GameSelectWorld`. Recommendation: yes.
  **Answered (2026-12-19):** as recommended: the board stays in 5c-6 with `GameSelectWorld`.
- **Q-6-7 (anti-tamper flag).** A progress flag in the anti-tamper range
  gates two game select blocks. Recommendation: port as it is (D-11,
  D-21), as 5c-11 does.
  **Answered (2026-12-19):** as recommended: ported as it is (D-11, D-21).
- **Q-6-8 (`func_800D3DA4`).** It only forwards to 4c's `controller_of`;
  5c-6 calls it `player_colour`. Recommendation: `player_controller`.
  **Answered (2026-12-19):** as recommended: `player_controller` (N15).
- **Q-6-9 (`population_suppressed`).** `func_8001E204` has no C
  definition and no mapping entry. Recommendation: 6-1's planner reads
  its assembly; if it is a platform function, the method moves behind
  `PlatformWorld` and `SessionWorld` keeps a forwarding.
  **Answered (2026-12-19):** as recommended, with the reason corrected: `func_8001E204` is in the hand-written assembly `core1/1E35920` (mapping kind `hasm`, "to be identified") beside `cic_send_challenge` and `cic_read_response`; its callers are the spawn code (`core2/1E7F4D0`, `bad/dieDll`), so it is very likely the copy protection. The method sits behind `PlatformWorld`, the host answers "genuine cartridge", `SessionWorld` keeps a forwarding (§5.2, §5.6); 6-1's planner confirms the reading from the assembly.
- **Q-6-10 (the platform).** `PlatformWorld` in `bt_game::session` as the
  phase-1 host's surface. Recommendation: yes; B-4's driver implements it.
  **Answered (2026-12-19):** as recommended: `PlatformWorld` in `bt_game::session`; B-4's driver implements it.
- **Q-6-11 (second update-loop test).** Placement after 6-1 and 6-W, as a
  unit of 6-W. Recommendation: yes.
  **Answered (2026-12-19):** as recommended: a unit of 6-W.
- **Q-6-12 (rename list).** Who applies N15 to the wave-5 plans?
  Recommendation: the porters use the fixed names at port time; the
  coordinator adds a one-line erratum to each plan.
  **Answered (2026-12-19):** as recommended: the porters use the fixed names; the coordinator added a one-line erratum to each wave-5 plan that uses an old name (2026-12-19).
- **Q-6-13 (frame draw).** 6-1's frame calls the draw through a hook until
  the `bt_render::gfx` follow-up ports it. Recommendation: yes; the
  trace test of the main loop waits for both.
  **Answered (2026-12-19):** as recommended: a hook until the `bt_render::gfx` follow-up; the main loop's trace test waits for both.
- **Q-6-14 (6-2's size).** ~3,420 lines in one group. Recommendation: one
  group (one overlay, one state, one controller); its planner cuts units by
  the blocks of §3.3.
  **Answered (2026-12-19):** as recommended: one group, units cut by the blocks of §3.3.
- **Q-6-15 (real time).** The Jiggywiggy challenge and `ReseedRandom` read
  the real-time count. Recommendation: B-4's input carries it per frame;
  B-5 records it.
  **Answered (2026-12-19):** as recommended: B-4's input carries the real-time count per frame; B-5 records it.

## 12. Checks

- **Declarations compiled:** yes. `workers/p6/scratch` (`src/session.rs`
  T1 to T3, T5, T7 to T9, T11 to T14, F1, F3, F6; `src/core_session.rs` F2,
  T6, T10; `src/world.rs` a shape of T15 with `SessionState`,
  `SessionWorld`, `DemoSession`; `src/stand_ins.rs` the wave-4/5 types the
  snapshot lacks and T4) pass `cargo check` against snapshot `af49620`.
- **Count:** 358 = 70 + 2 + 2 + 21 + 20 + 15 + 194 + 34 (§3.2).
- **Not read in full:** `ch/gameselect.c` and `ch/evilspirit.c` (structure
  and callees only); the wave-5 plans of 5d-1 and 5c-11 (5c-11 read from
  its scratch, its plan files did not exist yet).
- **Not checked:** whether 4b names `D_8012762C`; the 4a presentation
  entry points of §5.9; `func_800D162C` in 5a-5; whether `func_8001E204`
  is a platform function; the exact callers of every §5.3 synonym beyond
  the committed code.
- **Rules:** no C quoted, no data values, no ROM bytes; no git; nothing
  written outside this file and `workers/p6/scratch`.
