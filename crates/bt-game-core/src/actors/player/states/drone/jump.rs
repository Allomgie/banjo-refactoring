//! `actors::player::states::drone::jump` (TU `bs/drone/jump.c`): the drone's mode "jump" (the plan
//! `plans/4d/s1/drone.md`, C8).
//!
//! A scripted jump to the drone's destination: the goto movement carries the player there in a
//! time that depends on the distance, and the step hook adds a sine arc to the height and moves
//! the jump's animation along the progress.
//!
//! Equivalence decisions:
//! - `bsdronejump_entrypoint_1` is the thin hook [`super::drone_release_position`] and
//!   `bsdronejump_entrypoint_3` is [`super::drone_answer_interrupt_later`] (aliases of them).
//! - The animation's start and end are words 0 and 1 of the player's scratch, as floats; the
//!   original's profile call writes both through two pointers into the scratch, here the profile
//!   is returned and both are stored in one go (O6).
//! - The step hook is [`drone_jump_arc`], handed to the goto movement as a function pointer; it
//!   reads the position the movement passes (`pos[1]` is the height).

use super::DroneModeBounds;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, TurnMode, YawUpdateMode,
};
use bt_core::math::angle::yaw_between_points;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::trig::sin_degrees;
use bt_core::math::vec3::{Vec3, distance};

/// The scratch words of the animation's start and end.
const ANIMATION_START_WORD: usize = 0;
const ANIMATION_END_WORD: usize = 1;

/// The time the jump takes for a distance: from 0.4 seconds at 100 to 4.5 seconds at 5000.
const NEAR: f32 = 100.0;
const FAR: f32 = 5000.0;
const SHORTEST_TIME: f32 = 0.4;
const LONGEST_TIME: f32 = 4.5;
/// The duration the jump's animation loops over.
const ANIMATION_DURATION: f32 = 1000.0;
/// The arc's half turn in degrees and its share of the distance left.
const ARC_ANGLE: f32 = 180.0;
const ARC_SHARE: f32 = 0.5;

/// The animation's start and end the profile gave.
fn animation_range<W: DroneModeBounds>(world: &W, player: PlayerSlot) -> (f32, f32) {
    let scratch = &world.player(player).drone_scratch;
    (
        f32::from_bits(scratch.word(ANIMATION_START_WORD)),
        f32::from_bits(scratch.word(ANIMATION_END_WORD)),
    )
}

/// Stores the animation's start and end.
fn set_animation_range<W: DroneModeBounds>(
    world: &mut W,
    player: PlayerSlot,
    start: f32,
    end: f32,
) {
    let scratch = &mut world.player_mut(player).drone_scratch;
    scratch.set_word(ANIMATION_START_WORD, start.to_bits());
    scratch.set_word(ANIMATION_END_WORD, end.to_bits());
}

/// The goto movement's step hook: the animation follows the progress and the height gets a sine
/// arc over the distance left (`bsdronejump_entrypoint_0`).
#[doc(alias = "bsdronejump_entrypoint_0")]
pub fn drone_jump_arc<W: DroneModeBounds>(
    world: &mut W,
    player: PlayerSlot,
    position: &mut Vec3,
    progress: f32,
) {
    let (start, end) = animation_range(world, player);
    let animation_position = remap_clamped(progress, 0.0, 1.0, start, end);
    world.set_animation_timer(player, animation_position);
    let height = world.goto_distance_left(player);
    position.y += sin_degrees(progress * ARC_ANGLE) * height * ARC_SHARE;
}

/// The enter hook: the jump's animation, the turn to the destination and the goto movement
/// (`bsdronejump_entrypoint_2`).
#[doc(alias = "bsdronejump_entrypoint_2")]
pub fn drone_jump_enter<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    let profile = world.jump_profile(player);
    set_animation_range(world, player, profile.values[0], profile.values[1]);
    let (start, _) = animation_range(world, player);
    world.play_loop_starting_at(
        player,
        i32::from(profile.animation),
        ANIMATION_DURATION,
        start,
    );
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    let position = world.player_position(player);
    let destination = world.player(player).drone.destination;
    let way = distance(&position, &destination);
    let yaw = yaw_between_points(&position, &destination);
    world.set_ideal_yaw(player, yaw);
    world.goto_reset(player);
    world.goto_set_duration(
        player,
        remap_clamped(way, NEAR, FAR, SHORTEST_TIME, LONGEST_TIME),
    );
    world.goto_set_destination(player, &destination);
    world.goto_set_hooks(player, None, Some(drone_jump_arc::<W>));
    world.goto_start(player);
    world.set_keep_position(player, 1);
}

/// The update hook: the player rests once the goto movement has arrived
/// (`bsdronejump_entrypoint_4`).
#[doc(alias = "bsdronejump_entrypoint_4")]
pub fn drone_jump_update<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next_state = PlayerStateId::NONE;
    if world.goto_arrived(player) {
        next_state = world.resting_state(player);
    }
    world.set_state(player, next_state);
}

#[cfg(test)]
mod tests {
    use super::super::mode_probe::{ModeProbe, SLOT};
    use super::*;
    use crate::actors::player::movement::physics::GotoStepHook;

    #[test]
    fn the_enter_stores_the_range_and_plays_from_its_start() {
        let mut probe = ModeProbe::new();
        probe.set("animation", 21);
        probe.set_float("range_start", 0.25);
        probe.set_float("range_end", 0.75);
        probe.me().drone.destination = Vec3::new(30.0, 40.0, 0.0);
        probe.set_vec("player_position", Vec3::new(0.0, 0.0, 0.0));
        drone_jump_enter(&mut probe, SLOT);
        assert_eq!(animation_range(&probe, SLOT), (0.25, 0.75));
        assert_eq!(
            probe.log[..4],
            [
                "jump_profile",
                "play_loop_starting_at(21, 1000.0, 0.25)",
                "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(2))",
                "player_position"
            ]
        );
    }

    #[test]
    fn the_enter_turns_to_the_destination_and_starts_the_goto_movement() {
        let mut probe = ModeProbe::new();
        probe.me().drone.destination = Vec3::new(0.0, 0.0, 300.0);
        probe.set_vec("player_position", Vec3::new(0.0, 0.0, 0.0));
        drone_jump_enter(&mut probe, SLOT);
        let yaw = yaw_between_points(&Vec3::ZERO, &Vec3::new(0.0, 0.0, 300.0));
        assert_eq!(
            probe.log[3..],
            [
                "player_position",
                &format!("set_ideal_yaw({yaw:?},)"),
                "goto_reset",
                // 300 away: 0.4 + (300 - 100) / 4900 * 4.1
                &format!(
                    "goto_set_duration({:?},)",
                    remap_clamped(300.0, 100.0, 5000.0, 0.4, 4.5)
                ),
                "goto_set_destination(Vec3 { x: 0.0, y: 0.0, z: 300.0 },)",
                "goto_set_hooks(false, true)",
                "goto_start",
                "set_keep_position(1,)"
            ]
        );
        assert!(probe.on_step.is_some());
    }

    #[test]
    fn the_time_of_the_jump_grows_with_the_distance_between_the_limits() {
        for (way, expected) in [(50.0, 0.4), (100.0, 0.4), (5000.0, 4.5), (9000.0, 4.5)] {
            let mut probe = ModeProbe::new();
            probe.me().drone.destination = Vec3::new(way, 0.0, 0.0);
            drone_jump_enter(&mut probe, SLOT);
            assert_eq!(
                probe.calls("goto_set_duration"),
                [format!("goto_set_duration({expected:?},)")],
                "distance {way}"
            );
        }
    }

    #[test]
    fn the_step_hook_the_enter_hands_out_is_the_arc() {
        let mut probe = ModeProbe::new();
        drone_jump_enter(&mut probe, SLOT);
        let hook = probe.on_step.expect("the enter sets the step hook");
        assert!(std::ptr::fn_addr_eq(
            hook,
            drone_jump_arc::<ModeProbe> as GotoStepHook<ModeProbe>
        ));
    }

    #[test]
    fn the_arc_adds_a_sine_of_the_distance_left_to_the_height() {
        let mut probe = ModeProbe::new();
        set_animation_range(&mut probe, SLOT, 2.0, 6.0);
        probe.set_float("goto_distance_left", 10.0);
        let mut position = Vec3::new(1.0, 5.0, 3.0);
        drone_jump_arc(&mut probe, SLOT, &mut position, 0.5);
        // sin(90) = 1: 5 + 1 * 10 * 0.5
        assert_eq!(position, Vec3::new(1.0, 10.0, 3.0));
        assert_eq!(
            probe.log,
            ["set_animation_timer(4.0,)", "goto_distance_left"]
        );
    }

    #[test]
    fn the_arc_leaves_the_ends_of_the_path_at_their_height() {
        for progress in [0.0, 1.0] {
            let mut probe = ModeProbe::new();
            probe.set_float("goto_distance_left", 10.0);
            let mut position = Vec3::new(1.0, 5.0, 3.0);
            drone_jump_arc(&mut probe, SLOT, &mut position, progress);
            assert!((position.y - 5.0).abs() < 1.0e-4, "progress {progress}");
        }
    }

    #[test]
    fn the_range_is_two_floats_in_the_scratch() {
        let mut probe = ModeProbe::new();
        set_animation_range(&mut probe, SLOT, 1.5, -2.5);
        assert_eq!(animation_range(&probe, SLOT), (1.5, -2.5));
        let scratch = probe.me().drone_scratch;
        assert_eq!(scratch.word(0), 1.5f32.to_bits());
        assert_eq!(scratch.word(1), (-2.5f32).to_bits());
        assert_eq!(scratch.word(2), 0);
    }

    #[test]
    fn the_update_rests_on_arrival() {
        let mut probe = ModeProbe::new();
        probe.set("goto_arrived", 1);
        probe.set("resting_state", 0x45);
        drone_jump_update(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "goto_arrived",
                "resting_state",
                "set_state(PlayerStateId(69),)"
            ]
        );
        let mut probe = ModeProbe::new();
        probe.set("resting_state", 0x45);
        drone_jump_update(&mut probe, SLOT);
        assert_eq!(probe.log, ["goto_arrived", "set_state(PlayerStateId(0),)"]);
    }
}
