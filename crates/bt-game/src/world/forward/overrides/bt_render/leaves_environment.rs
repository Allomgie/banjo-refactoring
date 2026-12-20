use crate::world::World;

/// `func_800DF350`. Rule: bool to i32.
pub(in crate::world) fn model_draw_result(world: &mut World) -> i32 {
    i32::from(world.render.draw_settings.visible())
}
