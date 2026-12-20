use crate::world::World;

/// `func_800DF440`. Rule: bool to i32.
pub(in crate::world) fn set_frustum_test(world: &mut World, on: bool) {
    world.render.draw_settings.set_frustum_test(i32::from(on));
}

/// `func_800DF470`. Rule: bool to i32.
pub(in crate::world) fn set_distance_fade(world: &mut World, on: bool) {
    world.render.draw_settings.set_distance_fade(i32::from(on));
}

/// `func_800DF7F8`. Rule: u16 widens to i32.
pub(in crate::world) fn set_model_override(
    world: &mut World,
    model: u16,
    first_radius: f32,
    second_radius: f32,
) {
    world
        .render
        .draw_settings
        .set_model_override(i32::from(model), first_radius, second_radius);
}

/// `func_800DF830`. Rule: u32 to i32 as C converts (`as`).
pub(in crate::world) fn set_render_mode(world: &mut World, mode: u32) {
    world.render.draw_settings.set_render_mode(mode as i32);
}

/// `func_800DF5D8`. Rule: u8 widens to u32.
pub(in crate::world) fn set_env_colour(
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
