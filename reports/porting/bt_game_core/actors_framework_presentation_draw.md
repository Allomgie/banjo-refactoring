## Findings: bt_game_core::actors::framework::kit::{draw_2_5d, skeleton} (from overlays/su/baddie/draw25d.c and skeleton.c; wave 4a, rest presentation_draw, worker w9)

Specifications: `presentation_draw_sprite.toml` (overlay `subaddiedraw25d`) and `presentation_draw_skeleton.toml` (overlay `subaddieskeleton`). Adapter `port_tests/src/actors_framework_presentation_draw.rs` (helper, not an adapter: `..._draw_stubs.rs`, macros generated from `framework_resource_stubs.rs` and `framework_stubs.rs` by `scripts/gen_stubs.py`), oracle test `port_tests/tests/actors_framework_presentation_draw.rs`. Port code: `kit/draw_2_5d.rs`, `kit/skeleton.rs` (the file already held K1's `point_buffer_of`).

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Notes |
|---|---|---|---|---|---|
| `subaddiedraw25d_entrypoint_0` | `mark_drawn` | 500 | 0 | 0 | the C says `int` and returns nothing; compared by effect (the actor's flag byte) |
| `subaddiedraw25d_entrypoint_1` | `draw_rotated` | 500 | 0 | 0 | fade state 0..3, tint on/off, format flags random (bits 8, 9, 11 each alone), frame and mirror bits of the prop, no model asset in a share of the cases |
| `subaddiedraw25d_entrypoint_2` | `draw_billboard` | 500 | 0 | 0 | same cases, no rotation |
| `subaddiedraw25d_entrypoint_3` | `set_sprite_distance` | 500 | 0 | 0 | K&R, implicit int; territory bit 20, stamp bit 0, kind draw distance 0 and not |
| `subaddieskeleton_entrypoint_0` | `bone_position` | 500 | 0 | 0 | posed and bind-pose branch (count 0..5, -1; handle 0), bone found or not; `model_of` runs for real; `b10` off |
| `subaddieskeleton_entrypoint_1` | `model_point` | 500 | 0 | 0 | points 0 to 22 |
| `subaddieskeleton_entrypoint_2` | `drawn_point` | 500 | 0 | 0 | drawn or not; own buffer, shared buffer (kind flag), none |
| `subaddieskeleton_entrypoint_3` | `drawn_point_or_position` | 500 | 0 | 0 | as `_2`, with the fallback to the position |

`subaddieskeleton_entrypoint_4` (`point_buffer_of`) was K1's and is compared in `presentation_skeleton.toml`; unchanged. Runs until green: 5 oracle runs (spec and adapter set-up faults only, no port fault), 2 port gates, 2 runner clippy runs.

### Deviations from the plan

| Plan id | Done instead | Why / evidence |
|---|---|---|
| T11 `SpriteDrawWorld` (`ModelWorldAdditions`, `SpatialWorldAdditions`, `PendingFramework`) | `ActorWorld + ModelWorld + SpriteWorld + SceneWorld + PendingFramework`, declared in `kit/draw_2_5d.rs` | the stand-in names of the plan's crate are the traits of main; `SceneWorld` has `far_distance`, `PendingFramework` has `cube_prop` (the prop's frame and flip) |
| F63 `model_point<W: ActorWorld + EngineWorld>(world: &W ...)` | as planned | none |
| F62 `W: ResourceWorld` | as planned | none |
| C41 "`bone_matrix_count`" | `matrices.is_some() && bone_matrix_count(matrices) != 0` | the trait method is `func_800AE0E8` (1 for no block); the original tests with `func_800AE0D0` (0 for no block), so a marker without a block is not posed. The oracle (handle 0 cases, count 0) confirms |
| F66 | not mine (K1) | on main |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| all of `draw25d.c`, `skeleton.c` | unverifiable (rendering) | `_3` passes `(u32)(word << 11) >> 31`: 1, not -1 (assembly checked); the prop's flip is bit 5 of its flags half (`marker_mirrored`), the frame bits 15..11; `_0` writes byte +0x7E (bit 12 of the activity word) |
| `subaddieskeleton_entrypoint_1`, `_2`, `_3` | plan unclear \[D\] | `_1` (assembly): the first argument is the actor, `*inst` its marker, marker +4 the buffer, point and output passed on; `_2`/`_3` take a *marker* (found to the actor by `func_80106790`), test bit 12 of the activity word |
| `func_800AE0D0` vs `func_800AE0E8` | plan unclear | see the deviations table (NULL gives 0, not 1) |

### Glitch candidates and narrowed domains

- **Glitch candidate** `bone_position`: a marker without a model, or a model without a skeleton section, makes the original read through NULL. The port panics: "skeleton::bone_position: the actor's marker has no model (the original reads through NULL)" and "skeleton::bone_position: the actor's model has no skeleton section (the original reads through NULL)". DEVIATIONS row in `deviations.md`. The spec's domain excludes both (\[A\]).
- **Glitch candidate** `model_point`: a marker without a point buffer. Panic "skeleton::model_point: the actor's marker has no point buffer (the original reads through NULL)". A point beyond the 23 points panics in `ModelPoints` (existing message). Same row group. Spec domain: point 0 to 22, a buffer present.
- **Narrowed (spec \[A\]):** in `bone_position`'s cases the actor has its resources acquired (territory bit 3) and its hits set up (behaviour bit 31), so `model_of` only holds and lets go of the asset; `model_of`'s acquisition is compared in `model_draw_resources.toml`. The sprite cases have a marker with a prop and a kind (else the port panics where the original reads NULL).
- **B-10:** `bone_position` has `b10` set (the rotation's angle product is subnormal for angles just above the smallest normal: the console flushes it, the port's float-to-int stops); DEVIATIONS 5 row in `deviations_sec5.md`, unreachable (actor angles are whole degrees).

### Findings

- **\[D\]** four notes in `decomp_notes.md` (no-return `int` functions, the unsigned shift, `_1`'s signature, `obj` is a marker).
- **\[E\]** the three renderer-hook and draw calls of the original take `u8`/`u32` words where the port has typed values; the adapter logs the original's words (the flip as 0/1, the hook as the address of `_subaddiedraw25d_entrypoint_0`).
- No fault was found in code on main; no change to code on main.

### For the coordinator

- **Bridge methods replaced:** none (the plan's rows replace none of the `PendingFramework` methods).
- **Local traits to switch at integration:** `kit::skeleton::bone_position` replaces `shadow::BonePositions::bone_position_of`; `kit::skeleton::drawn_point` replaces `kit::stun_fx::DrawnPoints::drawn_point` (the free functions take the world; the traits' impls can call them). I left both traits in place.
- Fragments: `lib_rs.txt` (my `pub mod actors_framework_presentation_draw;` for the adapter; the helper `actors_framework_presentation_draw_stubs` also needs a `pub mod` line, without a registry entry; my copy of `lib.rs` has both), `mapping.toml`, `deviations.md`, `deviations_sec5.md`, `decomp_notes.md`. No `deferred.toml` (nothing closed), no `types.toml` (no new type: the new item is a trait), no `cargo_deps.txt`.

### Mutation check

Job w9-0001: 48 mutants (every boundary, constant, swap and order of the two files): 47 caught, 1 survived (`!= 0` to `> 0` on the bone matrices' count: the count is never negative; the spec now has -1 as a special value and the mutant is re-run). The final ticket and its result are in the final answer of the porter.
