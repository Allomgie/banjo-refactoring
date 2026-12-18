//! Unit tests of the state tables: every getter hands out the four hooks the original's table names, in
//! the order exit, enter, update, interrupt (the interrupt of a thin hook is the named function of the
//! original's table). The world is a stand-in whose services are never called.

use super::*;
use crate::actors::player::states::talon_trot::test_world::{Hook, TestWorld, names_the_four};

#[test]
fn rest_table_names_its_four_hooks() {
    names_the_four(
        talon_trot_rest_hook::<TestWorld>,
        talon_trot_rest_exit::<TestWorld> as Hook,
        talon_trot_rest_enter::<TestWorld> as Hook,
        talon_trot_rest_update::<TestWorld> as Hook,
        crate::actors::player::states::talon_trot::talon_trot_rest_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn knocked_table_names_its_four_hooks() {
    names_the_four(
        talon_trot_knocked_hook::<TestWorld>,
        talon_trot_knocked_exit::<TestWorld> as Hook,
        talon_trot_knocked_enter::<TestWorld> as Hook,
        talon_trot_knocked_update::<TestWorld> as Hook,
        talon_trot_knocked_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn drone_table_names_its_four_hooks() {
    names_the_four(
        talon_trot_drone_hook::<TestWorld>,
        talon_trot_drone_exit::<TestWorld> as Hook,
        talon_trot_drone_enter::<TestWorld> as Hook,
        talon_trot_drone_update::<TestWorld> as Hook,
        talon_trot_drone_interrupt::<TestWorld> as Hook,
    );
}

#[test]
#[should_panic(expected = "internal error: entered unreachable code")]
fn knocked_interrupt_asks_the_shared_answer() {
    // the stand-in world's `answer_interrupt` stops the test: the hook reaches it
    talon_trot_knocked_interrupt(&mut TestWorld::default(), PlayerSlot(0));
}

#[test]
#[should_panic(expected = "internal error: entered unreachable code")]
fn drone_interrupt_asks_the_shared_drone_answer() {
    // the stand-in world's `drone_interrupt` stops the test: the hook reaches it
    talon_trot_drone_interrupt(&mut TestWorld::default(), PlayerSlot(0));
}

// The order of a service call and a write of the player's block cannot be seen by the oracle (its stubs
// record the call, not the block): the recording world reads what the services would see.

const ME: PlayerSlot = PlayerSlot(0);

#[test]
fn rest_enter_enters_the_rest_pose_before_the_idle_loop() {
    let mut world = TestWorld::watching(|w| {
        w.players.slots[0]
            .as_deref()
            .unwrap()
            .animation
            .controller()
            .animation_index() as u64
    });
    world.me().animation.controller_mut().set_animation_index(7);
    talon_trot_rest_enter(&mut world, ME);
    // the shared rest pose runs for real: its modes are its last service call before the loop's write
    assert_eq!(world.seen_last("set_modes"), 7);
}

#[test]
fn knocked_enter_sets_the_gravity_before_the_marker_collision_goes() {
    let mut world = TestWorld::watching(|w| {
        u64::from(
            w.players.slots[0]
                .as_deref()
                .unwrap()
                .physics
                .gravity()
                .to_bits(),
        )
    });
    world.me().physics.set_gravity(5.0);
    talon_trot_knocked_enter(&mut world, ME);
    // the stand-in's hit reaction answers a gravity of 0
    assert_eq!(world.seen("disable_marker_collision"), 0);
}

#[test]
fn idle_enter_stops_the_speed_before_the_session_enters_the_shoes() {
    let mut world = TestWorld::watching(|w| {
        u64::from(
            w.players.slots[0]
                .as_deref()
                .unwrap()
                .physics
                .target_speed()
                .to_bits(),
        )
    });
    world.me().physics.set_target_speed(5.0);
    crate::actors::player::states::talon_trot::movement::talon_trot_idle_enter(&mut world, ME);
    assert_eq!(world.seen("enter_shoes_state"), 0);
}
