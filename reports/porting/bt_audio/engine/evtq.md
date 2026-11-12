# Porting report: bt_audio::engine::evtq (worker w2, wave 3a layer A)

From `core1/1E3DEF0.c` (decomp `dd255b2`), the event queue: 4 functions
(libultra's `alEvtqNew`, `alEvtqNextEvent`, `alEvtqPostEvent`,
`alEvtqFlushType`). The other 5 functions of the TU (adding a player to the
synthesizer, allocating voices) belong to `bt_platform::audio_backend`.

Module: `crates/bt-audio/src/engine/evtq.rs`. Specification:
`verification/specs/bt_audio/engine/evtq.toml`. Adapter and test in the runner
repository: `port_tests/src/audio_evtq.rs`, `port_tests/tests/audio_evtq.rs`.

## Functions

"Consistent" are the cases the test builds itself: queues as the game has
them (see below).

| Original | Rust | Cases | Consistent | Traps | Mismatches |
|---|---|---|---|---|---|
| `func_800263C0` | `EventQueue::new` | 505 | - | 0 | 0 |
| `func_8002645C` | `EventQueue::next_event` | 500 + 500 (empty queue) | 3000 | 0 | 0 |
| `func_80026500` | `EventQueue::post` | 528 + 520 (one free item) + 504 (none) | 3000 | 0 | 0 |
| `func_800266B0` | `EventQueue::flush_type` | 503 | 3000 | 0 | 0 |

Total: 3560 generated cases and 9000 consistent queues, no mismatch. The test
takes 1 s. Verification kind: **snapshot**, confirmed.

## What the oracle sees, and what it cannot

- **Generated lists are not the game's.** The harness builds an object per
  pointer field, so a generated list is a chain of up to three items whose
  `prev` pointers are null. The port keeps the links as indices and follows
  them as the original follows its pointers, so both sides agree on these too
  (an item unlinked without a `prev` stays the head's first item, on both
  sides).
- **Consistent queues** are built by the test: a pool of 0 to 8 items split at
  random into free and posted, in random order, every link right, with delays
  of 0, equal delays, `0x7FFFFFFF`, -1 and the smallest integer, and three
  event types so that a flush finds several events. Of 3000 posts, 1162 went
  through and 1838 were dropped (no free item, or only the kept one).
- **Events are 16 bytes** copied whole (the queue's test event type); the
  whole item is compared.
- **Interrupt masking** is a stub (`osSetIntMask`): the original calls it
  with 1 and then with what the first call returned. The port has no masking;
  the adapter reports the two calls.
- **`bcopy`** runs for real, allowed as `_bcopy`: `bcopy` is a symbol without
  a size in the build.

## Findings: bt_audio::engine::evtq (from core1/1E3DEF0.c)

- **[G, unknown]** `func_80026500`: a post into a full queue, or one with only
  the last item free and no permission to take it, drops the event without a
  sign. What that does to a sound is in the sound player's report. Reproduced.
  DEVIATIONS fragment (with the sound player's row).
- **[D]** `TTEvtq.eventCount` is cleared by `func_800263C0` and never used
  again.
- **[D]** `bcopy` has no size in the build's symbol table; `_bcopy` has.
- **[A]** The counter at +0x10 is not a field of the port: no function of the
  audio library's C reads it. The adapter writes the zero, so the oracle does
  not test this.
- **[E]** The two list heads are nodes 0 and 1 of the queue's link slice,
  because the original's heads are nodes (the first item's `prev` is the
  head).
- **[E]** The event is a type parameter; only `flush_type` needs its type
  code (`TypedEvent`).
- **[E]** `next_event` returns `None` for an empty queue, where the original
  writes the type -1 into the caller's event and returns 0.
- **[E]** `walk_posted` is the loop of `func_800266B0` with the test and its
  consequence as a parameter; `remove_where` is `func_800266B0` with any test.
  The sound player's `func_800201A4` and the sequence player's `func_800298E4`
  and `func_8002A6A4` are the same loop with other tests and call it; the
  sequence player's `func_80024C9C` (`insert_by_delay`) and the queue half of
  its tempo change (`retime_where`) live here too.
- **[E]** The last argument of `func_80026500` (non-zero: the post may take
  the last free item) is the choice between `post` and
  `post_with_last_item`.

## Mutation check

32 changes, one at a time, each run against the entries of the changed
function (generated and consistent): the order and the list of the new
queue's items (3), the take (the list, the unlinking, the return to the free
list, the delay; 5), the post (the kept item in three ways, the unlinking, the
store of the event, the end mark in three ways, the comparison, the three
delay updates, the insert place; 16), the flush (the delay passed on in two
ways, the unlinking, the return to the free list in two ways, the test in two
ways, the list; 8).

**31 caught, 1 survived.** The survivor is equivalent: taking the free list's
`prev` when its `next` is null changes nothing, because the head of a list
never has a predecessor.

## For the reviewer

- The public fields of `EventQueue` (`links`, `items`): the sound player's
  adapter and the sequence player (layer B, which rescales posted delays)
  need them.
- `QueueItem::event` needs `Default` for the items of a new queue.
