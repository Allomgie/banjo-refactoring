//! The queries on a player (anchors, movement and medium class, heights).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/queries.md` fills it in
//! its own step. Wave 4c's step K0-E adds [`Player::active`] (`func_800F4244`), which K0-a
//! deferred for want of a constructible player; the rest of the queries are later steps'.

use crate::actors::player::Player;
use bt_core::math::vec3::{self, Vec3};
use bt_render::animation::AnimationEvaluator;

impl<W: AnimationEvaluator> Player<W> {
    /// Whether the player is in play: the word `func_800F44DC` stored, as it is \[O1: any `int`\].
    #[doc(alias = "func_800F4244")]
    pub fn active(&self) -> i32 {
        self.active
    }

    /// Where the player is (`func_800F3BB0`; the original is K&R and passes both its arguments
    /// on to the position's getter, which copies the point into the second).
    #[doc(alias = "func_800F3BB0")]
    pub fn position(&self) -> Vec3 {
        self.position.get()
    }

    /// The player's pitch, yaw and roll, in degrees (`func_800F3E84`).
    #[doc(alias = "func_800F3E84")]
    pub fn rotation(&self) -> Vec3 {
        Vec3::new(self.pitch.get(), self.yaw.get(), self.roll.get())
    }

    /// Where the player will be once the pending displacement is applied (`func_800F4200`: the
    /// position and the displacement summed; the original declares an `int` and returns nothing,
    /// no caller reads it).
    #[doc(alias = "func_800F4200")]
    pub fn next_position(&self) -> Vec3 {
        let mut next = Vec3::ZERO;
        vec3::add(&mut next, &self.position.get(), &self.position.pending());
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::PlayerSlot;
    use crate::actors::player::test_world::TestWorld;

    #[test]
    fn a_new_player_is_not_in_play() {
        let player = Player::<TestWorld>::new(PlayerSlot(2));
        assert_eq!(player.active(), 0);
    }

    #[test]
    fn the_word_is_handed_out_as_it_is() {
        let mut player = Player::<TestWorld>::new(PlayerSlot(0));
        for word in [0, 1, 2, -1, i32::MAX, i32::MIN] {
            player.active = word;
            assert_eq!(player.active(), word);
        }
    }
}
