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

# Findings: bt_game_core::world::mesh_fx, part rest_mesh_fx_b (from core2/1EC6180.c, core2/1EC7E20.c; plan `g4/mesh_fx.md`)

Step `rest_mesh_fx_b` of wave 4b, the second and last of the parts of the plan's
rest (22 originals of 44): the rest of the controller and the bounce's frame
hooks. Worker w9, branch `port/w4b-rest-mesh-fx-b`. Part a is above and is not
rewritten; its specification, adapter and test were extended.

## What is ported (part b)

Every entry has 600 cases (the four entries of `func_800EE108` 600 each) and 0
mismatches.

| Original | Rust (`world/mesh_fx.rs`) | Traps and notes |
|---|---|---|
| `func_800EDBA0` | `ControllerEffect::start_translation` with `Easing::Linear` | no caller in the game; the same item as part a's `func_800ED9B4`, its own entry |
| `func_800EDC10`, `func_800EDC64`, `func_800EDFBC` | `ControllerEffect::start_offset` (modes 3, 7, 4) | targets cut to 16 bits (specials 0x7FFF to 0x10000, -32769), durations 0.0, -1.0, 0.001, 1e-5; `func_800EDFBC` has no caller |
| `func_800EDCB8`, `func_800EDCEC` | `ControllerEffect::hold_offset` (`Axis::Y`, `Axis::Z`) | `func_800EDC10` and `func_800EDC64` run for real (`allow`); both ends the amount, the duration 0 that becomes 1e-5, the target 1 |
| `func_800EDD68`, `func_800EDDDC` | `ControllerEffect::start_fade` (`scale_colors` false, true) | durations 0.0, -1.0, 0.001; mode 6 only for the second; `func_800EDD68` has no caller |
| `func_800EDE54` | `ControllerEffect::start_color` | the integers' conversion (2^24 + 1 rounds, i32::MAX, i32::MIN); the mode stays |
| `func_800EDF2C`, `func_800EDF98` | `ControllerEffect::start_alpha` | the second is the first with one alpha and no time; no caller of either in the game |
| `func_800EE0F0`, `func_800EE0F8` | `ControllerEffect::set_callback`, `set_stored_callback` | no caller; the set of callbacks is empty (T57), so the argument is 0 (a function address is not compared, D-4a-7) |
| `func_800EE100` | `ControllerEffect::set_current` | no caller; the low halfword (specials 0x7FFF to 0x10000, -32769) |
| `func_800EDD20`, `func_800EE010`, `func_800EE040` | `start_offset_with_sound`, `start_moving_sound`, `start_sound` | sources already there or new (the stub answers a drawn id) and the pool of sources full (the stub answers 0: the calls then name source 0 and `play_source` gets none); B-10 off for `func_800EE040` (the only caller passes 0.7 and 0.9); `func_800EDD20` has no caller |
| `func_800EDAF4` | `release_controller` | the source, if any, is finished; the controller keeps the number |
| `func_800EDB20` | `init_controller` | the bounds' out-parameters are the controller's +0x14 and +0x1A; `range_index` is not read |
| `func_800EE108` | `update_controller`, `jitter_sound`, `advance_blend`, `settle_blend`, the views `fade_blend`, `color_blend`, `translation`, `offset`, `rotation` | 4 x 600 cases: the controller with times and durations near each other (`ControllerRun`), with the progress from 0.7 (`ControllerLate`); the stub's pitch and volume drawn, at 0.8 with 0x7FFA, 0x7920 and 0x7C00 (both clamps and the fade-out); the frame's step, the secondary stream's seed and `pending` 0, 1, 2 are state words and specials |
| `func_800EE718`, `func_800EE748` | `update_mesh_bounce_before_actors`, `update_mesh_bounce_after_actors` | the count 0, 1, 2, 255 |

`func_800ED964` (`begin`) is compared through the setters that call it, as in part a.

## Verification

- The specification is `verification/specs/bt_game_core/world/mesh_fx.toml`
  (part a's entries untouched; 26 entries added for the 22 originals, `verification = "snapshot"`
  as before). New state words (after part a's three): the frame's step
  `D_8012C760`, the secondary stream's seed `D_8012C7F4` and the bounce count
  `D_80135483`; `func_800D8FF8`, `func_800DC264`, `func_800DC214` and
  `func_800DC1AC` run for real (`allow`).
- The kernels `_glid_entrypoint_0` runs are compared by the function's address
  (the word names the kernel) and by the state each gets: the argument is a
  pointee of the layout `KernelState` (the fields the kernels read of the
  controller's 0xA0 bytes), logged as the original's memory holds it at the call.
  The port's world logs the same fields from the `MeshKernel` view the update
  gave it, and the fields outside the view from a mirror of the controller
  (what it held at the start, the views of the earlier kernels, and the one
  thing the update changes between two kernels: the shared `pending` counter
  clears the fade's or the colour's duration, which the adapter follows, see
  `world_mesh_fx/world.rs`, `settle`). The fields of every view are therefore
  compared against the original's memory field by field; a wrong model of the
  adapter is a mismatch against the original's log, not a hidden difference.
- The oracle's float traps are declared (`traps = "float_to_int"`) for
  `func_800EE108`: the console's 0 / 0 and the volume's out-of-range conversion
  are the port's `float_trap` and `truncate_to_i32` panics. The adapter writes
  the controller back also when the update stops, so the state at the stop is
  compared too.
- The update's cases come from two layouts of the controller (`ControllerRun`
  and `ControllerLate`, see the specification); the setters' and the sound's
  from `Controller`.
- The adapter stops (a panic, so a mismatch) where the port's types allow what
  the bytes cannot show: a controller that holds the source 0 as a source
  (`store_controller`; the number 0 is `None`), and `play_source` given
  `Some(source 0)` (the original's stub gets the word 0 in both cases).
- Oracle runs until green: 4 of the whole test (the first run of the update
  failed on the test: `run_candidate` has no build image for
  `Call::address_of`, and the test now uses `run_candidate_with`; the other
  three were green at once, the last two after the clippy fix of the adapter and
  the two stricter checks above); the whole suite `gate_full.sh 9 --no-stamp`
  once at the end.

## The mutation check

178 mutants of `world/mesh_fx.rs` in `scripts/mutants.toml` (the setters, the
views, the blend step, the update and its sound step, init, release, the sound
functions, the bounce hooks; seven oracle targets by entry, the unit tests for
oracle survivors). First job (`w9-0001`): 165 caught (oracle), 2 caught-unit,
11 survived. Nothing is `build-error` or `not-applied`. Every non-caught mutant
is explained:

| Mutant | Verdict | Why |
|---|---|---|
| `start_offset_with_sound`: the offset first | survived | equivalent: the sound step and the offset store into disjoint fields and no call lies between them |
| `set_callback` and `set_stored_callback` store in the other field; `init_controller` keeps the callback and the stored callback (4 mutants) | survived | equivalent: the set of callbacks is empty (T57), the fields are always `None` |
| the update's clamp of the time includes the end | survived | equivalent: at a duration equal to the time it assigns the value the field has |
| the clamps of the pitch (2) and of the volume (2) include their edges | survived | equivalent: at the edge the clamp assigns the value the variable has |
| the fade-out starts at `>` 0.85 | survived | equivalent: at the progress 0.85 the factor is exactly 1 and the volume converts back unchanged |
| `start_sound`: a source 0 is stored as a source | caught-unit | a gap in the oracle, closed: the adapter now stops for a controller that holds `Some(source 0)` (the byte is the same as `None`'s); the unit test (`a_full_pool_of_sources_leaves_the_controller_without_one`) also catches it |
| `start_sound`: plays `Some(source)` also for the source 0 | caught-unit | a gap in the oracle, closed: the adapter's `play_source` stops for `Some(source 0)` (the original's stub gets the word 0 either way); the unit test also catches it |

The second job (`w9-0002`) ran these 13 again (`--only`, after the adapter's two
checks; the 11 equivalents carry `expect = "equivalent"` with their reasons):
11 expected-equivalent, 2 caught (the two `start_sound` mutants, 51 mismatches
each in the oracle). Nothing in this part's own code changed after it except
this report and comments; the last job (the final answer names it) is the same
13 on the final tree.


## Deviations from the plan

| Id | What I did | Why, evidence |
|---|---|---|
| C6 (the random calls) | the sound's two random steps draw from the secondary stream: `Rng::next_secondary_float_in(-1, 1)` and `next_secondary_int_in(-15, 15)` | the plan names `next_float_in` and `next_int_in`, the primary stream's; `func_800EE108` calls `func_800DC264` and `func_800DC214`, which are the secondary stream's (`bt_core::math::rng`: their aliases; `core2/1EB5980.c`). The oracle's state word `D_8012C7F4` is the seed the port advances |
| C6 (stopping inputs, O9) | `jitter_sound` stops (`float_trap`) when the time and the duration are both 0, before it reads the sound | the plan says no stopping input exists; the progress `time / duration` is 0 / 0 there, an invalid operation the console stops on (VERIFICATION section 3, B-7); a glitch candidate, DEVIATIONS row. The check comes before the sound's first call, as the division does in the original |
| 6 (the helpers) | two helpers for the blend step, `advance_blend` (before the kernel) and `settle_blend` (after it), and `jitter_sound` | the plan names one `advance_blend` for "the time-and-pending step"; the fade's and the colour's step has a part before and a part after the kernel (O7 holds: the same stores in the same order) |
| F191 (modes) | `start_offset` panics (an `assert!`) for a mode other than 3, 4, 7 | the plan's wording is "modes 3, 7, 4"; a narrowed domain with its own message, as the plan's preferred idiom (a mode enum with eight values) would otherwise let `Idle` through |
| F196 (callbacks) | `set_callback` and `set_stored_callback` take `Option<ControllerCallback>`, whose only value is `None` | T57 (the set is empty); the oracle's argument is 0, a function address is not compared (D-4a-7) |

## New service methods (D-4b-5)

Each required (no default body), with a doc naming the original callee, its
unreached stub in `test_stubs.rs` / the unit tests' worlds and in the runner's
macros, and an explicit body in the adapter's world that reaches it.

| Trait | Method | Original | Needed by |
|---|---|---|---|
| `ModelRenderWorld` | `run_mesh_kernel(groups, mesh, kernel: MeshKernel)` | `_glid_entrypoint_0` with the kernel's function | `update_controller` |
| `SoundWorld` | `allocate_source`, `set_source_sound`, `set_source_release_policy`, `source_volume`, `source_pitch` | `func_800C2E04`, `func_800C301C`, `func_800C330C`, `func_800C3920`, `func_800C395C` | `start_sound`, `update_controller` |

`MeshKernel` is declared in `world/mesh_fx.rs` (the plan's `progress.md` names it
a stand-in of mesh_fx only); its catalogue entry is in the `types.toml` fragment.
The `unreached_*` stubs: `unreached_model_render_world` of `test_stubs.rs`, the
two `SoundWorld` impls of the unit tests (`population.rs`, `manager.rs`); in the
runner the macro `unreached_mesh_group_methods!` (the new method) and a new macro
`unreached_sound_source_methods!`, called from the ten `SoundWorld` impls of the
adapters and from `unreached_sound_world!`.

## C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800EE108` | unverifiable (kernels, sound) | the order of the sound step (progress, pitch read, volume read, the float draw, the int draw, the clamps, the fade-out, the two sets); the draws are the secondary stream's (deviation above); the colour part's kernel by mode (5 alpha, 6 scale, else lerp); `pending` is shared between the fade and the colour; the sound is finished and dropped at the end |
| `func_800EE040`, `func_800EE010`, `func_800EDD20` | unverifiable (sound) | the source is allocated only for a controller without one and a failed allocation leaves 0 in the controller; the calls after it name the (0) source; the original passes the effect pointer to `func_800C2E04` and three arguments to `func_800C301C` (DECOMP_NOTES) |
| `func_800EDC10` to `func_800EDFBC`, `func_800EDD68`, `func_800EDDDC`, `func_800EDE54`, `func_800EDF2C` | confirm | which fields each stores (offsets), that `func_800EDE54` leaves the mode alone and `func_800EDD68` does not set mode 6, and that the alpha setter's colour has three zero channels |
| `func_800EDB20`, `func_800EDAF4`, `func_800EE0F0`, `func_800EE0F8`, `func_800EE100`, `func_800EE718`, `func_800EE748` | confirm | the fields init clears (and the ones it leaves), that release does not clear the source, the stores' offsets, the bounce hooks' test |
| kernels (`func_800EC9F0` to `func_800ED7F8`) | confirm | the offsets each kernel reads, for the views |

## Findings

- **[G, latent]** `func_800EE108`: a controller with a sound source, a
  duration of 0 and a time of 0 divides 0 by 0 (the progress), which the console
  stops on; the port stops the same way (glitch candidate; DEVIATIONS row).
- **[G, latent]** `func_800EE108`: the fade-out's conversion of the volume stops
  the console for a progress of about 10^4 or more (a duration about a
  ten-thousandth of the time); the port panics in `truncate_to_i32` (DEVIATIONS row).
- **[D]** `func_800EE040` passes the effect pointer to `func_800C2E04` (which
  takes none) and three arguments to `func_800C301C` (declared with two);
  `func_800EE108`'s random steps are the secondary stream's; K&R functions
  without `return` (`func_800EDAF4`, `func_800EDD20`, `func_800EDC10`,
  `func_800EDC64`, `func_800EDFBC`, the bounce hooks). DECOMP_NOTES rows.
- **[D]** The plan's C6 names the primary stream's functions (deviation above).
- **[E]** The setters are merged by their parameter (the plan's merges); the
  update's kernels are `MeshKernel` values (module doc); the controller's
  sound is `Option<SourceId>` with the number 0 as `None` (a failed allocation
  stores `None`, and the following calls name source 0 as the original's do).
- **[A]** The adapter's mirror of the controller for the kernels' pointee
  (`world_mesh_fx/world.rs`) follows the update's `pending` model; the original's
  log is the judge (a wrong model is a mismatch).
- **[A]** The fields `func_800EDB20` leaves alone hold zero in the port and the
  heap block's old bytes in the original; each is written by the setter of the
  mode that reads it before anything reads it (module doc). The oracle starts
  every case from a controller with all bytes random, so a read of such a field
  before its setter would be a mismatch only if the case reaches it: the
  update's kernels get the fields of the case's controller, as written.
- **[A]** `func_800EE0F0` and `func_800EE0F8` store a function address in the
  original; the port's set of callbacks is empty (T57). Not compared for a
  nonzero argument (D-4a-7); no caller in the game.
- **[Q]** None.

## Functions without a caller in the game (decomp `dd255b2`)

`func_800EDBA0`, `func_800EDD20` (with `func_800EE010` and `func_800EE040`, whose
only caller it is), `func_800EDD68`, `func_800EDF2C` and `func_800EDF98` (the
first only through the second), `func_800EDFBC`, `func_800EE0F0`,
`func_800EE0F8` and `func_800EE100`. Ported and verified like the others; their
doc comments say so.

## Changes to code on main and why

- `actors/framework/world.rs`: `ModelRenderWorld::run_mesh_kernel` and five
  `SoundWorld` methods (D-4b-5, above).
- `actors/framework/test_stubs.rs`: the unreached stub of `run_mesh_kernel`.
- `actors/framework/manager.rs`, `population.rs` (unit-test worlds): the five
  `SoundWorld` stubs.
- `world/mesh_fx.rs`: the controller's rest, `MeshKernel`, the bounce hooks,
  tests; part a's code is not changed.
- The runner's `port_tests`: the macros `unreached_mesh_group_methods!` and
  `unreached_sound_source_methods!` (new), their calls, the adapter and the test
  (the build image for `Call::address_of`).

## Fragments

`integration/`: `mapping.toml` (the TUs `core2/1EC6180.c` and `core2/1EC7E20.c`
become `ported`), `types.toml` (`MeshFxEffectState` as a complete copy with its
summary brought up to date, `MeshKernel` new), `deviations.md` (2 rows),
`decomp_notes.md` (6 rows), `lib_rs.txt` (empty: no new adapter module; the
adapter `world_mesh_fx` is part a's). No `deferred.toml` (no entry named these
functions).
