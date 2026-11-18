# Plan: `bt_game_core::world::spatial::map_sections` (from `gc/mapsects.c`, the geometry's part; decomp `dd255b2`)

Group-wide questions and the progress note: `lifecycle.md`. This unit:
Q-4dL7-32 to Q-4dL7-36, G-L7-11 to G-L7-13.

## 1. Summary

The map sections' geometry queries: which section's box holds a point
(the first one; or the current one first), whether a section holds this
frame's point, the water level of the sections around a point, and the
map queries (floor triangles, a clear path, a segment, a sweep, a sphere
at rest) against the models of the sections that hold this frame's
point. Shape: R-leaf of `world::spatial`; it has no state of its own and
reads the scene part's `MapSections` (`scene_map_sections.md`) through
`SceneState`; free functions generic over the world, reached through
4b-1's `GeometryWorld` leaf methods and, for the music, through
`bt_audio::music`'s environment trait.

## 2. Contract (ids C)

"Holds" is the flag HOLDS_POINT of `SectionFlags`; "the model's
geometry" is `PlacedModel { collision: the model's collision section,
vertices: the model's vertex list, position: the section's origin,
rotation: none, scale: 1.0 }` (4b-1's T6b).

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `gcmapsects_entrypoint_4` (`GeometryWorld::section_at`; the player's input, kit `section`, wave 5) | r count, each box | `is_point_in_box(low, high, point)` | none | the index; −1 | none | any point | `D_801285B0` +0x68, +0x77 | – |
| C2 | `_5` (`GeometryWorld::section_holds_point`, Q-4dL7-36; kit `section`, wave 5) | r count, the section's HOLDS_POINT | – | none | 1 for −1 and for no sections | none | −1 or an index (G-L7-12 beyond) | – | – |
| C3 | `_6` (`GeometryWorld::section_water_level_at`, Q-4dL7-32; 4b-1's `section_value_at`) | r `current`, the sections' boxes, spheres, water levels | `is_point_in_box` (the current section); else per section `is_point_in_sphere`, then `is_point_in_box` | none | `Some(level)`; none for no level or a point inside the band | none | any point | – | the decomp's read of the loop counter before its start (no effect) |
| C4 | `_7` (`bt_audio::music`'s track variation) | r `current`, the boxes, spheres | as C3, the first hit returned | none | the index; −1 | none | any point | – | – |
| C5 | `_20` (`gather_section_floor_triangles`; 4b-1 C4) | r the first holding section's opaque model | `cached_asset`, the collision section, `model_vertices`, `gather_floor_triangles(geometry, from, to, origin, found, limit, min_normal_y)` | the gather's | the gather's count; 0 without a holding section | none | the player's collision | – | – |
| C6 | `_21` (`sections_path_is_clear`; 4b-1 C5) | as C5 | as C5 with `path_is_clear(geometry, from, to, direction, origin, normal_y_limit)` | the query's | its answer; 0 (false) without a holding section | none | as C5 | – | – |
| C7 | `_22` (`sections_segment_hit`; 4b-1 C8) | count 0: none; w the map hit model (none first; the opaque model on a hit); per holding section with the opaque model cached: its use ended; `skip` with all of 0x1F00: no test; else the opaque test; a hit: the hit model, return; the translucent model ≠ 0: its use ended; with a collision section: its test (the result is not returned at once: G-L7-13) | `set_map_hit_model(None)`; `cached_asset`, `end_asset_use`, the collision section, `model_vertices`, `model_segment_hit` | the query's | the last result | none | as 4b-1 C8 | – | – |
| C8 | `_23` (`sections_sweep_hit`; 4b-1 C9) | as C7 for the opaque models only (no `skip` test) | as C7 with `model_sweep_hit` | the query's | none at the end | none | as 4b-1 C9 | – | – |
| C9 | `_25` (`section_segment_hit`; kit `section`) | as C7 for one section (no flag test); a translucent hit returned, the hit model not written | as C7 | the query's | the result | none | a section index (G-L7-12) | – | – |
| C10 | `_26` (`sections_sphere_hit`; 4b-1 C10) | as C8 with the sphere | as C8 with `model_sphere_hit(geometry, centre, radius, normal, skip)` | the query's | as C8 | none | as 4b-1 C10 | – | – |

**Exceptions.** None (O6, O7, O9). C3 returns its level (the original
writes it through the caller's place only when it returns 1).

**[D] forms.**

- C3's decomp reads its loop counter before the loop (a matching
  artefact without effect).
- C5, C6: the decomp passes the section's address as the origin (the
  record's first field, read so): the origin.
- C7 to C10 pass a NULL rotation and scale 1.0; the port passes 4b-1's
  form for no rotation (Q-4dL7-35).

**G rows.**

- **G-L7-11.** C5, C6 (the opaque model) and C7, C9 (the translucent
  model) do not test the cache's answer; for a model not in the cache
  the original reads the null model's header. Panic "map sections: model
  {id} of section {index} not in the cache" (DEVIATIONS row). The
  update clears HOLDS_POINT of a section whose model is still streaming
  (`scene_map_sections.md` C24) and the lagoon keeps all models loaded:
  likely unreachable; glitch candidate: no.
- **G-L7-12.** C2 and C9 do not test the index against the count; past
  it the original reads beside the records' block (C2 tests −1 only; C9
  not even that). Panic "map sections: section {section} of {count}"
  (DEVIATIONS row; glitch candidate: the callers keep an index from C1,
  which is −1 or valid for the map that set it).
- **G-L7-13 (reproduced).** C7: a hit on a translucent model is not
  returned at once and does not set the map hit model; a later holding
  section's opaque test overwrites the result; with none it is returned
  (the shortened `to` and the normal stay written either way).

## 3. State (ids T)

None of its own: `MapSections` (T1 of `scene_map_sections.md`).

## 4. Types (ids T)

`WATER_BAND` [fixed]: the code constant of C3. No other type.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `gcmapsects_entrypoint_4` | `section_at<W: SceneState>(world: &W, point: &Vec3) -> i32`; `GeometryWorld::section_at` (4b) | ported | C1 | fixed |
| F2 | `_5` | `section_holds_point<W: SceneState>(world: &W, section: i32) -> bool`; `GeometryWorld::section_holds_point` (4b's `section_loaded`, renamed with 4b-1: Q-4dL7-36, P2-34) | ported | C2 | fixed |
| F3 | `_6` | `section_water_level_at<W: SceneState>(world: &W, point: &Vec3) -> Option<f32>`; `GeometryWorld::section_water_level_at` (interface F13's `section_value_at_point`, renamed: Q-4dL7-32, P2-113) | ported | C3 | fixed |
| F4 | `_7` | `section_at_cached<W: SceneState>(world: &W, point: &Vec3) -> i32`; music's environment method (Q-4dL7-33) | ported | C4 | fixed |
| F5 | `_20` | `gather_section_floor_triangles<W: SpatialSectionsWorld>(world, from, to, found, limit, min_normal_y) -> i32` (4b-1's name) | ported | C5 | fixed |
| F6 | `_21` | `sections_path_is_clear<W>(world, from, to, direction, normal_y_limit) -> bool` (4b-1) | ported | C6 | fixed |
| F7 | `_22` | `sections_segment_hit<W>(world, from, to: &mut Vec3, normal: &mut Vec3, skip) -> Option<TriangleHit>` (4b-1) | ported | C7 | fixed |
| F8 | `_23` | `sections_sweep_hit<W>(world, from, to, radius, normal, steps, skip) -> Option<TriangleHit>` (4b-1) | ported | C8 | fixed |
| F9 | `_25` | `section_segment_hit<W>(world, section: i32, from, to, normal, skip) -> Option<TriangleHit>` (4b) | ported | C9 | fixed |
| F10 | `_26` | `sections_sphere_hit<W>(world, centre: &mut Vec3, radius, normal, skip) -> Option<TriangleHit>` (4b-1; Q-4dL7-34) | ported | C10 | fixed |

`SpatialSectionsWorld` [preferred]: `SceneState + SceneWorld +
GeometryWorld + ModelWorld` + the lower crates' names (Q-4dL7-28).
Every function once: 10 ported.

## 6. The cut

One unit (10 functions, 259 lines), beside `scene_map_sections.md`.

## 7. Idioms

- The holding-section loops are `for (index, section) in
  records.iter().enumerate()` over a copy of what the query needs (the
  model ids and the origin), since the queries take `&mut W`.
- C3: `best` starts as `None` (the original's −1.0 sentinel); a level of
  exactly −1.0 is no level (as the original's test); `>` keeps the
  highest; the band test is the original's two strict comparisons.
- C7: the result variable is kept across the loop as the original
  (G-L7-13), not an early return per hit.

## 8. Names (ids N)

N1 (4b's and 4b-1's, kept): `section_at`,
`gather_section_floor_triangles`, `sections_path_is_clear`,
`sections_segment_hit`, `sections_sweep_hit`, `section_segment_hit`,
`sections_sphere_hit`. N2: `section_holds_point` (Q-4dL7-36),
`section_water_level_at` (Q-4dL7-32); (P): `section_at_cached`,
`WATER_BAND`.

## 9. For the specification and the adapter

- `overlay = "gcmapsects"`; the block and the records as in
  `scene_map_sections.md`.
- Stubs: the asset cache (cached and not), the model's sections, the
  collision queries (4b-1's) with hits and misses, a `skip` with and
  without all of 0x1F00; points inside and outside the band of C3.
- G-L7-11 and G-L7-12 are trap entries; G-L7-13 a plain case (two
  holding sections, a translucent hit in the first).

## 10. Considered and rejected

- **`section_at` returning `Option<usize>`:** 4b's trait fixes `i32`
  with −1, and its callers store it.
- **Testing the index in C2/C9 and answering `false`/none:** a fix; the
  panic marks the original's out-of-bounds read.
- **Keeping 4b's name `section_loaded` until 4b-1 renames it** (the
  planner's choice): rejected by Q-4dL7-36 (P2-34); renamed now.

## 11. Open questions

- **Q-4dL7-32 (against the interface plan, F13).** `section_value_at_point
  -> (i32, f32)` describes ep6 as "the section that holds a point and
  its value; −1.0 for none"; ep6 returns 1 with the highest water level
  of the holding sections when the point is more than the band away from
  it, else 0 (and writes nothing). Recommendation: `-> Option<f32>`
  (P: `section_water_level_at`); 4b-1's `section_value_at` maps it to
  its `i32` and out-parameter.
  **Answered (2026-11-18, P2-113):** F13's `section_water_level_at -> Option<f32>` (the −1.0 is a "none", O4); the interface F13 is renamed.
- **Q-4dL7-33 (against 4a, `bt_audio::music`).** The track variation
  (`func_800FD2A0`, not ported yet) calls ep7 through the music's
  environment trait; its method is the music owner's to name. Proposed:
  `MusicEnvironment::section_at(point) -> i32`, forwarded to F4.
  **Answered (2026-11-18, P4-03):** the music's environment method is listed in the lower-crate follow-up; `bt_audio`'s porter takes the name when porting.
- **Q-4dL7-34 (against 4b-1: the sphere's centre).** 4b-1's
  `sections_sphere_hit(centre: &Vec3, …)` but `model_sphere_hit(centre:
  &mut Vec3, …)`; F10 passes the caller's centre on. Demand: `&mut Vec3`
  for `sections_sphere_hit` (else a copy would lose the query's writes).
  **Answered (2026-11-18, P2-25):** (a): `centre: &mut Vec3` along the chain (applied to 4b-1 and 4b-2 by part A).
- **Q-4dL7-35 (against 4b-1: no rotation).** `PlacedModel::rotation` is
  a `&Vec3`; the sections pass NULL. The zero vector, as 4b-1's layer
  queries do for their NULL rotation.
  **Answered (2026-11-18, P2-138):** accepted: a zero rotation for NULL.
- **Q-4dL7-36 (the name `section_loaded`).** C2 answers HOLDS_POINT
  (the section holds this frame's point), not whether its model is
  loaded. Recommendation: keep 4b's name, document the meaning; rename
  only with 4b-1.
  **Answered (2026-11-18, P2-34):** renamed now, with 4b-1, to `section_holds_point` (against the planner; the old choice is in §10).

## 12. Checks

- [x] Every function once (10); C1's box offsets against the asm.
- [x] O5: the points and vectors are the callers'; the index from C1.
- [x] Declarations compile (`src/spatial_map_sections.rs`).
- [ ] Not checked: 4b-1's handling of a NULL rotation (Q-4dL7-35); the
  music's environment trait (not ported).
