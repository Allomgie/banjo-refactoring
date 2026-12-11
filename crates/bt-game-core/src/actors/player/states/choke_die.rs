//! `actors::player::states::choke_die` (TU `bs/chokedie.c`, overlay `bschokedie`): the pair's
//! death by choking (state 0x120): a cough animation with sounds at nine marks of the
//! animation, then the death triggered once the state's timer runs out.
//!
//! Equivalence decisions:
//! - The death helpers of `ba/sudie.c` ([`announce_death`], [`trigger_death`],
//!   [`answer_death_interrupt`]) are called directly: the family of the deaths is one module
//!   ([`super::die`]).
//! - The state's own timer (step timer 0) is local to this state (`DEATH_DELAY`).
//! - The marks of the animation are tested in the original's order, the mark 0.4 twice (first
//!   to stop the face's sequence, later for the third cough), as the original does.
//! - The state table `D_808002B0_bschokedie` is a getter ([`choke_die_hook`]); its interrupt
//!   entry is the loader stub of `basudie_entrypoint_11`.

use super::die::{DieBounds, announce_death, answer_death_interrupt, trigger_death};
use super::kazooie::hook_of;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, StateHook, StateScript, StepTimerId,
    TurnMode, YawUpdateMode,
};

/// The state's own step timer: the time until the death is triggered.
const DEATH_DELAY: StepTimerId = StepTimerId(0);
/// The animation of the cough.
const COUGH_ANIMATION: i32 = 240;
/// The camera mode of the death.
const DEATH_CAMERA: i32 = 10;
/// The death camera's height.
const DEATH_CAMERA_HEIGHT: f32 = 30.0;

/// The mark that stops the face's sequence and the mark that closes the eyes.
const FACE_MARK: f32 = f32::from_bits(0x3ECC_CCCD);
const EYES_MARK: f32 = f32::from_bits(0x3F14_7AE1);
/// The coughs: (mark, sound, pitch, volume), played as voices.
const COUGHS: [(f32, i32, f32, i32); 4] = [
    (f32::from_bits(0x3D4C_CCCD), 1396, 1.0, 32767),
    (f32::from_bits(0x3E4C_CCCD), 1397, 1.0, 32767),
    (f32::from_bits(0x3ECC_CCCD), 1398, 1.0, 32767),
    (f32::from_bits(0x3F28_F5C3), 1399, 1.0, 32767),
];
/// The thuds: (mark, sound, pitch, volume), played as effects.
const THUDS: [(f32, i32, f32, i32); 3] = [
    (
        f32::from_bits(0x3F19_930C),
        1047,
        f32::from_bits(0x3F99_999A),
        16000,
    ),
    (
        f32::from_bits(0x3F4A_0275),
        1047,
        f32::from_bits(0x3F66_6666),
        20000,
    ),
    (
        f32::from_bits(0x3F6D_D97F),
        1047,
        f32::from_bits(0x3FB3_3333),
        9000,
    ),
];

/// Choke-die's enter (`bschokedie_entrypoint_0`): the cough animation, the modes, the velocity
/// cleared and the stop, the death camera and music, the timer, the collision off, the face's
/// sequence, the announcement of the death.
#[doc(alias = "bschokedie_entrypoint_0")]
pub fn choke_die_enter<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world.player_mut(player).animation.play_once_smooth(
        &settings,
        COUGH_ANIMATION,
        f32::from_bits(0x4086_6666),
    );
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode(3),
    );
    let this = world.player_mut(player);
    this.physics.set_velocity(None);
    this.physics.set_target_speed(0.0);
    world.set_state_camera(player, DEATH_CAMERA);
    world.set_death_camera_height(player, DEATH_CAMERA_HEIGHT);
    world.play_death_music(player);
    world
        .player_mut(player)
        .step_timers
        .set(DEATH_DELAY, f32::from_bits(0x4073_3333));
    world.disable_marker_collision(player);
    world.start_face_sequence(player);
    announce_death(world, player);
}

/// Choke-die's update (`bschokedie_entrypoint_1`): the nine marks of the animation in order
/// (the face's sequence stops, the eyes close, four coughs, three thuds), then the timer; the
/// death is triggered when it runs out.
#[doc(alias = "bschokedie_entrypoint_1")]
pub fn choke_die_update<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).animation.is_at(FACE_MARK) {
        world.stop_face_sequence(player);
    }
    if world.player(player).animation.is_at(EYES_MARK) {
        world.close_eyes(player);
    }
    for (mark, sound, pitch, volume) in COUGHS {
        if world.player(player).animation.is_at(mark) {
            world.play_voice_with_volume(player, sound, pitch, volume);
        }
    }
    for (mark, sound, pitch, volume) in THUDS {
        if world.player(player).animation.is_at(mark) {
            world.play_effect_with_volume(player, sound, pitch, volume);
        }
    }
    let delta = world.frame_delta();
    if world
        .player_mut(player)
        .step_timers
        .count_down(DEATH_DELAY, delta)
    {
        trigger_death(world, player);
    }
}

/// Choke-die's exit (`bschokedie_entrypoint_2`): the eyes open, the pitch and the roll to 0,
/// the forced camera released.
#[doc(alias = "bschokedie_entrypoint_2")]
pub fn choke_die_exit<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    world.open_eyes(player);
    let this = world.player_mut(player);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
    world.clear_forced_camera(player);
}

/// Choke-die's state table (`D_808002B0_bschokedie`, `bschokedie_entrypoint_3`).
#[doc(alias = "bschokedie_entrypoint_3")]
#[must_use]
pub fn choke_die_hook<W: DieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        choke_die_exit::<W>,
        choke_die_enter::<W>,
        choke_die_update::<W>,
        answer_death_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests {
    use super::super::die::probe::clear_answers;
    use super::*;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};

    #[test]
    fn the_marks_sound_in_order_and_the_timer_triggers_the_death() {
        clear_answers();
        let mut probe = AttackProbe::new();
        probe.me().step_timers.set(DEATH_DELAY, 0.5);
        probe.set_float("frame_delta", 1.0);
        choke_die_update(&mut probe, SLOT);
        assert_eq!(probe.log, ["signal_death"]);
    }

    #[test]
    fn the_enter_ends_with_the_announcement() {
        clear_answers();
        let mut probe = AttackProbe::new();
        choke_die_enter(&mut probe, SLOT);
        assert_eq!(
            probe.me().step_timers.get(DEATH_DELAY),
            f32::from_bits(0x4073_3333)
        );
        assert_eq!(probe.log.last().map(String::as_str), Some("end_dialog"));
        assert_eq!(probe.log[probe.log.len() - 5], "start_face_sequence");
    }

    #[test]
    fn the_exit_releases_the_camera() {
        clear_answers();
        let mut probe = AttackProbe::new();
        choke_die_exit(&mut probe, SLOT);
        assert_eq!(probe.log, ["open_eyes", "clear_forced_camera"]);
    }

    #[test]
    fn the_hook_hands_out_its_four_functions() {
        type P = AttackProbe;
        let is = |got: StateHook<P>, expected: StateHook<P>| std::ptr::fn_addr_eq(got, expected);
        assert!(is(
            choke_die_hook::<P>(StateScript::Exit),
            choke_die_exit::<P>
        ));
        assert!(is(
            choke_die_hook::<P>(StateScript::Enter),
            choke_die_enter::<P>
        ));
        assert!(is(
            choke_die_hook::<P>(StateScript::Update),
            choke_die_update::<P>
        ));
        assert!(is(
            choke_die_hook::<P>(StateScript::Interrupt),
            answer_death_interrupt::<P>
        ));
    }
}
