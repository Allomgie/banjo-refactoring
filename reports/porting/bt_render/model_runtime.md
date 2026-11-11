## Findings: bt_render::model, runtime part (from core2/1EB93C0.c, core2/1EBA250.c, core2/1E875C0.c, core2/1ED9D70.c, core2/1EC6180.c, core2/1E8A670.c, core2/1EDD9C0.c)

The data of a model while it is in use (wave 3b, unit B-w6): the bone poses, the
overrides actors lay over them, the bone matrices of a skinned model, the per-actor
copies of the vertices with the cache of packed variants, the per-vertex kernels of the
map mesh animator, the vertex colour tints and the static identity pose. The renderer
part of `bt_render::model` (the model draw) is w5's.

Ported: 84 functions of the 7 TUs that the mapping gives to `bt_render::model` (the brief
said about 81: `core2/1EB93C0.c` has 18 functions, not 15); 76 are items of the port, and 8
are not (see the table). `crates/bt-render/src/model.rs` has the
module doc; the code is in six files under `model/`:

| File | TU | Functions | Items | Not ported |
|---|---|---:|---:|---|
| `bone_pose.rs` | `core2/1EB93C0.c`, `core2/1EDD9C0.c` | 18 + 1 | 16 | `func_800DFCE8` (handle lookup), `func_800E0018`, `func_800E0040` (self pointer) |
| `bone_overrides.rs` | `core2/1EBA250.c` | 15 | 12 | `func_800E0A28` (handle lookup), `func_800E0A98`, `func_800E0AC0` (self pointer) |
| `bone_matrices.rs` | `core2/1E875C0.c` | 23 | 22 | `func_800AE080` (handle lookup); `func_800AE5F0` is `none::replaced_by_std` already |
| `vertex_instances.rs` | `core2/1ED9D70.c` | 15 | 14 | `func_80100E54` (defragmentation of the pools) |
| `mesh_kernels.rs` | `core2/1EC6180.c` | 9 | 9 | |
| `vertex_tints.rs` | `core2/1E8A670.c` | 3 | 3 | |

"Items" counts the originals that have a Rust function or method; two originals that are
one function (heap and handle variants, the three `add` functions, the two offsets and the
two translations of the kernels, the counts of a list) each count. `func_801009C4` is an item
(`VertexInstances::release_instance`) without an entry of its own in the specification: its
first argument is a pointer into the middle of a pool's block, which an input of the harness
cannot be. It runs for real inside `func_80100C74` and `func_80100B4C`, which are compared.

Compared against the original in the MIPS runner (decomp `dd255b2`): 110 entries (78 distinct originals), 110319 cases, 62 traps, 0 undefined, 0 mismatches.
Specifications `verification/specs/bt_render/model/runtime_pose.toml`,
`runtime_overrides.toml`, `runtime_matrices.toml`, `runtime_instances.toml`,
`runtime_instances_buffers.toml`, `runtime_instances_full.toml`,
`runtime_instances_single.toml`, `runtime_instances_empty.toml`, `runtime_kernels.toml`,
`runtime_tints.toml` and `runtime_identity.toml` (the generated skeleton `runtime.toml` is
split by unit and removed); adapter `port_tests/src/render_model_runtime.rs`, test
`port_tests/tests/render_model_runtime.rs`.

Verification kinds (R-6.5): the mapping's automatic `command_list` for `core2/1EB93C0.c`,
`core2/1EBA250.c`, `core2/1E875C0.c` and `core2/1ED9D70.c` changed to `snapshot`: not one of
these functions writes a display list. They read and write defined state (a pose, a list, the
matrix stack, two pools) and the heap. `core2/1EC6180.c`, `core2/1E8A670.c` and
`core2/1EDD9C0.c` stay `snapshot` (the kinds were right; the `verification_source` key goes).
`func_800AE598` hands matrices to the pool's conversion routine, which is a stub here (the
conversion is the renderer's); that is not a display list either.

| Original | Rust | Spec | Cases | Traps | Mismatches |
|---|---|---|---:|---:|---:|
| `func_800DFAD0` | `BonePose::reset_to_identity` | `runtime_pose.toml` | 500 | 0 | 0 |
| `func_800DFB40` | `BonePose::copy_rotation` | `runtime_pose.toml` | 514 | 0 | 0 |
| `func_800DFB7C` | `BonePose::copy_bone` | `runtime_pose.toml` | 1186 | 0 | 0 |
| `func_800DFBE0` | `BonePose::copy_scale` | `runtime_pose.toml` | 514 | 0 | 0 |
| `func_800DFC20` | `BonePose::copy_translation` | `runtime_pose.toml` | 514 | 0 | 0 |
| `func_800DFC60` | `BonePose::free` | `runtime_pose.toml` | 500 | 0 | 0 |
| `func_800DFC80` | `BonePose::identity` | `runtime_pose.toml` | 500 | 0 | 0 |
| `func_800DFCC0` | `BonePose::free (handle)` | `runtime_pose.toml` | 504 | 0 | 0 |
| `func_800DFCE8` | `(handle lookup)` | `runtime_pose.toml` | 504 | 0 | 0 |
| `func_800DFD10` | `BonePose::identity (handle)` | `runtime_pose.toml` | 500 | 0 | 0 |
| `func_800DFD64` | `BonePose::blend` | `runtime_pose.toml` | 507 | 8 | 0 |
| `func_800DFEA8` | `BonePose::copy_from` | `runtime_pose.toml` | 500 | 0 | 0 |
| `func_800DFF2C` | `BonePose::set_rotation` | `runtime_pose.toml` | 514 | 0 | 0 |
| `func_800DFF64` | `BonePose::set_scale` | `runtime_pose.toml` | 514 | 0 | 0 |
| `func_800DFFA0` | `BonePose::set_translation` | `runtime_pose.toml` | 514 | 0 | 0 |
| `func_800DFFDC` | `BonePose::set_rotation_from_euler` | `runtime_pose.toml` | 522 | 54 | 0 |
| `func_800E0960` | `BoneOverrideList::new` | `runtime_overrides.toml` | 503 | 0 | 0 |
| `func_800E09B8` | `BoneOverrideList::new (handle)` | `runtime_overrides.toml` | 503 | 0 | 0 |
| `func_800E0A28` | `(handle lookup)` | `runtime_overrides.toml` | 504 | 0 | 0 |
| `func_800E0A50` | `BoneOverrideList::free` | `runtime_overrides.toml` | 500 | 0 | 0 |
| `func_800E0A70` | `BoneOverrideList::free (handle)` | `runtime_overrides.toml` | 504 | 0 | 0 |
| `func_800E0ACC` | `BoneOverrideList::reset` | `runtime_overrides.toml` | 500 | 0 | 0 |
| `func_800E0AF0` | `BoneOverrideList::set_weight` | `runtime_overrides.toml` | 510 | 0 | 0 |
| `func_800E0AFC` | `BoneOverrideList::add (rotation)` | `runtime_overrides.toml` | 20980 | 0 | 0 |
| `func_800E0B8C` | `BoneOverrideList::add (scale)` | `runtime_overrides.toml` | 20980 | 0 | 0 |
| `func_800E0C20` | `BoneOverrideList::add (translation)` | `runtime_overrides.toml` | 14220 | 0 | 0 |
| `func_800E0CB4` | `BoneOverrideList::apply_rotations` | `runtime_overrides.toml` | 505 | 0 | 0 |
| `func_800E0CB4` | `BoneOverrideList::apply_rotations (unit weights)` | `runtime_overrides.toml` | 505 | 0 | 0 |
| `func_800E0E94` | `BoneOverrideList::apply_scales` | `runtime_overrides.toml` | 503 | 0 | 0 |
| `func_800E0FE8` | `BoneOverrideList::apply_translations` | `runtime_overrides.toml` | 501 | 0 | 0 |
| `func_800ADCD0` | `BoneMatrixList::resize_to_skeleton` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800ADCD0` | `BoneMatrixList::resize_to_skeleton (room for four)` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800ADD80` | `BoneMatrixList::resize_to_skeleton (handle)` | `runtime_matrices.toml` | 503 | 0 | 0 |
| `func_800ADE2C` | `BoneMatrixList::matrix` | `runtime_matrices.toml` | 503 | 0 | 0 |
| `func_800ADE50` | `BoneMatrixList::find_bone_matrix` | `runtime_matrices.toml` | 504 | 0 | 0 |
| `func_800ADEC4` | `BoneMatrixList::set_matrices_of_bone` | `runtime_matrices.toml` | 536 | 0 | 0 |
| `func_800ADF5C` | `BoneMatrixList::free` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800ADF5C` | `BoneMatrixList::free (override list)` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800ADF98` | `BoneMatrixList::new` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800ADFE0` | `BoneMatrixList::free (handle)` | `runtime_matrices.toml` | 503 | 0 | 0 |
| `func_800AE020` | `BoneMatrixList::new (handle)` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800AE080` | `(handle lookup)` | `runtime_matrices.toml` | 504 | 0 | 0 |
| `func_800AE0B8` | `BoneMatrixList::count_or (1)` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800AE0B8` | `BoneMatrixList::count_or (1)` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800AE0D0` | `BoneMatrixList::count_or (0)` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800AE0D0` | `BoneMatrixList::count_or (0)` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800AE0E8` | `BoneMatrixList::count_or (1) (handle)` | `runtime_matrices.toml` | 504 | 0 | 0 |
| `func_800AE124` | `BoneMatrixList::count_or (0) (handle)` | `runtime_matrices.toml` | 504 | 0 | 0 |
| `func_800AE160` | `BoneMatrixList::update_from_pose` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800AE160` | `BoneMatrixList::update_from_pose (room for four)` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800AE1E8` | `BoneMatrixList::update_from_pose (handle)` | `runtime_matrices.toml` | 503 | 0 | 0 |
| `func_800AE290` | `BoneMatrixList::build_from_pose` | `runtime_matrices.toml` | 503 | 0 | 0 |
| `func_800AE40C` | `BoneMatrixList::build_from_pose_scaled` | `runtime_matrices.toml` | 503 | 0 | 0 |
| `func_800AE598` | `BoneMatrixList::copy_to_matrix_pool` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800AE630` | `BoneMatrixList::bone_position` | `runtime_matrices.toml` | 528 | 0 | 0 |
| `func_800AE6BC` | `BoneMatrixList::bone_overrides` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800AE6BC` | `BoneMatrixList::bone_overrides` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800AE6BC` | `BoneMatrixList::bone_overrides (handle)` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800AE6FC` | `BoneMatrixList::set_bone_overrides` | `runtime_matrices.toml` | 506 | 0 | 0 |
| `func_800AE708` | `BoneMatrixList::copy_matrices_by_bone_id` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_800AE708` | `BoneMatrixList::copy_matrices_by_bone_id (room for four)` | `runtime_matrices.toml` | 500 | 0 | 0 |
| `func_80100690` | `VertexInstances::allocate_instance` | `runtime_instances.toml` | 500 | 0 | 0 |
| `func_801006E0` | `VertexInstances::allocate_variant` | `runtime_instances.toml` | 500 | 0 | 0 |
| `func_8010072C` | `VertexInstances::tint_matches` | `runtime_instances.toml` | 502 | 0 | 0 |
| `func_8010072C` | `VertexInstances::tint_matches` | `runtime_instances.toml` | 500 | 0 | 0 |
| `func_801007B8` | `VertexInstances::find_or_create_variant` | `runtime_instances.toml` | 506 | 0 | 0 |
| `func_801007B8` | `VertexInstances::find_or_create_variant` | `runtime_instances.toml` | 500 | 0 | 0 |
| `func_80100938` | `VertexInstances::release_variant` | `runtime_instances.toml` | 503 | 0 | 0 |
| `func_80100B3C` | `VertexInstances::reset_anim_id` | `runtime_instances.toml` | 500 | 0 | 0 |
| `func_80100B4C` | `VertexInstances::free_all` | `runtime_instances.toml` | 500 | 0 | 0 |
| `func_80100C74` | `VertexInstances::release_pending` | `runtime_instances.toml` | 500 | 0 | 0 |
| `func_80100D24` | `VertexInstances::create_instance` | `runtime_instances.toml` | 536 | 0 | 0 |
| `func_80100D24` | `VertexInstances::create_instance` | `runtime_instances.toml` | 500 | 0 | 0 |
| `func_80100E18` | `VertexInstances::start_release` | `runtime_instances.toml` | 503 | 0 | 0 |
| `func_80100F0C` | `VertexInstances::regenerate_variant` | `runtime_instances.toml` | 503 | 0 | 0 |
| `func_80100A74` | `VertexInstances::instance_buffer` | `runtime_instances_buffers.toml` | 500 | 0 | 0 |
| `func_80100AC4` | `VertexInstances::packed_buffer` | `runtime_instances_buffers.toml` | 500 | 0 | 0 |
| `func_80100E18` | `VertexInstances::start_release` | `runtime_instances_buffers.toml` | 500 | 0 | 0 |
| `func_80100690` | `VertexInstances::allocate_instance` | `runtime_instances_full.toml` | 500 | 0 | 0 |
| `func_801006E0` | `VertexInstances::allocate_variant` | `runtime_instances_full.toml` | 500 | 0 | 0 |
| `func_801007B8` | `VertexInstances::find_or_create_variant` | `runtime_instances_full.toml` | 506 | 0 | 0 |
| `func_801007B8` | `VertexInstances::find_or_create_variant` | `runtime_instances_full.toml` | 500 | 0 | 0 |
| `func_80100D24` | `VertexInstances::create_instance` | `runtime_instances_full.toml` | 536 | 0 | 0 |
| `func_80100D24` | `VertexInstances::create_instance` | `runtime_instances_full.toml` | 500 | 0 | 0 |
| `func_80100F0C` | `VertexInstances::regenerate_variant` | `runtime_instances_full.toml` | 500 | 0 | 0 |
| `func_80100938` | `VertexInstances::release_variant` | `runtime_instances_single.toml` | 500 | 0 | 0 |
| `func_80100B4C` | `VertexInstances::free_all` | `runtime_instances_single.toml` | 500 | 0 | 0 |
| `func_80100C74` | `VertexInstances::release_pending` | `runtime_instances_single.toml` | 500 | 0 | 0 |
| `func_80100690` | `VertexInstances::allocate_instance` | `runtime_instances_empty.toml` | 500 | 0 | 0 |
| `func_801006E0` | `VertexInstances::allocate_variant` | `runtime_instances_empty.toml` | 500 | 0 | 0 |
| `func_801007B8` | `VertexInstances::find_or_create_variant` | `runtime_instances_empty.toml` | 506 | 0 | 0 |
| `func_801007B8` | `VertexInstances::find_or_create_variant` | `runtime_instances_empty.toml` | 500 | 0 | 0 |
| `func_80100B4C` | `VertexInstances::free_all` | `runtime_instances_empty.toml` | 500 | 0 | 0 |
| `func_80100C74` | `VertexInstances::release_pending` | `runtime_instances_empty.toml` | 500 | 0 | 0 |
| `func_80100D24` | `VertexInstances::create_instance` | `runtime_instances_empty.toml` | 536 | 0 | 0 |
| `func_80100D24` | `VertexInstances::create_instance` | `runtime_instances_empty.toml` | 500 | 0 | 0 |
| `func_800EC9F0` | `fade_vertex_colors` | `runtime_kernels.toml` | 500 | 0 | 0 |
| `func_800ECD60` | `translate_vertices (quartic)` | `runtime_kernels.toml` | 500 | 0 | 0 |
| `func_800ECEEC` | `translate_vertices (linear)` | `runtime_kernels.toml` | 500 | 0 | 0 |
| `func_800ED064` | `offset_vertices (Y)` | `runtime_kernels.toml` | 500 | 0 | 0 |
| `func_800ED0D4` | `offset_vertices (Z)` | `runtime_kernels.toml` | 500 | 0 | 0 |
| `func_800ED144` | `lerp_vertex_colors` | `runtime_kernels.toml` | 500 | 0 | 0 |
| `func_800ED424` | `scale_vertex_colors` | `runtime_kernels.toml` | 500 | 0 | 0 |
| `func_800ED79C` | `lerp_vertex_alpha` | `runtime_kernels.toml` | 500 | 0 | 0 |
| `func_800ED7F8` | `rotate_vertices_about_center` | `runtime_kernels.toml` | 500 | 0 | 0 |
| `func_800B2464` | `tint_vertex_colors` | `runtime_tints.toml` | 500 | 0 | 0 |
| `func_800B2464` | `tint_vertex_colors` | `runtime_tints.toml` | 500 | 0 | 0 |
| `func_800B2540` | `set_vertex_colors` | `runtime_tints.toml` | 500 | 0 | 0 |
| `func_800B25D8` | `recolor_from_palette` | `runtime_tints.toml` | 503 | 0 | 0 |
| `func_801040D0` | `BonePose::identity (static buffer)` | `runtime_identity.toml` | 50 | 0 | 0 |

## Design

- **The data keeps its shape, the pointers go.** A pose is `BonePose { Vec<PoseBone> }` (its
  length is the original's count), an override list `BoneOverrideList` with a `Vec` of
  entries (the capacity stays a number: a full list ignores an `add`, as the original does),
  a bone matrix list `BoneMatrixList { base, matrices, count, overrides }` with as many
  matrices as the block's capacity says (so the matrix of a bone beyond the count is the
  stored one, as in the original), the two pools of the instances `FreeListPool`s of
  `bt_core::collections` (the indices the callers hold, the growth by ten, and the order in which
  free records are handed out are the original's). The self pointers, the handle table and the
  defragmentation vanish (D-20, guide 6.6).
- **Heap and handle variants are one function.** `func_800DFC80`/`func_800DFD10`
  (`BonePose::identity`), `func_800E0960`/`func_800E09B8` (`BoneOverrideList::new`),
  `func_800ADCD0`/`func_800ADD80` (`resize_to_skeleton`), `func_800ADF98`/`func_800AE020`,
  `func_800ADF5C`/`func_800ADFE0` and the others do the same thing to the same data. The
  handle variants are verified in the adapter: the specification gives the handle table's
  four functions (`func_8001B668`, `B710`, `B754`, `B798`) as stubs, one block object per handle
  value (I18), and the adapter makes the stub calls in the original's order around the one Rust
  function and writes the block the handle names. A handle's own wrapper that returns the
  block (`func_800DFCE8`, `func_800E0A28`, `func_800AE080`) has an entry that checks the
  plumbing only (the Rust name is `(handle lookup)`): there is no Rust function to compare.
- **Calls into the renderer are traits.** `BoneMatrixEvaluator` (`func_800AE820`, the
  animation evaluation, assembly of `core2/1E88110`), `MatrixPoolWriter` (`func_80116684`, the
  fixed-point conversion of the matrices), `VertexInstanceEnvironment` (`func_800D674C` of the
  asset cache, `_glpackvtx_entrypoint_0` and `_1`) and `VertexTintEnvironment`
  (`osWritebackDCache`, `_dbpalette_entrypoint_0`). The packed vertex buffer and a loaded
  animation are opaque handles. The matrix stack the bone matrices use as scratch space is
  `bt_core::math::matrix_stack::MatrixStack`, passed in; the oracle compares what a function
  leaves on it.
- **The kernels** take slices of `bt_assets::model::N64Vertex` and a small struct for the part
  of the effect's state that each reads; the Rust function writes the fields the original
  writes and leaves the others of the destination vertex alone.
- **Pools.** The first record creates a pool of two usable records; a full pool grows by ten
  (`heap_realloc`, the old block freed); the last erased record frees the pool and the global
  becomes NULL again. The adapter reproduces the heap events: the new block's bytes (the old
  bytes, which the served heap copies, with the pool written over them), the free of the old
  block, and the frees of the vertex copies in the order of the releases.

## What the oracle compares

The state words are the matrix stack (the block of 31 matrices and its pointer, as in
`bt_core::math::matrix_stack`), the three globals of the instances (one block of the layout
`Pools`) and the static pose. Every other structure is an object of the case (I2) whose
pointer fields refer to other objects: a pose's header to its bones, a list's header to its
entries or to an override list, a pool's header-less block to the vertex copies and the packed
blobs; the adapter reads the fields into the Rust types, calls the port and writes every field
back, also after a panic. After the call the whole byte image of every object, the return
value, the log of the stub calls, the heap's allocations (with the bytes of each block) and
frees, and how the call ended are compared bit for bit.

Specification choices that a reviewer should know:

- **The blocks the harness cannot name.** A heap block's bytes are compared raw, so a pointer
  *inside* a new block must be the address the served heap handed out (the adapter knows the
  heap's layout: blocks from `HEAP_BASE`, each rounded up to 8 bytes) or a fixed word. The
  specifications that grow or create a pool (`runtime_instances_full.toml`,
  `runtime_instances_empty.toml`) therefore have no pointer to an object of the case in the old
  pool, and the pack stub returns the fixed address `0x80300000`; the others (with pointers to
  vertex copies and packed blobs) never make a new pool block.
- **Dead bytes.** A released instance record keeps its two copy pointers in the original (the
  link of the free list overwrites the first two bytes of the first one). A pointer to an
  object of the case has an address whose low half the adapter cannot know, so a released
  instance has no first copy in the specification (`'second'` instances: copy 0 NULL, copy 1
  set); the adapter leaves the dead bytes as the original leaves them (A, below). A pool that
  the original frees keeps what the releases wrote into it; the adapter rebuilds that image
  (the instances erased in order, the variants released on a copy of the pool with one more
  record in use so that it is not freed) before it records the free.
- **The order of the heap events** is derived by the adapter per function (the instances'
  copies in the order of the releases, then the instance pool, then the variant pool); the
  layouts keep a variant that instances use from being erased before the last one, so the pool
  free cannot come earlier (A).
- **State of a record that was just taken.** The pool hands out a record without filling it
  in (`func_80100690`, `func_801006E0`); the record keeps its old link bytes, and the adapter
  does too, which the oracle confirms for the standalone calls. `func_80100D24` stores every
  field.

## Mutation check

Each change is one line of the module's non-test code (a comparison, an operator, a constant, a
negation, a deleted statement, a boolean connective), chosen by a fixed-seed sample (`scripts/mutate.py`);
the oracle runs the entries of that module's functions against it.

| Module | Caught | Survived | Does not build |
|---|---:|---:|---:|
| `bone_matrices.rs` | 39 | 6 | 1 |
| `bone_overrides.rs` | 50 | 5 | 0 |
| `bone_pose.rs` | 33 | 1 | 3 |
| `mesh_kernels.rs` | 48 | 0 | 2 |
| `vertex_instances.rs` | 63 | 9 | 8 |
| `vertex_tints.rs` | 14 | 0 | 0 |
| total | 247 | 21 | 14 |

Survivors (the analysis follows):

- `bone_matrices.rs` line 258 [delete] overrides.free();  ==>  // mutant: statement removed
- `bone_matrices.rs` line 266 [lt] if self.matrices.len() < count {  ==>  if self.matrices.len() <= count {
- `bone_matrices.rs` line 300 [const] &self.matrices[usize::try_from(bone).expect("a bone index is -1 or more")]  ==>  &self.matrices[usize::try_from(bone).expect("a bone index is -2 or more")]
- `bone_matrices.rs` line 437 [const] [usize::try_from(joint.parent).expect("a parent index is -1 or more")];  ==>  [usize::try_from(joint.parent).expect("a parent index is -2 or more")];
- `bone_matrices.rs` line 457 [const] let mut all = Vec::with_capacity(self.count + 1);  ==>  let mut all = Vec::with_capacity(self.count + 2);
- `bone_matrices.rs` line 513 [const] if Self::count_or(Some(self), 1) == 0 {  ==>  if Self::count_or(Some(self), 2) == 0 {
- `bone_overrides.rs` line 210 [const] entries: Vec::with_capacity(usize::try_from(capacity).unwrap_or(0)),  ==>  entries: Vec::with_capacity(usize::try_from(capacity).unwrap_or(1)),
- `bone_overrides.rs` line 218 [delete] list.reset();  ==>  // mutant: statement removed
- `bone_overrides.rs` line 265 [lt] usize::from(bone) < BONE_SET_CAPACITY,  ==>  usize::from(bone) <= BONE_SET_CAPACITY,
- `bone_overrides.rs` line 329 [lt] if weight < 0.0 {  ==>  if weight <= 0.0 {
- `bone_overrides.rs` line 350 [lt] if weight < 0.0 {  ==>  if weight <= 0.0 {
- `bone_pose.rs` line 151 [delete] pose.reset_to_identity();  ==>  // mutant: statement removed
- `vertex_instances.rs` line 344 [delete] drop(copy);  ==>  // mutant: statement removed
- `vertex_instances.rs` line 419 [delete] self.release_pending(env);  ==>  // mutant: statement removed
- `vertex_instances.rs` line 420 [delete] self.release_pending(env);  ==>  // mutant: statement removed
- `vertex_instances.rs` line 421 [const] let mut id = 1;  ==>  let mut id = 2;
- `vertex_instances.rs` line 428 [delete] self.release_instance(id, env);  ==>  // mutant: statement removed
- `vertex_instances.rs` line 430 [const] id += 1;  ==>  id += 2;
- `vertex_instances.rs` line 430 [inc] id += 1;  ==>  id += 2;
- `vertex_instances.rs` line 450 [const] if i32::from(pool.capacity()) < 2 {  ==>  if i32::from(pool.capacity()) < 3 {
- `vertex_instances.rs` line 450 [lt] if i32::from(pool.capacity()) < 2 {  ==>  if i32::from(pool.capacity()) <= 2 {

Analysis of the 21 survivors (247 caught, 21 survived, 14 do not build; 282 mutants):

- Equivalent (11): `BonePose::identity` calls `reset_to_identity` on a pose that is the identity already;
  `BoneOverrideList::new` calls `reset` on an empty list; `Vec::with_capacity(..unwrap_or(1))`,
  `with_capacity(count + 2)` and the numbers in the `expect` messages change no value;
  `BoneMatrixList::free` drops the override list, whose `free` is empty; `grow_to` with `<=` resizes
  to the same length; `count_or(Some(self), 2)` ignores its default for a list; `drop(copy)` after
  `take` is the drop itself.
- Pool capacity below 3 (2 mutants, `release_pending`'s test `capacity < 2`): `freelist_new(0xC, 2)`
  makes three slots and a pool never shrinks, so capacity 2 or less cannot occur. Equivalent in
  practice.
- Gap that stays, by design of the adapter (5 mutants in `free_all`: the two `release_pending`
  passes, the loop start at 2, the step of 2, the release call): the heap events of a release
  (the frees of the copies in their order, the image of a freed pool) are derived by the adapter
  from the original's rules, not observed from the port, and the layouts make every instance the
  loop skips either released by a pass or, with the loop broken, by nothing the oracle sees. The
  `release_pending` entry and `release_instance` through it are compared, and unit tests cover
  `free_all`. A better oracle would let the port report what it released.
- Gap in a rare combination (2 mutants, `weight < 0.0` as `<=` in `apply_scales` and
  `apply_translations`): a weight of 0 takes the blend branch and adds a signed zero, which differs
  from the unchanged value only for a component that is -0.0 and a weight of exactly 0. The
  specials now include -0.0 for those inputs (it did not close the gap: the combination is too rare
  for 500 cases). Accepted.
- Gap closed by a unit test (1 mutant): `bone <= BONE_SET_CAPACITY` (bone 128 is the panic; the spec
  keeps bones below 128 because the original writes behind the set): `a_bone_past_the_set_panics`.



## Findings

- **[G, latent]** `func_800E0AFC`, `func_800E0B8C`, `func_800E0C20`: a bone of 128 or more
  writes a word behind the four-word set of bones, into the first entries of the list. The
  port panics (`BONE_SET_CAPACITY`). The game's skeletons have at most 109 bones.
- **[G, latent]** `func_800ADD80`, `func_800AE1E8`, `func_800AE290`, `func_800AE40C`,
  `func_800ADFE0`: a handle of 0 gives NULL from `func_800AE080` and the function writes or reads
  through it. The port has no handles; the callers hold the handle of a list they made.
- **[G, latent]** `func_80100938`, `func_801007B8`: the reference count is a byte with no
  check; a release at 0 wraps to 255 and the record is never freed. The port wraps too.
- **[G, latent]** The getters, setters, blend and copy of a pose, and the matrix builds, index
  by bone id or parent without a bound. The port panics outside the pose or the block.
- **[D]** `func_800AE708` calls `func_800AE0B8()` without an argument (K&R); `$a0` still holds
  the list. The port passes the list. The oracle compares it (the count is read from the same
  word).
- **[D]** `func_800ED7F8` is a *rotation* about the centre of the bounding box (the angle
  goes to `func_800EF9A8`, the rotation about Z, in degrees), not a 2D scale; its
  `scale_from` and `scale_to` are angles. The mapping's rust_notes (`Scale2D`) and the
  controller's mode names need the same correction. The port names it
  `rotate_vertices_about_center`.
- **[D]** `func_801007B8` types its tint `u8 *`; it is `s32[3]` (`IntRgb`), as `func_8010072C` and
  `func_800F2F20` read it. `func_80100690` and `func_801006E0` take the address of the caller's
  `s32` as an `s32`.
- **[D]** `func_800AE6BC` calls `func_800E0A28(handle, handle)` and `func_800ADF5C` calls
  `func_800E0A50` with three arguments; both callees take one. `func_800DFFDC` writes a
  four-float quaternion into a three-float local (an `s32 pad` absorbs the fourth) and has no
  `return`; `func_800E0CB4` has a dead second test for `-1.0`.
- **[D]** The bit field `unk_17 : 1` that `func_80100D24` sets on a vertex list copy is the low
  bit of the count word at `+0x16` (the count is the word halved).
- **[Q]** What the flag in the low bit of a copy's count word marks (a private copy that the
  renderer must write back to the RDP?); `bt_assets::model::VertexList` has no way to set it
  (`retarget.md` asks for one; the port builds the flagged copy through `to_bytes` and `parse`).
- **[Q]** The animation evaluation `func_800AE820` (`core2/1E88110`, a non-C unit the mapping
  gives to `bt_render::model`) and the conversion `func_80116684` are the renderer part (w5)
  or nobody's yet; the traits `BoneMatrixEvaluator` and `MatrixPoolWriter` say what the port asks
  of them.
- **[Q]** The counter of unique animation ids `D_80135A68` is 0 until `func_80100B3C` runs; is
  `func_80100F0C` ever called before the map load has reset it? The port starts at 0 and does
  not guess.
- **[A]** The pose, override and matrix functions panic for an index, bone id or parent outside
  the data (the original reads or writes past it); the specifications keep them inside. A
  negative bone count of a skeleton is not reachable and the port rejects it.
- **[A]** The handle variants are verified through stubs of the handle table that the adapter
  calls in the original's order; the data effect is compared, the table itself is not
  ported (D-20). A function that only returns the block (`func_800DFCE8`, `func_800E0A28`,
  `func_800AE080`) is compared as plumbing.
- **[A]** The dead pointers of a released instance (see above), the order of the heap
  events for the layouts of the specifications, and the new block's raw addresses (computed
  from the served heap's rule) are assumptions of the adapter that the oracle confirms for the
  cases it runs.
- **[A]** `func_800AE598`'s stub log holds the pointer, the destination, the count and the
  list; the matrices the port hands to the pool's writer are compared in the adapter (an
  assertion), not in the log.
- **[A]** `func_800DFD64` and `func_800DFEA8` read and write by the destination's (or the
  source's) count and index the other pose without a check. `BonePose::blend` takes the length
  of the destination; the sources must be as long.
- **[A]** The oracle does not see the difference between zeroes and stale link bytes in a free
  pool record whose payload the layouts fix at zero.
- **[B-10]** `BonePose::blend`, `BonePose::set_rotation_from_euler`, `BoneOverrideList::apply_rotations`,
  `apply_scales` and `apply_translations` have `b10` switched off with the reason in the
  specification (the rows are in `deviations_sec5.md`): the divergence is the known subnormal
  flush, with all of the others' B-10 specials on (the spec's inputs of the kernels, the
  tints, the instances and the matrices carry no float inputs with bounds). Latent for all of
  them.
- **[E]** The equivalence decisions are in the module docs (heap and handle variants, the
  override list owned by the matrix list, the growth of a matrix list, the kernels' conversions,
  the pools' links).

## Decisions a reviewer should check

1. `BoneOverrideList::add(kind, ...)` is one function for the three originals (guide 6.7); the
   specification keeps one entry per original.
2. `BoneMatrixList::count_or(list, missing)` is the one function of `func_800AE0B8`
   (`missing` 1), `func_800AE0D0` (0) and the two handle variants; a missing list is an
   `Option`.
3. `BoneMatrixList::build_from_pose` and `build_from_pose_scaled` are two methods on one private
   routine (the scale is the only difference).
4. `translate_vertices` (with `Easing`) and `offset_vertices` (with `Axis`) merge two originals
   each.
5. The rotation kernel is named for what it does, not for the decompilation's name.
6. The Rust types `PoseBone` and `BoneOverrideEntry` are named to match the catalogue
   (`BoneTransform` of `bt_assets::anim` is another type).
7. The mapping targets of the eight functions without a counterpart (`retarget.md`).
8. The instance spec's shapes (the five files) and what they cannot cover (above).

## Additions to the foundation

None: no function writes a display list, so `gfx/display_list.rs`, `address.rs`, `modes.rs`,
`combine.rs` and `gbi.rs` are unchanged.

## Open questions

See the [Q] findings; they are in the TUs' `open_questions` (the mapping fragment).
