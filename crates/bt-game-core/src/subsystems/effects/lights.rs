//! `subsystems::effects::lights`: a root declared by wave 4d's step 4d-0; it holds the `pub mod` lines of the
//! files that the 4d plans fill below it, and (wave 4d, unit `l5/lights`) the one service trait the light actors and the electric
//! fence's sparks share, [`LightServices`], and the helpers for the actors' local words.

use crate::actors::framework::array::Actor;
use bt_core::math::color::IntRgb;
use bt_core::math::vec3::Vec3;
use bt_render::lighting::light_list::LightId;

pub mod demon;
pub mod fader;
pub mod halo;

#[cfg(test)]
#[path = "lights_tests.rs"]
mod tests;

/// What the light actors ask of the point light list (`bt_render::lighting::light_list`), one method per original callee that the
/// oracle replaces by a stub (R-lower, form 2). The real world forwards each to the list.
pub trait LightServices {
    /// `func_800C8A98`: takes a point light; its id.
    fn allocate_light(&mut self) -> LightId;
    /// `func_800C8CB8`: moves a light (the original's third argument is ignored by the callee).
    fn set_light_position(&mut self, light: LightId, position: &Vec3);
    /// `func_800C8D4C`: sets the inner and outer radius of a light from a pair.
    fn set_light_radii(&mut self, light: LightId, radii: [f32; 2]);
    /// `func_800C8E54`: sets the inner and outer radius of a light from two numbers.
    fn set_light_radii_pair(&mut self, light: LightId, inner: f32, outer: f32);
    /// `func_800C8E84`: colours a light from an integer vector.
    fn set_light_colour(&mut self, light: LightId, colour: &IntRgb);
    /// `func_800C8FB0`: colours a light from three channels.
    fn set_light_channels(&mut self, light: LightId, red: i32, green: i32, blue: i32);
    /// `func_800C8F64`: sets the flags of a light.
    fn set_light_flags(&mut self, light: LightId, flags: i32);
    /// `func_800C8FE0`: lights a light (1) or not.
    fn set_light_lit(&mut self, light: LightId, lit: i32);
    /// `func_800C8B84`: frees a light, back to its defaults.
    fn free_light(&mut self, light: LightId);
    /// `func_800C8800`: where a light is.
    fn light_position(&mut self, light: LightId) -> Vec3;
    /// `func_800C89A8`: the flags of a light.
    fn light_flags(&mut self, light: LightId) -> i32;
    /// `func_800C8900`: the colour of a light (black for a free one).
    fn light_colour(&mut self, light: LightId) -> IntRgb;
    /// `func_800C9128`: the map light nearest to a position; `None` where the map has none (the original
    /// answers 0).
    fn nearest_light(&mut self, position: &Vec3) -> Option<LightId>;
    /// `func_800C883C`: the inner and outer radius of a light.
    fn light_radii(&mut self, light: LightId) -> [f32; 2];
}

/// The word at `at` (a multiple of 4) of an actor's local block (+0x18), as the original's pointer-sized slot holds it.
pub(crate) fn local_word(actor: &Actor, at: usize) -> u32 {
    u32::from_be_bytes(
        actor.local_raw()[at..at + 4]
            .try_into()
            .expect("four bytes of the local block"),
    )
}

/// Stores a word at `at` of an actor's local block.
pub(crate) fn set_local_word(actor: &mut Actor, at: usize, value: u32) {
    actor.local_raw_mut()[at..at + 4].copy_from_slice(&value.to_be_bytes());
}
