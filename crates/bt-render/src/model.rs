//! The model renderer: bone matrices, vertex instances and vertex effects.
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
//!   `core2/1EB5E70.c`. Its geometry-command interpreter and draw entry are
//!   not ported yet (`mapping/deferred.toml`).
//! - [`actor_lighting`]: the actor model lighting setup of `core2/1EE0310.c`.
//!
//! Each submodule lists its functions, the globals that became fields and its
//! equivalence decisions. The other part of this module (the bone matrices,
//! the poses, the vertex instances and the mesh-group kernels) is ported
//! separately.

pub mod actor_lighting;
pub mod anim_textures;
pub mod points;
pub mod reflection;
pub mod settings;
