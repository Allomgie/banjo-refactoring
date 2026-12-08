//! Unit tests of the state tables: every getter hands out the four hooks the original's table names, in
//! the order exit, enter, update, interrupt (the interrupt of a thin hook is the named function of the
//! original's table). The world is a stand-in whose services are never called.

use super::*;
use crate::actors::player::states::talon_trot::test_world::{Hook, TestWorld, names_the_four};

#[test]
fn springy_step_jump_table_names_its_four_hooks() {
    names_the_four(
        springy_step_jump_hook::<TestWorld>,
        springy_step_jump_exit::<TestWorld> as Hook,
        springy_step_jump_enter::<TestWorld> as Hook,
        springy_step_jump_update::<TestWorld> as Hook,
        springy_step_jump_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn claw_clamber_jump_table_names_its_four_hooks() {
    names_the_four(
        claw_clamber_jump_hook::<TestWorld>,
        claw_clamber_jump_exit::<TestWorld> as Hook,
        claw_clamber_jump_enter::<TestWorld> as Hook,
        claw_clamber_jump_update::<TestWorld> as Hook,
        crate::actors::player::states::talon_trot::talon_trot_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn claw_clamber_walk_table_names_its_four_hooks() {
    names_the_four(
        claw_clamber_walk_hook::<TestWorld>,
        claw_clamber_walk_exit::<TestWorld> as Hook,
        claw_clamber_walk_enter::<TestWorld> as Hook,
        claw_clamber_walk_update::<TestWorld> as Hook,
        crate::actors::player::states::talon_trot::talon_trot_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn claw_clamber_idle_table_names_its_four_hooks() {
    names_the_four(
        claw_clamber_idle_hook::<TestWorld>,
        claw_clamber_idle_exit::<TestWorld> as Hook,
        claw_clamber_idle_enter::<TestWorld> as Hook,
        claw_clamber_idle_update::<TestWorld> as Hook,
        crate::actors::player::states::talon_trot::talon_trot_interrupt::<TestWorld> as Hook,
    );
}

#[test]
#[should_panic(expected = "internal error: entered unreachable code")]
fn springy_step_jump_interrupt_asks_the_shared_answer() {
    // the stand-in world's `answer_interrupt` stops the test: the hook reaches it
    springy_step_jump_interrupt(&mut TestWorld::default(), PlayerSlot(0));
}

// The order of a service call and a write of the player's block cannot be seen by the oracle (its stubs
// record the call, not the block): the recording world reads what the services would see.

const ME: PlayerSlot = PlayerSlot(0);

fn word(world: &TestWorld, index: usize) -> u64 {
    u64::from(world.players.slots[0].as_deref().unwrap().scratch.words[index])
}

#[test]
fn springy_enter_mutes_the_alarm_before_the_phase_word_is_cleared() {
    let mut world = TestWorld::watching(|w| word(w, 0));
    world.me().scratch.words[0] = 7;
    springy_step_jump_enter(&mut world, ME);
    assert_eq!(world.seen("set_alarm_muted"), 7);
}

#[test]
fn clamber_jump_enter_runs_the_session_before_the_phase_word_is_cleared() {
    let mut world = TestWorld::watching(|w| word(w, 0));
    world.me().scratch.words[0] = 7;
    claw_clamber_jump_enter(&mut world, ME);
    assert_eq!(world.seen("enter_shoes_state"), 7);
}

#[test]
fn clamber_phase_4_refreshes_the_footsteps_before_the_end_is_set() {
    let mut world = TestWorld::watching(|w| {
        u64::from(
            w.players.slots[0]
                .as_deref()
                .unwrap()
                .animation
                .controller()
                .subrange()
                .1
                .to_bits(),
        )
    });
    world.me().animation.controller_mut().set_subrange(0.0, 0.5);
    set_clamber_jump_phase(&mut world, ME, 4);
    assert_eq!(world.seen("refresh_footsteps"), u64::from(0.5f32.to_bits()));
}

#[test]
fn clamber_session_enter_enters_the_wall_walk_before_the_wall_flag_and_the_shadow_after_it() {
    let mut world = TestWorld::watching(|w| word(w, 1));
    world.me().scratch.words[1] = 7;
    enter_claw_clamber_session(&mut world, ME);
    assert_eq!(world.seen("enter_wall_walk"), 7);
    assert_eq!(world.seen("set_shadow_enabled"), 1);
}

#[test]
fn clamber_session_leave_leaves_the_wall_walk_before_the_wall_flag_and_the_shadow_after_it() {
    let mut world = TestWorld::watching(|w| word(w, 1));
    world.me().scratch.words[1] = 7;
    leave_claw_clamber_session(&mut world, ME);
    assert_eq!(world.seen("leave_wall_walk"), 7);
    assert_eq!(world.seen("set_shadow_enabled"), 0);
}

#[test]
fn clamber_walk_update_switches_the_animation_before_the_wall_walk_updates() {
    let mut world = TestWorld::watching(|w| {
        w.players.slots[0]
            .as_deref()
            .unwrap()
            .animation
            .controller()
            .animation_index() as u64
    });
    world.me().animation.controller_mut().set_animation_index(7);
    claw_clamber_walk_update(&mut world, ME);
    let walk = walk_animation(&world, ME);
    assert_ne!(walk, 7);
    assert_eq!(world.seen("update_wall_walk"), walk as u64);
}
