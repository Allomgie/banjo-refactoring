//! Unit tests of the arena's platform: its whole way down and up, and its hooks.

use super::super::tests::{PART, TestWorld, part_world};
use super::*;

fn platform() -> TestWorld {
    let mut world = part_world(ArenaPropLocal::default());
    world.content.bosses.mingy_jongo.arena_prop.sound_point = Vec3::new(1.0, 2.0, 3.0);
    first_update(&mut world, PART);
    world.take();
    world
}

fn state(world: &TestWorld) -> AnimationIndex {
    AnimationIndex(state_of(world, PART))
}

fn count(world: &mut TestWorld, name: &str) -> usize {
    let calls = world.take();
    calls.iter().filter(|call| call.starts_with(name)).count()
}

#[test]
fn it_waits_out_of_sight_at_its_raised_place() {
    let mut world = platform();
    let prop = world.framework.actors.get(PART);
    assert_eq!(prop.position, Vec3::new(-130.0, 0.0, -430.0));
    assert!(!prop.lifecycle.visible());
    update(&mut world, PART);
    assert_eq!(state(&world), state::RAISED);
}

#[test]
fn it_slides_down_thuds_once_and_slides_up_again() {
    let mut world = platform();
    world.answer("progress_flag", &[1.0]);
    world.answer("frame_delta", &[0.0, 1.25, 1.25, 1.0]);
    update(&mut world, PART);
    assert_eq!(state(&world), state::LOWERING);
    assert!(world.framework.actors.get(PART).lifecycle.visible());
    update(&mut world, PART);
    update(&mut world, PART);
    let position = world.framework.actors.get(PART).position;
    assert_eq!(position, Vec3::new(-65.0, 0.0, -215.0));
    // The time of the move itself still belongs to it.
    update(&mut world, PART);
    assert_eq!(count(&mut world, "play_packed_positional_sound"), 0);
    update(&mut world, PART);
    assert_eq!(count(&mut world, "play_packed_positional_sound"), 1);
    assert_eq!(state(&world), state::LOWERED);
    let prop = world.framework.actors.get(PART);
    assert_eq!((prop.position, prop.timer), (Vec3::ZERO, 0.0));
    assert!(!prop.lifecycle.kind_latch_2());

    world.answer("progress_flag", &[1.0]);
    world.answer("frame_delta", &[0.0, 1.5, 2.0]);
    for _ in 0..3 {
        update(&mut world, PART);
    }
    let position = world.framework.actors.get(PART).position;
    assert_eq!(position, Vec3::new(-65.0, 0.0, -215.0));
    update(&mut world, PART);
    assert_eq!(state(&world), state::RAISED);
    assert!(!world.framework.actors.get(PART).lifecycle.visible());
}

#[test]
fn a_move_whose_thud_was_heard_arrives_in_silence() {
    let mut world = platform();
    enter_state(&mut world, PART, state::RAISING);
    let prop = world.framework.actors.get_mut(PART);
    prop.timer = 3.5;
    prop.lifecycle.set_kind_latch_2(false);
    update(&mut world, PART);
    assert_eq!(count(&mut world, "play_packed_positional_sound"), 0);
    assert_eq!(state(&world), state::RAISED);
}

#[test]
fn only_the_end_of_a_shot_is_answered() {
    let mut world = platform();
    assert_eq!(on_message(&mut world, PART, Message::SHOT_END, 0), 3);
    assert_eq!(on_message(&mut world, PART, Message::SHOT, 0), 0);
}

#[test]
fn the_hooks_are_the_platforms() {
    let mut world = platform();
    let info = info::<TestWorld>();
    info.alternative_update.expect("the path follower")(&mut world, PART);
    info.draw.expect("the standard draw")(&mut world, PART, &mut DisplayList::default());
    info.on_remove.expect("the removal")(&mut world, PART);
    assert_eq!(
        world.take(),
        [
            "follow_path ActorIndex(1)",
            "set_standard_draw ActorIndex(1)"
        ]
    );
}
