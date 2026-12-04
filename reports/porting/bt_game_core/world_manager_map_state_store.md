## Findings: bt_game_core::world::manager::map_state_store (wave 4d, l7/map_state_store, TU `overlays/co/sectionstor.c`)

Four functions (488 bytes with the dropped one) of `overlays/co/sectionstor.c` in `world/manager/map_state_store.rs`. Oracle test `world_manager_map_state_store`: 4 spec entries of 1000 cases each, 0 mismatches, 0 undefined. The slots are the state block `slots` (`D_80127194`, 0x430 bytes: word 0, 266 nullable pointers to 16-byte blocks, and the word behind them, the warp lock of another leaf, which the cases check stays untouched).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `cosectionstor_entrypoint_0` | `MapStateStore::clear` | 1000 | 0 | 0 |
| `cosectionstor_entrypoint_1` | `MapStateStore::free_all` | 1000 | 0 | 0 |
| `cosectionstor_entrypoint_3` | `store_map_state` | 1000 | 0 | 0 |
| `cosectionstor_entrypoint_4` | `restore_map_state` | 1000 | 0 | 0 |
| `cosectionstor_entrypoint_2` | dropped (D-20, the defragmentation) | – | – | – |

The TU is set to "ported" in the mapping fragment: every function carries an alias or is dropped.

### Design

`MapStateStore { slots: Vec<Option<MapSnapshot>> }` (0x10A slots for the maps 0xA0 to 0x1A9), `MapSnapshot { progress_word, data: Vec<u8> }`; `MapStateStore` completes 4b's provisional declaration in `manager.rs` (replaced by `pub use map_state_store::MapStateStore`: a change to code on main). The owners' calls go through the narrow trait `MapStoreServices` (remove hooks, progress word, the collectibles' and the actors' store and restore) and the bound `MapStoreWorld: ManagerState + MapStoreServices` (brief rule 12). The collectibles append to and read from `data` in their own layout; the collectibles' restore reports how many bytes it read, the actors get the rest.

The adapter builds a snapshot for every non-NULL slot (the block's progress word and a marker of the slot index), runs the port, and writes the slots back: a snapshot equal to its marker keeps the original's pointer, a new one gets the pointer the original's last store stub returned, no snapshot is NULL. The services are stubs of the original's callees and check the markers (a wrong split of the snapshot ends the port's call, a mismatch). The adapter reports the heap: the new 16-byte block with the progress word, the free of the old block (after the hooks), the free of the collectibles' block after a restore; `free_all`'s frees come from the case's slots in slot order.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §9 "demand on the runner" (a stub returning its argument) | the two store stubs and the restore stub return objects of the case (`returns = "ptr", object = ...`); the original keeps the last one in the slot, the adapter writes that pointer for a new snapshot | no runner change needed | oracle |
| C4 (slot passed to the hooks) | `run_remove_hooks` takes no argument | the hooks ignore it | assembly |

### C lookups

None: all five functions are assembly; the semantics were read from `nonmatchings/overlays/co/sectionstor` (ep0 zeroes words 1 to 0x10A; ep1 frees and zeroes each non-NULL slot in order; ep3: hooks, free old, alloc 0x10, progress word, collectibles ep6 with an in/out size word (1), actors ep0 at the next 16 bytes after the collectibles' share; ep4: progress word, collectibles ep7, actors ep1, free the block the collectibles handed back, slot cleared).

### Glitch candidates

- **G-L7-4**: a map past 0x1A9: panic "map state store: map {map} has no slot" (the original writes beyond the slots, into the warp lock of another leaf). Unit-tested, not drawn by the oracle.

Rows are in `integration/deviations.md`.

### Helpers

None (the new `port_tests/src` module has a `SPEC` and a candidate).

### Findings

- **[A]** The order of the original's frees in `free_all` and of the free before the allocation in `store_map_state` is not observable in the port (a dropped snapshot): the adapter emits them from the case's slots, so a port change of that order cannot be seen. The drop itself is only tested through the slot words.
- Deferred entries closed: none. Changes to code on main: `manager.rs` (`MapStateStore {}` replaced by the re-export).

### Mutation check

22 generated mutants (comparisons, constants, conditions, removed calls, `= Default::default()`, plus ten appended by hand in the list `EXTRA`: the slot arithmetic, the snapshot's take, the progress word, the actors' share, the slot count) over all four functions, the helper `slot_mut` and the constants, targets per original function, unit filter `world::manager::map_state_store`. First round (w6-0001): 18 caught by the oracle, 3 caught by unit tests, 1 survivor, which is equivalent:

| Mutant | Reason |
|---|---|
| m003 `*slot = Default::default()` in `free_all` | `None` is the default of `Option<MapSnapshot>`: the same value is assigned |

The final round (`--only m003`) is on the final tree; its ticket is in the final answer.

Runs: 1 oracle run (w6-o0001), green at the first attempt with 0 undefined cases.
