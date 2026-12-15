//! `world::mesh_fx::light` (TU `id/light.c`, wave 4d, unit `l6/light`): the flickering light, a mesh effect whose brightness takes
//! a random step of up to 0.04 each frame and stays between 0.8 and 1.0, and the one item every empty release hook of the leaves
//! shares. The kernel that scales a run of vertices' colours is the glow's as well (the two TUs have the same function).
//!
//! | Original | Rust |
//! |---|---|
//! | `idlight_entrypoint_0`, `idglow_entrypoint_0` (duplicates, kernel over a run of vertices) | [`scale_colors`] |
//! | `idlight_entrypoint_1`, `idscroll_entrypoint_1`, `idglow_entrypoint_1`, `idglowa_entrypoint_2` and eight of other units (release hooks, empty functions) | [`release_nothing`] |
//! | `idlight_entrypoint_2` | [`init_light`] |
//! | `idlight_entrypoint_3` | [`update_light`] |
//!
//! The effects have no original globals; the secondary random stream is the world's.
//!
//! # Equivalence decisions
//!
//! - **The kernel converts and stores one channel after the other** (O7, by stop point): a level that does not fit an integer
//!   stops at its first nonzero channel, with the earlier channels and vertices stored ([`truncate_to_u32`] panics with a message
//!   that starts with [`bt_core::math::float::FLOAT_TRAP`]). The product is converted to an unsigned integer (a cast to `u8` of
//!   the original: a negative product becomes all ones) and stored as its low byte (`as u8`).
//! - **The update clamps the level** to 0.8 to 1.0 (the original tests the upper limit, then the lower one, and keeps a level inside
//!   as it is; the order is not observable, since the limits do not overlap).
//!
//! # Glitch candidates (DEVIATIONS §1)
//!
//! None: the effects read no block beside their own.

use super::registry::LeafKernel;
use super::water::LeafEffectsWorld;
use crate::actors::framework::world::MeshGroupsRef;
use bt_assets::model::N64Vertex;
use bt_core::math::float::truncate_to_u32;

/// The step of the brightness each frame, either way.
const STEP: f32 = 0.04;

/// The brightest the light gets.
const LEVEL_MAX: f32 = 1.0;

/// The dimmest the light gets.
const LEVEL_MIN: f32 = 0.8;

/// The data of `id/light.c` (one word).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LightEffect {
    /// +0: the brightness the kernel scales the colours by, 0.8 to 1.0 in the game.
    pub level: f32,
}

/// F1. `idlight_entrypoint_0`, `idglow_entrypoint_0` (duplicates): the kernel for a run of vertices: each colour channel of `dst`
/// is `src`'s times the level, converted to an unsigned integer, as a byte; the alpha is not touched. The level is read once; a channel is converted
/// and stored before the next.
///
/// # Panics
///
/// With a message that starts with [`bt_core::math::float::FLOAT_TRAP`] when a product does not fit an integer (the channels
/// before it are stored); when the runs are of two lengths.
#[doc(alias = "idlight_entrypoint_0")]
#[doc(alias = "idglow_entrypoint_0")]
pub fn scale_colors(level: f32, src: &[N64Vertex], dst: &mut [N64Vertex]) {
    assert_eq!(src.len(), dst.len(), "light: a run of two lengths");
    for (input, output) in src.iter().zip(dst.iter_mut()) {
        for channel in 0..3 {
            let product = truncate_to_u32(f32::from(input.color[channel]) * level);
            output.color[channel] = product as u8;
        }
    }
}

/// F6. The twelve release hooks of the leaves that release nothing (G7): `idlight_entrypoint_1`, `idscroll_entrypoint_1`,
/// `idglow_entrypoint_1`, `idglowa_entrypoint_2`, `idwater_entrypoint_2`, `idwave_entrypoint_1`, `idwibble_entrypoint_1`,
/// `idflame_entrypoint_2`, `idtwinklea_entrypoint_1`, `idflash_entrypoint_1`, `idflasha_entrypoint_2` and
/// `idflashbaddie_entrypoint_1`: empty functions.
#[doc(alias = "idlight_entrypoint_1")]
#[doc(alias = "idscroll_entrypoint_1")]
#[doc(alias = "idglow_entrypoint_1")]
#[doc(alias = "idglowa_entrypoint_2")]
#[doc(alias = "idwater_entrypoint_2")]
#[doc(alias = "idwave_entrypoint_1")]
#[doc(alias = "idwibble_entrypoint_1")]
#[doc(alias = "idflame_entrypoint_2")]
#[doc(alias = "idtwinklea_entrypoint_1")]
#[doc(alias = "idflash_entrypoint_1")]
#[doc(alias = "idflasha_entrypoint_2")]
#[doc(alias = "idflashbaddie_entrypoint_1")]
pub fn release_nothing() {}

/// F4. `idlight_entrypoint_2`: the light starts at full brightness.
#[doc(alias = "idlight_entrypoint_2")]
pub fn init_light(light: &mut LightEffect) {
    light.level = LEVEL_MAX;
}

/// F5. `idlight_entrypoint_3`: the frame's update: the brightness takes a random step (one draw of the secondary stream between
/// -0.04 and 0.04), stays at most 1.0 and then at least 0.8, and the kernel runs over the mesh group.
#[doc(alias = "idlight_entrypoint_3")]
pub fn update_light<W: LeafEffectsWorld>(
    world: &mut W,
    light: &mut LightEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let level = light.level + world.secondary_float_in(-STEP, STEP);
    light.level = level.clamp(LEVEL_MIN, LEVEL_MAX);
    world.run_leaf_kernel(groups, mesh, LeafKernel::LightScale(light));
}

#[cfg(test)]
pub(in crate::world::mesh_fx) mod tests;
