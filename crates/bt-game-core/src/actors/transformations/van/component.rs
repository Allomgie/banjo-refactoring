//! `actors::transformations::van::component` (TU `ba/van.c`, overlay `bavan`): the van's block
//! ([`VanForm`], at +0x144 of the player): the engine's sound, the wheels' spin, the front
//! wheels' steering and the horn.
//!
//! The size function `bavan_entrypoint_0` is dropped (G9). The states' update
//! ([`update_van_session`]) sets the block's targets and calls [`update_van_form`] once a frame.
//!
//! Equivalence decisions:
//! - The engine's sound source is `Option<SourceId>` (`None` is the original's 0); the stop and
//!   the frame's calls pass the raw id (0 for none), as the original does.
//! - The position `bavan_entrypoint_8` reads is never used; the read (a call of level 1 with no
//!   effect) is dropped.
//! - The bone overrides of the model are reached through the narrow trait [`VanServices`]
//!   (the list of overrides is a handle of the world); a model without a list stops the game (a
//!   panic of the service), where the original passes a null pointer on.
//!
//! [`update_van_session`]: super::states::update_van_session
//! [`VanServices`]: super::states::VanServices

use super::states::VanBounds;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::SoundScriptRef;
use crate::actors::player::PlayerSlot;
use bt_audio::sfx::SourceId;
use bt_core::math::scalar::{approach, clamp_symmetric};
use bt_core::math::vec3::Vec3;

/// The horn's sound.
pub const HORN_SOUND: i32 = 0x505;
/// The message the horn sends to the props near the van (the argument is the player's slot).
pub const HORN_MESSAGE: Message = Message(0x19);
/// The engine's sound script (`D_808002F0_bavan`): a place in the table of sound scripts the
/// world loads (O14, G10).
pub const ENGINE_SOUND: SoundScriptRef = SoundScriptRef(0);

/// The bones the wheels turn: the front two (steered) and the rear two.
const FRONT_WHEELS: [u8; 2] = [0x2A, 0x2B];
const REAR_WHEELS: [u8; 2] = [0x2C, 0x2D];
/// The steering's speed in degrees per frame time unit (the target steer is approached by this
/// times the frame time).
const STEER_RATE: f32 = 200.0;
/// The steering's limit in degrees.
const STEER_LIMIT: f32 = 50.0;
/// The engine's sound is pinned to the middle (the fixed pan).
const ENGINE_PAN: i32 = 0x40;

/// T8. +0x144, `BaVan` (0x18 bytes, `ba/van.c`): the van's wheels and engine.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct VanForm {
    /// +0x00: the front wheels' steering angle.
    pub steer: f32,
    /// +0x04: where the steering moves to (clamped to ±50).
    pub target_steer: f32,
    /// +0x08: the wheels' spin angle.
    pub wheel_angle: f32,
    /// +0x0C: the wheels' spin speed (degrees per second).
    pub wheel_speed: f32,
    /// +0x10 \[O4: 0 is none\] (P2-122): the engine's sound source.
    pub engine_source: Option<SourceId>,
    /// +0x14: the engine sound's pitch.
    pub engine_pitch: f32,
}

impl VanForm {
    /// Sets the engine sound's pitch (`bavan_entrypoint_4`).
    #[doc(alias = "bavan_entrypoint_4")]
    pub fn set_engine_pitch(&mut self, pitch: f32) {
        self.engine_pitch = pitch;
    }

    /// Sets where the steering moves to, clamped to ±50 (`bavan_entrypoint_5`).
    #[doc(alias = "bavan_entrypoint_5")]
    pub fn set_target_steer(&mut self, steer: f32) {
        self.target_steer = clamp_symmetric(steer, STEER_LIMIT);
    }

    /// Sets the wheels' spin speed (`bavan_entrypoint_6`).
    #[doc(alias = "bavan_entrypoint_6")]
    pub fn set_wheel_speed(&mut self, speed: f32) {
        self.wheel_speed = speed;
    }

    /// Sets the wheels' spin angle (`bavan_entrypoint_7`).
    #[doc(alias = "bavan_entrypoint_7")]
    pub fn set_wheel_angle(&mut self, angle: f32) {
        self.wheel_angle = angle;
    }

    /// The engine's source as the sound functions take it: 0 for none.
    fn engine(&self) -> SourceId {
        self.engine_source.unwrap_or(SourceId::NONE)
    }
}

/// The horn (`bavan_entrypoint_1`): the voice and a message to the props near the van, with the
/// player's slot as the argument.
#[doc(alias = "bavan_entrypoint_1")]
pub fn honk<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    world.play_voice(player, HORN_SOUND, 1.0);
    let position = world.player(player).position.get();
    world.send_message_around(&position, HORN_MESSAGE, player.0);
}

/// Ends the engine's sound and forgets the source (`bavan_entrypoint_2`; the source is finished
/// whatever it is, 0 included).
#[doc(alias = "bavan_entrypoint_2")]
pub fn stop_van_engine<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let source = world.player(player).van.engine();
    world.finish_source(source);
    world.player_mut(player).van.engine_source = None;
}

/// Starts the engine (`bavan_entrypoint_3`): the wheels and the steering are put to 0, the
/// engine's sound starts at the pitch 1, not positional and with the fixed pan in the middle.
#[doc(alias = "bavan_entrypoint_3")]
pub fn start_van_engine<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let form = &mut world.player_mut(player).van;
    form.steer = 0.0;
    form.target_steer = 0.0;
    form.wheel_angle = 0.0;
    form.wheel_speed = 0.0;
    let source = world.start_source(player, None, ENGINE_SOUND);
    let form = &mut world.player_mut(player).van;
    form.engine_source = (!source.is_none()).then_some(source);
    form.engine_pitch = 1.0;
    play_engine(world, source);
}

/// The start's settings of the engine's source: not positional, the fixed pan in the middle,
/// played.
fn play_engine<W: VanBounds>(world: &mut W, source: SourceId) {
    world.set_source_positional(source, false);
    world.set_source_fixed_pan(source, ENGINE_PAN);
    world.play_source(source);
}

/// One frame of the wheels, the steering and the engine sound (`bavan_entrypoint_8`).
#[doc(alias = "bavan_entrypoint_8")]
pub fn update_van_form<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let frame_time = world.frame_time().delta();
    let form = &mut world.player_mut(player).van;
    form.wheel_angle += form.wheel_speed * frame_time;
    form.steer = approach(form.steer, form.target_steer, frame_time * STEER_RATE);
    let (angle, steer, source, pitch) = (
        form.wheel_angle,
        form.steer,
        form.engine(),
        form.engine_pitch,
    );
    let overrides = world.van_bone_overrides(player);
    world.van_set_bone_weight(overrides, 1.0);
    for bone in FRONT_WHEELS {
        world.van_add_bone_rotation(overrides, bone, 1.0, Vec3::new(angle, steer, 0.0));
    }
    for bone in REAR_WHEELS {
        world.van_add_bone_rotation(overrides, bone, 1.0, Vec3::new(angle, 0.0, 0.0));
    }
    world.set_source_positional(source, false);
    world.set_source_fixed_pan(source, ENGINE_PAN);
    world.set_source_pitch(source, pitch);
    world.play_source(source);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_steer_is_clamped_to_fifty() {
        let mut form = VanForm::default();
        form.set_target_steer(80.0);
        assert_eq!(form.target_steer, 50.0);
        form.set_target_steer(-80.0);
        assert_eq!(form.target_steer, -50.0);
        form.set_target_steer(12.5);
        assert_eq!(form.target_steer, 12.5);
    }

    #[test]
    fn setters_store_their_value() {
        let mut form = VanForm::default();
        form.set_engine_pitch(1.25);
        form.set_wheel_speed(300.0);
        form.set_wheel_angle(-4.0);
        assert_eq!(form.engine_pitch, 1.25);
        assert_eq!(form.wheel_speed, 300.0);
        assert_eq!(form.wheel_angle, -4.0);
    }

    #[test]
    fn no_engine_source_is_the_zero_id() {
        let mut form = VanForm::default();
        assert!(form.engine().is_none());
        form.engine_source = Some(SourceId(7));
        assert_eq!(form.engine(), SourceId(7));
    }
}
