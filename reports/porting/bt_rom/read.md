# Porting report: bt_rom::read (worker w11, wave 1b)

From `core1/1E2A0E0.c` (the PI DMA helpers: 9 functions; the audio manager in
the same TU is `bt_platform::audio_backend`) and `func_800E8E70` of
`core2/1EC2350.c`. Decomp `dd255b2`. 10 functions: 7 ported (as 5 Rust items),
3 not ported (platform).

Module: `crates/bt-rom/src/read.rs`. Specification:
`verification/specs/bt_rom/read.toml`. Adapter and test in the runner
repository: `port_tests/src/rom_read.rs`, `port_tests/tests/rom_read.rs`.
Acceptance tests against the developer's ROM (skipped without `BT_ROM`):
`crates/bt-rom/tests/tables_rom.rs` (shared with `bt_rom::tables`).

## Functions

| Original | Rust | Cases (oracle) | Traps | Mismatches |
|---|---|---|---|---|
| `rom_dma_read` | `RomSource::read` | 676 | 0 | 0 |
| `func_8001311C` (fixed 0x1800 bytes) | `RomSource::read` | 509 | 0 | 0 |
| `func_800E8E70` (two PI handles) | `RomSource::read` | 788 | 0 | 0 |
| `func_80013224` | `AsyncRomReads::start` | 545 | 0 | 0 |
| `func_800132BC` | `AsyncRomReads::finish_one` | 500 | 0 | 0 |
| `func_80013324` | `AsyncRomReads::start_and_finish` | 545 | 0 | 0 |
| `func_8001334C` | `AsyncRomReads::finish_all` | 500 | 0 | 0 |
| `func_80012F60`, `func_80012F6C` | not ported (addresses of the PI queue and handle) | – | – | – |
| `func_800131C0` | not ported (creates the PI queues and the PI manager) | – | – | – |

No floats: no B-10 case, no `deviations_sec5.md`.

## What the oracle sees, and what it cannot

The original reads the cartridge with `osPiStartDma` and a message queue; the
runner cannot run the bus, so the libultra calls are stubs and the DMA writes
nothing (R-7.4). The port reads a ROM image through `RomSource`. So the
comparison is not "same bytes", it is:

- The adapter makes the port's read on a synthetic image (a byte pattern, no
  ROM content) and checks it copied exactly `devaddr .. devaddr + size`. For
  `AsyncRomReads` the port's counter is compared as a state word.
- From that range the adapter derives the log of stub calls the original makes
  (its model of the cut into 128 KB transfers, the queue waits and the cache
  calls), and the oracle compares it with the log of the real function. This is
  the test of the equivalence argument of the module doc: the original's
  transfers are one contiguous range in order, and the rest carries no
  behaviour. It also checks the handle and queue of `func_800E8E70` for both
  pools (the addresses `func_80012F60`/`F6C`/`EE8`/`EF4` return, which run for
  real).
- Runner limit (not a decomp artefact): `osPiStartDma` has seven arguments; the
  stub logs `$a0..$a3` (handle, priority, direction, device address). The
  destination, the size and the queue are on the stack and are not logged. The
  destination and size are still compared through `osWritebackDCache` and
  `osInvalDCache`, which are register arguments.
- The port's own code is a copy and a counter; the copy is tested by the
  adapter's assertion and by the unit tests, the counter by the oracle.

## Findings: bt_rom::read

- **[E]** `rom_dma_read`, `func_8001311C`, `func_800E8E70` are one Rust method,
  `RomSource::read(offset, dst)`, with the three names as aliases (guide §6.7:
  the same read, differing only in how the original cuts it into requests and
  in the priority). Each stays an entry of the specification and is compared
  with the one function. The 128 KB cut, the cache writeback and invalidation,
  the PI queue and handle and the `pool` argument disappear (module doc;
  ARCHITECTURE §5; guide §6.6).
- **[E]** `AsyncRomReads` keeps only the counter `D_8003CC70`. The read is done
  at the start (a Rust function that borrows the destination cannot keep it);
  the stack of started reads (`D_800769CC`, `D_800769D0`) was cache
  bookkeeping and is not kept, so the adapter writes those words itself as its
  model of the original. A wait with nothing started would hang the thread on
  the console (waiting for a message); the port's counter wraps, as the
  original's does.
- **[E]** `func_80012F60`, `func_80012F6C`, `func_800131C0` are not ported: the
  queue, the handle and the PI manager are the platform. **[A]** Nothing else
  reads the queue or the handle; `func_800E8E70` is their only caller in
  `core2/1EC2350.c` and is covered. The guide's rule that functions without
  callers are ported does not apply: they have callers, and no Rust meaning.
- **[G, latent]** `rom_dma_read`: the loop that cuts a read into 128 KB
  transfers advances `vaddr`, and `osInvalDCache(vaddr, size)` after it uses the
  advanced pointer with the whole size: the first blocks of a large read are not
  invalidated and the range beyond the buffer is. The oracle confirms it (the
  adapter's log has it). The port has no cache. Row in `deviations.md`.
- **[G, latent]** `func_80013224`/`func_800132BC`: the stack of started reads is
  two arrays one word apart, so with two reads started the second overwrites the
  size of the first; the wait invalidates the newest range though the queue
  delivers the oldest completion first; a wait with nothing started hangs.
  The only caller, core2's loader (`core2/1EF0820`), waits for each read before
  it starts the next, so at most one is pending and the overlap is not
  reached; it waits for nothing only on a corrupt stream that runs past its
  stored bytes, where `bt_rom::compression::load` stops as undefined
  (corrected 2026-11-09). Row in `deviations.md`.
- **[D]** `func_80013324` has no parameters and calls `func_80013224` through an
  unprototyped alias with no arguments; it works because `$a0..$a2` still hold
  its caller's; its only caller, core2's loader, sets them before the call.
  The port gives them as parameters; the oracle passes them as inputs. `func_80013224` and `func_800E8E70` declare the size as a pointer. The
  comment of `func_800132BC` says "oldest", the code takes the newest. Rows in
  `decomp_notes.md`.
- **[Q]** How the platform hands over the ROM. `RomSource` is the trait of
  ARCHITECTURE §2; `RomImage` holds the whole file in memory (33 MB). The
  image is the cartridge (the compressed ROM, `.z64` big-endian, R-1.4), not the
  decompressed one the decomp also builds. Byte-swapped dumps (`.v64`, `.n64`)
  are not handled here. A platform that streams or maps the file implements the
  trait itself.
- **[Q, corrected 2026-11-09]** This report said the asynchronous functions
  have no caller: wave 1 counted only callers in the C. The hand-written loader
  `core2/1EF0820` calls all four, and its port `bt_rom::compression::load`
  reads through `AsyncRomReads` (`reports/porting/bt_rom/compression.md`), so
  they stay. `func_800E8E70` has callers too: the instrument and wave cache of
  its TU (`bt_assets::sound`, wave 2), first at start through
  `func_800E9574`.

## Mutation check (shared with `bt_rom::tables`; driver `scripts/mutate.py`)

Each change ran the port's unit and ROM tests (`BT_ROM` set), and the oracle
where the port tests missed it. Changes to `read.rs`: counter increments and
decrements (amount, direction, absent), `start` not reading or reading at
+1, `finish_one` (2, saturating), `start_and_finish` (no start, no finish),
`finish_all` (`> 1`, unsigned test), `with_pending`, `pending()`, `RomImage`
(end exclusive, copy from 0, offset +1, one byte beyond allowed), `read_word`
(little-endian, 3 bytes). 20 changes: 18 caught (by the port tests, the
counter ones also by the oracle), 2 survived:
- `start_and_finish` with the two calls swapped: equivalent (the counter
  commutes and the read is done either way).
- `RomImage` accepting a read one byte beyond the image: it still panics, from
  the slice index with another message; a gap in the tests of the message. Closed
  by `a_read_one_byte_beyond_the_image_panics` (the change now fails it).
Changes that make the counter wrap in a loop (`finish_one` counting up or not
counting) hang `finish_all`; they ended at the time limit, which counts as
caught. Changes to the adapter's model of the original (block size, the empty
last transfer, the invalidation from `vaddr`, the priority and the pool test of
`func_800E8E70`): 5 of 5 caught by the oracle, which shows the log comparison
bites and that the model describes the original, including its invalidation bug.
