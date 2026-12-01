//! The queries on a player (anchors, movement and medium class, heights).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/queries.md` fills it in
//! its own step. Wave 4c's step K0-E adds [`Player::active`] (`func_800F4244`), which K0-a
//! deferred for want of a constructible player; the rest of the queries are later steps'.
//!
//! Wave 4c's rest of `g2/queries` ports the seven originals that were still missing:
//! [`can_talk`] (`func_800F3930`, with `func_800F38A8`'s test of the classes, private),
//! [`can_talk_on_button`] (`func_800F3A78`), [`hit_sphere`] (`func_800F3B3C` and `func_800F3B90`,
//! the second asks sphere 0), [`anchor_position`] (`func_800F3BD0`) and [`is_noticeable`]
//! (`func_800F424C`).
//!
//! Equivalence decisions:
//!
//! * The classes of a talk travel as the original's word (`u32`, the interface's door); their bits
//!   are named here (the plan's `TalkClasses` is the framework kit's type already, with another
//!   purpose).
//! * `func_800F3A78` is K&R in its third argument and hands it through to `func_800F3930`: the
//!   classes of [`can_talk_on_button`] are those of [`can_talk`].
//! * `func_800F3B90` is declared `void` and leaves `func_800F3B3C`'s radius in the result register:
//!   it is [`hit_sphere`] of sphere 0, vector and radius.
//! * `func_800F9184` is asked once by [`can_talk`] and refuses on a non-zero answer: it is
//!   [`Party::talk_allowed`](crate::actors::player::party::Party::talk_allowed), whose name is the
//!   opposite of the way the original uses it.

use crate::actors::player::api::PlayerWorld;
use crate::actors::player::api::actions::take_talk_button;
use crate::actors::player::api::queries::has_transformation_in;
use crate::actors::player::api::state::{in_first_person_family, is_busy};
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::collision::PlayerCollisionWorld;
use crate::actors::player::input::conditions::is_controlled;
use crate::actors::player::state_machine::{state_class, state_has};
use crate::actors::player::states::PlayerStatesWorld;
use crate::actors::player::{
    AnchorId, AttackKind, MediumClass, MovementClass, Player, PlayerFlagId, PlayerSlot,
    PlayerStateId, PlayerStateTimerId, PlayersState, ShoesMode, StateClass, StateTraits,
    TransformationId, TransformationMask,
};
use crate::session::SessionWorld;
use crate::world::manager::ManagerWorld;
use bt_core::math::vec3::{self, Vec3};
use bt_render::animation::AnimationEvaluator;

/// The state trait of the states the shoes' modes 3 to 5 change the movement in.
const WEARS_SHOES: StateTraits = StateTraits(0x80);
/// The state trait of the states that count as in the air (`medium_class`; the traits 1 and this).
const AIRBORNE: StateTraits = StateTraits(0x40000);
/// The state timer that runs while a mode's move is held (`movement_class`).
const MOVE_TIMER: PlayerStateTimerId = PlayerStateTimerId(3);
/// The state trait that refuses a talk started with the button.
const REFUSES_BUTTON_TALK: StateTraits = StateTraits(0x8000);
/// The state trait of the states the actors do not notice the player in (besides
/// `StateTraits::HIDDEN_FROM_ACTORS`).
const UNNOTICED: StateTraits = StateTraits(0x2000);
/// The classes of a talk that ask for the flight (`func_800F38A8`, bit 0).
const TALK_IN_FLIGHT: u32 = 1;
/// The classes of a talk that ask for the air (bit 1).
const TALK_IN_AIR: u32 = 2;
/// The classes of a talk that ask for under water (bit 2).
const TALK_UNDER_WATER: u32 = 4;
/// The anchor that is the middle between the model's hands.
const ANCHOR_HANDS_MIDDLE: i32 = 1;
/// The model points the anchors 2, 3, 4, 6, 7 and 9 are (the numbers of `AppearanceWorld::model_point`).
const ANCHOR_2_POINT: i32 = 5;
const ANCHOR_3_POINT: i32 = 1;
const ANCHOR_4_POINT: i32 = 2;
const ANCHOR_6_POINT: i32 = 7;
const ANCHOR_7_POINT: i32 = 4;
const ANCHOR_9_POINT: i32 = 3;
/// The anchor of the position before the previous one.
const ANCHOR_BEFORE_PREVIOUS: i32 = 8;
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
#[doc(alias = "func_800F5C94")]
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
#[doc(alias = "func_800F5D18")]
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
        return if world.jump_scratch_word(player) != 0 {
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

/// Whether one of the classes of a talk holds (`func_800F38A8`): under water (bit 2) and the medium
/// class 2, the air (bit 1) and the medium class 1, the flight (bit 0) and the movement class 0xA;
/// each asked only when its bit is set, in this order, and the first match decides.
///
/// # Panics
///
/// For a state beyond the state table.
#[doc(alias = "func_800F38A8")]
fn in_talk_class<W: PlayersState + PlayerWorld + PlayerStatesWorld>(
    world: &mut W,
    player: PlayerSlot,
    classes: u32,
) -> bool {
    (classes & TALK_UNDER_WATER != 0 && medium_class(world, player) == MediumClass::UNDERWATER)
        || (classes & TALK_IN_AIR != 0 && medium_class(world, player) == MediumClass::AIR)
        || (classes & TALK_IN_FLIGHT != 0 && movement_class(world, player) == MovementClass::FLYING)
}

/// Whether the player can be talked to (`func_800F3930`): the classes are tested first, always;
/// then the first refusal of these decides: the party's `func_800F9184` answers yes, the player
/// may not interact, the player or its party is busy, its attack is the one of state 0x124, it is
/// not stable and no class matches, it is the golden goliath or the clockwork Kazooie, it is not
/// one of `transformations`, the flag 0x3F is set, its state has the trait 0x20, or a special
/// sequence runs.
///
/// # Panics
///
/// For a state beyond the state table.
#[doc(alias = "func_800F3930")]
#[doc(alias = "func_800F4B8C")]
pub fn can_talk<W: PlayersState + PlayerWorld + PlayerStatesWorld + SessionWorld>(
    world: &mut W,
    player: PlayerSlot,
    transformations: TransformationMask,
    classes: u32,
) -> bool {
    let class_match = in_talk_class(world, player, classes);
    if world.players().party.talk_allowed() {
        return false;
    }
    if !world.can_interact(player) {
        return false;
    }
    if is_busy(world, player) {
        return false;
    }
    if world.attack_on(player, None) == AttackKind::STATE_124 {
        return false;
    }
    if !world.player(player).is_stable() && !class_match {
        return false;
    }
    if has_transformation_in(world, player, TransformationMask::GOLIATH_OR_CLOCKWORK) {
        return false;
    }
    if !has_transformation_in(world, player, transformations) {
        return false;
    }
    let block = world.player(player);
    if block.flags.get(PlayerFlagId::NO_TALK) != 0 {
        return false;
    }
    let table = &world.players().state_table;
    if state_has(table, block.state.current(), StateTraits::CLOCKWORK_KAZOOIE) {
        return false;
    }
    !world.in_special_sequence()
}

/// Whether a talk started with the button can start (`func_800F3A78`): [`can_talk`] with the same
/// classes, the state without the trait 0x8000, then, with the stick off the centre, a matching
/// class, then the button is taken for a frame, and no special sequence runs.
///
/// # Panics
///
/// For a state beyond the state table.
#[doc(alias = "func_800F3A78")]
#[doc(alias = "func_800F4BB8")]
pub fn can_talk_on_button<W: PlayersState + PlayerWorld + PlayerStatesWorld + SessionWorld>(
    world: &mut W,
    player: PlayerSlot,
    transformations: TransformationMask,
    classes: u32,
) -> bool {
    if !can_talk(world, player, transformations, classes) {
        return false;
    }
    let block = world.player(player);
    if block
        .state
        .current_has(&world.players().state_table, REFUSES_BUTTON_TALK)
    {
        return false;
    }
    let class_match = in_talk_class(world, player, classes);
    if world.player(player).stick.distance() != 0.0 && !class_match {
        return false;
    }
    if !take_talk_button(world, player) {
        return false;
    }
    !world.in_special_sequence()
}

/// Where one of the player's hit spheres is and how large it is (`func_800F3B3C`; `func_800F3B90`
/// asks sphere 0): the sphere's point, then the radii of the three spheres are stored whole
/// (`func_8008E9B8`), and the radius of the sphere is the stored whole number as a float.
///
/// # Panics
///
/// "hit_sphere: the sphere {index} is beside the three spheres" for an index outside 0 to 2 (the
/// original reads beside the list; the callers pass 0 to 2: glitch candidate); also where
/// `Player::hit_sphere_radii` does.
#[doc(alias = "func_800F3B3C")]
#[doc(alias = "func_800F5794")]
#[doc(alias = "func_800F3B90")]
#[doc(alias = "func_800F57F0")]
pub fn hit_sphere<W: PlayersState + PlayerCollisionWorld>(
    world: &mut W,
    player: PlayerSlot,
    index: i32,
) -> (Vec3, f32) {
    let sphere = usize::try_from(index)
        .ok()
        .filter(|sphere| *sphere < 3)
        .unwrap_or_else(|| panic!("hit_sphere: the sphere {index} is beside the three spheres"));
    let point = world.hit_sphere_position(player, sphere);
    let (_, radii) = world.player_mut(player).hit_sphere_list();
    (point, radii[sphere] as f32)
}

/// How far above the position the player's head is (the anchor 5 of `func_800F3BD0`, by the
/// transformation: the lower value for Banjo-Kazooie under water or in the first person's family
/// of states).
fn head_height<W: PlayersState + PlayerStatesWorld>(world: &mut W, player: PlayerSlot) -> f32 {
    match world.player(player).common.transformation() {
        TransformationId::SNOWBALL | TransformationId::BEE => 85.0,
        TransformationId::DETONATOR => 90.0,
        TransformationId::WASHING_MACHINE
        | TransformationId::VAN
        | TransformationId::TREX_SMALL => 130.0,
        TransformationId::GOLDEN_GOLIATH => 575.0,
        TransformationId::SUBMARINE => 45.0,
        TransformationId::CLOCKWORK_KAZOOIE => 40.0,
        TransformationId::TREX_LARGE => 400.0,
        TransformationId::KAZOOIE => 55.0,
        TransformationId::BANJO_KAZOOIE => {
            let low = medium_class(world, player) == MediumClass::UNDERWATER
                || in_first_person_family(world, player);
            if low { 70.0 } else { 100.0 }
        }
        _ => 100.0,
    }
}

/// One of the points of the player (`func_800F3BD0`): by the anchor, a point of the model (1: the
/// middle of the hands, 2, 3, 4, 6, 7 and 9 each a point of the model), the position before the
/// previous one (8), the position raised by the head's height (5), else the position (0 and
/// every other id).
///
/// # Panics
///
/// As the model's points do; for a state beyond the state table (the anchor 5).
#[doc(alias = "func_800F3BD0")]
#[doc(alias = "func_800F5A2C")]
pub fn anchor_position<W: PlayersState + PlayerStatesWorld + AppearanceWorld>(
    world: &mut W,
    player: PlayerSlot,
    anchor: AnchorId,
) -> Vec3 {
    match anchor.0 {
        ANCHOR_HANDS_MIDDLE => world.model_mid_point(player),
        2 => world.model_point(player, ANCHOR_2_POINT),
        3 => world.model_point(player, ANCHOR_3_POINT),
        4 => world.model_point(player, ANCHOR_4_POINT),
        6 => world.model_point(player, ANCHOR_6_POINT),
        7 => world.model_point(player, ANCHOR_7_POINT),
        9 => world.model_point(player, ANCHOR_9_POINT),
        ANCHOR_BEFORE_PREVIOUS => world.player(player).position.before_previous(),
        5 => {
            let mut head = world.player(player).position.get();
            head.y += head_height(world, player);
            head
        }
        _ => world.player(player).position(),
    }
}

/// Whether the actors may notice the player (`func_800F424C`): the player is in play, its state
/// has neither the trait 4 nor 0x2000, it is not locked, its marker is collidable and its input is
/// not frozen; and a player that is not controlled is not noticed while the main player (if there
/// is one) is the clockwork Kazooie and locked.
///
/// # Panics
///
/// For a state beyond the state table; as the marker's collidable test does.
#[doc(alias = "func_800F424C")]
#[doc(alias = "func_800F6478")]
pub fn is_noticeable<W: PlayersState + PlayerWorld + PlayerCollisionWorld + ManagerWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    let block = world.player(player);
    let table = &world.players().state_table;
    let refused = block.active() == 0
        || block
            .state
            .current_has(table, StateTraits::HIDDEN_FROM_ACTORS)
        || block.state.current_has(table, UNNOTICED)
        || block.is_locked();
    if refused || !world.marker_collidable(player) {
        return false;
    }
    if world.input_frozen(player) {
        return false;
    }
    if !is_controlled(world, player) {
        let main = world.players().main();
        if !main.is_none() {
            let clockwork = world.transformation_of(main) == TransformationId::CLOCKWORK_KAZOOIE;
            let locked = world.is_locked(main);
            if clockwork && locked {
                return false;
            }
        }
    }
    true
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
    #[doc(alias = "func_800F5A00")]
    pub fn position(&self) -> Vec3 {
        self.position.get()
    }

    /// The player's pitch, yaw and roll, in degrees (`func_800F3E84`).
    #[doc(alias = "func_800F3E84")]
    #[doc(alias = "func_800F5B38")]
    pub fn rotation(&self) -> Vec3 {
        Vec3::new(self.pitch.get(), self.yaw.get(), self.roll.get())
    }

    /// Where the player will be once the pending displacement is applied (`func_800F4200`: the
    /// position and the displacement summed; the original declares an `int` and returns nothing,
    /// no caller reads it).
    #[doc(alias = "func_800F4200")]
    #[doc(alias = "func_800F5D9C")]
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
