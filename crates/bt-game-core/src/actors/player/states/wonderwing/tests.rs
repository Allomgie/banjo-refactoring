//! Unit tests of the state tables: every getter hands out the four hooks the original's table names, in
//! the order exit, enter, update, interrupt (the interrupt of a thin hook is the named function of the
//! original's table). The world is a stand-in whose services are never called.

use super::*;
use crate::actors::player::states::talon_trot::test_world::{Hook, TestWorld, names_the_four};

#[test]
fn start_table_names_its_four_hooks() {
    names_the_four(
        wonderwing_start_hook::<TestWorld>,
        wonderwing_start_exit::<TestWorld> as Hook,
        wonderwing_start_enter::<TestWorld> as Hook,
        wonderwing_start_update::<TestWorld> as Hook,
        wonderwing_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn idle_table_names_its_four_hooks() {
    names_the_four(
        wonderwing_idle_hook::<TestWorld>,
        wonderwing_idle_exit::<TestWorld> as Hook,
        wonderwing_idle_enter::<TestWorld> as Hook,
        wonderwing_idle_update::<TestWorld> as Hook,
        wonderwing_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn walk_table_names_its_four_hooks() {
    names_the_four(
        wonderwing_walk_hook::<TestWorld>,
        wonderwing_walk_exit::<TestWorld> as Hook,
        wonderwing_walk_enter::<TestWorld> as Hook,
        wonderwing_walk_update::<TestWorld> as Hook,
        wonderwing_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn jump_table_names_its_four_hooks() {
    names_the_four(
        wonderwing_jump_hook::<TestWorld>,
        wonderwing_jump_exit::<TestWorld> as Hook,
        wonderwing_jump_enter::<TestWorld> as Hook,
        wonderwing_jump_update::<TestWorld> as Hook,
        wonderwing_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn end_table_names_its_four_hooks() {
    names_the_four(
        wonderwing_end_hook::<TestWorld>,
        wonderwing_end_exit::<TestWorld> as Hook,
        wonderwing_end_enter::<TestWorld> as Hook,
        wonderwing_end_update::<TestWorld> as Hook,
        wonderwing_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn drone_table_names_its_four_hooks() {
    names_the_four(
        wonderwing_drone_hook::<TestWorld>,
        wonderwing_drone_exit::<TestWorld> as Hook,
        wonderwing_drone_enter::<TestWorld> as Hook,
        wonderwing_drone_update::<TestWorld> as Hook,
        wonderwing_drone_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn rest_table_names_its_four_hooks() {
    names_the_four(
        wonderwing_rest_hook::<TestWorld>,
        wonderwing_rest_exit::<TestWorld> as Hook,
        wonderwing_rest_enter::<TestWorld> as Hook,
        wonderwing_rest_update::<TestWorld> as Hook,
        wonderwing_interrupt::<TestWorld> as Hook,
    );
}

#[test]
#[should_panic(expected = "internal error: entered unreachable code")]
fn drone_interrupt_asks_the_shared_drone_answer() {
    // the stand-in world's `drone_interrupt` stops the test: the hook reaches it
    wonderwing_drone_interrupt(&mut TestWorld::default(), PlayerSlot(0));
}

// The order of a service call and a write of the player's block cannot be seen by the oracle (its stubs
// record the call, not the block): the recording world reads what the services would see.

const ME: PlayerSlot = PlayerSlot(0);

fn word(world: &TestWorld, index: usize) -> u64 {
    u64::from(world.players.slots[0].as_deref().unwrap().scratch.words[index])
}

#[test]
fn light_update_stores_the_light_before_its_radii_are_set() {
    let mut world = TestWorld::watching(|w| word(w, 1));
    world.integer = 3;
    update_wonderwing_light(&mut world, ME);
    assert_eq!(world.seen("set_light_radii"), 3);
}

#[test]
fn start_enter_starts_the_music_before_the_light_is_cleared_and_the_squawk_after_it() {
    // the low word is the light, the high the camera's rotation right (the start switches it off after the squawk)
    let mut world = TestWorld::watching(|w| {
        let player = w.players.slots[0].as_deref().unwrap();
        (u64::from(player.action_input.enabled) << 32) | u64::from(player.scratch.words[1])
    });
    world.me().scratch.words[1] = 7;
    world.me().action_input.enabled = u32::MAX;
    wonderwing_start_enter(&mut world, ME);
    assert_eq!(world.seen("start_track") & 0xFFFF_FFFF, 7);
    assert_eq!(world.seen("play_squawk") & 0xFFFF_FFFF, 0);
    let rotation_on = world.seen("play_squawk") >> 32;
    assert_eq!(
        rotation_on,
        u64::from(u32::MAX),
        "the squawk comes before the camera's rotation is switched off"
    );
}

#[test]
fn start_exit_switches_the_rotation_on_before_the_session_ends() {
    let mut world = TestWorld::watching(|w| {
        u64::from(w.players.slots[0].as_deref().unwrap().action_input.enabled)
    });
    world.me().action_input.enabled = 0;
    wonderwing_start_exit(&mut world, ME);
    assert_ne!(world.seen("stop_track"), 0);
}

#[test]
fn walk_update_steps_before_the_stick_sets_the_speed() {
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
    wonderwing_walk_update(&mut world, ME);
    assert_eq!(
        world.seen_last("step_at_frame"),
        u64::from(5.0f32.to_bits())
    );
}

#[test]
fn jump_enter_plays_the_hop_before_the_phase_is_cleared() {
    let mut world = TestWorld::watching(|w| word(w, 0));
    world.me().scratch.words[0] = 7;
    wonderwing_jump_enter(&mut world, ME);
    assert_eq!(world.seen("play_hop_cycle"), 7);
}

#[test]
fn jump_update_enters_the_phase_2_before_the_footsteps_refresh() {
    let mut world = TestWorld::watching(|w| word(w, 0));
    world.answer_bool = true;
    world.me().scratch.words[0] = 1;
    wonderwing_jump_update(&mut world, ME);
    assert_eq!(world.seen("refresh_footsteps"), 2);
}

#[test]
fn jump_update_throws_the_sparkles_before_the_stick_sets_the_speed() {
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
    wonderwing_jump_update(&mut world, ME);
    assert_eq!(world.seen("spawn_particles"), u64::from(5.0f32.to_bits()));
}
