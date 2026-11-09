## Findings: bt_assets::level::stream (from overlays/gs/maker.c)

Ported: all 26 functions of the unit (`gsmaker_entrypoint_0` to `_25`, decomp
`dd255b2`) in `crates/bt-assets/src/level/stream.rs`. Nothing is deferred and
nothing is replaced. The kind of the TU is confirmed `snapshot` (the functions
read and write a stream object and, through the asset cache, the cache's
globals; no hardware).

Compared against the original in the MIPS runner (developer's ROM): 51 rows of
the specifications, 25,865 cases, 0 traps, 0 undefined, 0 mismatches.
Specifications `verification/specs/bt_assets/level/stream.toml` (reading and
writing on a stream object of the case), `stream_open.toml` (opening, with the
cache running for real) and `stream_close.toml` (closing over an asset);
adapter `port_tests/src/level_stream.rs`, test `port_tests/tests/level_stream.rs`.
The port repository's `tests/level_stream_rom.rs` opens the set-up asset of
every map with the ROM.

| Original | Rust | Spec | Entries | Cases | Traps | Mismatches |
|---|---|---|---:|---:|---:|---:|
| `gsmaker_entrypoint_0` | `Reader::close` (mode 3) | `stream.toml` | 1 | 500 | 0 | 0 |
| `gsmaker_entrypoint_0` | `Writer::discard` (mode 4) | `stream.toml` | 1 | 500 | 0 | 0 |
| `gsmaker_entrypoint_0` | `Reader::close` (mode 2, the cache) | `stream_close.toml` | 1 | 600 | 0 | 0 |
| `gsmaker_entrypoint_1` | `Reader::open_asset` | `stream_open.toml` | 3 | 1,444 | 0 | 0 |
| `gsmaker_entrypoint_2` | `Reader::open_map_setup` | `stream_open.toml` | 1 | 604 | 0 | 0 |
| `gsmaker_entrypoint_3` | `Reader::open_asset` | `stream_open.toml` | 1 | 606 | 0 | 0 |
| `gsmaker_entrypoint_4` | `Reader::from_memory` | `stream_open.toml` | 1 | 603 | 0 | 0 |
| `gsmaker_entrypoint_5` | `Writer::new` | `stream.toml` | 1 | 500 | 0 | 0 |
| `gsmaker_entrypoint_6` | `Writer::finish` | `stream.toml` | 1 | 500 | 0 | 0 |
| `gsmaker_entrypoint_7` | `Reader::read_u8`, `Writer::write_u8` | `stream.toml` | 2 | 1,000 | 0 | 0 |
| `gsmaker_entrypoint_8` | `Reader::read_bytes`, `Writer::write_bytes` | `stream.toml` | 2 | 1,000 | 0 | 0 |
| `gsmaker_entrypoint_9`, `_11` | `Reader::read_u32`, `Writer::write_u32` | `stream.toml` | 4 | 2,000 | 0 | 0 |
| `gsmaker_entrypoint_10`, `_12` | `Reader::read_u32s`, `Writer::write_u32s` | `stream.toml` | 4 | 2,000 | 0 | 0 |
| `gsmaker_entrypoint_13` | `Reader::read_bytes`, `Writer::write_bytes` (two entries) | `stream.toml` | 3 | 1,500 | 0 | 0 |
| `gsmaker_entrypoint_14` | `Reader::read_u16`, `Writer::write_u16` | `stream.toml` | 2 | 1,000 | 0 | 0 |
| `gsmaker_entrypoint_15` | `Reader::read_u16s`, `Writer::write_u16s` | `stream.toml` | 2 | 1,000 | 0 | 0 |
| `gsmaker_entrypoint_16` | `Reader::next_tag_is`, `Writer::write_tag` | `stream.toml` | 2 | 1,008 | 0 | 0 |
| `gsmaker_entrypoint_17` | `Reader::expect_u8`, `Writer::write_tagged_u8` | `stream.toml` | 2 | 1,000 | 0 | 0 |
| `gsmaker_entrypoint_18` | `Reader::expect_bytes`, `Writer::write_tagged_bytes` | `stream.toml` | 2 | 1,000 | 0 | 0 |
| `gsmaker_entrypoint_19`, `_21` | `Reader::expect_u32`, `Writer::write_tagged_u32` | `stream.toml` | 4 | 2,000 | 0 | 0 |
| `gsmaker_entrypoint_20`, `_22` | `Reader::expect_u32s`, `Writer::write_tagged_u32s` | `stream.toml` | 4 | 2,000 | 0 | 0 |
| `gsmaker_entrypoint_23` | `Reader::expect_bytes`, `Writer::write_tagged_bytes` (two entries) | `stream.toml` | 3 | 1,500 | 0 | 0 |
| `gsmaker_entrypoint_24` | `Reader::expect_u16`, `Writer::write_tagged_u16` | `stream.toml` | 2 | 1,000 | 0 | 0 |
| `gsmaker_entrypoint_25` | `Reader::expect_u16s`, `Writer::write_tagged_u16s` | `stream.toml` | 2 | 1,000 | 0 | 0 |

## Design

- **Two types for one object.** The original is one block of 0x24 bytes with a
  mode word. `Reader` is modes 2 and 3 (an `AssetData` the cache holds, or a
  block of bytes, a position, the waiting tag, the asset id); `Writer` is
  mode 4 (a `Vec<u8>`, and the size of the original's buffer). Every
  specification entry of the reading and writing functions is split by use, one
  entry per Rust function with the same `original` (guide §6.7). The copies
  (`_9`/`_11`, `_10`/`_12`, `_19`/`_21`, `_20`/`_22`, `_8`/`_13` and `_18`/`_23`
  on the read side) are one Rust function each.
- **The cache runs for real.** `Reader::open_asset` calls `AssetCache::get` and
  takes a hold and a pin on the entry asked for last; `Reader::close` gives both
  up and frees the entry. The state, the stubs and the double of the ROM are
  those of `cache_load.toml` and `cache_aged.toml`.
- **Values are what the bytes spell.** The typed reads return the big-endian
  number; the original copies the bytes, and the adapter writes the number back
  in the caller's memory as the console holds it.
- **How the oracle sees the stream object.** The reading entries pass a stream
  object of the case whose cursors point into a data block of the case. The
  writing entries need the stream's pointers to be addresses in one buffer
  (`used = current - start`), which the spec format cannot make between two
  objects of a case; so the buffer is the state block `write_buffer` (the global
  `D_80000800`, the graphics output buffer, which nothing here uses) and the
  pointers are data fields with absolute ranges. The adapter replays what the
  original does to its buffer from the writes it makes (a loop of single
  elements is a write per element, a block copy is one write): in place until a
  write does not fit, then a new block of the served heap with the old block's
  first bytes, the old one freed, the later writes in the new block. The
  capacity the Rust writer keeps must equal the one that replay gives, so the
  doubling of the port is compared through the object's `end` pointer and the
  size of the new block.
- **The set-up assets are encrypted.** The set-up asset of a map (`map + 0x955`)
  has table type 10, which the gldb overlay loads (a stub of the oracle, as in
  the cache's specification). The oracle therefore compares the open and the
  close of every map's asset (235 ids, the map range 0xA0 to 0x1A9, the empty
  ones skipped) but cannot read its bytes; the bytes are read by the reading
  entries on a block of the case.

## What the oracle compares, and the test double

- The stream object (as the bytes of the case object after the call: the
  cursor and the waiting tag; as the first block of the served heap after an
  open), the caller's variable, the result, the state of the cache (all of it,
  as in `assets_cache`), the log of the stubs and the heap records in order.
- For the writer: the state block `write_buffer` (the bytes written before a
  reallocation stay in the old block), the new blocks (their whole contents,
  the old block's bytes beyond the data included) and the frees.
- The open of a stream over an asset keeps the cache's asset pointers NULL in
  the state (the stream object holds the asset's address as a raw word, which
  the adapter knows for a block the cache allocates but not for an object of the
  case); a hit therefore gives NULL, and the asset the cache loads is the second
  block of the call (the object is the first).
- The adapter's helpers for the cache are copies of those of `assets_cache`
  (that module keeps them private); a shared helper module is for the
  coordinator once the text family's adapter needs them too.

## Mutation check

54 mutations, one at a time, each run against the whole oracle test (the port
was rebuilt for each; the file was restored after each). Script
`scripts/mutate.py` of the worker (not kept in the repositories).

- **52 caught by the oracle, 1 by a unit test, 1 equivalent.**
- Reading: little-endian halfwords and words, a read of one byte too many or too
  few, the position left one short, the array loops stopping one early.
- Tag match: the comparison of a fresh tag and of a waiting tag, the waiting tag
  forgotten or kept, the answer inverted, the lookahead ignored; each
  `expect_*` reading before the tag, without a match, or without testing the tag.
- Open and close: the id not cut to a halfword, no hold, no pin, either taken
  away instead of given, the hold and the pin only on success, the base of the
  map's set-up asset (0x954), the pin or the hold not given back or given the
  wrong way, the entry not freed, the entry freed before the hold is given back.
- Writer: the initial capacity, growth when exactly full or one late, growth by
  0x20 instead of doubling, doubling past the need, doubling once only (needs
  the full-buffer entries), little-endian halfwords and words, loops one short,
  the tag after or missing in each tagged write, the tag changed, `finish` one
  byte short, `from_memory` starting at 1.
- **Caught by the unit test:** the boundary of the read (`end <= len`; a read
  that ends exactly at the end of the data): the oracle's data block is 0x100
  bytes and no read goes near it.
- **Equivalent:** `map + 0x955` without `wrapping_add` in `open_map_setup`: the
  oracle runs in the release profile, where an overflow wraps like the original;
  in a debug build the special map 0x7FFFFFFF of the specification panics.
- Four mutations survived the first run and led to changes of the
  specification: the writes that need several doublings and the sizes that fill
  a doubled buffer exactly (two entries with a full buffer), and the exact end
  of the data (a unit test).

## Findings: bt_assets::level::stream

- **[G, latent]** `gsmaker_entrypoint_1`: the hold and the pin are taken on the
  entry asked for last whether or not the cache gave an asset. With a full cache
  (135 entries) or a full slot table the answer is NULL and a stale entry has
  been counted; before anything was asked for it counts on the memory before the
  array. Reproduced; the port panics ("undefined in the port") in the last case.
  Fragment `deviations.md`.
- **[G, latent]** `gsmaker_entrypoint_13` and everything built on it: no bound
  anywhere. A read goes on past the end of the data; a negative size (a count
  from the file times a constant, `gc/cubeDll`) copies nothing and moves the
  cursor back. The port panics on a read past the end; its sizes are `usize`.
  Fragment `deviations.md`.
- **[G, latent]** `gsmaker_entrypoint_0` on a write stream frees the object and
  leaks the buffer (`gsmaker_entrypoint_6` hands it out first). No caller
  writes. Fragment `deviations.md`.
- **[D]** `MakerStream30` (0x18 bytes) and `MakerSelectionState` are two views
  of a 0x24-byte object; neither covers +0x1C or the asset id at +0x20, and
  `pad_0` is the asset pointer of mode 2. `types_local.toml` calls
  `MakerSelectionState` shared with `boundDll.c:BoundRecord` ("same layout in 2
  TUs"), which is a coincidence of shape. Fragments `decomp_notes.md`,
  `types.toml`.
- **[D]** `gsmaker_entrypoint_16` is a K&R function with two parameters called
  with four by entries 18, 20, 22, 23 and 25; those five declare their first two
  parameters as `enum gsworld_map_e` and `enum gsworld_exit_e`. Entries 0, 8,
  12 are declared with a value and return nothing (no caller reads it); entries
  2, 3 and 4 return a value through a tail call or because `$v0` still holds it
  (entry 2's is used by the world loop). `decomp_notes.md`.
- **[D]** Mode 1 is tested by `gsmaker_entrypoint_16` and made by nothing.
  `decomp_notes.md`.
- **[E]** Reader and Writer for the three-mode object; the copies merged; typed
  big-endian reads; a stream over memory owns a copy of the block; the heap
  block of the object is not kept (the adapter builds its bytes); sizes are
  `usize`; tags are `u8`; the write side returns nothing (the original answers
  1). All in the module doc.
- **[E]** The write stream's `capacity()` is the size of the original's buffer
  (0x20, doubled while the data does not fit), kept only because the oracle sees
  the reallocations; nothing in the game can.
- **[A]** The block addresses of the served heap: the oracle's heap hands out
  blocks from the heap base in order, 8-aligned. The adapter writes them as the
  raw words of the new stream objects and of the reallocated buffers (the open
  of an asset: the asset is the call's second block; `gsmaker_entrypoint_5`: the
  buffer is the second; the writes: the first block of the call, then the next).
  A pointer inside a new block is compared as raw bytes (VERIFICATION §3).
- **[A]** The set-up assets are encrypted and loaded by the gldb overlay, a stub
  of the oracle (the cache's specification does the same): the oracle checks the
  open, the hold, the pin and the close for every map's asset, not the bytes.
  The reading functions are compared on blocks of the case, with the first tag
  in 0..8 so that the tags of the callers match often.
- **[A]** The reading entries keep a read inside the data block of the case (0x100
  bytes, reads of at most 32 bytes); a read to the exact end is covered by a unit
  test, a read past the end is undefined in the original and panics in the port.
- **[A]** The specification fixes the tag range (0..8) and the counts (at most
  16 bytes, 4 words or 8 halfwords per call) to what the callers use; the tags
  the callers use go to 0x14 and the arrays to 0x14 bytes times a count read from
  the file.
- **[Q]** Whether the parsers that read the set-up assets (`func_800BDC68`,
  `func_800C90F4`, `_cadbio_entrypoint_0`, `func_800BDC90`, the cube parser) ever
  read past the end of an asset, or take a count from the file that is negative
  or too large. That needs the parsers (a later wave) and the decrypted bytes of
  every map's asset, which the oracle does not have. `tests/level_stream_rom.rs`
  opens each of the 235 non-empty set-up assets with the ROM and checks that its
  first tag is one the world loop knows.
- **[Q]** The dossier's question "does any retail code write?" is answered: no.
  Nothing calls entries 3, 4, 5 or 6, nothing creates a write stream, and the
  parsers only read. The write side is ported and compared like the rest (guide
  §6.6) and can be dropped by a later clean-up (all of `Writer`, `Reader::from_memory`).
- **[Q]** Functions with no caller in the game (decomp `dd255b2`): entries 3, 4,
  5, 6, 23 and 25; their doc comments say so.
