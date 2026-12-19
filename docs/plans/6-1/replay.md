# Plan: bt_game::session::replay (from overlays/gc/frontend.c; decomp dd255b2)

Shared questions and the group report: `session.md`.

## 1. Summary

The replay menu's back end (N6): four replay groups of entries (bosses,
minigames, cutscenes, multiplayer), each entry with a progress flag that
unlocks it, a destination (map and entrance) and a set-up script; and a
few front-end destinations beyond the groups (the replay menu itself, the
title, the new game's starts) that the game select and the session's own
exits use. Starting an entry queues the session's commands (play mode,
random seed, the script's abilities, items and flags, map overrides) and
asks for a warp; leaving, restarting and quitting go to the menu or the
title the same way. Shape: functions over `Session::setup`/`commands`
(through `FrontEndWorld`), the progress flags and transit; the groups,
entries, scripts and overrides are ROM tables (`SessionData::replay`);
the script is decoded in one place into named steps.

## 2. Contract (ids C-R…)

"D" is `SessionData::replay`. No stop points; no wraps (the flag index
is `base + entry − first` in `i32`, no overflow in the domain).

| C | Original → callers | r / w | Calls (in order) | Raw | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|
| C-R0 | ep0 → 6-2 | r D | `reset_setup`, then C-R9 for each entry of the last group, in entry order | – | – | – |
| C-R1 | ep1(group) → 6-2, C-R2 | r D.groups[group] | `progress_flag` for each flag of the group until one is set | – | groups 0..3 | answers at the first set flag |
| C-R2 | ep2 → 6-2 | – | C-R1 for groups 0, 1, 2, stopping at the first true | – | – | short-circuit as the original |
| C-R3 | ep3(entry) → 6-2, 4c code chamber, 4a `auto_spawn` | r D | F-R15 (group of entry), `progress_flag(base + entry − first)` | – | entries in a group | [D] the group lookup gets the entry (K&R call without argument) |
| C-R4 | ep4(group) → 6-2, C-R0 | r D.groups[group].count | – | byte | 0..3 | – |
| C-R5 | ep5(group) → 6-2, 5c-6, C-R0 | r D.groups[group].first | – | byte | 0..3 | – |
| C-R6 | ep6(entry) → 6-2 | r D (the entry's kind byte) | F-R15 | byte | entries in a group | [D] as C-R3 |
| C-R7 | ep7(entry, option) → 6-2, 5c-6 (sub game), C-R11 | r D; w setup (entry, option); w Q | F-R15; [group found] `set_replay_entry(entry)`, `set_replay_option(option)`, F-R18 (destination, script unless the cutscene group, keep update false, play mode REPLAY or MULTIPLAYER for the last group) | – | entries; option 0, 1 | [D] as C-R3; the play mode is chosen by the group's index (§7) |
| C-R8 | ep8(entry, option) → 6-2 (timed call) | – | F-R16(entry, option normalised to 0 or 1) | – | the destinations | K&R `s32` without return: unit |
| C-R9 | ep9(entry) → bosses, minigames, credits, ticker, code chamber (29 TUs), C-R0 | r D | F-R15, `set_progress_flag(base + entry − first)` | – | entries in a group | [D] as C-R3 |
| C-R10 | ep10 → many (`leave_replay_entry`), C-R12 | w setup.replay_entry | `set_replay_entry(0)`, F-R16(the replay menu's destination, −1) | – | – | `s32` without return: unit |
| C-R11 | ep11 → many (`restart_replay_entry`) | r setup.replay_entry | `current_replay_entry`, C-R7(it, 0) | – | – | unit |
| C-R12 | ep12 → 4d pause menu, `1E72180` (`return_to_replay_menu`) | – | `tournament::clear_selection`, `Tournament::reset`, C-R10 | – | – | unit |
| C-R13 | ep13 → 4d ticker, pause menu (`quit_to_title`) | w setup.file | `clear_file`, F-R16(the title's destination, −1) | – | – | unit |
| C-R14 | ep14(entry) → 6-2 | r D (the entry's value) | F-R15 | the halfword, sign-extended | entries in a group | [D] as C-R3 |
| C-R15 | `func_80800450(entry)` → C-R3, C-R6, C-R7, C-R9, C-R14 | r D.groups | – | – | any | the first group whose range holds the entry, or none (the original's 4) |
| C-R16 | `func_808002DC(entry, mode)` → C-R8, C-R10, C-R13 | r D.destinations | F-R18(the destination's place and script, its keep-update byte, mode) | – | the destinations | – |
| C-R17 | `func_80800520(script)` → F-R18, itself | r D.scripts | per step in order: `queue_ability(arg, true)`, `queue_all_abilities`, `queue_full_item_count(arg)`, `set_start_transformation(arg)` (direct, not queued), `queue_flag(arg)`, C-R17(shared script arg), `queue_ability(arg, false)`, `Rng::chance` then `queue_flag(arg)` or `queue_flag(arg + 1)`; other opcodes: nothing | opcode as stored | opcodes 0..7 | recursion depth is the ROM's (no cycle in the data: §9) |
| C-R18 | `func_8080068C(&map, &entrance)` → F-R18 | r setup.replay_option, setup.replay_entry; r D.overrides | [option 0] for each override row of the current entry, in row order: `queue_flag(row's flag)`, replace map / entrance where the row's are nonzero | – | – | O6: out-params become the returned destination |
| C-R19 | `func_80800738(place, script, keep_update, mode)` → C-R7, C-R16 | w Q | `new_command_queue`, `queue_play_mode(mode)`; [script] `queue_reseed`, C-R17, C-R18; [not keep update] `set_update_enabled(0)`; `request_warp_with_reset(map, entrance, 1)` | – | mode −1 or play modes | – |

20 functions: ep0..ep14 (15) and five helpers (C-R15..C-R19).

**Exceptions.** O6 (C-R18): the original writes the overridden map and
entrance through two pointers; the port takes a `Destination` and returns
it (no `&mut`). O7: C-R17's queue order is the script's order; C-R18's
flag queueing precedes the replacement, row by row. O9: none. [D] (K&R
calls without the argument, PORTING_GUIDE §6.5, category D): ep3, ep6,
ep7, ep9 and ep14 call the group lookup without an argument; the entry
reaches it in the register, so the port passes the entry explicitly.

## 3. State

This module has no variables. It reads `Session::setup` and writes the
queue through `FrontEndWorld`; its ROM tables are `SessionData::replay`:

| Original | Rust | Rule |
|---|---|---|
| `D_80800D80` (four 12-byte group records; the fourth is `D_80800DA4`) | `ReplayData::groups: Vec<ReplayGroup>` | K6, P2-07 |
| the item arrays behind each group (16-byte records) | `ReplayGroup::items: Vec<ReplayItem>` | K6 |
| the value arrays behind each group (halfwords) | `ReplayGroup::values: Vec<i16>` | K6 |
| `D_80800C9C` (seven destinations, the same 16-byte form) | `ReplayData::destinations: Vec<ReplayItem>` | K6 |
| the scripts' command arrays (4-byte commands) | inside `ReplayScript` | K6 |
| `D_808008FC` (four shared scripts) | `ReplayData::shared_scripts: Vec<ReplayScript>` | K6 |
| `D_80800DB0` (sixteen override rows) | `ReplayData::overrides: Vec<ReplayOverride>` | K6 |

## 4. Types

```rust
/// T-R1 [fixed: ROM rows; field names preferred].
pub struct ReplayData {
    pub groups: Vec<ReplayGroup>,
    pub destinations: Vec<ReplayItem>,
    pub shared_scripts: Vec<ReplayScript>,
    pub overrides: Vec<ReplayOverride>,
}
pub struct ReplayGroup {
    /// The group's first entry (entries are numbered across the groups).
    pub first: u8,
    pub count: u8,
    /// The progress flag of the group's first entry.
    pub flag_base: i16,
    pub items: Vec<ReplayItem>,
    pub values: Vec<i16>,
}
pub struct ReplayItem {
    pub destination: Destination,
    pub script: ReplayScript,
    /// +0x0C: how the game select treats the entry (6-2 names the values).
    pub kind: u8,
    /// +0x0D: the start keeps the world's update running (destinations
    /// only; O1: the loader stores the byte, the start tests it).
    pub keep_update: u8,
}
pub struct Destination { pub map: MapId, pub entrance: i16 }
pub struct ReplayScript { pub commands: Vec<ScriptCommand> }
/// A command as the ROM holds it (O2: the opcode is decoded in one place).
pub struct ScriptCommand { pub opcode: u16, pub argument: i16 }
/// T-R2 [fixed: the decode; names preferred].
pub enum ScriptStep {
    LearnAbility(AbilityId),          // 0
    LearnAllAbilities,                // 1
    FillItem(ItemId),                 // 2
    SetStartTransformation(TransformationId), // 3
    SetFlag(GameFlag),                // 4
    RunSharedScript(usize),           // 5
    ForgetAbility(AbilityId),         // 6
    SetOneOfTwoFlags(GameFlag),       // 7: the flag or the next one, at random
    Ignored,                          // any other opcode
}
pub struct ReplayOverride {
    pub entry: i16,
    pub flag: GameFlag,
    /// `MapId::NONE` keeps the destination's map.
    pub map: MapId,
    /// 0 keeps the destination's entrance.
    pub entrance: i16,
}
/// T-R3 [fixed]. A typed reference into the tables (O14) for the script
/// that a start runs.
pub enum ScriptRef { Item { group: usize, index: usize }, Destination(usize), Shared(usize) }
```

- **T-R4 [fixed].** Named constants for the code's literals: the
  destinations' first entry, `REPLAY_MENU` and `TITLE` (the two
  destinations the session's exits use), the cutscene group (no script)
  and the multiplayer group (play mode MULTIPLAYER). No values here.
- **Group lookup [fixed].** `group_of(data, entry) -> Option<usize>` [O4:
  the original's 4 is none]. Its callers that index the table with the
  answer unconditionally (C-R3, C-R6, C-R9, C-R14) `expect` it: Q-61-8.

## 5. Functions

| F | Original | Rust item | Trait | C |
|---|---|---|---|---|
| F-R0 | ep0 | `unlock_last_replay_group` | F3 (6-0) | C-R0 |
| F-R1 | ep1 | `replay_group_unlocked` | F3 | C-R1 |
| F-R2 | ep2 | `story_replays_unlocked` | F3 | C-R2 |
| F-R3 | ep3 | `replay_entry_unlocked` | F2 (committed, argument type changed) | C-R3 |
| F-R4 | ep4 | `replay_group_size` | F3 | C-R4 |
| F-R5 | ep5 | `first_replay_entry` | F2 | C-R5 |
| F-R6 | ep6 | `replay_entry_kind` (6-0: `replay_entry_item`, P) | F3 | C-R6 |
| F-R7 | ep7 | `start_replay_entry` | F2 | C-R7 |
| F-R8 | ep8 | `start_front_end_item` (6-0: `start_special_replay_item`, P) | F3 | C-R8 |
| F-R9 | ep9 | `unlock_replay_entry` | F2 | C-R9 |
| F-R10 | ep10 | `leave_replay_entry` | F2 | C-R10 |
| F-R11 | ep11 | `restart_replay_entry` | F2 | C-R11 |
| F-R12 | ep12 | `return_to_replay_menu` | F2 (committed) | C-R12 |
| F-R13 | ep13 | `quit_to_title` | F2 | C-R13 |
| F-R14 | ep14 | `replay_entry_value` | F3 | C-R14 |
| F-R15 | `func_80800450` | `group_of` (private) | – | C-R15 |
| F-R16 | `func_808002DC` | `start_destination` (private) | – | C-R16 |
| F-R17 | `func_80800520` | `run_script` (private), with `decode(ScriptCommand) -> ScriptStep` | – | C-R17 |
| F-R18 | `func_8080068C` | `overridden_destination` (private) | – | C-R18 |
| F-R19 | `func_80800738` | `start` (private) | – | C-R19 |

20 functions, all ported one to one (F-R17 adds the decode helper);
none merged, deferred or dropped. Entry points fixed; private names
preferred.

```rust
pub fn unlock_last_replay_group<W: ReplayWorld>(world: &mut W);
pub fn replay_group_unlocked<W: ReplayWorld>(world: &mut W, group: i32) -> bool;
pub fn story_replays_unlocked<W: ReplayWorld>(world: &mut W) -> bool;
pub fn replay_entry_unlocked<W: ReplayWorld>(world: &mut W, entry: ReplayEntry) -> bool;
pub fn replay_group_size<W: SessionState>(world: &W, group: i32) -> u8;
pub fn first_replay_entry<W: SessionState>(world: &W, group: i32) -> ReplayEntry;
pub fn replay_entry_kind<W: SessionState>(world: &W, entry: ReplayEntry) -> u8;
pub fn start_replay_entry<W: ReplayWorld>(world: &mut W, entry: ReplayEntry, option: i32);
pub fn start_front_end_item<W: ReplayWorld>(world: &mut W, entry: ReplayEntry, bottles_revenge: bool);
pub fn unlock_replay_entry<W: ReplayWorld>(world: &mut W, entry: ReplayEntry);
pub fn leave_replay_entry<W: ReplayWorld>(world: &mut W);
pub fn restart_replay_entry<W: ReplayWorld>(world: &mut W);
pub fn return_to_replay_menu<W: ReplayWorld>(world: &mut W);
pub fn quit_to_title<W: ReplayWorld>(world: &mut W);
pub fn replay_entry_value<W: SessionState>(world: &W, entry: ReplayEntry) -> i32;
fn group_of(data: &ReplayData, entry: ReplayEntry) -> Option<usize>;
fn start_destination<W: ReplayWorld>(world: &mut W, entry: ReplayEntry, mode: i32);
fn run_script<W: ReplayWorld>(world: &mut W, script: ScriptRef);
fn overridden_destination<W: ReplayWorld>(world: &mut W, destination: Destination) -> Destination;
fn start<W: ReplayWorld>(world: &mut W, destination: Destination, script: Option<ScriptRef>, keep_update: bool, mode: i32);
```

**`ReplayWorld`** (bundle) = `SessionState` (the ROM tables, read only)
`+ FrontEndWorld` (the set-up and queue methods of `session_setup.md`,
`set_start_transformation`, `clear_file`) `+ SessionWorld`
(`current_replay_entry`) `+` progress (`progress_flag`,
`set_progress_flag`) `+ Rng::chance` `+` 4b (`set_update_enabled`,
`request_warp_with_reset`) `+` 5c-6's tournament (`clear_selection`,
`reset`).

**Arguments.** `option` of `start_replay_entry` is 6-0's `mode: i32`
renamed: it is the replay option (C-S24), not a play mode (N4). The
flags and abilities of a script step are the ROM's halfwords converted to
`GameFlag`, `AbilityId`, `ItemId`, `TransformationId` at the decode (the
callees take those types); the flag index of C-R3/C-R9 is computed in
`i32` and converted once.

## 6. The cut

One file `session/replay.rs` [preferred]: the group queries (F-R1..F-R6,
F-R14, F-R15), the starts (F-R7, F-R8, F-R10..F-R13, F-R16, F-R19), the
script (F-R17 with `decode`), the overrides (F-R18). The interpreter
(§5.4 of the brief): one `decode` from `ScriptCommand` to `ScriptStep`,
one `match` on the step; the recursion of opcode 5 is a call of
`run_script` with `ScriptRef::Shared`. Each step is copied out of the
table before the call that queues (no borrow of the world's data across
a call).

## 7. Idioms

- C-R7's "is this the fourth group record" (the C compares two addresses)
  is a comparison of the group index with the multiplayer group's
  constant; the cutscene group's "no script" likewise.
- C-R1 and C-R2 stop at the first unlocked flag or group, in ascending
  order, as the original; the port keeps the order (`any` over a range
  is the same order).
- C-R8 normalises its second argument to 0 or 1: it is the play mode
  NORMAL or BOTTLES_REVENGE that the start queues; the port's `bool`
  parameter carries it.
- C-R18 takes the destination by value and returns it; a row with map or
  entrance zero keeps the old one.

## 8. Names

| Original | Name |
|---|---|
| `D_80800D80`, `D_80800DA4` | `ReplayData::groups` (the fourth: the multiplayer group) |
| `D_80800C9C` | `ReplayData::destinations` |
| `D_808008FC` | `ReplayData::shared_scripts` |
| `D_80800DB0` | `ReplayData::overrides` |
| ep0..ep14 | §5 |
| `func_80800450`, `808002DC`, `80800520`, `8080068C`, `80800738` | `group_of`, `start_destination`, `run_script`, `overridden_destination`, `start` |
| the 16-byte record | `ReplayItem`; +0x0C `kind`, +0x0D `keep_update` |

Vocabulary: replay group, replay entry (N6), destination (a map and an
entrance, also the front end's own), script, step, override.

## 9. For the specification and the adapter

- **Tables:** all from the ROM by the adapter (as the loader); one group
  record's item pointer is written in the decomp against an unrelated
  symbol (a relocation in the overlay's data): the loader follows the
  pointer's address, not the symbol.
- **Raw values:** groups 0..3 and 4 (C-R4/C-R5 read past the table at 4:
  outside the domain, Q-61-8); entries at each group's first and last and
  one past; option 0, 1, 2; play mode −1, 0..3; opcodes 0..8 (8 is
  ignored).
- **Specials:** C-R1 with no flag, the first flag and only the last flag
  set; C-R18 with option 0 and 1, an entry with two override rows (order
  of the queued flags), rows with zero map or entrance.
- **Stubs (order):** `progress_flag` (bool), `set_progress_flag`,
  `Rng::chance` (bool; both answers), `set_update_enabled`,
  `request_warp_with_reset`, the tournament's two calls, and every
  `FrontEndWorld` method of the set-up when the session's own functions
  are not run for real. Running them for real (the queue compared by
  contents, 6-0 §9) is preferred: then only `real_time_count` is a stub.
- **Recursion:** the shared scripts do not call themselves in the ROM
  (to be checked by the porter's table test; a cycle would recurse
  forever in the original too).

## 10. Considered and rejected

- Raw script pointers into the ROM image: O14 (typed refs), and the
  tables are typed rows (K6).
- Opcode as an enum in the row: the ROM holds a halfword; the decode is
  the one place that names it, with `Ignored` for other values (O2).
- `group_of` panicking inside: its own caller C-R7 tests "none" (it
  ignores unknown entries), the others do not.
- `start_replay_entry(entry, mode)` as 6-0 named the second argument: the
  value is the replay option.

## 11. Open questions

- **Q-61-8 (entries outside every group).** The original's lookup
  answers 4 for an entry outside the groups, and four entry points then
  read a fifth record past the table (the override rows' bytes). Options:
  (a) panic (`expect`), the domain is the entries in the groups; (b)
  reproduce the read with the following ROM bytes as a fifth record.
  Recommendation: (a) (O5: no caller found passes such an entry; the
  callers pass literals of the boss and minigame entries). Meanwhile (a).
  **Answered (2026-12-19):** (a), panic (PORTING_GUIDE: a bug of the original panics in the port).
- **Q-61-9 (against 6-0 F3: two names).** `replay_entry_item` →
  `replay_entry_kind` and `start_special_replay_item(item, option)` →
  `start_front_end_item(entry, bottles_revenge)` (both "P" in 6-0).
  Recommendation: accept. Meanwhile the new names.
  **Answered (2026-12-19):** accepted.

## 12. Checks

- [x] 20 functions read, each once in §5.
- [x] Stops/wraps (§2 header).
- [x] Bands: C-R1's flag range, C-R15's group bounds (§9).
- [x] O14: `ScriptRef`, group indices.
- [x] O1/O2/O4: `keep_update` (O1 raw byte), opcode (O2), group lookup
  (O4).
- [x] O6 exception C-R18 with its rule.
- [x] No duplicate type (`MapId`, `GameFlag`, `AbilityId`, `ItemId`,
  `TransformationId`).
- [x] No values, bodies or quoted C.
- [x] Declarations compiled (group report).
- Not checked: the full list of the 29 unlockers' literal entries (spot
  check only); 5c-6's exact trait for the tournament calls.
