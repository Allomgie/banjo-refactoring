//! `world::mesh_fx::scroll` (TU `id/scroll.c`, wave 4d, unit `l6/light`): the texture scroll, a mesh effect that moves a mesh's
//! texture coordinate t by a growing offset (the speed comes from the effect's local id) and wraps the offset at 8192.
//!
//! | Original | Rust |
//! |---|---|
//! | `idscroll_entrypoint_0` (kernel over a run of vertices) | [`scroll_texture`] |
//! | `idscroll_entrypoint_1` (release hook, an empty function) | `light::release_nothing` (unit `l6/light`, G7) |
//! | `idscroll_entrypoint_2` | [`init_scroll`] |
//! | `idscroll_entrypoint_3` | [`update_scroll`] |
//!
//! # Equivalence decisions
//!
//! - **The offset is stored before its conversion** (O7, by stop point): [`update_scroll`] stores the new offset and then converts
//!   it for the wrap test; a value outside the integers stops there ([`truncate_to_i32`] panics with a message that starts with
//!   [`bt_core::math::float::FLOAT_TRAP`]) with the offset already stored and the texture offset not.
//! - **The wrap is one subtraction**, not a modulo: an offset above 8192 loses 8192 once.
//! - **The kernel's sum is 16 bits** (wrapping): the texture coordinate plus the effect's offset less 8192.
//!
//! # Glitch candidates (DEVIATIONS §1)
//!
//! None: the effects read no block beside their own.

use super::registry::LeafKernel;
use super::water::LeafEffectsWorld;
use crate::actors::framework::world::MeshGroupsRef;
use bt_assets::model::N64Vertex;
use bt_core::math::float::truncate_to_i32;

/// The speed's factor: the offset grows by the speed times this times the frame time.
const SPEED_SCALE: f32 = 64.0;

/// The offset's wrap point.
const WRAP: i32 = 8192;

/// The data of `id/scroll.c` (0xC bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollEffect {
    /// +0: how far the texture has scrolled, up to 8192 plus a step.
    pub offset: f32,
    /// +4: the offset as the kernel adds it (two padding bytes follow, which nothing reads).
    pub texture_offset: i16,
    /// +8: the scroll speed: the effect's local id (1 to 99).
    pub speed: f32,
}

/// F3. `idscroll_entrypoint_0`: the kernel for a run of vertices: the t coordinate of `dst` is `src`'s plus the effect's texture
/// offset less 8192, in 16 bits; the other fields stay as the destination has them.
///
/// # Panics
///
/// When the runs are of two lengths.
#[doc(alias = "idscroll_entrypoint_0")]
pub fn scroll_texture(texture_offset: i16, src: &[N64Vertex], dst: &mut [N64Vertex]) {
    assert_eq!(src.len(), dst.len(), "scroll: a run of two lengths");
    for (input, output) in src.iter().zip(dst.iter_mut()) {
        output.texture[1] = input.texture[1]
            .wrapping_add(texture_offset)
            .wrapping_sub(WRAP as i16);
    }
}

/// F7a. `idscroll_entrypoint_2`: the scroll starts at offset 0 with the local id as its speed.
#[doc(alias = "idscroll_entrypoint_2")]
pub fn init_scroll(scroll: &mut ScrollEffect, local_id: i32) {
    scroll.offset = 0.0;
    scroll.speed = local_id as f32;
}

/// F7. `idscroll_entrypoint_3`: the frame's update: the offset grows by the speed times 64 times the frame time, loses 8192 once
/// when it is above 8192 (after truncation), the texture offset is its truncation, and the kernel runs over the mesh group.
///
/// # Panics
///
/// With a message that starts with [`bt_core::math::float::FLOAT_TRAP`] when the offset does not fit an integer (the offset is
/// stored, the texture offset is not).
#[doc(alias = "idscroll_entrypoint_3")]
pub fn update_scroll<W: LeafEffectsWorld>(
    world: &mut W,
    scroll: &mut ScrollEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    scroll.offset += scroll.speed * SPEED_SCALE * world.frame_time();
    if truncate_to_i32(scroll.offset) > WRAP {
        scroll.offset -= WRAP as f32;
    }
    scroll.texture_offset = truncate_to_i32(scroll.offset) as i16;
    world.run_leaf_kernel(groups, mesh, LeafKernel::ScrollTexture(scroll));
}

#[cfg(test)]
mod tests;
