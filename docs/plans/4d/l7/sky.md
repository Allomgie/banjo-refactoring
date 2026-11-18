# Plan: `bt_game_core::world::scene::sky` (from `gc/skyDll.c`; decomp `dd255b2`)

Group-wide questions and the progress note: `lifecycle.md`. This unit:
Q-4dL7-37 to Q-4dL7-39, G-L7-14, G-L7-15.

## 1. Summary

A table (ROM content) gives each map with a sky up to two sky layers:
a model, a scale, a turn rate and whether the layer gets a second vertex
set. Loading the sky takes the current map's row and, per layer with a
model, loads the model, its textures (unless loaded), holds and pins it,
creates its mesh groups with mesh effects, a point buffer, and its
second vertex set where the row asks; it sets all of the sky's part
selectors and works out the far distance from the layers' vertex
bounds. The free undoes it by the current map's row; a third step loads
the layers' textures of a given map; the lens flare asks whether the map
has a sky (always yes). Shape: R-leaf of `world::scene`; the sky's
state is 4b-1's `Sky` (`Scene::sky`, T4 of 4b-1's `scene_draw.md`); the
table is the leaf's state `SkyTable`, a field of `Scene` (demand on
4b-1, Q-4dL7-7); free functions generic over the world, reached through
`SceneWorld`'s leaf methods (4b-1's names).

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_gcskyDll` (C2 to C5) | r the rows until map 0 | – | none | the row; the terminator row, never null | none | any map | `D_80800510_gcskyDll` (rom) | – |
| C2 | `gcskyDll_entrypoint_0` (`free_sky_layers`, 4b-1's `free_sky`) | per layer, in this order: points removed, cleared; mesh groups freed, cleared; textures freed, cleared; vertex set 1 freed, cleared; vertex set 0 cleared; a model: held and pinned no more, its entry freed (by the **current map's** row's id), cleared | `current_map`; C1; `remove_model_points`, `free_mesh_groups`, `free_textures`, `free_vertex_list`; `adjust_holds_of(id, false)`, `adjust_pins_of(id, false)`, `free_entry(id)` | none | – | none | – | `D_80128770` (4b-1's `Sky`) | – |
| C3 | `_1` (`load_sky_layers`, 4b-1's `load_sky`) | per layer: w mesh groups, model, points, both vertex sets, `vertex_set` (cleared, in this order); with a model: model, textures (when none), mesh groups, points, vertex set 0, `scale`, `turn_rate`, vertex set 1 (the row's flag); then the 60 part selectors 1; `time` 0.0, then `far` | `current_map`; C1; the extent zeroed; per layer with a model: `cached_asset`, the texture section, `load_textures`; `adjust_holds_of_last(true)`, `adjust_pins_of_last(true)`; `has_mesh_group_section`, `new_mesh_groups(id, none)`, `create_mesh_effects(groups, 3)`; `new_model_points`; `model_vertices`; `vertex_bounds`; the flag: `mark_map_asset`, `copy_vertex_list`; then `set_sky_part(1, 1)`; `length(extent)` | the extent's length truncated to an `i32` (X1, before `far`'s store; `time` is stored before it) | – | none | – | as C2 | – |
| C4 | `_2` (`load_sky_layer_textures`, 4b-1's `load_sky_textures`) | per layer of `map`'s row with a model: w textures (the handle before is overwritten) | C1; `mark_map_asset`, `cached_asset`, the texture section, `load_textures` | none | – | none | the map being loaded | – | – |
| C5 | `_3` (`map_has_sky`; the lens flare) | – | `current_map`; C1 | none | 1, always (G-L7-14) | none | – | – | – |

**Exceptions.** None (O6, O7, O9).

**[D] forms.**

- C3: the vertex bounds are `i32`; the original takes their absolute
  values through floats (`mlAbsF`, int → float → int); the coordinates
  are model halfwords, so the round trip is exact: the port uses
  `i32::abs` (no stop point reachable). The extent is a float vector
  grown by each absolute bound (converted to float).
- C3's 60 part selectors are 4b-1's `Sky::part_selectors`; the original
  writes them as words +0x30..+0x11F.

**G rows.**

- **G-L7-14 (reproduced).** C5 compares C1's row address with null; C1
  never returns null, so every map "has a sky" (the mapping's open
  question). Reproduced: `true`; the lens flare's own map table decides
  (Q-4dL7-37, P1-23: no fix).
- **G-L7-15 (reproduced).** C2 releases the models by the current map's
  row, not by what C3 loaded; when the current map changed between C3
  and C2 the original releases other ids (and leaves the loaded ones
  held). Reproduced (Q-4dL7-38, P1-23: no fix).

## 3. State (ids T)

`SkyTable` (T1) is the leaf's state, ROM content, a field of `Scene`
(demand on 4b-1, Q-4dL7-7). The per-map sky is 4b-1's `Sky`.

## 4. Types (ids T)

```rust
pub struct SkyTable { pub rows: Vec<SkyRow> }      // D_80800510, terminator last
pub struct SkyRow { pub map: i16, pub layers: [SkyLayerRow; 2] }   // 0x24 bytes
pub struct SkyLayerRow {
    pub model: i16, pub scale: f32, pub turn_rate: f32,
    pub second_vertex_set: i32,   // O1: a word tested against 0
}
pub const FAR_MARGIN: i32 = 100;  // the code literal added to the extent
```

T1 to T3 [fixed]. The row's map stays an `i16` (the terminator is map 0,
not a `MapId`); C1 compares it with the map's value. Catalogue:
`SkyTable`, `SkyRow`, `SkyLayerRow`, `FAR_MARGIN`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_gcskyDll` | `SkyTable::row(&self, map: MapId) -> &SkyRow` | ported | C1 | fixed |
| F2 | `gcskyDll_entrypoint_0` | `free_sky_layers<W: SkyWorld>(world)`; `SceneWorld::free_sky_layers` (4b-1) | ported | C2 | fixed |
| F3 | `_1` | `load_sky_layers<W: SkyWorld>(world)`; `SceneWorld::load_sky_layers` (4b-1); helper `fn load_sky_layer<W>(world, layer: usize, row: &SkyLayerRow, extent: &mut Vec3)` (one layer's loads) | ported | C3 | fixed |
| F4 | `_2` | `load_sky_layer_textures<W: SkyWorld>(world, map: MapId)`; `SceneWorld::load_sky_layer_textures` (4b-1) | ported | C4 | fixed |
| F5 | `_3` | `map_has_sky<W: SceneState + ManagerWorld>(world) -> bool` | ported | C5 | fixed |

`SkyWorld` [preferred]: bound alias `SceneState + SceneWorld +
ManagerWorld + ModelWorld + ModelRenderWorld + MeshFxWorld` + the lower
crates' names (Q-4dL7-28). Every function once: 5 ported.

## 6. The cut

One unit (5 functions, 145 lines).

## 7. Idioms

- C1 returns `&SkyRow`; the table keeps its terminator row so C1's
  answer for an unknown map is the original's.
- C3's layer loop: the clears of a layer, then its loads (the original's
  order per layer); the helper keeps it. The extent is a local `Vec3`
  (zero) the helper grows.
- C3's far distance: `truncate_to_i32(length) + FAR_MARGIN` converted to
  `f32`, stored after `time` (the store order).
- C2's loop: per layer the five steps in the original's order; the model
  ids from the current map's row (G-L7-15).

## 8. Names (ids N)

N1 (4b-1's, kept): `free_sky_layers`, `load_sky_layers`,
`load_sky_layer_textures`. N2 (P): `SkyTable`, `SkyRow`, `SkyLayerRow`,
`row`, `map_has_sky`, `FAR_MARGIN`, the helper.

## 9. For the specification and the adapter

- `overlay = "gcskyDll"`; the table `[[rom]]`; `D_80128770` as 4b-1's
  adapter has it.
- Stubs: the asset cache, the textures, the mesh groups, the mesh
  effects, the model points, the vertex lists with bounds (a stub with
  out-parameters), `current_map` with sky maps, a map without a row, and
  a change of map between C3 and C2 (G-L7-15).
- C3's stop point: a stub length of 3e9 (X1).

## 10. Considered and rejected

- **`Option<&SkyRow>` from C1:** C1 never fails; the terminator row is
  what the free and the load read for an unknown map.
- **Releasing the loaded ids in C2:** a fix (G-L7-15); not taken
  (Q-4dL7-38, P1-23).

## 11. Open questions

- **Q-4dL7-37 (G-L7-14).** "Has a sky" is always true; reproduce
  (planned) or test the row's map (a fix, opt-in)?
  **Answered (2026-11-18, P1-23):** reproduce (G-L7-14); the fix is not taken.
- **Q-4dL7-38 (G-L7-15).** Reproduce the release by the current map's
  row (planned)? It matters only if the current map changes between the
  load and the free (4b-1's free order).
  **Answered (2026-11-18, P1-23):** reproduce (G-L7-15); the fix is not taken.
- **Q-4dL7-39 (C4's overwritten textures).** C4 overwrites the layers'
  texture handles without freeing them (the root frees them before, in
  4b-1's order, or the original leaks): ported as it is; the port's
  handle is `Copy`, so nothing is lost but the original's leak.
  **Answered (2026-11-18, P1-23):** reproduce, with a note in the module's doc (nothing observable); no fix.

## 12. Checks

- [x] Every function once (5); C3's field widths and the far distance
  against the asm.
- [x] O5: the layers from the row; the map from the caller (C4) or the
  current map.
- [x] Declarations compile (`src/sky.rs`).
- [ ] Not checked: the lower crates' names (Q-4dL7-28).
