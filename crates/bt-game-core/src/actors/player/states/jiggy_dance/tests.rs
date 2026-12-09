//! Unit tests of the dances: every getter hands out the four hooks the original's table names, in the order
//! exit, enter, update, interrupt (a table with two hooks swapped fails); and the behaviours the oracle
//! cannot tell apart with a stub that answers alike.

use super::*;
use crate::actors::player::states::ride::test_world::{Hook, SLOT, TestWorld, names_the_four};

#[test]
fn held_table_names_its_four_hooks() {
    names_the_four(
        jiggy_dance_held_hook::<TestWorld>,
        jiggy_dance_held_exit::<TestWorld> as Hook,
        jiggy_dance_held_enter::<TestWorld> as Hook,
        jiggy_dance_held_update::<TestWorld> as Hook,
        jiggy_dance_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn second_table_names_its_four_hooks() {
    names_the_four(
        jiggy_dance_hook::<TestWorld>,
        jiggy_dance_exit::<TestWorld> as Hook,
        jiggy_dance_enter::<TestWorld> as Hook,
        jiggy_dance_update::<TestWorld> as Hook,
        jiggy_dance_interrupt::<TestWorld> as Hook,
    );
}

fn dancing_with(world: &mut TestWorld, word: i32) {
    world.me().common.set_dance_jiggy(word);
}

#[test]
fn the_jiggy_is_the_marker_after_the_stored_number() {
    let mut world = TestWorld::new();
    dancing_with(&mut world, 7);
    cancel_jiggy_dance(&mut world, SLOT);
    assert!(world.calls("actor_of_marker")[0].contains("MarkerId(6)"));
    assert_eq!(world.calls("signal_jiggy_dance").len(), 1);
    assert!(world.calls("signal_jiggy_dance")[0].ends_with("5)"));
    assert_eq!(world.me().common.dance_jiggy(), 0);
}

#[test]
fn without_a_jiggy_the_cancel_does_nothing() {
    let mut world = TestWorld::new();
    cancel_jiggy_dance(&mut world, SLOT);
    assert!(world.log.is_empty());
}

#[test]
fn the_follow_up_goes_on_only_with_a_jiggy() {
    let mut world = TestWorld::new();
    follow_jiggy_dance(&mut world, 0);
    assert!(world.calls("signal_jiggy_dance").is_empty());
    dancing_with(&mut world, 1);
    follow_jiggy_dance(&mut world, 0);
    assert!(world.calls("signal_jiggy_dance")[0].ends_with("4)"));
}

#[test]
fn the_held_enter_signals_the_start_and_counts_from_zero() {
    let mut world = TestWorld::new();
    dancing_with(&mut world, 3);
    world.me().scratch.words[0] = 9;
    world.set("collected_in_world", 2);
    jiggy_dance_held_enter(&mut world, SLOT);
    assert!(world.calls("signal_jiggy_dance")[0].ends_with("1)"));
    assert_eq!(world.me().scratch.words[0], 0);
    assert_eq!(world.me().scratch.words[1], 1);
    assert_eq!(
        world.calls("collected_in_world"),
        ["collected_in_world(1, 0)"]
    );
}

#[test]
fn a_world_without_a_collected_jiggy_ends_in_the_standing_state() {
    let mut world = TestWorld::new();
    dancing_with(&mut world, 3);
    jiggy_dance_held_enter(&mut world, SLOT);
    assert_eq!(world.me().scratch.words[1], 0);
}

#[test]
fn the_dances_answer_one_interrupt_as_a_state_and_defer_the_rest() {
    let mut world = TestWorld::new();
    world.me().state.interrupt = 0x26;
    jiggy_dance_interrupt(&mut world, SLOT);
    assert_eq!(world.calls("answer_interrupt(").len(), 1);
    assert!(world.calls("answer_interrupt_later").is_empty());
    world.me().state.interrupt = 0x27;
    jiggy_dance_interrupt(&mut world, SLOT);
    assert_eq!(world.calls("answer_interrupt_later").len(), 1);
}

#[test]
fn the_second_dance_knows_whether_the_held_one_came_before() {
    let mut world = TestWorld::new();
    world.me().state.previous = PlayerStateId::JIGGY_DANCE_HELD;
    jiggy_dance_enter(&mut world, SLOT);
    assert_eq!(world.me().scratch.words[2], 1);
    world.me().state.previous = PlayerStateId(1);
    jiggy_dance_enter(&mut world, SLOT);
    assert_eq!(world.me().scratch.words[2], 0);
}

#[test]
fn both_exits_hand_the_marker_back_and_close_the_letterbox() {
    for exit in [
        jiggy_dance_exit::<TestWorld>,
        jiggy_dance_held_exit::<TestWorld>,
    ] {
        let mut world = TestWorld::new();
        exit(&mut world, SLOT);
        assert_eq!(world.calls("enable_marker_collision").len(), 1);
        assert_eq!(world.calls("start_letterbox_closing").len(), 1);
        assert_eq!(world.calls("clear_forced_camera").len(), 1);
    }
}

#[test]
fn only_the_held_state_is_held() {
    assert!(is_jiggy_dance_held(PlayerStateId::JIGGY_DANCE_HELD));
    assert!(!is_jiggy_dance_held(PlayerStateId::JIGGY_DANCE));
}
