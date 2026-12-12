//! `actors::player::states::drone::slide` (TU `bs/drone/slide.c`): the drone's mode "slide" (the
//! plan `plans/4d/s1/drone_walks.md`, C11 to C13).
//!
//! The player is forced down a slippery slope, facing up or down it, steering within 60 degrees
//! of the slope's yaw; the mode ends on ground that does not slip or in water, and A jumps off
//! after a lock of one second.
//!
//! Equivalence decisions:
//! - The scratch byte 0 (+0x190, the facing) is a view of
//!   [`DroneScratch`](crate::actors::player::states::drone::DroneScratch): [`SlideFacing`] (a byte
//!   that is neither 1 nor 2 is "unset": the update tests the byte against 1 only).
//! - The step timer 10 is the lock of the jump ([`SLIDE_JUMP_LOCK`]); its decrement reads the
//!   frame's time only while the timer runs, as the original's `_batimer_decrement` does.
//! - `func_8009BFE4` and the timer's start take their floats as the integers of their bits in the
//!   original (800.0, 8.0, 1.0); the port passes the floats.
//! - `func_80800110_bsdroneslide` is an `int` function without `return` whose result is the
//!   callee's (the floor's slope was found): [`slope_under`] returns the callee's `Option`; the
//!   callers that read the outputs without testing take zeros (`None` stores 0.0 in both).
//! - `bsdroneslide_entrypoint_2` is an `s32` function without `return`: the result is not used.
//! - Everything the mode asks of other owners' code is a method of
//!   [`DroneWalkServices`](crate::actors::player::states::drone::DroneWalkServices); the player's
//!   own blocks (the scratch, the step timers) are used directly.

use super::DroneWalkBounds;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StepTimerId, TurnMode,
    YawUpdateMode,
};
use bt_core::math::angle::{YawAndTilt, signed_angle_difference, yaw_and_tilt_of_vector};
use bt_core::math::scalar::{clamp_symmetric, remap_clamped};
use bt_core::math::trig::normalize_degrees;
use bt_input::mapping::ControllerButton;

/// The step timer that locks the jump (timer 10).
pub const SLIDE_JUMP_LOCK: StepTimerId = StepTimerId(10);
/// How long the jump is locked after the slide starts.
const JUMP_LOCK_TIME: f32 = 1.0;

/// The byte of the facing in the scratch.
const FACING_BYTE: usize = 0;

/// The limit and the rate of the pitch's follow.
const PITCH_LIMIT: f32 = 800.0;
const PITCH_RATE: f32 = 8.0;

/// The most the stick turns the slide from the slope's yaw.
const MAX_STEER: f32 = 60.0;
/// The camera mode that follows the slide.
const SLIDE_CAMERA: u8 = 8;
/// The speed of a slide on ground the slope's yaw cannot be found for.
const FLAT_SPEED: f32 = 500.0;
/// The speeds by the slope's tilt: the tilt's bounds and the speeds at them.
const MIN_TILT: f32 = 20.0;
const MAX_TILT: f32 = 60.0;
const MIN_SPEED: f32 = 550.0;
const MAX_SPEED: f32 = 700.0;
/// The yaws (degrees) between which the player faces down the slope.
const DOWNHILL_BELOW: f32 = 90.0;
const DOWNHILL_ABOVE: f32 = 270.0;
/// Half a turn.
const HALF_TURN: f32 = 180.0;

/// T3. Slide scratch byte 0 \[O2: literals 0, 1, 2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SlideFacing {
    /// Not started.
    Unset = 0,
    /// The player faces up the slope.
    Uphill = 1,
    /// The player faces down the slope (the floor normal's XZ direction is down).
    Downhill = 2,
}

/// The facing the scratch holds.
fn slide_facing<W: DroneWalkBounds>(world: &W, player: PlayerSlot) -> SlideFacing {
    match world.player(player).drone_scratch.byte(FACING_BYTE) {
        1 => SlideFacing::Uphill,
        2 => SlideFacing::Downhill,
        _ => SlideFacing::Unset,
    }
}

/// Starts the slide's animation and movement (`func_80800000_bsdroneslide`).
#[doc(alias = "func_80800000_bsdroneslide")]
pub fn start_slide_animation<W: DroneWalkBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    world.play_loop_smooth(player, animation, duration);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(3),
    );
    world.set_pitch_rate(player, PITCH_LIMIT, PITCH_RATE);
    world.set_target_speed(player, 0.0);
    world.play_slide_loop(player);
    world
        .player_mut(player)
        .step_timers
        .set(SLIDE_JUMP_LOCK, JUMP_LOCK_TIME);
}

/// Starts the slide facing a way: the animation of the facing, then the facing is stored
/// (`func_80800080_bsdroneslide`).
#[doc(alias = "func_80800080_bsdroneslide")]
pub fn start_slide<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot, facing: SlideFacing) {
    match facing {
        SlideFacing::Uphill => {
            let slide = world.slide_animation(player, false);
            start_slide_animation(world, player, i32::from(slide.animation), slide.duration);
        }
        SlideFacing::Downhill => {
            let slide = world.slide_animation(player, true);
            start_slide_animation(world, player, i32::from(slide.animation), slide.duration);
        }
        SlideFacing::Unset => {}
    }
    world
        .player_mut(player)
        .drone_scratch
        .set_byte(FACING_BYTE, facing as u8);
}

/// The yaw and the tilt of the slope under the player, from the floor's normal (none on level
/// ground) (`func_80800110_bsdroneslide`).
#[doc(alias = "func_80800110_bsdroneslide")]
pub fn slope_under<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) -> Option<YawAndTilt> {
    let normal = world.floor_normal(player);
    yaw_and_tilt_of_vector(&normal)
}

/// The enter hook: if the player slips it faces down the slope when its yaw is within a quarter
/// turn of the slope's, and aims at the slope's yaw (`bsdroneslide_entrypoint_0`).
#[doc(alias = "bsdroneslide_entrypoint_0")]
pub fn drone_slide_enter<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    world
        .player_mut(player)
        .drone_scratch
        .set_byte(FACING_BYTE, SlideFacing::Unset as u8);
    let mut facing = SlideFacing::Uphill;
    if world.slip_requested(player) {
        let slope = slope_under(world, player).unwrap_or(YawAndTilt {
            yaw: 0.0,
            tilt: 0.0,
        });
        let turn = normalize_degrees(world.player_yaw(player) - slope.yaw);
        if !(DOWNHILL_BELOW..=DOWNHILL_ABOVE).contains(&turn) {
            facing = SlideFacing::Downhill;
        }
        world.set_target_yaw(player, slope.yaw);
    }
    start_slide(world, player, facing);
}

/// Steers the slide: the stick turns the slope's yaw by at most 60 degrees, and the yaw the
/// movement aims at follows it by the frame's time; the camera follows
/// (`func_808001F4_bsdroneslide`).
#[doc(alias = "func_808001F4_bsdroneslide")]
pub fn steer_slide<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot, slope_yaw: f32) {
    let mut slope_yaw = slope_yaw;
    if world.stick_distance(player) != 0.0 {
        let stick = world.stick_angle_in_view(player);
        slope_yaw += clamp_symmetric(signed_angle_difference(stick, slope_yaw), MAX_STEER);
    }
    let mut target_yaw = world.target_yaw(player);
    let mut steer = signed_angle_difference(slope_yaw, target_yaw);
    steer *= world.frame_delta();
    target_yaw += steer;
    world.set_target_yaw(player, target_yaw);
    world.force_camera(player, SLIDE_CAMERA);
}

/// Counts the lock of the jump down by the frame's time (the time is read only while the lock
/// runs).
fn count_down_jump_lock<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let delta = if world.player(player).step_timers.is_running(SLIDE_JUMP_LOCK) {
        world.frame_delta()
    } else {
        0.0
    };
    world
        .player_mut(player)
        .step_timers
        .count_down(SLIDE_JUMP_LOCK, delta);
}

/// The update hook: the slide follows the slope; on ground that does not slip, or in water, the
/// player falls; with the lock over, A jumps off (`bsdroneslide_entrypoint_1`).
#[doc(alias = "bsdroneslide_entrypoint_1")]
pub fn drone_slide_update<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let mut next_state = PlayerStateId::NONE;
    world.play_slide_loop(player);
    count_down_jump_lock(world, player);
    if world.slip_requested(player) {
        if let Some(slope) = slope_under(world, player) {
            if slide_facing(world, player) == SlideFacing::Uphill {
                world.set_ideal_yaw(player, slope.yaw + HALF_TURN);
                world.set_ideal_pitch(player, -slope.tilt);
            } else {
                world.set_ideal_yaw(player, slope.yaw);
                world.set_ideal_pitch(player, slope.tilt);
            }
            let speed = remap_clamped(slope.tilt, MIN_TILT, MAX_TILT, MIN_SPEED, MAX_SPEED);
            world.set_target_speed(player, speed);
            steer_slide(world, player, slope.yaw);
        } else {
            world.set_target_speed(player, FLAT_SPEED);
        }
        world.skid_puff(player);
    } else {
        next_state = world.falling_state(player);
    }
    if world.in_water(player) {
        next_state = world.falling_state(player);
    }
    if world.player(player).step_timers.is_zero(SLIDE_JUMP_LOCK)
        && world.button_pressed(player, ControllerButton::A)
    {
        next_state = world.jumping_state(player);
    }
    world.set_state(player, next_state);
}

/// The exit hook: the pitch is level and the camera is given back (`bsdroneslide_entrypoint_2`).
#[doc(alias = "bsdroneslide_entrypoint_2")]
pub fn drone_slide_exit<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    world.set_ideal_pitch(player, 0.0);
    world.clear_forced_camera(player);
}

#[cfg(test)]
mod tests {
    use super::super::walk_probe::{SLOT, WalkProbe};
    use super::*;
    use crate::actors::player::PlayersState;

    fn facing_of(probe: &WalkProbe) -> u8 {
        probe.player(SLOT).drone_scratch.byte(FACING_BYTE)
    }

    #[test]
    fn the_animation_starts_the_slide() {
        let mut probe = WalkProbe::new();
        probe.me().step_timers.set(SLIDE_JUMP_LOCK, 0.0);
        start_slide_animation(&mut probe, SLOT, 9, 2.0);
        assert_eq!(
            probe.log,
            [
                "play_loop_smooth(9, 2.0)",
                "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(3))",
                "set_pitch_rate(800.0, 8.0)",
                "set_target_speed(0.0,)",
                "play_slide_loop",
            ]
        );
        assert_eq!(probe.player(SLOT).step_timers.get(SLIDE_JUMP_LOCK), 1.0);
    }

    #[test]
    fn the_facing_chooses_the_animation_and_is_stored() {
        for (facing, downhill) in [(SlideFacing::Uphill, false), (SlideFacing::Downhill, true)] {
            let mut probe = WalkProbe::new();
            probe.set("animation", 12);
            probe.set_float("duration", 0.5);
            start_slide(&mut probe, SLOT, facing);
            assert_eq!(probe.log[0], format!("slide_animation({downhill},)"));
            assert_eq!(probe.log[1], "play_loop_smooth(12, 0.5)");
            assert_eq!(facing_of(&probe), facing as u8);
        }
        let mut probe = WalkProbe::new();
        start_slide(&mut probe, SLOT, SlideFacing::Unset);
        assert!(probe.log.is_empty());
        assert_eq!(facing_of(&probe), 0);
    }

    #[test]
    fn the_enter_without_a_slip_faces_uphill() {
        let mut probe = WalkProbe::new();
        probe.me().drone_scratch.set_byte(FACING_BYTE, 2);
        drone_slide_enter(&mut probe, SLOT);
        assert_eq!(facing_of(&probe), 1);
        assert_eq!(probe.log[0], "slip_requested");
        assert_eq!(probe.log[1], "slide_animation(false,)");
        assert!(probe.calls("set_target_yaw").is_empty());
    }

    #[test]
    fn a_slip_over_level_ground_aims_at_yaw_zero() {
        let mut probe = WalkProbe::new();
        probe.set("slip_requested", 1);
        probe.set_float("player_yaw", 10.0);
        drone_slide_enter(&mut probe, SLOT);
        assert_eq!(probe.calls("set_target_yaw"), ["set_target_yaw(0.0,)"]);
        assert_eq!(facing_of(&probe), 2);
    }

    #[test]
    fn the_steering_follows_the_stick_by_at_most_sixty_degrees() {
        let mut probe = WalkProbe::new();
        probe.set_float("target_yaw", 100.0);
        steer_slide(&mut probe, SLOT, 100.0);
        assert!(
            probe.calls("stick_angle_in_view").is_empty(),
            "a centred stick is not asked"
        );
        assert_eq!(probe.calls("set_target_yaw"), ["set_target_yaw(100.0,)"]);
        assert_eq!(probe.calls("force_camera"), ["force_camera(8,)"]);

        for (stick, aims) in [(130.0, 130.0), (170.0, 160.0), (30.0, 40.0)] {
            let mut probe = WalkProbe::new();
            probe.set_float("stick_distance", 1.0);
            probe.set_float("stick_angle_in_view", stick);
            probe.set_float("target_yaw", 100.0);
            probe.set_float("frame_delta", 1.0);
            steer_slide(&mut probe, SLOT, 100.0);
            assert_eq!(
                probe.calls("set_target_yaw"),
                [format!("set_target_yaw({aims:?},)")],
                "stick {stick}"
            );
        }
    }

    #[test]
    fn the_steering_moves_the_target_yaw_by_the_frames_share() {
        let mut probe = WalkProbe::new();
        probe.set_float("target_yaw", 10.0);
        probe.set_float("frame_delta", 0.5);
        steer_slide(&mut probe, SLOT, 30.0);
        assert_eq!(probe.calls("set_target_yaw"), ["set_target_yaw(20.0,)"]);
    }

    fn update_with(probe: &mut WalkProbe) {
        probe.set_float("frame_delta", 0.25);
        probe.me().step_timers.set(SLIDE_JUMP_LOCK, 0.5);
        drone_slide_update(probe, SLOT);
    }

    fn last_state(probe: &WalkProbe) -> String {
        probe.log.last().unwrap().clone()
    }

    #[test]
    fn the_speed_grows_with_the_tilt_and_a_flat_slip_goes_at_a_fixed_speed() {
        let mut probe = WalkProbe::new();
        probe.set("slip_requested", 1);
        update_with(&mut probe);
        assert_eq!(
            probe.calls("set_target_speed"),
            ["set_target_speed(500.0,)"]
        );
        assert!(probe.calls("set_ideal_yaw").is_empty());
        assert_eq!(probe.calls("skid_puff").len(), 1);
    }

    #[test]
    fn without_a_slip_the_player_falls_and_in_water_too() {
        let mut probe = WalkProbe::new();
        probe.set("falling_state", 31);
        update_with(&mut probe);
        assert_eq!(last_state(&probe), "set_state(PlayerStateId(31),)");
        assert!(probe.calls("skid_puff").is_empty());

        let mut probe = WalkProbe::new();
        probe.set("slip_requested", 1);
        probe.set("in_water", 1);
        probe.set("falling_state", 31);
        update_with(&mut probe);
        assert_eq!(last_state(&probe), "set_state(PlayerStateId(31),)");
    }

    #[test]
    fn with_the_lock_over_the_button_jumps_off() {
        let mut probe = WalkProbe::new();
        probe.set("slip_requested", 1);
        probe.set("button_pressed", 1);
        probe.set("jumping_state", 44);
        probe.set_float("frame_delta", 0.25);
        probe.me().step_timers.set(SLIDE_JUMP_LOCK, 0.2);
        drone_slide_update(&mut probe, SLOT);
        assert_eq!(last_state(&probe), "set_state(PlayerStateId(44),)");

        let mut probe = WalkProbe::new();
        probe.set("slip_requested", 1);
        probe.set("button_pressed", 1);
        probe.set("jumping_state", 44);
        probe.set_float("frame_delta", 0.25);
        probe.me().step_timers.set(SLIDE_JUMP_LOCK, 0.5);
        drone_slide_update(&mut probe, SLOT);
        assert_eq!(last_state(&probe), "set_state(PlayerStateId(0),)");
        assert_eq!(probe.player(SLOT).step_timers.get(SLIDE_JUMP_LOCK), 0.25);
    }

    #[test]
    fn without_the_button_the_player_stays() {
        let mut probe = WalkProbe::new();
        probe.set("slip_requested", 1);
        probe.set("jumping_state", 44);
        drone_slide_update(&mut probe, SLOT);
        assert_eq!(last_state(&probe), "set_state(PlayerStateId(0),)");
        assert!(
            probe.calls("frame_delta").is_empty(),
            "a lock that is zero is not counted down"
        );
        assert_eq!(probe.calls("button_pressed"), ["button_pressed(A,)"]);
    }

    #[test]
    fn the_jump_button_is_asked_only_when_the_lock_is_over() {
        let mut probe = WalkProbe::new();
        probe.set("slip_requested", 1);
        probe.me().step_timers.set(SLIDE_JUMP_LOCK, 1.0);
        drone_slide_update(&mut probe, SLOT);
        assert!(probe.calls("button_pressed").is_empty());
    }

    #[test]
    fn the_exit_levels_the_pitch_and_gives_the_camera_back() {
        let mut probe = WalkProbe::new();
        drone_slide_exit(&mut probe, SLOT);
        assert_eq!(probe.log, ["set_ideal_pitch(0.0,)", "clear_forced_camera"]);
    }
}
