## Findings: bt_core::time (from core1/1E29B60.c, core1/1E2C940.c, core2/1EA0690.c, core2/1EA1DA0.c, core2/1EB2840.c, core2/1ECA640.c)

Ported: 39 of the 40 functions the mapping gives to `bt_core::time`, in
`crates/bt-core/src/time.rs`, every item with its `#[doc(alias)]`. The
fortieth, `func_800CA174` (re-bases the queue's vector after a heap
defragmentation), is not ported: Rust never moves the memory behind a `Vec`
(ARCHITECTURE §5), so its mapping target should be `none::replaced_by_std`, like
`func_800C7150` in the same family. Nothing is deferred: no function calls above
`bt_core`, and the timed-call callbacks are function pointers that the game
supplies.

The module is six owned structs, one per group of globals (R-4.1), and the
free functions `countdown_step` and `seconds_to_frames`:

| Struct | Globals | Functions |
|---|---|---|
| `FrameCounter` | `D_800459C8` | `func_8001210C`, `func_8001211C`, `func_80012128` |
| `FramePacing` | `D_8007913C`, `D_80078F64` | `func_80015178`, `func_80015184`, `func_80014F4C` |
| `FrameTime` | `D_8012C760`, `D_8012C764` | the 14 functions of `core2/1EB2840.c` (`seconds_to_frames` is the one that touches no state) |
| `FrameThrottle` | `D_8012AAD0`, `D_8012AAE0` | `func_800C70F0`, `func_800C710C`, `func_800C7170`, `func_800C718C` |
| `TimedQueue<C>`, `TimedCall<C>` | `D_8012AB60` (with the clock `D_8012AB64`) | 14 of the 15 functions of the queue in `core2/1EA1DA0.c` |
| `countdown_step` | none | `func_800F1574` |

Status: the specification covers all 39 with 49 entries (decomp `dd255b2`, as
built locally): 24963 cases, 19200 populated-queue cases, 34 traps, 0 mismatches. Mapping:

| TU | Status | Why |
|---|---|---|
| `core2/1EB2840.c` | `verified` | all 14 functions ported and compared |
| `core2/1ECA640.c` | `verified` | its last function is compared; the other 34 are `bt_core::math::scalar` and `angle` (the coordinator keeps it `in_progress` if any of those is not verified) |
| `core1/1E29B60.c`, `core1/1E2C940.c`, `core2/1EA0690.c`, `core2/1EA1DA0.c` | `in_progress` | the other functions belong to `bt_game::session`, `bt_platform`, `bt_game::subsystems::progress`, `bt_render` and `bt_game::subsystems::cutscene` |

The TU kind of `core2/1EA1DA0.c` is `command_list` (the lights and
transitions); the 14 functions here are compared as `snapshot`, which needs a
per-function override in the mapping.

## Design

- **State is owned, constructed from parts.** `FrameCounter`, `FramePacing`,
  `FrameTime`, `FrameThrottle` and `TimedQueue` have private fields, a `new()`
  with the values of the original's bss (zero), `from_parts(...)` to load a
  state, and the original functions as methods. `FramePacing::new()` is the
  exception: it is the state the video set-up leaves (2 retraces per frame, 1 in
  the last), because the original's `func_80014FE8` sets both before any frame
  reads them.
- **The delta time reaches other modules as a number.** `FrameTime::delta()`
  (`func_800D8FF8`, 295 users) is a `f32`; a later module takes `dt: f32` or a
  `&FrameTime`. The owner of the frame calls `FrameTime::update(retraces)` once
  per frame (`func_800D8FA0`), with `FramePacing::retraces_last_frame()` or a
  value the platform layer chooses (ARCHITECTURE B-4).
- **The timed-function queue keeps the original's calling convention.**
  `TimedCall<C>` is a function pointer taking the game context and 0 to 5 raw
  32-bit words, or a block of 0x50 bytes; `TimedQueue<C>::schedule(delay, call)`
  is `func_800C9750` and its six wrappers; `TimedCall::run` is
  `func_800C986C`. The rust note of the mapping suggested
  `Box<dyn FnOnce(&mut Game)>`; the function pointer and words keep an entry
  comparable with the original's bytes and make the wrappers of the cutscene
  module (`func_800C9974` to `func_800C9F48`) direct calls of `schedule`. A
  closure variant can be added later without changing the queue.
- **Re-entrancy.** A callback that runs after its entry has left the queue may
  queue more calls or clear it. `TimedQueue::advance` and `pop_due` (and
  `pop_front`) are the two halves of `func_800CA0A8` and one step of
  `func_800C9FD0`, so a context that owns the queue runs its calls with a
  `while let` loop; `run_due` and `flush` are the same for callers whose
  callbacks leave the queue alone. The rumble envelopes
  (`func_80018854`, `func_800189A8`, deferred in `bt_input`) call
  `schedule` with `TimedCall::FourArgs`.

## Per function

| Original | Rust | Cases | Populated-queue cases | Traps | Mismatches |
|---|---|---:|---:|---:|---:|
| `func_8001210C` | `FrameCounter::masked` | 506 | - | 0 | 0 |
| `func_8001211C` | `FrameCounter::frames` | 500 | - | 0 | 0 |
| `func_80012128` | `FrameCounter::reset` | 500 | - | 0 | 0 |
| `func_80014F4C` | `FramePacing::retraces_last_frame` | 500 | - | 0 | 0 |
| `func_80015178` | `FramePacing::set_min_retraces` | 506 | - | 0 | 0 |
| `func_80015184` | `FramePacing::min_retraces` | 500 | - | 0 | 0 |
| `func_800C70F0` | `FrameThrottle::mark_fired` | 504 | - | 0 | 0 |
| `func_800C710C` | `FrameThrottle::try_fire` | 504 | - | 0 | 0 |
| `func_800C7170` | `FrameThrottle::reset` | 500 | - | 0 | 0 |
| `func_800C718C` | `FrameThrottle::advance` | 500 | - | 0 | 0 |
| `func_800C9750` | `TimedQueue::schedule (no args)` | 500 | 1200 | 0 | 0 |
| `func_800C9750` | `TimedQueue::schedule (1 arg)` | 500 | 1200 | 0 | 0 |
| `func_800C9750` | `TimedQueue::schedule (2 args)` | 500 | 1200 | 0 | 0 |
| `func_800C9750` | `TimedQueue::schedule (3 args)` | 500 | 1200 | 0 | 0 |
| `func_800C9750` | `TimedQueue::schedule (4 args)` | 500 | 1200 | 0 | 0 |
| `func_800C986C` | `TimedCall::run (no args)` | 500 | - | 0 | 0 |
| `func_800C986C` | `TimedCall::run (1 arg)` | 500 | - | 0 | 0 |
| `func_800C986C` | `TimedCall::run (2 args)` | 500 | - | 0 | 0 |
| `func_800C986C` | `TimedCall::run (3 args)` | 500 | - | 0 | 0 |
| `func_800C986C` | `TimedCall::run (4 args)` | 500 | - | 0 | 0 |
| `func_800C986C` | `TimedCall::run (5 args)` | 500 | - | 0 | 0 |
| `func_800C986C` | `TimedCall::run (block)` | 500 | - | 0 | 0 |
| `func_800C9B84` | `TimedQueue::clear` | 500 | 1200 | 0 | 0 |
| `func_800C9DAC` | `TimedQueue::schedule (no args)` | 512 | 1200 | 0 | 0 |
| `func_800C9DE4` | `TimedQueue::schedule (1 arg)` | 500 | 1200 | 0 | 0 |
| `func_800C9E20` | `TimedQueue::schedule (2 args)` | 500 | 1200 | 0 | 0 |
| `func_800C9E64` | `TimedQueue::schedule (3 args)` | 500 | 1200 | 0 | 0 |
| `func_800C9EAC` | `TimedQueue::schedule (4 args)` | 500 | 1200 | 0 | 0 |
| `func_800C9EF8` | `TimedQueue::schedule (block)` | 512 | 1200 | 0 | 0 |
| `func_800C9F94` | `TimedQueue::is_empty` | 500 | 1200 | 0 | 0 |
| `func_800C9FD0` | `TimedQueue::flush` | 500 | 1200 | 0 | 0 |
| `func_800CA060` | `TimedQueue::clear` | 500 | 1200 | 0 | 0 |
| `func_800CA098` | `TimedQueue::reset_elapsed` | 500 | - | 0 | 0 |
| `func_800CA0A8` | `TimedQueue::run_due` | 500 | 1200 | 0 | 0 |
| `func_800D8F50` | `FrameTime::set_delta` | 509 | - | 0 | 0 |
| `func_800D8F84` | `FrameTime::reset` | 500 | - | 0 | 0 |
| `func_800D8FA0` | `FrameTime::update` | 510 | - | 0 | 0 |
| `func_800D8FEC` | `FrameTime::vi_frames` | 500 | - | 0 | 0 |
| `func_800D8FF8` | `FrameTime::delta` | 500 | - | 0 | 0 |
| `func_800D9004` | `FrameTime::unclamped_delta` | 500 | - | 0 | 0 |
| `func_800D902C` | `FrameTime::delta_in_frames` | 500 | - | 0 | 0 |
| `func_800D9058` | `seconds_to_frames` | 512 | - | 34 | 0 |
| `func_800D9078` | `FrameTime::step_timer` | 512 | - | 0 | 0 |
| `func_800D90A4` | `FrameTime::step_timer_or_expire` | 512 | - | 0 | 0 |
| `func_800D90F8` | `FrameTime::count_down_to_limit` | 620 | - | 0 | 0 |
| `func_800D9154` | `FrameTime::count_down_repeating` | 584 | - | 0 | 0 |
| `func_800D91B8` | `FrameTime::count_up` | 510 | - | 0 | 0 |
| `func_800D91EC` | `FrameTime::count_up_to_limit` | 620 | - | 0 | 0 |
| `func_800F1574` | `countdown_step` | 530 | - | 0 | 0 |

## Equivalence decisions [E]

All are in the module doc; the ones that took a decision:

- **[E]** `func_800C9750` and its six wrappers are one function,
  `TimedQueue::schedule`; the variant of `TimedCall` is the count. Each wrapper
  and each count of `func_800C9750` has an entry of its own in the specification,
  so the merge is compared once per use (guide §6.7).
- **[E]** `func_800C9B84` (empty the vector) and `func_800CA060` (free it) are
  both `TimedQueue::clear`: with a `Vec` that the queue owns they differ only in
  what the heap does.
- **[E]** The queue's vector is a `Vec`; the capacity (8, then +5), the
  reallocation and the free are not observable (D-20). The oracle compares them
  through the adapter (see [A] below).
- **[E]** `func_800C9750` and `func_800C9DAC` return the address of the new entry
  in `$v0` (no `return` in the C); `schedule` returns its position, which the
  oracle compares as a pointer into the vector.
- **[E]** `func_800D91EC` passes the timer to `func_800D91B8` explicitly (the C
  calls it without an argument and uses `$a0`).
- **[E]** The 4-slot throttle indexes with a bounds check (see [G] below).

## Findings

- **[G, latent]** `func_800C70F0`, `func_800C710C`: index an array of four with
  an unchecked channel. The only caller of the second passes 0 to 3 and the first
  has no caller. The port panics for a channel of 4 or more. Row in
  `deviations.md`.
- **[G, reachable, no effect]** `func_800C9EF8` copies 0x50 bytes from the
  pointer it gets, while its callers `func_800C9C70` and `func_800C9CD0` pass
  structs of 0x20 and 0x1A bytes: the rest is stale stack. Nothing reads it. The
  port takes a full block, which the cutscene wrappers zero-pad. Row in
  `deviations.md`.
- **[G, unreachable] B-10** `func_800F1574` (`countdown_step`): with a timer
  and a step both just above the smallest normal float, the difference is
  subnormal; the console flushes it to zero and reports the timer as run out,
  the port reports it as running. Found by the harness' B-10 special values in
  the first run (2 of 596 cases); the step of the frame time is 0 or at least
  0.01 and a difference of two normal floats that are not tiny is never
  subnormal, so no game value reaches it. The specification keeps the B-10
  values off for this function with that reason (`b10 = ...`), the other 15
  functions with a float input keep them on and agree. Row in
  `deviations_sec5.md`. Nothing is added to the TU's open questions (it is
  judged unreachable).
- **[D]** `func_800D91EC` calls `func_800D91B8()` without its argument;
  `func_800D9078` is declared `u8` and has no `return` (its `$v0` is the result
  of `func_800F1574`, which the callers use); `func_800D9058` has an implicit
  `int`; `func_800C9750` and `func_800C9DAC` have no `return` and leave the new
  entry's address in `$v0`, which `func_800C9EF8` needs; `func_800C9B84`,
  `func_800C9FD0`, `func_800CA060` and `func_800C70F0` are declared `int` and
  return nothing; `D_8012AB64` is declared a second time as a float, but is the
  queue's clock, the second word of `D_8012AB60`; `D_80078F64` is `u16` and read
  through an `s16` cast. Rows in `decomp_notes.md`.
- **[Q]** `func_800A8184() == 4` gates the increment of the global frame counter
  in the main loop (`func_800123F4`). The meaning is open (a pause?); it is not in
  this module, only `FrameCounter::advance` waits for its caller.
- **[Q]** The mapping gives `func_800CA174` to `bt_core::time`; it should be
  `none::replaced_by_std` (above).
- **[Q]** The skeleton of the specification (`tools/spec_skeleton.py`) misses
  `func_80015178`: it has a K&R declaration (`void func_80015178(retraces) s32
  retraces;`). The mapping lists it, the specification has it.
- **[A]** The oracle test can only reach the queue's vector through the
  adapter's reading of `core2/vector.c`. The adapter lays the port's queue out in
  the original's bytes and models what the port does not have, in the original's
  order: `vector_new` with room for 8, the reallocation by 5 when the vector is
  full (the served heap copies the old block; the new block's pointers are the
  runner's heap addresses, which start at `HEAP_BASE` and advance in steps of
  eight), the shift of `vector_insert`, the shift of `vector_erase` (the last slot
  keeps its bytes), the free. The bytes of an entry that no field covers
  (padding, argument words beyond the count, the block of an entry that does not
  use it) travel with the slots as they do in the original. A bug in this model
  would show as a mismatch, not hide one; but the model is an assumption (no
  second source for `vector.c` exists; the collections module replaced it).
- **[A]** The standard generator of the harness cannot build a vector with
  interior pointers, so `tests/time.rs` replaces the queue of a decoded case by a
  populated vector (0 to 8 entries in room for 0 to 8, with equal due times, due
  times one step either side of the clock, every count with both callbacks).
  The cases are in the test, not in the specification, so the fuzz codec
  (`MODULES`) only produces a queue without a vector (the usual state); the
  queue's functions are fuzzed on that state only.
- **[A]** The callees of the queue are stubs, so the oracle does not run a
  callback that queues more calls or clears the queue; the port's unit tests do.
  The fifth word of a five-word call is passed on the stack and cannot be logged
  by a stub; the block of a block call is passed by a pointer into a copy on the
  stack in `func_800CA0A8` and `func_800C9FD0`. In both cases the adapter checks
  what the Rust callback got against the entry's bytes (and it panics, which is a
  mismatch, if they differ). `func_800C986C` logs the pointer to the block as
  `entry + 0x20`.
- **[A]** `func_800C9750`'s `kind` is 0 to 4 here (and 6 through
  `func_800C9EF8`); the original accepts any byte and its dispatcher does nothing
  above 6. No caller queues another, and `TimedCall` has no variant for it.
- **[A]** `FramePacing::new()` equals the state `func_80014FE8` leaves; the oracle
  starts every case from random words, so it does not check that.

## Verification

Oracle test: `mips-runner/port_tests/tests/time.rs` (adapter
`port_tests/src/time.rs`). `cargo test --release -p port_tests --test time` runs the harness' own cases for every entry and, for the queue's functions, 1,200 populated-queue cases each (`TIME_POPULATED`, `TIME_ONLY` restrict a run). The traps are the 34 conversions of `seconds_to_frames` beyond 2^31 that the port reproduces as panics.

## Mutation check

129 changes to `time.rs` (every comparison, constant, sign, operand order, index, write and return of the 39 functions), each run against the oracle test restricted to the functions it can reach (400 populated-queue cases per function) and, when the oracle did not catch it, against the unit tests (`scripts/mutate.py`, list and log kept by the porter).

- **Caught by the oracle: 117.**
- **Caught only by the unit tests: 8.** `FrameCounter::advance` (2 changes), `FrameCounter::new`, `FramePacing::DEFAULT_MIN_RETRACES`, `FramePacing::new`, `FramePacing::set_retraces_last_frame`: no original function exists to compare (they are the port's own helpers), so the unit tests are the check. `count_up_to_limit` with `<` changed to `<=`: needs a timer plus step exactly equal to the limit, which random floats never produce (the unit test has it). `FrameThrottle::try_fire` with `wrapping_add` changed to `+`: differs only when the last-fired frame is near `i32::MAX`, which the oracle's ranges do not combine; the unit test covers it.
- **Surviving, equivalent: 4.** `set_delta` with `<` changed to `<=` (an equal value gives the same result either way); the queue's clock added in an empty queue after it was set to zero (adds 0); the initial capacity constant and the reserve call (the capacity is not observable).
- **Two gaps of the adapter, closed.** Changing `clear` to a no-op and letting `run_due` advance the clock of an empty queue survived the first run because the adapter hid them (it only compared the entries when their count matched, and it skipped `run_due` for an empty queue). The adapter now always compares the entries and always calls `run_due`; both changes are caught.

