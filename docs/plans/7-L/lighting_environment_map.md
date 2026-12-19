# Plan: bt_render::lighting::environment_map, the sphere-map texture coordinates (from core2/1EE8860.c, decomp dd255b2)

## 1. Summary

During the environment-mapped draw, the model renderer calls this function for each batch of vertices. It looks up the batch's packed normals and vertices in the model, advances the caller's offset, and requests two scratch buffers. It brings the basis (right and up, from `begin`) into vertex space when the draw is bone-transformed, else copies it. Then it unpacks the normals and projects them on both axes, and writes each vertex's two texture coordinates from the two projections.

Shape: one method of the existing `EnvironmentMap` beside `begin` and `end`, plus a small environment trait. The trait's ported callees are default methods (the `SkinningEnvironment` pattern), so the oracle can watch them. `ScratchBuffers` gets a slot-1 buffer. The game-side caller exists: `GeometryEnvironment::transform_vertex_normals` (geometry.rs:222), whose implementor resolves the model's memory and calls this method.

## 2. Contract

| Id | Original | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_8010F070`; 4 callers in core2/1EB5E70.c (the geometry walker, ported as `GeometryEnvironment::transform_vertex_normals`) | `D_80137210` (model), `D_80137220/2C` (basis), `D_80137238`; the caller's offset; the model's normals (read) and vertex block (texture coordinates written) | `func_800DF8CC`, `func_800DF8B4`, `func_80100480(2)`, `func_80100480(1)`; then either `func_800F24D0`, `func_800EF2A0` for right and the same for up, or `func_800EE7F8` twice; `func_801164E0`, `func_8011649C` | float→int of each coordinate (s first, then t, vertex by vertex), after the offset store and after the earlier vertices | the coordinate stored as a halfword | the halfword store keeps the low 16 bits of the converted word (`as i16`) | `count`: any `s32` (the caller's `s16`); ≤ 0 writes no vertex, but the callees still handle one element | the offset: in the port the advanced offset is returned; on a stop the adapter writes offset + count back, as for `light_vertices` | the scratch buffers' contents beyond what is written |

**Exceptions.**
- **C1-a [O6, O9].** The original stores the advanced offset before the stop points, and the port returns it. That is the exception O6 allows for a stop after the result's store. The adapter rebuilds the store on a stop: the value does not depend on the stopped work (precedent `DirectionalLighting::light_vertices`). Stopping input: the draw is not bone-transformed and the basis has a component of 1e30, so the coordinate's conversion overflows on the first vertex. A NaN component stops the same way.
- **C1-b [O7].** The two conversions per vertex stay in the original's order (s, then t), each through `truncate_to_i32` and then `as i16`.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| `D_80137210`, `D_80137220`, `D_8013722C`, `D_80137238` | game state | `EnvironmentMap::model`, `right`, `up`, `bone_transformed` (existing; F1 only reads) |
| the model's packed normals and vertex block | asset memory | slices the caller resolves: `&[[i8; 3]]` from `normals[offset..]`, `&mut [N64Vertex]` from the vertex block's list at `offset` |
| `func_80100480` slot 2 and slot 1 buffers | scratch (D-20) | `ScratchBuffers::normals` (existing) and the new `projections: Vec<f32>` |
| `right`, `up` locals | scratch | locals |

## 4. Types

Declared in `B/workers/p7/g7_L/src/lighting_environment_map.rs`, compiled.

- **T1 `ScratchBuffers` gains `projections: Vec<f32>`**, slot 1 [fixed: D-20, the existing grow-only rule]. Also a method that gives the normals and the projections buffers together, `normals_and_projections_for(count) -> (&mut [Vec3], &mut [f32])`, because one call writes both. Both buffers grow to `max(count, 1)`. `from_parts` gets the third buffer. The scratch file shows the shape as a stand-in struct.
- **F2 `TextureCoordinateEnvironment`** [fixed: methods; preferred: names]. It has `scratch_requested(slot: u8, count: i32)`, which keeps the original's `s32` (O5; `SkinningEnvironment`'s takes `usize`, where the count is never negative). Its default methods `unpack_normals_with_projection` and `project_vectors_on_axis` call the ported free functions of `model::point_transforms`. The basis transforms (`transform_direction_column_vector`, `normalize`, the copy) are bt_core maths, called directly, not through the trait: they are leaf maths that run for real.
- Slot constants `NORMAL_SCRATCH_SLOT = 2`, `PROJECTION_SCRATCH_SLOT = 1` [preferred].

## 5. Functions

| Id | Original | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_8010F070` | `EnvironmentMap::write_texture_coordinates` | ported | C1 | fixed |
| F2 | — | trait `TextureCoordinateEnvironment` | new | C1 | fixed |
| H1 | part of F1 | `batch_basis(&self, matrix) -> (Vec3, Vec3)` (private) | | C1 | preferred |

```rust
impl EnvironmentMap {
    /// Writes the sphere-map texture coordinates of `count` vertices from `offset` on, and returns
    /// the offset advanced by `count`. `vertices` and `normals` start at `offset`.
    /// Panics where the console stops (a coordinate out of range) and if a slice is shorter than
    /// the vertices written (`count`) or the elements the callees handle (`max(count, 1)`).
    #[doc(alias = "func_8010F070")]
    pub fn write_texture_coordinates(&self, env: &mut impl TextureCoordinateEnvironment, matrix: &Mat4,
        offset: i32, count: i32, vertices: &mut [N64Vertex], normals: &[[i8; 3]],
        scratch: &mut ScratchBuffers) -> i32;
}
```

Seven parameters with `self`, which is over the six of §10 [O5, preferred]. The alternative is a `TextureBatch { offset, count, vertices, normals }` argument (Q-7L-E2). `matrix` is the stack matrix the caller resolves (`StackMatrix` → `&Mat4`). The model handle of `self.model` is not read: the caller resolves the model's memory, so `model` is only asserted `Some` (the original reads through it; with `None`, it would dereference null: G latent).

## 6. The cut

- F1 (34 lines). H1 brings the basis into vertex space: the bone-transformed branch, and the copy otherwise. The rest is inline. The new code sits in `lighting/environment_map.rs`, which is about 160 lines today.
- The `GeometryEnvironment::transform_vertex_normals` doc ("not ported yet") is updated to name F1.

## 7. Idioms

- The vertex loop is a `zip` over `vertices[..count]` with the two scratch buffers. It runs `count` times (0 for `count ≤ 0`), as the original's pointer loop does.
- The order of calls is kept: the offset is computed first (returned last), then the two scratch requests (2, then 1), the basis, the two callees, and the loop.
- `texture[0]` gets the s projection, and `texture[1]` the first component of the unpacked vector after the second callee overwrote it with the t projection.

## 8. Names

| Id | Original | Name |
|---|---|---|
| N1 | `func_8010F070` | `write_texture_coordinates` |
| N2 | slot buffers 2 / 1 | `normals` / `projections` |
| N3 | the halfword fields of `Vertex10F070` | `N64Vertex::texture` (existing) |

## 9. For the specification and the adapter

- **Cases:** `bone_transformed` 0/1, `count` -1, 0, 1, 2 and a typical batch (16), and offsets 0 and 5.
- **Bands:** the basis unit-length and huge (1e30, the stop), and NaN. The normals cover the corners of the byte range (−128, 127), so the coordinate reaches both ends of its band around the scale.
- **Stubs:** `func_80100480` (the scratch slices as objects; the port reports the request through `scratch_requested`), `func_800DF8CC` and `func_800DF8B4` (the model's two regions as objects of the case).
- **Allowed for real:** `func_801164E0`, `func_8011649C`, `func_800F24D0`, `func_800EF2A0`, `func_800EE7F8`.
- **Adapter:** the offset word written back from the return value, and offset + count on a stop (C1-a).

## 10. Considered and rejected

- Taking `offset: &mut i32` as the original does: rejected by O6. The precedent returns the advanced cursor.
- Calling the two callees directly instead of through the trait: rejected [preferred]. The oracle could then not compare the arguments it sees as stub calls. The `SkinningEnvironment` pattern keeps them watchable.
- Passing the model handle and resolving the memory inside: rejected. bt_render does not own model memory; the caller resolves it (the `GeometryEnvironment` pattern).

## 11. Open questions

- **Q-7L-E1 (mapping).** `mapping/deferred.toml` keeps F1 waiting for `func_801164E0` and `func_8011649C` (now ported in `point_transforms.rs`) and for `func_80100480`. That one never gets an alias: `ScratchBuffers` replaces it under D-20. Options: drop the wait on `func_80100480` and close the entry, or map `func_80100480` to `none::replaced_by_std`. Recommendation: both, so the entry closes and the count is right.
  **Answered (2026-12-19):** both: the wait on `func_80100480` is dropped, the entry closes, `func_80100480` maps to `none::replaced_by_std`; by the hygiene unit (regex, aliases, mapping; one porter unit with the gate).
- **Q-7L-E2 (signature).** Seven parameters. Options: keep them, or put `offset`, `count`, `vertices` and `normals` into a `TextureBatch` struct. Recommendation: keep them (one caller, every argument distinct). Assumed: kept.
  **Answered (2026-12-19):** keep the seven parameters.
- **Q-7L-E3 (finding).** Packed normals have two representations in the port: `[u8; 4]` in `lighting::directional::light_vertices` and `[i8; 3]` in `model::point_transforms`. Both describe the same 4-byte record. The geometry implementor must slice the model memory into the second for F1. Options: unify on one type later (a `PackedNormal` newtype), or leave. Recommendation: leave for now and record it for the next interface review.
  **Answered (2026-12-19):** leave; recorded for the next interface review.

## 12. Checks

- [x] C read in full; each callee located in the port (`settings.rs`, `point_transforms.rs`, bt_core maths).
- [x] Stop points: the two conversions with a stopping input; the order around the offset store (C1-a).
- [x] Wraps: the halfword store.
- [x] Argument domain: `count ≤ 0`.
- [x] Existing types reused (`EnvironmentMap`, `ScratchBuffers`, `N64Vertex`, `Mat4`).
- [x] No values of initialised data, no quoted C.
- [x] Declarations compile (`scripts/check.sh`).
