# Plan: `state_machine`, the interrupt's arguments, the queue and the senders (from `core2/1E72EA0.c` (18 functions), `core2/1ECE0B0.c` (32); decomp `dd255b2`)

Read `machine.md` §0 first.

## 1. Summary

The sending side of an interrupt. A sender fills the fields of the
player's interrupt block that the code needs (two floats, a position, a
marker, three words), then calls `send_interrupt`; the running state's
hook reads them. Five interrupts a state cannot take now wait in a queue
with a copy of their arguments and are sent again, one per frame. The 32
functions of `1ECE0B0.c` are the senders the rest of the game calls by
slot: the plain ones (a code and one or two arguments) and the named ones
(a hit, a push, a throw, an item, a transformation), and two that put the
player into its resting state.

Shape: `Interrupt` is a block with level-1 accessors and the queue's two
halves; every sender is a world function `fn(world, player, …)` with the
bound `SendBounds` that writes the arguments through one `player_mut`
borrow and then calls `send_interrupt` (direct, same module).

## 2. Contract (ids C…)

No stop point, no wrap and no random draw in any row. Every sender stores
its arguments **in the order given** and then sends; nothing clears the
other arguments (4c §6.2). "accepted" is `reply == ACCEPTED`.

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_80099A34`, `A40`, `A4C`, `A58`, `A64`, `A70`, `A7C` (7 to 13 callers each, 4d's hooks) | one argument | – | the marker and the words as stored | – |
| C2 | `func_8009ACF4`, `AD04`, `AD14`, `AD20`, `AD2C`, `AD38`, `AD44` (the senders; `subsystems::dialog` twice) | one argument | – | [D] `AD14`, `AD20`, `AD44` are K&R and take the value in the caller's register | – |
| C3 | `func_8009AC6C`; the lifecycle's init | word 0 := 0, the marker := none, the position := zero, the five queued codes := 0 | – | the two floats, the words 1 and 2, `unknown_24` and the queued arguments keep their bytes | – |
| C4 | `func_8009989C`; `answer_interrupt_later` | the queue | – | nothing if an entry holds the code already (all five are looked at, also for the code 0: a free entry "holds" 0); else the first free entry takes the code, then word 0, float 0, float 1, the marker, the position, in this order; the entry's words 1 and 2 keep their bytes [O10]; nothing when all five are taken | a full queue; the code queued already in the last entry; code 0 |
| C5 | `func_80099970`; the lifecycle's update | the queue, the arguments, the state block | for the first entry in use (ascending): float 0, float 1, the marker, word 0, the position are copied back, in this order; the entry's code := 0; `send_interrupt(code)` | the entry is freed before the send; one entry per call | an empty queue; two entries in use |
| C6 | `func_800F7B9C` (64 callers) | – | `send_interrupt` | the reply passes through [D: declared `void`] | – |
| C7 | `func_800F7C58` (13), `func_800F78C8` (cutscene: the code 0x17) | word 0 | send | [D] the reply is the result (`func_800F7E3C` tests it) | – |
| C8 | `func_800F7C9C` (2) | word 0, word 1 | send | – | – |
| C9 | `func_800F7C0C` (14) | float 0 | send | – | – |
| C10 | `func_800F7CF4` (10) | position | send | – | – |
| C11 | `func_800F7D38` (2) | position, float 0 | send | – | – |
| C12 | `func_800F7D90` (4) | position, word 0 | send | – | – |
| C13 | `func_800F7BC8` (9) | marker | send | – | – |
| C14 | `func_800F7664` (3) | word 0 (item), word 1 (amount) | send `GIVE_ITEM` | no result | – |
| C15 | `func_800F798C` (2), `func_800F796C` (4: the same with the literal 1) | word 0 (kind), word 1 (side) | send `HIT`; accepted | – | – |
| C16 | `func_800F79DC` (8); `func_800F7A2C` (4) | word 0, then the marker; word 0, then the position | send `HIT_FROM_MARKER`; `HIT_FROM_POINT`; accepted | – | – |
| C17 | `func_800F76B0` (2); `func_800F7700` (5) | word 0, then the marker; word 0, then the position | send `PUSHED_FROM_MARKER`; `PUSHED_FROM_POINT`; accepted | – | – |
| C18 | `func_800F7750`, `func_800F7844` (2), `func_800F77E8` (8), `func_800F7814` (1) | float 0 (speed), float 1 (fall), word 0 := the code's literal, the position | send `THROWN`, or `THROWN_HARD` for the hard form; accepted | `77E8` and `7814` pass the code's two literals (`DEFAULT_THROW_SPEED`, `DEFAULT_THROW_FALL`); [D] `77E8` returns the callee's result | hard false and true |
| C19 | `func_800F7B1C`, `func_800F7AF4` (no caller in the game: the defaults) | as C18 with another literal word | send `KNOCKED_AWAY`; accepted | – | – |
| C20 | `func_800F78EC` (2: the bubble elevator, the cannon) | as C18 | send `FIRED`; accepted | – | – |
| C21 | `func_800F7874` (2: a switch, Mumbo's pad) | the position, then the marker | send `WALK_TO_ACTOR`; accepted | – | – |
| C22 | `func_800F7A7C` (4) | word 2 (the first argument), word 0 (the second), word 1 (the third), the position | send `SHOT`; accepted | the default answer subtracts **word 0** from the health and puts word 2 into its message (`answers.md` C10): the second argument is the damage, the first the shooter. 4c §5.2.1 names the second `kind` and the third `damage`; F34 keeps that plan's order of parameters and names them by the answer | – |
| C23 | `func_800F7DE8` (the `api`) | word 0, then the marker | send the code 0x48; accepted | – | – |
| C24 | `func_800F7E3C` (3) | C7 with `HURT_SOUND` | accepted | – | – |
| C25 | `func_800F8730` (the `api`) | the common block's wanted transformation (the argument's low byte) | `CommonState::set_wanted_transformation`; send `TRANSFORM`; if accepted and the player's transformation differs from the argument: `TransitWorld::restart_as(argument)` | the transformation is read after the send; [D] the setter takes the argument from the register | accepted or not; the transformation equal or not |
| C26 | `func_800F87A4` (the `api`) | the carried marker, the state's traits | only if the player carries something (`Carry::held`) and its state has `CARRYING`: send `USE_CARRIED`; accepted. Else false without a send | – | the four combinations |
| C27 | `func_800F608C` (16), `func_800F604C` | the handover's arrival | way 1: `set_state(arrival_resting_state)`. Ways 2 to 5: `PlayerHandover::set_arrival(a)` with the arrival 4, 3, 2, 5; `arrival_resting_state`; `set_state`; `set_arrival(1)`. Any other way: nothing | the arrival is set before the look-up reads it, and set to 1 after the change of state | ways 0 to 6 |
| C28 | `func_800F521C` (the `api`) | the control locks | `arrival_resting_state`; `set_state`; `Player::set_control_lock(lock)` | [D] the lock reaches the callee in the register | lock 0 (a pop) and 1 to 4 |

Exceptions: none to O6 or O7. O8: `send_interrupt` runs a hook that may
change any block; after it a sender reads only the reply (through
`send_interrupt`'s result) and, in C25, the transformation again.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the block +0xC0 (`BaUnknownC0`, 0xF0 bytes) | game state | `Interrupt` (T1), with 4c's `InterruptArgs` and `QueuedInterrupt` (T10) |
| +0x24 of the block | unknown | `unknown_24: u32`: no function of the group touches it and no use was found in `src/` (the same search as `machine.md` §3) \[A\] |

## 4. Types (ids T…)

```rust
/// T1. +0xC0, 0xF0 bytes (4c §3.2 declares it; the group completes it).
#[derive(Clone, Debug, PartialEq)]
pub struct Interrupt {
    pub args: InterruptArgs,                             // +0x00 (4c T10)
    pub unknown_24: u32,                                 // +0x24
    pub queue: [QueuedInterrupt; Interrupt::QUEUE_ROOM], // +0x28; an entry with the code 0 is free
}
impl Interrupt { pub const QUEUE_ROOM: usize = 5; }
```

`InterruptArgs::marker` is `Option<MarkerId>` (4c T10) [O4: the one test
is "the word is 0"; the adapter maps the pointer]. The queue stays a fixed
array [O3: a freed entry keeps its arguments, and C4 leaves two words of
the new entry as they were]. Constants: `DEFAULT_THROW_SPEED`,
`DEFAULT_THROW_FALL` (`f32`, the two literals of C18 and C19; in
`requests.rs`). Catalogue: `Interrupt` (origin `BaUnknownC0`; aliases
`Sub`, `Akteur`, `QueueEntry` of `1E72EA0.c`).

## 5. Functions (ids F…)

`W: SendBounds` (= `PlayersState + StateTableWorld`) unless shown; every
sender starts `fn name<W: …>(world: &mut W, player: PlayerSlot, …`. All
fixed; the names of F20 to F38 that 4c §5.2.1 lists are that plan's.

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_800995B0` | – | dropped (size) | – |
| F2 | `func_80099A34`, `func_80099A40` | `Interrupt::value(&self, index: usize) -> f32` | merged (two getters of one array) | C1 |
| F3 | `func_80099A4C` | `Interrupt::marker(&self) -> Option<MarkerId>` | ported | C1 |
| F4 | `func_80099A58`, `A64`, `A70` | `Interrupt::word(&self, index: usize) -> i32` | merged | C1 |
| F5 | `func_80099A7C` | `Interrupt::position(&self) -> Vec3` | ported [O6: a plain copy] | C1 |
| F6 | `func_8009ACF4`, `AD04` | `Interrupt::set_value(&mut self, index: usize, value: f32)` | merged | C2 |
| F7 | `func_8009AD14` | `Interrupt::set_marker(&mut self, marker: Option<MarkerId>)` | ported | C2 |
| F8 | `func_8009AD20`, `AD2C`, `AD38` | `Interrupt::set_word(&mut self, index: usize, value: i32)` | merged | C2 |
| F9 | `func_8009AD44` | `Interrupt::set_position(&mut self, position: &Vec3)` | ported | C2 |
| F10 | `func_8009AC6C` | `Interrupt::reset(&mut self)` | ported (init step) | C3 |
| F11 | `func_8009989C` | `Interrupt::queue(&mut self, interrupt: InterruptId)`; `StateMachineWorld::queue_interrupt` for the outside (R-outside) | ported | C4 |
| F12 | `func_80099970` | `replay_queued_interrupt(world, player)`, with the private `Interrupt::take_queued(&mut self) -> Option<InterruptId>` (copies the arguments back, frees the entry) | ported (update step) | C5 |
| F19 | `func_800F7B9C` | `machine`'s `send_interrupt` | merged with its callee (R-facade) | C6 |
| F20 | `func_800F7C58`, `func_800F78C8` | `send_interrupt_with_word(…, interrupt: InterruptId, word: i32) -> InterruptReply` | merged: `78C8` is the call with `CUTSCENE_WORD` (the code 0x17) | C7 |
| F21 | `func_800F7C9C` | `send_interrupt_with_words(…, interrupt, first: i32, second: i32) -> InterruptReply` | ported | C8 |
| F22 | `func_800F7C0C` | `send_interrupt_with_value(…, interrupt, value: f32) -> InterruptReply` | ported | C9 |
| F23 | `func_800F7CF4` | `send_interrupt_at(…, interrupt, position: &Vec3) -> InterruptReply` | ported | C10 |
| F24 | `func_800F7D38`; `func_800F7D90` | `send_interrupt_at_with_value(…, interrupt, position, value: f32)`; `send_interrupt_at_with_word(…, interrupt, position, word: i32)`, both `-> InterruptReply` | ported (two items) | C11, C12 |
| F25 | `func_800F7BC8` | `send_interrupt_from(…, interrupt, marker: Option<MarkerId>) -> InterruptReply` | ported | C13 |
| F26 | `func_800F7664` | `give_item(…, item: i32, amount: i32)` | ported | C14 |
| F27 | `func_800F798C`, `func_800F796C` | `hit(…, kind: i32, side: i32) -> bool` | merged: `796C` is the call with the side 1 | C15 |
| F28 | `func_800F79DC`; `func_800F7A2C` | `hit_from_marker(…, kind: i32, marker: Option<MarkerId>) -> bool`; `hit_from_point(…, kind: i32, point: &Vec3) -> bool` | ported (two items) | C16 |
| F29 | `func_800F76B0`; `func_800F7700` | `push_from_marker(…, kind, marker) -> bool`; `push_from_point(…, kind, point) -> bool` | ported (two items) | C17 |
| F30 | `func_800F7750`, `7844`, `77E8`, `7814` | `throw_from(…, point: &Vec3, speed: f32, fall: f32, hard: bool) -> bool` | merged: three thin wrappers of `7750` (the defaults, the hard form) | C18 |
| F31 | `func_800F7B1C`, `func_800F7AF4` | `knock_from(…, point: &Vec3, speed: f32, fall: f32) -> bool` (P) | merged; `7AF4` has no caller in the game (decomp `dd255b2`) | C19 |
| F32 | `func_800F78EC` | `fire_to(…, target: &Vec3, speed: f32, fall: f32) -> bool` (P for the two floats) | ported | C20 |
| F33 | `func_800F7874` | `call_to_actor(…, actor: Option<MarkerId>, point: &Vec3) -> bool` | ported | C21 |
| F34 | `func_800F7A7C` | `shoot(…, shooter: i32, damage: i32, kind: i32, from: &Vec3) -> bool` (the types and their order are 4c's; the two names are exchanged, C22) | ported | C22 |
| F35 | `func_800F7DE8` | `interrupt_48(…, marker: Option<MarkerId>, word: i32) -> bool` (4c's placeholder; Q-4c3-7) | ported | C23 |
| F36 | `func_800F7E3C` | `request_hurt_sound(…, sound: i32) -> bool` | ported | C24 |
| F37 | `func_800F8730` | `transform<W: SendBounds + TransitWorld>(…, transformation: TransformationId) -> bool` | ported | C25 |
| F38 | `func_800F87A4` | `held_item_ready(…) -> bool` | ported | C26 |
| F39 | `func_800F608C`, `func_800F604C` | `force_state<W: SendBounds>(…, way: i32)`, with the private `rest_with_arrival(world, player, arrival: i32)` for `604C` | ported (two items) | C27 |
| F40 | `func_800F521C` | `rest_and_lock<W: SendBounds>(…, lock: ControlLock)` | ported | C28 |

(F13 to F18 are not used.) 50 originals: 1 dropped; 7 getters and 7
setters as 8 items; 1 merged with its callee; 31 senders as 23 items and
one private helper. `force_state`'s `way` stays an `i32` [O5: 4c fixes
the signature; the ways are a `match` on 1 to 5 with `_ => {}` stated as
"the original does nothing for another way"].

**For `StateMachineWorld` (4c §5.2.1), by the functions above:** `hit`
with `HitSource` is F27 (`HitSource::Unlocated { side }`) and F28
(`Marker`, `Point`) (Q-4c3-4, APPLY_DECISIONS #4), `push` is F29 (it
takes `Marker` and `Point`; the concrete `World` panics on `Unlocated`); `throw_from` is
F30; new by R-up, each with the function's name and signature:
`send_interrupt_with_words`, `send_interrupt_at_with_value`,
`send_interrupt_at_with_word`, `knock_from`, `fire_to`, `call_to_actor`,
`request_hurt_sound`.

## 6. The cut

Two files. `interrupt.rs`: the block, F2 to F12. `requests.rs`: the
senders, in the order of §5: the plain ones (F20 to F25), the named ones
(F26 to F38), the two resting ones (F39, F40). No function is over 20
lines.

The repeated block "store one to four arguments, send" (23 times) is
**not** a helper with optional arguments: each sender is three to six
lines, the stores differ in fields and order, and a builder would hide
both (REVIEW_CRITERIA §5, copies that differ). One private helper
(preferred): `accepted(reply: InterruptReply) -> bool` is
`InterruptReply::is_accepted` (4c T9); use that.

## 7. Idioms

- A sender: `{ let args = &mut world.player_mut(player).interrupt; … }`
  for the stores, then `send_interrupt(world, player, CODE)`.
- C4: two passes over the five entries, as the original: "is the code
  queued", then "the first free entry"; `iter().any` and
  `iter_mut().find`, ascending.
- C5: `take_queued` returns the code of the first entry in use after it
  has copied the arguments and freed the entry; the world function then
  sends. The borrow ends before the send.
- C27: the four arrivals are literals of the code; group 2 names
  `PlayerHandover`'s arrival values (4c §5.4.1), and the porter uses those
  constants.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `unk0`, `unk4` / `unk18`, `unk1C`, `unk20` of the block | `args.values[0..2]` / `args.words[0..3]` (4c T10) |
| the 0x28-byte entries at +0x28 | the **queue**; an entry is **in use** or **free** |
| `func_800F7750`'s fifth argument | `hard`: the stronger of the two throws (the code `THROWN_HARD`) |
| `func_800F798C`'s third argument | `side` (P): the answer stores it into the common block's byte +0x2B after the hit's origin (`answers.md` C4) |
| `func_800F608C`'s second argument | `way`: at once, or with one of four arrivals of the handover set for the change of state |

The interrupts' constants: `answers.md` §8.

## 9. For the specification and the adapter

- State: the roster with one player (C25: its common block; C26: the
  carry block and the state table; C27, C28: the handover, the party and
  what `arrival_form_profile` reads, `form_data.md` C2); the block
  `Interrupt` as a layout: the arguments, `unknown_24`, five entries of
  (arguments, code). The marker is a pointer to an object of the case or
  NULL.
- Every sender: `func_8009E7C8` under `allow`, the state's interrupt
  getter and hook as callback stubs (`machine.md` §9); the hook's stub
  leaves the reply 1, and a second specification file per sender with a
  hook that goes on in `func_8009E830` with the reply 2 covers
  "accepted".
- R-facade (4c §9): the 32 originals take the slot; each has its own
  entry and the roster holds the player's object.
- C4: specials of the row; C5: an entry in use at each of the five
  places.
- C25: stub `_surestart_entrypoint_0` (logged with the argument).
- C27, C28: `_badata_entrypoint_35` and `bs_setState` under `allow`;
  C28's `func_800F457C` under `allow` (group 2's).
- Unit tests: C4 with a full queue; C5 leaves the second entry.

## 10. Considered and rejected

- **An `Interrupt` enum with payload, a sender that returns the
  arguments** (the mapping's notes, ARCHITECTURE §4.2): 4c §10.
- **One `send(world, player, interrupt, args: InterruptArgs)`:** a sender
  stores only some fields and the others keep the last interrupt's
  values, which the hooks read [O3].
- **`VecDeque` for the queue:** entries are found by "first free", not
  by age, and freed entries keep their bytes [O3, O10].
- **`hit` and `push` as one function with `HitSource`:** five originals
  with five entry points; the enum is the trait method's (Q-4c3-4).
- **`force_state(way: RestArrival)`:** 4c §5.2.1 fixes `way: i32`, and
  sixteen callers of wave 5 pass a number.

## 11. Open questions

`machine.md` §11: Q-4c3-4, Q-4c3-7 (the (P) names of §5 and §8); both
answered (2026-11-18, APPLY_DECISIONS #4, #5).

## 12. Checks

- [x] All 50 functions read in full; each once in §5.
- [x] Stop points and wraps: none (stores and calls only; checked).
- [x] No threshold comparison.
- [x] Pointers: the marker [O4, `MarkerId`]; no table.
- [x] Sentinels and flags: O4 (the marker, a free entry's code 0), O5
      (`way`), O13 does not apply (the senders are called directly or are
      methods of 4c's trait).
- [x] No `&mut` output; no signature over seven parameters.
- [x] Grep: `Interrupt`, `InterruptArgs` (4c's), `MarkerId` (stage F).
- [x] Declarations compile (`workers/p4c/g3/src/blocks.rs`, `decl.rs`).
- [ ] Not checked: the [D] results of C6, C7 and C18 against the
      assembly (C7's is confirmed by its caller `func_800F7E3C`); the
      callers' argument values in wave 5 (kinds and items are passed on
      as words).
