//! The queries on a player (anchors, movement and medium class, heights).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/queries.md` fills it in
//! its own step. Wave 4c's step K0-E adds [`Player::active`] (`func_800F4244`), which K0-a
//! deferred for want of a constructible player; the rest of the queries are later steps'.

use crate::actors::player::api::PlayerWorld;
use crate::actors::player::state_machine::state_class;
use crate::actors::player::states::PlayerStatesWorld;
use crate::actors::player::{
    MediumClass, MovementClass, Player, PlayerFlagId, PlayerSlot, PlayerStateId,
    PlayerStateTimerId, PlayersState, ShoesMode, StateClass, StateTraits, TransformationId,
};
use bt_core::math::vec3::{self, Vec3};
use bt_render::animation::AnimationEvaluator;

/// The state trait of the states the shoes' modes 3 to 5 change the movement in.
const WEARS_SHOES: StateTraits = StateTraits(0x80);
/// The state trait of the states that count as in the air (`medium_class`; the traits 1 and this).
const AIRBORNE: StateTraits = StateTraits(0x40000);
/// The state timer that runs while a mode's move is held (`movement_class`).
const MOVE_TIMER: PlayerStateTimerId = PlayerStateTimerId(3);
/// The movement classes the state lists name without a meaning of their own (N1).
const FROM_LIST_2: MovementClass = MovementClass(2);
const FROM_LIST_3: MovementClass = MovementClass(3);
const FROM_LIST_8: MovementClass = MovementClass(8);

/// How the player moves (`func_800F3ED0`): the first test that holds decides. In this order: the
/// transforming flag (0x1B) and the first-person flag (0x17); the state's class (fly, the packs,
/// wading boots, climb); flag 9; the shoes' modes 3, 4 and 5 under the shoes' trait; the states of
/// the lists (the timer 3 chooses between 6 and 8 for the last list); else the player's attack
/// (anything but none: attacking) or none.
///
/// The original reads the state's class once per test; the getter is pure.
///
/// # Panics
///
/// For a state beyond the state table (as the getter does).
#[doc(alias = "func_800F3ED0")]
pub fn movement_class<W: PlayersState + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> MovementClass {
    let block = world.player(player);
    let state = block.state.current();
    let table = &world.players().state_table;
    if block.flags.get(PlayerFlagId::TRANSFORMING) != 0 {
        return MovementClass::TRANSFORMING;
    }
    if block.flags.get(PlayerFlagId::FIRST_PERSON_VIEW) != 0 {
        return MovementClass::FIRST_PERSON;
    }
    let class = state_class(table, state);
    if class == StateClass::FLY {
        return MovementClass::FLYING;
    }
    if class == StateClass::SACK_PACK {
        return MovementClass::SACK_PACK;
    }
    if class == StateClass::SHACK_PACK {
        return MovementClass::SHACK_PACK;
    }
    if class == StateClass::WADING_BOOTS {
        return MovementClass::WADING_BOOTS;
    }
    if class == StateClass::CLIMB {
        return MovementClass::CLIMBING;
    }
    if block.flags.get(PlayerFlagId(9)) != 0 {
        return MovementClass::FLAG_9;
    }
    if block.state.current_has(table, WEARS_SHOES) {
        match block.shoes.mode() {
            ShoesMode::TURBO_TRAINERS => return MovementClass::SHOES_3,
            ShoesMode::CLAW_CLAMBER_BOOTS => return MovementClass::SHOES_4,
            ShoesMode::SPRINGY_STEP_SHOES => return MovementClass::SHOES_5,
            _ => {}
        }
    }
    match state.0 {
        0xE | 0x34 | 0x3C | 0x3F | 0x41 | 0x44 | 0x120 => MovementClass::FLAG_9,
        0x1A..=0x1E | 0xA4 | 0xA5 => FROM_LIST_3,
        0x8 | 0x15..=0x17 | 0x45 => {
            if block.state_timers.is_active(MOVE_TIMER) {
                MovementClass::SHOES_3
            } else {
                FROM_LIST_8
            }
        }
        0xB => FROM_LIST_2,
        _ if world.attack_on(player, None).0 != 0 => MovementClass::ATTACKING,
        _ => MovementClass::NONE,
    }
}

/// Whether the player is in the air or under water (`func_800F40EC`). A submarine out of the
/// water, or less than 50 under the surface, is on the ground; then the traits decide: 1 or
/// 0x40000: in the air; the jump state: in the air as the jump's answer says; the trait 2: under
/// water; else on the ground.
///
/// # Panics
///
/// For a state beyond the state table (as the getter does).
#[doc(alias = "func_800F40EC")]
pub fn medium_class<W: PlayersState + PlayerStatesWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> MediumClass {
    let block = world.player(player);
    let state = block.state.current();
    if block.common.transformation() == TransformationId::SUBMARINE {
        let collision = &block.collision;
        if !collision.water_found() || collision.water_height() - collision.floor_height() < 50.0 {
            return MediumClass::GROUND;
        }
    }
    let table = &world.players().state_table;
    if block.state.current_has(table, StateTraits::IN_WATER)
        || block.state.current_has(table, AIRBORNE)
    {
        return MediumClass::AIR;
    }
    if state == PlayerStateId::JUMP {
        return if world.jump_is_airborne(player) {
            MediumClass::AIR
        } else {
            MediumClass::GROUND
        };
    }
    if block.state.current_has(table, StateTraits::UNDERWATER) {
        return MediumClass::UNDERWATER;
    }
    MediumClass::GROUND
}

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
