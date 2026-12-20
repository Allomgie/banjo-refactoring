use crate::world::World;
use bt_render::particles::emitter::flag;

/// `func_800DF5D8`. Rule: u8 widens to u32.
pub(in crate::world) fn set_model_color(
    world: &mut World,
    red: u8,
    green: u8,
    blue: u8,
    alpha: i32,
) {
    world.render.draw_settings.set_env_color(
        u32::from(red),
        u32::from(green),
        u32::from(blue),
        alpha,
    );
}

/// `func_800DF830`. Rule: u8 widens to i32.
pub(in crate::world) fn set_model_mode(world: &mut World, mode: u8) {
    world.render.draw_settings.set_render_mode(i32::from(mode));
}

/// `func_800E2588`. Rule: i32 to u32 as C converts (`as`).
pub(in crate::world) fn set_sprite_mode(world: &mut World, mode: i32) {
    world.render.sprites.set_combine_mode(mode as u32);
}

/// `func_800E24B4`. Rule: i32 to u32 as C converts (`as`).
pub(in crate::world) fn set_sprite_blend(world: &mut World, blend: i32) {
    world.render.sprites.set_dither(blend as u32);
}

/// `func_800E24D8`. Rule: bool to u32.
pub(in crate::world) fn set_sprite_flag(world: &mut World, flag: bool) {
    world.render.sprites.set_keep_small(u32::from(flag));
}
