//! The interface's functions on the main player, each its by-slot callee with the main player's slot.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g1/api_main_player.md` fills it in
//! its own step. Wave 4c's step K0-E ports the four that K0-a deferred for want of a constructible
//! roster, each the main player's slot (`func_800F54E4`) and one read of its player:
//! [`main_player_transformation`] (`func_8008FD48`), [`player_position`] (`func_8008FE68`),
//! [`main_player_rotation`] (`func_8008FF40`) and [`main_player_yaw`] (`func_80090010`).
//!
//! Equivalence decisions:
//! - The main player's slot is read from the roster as it is. Before a player is controlled the
//!   slot may be [`PlayerSlot::NONE`](crate::actors::player::PlayerSlot::NONE); the original then reads the word before the roster (0, so a
//!   NULL player) and goes on through NULL. [`PlayersState::player`] panics there, as it does for
//!   any empty slot (plan `party_roster.md` C8, P1-21).
//! - The by-slot callees are blocks' own reads (levels 1 to 3), so the four are level 3 and take
//!   no more than the roster (`PlayersState`).
//! - `func_800F5B38` (the rotation) calls `func_800F3E84`, which the queries' step ports as
//!   `Player::rotation`; until it is on main this module reads the three angles itself, in that
//!   function's order (pitch, yaw, roll).

use crate::actors::player::PlayersState;
use crate::actors::player::TransformationId;
use bt_core::math::vec3::Vec3;

/// The main player's transformation.
#[doc(alias = "func_8008FD48")]
pub fn main_player_transformation<W: PlayersState>(world: &W) -> TransformationId {
    world.player(world.players().main()).common.transformation()
}

/// Where the main player is.
#[doc(alias = "func_8008FE68")]
pub fn player_position<W: PlayersState>(world: &W) -> Vec3 {
    world.player(world.players().main()).position.get()
}

/// The main player's pitch, yaw and roll.
#[doc(alias = "func_8008FF40")]
pub fn main_player_rotation<W: PlayersState>(world: &W) -> Vec3 {
    let player = world.player(world.players().main());
    Vec3::new(player.pitch.get(), player.yaw.get(), player.roll.get())
}

/// The main player's yaw.
#[doc(alias = "func_80090010")]
pub fn main_player_yaw<W: PlayersState>(world: &W) -> f32 {
    world.player(world.players().main()).yaw.get()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::Player;
    use crate::actors::player::PlayerSlot;
    use crate::actors::player::test_world::TestWorld;

    fn world_with_main(slot: i32) -> TestWorld {
        let mut world = TestWorld::default();
        let players = world.players_mut();
        players.slots[slot as usize] = Some(Box::new(Player::new(PlayerSlot(slot))));
        players.set_main(PlayerSlot(slot));
        world
    }

    #[test]
    fn the_four_read_the_main_players_blocks() {
        let mut world = world_with_main(3);
        world.players.slots[0] = Some(Box::new(Player::new(PlayerSlot(0))));
        let main = world.player_mut(PlayerSlot(3));
        main.common.transformation = TransformationId::KAZOOIE;
        main.position.current = Vec3::new(1.0, 2.0, 3.0);
        main.pitch.angle = 10.0;
        main.yaw.angle = 20.0;
        main.roll.angle = 30.0;
        assert_eq!(
            main_player_transformation(&world),
            TransformationId::KAZOOIE
        );
        assert_eq!(player_position(&world), Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(main_player_rotation(&world), Vec3::new(10.0, 20.0, 30.0));
        assert_eq!(main_player_yaw(&world), 20.0);
    }

    #[test]
    fn another_slots_player_is_not_read() {
        let mut world = world_with_main(1);
        let other = Player::new(PlayerSlot(0));
        world.players.slots[0] = Some(Box::new(other));
        world.player_mut(PlayerSlot(0)).yaw.angle = 99.0;
        assert_eq!(main_player_yaw(&world), 0.0);
    }

    #[test]
    #[should_panic(expected = "holds no player")]
    fn without_a_player_in_the_main_slot_the_read_panics() {
        let mut world = TestWorld::default();
        world.players_mut().set_main(PlayerSlot(4));
        let _ = main_player_yaw(&world);
    }

    #[test]
    #[should_panic(expected = "outside the roster of eight")]
    fn with_no_main_slot_the_read_panics() {
        let mut world = TestWorld::default();
        world.players_mut().set_main(PlayerSlot::NONE);
        let _ = player_position(&world);
    }
}
