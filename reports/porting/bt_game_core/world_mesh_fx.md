# Findings: bt_game_core::world::mesh_fx, part rest_mesh_fx_a (from core2/1EDED00.c, core2/1EC6180.c; plan `g4/mesh_fx.md`)

Step `rest_mesh_fx_a` of wave 4b, the first of the parts of the plan's rest (22
originals of 44; the next part takes the rest of the controller, the bounce's
frame hooks and `func_800EDBA0`). Worker w2, branch `port/w4b-rest-mesh-fx-a`.

## What is ported

| Original | Rust (`world/mesh_fx.rs`) | Cases | Mismatches | Traps and notes |
|---|---|---|---|---|
| `func_80105C20` | `init_mesh_fx` | 600 | 0 | a new pool: a heap block of 12 bytes, compared with its bytes |
| `func_80105C48` | `free_mesh_fx` | 600 | 0 | pools with 0 to 4 live instances, all four in use in a quarter of the cases; frees in slot order, then the pool; the freed pool's bytes (`freelist_erase` per slot) are compared. A pool pointer of 0 is a bad address in the original, a panic in the port: unit test |
| `func_80105DFC` | `acquire_mesh_fx` (`MeshEffectKind::of_mesh_id`, private `make_effect` = `func_80106320`) | 2 x 600 | 0 | pools with and without a free slot (the growth by ten slots), lists of 0 to 10 mesh ids with the edges of every range (the vector's growth by five, twice), an actor that has an instance already, a model without mesh groups (the second entry, stub value 0) |
| `func_801060E4` | private `free_instance` | via `func_80105C48`, `func_80106138` | 0 | compared through its two callers (it runs for real, `allow`) |
| `func_80106138` | `release_mesh_fx` | 600 | 0 | hooks of every kind in order, then the free |
| `func_801061D8` | `update_mesh_fx` | 600 | 0 | every combination of the model (cached or not), the two-buffer bit, the resources bit, drawn, blocked; `running` before and after; entries with a key that differs from the instance's handle |
| `func_80105CD0` | dropped | | | the defragmentation (D-20); no Rust item, no entry |
| `func_80106314` | `MeshFx::making_for` | 600 | 0 | |
| `func_801063C0` | `MeshFx::instance`, `instance_mut` | 600 | 0 | the pointer to the slot is compared; no instance and a freed slot are unit-tested (panics) |
| `func_801063EC` | `MeshFx::rebind` | 600 | 0 | the same handle (no write) and another (every key and the instance's handle written) |
| `func_8010647C` | `rebind_mesh_fx` | 600 | 0 | the caller's second argument (the handle) is a second input |
| `func_8010649C` | `MeshFx::find_controller` | 600 | 0 | first match among two of the same id, a flash of the same id (no match), absent ids |
| `func_80106520` | `MeshFx::running_flash_effect` | 600 | 0 | |
| `func_801065A4` | `MeshFx::groups_of` | 600 | 0 | an actor without an instance (0) and with one |
| `func_800ED964` | private `ControllerEffect::begin` | via `func_800ED9B4` | 0 | the zero duration becomes 1e-5; the callback does not exist (empty enum) |
| `func_800ED9B4` | `ControllerEffect::start_translation` | 600 | 0 | durations 0.0, -1.0, 0.001, 1e-5; the target cut to 16 bits (specials 0x7FFF to 0x10000, -32769); the B-10 values stay on. The item also serves `func_800EDBA0` (`Easing::Linear`): its alias is there, its entry is the next part's |
| `func_800EDA24` | `ControllerEffect::current` | 600 | 0 | |
| `func_800EDA2C` | `ControllerEffect::contains_xz` | 600 | 0 | the position on each of the four sides in half of the cases |
| `func_800EC890`, `func_800EC9E0` | `release_map_mesh_wave`, `update_map_mesh_wave` | 600 each | 0 | empty; the wave stays as it is |
| `func_800EC898` | `init_map_mesh_wave` | 2 x 600 | 0 | the current map is the table's row (map 0xB0, mesh 0x514) or not (the end row); the argument's tens 0 to 7 and beyond (specials 0, 10, 20 ... 70, 9, 11, -10, 0x7FFFFFFF); `second_period` 0, 1, -1, 50, 100 |

`func_800ED964`, `func_801060E4` and `func_80106320` are private in the plan (H3 to
H5): the spec has no entry of their own and the oracle sees them through the
functions that call them, which run them for real (guide 6.8).

## Verification

- The specification is `verification/specs/bt_game_core/world/mesh_fx.toml`,
  `verification = "snapshot"` (the functions read and write defined state; the
  TUs' automatic kind was a suggestion, R-6.5), `callees = "function"`, 600
  cases per entry. The adapter is `port_tests/src/world_mesh_fx.rs` (with its
  world in `world_mesh_fx/world.rs`, a submodule: no extra `pub mod` line), the
  oracle test `port_tests/tests/world_mesh_fx.rs` (`MESH_FX_ONLY=<originals>`
  selects entries).
- The pool is a free list of the served heap, each instance's effects a
  vector of the heap. The test gives every case a pool of head and four
  slots (`Pool5`) and a vector of room for five effects (`EffVec5`, 16 bytes
  longer than its room so that the end of the room does not lie at the start of
  the next object); the adapter lays the port's result out as the original
  leaves it, including the heap's events (a new pool, its growth by ten slots
  as a block with a layout (`Pool15`), a new vector, its growth by five and by
  five more, the frees) with the guest addresses of the served heap's bump
  allocation.
- The hooks of the eleven kinds (`_idlight_entrypoint_N` ... and the
  controller's `func_800EDB20`, `func_800EE108`, `func_800EDAF4`) and every call
  into the mesh groups, the model cache and the vertex buffers are stubs with
  their arguments logged: the pointer to an effect's data, the range index, the
  key, the mesh id and the host 4 for an init; the key and the mesh id for an
  update.
- Oracle runs until green: 5 (the first run already failed on a case-building
  error in the test, then on the heap's end pointers); the whole suite once at the end.

## Deviations from the plan

| Id | What I did | Why, evidence |
|---|---|---|
| C2 (`touch_asset`) | the update ends the model's use with `ModelWorld::end_asset_use` | `func_800D62E4` is `end_asset_use` on main (4a's name); the plan's `touch_asset` is the same function (the plan names it NEW in `g4/progress.md`) |
| C1, C2 (the controller's hooks) | `acquire_mesh_fx`, `release_mesh_fx` and `update_mesh_fx` reach the controller's three hooks through `MeshFxWorld::init_controller`, `release_controller`, `update_controller` (the controller taken out of its entry for the call and put back) | `func_800EDB20`, `func_800EDAF4`, `func_800EE108` belong to the next part and are not on main; the service methods are declared by K0-D and the concrete world forwards each to its function. The calls and their order are those of the original's table. The next part may switch to direct calls without any change in what is observable |
| T58 (`MeshBounds`) | gave K0-D's stand-in `MeshBounds {}` its two fields (`low`, `high`: `[i16; 3]`) | the type is declared by this plan's group (`g4/progress.md`: `MeshBounds { low, high }`), used only by this module; the empty stand-in made `func_800EC898` and `func_800EDA2C` impossible. A change to code on main, listed below |
| F190 | `start_translation` carries the doc alias of `func_800EDBA0` too | the item is one function with the easing as its parameter (plan F190); the other original's entry is the next part's |
| 4 (state trait) | declared `MeshFxActorQuery`, `MeshWaveTable` and `MeshWaveTableQuery` in `world/mesh_fx.rs` | plan section 4 declares them; K0-D did not, and only this plan uses them (the plan's own file) |
| F204 | the empty hooks name their parameters with a leading underscore | unused parameters; the signatures are the plan's |

New service methods (D-4b-5; each required, with a doc naming the original
callee):

| Trait | Method | Original | Needed by |
|---|---|---|---|
| `ModelRenderWorld` | `set_mesh_group_vertices`, `set_mesh_group_other_vertices` | `_glid_entrypoint_5`, `_glid_entrypoint_6` | `update_mesh_fx` |
| `ModelRenderWorld` | `new_mesh_groups`, `free_mesh_groups`, `mesh_group_ids` | `_glidmake_entrypoint_5`, `_4`, `_1` | `acquire_mesh_fx`, `free_instance` |
| `ModelRenderWorld` | `mesh_group_bounds` | `_glidmake_entrypoint_2` | `init_map_mesh_wave` |
| `FrameworkWorld` | `other_vertices_for`, `release_resources` | `func_80103D00`, `func_8010381C` | `update_mesh_fx` |

Each has its unreached stub in `test_stubs.rs`' `unreached_model_render_world`
(the crate's tests) and in the runner's copies: the new macro
`unreached_mesh_group_methods!` (in `framework_resource_stubs.rs`), called from
every explicit `impl ModelRenderWorld` of the adapters and from the macros
`unreached_model_render_world`, `draw_model_render_rest` and
`model_render_unreached`. `FrameworkWorld` has no implementation yet.

## C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80105DFC` | plan unclear | the ranges: twelve, of which the controller has two (`0x190` to `0x1F3`, `0x258` to `0x2BB`), the wibble one is `0x4B0` to `0x6A3` (the plan's section 9 lists only edge ids), the index of the first range counts from `0x64`; the list of ids is a variable-length list (a count, then per id its number, a skip count and that many halfwords); the slot is stored in the actor before the mesh groups are made |
| `func_801061D8` | plan unclear | the four flags' bits (+0x70 bit 24 and bit 3, +0x74 bit 22, +0x7C bit 12) and that the instance is read first (it panics before the model test) |
| `func_80106320`, `func_801063C0`, `func_8010647C`, `func_801063EC` | confirm | the arguments the K&R declarations miss (decomp notes) |
| `func_801060E4`, `func_80105C48`, `func_80106138` | confirm | the order of the heap's free and the mesh groups' free (the vector first) |
| `func_800EC898` | plan unclear | the search stops at the first row whose map is 0 and uses it; the bounds are written through two output pointers at +0 and +6; the third axis is cleared when the second period is 0 |
| `func_800ED964`, `func_800ED9B4`, `func_800EDA24`, `func_800EDA2C` | confirm | the offsets of the fields (+0x48 duration, +0xC callback, the bounds at +0x14 and +0x1A) |

## Findings

- **[G, unknown]** `func_801063C0` and every caller: an actor without an
  instance (id 0) reads the pool's head slot, a freed slot reads stale bytes.
  The port panics with its own messages (glitch candidate); DEVIATIONS row.
- **[G, latent]** `func_80106520`: reads the running vector through a null
  pointer before the first update loop. The port panics (glitch candidate);
  DEVIATIONS row.
- **[G, latent]** `func_80105C20`, `func_80105C48`, `func_80105DFC`: the pool
  pointer is not tested for NULL. The port panics (glitch candidate);
  DEVIATIONS row.
- **[D]** `func_801063C0` has no `return` (its result is `freelist_at`'s);
  `func_80106320` is declared with four parameters and called with five and
  calls `func_801063C0()` without an argument (as does `func_80106138`);
  `func_8010647C` is declared with one parameter and its caller passes two;
  `func_800ED964` calls its callback without an argument. DECOMP_NOTES rows.
- **[E]** `func_80105CD0` is dropped with the heap (D-20); its callers in
  the defragmentation pass are not ported.
- **[E]** The pool is a `FreeListPool`, a vector a `Vec`, `D_80136ED4` is the
  running instance's id; the kinds' table is a `match` (see the module doc).
- **[A]** The adapter's model of the free list and the vector (the original
  runs them for real; a wrong model is a mismatch) and of the served heap's
  bump allocation (the vectors' header words are raw guest addresses).
- **[A]** A freed pool's final bytes come from a shadow of the pool before the
  run with `FreeListPool::erase` applied in slot order, which is what
  `func_80105C48` does; the oracle sees the order through the logged calls of
  the freed instances.
- **[A]** The controller's data and the leaves' data are not observable in this
  part: the hooks are stubs. `with_controller`'s put-back is therefore only
  unit-visible in the next part (mutant listed as unobservable).
- **[Q]** None.

## Changes to code on main and why

- `actors/framework/world.rs`: `ModelRenderWorld` +6 methods and
  `FrameworkWorld` +2 (D-4b-5, above).
- `actors/framework/test_stubs.rs`: the six unreached stubs in
  `unreached_model_render_world`.
- `world/mesh_fx.rs`: `MeshBounds`' fields (deviation above), the module's
  items.
- The runner's stub macros and adapters (`port_tests`): the new macro and its
  calls in 13 adapters and 4 macros (no behaviour).

## Fragments

`integration/`: `mapping.toml` (both TUs), `types.toml` (`MeshBounds` completed,
`MeshWaveTable` new), `deviations.md` (3 rows), `decomp_notes.md` (6 rows),
`lib_rs.txt` (`pub mod world_mesh_fx;`; no helper module). No `deferred.toml`
(no entry named these functions).
