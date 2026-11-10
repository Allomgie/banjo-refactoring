# Porting report: bt_audio::engine (worker w2, wave 3a layer A)

From `core1/1E3ECA0.c` (decomp `dd255b2`): `func_80027170`, the cents-to-ratio
helper (libultra's `alCents2Ratio`). The other function of the TU,
`func_80027200`, belongs to `bt_platform::audio_backend`. The file also
defines the interface the players of the engine share, `Synthesizer`. It
defined a second one, `WaveSource`, until the author's decision D-26 (see
[Q] below).

Module: `crates/bt-audio/src/engine.rs`. Specification:
`verification/specs/bt_audio/engine.toml`. Adapter and test in the runner
repository: `port_tests/src/audio_engine.rs`, `port_tests/tests/audio_engine.rs`.
The reports of the submodules: [`engine/evtq.md`](engine/evtq.md),
[`engine/sndplayer.md`](engine/sndplayer.md).

## Functions

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80027170` | `cents_to_ratio` | 2026 | 0 | 0 |

Verification kind: **snapshot**, confirmed. The function is pure, but its TU
holds `func_80027200`, which writes a global, and the kind is per TU.

## The synthesizer interface

`Synthesizer` has one method per call of the sound player into the
synthesizer (`bt_platform::audio_backend`); the table is in the module doc.
The operations: `add_client` (`func_800267F0`), `allocate_voice`
(`func_800268D0`), `start_voice` (`func_80026CB0`), `set_volume`
(`func_80026BE0`), `set_pan` (`func_80026DE0`), `set_pitch` (`func_80026E90`),
`set_fx_mix` (`func_80026F40`), `stop_voice` (`func_80026FF0`), `free_voice`
(`func_80027090`), and two that are not calls in the original: `set_fx_bus` (a
store into the voice record) and `fx_bus_count` (a read of the synthesizer).
The sequence player (layer B) uses the same calls and will add what else it
needs. A player that needs a wave record calls `SoundBanks::wave` itself, with
the ROM and the frame counter it is given (see [Q] below).

## Findings: bt_audio::engine (from core1/1E3ECA0.c)

- **[G, latent]** `func_80027170`: for -2^31 the loop never ends (the negated
  argument is shifted right arithmetically and never reaches zero). The port
  panics. DEVIATIONS fragment.
- **[Q]** B-10: below about -151,200 cents the result is subnormal; the
  console returns 0, the port a subnormal value. Measured with the range
  -190,000 to -150,000: 1073 of 2026 cases differ. Unreachable through the
  callers (a key number times 100, a detune byte, a pitch bend, a vibrato
  depth); accepted by the standing rule. The specification's range starts at
  -150,000. `deviations_sec5.md` fragment.
- **[Q]** (answered) `bt_audio` may use `bt_assets` and `bt_core` only
  (R-3.2), but `SoundBanks::wave` takes a `bt_rom::read::RomSource`, which
  `bt_audio` cannot name. The port asked for a wave through the trait
  `WaveSource`, which the owner of the ROM implemented with
  `SoundBanks::wave`. A re-export of `RomSource` by `bt_assets`, or a
  dependency of `bt_audio` on `bt_rom`, would make the trait unnecessary.
  Decided by the author (2026-11-10, D-26, R-3.2): `bt_assets` re-exports
  the trait (`bt_assets::RomSource`), and `WaveSource` is gone. The players
  take the ROM (`&impl RomSource`, or `&dyn RomSource` in the sequence
  player's `Context`) and the frame counter, and call `SoundBanks::wave`
  directly; they never read the ROM themselves. The behaviour is the same,
  and so are the oracle tests' cases.
- **[Q]** The three extra arguments of the voice start (`filter_enabled`,
  `filter_frequency`, `delay` of `VoiceStart`) are named after the sequence
  player's locals and the fields the synthesizer stores them in; the sound
  player passes zero. Layer B should confirm or rename them.
- **[A]** Voices are named by `VoiceId` (client and state index) instead of
  the address of a voice record embedded in the client's state. The
  synthesizer, when it is ported, keeps the records; nothing in the players
  reads them (the one store, the effect bus, is a method).
- **[E]** The squaring loop is kept: `powf` would not give the same bits.
- **[E]** Registration returns a `ClientId` instead of taking the player's
  address and handler: the owner of the players calls their handlers.

## Mutation check

12 changes to `cents_to_ratio` (the sign test, both constants, the bit test,
the multiplication, the squaring, the shift, the start value, the order of
multiply and square, the negation), each run against the entry: **11 caught, 1
survived**. The survivor is equivalent: `cents >= 0` to `cents > 0` only moves
0 to the other branch, where the loop does not run either.

## For the reviewer

- The shape of `Synthesizer` (names, `VoiceId`, `VoiceStart`), because layer B
  builds on it.
- `cents_to_ratio(i32::MIN)` panics.
