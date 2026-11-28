//! The wobble (`Wobble`, `overlays/ba/wobble.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/pose.md` fills it in. Bone 3 of the model is
//! scaled by three phase-shifted waves between a minimum and a maximum scale, weighted by a ramp
//! in and a ramp out. Ported: the 11 originals with a body (`bawobble_entrypoint_1` to `_8`,
//! `func_80800008_bawobble`, `func_8080004C_bawobble`, `func_808001C0_bawobble`);
//! `bawobble_entrypoint_0` (the block's size) is dropped (D-20). The setters are methods of the
//! block, which 4d's states reach on the player's block; the update and the apply function need
//! the world.
//!
//! Equivalence decisions:
//! - `bawobble_entrypoint_3` first sets the mode to 0, then calls the setter of mode OFF and the
//!   reset, which sets OFF again: its effect is the reset's ([`Wobble::stop`] calls it).
//! - The plan's text names a reset of the override list in `apply_wobble`; the C only sets the
//!   list's weight to one, and so does the port.
//! - The update with the mode ON and a ramp that is neither IN nor OUT leaves the weight
//!   uninitialised in the original; the port panics (no setter reaches it: ON always starts a
//!   ramp). A ramp time of 0 is the remap's guard: the weight is the remap's output end.

use crate::actors::framework::world::{EngineWorld, ModelRenderWorld};
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::actors::player::appearance::model::model_bone_overrides;
use bt_core::math::scalar::{cosine_wave_unit, lerp, remap_clamped};
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_render::model::bone_overrides::OverrideKind;

/// What the wobble's world functions need.
pub trait WobbleBounds: PlayersState + EngineWorld + ModelRenderWorld {}
impl<W: PlayersState + EngineWorld + ModelRenderWorld> WobbleBounds for W {}

/// The bone the wobble scales.
const WOBBLE_BONE: u8 = 3;
/// The seconds of one wave, and the phase shift between two axes in waves.
const WAVE_PERIOD: f32 = 0.2;

/// T6. The wobble (`BaWobble`, 0x20 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Wobble {
    pub min_scale: f32,     // +0x00
    pub max_scale: f32,     // +0x04
    pub phase: f32,         // +0x08
    pub mode: WobbleMode,   // +0x0C [O2]
    pub ramp_in_time: f32,  // +0x10
    pub ramp_out_time: f32, // +0x14
    pub ramp_timer: f32,    // +0x18
    pub ramp: WobbleRamp,   // +0x1C [O2]
    /// +0x1D: ramp out as soon as the ramp in is full \[O1: 0 and 1\].
    pub ramp_out_when_full: bool,
}

/// T7. Whether the wobble runs (+0x0C) \[O2: 0, 1, 2 are written; only 2 runs\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct WobbleMode(pub u8);
impl WobbleMode {
    pub const CLEARED: Self = Self(0);
    pub const OFF: Self = Self(1);
    pub const ON: Self = Self(2);
}

/// T8. The ramp (+0x1C) \[O2: 1, 2, 3 are written; the update reacts to 2 and 3\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct WobbleRamp(pub u8);
impl WobbleRamp {
    pub const NONE: Self = Self(1);
    pub const IN: Self = Self(2);
    pub const OUT: Self = Self(3);
}

impl Wobble {
    /// Starts a ramp (`func_80800008_bawobble`): the timer takes the ramp's time (IN 2: the time in,
    /// OUT 3: the time out; another ramp leaves it) and the ramp's low byte is stored.
    #[doc(alias = "func_80800008_bawobble")]
    pub fn start_ramp(&mut self, ramp: i32) {
        match ramp {
            2 => self.ramp_timer = self.ramp_in_time,
            3 => self.ramp_timer = self.ramp_out_time,
            _ => {}
        }
        self.ramp = WobbleRamp(ramp as u8);
    }

    /// Sets the mode (`func_8080004C_bawobble`): ON (2) restarts the phase and ramps in, unless the
    /// wobble is ON already (then nothing changes); the mode's low byte is stored.
    #[doc(alias = "func_8080004C_bawobble")]
    pub fn set_mode(&mut self, mode: i32) {
        if mode == 2 {
            if self.mode == WobbleMode::ON {
                return;
            }
            self.phase = 0.0;
            self.start_ramp(2);
        }
        self.mode = WobbleMode(mode as u8);
    }

    /// The init (`bawobble_entrypoint_1`): no ramp out when full, no ramp, OFF, both ramp times 0.
    #[doc(alias = "bawobble_entrypoint_1")]
    #[doc(alias = "_bawobble_entrypoint_1")]
    pub fn reset(&mut self) {
        self.ramp_out_when_full = false;
        self.start_ramp(1);
        self.set_mode(1);
        self.set_ramp_times(0.0, 0.0);
    }

    /// Clears the mode (`bawobble_entrypoint_2`).
    #[doc(alias = "bawobble_entrypoint_2")]
    #[doc(alias = "_bawobble_entrypoint_2")]
    pub fn clear(&mut self) {
        self.set_mode(0);
    }

    /// Stops the wobble for good (`bawobble_entrypoint_3`): the reset.
    #[doc(alias = "bawobble_entrypoint_3")]
    #[doc(alias = "_bawobble_entrypoint_3")]
    pub fn stop(&mut self) {
        self.reset();
    }

    /// Sets the times of the ramp in and the ramp out (`bawobble_entrypoint_4`).
    #[doc(alias = "bawobble_entrypoint_4")]
    #[doc(alias = "_bawobble_entrypoint_4")]
    pub fn set_ramp_times(&mut self, ramp_in: f32, ramp_out: f32) {
        self.ramp_in_time = ramp_in;
        self.ramp_out_time = ramp_out;
    }

    /// Sets the scales the waves go between (`bawobble_entrypoint_5`; the maximum comes first).
    #[doc(alias = "bawobble_entrypoint_5")]
    #[doc(alias = "_bawobble_entrypoint_5")]
    pub fn set_scale_range(&mut self, max: f32, min: f32) {
        self.max_scale = max;
        self.min_scale = min;
    }

    /// Starts the wobble (`bawobble_entrypoint_6`): the mode ON.
    #[doc(alias = "bawobble_entrypoint_6")]
    #[doc(alias = "_bawobble_entrypoint_6")]
    pub fn start(&mut self) {
        self.set_mode(2);
    }

    /// Makes the wobble ramp out as soon as the ramp in is full (`bawobble_entrypoint_7`).
    #[doc(alias = "bawobble_entrypoint_7")]
    #[doc(alias = "_bawobble_entrypoint_7")]
    pub fn ramp_out_when_full(&mut self) {
        self.ramp_out_when_full = true;
    }

    /// Advances the ramp by the frame's time and gives the wobble's weight: the ramp in counts the
    /// timer down and the weight rises to 1 (then the ramp out starts, if asked to); the ramp out
    /// the weight falls to 0 (then the wobble goes OFF). A ramp time of 0 is the remap's guard:
    /// the weight is the end of the output range.
    ///
    /// # Panics
    ///
    /// "wobble: on without a ramp" where the original uses an uninitialised weight (the ramp is
    /// neither IN nor OUT; no setter reaches it: ON always starts a ramp; DEVIATIONS).
    pub fn advance_ramp(&mut self, frame: &FrameTime) -> f32 {
        match self.ramp {
            WobbleRamp::IN => {
                frame.step_timer(&mut self.ramp_timer);
                let weight = remap_clamped(self.ramp_timer, 0.0, self.ramp_in_time, 1.0, 0.0);
                if weight == 1.0 && self.ramp_out_when_full {
                    self.start_ramp(3);
                }
                weight
            }
            WobbleRamp::OUT => {
                frame.step_timer(&mut self.ramp_timer);
                let weight = remap_clamped(self.ramp_timer, 0.0, self.ramp_out_time, 0.0, 1.0);
                if weight == 0.0 {
                    self.set_mode(1);
                }
                weight
            }
            _ => panic!("wobble: on without a ramp"),
        }
    }

    /// Advances the phase by the frame's time and gives the scale of each axis: a cosine wave of
    /// the phase, shifted by a twentieth of a second per axis, between the minimum and the maximum.
    ///
    /// # Panics
    ///
    /// If no sine table is installed.
    pub fn step_waves(&mut self, frame: &FrameTime) -> Vec3 {
        frame.count_up(&mut self.phase);
        let wave = |axis: f32| {
            let unit = cosine_wave_unit(self.phase + (WAVE_PERIOD * axis) * 0.25, WAVE_PERIOD);
            lerp(unit, self.min_scale, self.max_scale)
        };
        Vec3::new(wave(0.0), wave(1.0), wave(2.0))
    }
}

/// The update, every frame (`bawobble_entrypoint_8`): nothing unless ON; then the ramp advances
/// ([`Wobble::advance_ramp`]) and the wobble is applied with its weight.
///
/// # Panics
///
/// As [`Wobble::advance_ramp`], and as [`apply_wobble`].
#[doc(alias = "bawobble_entrypoint_8")]
#[doc(alias = "_bawobble_entrypoint_8")]
pub fn update_wobble<W: WobbleBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).wobble.mode != WobbleMode::ON {
        return;
    }
    let frame = *world.frame_time();
    let weight = world.player_mut(player).wobble.advance_ramp(&frame);
    apply_wobble(world, player, weight);
}

/// Scales bone 3 by three waves (`func_808001C0_bawobble`): the list's weight is set to one, the
/// phase advances by the frame's time, and each axis takes a cosine wave of the phase, shifted by
/// a twentieth of a second per axis, between the minimum and the maximum scale; the override has
/// the weight given.
///
/// # Panics
///
/// "wobble: the model has no bone overrides" where the original writes through NULL.
#[doc(alias = "func_808001C0_bawobble")]
pub fn apply_wobble<W: WobbleBounds>(world: &mut W, player: PlayerSlot, weight: f32) {
    let overrides =
        model_bone_overrides(world, player).expect("wobble: the model has no bone overrides");
    world.set_bone_override_weight(overrides, 1.0);
    let frame = *world.frame_time();
    let scale = world.player_mut(player).wobble.step_waves(&frame);
    world.add_bone_override(
        Some(overrides),
        OverrideKind::Scale,
        WOBBLE_BONE,
        weight,
        scale,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(delta: f32) -> FrameTime {
        FrameTime::from_parts(delta, 0)
    }

    fn on(ramp: WobbleRamp) -> Wobble {
        Wobble {
            mode: WobbleMode::ON,
            ramp,
            ramp_in_time: 1.0,
            ramp_out_time: 2.0,
            ramp_timer: 1.0,
            ..Wobble::default()
        }
    }

    #[test]
    fn start_restarts_the_phase_and_ramps_in_unless_on_already() {
        let mut wobble = Wobble {
            mode: WobbleMode::OFF,
            phase: 3.0,
            ramp_in_time: 0.5,
            ..Wobble::default()
        };
        wobble.start();
        assert_eq!((wobble.mode, wobble.ramp), (WobbleMode::ON, WobbleRamp::IN));
        assert_eq!((wobble.phase, wobble.ramp_timer), (0.0, 0.5));
        wobble.phase = 3.0;
        wobble.start();
        assert_eq!(wobble.phase, 3.0);
    }

    #[test]
    fn the_modes_and_ramps_keep_their_low_byte() {
        let mut wobble = Wobble::default();
        wobble.set_mode(0x103);
        wobble.start_ramp(0x105);
        assert_eq!((wobble.mode, wobble.ramp), (WobbleMode(3), WobbleRamp(5)));
    }

    #[test]
    fn reset_and_stop_turn_the_wobble_off_with_no_ramp() {
        let mut wobble = on(WobbleRamp::OUT);
        wobble.ramp_out_when_full();
        wobble.set_ramp_times(1.0, 2.0);
        wobble.stop();
        assert_eq!(
            (wobble.mode, wobble.ramp),
            (WobbleMode::OFF, WobbleRamp::NONE)
        );
        assert!(!wobble.ramp_out_when_full);
        assert_eq!((wobble.ramp_in_time, wobble.ramp_out_time), (0.0, 0.0));
        wobble.clear();
        assert_eq!(wobble.mode, WobbleMode::CLEARED);
    }

    #[test]
    fn the_scale_range_takes_the_maximum_first() {
        let mut wobble = Wobble::default();
        wobble.set_scale_range(1.5, 0.5);
        assert_eq!((wobble.max_scale, wobble.min_scale), (1.5, 0.5));
    }

    #[test]
    fn the_ramp_in_rises_and_starts_the_ramp_out_when_asked_to() {
        let mut wobble = on(WobbleRamp::IN);
        assert_eq!(wobble.advance_ramp(&frame(0.25)), 0.25);
        assert_eq!(wobble.ramp, WobbleRamp::IN);
        wobble.ramp_out_when_full();
        assert_eq!(wobble.advance_ramp(&frame(2.0)), 1.0);
        assert_eq!((wobble.ramp, wobble.ramp_timer), (WobbleRamp::OUT, 2.0));
    }

    #[test]
    fn the_ramp_out_falls_and_turns_the_wobble_off() {
        let mut wobble = on(WobbleRamp::OUT);
        wobble.ramp_timer = 2.0;
        assert_eq!(wobble.advance_ramp(&frame(1.0)), 0.5);
        assert_eq!(wobble.mode, WobbleMode::ON);
        assert_eq!(wobble.advance_ramp(&frame(1.0)), 0.0);
        assert_eq!(wobble.mode, WobbleMode::OFF);
    }

    #[test]
    fn a_ramp_time_of_zero_gives_the_ends_of_the_output_range() {
        let mut wobble = on(WobbleRamp::IN);
        wobble.ramp_in_time = 0.0;
        assert_eq!(wobble.advance_ramp(&frame(0.0)), 0.0);
        let mut wobble = on(WobbleRamp::OUT);
        wobble.ramp_out_time = 0.0;
        wobble.ramp_timer = 0.0;
        assert_eq!(wobble.advance_ramp(&frame(0.0)), 1.0);
        assert_eq!(wobble.mode, WobbleMode::ON);
    }

    #[test]
    #[should_panic(expected = "wobble: on without a ramp")]
    fn the_wobble_on_without_a_ramp_has_no_weight() {
        on(WobbleRamp::NONE).advance_ramp(&frame(0.1));
    }
}
