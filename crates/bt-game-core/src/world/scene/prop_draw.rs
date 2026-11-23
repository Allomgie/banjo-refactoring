//! The two draws of a prop without a marker: a model's and a sprite's
//! (`func_800BFAD0`, `func_800BFB58`, `core2/1E993C0.c`).
//!
//! Plan `g1/scene_draw.md`, T2, F12 and F13 (the rest of step
//! `rest_scene_draw`):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800BFAD0` | [`draw_model_prop`] (F12) |
//! | `func_800BFB58` | [`draw_sprite_prop`] (F13) |
//!
//! Equivalence decisions:
//!
//! * The original takes the display list and acquires the asset through the
//!   cache's wrappers `func_800BFC34` and `func_800BFC94` (each one call of
//!   `func_800D674C`, [`ModelWorld::cached_asset`]); the wrappers have no
//!   Rust item of their own.
//! * The draw's display list is not an argument of the original's
//!   `func_800DE448`; the port passes it on as [`ModelRenderWorld::draw_model`]
//!   takes it.
//! * The draw distance is [`far_distance`] (four cube edges), converted to a
//!   float for a model and left an `int` for a sprite, as the two original
//!   setters take it.
//! * The sprite's nine parameters are [`SpritePropDraw`]; the scale is the
//!   same in all three axes of the billboard's scale vector.

use super::culling::far_distance;
use crate::actors::framework::world::{ModelRenderWorld, ModelWorld, SpriteWorld};
use crate::world::spatial::GridWorld;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// T2 \[fixed\]. What a sprite prop is drawn with (the original's nine parameters).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpritePropDraw {
    pub position: Vec3,
    pub scale: f32,
    /// The sprite's asset id.
    pub sprite: u16,
    /// Per channel, how many sixteenths the colour lies below white [raw: any `int`; the low byte of the result is used].
    pub darkening: [i32; 3],
    pub flip: bool,
    pub frame: u32,
}

/// The combine mode of a sprite whose format flags have one of the bits
/// 0x800, 0x200 or 0x100.
const COMBINE_MODE_FLAGGED: u32 = 1;

/// The combine mode of every other sprite.
const COMBINE_MODE_PLAIN: u32 = 3;

/// The bits of a sprite's format flags that choose the combine mode.
const COMBINE_FLAG_BITS: u32 = 0xB00;

/// F12 \[fixed\]. Draws a model prop: the asset for this frame, the far
/// distance as the draw distance, distance fade on, render mode 1, no part
/// selectors, the asset's animated-texture slot, the draw (at the given
/// position and rotation, without an offset).
#[doc(alias = "func_800BFAD0")]
pub fn draw_model_prop<W: ModelWorld + ModelRenderWorld + GridWorld>(
    world: &mut W,
    list: &mut DisplayList,
    position: &Vec3,
    rotation: &Vec3,
    scale: f32,
    model: u16,
) {
    let asset = world.cached_asset(model);
    let distance = far_distance(world);
    world.set_draw_distance(distance as f32);
    world.set_distance_fade(true);
    world.set_render_mode(1);
    world.clear_part_selectors();
    let slot = world.texture_slot_of(model);
    world.set_anim_texture_slot(slot);
    world.draw_model(list, Some(position), Some(rotation), scale, None, asset);
}

/// F13 \[fixed\]. Draws a sprite prop: the asset, the far distance as the
/// draw distance, distance fade on, the colour (`0xFF` less sixteen times
/// the darkening, as an `int` of which the colour takes the low byte), the
/// combine mode by the sprite's format flags, the billboard.
#[doc(alias = "func_800BFB58")]
pub fn draw_sprite_prop<W: ModelWorld + SpriteWorld + GridWorld>(
    world: &mut W,
    list: &mut DisplayList,
    sprite: &SpritePropDraw,
) {
    let asset = world.cached_asset(sprite.sprite);
    let scale = Vec3 {
        x: sprite.scale,
        y: sprite.scale,
        z: sprite.scale,
    };
    let distance = far_distance(world);
    world.set_sprite_draw_distance(distance);
    world.set_sprite_distance_fade(true);
    let channel = |darkening: i32| 0xFF_i32.wrapping_sub(darkening.wrapping_mul(0x10)) as u8;
    world.set_sprite_colour(
        channel(sprite.darkening[0]),
        channel(sprite.darkening[1]),
        channel(sprite.darkening[2]),
    );
    let mode = if world.sprite_format_flags(asset) & COMBINE_FLAG_BITS != 0 {
        COMBINE_MODE_FLAGGED
    } else {
        COMBINE_MODE_PLAIN
    };
    world.set_sprite_combine_mode(mode);
    world.draw_billboard(
        list,
        asset,
        sprite.frame,
        sprite.flip,
        &sprite.position,
        &scale,
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_colour_wraps_below_zero_to_its_low_byte() {
        let channel = |darkening: i32| 0xFF_i32.wrapping_sub(darkening.wrapping_mul(0x10)) as u8;
        assert_eq!(channel(0), 0xFF);
        assert_eq!(channel(15), 0x0F);
        assert_eq!(channel(16), 0xFF);
        assert_eq!(channel(-1), 0xFF_u8.wrapping_add(0x10));
    }
}
