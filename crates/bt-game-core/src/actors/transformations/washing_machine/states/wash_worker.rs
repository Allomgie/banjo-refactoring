//! The washing machine washes a dirty factory worker (`bs/washer.c`, state 0x37): the phases
//! drive the worker's three entry points of wave 5 ([`SkivvyWorld`]) along the animation.

use super::{
    SHOT_SOUND, SHOT_VOICE, SkivvyWorld, WASH_ANIMATION, WASH_SPLASH, WASH_THUMP, WasherBounds,
    enter_washer_session, leave_washer_session, play_once_smooth, row, set_turning,
    set_wash_source, sounds, wash_source, washer_interrupt, worker,
};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    TurnMode, YawUpdateMode,
};
use crate::actors::transformations::washing_machine::component::shot_origin;
use bt_core::math::scalar::remap_clamped;

/// The volume of the wash's sounds.
const WASH_VOLUME: i32 = 20000;

/// T2 \[G1\]. The wash's phases (+0x15C).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WashPhase {
    /// 0: left.
    Done = 0,
    /// 1: the machine turns and starts the animation.
    Turn = 1,
    /// 2: the worker is pulled in.
    Pull = 2,
    /// 3: the wash, the worker spins.
    Wash = 3,
    /// 4: the worker is let go.
    Release = 4,
    /// 5: the animation plays out.
    Finish = 5,
}

impl WashPhase {
    /// The phase of a word of the state (`None` beyond the six).
    pub fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Done),
            1 => Some(Self::Turn),
            2 => Some(Self::Pull),
            3 => Some(Self::Wash),
            4 => Some(Self::Release),
            5 => Some(Self::Finish),
            _ => None,
        }
    }
}

/// Starts a phase of the wash (`func_808015EC_bswasher`, K&R): leaving the wash (3) finishes its
/// sound first; the word is stored before the phase's own start.
#[doc(alias = "func_808015EC_bswasher")]
pub fn set_wash_phase<W: WasherBounds>(world: &mut W, player: PlayerSlot, phase: WashPhase) {
    if world.player(player).scratch.words[0] == WashPhase::Wash as u32
        && let Some(source) = wash_source(&world.player(player).scratch)
    {
        world.finish_source(source);
        set_wash_source(&mut world.player_mut(player).scratch, None);
    }
    world.player_mut(player).scratch.words[0] = phase as u32;
    let helper = worker(&world.player(player).scratch);
    match phase {
        WashPhase::Done => {}
        WashPhase::Turn => {
            play_once_smooth(world, player, WASH_ANIMATION, 6.7);
            world.set_modes(
                player,
                PlayerAnimUpdateMode::NORMAL,
                YawUpdateMode(3),
                TurnMode(2),
                PlayerPhysicsMode(2),
            );
            set_turning(world, player);
            let yaw = &mut world.player_mut(player).yaw;
            let held = yaw.get();
            yaw.set_ideal(held);
            set_wash_source(&mut world.player_mut(player).scratch, None);
        }
        WashPhase::Pull => SkivvyWorld::set_wash_phase(world, helper, 1),
        WashPhase::Wash => SkivvyWorld::set_wash_phase(world, helper, 2),
        WashPhase::Release => {
            world.play_sound_random_pitch(player, SHOT_SOUND, 1.05, 1.15, WASH_VOLUME);
            world.play_sound_random_pitch(player, SHOT_VOICE, 0.85, 0.95, WASH_VOLUME);
            SkivvyWorld::set_wash_phase(world, helper, 3);
        }
        WashPhase::Finish => SkivvyWorld::set_wash_phase(world, helper, 4),
    }
}

/// The wash's exit (`func_80801744_bswasher`).
#[doc(alias = "func_80801744_bswasher")]
pub fn wash_worker_exit<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    set_wash_phase(world, player, WashPhase::Done);
    leave_washer_session(world, player);
}

/// The wash's enter (`func_80801770_bswasher`): the phase word 0, then the first phase.
#[doc(alias = "func_80801770_bswasher")]
pub fn wash_worker_enter<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    enter_washer_session(world, player);
    world.player_mut(player).scratch.words[0] = WashPhase::Done as u32;
    set_wash_phase(world, player, WashPhase::Turn);
}

/// The five sounds the animation's marks play, and their pitches.
const SOUND_MARKS: [(f32, i32, f32); 5] = [
    (0.0001, WASH_THUMP, 1.1),
    (0.1052, WASH_SPLASH, 1.1),
    (0.275, WASH_THUMP, 0.9),
    (0.8572, WASH_THUMP, 1.1),
    (0.93, WASH_THUMP, 0.85),
];

/// The wash's update (`func_808017A0_bswasher`): the sounds on their marks; the phases follow the
/// animation, pulling the worker in, spinning it and letting it go; at the end the idle. The
/// session's update does not run.
#[doc(alias = "func_808017A0_bswasher")]
pub fn wash_worker_update<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    for (mark, sound, pitch) in SOUND_MARKS {
        if world.player(player).animation.is_at(mark) {
            world.play_sound(player, sound, pitch, WASH_VOLUME);
        }
    }
    let helper = worker(&world.player(player).scratch);
    match WashPhase::of(world.player(player).scratch.words[0]) {
        Some(WashPhase::Turn) => {
            if world.player(player).animation.is_at(0.07) {
                set_wash_phase(world, player, WashPhase::Pull);
            }
        }
        Some(WashPhase::Pull) => {
            let origin = shot_origin(world, player);
            let timer = world.player(player).animation.timer();
            let amount = remap_clamped(timer, 0.07, 0.12, 0.0, 1.0);
            world.pull_worker(helper, &origin, amount);
            if world.player(player).animation.is_at(0.12) {
                set_wash_phase(world, player, WashPhase::Wash);
            }
        }
        Some(WashPhase::Wash) => {
            if world.player(player).animation.is_at(0.2949) {
                let source = world.start_source(player, None, sounds::WASH_SOUND);
                set_wash_source(
                    &mut world.player_mut(player).scratch,
                    (!source.is_none()).then_some(source),
                );
            }
            let timer = world.player(player).animation.timer();
            let spin = if timer < 0.77 {
                remap_clamped(timer, 0.2949, 0.77, 0.0, 1400.0)
            } else {
                remap_clamped(timer, 0.84, 0.77, 0.0, 1400.0)
            };
            world.spin_worker(helper, spin);
            if let Some(source) = wash_source(&world.player(player).scratch) {
                world.set_source_pitch(source, remap_clamped(spin, 0.0, 800.0, 0.8, 1.9));
            }
            if world.player(player).animation.is_at(0.89) {
                set_wash_phase(world, player, WashPhase::Release);
            }
        }
        Some(WashPhase::Release) => {
            let origin = shot_origin(world, player);
            let timer = world.player(player).animation.timer();
            let amount = remap_clamped(timer, 0.89, 0.94, 1.0, 0.0);
            world.pull_worker(helper, &origin, amount);
            if world.player(player).animation.is_at(0.94) {
                set_wash_phase(world, player, WashPhase::Finish);
            }
        }
        Some(WashPhase::Finish) => {
            if world.player(player).animation.is_stopped() {
                next = PlayerStateId::WASHER_IDLE;
            }
        }
        Some(WashPhase::Done) | None => {}
    }
    world.set_state(player, next);
}

/// The wash's row of the state table (`bswasher_entrypoint_10`).
#[doc(alias = "bswasher_entrypoint_10")]
pub fn wash_worker_hook<W: WasherBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        wash_worker_exit,
        wash_worker_enter,
        wash_worker_update,
        washer_interrupt,
    )
}
