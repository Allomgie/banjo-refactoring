//! Unit tests of the time-outs: every getter hands out the four hooks the original's table names, in the order
//! exit, enter, update, interrupt (a table with two hooks swapped fails); and the behaviours the oracle
//! cannot tell apart with a stub that answers alike.

use super::*;
use crate::actors::player::states::ride::test_world::{Hook, SLOT, TestWorld, names_the_four};

#[test]
fn timeout_table_names_its_four_hooks() {
    names_the_four(
        timeout_hook::<TestWorld>,
        timeout_exit::<TestWorld> as Hook,
        timeout_enter::<TestWorld> as Hook,
        timeout_update::<TestWorld> as Hook,
        timeout_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn timeout_wait_table_names_its_four_hooks() {
    names_the_four(
        timeout_wait_hook::<TestWorld>,
        timeout_wait_exit::<TestWorld> as Hook,
        timeout_wait_enter::<TestWorld> as Hook,
        timeout_wait_update::<TestWorld> as Hook,
        timeout_wait_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn the_wait_starts_its_timer_and_leaves_the_marker_in_the_collisions() {
    let mut world = TestWorld::new();
    timeout_wait_enter(&mut world, SLOT);
    assert_eq!(world.me().step_timers.get(WAIT_TIMER), 2.9);
    assert!(world.calls("disable_marker_collision").len() == 1);
    assert_eq!(world.calls("force_camera").len(), 1);
    assert_eq!(world.calls("start_track_if_free").len(), 1);
}

#[test]
fn the_wait_warps_back_when_the_timer_runs_down() {
    let mut world = TestWorld::new();
    world.me().step_timers.set(WAIT_TIMER, 0.05);
    timeout_wait_update(&mut world, SLOT);
    assert!(world.calls("return_to_map").is_empty());
    assert!(world.me().step_timers.get(WAIT_TIMER) > 0.0);
    timeout_wait_update(&mut world, SLOT);
    assert_eq!(world.calls("return_to_map").len(), 1);
    timeout_wait_update(&mut world, SLOT);
    assert_eq!(world.calls("return_to_map").len(), 1);
}

#[test]
fn the_waits_exit_stops_the_music_and_the_forced_camera() {
    let mut world = TestWorld::new();
    world.me().appearance.set_expression(1);
    timeout_wait_exit(&mut world, SLOT);
    assert_eq!(world.calls("stop_all_tracks").len(), 1);
    assert_eq!(world.calls("clear_forced_camera").len(), 1);
}

#[test]
fn the_time_outs_enter_keeps_no_speed_and_takes_the_marker_out() {
    let mut world = TestWorld::new();
    world.me().physics.set_target_speed(3.0);
    timeout_enter(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), 0.0);
    assert_eq!(world.calls("disable_marker_collision").len(), 1);
    assert!(world.calls("set_death_camera_height")[0].contains("80.0"));
}

#[test]
fn the_time_outs_exit_clears_the_forced_camera_and_keeps_the_music() {
    let mut world = TestWorld::new();
    timeout_exit(&mut world, SLOT);
    assert_eq!(world.calls("clear_forced_camera").len(), 1);
    assert!(world.calls("stop_all_tracks").is_empty());
}

#[test]
fn the_interrupts_are_the_deferring_answer() {
    let mut world = TestWorld::new();
    timeout_interrupt(&mut world, SLOT);
    timeout_wait_interrupt(&mut world, SLOT);
    assert_eq!(world.calls("answer_interrupt_later").len(), 2);
}
