//! `world::mesh_fx::vp::glow` (TU `overlays/vp/glow.c`): the glow, a brightness that goes back and forth between 0.3 and
//! 1.0 at a speed the effect's id gives, scaling the colours of the groups it keys.
//!
//! | Original | Rust |
//! |---|---|
//! | `vpglow_entrypoint_0` | [`new_glow`] |
//! | `vpglow_entrypoint_1` | [`release_vertex_effect`](super::release_vertex_effect) |
//! | `vpglow_entrypoint_2` | [`update_glow`] |
//! | `vpglow_entrypoint_3` | [`scale_colors_in_place`](super::scale_colors_in_place) |
//!
//! # Equivalence decisions
//!
//! - **The speed is computed in `f32`**: `((id % 100) as f32 + 1.0) * 0.01`, the remainder as the original's `int`
//!   remainder (it has the sign of the id).

use super::{VertexEffectRecord, VertexEffectSection, keyed_groups, mark_dirty};

/// The value at the start.
const START_VALUE: f32 = 0.5;
/// The value's limits: it turns at the upper one (reaching it) and the lower one (falling below it).
const LIMITS: (f32, f32) = (0.3, 1.0);

/// The state of a glow.
#[derive(Clone, Debug, PartialEq)]
pub struct VertexGlow {
    /// The brightness.
    pub value: f32,
    /// The change per unit of time; its sign flips at a limit.
    pub speed: f32,
    /// The groups the record keys, in order.
    pub groups: Vec<i16>,
}

/// A glow over the groups the record keys, with the speed of the record's id.
#[doc(alias = "vpglow_entrypoint_0")]
pub fn new_glow(section: &VertexEffectSection, record: &VertexEffectRecord) -> VertexGlow {
    VertexGlow {
        value: START_VALUE,
        speed: ((record.id % 100) as f32 + 1.0) * 0.01,
        groups: keyed_groups(record, section.groups.len()),
    }
}

/// Moves the value, turns it at a limit and marks its groups dirty.
#[doc(alias = "vpglow_entrypoint_2")]
pub fn update_glow(frame_time: f32, glow: &mut VertexGlow, section: &mut VertexEffectSection) {
    glow.value += glow.speed * frame_time;
    if glow.value >= LIMITS.1 {
        glow.value = LIMITS.1;
        glow.speed = -glow.speed;
    } else if glow.value < LIMITS.0 {
        glow.value = LIMITS.0;
        glow.speed = -glow.speed;
    }
    mark_dirty(section, &glow.groups);
}
