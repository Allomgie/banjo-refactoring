use crate::world::World;

/// `func_800D62E4`. Rule: u16 widens to i32.
pub(in crate::world) fn end_model_use(world: &mut World, id: u16) {
    world.assets.cache.aged.end_use(i32::from(id));
}
