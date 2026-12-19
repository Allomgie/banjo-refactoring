# Plan: bt_render::effects::mirror, the reflection pass (from core2/1E95F80.c, decomp dd255b2)

## 1. Summary

The planar mirror draws the world twice. Before the map is drawn, `func_800BC8F8` sends the frame's display list into one of the mirror's two scene buffers. Afterwards `func_800BC948` closes that buffer and gives the frame's list back. It builds two short projection lists, one with the mirror matrix and one without. If the surface may be visible, it calls the buffered scene through the mirror matrix with the face culling flipped, then draws the mirror surface's model. Last it calls the buffered scene once more with the plain projection, and flips the buffer index.

Shape: two methods of the existing `MirrorState` (mirror.rs), plus a narrow environment trait for what the game owns: cache write-back, the view's frustum test, the surface model and its draw. The cursor redirection becomes a list swap (`std::mem::replace`). Each list of the mirror becomes an `Address` variant (§4 T1). The game-side callers already exist: `WorldDraw::set_up_reflection` and `WorldDraw::draw_reflection` (bt-game-core `actors/framework/world.rs`). `draw_world` (`func_800E9F20`) calls them.

## 2. Contract

| Id | Original | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800BC8F8`; caller `func_800E9F20` | `+0x0D` active, `+0x0C` index, `+0x08` saved cursor; the caller's cursor | none | none | none | none | any state; the cursor is the frame's list | the cursor after the call is the scene buffer `index`: `Address::Mirror(Scene(index))` (Q-7L-M1) | the K&R return value (no `return`, the caller ignores it) |
| C2 | `func_800BC948`; caller `func_800E9F20` | `+0x08`, `+0x0C`, `+0x0D`, `reflecting`, `unk_E`, `unk_F`, `mode`, `model_id`, `D_80128390/9C`, the projection lists at `+0xC8`; the cursor; the scene buffer | `osWritebackDCache` (scene), `func_800E42E4(0)`, `func_800E4640` (head), `func_800BCC90` (head), `func_800E4640` (tail), `osWritebackDCache` (projection lists); if not `unk_E` or `func_800CAA24(func_800E42A8(), …)`: `func_800E46E0` (head), `func_800BCC90`, `func_800E7FF8(0x200)`, `func_800E4640`, `func_800E7FF8(0x400)`, if a model: `func_800D674C`, if not `unk_F`: `func_800B2840`, `func_800B21CC`; `func_800DF440`, `func_800DF830`, `func_800DF410`, `func_800DE498`; then `func_800E46E0` (tail) | none of its own; `func_800E4640` panics in the port if no view-projection matrix is remembered (existing) | `mode` byte passed as the alpha | `index ^= 1` (`bool`-like byte: stays 0/1) | any state; the cursor must be the scene buffer from C1 | write-back sizes in bytes of the original's layout (8 per command) | none |

**Exceptions.**
- **C2-a [O9].** Stop point: none of the function's own. The only panic of the port that the original does not have is when C2 runs without C1 (no saved list): the original goes on writing at the stale saved cursor. Latent (G), and the game always calls C1 first. Stopping input: `active` set, no saved list.
- **C2-b [O6].** `func_800B21CC` writes the bounds through two pointers into the state. The port's `bounds_as_f32` returns them, and the caller stores them; there is no stop point between the stores.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| `D_801282E0 + 0x08` (saved cursor) | game state (a pointer) | `MirrorState::saved_list: Option<DisplayList>` (the frame's list while the scene goes into the buffer; O4) |
| `+0x00/0x04` `dl_buf[2]` | game state | `MirrorState::scene_lists` (existing) |
| `+0x0C`, `+0x0D`, `unk_E`, `unk_F`, `reflecting`, `mode`, `model_id` | game state | existing fields (`buffer_index`, `active`, `bounds_known`, `bounds_measured`, `reflecting`, `surface_mode`, `surface_model`) |
| `D_80128390`, `D_8012839C` (+0xB0, +0xBC) | game state | `MirrorState::surface_min`, `surface_max: Vec3` (new) |
| `+0xC8 + 0x30 × index` (`matrix_dl`) | game state | `MirrorState::projection_lists: [ProjectionLists; 2]` (new, T2) |

## 4. Types

Declared in `B/workers/p7/g7_L/src/effects_mirror.rs`, compiled.

- **T1 `MirrorList` and `Address::Mirror(MirrorList)`** [fixed; PORTING_GUIDE §6.9]. A new variant of `bt_render::gfx::address::Address`, beside `MirrorMatrix`. The variants are `Scene(u8)`, `ReflectedProjection(u8)` and `PlainProjection(u8)`, each with the buffer index. It needs an arm in `port_tests::display_list::operand`, and the adapter maps each one to its word: the heap block of the buffer, `+0xC8 + 0x30 × index`, and that address plus the head's length (8 per command). The existing `MirrorMatrix` stays.
- **T2 `ProjectionLists { reflected, plain }`** [fixed]. Two `DisplayList`s. Together they hold what fits in the 0x30 bytes (six commands). The head and tail never need more: their contents are fixed by the code, at most five commands with the existing `reload_projection`. So the lists are unbounded, and a unit test checks that the sum of their `slots()` is at most 6 [preferred].
- **T3** The new `MirrorState` fields (§3) [fixed: O4 for `saved_list`].
- **`SurfaceModel(u32)`** [preferred]. The model the cache returns, opaque to the mirror. The implementor resolves it.
- **F3 `ReflectionEnvironment`** [fixed: methods; preferred: names]. Five methods: `write_back(MirrorList, bytes)`, `view_sees_box(ViewHandle, &min, &max) -> bool`, `surface_model(i16) -> SurfaceModel`, `surface_bounds(SurfaceModel) -> (Vec3, Vec3)` (O6), `draw_surface(&mut DisplayList, SurfaceModel, mode: u8)`. The draw calls the three settings (`set_frustum_test(0)`, `set_render_mode(1)`, `set_env_alpha(mode)`) and then `ModelDraw::draw` with no position, rotation or extra transform, scale 1, and the model. The game owns the `ModelDraw` parts: settings, geometry view, environment map, fog, stack, pool.

## 5. Functions

| Id | Original | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_800BC8F8` | `MirrorState::begin_reflection` | ported | C1 | fixed |
| F2 | `func_800BC948` | `MirrorState::end_reflection` | ported | C2 | fixed |
| F3 | — | trait `ReflectionEnvironment` | new | C2 | fixed |
| H1 | part of F2 | `build_projection_lists` (private) | | C2 | preferred |
| H2 | part of F2 | `draw_reflected_scene` (private) | | C2 | preferred |

```rust
impl MirrorState {
    /// When the mirror is active: keeps the frame's list and gives the caller the scene buffer of the
    /// current index, emptied (the original points the cursor at the buffer's start).
    #[doc(alias = "func_800BC8F8")]
    pub fn begin_reflection(&mut self, list: &mut DisplayList, camera: &mut ViewContext);
    /// When the mirror is active: ends the scene buffer, gives the frame's list back, writes the
    /// reflection and the plain pass (C2), flips the index. Panics if `begin_reflection` did not run.
    #[doc(alias = "func_800BC948")]
    pub fn end_reflection(&mut self, list: &mut DisplayList, camera: &mut ViewContext,
                          frame: &mut FrameState, env: &mut impl ReflectionEnvironment);
}
```

`camera` is not read by F1 (C1 changes nothing there); it is in the signature only if the porter needs the override at the start. **Preferred: leave it out of F1.** The scratch declaration keeps it as an option. `set_projection_override(false)`, `reload_projection` and `current` are `ViewContext`'s ported methods. `set_projection_segment` and `push_mirror_matrix` are free functions. `set_face_culling` belongs to `FrameState`, with the two culling modes as the existing `GeometryMode` constants. The geometry-mode clear is `Command::GeometryMode` with all flags but the culling ones cleared [O2: named constant, preferred `CULL_MASK`-style name from gfx]. A `None` view from `current()` while `bounds_known` is set panics: the original passes a null view to the frustum test (G latent, Q-7L-M3).

The game's `WorldDraw::set_up_reflection(list)` and `draw_reflection(list)` call F1 and F2. Their implementors (bt-game-core) pass the camera, frame and environment.

## 6. The cut

- F2 (91 lines): the inline part closes the buffer, gives the list back and switches the override off. H1 builds the head and the tail and writes them back. H2 holds the guarded block (the view test, the reflected call, the surface). The tail segment, the plain call and the index flip are inline at the end. Each part stays under 40 lines with at most five parameters.
- Files: everything in `effects/mirror.rs` (today 350 lines). Remove the "Deferred" section of its doc, and close the `deferred.toml` entry.

## 7. Idioms

- The redirection is `std::mem::replace(list, scene)`, with the old list kept in `saved_list`. The swap back is `replace(list, saved)`, and the scene list goes back to `scene_lists[index]`. No pointers, no unsafe.
- `bounds_known` and `bounds_measured` are set together when the bounds are measured, as the original's chained store does.
- The write-back sizes are `len() × 8` (`DisplayList::slots`).

## 8. Names

| Id | Original | Name |
|---|---|---|
| N1 | `func_800BC8F8`, `func_800BC948` | `begin_reflection`, `end_reflection` |
| N2 | `saved_dl`, `matrix_dl`, `D_80128390/9C` | `saved_list`, `projection_lists` (`reflected`, `plain`), `surface_min`, `surface_max` |
| N3 | `osWritebackDCache`, `func_800CAA24`∘`func_800E42A8`, `func_800D674C`, `func_800B21CC`∘`func_800B2840`, the draw | `write_back`, `view_sees_box`, `surface_model`, `surface_bounds`, `draw_surface` |

## 9. For the specification and the adapter

- **Cases:** `active` 0/1; index 0/1; `bounds_known` × `bounds_measured` 0/1 each; `surface_model` 0 and not 0; view test true/false (stub). Also the override on or off before F2, and a remembered projection matrix present or absent (the existing panic of `reload_projection`).
- **Stubs:** `osWritebackDCache` (both calls, with sizes), `func_800CAA24` (random bool, the view handle as an object), `func_800D674C` (an object), `func_800B2840` / `func_800B21CC` (writes two vectors; the port returns them), and the three settings plus `func_800DE498`. The draw writes into the list, so it cannot be a stub (§6.9). The adapter's `draw_surface` either runs the ported `ModelDraw::draw` for real, or (Q-7L-M2) the cases keep `surface_model` 0 until the harness can.
- **Allowed for real:** `func_800E42E4`, `func_800E4640`, `func_800E46E0`, `func_800BCC90`, `func_800E7FF8`.
- **Lists:** the frame's list, both scene buffers and both projection lists are compared as lists of `Command`. Their `CallList` and `SetSegment` operands are `Address::Mirror(…)`.

## 10. Considered and rejected

- A `MirrorCursor` that carries a raw pointer into a heap block: rejected (R-2: no raw pointers; the swap holds the same information).
- A stub for the model draw: rejected by PORTING_GUIDE §6.9 (the callee writes into the list).
- Passing the whole `ModelDraw` into F2: rejected [preferred]. It is eight borrowed parts owned by the game, and the environment method is narrower.
- One `Address::MirrorList { kind, index }` struct variant: equivalent. The enum payload reads better in `operand`.

## 11. Open questions

- **Q-7L-M1 (harness; the reason for the deferral).** After C1 the original's cursor points into the mirror's heap block. The oracle compares the cursor as an object of the case, so it must accept "the scene buffer `index`" as a list object. Options: (a) the adapter allocates the two scene buffers as list objects of the case and maps `Address::Mirror(Scene(i))` to them; (b) specify F1 and F2 only as a pair (one case runs C1, a fixed scene, C2). Recommendation (a) with (b) as the smoke case. The port does not depend on the choice.
  **Answered (2026-12-19):** (a), the adapter allocates the scene buffers as list objects; (b) as the smoke case.
- **Q-7L-M2 (harness).** The real model draw in F2's case needs a model in the case's memory. Options: run the ported `ModelDraw::draw` from the adapter with a small model fixture, or keep `surface_model` 0 in the first spec and add the model later. Recommendation: the second first, recorded as a gap.
  **Answered (2026-12-19):** first without a model, recorded as a gap; the model fixture later.
- **Q-7L-M3 (domain).** A `None` current view with `bounds_known` set: the original reads a null view. Recommendation: the port panics, a latent case (G), with the spec keeping a view whenever `bounds_known` is set (O5 narrowing).
  **Answered (2026-12-19):** the port panics (latent, G); the spec keeps a view whenever `bounds_known` is set.

## 12. Checks

- [x] C read in full (both); every callee located in the port.
- [x] Stop points: none of their own; the existing panic and the new one named (C2-a) with a stopping input.
- [x] No `&mut` output parameters (C2-b).
- [x] The display-list rules of §6.9: typed commands, a new `Address` variant, the draw is not a stub.
- [x] Existing types reused (`MirrorState`, `DisplayList`, `ViewContext`, `FrameState`, `GeometryMode`).
- [x] No values of initialised data, no quoted C.
- [x] Declarations compile (`scripts/check.sh`).
