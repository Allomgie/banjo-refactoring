//! Enemies, and the enemy AI they share.
//!
//! The TUs this module receives are listed under `bt_game::actors::enemies` in `docs/TU_MAP.md` and
//! `docs/TU_MAP_OVERLAYS.md`. The family's list of kinds is [`enemy_kinds`].

pub mod gargoyle;
pub mod lava_hand;
pub mod stone_dart_gun;
pub mod wall_snake;

use bt_game_core::actors::framework::{KindEntry, kind::ActorId};
use gargoyle::{GargoyleWorld, gargoyle_kinds};
use lava_hand::{LavaHandWorld, lava_hand_kinds};
use stone_dart_gun::{StoneDartGunWorld, stone_dart_gun_kinds};
use wall_snake::{WallSnakeWorld, wall_snake_kinds};

/// What the kinds of the family need of the world.
pub trait EnemiesWorld: GargoyleWorld + LavaHandWorld + StoneDartGunWorld + WallSnakeWorld {}

impl<W: GargoyleWorld + LavaHandWorld + StoneDartGunWorld + WallSnakeWorld> EnemiesWorld for W {}

/// The kinds of the family, each with the actor id it is registered under (the rows of the
/// original's table of getters, `ge/markersDll.c`).
pub fn enemy_kinds<W: EnemiesWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let mut kinds = gargoyle_kinds::<W>();
    kinds.extend(lava_hand_kinds::<W>());
    kinds.extend(stone_dart_gun_kinds::<W>());
    kinds.extend(wall_snake_kinds::<W>());
    kinds
}
