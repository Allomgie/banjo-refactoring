use bt_game_core::actors::player::vitals::air::{self, WaterType};

use crate::world::World;

/// `func_800CF2D4`. Rule (D-9): the water is the original's `short`, which `WaterType` holds.
pub(in crate::world) fn enter_water(world: &mut World, water: i16) {
    air::enter_water(world, WaterType(water));
}
