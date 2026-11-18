# Plan: `bt_game_core::world::transit` (from `core2/1E78170.c`, `core2/1E78BF0.c`, `core2/1E80A70.c`; decomp `dd255b2`)

Read `manager.md` §0 first. The warp request's types (`GameCore`,
`WarpRequest`, `WarpKind`) are declared in `manager.md` (4b's Q-4b-5:
the block is `world::manager`'s).

## 1. Summary

`world::transit` asks for a change of map and remembers where to go
back to. Its own state is a stack of four return points with a count.
Its functions on the warp request (the target, the transition, the
kind, the level's reload flags) and on two neighbours of it in the
game's block (the "keep the level" halfword, the queued mode) write
`world::manager`'s `GameCore`, which they reach through
`ManagerWorld::game_mut` (state). One function sends a player back to
the newest return point, or to where the parked half of the pair waits.

The shape: the return points are methods on `Transit`; the request's
plain setters are methods on `WarpRequest` and `GameCore` (declared in
`world::manager`, implemented in this module's file); the setters that
also start a screen transition or switch the music are free functions
over the world.

## 2. Contract (ids C…)

`R` is the warp request; "game" the game's block.

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_8009EB24` (3: C9, the state machine, the leaf `restart`) | r/w the four entries, the count | C6 | none | the two halfwords | the count as a byte | counts 0 to 4 and 255 | – | – |
| C2 | `func_8009EB8C` (none) | w all of the state | C5, C6 | none | – | – | – | – | – |
| C3 | `func_8009EBD0` (3) | r/w the entries, the count | – | none | – | the count as a byte (0 becomes 255) | counts 0 and 1 | – | – |
| C4 | `func_8009EC08` (2: C9, the state machine) | r the newest entry | – | none | – | none | the newest map none and other | the two halfwords go through the caller's pointers only when there is a point | – |
| C5 | `func_8009EC3C` (1: C2), `func_8009EC60` (2: C1, C2), `func_8009EC7C` (1: the leaf `level`) | r/w the state | – | none | the count as an `int` | none | – | – | – |
| C6 | – (C5b) | | | | | | | | |
| C7 | `func_8009EC88` (none in the core; wave 5: the lobby doors) | r/w the counted entries | – | none (the original reads past the entries for a count above 4: the port panics) | the comparison is the `int` arguments against the sign-extended halfwords | the low halfwords of the new pair | counts 0 to 4; a match at each place; no match | – | – |
| C8 | – | | | | | | | | |
| C9 | `func_800A05DC` (5: the state machine, a timeout state, the world-bounds check) | r/w the return points | `set_party_byte_fd(1)`; `in_special_sequence()`: if set `end_special_sequence()` and nothing more; `is_split_up()`: if set `place_parked_pair()`, `member_is_parked(…)` (one of the two members), `left_at(member)`, `current_map()`, then `parked_entrance(member)` or `map_entrance()`; C1 if the parked map is a map; C4; C3 if pushed; C12 with the point and transition 1 | none | the parked map and entrance are narrowed to halfwords | `as i16` | in a special sequence; split up or not; the parked map equal to the current map or not, or none; **no return point** (Q-4b1-13: the original uses two uninitialised halfwords; the port panics) | the player's slot for the player object | – |
| C10 | `func_800A7584`, `func_800A7FB4` (1: C10b; none) | w game `queued_mode`, `queued_mode_fade_in` | – | none | [D] the second is a K&R call that passes its own arguments on | the low byte of the mode plus one, and of the second argument | modes 2 to 5 and 255 | – | – |
| C11 | `func_800A791C` (2: `session`'s attract and replay) | w `R` | C14, C18, C20 with `PLAY` | none | – | none | – | – | – |
| C12 | `func_800A794C` (1: C9) | w `R` | `switch_level_theme(map)` [D: K&R, the map stays in its register], C15, C18, C20 with `PLAY` | none | – | none | – | – | – |
| C13 | `func_800A7990` (1: the party) | w `R` | `switch_level_theme(map)`, C17, C18, C20 with `PLAY` | none | – | none | – | – | – |
| C14 | `func_800A79D4` (3: C11, `session` twice) | w `R.reset_game` (1), `R.reload_level` (0), `R.map`, `R.entrance` | `stop_theme()` | none | – | the map's low halfword, the entrance's low byte | maps and entrances beyond the fields' widths | – | – |
| C15 | `func_800A7A18` (1: C12) | w `R.reset_game` (0), `R.reload_level` (1), `R.map`, `R.entrance` | `switch_level_theme(map)` | none | – | as C14 | – | – | – |
| C16 | `func_800A7A5C` (1: Chuffy) | w `R.reload_level_next` (1) | – | none | – | none | – | – | – |
| C17 | `func_800A7A6C` (1: C13) | r/w `R.reload_level_next` (read, then 0); w `R.reload_level` (the byte read), `R.reset_game` (0), `R.map`, `R.entrance` | – | none | the byte is copied as it is | as C14 | the one-shot byte 0, 1, 2 | – | – |
| C18 | `func_800A7A90` (5: C11 to C13, `session` twice) | w `R.transition`, `R.transition_entry` (0) | for a transition other than 0: `transition_covers_screen()`, and if not `start_exit_transition()` | none | – | the low byte | transition 0, 1, 256 (the byte is 0, the test sees 256) | – | – |
| C19 | `func_800A7AD4` (2: the pause menu, the leaf `goto`) | w `R.transition`, `R.transition_entry` | as C18 with `start_listed_transition(entry)` (the `int` as it came) | none | – | the low bytes | as C18 | – | – |
| C20 | `func_800A7B18` (5: C11 to C13, `session` twice) | w `R.kind` | – | none | stores what it gets [O2] | the low byte | 1, 2, 3 and others | – | – |
| C21 | `func_800A81C4` (1: the player's lifecycle) | r `R.map`, game `keep_level` | nothing for no target; else `map_level(R.map)`, `current_map()`, `map_level(that)` | none | – | none | no target; equal and different levels; `keep_level` 0 and 1 | – | – |
| C22 | `func_800A8230`, `func_800A8240`, `func_800A824C` (Chuffy: 2; `session`, the leaf `level`; the leaf `level`: 2) | r/w game `keep_level` | – | none | the halfword | none | – | – | – |
| C23 | `func_800A8264` (6: the player's `api`, `session`, the intro, the leaf `map_exits`) | r `R.kind` | – | none | – | none | kind 0 and others | – | – |

Exceptions to O6 and O7: none. C4 returns `Option<ReturnPoint>` (O4, O6:
one test for "none", nothing can stop between the two stores).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80127050` (four words: a map and an entrance halfword each) | game state | `Transit::return_points: [ReturnPoint; 4]` |
| `D_80127060`, the first byte | game state | `Transit::return_point_count` (a byte that wraps; it is not the number of valid entries: a fifth push and a pop at 0 both count on) |
| the rest of `D_80127040` to `D_8012707C` | the player's session variables (4c) | – |
| `D_80127630` +0x06, +0x10 to +0x18, +0x1A, +0x1B | `world::manager`'s `GameCore` | reached through `ManagerWorld::game` / `game_mut` (state, not calls) |

## 4. and 5. Types and functions (ids T…, F…, H…)

The compiled declarations (`workers/p4b/g1/src/transit.rs`):

```rust
//! `world::transit` (plan `transit.md`): the return points
//! (`core2/1E78170.c`), the way back to them (`core2/1E78BF0.c`) and the
//! warp request (`core2/1E80A70.c`). Port files: `world/transit.rs` (S4,
//! F1, F2, T1, F3-F11), `world/transit/warp_request.rs` (F12-F27).

use crate::manager::{GameCore, ManagerWorld, MapId, WarpKind, WarpRequest};
use crate::standins::*;

// ---------------------------------------------------------------- state

/// T1 [fixed]. A place to go back to (4 bytes: two halfwords).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReturnPoint {
    /// +0x00; `MapId::NONE` marks an empty entry [O4: the one test is `!= 0`].
    pub map: MapId,
    /// +0x02.
    pub entrance: i16,
}

/// R-4.11: the stack has four entries; a push drops the oldest.
pub const RETURN_POINT_CAPACITY: usize = 4;

/// S4 [fixed, 4b]. The state of `world::transit` (`D_80127040` +0x10..+0x20).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Transit {
    /// `D_80127050`: the newest first.
    pub return_points: [ReturnPoint; RETURN_POINT_CAPACITY],
    /// `D_80127060`: a count the pushes and pops keep, as a wrapping byte;
    /// it is not tied to the entries (a pop below 0 and a fifth push both count on).
    pub return_point_count: u8,
    /// NEW [P4-04: Q-4dL8-15; R-leaf]: L8's warps (`goto.md` T1).
    pub warps: Warps,
    /// NEW [P4-04: Q-4dL8-15; R-1.10, filled by `bt_game`'s loader]: L8's ROM
    /// tables: the goto tables (T2), the restart table (T5), the Chuffy and
    /// the map-exit tables (U5, U7).
    pub goto_tables: GotoTables,
    pub restart_table: RestartTable,
    pub chuffy_tables: ChuffyTables,
    pub map_exit_tables: MapExitTables,
}

/// F1 [fixed, 4b]. The state trait.
pub trait TransitState {
    fn transit(&self) -> &Transit;
    fn transit_mut(&mut self) -> &mut Transit;
}

/// F2 [fixed: nine are 4d's F14, `restart_as` 4c's, the three
/// return-point names 4c group 3's; the rest added by R-up].
pub trait TransitWorld {
    // 4d F14 (the leaves `goto`, `entrances`, `map_exits`, `restart`, `chuffy`): the methods group 1 calls
    /// `_gcgoto_entrypoint_8`.
    fn soft_reset(&mut self, first: i32, second: i32);
    /// `_gcsectionskip_entrypoint_1` (4d's `use_map_exit`; the last argument is the marker: Q-4b1-12).
    fn use_map_exit(&mut self, prop: NodePropRef, map: MapId, exit: i32, condition: i32, marker: MarkerId) -> i32;
    // the root's functions that other modules call (R-up)
    /// `func_8009EC08`, `func_8009EB24`, `func_8009EBD0` (4c group 3's names).
    fn return_point(&mut self) -> Option<ReturnPoint>;
    fn push_return_point(&mut self, point: ReturnPoint);
    fn pop_return_point(&mut self);
    /// `func_8009EC7C`.
    fn return_point_count(&mut self) -> i32;
    /// `func_8009EC88`.
    fn replace_return_point(&mut self, old: ReturnPoint, new: ReturnPoint) -> bool;
    /// `func_800A05DC` (4c's `return_to_map`; Q-4c3-3 (a)).
    fn return_to_map(&mut self, player: PlayerSlot);
    /// `func_800A791C`, `func_800A7990`.
    fn request_warp_with_reset(&mut self, map: MapId, entrance: i32, transition: i32);
    fn request_warp(&mut self, map: MapId, entrance: i32, transition: i32);
    /// `func_800A79D4`, `func_800A7A90`, `func_800A7B18` (`session` builds its own requests from them).
    fn target_warp_with_reset(&mut self, map: MapId, entrance: i32);
    fn set_warp_transition(&mut self, transition: i32);
    fn set_warp_kind(&mut self, kind: WarpKind);
    /// `func_800A7AD4`.
    fn set_listed_warp_transition(&mut self, transition: i32, entry: i32);
    /// `func_800A7A5C`.
    fn reload_level_on_next_warp(&mut self);
    /// `func_800A81C4`.
    fn warp_changes_level(&mut self) -> bool;
    /// `func_800A8230`, `func_800A8240`, `func_800A824C`.
    fn set_keep_level(&mut self);
    fn clear_keep_level(&mut self);
    fn keep_level(&mut self) -> i16;
    /// `func_800A8264`.
    fn warp_pending(&mut self) -> bool;
    // the leaves' functions the trigger tables name (named in `triggers.md`)
    /// `_gcgoto_entrypoint_9`, `_10`, `_11`, `_7`.
    fn warp_to_code_chamber(&mut self, node: NodePropRef, marker: MarkerId);
    fn warp_to_jade_snake_grove(&mut self, node: NodePropRef, marker: MarkerId);
    fn warp_from_temple(&mut self, node: NodePropRef, marker: MarkerId);
    fn empty_warp_trigger(&mut self, node: NodePropRef, marker: MarkerId);
}

// ---------------------------------------------------------------- the return points (F3-F10)

impl Transit {
    /// F3 [fixed]. Pushes a return point: the three newest move down (the
    /// oldest is lost), the count goes up (wrapping), the point becomes the newest.
    #[doc(alias = "func_8009EB24")]
    pub fn push_return_point(&mut self, point: ReturnPoint) { todo!() }

    /// F4 [fixed]. Forgets all return points, then holds this one (count 1).
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_8009EB8C")]
    pub fn reset_to_return_point(&mut self, point: ReturnPoint) { todo!() }

    /// F5 [fixed]. Pops the newest: the three older move up (the oldest
    /// stays in place, so it is held twice), the count goes down (wrapping).
    #[doc(alias = "func_8009EBD0")]
    pub fn pop_return_point(&mut self) { todo!() }

    /// F6 [fixed; O4, O6: returned]. The newest return point; `None` when its map is none.
    #[doc(alias = "func_8009EC08")]
    pub fn return_point(&self) -> Option<ReturnPoint> { todo!() }

    /// F7 [fixed]. Empties the four entries and the count.
    #[doc(alias = "func_8009EC3C")]
    pub fn clear_return_points(&mut self) { todo!() }

    /// F8 [fixed]. Overwrites the newest entry.
    #[doc(alias = "func_8009EC60")]
    pub fn set_newest_return_point(&mut self, point: ReturnPoint) { todo!() }

    /// F9 [fixed]. The count, the byte as it is.
    #[doc(alias = "func_8009EC7C")]
    pub fn return_point_count(&self) -> i32 { todo!() }

    /// F10 [fixed]. Replaces the first of the counted entries that equals
    /// `old`; whether one did. Panics when the count passes the four entries
    /// without a match (the original reads on past them).
    #[doc(alias = "func_8009EC88")]
    pub fn replace_return_point(&mut self, old: ReturnPoint, new: ReturnPoint) -> bool { todo!() }
}

/// What the way back reaches.
pub trait ReturnWorld: TransitState + ManagerWorld + PartyWorld + SessionWorld + MusicWorld + ScreenEffectWorld {}

/// F11 [fixed]. Sends the player back: in a special sequence only its end
/// is asked for; else, while the pair is split up, the parked member's
/// place is pushed for the moment; the newest return point is the warp's
/// target (a level-reloading warp with transition 1). Panics without a
/// return point (the original warps to uninitialised values: Q-4b1-13).
#[doc(alias = "func_800A05DC")]
pub fn return_to_map<W: ReturnWorld>(world: &mut W, player: PlayerSlot) { todo!() }

/// H1 [preferred]. Where the parked member waits: its map and the
/// entrance (the map's own entrance when it is the current map).
fn parked_return_point<W: ReturnWorld>(world: &mut W) -> ReturnPoint { todo!() }

// ---------------------------------------------------------------- the warp request (F12-F27)

impl GameCore {
    /// F12 [fixed]. Queues a change of the game's mode for the next
    /// update: the low byte of the mode plus one, and of the second
    /// argument. `func_800A7FB4` is the same call (K&R: its two arguments
    /// pass through) and has no caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800A7584")]
    #[doc(alias = "func_800A7FB4")]
    pub fn queue_mode(&mut self, mode: i32, fade_in: i32) { todo!() }

    /// F24 [fixed]. The next change of map keeps the level.
    #[doc(alias = "func_800A8230")]
    pub fn set_keep_level(&mut self) { todo!() }

    /// F25 [fixed].
    #[doc(alias = "func_800A8240")]
    pub fn clear_keep_level(&mut self) { todo!() }

    /// F26 [fixed]. The halfword as it is.
    #[doc(alias = "func_800A824C")]
    pub fn keep_level(&self) -> i16 { todo!() }
}

impl WarpRequest {
    /// F18 [fixed]. Makes the next plain warp reload the level.
    #[doc(alias = "func_800A7A5C")]
    pub fn reload_level_on_next_warp(&mut self) { todo!() }

    /// F19 [fixed]. A plain target: the level is reloaded only if the
    /// one-shot byte asks for it (which is used up); no reset of the game.
    #[doc(alias = "func_800A7A6C")]
    pub fn set_target(&mut self, map: MapId, entrance: i32) { todo!() }

    /// F22 [fixed]. Stores the low byte of the kind [O2].
    #[doc(alias = "func_800A7B18")]
    pub fn set_kind(&mut self, kind: u32) { todo!() }

    /// F27 [fixed]. Whether a warp is asked for.
    #[doc(alias = "func_800A8264")]
    pub fn is_pending(&self) -> bool { todo!() }
}

/// What the warp's setters reach.
pub trait WarpWorld: ManagerWorld + MusicWorld + ScreenEffectWorld {}

/// F13 [fixed]. A warp that resets the game: the target, the transition, the kind `PLAY`.
#[doc(alias = "func_800A791C")]
pub fn request_warp_with_reset<W: WarpWorld>(world: &mut W, map: MapId, entrance: i32, transition: i32) { todo!() }

/// F14 [fixed]. A warp back to a return point: the level theme's switch
/// (asked twice: here and by the target's setter), a level-reloading
/// target, the transition, the kind `PLAY`. [D]: `int` without a result.
#[doc(alias = "func_800A794C")]
pub fn request_return_warp<W: WarpWorld>(world: &mut W, map: MapId, entrance: i32, transition: i32) { todo!() }

/// F15 [fixed]. A plain warp: the level theme's switch, the plain target, the transition, the kind `PLAY`.
#[doc(alias = "func_800A7990")]
pub fn request_warp<W: WarpWorld>(world: &mut W, map: MapId, entrance: i32, transition: i32) { todo!() }

/// F16 [fixed]. Stops the theme, then the target with a reset of the game and no forced level reload.
#[doc(alias = "func_800A79D4")]
pub fn target_warp_with_reset<W: WarpWorld>(world: &mut W, map: MapId, entrance: i32) { todo!() }

/// F17 [fixed]. Switches the level theme, then the target with a level reload and no reset. K&R.
#[doc(alias = "func_800A7A18")]
pub fn target_warp_with_level_reload<W: WarpWorld>(world: &mut W, map: MapId, entrance: i32) { todo!() }

/// F20 [fixed]. Stores the transition (no list entry) and, for a
/// transition other than 0 while the screen is not covered, starts the exit transition. K&R.
#[doc(alias = "func_800A7A90")]
pub fn set_warp_transition<W: WarpWorld>(world: &mut W, transition: i32) { todo!() }

/// F21 [fixed]. As F20 with an entry of the transition list, which is started instead.
#[doc(alias = "func_800A7AD4")]
pub fn set_listed_warp_transition<W: WarpWorld>(world: &mut W, transition: i32, entry: i32) { todo!() }

/// F23 [fixed]. Whether the requested warp leaves the level: a target is
/// set, its level differs from the current map's, and the level is not kept.
#[doc(alias = "func_800A81C4")]
pub fn warp_changes_level<W: ManagerWorld>(world: &mut W) -> bool { todo!() }

fn _uses(_: WarpKind) {}
```

`TransitWorld` as compiled shows the methods group 1 ports, calls or
names. 4d's F14 has seven more for its leaves (`warp_to`,
`set_warp_lock`, `clear_warp_lock`, `init_warps`, `entrance_marker`,
`restart_as`, `chuffy_level`), unchanged. 4d's list of callees no plan
had named (its §5.2.4: `func_8009EBD0`, `func_800A7990`,
`func_800A7AD4`, `func_800A8230`, `func_800A8264`) is answered by
`pop_return_point`, `request_warp`, `set_listed_warp_transition`,
`set_keep_level`, `warp_pending`.

Catalogue entries: new `Transit` (origin `D_80127050`), `ReturnPoint`.

Every function of the mapping, once: F3 to F27 (25 items; F12 carries
`func_800A7584` and `func_800A7FB4`). None deferred, none dropped.

The methods of `WarpRequest` and `GameCore` are written in
`world/transit/warp_request.rs` as inherent `impl` blocks of
`world::manager`'s types (one crate); `world::manager` declares the
fields.

## 6. The cut

- `world/transit.rs`: the state, the two traits, the return points (F3
  to F10) and the way back (F11).
- `world/transit/warp_request.rs`: F12 to F27, everything that fills in
  the request.

No function of the original has more than 51 lines.

## 7. Idioms

- **The stack is a shift register, not a `Vec`:** a push moves entries
  0 to 2 to 1 to 3 and overwrites entry 0; a pop moves entries 1 to 3 to
  0 to 2 and leaves entry 3 as it is. The count only counts; `F6` tests
  the newest entry's map, never the count.
- **F10** walks the first `count` entries from the newest; the
  original's `goto` loop is a `for` over that range with an early
  return.
- **F11:** the pushed point exists only for the one read: push, read
  the newest, pop. Without a split pair nothing is pushed and the read
  sees the stack's own newest point. The two parked members are tried
  in a fixed order: the first if it is parked, else the second. The
  entrance is the parked one unless the parked map is the current map.
- **F14 asks the music twice** (once itself, once through F17); F15
  once. Keep both calls.
- **The three targets differ only in two bytes and a call:** `F16`
  (reset: 1, reload: 0, stops the theme), `F17` (reset: 0, reload: 1,
  switches the theme), `F19` (reset: 0, reload: the one-shot byte, no
  call). Three functions, as the original; no shared helper with flags.
- **F20, F21:** the test uses the whole `int`, the stores its low byte.
- **F23:** the level of the target is asked before the current map.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `D_80127050` | the **return points** (4b N31); the newest is entry 0 |
| `func_8009EB24`, `EBD0`, `EC08` | `push_return_point`, `pop_return_point`, `return_point` (4c group 3's names) |
| `func_8009EB8C`, `EC3C`, `EC60`, `EC7C`, `EC88` | `reset_to_return_point`, `clear_return_points`, `set_newest_return_point`, `return_point_count`, `replace_return_point` |
| `func_800A05DC` | `return_to_map` (4c's name) |
| `func_800A791C`, `A794C`, `A7990` | `request_warp_with_reset`, `request_return_warp`, `request_warp` |
| `func_800A79D4`, `A7A18`, `A7A6C` | `target_warp_with_reset`, `target_warp_with_level_reload`, `WarpRequest::set_target` |
| `func_800A7A90`, `A7AD4`, `A7B18` | `set_warp_transition`, `set_listed_warp_transition`, `WarpRequest::set_kind` |
| `func_800A7584` | `GameCore::queue_mode` |
| +0x06 | `keep_level`; +0x18 `reload_level_next` |

Vocabulary: **warp**, **entrance**, **return point** (4b N31);
**transition** is the screen effect only.

## 9. For the specification and the adapter

- **State:** the four entries as halfword pairs and the count byte
  (`D_80127050`, `D_80127060`); the game's block as in `manager.md` §9.
- **C1, C3:** counts 0, 3, 4, 255; all four entries distinct, so that a
  wrong shift shows.
- **C7:** counts 0 to 4 only (Q-4b1-6); a pair that matches in the map
  alone and in the entrance alone; arguments beyond 16 bits that equal
  an entry in their low halfword (no match in the original: the
  typed `ReturnPoint` cannot express them, so the specification leaves
  them out; noted with the narrowing).
- **C9:** every callee of another module a stub; `in_special_sequence`,
  `is_split_up`, `member_is_parked` draw `random_bool`; `left_at`
  returns the map through its out-parameter (0 in a third of the cases);
  the newest return point is a map in every case (the case without one
  is a panic of the port and undefined in the original: a unit test
  asserts the panic).
- **C18, C19:** `transition_covers_screen` draws `random_bool`; the
  transition 0, 1, 255, 256.
- **C21:** `map_level` returns a byte drawn per call from two values
  (equal and different levels need a stub whose value differs between
  two calls of one case: **not expressible today**, VERIFICATION §3
  "values that change from call to call"; meanwhile the stub answers by
  its argument through an object per argument value, I18, keyed, with a
  one-byte object).
- **Unit tests only:** the panic of C9 without a return point; `F10`
  beyond four entries.

## 10. Considered and rejected

- **`Vec<ReturnPoint>` or an `ArrayVec`** (4b's sketch, the mapping's
  note): the count and the entries are independent in the original, and
  both are compared.
- **`return_point()` by the count:** the original tests the map.
- **`Option<ReturnPoint>` entries:** an empty entry is a map of 0 with
  whatever entrance was left; the pair is kept (O4 applies to the
  reader, F6).
- **One `set_target(kind_of_target)` function:** §7.
- **`bool` for `reload_level`, `reset_game`, `reload_level_next`,
  `keep_level`:** bytes and a halfword that are copied and returned as
  numbers (O1; declared in `manager.md`).
- **The warp functions as methods of `ManagerWorld`:** they are
  `world::transit`'s by the mapping; only the block's storage is the
  manager's.
- **`return_to_map` in the player's state machine** (4c's place for the
  method): the mapping gives it to `world::transit` (Q-4c3-3 (a)).

## 11. Open questions

Q-4b1-1, Q-4b1-6, Q-4b1-9, Q-4b1-13 (1) and (4), Q-4b1-14 of
`manager.md` §0.3. None of its own.

## 12. Checks

- [x] The C of all 26 functions was read in full; each appears once.
- [x] The contract table is complete (C6 and C8 are not used).
- [x] Thresholds: none with a band (equality tests; specials in §9).
- [x] Pointers into tables: none.
- [x] Sets, flags, sentinels: `WarpKind` (O2), the newest point (O4), the
      flag bytes (O1).
- [x] No `&mut` output.
- [x] No duplicate type (grepped `ReturnPoint`, `Warp`, `Transit`).
- [x] No function over 80 lines; five parameters at most.
- [x] Repeated blocks: none merged (§7 says why the three targets stay).
- [x] No value of initialised data.
- [x] The declarations compile.
- [ ] Not checked: whether the game can reach `return_to_map` without a
      return point (Q-4b1-13); the callers of `replace_return_point` in
      wave 5; 4c's names of the two parked members' ids.
