# Plan: bt_game::session::game_select (controller) (from overlays/ch/gameselect.c, block A; decomp dd255b2)

> **Answers applied (2026-12-19):** the author answered Q-62-1 to Q-62-9; each question of the group carries its answer line.

> **Progress note (group 6-2).** State 2026-12-19: all ten unit plans
> written (U1 to U10, 194 functions); declarations in
> `workers/p6/g6_2/src/game_select/` compile (`cargo check`, CARGO_BUILD_JOBS=2,
> only dead-code warnings, silenced). Open questions Q-62-1 to Q-62-9 at
> the end of this plan and in the units. Group report: last section.

Units of the group (one porter each; the order is the porting order):

| U | Plan | Rust module | Block | Functions |
|---|---|---|---|---:|
| U1 | `controller.md` | `session::game_select` (mod) | A | 18 |
| U2 | `cursor.md` | `game_select::cursor` | B | 15 |
| U3 | `slot.md` | `game_select::slot` | C | 8 |
| U4 | `panels.md` | `game_select::panels` | D | 15 |
| U5 | `option_panel.md` | `game_select::option_panel` | E | 26 |
| U6 | `services.md` | `game_select::services` | F | 33 |
| U7 | `menus.md` | `game_select::menus` | G (part) | 30 |
| U8 | `multiplayer_menu.md` | `game_select::multiplayer_menu` | G (part) | 34 |
| U9 | `tournament_menu.md` | `game_select::tournament_menu` | G (part) | 9 |
| U10 | `camera_rig.md` | `game_select::camera_rig` | I | 6 |

Porting order: U6 and U4 first (leaves the others call; U4 and U6 hold the
seven `GameSelectWorld` targets), then U10, U2, U3, U5, U1, U7, U9, U8.
Every unit's hooks can be tested alone (6-0 §6.1); the menu flows wait for
B-4/B-5 (6-0 §6.2).

## 1. Summary

The game select's controller (entry point 0, actor 0x4A7) runs the menus
before a game: the main menu of eight slots (three files, copy, erase,
multiplayer, options, replays), and per menu a state with its handlers.
Its first update picks the first state (tournament under way: the
multiplayer menu; replay mode: the replays; else the intro), resets the
tournament, scans the save files and asks for its children (cursor, eight
slot objects, both panels, the option panel, the camera rig). The children
report back by messages: the cursor's slot under it, A, B; the option panel
its menu events (`send_menu_event`), the info panel its box being ready.
Shape: the kind's hooks, `switch_state`, and a dispatcher per event that
calls the current state's handler from one record per state (T-3), the
table's association kept as code. The overlay's own state (T14) and the
kinds' list live here too.

## 2. Contract (ids C1…)

No wraps in this unit. Stop points: none (no conversion after a store).
`state` is the actor's state number (5-0 K2); `slot` is the 4-bit kind
field at +0x78 bits 23..20 read through the view `slot_of` (N-7, Q-62-6).
"H(s).x" is slot `x` of state `s`'s record (T-3).

| C | Original → callers | r / w | Calls (in order) | Raw / domain | Adapter / not observable |
|---|---|---|---|---|---|
| C1 | ep0 → registry (6-W walk) | – | – | – | descriptor: first update C2, update C3, message C4, on remove C5 |
| C2 | `8080000C` first update | w slot, `kind_value` (next state), local +0x34, timer, caption | `polled_pad_count(4)` [bt_input], 6-1 `replay_active` (F2 `func_800D395C`), `unlock_last_replay_group`, `Tournament::started`; started: slot 5, next 5; else replay: slot 7, next 7, `Tournament::reset`; else slot 0, next 1, `Tournament::reset`; U6 `scan_files`; `defer_message` for 0x4AB, slots 0..7, 0x4AA, 0x4A9, 0x4AC, 0x4B9 in this order | timer := 0.1 (start of the intro) | caption buffer: Q-62-3 (the heap block of 0x100 bytes; its address is not observable) |
| C3 | `8080015C` update | r state; timer | `MAIN`: U6 `connected_controllers`, and when ≠ 0 and ≠ `joined_player_count`: `set_joined_player_count`; `INTRO`: `step_timer`; expired: when the music flag `D_8011A3F0` is set U6 `play_chosen`; U2 `jump_cursor(cursor, slot)`; C6(next state) | the flag is 4b's (read through its owner) | – |
| C4 | `80800228` message | w the children's markers (local), `partner` | `ACTIVATED`: U6 `move_camera(0, Cut)`. `AFTER_LOOP`(id): id ≥ 9: `spawn_at_point(id, SPAWN_POINT)`, child's slot := mine; store by id (cursor: and its scale := mine; file panel: and its `kind_latch` := 1; 0x1E8 → `screen_adjust`; any other id, the board → `partner`); id < 9: spawn a slot object (`SLOT`), its slot := id, U3 `set_slot_shown(child, U6 slot_open(id))`; then child's `partner` := me. `SLOT_HIGHLIGHTED` → C7, `SLOT_CONFIRMED` → C8, `SLOT_BACK` → C9; `BOARD_DONE` in `MULTIPLAYER` → U9 `board_done` | answers 1 for the six messages, else 0 (`BOARD_DONE` answers 1 in any state); id domain: kinds ≥ 9, slots 0..8 | the spawned actor is looked up again by index after the spawn (5-0 K5 point 4) |
| C5 | `80800440` on remove | caption | U6 `free_file_cache`; free the caption | – | – |
| C6 | `80800478` `switch_state(new)` | state; local `step`, `first`, `second` | new = state: nothing. Else H(old).exit; `start_animation(new)`; `step` := 0, `first` := `second` := -1; H(new).enter (its text); then by the state now: `LEAVING`: U4 `set_panel_busy(file_panel, false)`, U3 `send_slot_shown(slot, true)`, U2 `set_cursor_hidden(cursor, true)`, U2 `pick_with_cursor(cursor)`; `MAIN`: text := U6 `slot_text(slot)`, U6 `move_camera(0, Move)`; text ≠ -1 → U4 `set_panel_text(info_panel, text)` | the enter handler may switch state again: the state is read anew after it | "text" -1 = none (O4 raw sentinel kept: the handlers' type) |
| C7 | `808005D4` slot highlighted | w slot | `MAIN` or `INTRO`: slots 0..2: U6 `select_file(slot)`; other slots: U6 `clear_file`; U4 `set_panel_strings(info_panel, SLOT_ROWS[slot].strings)`, U4 `set_panel_text(info_panel, slot_text(slot))` | slot 0..7 | [D] `select_file` gets the slot (K&R call without argument) |
| C8 | `808006A0` slot confirmed (A) | r state, slot | H(state).slot_confirmed(slot, &text) → handled; in `MAIN` by the slot: copy (3): no file used → text 5, all three used → text 7; erase (4): no file used → text 4; multiplayer (5): not open → 0, fewer than two controllers → 0x23; replays (7): not open → 0; text set → handled, else C6(`SLOT_ROWS[slot].state`); handled → U6 `play_denied`; text → `set_panel_text(info_panel, text)` | text numbers are the info strings' (literals of the code) | – |
| C9 | `8080086C` slot back (B) | r state | `MAIN`: U6 `move_camera(0, Slow)`; states 2, 5..9 and others: C6(`MAIN`) | – | the C's case list collapses to "every state but `MAIN`" (not observable) |
| C10 | `808008D0` event `Confirmed` | – | H.confirmed(menu, value) → text ≠ -1 → `set_panel_text(info_panel, text)` | – | none → nothing |
| C11 | `80800944` event `Back` | – | H.back(menu, value) | – | the C passes the actor twice (not observable) |
| C12 | `80800998` event `Chosen` | – | H.chosen(menu, value) | – | as C11 |
| C13 | `808009EC` event `Cancelled` | – | H.cancelled(menu, value), none → C6(`MAIN`) | – | [D] the C calls the handler with the actor only; menu and value reach it in the registers (U7 C-M27 reads the value): the porter confirms in `oracle_build/us` |
| C14 | `80800A4C`, `80800A9C` events `Right`, `Left` | – | H.right / H.left (menu, value) | – | – |
| C15 | `80800AEC` `send_menu_event(controller, menu, value, event)` → U5 | – | the controller's actor by marker; by event: `Opened` → H.opened, `Chosen` C12, `Cancelled` C13, `Confirmed` C10, `Back` C11, `Left` C14, `Right` C14, `Tick` → H.tick, `TogglesBegin`/`ToggleOff`/`ToggleOn` → H.toggle(…, event); other `OptionEvent`s: nothing | **the three record slots opened, tick, toggle are called without a null test in the C**: a state without them would jump to 0 (P-1): the port calls them only when present and the plan's states always have them where U5 sends the event | – |
| C16 | `80800CA0` `info_panel_ready(controller)` → U4 | – | H.info_ready(&text) → text ≠ -1 → `set_panel_text(info_panel, text)` | – | – |
| C17 | `80800D3C` `intro_over(controller)` → U2 | r the controller's state | – | state ≠ `INTRO` | [D] the marker is the caller's register (K&R call without argument) |
| C18 | `info_panel(controller)` (5c-6 `GameSelectWorld`) | r local `info_panel` | – | – | new public item (F-6) |

P-1 (C15): the C dereferences the three slots unconditionally; the ten
records have them null in states 1..4, 7..9. U5 sends `Opened`, `Tick`
and the toggles only from its own lists, which only states 5 and 6 open
(and state 2's `Opened` goes to U5's item list, never here). Rule O9 does
not apply (no stop); the port's `if let` is the original's behaviour on
every reachable input; an unreachable null call is not modelled.

## 3. State

| What | Where (original) | Port | Rule |
|---|---|---|---|
| the controller's words | local block +0x18..+0x37 | `Controller` (T16) | K1 R-block |
| the caption | heap block at actor +0x50 | `GameSelect::caption` (Q-62-3) | D-20 |
| the chosen tournament entry | actor +0x54 (an integer in the float field) | 5-0 K1 view: `chosen_entry` / `set_chosen_entry` over `word_of` (U8 writes, U6 reads) | K1 |
| next state | +0x6C bits 8..0 (`kind_value`, 5-0) | read once by C3 | 5-0 view |
| slot | +0x78 bits 23..20 | `slot_of` / `set_slot` views (N-7) | Q-62-6 |
| the overlay's variables | `B_80808550`, `B_80808558` | `GameSelect` (T14) | K6 / P2-05 |
| `B_80808578` | never written | `SPAWN_POINT` constant | P2-06 |
| `SLOT_ROWS` | `D_80807DB0` (8 rows: strings, next state) | `GameSelectData::slot_rows` (ROM) | K6 |
| handler records | `D_80807DD0` (10 × 13 function pointers) | `state_handlers` (code, T-3) | R-hook |

## 4. Types

Declared in `workers/p6/g6_2/src/game_select/mod.rs`:

- **T-1 `GameSelectBounds`** [fixed]: the bundle (K3) of all seven kinds
  (one bundle: the kinds call each other's helpers); its traits as listed
  in the declaration, `GameSelectState` included.
- **T14 `GameSelect`** [contents fixed here]: `caption_parts:
  [(i16, i16); 2]` (`B_80808550`), `file_lines: [Option<TextRef>; 2]`
  (`B_80808558`, U4), `caption: Vec<u8>` (Q-62-3). `GameSelectState`
  (`game_select`, `game_select_mut`) is its state trait; 6-W forwards it.
- **T16 `Controller`**: `step: i32`, `first: i32`, `second: i32` (per
  state, U7 to U9; O1 raw: each state's own numbers), `file_panel`,
  `cursor`, `info_panel`, `option_panel`, `screen_adjust: Option<MarkerId>`.
- **T-3 `StateHandlers<W>`** [fixed]: one field per record slot, with the
  handler types `EnterHandler`, `ActorHook` (exit), `SlotHandler`,
  `MenuHandler`, `TextMenuHandler` (confirmed), `ToggleHandler`,
  `InfoHandler`. `state_handlers(state)` answers the record (`match`
  over the states 2 to 7 that have one; other states: all `None`).
  Rows: 2 `START_FILE` enter; 3 `COPY_FILE` enter, exit, slot_confirmed,
  info_ready; 4 `ERASE_FILE` the same four; 5 `MULTIPLAYER` all but
  `slot_confirmed` (U8, U9); 6 `OPTIONS` enter, exit, opened, confirmed, back,
  info_ready, right, left; 7 `REPLAYS` enter, exit, chosen, cancelled.
- **T-4 `MenuEvent`**: `Option(OptionEvent)` and the panel's four events
  0xFC..0xFF (U5 C-O14, C-O20).
- **N-3 `state`**: `MAIN` 1 … `INTRO` 9 as `AnimationIndex` constants.

## 5. Functions

| F | Original | Rust item | C |
|---|---|---|---|
| F-1 | ep0 | `controller_info` (+ the list's row) | C1 |
| F-2 | `8080000C`, `8080015C`, `80800228`, `80800440` | `controller_first_update`, `controller_update`, `controller_on_message`, `controller_on_remove` | C2–C5 |
| F-3 | `80800478` | `switch_state` (`pub(crate)`) | C6 |
| F-4 | `808005D4`, `808006A0`, `8080086C` | `on_slot_highlighted`, `on_slot_confirmed`, `on_slot_back` | C7–C9 |
| F-5 | `808008D0`, `80800944`, `80800998`, `808009EC`, `80800A4C`, `80800A9C`, `80800AEC`, `80800CA0`, `80800D3C` | `dispatch_confirmed`, `dispatch_back`, `dispatch_chosen`, `dispatch_cancelled`, `dispatch_right`, `dispatch_left`, `send_menu_event`, `info_panel_ready`, `intro_over` | C10–C17 |
| F-6 | – (the controller's word) | `info_panel(world, controller) -> Option<MarkerId>` | C18 |
| F-7 | – | `game_select_kinds<W>() -> Vec<(ActorId, KindEntry<W>)>` (7 rows: 0x4A7, 0x4AB, 0x4A8, 0x4A9, 0x4AA, 0x4AC, 0x4B9) | 6-W |
| F-8 | `D_80807DD0` | `state_handlers(state) -> StateHandlers<W>` | T-3 |

Free functions over the world (K3); the hooks private. Reach: 4a
framework directly (`spawn_at_point` through `FrameworkWorld`,
`defer_message`, `start_animation`, the views); 6-1's `session::replay`
and `session::multiplayer` directly (same crate); the tournament through
5c-6's free functions; bt_input's polled count through `EngineWorld`.

## 6. The cut

One file (`mod.rs`) with the hooks, the dispatchers, the record function
and the kinds' list; the other units are submodules. No function exceeds
60 lines. The ten dispatch functions share one shape: one helper
`with_handlers(world, actor, |h| …)` reading the state and the record is
allowed (O7 checked: the original repeats the lookup, not a behaviour).

## 7. Idioms

- The record lookup reads the state number **at the call**: C6 reads it
  again after the enter handler (an enter handler switches state, U7
  C-M4's file start does).
- C4 stores each child's marker before setting the child's `partner`
  (order kept, O9 does not apply).
- C8: the per-state handler runs first, then the `MAIN` checks, also
  when the handler already set a text.

## 8. Names

| N | Name | For |
|---|---|---|
| N-1 | `CONTROLLER`, `SLOT`, `FILE_PANEL`, `INFO_PANEL`, `CURSOR`, `OPTION_PANEL`, `CAMERA_RIG` | the seven kinds' ids; `SCREEN_ADJUST` (4d L4's kind), `TOURNAMENT_BOARD` (5c-6) under their owners' names when declared |
| N-2 | `SLOT_HIGHLIGHTED` 0x0A, `SLOT_CONFIRMED` 7, `SLOT_BACK` 8, `SET_SLOT_SHOWN` 0x21, `MOVE_CAMERA` 0x21, `VIEW_CHANGED` 0x23, `REGISTER_SLOT` 0x31 | the game select's own messages (Q-5c6-11: no owner names them); owners' names used: `ACTIVATED`, `PRE_DRAW`, `OPTION_EVENT`, `AFTER_LOOP` (live), `BOARD_DONE` (5c-6) |
| N-3 | `MAIN`, `START_FILE`, `COPY_FILE`, `ERASE_FILE`, `MULTIPLAYER`, `OPTIONS`, `REPLAYS`, `LEAVING`, `INTRO` | the controller's states 1..9 |
| N-7 | `slot_of`, `set_slot` | the 4-bit kind field as "the slot" on the controller, cursor, slot objects and panels |
| N-8 | controller | 6-0 N8; "game select, controller" |
| N-9 | `SLOT_ROWS` / `SlotRow { strings, state }` | `D_80807DB0`: per slot the info strings and the state A leads to |

## 9. For the specification and the adapter

- Cases per hook (6-0 §6.1): C2 with tournament started / replay mode /
  neither; C3 in `MAIN` with controller counts 0..4 against the joined
  count, in `INTRO` with the timer above and at expiry, the music flag
  both ways; C4 per message and per child id (all eight ids, slot ids
  0..8 boundary: 8 is a slot object, 9 the first real id); C6 with
  equal states, each state's record, the two extra states; C8 per state
  and per `MAIN` slot with the file and controller conditions at their
  edges (no file / all three files; one / two controllers).
- Adapter: the local block as `Controller` (markers by the actor array's
  map); +0x50 and the heap block: the caption bytes compared up to the
  terminator (the address not observable, O10); +0x54 as the integer.
- Stubs: the children's hooks (callback stubs), U2–U9 functions run for
  real under `allow` per unit order, the session, the tournament.

## 10. Considered and rejected

- **Four tables** (6-0 §3.3's reading): the C reaches one table through
  eight aliases at different offsets; one record per state is the data's
  shape (Q-62-1).
- **A trait per state** (`impl StateHandlers for Copy …`): ten types for
  sparse records, and the dispatch by a runtime state would need a
  `match` anyway; rejected for the record function.
- **`GameSelectEvent` keeping the C's numbers as `i32`**: O2 asks for the
  closed set; `MenuEvent` wraps 4d's `OptionEvent` without copying it.
- **The caption in the controller's `Controller` state**: merges a heap
  block at +0x50 into the local block (R-block); see Q-62-3.

## 11. Open questions

- **Q-62-1 (against 6-0 §3.3).** 6-0 speaks of "four handler tables";
  the data has one table `D_80807DD0` of ten records × 13 slots (0x34
  bytes), reached through the aliases `D_80807DC8`, `DD8`, `DE0`, `DE4`,
  `DE8`, `DEC`, `DFC`, `E00`. Options: (a) one record type (T-3); (b)
  four tables as 6-0 says. Recommendation (a); meanwhile (a). Effect: no
  other group.
  **Answered (2026-12-19):** (a), one record type.
- **Q-62-3 (the caption buffer).** The controller keeps a heap block of
  0x100 bytes at actor +0x50 (4a's `target_pitch` float field). Options:
  (a) a field of `Controller` (merges blocks, R-block says no); (b)
  `GameSelect::caption` in T14 (one controller exists at a time); (c) a
  data block the original does not have. Recommendation (b); meanwhile
  (b); the adapter maps the pointee.
  **Answered (2026-12-19):** (b), `GameSelect::caption`.
- **Q-62-6 (the 4-bit kind field).** The slot index sits at +0x78 bits
  23..20. 5c-6 (Q-5c6-7) calls the generic view `kind_presentation_field`
  (5-0); 6-1 (Q-61-10) proposes `kind_phase`. 6-2 wraps it in `slot_of`
  either way. Recommendation: the coordinator settles the generic name
  once; meanwhile 5-0's.
  **Answered (2026-12-19):** settled with Q-61-10: the live `PresentationFlags::kind_index` (PS-1); `slot_of` wraps it.

Q-62-2, Q-62-4, Q-62-5, Q-62-7, Q-62-8, Q-62-9: in `multiplayer_menu.md`,
`services.md`, `option_panel.md`, `slot.md`, `panels.md`,
`tournament_menu.md` (listed in the group report).

## 12. Checks

- [x] 18 functions read in full, each once in §5.
- [x] Stops and wraps: none (§2 header); P-1 explained.
- [x] O4: text -1 sentinel kept in the handlers' type (one representation
  for all handlers); O2: `MenuEvent`, states.
- [x] O14: `SLOT_ROWS` rows; no values in the plan.
- [x] No duplicate type: `ActorId`, `AnimationIndex`, `MarkerId`,
  `OptionEvent`, `OptionMenuAt` used from their owners (live code grep:
  `actors/framework`, `subsystems/ui/option_menu.rs`).
- [x] Declarations compiled.
- Not checked: the exact ids of the kinds against `ge/markersDll`'s table
  (taken from the spawn requests and the descriptors; the registry unit
  checks them). C4's use of `set_slot_shown` is settled in U3 C-L7.

## Group report

**Done.** Ten unit plans in `claude-workspace/wave6/plans/6-2/`, 194
functions (18 + 15 + 8 + 15 + 26 + 33 + 30 + 34 + 9 + 6), none deferred
or dropped; merged: two empty hooks into 4a's empty hook (U5
`func_808027D4`, U10 `func_808079C8`); split: block G into U7, U8, U9.
Declarations: `workers/p6/g6_2/src/game_select/` (+ `forwarding.rs`, the
6-W form (a) sketch), `cargo check` clean.

**What 6-W asked, as planned.**
1. The seven `GameSelectWorld` targets are public free functions in the
   trait's form, re-exported at `session::game_select`: `info_panel(world,
   controller: ActorIndex) -> Option<MarkerId>`, `play_fanfare(world)`,
   `format_text(world, text: i16, numbers: &[i32]) -> Vec<u8>`,
   `join_texts(world, texts: &[(i16, i16)]) -> Vec<u8>`,
   `set_panel_strings(world, panel: Option<MarkerId>, strings: i32)`,
   `set_panel_text(world, panel, text: i32)`, `set_panel_string(world,
   panel, text: &[u8])`. `forwarding.rs` compiles the generated rows.
   The C does not say otherwise: `format_text`'s strings asset is the same
   constant at all four calls of the game select too; `set_panel_strings`'
   third argument is never read.
2. `game_select_kinds<W: GameSelectBounds>() -> Vec<(ActorId,
   KindEntry<W>)>` with seven rows (ids above).

**For the coordinator and later groups (6-3, 6-W).**
- 6-W: one more state trait to forward, `GameSelectState` (T14
  `GameSelect` lives in `session::game_select`; the session's field is
  6-W's choice); the bundle `GameSelectBounds` names
  `FrontEndWorld`, `MinigameBounds` and 4d's L3/L4 bounds.
- New messages (N-2) and states (N-3) are 6-2's; nobody else sends them
  except the board's `BOARD_DONE` (5c-6).
- The game select spawns the board (0x4B6) and 4d L4's screen adjust
  (0x1E8) by deferred spawn; both keep their owners.
- 5c-6 must expose `start_next_round` (`func_800AA1A0`) as a timed-call
  target (Q-62-4): 5c-6's plan says it has no caller.
- 6-1's names are used as planned: `select_file`/`clear_file` (C-S2/S3,
  [D] on 6-2's side), `replay_group_unlocked`, `story_replays_unlocked`,
  `replay_entry_unlocked`, `replay_group_size`, `first_replay_entry`,
  `replay_entry_kind` (U8 reads its values: Q-62-2 names them),
  `replay_entry_value`, `start_replay_entry`, `start_front_end_item`,
  `unlock_last_replay_group`, the statusDll setters and getters.
- 6-0 §5.9 demand answered: `subaddiefade_entrypoint_4` =
  `resume_fade_in`, `_8` = `set_alpha_clamped`, `subaddieskeleton_entrypoint_1`
  = `model_point(world, actor, point)` (live code; used by U2, U3).

**Open questions (9).** Q-62-1 one handler table (against 6-0);
Q-62-2 `GameKind` names (Q-61-6); Q-62-3 the caption buffer's home;
Q-62-4 `start_next_round` as a timed call (against 5c-6); Q-62-5 the
OPTION_EVENT argument's decoding (against 4d L4); Q-62-6 the 4-bit kind
field's generic name; Q-62-7 the marker fields the slot's pre-draw writes
(against 4a); Q-62-8 the preset tables' keys; Q-62-9 the file panel's
built lines as text blocks (against 4d L3). Each with options and a
recommendation in its unit.

**Usage.** One planner agent; numbers are the coordinator's to read from
the session.
