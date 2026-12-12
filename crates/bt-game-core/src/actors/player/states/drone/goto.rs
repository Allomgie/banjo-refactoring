//! `actors::player::states::drone::goto` (TU `bs/drone/goto.c`): the drone's mode "goto" (the
//! plan `plans/4d/s1/drone_walks.md`, C1 to C6).
//!
//! The game walks the player to the drone's target: it waits until the player has landed (the
//! stage "landing"), then moves it by time or by speed (the stage "walking"), rests on arrival if
//! the request asked for it and makes the arrival call.
//!
//! Equivalence decisions:
//! - The scratch words (+0x190 stage, +0x194 arrived, +0x198 the saved keep-position flag) are
//!   views of [`DroneScratch`](crate::actors::player::states::drone::DroneScratch): the stage as
//!   [`DroneGotoStage`] (a word that is neither 1 nor 2 is "none": the original's `switch` has no
//!   other case), the arrived word as it is, the saved word as the raw value of `func_80095898`.
//! - Everything the mode asks of other owners' code is a method of [`DroneWalkServices`](super::DroneWalkServices); the
//!   player's own blocks (the drone block, the scratch) are used directly.
//! - `func_808000C0`, `func_808000E0`, `func_8080026C`, `func_8080032C` and `func_8080009C` take
//!   no argument in the original's calls from the update hook and in the callees that pass
//!   theirs on: the player in the register is the update's own, so every function takes it.
//! - `func_8080009C` is "the player does not land in water": the transformation is not the
//!   small T. rex (0x12); [`update_landing`] asks the water only for the others.
//! - `_2` has no `return` although it is an `int` function: the result is not used.

use super::{DroneWalkBounds, drone_answer_interrupt, drone_answer_interrupt_later};
use crate::actors::player::state_machine::form_data::AnimationTable;
use crate::actors::player::{
    ControlMask, InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot,
    TransformationId, TurnMode, YawUpdateMode,
};
use bt_core::math::angle::yaw_of_xz_vector;

/// The mask of the controls the walk leaves to the player (the original's 0x3F).
const WALK_CONTROLS: ControlMask = ControlMask(0x3F);

/// The word of the stage in the scratch.
const STAGE_WORD: usize = 0;
/// The word "the arrival was handled".
const ARRIVED_WORD: usize = 1;
/// The word that keeps the keep-position flag the walk found.
const SAVED_KEEP_WORD: usize = 2;

/// T1. Goto scratch word 0 \[O2: literals 0, 1, 2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum DroneGotoStage {
    /// Nothing runs.
    None = 0,
    /// Waits for the player to land.
    Landing = 1,
    /// Walks to the target.
    Walking = 2,
}

/// The stage the scratch holds.
fn goto_stage<W: DroneWalkBounds>(world: &W, player: PlayerSlot) -> DroneGotoStage {
    match world.player(player).drone_scratch.word(STAGE_WORD) {
        1 => DroneGotoStage::Landing,
        2 => DroneGotoStage::Walking,
        _ => DroneGotoStage::None,
    }
}

/// Changes the stage: the old one is left (the landing leaves nothing, the walking restores the
/// keep-position flag), the new one is stored and started (`func_80800000_bsdronegoto`).
#[doc(alias = "func_80800000_bsdronegoto")]
pub fn set_goto_stage<W: DroneWalkBounds>(
    world: &mut W,
    player: PlayerSlot,
    stage: DroneGotoStage,
) {
    match goto_stage(world, player) {
        DroneGotoStage::Landing => leave_landing(world, player),
        DroneGotoStage::Walking => leave_walking(world, player),
        DroneGotoStage::None => {}
    }
    world
        .player_mut(player)
        .drone_scratch
        .set_word(STAGE_WORD, stage as u32);
    match stage {
        DroneGotoStage::Landing => start_landing(world, player),
        DroneGotoStage::Walking => start_walking(world, player),
        DroneGotoStage::None => {}
    }
}

/// Whether the transformation is not the small T. rex, the only one that never lands in water
/// (`func_8080009C_bsdronegoto`).
#[doc(alias = "func_8080009C_bsdronegoto")]
pub fn lands_in_water<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.transformation(player) != TransformationId::TREX_SMALL
}

/// Starts the landing: the player stops (`func_808000C0_bsdronegoto`).
#[doc(alias = "func_808000C0_bsdronegoto")]
pub fn start_landing<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    world.stop_horizontal(player);
}

/// One frame of the landing: the player stops, and in water or on stable ground the walk starts
/// (`func_808000E0_bsdronegoto`).
#[doc(alias = "func_808000E0_bsdronegoto")]
pub fn update_landing<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    world.stop_horizontal(player);
    let in_water = lands_in_water(world, player) && world.in_water(player);
    if in_water || world.is_stable(player) {
        set_goto_stage(world, player, DroneGotoStage::Walking);
    }
}

/// Leaves the landing: nothing (`func_80800148_bsdronegoto`).
#[doc(alias = "func_80800148_bsdronegoto")]
pub fn leave_landing<W: DroneWalkBounds>(_world: &mut W, _player: PlayerSlot) {}

/// Starts the walk the drone asked for: by time if the request has a duration, else by speed
/// (`func_80800150_bsdronegoto`).
#[doc(alias = "func_80800150_bsdronegoto")]
pub fn start_walking<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let walk = world.state_animation(player, AnimationTable::Walk);
    world.play_loop_smooth(player, i32::from(walk.animation), walk.duration);
    let (target, duration, speed) = world.player(player).drone.walk_request();
    world.goto_reset(player);
    world.goto_set_destination(player, &target);
    if duration != 0.0 {
        world.goto_set_timed(player, 1);
        world.goto_set_duration(player, duration);
    } else {
        world.goto_set_timed(player, 2);
        world.goto_set_speed(player, speed);
    }
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(0),
    );
    let keep = world.keep_position(player);
    world
        .player_mut(player)
        .drone_scratch
        .set_word(SAVED_KEEP_WORD, keep as u32);
    if world.player(player).drone.pass_through() != 0 {
        world.set_keep_position(player, 0);
        world.goto_set_gravity(player, 1);
    } else {
        world.set_keep_position(player, 1);
    }
    world.goto_start(player);
}

/// One frame of the walk: the player faces where it goes, the animation follows the speed, and on
/// the first frame of the arrival the player rests (if the request asked for it) and the arrival
/// hook is called (`func_8080026C_bsdronegoto`).
#[doc(alias = "func_8080026C_bsdronegoto")]
pub fn update_walking<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let velocity = world.velocity(player);
    if let Some(yaw) = yaw_of_xz_vector(&velocity) {
        world.set_ideal_yaw(player, yaw);
    }
    world.update_speed_animation(player);
    if world.goto_arrived(player) && world.player(player).drone_scratch.word(ARRIVED_WORD) == 0 {
        world
            .player_mut(player)
            .drone_scratch
            .set_word(ARRIVED_WORD, 1);
        if world.player(player).drone.rest_on_arrival() == 1 {
            let state = if world.is_locked(player) {
                world.locked_rest_state(player)
            } else {
                world.resting_state(player)
            };
            world.set_state(player, state);
        }
        world.call_on_arrival(player);
    }
}

/// Leaves the walk: the keep-position flag it found is restored (`func_8080032C_bsdronegoto`).
#[doc(alias = "func_8080032C_bsdronegoto")]
pub fn leave_walking<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let saved = world.player(player).drone_scratch.word(SAVED_KEEP_WORD);
    world.set_keep_position(player, saved as i32);
}

/// The enter hook: the warps are locked, the controls are narrowed, and the player lands first
/// unless it is stable or its state does not walk on the ground (`bsdronegoto_entrypoint_0`).
#[doc(alias = "bsdronegoto_entrypoint_0")]
pub fn drone_goto_enter<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let scratch = &mut world.player_mut(player).drone_scratch;
    scratch.set_word(STAGE_WORD, 0);
    scratch.set_word(ARRIVED_WORD, 0);
    world.set_warp_lock(1);
    world.push_control_mask(player, WALK_CONTROLS);
    if !world.is_stable(player) && world.walks_on_ground(player) {
        set_goto_stage(world, player, DroneGotoStage::Landing);
    } else {
        set_goto_stage(world, player, DroneGotoStage::Walking);
    }
}

/// The update hook: the stage's own update (`bsdronegoto_entrypoint_1`).
#[doc(alias = "bsdronegoto_entrypoint_1")]
pub fn drone_goto_update<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    match goto_stage(world, player) {
        DroneGotoStage::Landing => update_landing(world, player),
        DroneGotoStage::Walking => update_walking(world, player),
        DroneGotoStage::None => {}
    }
}

/// The exit hook: the stage is left, the controls and the warps are given back
/// (`bsdronegoto_entrypoint_2`).
#[doc(alias = "bsdronegoto_entrypoint_2")]
pub fn drone_goto_exit<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    set_goto_stage(world, player, DroneGotoStage::None);
    world.pop_control_mask(player);
    world.set_warp_lock(0);
}

/// The interrupt hook: after the arrival everything gets the default answer; before it, a few
/// codes get it, the end of the walk makes the player arrive, and the rest waits
/// (`bsdronegoto_entrypoint_3`).
#[doc(alias = "bsdronegoto_entrypoint_3")]
pub fn drone_goto_interrupt<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).drone_scratch.word(ARRIVED_WORD) != 0 {
        drone_answer_interrupt(world, player);
        return;
    }
    match world.interrupt_code(player) {
        InterruptId::COUGH_ON
        | InterruptId::CODE_5D
        | InterruptId::FIRST_PERSON_EVENT
        | InterruptId::CODE_62
        | InterruptId::CODE_63
        | InterruptId::SET_RETURN_POINT
        | InterruptId::DROP_RETURN_POINT => drone_answer_interrupt(world, player),
        InterruptId::END_WALK => {
            world.goto_arrive(player);
            world.set_reply(player, InterruptReply::ACCEPTED);
        }
        _ => drone_answer_interrupt_later(world, player),
    }
}

#[cfg(test)]
mod tests {
    use super::super::walk_probe::{SLOT, WalkProbe};
    use super::*;
    use crate::actors::player::PlayersState;
    use bt_core::math::vec3::Vec3;

    fn stage_of(probe: &WalkProbe) -> u32 {
        probe.player(SLOT).drone_scratch.word(STAGE_WORD)
    }

    #[test]
    fn enter_lands_first_when_unstable_and_walking_on_the_ground() {
        let mut probe = WalkProbe::new();
        probe.set("walks_on_ground", 1);
        probe.me().drone_scratch.set_word(STAGE_WORD, 2);
        probe.me().drone_scratch.set_word(ARRIVED_WORD, 5);
        drone_goto_enter(&mut probe, SLOT);
        assert_eq!(stage_of(&probe), 1);
        assert_eq!(probe.player(SLOT).drone_scratch.word(ARRIVED_WORD), 0);
        assert_eq!(probe.calls("set_warp_lock"), ["set_warp_lock(1,)"]);
        assert_eq!(
            probe.calls("push_control_mask"),
            ["push_control_mask(ControlMask(63),)"]
        );
        assert_eq!(probe.calls("stop_horizontal"), ["stop_horizontal"]);
        assert!(probe.calls("goto_start").is_empty());
    }

    #[test]
    fn enter_walks_at_once_when_stable_or_not_walking_on_the_ground() {
        for (stable, walks) in [(1, 1), (1, 0), (0, 0)] {
            let mut probe = WalkProbe::new();
            probe.set("is_stable", stable);
            probe.set("walks_on_ground", walks);
            drone_goto_enter(&mut probe, SLOT);
            assert_eq!(stage_of(&probe), 2, "stable {stable}, walks {walks}");
            assert_eq!(probe.calls("goto_start"), ["goto_start"]);
        }
    }

    #[test]
    fn a_stage_leaves_the_old_one_and_starts_the_new_one() {
        let mut probe = WalkProbe::new();
        set_goto_stage(&mut probe, SLOT, DroneGotoStage::Walking);
        probe.me().drone_scratch.set_word(SAVED_KEEP_WORD, 7);
        probe.log.clear();
        set_goto_stage(&mut probe, SLOT, DroneGotoStage::Landing);
        assert_eq!(probe.log, ["set_keep_position(7,)", "stop_horizontal"]);
        assert_eq!(stage_of(&probe), 1);
        probe.log.clear();
        set_goto_stage(&mut probe, SLOT, DroneGotoStage::None);
        assert!(probe.log.is_empty(), "the landing leaves nothing");
        assert_eq!(stage_of(&probe), 0);
    }

    #[test]
    fn only_the_small_trex_never_lands_in_water() {
        let mut probe = WalkProbe::new();
        probe.set("transformation", i64::from(TransformationId::TREX_SMALL.0));
        assert!(!lands_in_water(&mut probe, SLOT));
        probe.set("transformation", 1);
        assert!(lands_in_water(&mut probe, SLOT));
    }

    #[test]
    fn the_landing_ends_in_water_or_on_stable_ground() {
        // (transformation, in water, stable) -> walks
        let rows = [
            (1, 0, 0, false),
            (1, 1, 0, true),
            (0x12, 1, 0, false),
            (0x12, 1, 1, true),
            (1, 0, 1, true),
        ];
        for (transformation, water, stable, walks) in rows {
            let mut probe = WalkProbe::new();
            probe.me().drone_scratch.set_word(STAGE_WORD, 1);
            probe.set("transformation", transformation);
            probe.set("in_water", water);
            probe.set("is_stable", stable);
            update_landing(&mut probe, SLOT);
            assert_eq!(probe.calls("stop_horizontal").len(), 1);
            assert_eq!(stage_of(&probe), if walks { 2 } else { 1 }, "{rows:?}");
        }
    }

    #[test]
    fn the_water_is_asked_only_for_a_transformation_that_lands_in_it() {
        let mut probe = WalkProbe::new();
        probe.set("transformation", 0x12);
        update_landing(&mut probe, SLOT);
        assert!(probe.calls("in_water").is_empty());
    }

    #[test]
    fn a_timed_request_starts_a_timed_walk() {
        let mut probe = WalkProbe::new();
        probe.set("animation", 33);
        probe.set_float("duration", 0.7);
        probe.set("keep_position", 9);
        {
            let drone = &mut probe.me().drone;
            drone.target = Vec3::new(1.0, 2.0, 3.0);
            drone.duration = 4.0;
            drone.speed = 5.0;
        }
        start_walking(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "state_animation(Walk,)",
                "play_loop_smooth(33, 0.7)",
                "goto_reset",
                "goto_set_destination(Vec3 { x: 1.0, y: 2.0, z: 3.0 },)",
                "goto_set_timed(1,)",
                "goto_set_duration(4.0,)",
                "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(0))",
                "keep_position",
                "set_keep_position(1,)",
                "goto_start",
            ]
        );
        assert_eq!(probe.player(SLOT).drone_scratch.word(SAVED_KEEP_WORD), 9);
    }

    #[test]
    fn a_request_without_duration_walks_at_speed_and_pass_through_drops_gravity() {
        let mut probe = WalkProbe::new();
        {
            let drone = &mut probe.me().drone;
            drone.duration = 0.0;
            drone.speed = 5.0;
            drone.pass_through = 1;
        }
        start_walking(&mut probe, SLOT);
        assert_eq!(probe.calls("goto_set_timed"), ["goto_set_timed(2,)"]);
        assert_eq!(probe.calls("goto_set_speed"), ["goto_set_speed(5.0,)"]);
        assert!(probe.calls("goto_set_duration").is_empty());
        assert_eq!(probe.calls("set_keep_position"), ["set_keep_position(0,)"]);
        assert_eq!(probe.calls("goto_set_gravity"), ["goto_set_gravity(1,)"]);
    }

    #[test]
    fn leaving_the_walk_restores_the_keep_position_it_found() {
        let mut probe = WalkProbe::new();
        probe.me().drone_scratch.set_word(SAVED_KEEP_WORD, 3);
        leave_walking(&mut probe, SLOT);
        assert_eq!(probe.log, ["set_keep_position(3,)"]);
    }

    #[test]
    fn the_walk_faces_where_it_goes_and_arrives_once() {
        let mut probe = WalkProbe::new();
        probe.me().drone_scratch.set_word(STAGE_WORD, 2);
        probe.set_vec("velocity", Vec3::new(0.0, 5.0, 0.0));
        update_walking(&mut probe, SLOT);
        assert!(
            probe.calls("set_ideal_yaw").is_empty(),
            "no horizontal velocity"
        );
        assert_eq!(probe.calls("update_speed_animation").len(), 1);
        probe.set_vec("velocity", Vec3::new(0.0, 0.0, 4.0));
        probe.log.clear();
        update_walking(&mut probe, SLOT);
        assert_eq!(probe.calls("set_ideal_yaw"), ["set_ideal_yaw(0.0,)"]);
        assert!(probe.calls("call_on_arrival").is_empty());
    }

    #[test]
    fn the_arrival_rests_asks_the_hook_and_is_handled_once() {
        let rest_only = [
            "is_locked",
            "resting_state",
            "set_state(PlayerStateId(11),)",
        ];
        let locked = [
            "is_locked",
            "locked_rest_state",
            "set_state(PlayerStateId(22),)",
        ];
        let rows: [(u8, i64, &[&str]); 4] = [
            (1, 0, &rest_only),
            (1, 1, &locked),
            (2, 0, &[]),
            (0, 1, &[]),
        ];
        for (rest, is_locked, steps) in rows {
            let mut probe = WalkProbe::new();
            probe.set("goto_arrived", 1);
            probe.set("resting_state", 11);
            probe.set("locked_rest_state", 22);
            probe.set("is_locked", is_locked);
            probe.me().drone.rest_on_arrival = rest;
            update_walking(&mut probe, SLOT);
            let from = probe.log.iter().position(|l| l == "goto_arrived").unwrap() + 1;
            let mut want = steps.to_vec();
            want.push("call_on_arrival");
            assert_eq!(
                &probe.log[from..],
                want.as_slice(),
                "rest {rest}, locked {is_locked}"
            );
            assert_eq!(probe.player(SLOT).drone_scratch.word(ARRIVED_WORD), 1);
            probe.log.clear();
            update_walking(&mut probe, SLOT);
            assert!(probe.calls("call_on_arrival").is_empty(), "handled once");
        }
    }

    #[test]
    fn nothing_arrives_before_the_movement_does() {
        let mut probe = WalkProbe::new();
        update_walking(&mut probe, SLOT);
        assert!(probe.calls("call_on_arrival").is_empty());
        assert_eq!(probe.player(SLOT).drone_scratch.word(ARRIVED_WORD), 0);
    }

    #[test]
    fn the_update_runs_the_update_of_the_stage() {
        let mut probe = WalkProbe::new();
        drone_goto_update(&mut probe, SLOT);
        assert!(probe.log.is_empty());
        probe.me().drone_scratch.set_word(STAGE_WORD, 1);
        drone_goto_update(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            ["stop_horizontal", "transformation", "in_water", "is_stable"]
        );
        probe.log.clear();
        probe.me().drone_scratch.set_word(STAGE_WORD, 2);
        drone_goto_update(&mut probe, SLOT);
        assert_eq!(probe.calls("velocity"), ["velocity"]);
    }

    #[test]
    fn the_exit_leaves_the_stage_and_gives_the_controls_and_warps_back() {
        let mut probe = WalkProbe::new();
        probe.me().drone_scratch.set_word(STAGE_WORD, 2);
        probe.me().drone_scratch.set_word(SAVED_KEEP_WORD, 1);
        drone_goto_exit(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "set_keep_position(1,)",
                "pop_control_mask",
                "set_warp_lock(0,)"
            ]
        );
        assert_eq!(stage_of(&probe), 0);
    }

    #[test]
    fn after_the_arrival_every_interrupt_gets_the_default_answer() {
        let mut probe = WalkProbe::new();
        probe.me().drone_scratch.set_word(ARRIVED_WORD, 1);
        probe.set("interrupt_code", i64::from(InterruptId::END_WALK.0));
        drone_goto_interrupt(&mut probe, SLOT);
        assert_eq!(probe.log, ["answer_interrupt"]);
    }

    #[test]
    fn the_interrupt_codes_are_answered_by_kind() {
        let default_codes = [0x56, 0x5D, 0x61, 0x62, 0x63, 0x95, 0x96];
        for code in default_codes {
            let mut probe = WalkProbe::new();
            probe.set("interrupt_code", code);
            drone_goto_interrupt(&mut probe, SLOT);
            assert_eq!(
                probe.log,
                ["interrupt_code", "answer_interrupt"],
                "{code:#x}"
            );
        }
        let mut probe = WalkProbe::new();
        probe.set("interrupt_code", 0x8F);
        drone_goto_interrupt(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "interrupt_code",
                "goto_arrive",
                "set_reply(InterruptReply(2),)"
            ]
        );
        for code in [0, 0x55, 0x57, 0x97, 0x8E, 0x90] {
            let mut probe = WalkProbe::new();
            probe.set("interrupt_code", code);
            drone_goto_interrupt(&mut probe, SLOT);
            assert_eq!(
                probe.log,
                ["interrupt_code", "answer_interrupt_later"],
                "{code:#x}"
            );
        }
    }
}
