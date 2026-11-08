# Porting report: bt_rom::tables (worker w11, wave 1b)

From `boot/1270.c` (`func_80000670`, the seed of the overlay table) and six
functions of `core2/1EAED30.c` (the asset table queries). Decomp `dd255b2`.
7 functions, all ported; the rest of `core2/1EAED30.c` is `bt_assets::cache`.

Module: `crates/bt-rom/src/tables.rs`. Specification:
`verification/specs/bt_rom/tables.toml`. Adapter and test in the runner
repository: `port_tests/src/rom_tables.rs`, `port_tests/tests/rom_tables.rs`.
Acceptance tests against the developer's ROM (skipped without `BT_ROM`):
`crates/bt-rom/tests/tables_rom.rs`.

## Functions

| Original | Rust | Cases (oracle) | Traps | Mismatches |
|---|---|---|---|---|
| `func_80000670` | `OverlayRomTable::seed_core2` | not run (see below) | – | – |
| `func_800D58FC` | `asset_type` | 507 | 0 | 0 |
| `func_800D593C` | `asset_count`, `ASSET_COUNT` | 500 | 0 | 0 |
| `func_800D5950` | `stored_size` | 507 | 0 | 0 |
| `func_800D5DB8` (a copy of the above) | `stored_size` | 507 | 0 | 0 |
| `func_800D59C0` | `is_compressed` | 507 | 0 | 0 |
| `func_800D5A6C` | `rom_offset` | 507 | 0 | 0 |

No floats: no B-10 case.

## What the oracle sees, and what it cannot

- **`func_80000670` is not run.** It lies in the boot code, which the runner's
  image leaves out (VERIFICATION §3: "except the boot code"; the lookup fails
  with `NotFound`). Per the brief I stopped at that function: it has no oracle
  entry. It writes two linker symbols into entry 0 of `D_80012010`. Evidence
  instead: the two constants equal the symbols in the decomp's
  `undefined_syms.us.txt` (checked by hand, and pinned by a unit test), the unit
  tests check that only entry 0 changes, and the ROM test checks the range lies
  inside the ROM. **[Q for the runner]** loading the boot code (or running a
  boot function) would close this.
- **`rom_read_word` is a stub that writes nothing,** so the original works on
  what its scratch words `D_8012B440`/`D_8012B444` held, which the state words
  make random. The oracle thus compares the arithmetic on random table words
  (type mask, flag bit, shift by 6, the signed difference of two offsets, the
  base) and the logged address of each read (`table + 4 * id`, `+ 4`), in order.
  The adapter's `RomSource` logs the same stub call and hands the port the
  scratch words in the order the original reads. The real table is checked by
  the ROM test, not by the oracle.
- The table address `D_8011B900` is read from the build (`[[rom]]`) and the
  adapter asserts it equals `ASSET_TABLE_ROM_OFFSET`; the data base
  `D_8012B448` is a state word with the one value, asserted equal to
  `ASSET_DATA_ROM_OFFSET`. The logged addresses compare the first constant
  against the original at every read.

## ROM test (`tables_rom.rs`, with `BT_ROM`)

On the user's NTSC-U ROM (the compressed `.z64`):

- the offsets of the assets run back to back from `ASSET_DATA_ROM_OFFSET`
  through all 0x3666 assets to the extra word at the end of the table, and the
  last asset ends inside the ROM (this pins `ASSET_TABLE_ROM_OFFSET`,
  `ASSET_DATA_ROM_OFFSET`, `ASSET_COUNT`, the shift by 6 and the signed size);
- sizes are never negative;
- 235 assets have type 10, with ids 2549 to 2814, the evidence of
  `bt_rom::crypt`;
- the loader of type-10 assets can be written on the queries: `stored_size`,
  rounded up to even, read from `rom_offset` with `RomSource::read`, then
  `decrypt_asset` with `Cic6105` gives a positive unpacked size for all 235
  (`crypt_rom.rs` carries its own copies of the table constants; it could use
  this module);
- the core2 range lies inside the ROM.

## Findings: bt_rom::tables

- **[E]** The scratch words `D_8012B440`/`D_8012B444` disappear: every query
  writes them before it reads them (also in the cache half of the TU), so the
  port works on locals.
- **[E]** Where the table lies is a code constant, `ASSET_TABLE_ROM_OFFSET`
  (`assets_ROM_START + 8`, the initialised word `D_8011B900`) and
  `ASSET_DATA_ROM_OFFSET` (`assets_ROM_START + 0xD9A4`, which `func_800D5D70`
  puts into `D_8012B448`). Layout knowledge of the supported ROM (D-21, R-1.1),
  not table content; the table words are read from the ROM at run time.
- **[E]** `func_800D5950` and `func_800D5DB8` are one Rust function with both
  names (duplicates, guide §6.7). The signed difference is kept (`i32` from two
  unsigned offsets). Ids are not checked, as in the original; a read outside the
  ROM panics.
- **[E]** `func_800D593C` is the constant `ASSET_COUNT` (0x3666); the table has
  one word more, which `stored_size` reads for the last asset.
- **[D]** Two identical functions in one TU (`func_800D5950`, `func_800D5DB8`).
  Row in `decomp_notes.md`.
- **[Q]** `OverlayRomRange` is in the type catalogue already, as a provisional
  entry of `bt_platform::overlay`. The port keeps the type in `bt_rom::tables`,
  next to the seed and the table. The catalogue entry's module should change;
  I could not edit it from a fragment.
- **[Q]** The upper flag bit of the table word is unused by the queries (the
  TU's open question).
- **[Q]** R-1.10 reads `D_8011B900` as initialised data. It is the ROM address
  of the table itself, so it cannot be read from the ROM before it is known, and
  it is a number that describes the ROM (R-1.1). Treated as a layout constant;
  please confirm.

## Mutation check (shared with `bt_rom::read`; driver `scripts/mutate.py`)

Changes to `tables.rs`: the type mask, the flag shift and masks, the compressed
bit (other bit, inverted), the offset shift and mask, the entry stride, the
sign of the address arithmetic, reading the wrong entry, the subtraction order,
the next-entry offset (+8, +0), the order of the two reads, saturating instead
of wrapping, the sign and base of `rom_offset`, every layout constant, the
count, and the seed (wrong entry, start and end swapped, clearing the other
entry). 22 run, 22 caught: 20 by the port tests (the layout constants by the
ROM test with `BT_ROM`, the bit operations by unit tests), and two only by the
oracle (the offset masked to 25 bits, which needs random table words; the order
of the two reads, which the scratch words show). The core2 range constants
could not be patched by the script (the text occurs twice because a unit test
pins them); changing either makes `the_core2_range_is_that_of_the_supported_build`
fail. None survived. Without `BT_ROM` the layout constants are checked by the
oracle's logged addresses only.
