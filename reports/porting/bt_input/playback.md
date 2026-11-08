## Findings: bt_input::playback (from overlays/gl/record.c)

Ported: all 5 functions of the overlay as methods of `DemoPlayback` in
`crates/bt-input/src/playback.rs`, with `#[doc(alias)]` for both the overlay
names and the resident trampoline names (`_glrecord_entrypoint_N`, which the
callers use and the controller's deferred entry waits for). Nothing is
deferred.

Status `ported`, compared in the MIPS runner (decomp `dd255b2`, overlay
`glrecord` loaded at its link address, I4):
`verification/specs/bt_input/playback.toml`, 2,537 cases, 0 traps, 0
mismatches. The kind `snapshot` is confirmed.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `glrecord_entrypoint_0` | `DemoPlayback::next_input` | 500 | 0 | 0 |
| `glrecord_entrypoint_1` | `load_records` | 507 | 0 | 0 |
| `glrecord_entrypoint_2` | `position_in_bytes` | 500 | 0 | 0 |
| `glrecord_entrypoint_3` | `start_demo` | 530 | 0 | 0 |
| `glrecord_entrypoint_4` | `stop_demo` | 500 | 0 | 0 |

### Design

`bt_input` depends only on `bt_core`, so the asset cache is not reachable. The
trait `DemoAssets` is the seam: `flag_next_acquire` (`func_800D5B24`),
`section_of_map` (`_gcsectionDll_entrypoint_4`), `acquire` (`func_800D5B34`),
`release` (`func_800D56C4`). The owner (game side, with `bt_assets`)
implements it. The oracle stubs the four calls on both sides (R-7.4: the
asset cache is an interface of the architecture) and compares their calls and
arguments in order. The asset the stub hands out is a state block at an
unrelated global (`D_8012D960`), whose address the stub returns, so the
size word and the records the original reads are real. The controller's
deferred per-frame update (`func_8001608C`) calls `next_input(&mut PadData)`
where it calls `_glrecord_entrypoint_0`; the session calls `start_demo` and
`stop_demo`.

### Mutation check

45 deliberate changes (`scripts/mutate.py playback`, log
`scripts/mutate_playback.log`): the constants (fallback retraces, id base and
stride, record size), each byte of the record and its endianness, the cursor
step, the end comparison, the choice between record and fallback, each of the
three written pad fields and the untouched error byte, the retrace count, the
return value, the count from the size, the rewind, the position scale, and in
the start: the stop of the running demo, the fallback value, the flag, the
order of the calls, the id arithmetic, the size endianness, the record offset;
in the stop: the handle, the release, what stays. 44 caught at first, 1 gap
(records read from the wrong byte offset after a start: the state compare
sees only the pointer and count). Closed: the adapter now asserts that the
records the Rust side holds are the bytes the original's pointer refers to,
after every call. All 45 are caught.

### Findings

- **[G, unknown]** `glrecord_entrypoint_0` moves the cursor on, then tests
  `cursor < count`, so the record at the last index is never played; that
  call uses the fallback and reports the end. Whether the last record is a
  terminator by design is not known. Reproduced. (DEVIATIONS row.)
- **[G, latent]** `glrecord_entrypoint_3` does not check that the asset cache
  returned an asset (a full table gives 0, then it reads address 0). The
  interface requires an asset. (DEVIATIONS row.)
- **[G, latent]** `glrecord_entrypoint_4` keeps the records pointer, count and
  cursor after releasing the asset, so a later `glrecord_entrypoint_0` reads
  freed memory. The port keeps the records, so it reads valid data.
  (DEVIATIONS row.)
- **[D]** The record's field names mislead (`buttons` and `stick` are the
  stick x and y, `held` is the button mask, `state` is the frame's length in
  VI retraces); `PlaybackInput` is the first four bytes of the caller's
  `ContPad1608C`, so it is an alias of `PadData`, not a type; `D_8012D5B0` is
  declared as a three-word struct but is a 0x16-byte state;
  `glrecord_entrypoint_1` has an unused third parameter and an `s32` pointer;
  `glrecord_entrypoint_4` is `int` without `return`. (DECOMP_NOTES rows.)
- **[Q] Answered:** the dossier asked whether the `state` byte is a camera or
  game-state cue. It is the frame's length in VI retraces: the controller
  update passes it to the frame timer `func_800D8FA0`, which clamps it to 1
  to 15; the fallback record says 2.
- **[Q]** `func_800D5B24` sets a flag (`D_8012B7E6`) that the next
  `func_800D5B34` reads and clears (it passes it to the decompression, in the
  case of a compressed asset, and a type-0 asset gets 2); its meaning is not
  worked out, so `DemoAssets::flag_next_acquire` is named by what it does.
- **[Q] Functions without a caller:** `glrecord_entrypoint_2` (marked);
  `glrecord_entrypoint_1` is called only by `_3`.
- **[E]** The Rust playback owns decoded records; the count is their number
  (the original computes it from the asset's size word at the load, so the
  two cannot differ in the game). `stop_demo` leaves records and cursor as
  the original does. The unused third parameter of `_1` has no counterpart.
  `next_input` writes the three pad fields and leaves the error byte;
  `_4` returns nothing (no `return` in the C). The wrap of `section +
  13 * demo_index + 0xC57` is `wrapping_*` and compared with full-range
  inputs.
- **[A]** The oracle's records pointer is never NULL and the count is at most
  6 records; with a count of 0 nothing is read through the pointer. The state
  byte at +0x15 and the padding are not modelled and compared as untouched.
- **[A]** The stub of `func_800D5B34` returns the address of `D_8012D960`, a
  bss symbol of the build; if the build changes, the number in the
  specification changes with it.
