# Porting report: bt_audio::engine::sndplayer (worker w2, wave 3a layer A)

From `core1/1E36640.c` (decomp `dd255b2`), Rare's version of libultra's sound
player: 20 of its 22 functions. The other two (`func_80020D80`,
`func_80020DEC`: create and delete the synthesizer) belong to
`bt_platform::audio_backend`. Nothing is deferred.

Module: `crates/bt-audio/src/engine/sndplayer.rs`. Specification:
`verification/specs/bt_audio/engine/sndplayer.toml`. Adapter and test in the
runner repository: `port_tests/src/audio_sndplayer.rs`,
`port_tests/tests/audio_sndplayer.rs` (the test needs the developer's ROM).

## Functions

20 originals, 17 Rust items (`func_80020AD0` and its three wrappers are one
method), 23 specification entries. "Generated" are the cases of the harness'
generator, "worlds" the cases the test builds (a player as the game can have
it, 6000 per entry). "Stale" are worlds that are equal except for stack bytes
the original copies into an event (see below).

| Original | Rust | Generated (undefined) | Worlds exact | Stale | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `func_8001EB10` | `SoundPlayer::new` | 800 (0) | 6000 | 0 | 0 | 0 |
| `func_8001ED68` | `SoundPlayer::run`, voices granted | 800 (5) | 5868 | 132 | 22 | 0 |
| `func_8001ED68` | `SoundPlayer::run`, voices refused | 800 (4) | 5918 | 82 | 15 | 0 |
| `func_8001EE34` | `SoundPlayer::handle_event`, voice granted | 800 (13) | 5969 | 31 | 30 | 0 |
| `func_8001EE34` | `SoundPlayer::handle_event`, voice refused | 800 (11) | 5977 | 23 | 24 | 0 |
| `func_800200B8` | `SoundPlayer::free_sound` | 800 (0) | 6000 | 0 | 0 | 0 |
| `func_80020128` | `SoundPlayer::post_pitch_slide` | 800 (0) | 6000 | 0 | 0 | 0 |
| `func_800201A4` | `SoundPlayer::remove_events` | 800 (0) | 6000 | 0 | 0 | 0 |
| `func_80020298` | `SoundPlayer::count_lists` | 800 (0) | 6000 | 0 | 0 | 0 |
| `func_8002039C` | `SoundPlayer::allocate_state` | 802 (0) | 6000 | 0 | 0 | 0 |
| `func_800205D0` | `SoundPlayer::release_state` | 800 (0) | 6000 | 0 | 0 | 0 |
| `func_80020738` | `SoundPlayer::set_priority` | 804 (0) | 6000 | 0 | 0 | 0 |
| `func_80020760` | `SoundPlayer::phase` | 800 (0) | 6000 | 0 | 0 | 0 |
| `func_80020790` | `SoundPlayer::play` | 800 (0) | 6000 | 0 | 0 | 0 |
| `func_80020790` | `SoundPlayer::play`, no handle | 800 (0) | 6000 | 0 | 0 | 0 |
| `func_80020A60` | `SoundPlayer::stop` | 800 (0) | 6000 | 0 | 0 | 0 |
| `func_80020AD0` | `SoundPlayer::stop_matching` | 805 (0) | 6000 | 0 | 0 | 0 |
| `func_80020B90` | `stop_matching`, every sound | 800 (0) | 6000 | 0 | 0 | 0 |
| `func_80020BB8` | `stop_matching`, restarting sounds | 800 (0) | 6000 | 0 | 0 | 0 |
| `func_80020BE0` | `stop_matching`, sustained sounds | 800 (0) | 6000 | 0 | 0 | 0 |
| `func_80020C08` | `SoundPlayer::post_event` | 824 (0) | 6000 | 0 | 0 | 0 |
| `func_80020C74` | `SoundPlayer::group_volume` | 802 (0) | 6000 | 0 | 0 | 0 |
| `func_80020CA0` | `SoundPlayer::set_group_volume` | 808 (199) | 6000 | 0 | 0 | 0 |

Total: 18445 generated cases (232 undefined, not compared), 138000 worlds
(137732 exact, 268 equal but for stale event bytes, 0 undefined), 91 traps
that the port reproduces as panics, no mismatch. In the worlds of
`func_80020790` more than half the cases (3302 and 3350) read wave records
from the ROM. The test takes 60 s.

Verification kind: **snapshot**, confirmed (the TU has global state and no
hardware of its own; the auto-suggested kind was snapshot).

## What the oracle sees, and what it cannot

- **Two tiers.** The harness' generator builds an object for every pointer
  field, so its lists are chains of separate states whose `prev` pointers are
  null, with unrelated head and tail. Both sides follow the pointers they are
  given, and the port's lists are index links, so they agree there too. What
  the game can have is built by the test (the worlds): a playing list and a
  free list with every link right, sounds in every phase with fitting flags,
  chains, callers' variables that follow sounds, a queue with events of every
  kind and delays around zero (negative ones too), the instrument table of the
  ROM with real sound effects in the wave cache and synthetic definitions over
  some of them (times of 0, -1, 1 and above 2^24, every flag, links between
  sounds), and lookups that miss.
- **The synthesizer is stubs.** The nine calls into `bt_platform::audio_backend`
  are stubs; the port calls its `Synthesizer` trait, and the adapter records
  the calls with the arguments the stubs log. **A stub logs all its
  arguments** (runner step I15, 2026-11-10; before it, the four register
  arguments only). Of the voice start (`func_80026CB0`, ten arguments) the
  voice, the wave table, the pitch and the volume are read from the argument
  registers, and the pan, the effect mix, the three zeros and the attack time
  from the handler's stack. The config of the voice allocation
  (`func_800268D0`) is a pointer into the handler's frame: the log holds what
  it points to at the call, the priority, the effect bus and the zero flag
  (the layout `VoiceConfig` of the specification), and that it lies on the
  stack. The port passed the upgraded comparison unchanged, in every
  generated case and every world; see [A] and the mutation check.
- **Interrupt masking is modelled by the adapter.** The original calls
  `osSetIntMask` around every list update, in one log with the synthesizer
  calls. The port has no masking and nothing in it says where the original
  masks. The adapter therefore carries out each call a second time on a copy
  of the state, with the port's own public operations, noting a pair of mask
  calls where the original has one and a placeholder where it calls a stub;
  the reported log is that sequence with the placeholders filled, in order, by
  the calls the port made. The state that is compared and the arguments in
  the log are the port's alone. The consequence: the order between a
  synthesizer call and a queue update is the model's, not the port's (they are
  independent effects; a swapped order in the port is not seen). For
  `func_8001EE34` and `func_8001ED68` the model is a second writing of the
  handler's control flow (about 250 lines of the adapter); see [Q].
- **Stale stack bytes.** The original builds its events on the stack and sets
  only some fields; `func_80026500` copies all 16 bytes. The padding, and the
  data word of an event that carries none, are whatever the stack held: zero
  for a function called on the harness' fresh stack, leftovers of earlier
  frames for an event built in a nested call after another callee has run
  (the handler under `func_8001ED68`, a pitch slide or a chain restart under
  the handler). The port has zeros. The adapter's model tracks when that
  happens: the candidate for the harness' generator reports such a case as
  undefined (the 33 undefined cases of the handler entries; the other 199
  are playing states without a definition in `func_80020CA0`); the
  test compares its worlds with a candidate that keeps them, exactly first,
  and if that fails a second time with only those bytes cleared on both
  sides. 268 of 138000 worlds needed the second comparison.
- **The heap's allocation runs for real** in `func_8001EB10` (the brief listed
  it as a stub): a stub cannot return memory, and the function writes into
  the three blocks. The adapter lays them out as the bump allocator does. The
  worlds use a zeroed buffer as the heap's area with the game's own sizes
  (0x32 states, 0x100 items, 0x40 groups) a third of the time.
- **A definition is a cache slot.** The states name their definitions by the
  address of a wave record in the cache block of `bt_assets::sound`, which is
  part of the state; `func_800E9320`, `func_800E9070` and `func_800E90A4` run
  for real on both sides (the port calls `SoundBanks`).
- **The data word of a pitch event** is the bits of a float. A float that is
  not normal stops the console in the multiplication, where the port goes on;
  the specification's data words are all bit patterns of floats between 0.5
  and 2 (or zero, which stops both sides in the division).

## Findings: bt_audio::engine::sndplayer (from core1/1E36640.c)

- **[G, latent]** `func_8001ED68`: an empty queue never lets it return (no
  delay and no event, for ever). The port panics (`QUEUE_RAN_EMPTY`).
- **[G, latent]** `func_8001ED68`: a timer interval of 0 would post the timer
  in front of itself for ever. The interval is the constant 0x3E80. The port
  loops too.
- **[G, unknown]** `func_80020790` with `func_80026500`: a play event dropped
  by a full queue leaves its sound state allocated for ever. Reproduced.
- **[G, latent]** `func_8001EB10` with 0 sound states leaves a free head that
  points behind the block. The port panics on the first allocation.
- **[G, latent]** `func_800205D0`, `func_800200B8`: no check that the state is
  in use; a second release links the state to itself and releases its wave
  record twice; a state without a definition computes a cache slot from null.
- **[G, latent]** `func_8001EE34`: the voice steal starts at the tail of the
  playing list without a null test.
- **[G, unknown]** `func_8001EE34`: a pitch factor of 0 stops the game in the
  conversion of an envelope time. Reproduced (91 traps compared).
- **[G, latent]** `func_8001EE34`: the volume product wraps for a group volume
  above 0x7FFF or a sample volume above 127. Reproduced.
- **[G, unknown]** `func_80020A60`, `func_80020C08`: a stale sound pointer
  reaches the sound that reused the state.
  All nine are in the DEVIATIONS fragment (with the queue's).
- **[D]** See the DECOMP_NOTES fragment: thirty local views of three
  structures; `func_8001EE34` in raw offsets; `max_voices` typed as a pointer;
  `unk_0` and `unk_43` are the effect bus, `unk_40` the priority; locals named
  `ticks` hold microseconds; the comment of `func_80020128`; the ignored list
  count; the events with uninitialised fields; `D_8007EA24` typed two ways.
- **[Q]** The mask log: the adapter's model is a second writing of the
  handler. A small interface in the port (a call that marks a list update,
  empty in the port) would replace it, but the brief says masking has no Rust
  counterpart. For the coordinator.
- **[Q, closed]** The runner logged four stub arguments; six arguments of the
  voice start and the voice config were not compared. Closed by runner step
  I15: all of them are compared now.
- **[Q]** (answered) `WaveSource` and R-3.2: see the report of
  `bt_audio::engine`. Decided by the author (2026-11-10, D-26): the trait is
  gone. `SoundPlayer::play` takes the ROM (`&impl bt_assets::RomSource`) and
  the frame counter and calls `SoundBanks::wave` directly; the handler's
  `Context` holds both in place of the loader. The adapter's model, which
  counted the lookups through its loader to place the mask calls between
  them, walks the chain's lookups on a copy of the state instead.
- **[Q]** The type catalogue's `AudioEvent` has `TTEvtK1` of this TU as its
  origin; it is one more view of `SoundEvent`. The fragment leaves it and
  says so.
- **[Q]** `func_8001EB10` is also listed in a table of function addresses in
  `core1/1E29B60.c`. If something calls it a second time through that table,
  the original keeps the playing list, the voice count and the clock, and
  `SoundPlayer::new` does not.
- **[Q]** What the definition flags 0x40 and 0x80 mean, and whether +0x11 of a
  definition is a delay or a duration (TU open questions, mapping fragment).
- **[Q]** B-10 for the pitch products and quotients: not shown by a case,
  unreachable for real pitch factors; `deviations_sec5.md` fragment.
- **[A]** The uninitialised bytes of an event (padding, and the data word of
  the kinds that carry none) are never read: the handler reads the data word
  only in the cases 0x4, 0x8, 0x10, 0x100, 0x200 and 0x2000. The port has
  zeros; the oracle confirms zeros on a fresh stack and cannot say more.
- **[A, now compared]** The arguments of the voice start that the stub did
  not log (pan, effect mix, attack time, three zeros) and the voice config
  were assumed to be as the C has them, with indirect checks only. Since I15
  the oracle compares them directly, and the port had them right: no case
  and no world changed its result.
- **[A]** The audio heap is zero when `func_8001EB10` runs (the audio start-up
  clears it), so the links of state 0 are null; the port's fresh states are.
- **[A]** No other TU touches the player, the lists or the group table
  (`D_8007E9C0` and `D_8007EA24` appear only in the bss file).
- **[A]** A pitch event's data is a normal float (the game passes pitch
  factors); the console stops on any other.
- **[A]** Nothing reads `last_allocated` (player +0x3C); the field is kept.
- **[E]** In the module doc: indices for pointers; `SoundHandles` for the
  caller's variable; `SoundEventKind` as named bits; no masking; no null checks;
  `new` as a constructor; the handler on the current event; the dead list
  count; the dropped store of the unchanged effect bus; one attack-time
  computation; the panic on an empty queue; one method for the stop wrappers.

Functions without a caller in the game (decomp `dd255b2`): `func_80020738`,
`func_80020C74`, `func_80020CA0`, `func_80020B90`, `func_80020BB8`,
`func_80020BE0` (and through them `func_80020AD0`); `func_80020298` is called
once, for nothing.

## Mutation check

265 changes to the port, one at a time, each run against the entries of the
changed function and of the functions that call it (2500 worlds per entry);
the script is `scripts/mutate.py` of the worker. They cover the start-up (14),
the handler loop (9), the volume, pan and effect-mix expressions (16), the
handler's cases and its walk along a chain (48), the play case (34), the voice
steal (11), the decay step (8), `free_sound` (7), the pitch slide (5),
`remove_events` (4), `count_lists` (5), `allocate_state` (23),
`release_state` (15), `set_priority` and `phase` (2), `play` (28), the fields
of a definition (17), the stops (8), `post_event` (4) and the group volumes
(7).

First run: **246 caught, 19 survived.** Of the nineteen:

- *Gaps, closed* (11):
  - the free head and the last state of `new`: the adapter wrote constants
    instead of the port's values;
  - `next_delta > 0`, `release > 0`, `attack <= 0`: no negative times or
    delays. The worlds now have negative envelope times and negative posted
    delays;
  - saturating instead of wrapping in both volume products, and a volume
    clamped at 0: the worlds now have envelope volumes of any halfword and
    more negative group volumes;
  - the two list counts swapped: the generated head and tail chains had the
    same length (now 3 and 2);
  - the cleared `prev` of a newly playing state: a generated free head now
    has a predecessor.
  All eleven are caught by the final specification and test.
- *A store nothing reads* (1): the handler set the sound of its working copy
  of the event for the next state of a chain. Removed from the port.
- *Equivalent* (3): registering with the synthesizer after posting the timer
  (the order between a synthesizer call and a queue update is the model's,
  see above); the pitch slide's delay taken from `TICK` instead of
  `RETRY_DELAY` (both are 33,333); `pitch = factor` instead of `pitch *=
  factor` in `play` (the pitch is 1.0 there).
- *Not observable in the runner* (4): the pan, the effect mix and the attack
  time of the voice start, and the priority of the voice config. This was
  the limit of the stub log ([Q], [A]); see the I15 check below.

Final: 264 changes (one no longer exists), **257 caught, 7 survived** (3
equivalent, 4 behind the stub log's limit of that time).

**After I15** (the stub log holds all ten arguments of the voice start and
the contents of the voice config). 17 changes to these arguments in the
port, written by hand, one at a time, each run against the entries of the
handler (`func_8001EE34` and `func_8001ED68`, voices granted and refused,
2500 worlds per entry); the script is `scripts/mutate_i15.py` of the worker.
The 264 changes above were not run again.

- the voice start: the pan plus one, and the definition's pan alone; the
  effect mix without the sound's bit 7, and with bit 0 flipped; the attack
  time unscaled (the definition's), plus one, and zero; each of Rare's three
  additions nonzero (the flag 1, the frequency 1.0 and -0.0, the delay 1);
- the voice config: the priority plus one, taken from the effect bus, and
  zero; the effect bus zero, and taken from the priority; the flag 1.

**17 of 17 caught**, each as a difference in the stub log. The four kinds
that survived before (pan, effect mix, attack time, priority) are among
them, so nothing of the sound player is behind the stub log's limit any
more; the three equivalent changes stay.

## For the reviewer

- The model of the mask calls in the adapter, and whether a port-side marker
  is wanted instead.
- The six arguments of the voice start on the stack and the voice config
  are compared since I15 (the specification's `VoiceConfig` layout and the
  ten `args` of `func_80026CB0`); the reservation about the voice start is
  gone.
- The masked second comparison of the worlds (`mask_stale_event_bytes` in the
  test) and the undefined cases of the strict candidate.
- `func_80020EE4` runs for real instead of being a stub.
- `SoundHandles` and `Context` as the port's seams (`WaveSource` was
  replaced by the ROM and the frame counter, D-26); the public
  fields of `SoundPlayer`.
- The names `PITCH_SLIDE`, `RESTARTS`, `start_delay` and the event kinds are
  from what the code does; none is from libultra.
