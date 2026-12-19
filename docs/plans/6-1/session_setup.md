# Plan: bt_game::session — game set-up, saved set-up, command queue (from core2/1EAD060.c; decomp dd255b2)

The unit's module is `bt_game::session` (the mapping's target); its file
is the private `session/setup.rs`, its public items are re-exported by
`session`. The group's progress note, shared questions and group report
are in `session.md`.

## 1. Summary

The game's set-up record `GameSetup` (6-0 T8, `D_8012B3F0`): the save file
the game plays and the one to load at the next start, the play mode (N4),
the start transformation, the replay entry and its option, and a saved
copy of all of these with a snapshot of the game data (taken when a
special sequence begins, restored at the next game start). Beside it the
command queue (T9, `D_8012B3FC`): commands that the replay menu and the
special sequence queue and that the next game start runs in order. Shape:
plain functions over `Session::setup` and `Session::commands`; the queue
is a `Vec` of `SessionCommand` (D-20); the snapshot is an owned
`SlotImage` (4d's type) instead of a heap handle.

## 2. Contract (ids C-S…)

"GS" is `Session::setup` (`D_8012B3F0`), "Q" `Session::commands`. No
function of the unit has a stop point or a wrap; columns "Stops" and
"Wraps" are "none" for every row and left out below.

| C | Original → callers | r / w | Calls (in order) | Raw | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|
| C-S1 | `func_800D3770` → C-S6 | r level (4b `current_level`), GS.file | – | – | – | the level range is code literals (one level excluded) |
| C-S2 | `func_800D37C0(file)` → 6-2 game select (K&R call without argument: 6-2's [D]) | w GS.pending_file, GS.file (same value) | – | the byte stored | a file | – |
| C-S3 | `func_800D37D4` → 6-2, `replay` | w GS.file, GS.pending_file := none | – | – | – | K&R `int` without return: unit |
| C-S4 | `func_800D37F0` → none | r GS.file | – | the signed byte | – | kept (§6.8) |
| C-S5 | `func_800D37FC` → `game_init::init_game` (with fix-ups) | r/w GS (snapshot state, file, start transformation, play mode, saved file, snapshot); w GS.pending_file; Q | [snapshot state RESTORE] `apply_image(snapshot)`, (free: drop), restore the three saved fields, state := NONE, saved file := none, snapshot := none; [pending file] `load_file(pending)`, pending := none; C-S20 | – | – | store order as the original (O7); `load_file`'s `Result` is ignored as the original ignores the answer |
| C-S6 | `func_800D389C` → 4d L4 pause menu, 4d L7 `gcsectionDll` (`flush_saved_game`) | r GS.file; r/w GS (snapshot state, snapshot, saved fields, file) | [C-S1] `save_file(file)`; [state REQUESTED] snapshot := `build_image` into a new image, saved file / start transformation / play mode := current, file := none, state := TAKEN | – | – | the save's `Result` ignored |
| C-S7 | `func_800D3934` → 4a `auto_spawn`, 6-3 | r GS.play_mode | – | – | – | `in_bottles_revenge` |
| C-S8 | `func_800D3948` → many (`in_multiplayer`) | r GS.play_mode | – | – | – | – |
| C-S9 | `func_800D395C` → many (`in_replay_mode`) | r GS.play_mode | – | – | – | – |
| C-S10 | `func_800D3970` → `game::start_game`, `replay` | w GS | C-S3, C-S15 (start transformation from the C's literal), C-S24 (entry 0), C-S26 (option from the C's literal) | – | – | K&R `int` without return: unit |
| C-S11 | `func_800D39A8` → `special_sequence`, `replay` | w Q | – | – | – | a new empty queue (the old one's records are dropped; the original leaks the vector) |
| C-S12 | `func_800D39D0(mode)` → run by C-S21 only | w GS.play_mode | – | the low byte | play modes | K&R `int` without return: unit |
| C-S13 | `func_800D39DC(mode)` → `special_sequence`, `replay` | w Q | [mode ≥ 0] C-S19(SetPlayMode) | – | −1 (none) and the play modes | `s32` without return: unit |
| C-S14 | — (numbering gap kept for the TU order) | | | | | |
| C-S15 | `func_800D3A14(t)` → `attract`, `replay`, C-S10 | w GS.start_transformation | – | the low byte | transformations | F3 `set_start_transformation` |
| C-S16 | `func_800D3A20(flag)` → `special_sequence`, `replay` | w Q | C-S19(SetFlag) | – | flags | – |
| C-S17 | `func_800D3A54(ability, learned)` → `replay` | w Q | C-S19(SetAbility) | – | ability; learned 0 or 1 | – |
| C-S18 | `func_800D3A88` → `special_sequence`, `replay` | w Q | C-S19(LearnAllAbilities) | – | – | `int` without return: unit |
| C-S18a | `func_800D3ABC(item, count)` → none | w Q | C-S19(SetItemCount) | – | – | kept (§6.8) |
| C-S18b | `func_800D3AF0(item)` → `special_sequence`, `replay` | w Q | C-S19(SetItemCount, the full count of the C's literal) | – | items | `int` without return: unit |
| C-S18c | `func_800D3B24` → `replay` | w Q | `real_time_count` (F6), C-S19(ReseedRandom) | – | – | the count is B-4's input (Q-6-15) |
| C-S18d | `func_800D3B60` → 4c handover (`session_start_transformation`) | r GS.start_transformation | – | the byte | – | – |
| C-S19 | `func_800D3B6C(argc, fn, a, b, c)` → the queue functions | w Q (one record appended) | – | – | the six queued functions | merged into the queue functions (§5) |
| C-S20 | `func_800D3BC8(record)` → C-S21 | – | the record's function | – | argc 0..3 | dispatch by variant (T9) |
| C-S21 | `func_800D3C70` → C-S5 | r/w Q | each record in order: `grant_all_abilities`, `set_play_mode`, `set_progress_flag`, `set_ability_learned`, `set_item_count(item, count, false)`, `Rng::set_primary_seed`; then the queue is empty | – | – | the queue is taken before the run (no command queues one) |
| C-S22 | `func_800D3CF8(entry)` → `replay` | w GS.replay_entry | – | the low byte | entries | K&R `int` without return: unit |
| C-S23 | `func_800D3D04` → `replay`, content (`ch/quiz`) | r GS.replay_entry | – | the byte widened | – | `current_replay_entry` |
| C-S24 | `func_800D3D10(option)` → `replay` | w GS.replay_option | – | the low byte | 0, 1 | – |
| C-S25 | `func_800D3D1C` → `replay` | r GS.replay_option | – | the byte | – | – |
| C-S26 | `func_800D3D28` → `special_sequence` (answer ignored) | r/w GS.snapshot_state | – | – | – | false when a snapshot is already requested or held |
| C-S27 | `func_800D3D58` → `special_sequence` (answer ignored) | r/w GS.snapshot_state | – | – | – | REQUESTED → NONE, TAKEN → RESTORE, true; else false |
| C-S28 | `func_800D3DA4` → content (`ch/scorepoints`, 5c-6 popup) | – | `controller_of(PlayerSlot(player))` | – | players | [D] K&R: passes its own argument on in the register and answers the callee's result (PORTING_GUIDE §6.5); `player_controller` |

C-S14 is not a function; the 31 functions are C-S1 to C-S13, C-S15 to
C-S28 with C-S18a–d (count: 13 + 4 + 10 + 4 = 31).

**Exceptions.** O6: none. O7 (C-S5, C-S6): the restore and the snapshot
keep the original's store order; the image is built before the fields
are saved. O9: none. [D]: C-S28 (register pass-through), C-S2's
argumentless call by the game select (6-2's).

## 3. State (ids T…)

| Original | Rust | Rule |
|---|---|---|
| `D_8012B3F0` +0x00 | `GameSetup::pending_file: Option<SaveFile>` | O4 (−1 none) |
| +0x01 | `file: Option<SaveFile>` | O4 |
| +0x02 (`D_8012B3F2`) | `play_mode: PlayMode` | O2 (T7) |
| +0x03 | `start_transformation: TransformationId` | 4c's type |
| +0x04 | `replay_entry: u8` | O2 (the byte; `ReplayEntry` at the getter) |
| +0x05 | `replay_option: u8` | O2 |
| +0x06 (`s16` heap handle) | `snapshot: Option<Box<SlotImage>>` (T-S5) | D-20, O4 (0 none) |
| +0x08 | `saved_file: Option<SaveFile>` | O4 |
| +0x09 | `snapshot_state: SnapshotState` (T-S6) | O2 |
| +0x0A | `saved_play_mode: PlayMode` | O2 |
| +0x0B | `saved_start_transformation: TransformationId` | – |
| `D_8012B3FC` (`s16` vector handle) | `Session::commands: Vec<SessionCommand>` | D-20; handle 0 and an empty vector are the same state (T-S7) |

## 4. Types

```rust
/// T-S6 [fixed: newtype, O2; names preferred]. The snapshot's state.
pub struct SnapshotState(pub u8);
impl SnapshotState {
    pub const NONE: Self = Self(0);
    pub const REQUESTED: Self = Self(1);
    pub const TAKEN: Self = Self(2);
    /// The next game start restores it.
    pub const RESTORE: Self = Self(3);
}

/// T8 [fixed, 6-0; the names of +0x06 and +0x09 are this unit's].
pub struct GameSetup {
    pub pending_file: Option<SaveFile>,
    pub file: Option<SaveFile>,
    pub play_mode: PlayMode,
    pub start_transformation: TransformationId,
    pub replay_entry: u8,
    pub replay_option: u8,
    /// T-S5: the game data copied when a special sequence began
    /// (was `unknown_06`, the heap handle of a 0x1C0-byte block).
    pub snapshot: Option<Box<SlotImage>>,
    pub saved_file: Option<SaveFile>,
    /// was `save_state` in 6-0 (preferred name changed with its type).
    pub snapshot_state: SnapshotState,
    pub saved_play_mode: PlayMode,
    pub saved_start_transformation: TransformationId,
}

/// T9 [fixed, 6-0: one variant per queued function; the argument types
/// are this unit's, preferred].
pub enum SessionCommand {
    SetPlayMode(PlayMode),                       // func_800D39D0
    SetFlag(GameFlag),                           // func_800DA544
    SetAbility { ability: AbilityId, learned: bool }, // func_800C70B0
    LearnAllAbilities,                           // func_800C7010
    SetItemCount { item: ItemId, count: i32 },   // func_800D1864 (show: false)
    ReseedRandom(u32),                           // func_800DC324
}
```

- **T-S5 [fixed].** `SlotImage` is 4d's `progress::save_store::SlotImage`
  (live). The box keeps `GameSetup` small; `None` is the handle 0.
- **T-S7 [fixed].** The queue stays 6-0's `Vec` (not `Option<Vec>`):
  pushing without a queue never happens in the original (every queuer
  creates one first), and running "no queue" and an empty queue are
  both no-ops. The adapter maps handle 0 to an empty `Vec` and compares
  records by contents (6-0 §9).
- **T-S8 [preferred].** `SetAbility::learned: bool` (6-0 had `on`): both
  queuers pass the literals 0 and 1; the run passes it on as the raw
  `i32` that `set_ability_learned` takes. `SetPlayMode` holds the
  truncated byte: the queue stores the `s32`, the run stores its low
  byte, and the only queuers pass play modes or −1 (filtered).

## 5. Functions

| F | Original(s) | Rust item | Kind | C |
|---|---|---|---|---|
| F-S1 | `func_800D3770` | `setup::saves_in_current_level` (private) | ported | C-S1 |
| F-S2 | `func_800D37C0` | `select_file` | ported (F3) | C-S2 |
| F-S3 | `func_800D37D4` | `clear_file` | ported (F3) | C-S3 |
| F-S4 | `func_800D37F0` | `selected_file` | ported, no caller | C-S4 |
| F-S5 | `func_800D37FC` | `apply_saved_setup` | ported (F3, R-up) | C-S5 |
| F-S6 | `func_800D389C` | `flush_saved_game` | ported (F2) | C-S6 |
| F-S7 | `func_800D3934` | `in_bottles_revenge` | ported (F2, renamed) | C-S7 |
| F-S8 | `func_800D3948` | `in_multiplayer` | ported (F2) | C-S8 |
| F-S9 | `func_800D395C` | `in_replay_mode` | ported (F2) | C-S9 |
| F-S10 | `func_800D3970` | `reset_setup` | ported (F3, R-up) | C-S10 |
| F-S11 | `func_800D39A8` | `new_command_queue` | ported (F3, R-up) | C-S11 |
| F-S12 | `func_800D39D0` | `set_play_mode` | ported (run by the queue) | C-S12 |
| F-S13 | `func_800D39DC` | `queue_play_mode` | ported (F3, R-up) | C-S13 |
| F-S15 | `func_800D3A14` | `set_start_transformation` | ported (F3) | C-S15 |
| F-S16 | `func_800D3A20` | `queue_flag` | ported (F3, R-up) | C-S16 |
| F-S17 | `func_800D3A54` | `queue_ability` | ported (F3, R-up) | C-S17 |
| F-S18 | `func_800D3A88` | `queue_all_abilities` | ported (F3, R-up) | C-S18 |
| F-S18a | `func_800D3ABC` | `queue_item_count` | ported, no caller | C-S18a |
| F-S18b | `func_800D3AF0` | `queue_full_item_count` | ported (F3, R-up) | C-S18b |
| F-S18c | `func_800D3B24` | `queue_reseed` | ported (F3, R-up) | C-S18c |
| F-S18d | `func_800D3B60` | `session_start_transformation` | ported (F2) | C-S18d |
| F-S19 | `func_800D3B6C` | – | merged: each queue function pushes its variant (`Vec::push`) | C-S19 |
| F-S20 | `func_800D3BC8` | `run_command` (private) | ported, over the variant | C-S20 |
| F-S21 | `func_800D3C70` | `run_commands` | ported | C-S21 |
| F-S22 | `func_800D3CF8` | `set_replay_entry` | ported (F3, R-up) | C-S22 |
| F-S23 | `func_800D3D04` | `current_replay_entry` | ported (F2) | C-S23 |
| F-S24 | `func_800D3D10` | `set_replay_option` | ported (F3, R-up) | C-S24 |
| F-S25 | `func_800D3D1C` | `replay_option` | ported (F3, R-up) | C-S25 |
| F-S26 | `func_800D3D28` | `request_snapshot` | ported | C-S26 |
| F-S27 | `func_800D3D58` | `advance_snapshot` | ported | C-S27 |
| F-S28 | `func_800D3DA4` | `player_controller` | ported (F2) | C-S28 |

31 functions: 29 planned as items, 1 merged (F-S19), 0 split, 0 deferred,
0 dropped. All fixed except the private names (preferred).

```rust
pub fn select_file<W: SessionState>(world: &mut W, file: SaveFile);
pub fn clear_file<W: SessionState>(world: &mut W);
pub fn selected_file<W: SessionState>(world: &W) -> Option<SaveFile>;
pub fn apply_saved_setup<W: SetupWorld>(world: &mut W);
pub fn flush_saved_game<W: SetupWorld>(world: &mut W);
pub fn in_bottles_revenge<W: SessionState>(world: &W) -> bool;
pub fn in_multiplayer<W: SessionState>(world: &W) -> bool;
pub fn in_replay_mode<W: SessionState>(world: &W) -> bool;
pub fn reset_setup<W: SessionState>(world: &mut W);
pub fn new_command_queue<W: SessionState>(world: &mut W);
pub fn set_play_mode<W: SessionState>(world: &mut W, mode: PlayMode);
/// Queues `SetPlayMode` unless `mode` is negative (the callers' "none").
pub fn queue_play_mode<W: SessionState>(world: &mut W, mode: i32);
pub fn set_start_transformation<W: SessionState>(world: &mut W, transformation: TransformationId);
pub fn queue_flag<W: SessionState>(world: &mut W, flag: GameFlag);
pub fn queue_ability<W: SessionState>(world: &mut W, ability: AbilityId, learned: bool);
pub fn queue_all_abilities<W: SessionState>(world: &mut W);
pub fn queue_item_count<W: SessionState>(world: &mut W, item: ItemId, count: i32);
pub fn queue_full_item_count<W: SessionState>(world: &mut W, item: ItemId);
pub fn queue_reseed<W: SessionState + PlatformWorld>(world: &mut W);
pub fn session_start_transformation<W: SessionState>(world: &W) -> TransformationId;
pub fn run_commands<W: SetupWorld>(world: &mut W);
pub fn set_replay_entry<W: SessionState>(world: &mut W, entry: ReplayEntry);
pub fn current_replay_entry<W: SessionState>(world: &W) -> ReplayEntry;
pub fn set_replay_option<W: SessionState>(world: &mut W, option: i32);
pub fn replay_option<W: SessionState>(world: &W) -> u8;
pub fn request_snapshot<W: SessionState>(world: &mut W) -> bool;
pub fn advance_snapshot<W: SessionState>(world: &mut W) -> bool;
pub fn player_controller<W: PlayerInputWorld>(world: &mut W, player: i32) -> i32;
```

**`SetupWorld`** (bundle) = `SessionState + ManagerWorld` (current level)
`+` 4d's `SaveWorld` (`save_file`, `load_file`) `+ ProgressState +
SaveProviders` (`build_image`, `apply_image`) `+` the queue's callees:
progress (`set_progress_flag`, `set_ability_learned`,
`grant_all_abilities`), collectibles (`set_item_count`), `Rng`
(`set_primary_seed`).

**FrontEndWorld additions (R-up, fixed names):** `apply_saved_setup`
(called by `game_init`, a leaf), `reset_setup`, `new_command_queue`,
`queue_play_mode`, `queue_flag`, `queue_ability`, `queue_all_abilities`,
`queue_full_item_count`, `queue_reseed`, `set_replay_entry`,
`set_replay_option`, `replay_option` (called by `replay`); `select_file`,
`clear_file`, `set_start_transformation` are 6-0's. Callers inside
`bt_game::session` itself (the root's files) call the functions directly.

## 6. The cut

One file `session/setup.rs` [preferred], three groups in it: the set-up
record (file, play mode, transformation, replay entry and option), the
snapshot (request, advance, flush, restore), the queue (queue functions,
run). The interpreter of C-S20 is a `match` on `SessionCommand`; the
argument count disappears with the record (§5.4 of the brief: one place
decodes). No function is long; no repeated block (the queue functions
are one `push` each).

## 7. Idioms

- C-S21: take the queue (`std::mem::take`), run the commands in order.
  The order is the queue's (appends in call order).
- C-S13: the test is `mode >= 0` on the `i32`, before the narrowing to
  `PlayMode` (the low byte).
- C-S5: the restore's three field copies and the clears are in the C's
  order; `apply_image` reads the snapshot before it is dropped.
- C-S28: the original has no parameter and no return; the port takes the
  player and returns the callee's answer (category [D]).

## 8. Names

| Original | Name |
|---|---|
| `D_8012B3F0` | `GameSetup` (6-0); +0x06 `snapshot`, +0x09 `snapshot_state` |
| `D_8012B3FC` | `Session::commands` (6-0) |
| `func_800D3770` | `saves_in_current_level` |
| `func_800D37FC` | `apply_saved_setup` |
| `func_800D3D28`, `func_800D3D58` | `request_snapshot`, `advance_snapshot` |
| the queue functions | `queue_*` (§5); `func_800D3B6C` merged |
| `func_800D3BC8`, `func_800D3C70` | `run_command`, `run_commands` |
| the rest | as §5 |

Vocabulary: file (N12), play mode (N4), snapshot (the saved game data and
set-up), command, command queue (N11).

## 9. For the specification and the adapter

- **Layout:** GS ↔ `D_8012B3F0` byte for byte as §3; the snapshot ↔ the
  block behind the handle at +0x06 (served heap, I11; the handle 0 is
  `None`); Q ↔ the vector behind `D_8012B3FC`, records mapped to variants
  by their function address (6-0 §9), arguments by the record's words.
- **Raw values:** file bytes −1, 0..3 and one more (out of range; O4);
  play mode 0..4; snapshot state 0..4; replay entry and option bytes
  0..255 (the getter widens without sign).
- **Specials:** C-S1's level range: the two ends, one past each end, the
  excluded level, and file none vs set. C-S13: −1, 0 and the largest play
  mode. C-S26/27: each state value.
- **Stubs:** `save_file`, `load_file` (answers ignored), `build_image`
  (out-param: the image bytes, I16), `apply_image`, `real_time_count`,
  `controller_of`, and the six queued callees for C-S21 (order is the
  queue's).
- **Unit tests only:** `selected_file`, `queue_item_count` (no callers).

## 10. Considered and rejected

- `commands: Option<Vec<…>>` [O4]: the two absent states are not
  distinguished by any reader (T-S7).
- `replay_entry: ReplayEntry` in the record: the store truncates to a
  byte; storing the `i32` would hide the truncation.
- Keeping the argument count in the record: the variant decides it.
- A `SetFlag` variant for "clear": no caller queues one.
- The snapshot as `Vec<u8>`: 4d fixed `SlotImage` as the image's type.

## 11. Open questions

- **Q-61-3 (`replay_option` type).** The option is set from the replay
  menu's second argument (`start_replay_entry(entry, mode: i32)`, 6-0 F2)
  and read as a byte that one caller tests against zero. Options: (a)
  `u8` raw (O2); (b) `bool` [O1: only 0 and 1 are stored by the callers
  found]. Recommendation: (a), because the setter's argument comes from
  content callers through `SessionWorld` with an `i32`. Meanwhile (a).
  **Answered (2026-12-19):** (a), raw `u8`.
- **Q-61-4 (against 6-0 T8: names).** This plan renames `save_state` to
  `snapshot_state` and names +0x06 `snapshot` (preferred names in 6-0).
  Recommendation: accept. Meanwhile the new names.
  **Answered (2026-12-19):** accepted: `snapshot_state`, the field `snapshot`.

## 12. Checks

- [x] All 31 functions read and listed once (C-S14 is a numbering gap).
- [x] Stops and wraps: none for every function (said above).
- [x] Bands: C-S1's range (§9).
- [x] O14: no table pointer.
- [x] O1/O2/O4 cited for every byte (§3).
- [x] No `&mut` output (the image is built into the owned box).
- [x] No duplicate type: `SaveFile`, `SlotImage`, `GameFlag` (4d, 4b
  live), `AbilityId`, `TransformationId`, `PlayerSlot` (4c live),
  `ItemId` (5a-5 scratch; its home `bt_game_core::collectibles`).
- [x] No long function, no repeated block beyond the one-line pushes.
- [x] No values, no bodies, no quoted C.
- [x] Declarations compiled (group report).
- Not checked: whether 5a-5's `set_item_count` keeps `show: bool` as
  its third parameter in the committed code (5a-5 is not committed).
