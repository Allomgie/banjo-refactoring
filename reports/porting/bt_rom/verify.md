# Porting report: bt_rom::verify (worker w7, wave 1b)

From `core1/crc.c`, the anti-tamper parts of `overlays/gl/dbDll.c`
(`gldbDll_entrypoint_1`, `gldbDll_entrypoint_2`), `overlays/gl/eeprom.c`
(`gleeprom_entrypoint_0`) and `overlays/gl/reflight.c`. Decomp `dd255b2`.
8 functions: 7 ported, 1 dropped (D-21).

Module: `crates/bt-rom/src/verify.rs`. Specifications:
`verification/specs/bt_rom/verify.toml` (the checksum, resident), and
`verify_gldb.toml`, `verify_gleeprom.toml`, `verify_glreflight.toml` (one per
overlay: the runner loads one overlay per image). Adapter and test in the
runner repository: `port_tests/src/verify.rs`, `port_tests/tests/verify.rs`.
Acceptance tests against the developer's ROM (skipped without
`BT_ROM`): `crates/bt-rom/tests/verify_rom.rs`.

## Functions

| Original | Rust | Cases (oracle) | Traps | Mismatches |
|---|---|---|---|---|
| `init_crc_check` | `CodeCrcCheck::restart` | 6,000 | 0 | 0 |
| `set_crc_entry` | `CodeCrcCheck::select_region` | 6,009 | 0 | 0 |
| `advance_crc_check` | `CodeCrcCheck::advance` | 6,000 | 0 | 0 |
| `do_crc_check` | dropped, D-21 (module doc, DEVIATIONS §3) | – | – | – |
| `gldbDll_entrypoint_2` | `tamper_flag_writes` (`TamperInputs::flag_writes`) | 500 | 0 | 0 |
| `gldbDll_entrypoint_1` | `tamper_marker_flag`, `tamper_marker_flags` (`TamperInputs::marker_flags`) | 500 | 0 | 0 |
| `gleeprom_entrypoint_0` | `eeprom_tamper_value` | 500 | 0 | 0 |
| `glreflight_entrypoint_0` | `reflight_tamper_value` | 500 | 0 | 0 |

No floats: no B-10 case, no `deviations_sec5.md`. No traps (no float
conversion or division; the unaligned code address that would be an address
error of the original is kept out of the ranges, see the spec).

Further tests of the port (unit tests in `verify.rs` and the ROM tests):

- All eight regions of the code inflated out of the user's ROM
  (`LoadedCode`) match the values in its
  build data (`the_code_of_the_supported_rom_matches_its_build_data`). That
  is the acceptance test of R-1.8 for the checksum, and it checks the layout
  constants (`CODE_REGIONS`, `CODE_SEGMENTS`, `BUILD_DATA_ROM_OFFSET`): a
  wrong offset gives a mismatch.
- A flipped bit in the first word of each region is found, except for the
  region whose build data has 0 bytes.
- Walking the machine takes one step per word plus one per region.
- The known values of a clean game: `0x01C003FE` and the top byte `0x10`,
  the flag numbers of the four groups and the signed shift of the marker
  flags.

## Findings: bt_rom::verify

- **[E]** `do_crc_check` and `crc_good` are dropped, `advance_crc_check` and
  its two helpers are kept as the machine `CodeCrcCheck` (D-21: the checksum
  is ported exactly and compared in the oracle, the penalty is not ported).
  The machine reads the code from a `CrcSource` (the user's decompressed
  ROM) instead of RAM; the 8 regions are the code constant `CODE_REGIONS`
  (the table `crc_entries` is initialised data in the C, a layout fact of the
  supported ROM by D-21). `check_code_regions` is a plain loop over the
  machine, not an original function; it is the "plain verification" of the
  module and the driver of the ROM test. The mapping's old note "implement as
  a no-op" is superseded.
- **[E]** The flag functions return the flag writes instead of calling the
  flag store (`func_800DA3B8`, `func_800DA544`, `core2/1EB3750.c`). The
  adapter turns them into the logged stub calls in the original's order.
- **[E]** `gldbDll_entrypoint_1` calls the two tamper entry points once per
  byte, interleaved with the flag calls. `tamper_marker_flag` is the per-byte
  unit; `tamper_marker_flags` the production form for a caller that has the
  two values. The oracle uses the per-byte form in the original's order and
  asserts that the array form gives the same eight flags.
- **[A]** The three tamper words are not variables with writers. From the
  assembly: `D_8007DB54` and `D_8007DB50` (= `D_8007DA60 + 0xF0`, the second
  is what `gleeprom_entrypoint_0` reads) are the stack slots at +0x1C and
  +0x18 of the thread entry `func_8001DE64` (`core1/1E35920`; its initial
  stack pointer is `D_8007DB70 - 16`, `osCreateThread`), which holds the
  RAM words at 0x802FB1F4 and 0x802FE1C0. A clean game has 0xAD090010 and
  0xAD170014, which decode as two `sw` instructions; the thread XORs them with
  these and keeps the result in the byte `D_8007DB79`. `D_80079D70 + 0x1EC`
  is the slot 0x14 below the top of the joy thread's stack: the local
  `eeprom_type` of `func_800166DC` (`osEepromProbe`, 2 for 16 Kbit; the
  thread sets the controller error byte if it is below 2). Check: the
  clean words give exactly the documented values, `0x01C003FE` and top byte
  `0x10`. Nothing in the runner can confirm the stack-slot reading, because
  the thread entries are not runnable there.
- **[Q, Q-10]** What lies at RAM 0x802FB1F4 and 0x802FE1C0 (far above the
  statically linked code) and so whether the two words can be computed from
  the ROM is not worked out. They are inputs of `TamperInputs`, and
  `TamperInputs::SUPPORTED_ROM` is the temporary constant `TODO(Q-10)`:
  `reflight_word = 0xAD090010`, `eeprom_word = 0xAD170014`, `eeprom_probe =
  2`. The literals 0xAD090010 and 0xAD170014 are the comparison values in
  the assembly of `func_8001DE64` (code, R-1.10); the controller port already
  derives the same key (`stick_scale_key`) from `D_8007DB54`. The
  rows are in `integration/deviations_sec3.md`.
- **[Q]** Nobody sets `TamperInputs` yet: the owner of the start-up (session)
  has to decide where the three words come from in the port: the constant, the
  platform's EEPROM probe for `eeprom_probe`, and later a computed value.
  The consumers, `ch/nests`, `gc/collectDll`, `su/jiggy` and the 32-bit flag
  copy every 1024 frames (`func_800DA130`), then call
  `TamperInputs::{eeprom_value, reflight_value, flag_writes}`.
- **[D]** The comment of `gldbDll_entrypoint_2` and the mapping name the flags
  `0x648..0x64F`, `0x660..0x667`, `0x688..0x68F`, `0x6A0..0x6A7`. The code
  writes `bit + 0x648/0x658/0x670/0x680` for the four groups of 8 bits, which
  are `0x648..0x64F`, `0x660..0x667`, `0x680..0x687`, `0x698..0x69F`. The port
  follows the code. Not among them: the flags the mapping names as read by
  game code (0x65A, 0x674, 0x678, 0x679); 0x64F and 0x64A are. Whoever ports
  those readers should check where they get their value.
- **[D]** `gldbDll_entrypoint_1` is declared `int` and returns nothing
  (K&R without `return`); `core2/1EB3750.c` declares it `void`. The port
  returns the flags instead.
- **[G, latent]** `gldbDll_entrypoint_1`: the flag number comes from a signed
  shift, so a top byte of 0x80 or more gives a flag below 0x9C4. Reproduced
  (the oracle's random stub values reach it).
- **[G, latent]** `advance_crc_check`: a byte count that is not a multiple of
  4 wraps and the loop runs on. Reproduced; the compressor writes multiples
  of 4.
- **[A]** The code the oracle checksums is inflated out of the developer's
  ROM (`LoadedCode`), in the original read from RAM. Both are the same
  bytes if the layout constants are right, which the comparison of every
  case also shows (a wrong offset in the segment table fails the oracle).
- **[A]** `rom_read_word` is a stub that writes nothing (PI bus): the original
  keeps `crc_bytes_remaining`, and its expected sums, stack locals, are 0 in
  the runner. The adapter hands back exactly that. The oracle therefore
  compares the control flow, the logged build-data addresses and the sums, but
  not the data values of the build data; the ROM test covers those.
- **[A]** The oracle keeps `next_crc_word` aligned and in the code: one random
  address plus aligned special values, because the original would raise an
  address error that a Rust panic cannot match.
- **[Q]** One of the eight regions (`func_8009B7C0`) has 0 bytes in the build
  data and checks nothing. Possibly the compressor failed to size it; not
  our concern, noted in the mapping.
- **[Q]** The hand-written thread `func_8001DE64` also writes `D_8007DB79`, a
  byte next to the counter of the CIC thread's seed queue. That is a second
  check outside this unit; a row is in `integration/deviations_sec3.md` (not
  examined).

## Decisions to check

1. The old mapping note for `core1/crc.c` ("implement as a no-op") is
   replaced: the checksum is kept as a verifiable machine, only the hang is
   dropped. This is how D-21 and the brief read ("ported exactly and
   compared"). Drop `check_code_regions` if the author prefers no checksum
   code at all.
2. Four specification files for one module, because three TUs live in three
   overlays and the runner loads one overlay per image. `SPEC` of the adapter
   is `verify.toml`; the other three are `SPEC_GLDB`, `SPEC_GLEEPROM` and
   `SPEC_GLREFLIGHT`. The coordinator needs four registry lines (all with the
   same `candidate`, which dispatches on the `rust` name and finds its state
   words by name in the file it gets).
3. `TamperInputs::SUPPORTED_ROM` as the temporary constants (Q-10).

## Mutation check

Script `scripts/mutate.py` of the worker (not committed): one change at a
time, then the oracle tests of the runner repository (`verify` and `crypt`), and
if they pass the tests of the port repository (unit tests and the two ROM
tests). 166 changes in `verify.rs` and `crypt.rs` together; the 112 for
`verify.rs` are:

- layout constants: build-data entry offsets, `BUILD_DATA_ROM_OFFSET`, each of
  the 8 region addresses and word offsets, `in_rom` of region 0, every number
  of both segments, the segment test (`<` to `<=`), the offset sign, the
  operand order of the subtraction;
- `word_at` length and byte order, the `in_rom` branch, the sign of the
  build-data address;
- the machine: the region of `restart`, the end test (inverted and off by
  one), the stored region, start address, reset values of both sums (changed
  and removed), the address of the byte count, the stride, the finished and
  remaining tests, the sign of the sum, `^=` to `|=`, the shift direction and
  three masks, the order of the sum and the shift, the byte order, both sums
  not stored, the word and byte steps (+8, -8, saturating, 1), both
  comparisons (inverted, removed, returning `true`), the next region (+2,
  same), the crc1/crc2 read offsets swapped, the entry stride;
- `check_code_regions`: the reported region, no restart, inverted test;
- the tamper values: both XOR constants (a bit), `^` to `|` and to a
  subtraction or addition, `MARKER_FLAG_BASE`, the unsigned shift, the shift
  width and mask, the shifted value, the 5 ways to break the OR of
  `tamper_flag_writes`, the 4 bases, 3 group edges, the bit test inverted and
  off by one, the flag number offset, the marker array indices and values,
  the `SUPPORTED_ROM` constants and the `TamperInputs` wiring.

Result for `verify.rs` (112 changes): 95 caught by the oracle, 17 caught only
by the port's own tests (the ROM tests and unit tests: the `ROM` side of the
code source, `check_code_regions`, the segment edges, the `SUPPORTED_ROM`
constants and the `TamperInputs` wiring, which the oracle does not call); 4 of
the 17 survived the first run and were closed with new assertions (below), so
no change of `verify.rs` survives. First run over both files: 120 caught by
the oracle, 37 by the port tests, 9 survivors; 5 were real gaps, closed, and 4
(in `crypt.rs`) are equivalent. The log is `scripts/mutation.log`.

Gaps found and closed (tests added to `verify.rs` and `crypt.rs`):

- the end of the core2 segment (`length`) was not tested: added;
- the clean eeprom word was only tested by the top byte of its value (the
  same top byte comes out for the reflight word): the full value `0x10080402`
  and the ORed word `0x11C807FE` are asserted now (this closes the clean
  eeprom word, the clean probe and the `eeprom_value` wiring);
- (the fifth gap, a negative `size` of `xor_with_key_stream`, is in `crypt`).

The mutation `check_code_regions inverted` made a test run for 8 minutes
(one test of the port repository did not end; I stopped it by hand, and the
unit test `empty_build_data_passes_every_region` fails for this change, so it
is counted as caught).

Equivalent changes in `verify.rs`: none.
