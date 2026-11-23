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

## Step rest_scene_map_a (wave 4b): the plan's rest, part a

The 19 functions of `g1/scene_map.md` that the brief names, all in `world/scene/map_layers.rs`
(F7 to F20, F22 to F24, F32, F34 with the helpers it needs). Oracle test `world_scene_map`:
green; the verification kind `snapshot` is confirmed (the functions read the block, call stubs,
and write at most one field of it).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800BEA88` | `MapModel::layer_mesh_groups` | 1502 | 0 | 0 |
| `func_800BEB28` | `MapModel::layer_model` | 1502 | 0 | 0 |
| `func_800BEC28` | `MapModel::layer_zone_section` | 1502 | 0 | 0 |
| `func_800BEB64` | `MapModel::layer_vertices` | 1502 | 0 | 0 |
| `func_800BEB98` | `MapModel::layer_vertex_set_count` | 1502 | 0 | 0 |
| `func_800BEC10` | `MapModel::points` | 1500 | 0 | 0 |
| `func_800BEC1C` | `MapModel::zones` | 1500 | 0 | 0 |
| `func_800BECCC` | `MapModel::floor_level` | 1500 | 0 | 0 |
| `func_800BECE0` | `MapModel::opaque_bounds` | 1500 | 0 | 0 |
| `func_800BED18` | `MapModel::play_bounds` | 1500 | 0 | 0 |
| `func_800BEC4C` | `MapModel::grid_bounds` | 1500 + 1500 (the sums at the edge) (+ 200 stopping, apart) | 0 | 0 |
| `func_800BF48C` | `MapModel::set_tint` | 2229 | 0 | 0 |
| `func_800BF4A4` | `MapModel::set_layer_collision_enabled` | 1514 | 0 | 0 |
| `func_800BEAF4` | `refresh_map_sections` | 1500 | 0 | 0 |
| `func_800BF710` | `update_map_sections` | 1500 | 0 | 0 |
| `func_800BF420` | `free_map_model` | 1500 | 0 | 0 |
| `func_800BF8BC` | `load_map_model` | 1504 | 0 | 0 |
| `func_800BEAAC` (two entries) | `section_value_at` | 1500 + 1500 | 0 | 0 |
| `func_800BEBD4` (two entries) | `layer_light_section` | 602 + 602 | 0 | 0 |

### How the specifications are built

`scene_map.toml` (extended): the layout `MapBlock` got the fields the new functions read, per
layer the collision list (+0x00 / +0x2C), the zone section (+0x20 / +0x4C) and the collision flag
(+0x2A / +0x56), then the margins (`i8[3]` at +0x5E and +0x61: -128, -1, 0, 127) and the two
boxes (`i32[3]` at +0x180, +0x18C, +0x198, +0x1A4, with 0, 1, -1, 99, 100, -100, -101, 16777217
and the 32-bit extremes as specials, so that the sums of the margins wrap and the float
conversion rounds). The getters take the layer (0 or 1, Q-4b1-6) and return the pointer word (a
reference to an object of the case, or NULL) or a number; the leaves' wrappers log the block's
address (and the map, 16 bits, `load_map_model`). `func_800BEC4C` runs `func_800BECE0`,
`func_800EE830` and bt_core's `func_800E37E8` for real (`allow`); its divisor is 1 to 2000 with
the cube sizes as specials.

`func_800BEAAC` takes the point and the caller's float as objects of the case (`Point*`, `Level*`)
so that the leaf's arguments are logged as references. The stub `_gcmapsects_entrypoint_6` writes
the float whatever it answers, the real leaf only on an answer of 1: the first entry answers 1,
and the adapter puts the float back after the stub (the stub stands for the leaf's own write), so
that the port's write of the level is what the comparison sees; the second entry answers 0 with a
float that holds the stub's own value (5.0), so that a port that wrote something on `None` shows.

`scene_map_light.toml`: `func_800BEBD4` alone, because its block's model words are not `nullable`
(the original reads the model's header at +0x38 through them; with NULL it reads address 0x38
and the port panics, see Glitch candidates). Two entries: the stub `func_800B27A0` answers a
random word, or 0.

`scene_map_wrap.toml`: `func_800BEC4C` with the opaque box's corners at the edge of the 32-bit
range (the low corner within 127 of -2^31, the high one within 127 of 2^31 - 1, divisor 1 or 2),
so that the sums with the margins wrap in about a quarter of the cases. The first round of the
mutation check showed why it is needed: with corners drawn over the whole range, the mutant that
makes one of the six sums saturate survived (see Mutation check).

`scene_map_stop.toml`: `func_800BEC4C` with the divisor 0 (plan X1, O9). The harness cannot
compare the two ends of a stop (the original's is an exception, the port's a panic message), so
the oracle test (`a_divisor_of_zero_stops_both_sides_with_the_corners_stored`) runs the 200 cases
by hand and compares that both stop and that the block and the caller's two arrays agree. One
word differs by construction and is left out of the comparison: the low corner's x, where the
original has stored the quotient of its first division before the `break` (bt_core's
`divide_bounds_down` documents it), while the port holds the corner. Nothing can observe it once
the game has stopped.

The adapter (`port_tests/src/world_scene_map.rs`) got two helper modules' worth of work in one
submodule, `world_scene_map/traits.rs` (no registry entry: it exposes neither `SPEC` nor
`candidate`; it holds `ModelWorld` and `GeometryWorld` for the adapter's world, because the plan's
bounds `SceneState + ModelWorld` and `SceneState + GeometryWorld` need them and the macros of the
other adapters give `section_water_level_at` and `model_section` no hand free).

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F11 `layer_vertices` | The private helper `layer_vertices` of the draw (step k1_world_b) now calls the method `MapModel::layer_vertices`; the panic message is unchanged | The plan has the method (F11); the helper was its stand-in | the draw's entries stay green |
| F13 `layer_light_section` | A layer without a model panics ("map layer: the light section of a layer without a model") | `ModelWorld::model_section` takes a model, the original's `func_800B27A0` reads the model's header through NULL; the plan's C8 does not say | the C of `func_800B27A0` (a read at model + 0x38); glitch candidate below |
| H2 (the plan's flip helper) | The draw's own `flip_layer_vertices` (k1_world_b) is replaced by the sky's `flip_vertex_sets` (H5, `scene_draw`), as the coordinator's note and the plan's section 6 ask ("H2 is `scene_draw.md`'s shared helper") | One helper for the map layer and the sky layer; same behaviour (both ask `update_enabled` only with a second set, store `^ 1` whether or not there are mesh groups) | the three draw entries and the six mutants of the flip |

Other items of the plan: F8 `section_value_at`, F17 `grid_bounds` (X1), F22, F32, F34 and the
getters are as the plan declares them; F35 (`sections_enabled`) is not in this part, the private
helper `sections_byte` serves.

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800BEAAC` | [D] site (unverifiable by the plan) | the leaf `_gcmapsects_entrypoint_6` writes the float only on an answer of 1 (`gc/mapsects.c`), which the stub does not model: see "How the specifications are built"; the result is compared against the original (the oracle runs the original), so the [D] reading (the callee's result is returned as it is) is verified |
| `func_800BEBD4` | [D] site | `func_800B27A0` is the model section at +0x38 (`Section::VertexNormals`), 0 for none; the original's `int` without a `return` returns that word: the oracle compares it (two entries) |
| `func_800BEC4C`, `func_800BECE0` | plan unclear | the margins are signed bytes at +0x5E (low, three) and +0x61 (high, three), added as 32-bit sums to the divided corners; `func_800BECE0` ignores the third argument `func_800BEC4C` passes; the copies go through `func_800EE830` (a plain copy of three words) |

### Findings

- **[D]** `func_800BEA88`'s comment calls the word "collision data"; it is the layer's mesh groups
  (+0x04; `integration/decomp_notes.md`).
- **[E]** the leaves' wrappers (`func_800BEAF4`, `func_800BF710`, `func_800BF420`,
  `func_800BF8BC`) pass the block's address to the leaf; the port's up-calls take none (the leaf
  reads the block through `SceneState`), the adapter logs the address the original passes.
- **[A]** the `Point`/`Level` objects of `func_800BEAAC` stand for the caller's vector and float;
  that the port asks `section_water_level_at` about the point it was given is seen through the
  logged point (the leaf's argument), not through the float.
- **[A]** `layer_vertices` for a vertex-set byte beyond 1 is not compared (unit-tested).
- `func_800BEC4C` for the divisor 0 and `i32::MIN / -1` stops in the original (`break`); the
  specification keeps the divisor positive and the stopping divisor 0 is compared apart.

### Glitch candidates and narrowed domains

- `layer_vertices` (`func_800BEB64`): a vertex-set byte beyond 1: panic "map layer: the vertex
  set index is beyond the record's two vertex sets" (the same panic as the draw's; row in
  `integration/deviations.md`; unit test `a_vertex_set_index_beyond_the_two_sets_panics`).
- `layer_light_section` (`func_800BEBD4`): a layer without a model: panic "map layer: the light
  section of a layer without a model" (row in `integration/deviations.md`; unit test
  `the_light_section_of_a_layer_without_a_model_panics`). The caller (the lighting's frame) asks
  only for a layer that has point lights.
- `load_map_model` (`func_800BF8BC`): the map is a `MapId` (16 bits); the specification's range is
  0 to 65535 (the manager's type; the callers pass real map ids).
- `grid_bounds` (`func_800BEC4C`): a divisor of 0 stops (the original's `break`); the callers pass
  the cube size.
- Layer arguments are 0 and 1 (Q-4b1-6), as everywhere in this plan.

### Changes to code on main, declarations missing, deferred entries

Changes to code on main: `world/scene/map_layers.rs` (extended: the draw's `flip_layer_vertices`
replaced by the sky's `flip_vertex_sets`, and the draw's private `layer_vertices` delegates to
`MapModel::layer_vertices`; nothing else of the earlier steps was changed). Declarations missing:
none (no service method was added: `SceneWorld::refresh_sections`, `update_sections`,
`free_map_model_data`, `load_map_textures`, `GeometryWorld::section_water_level_at` and
`ModelWorld::model_section` are on main). Deferred entries closed: none (none named these
functions).

The sky's `set_sky_part` (`scene_draw`) is not touched: `PartSelectors::set` (F29) is not in this
part.

### Mutation check

`scripts/mutants.toml` (generated by `scripts/gen_mutants.py`): 120 mutants over the 19 functions
and, for the three entries of the draw, the flip that now goes through the sky's
`flip_vertex_sets` (six mutants). Every comparison (the sections' byte tested for 0 in the five
wrappers, the collision list and the second vertex set tested for presence), every constant (the
margins' indices and signs, the three tint bytes' order, clamps and masks, the layers' indices),
every write (the level, the tint, the collision flag), the call of each leaf (dropped, another
leaf, another argument), the six margin sums (index, sign, saturating instead of wrapping,
unsigned margin, skipped, the other corner's margin) and the section the light function asks for.

First job (w9-0001, 120 mutants): 109 caught by the oracle, 0 `caught-unit`, 10 `build-error`
("build over 600 s": the tool's build limit, reached while the slots waited for memory, 17.2 GB of
the 20 GB in use; not compile errors, the mutants were applied), 1 survivor:

- `grid-high-z-saturate` (`high.z` sum saturating instead of wrapping): **a gap in the spec**. The
  sum differs only for a high corner within 127 of 2^31 - 1 and a positive margin; the corners of
  `scene_map.toml` are drawn over the whole range, where that is rare. Closed with
  `scene_map_wrap.toml` (corners at the edge). The other five saturating mutants had been caught
  by luck of the draw, they are in the second job too.

Second job: `--only` the ten `build-error` mutants, the survivor and the five other saturating
mutants (16 mutants), on the final tree; its ticket and counts are in the final answer (the
report is part of the hashed tree, so it cannot name its own last ticket). The expected verdict
of `vertices-no-panic` is `caught-unit` (the panic beyond the two sets is outside the spec's
0 and 1 and unit-tested): the tool's `caught-unit` lists it as "a gap in the spec"; it is the
glitch candidate of the draw, not a gap.

### Runs

Oracle runs until green: 3 (the first with a missing `allow` of `func_800EE830` in the two copy
functions; the second with the stopping divisor's test, which first compared the low corner's x
too, see above; the third green). Mutation jobs: 2. Gate (`gate_full.sh 9 --no-stamp`): run
after the last edit (see the final answer).

## Step rest_scene_map_b (wave 4b): the plan's rest, part b

The 18 functions of `g1/scene_map.md` that the brief names (F25 to F29, F31, F33, F35 to F42; one
of them, `func_800BF58C`, is dropped): the layer switches, the leaves' set-up and check, the part
selectors' setter, the sections' byte, the lighting's frame, the light state, and the map tint's
fade. With this part every function of the plan is on main. Oracle test `world_scene_map`:
green; the verification kind `snapshot` is confirmed (the functions read the block, call stubs,
and write at most a few fields of it).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800BF4DC` | `set_layer_visible` | 1522 | 0 | 0 |
| `func_800BF544` | `set_layer_mesh_effects_enabled_except` | 1572 | 0 | 0 |
| `func_800BF99C` | `set_layer_effect_enabled` | 1584 | 0 | 0 |
| `func_800BF68C` | `finish_map_model_load` | 1500 | 0 | 0 |
| `func_800BF6B8` (three entries: leaf answers any word, 0, -1) | `section_check` | 1500 x 3 | 0 | 0 |
| `func_800BF704` | `Scene::map_model` | 1500 | 0 | 0 |
| `func_800BF744` | `PartSelectors::set` | 1520 | 0 | 0 |
| `func_800BF8B0` | `MapModel::sections_enabled` | 1500 | 0 | 0 |
| `func_800BFAA4` (runs `func_800BF704`) | `MapModel::sections_enabled` | 1500 | 0 | 0 |
| `func_800BF8E4` (three entries: record test random, 0, 1) | `map_light_state` | 1500 x 3 | 0 | 0 |
| `func_800BF7E0` (two entries: light section random, none) | `update_map_lighting` | 1500 x 2 | 0 | 0 |
| `func_800C5770` | `Scene::free_tint` | 1500 | 0 | 0 |
| `func_800C5778` | `MapTintFade::reset` | 1500 | 0 | 0 |
| `func_800C57C0` | `Scene::apply_tint` | 1500 | 0 | 0 |
| `func_800C5968` | `Scene::set_tint` | 10248 | 0 | 0 |
| `func_800C59F0` | `Scene::set_tint` (duration 0) | 2229 | 0 | 0 |
| `func_800C57F0` | `update_map_tint` | 1500 | 0 | 0 |
| `func_800BF58C` | dropped (D-20) | - | - | - |

`func_800BF58C` is the defragmentation of the block's pointers (the point buffer, the zone set,
the mesh groups, the vertex effects, the point-light grids and the sections' records); the port's
handles are not moved. `func_800BFAA4` and `func_800BF8B0` are one port, `MapModel::sections_enabled`
(the part a helper `sections_byte` became it); `func_800C59F0` and `func_800C5968` are one port,
`Scene::set_tint` (the first with a duration of 0).

### How the specifications are built

Three new files, none of the earlier ones touched.

`scene_map_b.toml`: a block `D_801285B0` (`MapBlockB`) with the fields these functions read: per
layer the mesh groups, the point lights, the vertex-effect section, the vertex effects and the
visible byte (specials 0, 1, 2, 255); the sections' byte; the light state (+0x84, a signed byte
over its whole range, specials -1, 0, 1, 2, -2, 127, -128); the part selectors. Every pointer
field is NULL in a quarter of the cases and otherwise a reference to an object of the case, which
is what the port's handles are. The layer is an input, 0 or 1 (Q-4b1-6). `func_800BF4DC`'s value
takes 0, 1, 2, 255, 256, 257, -1, -255, -256 and the 32-bit extremes against the stored 0, 1, 2,
255: the comparison is on the `int`. `func_800BF6B8` has three entries (the leaf answers a random
word, 0, -1); `func_800BF8E4` three (the record test answers `random_bool`, 0, 1: a single
`random_bool` entry cannot tell layer 0's call from layer 1's, the two fixed entries can).
`func_800BFAA4` runs `func_800BF704` for real (`allow`). `PartSelectors::set` takes part 1 to 59
(specials 1, 2, 58, 59) and any value, against a highest part of 0 to 59 in the block.

`scene_map_lighting.toml`: `func_800BF7E0` alone, because its layers' models are not `nullable`
(the light section of a layer without a model is the glitch candidate of part a: the port
panics). The three getters of part a run for real (`allow`); `func_800B27A0` answers a random
word or 0; `_rtlight_entrypoint_2` and `_vpmodule_entrypoint_2` are stubs. The vertex-set byte is
0 or 1.

`scene_map_tint.toml`: two blocks, the fade `D_8012AA20` (`FadeBlock`, 0x12 bytes) and the map's
block (only its tint, +0x85 to +0x87), and the scalar `D_8012C760` (the frame's time, 0 to 0.05
with the usual specials). `func_800BF48C` (part a) runs for real behind `func_800C57C0`, and
`func_800D8FF8`, `func_800F0E00` and `func_800F10B4` run for real behind `func_800C57F0`. The
fade's time left (0 to 5) carries the frame's time and its two neighbours as specials (1/60 and
one step either side, 0.01, 0.05), so that "the time left reaches 0 exactly" and "just above and
just below" are cases; the fade's duration is 0 to 5 (0 included); the colours are bytes with 0,
1, 254, 255; the active byte is 0 or 1 (O1: every writer stores 0 or 1). `func_800C5968`'s own
input, the duration it is given, is any float from -5 to 5 with the specials 0, 0.01, 1, 5, -0.01
and -1 (the range was 0 to 5 in the first mutation job, see below).

The adapter (`port_tests/src/world_scene_map.rs`, the world `MapWorld`) got the up-calls of the
new functions as stubs: `_idworldmake_entrypoint_5` (given the second argument too), `_6`, `_7`,
`_vpmodule_entrypoint_2` and `_4`, `_gcmapDll_entrypoint_1`, `_gcmapsects_entrypoint_24`,
`_dbvpl_entrypoint_0`, `_rtlight_entrypoint_2`; `traits.rs` got the world's `EngineWorld` (only the
frame time is reached) and `LightingWorld`. The port's vertex effects are an empty record without
an identity: `func_800BF99C` logs the layer's pointer word, `func_800BF7E0` takes the next layer's
word in layer order (the layers that have effects only), so that the order and the count of the
calls are compared and which layer's section goes with them is the call's second argument (\[A\],
see Findings). The adapter writes every field of the block back after the call (as before), and
the fade after the tint's functions. One entry of the specification is named by an original with a
suffix (`... (answer 0)`); the adapter strips it. `func_800C59F0` has no duration input, the arm of
`Scene::set_tint` takes 0 then.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| C26, F36 (`manager.md`'s `ModelWorld::vertex_effect_record_exists(section: ModelSectionRef, id)`) | the section is `Option<ModelSectionRef>` | the original passes the layer's section word as it is, also NULL (a layer with effects but no section); a `ModelSectionRef` would need a panic for a state the original runs through, and the generated blocks have independent pointer fields | `func_800BF8E4` reads `words[6]` without a test; the oracle's blocks have effects with and without a section |
| C32, §9 ("`duration` never 0 while `active` ... would divide by zero in the mix") | the specification admits a duration of 0 with a running fade | `remap_clamped` (`func_800F10B4`) returns the target for an input range of zero width (`in_max == in_min`); there is no division, so no stop and no panic | 1500 cases of `func_800C57F0` with the duration's special 0 and `active` 1, 0 mismatches |
| F41 bound `W: SceneState + EngineWorldAdditions` | `W: SceneState + EngineWorld`; the frame's time is `EngineWorld::frame_time().delta()` | `EngineWorldAdditions` is the plan's stand-in; `frame_time` is on main | `actors/framework/world.rs` |
| F35 | `MapModel::sections_enabled` replaces part a's private `sections_byte` | part a said its later part takes the helper over under its name | the call sites in `map_layers.rs` |
| F29 | `PartSelectors::set` panics with "part selectors: the part is one of the 59 the block has room for" | the plan says "panics for a part outside 1 to 59"; the message is mine | unit tests |

### D-4b-5: methods added

Not on main and needed by C24 and C26 (grepped on main first, also for the callees' ports: the
originals' ports in `bt_render::lighting::map_point_lights` are lower-crate functions without a
service method):

- `ModelWorld::vertex_effect_record_exists(&mut self, section: Option<ModelSectionRef>, id: i32) -> bool`
  (`_dbvpl_entrypoint_0`; `g1/manager.md`'s declaration, with the `Option` above);
- `LightingWorld::update_map_point_lights(&mut self, grid: PointLightGridRef, vertices:
  Option<VertexBufferRef>, section: Option<ModelSectionRef>, frames: i32)`
  (`_rtlight_entrypoint_2`; `g1/manager.md`'s declaration).

Both are in `actors/framework/world.rs`, with a doc naming the callee and the plan. No macro of
`test_stubs.rs` or of the runner covers either trait (their other methods are written out in each
world), so the stubs are explicit bodies in each implementing world: 33 worlds of `ModelWorld`
(4 in the main crate's unit tests, 29 in `port_tests`) and 3 of `LightingWorld` (the fade's, the
manager's and the map's, all in `port_tests`), each `unreachable!` but the map's own world, which
logs the stub (and, in the manager's and the fade's worlds, the call is not reached).

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800BF4DC`, `func_800BF544`, `func_800BF99C`, `func_800BF68C`, `func_800BF6B8`, `func_800BF744`, `func_800BF7E0`, `func_800BF8E4`, `func_800C5778`, `func_800C57F0`, `func_800C5968` | confirm (read once, before writing: the callee argument types and the order of the up-calls for the stubs) | nothing the plan did not say. `func_800BF544`'s and `func_800BF99C`'s arguments are `s32` in the C where the port takes `u32` for the mask (`func_800BF544`): the bits are the same, the specification keeps the `u32` stub argument. The oracle, not the C, showed the plan wrong on C32's division (see Deviations) |

### Findings

- **[D]** `func_800BF4DC`: the K&R call hands its second argument to `_idworldmake_entrypoint_5` in the register (`integration/decomp_notes.md`); the oracle's stub logs both registers and matches.
- **[D]** `func_800BF8B0`, `func_800BFAA4`, `func_800BF704`, `func_800BF8E4`, `func_800C59F0`, `func_800C5770` (`integration/decomp_notes.md`).
- **[E]** the leaves' wrappers (`func_800BF68C`, `func_800BF6B8`) pass the block's address to the leaf; the port's up-calls take none, the adapter logs the address the original passes.
- **[A]** the vertex effects have no identity in the port (the record is empty): that the port hands the right layer's effects on is seen through the presence test, the section passed with them, the order and count of the calls (`func_800BF7E0`), and the write-back (a lost record shows).
- **[A]** `func_800BF704`: the oracle checks that the original returns the block's address and that the port's accessor is the scene's `map` field (the adapter asserts it); a port that returned another `MapModel` cannot be built from the accessor's type, so no mutant is made.
- **[A]** `func_800BFAA4` and `func_800BF8B0` return the byte; the port keeps it as `records.len() as u8`, which wraps at 256 records (not reachable: the sections are a few dozen).
- `func_800BF7E0` panics for a layer with point lights and no model, and for a vertex-set byte beyond 1 (the two glitch candidates of part a, rows already in `DEVIATIONS.md`).
- Part a's note on `PartSelectors` is closed: `set_sky_part` (`func_800BFCD0`, `scene_draw`) now calls `PartSelectors::set` (F29) behind its own domain check, doc alias and panic message ("sky part selectors: the part is one of the 59 the block has room for"); its oracle entry in `scene_draw_sky.toml` stays green (in the whole-suite gate).

### Glitch candidates and narrowed domains

- `PartSelectors::set` (`func_800BF744`): a part outside 1 to 59 panics, "part selectors: the part is one of the 59 the block has room for" (row in `integration/deviations.md`; unit tests `part_zero_has_no_selector`, `part_sixty_has_no_selector`).
- Layer arguments are 0 and 1 (Q-4b1-6), as everywhere in this plan.
- No other new glitch candidate: the vertex-set byte and the missing-model panics are part a's (rows exist).

### Changes to code on main, declarations missing, deferred entries

Changes to code on main: `actors/framework/world.rs` (the two methods above); the unit-test worlds of the main crate that implement `ModelWorld` (`subsystems/camera/clip_planes.rs`, `actors/framework/{population,markers,manager}.rs`: an `unreachable!` body each); `world/scene/sky_layers.rs` (`set_sky_part` calls F29); the runner's adapters of 28 other units (`port_tests` only: the same `unreachable!` body in each of their `ModelWorld` worlds and in the two other `LightingWorld` worlds). Declarations missing: none. Deferred entries closed: none (no entry names these functions).

### Mutation check

`scripts/mutants.toml` (generated by `scripts/gen_mutants.py`): 141 mutants over the 17 ported
originals and `set_sky_part`'s call: every comparison and boundary (the int against the byte in
`func_800BF4DC`, `== -1` of the light state against `== 0`, `< 0` and always, the end of the fade
`<=`, `!=`, early, the duration test `> 0`), every constant (the light state -1, 0 and 1, the
states 1 and 2, the record id, the white of the reset byte by byte, the tint's byte clamps), every
write (the visible byte, the light state, the highest part, the colour, the fade's times, the
tint), every up-call (dropped, with `None`, with another layer's value, swapped arguments, in
another order), the layers' loops (reversed, only one layer, one loop for lights and effects) and
the fade's mix (start and target swapped, the range swapped, unclamped, rounded, a part left out).

First job (w9-0001, 141 mutants): 123 caught by the oracle, 10 `build-error`, 5 `survived`, 3
`caught-unit`, 0 `not-applied`. The ten `build-error` are all "build over 600 s": the tool's
build limit, reached while the slots waited for memory (17.3 GB of the 20 GB in use, the layers'
deletion behind); the mutants were applied and are not compile errors (`vis-byte-compare`,
`vis-equal`, `vis-greater`, `vis-always`, `vis-byte-argument`, `vis-store-bool`, `vis-store-layer`,
`exc-swap`, `chk-sections-inverted`, `chk-no-sections-result`). They ran again in the second job.

What did not fall to the oracle in the first job:

| Mutant | Verdict | Judgement |
|---|---|---|
| `set-duration-positive` (`duration > 0.0` for `!= 0.0` in `Scene::set_tint`) | survived | **a gap in the spec**: the duration's range was 0 to 5, so a negative duration (a fade the original starts, its time left clamped to 0 at the next frame) never came. Closed: the input of `func_800C5968` is -5 to 5 with -0.01 and -1 as specials (`scene_map_tint.toml`); the mutant is in the second job |
| `vis-store-only-on-change` (the visible byte stored only when the int differs from it) | survived | equivalent: for an equal int the store writes the byte it holds |
| `set-highest-ge` (`part >= highest` for `>`) | survived | equivalent: for an equal part the store writes the same value into the highest part |
| `lit-swap-order` (the light section asked before the layer's vertices) | survived | equivalent: the vertices' getter has no stub call and no effect; the only visible calls are the light section's stub and the lights' update, whose order the other mutants test |
| `upd-end-le` (`time_left <= 0.0` for `== 0.0`) | survived | equivalent: the time left is clamped to 0 or more just before (the fade's floats are finite in the specification) |
| `set-assert-zero`, `set-assert-sixty` (the domain of `PartSelectors::set` widened to part 0 and 60) | caught-unit | not a gap: the narrowed domain (Q-4b1-6) is outside the oracle by design (the original writes the count itself or past the block); unit tests `part_zero_has_no_selector` and `part_sixty_has_no_selector` see it |
| `sec-saturate` (`records.len().min(255)` for `as u8`) | caught-unit | unreachable: the specification's byte is 0 to 255 (a count of 256 or more records is not a state of the game); unit test `the_sections_byte_is_the_number_of_records` |

Second job (w9-0002, the ten `build-error` mutants, the five survivors and the three
`caught-unit` ones, 18 with `--only`): 11 caught (all ten former `build-error` and
`set-duration-positive`, with 4379 mismatches after the spec fix), 4 `expected-equivalent` (the
four equivalent survivors above, now with `expect = "equivalent"` and a reason), 3 `caught-unit`
(judged above). Because this report was corrected after that job, a third job runs the same 18
mutants on the final tree; its ticket and counts are in the final answer (the report is part of
the hashed tree, so it cannot name its own last ticket).

### Runs

Oracle runs until green: 3 (the first with the adapter's arm for `func_800C59F0` taken by the
`Scene::set_tint` arm and its missing fourth input, the other 21 new entries green at once; the
second green; the third after the duration's range was widened, green). Port-repository gate and
runner gate (fmt, clippy) after the code edits: green; one clippy round (`collapsible_if` in
`set_layer_visible`, written as a let chain). Whole-suite gate (`gate_full.sh 9 --no-stamp`): one run
before the mutation job (green, 366 s) and one after the last edit (see the final answer).
Mutation jobs: 3.
