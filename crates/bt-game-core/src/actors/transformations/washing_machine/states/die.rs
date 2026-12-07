//! The washing machine's death (`bs/washer.c`, state 0x43): the knock away, the bounce, the
//! landing and the slide.

use super::{
    CRASH_SOUND, CRASH_VOICE, ControllerSetup, DEATH_SPEED_SLOT, DIE_ANIMATION, WasherBounds,
    enter_washer_session, leave_washer_session, phase, row, start_controller,
    update_washer_session,
};
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};
use crate::actors::transformations::detonator::states::death_interrupt_hook;
use bt_core::math::scalar::max_f32;
use bt_render::animation::controller::PlaybackType;

/// The volume of the crash's two sounds.
const CRASH_VOLUME: i32 = 0x4650;
/// The death's speed at the start, and its decay per frame in the slide.
const START_SPEED: f32 = 250.0;
const SLIDE_DECAY: f32 = 10.0;

/// T2 \[G1\]. The death's phases (+0x15C).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WasherDiePhase {
    /// 0: before the first phase is set.
    Done = 0,
    /// 1: knocked away, rolling.
    Knocked = 1,
    /// 2: bounced off the floor once.
    Bounced = 2,
    /// 3: landed.
    Landed = 3,
    /// 4: sliding out.
    Sliding = 4,
}

impl WasherDiePhase {
    /// The phase of a word of the state (`None` beyond the five).
    pub fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Done),
            1 => Some(Self::Knocked),
            2 => Some(Self::Bounced),
            3 => Some(Self::Landed),
            4 => Some(Self::Sliding),
            _ => None,
        }
    }
}

/// The two sounds of a crash.
fn crash_sounds<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    world.play_effect_with_volume(player, CRASH_SOUND, 0.8, CRASH_VOLUME);
    world.play_voice_with_volume(player, CRASH_VOICE, 1.8, CRASH_VOLUME);
}

/// Starts a phase of the death (`func_8080042C_bswasher`); the word is stored last.
#[doc(alias = "func_8080042C_bswasher")]
pub fn set_die_phase<W: WasherBounds>(world: &mut W, player: PlayerSlot, phase: WasherDiePhase) {
    match phase {
        WasherDiePhase::Knocked => {
            start_controller(
                world,
                player,
                ControllerSetup {
                    animation: DIE_ANIMATION,
                    smooth: false,
                    subrange: Some((0.0, 0.2541)),
                    duration_first: Some(2.5),
                    start: None,
                    duration_last: None,
                    playback: PlaybackType::Once,
                },
            );
            world.play_random_cry(player, 1.8);
        }
        WasherDiePhase::Bounced => {
            let block = world.player_mut(player);
            block.animation.set_end(0.5741);
            crash_sounds(world, player);
            world
                .player_mut(player)
                .physics
                .set_vertical_velocity(400.0);
        }
        WasherDiePhase::Landed => {
            world.player_mut(player).animation.set_end(1.0);
            crash_sounds(world, player);
        }
        WasherDiePhase::Sliding | WasherDiePhase::Done => {}
    }
    world.player_mut(player).scratch.words[0] = phase as u32;
}

/// The death's exit (`func_80800590_bswasher`).
#[doc(alias = "func_80800590_bswasher")]
pub fn die_exit<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_death(player);
    leave_washer_session(world, player);
}

/// The death's enter (`func_808005B8_bswasher`): the death with a knock away at the speed the
/// scratch held before (read before the store of 250), 420 up and gravity −1200; the phase word
/// 0, the speed 250 and the first phase.
#[doc(alias = "func_808005B8_bswasher")]
pub fn die_enter<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    enter_washer_session(world, player);
    let stale = world.player(player).scratch.floats[DEATH_SPEED_SLOT];
    world.start_death(player, stale, 420.0, -1200.0);
    let scratch = &mut world.player_mut(player).scratch;
    scratch.words[0] = WasherDiePhase::Done as u32;
    scratch.floats[DEATH_SPEED_SLOT] = START_SPEED;
    set_die_phase(world, player, WasherDiePhase::Knocked);
}

/// The death's update (`func_80800608_bswasher`): the target speed is the death's; the phases
/// follow the landings (the first throws the machine up again) and the last slows it by 10.
#[doc(alias = "func_80800608_bswasher")]
pub fn die_update<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    world.update_death(player);
    let speed = world.player(player).scratch.floats[DEATH_SPEED_SLOT];
    world.player_mut(player).physics.set_target_speed(speed);
    match WasherDiePhase::of(phase(&world.player(player).scratch)) {
        Some(WasherDiePhase::Knocked) => {
            if world.player(player).is_stable() {
                set_die_phase(world, player, WasherDiePhase::Bounced);
            }
        }
        Some(WasherDiePhase::Bounced) => {
            if world.player(player).is_stable() {
                set_die_phase(world, player, WasherDiePhase::Landed);
            }
        }
        Some(WasherDiePhase::Landed) => set_die_phase(world, player, WasherDiePhase::Sliding),
        Some(WasherDiePhase::Sliding) => {
            let scratch = &mut world.player_mut(player).scratch;
            if scratch.floats[DEATH_SPEED_SLOT] > 0.0 {
                scratch.floats[DEATH_SPEED_SLOT] =
                    max_f32(0.0, scratch.floats[DEATH_SPEED_SLOT] - SLIDE_DECAY);
            }
        }
        Some(WasherDiePhase::Done) | None => {}
    }
    update_washer_session(world, player);
    world.set_state(player, PlayerStateId::NONE);
}

/// The death's row of the state table (`bswasher_entrypoint_1`).
#[doc(alias = "bswasher_entrypoint_1")]
pub fn die_hook<W: WasherBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        die_exit,
        die_enter,
        die_update,
        death_interrupt_hook,
    )
}
