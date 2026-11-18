# Plan: `bt_game_core::world::manager::{map_table, map_load}` (from `gc/sectionDll.c`; decomp `dd255b2`)

Group-wide questions and the progress note: `lifecycle.md`. This unit:
Q-4dL7-13 to Q-4dL7-15.

## 1. Summary

The map table: one row per map (the map, its options, its level), ROM
content of the overlay; the game asks for a map's record (its row's
index), whether a record has options, a map's level, and whether a map
is known. The two hooks of the same TU run when a map is prepared and
released: they size and free the per-player display buffers for the
multiplayer levels, tell the party and the health display, and on
release save the settings and stop the pads. Shape: R-leaf of
`world::manager`; the table is the leaf's state (`WorldManager::map_table`,
loaded from the ROM); the lookups are methods of `MapTable`, reached
through the `ManagerWorld` methods 4b-1 names (`map_record`,
`record_has`, `map_level`); the hooks are free functions, reached through
`ManagerWorld::prepare_map` and `release_map`.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_808000F0_gcsectionDll` (C2, C4, C5) | r the rows from 1 on, until map 0 | – | none | – | none | any map; the second argument has no effect | `D_80800210` (rom) | the second argument |
| C2 | `gcsectionDll_entrypoint_2` (lifecycle, 4b-1 `change_map` path, auto-spawn, ui, camera; via `ManagerWorld::map_record`) | as C1 | C1 | none | **the index; for an unknown map a garbage index** (`-base / 6`) | none | as C1 | – | – |
| C3 | `_3` (5 callers; `record_has`) | r the row's options (the halfword, sign-extended) | – | none | 0/1 | none | **a record index from C2**: unknown map's garbage reads near address 0 (G-L7-2) | – | – |
| C4 | `_4` (14 callers; `map_level`) | r the row's level | C1 | none | – | none | a known map; none: reads address 4 (G-L7-3) | – | – |
| C5 | `_5` | as C1 | C1 | none | 0/1 | none | any map | – | no caller in the game |
| C6 | `gcsectionDll_entrypoint_0` (4b-1 `load_map` and `session`; `ManagerWorld::prepare_map`) | w `WorldManager::level` (through `set_level_from_map`) | `set_level_from_map(map)` (level ep2 [D: called without its argument, the register holds the map]); for levels 0xF to 0x1F: C2 and C3 with `SPLIT_SCREEN`, then `allocate_map_buffers(player_count)`; else for `MP_QUIZ` `allocate_map_buffers(0)`; then `party_section_started`, `prepare_health_display(map)` | none | – | none | any map; the second argument is not read | – | the second argument |
| C7 | `_1` (4b-1 `unload_map`, `session`; `ManagerWorld::release_map`) | r `WorldManager::level` (first) | if `save_settings`: `func_800D389C` (session), `save_settings_if_changed`; for a level 1 to 0x1F: `free_map_buffers`; `controller::stop_all`; `func_800C0A2C` (ui) | none | – | none | `save_settings`: the callers pass 0 and 1 [O1] | – | `save_settings_if_changed`'s result |

**Exceptions.** None (O6, O7, O9).

**[D] forms.** C1's second argument changes nothing (both paths return
null). C6 does not read its second argument; `ManagerWorld::prepare_map`
takes the map only (Q-4dL7-13, P2-31).

**G rows.**

- **G-L7-2.** C3 with C2's garbage index (an unknown map): the original
  reads near address 0. Panic "map table: no record" (`None` record;
  DEVIATIONS row). Reachable through C6 for an unknown map, through the
  lifecycle's stored record, and through 4b-1's `change_map` when
  progress flag 0x647 is set (Q-4dL7-12): glitch candidate. Domain
  (Q-4dL7-11, -12, P1-22): unsettled; 9 maps with a set-up asset have no
  row (0xA0, 0xE8, 0xF0, 0xF2, 0xF3, 0xF5, 0x149, 0x175, 0x184), and no
  setter of flag 0x647 is in the C (the data-driven setters not walked).
- **G-L7-3.** C4 for an unknown map (ARCHITECTURE §4.20 lists it): the
  original reads address 4. Panic "map table: map {map} has no level"
  (DEVIATIONS row, glitch candidate; same reachability and domain).

## 3. State (ids T)

`WorldManager::map_table: MapTable` (R-leaf; demand on 4b-1,
Q-4dL7-7): the rows of `D_80800210`, ROM content of the overlay (the
loader of `bt_game` reads it; D-11, R-1.10). Read only. The hooks have
no state of their own; C7 reads the root's `level` (`D_8012762C`).

## 4. Types (ids T)

```rust
/// T4 [fixed]. A row of the map table (6 bytes). Byte +5 is not a field
/// (O10: no code reads it, the table is not written).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapRecord {
    pub map: MapId,          // +0x00 (s16)
    /// +0x02: the halfword sign-extended, as C3 tests it.
    pub options: MapOptions,
    pub level: LevelId,      // +0x04
}

/// T5 [fixed]. The map table; row 0 is a header the lookup skips, so a
/// `MapRecordRef` is the row's index as in the original.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapTable {
    pub rows: Vec<MapRecord>,
}

/// T6 [preferred; names (P), Q-4dL7-14]. C6's levels with per-player buffers.
pub const SPLIT_SCREEN_LEVELS: std::ops::Range<u8> = 0x0F..0x20;
```

`MapOptions::SPLIT_SCREEN` (0x20, P) and the maps `MP_QUIZ` (0x189)
are constants of 4b-1's types (`MapOptions`, R-bit; `MapId`, whose
values the catalogue takes from the header): demands on 4b-1. Catalogue:
`MapRecord`, `MapTable`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_808000F0_gcsectionDll` | `MapTable::find(&self, map: MapId) -> Option<usize>` | ported [D: second argument dropped] | C1 | fixed |
| F2 | `gcsectionDll_entrypoint_2` | `MapTable::record(&self, map) -> Option<MapRecordRef>`; `ManagerWorld::map_record` (4b-1) | ported | C2 | fixed |
| F3 | `_3` | `MapTable::record_has(&self, record: Option<MapRecordRef>, options: MapOptions) -> bool`; `ManagerWorld::record_has` (4b-1) | ported | C3 | fixed |
| F4 | `_4` | `MapTable::level_of(&self, map) -> LevelId`; `ManagerWorld::map_level` (4b-1) | ported | C4 | fixed |
| F5 | `_5` | `MapTable::knows(&self, map) -> bool` | ported (no caller) | C5 | fixed |
| F6 | `gcsectionDll_entrypoint_0` | `prepare_map<W: MapLoadWorld>(world, map: MapId)`; `ManagerWorld::prepare_map` (4b-1) | ported [D] | C6 | fixed |
| F7 | `_1` | `release_map<W: MapLoadWorld>(world, save_settings: bool)`; `ManagerWorld::release_map` (4b-1) | ported | C7 | fixed |

`MapLoadWorld` [preferred]: a bound alias of `ManagerState +
ManagerWorld + SessionWorld + PartyWorld + UiWorld + ProgressWorld +
EngineWorld` (the arena and the pads, R-lower). Every function of the
mapping once: 7 ported.

## 7. Idioms

- F1 is `rows.iter().enumerate().skip(1).take_while(map != NONE).find`.
- F3 takes the record as `Option` and panics on `None` (G-L7-2): the
  root's stored record is `None` for an unknown map, the original's
  garbage.
- C7 reads the level before the calls (the original's order).

## 8. Names (ids N)

N1 `MapTable`, `MapRecord`, `find`, `record`, `record_has`, `level_of`,
`knows`. N2 `prepare_map`, `release_map` (4b-1's). N3 (P):
`SPLIT_SCREEN`, `SPLIT_SCREEN_LEVELS`.

## 9. For the specification and the adapter

- `overlay = "gcsectionDll"`; the table is `[[rom]]` by symbol; the
  adapter builds `MapTable` from the build's data (the test's loader).
- C2 to C4 take maps from the table plus unknown maps; C2's garbage index
  for an unknown map is compared as the original's word, with the port's
  `None` mapped to that word by the adapter (one line, documented). C3
  and C4 for unknown maps are trap entries (`BadAddress` against the
  panic).
- C6 and C7: every callee a stub; `_gclevel_entrypoint_2` a stub with
  levels from 0 to 0x20 (it receives the map in its register: the stub logs `a0`) (`special` 0xE, 0xF, 0x1F, 0x20); C7's level
  state with 0, 1, 0x1F, 0x20.

## 10. Considered and rejected

- **`MapRecordRef` as a reference into the row instead of its index:**
  4b-1 fixed the index (O14); C2's callers store it.
- **A `HashMap` from map to row:** C1's linear order decides which row
  wins for a map that occurs twice (R-4.10).

## 11. Open questions

- **Q-4dL7-13 (against 4b-1: `prepare_map`'s entrance).** The leaf's C6
  does not read it. Recommendation: 4b-1's `ManagerWorld::prepare_map`
  takes the map only.
  **Answered (2026-11-18, P2-31):** `ManagerWorld::prepare_map(map)` only (applied to 4b-1 by part A).
- **Q-4dL7-14 (names of option 0x20 and the levels 0xF to 0x1F).** They
  select the per-player buffers (multiplayer and the split party). Names
  (P) until 4b-1's owner of `MapOptions` and the session's planners
  agree.
  **Answered (2026-11-18, P2-137):** accepted as (P), named by behaviour until the owners name them.
- **Q-4dL7-15 (`allocate_map_buffers`).** The port's
  `Arena::allocate_map_buffers(enlarge, scale)` takes the game's mode
  test as `enlarge`, which the original makes inside. The service
  method (R-lower) supplies it from the game's mode; the stub log shows
  the original's one argument. The owner's service method takes the
  count only.
  **Answered (2026-11-18, P2-138):** accepted: the port's `allocate_map_buffers(enlarge, scale)` behind a service method that takes the count and supplies `enlarge` from the game's mode.

## 12. Checks

- [x] Every function once (7).
- [x] O5: C3's index from C2; C6's map from 4b-1's `load_map`; C7's flag 0/1.
- [x] Declarations compile (`src/map_table.rs`).
- [ ] Not checked: who sets progress flag 0x647 (Q-4dL7-12).
