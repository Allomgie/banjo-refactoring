## Findings: bt_game_core::world::scene::map_layers, plan scene_map (step K0-world: core2/1E97EF0.c)

Three level-0 functions: `func_800BE9B0` as `prepare_map_sections`, `func_800BF3E4` as `MapModel::has_translucent_pass`, `func_800BF774` as `apply_part_selectors`. Oracle test `world_scene_map`: green at the first run (600 cases per function, 0 mismatches). Verification kind `snapshot` confirmed (the functions read one state block and call stubs).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800BE9B0` | `prepare_map_sections` | 600 | 0 | 0 |
| `func_800BF3E4` | `MapModel::has_translucent_pass` | 600 | 0 | 0 |
| `func_800BF774` | `apply_part_selectors` | 600 | 0 | 0 |

Specials: the two model ids and the sections byte 0, 1, 255 (and 0x100 for ids); highest part 0, 1, 2, 58, 59.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| C2/F4, F21 | `MapSections` got a field `records: Vec<MapSection>` and a provisional empty `MapSection` (both in `map_layers.rs`) | K0-D left `MapSections` empty, but both functions read the byte +0x77, which the plan defines as `sections.records.len() as u8` | the plan's T9 and the L7 plan's `records` |
| F30 | carries only the alias `func_800BF774`; the selectors check `highest <= 59` with a message | `func_800BFD00` (the sky's twin) belongs to `scene_draw`; reading beyond 59 would read the point buffer | plan note on F30 |
| F35 | a private helper `sections_byte` in place of the accessor | F35 is the plan's rest | – |

### C lookups

`func_800BE9B0`, `func_800BF3E4`, `func_800BF774` (kind: plan unclear on how the sections' byte is read): the C tests byte +0x77 and passes the block's address to the leaf; the plan's F30 bound is `highest > 0`, as ported.

### Findings

- **[E]** the leaf's up-call takes no argument; the adapter logs the block address the original passes.
- **[A]** `PartSelectors::highest` above 59 cannot arise (`set` panics, Q-4b1-6); the port panics ("part selectors: the highest part is beyond the 59 the block has room for"), not compared.
- Glitch candidates: none. Deferred entries closed: none. Changes to code on main: `MapSections` as above.

Runs: 1 oracle run until green.

## Step k1_world (wave 4b): `func_800BE7F8`, `func_800BE9E4`, `func_800BEA24` not ported

The step's three functions of this plan (F3 `draw_map_layer`, F5 `draw_opaque_map`, F6
`draw_translucent_map`, with the helpers H1 and H2) are **not ported**: the plan's C1 sets the
draw settings of a layer through methods of `ModelRenderWorld` that are not on main, and the
three functions are one chain (F5 and F6 call F3). By the brief ("if a function needs a
declaration K0-D did not make, stop at that function, finish the others and report exactly
what is missing") nothing was written for them; the unit's other seven functions are in
`world_spatial_collision_list.md`. A `[[deferred]]` entry (fragment `deferred.toml`) and the
mapping note (fragment `mapping.toml`) record it. No spec entry, no adapter arm, no unit test
and no mutant was written for the three functions.

### What is missing on main, exactly

Stage F's `ModelRenderWorld` (`crates/bt-game-core/src/actors/framework/world.rs`; the brief
forbids touching that file) lacks six methods, which the plan declares in its stand-ins
(`workers/p4b/g1/src/standins.rs`, section `ModelRenderWorld`, marked NEW) and C1/F3/H1/H2 call:

| Method (the plan's signature) | Original |
|---|---|
| `fn set_zone_state(&mut self, zones: Option<ZoneSetRef>)` | `func_800DF83C` |
| `fn set_env_colour(&mut self, red: u8, green: u8, blue: u8, alpha: i32)` | `func_800DF5D8` |
| `fn set_texture_block(&mut self, textures: Option<TextureBlockRef>)` | `func_800DF7DC` |
| `fn select_geometry_table(&mut self, table: GeometryTable)` | `func_800DF4B0` (`GeometryTable` is `bt_render::model::settings::GeometryTable`) |
| `fn set_mesh_group_vertices(&mut self, groups: MeshGroupsRef, vertices: Option<VertexBufferRef>)` | `_glid_entrypoint_5` (H2, the flip) |
| `fn set_mesh_group_other_vertices(&mut self, groups: MeshGroupsRef, vertices: Option<VertexBufferRef>)` | `_glid_entrypoint_6` (H2, the flip) |

and one signature that differs: main's `ModelRenderWorld::draw_model` takes `position: &Vec3,
rotation: &Vec3`, where the map's layers pass NULL for both (**Q-4b1-19**, open in the plan:
recommended `Option<&Vec3>` for both). With references the port would pass zero vectors and the
stub log (a pointer where the original passes NULL) would differ; the decision is the
coordinator's (it changes 4a's `model_draw`). Everything else the three functions call is on main
(`set_point_buffer`, `set_render_mode`, `set_anim_texture_slot`, `set_vertex_block`,
`set_draw_distance`, `set_frustum_test`, `SceneWorld::apply_vertex_effects`,
`prepare_sections_for_draw`/`draw_*_sections`, `ManagerWorld::update_enabled`, `apply_part_selectors`);
the `MapDraw` bound (`SceneState + SceneWorld + ModelRenderWorld + ManagerWorld`), H1
(`set_up_layer_draw`) and H2 (`flip_layer_vertices`) are the plan's own items in
`world/scene/map_layers.rs` and need no declaration of the coordinator. With the seven methods
and the decision on main a follow-up porter writes the three functions from the plan's C1 (order of
the up-calls, the two literals of `set_render_mode`, `vertex_set ^ 1`, the
`update_enabled` test only for a layer with a second set) and the spec rows of its section 9.

### Deviations from the plan

None (nothing was written). C lookups: none. Glitch candidates and narrowed domains: none.
Changes to code on main: none. Deferred entries closed: none; one added (`func_800BE7F8`,
`func_800BE9E4`, `func_800BEA24`).

## Step k1_world_b (wave 4b): `func_800BE7F8`, `func_800BE9E4`, `func_800BEA24`

Ported from `g1/scene_map.md` C1/C3 and F3, F5, F6 with the helpers H1 and H2:
`func_800BE7F8` as `draw_map_layer` (with the private `set_up_layer_draw` and
`flip_layer_vertices`), `func_800BE9E4` as `draw_opaque_map` and `func_800BEA24` as
`draw_translucent_map`, all in `world/scene/map_layers.rs`, with the bound `MapDraw`
(`SceneState + SceneWorld + ModelRenderWorld + ManagerWorld`, implemented for every world that
has the four traits). The unit's other files of the plan are untouched. Oracle test
`world_scene_map`: green at the first run of the new entries (8 entries of 1500 cases, 0
mismatches); the verification kind `snapshot` is confirmed (the three functions read the block,
call stubs and write one byte of it).

| Original (entry) | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800BE7F8` (the update switch draws 0 or 1) | `draw_map_layer` | 1500 | 0 | 0 |
| `func_800BE7F8` (update enabled: -2) | `draw_map_layer` | 1500 | 0 | 0 |
| `func_800BE7F8` (update enabled: 256) | `draw_map_layer` | 1500 | 0 | 0 |
| `func_800BE9E4` | `draw_opaque_map` | 1500 | 0 | 0 |
| `func_800BEA24` | `draw_translucent_map` | 1500 | 0 | 0 |

(The three entries of `func_800BE7F8` differ only in what the stub of `func_800EA340` answers:
a 0 or a 1 per case, -2, and 256 (the low byte 0), so that the test "not 0" is told from "is 1",
"is positive" and "is a byte".)

### How the specification is built

One state block `D_801285B0` (the layout `MapBlock`, 0x1B4 bytes) with the fields the three
functions read: per layer the mesh groups, the model, the two vertex sets, the vertex-effect
section, the vertex effects, the textures (pointer fields, `nullable`, each pointing to an
object of its own), the animated-texture slot (0 and 5 as specials), the vertex-set byte (0 or
1) and the visible byte (0, 1, 2); the row's two model ids; the sections' byte; the tint; the
selectors; the point buffer and the zone set. The layer is an input (0 or 1, Q-4b1-6). Every
callee is a stub (the draw settings, the draw, the vertex effects, the update switch, the mesh
groups' two lists, the sections' leaves) except `func_800BF774` and, for the two callers,
`func_800BE7F8`, which are on main and run for real (`allow`). `cases` is 1500 for the file (the
combinations of a visible layer with a model, a second vertex set, the update switch and mesh
groups are reached by the random cases; the pointer fields are NULL in a quarter of them).

The adapter has one world, `MapWorld`, for all six functions of the specification; the handles
of the port are the pointer words of the block (the case's references), and the stubs log
them as they are. The port's vertex-effects record is empty and has no identity, so the adapter
logs the layer's pointer word for it. After a call the adapter writes every field it read back
into the block, so the comparison of the block's bytes shows any write other than the flip of a
layer's vertex set (and the loss of a layer's vertex effects, which the original never does).

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| T5 (`vertex_set`: "0 or 1") | the vertex-set byte is looked up with a test: a byte of 2 or more panics ("map layer: the vertex set index is beyond the record's two vertex sets") | the original indexes the record's words by the byte without a test (`vertex_sets[vertex_idx]`, in the settings, the effects and the flip) | the assembly of `func_800BE7F8` (`lbu 41(s0)`, `sll 2`, `addu s0`, `lw 16(t4)`); the set-up stores 0 and the flip is `^ 1`; unit test and a `deviations.md` row, glitch candidate |
| F3's signature (`draw_map_layer(world, list, layer)`) | as planned | – | – |
| D-4b-7 (the coordinator's list of six methods) | four methods added (`set_zone_state`, `set_env_colour`, `set_texture_block`, `select_geometry_table`); `set_mesh_group_vertices` and `set_mesh_group_other_vertices` were already on main (step `rest_mesh_fx_a`, D-4b-5) and are used as they are | the two are declared with the same signatures the plan's stand-ins give | `world.rs` lines of `ModelRenderWorld` |

### C lookups

`func_800BE7F8` (kind: unverifiable, the plan's rule for rendering calls; the assembly of
`B/oracle_build/us`, as the C is a decompiler's reading): the order of the calls, which pointer
words the call to `func_800DE448` is given (a0, a1 and a3 are 0, a2 is 1.0f, the model on the
stack: the position, the rotation, the scale, the offset, the model), that the vertex-set byte
is read again after the draw for the effects and the flip, that `func_800EA340` is asked only
when the second vertex set is present, that the byte flip is stored whether or not the layer
has mesh groups, and that the layer's mesh groups are read twice. The plan said all of it; the
one thing it did not say is that an index of 2 or more reads on into the record (the deviation
above). `func_800BE9E4`, `func_800BEA24`: the assembly confirms the byte +0x77 test after the
layer's draw and the leaves' arguments (the block's address and the caller's own first
argument).

### Findings

- **[E]** the sections' leaves `_gcmapsects_entrypoint_18` and `_19` take the block's address and
  the caller's first argument; the port's up-calls take the display list (`draw_opaque_sections`,
  `draw_translucent_sections`): the adapter logs the block's reference and the case's `context`
  input (NULL in the generated cases).
- **[A]** the effects' pointer is logged from the block (the port's `VertexEffects` is empty);
  that the port passes the right layer's effects to the up-call is seen only through the
  presence test (`Some` only for a non-NULL word) and the write-back of the block.
- **[A]** `func_800DE448`'s return value is not used by the original; the stub answers 0 or 1 per
  case and the port ignores it.
- `func_800BE9E4` and `func_800BEA24` have an `int` return type in the C and return nothing
  (the port returns `()`; the specification compares no return value).

### Glitch candidates and narrowed domains

One glitch candidate: the vertex-set byte of a layer beyond 1 (panic "map layer: the vertex set
index is beyond the record's two vertex sets"; row in `integration/deviations.md`; no state of
the game reaches it: the set-up stores 0 and the flip is `^ 1`). The specification keeps the
byte in 0 to 1 and `layer` in 0 to 1 (Q-4b1-6).

### Changes to code on main, declarations missing, deferred entries

Changes to code on main, as D-4b-7 allows for this unit:

- `crates/bt-game-core/src/actors/framework/world.rs`: `ModelRenderWorld` got four required
  methods (`set_zone_state`, `set_env_colour`, `set_texture_block`, `select_geometry_table`, each
  with a doc naming the original callee), and `draw_model` takes `position: Option<&Vec3>,
  rotation: Option<&Vec3>` (Q-4b1-19, option (a)).
- `actors/framework/test_stubs.rs`: the four methods in `unreached_model_render_world!`, and the
  new `draw_model` signature.
- the call sites of `draw_model`: `actors/framework/model_draw.rs` (`draw_with_hook`'s
  draw) and `actors/framework/shadow.rs` (two draws) pass `Some(..)`.
- the runner's adapters (crate `port_tests` only): a new macro `unreached_draw_settings_methods!`
  (in `framework_resource_stubs.rs`) for the four methods, used by every world that implements
  `ModelRenderWorld` (also inside the macros `unreached_model_render_world!`,
  `draw_model_render_rest!` and the sound/shadow stubs); the signature of `draw_model` in every
  world; the K1-c2 world's `draw_model` takes the options with an `expect` (its callers pass
  `Some`); a macro `k0d_manager_world_stubs_but_update_enabled!` (in `framework_stubs.rs`: the
  K0-D macro without `update_enabled`) for the new world of `world_scene_map`.

Declarations missing: none. Deferred entries closed: the entry of `func_800BE7F8`,
`func_800BE9E4`, `func_800BEA24` (`remove` in `integration/deferred.toml`).

### Mutation check

Two jobs. The first (w5-0001, 86 mutants of `scripts/mutants.toml` over `draw_map_layer`,
`set_up_layer_draw`, `flip_layer_vertices`, `layer_vertices`, `draw_opaque_map` and
`draw_translucent_map`): 84 caught by the oracle, 2 `build-error` (two of my mutants did not
compile: the `old` text started inside an expression), 0 survivors, 0 `caught-unit`, 0
`not-applied`. The two mutants were rewritten and run again as the second job
(`--only f3-second-set-ignored,f3-enabled-short-circuit`) on the final tree; the result of that
job and its ticket are in the final answer (the report is part of the hashed tree, so it cannot
name its own last ticket).

What the mutants cover: every comparison (`visible == 0`, the model test, `slot != 0`, the
layer tests, the second set, the update switch against 1, positive and a byte), every constant
(the two render-mode literals, the alpha, the draw distance, the geometry table, the scale), each
up-call dropped, passed `None`, passed another layer's value or put in another order, the flip
(`^ 1` as no change, `|= 1`, `= 0`, only with mesh groups, after the second call, the other
layer), the vertex effects (dropped, lost, no section, no vertices, the wrong layer, after the
flip) and the two callers (the layer, the sections' test, the sections' draw, the order). Nothing
survived, so there is no equivalent or unreachable mutant to explain. The one thing the oracle
cannot tell is the identity of a layer's vertex-effects record (the port's record is empty): a
mutant that gives the up-call another layer's record is caught only through the presence test and
the write-back, and passes the layer's own pointer word as the log (see Findings, \[A\]).

### Runs

Oracle runs: 3 (the first with the draw's three entries, green; the second after the adapter
wrote every field back into the block, green; the last after the final edit). Build rounds of the
runner: the 16 worlds that implement `ModelRenderWorld` needed two rounds of compiler errors (the
K1-c2 world's `position.x` and the mesh-effects world's four methods). Mutation jobs: 2. Gate
(`gate_full.sh 5 --no-stamp`): run after the last edit (see the final answer).
