## Findings: bt_assets::cache (from core2/1EAED30.c, 1EAF950.c, 1EBE020.c, 1E837B0.c, 1E993C0.c)

Ported: 60 of the 67 functions of the unit, in `crates/bt-assets/src/cache.rs`
and the submodules `cache/slots.rs` (level 1, `core2/1EAED30.c`),
`cache/aged.rs` (level 2, `core2/1EAF950.c`, with the wrappers of
`core2/1E993C0.c`), `cache/stream.rs` (level 3, `core2/1EBE020.c`) and
`cache/budget.rs` (`core2/1E837B0.c`). Seven are replaced, not ported (D-20,
D-23: defragmentation; listed in `integration/README.md` for the mapping):
`func_800D5688`, `func_800D58AC`, `func_800D5804`, `func_800D6550`,
`func_800D6D68`, `func_800E4C7C`, `func_800E692C`. Nothing is deferred.

Compared against the original in the MIPS runner (decomp `dd255b2`, the
developer's ROM): 55 rows (53 distinct originals), 30599 cases, 0 traps, 0 mismatches; 926 cases are undefined in the port (not compared: the original is in memory the port does not have, see the findings). Specifications
`verification/specs/bt_assets/cache.toml` (slot table), `cache_aged.toml`,
`cache_evict.toml`, `cache_load.toml`, `cache_stream.toml`, `cache_init.toml`
and `cache_budget.toml`; adapter `port_tests/src/assets_cache.rs` and
`assets_cache_stream.rs`, test `port_tests/tests/assets_cache.rs`. The kind of
all five TUs is confirmed `snapshot` (global state, no hardware).

| Original | Rust | Spec | Entries | Cases | Traps | Undefined | Mismatches |
|---|---|---|---:|---:|---:|---:|---:|
| `func_800A9EC0` | `MemoryBudget::select_for_map` | `cache_budget.toml` | 1 | 506 | 0 | 0 | 0 |
| `func_800A9F14` | `MemoryBudget::age_cutoff` | `cache_budget.toml` | 1 | 505 | 0 | 0 | 0 |
| `func_800A9F30` | `MemoryBudget::has_free_memory` | `cache_budget.toml` | 1 | 500 | 0 | 0 | 0 |
| `func_800D56C4` | `SlotTable::release` | `cache.toml` | 1 | 603 | 0 | 0 | 0 |
| `func_800D5440` | `SlotTable::defer_release` | `cache.toml` | 1 | 603 | 0 | 0 | 0 |
| `func_800D5E54` | `SlotTable::defer_release` | `cache.toml` | 1 | 603 | 0 | 0 | 0 |
| `func_800D54F0` | `SlotTable::is_release_deferred` | `cache.toml` | 1 | 603 | 0 | 0 | 0 |
| `func_800D5E94` | `SlotTable::is_release_deferred` | `cache.toml` | 1 | 603 | 0 | 0 | 0 |
| `func_800D5E28` | `SlotTable::defer_release_and_clear` | `cache.toml` | 1 | 602 | 0 | 0 | 0 |
| `func_800D55DC` | `SlotTable::flush_deferred` | `cache.toml` | 1 | 600 | 0 | 0 | 0 |
| `func_800D5E74` | `SlotTable::flush_deferred` | `cache.toml` | 1 | 600 | 0 | 0 | 0 |
| `func_800D58CC` | `SlotTable::flush_all_deferred` | `cache.toml` | 1 | 600 | 0 | 0 | 0 |
| `func_800D5944` | `SlotTable::last_loaded_size` | `cache.toml` | 1 | 600 | 0 | 0 | 0 |
| `func_800D5FDC` | `SlotTable::set_last_loaded_size` | `cache.toml` | 1 | 602 | 0 | 0 | 0 |
| `func_800D5A04` | `SlotTable::is_loaded` | `cache.toml` | 1 | 606 | 0 | 0 | 0 |
| `func_800D5AB4` | `SlotTable::find_slot` | `cache.toml` | 1 | 604 | 0 | 0 | 0 |
| `func_800D5FE8` | `SlotTable::loaded_asset` | `cache.toml` | 1 | 606 | 0 | 0 | 0 |
| `func_800D5B24` | `SlotTable::mark_map_asset` | `cache.toml` | 1 | 600 | 0 | 0 | 0 |
| `func_800D6060` | `AgedCache::open_gap` | `cache_aged.toml` | 1 | 606 | 0 | 0 | 0 |
| `func_800D6254` | `AgedCache::find` | `cache_aged.toml` | 1 | 606 | 0 | 0 | 0 |
| `func_800D62E4` | `AgedCache::end_use` | `cache_aged.toml` | 1 | 606 | 0 | 368 | 0 |
| `func_800D66AC` | `AgedCache::reset` | `cache_aged.toml` | 1 | 600 | 0 | 0 | 0 |
| `func_800D6B0C` | `AgedCache::touch` | `cache_aged.toml` | 1 | 606 | 0 | 0 | 0 |
| `func_800D6C34` | `AgedCache::contains` | `cache_aged.toml` | 1 | 606 | 0 | 0 | 0 |
| `func_800D73CC` | `AgedCache::contains` | `cache_aged.toml` | 1 | 606 | 0 | 0 | 0 |
| `func_800D7050` | `AgedCache::adjust_holds` | `cache_aged.toml` | 1 | 609 | 0 | 0 | 0 |
| `func_800D70D0` | `AgedCache::adjust_holds_of_last` | `cache_aged.toml` | 1 | 603 | 0 | 0 | 0 |
| `func_800D70F8` | `AgedCache::adjust_holds_of` | `cache_aged.toml` | 1 | 618 | 0 | 0 | 0 |
| `func_800D7138` | `AgedCache::holds_of` | `cache_aged.toml` | 1 | 606 | 0 | 0 | 0 |
| `func_800D7184` | `AgedCache::adjust_pins` | `cache_aged.toml` | 1 | 609 | 0 | 0 | 0 |
| `func_800D71F4` | `AgedCache::adjust_pins_of_last` | `cache_aged.toml` | 1 | 603 | 0 | 0 | 0 |
| `func_800D721C` | `AgedCache::adjust_pins_of` | `cache_aged.toml` | 1 | 618 | 0 | 0 | 0 |
| `func_800D731C` | `AgedCache::texture_slot_of` | `cache_aged.toml` | 1 | 606 | 0 | 0 | 0 |
| `func_800BFC54` | `AssetCache::touch` | `cache_aged.toml` | 1 | 606 | 0 | 0 | 0 |
| `func_800BFC74` | `AgedCache::end_use` | `cache_aged.toml` | 1 | 606 | 0 | 363 | 0 |
| `func_800D6E54` | `AssetCache::collect_garbage` | `cache_aged.toml` | 1 | 605 | 0 | 0 | 0 |
| `func_800D6CEC` | `AssetCache::free_entry` | `cache_aged.toml` | 1 | 606 | 0 | 0 | 0 |
| `func_800D6C64` | `AssetCache::evict_all_but_resident` | `cache_evict.toml` | 1 | 600 | 0 | 0 | 0 |
| `func_800D6E54` | `AssetCache::collect_garbage` | `cache_evict.toml` | 1 | 605 | 0 | 4 | 0 |
| `func_800D5B34` | `SlotTable::get` | `cache_load.toml` | 2 | 620 | 0 | 0 | 0 |
| `func_800D5EB4` | `SlotTable::load_into` | `cache_load.toml` | 10 | 19 | 0 | 0 | 0 |
| `func_800E6950` | `SlotTable::load_inflated` | `cache_load.toml` | 1 | 10 | 0 | 0 | 0 |
| `func_800E6950` | `SlotTable::inflate_into` | `cache_load.toml` | 1 | 5 | 0 | 0 | 0 |
| `func_800D674C` | `AssetCache::get` | `cache_load.toml` | 2 | 620 | 0 | 0 | 0 |
| `func_800BFC34` | `AssetCache::get` | `cache_load.toml` | 1 | 604 | 0 | 0 | 0 |
| `func_800BFC94` | `AssetCache::get` | `cache_load.toml` | 1 | 604 | 0 | 0 | 0 |
| `func_800D725C` | `AssetCache::reload` | `cache_load.toml` | 1 | 604 | 0 | 191 | 0 |
| `func_800E4730` | `StreamLoader::find_slot` | `cache_stream.toml` | 1 | 605 | 0 | 0 | 0 |
| `func_800E47CC` | `StreamLoader::free_slot` | `cache_stream.toml` | 1 | 600 | 0 | 0 | 0 |
| `func_800E4AF0` | `StreamLoader::is_streaming` | `cache_stream.toml` | 1 | 605 | 0 | 0 | 0 |
| `func_800E4B1C` | `StreamLoader::free_slot_at` | `cache_stream.toml` | 1 | 604 | 0 | 0 | 0 |
| `func_800E4BB8` | `StreamLoader::cancel` | `cache_stream.toml` | 1 | 605 | 0 | 0 | 0 |
| `func_800E4CE8` | `StreamLoader::free_all` | `cache_stream.toml` | 1 | 600 | 0 | 0 | 0 |
| `func_800E488C` | `StreamLoader::step` | `cache_stream.toml` | 1 | 12 | 0 | 0 | 0 |
| `func_800D5D70` | `AssetCache::init` | `cache_init.toml` | 1 | 600 | 0 | 0 | 0 |

The undefined cases are 368 and 363 of `func_800D62E4`/`func_800BFC74` (an id
with no entry), 191 of `func_800D725C` (a cached entry without an asset) and
4 of `func_800D6E54` (an entry taken out of an empty cache): the original is
then in memory the port does not have. No case with a real asset is undefined
(the oracle counts such a case as a mismatch).

Not compared directly, and how they are covered:

| Original | Rust | Coverage |
|---|---|---|
| `func_800D6378`, `func_800D6408`, `func_800D61B4` | `AssetCache::evict_now`, `evict_by_age`, `AgedCache::remove` | they take a pointer into the array `D_8012B800`, which the spec format cannot give (an input is an object of its own). They run for real inside `func_800D6CEC`, `func_800D6C64` and `func_800D6E54` and are compared there (state, frees, stub log) |
| `func_800D55A0` | `SlotTable::init` | through `func_800D5D70` (the two queue blocks are compared) |
| `func_800D738C`, `func_800D73AC` | `AssetCache::table_type`, `table_is_compressed` | thin wrappers of `func_800D58FC` and `func_800D59C0`, compared in `bt_rom::tables` |
| `func_800E4BF4` and the steps 2 to 4 of `func_800E488C` | `StreamLoader::finish`, `step` | the table pool of a running stream holds the original's Huffman tables, which the port does not keep, so the heap record of the pool cannot be compared. `crates/bt-assets/tests/cache_rom.rs` drives the stream of every 7th compressed asset (and all larger ones) to its end and compares the output with the synchronous loader, and takes a running stream into the slot table. The decoder's primitives are compared in `bt_rom::compression` |
| queues that hold entries (`func_800D54F0` true, `func_800D55DC` releasing) | `SlotTable::is_release_deferred`, `flush_deferred` | the vectors of the original point into their own block, which the spec format cannot build; `crates/bt-assets/tests/cache_unit.rs` |

## Design

- **One owned value, three levels.** `AssetCache { slots, aged, streams,
  budget }`, no globals. The ROM, the frame counter, the model renderer's
  texture slots (`AnimatedTextures`), the gldb loader of type 10
  (`EncryptedAssetLoader`) and the wait for the graphics are parameters.
- **A loaded asset is `AssetData`**, a shared buffer with pointer equality
  (`ptr_eq`): the original compares and stores heap pointers, and the aged
  cache reloads an asset into its own buffer.
- **Stale entries are state.** `AgedCache` keeps all 136 entries and
  `SlotTable` all 130 slots: an entry that is taken out keeps its fields (the
  first version of the slot table dropped them and the oracle found a
  decremented count behind the table), and a new entry takes over the fields
  its kind does not set.
- **Reads of the ROM stay as the original makes them**, so the oracle compares
  the log of `rom_read_word`, `rom_dma_read`, `func_8001311C` and the loader's
  asynchronous stubs.
- **Freed assets are returned** by every function that releases (`Release`,
  `Eviction`, `Vec<AssetData>`), so a caller sees what the original's
  `heap_free` was given, and in which order.

## What the oracle compares, and the test double

- The state of the cache (all 136 entries as 12-byte records, the 130 slots in
  three arrays, the counters, the cursor of the collection, the two queue
  pointers), the result, the log of the stubs and the heap records in order.
  The entries are sorted (entry i has the id 2i or 2i+1, or 1037+i in the
  loading specification); asset pointers are one of a few values that nothing
  dereferences, or objects of the case, or the token of a served block.
- The two queues start as empty vectors of the game's vector type. The first
  push grows one by `heap_realloc` (five elements); the adapter reports the
  blocks with the contents the original's vector code leaves, using the
  runner's allocator addresses.
- `func_800DBA84`, `func_800DBBF8`, `func_800DBB9C`, `func_8001A2B0`,
  `func_8001BDAC`, `_gldbDll_entrypoint_0` and `osWritebackDCache` are stubs
  (R-7.4: later waves, the OS). The reads of the cartridge are ROM-DMA stubs;
  the adapter's `RomSource` serves the same ranges and logs them as the
  original's stubs. The hand-written loader (`func_80117248`) and its
  functions run for real; its set-up `func_801168F0` is the set-up function of
  the loading specification. The assets of the loading specification are named
  by id: 1041 to 1056 (type 6, compressed, small), and one or two of every
  type the game has, uncompressed (439, 2507, 2508), several chunks (3106),
  models (1599, 7575), and the encrypted 2762 (the stub).

## Mutation check

39 mutations, one at a time, each run against the whole oracle test (the port was rebuilt for each; the file was restored after each). Script `scripts/mutate.py` of the worker (not kept in the repositories).

- **35 caught by the oracle.** Slot table: a get hit that counts two, release at count 0 and countdown by two, the table full one slot early, the queues not switching at a flush, the last-slot index after a load, the map flag kept by a get, the compressed flag bit, the capacity boundary of `func_800D5EB4`, the last size and the inflated size of the header. Stream: the code budget of a slot, the free-slot marker, the state after the first step. Aged cache: the same-frame and previous-frame tests of the get, the busy bit, the 135-entry boundary, the comparison of the gap search, the id of a vacated entry, the stale boundary `age + 1 < frame`, kind 1 released by the collection, the collection threshold (0.85), the step back of the cursor, the budget of the light pass, the cutoff of the collection, the kinds of mode 3, the holder mask, `end_use` for a touched-twice model, the same-frame test of the touch, the offset passed to the animated-texture slot. Memory policy: the kilobyte factor, the free-memory comparison, both values of the age cutoff.
- **3 caught by the unit tests, not by the oracle:** the flush releasing one time too many (the oracle's queues are empty), both ends of the resident id range of `func_800D6C64` (the oracle's ids are 0 to 271), and the rounding of an odd size (no asset stored as it is has an odd size on the ROM; the test builds its own tiny ROM).
- **1 equivalent:** `rem != 0` against `rem > 1` in the rounding up to 16 of `func_800D5EB4`: the size is even at that point, so the remainder is never 1.

Five mutations survived the first run and led to changes of the specifications: the boundaries of the capacity (one entry per capacity next to the size of each of the three uncompressed assets), the busy bit, the stale boundary, the collection cutoff and the kinds of mode 3 (frame counters and ages close to each other in the specifications of the table, the aged cache and the loading, and the collection compared a second time in `cache_aged.toml`), and the animated-texture offset (models with animation data, 1601, 1644 and 1909, in the loading specification). One surviving mutation had a pattern that rustfmt had changed (the age cutoff); it was fixed and caught.

## Findings: bt_assets::cache

- **[G, latent]** `func_800D61B4` (through the evictions): taking an entry out
  of an empty cache counts the entry count below zero and clears the memory
  before the array; the collection can reach it with a stale cursor. The port
  panics ("undefined in the port"). Fragment `deviations.md`.
- **[G, latent]** `func_800D725C`: a cached entry without an asset makes the
  reload load into a new block that nothing keeps and answer NULL. Panics in
  the port.
- **[G, latent]** `func_800D5EB4`: a compressed asset is written into the
  caller's buffer with no bound (only the uncompressed branch compares the
  capacity). The only caller passes the cached asset's own buffer. Panics when
  the output does not fit.
- **[G, latent]** `func_800D62E4` (via `func_800BFC74`), `func_800D70D0`,
  `func_800D71F4`: an id with no entry, or no entry asked for yet (`D_8011B910`
  is -1 at the start), index the array at -1 and change the 12 bytes before it.
  Panics in the port.
- **[G, latent]** `func_800D6408`, `func_800D6378`: the result is
  uninitialised for the kinds without a case; no caller reads it. The port
  returns `Eviction::Undefined`.
- **[G, unknown]** `func_800D674C`: the switch over the table type has no case
  for 4 and 11 to 15, so the entry keeps the kind, lock bits and texture slot
  of the entry it took the place of. The supported ROM has no such asset.
  Reproduced (the entry is made in place).
- **[D]** Fifteen functions are declared without parameters and work with the
  caller's `$a0` (`func_800D62E4`, `func_800D6C34`, `func_800D6CEC`,
  `func_800D7138`, `func_800D731C`, `func_800D73CC`, `func_800D738C`,
  `func_800D73AC`, `func_800BFC54`, `func_800BFC74`, `func_800D5E54`,
  `func_800D5E74`, `func_800D5E94`, `func_800E4AF0`, `func_800E4BB8`); two are
  declared `void` and their callers use the answer (`func_800BFC54`,
  `func_800D738C`). `decomp_notes.md`.
- **[D]** The 12-byte entry has eight views; `D_8011B914` is a static with no
  symbol. `decomp_notes.md`.
- **[E]** The heap side flag `D_8012B7E6` is kept as a field that changes
  nothing (the side of the heap is D-20's). The two scratch words `D_8012B440`
  and `D_8012B444` are locals; every use writes them first.
- **[E]** `func_800D6E54` asks `memory_is_plentiful` only where the original
  calls `func_800A9F30` (after the 85% test), so the stub log has the same
  calls.
- **[A]** `func_800A9F30` is compared with the zero that the stack holds after
  a reset (the heap query is a stub that writes nothing); the port takes the
  heap's answer (`bt_core::memory::largest_free_block`, fixed, DEVIATIONS §4)
  as a parameter.
- **[A]** The side of the heap an allocation comes from is not compared.
- **[A]** The waits of the hand-written loader: the adapter logs
  `func_800132BC` after each read from the second on and `func_8001334C` once
  at the end, the pattern the original shows for every asset of the
  specification; the position of the waits is the decoder's progress, which
  `bt_rom::compression::load` does not expose. The loader's buffer halves
  alternate (`D_80011000`, `+0x800`).
- **[A]** The oracle's served heap hands out blocks from 0x80F80000 upward in
  order; the adapter reports the vector blocks and the first stream's struct
  with those addresses (raw pointers inside a new block are compared as bytes).
- **[Q]** The kinds are named after the table type that produces them
  (`kind::TYPE_7`, ...) because what the types are is open (the TU's open
  question). Types 0 (models), 2, 3, 6 (animations), 7, 8, 9 and 10 exist in
  the ROM; the cache treats 7 and 8 differently from the others.
- **[Q]** `Entry::pins` (the low nibble of byte +0xA) is read by no ported
  function (only the defragmentation did); it is kept because the callers
  (`func_800D71F4`, `func_800D721C`) change it and it is part of the 12-byte
  record.
- **[Q]** `func_800D5A04`, `func_800D5E28`, `func_800D5FE8`, `func_800D7138`,
  `func_800D725C` and `func_800D73AC` have no caller in the decomp
  (`dd255b2`); their doc comments say so.
