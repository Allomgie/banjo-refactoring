# Plan: `bt_game_core::world::scene::map_model` (from `gc/mapDll.c`; decomp `dd255b2`)

Group-wide questions and the progress note: `lifecycle.md`. This unit:
Q-4dL7-21 to Q-4dL7-25.

## 1. Summary

The map's model: a table (ROM content) gives each map its opaque and
translucent model and two per-layer flags; another gives each map the
size of its cubes; a third gives sets of part-selector pairs. Setting
the model up loads both layer models, takes their collision, vertex and
zone sections, the zone set (for maps with the zone option), the model
points, the animated-texture slots, starts the map sections and computes
the layers' bounds (from the collision section, else code boxes for four
maps). A second step lights the layers (baked light, point lights or the
vertex effects; tinted vertices otherwise), creates their mesh groups and
mesh effects, and copies the second vertex set where the row asks. The
free undoes it; a third step loads the layers' textures. Shape: R-leaf of
`world::scene`; the per-map state is the root's `MapModel` (4b-1, with
the field renames of Q-4dL7-7); the three tables are the leaf's state
`MapModelTables` (ROM content), a field of `Scene`; free functions
generic over the world, reached through `SceneWorld`'s leaf methods that
4b-1 and the interface plan name.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_gcmapDll` (C8, C12) | r the rows until map 0 | – | none | the row; none: null | none | any map | `D_80800F10` (rom) | – |
| C2 | `gcmapDll_entrypoint_0` | as C1 | – | none | 0/1 | none | any map | – | no caller in the game |
| C3 | `func_8080045C_gcmapDll` (C4) | r the layer's collision section; w `low`, `high` | `bounds_as_i32` of the section; else `current_map` and the code boxes of `JRL_JOLLY_ROGERS_LAGOON`, `JRL_ATLANTIS`, `JRL_SEA_BOTTOM`, `CS_DUPLICATE_INTRO` | none | – | none | layers 0, 1 | – | – |
| C4 | `func_808005A8_gcmapDll` (C8, last but one) | w `opaque_bounds` (C3 for layer 0: left as it was for a map without section or box), `bounds` (a copy, then grown by layer 1's when the translucent model exists) | C3 twice; `copy_int` twice | none | – | none | – | `MapModel` +0x180..+0x1AF | – |
| C5 | `func_80800668_gcmapDll` (C7) | – | `PartSelectors::set(part, value)` per pair, in order | none | – | none | the pair sets of C7 | the pair tables (rom) | the first argument (not read) |
| C6 | `gcmapDll_entrypoint_1` (`finish_map_model_load`; `SceneWorld::set_up_map_layers`) | r both layers' model, vertex set, the row's second-vertex-set flags; w point lights, vertex-effect section (only when tested, see G-L7-7), vertex effects, mesh groups, the second vertex set | `ambient_colour`; per phase and layer (opaque first): `pane_count` (< 3), the light section, `prelight` and `prelight_colours`, `new_point_lights`; the vertex-effect section, `new_vertex_effects`; `tint_vertex_colors`; `pane_count`, the mesh-group section, `new_mesh_groups`, `create_mesh_effects(groups, 1)`; `copy_vertex_list`; `set_mesh_group_other_vertices` | none | – | none | – | `MapModel` | – |
| C7 | `_2` (C8) | – | `current_map`; for 25 maps one of seven pair sets (C5), map `CK_GUN_CHAMBER` by progress flag 0x360 | none | – | none | the current map | – | the argument (K&R, not read) |
| C8 | `_3` (`register_map_collision`, 4b-1; `SceneWorld::init_map_model`, interface F11) | w the part selectors (cleared, then `set(1, 0)`, then C7), `tint` (three 0xFF), `zones` (none), `row` (copied), both layers' fields in the original's order, `last_hit_model` (none, between the layers), `points` | `current_map`; C1 (null for an unknown map: G-L7-5); per layer: `asset`, `adjust_holds_of_last`, `adjust_pins_of_last`, the collision, vertex and zone sections; layer 0 with a zone section and `map_has(ZONES)`: `new_zone_set`; `ModelPoints::new`; `texture_slot_of` per loaded layer; `init_sections` (`scene_map_sections.md`); C4 | none | – | none | – | `MapModel` | – |
| C9 | `func_80800A94_gcmapDll` (C10) | rw the layer's textures (freed, cleared), second vertex set (freed, **left**), mesh groups (freed, **left**), point lights (freed, cleared), vertex effects (freed, cleared) | `free_textures`, `free_vertex_list`, `free_mesh_groups`, `free_point_lights`, `free_vertex_effects(effects, section)` | none | – | none | layers 0, 1 | – | – |
| C10 | `_4` (`free_map_model`, 4b-1; `SceneWorld::free_map_model_data`) | rw both layers (C9), the models (released, cleared), the zone set (freed, left), the points (freed, left) | C9 twice; per loaded model `adjust_holds_of(id, false)`, `adjust_pins_of(id, false)`, `free_entry(id)`; `free_zone_set`; `remove_model_points`; `free_sections` when sections were set up | none | – | none | – | – | – |
| C11 | `_5` (`cube_grid.md`; demand `SceneWorld::map_cube_size`) | r the cube sizes | `current_map` | none | the map's size; the last row's (map -1) for any other map | none | – | `D_80801BE8` (rom) | – |
| C12 | `_6` (4b-1's load; `SceneWorld::load_map_textures`, Q-4dL7-21) | w both layers' textures | C1 (null: G-L7-5); per model id ≠ 0: `mark_map_asset`, `asset`, the texture section, `load_textures` | none | – | none | the map being loaded | – | – |

**Exceptions.** None (O6, O7, O9): C3 writes its two vectors through
the caller's places only to be copied (C4); the port returns them.

**[D] forms.** C5's first and C7's argument are not read (C7 is K&R).
C3, C4 are `NONMATCHING`; their asm was read: C4's second pass runs when
the translucent model (+0x38) exists, C3 tests the layer's collision
section (+0x00).

**G rows.**

- **G-L7-5.** C8 and C12 for a map without a row: the original copies
  from (C8) or reads (C12) null. Panic "map model: map {map} has no row"
  (DEVIATIONS row, glitch candidate; Q-4dL7-11, P1-22: domain unsettled,
  9 maps with a set-up asset lack a map-table row).
- **G-L7-6.** C4 when the translucent model has no collision section and
  the map has no code box: C3 leaves C4's two locals unwritten and C4
  reads them (undefined locals, asm checked). Panic "map model: no bounds
  for layer 1 of map {map}" (DEVIATIONS row; glitch candidate: which
  translucent models lack a collision section is ROM data).
- **G-L7-7 (reproduced).** C6 with three or more panes does not write the
  layer's vertex-effect section, and the tint step then tests the value
  the previous map left there. Kept: the section is state (O8); a
  DEVIATIONS row "reproduced" (Q-4dL7-25, P1-23: no opt-in fix).

## 3. State (ids T)

- `Scene::map: MapModel` (4b-1's, `D_801285B0`): the layers, the row,
  the selectors, the tint, the zones, the points, the bounds, the last
  hit model. Renames asked of 4b-1 (Q-4dL7-7): `MapModelRow::unknown_0c`
  → `second_vertex_set: [u8; 2]`; +0x68..+0x83 → `sections:
  MapSections` (`scene_map_sections.md`).
- `Scene::map_tables: MapModelTables` (R-leaf, demand on 4b-1): the rows
  (`D_80800F10`), the cube sizes (`D_80801BE8`), the seven pair sets
  (`D_80801B98` to `D_80801BD8`); ROM content of the overlay.

## 4. Types (ids T)

```rust
/// T11 [fixed]. The leaf's tables (ROM content, loaded).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapModelTables {
    /// `D_80800F10`: 14-byte rows (4b-1's `MapModelRow`), up to map 0.
    pub rows: Vec<MapModelRow>,
    /// `D_80801BE8`: up to and with the row of map -1 (the default).
    pub cube_sizes: Vec<CubeSizeRow>,
    /// The seven pair sets, by `PartPairSet`.
    pub part_pairs: [Vec<PartPair>; 7],
}

/// T12 [fixed].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CubeSizeRow { pub map: i16, pub cube_size: i32 }

/// T13 [fixed]. A pair for `PartSelectors::set`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PartPair { pub part: i16, pub value: i16 }

/// T14 [preferred; names (P) by the maps that use them].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartPairSet {
    IntroCutscenes,     // D_80801B98
    SpiralMountain,     // D_80801BA0
    HfpMumbo,           // D_80801BA8
    MumboSkulls,        // D_80801BB0
    GunChamberBroken,   // D_80801BB8
    GunChamberFixed,    // D_80801BC8
    EnergyGained,       // D_80801BD8
}
```

`MapOptions::ZONES` (0x80, P) is 4b-1's (R-bit). The maps are `MapId`'s
header values. Catalogue: `MapModelTables`, `CubeSizeRow`, `PartPair`,
`PartPairSet`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_gcmapDll` | `MapModelTables::row(&self, map: MapId) -> Option<&MapModelRow>` | ported | C1 | fixed |
| F2 | `gcmapDll_entrypoint_0` | `MapModelTables::has_row(&self, map) -> bool` | ported (no caller) | C2 | fixed |
| F3 | `func_8080045C_gcmapDll` | `fn layer_bounds<W: MapModelWorld>(world, layer: MapLayer) -> Option<(IntVec3, IntVec3)>` | ported (asm) | C3 | fixed |
| F4 | `func_808005A8_gcmapDll` | `fn compute_bounds<W: MapModelWorld>(world)` | ported (asm) | C4 | fixed |
| F5 | `func_80800668_gcmapDll` | `fn apply_part_pairs<W: SceneState>(world, set: PartPairSet)` | ported | C5 | fixed |
| F6 | `gcmapDll_entrypoint_1` | `set_up_map_layers<W: MapModelWorld>(world)`; `SceneWorld::set_up_map_layers` (4b-1); helpers `light_layers`, `attach_vertex_effects`, `tint_unlit_layers`, `create_mesh_groups`, `copy_second_vertex_sets`, `link_second_vertex_sets` (one per phase, each over both layers) | ported, split (phases) | C6 | fixed |
| F7 | `_2` | `fn apply_map_part_pairs<W: MapModelWorld>(world)` | ported [D] | C7 | fixed |
| F8 | `_3` | `init_map_model<W: MapModelWorld>(world)`; `SceneWorld::init_map_model` (F11); helper `fn load_layer<W>(world, layer) -> …` (the per-layer loads) | ported | C8 | fixed |
| F9 | `func_80800A94_gcmapDll` | `fn free_layer<W: MapModelWorld>(world, layer: MapLayer)` | ported | C9 | fixed |
| F10 | `_4` | `free_map_model_data<W: MapModelWorld>(world)`; `SceneWorld::free_map_model_data` (4b-1) | ported | C10 | fixed |
| F11 | `_5` | `MapModelTables::cube_size(&self, map: MapId) -> i32`; `SceneWorld::map_cube_size` (new) | ported | C11 | fixed |
| F12 | `_6` | `load_map_textures<W: MapModelWorld>(world, map: MapId)`; `SceneWorld::load_map_textures` (4b-1's `load_map_model_data`, renamed: Q-4dL7-21, P2-32) | ported | C12 | fixed |

`MapModelWorld` [preferred]: bound alias `SceneState + SceneWorld +
ManagerWorld + ModelWorld + ModelRenderWorld + LightingWorld +
MeshFxWorld + CameraWorld (pane_count) + ProgressWorld + EngineWorld`.
Every function once: 12 ported.

## 7. Idioms

- F6's phases each loop over `[MapLayer::Opaque, MapLayer::Translucent]`
  (the original's order: a phase for both layers, then the next phase);
  `pane_count()` is asked where the original asks it (each test).
- F3 returns the two vectors (`None` where the original writes nothing);
  F4 keeps `opaque_bounds` for `None` and panics for layer 1 (G-L7-6).
- F9 leaves the second vertex set's and the mesh groups' handles in
  place after freeing them (the original does; ep3 and ep1 overwrite
  them): the handles are `Copy` references, the free is the owner's.
- F7 is a `match` on the map (the maps are code literals; the pairs are
  data).

## 8. Names (ids N)

N1 `MapModelTables`, `row`, `has_row`, `cube_size`. N2 `layer_bounds`,
`compute_bounds`, `apply_part_pairs`, `apply_map_part_pairs`,
`set_up_map_layers`, `init_map_model`, `free_layer`,
`free_map_model_data`, `load_map_textures`. N3 (P): `PartPairSet`
variants, `ZONES`.

## 9. For the specification and the adapter

- `overlay = "gcmapDll"`; the tables `[[rom]]`; `D_801285B0` as a block
  (`MapModel`'s layout, as 4b-1's adapter has it).
- Every cross-module callee a stub (assets, render, mesh effects,
  lighting); `pane_count` with `special` 2 and 3; `current_map` with the
  25 maps of C7, the four of C3, maps with and without rows.
- C3, C4: the collision section's bounds a stub with out-parameters (I16);
  G-L7-6 is a trap entry of its own (the original's result depends on the
  stack: `harness::undefined`).

## 10. Considered and rejected

- **One loop per layer in F6 (all phases for layer 0, then layer 1):**
  changes the order of the calls (the log).
- **Taking the freed handles in F9 (`Option::take`):** differs from the
  original's state image; the original leaves them.

## 11. Open questions

- **Q-4dL7-21 (against 4b-1: `load_map_model_data`).** 4b-1 names ep6
  `load_map_model_data`; it loads the layers' textures only.
  Recommendation: `load_map_textures`.
  **Answered (2026-11-18, P2-32):** 4b-1's method is renamed `load_map_textures` (the trait and the leaf's function; applied to 4b-1 by part A).
- **Q-4dL7-22 (`pane_count() < 3`).** The mapping's open question: why
  three or more panes turn the lights and the mesh effects off.
  Behaviour is clear; the name of the rule (P): `few_panes`.
  **Answered (2026-11-18, P2-137):** `few_panes` accepted as (P).
- **Q-4dL7-23 (the lower crates' unported callees).** `db/light`
  (prelight), `rt/light` (point lights), `db/tex` (textures),
  `gl/idmake` and `gl/id` (mesh groups), `gl/zone` (zone sets) are not
  in the snapshot; the plan names them through `LightingWorld`,
  `ModelRenderWorld` and `ModelWorld` (R-lower) with placeholder names.
  **Answered (2026-11-18, P4-03):** listed in the lower-crate follow-up; the porters take the crates' names when they port.
- **Q-4dL7-24 (the code boxes).** The four maps' boxes are code
  literals (R-1.10): ported as constants of F3, not table rows.
  **Answered (2026-11-18, P2-138):** accepted: the boxes are code literals, constants of F3.
- **Q-4dL7-25 (G-L7-7).** Reproduce the stale vertex-effect section
  (planned) or clear it at the set-up (a fix, opt-in)?
  **Answered (2026-11-18, P1-23):** reproduce, with G-L7-7's DEVIATIONS row; the opt-in fix is not taken.

## 12. Checks

- [x] Every function once (12); C3, C4 against the asm.
- [x] O5: layers 0 and 1 (code); the maps from the current map.
- [x] Declarations compile (`src/map_model.rs`).
- [ ] Not checked: the lower crates' names (Q-4dL7-23).
