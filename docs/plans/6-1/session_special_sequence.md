# Plan: bt_game::session — the special sequence (from core2/1E831D0.c; decomp dd255b2)

The unit's module is `bt_game::session` (the mapping's target); its file
is the private `session/special_sequence.rs`. Shared questions and the
group report: `session.md`.

## 1. Summary

The special sequence (N5, 6-0 T5, `D_80127760`): the Jiggywiggy challenge
(kind 1, 5c-11) or an attract demo (kind 2, `session::attract`), played in
game mode 5. A starter stores the kind to come, the map and entrance and
asks for a warp of kind "special sequence"; the game update takes the
warp, makes the queued kind current, requests a snapshot of the game,
starts the recorded input, queues the commands that give the player a
full inventory, and enters game mode 5, which starts the kind (allocate
the off-screen picture, or start the demo). Each frame the kind is
updated and drawn; an end request (from the recorded input or the
challenge) is handled once; leaving mode 5 ends the kind and restores the
snapshot. Shape: functions over `Session::special` with up-calls into
transit (4b), `bt_render`'s screen, `bt_input`'s playback and the attract
leaf (through `FrontEndWorld`).

## 2. Contract (ids C-Q…)

"SQ" is `Session::special`. No stop points; no wraps (every row "none").

| C | Original → callers | r / w | Calls (in order) | Raw | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|
| C-Q1 | `func_800A98E0` → C-Q4 | r SQ.kind; w SQ.end_handled | [kind ATTRACT_DEMO] `next_attract_demo` (F3: the next demo starts) | – | – | – |
| C-Q2 | `func_800A9924(map, entrance)` → `game::update_game` (warp kind 3) | r/w SQ.kind, SQ.next_kind; r SQ.map, SQ.entrance; w Q (session) | `request_snapshot` (answer ignored), [kind 1 or 2] `DemoPlayback::start_demo(map, entrance)`, C-Q17, `InputState::update` | – | the two arguments are not read | the K&R arguments are dropped (§7) |
| C-Q3 | `func_800A9998` → `game::set_game_mode` (mode 5) | r SQ.kind; r/w SQ.follow_up | by kind: 1 → `OffscreenTarget::allocate`, 2 → `start_attract_demo` (F3); [follow-up] clear; `set_damage_blocked(1)` | – | – | – |
| C-Q4 | `func_800A9A14` → `game::update_game` (mode 5) | r SQ.kind, SQ.end_requested, SQ.end_handled | (frame count read: dropped, result unused), `set_warp_lock(1)`; [end requested and not handled] C-Q1; by kind: 1 → `Screen::select_offscreen_target`, 2 → `update_attract_demo` (F3) | – | – | – |
| C-Q5 | `func_800A9AA4` → the frame draw `func_800A73F4` (deferred) | r SQ.kind | by kind: 1 → `Screen::begin_offscreen_frame(list)`, 2 → `draw_attract_demo` (F3, empty) | – | – | takes the frame's list (§6.9); `begin_offscreen_frame` runs for real under `allow` |
| C-Q6 | `func_800A9AF8` → `game::set_game_mode` (leaving 5) | r/w SQ.kind; r SQ.follow_up; w SQ.end_handled, SQ.end_requested | [kind 1] `Screen::free_offscreen_target`; [no follow-up] `advance_snapshot` (answer ignored), kind := NONE, `DemoPlayback::stop_demo`; clear handled, requested; `set_damage_blocked(0)` | – | – | the stores after the follow-up test keep the original's order (+0x03 before +0x02) |
| C-Q7 | `func_800A9B84` → 5c-11 (`su/jiggy`), `attract` | – | – | – | – | empty; `prepare_special_sequence` |
| C-Q8 | `func_800A9B8C(map, entrance)` → 5c-11, `attract` | w SQ.return_map, SQ.return_entrance | – | low halfwords stored | maps, entrances | – |
| C-Q9 | `func_800A9BA0(kind, map, entrance)` → 5c-11, `attract` | w SQ.next_kind, SQ.follow_up (if a kind is current), SQ.map, SQ.entrance; w GC.warp | `target_warp_with_reset(map, entrance)`, `set_warp_transition(1)`, `WarpRequest::set_kind(SPECIAL_SEQUENCE)` | kind stored as its byte | kinds 1, 2 | – |
| C-Q10 | `func_800A9BFC(kind, map, entrance)` → none | – | C-Q7, `current_map`, `map_entrance`, C-Q8, C-Q9 | – | – | kept (§6.8) |
| C-Q11 | `func_800A9C50` → 5c-11, `attract` | r SQ.return_map, SQ.return_entrance; r GC.warp | [no warp pending] `target_warp_with_reset(return)`, `set_warp_transition(1)`, `set_kind(PLAY)` | – | – | `return_from_special_sequence` |
| C-Q12 | `func_800A9C98` → many (F2) | r SQ.kind | – | – | – | merged with C-Q13 |
| C-Q13 | `func_800A9CAC` → `bt_input` (controller, playback) | r SQ.kind | – | – | – | merged into C-Q12 (doc alias); `DemoSession::sequence_active` forwards |
| C-Q14 | `func_800A9CD0` → 4a, content | r SQ.kind | – | the byte | – | committed `special_sequence() -> u8` |
| C-Q15 | `func_800A9CDC` → content (`1E78BF0`), `bt_input` | r/w SQ.end_requested | [not requested] set | – | – | K&R `int` without return: unit; `end_special_sequence`, `DemoSession::recorded_input_ended` |
| C-Q16 | `func_800A9D00` → the defragmentation (dropped) | – | – | – | – | dropped (§5) |
| C-Q17 | `func_800A9D08` → C-Q2 | w Q | `new_command_queue`, `queue_play_mode(0)`, `queue_all_abilities`, `queue_full_item_count` per item of the ROM row, `queue_flag` per flag of the ROM row | – | – | the two ROM tables (T-Q2) |

**Exceptions.** O6, O9: none. O7: C-Q6's two clears and C-Q17's queue
order (items before flags, each in the table's order). [D]: C-Q2's unused
K&R arguments; C-Q15's missing return.

## 3. State

| Original | Rust | Rule |
|---|---|---|
| `D_80127760` +0x00, +0x01 | `kind`, `next_kind: SequenceKind` | O2 (T6) |
| +0x02 | `end_requested: u8` (6-0) | O1 form, see Q-61-5 |
| +0x03 | `end_handled: bool` (was `unknown_03`) | O1: writers store 1 (C-Q1) and 0 (C-Q6); one reader tests it |
| +0x04 | `follow_up: bool` (was `unknown_04`) | O1: writers store 1 (C-Q9) and 0 (C-Q3); one reader tests it |
| +0x06, +0x08 | `map: MapId`, `entrance: i16` | 6-0 |
| +0x0A, +0x0C | `return_map: MapId`, `return_entrance: i16` | 6-0 |
| `D_8011A470` (7 item bytes, the count a code literal), `D_8011A478`..`D_8011A47C` (flag halfwords, the range the loop reads) | `SessionData::special_sequence: SpecialSequenceData` | K6, P2-07 |

## 4. Types

```rust
/// T5 [fixed, 6-0], with +0x03 and +0x04 named (L1).
pub struct SpecialSequence {
    pub kind: SequenceKind,
    pub next_kind: SequenceKind,
    pub end_requested: u8,
    /// The end request was handled (the demo's end was announced).
    pub end_handled: bool,
    /// A new sequence was started while one ran: the end of the running
    /// one skips the restore (C-Q6), the start of the new one clears it.
    pub follow_up: bool,
    pub map: MapId,
    pub entrance: i16,
    pub return_map: MapId,
    pub return_entrance: i16,
}

/// T-Q2 [fixed: ROM rows, K6]. The inventory a special sequence starts
/// with: the items set to their full count and the flags set.
pub struct SpecialSequenceData {
    pub full_items: Vec<ItemId>,
    pub flags: Vec<GameFlag>,
}
```

`SpecialSequenceData` is a field of `SessionData` (T12), filled by
`bt_game`'s loader from the two ROM ranges (P2-07: the decomp's symbols
are aliases; the item row's length is the loop's count).

## 5. Functions

| F | Original(s) | Rust item | Kind | C | |
|---|---|---|---|---|---|
| F-Q1 | `func_800A98E0` | `special_sequence::handle_end_request` (private) | ported | C-Q1 | preferred |
| F-Q2 | `func_800A9924` | `special_sequence::begin_warp` | ported | C-Q2 | fixed |
| F-Q3 | `func_800A9998` | `special_sequence::start` | ported | C-Q3 | fixed |
| F-Q4 | `func_800A9A14` | `special_sequence::update` | ported | C-Q4 | fixed |
| F-Q5 | `func_800A9AA4` | `special_sequence::draw` | ported (its caller deferred) | C-Q5 | fixed |
| F-Q6 | `func_800A9AF8` | `special_sequence::end` | ported | C-Q6 | fixed |
| F-Q7 | `func_800A9B84` | `prepare_special_sequence` | ported (F2), empty | C-Q7 | fixed |
| F-Q8 | `func_800A9B8C` | `set_special_sequence_return` | ported (F2) | C-Q8 | fixed |
| F-Q9 | `func_800A9BA0` | `start_special_sequence` | ported (F2) | C-Q9 | fixed |
| F-Q10 | `func_800A9BFC` | `start_special_sequence_from_here` | ported, no caller | C-Q10 | fixed |
| F-Q11 | `func_800A9C50` | `return_from_special_sequence` | ported (F2) | C-Q11 | fixed |
| F-Q12 | `func_800A9C98`, `func_800A9CAC` | `in_special_sequence` (aliases both) | merged (§6.7) | C-Q12, C-Q13 | fixed |
| F-Q14 | `func_800A9CD0` | `special_sequence_kind` → F2 `special_sequence() -> u8` | ported | C-Q14 | fixed |
| F-Q15 | `func_800A9CDC` | `end_special_sequence` | ported (F2) | C-Q15 | fixed |
| F-Q16 | `func_800A9D00` | – | dropped: empty, its only callers are the defragmentation (D-20) | C-Q16 | fixed |
| F-Q17 | `func_800A9D08` | `special_sequence::queue_restore_commands` (private) | ported | C-Q17 | preferred |

17 functions: 15 items, 1 merged (two into one), 1 dropped, 0 split, 0
deferred.

```rust
pub fn begin_warp<W: SpecialSequenceWorld>(world: &mut W);
pub fn start<W: SpecialSequenceWorld>(world: &mut W);
pub fn update<W: SpecialSequenceWorld>(world: &mut W);
pub fn draw<W: SpecialSequenceWorld>(world: &mut W, list: &mut DisplayList);
pub fn end<W: SpecialSequenceWorld>(world: &mut W);
pub fn prepare_special_sequence<W>(world: &mut W);
pub fn set_special_sequence_return<W: SessionState>(world: &mut W, map: MapId, entrance: i32);
pub fn start_special_sequence<W: SpecialSequenceWorld>(world: &mut W, kind: SequenceKind, map: MapId, entrance: i32);
pub fn start_special_sequence_from_here<W: SpecialSequenceWorld>(world: &mut W, kind: SequenceKind, map: MapId, entrance: i32);
pub fn return_from_special_sequence<W: SpecialSequenceWorld>(world: &mut W);
pub fn in_special_sequence<W: SessionState>(world: &W) -> bool;
pub fn special_sequence_kind<W: SessionState>(world: &W) -> u8;
pub fn end_special_sequence<W: SessionState>(world: &mut W);
```

**`SpecialSequenceWorld`** (bundle) = `SessionState + FrontEndWorld`
(the attract leaf's four demo methods) `+ PlatformWorld` (through the
queue's reseed: not used here) `+` 4b transit (`target_warp_with_reset`,
`set_warp_transition`, `WarpRequest::set_kind`, `is_pending`,
`set_warp_lock`, `current_map`, `map_entrance`) `+` `bt_render`'s screen
(`OffscreenTarget::allocate`, `select_offscreen_target`,
`begin_offscreen_frame`, `free_offscreen_target`) `+ bt_input`
(`DemoPlayback::start_demo`, `stop_demo`, `InputState::update`) `+` 4c
`set_damage_blocked`.

**FrontEndWorld additions (R-up):** `start_attract_demo`
(`_gsattract_entrypoint_0`), `update_attract_demo` (`_1`),
`draw_attract_demo` (`_2`), `next_attract_demo` (`_3`); see `attract.md`.

`entrance: i32` and `kind: SequenceKind` are 6-0 F2's types; the stores
keep the low halfword and byte [O2].

## 6. The cut

One file, `session/special_sequence.rs` [preferred]: the starters and the
return (called from outside), the warp step, start/update/draw/end
(called by `game`), the getters. The kind switches are `match` on the two
named kinds with a last arm that does nothing (O2).

## 7. Idioms

- C-Q2's K&R parameters (`s16`, `u8`) are never read: the function uses
  the sequence's own map and entrance. The port's `begin_warp` has no
  parameters; `game::update_game` does not pass the warp's map.
- C-Q4's read of the frame counter has no effect (result unused,
  `FrameCounter::frames` is a pure getter): not ported.
- C-Q12: `func_800A9C98` and `func_800A9CAC` compute the same answer
  (kind nonzero); one function with both aliases; the `bt_input` hook
  `DemoSession::sequence_active` forwards to it (6-0 F7).
- C-Q17: two loops over the ROM rows, items first, in row order.

## 8. Names

| Original | Name |
|---|---|
| `D_80127760` | `SpecialSequence` (6-0); +0x03 `end_handled`, +0x04 `follow_up` |
| `D_8011A470`, `D_8011A478` | `SpecialSequenceData::full_items`, `::flags` |
| `func_800A98E0`, `A9924`, `A9998`, `A9A14`, `A9AA4`, `A9AF8` | `handle_end_request`, `begin_warp`, `start`, `update`, `draw`, `end` |
| `func_800A9BFC` | `start_special_sequence_from_here` |
| `func_800A9D08` | `queue_restore_commands` |
| the F2 methods | 6-0's names |

## 9. For the specification and the adapter

- **Layout:** SQ ↔ `D_80127760` (bytes +0..+4, halfwords +6..+0xC); the
  two ROM rows are read by the adapter from the ROM.
- **Raw values:** kind and next kind 0..3 (3 is outside both arms);
  end_requested 0, 1, 2 (O1 form: a 2 is not written by any writer, but
  the test is "nonzero"); end_handled, follow_up 0 and 1 (O1).
- **Stubs:** every callee at its address; `is_pending` bool (C-Q11);
  `request_snapshot`/`advance_snapshot` answers ignored (still stubbed
  in order); `current_map`, `map_entrance` (C-Q10).
- **C-Q5:** a case needs a frame list and a bound pane (`begin_offscreen_
  frame` panics without one): the case sets up the screen as
  `bt_render`'s own offscreen tests do. If the harness cannot give a case
  a frame's list (it is the deferred draw's), C-Q5 is a unit test until
  the `bt_render::gfx` follow-up.

## 10. Considered and rejected

- `end_requested: bool`: 6-0 fixed the field's type (`u8`); Q-61-5.
- Keeping `func_800A9CAC` as a second function: it computes the same
  (§6.7).
- Porting `func_800A9D00` as an empty entry: nothing calls it in the port.
- `begin_warp(map, entrance)` with the unused parameters: a parameter
  that is never read misleads the reader (R-4.x needless work).

## 11. Open questions

- **Q-61-5 (against 6-0 T5: `end_requested`).** Its writers store 1 and
  0 only, its reader tests it: O1 allows `bool`, as this plan gives the
  two neighbouring bytes. Options: (a) `bool`; (b) `u8` as 6-0 fixed.
  Recommendation: (a), one form for the three flags. Meanwhile (b).
  **Answered (2026-12-19):** (a), `bool`.

## 12. Checks

- [x] 17 functions read, each once in §5.
- [x] Stops/wraps none (said in §2).
- [x] No threshold.
- [x] The two ROM tables named with their type (O14: rows, not pointers).
- [x] O1/O2 cited for every byte.
- [x] No `&mut` output (the list is the §6.9 form).
- [x] No duplicate type (`ItemId` 5a-5, `GameFlag` 4b, `DisplayList`
  `bt_render`).
- [x] No values, bodies or quoted C.
- [x] Declarations compiled (group report).
- Not checked: whether the harness can serve a case a frame's list with a
  bound pane (C-Q5).
