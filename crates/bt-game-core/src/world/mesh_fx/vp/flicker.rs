//! `world::mesh_fx::vp::flicker` (TU `overlays/vp/flicker.c`): the flicker, a brightness factor that takes a random
//! walk of 0.04 per frame within 0.8 and 1.0 and scales the colours of the groups it keys.
//!
//! | Original | Rust |
//! |---|---|
//! | `vpflicker_entrypoint_0` | [`new_flicker`] (with the shared `keyed_groups`) |
//! | `vpflicker_entrypoint_1` | [`release_vertex_effect`](super::release_vertex_effect) |
//! | `vpflicker_entrypoint_2` | [`update_flicker`] |
//! | `vpflicker_entrypoint_3` | [`scale_colors_in_place`](super::scale_colors_in_place) |
//!
//! # Equivalence decisions
//!
//! - **The state is a struct**: the factor and the indices of the groups the record keys (the original's heap block of
//!   `count * 2 + 8` bytes).
//! - **The clamp's order is the original's**: the upper limit first, then the lower, each a compare and a pick, so a
//!   NaN factor stays NaN.

use super::{
    VertexEffectRecord, VertexEffectSection, VertexEffectsWorld, keyed_groups, mark_dirty,
};

/// The step of the random walk: the factor moves by a value in `-STEP..STEP`.
const STEP: f32 = 0.04;
/// The factor's limits.
const FACTOR_RANGE: (f32, f32) = (0.8, 1.0);

/// The state of a flicker.
#[derive(Clone, Debug, PartialEq)]
pub struct VertexFlicker {
    /// The brightness factor, 1.0 at the start.
    pub factor: f32,
    /// The groups the record keys, in order.
    pub groups: Vec<i16>,
}

/// A flicker over the groups the record keys.
#[doc(alias = "vpflicker_entrypoint_0")]
pub fn new_flicker(section: &VertexEffectSection, record: &VertexEffectRecord) -> VertexFlicker {
    VertexFlicker {
        factor: 1.0,
        groups: keyed_groups(record, section.groups.len()),
    }
}

/// Moves the factor and marks its groups dirty.
#[doc(alias = "vpflicker_entrypoint_2")]
pub fn update_flicker<W: VertexEffectsWorld>(
    world: &mut W,
    flicker: &mut VertexFlicker,
    section: &mut VertexEffectSection,
) {
    flicker.factor += world.secondary_float_in(-STEP, STEP);
    flicker.factor = if flicker.factor > FACTOR_RANGE.1 {
        FACTOR_RANGE.1
    } else {
        flicker.factor
    };
    flicker.factor = if flicker.factor < FACTOR_RANGE.0 {
        FACTOR_RANGE.0
    } else {
        flicker.factor
    };
    mark_dirty(section, &flicker.groups);
}
