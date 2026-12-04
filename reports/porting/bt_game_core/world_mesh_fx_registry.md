# Findings: bt_game_core::world::mesh_fx::registry (from overlays/id/world.c and overlays/id/worldmake.c; plan `4d/l6/registry`)

Wave 4d, unit `l6/registry` (layer L5 of group L6). Worker w6, branch `port/w4d-l6-registry`, runner branch
`worker/w4d-l6-registry`. The 16 functions of the two overlays that make, find, update, switch and release the map's mesh
effects (`D_80127EF8`). The kinds' own hooks (the eleven leaves) are not on main; see "Design decisions".

## What is ported

Module `crates/bt-game-core/src/world/mesh_fx/registry.rs`; every function carries its `#[doc(alias)]`.

| Original | Rust | Cases | Mismatches | Traps and notes |
|---|---|---|---|---|
| `func_80800000_idworld` | `MapMeshEffects::find` | 600 | 0 | registry NULL (a fifth) or 0 to 5 entries of every kind; the mesh id of the input in a third of the entries; returns the entry's address |
| `idworld_entrypoint_0` | `MapMeshEffects::find_glow_alpha` | 600 | 0 | returns the entry's data address (+8); kind 6 |
| `idworld_entrypoint_1` | `MapMeshEffects::find_flash_alpha` | 600 | 0 | kind 8 |
| `idworld_entrypoint_2` | `MapMeshEffects::find_twinkle` | 600 | 0 | kind 12 |
| `idworld_entrypoint_3` | `MapMeshEffects::find_controller` | 600 | 0 | kind 2 |
| `idworld_entrypoint_4` | `MapMeshEffects::find_wibble` | 600 | 0 | owner and mesh id, kind 10 |
| `idworld_entrypoint_5` | `update_map_mesh_effects` | 600 | 0 | the update hook (16 symbols, `D_808002C0_idworld`) of every enabled entry, in order, with the entry's data address, owner and mesh id; the enabled byte 0, 1, 2, 255 |
| `func_80800000_idworldmake` | private `make_entry` | via `_0`, `_1` | 0 | a new vector (`vector_new(0xA8, 2)`), the growth by five (a new block, the old one freed with its bytes at the move), the init hook (16 symbols) |
| `idworldmake_entrypoint_0` | `create_mesh_effects` (`MapMeshEffectKind::of_mesh_id`) | 600 | 0 | lists of 0 to 10 ids with the edges of every range of the first table, registry NULL or with room for five |
| `idworldmake_entrypoint_1` | `create_mesh_effect_as` (`MapMeshEffectKind::of_range_id`) | 600 | 0 | the range id on every edge of the second table (flame ends at 0x7CE, no twinkle alpha, no second wibble range) |
| `idworldmake_entrypoint_2` | `remove_mesh_effects` | 600 | 0 | the first two entries of one owner in half of the cases (G-1); the erase's stale bytes are compared |
| `idworldmake_entrypoint_3` | `free_map_mesh_effects` | 600 | 0 | release hooks in order, then the vector's free and the NULL word; NULL registry |
| `idworldmake_entrypoint_4` | `init_map_mesh_effects` | 600 | 0 | empty; nothing changes |
| `idworldmake_entrypoint_5` | `MapMeshEffects::set_enabled` | 600 | 0 | the low byte of the `int` (0, 1, 2, 255, 256, -1, 0x7FFFFFFF) |
| `idworldmake_entrypoint_6` | `MapMeshEffects::set_enabled_except` | 600 | 0 | masks 0, single bits, 0xFFFF, all bits |
| `idworldmake_entrypoint_7` | `MapMeshEffects::set_mesh_enabled` | 600 | 0 | owner and mesh id |

No function is dropped (D-20), none carried an alias on main, and the 8-byte `idworldmake_entrypoint_4` is a real (empty)
function and is ported. Both TUs are complete after this unit (`idworld`: 7 of 7, `idworldmake`: 9 of 9): both are set to
"ported" in the mapping fragment.

## Design decisions

- **A narrow trait instead of the plan's wide bound** (rule 12). `RegistryWorld: MeshFxState` has four methods: the owner's
  mesh ids (`_glidmake_entrypoint_1`) and the three hook tables (init, update, release; the plan's H3 to H5). The plan's
  `MeshFxState + MeshFxWorld + ModelRenderWorld + ...` bound would pull in about a hundred methods for four calls, and the
  eleven leaf units that implement the kinds' hooks are not on main. The concrete world dispatches on the data's variant
  (the controller and the map wave to the root's functions, the leaves as their units arrive).
- **`MapMeshEffects` moved** from `world/mesh_fx.rs` (K0-D's stand-in) into this module; the root re-exports it. The data's
  four leaf types that no unit has declared (`FlashEffect`, `TwinkleEffect`, `TwinkleAlphaEffect`, `TwinkleColourEffect`)
  are provisional and empty here, with their owners (4d L6 `flash`, `twinkle`) named; the others are the root's stand-ins.
- **Left out on purpose** (no original function and types of units that are not on main): the plan's F13 (the actor table's
  three dispatchers), F14 (`visit_mesh_run`), T8/T9 (`LeafKernel`, `MeshVisitor`) and the four `ModelRenderWorld` methods
  of Q-4dL6-3. They belong with the first leaf unit that needs them. `MeshEffectHost::is_map_layer` is the wibble's and is
  not here; only the constants of the callers' literals (`MAP_MODEL`, `MAP_SECTION`, `SKY`, `ACTOR`) are.
- **Entry data is taken out of the entry for a hook call** (`std::mem::replace` with a fresh `MapEffectData` of the kind) and
  stored back, so that no `&mut` into the registry is held across a world call; the entry keeps its kind meanwhile.
- The vector is a `Vec`; its growth (a new block, five more entries) and the heap handle are the adapter's model (D-20);
  `vector_erase` is `Vec::remove`.

## Verification

- Specifications: `verification/specs/bt_game_core/world/mesh_fx_registry.toml` (`overlay = "idworld"`) and
  `mesh_fx_registry_make.toml` (`overlay = "idworldmake"`), both `verification = "snapshot"`, `callees = "function"`, 600
  cases per function. The overlay's own helper functions and the vector's library calls run for real (`allow`); the mesh
  groups' list (`_glidmake_entrypoint_1`) and the sixteen init, release and update symbols of each table are stubs logged
  with their arguments (the entry's data address, the local id, owner, mesh id and host).
- Adapter: `port_tests/src/world_mesh_fx_registry.rs`, oracle test `port_tests/tests/world_mesh_fx_registry.rs`. The
  registry is an object of the layout `MapVec5` (room for five entries, random bytes behind the end) or NULL; the adapter
  writes the result back as the original leaves it, including the heap events and the stale bytes behind an ordered erase
  and in a block that has moved.
- **Oracle runs: 7** (one build error, one run with the missing `allow` of the overlays' helper, one with the block's
  bytes at the move missing, then green; the last ones after the mutation round's first findings; the last after the relocation sweep (`i20_further_overlays`) of the gate hung on `idworldmake_entrypoint_0` and `_1`, whose lists the generic sweep draws as garbage: the `idworldmake` spec names its overlay in `overlays` (relocated) instead of `overlay`). Final run: 15 entries,
  0 mismatches, 0 undefined.
- Unit tests in the module (10): the range tables, the kind mask, create order and init arguments, the second table's
  flame end, G-1, free, update and its panic, the typed getters and the setters; the test world asserts that an entry keeps
  its kind while its data is out for a hook.

## Deviations from the plan

- The three hooks are one narrow trait, not three matches in the registry (above).
- The panic messages of the five functions that read the registry without a test are unique and listed in the deviations
  fragment.

## C lookups

- The two hook tables' symbols per kind (init and release columns of `D_80800AB0_idworldmake`, `D_808002C0_idworld`) were
  taken from the data the build links; the oracle's stubs would fail on a wrong symbol.
- `idworldmake_entrypoint_1`'s second range table is a pure `else if` chain in the decomp; its flame range ends at `< 0x7CF`.
- `vector_erase` copies only the entries behind the erased one: the last entry's old bytes stay behind the new end (modelled
  by the adapter and compared).

## Findings

- **G-1** (`idworldmake_entrypoint_2`): after each removal the original restarts at the first entry and then steps on, so
  the entry that moves to index 0 is never tested again (reproduced; DEVIATIONS §1).
- **No registry** (`idworld_entrypoint_5`, `idworldmake_entrypoint_2`, `_5`, `_6`, `_7`): the original reads the vector
  through NULL; the port panics with a message of its own (glitch candidates, DEVIATIONS §1).
- `idworldmake_entrypoint_0`'s range table has the wibble twice (0x4B0 to 0x6A3 and 0x834 to 0x897, both counted from
  0x4B0); `entrypoint_1` has the first only and no twinkle alpha.

## Changes to code on main and why

- `world/mesh_fx.rs`: the stand-in `MapMeshEffects {}` is replaced by `pub use registry::MapMeshEffects;`.

## Fragments

`integration/mapping.toml` (both TUs "ported"), `types.toml` (the registry's types), `deviations.md` (two rows),
`lib_rs.txt` (`pub mod world_mesh_fx_registry;`).

## Helpers

None: the new port_tests module `world_mesh_fx_registry` has `pub const SPEC` (and `SPEC_MAKE`, `SPECS`).

## The mutation check

The set is generated (`scripts/make_mutants.py`: comparisons, arithmetic, constants, conditions, booleans, kind rotations,
removed calls, and a short list of multi-line statements) over every non-test line of `registry.rs`: 235 mutants.

- Round 1 (w6-0001, 235 mutants): 203 caught, 1 caught-panic, 4 caught-unit, 26 survived, 1 build error. The survivors:
  - 20 in `of_range_id` and 4 in the typed getters: the oracle's cases for `create_mesh_effect_as` rarely paired a list id
    with a range-table edge, and the adapter called its own kind instead of the port's getters. Both are fixed (the cases
    now draw the mesh id from the list and the range id from the table's edges; the adapter calls the port's methods) and
    the unit test of the getters checks every kind.
  - 3 are equivalent: `Vec::with_capacity(3)` for 2 (capacity is not observable), `index = Default::default()` and
    `entries = Default::default()` (the values assigned are the same).
  - the build error is `data: Default::default()` (`MapEffectData` has no `Default`); the generator no longer makes it.
- Later rounds re-run the survivors and the lines changed (`--only`); the final ticket and its counts are in the final
  message.

- Last round (coordinator's request, `--only`, 4 mutants): swapped arms in `MapEffectData::kind` (Light/Scroll,
  Controller/Water) and in `MapEffectData::new` (the same pairs, the constructed variants swapped). The result and the
  ticket are in the final message.
