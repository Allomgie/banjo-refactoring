//! The model renderer: bone matrices, vertex instances and vertex effects.
//!
//! This module has three parts: the **draw** part (the renderer and its
//! per-draw state), the **runtime** part (the data of a model while it
//! is in use) and the **effects** part (the vertex effects of the `db`
//! and `gl` overlays: palette entries, texture shift, morph targets,
//! skinning and the packed vertex colours).
//!
//! # Part "draw": the renderer and its per-draw state
//!
//! The functions of five TUs that the mapping gives to this part (decomp
//! `dd255b2`), the renderer proper and what it keeps per draw:
//!
//! - [`points`]: the model point buffer of `core2/1EB57A0.c`.
//! - [`anim_textures`]: the animated-texture slots of `core2/1EB52C0.c`.
//! - [`reflection`]: the reflection look-at of `core1/1E2B7B0.c`.
//! - [`settings`]: the per-draw settings, their setters and getters, the reset
//!   and the render-context accessors of the model renderer of
//!   `core2/1EB5E70.c`.
//! - [`geometry`]: the geometry commands of a model's nodes and the node
//!   walker of `core2/1EB5E70.c`.
//! - [`draw`]: the draw entry of `core2/1EB5E70.c` (`func_800DE498`,
//!   `func_800DE448` and the screen-space draw `func_800DF944`): it sets up
//!   one draw (the culling, the segments, the colours, the render modes, the
//!   look-at, the pose, the model matrix), starts the node walker of
//!   [`geometry`] and resets the settings.
//! - [`actor_lighting`]: the actor model lighting setup of `core2/1EE0310.c`.
//!
//! Each submodule lists its functions, the globals that became fields and its
//! equivalence decisions.
//!
//! # Part "runtime": the data of a model in use
//!
//! The runtime part keeps the data of a model while it is in use: the bone poses, the
//! overrides actors lay over them, the bone matrices, the per-actor copies of
//! the vertices and the cache of packed variants, and the per-vertex kernels
//! of the mesh effects.
//!
//! ## What the runtime part ports
//!
//! 84 functions of seven TUs (decomp `dd255b2`), by the mapping's
//! `bt_render::model` targets; 76 of them are items of the port. Each
//! submodule lists its originals, its globals that became fields and its
//! equivalence decisions:
//!
//! - [`bone_pose`]: the pose of a skeleton, `core2/1EB93C0.c` (18 functions)
//!   and the static identity pose of `core2/1EDD9C0.c` (1).
//! - [`bone_overrides`]: the procedural per-bone overrides, `core2/1EBA250.c`
//!   (15 functions).
//! - [`bone_matrices`]: the matrix list of a skinned model, `core2/1E875C0.c`
//!   (23 functions).
//! - [`vertex_instances`]: the per-actor vertex copies and the cache of tinted
//!   packed vertices, `core2/1ED9D70.c` (15 functions).
//! - [`mesh_kernels`]: the per-vertex kernels of the map mesh animator,
//!   `core2/1EC6180.c` (9 functions).
//! - [`vertex_tints`]: the vertex colour tints, `core2/1E8A670.c` (3
//!   functions).
//!
//! ## The hand-written assembly units
//!
//! Two units of hand-written assembly (no C source) belong to the model code
//! and close the seams of the runtime part:
//!
//! - [`bone_evaluation`]: `core2/1E88110` (7 functions), the matrix of every
//!   joint of a skeleton from a pose; it implements
//!   [`bone_matrices::BoneMatrixEvaluator`].
//! - [`point_transforms`] and [`matrix_pool_writer`]: `core2/1EEFCA0` (5
//!   functions), the transforms of packed normals and points and the
//!   conversion of the bone matrices to the RSP's fixed point; the latter
//!   implements [`bone_matrices::MatrixPoolWriter`] for the frame's matrix
//!   arena.
//!
//! (The third unit, `core2/1EB9DB0`, is [`crate::animation::keyframes`].)
//! The findings are in `reports/porting/bt_render/hasm.md`.
//!
//! ## What is not ported, and what changes shape
//!
//! - **The heap and the handle table.** Most of this code keeps its data in
//!   blocks of the heap or behind the handles of core1's table, which exists
//!   so that the defragmenting heap can move a block. Both are replaced by
//!   Rust ownership (D-20): a handle variant of a function does the same to
//!   the same data as its pointer variant and is the same Rust function; the
//!   functions that only turn a handle into a block (`func_800DFCE8`,
//!   `func_800E0A28`, `func_800AE080`) have no counterpart, and the
//!   functions that fix a self pointer or move a block after a
//!   defragmentation (`func_800E0018`, `func_800E0040`, `func_800E0A98`,
//!   `func_800E0AC0`, `func_800AE5F0`, `func_80100E54`) are not ported. The
//!   oracle verifies the handle variants through stubs of the handle table.
//! - **Calls into the renderer and the platform** go through small traits the
//!   functions receive (the animation evaluation
//!   [`bone_matrices::BoneMatrixEvaluator`], the matrix pool
//!   [`bone_matrices::MatrixPoolWriter`], the asset cache and the packed vertex
//!   overlay [`vertex_instances::VertexInstanceEnvironment`], the cache
//!   write-back and the palette [`vertex_tints::VertexTintEnvironment`]).
//! - **The matrix stack** the bone matrices use as scratch space is
//!   [`bt_core::math::matrix_stack::MatrixStack`], passed in.
//!
//! The findings are in `reports/porting/bt_render/model_runtime.md`.
//!
//! # Part "zones and mesh groups"
//!
//! Two submodules that serve the renderer and the mesh effects, 27 functions
//! of four overlay TUs (decomp `dd255b2`):
//!
//! - [`zones`]: the zone section of a model (boxes in model space) and the
//!   set of the zones that are active this frame, `overlays/db/zone.c` (6
//!   functions) and `overlays/gl/zone.c` (7).
//! - [`mesh_groups`]: the instance that remembers which vertices belong to a
//!   vertex group, the iteration over them with a callback, and the
//!   measurements of a group, `overlays/gl/id.c` (7) and `overlays/gl/idmake.c`
//!   (7).
//!
//! Both talk to overlays that the original reaches through the loader (`dbzone`,
//! `dbid`, `dbvtxnormal`); the port takes what they answer as arguments, a
//! trait or a closure. The findings are in
//! `reports/porting/bt_render/model_zones.md`.
//!
//! # Part "effects": the vertex effects of the overlays
//!
//! The overlays that change the vertices of a model, 15 functions of five TUs
//! (decomp `dd255b2`). The sections they read (morph, skinning and texture
//! shift) are ROM content: the functions take them parsed from the bytes of
//! the model ([`morph::MorphSection`], [`skinning::SkinningSection`],
//! [`uv_projection::ShiftSection`]).
//!
//! - [`palette`]: a colour palette entry unpacked into four channels and
//!   packed back, `overlays/db/palette.c` (2 functions).
//! - [`uv_projection`]: the planar projection of vertices into texture
//!   coordinates, `overlays/db/shift.c` (3 functions).
//! - [`morph`]: the morph targets, `overlays/db/morph.c` (6 functions).
//! - [`skinning`]: the CPU skinning of the vertex list by the bone matrices of
//!   [`bone_matrices`], `overlays/db/anim.c` (2 functions).
//! - [`vertex_instances::packed_vertices`]: the buffer of packed vertex colours
//!   of the instance cache, `overlays/gl/packvtx.c` (2 functions); it is what
//!   [`vertex_instances::VertexInstanceEnvironment::pack_vertices`] calls.
//!
//! The assembly transforms of points and normals (`func_80116568`,
//! `func_801163B0` of `core2/1EEFCA0.s`, ported in [`point_transforms`]) and
//! the scratch buffers of
//! `func_80100480` are reached through [`skinning::SkinningEnvironment`] and
//! [`skinning::ScratchBuffers`]. `section_bytes` is a private helper of the
//! three section parsers.
//!
//! The findings are in `reports/porting/bt_render/model_effects.md`.

pub mod actor_lighting;
pub mod anim_textures;
pub mod bone_evaluation;
pub mod bone_matrices;
pub mod bone_overrides;
pub mod bone_pose;
pub mod draw;
pub mod geometry;
pub mod matrix_pool_writer;
pub mod mesh_groups;
pub mod mesh_kernels;
pub mod morph;
pub mod palette;
pub mod point_transforms;
pub mod points;
pub mod reflection;
mod section_bytes;
pub mod settings;
pub mod skinning;
pub mod uv_projection;
pub mod vertex_instances;
pub mod vertex_tints;
pub mod zones;
