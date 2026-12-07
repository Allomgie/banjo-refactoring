//! `world::mesh_fx::vp::scroll` (TU `overlays/vp/scroll.c`): the scroll, an offset that advances at a speed the effect's
//! id gives, wraps past 8192 and is added to the T coordinate of the vertices of the groups it keys.
//!
//! | Original | Rust |
//! |---|---|
//! | `vpscroll_entrypoint_0` | [`new_scroll`] |
//! | `vpscroll_entrypoint_1` | [`release_vertex_effect`](super::release_vertex_effect) |
//! | `vpscroll_entrypoint_2` | [`update_scroll`] |
//! | `vpscroll_entrypoint_3` | [`scroll_in_place`] |
//!
//! # Equivalence decisions
//!
//! - **The offset is stored as a halfword** (`as i16`), the value it comes from stays a float.
//! - **The T coordinate wraps** (`wrapping_add`).

use bt_assets::model::N64Vertex;
use bt_core::math::float::truncate_to_i32;

use super::{VertexEffectRecord, VertexEffectSection, keyed_groups, mark_dirty};

/// The units the speed is multiplied by per unit of time.
const SPEED_SCALE: f32 = 64.0;
/// The first offset that wraps.
const WRAP_FROM: i32 = 0x2001;
/// What a wrap subtracts from the value.
const WRAP: f32 = 8192.0;

/// The state of a scroll.
#[derive(Clone, Debug, PartialEq)]
pub struct VertexScroll {
    /// The position as a float.
    pub value: f32,
    /// The value truncated to a halfword: what the vertices get.
    pub offset: i16,
    /// The units per unit of time, before the scale.
    pub speed: f32,
    /// The groups the record keys, in order.
    pub groups: Vec<i16>,
}

/// A scroll over the groups the record keys, with the speed `id % 100`.
#[doc(alias = "vpscroll_entrypoint_0")]
pub fn new_scroll(section: &VertexEffectSection, record: &VertexEffectRecord) -> VertexScroll {
    VertexScroll {
        value: 0.0,
        offset: 0,
        speed: (record.id % 100) as f32,
        groups: keyed_groups(record, section.groups.len()),
    }
}

/// Advances the value, wraps it once it passes 8192, stores the offset and marks the groups dirty.
///
/// # Panics
///
/// Where the console stops at a float conversion ([`truncate_to_i32`]).
#[doc(alias = "vpscroll_entrypoint_2")]
pub fn update_scroll(
    frame_time: f32,
    scroll: &mut VertexScroll,
    section: &mut VertexEffectSection,
) {
    scroll.value += scroll.speed * SPEED_SCALE * frame_time;
    let mut offset = truncate_to_i32(scroll.value);
    if offset >= WRAP_FROM {
        scroll.value -= WRAP;
        offset = truncate_to_i32(scroll.value);
    }
    scroll.offset = offset as i16;
    mark_dirty(section, &scroll.groups);
}

/// Adds the offset to the T coordinate of every vertex.
#[doc(alias = "vpscroll_entrypoint_3")]
pub fn scroll_in_place(offset: i16, vertices: &mut [N64Vertex]) {
    for vertex in vertices {
        vertex.texture[1] = vertex.texture[1].wrapping_add(offset);
    }
}
