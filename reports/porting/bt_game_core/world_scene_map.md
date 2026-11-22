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
