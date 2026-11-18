# Plan: `state_machine`, the control mask, the death trigger and the control locks (from `core2/1E6B700.c`, `core2/1E76500.c`; decomp `dd255b2`)

Read `machine.md` §0 first.

## 1. Summary

Three small blocks. The **control mask** is a stack of three bit masks
whose top the lifecycle and others test per part of the update. The
**death trigger** is one byte: a death is signalled, waits for the end of
a cutscene, and fires once (the party's "death handled" byte, a message to
every actor, and the return to the map if no actor takes it). The
**control locks** are a stack of up to eight requests from the world, each
a kind and an optional target; once a frame the kind in force is announced
to the running state by an interrupt.

Shape: `ControlMaskStack` and `ControlLocks` are blocks with level-1
methods; the death trigger's functions and the locks' update are world
functions; popping a lock is a player method (it makes the player
invulnerable).

## 2. Contract (ids C…)

No stop point and no random draw in any row.

| Id | Original, callers | Reads / writes | Calls, in order | Raw values; wraps | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_80091E20`; the lifecycle's init | `count := 0`, then C2 with all seven bits | – | – | – |
| C2 | `func_80091E48` (8 callers, literals) | `masks[count] := mask`, `count += 1` | – | the low byte of the argument; no test of the room: with `count` 3 the original writes the count's own byte (R-4.11: the port panics, Q-4c3-12) | count 0 to 2 |
| C3 | `func_80091E6C` (7) | `count -= 1` | – | **wraps** at 0 to 255 (`wrapping_sub`); no result is used [D] | count 0 to 3 |
| C4 | `func_80091E80` (9; literals of one bit) | `masks[count - 1]` | – | true if every bit of the argument is in the top mask; with `count` 0 the original reads the byte before the block (the port panics) | count 1 to 3; masks with and without the bit; a mask of two bits |
| C5 | `func_80091EC8`; the init | the byte := 0, then C9 with `Idle` | none (C9 calls nothing for `Idle`) | – | – |
| C6 | `func_80091EA8`; the free | C9 with `Released` | none | – | – |
| C7 | `func_80091EF0`; 4d's `ba/sudie` (2) | – | `in_cutscene`; C9 with `Fired` without a cutscene, else with `AwaitingCutsceneEnd` | [D] no result | the stub true and false |
| C8 | `func_80091F30`; the lifecycle's update | the byte | only if the byte is `AwaitingCutsceneEnd`: `in_cutscene`; without a cutscene C9 with `Fired` | – | the four states |
| C9 | `func_80091F74` (the four above) | writes the byte; `Party::byte(DeathHandled)`, `set_byte` | for `Fired` only: if the party's byte is 0: the byte := 1, `messages::broadcast(Message 0x96, the slot)`, and if that answers 0 `TransitWorld::return_to_map(player)` (4b-1's; Q-4c3-3); then the store. **If the party's byte is not 0 nothing is stored**: the trigger keeps its state | the store of the trigger's byte lies after the calls | party byte 0 and 1; the broadcast's answer 0 and not 0 |
| C10 | `func_80091FE4` (C7, C8) | – | `in_cutscene` | true without a cutscene | – |
| C11 | `func_8009CC68` (20 callers) | `count`, the top request's kind | – | 0 for an empty stack | count 0 to 8 |
| C12 | `func_8009CC18` (3; each after C11 answered not 0) | the top request | – | `None` unless the top request has a target; with `count` 0 the original reads before the block (the port panics) | count 1 to 8 |
| C13 | `func_8009CC90`; the init | `announced := 0`, `count := 0` | – | the requests keep their bytes | – |
| C14 | `func_8009CCA4`; `Player::set_control_lock(NONE)` (group 2) | `count`, `announced`; state timer 4 and the invulnerability's byte | nothing for an empty stack; `count -= 1`; if it is now 0: `Player::make_invulnerable` with the code's literal time, then `announced := 0` | the literal reaches the callee as a float (the decompilation shows its bit pattern) | count 0, 1, 2 |
| C15 | `func_8009CCFC`; `set_control_lock`, `set_control_lock_at` (group 2) | the request at `count`: the kind, `has_target := 0`, the target := zero; `count += 1` | – | the low byte of the kind; no test of the room (R-4.11: the port panics at eight, Q-4c3-12) | count 0 to 7 |
| C16 | `func_8009CD70`; group 2's `set_control_lock_at`, the `api`'s `func_800F8804` | the top request: `has_target := 1`; the target := the point, or zero for `None` | – | `has_target` is set also for `None`; [D] the original passes the point on in the register | count 1 to 8 |
| C17 | `func_8009CDE0`; C19 | writes `announced` | `send_interrupt` with the kind's code (kinds 1 to 4); accepted if the reply is `ACCEPTED`; any other kind counts as accepted without a call | `announced :=` the kind's low byte, only if accepted | kinds 0 to 5; reply 1 and 2 |
| C18 | `func_8009CEE8`; 4d (3) | `announced := 0` if `count` is not 0 | – | – | – |
| C19 | `func_8009CF04`; the lifecycle's update | the requests, `count`, `announced` | nothing for an empty stack; the kind in force is the top request's, or `LOCKED` if **any** request below `count` has that kind; if it differs from `announced`: C17 | – | a `LOCKED` request at the bottom, in the middle, none; in force equal to and different from `announced` |

Exceptions: none to O6 or O7. O8: `send_interrupt` (C17) runs a state's
hook, which may push or pop a lock; C17 stores `announced` after the call
through a fresh `player_mut` (the block may have changed, as in the
original, which reads the pointer again).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the block +0x48 (4 bytes) | game state | `ControlMaskStack` (T1) |
| the block +0x4C (1 byte) | game state | `DeathTrigger` (T2) |
| the block +0xF0 (0x84 bytes) | game state | `ControlLocks` (T3) |

## 4. Types (ids T…)

```rust
/// T1. +0x48: three masks and their count. A popped mask keeps its byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlMaskStack {
    pub masks: [ControlMask; ControlMaskStack::ROOM], // +0x00
    pub count: u8,                                    // +0x03 (raw: C3 wraps)
}
impl ControlMaskStack { pub const ROOM: usize = 3; }

/// T2. The byte of the block +0x4C [O2: closed; the four writers of C9
/// store literals, the one reader compares with one of them].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DeathTriggerState { Released = 0, Idle = 1, AwaitingCutsceneEnd = 2, Fired = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeathTrigger { pub state: DeathTriggerState }

/// T3. One request (0x10 bytes; +0x02, +0x03 are padding nothing writes [O10]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlLockRequest {
    pub kind: ControlLock, // +0x00
    pub has_target: bool,  // +0x01 [O1: the writers store 0 and 1, the reader tests]
    pub target: Vec3,      // +0x04
}
/// T3. +0xF0 (0x84 bytes; +0x82, +0x83 padding). A fixed array: a popped
/// request keeps its bytes and a push overwrites them field by field [O3].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlLocks {
    pub requests: [ControlLockRequest; ControlLocks::ROOM], // +0x00
    pub count: u8,                                          // +0x80
    pub announced: ControlLock,                             // +0x81
}
impl ControlLocks { pub const ROOM: usize = 8; }
```

Constants: `ControlMask::ALL` (the reset's seven bits; the single bits
are group 2's, 4c §7); `ControlLock::{NONE = 0, LOCKED = 1, LISTENING = 2,
WAITING = 3, FACING = 4}` (P for the last four, Q-4c3-7: `LOCKED` wins
over the top request, `FACING` is the kind `bs/rest` turns to the target
for). `Message` gets the constant for 0x96, `PLAYER_DIED` (P), in 4a's
block of message ids. Catalogue: `ControlMaskStack`, `DeathTrigger`,
`ControlLocks` (origins: the blocks; no struct of the headers).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1, F2 | `func_80091E10`, `func_80091EA0` | – | dropped (sizes) | – |
| F3 | `func_80091E18` | – | dropped (empty) | – |
| F4 | `func_80091E20` | `ControlMaskStack::reset(&mut self)` | ported (init step) | C1 |
| F5 | `func_80091E48` | `ControlMaskStack::push(&mut self, mask: ControlMask)` | ported | C2 |
| F6 | `func_80091E6C` | `ControlMaskStack::pop(&mut self)` | ported | C3 |
| F7 | `func_80091E80` | `ControlMaskStack::allows(&self, mask: ControlMask) -> bool` | ported | C4 |
| F8 | `func_80091EC8` | `reset_death_trigger<W: DeathBounds>(world: &mut W, player: PlayerSlot)` | ported (init step) | C5 |
| F9 | `func_80091EA8` | `release_death_trigger<W: DeathBounds>(world, player)` | ported (free step) | C6 |
| F10 | `func_80091EF0` | `signal_death<W: DeathBounds>(world, player)` | ported (`StateMachineWorld::signal_death`) | C7 |
| F11 | `func_80091F30` | `update_death_trigger<W: DeathBounds>(world, player)` | ported (update step) | C8 |
| F12 | `func_80091F74` | `fn set_death_trigger<W: DeathBounds>(world, player, state: DeathTriggerState)` (private) | ported | C9 |
| F13 | `func_80091FE4` | `fn no_cutscene<W: CutsceneWorld>(world: &mut W) -> bool` (private) | ported | C10 |
| F14 | `func_8009CC10` | – | dropped (size) | – |
| F15 | `func_8009CC18` | `ControlLocks::target(&self) -> Option<Vec3>` | ported | C12 |
| F16 | `func_8009CC68` | `ControlLocks::top(&self) -> ControlLock` | ported | C11 |
| F17 | `func_8009CC90` | `ControlLocks::reset(&mut self)` | ported (init step) | C13 |
| F18 | `func_8009CCA4` | `Player::pop_control_lock(&mut self)` (an `impl<W> Player<W>` block in `control_locks.rs`) | ported (level 2: the locks, the state timers, the invulnerability) | C14 |
| F19 | `func_8009CCFC` | `ControlLocks::push(&mut self, lock: ControlLock)` | ported | C15 |
| F20 | `func_8009CD70` | `ControlLocks::set_target(&mut self, target: Option<&Vec3>)` | ported | C16 |
| F21 | `func_8009CDE0` | `fn announce_control_lock<W: SendBounds>(world, player, lock: ControlLock)` (private) | ported | C17 |
| F22 | `func_8009CEE8` | `ControlLocks::announce_again(&mut self)` | ported | C18 |
| F23 | `func_8009CF04` | `update_control_locks<W: SendBounds>(world, player)`, with the private `ControlLocks::in_force(&self) -> ControlLock` | ported (update step) | C19 |

23 originals: 19 ported, 4 dropped. `DeathBounds` = `PlayersState +
ActorWorld + CutsceneWorld + TransitWorld` (Q-4c3-3 (a): `return_to_map`
is `TransitWorld`'s). F8 and F9 are world functions although
they store a literal state, because they go through C9 as the original
does; C9's calls happen only for `Fired`, so their bounds are never used
at run time (preferred: a reviewer may ask for a block method
`DeathTrigger::set` for the three other states; then F8 and F9 lose the
world).

Parameters: F5 and F7 take `ControlMask` (the callers pass literals of up
to seven bits; the original takes a word and, in F7, a mask beyond the
byte never matches) [O5, Q-4c3-6]. F19 takes `ControlLock` (the low byte
is stored). F16 answers `ControlLock::NONE` for an empty stack [O4: the
one test].

## 6. The cut

Three files: `control_mask.rs` (F1, F3 to F7), `death_trigger.rs` (F2, F8
to F13), `control_locks.rs` (F14 to F23). No function is over 30 lines.
The four arms of C17 are one `match` from the kind to its interrupt
(`InterruptId::CONTROL_LOCKED`, `_LISTENING`, `_WAITING`, `_FACING`;
`answers.md` §8) with `_ => None` for "no announcement, accepted" (the
original's `default:`).

## 7. Idioms

- C19's loop of the decompilation is "the top request's kind, or
  `LOCKED` if any request in use has it": `self.requests[..count].iter()
  .any(|request| request.kind == ControlLock::LOCKED)`, in ascending order
  (no call in the loop, so the order is not observable).
- C12, C16: "the request at `count` minus one" (the decompilation indexes
  from `count` with negative offsets).
- C3: `self.count = self.count.wrapping_sub(1)`.
- C9: write the early return for "the party has handled a death" first;
  the store is the last statement of both other paths.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| the byte +0x81 ("active type") | `announced`: the kind the running state was last told |
| the mapping's "lock request" | a **request** of the control locks (4c N12) |
| the mapping's "capability mask" | the **control mask** (4c N13) |
| death states 0 to 3 | `Released`, `Idle`, `AwaitingCutsceneEnd`, `Fired` |
| `func_8009CEE8` | `announce_again` (the next update tells the state the kind in force once more) |

## 9. For the specification and the adapter

- State: the three blocks; the masks and kinds as bytes with values
  beyond the named ones (masks 0 to 0xFF; kinds 0 to 5); `count` within
  the domains of §2; the death byte 0 to 3 (Q-4c3-6).
- C9: stubs `func_800F8B70` and `func_800F9104` are `Party` methods
  (level 3, under `allow`, with the party's byte as state);
  `func_80101238` is stage F's `broadcast` (a stub here: the actors are
  not the unit's; result 0 or not); `func_800A05DC` a stub;
  `func_800DB9B0` `"random_bool"`.
- C14: `func_8009BDAC` runs under `allow` (group 2's player method); the
  state timers and the invulnerability's block are state of the case.
- C17, C19: `func_8009E7C8` under `allow` with the state table's getter
  as the callback stub (`machine.md` §9), or a stub with the replies 1
  and 2: the porter chooses with group 3's `machine` unit ported first.
- Unit tests: the panics of C2, C4, C12 and C15; C3 at 0; C19 with a
  `LOCKED` request under two others.

## 10. Considered and rejected

- **`Vec<ControlMask>`, `ArrayVec<ControlLockRequest, 8>`** (the mapping's
  notes): popped entries keep their bytes and the oracle compares the
  whole block [O3]; C3's count wraps.
- **`target: Option<Vec3>` in a request:** a push writes the zero point
  beside `has_target = 0`, and `set_target(None)` a zero point beside
  `has_target = 1`; both bytes and the point are stored [O3].
- **`bool` for the death trigger, an `Option` state:** four states.
- **A newtype for the death byte:** no value beyond the four is written
  or tested [O2].
- **`ControlLocks::pop` as a block method:** the original makes the
  player invulnerable inside it (level 2).
- **`StateMachineWorld::return_to_map`** (4c §5.2.1's first place, assumed
  by this plan): Q-4c3-3 (a), the method is 4b-1's `TransitWorld`'s.

## 11. Open questions

`machine.md` §11: Q-4c3-3 (`return_to_map`), Q-4c3-6 (domains),
Q-4c3-7 (the kinds' names, `PLAYER_DIED`), Q-4c3-12 (the two panics).

## 12. Checks

- [x] All 23 functions read in full; each once in §5.
- [x] Stop points: none. Wraps: C3 (named); C2 and C15 add within the
      room or panic.
- [x] Thresholds: none (integer equality only).
- [x] No pointer into a table. Closed sets and flags: O1 (`has_target`),
      O2 (the death byte, the kinds), O4 (C11), O5 (F5, F7).
- [x] No `&mut` output (C12 returns `Option<Vec3>`: the original writes
      the point only when it answers 1, with no stop between).
- [x] Fixed capacities named (`ROOM` twice) with what happens when full.
- [x] Grep: `ControlMask`, `ControlLock`, `DeathTrigger` in the crates
      and `types.toml`: only 4c's declarations.
- [x] Declarations compile (`workers/p4c/g3/src/blocks.rs`, `decl.rs`).
- [ ] Not checked: `func_80091EC8` against the assembly (the
      decompilation writes through an uninitialised offset; read as "the
      byte := 0, then `Idle`", as the mapping's note does); the depth the
      game's callers can push the control mask to.
