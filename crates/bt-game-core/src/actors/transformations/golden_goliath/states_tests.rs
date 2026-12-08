//! Unit tests of the Golden Goliath's states: the hook rows (each pointer against the named function), the phase
//! enums, the countdown and what the oracle's decoded cases do not decide by themselves.

use super::test_world::{Hook, TestWorld, names_the_four};
use super::*;

#[test]
fn the_jump_phases_are_zero_to_five() {
    use GoliathJumpPhase::*;
    for (number, phase) in [
        (0, Ended),
        (1, Crouch),
        (2, Rising),
        (3, Falling),
        (4, Stomp),
        (5, Landed),
    ] {
        assert_eq!(GoliathJumpPhase::of(number), Some(phase));
        assert_eq!(phase as u8, number);
    }
    assert_eq!(GoliathJumpPhase::of(6), None);
    assert_eq!(GoliathJumpPhase::of(0xFF), None);
}

#[test]
fn the_timeout_phases_are_one_to_three() {
    use GoliathTimeoutPhase::*;
    for (number, phase) in [(1, Dialog), (2, Farewell), (3, End)] {
        assert_eq!(GoliathTimeoutPhase::of(number), Some(phase));
        assert_eq!(phase as u8, number);
    }
    assert_eq!(GoliathTimeoutPhase::of(0), None);
    assert_eq!(GoliathTimeoutPhase::of(4), None);
}

#[test]
fn the_rows_name_each_states_own_functions() {
    let answer: Hook = answer_interrupt_hook::<TestWorld>;
    names_the_four(
        drone_hook::<TestWorld>,
        drone_exit::<TestWorld>,
        drone_enter::<TestWorld>,
        drone_update::<TestWorld>,
        drone_interrupt_hook::<TestWorld>,
    );
    names_the_four(
        jump_hook::<TestWorld>,
        jump_exit::<TestWorld>,
        jump_enter::<TestWorld>,
        jump_update::<TestWorld>,
        answer,
    );
    names_the_four(
        kick_hook::<TestWorld>,
        kick_exit::<TestWorld>,
        kick_enter::<TestWorld>,
        kick_update::<TestWorld>,
        answer,
    );
    names_the_four(
        rest_hook::<TestWorld>,
        rest_exit::<TestWorld>,
        rest_enter::<TestWorld>,
        rest_update::<TestWorld>,
        answer,
    );
    names_the_four(
        timeout_hook::<TestWorld>,
        timeout_exit::<TestWorld>,
        timeout_enter::<TestWorld>,
        timeout_update::<TestWorld>,
        timeout_interrupt::<TestWorld>,
    );
    names_the_four(
        return_hook::<TestWorld>,
        return_exit::<TestWorld>,
        return_enter::<TestWorld>,
        return_update::<TestWorld>,
        answer,
    );
    names_the_four(
        idle_hook::<TestWorld>,
        idle_exit::<TestWorld>,
        idle_enter::<TestWorld>,
        idle_update::<TestWorld>,
        answer,
    );
    names_the_four(
        walk_hook::<TestWorld>,
        walk_exit::<TestWorld>,
        walk_enter::<TestWorld>,
        walk_update::<TestWorld>,
        answer,
    );
}

#[test]
fn the_states_have_their_table_ids() {
    for (state, id) in [
        (PlayerStateId::GOLDEN_GOLIATH_DRONE, 0xFE),
        (PlayerStateId::GOLDEN_GOLIATH_JUMP, 0xFB),
        (PlayerStateId::GOLDEN_GOLIATH_KICK, 0xFC),
        (PlayerStateId::GOLDEN_GOLIATH_REST, 0x70),
        (PlayerStateId::GOLDEN_GOLIATH_TIMEOUT, 0xFD),
        (PlayerStateId::GOLDEN_GOLIATH_RETURN, 0xF8),
        (PlayerStateId::GOLDEN_GOLIATH_IDLE, 0xF9),
        (PlayerStateId::GOLDEN_GOLIATH_WALK, 0xFA),
    ] {
        assert_eq!(state.0, id);
    }
}

/// A world with the player of slot 0, the roar button pressed (the jump button not: one stub answers both in the
/// oracle, so only a test can separate the two), and the statue's last signal at the current frame or not.
fn roar_pressed(signal_this_frame: bool) -> TestWorld {
    let mut world = TestWorld::watching(|_| 0);
    world.pressed = vec![ROAR_BUTTON];
    world.frames = bt_core::time::FrameCounter::from_frames(1234);
    *statue_frame_mut(&mut world.me().scratch) = if signal_this_frame { 1234 } else { 1233 };
    world
}

#[test]
fn the_idle_answers_the_roar_with_the_return_when_the_statue_signalled_this_frame_and_with_the_kick_otherwise()
 {
    let mut world = roar_pressed(true);
    idle_update(&mut world, PlayerSlot(0));
    assert_eq!(world.states_set, [PlayerStateId::GOLDEN_GOLIATH_RETURN]);
    let mut world = roar_pressed(false);
    idle_update(&mut world, PlayerSlot(0));
    assert_eq!(world.states_set, [PlayerStateId::GOLDEN_GOLIATH_KICK]);
}

#[test]
fn the_walk_answers_the_roar_with_the_return_when_the_statue_signalled_this_frame_and_with_the_kick_otherwise()
 {
    let mut world = roar_pressed(true);
    walk_update(&mut world, PlayerSlot(0));
    assert_eq!(world.states_set, [PlayerStateId::GOLDEN_GOLIATH_RETURN]);
    let mut world = roar_pressed(false);
    walk_update(&mut world, PlayerSlot(0));
    assert_eq!(world.states_set, [PlayerStateId::GOLDEN_GOLIATH_KICK]);
}

#[test]
fn the_jump_button_wins_over_the_roar() {
    let mut world = roar_pressed(true);
    world.pressed.push(JUMP_BUTTON);
    idle_update(&mut world, PlayerSlot(0));
    assert_eq!(world.states_set, [PlayerStateId::GOLDEN_GOLIATH_JUMP]);
}
