use crate::world::World;
use bt_game_core::subsystems::progress::GameFlag;

/// `func_800DA544`. Rule: i32 to u16 as C converts (`as`); GameFlag wraps u16.
pub(in crate::world) fn set_progress_flag(world: &mut World, flag: i32) {
    world.progress.flags.set(GameFlag(flag as u16));
}

/// `func_800DA298`. Rule: i32 to u16 as C converts (`as`); GameFlag wraps u16.
pub(in crate::world) fn progress_flag(world: &mut World, flag: i32) -> bool {
    world.progress.flags.get(GameFlag(flag as u16))
}

/// `func_800EA05C`. Rule: MapId unwraps to u16; u16 widens to i32.
pub(in crate::world) fn current_map(world: &mut World) -> i32 {
    i32::from(world.manager.current_map().0)
}

/// `func_800D70D0(1)`. Rule (D-11): the trait's name stands for the original's argument: 1 counts a holder.
pub(in crate::world) fn hold_last_asset(world: &mut World) {
    world.assets.cache.aged.adjust_holds_of_last(true);
}

/// `func_800D71F4(1)`. Rule (D-11): 1 pins.
pub(in crate::world) fn pin_last_asset(world: &mut World) {
    world.assets.cache.aged.adjust_pins_of_last(true);
}

/// `func_800D721C(id, 0)`. Rule (D-11): 0 takes the pin away.
pub(in crate::world) fn unpin_asset(world: &mut World, id: i32) {
    let _ = world.assets.cache.aged.adjust_pins_of(id, false);
}

/// `func_800D70F8(id, 0)`. Rule (D-11): 0 takes the holder away.
pub(in crate::world) fn release_asset(world: &mut World, id: i32) {
    let _ = world.assets.cache.aged.adjust_holds_of(id, false);
}
