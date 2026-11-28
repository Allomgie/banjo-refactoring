//! The squash (`Squash`, `overlays/ba/squash.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/pose.md` fills it in. A squash of a kind
//! (1 flat, 2 sideways) is held for 5 seconds, then the model springs back for 1.7 seconds with
//! three sound steps and a wobbling scale; every frame the scale is applied as scale overrides of
//! the model's bones, chosen by the model. Ported: the 7 originals with a body
//! (`basquash_entrypoint_1` to `_4`, `func_80800008_basquash`, `func_80800140_basquash`,
//! `func_80800260_basquash`); `basquash_entrypoint_0` (the block's size) is dropped (D-20).
//!
//! Equivalence decisions:
//! - The state and the kind are stored as the original stores them: the state's low byte, the
//!   kind's low byte (the setter's `switch` has three cases and any state is stored).
//! - The plan's text names a reset of the override list in `apply_squash`; the C only sets the
//!   list's weight to one (as `apply_wobble` does), and so does the port.
//! - The spring-back's sound scripts: the original passes the address of a step's script, 12 bytes
//!   per step into one blob; the port keeps the blob's first script as a [`SoundScriptRef`] and
//!   the step's script is that place plus 6 halfwords per step ([`SquashSounds`]; T5 changed from
//!   the two `Vec<i16>` of step K0-D, which no sound service can take).
//! - The spring-back's step is `time / 0.5666667` truncated; a time of 2^31 steps or more, or a
//!   NaN, stops the game at the conversion before any store ([`truncate_to_i32`]). The step 3 (the
//!   first spring-back frame when no time has passed) starts the script behind the table's three;
//!   a step whose script place does not fit the reference panics (glitch candidate).

use crate::actors::framework::world::{EngineWorld, ModelRenderWorld, SoundScriptRef};
use crate::actors::player::OptionalComponent;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::actors::player::appearance::model::model_bone_overrides;
use crate::actors::player::effects::PlayerEffectsWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{fmod, fraction_of_period, max_f32, remap, remap_clamped};
use bt_core::math::trig::sin_degrees;
use bt_core::math::vec3::Vec3;
use bt_render::model::bone_overrides::OverrideKind;

/// What the squash's world functions need.
pub trait SquashBounds: PlayersState + EngineWorld + ModelRenderWorld + PlayerEffectsWorld {}
impl<W: PlayersState + EngineWorld + ModelRenderWorld + PlayerEffectsWorld> SquashBounds for W {}

/// The seconds of one spring-back step (`0.5666666627`).
const STEP_PERIOD: f32 = 0.566_666_66;

/// T3. The squash (0xC bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Squash {
    /// +0x00: the spring-back's step whose sound was started (the time in steps).
    pub step: u8,
    pub state: SquashState, // +0x01 [O2]
    /// +0x02: how the model is squashed (1 flat, 2 sideways; others nothing) \[O2: stored as it comes\].
    pub kind: u8,
    pub time: f32, // +0x04
    /// +0x08: 0 flat to 1 the full model.
    pub scale: f32,
}

/// T4. The squash's state \[O2: the setter's switch has three cases and stores any value\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SquashState(pub u8);
impl SquashState {
    pub const IDLE: Self = Self(1);
    pub const SQUASHED: Self = Self(2);
    pub const SPRINGING_BACK: Self = Self(3);
}

/// T5. The spring-back's sounds (`D_808006B0_basquash`, `D_808006C4_basquash`: ROM content, in
/// the sound table the world loads).
#[derive(Clone, Copy, Debug, Default)]
pub struct SquashSounds {
    /// The script that sets up the source (`D_808006B0_basquash`).
    pub source_script: SoundScriptRef,
    /// The first step script (`D_808006C4_basquash`); the next step's script is 6 halfwords
    /// further, and the table's tail (the step after the third) 18.
    pub step_scripts: SoundScriptRef,
}

impl SquashSounds {
    /// The script of a spring-back step: its place in the table, 6 halfwords per step.
    ///
    /// # Panics
    ///
    /// If the place does not fit a script reference (a negative step, or a time far beyond the
    /// spring-back's).
    pub fn step_script(&self, step: i32) -> SoundScriptRef {
        let place = i64::from(self.step_scripts.0) + i64::from(step) * 6;
        SoundScriptRef(
            u16::try_from(place).expect("squash: the step's sound script is outside the table"),
        )
    }
}

/// The model families the squash's bones are chosen by (`func_80800260_basquash`'s switch).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
    /// The models 0x607, 0x608, 0x61F.
    Model607,
    /// The models 0x61C, 0x83A.
    Model61C,
    /// The model 0x60C.
    Model60C,
    Other,
}

/// Squashes the model by `kind` (`basquash_entrypoint_3`): the kind's low byte is stored and the
/// state becomes SQUASHED.
#[doc(alias = "basquash_entrypoint_3")]
#[doc(alias = "_basquash_entrypoint_3")]
pub fn squash<W: SquashBounds>(world: &mut W, player: PlayerSlot, kind: i32) {
    world.player_mut(player).squash.kind = kind as u8;
    enter_state(world, player, 2);
}

/// The init (`basquash_entrypoint_2`): no kind, no state, then IDLE.
#[doc(alias = "basquash_entrypoint_2")]
#[doc(alias = "_basquash_entrypoint_2")]
pub fn init_squash<W: SquashBounds>(world: &mut W, player: PlayerSlot) {
    let block = &mut world.player_mut(player).squash;
    block.kind = 0;
    block.state = SquashState(0);
    enter_state(world, player, 1);
}

/// The free (`basquash_entrypoint_1`): the block is the player's own, nothing to give back.
#[doc(alias = "basquash_entrypoint_1")]
#[doc(alias = "_basquash_entrypoint_1")]
pub fn free_squash<W: SquashBounds>(_world: &mut W, _player: PlayerSlot) {}

/// Enters a state (`func_80800008_basquash`): IDLE (1) clears the time and the scale and turns
/// the squash's component off; SQUASHED (2) restarts the step, sets the time to 5 seconds and the
/// scale to one and turns the component on; SPRINGING_BACK (3) sets the time to 1.7 seconds. Any
/// state is stored (its low byte).
#[doc(alias = "func_80800008_basquash")]
pub fn enter_state<W: SquashBounds>(world: &mut W, player: PlayerSlot, state: i32) {
    let player = world.player_mut(player);
    match state {
        1 => {
            player.squash.time = 0.0;
            player.squash.scale = 0.0;
            player.switches.set(OptionalComponent::Squash, 0);
        }
        2 => {
            player.squash.step = 0;
            player.squash.time = 5.0;
            player.squash.scale = 1.0;
            player.switches.set(OptionalComponent::Squash, 1);
        }
        3 => player.squash.time = 1.7,
        _ => {}
    }
    player.squash.state = SquashState(state as u8);
}

/// The update, every frame (`basquash_entrypoint_4`): counts the time down, then by state:
/// SQUASHED applies the squash and springs back when the time is out; SPRINGING_BACK runs the
/// spring-back and applies the squash and goes IDLE when the time is out.
#[doc(alias = "basquash_entrypoint_4")]
#[doc(alias = "_basquash_entrypoint_4")]
pub fn update_squash<W: SquashBounds>(world: &mut W, player: PlayerSlot) {
    let frame = *world.frame_time();
    frame.step_timer(&mut world.player_mut(player).squash.time);
    match world.player(player).squash.state {
        SquashState::SQUASHED => {
            apply_squash(world, player);
            if world.player(player).squash.time == 0.0 {
                enter_state(world, player, 3);
            }
        }
        SquashState::SPRINGING_BACK => {
            spring_back(world, player);
            apply_squash(world, player);
            if world.player(player).squash.time == 0.0 {
                enter_state(world, player, 1);
            }
        }
        _ => {}
    }
}

/// The spring-back's scale and sounds (`func_80800140_basquash`): when the step (the time over
/// 0.5667 seconds) changes, a new sound source is started and the step's script runs on it; the
/// scale is a sine of the time within the step, faded by a ramp, plus the step over three.
///
/// # Panics
///
/// As [`truncate_to_i32`] for a time of 2^31 steps or more or a NaN (the original stops the game
/// there, before any store), and as [`SquashSounds::step_script`].
#[doc(alias = "func_80800140_basquash")]
pub fn spring_back<W: SquashBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player).squash;
    let step = truncate_to_i32(block.time / STEP_PERIOD);
    if step != i32::from(block.step) {
        let sounds = world.players().appearance.squash_sounds;
        let source = world.start_source(player, None, sounds.source_script);
        let source = Some(source).filter(|source| !source.is_none());
        world.start_source(player, source, sounds.step_script(step));
    }
    let block = &mut world.player_mut(player).squash;
    block.step = step as u8;
    let within = fmod(block.time, STEP_PERIOD);
    let wave = sin_degrees(fraction_of_period(within, 0.15) * 360.0);
    let fade = remap_clamped(within, 0.0, STEP_PERIOD, 0.0, 0.6);
    block.scale = wave * fade + step as f32 / 3.0;
}

/// Writes the squash's scale as scale overrides of the model's bones (`func_80800260_basquash`):
/// the kind 1 (flat) scales the body's bone on one axis and its two neighbours the other way, the
/// kind 2 (sideways) the bone 3 and, for the two families that have limbs, four more; other kinds
/// write nothing.
///
/// # Panics
///
/// "squash: the model has no bone overrides" where the original writes through NULL.
#[doc(alias = "func_80800260_basquash")]
pub fn apply_squash<W: SquashBounds>(world: &mut W, player: PlayerSlot) {
    let overrides =
        model_bone_overrides(world, player).expect("squash: the model has no bone overrides");
    world.set_bone_override_weight(overrides, 1.0);
    let block = world.player(player).squash;
    let shrink = max_f32(remap(block.scale, 0.0, 1.0, 1.0, 0.08), 0.08);
    let grow = 1.0 / shrink;
    let family = match world.player(player).model.model_id() {
        0x607 | 0x608 | 0x61F => Family::Model607,
        0x61C | 0x83A => Family::Model61C,
        0x60C => Family::Model60C,
        _ => Family::Other,
    };
    let mut scale_bone = |bone: u8, scale: Vec3| {
        world.add_bone_override(Some(overrides), OverrideKind::Scale, bone, 1.0, scale);
    };
    match block.kind {
        1 => match family {
            Family::Model60C => scale_bone(0x43, Vec3::new(1.0, shrink, 1.0)),
            Family::Model61C => scale_bone(0x6B, Vec3::new(1.0, shrink, 1.0)),
            Family::Model607 | Family::Other => {
                scale_bone(1, Vec3::new(1.0, shrink, 1.0));
                scale_bone(0x1C, Vec3::new(1.0, grow, 1.0));
                scale_bone(0xE, Vec3::new(1.0, grow, 1.0));
            }
        },
        2 => {
            scale_bone(3, Vec3::new(shrink, 1.0, 1.0));
            if matches!(family, Family::Model607 | Family::Model61C) {
                for bone in [0xA, 0x18, 0xE, 0x1C] {
                    scale_bone(bone, Vec3::new(grow, shrink, 1.0));
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sounds() -> SquashSounds {
        SquashSounds {
            source_script: SoundScriptRef(1),
            step_scripts: SoundScriptRef(100),
        }
    }

    #[test]
    fn a_step_script_is_six_halfwords_further_than_the_one_before() {
        let sounds = sounds();
        assert_eq!(sounds.step_script(0), SoundScriptRef(100));
        assert_eq!(sounds.step_script(2), SoundScriptRef(112));
        // The first spring-back frame with no time passed: the place behind the table's three.
        assert_eq!(sounds.step_script(3), SoundScriptRef(118));
    }

    #[test]
    #[should_panic(expected = "outside the table")]
    fn a_negative_step_has_no_script() {
        sounds().step_script(-17);
    }

    #[test]
    #[should_panic(expected = "outside the table")]
    fn a_step_beyond_the_reference_has_no_script() {
        sounds().step_script(i32::MAX);
    }
}
