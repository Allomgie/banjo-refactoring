# Plan: `bt_game_core::world::manager::map_state_store` (from `co/sectionstor.c`; decomp `dd255b2`)

Group-wide questions and the progress note: `lifecycle.md`. This unit:
Q-4dL7-19, Q-4dL7-20.

## 1. Summary

What a map keeps while the player is elsewhere in the level: when a map
from 0xA0 on is left, its progress word, its collectibles and a snapshot
of its actors are stored in the map's slot; when it is entered again they
are restored and the slot is emptied. Entering a level clears the slots,
leaving it frees them. Shape: R-leaf of `world::manager`; the slots are
the leaf's state `MapStateStore`, a field of `WorldManager` (the part
+0x000..+0x42B of the block `D_80127194`, Q-4dL7-9); a slot holds a
typed `MapSnapshot` instead of a heap block (D-20); the collectibles' and
the actors' parts are their owners' types.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `cosectionstor_entrypoint_0` (level C5) | w every slot: empty | – | none | – | none | – | `D_80127194` words 1 to 0x10A | a block in a slot is dropped without a free (the original leaks it; C2 runs first when a level is left) |
| C2 | `_1` (level C6) | rw every slot: freed, emptied | – | none | – | none | – | as C1; heap frees | – |
| C3 | `_2` (`func_800A71E0`, `none::replaced_by_std`) | – | – | – | – | – | – | – | dropped: defragmentation (D-20) |
| C4 | `_3` (4b-1 `change_map`, the map being left) | w the map's slot | for a map from 0xA0: `run_remove_hooks` [D: the slot is passed, not read]; the old snapshot dropped; `progress_word`; `store_map_collectibles(map)`; `store_actors()` | none | – | none | **maps 0xA0 to 0x1A9** (the current map; G-L7-4 beyond) | heap: alloc 0x10, the owners' reallocs; the block's layout (§9) | – |
| C5 | `_4` (`func_800A5C28`, the framework's map start) | rw the map's slot: taken | for a map from 0xA0 with a snapshot: `set_progress_word`, `restore_map_collectibles`, `restore_actors` | none | – | none | as C4 | as C4; heap free | – |

**Exceptions.** None (O6, O7, O9).

**[D] forms.** C4 passes the slot index to `func_800FF44C`, which takes
no argument (the port's `run_remove_hooks(world)`).

**G rows.**

- **G-L7-4.** C4 and C5 for a map past 0x1A9: the original writes beyond
  the slots, into L8's warp lock (+0x42C). No such map exists in the
  game (the header's last is 0x1A9): R-4.11's panic "map state store:
  map {map} has no slot" (DEVIATIONS row, unreachable).

## 3. State (ids T)

`WorldManager::map_states: MapStateStore` (R-leaf, demand on 4b-1,
Q-4dL7-7): `D_80127194` words 1 to 0x10A. Word 0 is not touched by this
TU (Q-4dL7-19).

## 4. Types (ids T)

```rust
/// T9 [fixed]. One slot per map from `FIRST_STORED_MAP` (R-4.11).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapStateStore {
    pub slots: Vec<Option<MapSnapshot>>,   // SLOT_COUNT
}
pub const FIRST_STORED_MAP: MapId = MapId(0xA0);
pub const SLOT_COUNT: usize = 0x10A;

/// T10 [fixed]. What a map keeps (the original's heap block: word 0, the
/// collectibles from word 1, the actors from the next 16-byte boundary).
#[derive(Clone, Debug, PartialEq)]
pub struct MapSnapshot {
    /// `D_8011B990`, the progress word (`func_800DAA1C`).
    pub progress_word: u32,
    /// `_gccollectDll_entrypoint_6`'s part (the collectibles' type).
    pub collectibles: MapCollectibles,
    /// `_subaddiestore_entrypoint_0`'s part (4a's `ActorSnapshot`).
    pub actors: ActorSnapshot,
}
```

`MapCollectibles` and `ActorSnapshot` are their owners' (`collectibles`,
`actors::framework::snapshot`); demand on them (Q-4dL7-20). Catalogue:
`MapStateStore`, `MapSnapshot`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `cosectionstor_entrypoint_0` | `MapStateStore::clear(&mut self)` | ported | C1 | fixed |
| F2 | `_1` | `MapStateStore::free_all(&mut self)` | ported | C2 | fixed |
| F3 | `_2` | – | dropped (D-20) | C3 | fixed |
| F4 | `_3` | `store_map_state<W: MapStoreWorld>(world, map: MapId)`; `ManagerWorld::store_map_state` (4b-1) | ported [D] | C4 | fixed |
| F5 | `_4` | `restore_map_state<W: MapStoreWorld>(world, map: MapId)`; `ManagerWorld::restore_map_state` (4b-1) | ported | C5 | fixed |

`MapStoreWorld` [preferred]: bound alias `ManagerState + ProgressWorld +
CollectiblesWorld + FrameworkWorld` (the remove hooks, the snapshot).
Every function once: 4 ported, 1 dropped.

## 6. Idioms

- `MapStateStore::slot_mut(map) -> Option<&mut Option<MapSnapshot>>`
  (private): `None` below `FIRST_STORED_MAP`; the panic of G-L7-4 above.
- F4: the snapshot is built in the original's order (the remove hooks,
  the old snapshot dropped, the progress word, the collectibles, the
  actors) and stored at the end; F5 `take`s it, then restores in the
  original's order.
- F1 replaces the slots without dropping (`Vec` reset): dropping a
  snapshot frees nothing the game sees (the leak of C1 is not observable).

## 8. Names (ids N)

N1 `MapStateStore`, `MapSnapshot`, `clear`, `free_all`,
`store_map_state`, `restore_map_state` (4b-1's names).

## 9. For the specification and the adapter

- `overlay = "cosectionstor"`; `D_80127194` as a block of words; `[heap]`
  served (I11).
- C1, C2: the adapter reports C2's frees (one per filled slot, in slot
  order) as heap frees.
- C4, C5: the collectibles' and the actors' functions are stubs, and
  each returns the block it was given (or a grown one) to the original:
  the runner has no stub that returns one of its arguments
  (VERIFICATION §3 I15 to I19). Until it has one, C4 and C5 are tested
  with `then` (I19) unavailable for plain stubs: **demand on the runner**
  (a stub value "argument N"), or the snapshot owners' units test the
  three together. The adapter writes the block's layout from the typed
  snapshot: word 0, the collectibles at word 1, the actors at the next
  multiple of four words.

## 10. Considered and rejected

- **A `HashMap<MapId, MapSnapshot>`** (the mapping's note): the slots
  are a fixed table (R-4.11) the adapter maps one to one.
- **Keeping the byte block:** the three owners' typed snapshots say what
  is kept; the byte layout is the adapter's.

## 11. Open questions

- **Q-4dL7-19 (word 0 of `D_80127194`).** No L7 function touches it;
  whoever owns it (if anyone) is not found in the TUs read. Assumed: not
  part of this leaf.
- **Q-4dL7-20 (the snapshot owners).** `collectibles` (ep6, ep7 of
  `gc/collectDll`) and 4a's `actors::framework::{kit::store, snapshot}`
  serialise into the block. Demand: each gives a typed value
  (`store_map_collectibles(map) -> MapCollectibles`,
  `restore_map_collectibles(map, MapCollectibles)`; `store_actors() ->
  ActorSnapshot`, `restore_actors(ActorSnapshot)`). Assumed: so.

## 12. Checks

- [x] Every function once (5).
- [x] O5: C4's and C5's map: the current map (4b-1, the framework).
- [x] Declarations compile (`src/map_state_store.rs`).
- [ ] Not checked: the runner feature for C4 and C5 (§9).
