# Findings report: `bt_game::world::load` (wave 6, unit `6-W W2a`, early cut)

The ROM loader of `bt_game`. The unit has no original function (no translation unit, no mapping row, no specification, no adapter). Plan: `plans/6-W/load.md`. Files:
`crates/bt-game/src/world/load.rs` (`RomData`, the place rule, `LoadTable`, `CoreTables`, `load_embedded`), `world/load/core.rs` (the load rows; `render.rs`, `audio.rs` and `assets.rs`
are one-line stubs: no table of those crates was found by the checklist), the edit of `world.rs` (`pub mod load`, the field `tables`) and the ROM test
`mips-runner/port_tests/tests/world_load.rs`. `world/load` is a port-only tree; `check_mapping.py tree` passes.

## What is in the cut

| Item | Where |
|---|---|
| `RomData::read` (core1, core2 inflated like `LoadedCode::from_rom`; each overlay by its index in `overlays.us.toml`, D-W5-42) and `RomData::from_images` | `load.rs` |
| The overlay mapping (F-L2): the overlay table's pointer, the entry of index `i` at `table + 4i - 4`, the blob (0x10-byte header, flag in byte 15, compressed stream), the header's obfuscation, the image | `load.rs` |
| The place rule: `TablePlace { segment, address }`, the link address of the decomp symbol as a code constant | `load.rs` |
| `LoadTable`, `LoadError`, `LoadFailure` (inflate, out of segment, `Field`) | `load.rs` |
| `CoreTables`: 26 table fields (macro `core_tables!`), `CoreTables::load` | `load.rs`, rows in `core.rs` |
| `load_embedded(world, rom)`: 18 tables that live inside states, set after `Default` (property defaults, bound factors, world-bounds margins, trigger marker rows, level rules and features, shadow tables, health icons, the rumble threshold `D_80041730`, props model and sprite lookups, mode flags, node strides, sky table, restart table, Chuffy tables, goto tables, map exits) | `load.rs` |
| `World::tables: Option<CoreTables>`, `World::tables()`, `World::new(rom, host)` and `WorldError::Load` (T-W6): segments, tables, in-state tables; **`Kinds::build` (W4) and `main_loop::boot` are not called**: the world does not implement `MainLoopWorld` on my base (W3a-1's 489 adds it), so the coordinator adds the `boot` call at the merge of `world.rs` | `world.rs` |

41 `impl LoadTable` blocks in all (26 for the `CoreTables` fields, 15 for the in-state tables). All rows are layout (offsets, strides, lengths from the symbol's size); no value of
data is in code, docs or tests (R-1.10).

## Findings

- **The overlay image is the end of the inflated bytes.** Start = inflated length − 16 × (text + rodata + data sizes of the header). The first guess (a formula from the entry and relocation counts)
  fitted 5 overlays and was wrong for 7 more; the end rule fits all 28 the rows read. The header's first and third word are undone with the inflated bytes' checksums (`sum`, `mix`), and a stream
  may end up to 15 bytes before the size its first halfword announces: the loader zero-pads to that size.
- **Overlay pointers are unrelocated in the ROM.** A table that holds pointers in an overlay cannot be read by a place alone. That is why the lens flare table and the camera's pointer lists are held back below.
- **Adapter constants can be wrong.** The map table has 229 rows (the build symbol's size 0x55E / 6), not the 430 the adapter's `ROWS` says. The loader takes lengths from the symbol sizes
  (`nm -S` of the oracle build), not from adapter constants. Worth checking `world_manager` adapters for the same.
- **Alignment of the plan (snapshot `af49620`) with main:** (1) `OverlayRef` is the index in `overlays.us.toml`, and the mapping to the ROM range is mine (erratum). (2) The plan's
  `World::tables` is an `Option` here: several table types of `bt_game_core` (`DialogTables`, `CheatTables`, `MeshWaveTable`, `PackWhackTables`) have no `Default`, and a blank world has no ROM content.
  (3) The plan lists 127 types by a heuristic; the checklist found 759 reachable types, 99 with ROM content by doc or symbol and 41 more returned by accessors; 14 are `bt_game_content` `<Module>Data` (W2b's).
  (4) `World::new` and `WorldError::Load` are written on my base without the boot call (see above).

## Held back (design, not effort)

- **31 types that hold a ref to a table the world loads (O14):** `SoundScriptRef`, `ParticleScriptRef`, `AnimationTableRef`: `BillDrillTables`, `SoloStateTables`, `EffectTables`, `SoundTables`,
  `FirstPersonTables`, `SquashSounds`, `FreezeScripts`, `TaxiContent`, `EggLists`, `FormData`, `CounterSlot`, `NodeDatabase`, `DynamicCamera`, `RespawnData`, `AnimationEntry` and others. The refs are
  ids that the adapters chose; the original holds pointers. No registry of scripts, sounds or animations exists, so there is nothing to load them into. **`AnimationWorld::animation_table` stays
  `unimplemented!`** for the same reason (its `AnimationTableRef` comes from W4's kind registry).
- **Tables with pointers into overlays:** the lens flare table (`FlareTable`), the portrait table (210 rows with nested voice points), the zoom presets and map camera settings, and the escape sweeps (lists
  the core's tables point to), `ExpressionTables` (three overlays), `MapModelTables` (rows plus cube sizes plus part pairs), `ZoneTables` (overlay not named by the symbols), `UnderwaterTables`
  (symbol sizes 5 and 0x18 do not match the entry size), `PropertyDefaults` count (11 per the spec comment, symbol size 4: loaded with 11).
- **Not looked at:** `CreditsText`, `DroneSparkleScripts`, `TimerConfig`, `HudTables`, `Collectibles`' light and pickup rows, `ProgressTables`, `ShakeTables`, `LeafTables`, `NodeEventTables`, `PathLoader`, `AppearanceData`
  and the other types of `scratch/paths.tsv` that need enums or refs of the core (about 40 more rows of the same kind as the loaded ones). They are the next follow-up: the pattern is fixed.
- **The 14 `bt_game_content` `<Module>Data` structs:** W2b.

## Tests and checks

- ROM test `world_load` (6 tests): `the_tables_equal_the_builds_memory` (26 table fields) and `the_embedded_tables_equal_the_builds_memory` (18), each loaded once from the developer's ROM and once from
  the build's memory (`RomData::from_images` over the ELF sections), compared field by field; `the_overlay_list_names_every_overlay_the_rows_read`; C-L3: `a_table_that_breaks_its_rule_is_a_load_error`
  (`LoadFailure::Field`) and `a_table_past_its_segment_is_a_load_error`. Skipped without `BT_ROM` or the build.
  **What this proves:** the place, the length, the segment's inflate, the overlay mapping. **It does not prove the row interpretation:** both sides run the same rows. The row layouts come from the types' docs
  and from the adapters' reading (second opinion by hand), not from the test.
- Mutation (`mut.sh`, job file `scratch/mutants_load.toml`, generated: every field offset and stride of every row, plus four mutants of the overlay reader). Final round, ticket `w4-0003`
  (source hash of the result = source hash of the final tree: yes): 186 mutants, 46 caught-panic, 132 survived, 8 build-error. The 8 build errors are 4 generated mutants whose method name my generator
  changed (`u16` to `u17`), their 4 first compiling copies (same generator slip, ids 178 to 181, ticket `w4-0002`), and are covered by the 4 final copies (ids 182 to 185, counted among the survivors/caught).
  **The 4 overlay-reader mutants are caught** (wrong checksum, wrong halfword, wrong unit, wrong table index). The survivors are one-off changes of a field offset that stays inside the row:
  the ROM test reads the same wrong field on both sides. They are not equivalent; they mark the blind spot named above.
- Lints: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo doc -D warnings` for `bt_game`, `lint_port.py` (0 findings), `check_mapping.py tree` (0 problems). Catalogue: 7 types of
  `bt_game::world::load` appended to `mapping/types.toml` (D-W5-48 resolved by 1e49898); `types_classify.py --check` not run (no decomp checkout path known to me).
- Gate: `gate_full.sh 4 --no-stamp`, see the final message.
