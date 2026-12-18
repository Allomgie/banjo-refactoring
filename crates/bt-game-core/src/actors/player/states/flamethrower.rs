//! `actors::player::states::flamethrower` (TU `bs/bkflamethrower.c`, overlay `bsbkflamethrower`):
//! the dragon pair's fire breath (state 0x18A): a wind-up, a hold while B is held, a release and
//! a wind-down, with a quick B press chaining into the breegull bash (0x189); and the ray source
//! the flamethrower of the abilities asks ([`flame_ray_of`]), which both the pair's and Kazooie's
//! states name. Kazooie's state ([`kazooie::flamethrower`](super::kazooie::flamethrower)) is a
//! copy with her own animation, marks and offsets; the phase change and the update are shared
//! through [`Rider`] (plan F18 to F23).
//!
//! Equivalence decisions:
//! - The phase is word 0 of the scratch ([`FlamePhase`], plan T5; the original's `switch` has no
//!   arm for another value, and the update's `switch` on a word beside the five does nothing).
//! - `func_80800094` (the phase change) calls `baanim_getAnimCtrlPtr` without the player (K&R, the
//!   register holds it): the player is passed (category D).
//! - The set-up keeps the original's order: the chain timer is set before the flamethrower of the
//!   abilities starts (O7).
//! - The marks of the voice and of the hold are the floats of the original (the pair's are passed
//!   as K&R integer words: 0.22 and 0.4).
//! - Calls into other owners' code are services ([`FlamethrowerServices`]), one method per original
//!   callee, stubbed one by one in the verification.

use super::crouch::Rider;
use super::kazooie::{
    KazooieBounds, KazooieServices, hook_of, pressed, released, scratch_word, set_scratch_word,
};
use crate::actors::player::abilities::flamethrower::FlameRaySource;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState,
    StateHook, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_core::math::vec3::{Vec3, add_assign, set_direction, set_length_into};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The pair's flamethrower (row 0x18A).
pub const FLAMETHROWER: PlayerStateId = PlayerStateId::FLAMETHROWER;
/// The state a quick B press chains into (the breegull bash).
pub const BREEGULL_BASH: PlayerStateId = PlayerStateId(0x189);
/// Kazooie's flamethrower (row 0x18B).
pub const KAZOOIE_FLAMETHROWER: PlayerStateId = PlayerStateId(0x18B);

const CHAIN_TIMER: StepTimerId = StepTimerId(0);
const RELEASE_TIMER: StepTimerId = StepTimerId(1);
const HOLD_TIMER: StepTimerId = StepTimerId(2);
/// The ability that opens the chain into the bash (`func_800C6E38(0x32)`).
const ABILITY_CHAIN: AbilityId = AbilityId(0x32);

/// T5. The phase of the fire breath, word 0 of the scratch (the word stays raw, \[O3\]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlamePhase {
    /// The flamethrower stopped.
    Stop = 0,
    /// The wind-up.
    WindUp = 1,
    /// The hold: the flame burns while B is held.
    Hold = 2,
    /// The release: the flame dies down.
    Release = 3,
    /// The wind-down: the animation runs out.
    WindDown = 4,
}

impl FlamePhase {
    /// The phase of a scratch word; `None` for any other word.
    #[must_use]
    pub fn from_word(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Stop),
            1 => Some(Self::WindUp),
            2 => Some(Self::Hold),
            3 => Some(Self::Release),
            4 => Some(Self::WindDown),
            _ => None,
        }
    }

    /// The word of the phase.
    #[must_use]
    pub fn word(self) -> u32 {
        self as u32
    }
}

impl Rider {
    /// The ray source of the abilities' flamethrower this rider breathes with.
    #[must_use]
    pub fn ray_source(self) -> FlameRaySource {
        match self {
            Self::Pair => FlameRaySource::Pair,
            Self::Kazooie => FlameRaySource::Kazooie,
        }
    }
}

/// What the fire breath asks of other owners' code: one method per original callee (the oracle
/// stubs each at its address), beside the Kazooie family's services.
pub trait FlamethrowerServices {
    /// `func_8009D874`. The squawk.
    fn play_squawk(&mut self, player: PlayerSlot);
    /// `_baflamethrower_entrypoint_2`. Starts the flamethrower of the abilities with a ray source.
    fn start_flamethrower(&mut self, player: PlayerSlot, source: FlameRaySource);
    /// `_baflamethrower_entrypoint_3`. Fires.
    fn fire_flamethrower(&mut self, player: PlayerSlot);
    /// `_baflamethrower_entrypoint_4`. Ends the fire.
    fn end_flamethrower(&mut self, player: PlayerSlot);
    /// `_baflamethrower_entrypoint_1`. Stops the flamethrower.
    fn stop_flamethrower(&mut self, player: PlayerSlot);
    /// `_baflamethrower_entrypoint_5`. The flamethrower's frame.
    fn update_flamethrower(&mut self, player: PlayerSlot);
    /// `_bsstand_entrypoint_8`. The state the pair's standing goes on to.
    fn stand_next_state(&mut self, player: PlayerSlot, next: PlayerStateId) -> PlayerStateId;
    /// `_bskazstill_entrypoint_4`. The state Kazooie's standing goes on to.
    fn kazooie_stand_next_state(
        &mut self,
        player: PlayerSlot,
        next: PlayerStateId,
    ) -> PlayerStateId;
}

/// The bound of the module: the family's bound and the fire breath's services.
pub trait FlamethrowerBounds: KazooieBounds + FlamethrowerServices {}

impl<W> FlamethrowerBounds for W where W: KazooieBounds + FlamethrowerServices {}

/// The ray of a source (`bsbkflamethrower_entrypoint_0`, `bskazflamethrower_entrypoint_0`): the
/// origin and the direction. The direction is the unit vector along the negated pitch and the
/// yaw; the origin is the position, 40 (the pair) or 17 (Kazooie) units along it and 94 or 57
/// up.
#[doc(alias = "bsbkflamethrower_entrypoint_0")]
#[doc(alias = "_bsbkflamethrower_entrypoint_0")]
#[doc(alias = "bskazflamethrower_entrypoint_0")]
#[doc(alias = "_bskazflamethrower_entrypoint_0")]
pub fn flame_ray_of<W: PlayersState>(
    world: &W,
    player: PlayerSlot,
    source: FlameRaySource,
) -> (Vec3, Vec3) {
    let (length, height) = match source {
        FlameRaySource::Pair => (40.0, 94.0),
        FlameRaySource::Kazooie => (17.0, 57.0),
    };
    let block = world.player(player);
    let mut direction = Vec3::default();
    set_direction(&mut direction, -block.pitch.get(), block.yaw.get(), 1.0);
    let mut origin = block.position.get();
    let mut offset = Vec3::default();
    set_length_into(&mut offset, &direction, length);
    add_assign(&mut origin, &offset);
    origin.y += height;
    (origin, direction)
}

/// Enters a phase of the fire breath (`func_80800094_bsbkflamethrower`,
/// `func_80800094_bskazflamethrower`): the wind-up plays the animation and starts the flamethrower,
/// the hold keeps a subrange and fires, the release ends the fire, the wind-down lets the
/// animation run out, the stop stops the flamethrower.
#[doc(alias = "func_80800094_bsbkflamethrower")]
#[doc(alias = "func_80800094_bskazflamethrower")]
pub fn set_flame_phase<W: FlamethrowerBounds>(
    world: &mut W,
    player: PlayerSlot,
    rider: Rider,
    phase: FlamePhase,
) {
    set_scratch_word(world, player, 0, phase.word());
    match phase {
        FlamePhase::WindUp => {
            let animation = match rider {
                Rider::Pair => 0xE0,
                Rider::Kazooie => 0xE1,
            };
            let settings = KazooieServices::animation_settings(world);
            world
                .player_mut(player)
                .animation
                .play_once_smooth(&settings, animation, 1.0);
            KazooieServices::set_modes(
                world,
                player,
                PlayerAnimUpdateMode(1),
                YawUpdateMode(3),
                TurnMode(8),
                PlayerPhysicsMode(2),
            );
            let block = world.player_mut(player);
            block.yaw.set_bounded_speed(300.0, 1.6);
            block.physics.set_target_speed(0.0);
            if rider == Rider::Pair {
                block.appearance.set_expression(1);
                world.play_squawk(player);
                let chain = if KazooieServices::ability_learned(world, ABILITY_CHAIN) {
                    0.24
                } else {
                    0.0
                };
                world.player_mut(player).step_timers.set(CHAIN_TIMER, chain);
            }
            world.start_flamethrower(player, rider.ray_source());
        }
        FlamePhase::Hold => {
            let (from, to) = match rider {
                Rider::Pair => (0.4, 0.6),
                Rider::Kazooie => (0.375, 0.5625),
            };
            let block = world.player_mut(player);
            let controller = block.animation.controller_mut();
            controller.set_subrange(from, to);
            controller.set_playback_type(PlaybackType::LoopSubrange);
            block.step_timers.set(HOLD_TIMER, 0.14);
            world.fire_flamethrower(player);
        }
        FlamePhase::Release => {
            world.end_flamethrower(player);
            world
                .player_mut(player)
                .step_timers
                .set(RELEASE_TIMER, 0.05);
        }
        FlamePhase::WindDown => {
            let block = world.player_mut(player);
            block
                .animation
                .controller_mut()
                .set_playback_type(PlaybackType::Once);
            block.animation.set_end(1.0);
        }
        FlamePhase::Stop => {
            world.stop_flamethrower(player);
            if rider == Rider::Pair {
                world.player_mut(player).appearance.set_expression(0);
            }
        }
    }
}

/// A frame of the fire breath: the pair's quick B press chains into the bash, the timers count
/// down, the phase's work, the flamethrower's frame, the state change.
pub(crate) fn update_flame_state<W: FlamethrowerBounds>(
    world: &mut W,
    player: PlayerSlot,
    rider: Rider,
) {
    let mut next = PlayerStateId::NONE;
    let delta = KazooieServices::frame_delta(world);
    if rider == Rider::Pair {
        if world.player(player).step_timers.get(CHAIN_TIMER) != 0.0
            && pressed(world, player, ControllerButton::B)
        {
            next = BREEGULL_BASH;
        }
        world
            .player_mut(player)
            .step_timers
            .count_down(CHAIN_TIMER, delta);
    }
    match FlamePhase::from_word(scratch_word(world, player, 0)) {
        Some(FlamePhase::WindUp) => {
            let (voice_mark, hold_mark) = match rider {
                Rider::Pair => (0.22, 0.4),
                Rider::Kazooie => (0.2, 0.375),
            };
            if world.player(player).animation.is_at(voice_mark) {
                KazooieServices::play_voice_with_volume(world, player, 0x459F, 1.0, 0x6590);
            }
            if world.player(player).animation.is_at(hold_mark) {
                set_flame_phase(world, player, rider, FlamePhase::Hold);
            }
        }
        Some(FlamePhase::Hold) => {
            world
                .player_mut(player)
                .step_timers
                .count_down(HOLD_TIMER, delta);
            if world.player(player).step_timers.is_zero(HOLD_TIMER)
                && released(world, player, ControllerButton::B)
            {
                set_flame_phase(world, player, rider, FlamePhase::Release);
            }
        }
        Some(FlamePhase::Release) => {
            if world
                .player_mut(player)
                .step_timers
                .count_down(RELEASE_TIMER, delta)
            {
                set_flame_phase(world, player, rider, FlamePhase::WindDown);
            }
        }
        Some(FlamePhase::WindDown) => {
            if world.player(player).animation.is_stopped() {
                next = match rider {
                    Rider::Pair => PlayerStateId(1),
                    Rider::Kazooie => PlayerStateId(0xBB),
                };
            }
            if world.player(player).animation.timer() > 0.7 {
                next = match rider {
                    Rider::Pair => world.stand_next_state(player, next),
                    Rider::Kazooie => world.kazooie_stand_next_state(player, next),
                };
            }
        }
        Some(FlamePhase::Stop) | None => {}
    }
    world.update_flamethrower(player);
    KazooieServices::set_state(world, player, next);
}

/// The exit hook of the pair's fire breath: the stop phase.
#[doc(alias = "bsbkflamethrower_entrypoint_1")]
#[doc(alias = "_bsbkflamethrower_entrypoint_1")]
pub fn flamethrower_exit<W: FlamethrowerBounds>(world: &mut W, player: PlayerSlot) {
    set_flame_phase(world, player, Rider::Pair, FlamePhase::Stop);
}

/// The enter hook of the pair's fire breath: the phase word cleared, then the wind-up.
#[doc(alias = "bsbkflamethrower_entrypoint_2")]
#[doc(alias = "_bsbkflamethrower_entrypoint_2")]
pub fn flamethrower_enter<W: FlamethrowerBounds>(world: &mut W, player: PlayerSlot) {
    set_scratch_word(world, player, 0, 0);
    set_flame_phase(world, player, Rider::Pair, FlamePhase::WindUp);
}

/// The update hook of the pair's fire breath.
#[doc(alias = "bsbkflamethrower_entrypoint_3")]
#[doc(alias = "_bsbkflamethrower_entrypoint_3")]
pub fn flamethrower_update<W: FlamethrowerBounds>(world: &mut W, player: PlayerSlot) {
    update_flame_state(world, player, Rider::Pair);
}

/// The interrupt entry of the fire breath's rows (`func_80099B94`, 4c's).
pub fn flame_interrupt<W: FlamethrowerBounds>(world: &mut W, player: PlayerSlot) {
    StateAnswers::answer_interrupt(world, player);
}

/// The pair's fire breath's row of the state table (`D_80800450_bsbkflamethrower`).
#[doc(alias = "bsbkflamethrower_entrypoint_4")]
#[doc(alias = "_bsbkflamethrower_entrypoint_4")]
#[must_use]
pub fn flamethrower_hook<W: FlamethrowerBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        flamethrower_exit::<W>,
        flamethrower_enter::<W>,
        flamethrower_update::<W>,
        flame_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests;
