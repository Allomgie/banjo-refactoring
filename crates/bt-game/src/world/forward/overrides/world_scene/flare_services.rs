use bt_core::math::vec3::Vec3;
use bt_game_core::world::scene::lens_flare::*;
use bt_game_core::world::scene::sky_layers;

use crate::world::World;

/// `func_800BFFB4`. Rule (D-10): the layer is the original's `int`, used as an index (C's conversion to unsigned).
pub(in crate::world) fn sky_point(world: &mut World, layer: i32, point: i32) -> Option<Vec3> {
    sky_layers::sky_point(world, layer as usize, point)
}

/// `func_800E2588`. Rule: i32 to u32 as C converts (`as`).
pub(in crate::world) fn set_sprite_combine_mode(world: &mut World, mode: i32) {
    world.render.sprites.set_combine_mode(mode as u32);
}
