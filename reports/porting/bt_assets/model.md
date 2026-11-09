# Porting report: bt_assets::model and its four overlay parts (worker w1, wave 2)

From `core2/1E8BFE0.c` (all 17 functions), the vertex-list half of
`core2/1E8A670.c` (10 of 22; the rest is collision and `bt_render::model`) and
the overlays `db/skeleton.c`, `db/id.c`, `db/vtxnormal.c`, `db/vpl.c`.
Decomp `dd255b2`. 38 functions, all ported.

Modules: `crates/bt-assets/src/model.rs` and `model/{skeleton,vertex_groups,
vertex_normals,vpl}.rs`. Specifications: `verification/specs/bt_assets/model.toml`
and `model/*.toml`. Adapters and tests in the runner repository:
`port_tests/src/assets_{model,skeleton,vertex_groups,vertex_normals,vpl}.rs`
and `port_tests/tests/` of the same names. Acceptance test against the ROM:
`crates/bt-assets/tests/model_rom.rs`.

The unit list named 8 functions of `1E8BFE0.c` after "(all)"; the mapping target
is "all", so all 17 are ported (the other nine are the same accessor pattern).

## Functions (oracle: the 1145 models of the ROM, asset type 0)

| Original | Rust | Cases | Mismatches |
|---|---|---|---|
| `func_800B2190` .. `func_800B2400` (10, vertex list) | `VertexList::{VERTICES_OFFSET, bounds_as_i32, bounds_as_f32, max_horizontal_extent, vertex_range, vertex_count, draw_radius, center_and_radius}`, drop, `to_bytes` | 1145 each | 0 |
| `func_800B26F0 27A0 27BC 27E0 274C 2768 2784 2808 2824 284C 2868 2720` | `Model::section_offset(Section)` | 1145 each | 0 |
| `func_800B2714`, `func_800B2840` | `Model::unchecked_section_offset` | 1145 each | 0 |
| `func_800B27FC`, `270C`, `27D8` | `texture_section_offset`, `header_halfword_0a`, `header_float_48` | 1145 each | 0 |
| `dbskeleton_entrypoint_0..4` | `Skeleton::{bone_count, scale, joint_position, has_bone, joint_bone_id}` | 445, 445, 3560, 3560, 1780+1120+156 | 0 |
| `dbid_entrypoint_0..3` | `VertexGroups::{run_count, total_index_count, find_group, contains_vertex}` | 2185, 187, 2185, 9173 | 0 |
| `dbvtxnormal_entrypoint_0..2` | `VertexNormals::{entry_offset, drop, of_model}` | 530, 501, 320 | 0 |
| `dbvpl_entrypoint_0` | `vpl::find_record` | 2890 (1104+41 real x2, 600 synthetic x1) | 0 |
| `dbvpl_entrypoint_1` | `vpl::copy_vertices_to_map` | 1145 + 1145 (tint 255) | 0 |

No traps. No float arithmetic: halfwords converted to `f32` are exact, so no
B-10 case and no `deviations_sec5.md`. Verification kind: `pure` for all
(R-6.5; the mapping suggested `snapshot`). The TU `1E8A670.c` keeps `snapshot`
for its hitbox functions; a fragment cannot add the per-function override.

## What the oracle sees

- Asset inputs are real models, `form = "inflated"`. The game passes section
  pointers; the test's `ModelSource` hands out the bytes from a section's first
  byte to the end of the file (`View::Section`), or the whole model.
- Where a scalar must hit data (ids, bone ids, vertex numbers) the source lists a
  model several times (virtual ids), and for group ids the test reads each
  model's groups from the ROM at run time and aims runs at them (`Run::with_bounds`).
  Nothing is stored or printed.
- Heap: `heap_alloc_sided`, `heap_alloc`, `heap_free` are served by the runner;
  the clone and the normals copy are compared as new blocks.

## Findings

- **[E]** The twelve zero-checked accessors are one method with a `Section`
  parameter (guide 6.7); each original stays an entry of the spec.
- **[E]** Pointers are offsets; `func_800B2248` is done in integers (exact);
  the clone and free are `Clone`/`Drop` (D-20); the `side_flag` argument of
  `heap_alloc_sided` is dropped.
- **[D]** `func_800B2354` returns a float in `$f0` (C says `unsigned short`).
- **[D]** `dbskeleton_entrypoint_4` returns the bone id of joint n (offset +12),
  not the parent as commented.
- **[D]** `dbvtxnormal_entrypoint_2` calls `func_800B2840()` without argument
  (works, `$a0` still the model). `func_800B2824` takes `Actor *` but gets a model.
- **[D]** `dbvpl_entrypoint_0` reads a count at +0x2C, `func_800B2808` returns
  a section at the offset stored there; in 41 models the word is an offset.
  The `model` argument is probably that section.
- **[G, latent]** Unchecked counts and indices in skeleton ep4, db/id, vpl ep0,
  the clone and the normals copy (rows in `deviations.md`).
- **[G, unknown]** `dbvpl_entrypoint_1` scales the module's colours in place; a
  second call tints again.
- **[Q]** Roles of the sections at +0x0C, +0x14, +0x20, +0x28, +0x2C, +0x34,
  +0x3C, +0x40, of the halfword at +0x0A and the float at +0x48: named by header
  offset (`Section::AtOffset14`). Under R-5.1 these keep the module from being
  fully "ported"; the mapping fragment says `verified` for the behaviour and lists
  the names as an open question. Reviewer to decide.
- **[Q]** `N64Vertex` is catalogued in `bt_render::model`; the Rust type lives in
  `bt_assets::model` because `bt_render` depends on `bt_assets`. The catalogue
  module should change (note in `types.toml`).
- **[Q]** No model of the ROM has `vpl` records, so the feature may be unused.
- **[A]** `aligned8_memcpy` cannot run in the runner (`ld`, reserved
  instruction), so `dbvpl_entrypoint_1` has it as a stub (R-7.4). The adapter
  models the stubbed original (only the flag word survives in a zeroed slot) and
  asserts that the port's copied slot equals the module's scaled vertex with the
  low flag bits set. The copy's content is thus checked by the adapter, not by
  the oracle. Alternative (patching the guest code from `port_tests`) was not
  done; the coordinator may decide the `ld` handling for good.
- **[A]** `heap_alloc_sided`'s side is not compared (the served heap ignores it).
- **[A]** `dbskeleton_entrypoint_4` entries only run on skeletons with more joints
  than the index range reaches; the original reads unchecked.
- **[A]** `dbvpl_entrypoint_0` is also run on 600 synthetic models made up by the
  test (not ROM content), since no real model has records. This goes beyond
  "real assets only"; reviewer to confirm.
- No function of this family needs a `ROM_CONTENT_EXCEPTIONS` entry; layout
  constants (header offsets, record sizes) are code, table contents are read at
  run time.

No caller in the game (dd255b2): `func_800B270C`, `2714`, `2784`, `27D8`,
`2808`, `dbskeleton_entrypoint_3`, `dbid_entrypoint_3`,
`dbvtxnormal_entrypoint_1` and `_2`.

## Mutation check (`scripts/mutate.py`, 144 changes, each against the oracle tests of its function)

129 caught by the oracle at first run; 15 survived, 2 of them (`vpl tint
always`, `tint test any`) exposed a gap (an all-255 tint was never drawn): a
second spec entry with tint fixed to 255 closes it, both now caught: **131
caught, 13 survived**. The 13 are equivalent on the ROM's data or inputs:

| Survivor | Why |
|---|---|
| `texture_section_offset` unsigned | the halfword at +8 is never negative in the ROM |
| `to_bytes` clears the count word's low bit | all count words are even |
| `draw_radius` / `center_and_radius` radius as signed | both radii are below 0x8000 |
| `skeleton` negative count as absolute value | no negative count in the ROM |
| `joint_position` last match, `find_group` last | no duplicate ids in a model |
| `run_count` wrapping 16-bit compare | no index of 0x7FFF |
| `contains_vertex` unsigned compare | no negative index |
| `vpl` id/count compared as bytes | synthetic ids and counts are below 256 |
| `vpl` tint unsigned shift | tint range is 0..255, products never negative |
| `vpl` position mask 0x3FFF | no vertex list has 16384 vertices |

These are the gaps real data cannot reach; closing them needs made-up inputs
(listed for the reviewer).

## Gate

All pass: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`,
`cargo test` (with `BT_ROM`), `cargo doc --no-deps -p bt_assets` with
`-D warnings`, `check_mapping tree`/`coverage`, `lint_port`,
`spec_skeleton --check` (5 specs); runner: `cargo fmt`, the five oracle tests
with 0 mismatches.
