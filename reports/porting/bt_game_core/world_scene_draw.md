# Findings report: `bt_game_core::world::scene`, the frame's draw (step `rest_scene_draw`, plan `g1/scene_draw.md`)

Files: `world/scene.rs` (F1 `draw_world`, H1, H2, `WorldDraw`), `world/scene/draw_lists.rs`
(F2 to F8), `culling.rs` (F9 to F11, H4), `prop_draw.rs` (F12, F13), `sky_layers.rs`
(F14 to F20, H5, `func_800BFCD0`, `func_800BFD00`). Specifications:
`verification/specs/bt_game_core/world/scene_draw.toml` (lists), `scene_draw_culling.toml`,
`scene_draw_props.toml`, `scene_draw_sky.toml`, `scene_draw_world.toml`. Adapter
`port_tests/src/world_scene_draw.rs` (+ `world_scene_draw/{world,traits,lists,culling,sky,frame,populate}.rs`),
oracle test `port_tests/tests/world_scene_draw.rs`.

## Functions

| Original | Rust | Cases | Traps / notes |
|---|---|---|---|
| `func_800E9F20` | `draw_world` | 3 entries x 600 (no model, map models, sky model) | the pass in the original's order, the scene's own functions run for real |
| `func_800EB3D0` | `add_to_draw_list` | 2 x 600 (small, wide positions) | ties, wrapped distances, vector growth through the served heap |
| `func_800EB51C` | `draw_layer` | 600 | marker and plain props, absent and empty lists |
| `func_800EB5E0` | `collect_cube_props` | 2 x 600 | masks, solid, model, enabled, start 0 |
| `func_800EB70C`, `EB750`, `EB800`, `EB854` | `Scene::{init,free,clear}_draw_lists`, `current_draw_layer` | 600 each | frees in order, vectors cleared, halfword sign |
| `func_800D2F20`, `D2F44` | `far_distance`, `cube_is_visible` | 600, 2 x 600 (scale 1, 0.25) | sizes 500 and 1000 at the range's band |
| `func_800D3104` | `collect_visible_cubes` | 3 x 600 (scale 1, 0.3, 1e9) | 3x3x3 grid, props in the cubes |
| `func_800BFAD0`, `BFB58` | `draw_model_prop`, `draw_sprite_prop` | 800, 4 x 800 | darkening 0, 15, 16, extremes; format flags with and without 0xB00 |
| `func_800BFCD0`, `BFD00` | `set_sky_part`, `apply_sky_part_selectors` | 1220, 1200 | |
| `func_800BFD6C` | `draw_sky` | 3 x 1200 | update switch random, -2, 256 |
| `func_800BFF28`, `BFF4C`, `C0064`, `BFF70`, `BFFA0`, `BFFB4` | `free_sky`, `load_sky`, `load_sky_textures`, `advance_sky`, `Sky::layer_mesh_groups`, `sky_point` | 1200 each | |
| `func_800EB7A8`, `BFFF4` | dropped (D-20) | | |

No mismatch is left; none was a fault of the port. Mismatches found on the way were adapter bugs
(vector end pointers one past the object, the grown vector's old block, a null stub argument).

## Deviations from the plan

* F2, F3, F4, F11 `PropsAccess`: the plan's stand-in is `ActorWorld` (props and markers are the framework's).
  Evidence: no `PropsAccess` on main.
* `func_800BFCD0` is `set_sky_part` over the sky's `PartSelectors` fields; `PartSelectors::set` (scene_map F29) is not on main.
  `func_800BFD00` is `apply_sky_part_selectors` over `apply_part_selectors`. If F29 lands with the alias `func_800BFCD0`, the duplicate goes.
* H6 `insert_draw_entry` takes the `DrawLayer` and checks it (panic with a message).
* `map_layers.rs`'s own flip helper (H2) is not replaced by H5 (another unit's file).

## Declarations added (D-4b-5)

`FrameworkWorld::draw_actor` (`func_800EC7D4`); `ScreenEffectWorld::{emit_fog, set_up_reflection, draw_reflection,
has_screen_flashes, draw_screen_flashes}`; `ParticleWorld::{draw_emitters_second_pass, draw_emitters_first_pass,
draw_weather}`; `PartyWorld::{draw_players, draw_players_last, draw_player_overlays}`;
`ModelRenderWorld::clear_part_selectors`. Stubs in `test_stubs.rs` (`k0d_screen_effect_world_stubs`,
`k0d_particle_world_stubs`, `unreached_model_render_world`), the runner's `framework_stubs.rs` and every test world
of the runner that implements these traits. `WorldDraw` is declared in `world/scene.rs`.

## C lookups

* `func_800DBEFC` (`sky_point`, plan unclear): the points are at +4 + 12 i of the buffer and the copy is `func_800EE7F8`; ran for real.
* `func_800E9F20` (unverifiable): `param_0` is the pane (`func_800A8EF0(gfx, param_0)`), `param_1` unused.
* `func_800E9E88`/`E9EB4` (disassembly): the prop range through the pool `D_80132DB4`.

## Glitch candidates and narrowed domains

`set_sky_part` (part outside 1 to 59), `draw_sky` (vertex-set word not 0 or 1), `add_to_draw_list` (layer 7 or more); each with a
unique panic message and a row in `deviations.md`.

## Assumptions \[A\]

The display list is not compared; the vector's growth is reported through the served heap from the port's `Vec`;
the map's vertex effects are NULL in the draw pass cases.

## Decisions to check

Raw end pointers of grown vector blocks (normalised by the adapter as the harness does); `WorldDraw` as a blanket trait.

## Mutation check

88 mutants over the five files and `scene.rs` (`scripts/mutants.toml`). First job: 80 caught, 1 caught-unit, 7 survived.
Closed by cases: the clamp boundaries (entry `scale 0.25`: 4 x scale equals a cube difference of 1), the forward
sign boundary (entry `forward zero`), the cube coordinates' origin (entry `origin 1`). Explained:

* `m6` (layer bound `<=` in `list_index`): a layer of 7 is outside the narrowed domain, unit-tested (`a_layer_beyond_the_seven_panics`).
* `m27` (`radius * radius <=` the offset's sum): equality of two rounded float sums, reached only by construction.
* `m62` (`part >= highest` in `set_sky_part`): equivalent, the assignment of the same value.
* `m76` (part lower bound 0): equivalent, part 0 still panics (index `usize::MAX`), outside the narrowed domain.

The ticket of the last job, its counts and the hash line are in the final answer (the report is part of the hashed tree).

## Open questions

None.
