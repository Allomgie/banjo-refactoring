//! The talon torpedo (`TalonTorpedo`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/shoes.md` fills it in. Step K0-c ports
//! [`TalonTorpedo::restart`] (`bakaztorpedo_entrypoint_3`).

use crate::actors::framework::world::{
    BoneOverridesRef, EngineWorld, ModelRenderWorld, MusicWorld, ScreenEffectWorld, SoundScriptRef,
};
use crate::actors::player::api::actions::input_frozen;
use crate::actors::player::appearance::model::model_bone_overrides;
use crate::actors::player::effects::sounds::{SoundsBounds, start_source};
use crate::actors::player::{PlayerSlot, PlayersState};
use crate::subsystems::ui::{HudItem, UiState, UiWorld, show_counter};
use bt_audio::sfx::SourceId;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{approach, remap_clamped};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::Vec3;
use bt_core::time::countdown_step;
use bt_render::model::bone_overrides::OverrideKind;

/// U2 T3. +0xB0 (0x20 bytes).
#[derive(Default)]
pub struct TalonTorpedo {
    pub tail_bend: f32,
    pub tail_bend_target: f32,
    pub body_bend: f32,
    pub mode: u8,
    pub time_left: f32,
    pub spin_angle: f32,
    pub spin_rate: f32,
    pub motor_sound: SourceId,
}

impl TalonTorpedo {
    /// The time a torpedo lasts, in seconds.
    pub const DURATION: f32 = 20.0;

    /// Gives the torpedo its whole time again.
    #[doc(alias = "bakaztorpedo_entrypoint_3")]
    pub fn restart(&mut self) {
        self.time_left = Self::DURATION;
    }

    /// The time the torpedo has left, in seconds.
    #[must_use]
    #[doc(alias = "bakaztorpedo_entrypoint_1")]
    pub fn time_left(&self) -> f32 {
        self.time_left
    }

    /// Sets where the tail and the body bend to (the second value is the body's bend, which the
    /// body takes at once).
    #[doc(alias = "bakaztorpedo_entrypoint_5")]
    pub fn set_bend_targets(&mut self, tail: f32, body: f32) {
        self.tail_bend_target = tail;
        self.body_bend = body;
    }

    /// Sets the torpedo's mode (the byte is stored as it comes; 2 to 4 drain the time).
    #[doc(alias = "bakaztorpedo_entrypoint_6")]
    pub fn set_mode(&mut self, mode: u8) {
        self.mode = mode;
    }

    /// Sets how fast the body spins, in degrees per second.
    #[doc(alias = "bakaztorpedo_entrypoint_7")]
    pub fn set_spin_rate(&mut self, spin_rate: f32) {
        self.spin_rate = spin_rate;
    }
}

/// The torpedo's motor sound, by reference (`D_80800420_bakaztorpedo`, ROM content).
pub trait TorpedoSound {
    /// The overlay's sound script of the motor.
    fn torpedo_sound_script(&mut self) -> SoundScriptRef;
}

/// What the torpedo's lifecycle and update ask of the world, one method per callee of the
/// original. The wide traits of the game answer them (blanket impl below); a world of the oracle
/// implements this narrow trait without them.
pub trait TorpedoWorld: PlayersState {
    /// `func_800D8FF8`. The frame's time in seconds.
    fn torpedo_frame_delta(&mut self) -> f32;
    /// `func_800C2FDC`. Ends a sound source.
    fn torpedo_finish_source(&mut self, source: SourceId);
    /// `func_8009D454(player, 0, D_80800420_bakaztorpedo)`. Starts the motor's source at the
    /// player.
    fn torpedo_start_motor(&mut self, player: PlayerSlot) -> SourceId;
    /// `func_8008E124`. Whether a control lock is on the player.
    fn torpedo_locked(&mut self, player: PlayerSlot) -> bool;
    /// `func_800C954C`. Whether the main screen transition is on.
    fn torpedo_transition_active(&mut self) -> bool;
    /// `func_800F8004`. Whether the player's input is frozen.
    fn torpedo_input_frozen(&mut self, player: PlayerSlot) -> bool;
    /// `func_800FC660(0x19)`. Starts the warning track.
    fn torpedo_start_track(&mut self, track: i32);
    /// `func_800D2498(0xCB, counter, 0)`. Shows the seconds left on the HUD.
    fn torpedo_show_counter(&mut self, counter: i32);
    /// `func_80092AD8`. The list of bone overrides of the player's model.
    fn torpedo_bone_overrides(&mut self, player: PlayerSlot) -> BoneOverridesRef;
    /// `func_800E0AF0`. Sets the list's weight.
    fn torpedo_set_bone_weight(&mut self, overrides: BoneOverridesRef, weight: f32);
    /// `func_800E0AFC`. Adds a rotation of a bone.
    fn torpedo_add_bone_rotation(
        &mut self,
        overrides: BoneOverridesRef,
        bone: u8,
        weight: f32,
        rotation: Vec3,
    );
    /// `func_800C35E8`. Sets a source's position.
    fn torpedo_set_source_position(&mut self, source: SourceId, position: &Vec3);
    /// `func_800C31DC`. Sets a source's pitch.
    fn torpedo_set_source_pitch(&mut self, source: SourceId, pitch: f32);
    /// `func_800C3BDC`. Plays a source.
    fn torpedo_play_source(&mut self, source: SourceId);
}

impl<W> TorpedoWorld for W
where
    W: PlayersState
        + EngineWorld
        + ModelRenderWorld
        + ScreenEffectWorld
        + MusicWorld
        + UiState
        + UiWorld
        + SoundsBounds
        + TorpedoSound,
{
    fn torpedo_frame_delta(&mut self) -> f32 {
        self.frame_time().delta()
    }
    fn torpedo_finish_source(&mut self, source: SourceId) {
        self.finish_source(source);
    }
    fn torpedo_start_motor(&mut self, player: PlayerSlot) -> SourceId {
        let script = self.torpedo_sound_script();
        start_source(self, player, None, script)
    }
    fn torpedo_locked(&mut self, player: PlayerSlot) -> bool {
        self.player(player).is_locked()
    }
    fn torpedo_transition_active(&mut self) -> bool {
        self.main_transition_active()
    }
    fn torpedo_input_frozen(&mut self, player: PlayerSlot) -> bool {
        input_frozen(self, player)
    }
    fn torpedo_start_track(&mut self, track: i32) {
        self.start_track(track);
    }
    fn torpedo_show_counter(&mut self, counter: i32) {
        show_counter(self, TORPEDO_COUNTER, counter as u32, 0);
    }
    fn torpedo_bone_overrides(&mut self, player: PlayerSlot) -> BoneOverridesRef {
        model_bone_overrides(self, player).expect("talon torpedo: the model has no bone overrides")
    }
    fn torpedo_set_bone_weight(&mut self, overrides: BoneOverridesRef, weight: f32) {
        self.set_bone_override_weight(overrides, weight);
    }
    fn torpedo_add_bone_rotation(
        &mut self,
        overrides: BoneOverridesRef,
        bone: u8,
        weight: f32,
        rotation: Vec3,
    ) {
        self.add_bone_override(
            Some(overrides),
            OverrideKind::Rotation,
            bone,
            weight,
            rotation,
        );
    }
    fn torpedo_set_source_position(&mut self, source: SourceId, position: &Vec3) {
        self.set_source_position(source, position);
    }
    fn torpedo_set_source_pitch(&mut self, source: SourceId, pitch: f32) {
        self.set_source_pitch(source, pitch);
    }
    fn torpedo_play_source(&mut self, source: SourceId) {
        self.play_source(Some(source));
    }
}

/// The HUD item that shows the torpedo's seconds (`func_800D2498(0xCB, …)`).
const TORPEDO_COUNTER: HudItem = HudItem(0xCB);
/// The track that plays when the time crosses 0.1 seconds.
const WARNING_TRACK: i32 = 0x19;
/// The time the warning sounds at.
const WARNING_TIME: f32 = 0.1;
/// The body bone that spins and the bone that bends.
const SPIN_BONE: u8 = 0x5D;
const BEND_BONE: u8 = 0x6C;

/// The state's leave (`bakaztorpedo_entrypoint_2`): the time left goes to the hand-over record and
/// the motor's source ends.
#[doc(alias = "bakaztorpedo_entrypoint_2")]
pub fn leave_talon_torpedo<W: TorpedoWorld>(world: &mut W, player: PlayerSlot) {
    let torpedo = &world.player(player).talon_torpedo;
    let (time_left, motor) = (torpedo.time_left, torpedo.motor_sound);
    world.players_mut().handover.set_torpedo_time(time_left);
    world.torpedo_finish_source(motor);
}

/// The state's enter (`bakaztorpedo_entrypoint_4`): no bend, the time handed over, the mode 1, no
/// spin and the motor's source started at the player.
#[doc(alias = "bakaztorpedo_entrypoint_4")]
pub fn enter_talon_torpedo<W: TorpedoWorld>(world: &mut W, player: PlayerSlot) {
    let time = world.players().handover.torpedo_time();
    let torpedo = &mut world.player_mut(player).talon_torpedo;
    torpedo.tail_bend = 0.0;
    torpedo.tail_bend_target = 0.0;
    torpedo.body_bend = 0.0;
    torpedo.time_left = time;
    torpedo.mode = 1;
    torpedo.spin_angle = 0.0;
    torpedo.spin_rate = 0.0;
    let motor = world.torpedo_start_motor(player);
    world.player_mut(player).talon_torpedo.motor_sound = motor;
}

/// The time the mode costs per second (modes 2 and 3: 1; mode 4: 3; any other: none).
fn drain_rate(mode: u8) -> f32 {
    match mode {
        2 | 3 => 1.0,
        4 => 3.0,
        _ => 0.0,
    }
}

/// Drains the time unless the player is locked, a screen transition runs or the input is frozen
/// (all three are asked); the warning track plays when the time crosses 0.1 (`bakaztorpedo_entrypoint_8`,
/// first part).
fn drain<W: TorpedoWorld>(world: &mut W, player: PlayerSlot, delta: f32) {
    let torpedo = &world.player(player).talon_torpedo;
    let rate = drain_rate(torpedo.mode);
    let previous = torpedo.time_left;
    let locked = world.torpedo_locked(player);
    let transition = world.torpedo_transition_active();
    let frozen = world.torpedo_input_frozen(player);
    if !locked && !transition && !frozen {
        countdown_step(
            &mut world.player_mut(player).talon_torpedo.time_left,
            delta * rate,
        );
    }
    if previous > WARNING_TIME && world.player(player).talon_torpedo.time_left <= WARNING_TIME {
        world.torpedo_start_track(WARNING_TRACK);
    }
}

/// Shows the seconds left on the HUD: 1 to 20 for a time above 0, else 0.
fn update_hud<W: TorpedoWorld>(world: &mut W, player: PlayerSlot) {
    let time = world.player(player).talon_torpedo.time_left;
    let counter = if time > 0.0 {
        truncate_to_i32(remap_clamped(time, 0.0, 20.0, 1.0, 20.99))
    } else {
        0
    };
    world.torpedo_show_counter(counter);
}

/// Spins the body, moves the motor's sound in the water and bends the tail and the body.
fn pose_body<W: TorpedoWorld>(world: &mut W, player: PlayerSlot, delta: f32) {
    let torpedo = &mut world.player_mut(player).talon_torpedo;
    torpedo.spin_angle = normalize_degrees(torpedo.spin_angle + torpedo.spin_rate * delta);
    let spin_angle = torpedo.spin_angle;
    let overrides = world.torpedo_bone_overrides(player);
    world.torpedo_set_bone_weight(overrides, 1.0);
    world.torpedo_add_bone_rotation(overrides, SPIN_BONE, 1.0, Vec3::new(0.0, 0.0, spin_angle));
    if world.player(player).in_water() != 0 {
        let position = world.player(player).position.get();
        let torpedo = &world.player(player).talon_torpedo;
        let pitch = remap_clamped(torpedo.spin_rate, 300.0, 1200.0, 0.7, 1.5);
        let motor = torpedo.motor_sound;
        world.torpedo_set_source_position(motor, &position);
        world.torpedo_set_source_pitch(motor, pitch);
        world.torpedo_play_source(motor);
    }
    let torpedo = &mut world.player_mut(player).talon_torpedo;
    torpedo.tail_bend = approach(torpedo.tail_bend, torpedo.tail_bend_target, delta * 100.0);
    let (tail_bend, body_bend) = (torpedo.tail_bend, torpedo.body_bend);
    world.torpedo_add_bone_rotation(overrides, BEND_BONE, 1.0, Vec3::new(tail_bend, 0.0, 0.0));
    world.torpedo_add_bone_rotation(overrides, BEND_BONE, 1.0, Vec3::new(0.0, body_bend, 0.0));
}

/// The state's update (`bakaztorpedo_entrypoint_8`): the time drains, the HUD shows it, the body
/// spins, the sound follows in the water and the tail and the body bend, in this order.
///
/// # Panics
/// "talon torpedo: the model has no bone overrides" where the original writes through NULL.
#[doc(alias = "bakaztorpedo_entrypoint_8")]
pub fn update_talon_torpedo<W: TorpedoWorld>(world: &mut W, player: PlayerSlot) {
    let delta = world.torpedo_frame_delta();
    drain(world, player, delta);
    update_hud(world, player);
    pose_body(world, player, delta);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restart_gives_the_whole_time() {
        let mut torpedo = TalonTorpedo {
            tail_bend: 1.0,
            tail_bend_target: 2.0,
            body_bend: 3.0,
            mode: 4,
            time_left: 0.5,
            spin_angle: 5.0,
            spin_rate: 6.0,
            motor_sound: SourceId::default(),
        };
        torpedo.restart();
        assert_eq!(torpedo.time_left, 20.0);
        assert_eq!(torpedo.mode, 4);
    }
}
