//! The player's marker (`PlayerMarker`) and its handlers.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/collision_contact.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the block's getters and the setter (`func_8008E92C`,
//! `func_8008E938`, `func_8008E9A0`, `func_8008E9AC`) and the two functions that switch the marker's
//! collision bit (`func_8008E944`, `func_8008E95C`); the rest is the plan's rest.

use crate::actors::framework::markers::{MarkerId, Markers};
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::{PlayerSlot, PlayersState};

/// T1. The player's marker (+0x0C).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerMarker {
    pub marker: Option<MarkerId>,
    pub carried_item: i32,
    pub sphere_radii: [i32; 3],
    pub hit_sphere: Option<u8>,
}

impl PlayerMarker {
    /// The sphere of the hit being handled; `None` when no hit is being handled (the original's -1;
    /// `func_8008E92C`).
    #[doc(alias = "func_8008E92C")]
    pub fn hit_sphere(&self) -> Option<u8> {
        self.hit_sphere
    }

    /// The framework's marker that stands for the player (`func_8008E938`).
    #[doc(alias = "func_8008E938")]
    pub fn marker(&self) -> Option<MarkerId> {
        self.marker
    }

    /// Stores the item the player carries (`func_8008E9A0`).
    #[doc(alias = "func_8008E9A0")]
    pub fn set_carried_item(&mut self, item: i32) {
        self.carried_item = item;
    }

    /// The item the player carries (`func_8008E9AC`).
    #[doc(alias = "func_8008E9AC")]
    pub fn carried_item(&self) -> i32 {
        self.carried_item
    }
}

impl PlayerMarker {
    /// Sets or clears the collidable bit (bit 9 of the flags) of the player's marker in the pool
    /// (the body of `func_8008E944` and `func_8008E95C`).
    ///
    /// # Panics
    ///
    /// If the player has no marker: the original reads the marker's flags through the block's first
    /// word, which is NULL until the lifecycle makes the marker (glitch candidate: a NULL read).
    pub fn set_collidable(&self, markers: &mut Markers, collidable: bool) {
        let marker = self.marker.unwrap_or_else(|| {
            panic!("the player has no marker to switch the collision of (the original reads through NULL)")
        });
        markers.get_mut(marker).packed.set_collidable(collidable);
    }
}

/// Makes the player's marker not collidable: clears bit 9 of its flags (`func_8008E944`).
///
/// # Panics
///
/// If the player has no marker (see [`PlayerMarker::set_collidable`]).
#[doc(alias = "func_8008E944")]
pub fn disable_marker_collision<W: PlayersState + ActorWorld>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player).marker;
    block.set_collidable(world.markers_mut(), false);
}

/// Makes the player's marker collidable: sets bit 9 of its flags (`func_8008E95C`).
///
/// # Panics
///
/// If the player has no marker (see [`PlayerMarker::set_collidable`]).
#[doc(alias = "func_8008E95C")]
pub fn enable_marker_collision<W: PlayersState + ActorWorld>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player).marker;
    block.set_collidable(world.markers_mut(), true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_sets_and_clears_bit_nine_of_the_markers_flags() {
        let mut markers = Markers::default();
        let block = PlayerMarker {
            marker: Some(MarkerId(7)),
            ..PlayerMarker::default()
        };
        block.set_collidable(&mut markers, true);
        assert_eq!(markers.get(MarkerId(7)).packed.0, 0x200);
        assert!(!markers.get(MarkerId(6)).packed.collidable());
        block.set_collidable(&mut markers, false);
        assert_eq!(markers.get(MarkerId(7)).packed.0, 0);
    }

    /// A world with a player in slot 2 that owns the marker 5 (step K0-E: the wrappers
    /// `func_8008E944` and `func_8008E95C` are reachable now that a player can be built).
    fn world_with_marker(marker: Option<MarkerId>) -> crate::actors::player::test_world::TestWorld {
        use crate::actors::player::{Player, PlayerSlot};
        let mut world = crate::actors::player::test_world::TestWorld::default();
        let mut player = Player::new(PlayerSlot(2));
        player.marker.marker = marker;
        world.players.slots[2] = Some(Box::new(player));
        world
    }

    #[test]
    fn the_world_switches_disable_and_enable_the_players_marker() {
        let mut world = world_with_marker(Some(MarkerId(5)));
        enable_marker_collision(&mut world, PlayerSlot(2));
        assert!(world.markers().get(MarkerId(5)).packed.collidable());
        assert!(!world.markers().get(MarkerId(4)).packed.collidable());
        disable_marker_collision(&mut world, PlayerSlot(2));
        assert!(!world.markers().get(MarkerId(5)).packed.collidable());
        enable_marker_collision(&mut world, PlayerSlot(2));
        enable_marker_collision(&mut world, PlayerSlot(2));
        assert_eq!(world.markers().get(MarkerId(5)).packed.0, 0x200);
    }

    #[test]
    #[should_panic(expected = "the player has no marker to switch the collision of")]
    fn the_world_switch_of_a_player_without_a_marker_panics() {
        disable_marker_collision(&mut world_with_marker(None), PlayerSlot(2));
    }

    #[test]
    #[should_panic(expected = "the player has no marker to switch the collision of")]
    fn a_player_without_a_marker_reads_through_null() {
        PlayerMarker::default().set_collidable(&mut Markers::default(), true);
    }

    #[test]
    fn the_getters_hand_out_the_blocks_words() {
        let mut block = PlayerMarker {
            hit_sphere: Some(2),
            ..PlayerMarker::default()
        };
        block.set_carried_item(-5);
        assert_eq!(block.carried_item(), -5);
        assert_eq!(block.hit_sphere(), Some(2));
        assert_eq!(block.marker(), None);
    }
}
