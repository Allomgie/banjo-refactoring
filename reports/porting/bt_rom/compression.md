# Porting report: bt_rom::compression (coordinator, stage 2.0)

Ported by the coordinator, not a porter (decision D2 of I9, 2026-11-09): the
inflate cores are hand-written assembly with no matching C, and every asset of
wave 2 depends on them. Decomp `dd255b2`.

From the three decoders of the game:
- the core1 inflate: the C front-end `core1/1E33CF0.c` (6 functions) and the
  hand-written core `core1/1E33E20`; its exact copy in the boot segment
  (`boot/1140.c`, 6 functions, and the hand-written unit at `0x12A0`; the
  mnemonic sequence of the two cores is identical);
- core2's streaming decoder: 7 of the 19 functions of `core2/1EBE020.c` (the
  other 12 are the cache, `bt_assets::cache`, and one getter,
  `bt_assets::anim`);
- core2's hand-written loader `core2/1EF0820` (`func_80117248` and its
  decoder), with the table builder and the storage set-up of
  `core2/1EF01E0.c`.

Module: `crates/bt-rom/src/compression.rs`. Oracle tests in the runner
repository: `port_tests/tests/compression.rs` (core1) and
`port_tests/tests/compression_core2.rs` (core2), and through the harness
specifications `verification/specs/bt_rom/compression.toml` (core1, a sample)
and `compression_boot.toml` (the boot copy, with the boot segment loaded) in
`port_tests/tests/compression_spec.rs`. Acceptance test against the
developer's ROM: `crates/bt-rom/tests/compression_rom.rs`. The six DEFLATE
tables are derived from RFC 1951 in code (R-1.10b, approved 2026-11-09;
`docs/ROM_CONTENT_EXCEPTIONS.md`).

## Functions

The inputs are ROM content (I9): every compressed asset of the developer's
ROM, the encrypted ones (type 10) after decryption with `bt_rom::crypt` for
core1 (core2 reads the ROM directly, so it gets the 10,095 assets that are not
encrypted); mutated copies (one to four flipped bits); streams built from own
data for every error path and quirk, and their mutants. No case prints or
stores ROM bytes (D5).

| Original | Rust | Cases (oracle) | Mismatches |
|---|---|---|---|
| `func_8001C2AC` → `func_8001C2F0` → `func_8001C324` and the core (`inflate`, `inflate_block`, `inflate_dynamic`, `inflate_stored`, `inflate_fixed`, `huft_build`, `inflate_codes`) | `inflate` | 10,330 assets, 5,168 mutated assets (1,052 undefined in the port), 910 own streams and mutants (291 undefined) | 0 |
| `func_8001C1E0` (the cursor variant) | `inflate`, `Inflated::input_len`, `Inflated::aligned_len` | 646 assets | 0 |
| `func_8001C26C`, `func_8001C28C`, `func_8001C2D8` and the accessors `func_8001D30C`, `func_8001D31C`, `func_8001D32C` | `Inflated::checksums`, `Inflated::len` (and `InflateFailure`) | 646 assets | 0 |
| `func_8001C1C0`, `func_8001D1E0` (the fixed tables, built once at boot) | none: built in every call | – | – |
| The boot copy: `func_8000062C` and its core (hasm `0x12A0`) | `inflate` | 1,000 compressed assets (a sample), 235 encrypted assets | 0 |
| The boot copy's getters `func_80000658`, `func_800005EC`, `func_8000060C` | `Inflated::len`, `Inflated::checksums` | 50 each | 0 |
| The boot copy's `func_80000560` (cursor variant) and `func_80000540` (the fixed tables) | `inflate`; none | not run: the bodies of `func_8001C1E0` and `func_8001C1C0`, above | – |
| `func_800E4D28` | `Stream::block_header` | 10,095 assets, every block | 0 |
| `func_800E5EC0`, `func_800E589C` | `Stream::prepare_dynamic` | every dynamic block | 0 |
| `func_800E4E54` | `Stream::decode_step` | every step of every dynamic block | 0 |
| `func_800E659C`, `func_800E5390` | `Stream::fixed_block` | every fixed block | 0 |
| `func_800E6728` | `Stream::stored_block` | every stored block | 0 |
| `func_80117248`, `func_80116F30`, `func_80117448`, `func_801174F4`, `func_80117824`, `func_8011797C`, `func_80117A08`, `func_80116914` | `load` | 10,095 assets | 0 |
| `func_801168F0` (points the loader at its buffers) | none: `load` has its own | – | – |

Times (release, one thread each): core1 assets 190 s, mutated assets 149 s,
own streams 30 s; streaming decoder 166 s; loader 153 s.

## What the oracle compares

- **core1:** after each case the output size (`D_8007C700`), both checksums
  (`D_8003F760`, `D_8003F764`), the end of the stream (`D_8007D158`) and the
  destination bytes plus 64 bytes after them, which must be untouched. The
  destination lies below the source, so the original's limit is the distance
  between them, which the port gets as `limit`. A case the port reports as
  `InflateError::Undefined` is counted and not compared; on the real assets
  there must be none (the test asserts it).
- **Streaming decoder:** the harness does what the cache's state 1 does (the
  stream struct, the first chunk, the cursor at 2) and then drives the
  original's primitives in the order of the cache's state machine. After every
  call it compares the fields the decoder moves (bit buffer, bit count, cursor,
  ROM offset of the next chunk, bytes written, the last-block flag) and the
  yield result of `func_800E4E54`; at the end the output and the chunk reads,
  in order. The chunk read `func_8001311C` is a ROM stub (I9).
- **Loader:** `func_80117248(offset, stored size, DST)` after
  `func_801168F0`, with the reads `func_80013324`/`func_80013224` as ROM stubs
  and the waits as plain stubs. Compared: the output, the return value and the
  reads it starts (offset and size, in order).

## Findings: bt_rom::compression

- **[E]** The globals of the core1 inflate become return values: `Inflated`
  (size, end of the stream, checksums) and `InflateFailure` (the checksums and
  bytes written before the error; the original sets the size to 0 and keeps the
  end pointer of the previous call). The destination limit, which the original
  computes from the addresses of source, destination and work buffer, is a
  parameter (`NO_LIMIT` where nothing lies above).
- **[E]** The fixed Huffman tables are built in every call; the original builds
  them once at boot and fails on every fixed block without them. The cost is two tables
  of 288 and 30 codes per call (not measured; a `OnceLock` would remove it
  if it ever shows). The interrupt lock of `func_8001C2F0` is the OS.
- **[E]** The table builder keeps the original's structure (gzip's
  `huft_build`, one pool per block), because on a corrupt stream the tables
  decide what happens: the sorted symbol list `v[]` is kept between the tables
  of a call, an entry for unused code space reuses the value of the entry
  before it, and the code-length code is not checked. Found by the oracle on
  two mutated assets, where the original looped and ran into an exception
  while the port went on: a symbol from a slot of `v[]` that no table of the
  call has written comes from the stack contents before the call, which the
  port had taken as zeros. Such an entry is now undefined in the port. While
  looking for the cause, the pool was also bounded by the work buffer (2,560
  entries of 4 bytes in core1, 1,280 of 8 bytes in core2), past which the
  original writes over other memory; no test reaches that bound (see the
  mutation check).
- **[E]** The three decoders share one decoder. `Stream` keeps the streaming
  decoder's shape: one method per primitive the cache calls, the code budget a
  parameter (`STREAM_CODE_BUDGET`, the cache's 0x9C4: a call yields after
  `budget + 2` codes), the 0x1800-byte chunk reads from the next ROM offset.
  `load` keeps the loader's reads: 0x800 bytes into the two halves of its
  buffer, started and waited for in the original's order through
  `AsyncRomReads`. The cache itself (slots, states, heap blocks) is
  `bt_assets::cache`, layer B.
- **[E]** core2 checks nothing; the port keeps core1's checks for all three
  and bounds the output of core2 by its buffer (the header's size). Every
  compressed asset decodes the same in all three, so no asset reaches a check.
- **[G, latent]** Four rows in `docs/DEVIATIONS.md` §1: the ignored error in a
  fixed block (reproduced); the unchecked table builder (reproduced, except
  where it reads memory from before the call or outside the work buffer); the
  unchecked literal, the reads past the stream and the distance before the
  output (literal reproduced, the rest undefined in the port); core2 without
  checks (deviation: core1's checks).
- **[D]** Three rows in `docs/DECOMP_NOTES.md`: `func_8001C26C` has no
  `return` (the boot copy has it); the work buffer `D_8000E800` is declared
  three ways; `func_800E4D28` uses raw offsets beside the TU's six views of the
  stream struct.
- **[D, mapping]** `boot hasm 0x12A0` was mapped to `bt_platform::os` ("N64
  start-up, no port"); it is the boot copy of the inflate core and belongs here.
  The note of `1EF0820` said it is called by the streaming decoder; its caller
  is `func_800E6950`, the synchronous load by asset id. Both corrected in the
  mapping.
- **[A]** The boot copy: the two cores have the same mnemonic sequence, and
  the C front-ends the same bodies (apart from the missing `return`, which
  compiles the same). Since the runner loads the boot segment
  (`Image::load_boot`, stage 2.0), `compression_boot.toml` runs the port
  against the boot copy itself; the cursor variant and the init are covered
  through their core1 bodies.
- **[A]** `func_80117248` returns the end of its output in the destination,
  not the destination; its only caller ignores it. `load` returns the output.
- **[Q]** `Stream::position` is public so that the oracle can compare the
  stream's input position after every call; the cache does not need it. It is
  the state the original's struct holds, so it stays.
- **[Q]** Wave 1 (`bt_rom::read`) says that `func_80013224`, `func_800132BC`,
  `func_80013324` and `func_8001334C` have no caller in the game. The loader
  `core2/1EF0820` calls all four (wave 1 counted only C callers). Corrected in
  a commit of its own.

## Runner changes for this module

- **`sd`** (MIPS III store doubleword) is carried out in the code hook: the
  inflate core clears its counts with eight `sd $zero`. Tested by
  `runner/tests/store_doubleword.rs` (VERIFICATION §3).
- **ROM stubs** (I9): `Machine::set_rom_stubs` replaces a cartridge read by a
  copy of the ROM range into guest memory (VERIFICATION §3).
- **`mips_runner::rom`**: the paths of the developer's ROM (`BT_ROM`,
  `BT_DECOMPRESSED_ROM`, or `runner.local.toml`), checked by SHA-1 before
  anything reads them.

## Mutation check

Driver: `claude-workspace/wave2/mutate_compression.py` (not in the
repository). Each change to `compression.rs` ran four stages and stopped at
the first that failed: A the port's unit tests, B the ROM acceptance test,
C the core1 oracle, D the core2 oracle (C and D on every 20th asset,
`BT_ORACLE_STEP=20`; the own streams of C in full). Without a change all four
are green. 34 changes: 31 caught (A 23, B 5, C 1, D 2), 3 survived.

The changes: the checksum (mask, order), the header and the alignment, the
unwinding at the end, the length and distance tables and `low_bits`, the bit
input (one bit more than needed), the stored complement and the two limit
tests, the code counts, the three repeat codes and their bound, the distance
before the output, the test for unused code space, the table builder (the
space given to the longest length, the incompleteness test, the clamp of the
lookup bits, the value reuse of unused code space, the known slots of the
symbol list, the pool bound), the code budget of a step, the chunk offset,
the output bound of core2, and the loader's reads (no refill, the wrong half,
no final wait).

The first run had five survivors; two were gaps in the tests, now closed:
- The value reuse of unused code space in the code-length code
  (`dummy_no_reuse`): no stream reached it. New own stream in the oracle and
  unit test `unused_space_of_the_code_length_code_reuses_the_entry_before_it`
  (two dynamic blocks: the first leaves small symbols in the sorted list, the
  second reads codes from the unused space); the original decodes it as the
  port does.
- The loader's final wait (`load_no_finish_all`): only a stream followed by
  padding leaves a started read unwaited. Unit test
  `load_waits_for_the_reads_it_started`.

The three survivors:
- `PAST_END` 4 → 1 and 4 → 0: equivalent for every test. The value only
  decides when a corrupt stream that goes on decoding past its end becomes
  undefined: a valid stream looks ahead at most a byte at its very end and
  stops, and in the runner the memory after the source is zero, as the port's
  reads past the end. The 4 is a margin chosen in the port, not a value of the
  original.
- The pool bound `>=` → `>`: it differs only for a table that reaches exactly
  entry 2,560 of the work buffer, which no test builds. No test reaches the
  bound at all: no asset and no mutant of the runs asked for a table that
  large. It follows the size of the buffer in the original.
