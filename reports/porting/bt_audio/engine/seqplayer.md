# Porting report: bt_audio::engine::seqplayer (worker w3, wave 3a layer B)

From `core1/1E39740.c`, `core1/1E39CE0.c`, `core1/1E3C9C0.c`, `core1/1E3D9B0.c`,
`core1/1E3DAA0.c`, `core1/1E3DBE0.c`, `core1/1E3DC30.c`, `core1/1E3DE60.c`
(all of them), `core1/1E3EDE0.c` (`func_80028B74`), `core1/1E411A0.c`
(`func_80029670` to `func_8002A6A4`, fifteen functions) and `core1/1E42810.c`
(`func_8002ACE0`): Rare's version of libultra's compact sequence player, with
the game's tremolo and vibrato oscillators. Decomp `dd255b2`. 48 functions.

Module: `crates/bt-audio/src/engine/seqplayer.rs` (one file). Specification:
`verification/specs/bt_audio/engine/seqplayer.toml`. Adapter and test in the
runner repository: `port_tests/src/audio_seqplayer.rs`,
`port_tests/tests/audio_seqplayer.rs`.

48 originals, 48 items, every one with its `#[doc(alias)]`. Nothing is
deferred. Six have no caller in the game and say so in their doc
(`func_80024E70`, `func_80025F70`, `func_8002603C`, `func_80026188`,
`func_800261D0`, `func_8002628C`).

Status: the eight TUs that belong to the module as a whole are `verified`;
`core1/1E3EDE0.c`, `core1/1E411A0.c` and `core1/1E42810.c` are `in_progress`
(their other functions wait for `bt_platform::audio_backend`).

## Design

- **One owned player.** `SequencePlayer` owns its event queue
  (`EventQueue<SeqEvent>`), its channels, its voices (a pool with index
  links; the mapped list and the free list keep the original's order) and
  its sequence. Nothing is global.
- **The sequence struct is the player's.** The music manager keeps one
  sequence struct beside each player, initialises it in place for every tune
  and passes its address to `func_80025E80` (one caller). The port's player
  holds that struct (`sequence`, which the owner sets) and a flag for the
  pointer (`has_target`, set by the set-sequence event). So what the target
  shows at any time is the same on both sides, also between the posting of
  the event and its handling. A set-sequence event that names another struct
  cannot be expressed; the game has none.
- **Events are an enum.** `SeqEvent` has one variant per type code the
  player knows, with the fields the player reads, and `Other(code)` for the
  rest. A MIDI message is `MidiMessage` in three variants (type 1 from the
  sequence, 2 from the game, 21 the player's own note-off), because the
  handler treats the three codes differently.
- **The oscillators are a trait** (`Oscillators`: start, update, stop), not
  an enum: libultra leaves the three callbacks to the application, so the
  set is open by design (R-4.3), and the game's one implementation
  (`OscillatorPool`) is shared by its six players, which is why it is passed
  to the handler in the `Context` and not owned by a player. The protocol is
  narrowed to what the game's callbacks do (a start that reports no delay
  has started nothing).
- **Messages to the game are a callback** (`GameMessages::send`), not a
  returned value: the original sends each message (`osSendMesg`) in the
  middle of an event's handling, between calls of the synthesizer, and a
  callback keeps that order.
- **The synthesizer** is layer A's `Synthesizer` trait. Added for the
  player, in the same style: `set_priority` (`func_8002C5A0`),
  `set_filter_enabled` (`func_8002A890`), `set_filter_frequency`
  (`func_8002A7E0`), `set_delay` (`func_8002AB30`), `set_fx_parameter`
  (`func_8002A940` then `func_8002AA30`), `set_fx_filter_parameter`
  (`func_8002A9B8` then `func_8002AA74`) and `samples_left` (a read of the
  client node). The player registers through `add_client`
  (`func_80026860`). The two effect calls fold a lookup and a setter into
  one method; the test "does the bus have the effect" is the synthesizer's.
- **The ROM.** A lookup of the wave cache may read the ROM. The `Context`
  holds the ROM (`&dyn bt_assets::RomSource`) and the frame counter, and the
  player calls `SoundBanks::wave` with them (D-26, the author's decision of
  2026-11-10; the port asked layer A's `WaveSource` before, see the report
  of `bt_audio::engine`). `find_sample`, `reset_channels_for_sequence` and
  `set_channel_instrument` take the two in place of the loader.
- **`func_80023008` is split** into `handle_midi` (the status), `note_on`,
  `note_off`, `control_change` (one arm per controller), `set_fx_flag` and
  `fade_step`, with the order of every effect kept. Rare's controllers are
  the constants of `controller`, each with what it does.
- **The two views of one event** (review point of layer A): the catalogue's
  `AudioEvent` joins a view of the sound player's event (`TTEvtK1`) and one
  of the sequence player's (`TTEvtP`, the voice-end event). The port has two
  types, `SoundEvent` and `SeqEvent`; `TTEvtP` is an alias of `SeqEvent` in
  this unit's catalogue section, and the header of that section says what is
  left to do with `AudioEvent` (an existing entry, which a fragment cannot
  change).
- **Changes to layer A** (general additions): the seven methods of
  `Synthesizer` in `engine.rs`, with their `unreachable!` counterparts in
  the three implementations of the sound player's tests and adapter; and
  `load` and `store` of `port_tests/src/audio_cseq.rs` made `pub`, so that
  this adapter reads the player's sequence struct through them.

## Verification kind

`snapshot`, confirmed (R-6.5) for the eleven TU parts: the functions read and
write a defined state (the player with its channels, voices and queue, the
oscillator pool, the note lengths, the wave cache), and all of it is
compared after each call, with the log of the stub calls.

## Inputs

- **Generated by the harness:** the two pure functions only
  (`func_80021C10`, `func_80028B74`).
- **Worlds, built by the test from Rust values** (every other entry): a
  player as the game can have it. 1 to 8 voices, mapped and free in random
  order, in every envelope and note phase; 2 to 13 queue items, posted and
  free in random order, with events of every kind and delays of 0, 1,
  negative and up to 40 ms; 32 channels with random controllers, fades
  (levels, targets, times, steps of 0, a fraction, many and infinity),
  message flags, filter and envelope switches; 0 to 6 oscillators, some in
  use by events; the instrument table of the developer's ROM with real wave
  records in the sequence pool of the cache, half of them with a made-up
  envelope, key map, pan and volume, and lookups that miss and read the
  ROM; a sequence of the ROM at a random position in half of the worlds. The
  adapter writes the values into objects and reads them back; what the port
  does not model (the synthesizer's voice records, padding) is random bytes
  and must stay.
- **Every sequence of the ROM played** (assets of type 9, 145 non-empty,
  the selection of the cseq adapter): a fresh player set up as the music
  manager does it (24 voices, 120 events, 32 channels, 48 oscillators), the
  sequence set, the volume set, play posted, then the handler called again
  and again, each call a case, the next starting from the state the port
  left. See "The ROM's sequences" below.
- **Not generated:** the cases the harness would make from the layouts for
  the entries that take a player. Its objects are no lists of a player; the
  adapter reports a case without the `World` mark as undefined.

## What the comparison leaves out

- **The interrupt masking.** The original calls `osSetIntMask` (a stub)
  around every queue function. The port has none and the adapter reports
  none; the test removes those calls from the original's log and requires
  them to come in pairs. Layer A's sound player adapter instead carries a
  model that predicts where the calls are; that model is adapter code and
  says nothing about the port, so it was not repeated here. Consequence: a
  driver that compares whole logs (the fuzz registry) needs the same filter
  (`without_mask_calls`), or it sees a mismatch for every function that
  touches the queue. For the reviewer to decide.
- **Stale event bytes.** An event is 16 bytes copied from the original's
  stack; the bytes its kind does not use hold what the stack held. For a
  function called straight from the harness they are zero, as the adapter
  writes them, and the comparison is exact. `func_8002241C`,
  `func_80022D1C` and `func_80023008` post events from nested calls and
  reuse one local for several events; only for these three a case that
  fails the exact comparison is compared again with exactly those bytes
  cleared on both sides, and counted apart ("stale").

## Per function

Worlds per entry: 1500. "Stale" are the cases equal but for stale event
bytes; "undefined" the cases in which the port stops where the original
reads memory a world does not fix; "traps" the cases in which the original
stopped (a float conversion, 0 / 0, a guarded division) and the port
panicked at the same point with the same state.

| Original | Rust | Cases | Exact | Stale | Undefined | Traps | Mismatches |
|---|---|---|---|---|---|---|---|
| `func_80021C10` | `vibrato_depth` | 506 (generated) | 506 | 0 | 0 | 0 | 0 |
| `func_80028B74` | `SemitoneRatios::ratio` | 511 (generated) | 511 | 0 | 0 | 0 | 0 |
| `func_80021C8C` | `OscillatorPool::start` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80021E1C` | `OscillatorPool::update` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80022060` | `OscillatorPool::stop` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80022084` | `OscillatorPool::install` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_800221B0` | `SequencePlayer::new` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_8002241C` | `SequencePlayer::run` | 1500 | 1384 | 104 | 12 | 6 | 0 |
| `func_8002241C` | `SequencePlayer::run (buses without an effect)` | 1500 | 1391 | 94 | 15 | 10 | 0 |
| `func_80022D1C` | `SequencePlayer::next_sequence_event` | 1500 | 822 | 678 | 0 | 0 | 0 |
| `func_80022E20` | `SequencePlayer::refresh_channel_volume` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80022ECC` | `SequencePlayer::refresh_channel_filter` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80023008` | `SequencePlayer::handle_midi` | 1500 | 1394 | 96 | 10 | 21 | 0 |
| `func_80024A5C` | `SequencePlayer::handle_meta` | 1500 | 1500 | 0 | 0 | 7 | 0 |
| `func_80024C9C` | `EventQueue::insert_by_delay` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80024D90` | `SequencePlayer::apply_tempo` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80024DD8` | `SequencePlayer::post_next_sequence_event` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80024E70` | `SequencePlayer::set_max_voices` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80024E90` | `SequencePlayer::stop` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80025E80` | `SequencePlayer::set_sequence` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80025ED0` | `SequencePlayer::set_volume` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80025F20` | `SequencePlayer::play` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80025F70` | `SequencePlayer::set_channel_fx_mix` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80025FE0` | `SequencePlayer::set_fx_mix_adjustment` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_8002603C` | `SequencePlayer::set_channel_fx_bus` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_800260B0` | `SequencePlayer::tempo` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80026100` | `SequencePlayer::reset_channel_fades` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80026188` | `SequencePlayer::silence_channel` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_800261D0` | `SequencePlayer::enable_channel` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80026238` | `SequencePlayer::fade_channel` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_8002628C` | `SequencePlayer::set_channel_fx_flag` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_800262DC` | `SequencePlayer::set_channel_level` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80026330` | `SequencePlayer::set_tempo` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80029670` | `SequencePlayer::unmap_voice` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_8002976C` | `SequencePlayer::release_voice` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_800298E4` | `SequencePlayer::drop_late_voice_end` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80029A04` | `SequencePlayer::map_voice` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80029B18` | `SequencePlayer::find_voice` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80029BA0` | `SequencePlayer::find_sample` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80029D54` | `SequencePlayer::voice_volume` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80029E64` | `SequencePlayer::voice_fx_mix` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80029F5C` | `SequencePlayer::envelope_time_left` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_80029FA0` | `SequencePlayer::voice_pan` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_8002A024` | `SequencePlayer::reset_channels_for_sequence` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_8002A0CC` | `SequencePlayer::init_channels` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_8002A150` | `SequencePlayer::reset_channel` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_8002A318` | `SequencePlayer::set_channel_instrument` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_8002A6A4` | `SequencePlayer::remove_oscillator_events` | 1500 | 1500 | 0 | 0 | 0 | 0 |
| `func_8002ACE0` | `SequencePlayer::send_midi` | 1500 | 1500 | 0 | 0 | 0 | 0 |

Total: 1017 generated cases; worlds: 69491 exact, 972 but for stale event bytes, 37 undefined, 44 traps.

The undefined cases, by reason: an oscillator of a kind the game's pool does
not know (the worlds have a few), a tempo controller (0x29) or a sequence
event on a player without a target, the release of the sustain pedal with a
voice it holds, a sequence at its end.

## The ROM's sequences

In the gate every one of the 145 sequences is played for up to 250 handler calls: 29721 calls, each compared (5521 of them equal but for stale event bytes), 5297 voices started, 0 mismatches. The player's clock reached 0.19 s at least, 2.46 s in the median and 3.86 s at most (39 sequences reached their end and stopped within the calls).

A longer run for this report (`AUDIO_SEQPLAYER_STEPS=1200`, play tier only): 117,460 handler calls (19,910 equal but for stale event bytes), 20,575 voices started, 0 mismatches; 59 sequences played to their end; the clock reached 0.19 s at least, 10.50 s in the median, 17.71 s at most (a handler call advances the clock by 16 ms at most, the timer's interval). No call was undefined: the ROM's sequences reach neither the sustain pedal nor an unknown oscillator.

What the data of the ROM reaches (counted by the test, values not stored):
the sequences send five controllers only (0x07, 0x0A, 0x29, 0x41, 0x5B), so
none sends the sustain controller 0x40 or one of the fade controllers; every
instrument has tremolo kind 0 and vibrato kind 0 or 0x80 (9 of 119 have a
vibrato).

## Mutation check

195 mutants of the port, one change each (comparisons, boundaries, constants,
shifts, loop bounds, stores, the order and grouping of operations, swapped
fields, dropped calls), each run against the worlds of the entries of the
changed function (`scripts/mutate.py` of the worker; 600 worlds per entry,
1500 to 3000 for the reruns). **190 caught, 5 survived.**

The first round caught 176 of 192 and showed these gaps, which are closed:

| Mutant | Gap | Closed by |
|---|---|---|
| `new`: the oscillator flag always set | the adapter wrote the config's callback words without looking at the port's flag | the adapter writes a wrong word if the flag disagrees |
| sequence reader: loops switched off | the worlds' sequences stood within their first 250 events, before the loop ends | positions up to 6000 events |
| program change: `<=` the instrument count | the program was rarely the count itself | programs around the count |
| note-on: the tremolo flag and the vibrato oscillator swapped; a note without an allocation changed | a note-on rarely sounded (key map, mask, free voice) and rarely started an oscillator | worlds prepared for a note-on that sounds, with the channel's own oscillator settings and free oscillators |
| fade: the level compared in place of the target | the value was rarely the level or the target | fades to the channel's level and target |
| effect bus: `<=` the number of buses | the value was rarely the number itself | values around the number |
| key map: `key < key_max` in the second test | the key was rarely a bound of the sample the search looks at first | keys and velocities at the bounds of that sample |
| handler: the in-place change of the current event | (run against the wrong entry) | run against the handler |

The five survivors:

- `filter_key as i8` dropped in `refresh_channel_filter`: **equivalent**. The
  offset is cut to a signed byte afterwards, and the low eight bits of the
  difference do not depend on the sign of the operand.
- `(bank << 8)` in the program change: **equivalent with the tables the port
  can hold**. A bank select other than 0 gives a program of 128 or more
  either way, and the instrument table has room for 120.
- `MICROSECONDS_PER_MINUTE` off by 1 and off by 256: **nearly equivalent**.
  The controller divides the constant twice and multiplies by the quarter
  notes per tick (1/480 and the like), so a small change of the constant
  moves the result by a thousandth of a microsecond per tick and almost
  never across an integer. Half the constant is caught, and so are the
  other mutants of the controller (the offset 0x41, the sign of the value).
- `MIN_PEDAL_RELEASE` changed: **not compared by design**. It is used only on
  the path where the port deviates (the sustain pedal's release), which the
  adapter reports as undefined.

## Findings

### Bugs in the original [G]

- **[G, latent]** `func_80023008`, controller 0x40: releasing the sustain
  pedal with a voice whose note-off it held back reads two locals that this
  path never sets (`chan_state`, `vs`; stack slots): the envelope switch of
  some channel and the release time of some voice's sample, or a null. The
  port uses the event's channel and the released voice (libultra's source
  does). No sequence of the ROM sends the controller. **Deviation**
  (DEVIATIONS §1); the oracle does not compare the path. See the open
  questions.
- **[G, latent]** `func_8002241C`, events 22 and 23: an oscillator of an
  unknown kind leaves the handler's value unwritten. No instrument of the
  ROM has one. The port panics.
- **[G, unknown]** `func_80023008`, controller 0xFF: 0.0 / 0.0 (a fade to
  the current level while another is under way, with a fade time of exactly
  0x80) stops the console. Reproduced as a panic.
- **[G, latent]** `func_80023008`: `D_8007EA50` (32 words) is indexed by the
  channel byte unchecked. The port panics for a channel of 32 or more.
- **[G, latent]** `func_8002241C`, event 17: the stop walks 32 channels
  whatever the player has. The game's players have 32.
- **[G, reachable]** `func_80029A04`: the voice limit lets one voice more
  through. Reproduced.
- **[G, reachable]** `func_80023008`, note-on: the answer of the voice
  allocation is ignored; a note without a physical voice runs its whole
  life silently. Reproduced.
- **[G, latent]** `func_80023008`, controller 0xFE: a fade started by a
  message of the sequence stops after its first step, because its further
  steps are posted as events of type 1, which the handler ignores. No
  sequence of the ROM sends the fade controllers. Reproduced.
- **[G, latent]** `func_80022D1C`: for a meta event of an unknown type the
  parser writes no event and the function switches on stale stack (found by
  the cseq port). `CompactSequence::next_event` panics there.

### Decomp artefacts [D]

- **[D]** `func_80023008`: the matching C reads `vs` and `chan_state`
  uninitialised in the controller 0x40 path (above).
- **[D]** `TMidi.type` is the channel byte.
- **[D]** The channel byte +0x12 is `u8` in one view and `s8` in another;
  both match and compute differently.
- **[D]** `func_800221B0` calls `func_80026100` before the channel count and
  pointer are set.
- **[D]** `func_80021C8C`'s parameters `key`, `vel`, `vol` are rate, depth
  and delay; its result is a delay, not a volume.
- **[D]** `func_80029BA0`: `hi` and `lo` are swapped; `func_800298E4`:
  `found` means the opposite.
- **[D]** The mapping's note that `func_8002A024` to `func_8002A6A4` have no
  callers is wrong.
- **[D]** IDO's float-to-unsigned cast gives all ones for a negative result
  (see Q-2).

### Open questions [Q]

- **[Q-1]** (guide §10, uninitialised reads) The sustain pedal's release:
  the port deviates as described. Accept the deviation, or is another
  behaviour wanted (the path is unreachable with the ROM's sequences)?
- **[Q-2]** (answered) `docs/PORTING_GUIDE.md` §6.1 said a float cast to
  `unsigned` "wraps below zero". The sequence IDO compiles for `(u8) f` in
  `func_8002241C` tests the converted word and loads -1 when it is negative:
  -47.3 becomes 0xFF, not 0xD1 (found by the oracle with a tremolo deeper
  than its centre). The port had a private helper (`float_to_unsigned`).
  Should it move to `bt_core::math::float`, and the guide be corrected?
  Decided by the author (2026-11-10): yes. The helper is
  `bt_core::math::float::truncate_to_u32`, with its unit tests, and the
  player calls it; §6.1 of the guide says what the conversion does.
- **[Q-3]** The interrupt-mask calls are filtered out of the comparison
  instead of modelled (above). Accept, or model them as layer A does?
- **[Q-4]** The generated cases of the entries that take a player are
  refused by the adapter (no `World` mark), so the fuzz registry gets
  nothing from them. Accept, or should the layouts be made tight enough for
  the generator to build players?
- **[Q-5]** Nothing in the player sets a channel's message flags (+0x10),
  its envelope switch (+0x24) or the player's message queue (+0x84). Whether
  the game sets them elsewhere decides whether `GameMessages` and the
  channel's own envelope are live code. For `bt_audio::music` (layer C).
- **[Q-6]** The player owns the sequence struct; the music manager reads it
  too (`func_80025668`). Layer C reaches it through
  `SequencePlayer::sequence`. See also the cseq report's question about the
  loop counters in the cached asset.
- **[Q-7]** `SemitoneRatios` (two floats of initialised data) are ROM
  content under R-1.10 and are read at start-up; the caller of
  `SequencePlayer::new` passes them. They are 2^(1/12) and its inverse by
  their use; an exception under R-1.10a was not proposed, because a tuning
  value does not qualify by the rule's wording.

### Assumptions [A]

- **[A-1]** The bytes of an event that its kind does not use are never
  read. Checked for every event the player builds and reads; the oracle
  sees them only as stale bytes.
- **[A-2]** A fade's step is never negative (the one store takes the
  absolute value). With a negative step a fade can walk away from its
  target for ever, on both sides; the worlds have none.
- **[A-3]** A tempo of 0 microseconds per tick does not occur while a
  sequence plays (with it the handler reads a looping sequence without a
  delay for ever, on both sides); the worlds of the handler and of the
  sequence reader have none. It is covered for the tempo change (the
  guarded division) and the MIDI handler.
- **[A-4]** An oscillator's period is never 0 (it is 0x103 less a byte); 0
  would divide 0 by 0. The worlds have none.
- **[A-5]** `SequencePlayer::new` returns a fresh player; the original
  leaves alone what it does not write (the rest of the current event, the
  synthesizer's fields of the client node). The adapter leaves those bytes,
  so the oracle cannot see what the port has there.
- **[A-6]** The voice record's back pointer (+0x14 of a voice) is the voice
  itself for every mapped voice; the adapter writes it for the mapped
  voices and the port has no field for it.
- **[A-7]** The trap comparison treats the original's `break` (7 or 6) and a
  Rust division panic as the same end.

### Equivalence decisions [E]

In the module documentation: indices for pointers; the owned sequence
struct; events as an enum without their unused bytes; the oscillator trait;
the message callback; no interrupt masking; no heap; the dropped bank word;
the two-in-one effect calls; panics for reads through null, for an empty
queue and for an oscillator without a value; the sustain deviation; the
float-to-unsigned conversion (now `bt_core::math::float::truncate_to_u32`);
float order and traps; `ratio(i32::MIN)`.
