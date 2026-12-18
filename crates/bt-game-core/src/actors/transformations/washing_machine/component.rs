//! `actors::transformations::washing_machine::component` (TU `ba/washer.c`, overlay `bawasher`):
//! the washing machine's block ([`WasherForm`], at +0x14C of the player): the legs' lean, the feet's
//! spin and the laundry shot that waits for its deferred spawn.
//!
//! The size function `bawasher_entrypoint_0` and the empty `_1` are dropped (G9). The states'
//! update ([`update_washer_session`]) sets the block's targets and calls [`update_washer_form`]
//! once a frame.
//!
//! Equivalence decisions:
//! - The bones the lean and the spin move are reached through [`WasherServices`] (the list of
//!   overrides is a handle of the world); a model without a list stops the game (a panic of the
//!   service), where the original passes a null pointer on.
//! - The point of a bone ([`WasherServices::bone_position`]) is `None` where the original's
//!   `func_80092CDC` answers 0.
//! - The shot's three vectors are the block's state, not an output: the deferred spawn reads them
//!   (a frame later, in the same frame's queue run).
//!
//! Glitch candidate (a panic, one row in DEVIATIONS): the deferred laundry of a slot that holds
//! no player ("laundry for a missing player"; the original reads through a null pointer).
//!
//! [`update_washer_session`]: super::states::update_washer_session
//! [`WasherServices`]: super::states::WasherServices

use super::laundry::spawn_laundry;
use super::states::{WasherBounds, WasherServices};
use crate::actors::player::PlayerSlot;
use bt_core::math::scalar::{approach, clamp_symmetric};
use bt_core::math::vec3::{self, Vec3};

/// The leg bones the lean steers, in the original's order.
const LEG_BONES: [u8; 4] = [0x34, 0x36, 0x35, 0x37];
/// The foot bones the spin turns, in the original's order.
const FOOT_BONES: [u8; 4] = [0x4E, 0x50, 0x4F, 0x51];
/// The lean's limit in degrees.
const LEAN_LIMIT: f32 = 50.0;
/// The lean's speed in degrees per frame time unit.
const LEAN_RATE: f32 = 200.0;
/// The bones the shot's direction runs between: from the second to the first.
const SHOT_BONE_FRONT: i32 = 4;
const SHOT_BONE_BACK: i32 = 5;
/// The shot's speed along the bones' direction, and the egg cursor's ray: its length and the
/// speed.
const SHOT_SPEED: f32 = 1200.0;
const RAY_REACH: f32 = 100.0;

/// T10. +0x14C, `BaWasher` (0x34 bytes, `ba/washer.c`): the washing machine. Owner: group T1; no
/// other user.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WasherForm {
    /// +0x00: the legs' lean (degrees).
    pub lean: f32,
    /// +0x04: where the lean moves to (clamped to ±50).
    pub target_lean: f32,
    /// +0x08: the feet's spin angle.
    pub foot_angle: f32,
    /// +0x0C: the feet's spin speed (degrees per second).
    pub foot_speed: f32,
    /// +0x10, +0x1C, +0x28: the three vectors of the shot that waits for its deferred spawn.
    pub shot_from: Vec3,
    pub shot_to: Vec3,
    pub shot_velocity: Vec3,
}

impl WasherForm {
    /// Puts the lean, its target, the feet's angle and their speed to 0
    /// (`bawasher_entrypoint_2`; the shot's vectors are left).
    #[doc(alias = "bawasher_entrypoint_2")]
    pub fn reset_motion(&mut self) {
        self.lean = 0.0;
        self.target_lean = 0.0;
        self.foot_angle = 0.0;
        self.foot_speed = 0.0;
    }

    /// Sets where the lean moves to, clamped to ±50 (`bawasher_entrypoint_4`).
    #[doc(alias = "bawasher_entrypoint_4")]
    pub fn set_target_lean(&mut self, lean: f32) {
        self.target_lean = clamp_symmetric(lean, LEAN_LIMIT);
    }

    /// Sets the feet's spin speed (`bawasher_entrypoint_5`).
    #[doc(alias = "bawasher_entrypoint_5")]
    pub fn set_foot_speed(&mut self, speed: f32) {
        self.foot_speed = speed;
    }
}

/// Where the shot starts when the model has a hand: the bone 5, else the player's position
/// (`bawasher_entrypoint_3`; the original writes the caller's array, this returns it).
#[doc(alias = "bawasher_entrypoint_3")]
pub fn shot_origin<W: WasherBounds>(world: &mut W, player: PlayerSlot) -> Vec3 {
    let position = world.player(player).position.get();
    origin_from(world, player, position)
}

/// [`shot_origin`] with the player's position given.
fn origin_from<S: WasherServices + ?Sized>(
    services: &mut S,
    player: PlayerSlot,
    position: Vec3,
) -> Vec3 {
    match services.bone_position(player, SHOT_BONE_BACK) {
        Some(point) => point,
        None => position,
    }
}

/// The deferred call that fires the laundry (`bawasher_entrypoint_6`): the word is the slot that
/// queued the shot; the laundry flies from the block's `from` to its `to` with its velocity.
///
/// # Panics
///
/// "laundry for a missing player": the slot holds no player (the original reads through NULL).
#[doc(alias = "bawasher_entrypoint_6")]
pub fn fire_queued_laundry<W: WasherBounds>(world: &mut W, words: &[u32]) {
    let slot = PlayerSlot(words[0] as i32);
    let form = &world.players().slots[slot.index()]
        .as_deref()
        .unwrap_or_else(|| panic!("laundry for a missing player"))
        .washer;
    let (from, to, velocity) = (form.shot_from, form.shot_to, form.shot_velocity);
    spawn_laundry(world, &from, &to, &velocity, slot.0 as u8);
}

/// Aims the shot along the bones from 5 to 4 (the speed 1200), or by the egg cursor's ray when
/// the model lacks either, and queues it (`bawasher_entrypoint_7`).
#[doc(alias = "bawasher_entrypoint_7")]
pub fn shoot_laundry<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let (from, to, velocity) = aim_shot(world, player);
    queue_laundry(world, player, &from, &to, &velocity);
}

/// Where the shot starts, where it ends and its velocity: along the bones from the back to the
/// front, or by the cursor's ray when the model lacks either bone.
fn aim_shot<S: WasherServices + ?Sized>(
    services: &mut S,
    player: PlayerSlot,
) -> (Vec3, Vec3, Vec3) {
    let bones = match services.bone_position(player, SHOT_BONE_FRONT) {
        Some(front) => services
            .bone_position(player, SHOT_BONE_BACK)
            .map(|back| (front, back)),
        None => None,
    };
    if let Some((front, back)) = bones {
        let mut direction = Vec3::ZERO;
        vec3::subtract(&mut direction, &front, &back);
        vec3::set_length(&mut direction, SHOT_SPEED);
        (back, front, direction)
    } else {
        let (start, mut direction) = services.shot_ray(player);
        vec3::set_length(&mut direction, RAY_REACH);
        let mut end = Vec3::ZERO;
        vec3::add(&mut end, &start, &direction);
        vec3::set_length(&mut direction, SHOT_SPEED);
        services.pulse_egg_cursor(player);
        (start, end, direction)
    }
}

/// Stores the shot's three vectors in the block and queues the spawn
/// (`bawasher_entrypoint_8`).
#[doc(alias = "bawasher_entrypoint_8")]
pub fn queue_laundry<W: WasherBounds>(
    world: &mut W,
    player: PlayerSlot,
    from: &Vec3,
    to: &Vec3,
    velocity: &Vec3,
) {
    let form = &mut world.player_mut(player).washer;
    form.shot_from = *from;
    form.shot_to = *to;
    form.shot_velocity = *velocity;
    world
        .deferred_mut()
        .push(fire_queued_laundry::<W>, &[player.0 as u32]);
}

/// One frame of the legs' lean and the feet's spin (`bawasher_entrypoint_9`): the feet turn on x,
/// the legs lean on y, each in the original's bone order.
#[doc(alias = "bawasher_entrypoint_9")]
pub fn update_washer_form<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let frame_time = world.frame_time().delta();
    let form = &mut world.player_mut(player).washer;
    form.foot_angle += form.foot_speed * frame_time;
    form.lean = approach(form.lean, form.target_lean, frame_time * LEAN_RATE);
    let (lean, angle) = (form.lean, form.foot_angle);
    let overrides = world.washer_bone_overrides(player);
    world.washer_set_bone_weight(overrides, 1.0);
    for bone in LEG_BONES {
        world.washer_add_bone_rotation(overrides, bone, 1.0, Vec3::new(0.0, lean, 0.0));
    }
    for bone in FOOT_BONES {
        world.washer_add_bone_rotation(overrides, bone, 1.0, Vec3::new(angle, 0.0, 0.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::world::BoneOverridesRef;
    use crate::actors::player::PlayerStateId;
    use bt_audio::sfx::SourceId;

    /// A world that only knows where the two bones and the cursor's ray are.
    #[derive(Default)]
    struct AimWorld {
        front: Option<Vec3>,
        back: Option<Vec3>,
        ray: (Vec3, Vec3),
        asked: Vec<i32>,
        pulses: u32,
    }

    impl crate::actors::player::states::answers::StateAnswers for AimWorld {
        fn answer_interrupt(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn answer_interrupt_later(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn answer_interrupt_carrying(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn drone_state(
            &mut self,
            _: PlayerSlot,
            _: crate::actors::player::state_machine::DroneRequest<'_>,
        ) -> PlayerStateId {
            unreachable!()
        }
        fn state_from_flags(&mut self, _: PlayerSlot, _: PlayerStateId) -> PlayerStateId {
            unreachable!()
        }
        fn attack_state(&mut self, _: PlayerSlot, _: PlayerStateId, _: bool) -> PlayerStateId {
            unreachable!()
        }
    }

    impl WasherServices for AimWorld {
        fn play_voice_with_volume(&mut self, _: PlayerSlot, _: i32, _: f32, _: i32) {
            unreachable!()
        }
        fn play_random_cry(&mut self, _: PlayerSlot, _: f32) {
            unreachable!()
        }
        fn play_sound_random_pitch(&mut self, _: PlayerSlot, _: i32, _: f32, _: f32, _: i32) {
            unreachable!()
        }
        fn play_voice_random(&mut self, _: PlayerSlot, _: i32, _: f32, _: f32, _: i32, _: i32) {
            unreachable!()
        }
        fn set_source_position(&mut self, _: SourceId, _: &Vec3) {
            unreachable!()
        }
        fn set_source_pitch(&mut self, _: SourceId, _: f32) {
            unreachable!()
        }
        fn bone_position(&mut self, _: PlayerSlot, bone: i32) -> Option<Vec3> {
            self.asked.push(bone);
            match bone {
                SHOT_BONE_FRONT => self.front,
                SHOT_BONE_BACK => self.back,
                _ => unreachable!(),
            }
        }
        fn washer_bone_overrides(&mut self, _: PlayerSlot) -> BoneOverridesRef {
            unreachable!()
        }
        fn washer_set_bone_weight(&mut self, _: BoneOverridesRef, _: f32) {
            unreachable!()
        }
        fn washer_add_bone_rotation(&mut self, _: BoneOverridesRef, _: u8, _: f32, _: Vec3) {
            unreachable!()
        }
        fn shot_ray(&mut self, _: PlayerSlot) -> (Vec3, Vec3) {
            self.ray
        }
        fn pulse_egg_cursor(&mut self, _: PlayerSlot) {
            self.pulses += 1;
        }
        fn start_death(&mut self, _: PlayerSlot, _: f32, _: f32, _: f32) {
            unreachable!()
        }
        fn update_death(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn leave_death(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn start_spin_out(&mut self, _: PlayerSlot, _: i32, _: f32, _: i32, _: i32) {
            unreachable!()
        }
        fn end_spin_out(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn spin_out_step(&mut self, _: PlayerSlot) -> i32 {
            unreachable!()
        }
    }

    #[test]
    fn the_shot_flies_from_the_back_bone_to_the_front_bone() {
        let mut world = AimWorld {
            front: Some(Vec3::new(10.0, 0.0, 0.0)),
            back: Some(Vec3::new(4.0, 0.0, 0.0)),
            ..AimWorld::default()
        };
        let (from, to, velocity) = aim_shot(&mut world, PlayerSlot(0));
        assert_eq!(from, Vec3::new(4.0, 0.0, 0.0));
        assert_eq!(to, Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(velocity, Vec3::new(1200.0, 0.0, 0.0));
        assert_eq!(world.asked, [SHOT_BONE_FRONT, SHOT_BONE_BACK]);
        assert_eq!(world.pulses, 0);
    }

    #[test]
    fn a_missing_front_bone_is_not_followed_by_the_back_bone() {
        let mut world = AimWorld {
            back: Some(Vec3::new(4.0, 0.0, 0.0)),
            ray: (Vec3::ZERO, Vec3::new(0.0, 0.0, 5.0)),
            ..AimWorld::default()
        };
        aim_shot(&mut world, PlayerSlot(0));
        assert_eq!(world.asked, [SHOT_BONE_FRONT]);
    }

    #[test]
    fn without_a_bone_the_cursor_aims_the_shot() {
        let mut world = AimWorld {
            front: Some(Vec3::new(10.0, 0.0, 0.0)),
            ray: (Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.0, 0.0, 5.0)),
            ..AimWorld::default()
        };
        let (from, to, velocity) = aim_shot(&mut world, PlayerSlot(0));
        assert_eq!(from, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(to, Vec3::new(1.0, 2.0, 3.0 + 100.0));
        assert_eq!(velocity, Vec3::new(0.0, 0.0, 1200.0));
        assert_eq!(world.pulses, 1);
    }

    #[test]
    fn the_shot_starts_at_the_back_bone_or_else_the_position() {
        let position = Vec3::new(7.0, 8.0, 9.0);
        let mut world = AimWorld {
            back: Some(Vec3::new(4.0, 0.0, 0.0)),
            ..AimWorld::default()
        };
        assert_eq!(
            origin_from(&mut world, PlayerSlot(0), position),
            Vec3::new(4.0, 0.0, 0.0)
        );
        assert_eq!(world.asked, [SHOT_BONE_BACK]);
        let mut bare = AimWorld::default();
        assert_eq!(origin_from(&mut bare, PlayerSlot(0), position), position);
    }

    #[test]
    fn the_bones_are_five_and_four() {
        assert_eq!(SHOT_BONE_BACK, 5);
        assert_eq!(SHOT_BONE_FRONT, 4);
    }

    #[test]
    fn target_lean_is_clamped_to_fifty() {
        let mut form = WasherForm::default();
        form.set_target_lean(80.0);
        assert_eq!(form.target_lean, 50.0);
        form.set_target_lean(-80.0);
        assert_eq!(form.target_lean, -50.0);
        form.set_target_lean(12.5);
        assert_eq!(form.target_lean, 12.5);
    }

    #[test]
    fn reset_motion_keeps_the_shot() {
        let mut form = WasherForm {
            lean: 1.0,
            target_lean: 2.0,
            foot_angle: 3.0,
            foot_speed: 4.0,
            shot_from: Vec3::new(1.0, 2.0, 3.0),
            ..WasherForm::default()
        };
        form.reset_motion();
        assert_eq!(
            form,
            WasherForm {
                shot_from: Vec3::new(1.0, 2.0, 3.0),
                ..WasherForm::default()
            }
        );
        form.set_foot_speed(9.0);
        assert_eq!(form.foot_speed, 9.0);
    }
}
