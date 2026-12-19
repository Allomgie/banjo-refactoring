use bt_game_core::world::manager::MapId;
use bt_game_core::world::transit::warp_request;

use crate::world::World;

/// `func_800A7990`. Rule (D-1): the original hands the map as an `int` and the root keeps its low halfword
/// (`warp_request`'s module doc, [E]); the port's `MapId` is that halfword, so the cast keeps the low 16 bits.
pub(in crate::world) fn request_warp(world: &mut World, map: i32, exit: i32, transition: i32) {
    warp_request::request_warp(world, MapId(map as u16), exit, transition);
}
