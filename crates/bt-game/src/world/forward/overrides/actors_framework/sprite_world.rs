use crate::world::World;

/// `func_800E24C0`. Rule: bool to u32.
pub(in crate::world) fn set_sprite_distance_fade(world: &mut World, on: bool) {
    world.render.sprites.set_fade_enabled(u32::from(on));
}

/// `func_800E24F8`. Rule: u8 widens to i32.
pub(in crate::world) fn set_sprite_colour(world: &mut World, r: u8, g: u8, b: u8) {
    world
        .render
        .sprites
        .set_primitive_color(i32::from(r), i32::from(g), i32::from(b));
}

/// `func_800E257C`. Rule: u8 widens to i32.
pub(in crate::world) fn set_sprite_alpha(world: &mut World, alpha: u8) {
    world.render.sprites.set_alpha(i32::from(alpha));
}
