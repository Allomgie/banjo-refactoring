# Plan: `state_machine` (the state timers) and `state_machine::timers` (the step timers) (from `core2/bastatetimer.c`, `overlays/ba/timer.c`; decomp `dd255b2`)

Read `machine.md` §0 first (the group's cut, how its functions are reached,
the questions Q-4c3-…).

## 1. Summary

Two sets of timers of a player. The ten **state timers** count down by
themselves once a frame (a lifecycle step) and keep their value of the
frame before, so that a reader can ask "did it fall through this time in
this frame"; two of them stand still while the actors may not notice the
player. The fifteen **step timers** are stepped by whoever uses one, up or
down, and keep the value before the last step.

Shape: two blocks with accessors (level 1). The one world function is the
state timers' update, which asks `is_noticeable` and the frame's delta and
then calls the block's `count_down`. The step timers take the delta as a
parameter (Q-4c3-13).

## 2. Contract (ids C…)

No stop point (float comparisons and subtractions only), no wrap, no
random draw in any row. A timer id outside the block panics, where the
original reads beside it (Q-4c3-6).

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `bastatetimer_get`, `_getPrevious` (7, 3 callers) | `now`, `previous` | – | – | – |
| C2 | `bastatetimer_isActive`, `_isDone` (3, 13) | `now` | – | compared with 0.0 (-0.0 counts as 0) | 0.0, -0.0, the smallest positive |
| C3 | `bastatetimer_isAt` (2) | `now`, `previous` | – | `now < time && time <= previous` | `time` equal to `now`, to `previous`, one ulp either side |
| C4 | `bastatetimer_set`, `_clear` (13, 9) | writes `now`, then `previous` | – | `clear` is `set` with 0.0 | – |
| C5 | `bastatetimerlist_init`; the lifecycle | all ten timers | – | `now`, `previous` 0.0; the hold flag 1 for the timers 2 and 3, else 0 (the matching build; the mapping's note) | – |
| C6 | `bastatetimerlist_update`; the lifecycle | all ten timers | `LifecycleWorld::is_noticeable(player)`, then the frame's delta (`EngineWorld::frame_time`, direct) | per timer in ascending order: `previous := now`, always; then, if `now` is not 0 and not (hold flag set and the player not noticeable): `now -= delta`, and a negative result becomes 0.0 | `now` equal to `delta` (0 exactly), one ulp above and below; the stub true and false; the hold flag 0 and 1 |
| C7 | `batimer_get`, `batimer_set` (24, 70) | `now`; `set` writes `previous`, then `now` | – | – | – |
| C8 | `batimer_incrementBy` (2), `batimer_increment` (1) | `previous := now; now += delta` | `increment`: the frame's delta | – | – |
| C9 | `batimer_decrement` (56) | `previous := now`; if `now` is 0: false, nothing more; else `now := max(0, now - delta)` (`bt_core`'s `max`, operands in this order), true if `now` is then 0 | the frame's delta, only when `now` is not 0 | – | `now` 0; `now` equal to the delta; below it |
| C10 | `batimer_isAt_falling`, `_rising` (1, 1) | both | – | falling: `time <= previous && now < time`; rising: `previous <= time && time < now` | as C3 |
| C11 | `batimer_isLessThan`, `_isGreaterThan`, `_isNonzero`, `_isZero` (1, 1, 3, 18) | `now` | – | strict comparisons; 0.0 as C2 | `time` equal to `now` |

Exceptions: none to O6. O7: `StateTimers::count_down` replaces the loop
body of C6; it has no call inside, so the order of the two up-calls
before it is the original's.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the block +0x3C (`BaStateTimerList`, ten timers of 0xC bytes) | game state | `StateTimers` (T1) |
| the block +0x13C (`BaTimer`: two arrays of fifteen floats) | game state | `StepTimers` (T2) |

## 4. Types (ids T…)

```rust
/// T1. One state timer (0xC bytes; +0x09 to +0x0B are padding that nothing
/// writes: no field [O10]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateTimer {
    pub now: f32,                 // +0x00
    pub previous: f32,            // +0x04
    /// +0x08: the timer stands still while the actors may not notice the
    /// player [O1: the one writer stores 0 or 1, the one reader tests].
    pub holds_while_hidden: bool,
}
/// T1. +0x3C.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateTimers { pub timers: [StateTimer; PlayerStateTimerId::COUNT] }

/// T2. +0x13C: two arrays coupled by the timer's id, kept as the original
/// has them (the adapter maps each one to one).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepTimers {
    pub now: [f32; StepTimers::COUNT],      // +0x00
    pub previous: [f32; StepTimers::COUNT], // +0x3C
}
impl StepTimers { pub const COUNT: usize = 15; }
```

`PlayerStateTimerId` (4c T12) gains, in its `impl` block:
`CARRY_COOLDOWN` 0 (P, Q-4c3-7: `answers` tests it, its setter is not in
the group), `WADING_BOOTS` 2 and `TURBO_TRAINERS` 3 (the header's
`LONGLEG` and `TURBO_TALON`; `form_data` tests them and they are the two
held timers of C5). `StepTimerId` (4c T13) gets no constant here: the
group steps none. Catalogue: `StateTimers` (origin `BaStateTimerList`;
alias `BaStateTimerX` for the element), `StepTimers` (origin `BaTimer`;
the catalogue's `Timers` renamed, 4c §4.1).

## 5. Functions (ids F…)

Methods take `&self` unless shown; all fixed (F3 to F9, F15, F16 are 4c
§5.4.1's).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `bastatetimerList_getSize` | – | dropped (size, D-20) | – |
| F2 | `bastatetimerlist_free` | – | dropped (empty) | – |
| F3, F4 | `bastatetimer_get`, `_getPrevious` | `StateTimers::get`, `previous(timer: PlayerStateTimerId) -> f32` | ported | C1 |
| F5, F6 | `bastatetimer_isActive`, `_isDone` | `is_active`, `is_done(timer) -> bool` | ported | C2 |
| F7 | `bastatetimer_isAt` | `is_at(timer, time: f32) -> bool` | ported | C3 |
| F8, F9 | `bastatetimer_set`, `_clear` | `set(&mut self, timer, time: f32)`, `clear(&mut self, timer)` | ported | C4 |
| F10 | `bastatetimerlist_init` | `StateTimers::reset(&mut self)` | ported (a lifecycle step) | C5 |
| F11 | `bastatetimerlist_update` | `update_state_timers<W: PlayersState + LifecycleWorld + EngineWorld>(world: &mut W, player: PlayerSlot)`, with the helper `StateTimers::count_down(&mut self, delta: f32, hidden: bool)` | ported (a lifecycle step) | C6 |
| F12 | `batimer_get_size` | – | dropped (size) | – |
| F13 | `batimer_incrementBy`, `batimer_increment` | `StepTimers::count_up(&mut self, timer: StepTimerId, delta: f32)` | merged: `increment` is `incrementBy` with the frame's delta, which the caller passes | C8 |
| F14 | `batimer_decrement` | `StepTimers::count_down(&mut self, timer, delta: f32) -> bool` (P4-11: 4c-6's `decrement(timer) -> bool` is this method, with the delta, Q-4c3-13) | ported | C9 |
| F15, F16 | `batimer_get`, `batimer_set` | `StepTimers::get(timer) -> f32`, `set(&mut self, timer, value: f32)` | ported | C7 |
| F17, F18 | `batimer_isAt_falling`, `_rising` | `fell_through`, `rose_through(timer, time: f32) -> bool` | ported | C10 |
| F19 to F22 | `batimer_isLessThan`, `_isGreaterThan`, `_isNonzero`, `_isZero` | `is_below`, `is_above(timer, time: f32) -> bool`; `is_running`, `is_zero(timer) -> bool` | ported | C11 |

23 originals: 18 ported, 2 merged into one, 3 dropped. (`machine.md`
Q-4c3-13 refers to F13 and F14.)

`count_down` (F14) returns `bool` [O13 for the callers' stubs does not
apply: it is called directly]. The caller of F13 and F14 reads the delta
first: `let delta = world.frame_time().delta();`.

## 6. The cut

Two files by the mapping's modules: `state_machine/state_timers.rs` (F1 to
F11) and `state_machine/timers.rs` (F12 to F22). No function is over 20
lines. The two sets stay two types: ten against fifteen timers, a hold
flag against none, counting by themselves against being stepped, and
`is_at` against two edge tests (the mapping's "one generic `TimerList<N>`"
would hide these; §10).

## 7. Idioms

- C6: `for timer in &mut self.timers` in ascending order, as the
  original; `previous` is stored for every timer before the test.
- C6's "controllable" of the decompilation is "not noticeable"; the
  parameter of the helper is `hidden`.
- C9: `bt_core::math::scalar`'s `max` (`func_800F0E00`) with 0.0 as the
  first operand.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `BaStateTimer::unk8`, `pause` | `holds_while_hidden` |
| `BaTimer::unk0`, `unk3C` | `now`, `previous` |
| `batimer_isAt_falling` / `_rising` | `fell_through` / `rose_through` |
| the two sets | **state timers**, **step timers** (4c N17) |

## 9. For the specification and the adapter

- State: the two blocks as arrays of the layouts of §4; for T1 the hold
  flag as a byte with the values 0 and 1 (a 2 is outside `bool`'s domain;
  the init is the only writer).
- C6: stub `func_800F424C` (`"random_bool"`); the frame time is state
  (`bt_core::time`, under `allow`); specials of the row.
- C8, C9: the adapter reads the frame's delta from the frame time of the
  case and passes it; for `batimer_incrementBy` the argument.
- Thresholds: C3, C10, C11 with `time` on the bound and one ulp either
  side; C2 with -0.0.
- Unit tests: the panic for a timer id beyond the block; `count_down`
  with a hold flag and `hidden`.

## 10. Considered and rejected

- **One generic `TimerList<N>` with a `Countdown` of `bt_core::time`**
  (the mapping's note): the two sets differ in every operation but `get`
  and `set` (§6).
- **`Vec<StateTimer>`, an enum for the ten ids:** a fixed block; the ids
  are 4c's newtype (T12), named by the groups that set them.
- **A world function for `batimer_decrement`:** Q-4c3-13.
- **`Option<f32>` for "not running":** 0.0 is the value the original
  tests, and -0.0 counts as it.

## 11. Open questions

`machine.md` §11: Q-4c3-6 (the ids' domain), Q-4c3-7 (`CARRY_COOLDOWN`),
Q-4c3-13.

## 12. Checks

- [x] All 23 functions read in full; each once in §5.
- [x] Stop points and wraps: none (checked per function).
- [x] Thresholds: C2, C3, C6, C9 to C11 with specials (§9).
- [x] No pointer into a table. Flags: O1 (the hold flag). No `&mut`
      output.
- [x] Grep: no `Countdown`, `StateTimers` or `StepTimers` type in the
      crates; `StateTimers` and `Timers` in `mapping/types.toml` (the
      catalogue's entries: used, the second renamed). Not looked at:
      whether `bt_core::time`'s countdown function (`func_800D9078`, 4c
      §5.2.2) computes what C6's loop body does.
- [x] Declarations compile (`workers/p4c/g3/src/blocks.rs`, `decl.rs`).
- [ ] Not checked: the hold flag's reading against the assembly of the
      non-matching alternative (the matching form is planned, as the
      mapping says).
