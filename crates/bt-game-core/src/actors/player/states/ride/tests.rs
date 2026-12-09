//! Unit tests of the rides: every getter hands out the four hooks the original's table names, in the order
//! exit, enter, update, interrupt (a table with two hooks swapped fails); and the behaviours the oracle
//! cannot tell apart with a stub that answers alike.

use super::*;
use crate::actors::player::states::ride::test_world::{Hook, SLOT, TestWorld, names_the_four};

#[test]
fn generic_table_names_its_four_hooks() {
    names_the_four(
        ride_hook::<TestWorld>,
        ride_exit::<TestWorld> as Hook,
        ride_enter::<TestWorld> as Hook,
        ride_update::<TestWorld> as Hook,
        ride_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn scripted_table_names_its_four_hooks() {
    names_the_four(
        ride_scripted_hook::<TestWorld>,
        ride_scripted_exit::<TestWorld> as Hook,
        ride_scripted_enter::<TestWorld> as Hook,
        ride_scripted_update::<TestWorld> as Hook,
        ride_scripted_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn hand_cart_table_names_its_four_hooks() {
    names_the_four(
        ride_hand_cart_hook::<TestWorld>,
        ride_exit::<TestWorld> as Hook,
        ride_hand_cart_enter::<TestWorld> as Hook,
        ride_hand_cart_update::<TestWorld> as Hook,
        ride_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn flying_saucer_table_names_its_four_hooks() {
    names_the_four(
        ride_flying_saucer_hook::<TestWorld>,
        ride_flying_saucer_exit::<TestWorld> as Hook,
        ride_flying_saucer_enter::<TestWorld> as Hook,
        ride_flying_saucer_update::<TestWorld> as Hook,
        ride_flying_saucer_interrupt::<TestWorld> as Hook,
    );
}

fn riding(world: &mut TestWorld, marker_plus_one: i64) {
    world.set("find_vehicle", marker_plus_one);
    attach_to_vehicle(world, SLOT);
}

fn scripted_row(interrupt: i16, animation: i16, pose: u8, waits: u8) -> RideAnimation {
    RideAnimation {
        interrupt,
        animation,
        duration: 0.5,
        loops: 1,
        waits,
        pose,
        pad: 0,
        subrange_end: 1.0,
        trigger_time: 0.5,
    }
}

#[test]
fn attaching_takes_the_vehicles_marker_and_the_shadow() {
    let mut world = TestWorld::new();
    world.players.handover.set_ride_actor(0x33);
    world.me().common.set_casts_shadow(1);
    riding(&mut world, 5);
    assert_eq!(ride_vehicle(&world.me().scratch), Some(MarkerId(4)));
    assert_eq!(world.me().common.casts_shadow(), 0);
    assert_eq!(world.calls("find_vehicle"), ["find_vehicle(51,)"]);
    assert_eq!(world.calls("set_collision_mode").len(), 1);
}

#[test]
#[should_panic(expected = "the vehicle of the ride exists")]
fn attaching_without_a_vehicle_panics() {
    let mut world = TestWorld::new();
    riding(&mut world, 0);
}

#[test]
fn leaving_forgets_the_ridden_actor_and_the_vehicle() {
    let mut world = TestWorld::new();
    world.players.handover.set_ride_actor(9);
    riding(&mut world, 2);
    leave_vehicle(&mut world, SLOT);
    assert_eq!(world.players.handover.ride_actor(), 0);
    assert_eq!(ride_vehicle(&world.me().scratch), None);
    assert_eq!(world.me().common.casts_shadow(), 1);
}

#[test]
fn the_rides_release_is_taken_and_every_other_interrupt_is_answered_as_a_state() {
    let mut world = TestWorld::new();
    riding(&mut world, 2);
    world.me().state.interrupt = 0x28;
    ride_interrupt(&mut world, SLOT);
    assert_eq!(world.me().state.reply, InterruptReply::ACCEPTED);
    assert_eq!(ride_vehicle(&world.me().scratch), None);
    assert!(world.calls("answer_interrupt(").is_empty());
    world.me().state.interrupt = 0x29;
    ride_interrupt(&mut world, SLOT);
    assert_eq!(world.calls("answer_interrupt(").len(), 1);
}

#[test]
fn the_ride_falls_once_the_vehicle_is_gone() {
    let mut world = TestWorld::new();
    ride_update(&mut world, SLOT);
    assert_eq!(
        world.calls("set_state")[0],
        format!("set_state{:?}", (SLOT, FALL_STATE))
    );
    riding(&mut world, 2);
    ride_update(&mut world, SLOT);
    assert_eq!(
        world.calls("set_state")[1],
        format!("set_state{:?}", (SLOT, PlayerStateId::NONE))
    );
}

#[test]
fn the_hand_cart_follows_the_pump_time() {
    let mut world = TestWorld::new();
    riding(&mut world, 3);
    world.floats.insert("hand_cart_pump_time", 0.25);
    ride_hand_cart_update(&mut world, SLOT);
    assert_eq!(world.me().animation.controller().animation_timer(), 0.25);
    assert_eq!(
        world.calls("hand_cart_pump_time"),
        ["hand_cart_pump_time(MarkerId(2),)"]
    );
}

#[test]
fn the_hand_cart_falls_without_a_vehicle() {
    let mut world = TestWorld::new();
    ride_hand_cart_update(&mut world, SLOT);
    assert_eq!(
        world.calls("set_state")[0],
        format!("set_state{:?}", (SLOT, FALL_STATE))
    );
    assert!(world.calls("hand_cart_pump_time").is_empty());
}

#[test]
fn a_scripted_row_that_starts_a_pose_plays_and_rearms() {
    let mut world = TestWorld::new();
    world.table[0] = scripted_row(5, 9, 1, 0);
    world.me().state.interrupt = 5;
    ride_scripted_interrupt(&mut world, SLOT);
    assert_eq!(world.me().animation.controller().animation_index(), 9);
    assert_eq!(ride_pose(&world.me().scratch), 1);
    assert_eq!(world.calls("play_step_cycle").len(), 1);
    assert_eq!(world.me().state.reply, InterruptReply::ACCEPTED);
}

#[test]
fn a_running_pose_follows_only_after_the_trigger_time_of_a_waiting_row() {
    let mut world = TestWorld::new();
    world.table[0] = scripted_row(5, 9, 1, 1);
    world.me().state.interrupt = 5;
    set_ride_pose(&mut world.me().scratch, 1);
    world
        .me()
        .animation
        .controller_mut()
        .set_animation_timer(0.25);
    ride_scripted_interrupt(&mut world, SLOT);
    assert!(world.calls("play_step_cycle").is_empty());
    assert_eq!(world.me().state.reply, InterruptReply::ACCEPTED);
    world
        .me()
        .animation
        .controller_mut()
        .set_animation_timer(0.75);
    ride_scripted_interrupt(&mut world, SLOT);
    assert_eq!(world.calls("play_step_cycle").len(), 1);
}

#[test]
fn a_plain_row_restarts_only_another_animation() {
    let mut world = TestWorld::new();
    world.table[0] = scripted_row(5, 9, 0, 0);
    world.me().state.interrupt = 5;
    world
        .me()
        .animation
        .controller_mut()
        .animation_mut()
        .set_animation_id(9);
    world
        .me()
        .animation
        .controller_mut()
        .set_animation_timer(0.7);
    ride_scripted_interrupt(&mut world, SLOT);
    assert_eq!(world.me().animation.controller().animation_timer(), 0.7);
    world
        .me()
        .animation
        .controller_mut()
        .animation_mut()
        .set_animation_id(4);
    ride_scripted_interrupt(&mut world, SLOT);
    assert_eq!(world.me().animation.controller().animation_index(), 9);
    assert!(world.calls("play_step_cycle").is_empty());
}

#[test]
fn the_table_ends_with_the_row_of_interrupt_zero() {
    let mut world = TestWorld::new();
    world.table[1] = scripted_row(5, 9, 1, 0);
    world.me().state.interrupt = 5;
    ride_scripted_interrupt(&mut world, SLOT);
    assert_eq!(ride_pose(&world.me().scratch), 0);
    assert_eq!(world.calls("answer_interrupt(").len(), 1);
}

#[test]
fn the_saucers_modes_switch_the_first_person() {
    let mut world = TestWorld::new();
    set_saucer_aim(&mut world, SLOT, 1);
    assert_eq!(world.calls("set_first_person(").len(), 1);
    assert_eq!(world.calls("set_shown_in_own_view").len(), 1);
    set_saucer_aim(&mut world, SLOT, 2);
    assert_eq!(world.calls("set_first_person_follows_body").len(), 1);
    assert!(world.calls("set_first_person_options")[0].ends_with("true)"));
    assert_eq!(world.me().flags.get(AIM_REQUESTED_FLAG), 1);
    world.me().flags.set(VIEW_FROZEN_FLAG);
    set_saucer_aim(&mut world, SLOT, 0);
    assert_eq!(world.me().flags.get(VIEW_FROZEN_FLAG), 0);
    assert!(world.calls("set_first_person_options")[1].ends_with("false)"));
    let seen = world.log.len();
    set_saucer_aim(&mut world, SLOT, 3);
    assert_eq!(world.log.len(), seen);
    assert_eq!(saucer_mode(&world.me().scratch), 3);
}

#[test]
fn the_aim_interrupt_toggles_between_the_aim_and_the_first_person() {
    let mut world = TestWorld::new();
    world.me().state.interrupt = 0x4B;
    ride_flying_saucer_interrupt(&mut world, SLOT);
    assert_eq!(saucer_mode(&world.me().scratch), 2);
    assert_eq!(world.me().state.reply, InterruptReply::ACCEPTED);
    ride_flying_saucer_interrupt(&mut world, SLOT);
    assert_eq!(saucer_mode(&world.me().scratch), 1);
}

#[test]
fn the_saucer_is_steered_by_the_animation_time_and_the_frozen_view_follows_the_aim() {
    let mut world = TestWorld::new();
    riding(&mut world, 4);
    world
        .me()
        .animation
        .controller_mut()
        .set_animation_timer(0.5);
    set_saucer_mode(&mut world.me().scratch, 2);
    ride_flying_saucer_update(&mut world, SLOT);
    assert_eq!(world.me().flags.get(VIEW_FROZEN_FLAG), 1);
    assert_eq!(
        world.calls("steer_flying_saucer"),
        ["steer_flying_saucer(MarkerId(3), 0.5)"]
    );
}

#[test]
fn the_saucer_falls_without_a_vehicle() {
    let mut world = TestWorld::new();
    ride_flying_saucer_update(&mut world, SLOT);
    assert_eq!(
        world.calls("set_state")[0],
        format!("set_state{:?}", (SLOT, FALL_STATE))
    );
    assert!(world.calls("steer_flying_saucer").is_empty());
}
