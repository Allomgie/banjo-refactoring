# Porting report: bt_assets::sound (worker w3, wave 2 layer A)

From `core2/1EC2350.c`, the audio half: the instrument table and the
wave-record cache (17 functions). Decomp `dd255b2`. The sprite animator of the
same TU is `bt_render::sprite` and is not part of this port;
`func_800E8E70`, the blocking ROM read, is `bt_rom::read::RomSource::read`
(ported in wave 1) and is a ROM-DMA stub in the oracle.

Module: `crates/bt-assets/src/sound.rs`. Specification:
`verification/specs/bt_assets/sound.toml`. Adapter and test in the runner
repository: `port_tests/src/assets_sound.rs`, `port_tests/tests/assets_sound.rs`.
Acceptance test against the developer's ROM (skipped without `BT_ROM`):
`crates/bt-assets/tests/sound_rom.rs`.

## Functions

17 originals, 15 Rust items, all ported. Cases are the oracle test of the
runner (`BT_ROM` set: every case reads the cartridge); no traps (no floats, no
division), no undefined cases, no mismatches.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800E8F68` | `WaveRecord::loop_descriptor_offset` | 1500 | 0 | 0 |
| `func_800E8F8C` | `SoundBanks::load_wave_record` | 1532 | 0 | 0 |
| `func_800E9048` | `SoundBanks::instrument_count` | 1500 | 0 | 0 |
| `func_800E9054` | `SoundBanks::instrument_wave_count` | 1502 | 0 | 0 |
| `func_800E9070` | `SoundBanks::retain_wave` | 1508 | 0 | 0 |
| `func_800E90A4` | `SoundBanks::release_wave` | 1508 | 0 | 0 |
| `func_800E90D8` | `SoundBanks::wave` | 1508 | 0 | 0 |
| `func_800E9300` | `SoundBanks::wave` (sequence pool) | 1504 | 0 | 0 |
| `func_800E9320` | `SoundBanks::wave` (sound-effect pool) | 1504 | 0 | 0 |
| `func_800E9340` | `SoundBanks::load_instrument` | 1504 | 0 | 0 |
| `func_800E93AC` | `SoundBanks::instrument` | 1502 | 0 | 0 |
| `func_800E93CC` | `SoundBanks::read_table_header` | 1502 | 0 | 0 |
| `func_800E9438` | `SoundBanks::load_instruments` | 1502 | 0 | 0 |
| `func_800E94E4` | `SoundBanks::reset_cache` | 1500 | 0 | 0 |
| `func_800E9574` | `SoundBanks::init` | 1500 | 0 | 0 |
| `func_800E95AC` | `SoundBanks::evict_older_than` | 1512 | 0 | 0 |
| `func_800E96B0` | `SoundBanks::evict_idle` | 1502 | 0 | 0 |

The whole test takes 16 s. `func_800E9574` runs the real start-up on the
developer's ROM (119 instruments, 938 waves, read through the ROM-DMA stub) in
1500 cases with random starting state; `func_800E9438` runs the same loop for
a random instrument count of -2 to 120.

Verification kind: **snapshot**, confirmed (the TU has global state and no
hardware). No floats: no B-10 case, no `deviations_sec5.md`. Two more runs
on top of the table: `func_800E90D8` on full caches (1008 cases, 64 undefined,
0 mismatches) and the start-up reads with 15 patched instrument counts (see
below); the runner test is `assets_sound` (3 tests, 34 s).


## What the oracle sees, and what it cannot

- **The cache block is compared as bytes.** `D_8012D690` is one state block of
  0x4ED0 bytes; the port's fields are written back into it after every call,
  so a byte the original changes and the port does not (or the other way
  round) is a mismatch. The bytes that no field of the port covers (slot 79 of
  the per-slot arrays, the slot-79 wave record, the six header bytes) are the
  random bytes of the case and stay as they are on both sides.
- **The ROM read is a stub with a log.** The port reads through `RomSource`;
  the adapter hands it a source that records every read (offset, length) and
  serves it from the cartridge. From those reads the adapter makes the
  original's stub calls (destination, offset, size, pool) and the bytes the
  DMA writes into its destination. The oracle compares the log, so the
  offsets and lengths the port reads are checked against the register values
  of the original, including the two linker constants.
- **The staging area is the adapter's.** The original reads a wave record into
  `D_8012D960` (block +0x2D0) and copies it; the port reads into the slot. The
  adapter writes the unrelocated record into +0x2D0 itself, so the content of
  the staging area is not tested (it is the cartridge range the log names).
  The assumption is [A] below.
- **Random states are not all reachable.** Independent random fields cannot
  express "the pool counter equals the number of occupied slots". The ranges
  keep every index inside its table. The one inconsistent state that matters
  (a counter that says there is room and no free slot) needs 32 occupied slots
  in a row and did not occur in the 25 000 cases of the main specification; the
  second specification (`sound_full_pools.toml`, `func_800E90D8` only) draws
  every slot as occupied and reaches it: 1008 cases, 64 of them the
  sound-effect pool's slot 79, which the port does not have (undefined, not
  compared). Eviction and the full-pool path occur in the main specification:
  the counters are drawn around the capacities of 32 and 47.
- **The ROM has one instrument count.** `func_800E93CC` and the start-up compute
  where the wave records start from it, and the cartridge gives 119 only. The
  test `table_sizes_match_the_original` runs them again on an in-memory copy
  of the cartridge with 15 other counts (the two bytes patched; nothing is
  stored or printed), so the rounding and the signed arithmetic are tested.
- **The pool limits come from the build.** Four `[[rom]]` words hold
  `D_80123514` and `D_8012351C` for both pools (the second element by a byte
  offset, `D_80123514+4`); the adapter builds `PoolLimits` from them, as the
  game's start-up does from the ROM. (Before stage 3.0 the port had named
  constants, compared with pool 0's words and, for pool 1, through the
  results.)

## Findings: bt_assets::sound (from core2/1EC2350.c)

- **[G, unknown]** `func_800E90D8`: a full pool whose slots are all held
  returns, and marks as used, the pool's *first* slot, whatever it holds,
  instead of failing or waiting. The caller gets another wave's record. Needs
  32 held sound-effect waves (47 sequence waves) at once. Reproduced.
  DEVIATIONS fragment.
- **[G, latent]** `func_800E90D8`: the free-slot search falls through to the
  slot after the pool's last one. For the sound-effect pool that is slot 79,
  on top of the instrument table's header; for the sequence pool slot 47, the
  first of the other pool. Only with a counter that disagrees with the slots.
  The port reproduces slot 47 and panics for slot 79 (`NO_FREE_SLOT`); the
  adapter reports that as undefined (the original's result depends on memory
  the port does not have). DEVIATIONS fragment.
- **[G, latent]** `func_800E90A4`: an unconditional byte decrement; a release
  without a retain wraps to 255 and the wave is never evicted. Reproduced.
- **[G, latent]** unchecked table sizes (`func_800E9438`, `func_800E9054`,
  `func_800E93AC`, `func_800E90D8`): 120 instruments and 940 waves are the
  capacities, the supported ROM has 119 and 938. The port panics. The callers
  keep to the tables (the sequence player tests a program number against the
  count before it stores it, `core1/1E39CE0.c`, and searches the waves of an
  instrument from 0 to its wave count, `core1/1E411A0.c`); the sound ids that
  reach `func_800E9320` are not checked.
- **[D]** `func_800E9300`, `func_800E9320`: declared `void`, but the callers
  use the result as the pointer to the wave record; it is the result of
  `func_800E90D8`, still in `$v0`. The specification compares it.
- **[D]** `func_800E9070`, `func_800E90A4`: the second parameter is unused and
  the callers pass 0 or 1; the first is the record pointer typed `s32`.
- **[D]** `func_800E9574` (declared `int`) and `func_800E96B0` return nothing
  and no caller reads the register.
- **[D]** One block, four views: see the DECOMP_NOTES fragment. The decomp's
  `CacheE90D8.waves[80]` runs over the table header at slot 79; the header
  (`D_80131CE0`), the entries (`D_80131CF6`) and the pool counters
  (`D_80132558`) are inside `D_8012D690`.
- **[D]** `core2/1EB5C70.c` `func_800DC548` calls `func_800E9320()` without
  arguments.
- **[Q, decided 2026-11-10]** The pool limits are initialised data of the TU
  (`D_80123514`, `D_8012351C`). The porter had them as named constants
  (`Pool::slots`, R-4.11). The author decided that they are ROM content the
  code indexes at run time (R-1.10): `PoolLimits::from_words` builds them from
  the words of the core2 data segment at start-up and `SoundBanks::new` takes
  them, like the sine table (D-18).
- **[Q]** What the two pools are. The callers say pool 0 is the sound player's
  sound effects and pool 1 the sequence player's instrument waves; the
  mapping lists it as open. The port's names follow the callers.
- **[Q]** What `func_800E8F68` is for. It has no caller. It compares two words
  of a wave record and returns the address of the first if they differ. The
  port calls it `loop_descriptor_offset`, which is a guess from the mapping
  (words 8 and 9 as a loop's start and end).
- **[Q]** Whether `func_800E90D8`'s full-pool fallback is reachable in play.
- **[A]** The staging area `D_8012D960` has no other reference in the decomp
  (grep over `src`, `asm` and `include`), so dropping it is invisible. The
  oracle does not test its content (see above).
- **[A]** Nothing but this TU reads `D_80123510` (the start-up flag) in the
  decomp's source; the port keeps it as `ready`.
- **[A]** `unknown2_ROM_START` (0x01A14580) and `unknown3_ROM_START`
  (0x01A46560) are linker symbols that the runner's image does not list; the
  port has them as constants of the supported ROM. They are checked by
  behaviour: the first through the offsets of the stub log (the header and
  every instrument read), the second through the bytes of every relocated
  wave record.
- **[E]** The PI handle choice (the `pool` argument of the read) disappears:
  the port has one ROM. The adapter takes the value from its own input for the
  stub log. Same argument as `bt_rom::read`.
- **[E]** The staging area and the 0x12-byte heap block disappear: the port
  reads straight into the table or the slot (D-20). The adapter reports the
  block of `func_800E9438` to the oracle (allocation, the last entry read, and
  the free).
- **[E]** `func_800E9300`, `func_800E9320`, `func_800E90D8` are one method
  with the pool as a parameter (guide §6.7); `func_800E9574` is `init`, which
  keeps the order of the original (reset, header, entries, flag).
- **[E]** The cache is state, not an optimisation (D-23): the ages, the
  reference counts and the lookup table decide which wave a caller gets, so
  they are ported and not replaced by a resident table.
- **[E]** Pointers into the block become indices: a wave record pointer is a
  `WaveSlot`, an instrument pointer is the instrument's index.

## Mutation check

87 changes to the port, one at a time, each run against the entries of the
changed function (and the functions that call it); the script is
`scripts/mutate.py` of the worker (not part of the repositories). The list:
the wave record read (index, record size, relocation, sample field, slot) and
the two linker constants (11), the table header (rounding, byte order, base;
8), the instrument loader (sum, order, loop bound; 6), the instrument read
(3), the wave count field and the count's width (3), reference counts (4),
`wave` (hit, refresh, both full tests, the age of the eviction, the fallback
slot, the free-slot search, every store, the pool of the lookup, the load
itself; 18), the pool limits (5), the eviction (every test, the age in both
directions and as signed, every store, the pool of the lookup; 11), the idle
age (2), the reset (8), the start-up sequence (4) and the loop descriptor (4).


First run: **80 caught, 7 survived**. Of the seven:

- *Gaps in the specification or the test, closed* (5):
  - `hdr +11 -> +12` and `hdr mask -4 -> -2` (the rounding of the wave
    records' start): the ROM has one instrument count (119, odd), and the
    header is read from the ROM. Closed by the test
    `table_sizes_match_the_original`, which runs `func_800E93CC` (and the
    start-up for four more counts) on an in-memory copy of the cartridge with
    other counts patched in (two bytes; both sides read the patched copy; 15
    counts, negative and above 0x7FFF among them).
  - `retain saturating`: a reference count of 255 was never drawn. The field
    now has 255 as a special value.
  - `wave slot end default`: the free-slot search that finds nothing was never
    reached (a free slot is drawn one time in four and the counters are
    independent of the slots). Closed by the second specification,
    `sound_full_pools.toml`, with every slot occupied, and its test
    `full_pools_match_the_original` (1008 cases, 64 of them undefined: the
    sound-effect pool's slot 79).
  - `loop last byte only`: the two words of `func_800E8F68` differed only in
    the lowest byte. The specification now draws words that differ in a higher
    byte only.
  All five are caught by the final specifications.
- *Equivalent* (2):
  - `hdr +11 -> +10`: the entries' end `18 * count + 10` is even, and rounding
    an even number down to a multiple of four gives the same as rounding that
    number plus one: `(n + 10) & -4 == (n + 11) & -4` for even `n`. (The
    original's `+ 11` is the "round up the 8-byte header plus the entries to a
    multiple of 4": `(8 + n + 3) & -4`.)
  - `wave instrument as u8`: the port stores the instrument number as 16 bits
    like the original; an 8-bit store gives the same for the numbers 0 to 119
    (the table has 120 entries, so no other number is a valid index). Not
    distinguishable by any input the function can take.

Final: 85 of 87 caught, 2 equivalent, none surviving that is a gap.


## For the reviewer

- The public fields of `SoundBanks` (the oracle builds it from the original's
  memory); a constructor from the ROM alone is `new` plus `init`.
- `Pool` and `WaveSlot` are new types; the catalogue entries are in the
  `types.toml` fragment.
- `NO_FREE_SLOT` is a panic message that the adapter matches; a `Result`
  would add an error type for a state the game cannot reach.
