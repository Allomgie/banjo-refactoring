//! The breath bubbles (`BreathBubbles`, `core2/1E6A730.c`): under water, bursts of air bubbles from
//! Banjo's or Kazooie's mouth, and the bubble trail of the torpedo.
//!
//! Wave 4c's step K0-D declared the block; the rest of the plan `4c/g5/breath_and_dust.md` ports the
//! functions: the setters ([`BreathBubbles::set_mode`], [`BreathBubbles::set_sounds_on`], the
//! single burst), the lifecycle steps ([`init_breath_bubbles`], [`free_breath_bubbles`],
//! [`update_breath_bubbles`]) and the trail ([`bubble_trail`], [`bubble_trail_default`]). The size
//! function `func_80090E40` is dropped (D-20).
//!
//! Equivalence decisions:
//!
//! * `func_80090E48` (the puff) reads an uninitialised local in the condition of its particle
//!   script's first argument and multiplies it by 0; the assembly has no load and passes 0 (a
//!   decompiler artefact, no DEVIATIONS row).
//! * The setters keep the low byte of their argument \[O1\], \[O2\].
//! * The trail's second remainder is advanced and reduced by its integer part as the first is, but
//!   its count is used by nothing; the conversion stays, as it stops the game for a remainder of
//!   2^31 or more (a stop point after the store, as the first count's).
//! * The particle emitter's box of the spawn shape (`func_800BA6B0`) is the narrow trait
//!   [`TrailEmitterWorld`]: [`EmitterSetting`] has no such setter.

use crate::actors::framework::world::{EmitterSetting, EngineWorld, ParticleWorld};
use crate::actors::player::api::main_player::main_player_transformation;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::effects::sounds::{SoundsBounds, play_effect_with_volume};
use crate::actors::player::{MediumClass, PlayerSlot, PlayersState, TransformationId};
use crate::subsystems::effects::EffectsWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_render::particles::manager::EmitterId;

/// T1. The breath bubbles (0x18 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct BreathBubbles {
    /// +0x00: the bubble sound's cooldown (counted down by `FrameTime::step_timer`).
    pub sound_cooldown: f32,
    /// +0x04: the time to the next burst.
    pub burst_wait: f32,
    /// +0x08: the time to the next bubble of the burst.
    pub bubble_wait: f32,
    /// +0x0C: the bubbles left in the burst.
    pub bubbles_left: u8,
    /// +0x0D: the burst comes from Kazooie's mouth \[O1: 0 and 1\].
    pub from_kazooie: bool,
    pub mode: BubbleMode, // +0x0E [O2]
    /// +0x0F: the bubbles sound \[O1: the setter stores the argument's low byte\].
    pub sounds_on: u8,
    /// +0x10, +0x14: the fractions of the trail's two counts (the second count is computed and unused).
    pub trail_remainder: f32,
    pub second_remainder: f32,
}

/// T2. How the bubbles come (+0x0E) \[O2: the setter stores the argument's low byte\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct BubbleMode(pub u8);
impl BubbleMode {
    /// 1: random bursts from either mouth (the init's).
    pub const RANDOM: Self = Self(1);
    /// 2: every burst from Kazooie's mouth.
    pub const KAZOOIE: Self = Self(2);
    /// 3: one bubble at every wait.
    pub const SINGLE: Self = Self(3);
    /// 4: no bubbles (the trail's mode); leaving it clears the timers.
    pub const OFF: Self = Self(4);
}

/// The volume of the bubbles' sound.
const BUBBLE_VOLUME: i32 = 0x1770;
/// The bubbles' sound (`0x3ED`).
const BUBBLE_SOUND: i32 = 0x3ED;
/// The time the bubbles' sound waits before it plays again.
const SOUND_COOLDOWN: f32 = 0.12;
/// The model point of the mouth of Banjo and of Kazooie when she is out alone.
const MOUTH_POINT: i32 = 5;
/// The model point of Kazooie's mouth when she is in the backpack.
const BACKPACK_MOUTH_POINT: i32 = 8;

impl BreathBubbles {
    /// Sets the mode (`func_800910BC`): leaving [`BubbleMode::OFF`] clears the waits, the count and
    /// the remainders.
    #[doc(alias = "func_800910BC")]
    pub fn set_mode(&mut self, mode: i32) {
        if self.mode == BubbleMode::OFF {
            self.burst_wait = 0.0;
            self.bubbles_left = 0;
            self.second_remainder = 0.0;
            self.trail_remainder = self.second_remainder;
        }
        self.mode = BubbleMode(mode as u8);
    }

    /// Switches the bubbles' sound on or off (`func_80091104`; the low byte of the argument).
    #[doc(alias = "func_80091104")]
    pub fn set_sounds_on(&mut self, sounds_on: i32) {
        self.sounds_on = sounds_on as u8;
    }

    /// Prepares one single bubble at once (`func_80091030`).
    #[doc(alias = "func_80091030")]
    pub fn set_single_burst(&mut self) {
        self.bubble_wait = 0.0;
        self.burst_wait = 0.0;
        self.bubbles_left = 1;
    }
}

/// What the breath bubbles ask of the world beyond the player's blocks, the particles, the
/// sounds and the effects: the box the particles of the trail start in (`func_800BA6B0`,
/// `bt_render::particles::emitter::Emitter::set_box_range`; the owner is `bt_render`).
pub trait TrailEmitterWorld {
    /// `func_800BA6B0`. Makes the spawn shape of the emitter a box with the given corners.
    fn set_spawn_box(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]);
}

/// What the breath bubbles' functions need of the world.
pub trait BreathBounds:
    PlayersState
    + AppearanceWorld
    + EffectsWorld
    + ParticleWorld
    + EngineWorld
    + SoundsBounds
    + TrailEmitterWorld
{
}

impl<W> BreathBounds for W where
    W: PlayersState
        + AppearanceWorld
        + EffectsWorld
        + ParticleWorld
        + EngineWorld
        + SoundsBounds
        + TrailEmitterWorld
{
}

/// One bubble from the mouth (`func_80090E48`): a puff of air bubbles at the mouth, and the
/// bubbles' sound when its cooldown is over.
#[doc(alias = "func_80090E48")]
pub fn puff<W: BreathBounds>(world: &mut W, player: PlayerSlot) {
    let from_kazooie = world.player(player).breath_bubbles.from_kazooie;
    let point =
        if !from_kazooie || main_player_transformation(world) != TransformationId::BANJO_KAZOOIE {
            MOUTH_POINT
        } else {
            BACKPACK_MOUTH_POINT
        };
    let mouth = world.model_point(player, point);
    let emitter = world.spawn_player_air_bubbles(player, &mouth, 0.0);
    let script = world.players().effects.puff_script;
    world.run_particle_script(emitter, None, None, 1.0, script);
    let breath = &mut world.player_mut(player).breath_bubbles;
    if breath.sounds_on != 0 && breath.sound_cooldown == 0.0 {
        breath.sound_cooldown = SOUND_COOLDOWN;
        let pitch = world.rng_mut().next_float_in(0.5, 0.7);
        play_effect_with_volume(world, player, BUBBLE_SOUND, pitch, BUBBLE_VOLUME);
    }
}

/// Rolls the next burst (`func_80090F38`): one bubble, one to four, or six to fifteen, after a
/// random wait.
#[doc(alias = "func_80090F38")]
pub fn roll_burst<W: BreathBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).breath_bubbles.bubble_wait = 0.0;
    let roll = world.rng_mut().next_unit();
    if roll < 0.5 {
        let wait = world.rng_mut().next_float_in(0.6, 0.7);
        let breath = &mut world.player_mut(player).breath_bubbles;
        breath.burst_wait = wait;
        breath.bubbles_left = 1;
        return;
    }
    if roll < 0.7 {
        let wait = world.rng_mut().next_float_in(0.7, 1.0);
        world.player_mut(player).breath_bubbles.burst_wait = wait;
        let count = world.rng_mut().next_int_in(1, 4);
        world.player_mut(player).breath_bubbles.bubbles_left = count as u8;
        return;
    }
    let wait = world.rng_mut().next_float_in(2.3, 2.6);
    world.player_mut(player).breath_bubbles.burst_wait = wait;
    let count = world.rng_mut().next_int_in(6, 15);
    world.player_mut(player).breath_bubbles.bubbles_left = count as u8;
}

/// The breath bubbles' free (`func_80091054`): nothing.
#[doc(alias = "func_80091054")]
pub fn free_breath_bubbles<W: PlayersState>(_world: &mut W, _player: PlayerSlot) {}

/// The breath bubbles' init (`func_8009105C`): no burst, two seconds to the first, the sound on,
/// the mode [`BubbleMode::RANDOM`].
#[doc(alias = "func_8009105C")]
pub fn init_breath_bubbles<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let breath = &mut world.player_mut(player).breath_bubbles;
    breath.bubbles_left = 0;
    breath.burst_wait = 2.0;
    breath.mode = BubbleMode(0);
    breath.trail_remainder = 0.0;
    breath.second_remainder = 0.0;
    breath.sounds_on = 1;
    breath.set_mode(i32::from(BubbleMode::RANDOM.0));
}

/// The breath bubbles' update (`func_80091110`): under water and not off, the bubbles of a burst
/// come at their waits, and the next burst is rolled when its wait is over (the random mouth for
/// [`BubbleMode::RANDOM`]).
#[doc(alias = "func_80091110")]
pub fn update_breath_bubbles<W: BreathBounds>(world: &mut W, player: PlayerSlot) {
    let frame = *world.frame_time();
    frame.step_timer(&mut world.player_mut(player).breath_bubbles.sound_cooldown);
    if world.medium_class(player) != MediumClass::UNDERWATER
        || world.player(player).breath_bubbles.mode == BubbleMode::OFF
    {
        return;
    }
    let delta = frame.delta();
    if world.player(player).breath_bubbles.bubbles_left != 0 {
        let breath = &mut world.player_mut(player).breath_bubbles;
        breath.bubble_wait -= delta;
        if breath.bubble_wait < 0.0 {
            let wait = world.rng_mut().next_float_in(0.066, 0.1);
            let breath = &mut world.player_mut(player).breath_bubbles;
            breath.bubble_wait = wait;
            breath.bubbles_left -= 1;
            puff(world, player);
        }
    }
    let breath = &mut world.player_mut(player).breath_bubbles;
    breath.burst_wait -= delta;
    // The original tests `!(wait > 0)`: a wait that is NaN counts as over.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(breath.burst_wait > 0.0) {
        if breath.mode == BubbleMode::SINGLE {
            breath.set_single_burst();
        } else {
            roll_burst(world, player);
        }
        let breath = &mut world.player_mut(player).breath_bubbles;
        if breath.mode == BubbleMode::KAZOOIE {
            breath.from_kazooie = true;
            return;
        }
        if world.rng_mut().next_unit() >= 0.5 {
            world.player_mut(player).breath_bubbles.from_kazooie = false;
            return;
        }
        world.player_mut(player).breath_bubbles.from_kazooie = true;
    }
}

/// The torpedo's bubble trail (`func_80091290`): a puff of air bubbles at a point of the model,
/// as many particles as the speed and the frame's time count (the fraction is kept), and, for
/// `wide`, a box to start in and larger particles.
#[doc(alias = "func_80091290")]
pub fn bubble_trail<W: BreathBounds>(
    world: &mut W,
    player: PlayerSlot,
    speed: f32,
    wide: bool,
    point: i32,
) {
    let scale = remap_clamped(speed, 5.0, 20.0, 4.0, 0.7);
    let position = world.bone_position(player, point);
    let frame = *world.frame_time();
    let breath = &mut world.player_mut(player).breath_bubbles;
    breath.trail_remainder += speed * frame.delta();
    let count = truncate_to_i32(breath.trail_remainder);
    breath.trail_remainder -= count as f32;
    let emitter = world.spawn_player_air_bubbles(player, &position, 40.0);
    world.configure_emitter(
        emitter,
        EmitterSetting::VelocityBox([-60, -50, -60], [60, 100, 60]),
    );
    if wide {
        world.set_spawn_box(emitter, [-50, -70, -50], [50, 70, 50]);
        world.configure_emitter(emitter, EmitterSetting::StartSizeRange(0.09, 0.1));
        world.configure_emitter(emitter, EmitterSetting::EndSizeRange(0.2, 0.22));
    } else {
        world.configure_emitter(emitter, EmitterSetting::StartSizeRange(0.09, 0.09));
        world.configure_emitter(emitter, EmitterSetting::EndSizeRange(0.12, 0.12));
    }
    world.configure_emitter(emitter, EmitterSetting::LifetimeRange(scale, scale));
    for _ in 0..count {
        world.spawn_particles(emitter, 1);
    }
    let mut speed = speed;
    if speed > 3.0 {
        speed = remap_clamped(speed, 3.0, 60.0, 3.0, 8.0);
    }
    let breath = &mut world.player_mut(player).breath_bubbles;
    breath.second_remainder += speed * frame.delta();
    let count = truncate_to_i32(breath.second_remainder);
    breath.second_remainder -= count as f32;
}

/// The trail at the model's bone 4 (`func_800914FC`).
#[doc(alias = "func_800914FC")]
pub fn bubble_trail_default<W: BreathBounds>(
    world: &mut W,
    player: PlayerSlot,
    speed: f32,
    wide: bool,
) {
    bubble_trail(world, player, speed, wide, 4);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaving_off_clears_the_waits_and_the_remainders() {
        let mut breath = BreathBubbles {
            burst_wait: 1.0,
            bubbles_left: 3,
            trail_remainder: 0.5,
            second_remainder: 0.25,
            mode: BubbleMode::OFF,
            ..BreathBubbles::default()
        };
        breath.set_mode(1);
        assert_eq!(breath.mode, BubbleMode::RANDOM);
        assert_eq!(
            (
                breath.burst_wait,
                breath.bubbles_left,
                breath.trail_remainder,
                breath.second_remainder
            ),
            (0.0, 0, 0.0, 0.0)
        );
    }

    #[test]
    fn the_setters_keep_the_low_byte() {
        let mut breath = BreathBubbles::default();
        breath.set_mode(0x104);
        breath.set_sounds_on(0x1FF);
        assert_eq!((breath.mode, breath.sounds_on), (BubbleMode(4), 0xFF));
    }

    #[test]
    fn a_single_burst_is_one_bubble_at_once() {
        let mut breath = BreathBubbles {
            bubble_wait: 1.0,
            burst_wait: 2.0,
            bubbles_left: 9,
            ..BreathBubbles::default()
        };
        breath.set_single_burst();
        assert_eq!(
            (breath.bubble_wait, breath.burst_wait, breath.bubbles_left),
            (0.0, 0.0, 1)
        );
    }
}
