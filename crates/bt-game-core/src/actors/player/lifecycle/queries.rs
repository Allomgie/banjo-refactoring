//! The queries on a player (anchors, movement and medium class, heights).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/queries.md` fills it in
//! its own step. Wave 4c's step K0-E adds [`Player::active`] (`func_800F4244`), which K0-a
//! deferred for want of a constructible player; the rest of the queries are later steps'.

use crate::actors::player::Player;
use bt_render::animation::AnimationEvaluator;

impl<W: AnimationEvaluator> Player<W> {
    /// Whether the player is in play: the word `func_800F44DC` stored, as it is \[O1: any `int`\].
    #[doc(alias = "func_800F4244")]
    pub fn active(&self) -> i32 {
        self.active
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
