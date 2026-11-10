## Findings: bt_assets::texture::model_textures (from overlays/db/tex.c)

Ported: both functions of `overlays/db/tex.c`, in
`crates/bt-assets/src/texture/model_textures.rs`: `dbtex_entrypoint_0` is
`ModelTextures::load` and `dbtex_entrypoint_1` is `free`, each with its
`#[doc(alias)]`. Nothing is deferred; both have callers (`gc/mapDll`,
`gc/mapsects`, `gc/skyDll`).

Compared against the original in the MIPS runner (decomp `dd255b2`, the
developer's ROM): 5 entries, 1,434 cases, 0 traps, 0 mismatches, 0 undefined
cases. Specification
`verification/specs/bt_assets/texture/model_textures.toml`; adapter
`port_tests/src/assets_model_textures.rs`, test
`port_tests/tests/assets_model_textures.rs`. The kind of `overlays/db/tex.c` is
confirmed `snapshot` (it reads and writes the size of the last loaded asset
and allocates; no hardware).

| Original | Rust | Input | Cases | Traps | Mismatches |
|---|---|---|---:|---:|---:|
| `dbtex_entrypoint_0` | `ModelTextures::load` | the texture sections of 234 real models | 234 | 0 | 0 |
| `dbtex_entrypoint_0` | `ModelTextures::load` | made-up headers (`TextureHeader`) | 300 | 0 | 0 |
| `dbtex_entrypoint_0` | `ModelTextures::load` | the null header | 300 | 0 | 0 |
| `dbtex_entrypoint_1` | `free` | a block | 300 | 0 | 0 |
| `dbtex_entrypoint_1` | `free` | NULL | 300 | 0 | 0 |

The sweep of the real sections takes 55 s (234 sections, 6,620 textures
inflated on each side), so nothing is sampled (D1).

## Design

- **A typed list instead of a packed block.** `ModelTextures` holds the header
  fields (the bytes the textures take altogether, the flags), the entries
  (`TextureEntry`: the asset number and a second word) and one `AssetData` per
  entry. A texture's buffer has the size the original advances its destination
  by (the size the compressed asset's header announces, a multiple of 16),
  which is what `SlotTable::load_inflated` gives, so `packed_block` rebuilds the
  original's heap block byte for byte.
- **The asset base is a constant**, `TEXTURE_ASSET_BASE` = 0x1EF6, and the
  flag 0x100 is `LOAD_TEXTURES_FLAG`.
- **The cache's synchronous load.** The textures are inflated with
  `SlotTable::load_inflated` (`func_800E6950`), which also sets the size of the
  last loaded asset (`func_800D5944` reads it back after each texture). The
  caller passes the slot table and the ROM.
- **`free` is a drop.** The original frees the block unless it is NULL; the
  port's value is dropped. The adapter reports the free for the heap record.
- **The ids.** Which models reach the loader: the map and map-section models
  (`gc/mapDll`, `gc/mapsects`) and the sky (`gc/skyDll`). Their ids come from
  tables and levels' data; the oracle takes every model of the ROM that has a
  texture section with the flag set (236), and the ROM test of the crate checks
  all of them.

## What the oracle compares, and the test double

- **The real sections.** The runner hands a function the start of an asset; the
  callers hand `dbtex_entrypoint_0` the address of the texture section inside a
  model (`func_800B27FC`, the offset in the header at +8). The test cuts the
  section out of each model (from its first byte to the end of the file,
  `texture_sections`) and supplies it as the asset of the case, the way the
  model family's tests do. The model's flag is checked by the test, so 236
  models run. At the porter's time two were left out because their block (the
  declared size plus the header and entries) was larger than the runner's
  served heap of 256 KB; since stage 3.0 the specification asks for 512 KB
  (`[heap] size`) and all 236 run.
- **The block.** The adapter reports `ModelTextures::packed_block` as the
  allocation (the block's bytes at the end of the call are compared with the
  original's). The block is zero-filled on both sides: the served heap clears
  its blocks, and the port's packed block is zero outside the header and the
  textures.
- **The reads.** The port's reads go through the cache adapter's double of the
  ROM (`assets_cache::Env`), which logs each read as the stub call the original
  makes. The original ends each texture's load with a wait for the reads and a
  write-back of the data cache over the texture in the block
  (`osWritebackDCache(destination, size)`); the port's loop is inside
  `ModelTextures::load`, so the adapter's wrapper of the double logs that end
  when the next texture's first table read arrives, and after the last. The
  destination is the block plus the header and the sizes before it, so the
  sizes the port advances by are compared through the log.
- **The made-up headers** have 0 to 8 entries, numbers over all 4,913 texture
  assets, a flags word around 0x100 (set or not) and a declared size that holds
  eight of the largest texture (20,480 bytes).

## Mutation check

23 mutations of `model_textures.rs`, one at a time, each run against the
oracle test of the module with every 5th real section (`BT_ORACLE_STEP=5`: 47
sections) and all the made-up headers (the port was rebuilt for each; the file
was restored after each). Script `scripts/mutate.py` of the worker (not kept in
the repositories). **All 23 caught:** the asset base 0x1EF7 and 0x1EF5; the
flag 0x200, 0x80 and 0x101, and the flag test inverted; the flags read at +4;
the count read at +6; one entry too few and too many; the entry size 4; the
header size 4; the two words of an entry swapped; the declared size read at +4;
the textures in reverse; the block size without the entries, and without the
header; the textures started at the header; a gap of 16 after each texture; no
advance after a texture; the count, the flags and the second word of an entry
not stored in the block. (The `free` has nothing to change: it drops its
value, and the adapter's report of the free is compared through the heap
record.)

## Findings: bt_assets::texture::model_textures

- **[G, latent]** `dbtex_entrypoint_0`: the textures are inflated behind the
  header without a check against the declared size. A section that declares
  too little writes past its heap block; a negative entry count passes a
  negative size to the copy. All 236 sections of the ROM fit (the largest block
  is 315,208 bytes). The port panics ("undefined in the port"). Fragment
  `deviations.md`.
- **[D]** `dbtex_entrypoint_1` is declared `s32` without a return statement.
  `decomp_notes.md`.
- **[E]** The packed heap block is a list of textures; the block is rebuilt on
  demand for the comparison.
- **[A]** The bytes between the end of an inflated texture and the next one are
  zero on both sides. The original's heap block is not cleared by the C code
  shown here, so on the console they hold what the heap held. Nothing in the
  decompiled code reads them (the destination moves on by the announced size,
  which is at least the inflated size).
- **[A, resolved in stage 3.0]** All 236 real sections run in the oracle (the served heap is 512 KB
  since stage 3.0; before, the two with a block over 256 KB were checked by the
  ROM test only).
- **[A]** `allow` lists `func_800E6950`, `func_800D5944` and the loader's
  functions by name; the runner takes the TU of the function under test only
  (see the report of the text module). No static function was reached.
- **[Q]** The second word of a texture entry: copied, never read here. The model
  renderer (`bt_render::model`, a later wave) uses it. Carried in the open
  questions of `overlays/db/tex.c`.
