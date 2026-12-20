use bt_game_core::actors::player::api::main_player;

use crate::world::World;

/// `func_80090128`. Rule (D-2): the original answers `int` 0 or 1, the trait asks for a `bool`: non-zero is true.
pub(in crate::world) fn main_player_present(world: &mut World) -> bool {
    main_player::main_player_present(world) != 0
}

/// `func_800D73CC`. Rule: u16 widens to i32.
pub(in crate::world) fn asset_in_cache(world: &mut World, id: u16) -> bool {
    world.assets.cache.aged.contains(i32::from(id))
}

/// `func_800D70F8`. Rule: u16 widens to i32.
pub(in crate::world) fn adjust_holds_of(world: &mut World, id: u16, hold: bool) {
    let _ = world.assets.cache.aged.adjust_holds_of(i32::from(id), hold);
}

/// `func_800D62E4`. Rule: u16 widens to i32.
pub(in crate::world) fn end_asset_use(world: &mut World, id: u16) {
    world.assets.cache.aged.end_use(i32::from(id));
}

/// `func_800E4AF0`. Rule: u16 widens to i32.
pub(in crate::world) fn is_streaming(world: &mut World, id: u16) -> bool {
    world.assets.cache.streams.is_streaming(i32::from(id))
}

/// `func_800E4BB8`. Rule: u16 widens to i32.
pub(in crate::world) fn cancel_stream(world: &mut World, id: u16) {
    let _ = world.assets.cache.streams.cancel(i32::from(id));
}

/// `func_800D731C`. Rule: u16 widens to i32.
pub(in crate::world) fn texture_slot_of(world: &mut World, id: u16) -> u8 {
    world.assets.cache.aged.texture_slot_of(i32::from(id))
}

/// `func_800DF440`. Rule: bool to i32.
pub(in crate::world) fn set_frustum_test(world: &mut World, on: bool) {
    world.render.draw_settings.set_frustum_test(i32::from(on));
}
