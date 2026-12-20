use crate::world::World;

/// `func_800D73CC`. Rule: u16 widens to i32.
pub(in crate::world) fn asset_in_cache(world: &mut World, id: u16) -> bool {
    world.assets.cache.aged.contains(i32::from(id))
}

/// `func_800D62E4`. Rule: u16 widens to i32.
pub(in crate::world) fn end_asset_use(world: &mut World, id: u16) {
    world.assets.cache.aged.end_use(i32::from(id));
}

/// `func_800D70F8`. Rule: u16 widens to i32.
pub(in crate::world) fn hold_asset(world: &mut World, id: u16, hold: bool) {
    let _ = world.assets.cache.aged.adjust_holds_of(i32::from(id), hold);
}

/// `func_800D731C`. Rule: u16 widens to i32.
pub(in crate::world) fn texture_slot_of(world: &mut World, id: u16) -> u8 {
    world.assets.cache.aged.texture_slot_of(i32::from(id))
}
