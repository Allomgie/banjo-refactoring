use crate::world::World;

/// `func_800D70F8`. Rule: i16 widens to i32.
pub(in crate::world) fn hold_asset(world: &mut World, id: i16, hold: bool) {
    let _ = world.assets.cache.aged.adjust_holds_of(i32::from(id), hold);
}

/// `func_800D721C`. Rule: i16 widens to i32.
pub(in crate::world) fn pin_asset(world: &mut World, id: i16, pin: bool) {
    let _ = world.assets.cache.aged.adjust_pins_of(i32::from(id), pin);
}
