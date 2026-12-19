# Plan: `bt_game::world::load` (the ROM content of the `World`; no translation unit, decomp `dd255b2`)

> **Erratum (2026-12-19, the overlay ranges):** wave 5's K0 has no overlay reader (5-0 §3.9 point 6 is a test condition, not a reader). By 5-0 T3 and the doc of `KindDataRef`, `bt_game`'s loader maps an `OverlayRef` (the overlay's index in `overlays.us.toml`, wave 5's D-W5-42) to its ROM range. W2a writes that mapping as part of `RomData::read` (the overlay table's layout as code, no value of data); W4's descriptor data and W2b's `<Module>Data` use it. Read T-L1 and §12's last line accordingly.

The group's progress note, cut and open questions are in `world.md`.

## 1. Summary

The game's initialised data is ROM content (R-1.10, 5-0 K6): typed tables
that `bt_game`'s loader reads from the user's ROM at start-up. This unit
writes the loader: it inflates the code segments that hold the data
(core1, core2, the overlays), finds each table by the link address its
decomp symbol carries, parses it into the table's type and puts it where
the `World` holds it (`World::tables`, or a state's data field such as
`RespawnRecords::data`, or `Content`'s `<Module>Data`). It has no
original functions: the original has the data in place when its segment
is loaded.

W2a: the segments, the place rule, the trait, and the tables of the core
and of the lower crates (`loader_inventory.md` §1, 127 types by a
heuristic). W2b: the content's `<Module>Data` (276 structs in the wave-5
crates, §2 there), unless Q-6W-6 (a) moves them into the wave-5 units.

## 2. Contract (ids C-L…)

| Id | Rule | Checked by |
|---|---|---|
| C-L1 | A loaded table equals the original's initialised data at its symbol, field by field, in the original's units (no conversion at load time beyond the type's own: a closed set becomes its enum, a reference its typed index, O14) | F-L6, per table, against the oracle build's memory |
| C-L2 | No value of a table is in the repository (R-1.10); places are link addresses and sizes (layout knowledge, as `bt_rom::verify::CODE_SEGMENTS`, D-21) | review |
| C-L3 | A byte outside a closed set is an error of the load (`LoadFailure::Field`), not a panic and not a silent default (REVIEW_CRITERIA §5) | F-L6's error test |
| C-L4 | The loader reads each segment once (`RomData`), in the order: core1, core2, overlays by `OverlayRef` | F-L1 |

## 3. State (ids T…)

| Symbol | Class | Becomes |
|---|---|---|
| the initialised data of core1/core2 TUs (`D_8…` symbols named in the table types' docs) | ROM content | the table types (their owners'), loaded here |
| the initialised data of the overlays | ROM content | the content's `<Module>Data`, the descriptors' `KindData` (W4) |
| the inflated segments | loader scratch | `RomData` (dropped after `World::new`) |

## 4. Types (ids T-L…)

Compiled in `workers/p6/g6_W/src/load.rs`.

```rust
pub enum RomSegment { Core1, Core2, Overlay(OverlayRef) }              // T-L1 [fixed]
pub struct TablePlace { pub segment: RomSegment, pub address: u32 }    // T-L2 [fixed]
pub struct RomData { /* (segment, link address, inflated bytes) */ }   // T-L3 [fixed]
pub struct LoadError { pub table: &'static str, pub reason: LoadFailure } // T-L4 [fixed]
pub enum LoadFailure { Inflate(RomSegment), OutOfSegment(TablePlace, usize), Field(&'static str) }
pub trait LoadTable: Sized { fn load(rom: &RomData) -> Result<Self, LoadError>; } // F-L3 [fixed]
pub struct CoreTables { /* one field per table type outside the states */ }     // T-L5 [preferred]
```

- **T-L1:** core1 and core2 from `bt_rom::verify::CODE_SEGMENTS`
  (`segment_of` gives the segment of a link address); the overlays from
  wave 5 K0's overlay reader (the reader behind `KindDataRef`; 5-0 §3.9
  point 6). W2 adds no second table of overlay ranges.
- **T-L2 [fixed]:** the place of a table is the address its decomp symbol
  names (`D_801244F0` lies at link address 0x801244F0 of core2; an
  overlay symbol's suffix names its overlay). The address is a code
  constant beside the load row, with the symbol as its comment; never a
  value of the data.
- **T-L5:** the fields are the table types that the accessor survey finds
  behind service methods (`scripts/s11.py`: `DialogTables`,
  `ZoomboxTables`, `MapTable`, `WorldTable`, `SaveTables`,
  `CheatTables`, `EffectTables`, `ExpressionTables`,
  `FirstPersonTables`, `FirstTimeTexts`, `IntroTextTables`,
  `LedgeTables`, `MapModelTables`, `MeshWaveTable`, `MovementData`,
  `PackWhackTables`, `PortraitTable`, `PropertyDefaults`,
  `ShadowTables`, `SoloStateTables`, `ZoneTables`, `DialogCameraTables`,
  `BillDrillTables`, `ClimbSounds`, `DroneSparkleScripts`,
  `IdleFidgets`, `FurnaceTables`, `BounceTable`, `TwinklePalette`,
  `WibbleSettingsTable`, `CreditsText` and the row slices `AirRow`,
  `FallRow`, `RideAnimation`, `AnimationEntry`, `IntroSpeedRow`,
  `IntroStartRow`, `PairedStepRow`, `SingleStepRow`), each named after
  its accessor. Tables inside a state (`RespawnRecords::data`) stay there
  and are filled by F-L4.

## 5. Functions (ids F-L…)

| Id | Item | What | |
|---|---|---|---|
| F-L1 | `RomData::read(rom: &impl RomSource) -> Result<RomData, LoadError>` | inflates core1, core2 (`bt_rom::compression::inflate`, as `LoadedCode` does) and every overlay that holds a table or a descriptor | fixed |
| F-L2 | `RomData::bytes(&self, place: TablePlace, len: usize) -> Result<&[u8], LoadError>` | the bytes of a table; `OutOfSegment` outside | fixed |
| F-L3 | `impl LoadTable for T` | one per table type, in `world/load/<owner>.rs` (Q-6W-5): the place, the row layout (offsets named once, R-4.8), the parse; calls the type's own `from_bytes` where it has one | fixed |
| F-L4 | `load_embedded(world: &mut World, rom: &RomData) -> Result<(), LoadError>` | fills the ROM content inside states and `Content` after `Default` | fixed |
| F-L5 | the work list | W2a's first step: a script lists every type reachable from `World`'s fields whose doc calls it ROM content or names a `D_` symbol of initialised data; it replaces `loader_inventory.md`'s heuristic and is the unit's checklist | fixed |
| F-L6 | `port_tests` ROM test `world_load` | per table: load from `BT_ROM`, read the same bytes from the oracle build's memory at the symbol (`rom_words`/state reads, the `pipeline-inputs-pinned` build), parse them with the same row and compare; skipped without `BT_ROM` or the build | fixed |

Order inside `World::new`: `RomData::read`, `CoreTables::load`, the
states' `Default`, `load_embedded` (W1 F-W1).

## 6. The cut

Files: `world/load.rs` (T-L1 to T-L4, F-L1, F-L2), `world/load/core.rs`,
`world/load/render.rs`, `world/load/audio.rs`, `world/load/assets.rs`,
`world/load/content/<family>.rs` (W2b or the wave-5 units). One file per
owner, so W2b's families do not touch W2a's files.

## 7. Idioms

- **The type is the owner's; the parse is the loader's** (Q-6W-5): a
  table type keeps its fields `pub` as the oracle adapters need them
  (REVIEW_CRITERIA §4.11 note); the loader writes them once.
- **A table's row layout is not repeated in tests:** F-L6 parses the
  build's bytes with the loader's own row parser and compares the result
  with the `World`'s table; the adapter's existing reading of the same
  table (where a module's oracle test has one) is the second opinion,
  compared once in F-L6.

## 8. Names

| Id | Word | Meaning | |
|---|---|---|---|
| N-L1 | ROM content | initialised data the loader reads (R-1.10) | fixed |
| N-L2 | place | segment plus link address of a table (T-L2) | preferred |
| N-L3 | load row | one `impl LoadTable` (F-L3) | preferred |

## 9. For the specification and the adapter

F-L6 is a ROM test, not an oracle spec: it needs `BT_ROM` and the pinned
oracle build (`oracle_build/us`, SHA1SUMS), reads memory at the symbols'
addresses after the build's segments are loaded (the runner's overlay
load, I4/I20), and compares per field. A table whose bytes the runner
cannot load (an overlay the runner does not map) is reported, not
designed around.

## 10. Considered and rejected

- **Tables as `include_bytes!` or generated constants:** R-1.10 (no data
  in the port).
- **Reading tables lazily at first use:** every table would need an
  `Option` or a `OnceCell`, and the first use would differ in time from
  the original's (data present at segment load).
- **A layout-driven generic decoder** (the runner's `[[layout]]` specs):
  port code may not depend on the verification specs.
- **The overlay ranges as a second table here:** wave 5 K0 owns them.

## 11. Open questions

Q-6W-5, Q-6W-6 (in `world.md` §11).

## 12. Checks

- [x] No value of data, no quoted C; places are link addresses (C-L2).
- [x] Names grepped (`RomSegment`, `TablePlace`, `CoreTables`,
      `LoadTable`, `RomData`, `LoadError`: none exists; `Segment`, `Place`
      do, hence the prefixes).
- [x] Declarations compiled (`workers/p6/g6_W/src/load.rs`).
- Not checked: the work list is a heuristic (F-L5 replaces it); the
  overlay reader of wave 5 K0 is not ported yet (its form is 5-0's).
