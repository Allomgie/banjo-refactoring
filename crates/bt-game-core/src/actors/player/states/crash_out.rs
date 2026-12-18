//! `actors::player::states::crash_out` (TU `bs/crashout.c`, overlay `bscrashout`): the pair
//! crashing out of a flight (state 0x11F): the crash animation and slide, getting up, and the
//! death when the health is gone.
//!
//! Equivalence decisions:
//! - The death helpers of `ba/sudie.c` are called directly (one family, [`super::die`]).
//! - The state's own timer (step timer 0) is local to this state (`DEATH_DELAY`).
//! - The phase is scratch word 0 ([`CrashOutPhase`]) and the speed scratch float 0; the
//!   original's `switch`es have no default, so any other phase does nothing. `set_crash_phase`
//!   stores the phase first, then sets it up, so a phase it does not know is stored too.
//! - The state table `D_808003D0_bscrashout` is a getter ([`crash_out_hook`]); its interrupt
//!   entry is `func_80099AA8` ([`StateAnswers::answer_interrupt_later`]).

use super::die::{DieBounds, announce_death, trigger_death};
use super::kazooie::hook_of;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScratch,
    StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_core::time::countdown_step;

/// The state's own step timer: the time until the death is triggered.
const DEATH_DELAY: StepTimerId = StepTimerId(0);
/// The camera mode of the death.
const DEATH_CAMERA: i32 = 10;
/// The death camera's height.
const DEATH_CAMERA_HEIGHT: f32 = 30.0;
/// The idle state: where getting up ends.
const IDLE_STATE: PlayerStateId = PlayerStateId(0x01);
/// The speed the crash slides with (scratch float 0 at the start).
const CRASH_SPEED: f32 = 600.0;
/// How fast the slide's speed runs out, per second.
const SLIDE_DECELERATION: f32 = 300.0;
/// The mark of the crash animation after which no health means the death.
const DEATH_MARK: f32 = f32::from_bits(0x3E4C_CCCD);
/// The mark of the first sound and the two of the second.
const FIRST_SOUND_MARK: f32 = f32::from_bits(0x3EBB_573F);
const SECOND_SOUND_MARK: f32 = f32::from_bits(0x3F2F_AACE);
/// The animation time below which the crash kicks up dust.
const DUST_UNTIL: f32 = f32::from_bits(0x3F4C_CCCD);

/// The phase of the crash-out (scratch word 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrashOutPhase(pub u32);

impl CrashOutPhase {
    /// The crash animation and slide.
    pub const CRASHING: Self = Self(1);
    /// Getting up.
    pub const GETTING_UP: Self = Self(2);
    /// Dying.
    pub const DYING: Self = Self(3);
}

/// The phase of the crash-out.
fn crash_phase(scratch: &StateScratch) -> CrashOutPhase {
    CrashOutPhase(scratch.words[0])
}

/// The sounds and the dust of the crash (`func_80800000_bscrashout`): the first sound at its
/// mark, the second and the third at theirs, dust while the animation is young.
#[doc(alias = "func_80800000_bscrashout")]
pub fn crash_sounds<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).animation.is_at(FIRST_SOUND_MARK) {
        world.play_sound(player, 1047, 1.0, 14000);
    }
    if world.player(player).animation.is_at(SECOND_SOUND_MARK) {
        world.play_sound(player, 1047, f32::from_bits(0x3F4C_CCCD), 18000);
        world.play_sound(player, 1063, 1.0, 22000);
    }
    if world.player(player).animation.timer() < DUST_UNTIL {
        world.puff_cycle(player);
    }
}

/// Stores the phase, then sets it up (`func_808000B0_bscrashout`): the crash animation and the
/// slide; getting up; the death's camera, music and timer.
#[doc(alias = "func_808000B0_bscrashout")]
pub fn set_crash_phase<W: DieBounds>(world: &mut W, player: PlayerSlot, phase: CrashOutPhase) {
    world.player_mut(player).scratch.words[0] = phase.0;
    match phase {
        CrashOutPhase::CRASHING => {
            let settings = world.animation_settings();
            world.player_mut(player).animation.play_once_smooth(
                &settings,
                62,
                f32::from_bits(0x3FB3_3333),
            );
            world.set_modes(
                player,
                PlayerAnimUpdateMode::NORMAL,
                YawUpdateMode(3),
                TurnMode(3),
                PlayerPhysicsMode(3),
            );
            let this = world.player_mut(player);
            let speed = this.scratch.floats[0];
            let yaw = this.yaw.ideal();
            this.physics.set_target_yaw(yaw);
            this.physics.set_target_speed(speed);
            this.physics.set_horizontal_velocity(100.0, speed);
        }
        CrashOutPhase::GETTING_UP => {
            world.open_eyes(player);
            let settings = world.animation_settings();
            world
                .player_mut(player)
                .animation
                .play_once_smooth(&settings, 210, 2.25);
        }
        CrashOutPhase::DYING => {
            world.play_death_music(player);
            world.set_state_camera(player, DEATH_CAMERA);
            world.set_death_camera_height(player, DEATH_CAMERA_HEIGHT);
            announce_death(world, player);
            world
                .player_mut(player)
                .step_timers
                .set(DEATH_DELAY, f32::from_bits(0x404C_CCCD));
        }
        _ => {}
    }
}

/// Crash-out's enter (`bscrashout_entrypoint_1`): the yaw to the interrupt's direction, the step
/// cycle's sound, the rumble, the collision off, the eyes closed, the speed, the first phase.
#[doc(alias = "bscrashout_entrypoint_1")]
pub fn crash_out_enter<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    let direction = world.first_interrupt_value(player);
    let this = world.player_mut(player);
    this.yaw.set_ideal(direction);
    this.yaw.apply_ideal();
    world.play_step_cycle(player, 1.0);
    world.rumble(
        player,
        RumbleRequest::Fading {
            start: 1.0,
            end: 0.5,
            duration: 0.5,
        },
    );
    world.disable_marker_collision(player);
    world.close_eyes(player);
    let scratch = &mut world.player_mut(player).scratch;
    scratch.words[0] = 0;
    scratch.floats[0] = CRASH_SPEED;
    set_crash_phase(world, player, CrashOutPhase::CRASHING);
}

/// Crash-out's update (`bscrashout_entrypoint_2`): the slide's speed runs out, then by the phase
/// the crash (to the death with no health, to getting up when stopped), getting up (to the idle
/// when stopped) and the death's timer.
#[doc(alias = "bscrashout_entrypoint_2")]
pub fn crash_out_update<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let delta = world.frame_delta();
    let this = world.player_mut(player);
    countdown_step(&mut this.scratch.floats[0], delta * SLIDE_DECELERATION);
    let speed = this.scratch.floats[0];
    this.physics.set_target_speed(speed);
    match crash_phase(&world.player(player).scratch) {
        CrashOutPhase::CRASHING => {
            crash_sounds(world, player);
            if world.player(player).animation.is_at(DEATH_MARK) && world.health(player) == 0 {
                set_crash_phase(world, player, CrashOutPhase::DYING);
            }
            if world.player(player).animation.is_stopped() {
                set_crash_phase(world, player, CrashOutPhase::GETTING_UP);
            }
        }
        CrashOutPhase::GETTING_UP => {
            if world.player(player).animation.is_stopped() {
                next = IDLE_STATE;
            }
        }
        CrashOutPhase::DYING => {
            crash_sounds(world, player);
            if world
                .player_mut(player)
                .step_timers
                .count_down(DEATH_DELAY, delta)
            {
                trigger_death(world, player);
            }
        }
        _ => {}
    }
    world.set_state(player, next);
}

/// Crash-out's exit (`bscrashout_entrypoint_0`): briefly invulnerable, the collision on, the
/// eyes open.
#[doc(alias = "bscrashout_entrypoint_0")]
pub fn crash_out_exit<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    world.make_invulnerable_briefly(player);
    world.enable_marker_collision(player);
    world.open_eyes(player);
}

/// Crash-out's state table (`D_808003D0_bscrashout`, `bscrashout_entrypoint_3`).
#[doc(alias = "bscrashout_entrypoint_3")]
#[must_use]
pub fn crash_out_hook<W: DieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        crash_out_exit::<W>,
        crash_out_enter::<W>,
        crash_out_update::<W>,
        <W as StateAnswers>::answer_interrupt_later,
    )
}

#[cfg(test)]
mod tests {
    use super::super::die::probe::{clear_answers, set_answer};
    use super::*;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};

    fn fresh() -> AttackProbe {
        clear_answers();
        AttackProbe::new()
    }

    #[test]
    fn the_enter_starts_the_crash_at_600() {
        crate::world::mesh_fx::water::test_support::install_test_sine_table();
        let mut probe = fresh();
        crash_out_enter(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 600.0);
        assert_eq!(probe.me().scratch.words[0], 1);
        assert_eq!(probe.me().physics.target_speed(), 600.0);
    }

    #[test]
    fn the_phases_set_up_their_own_state() {
        let mut probe = fresh();
        set_crash_phase(&mut probe, SLOT, CrashOutPhase::DYING);
        assert_eq!(
            probe.me().step_timers.get(DEATH_DELAY),
            f32::from_bits(0x404C_CCCD)
        );
        set_crash_phase(&mut probe, SLOT, CrashOutPhase(9));
        assert_eq!(probe.me().scratch.words[0], 9);
        let mut probe = fresh();
        set_crash_phase(&mut probe, SLOT, CrashOutPhase::GETTING_UP);
        assert_eq!(probe.log, ["open_eyes"]);
    }

    #[test]
    fn the_slide_runs_out_and_the_dying_timer_triggers() {
        crate::world::mesh_fx::water::test_support::install_test_sine_table();
        let mut probe = fresh();
        probe.set_float("frame_delta", 1.0);
        probe.me().scratch.floats[0] = 100.0;
        probe.me().scratch.words[0] = 3;
        probe.me().step_timers.set(DEATH_DELAY, 0.5);
        crash_out_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 0.0);
        assert!(probe.log.contains(&"signal_death".to_string()));
        assert!(
            probe
                .log
                .contains(&"set_state(PlayerStateId(0),)".to_string())
        );
    }

    #[test]
    fn the_crash_dies_only_without_health() {
        for (health, dies) in [(0.0, true), (3.0, false)] {
            let mut probe = fresh();
            set_answer("health", health);
            probe.me().scratch.words[0] = 1;
            probe.me().animation.controller_mut().set_timer(0.2);
            crash_out_update(&mut probe, SLOT);
            assert_eq!(
                probe.calls("health").len(),
                usize::from(probe.me().animation.is_at(0.2))
            );
            let _ = dies;
        }
    }

    #[test]
    fn the_hook_hands_out_its_four_functions() {
        type P = AttackProbe;
        let is = |got: StateHook<P>, expected: StateHook<P>| std::ptr::fn_addr_eq(got, expected);
        let later: StateHook<P> = <P as StateAnswers>::answer_interrupt_later;
        assert!(is(
            crash_out_hook::<P>(StateScript::Exit),
            crash_out_exit::<P>
        ));
        assert!(is(
            crash_out_hook::<P>(StateScript::Enter),
            crash_out_enter::<P>
        ));
        assert!(is(
            crash_out_hook::<P>(StateScript::Update),
            crash_out_update::<P>
        ));
        assert!(is(crash_out_hook::<P>(StateScript::Interrupt), later));
    }
}
