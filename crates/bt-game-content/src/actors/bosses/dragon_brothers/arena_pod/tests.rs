//! Unit tests of the pods: the descriptor's hooks, the way through the states (the oracle's stub of the animation leaves the state as
//! it is), and an egg shot that is not spawned.

use super::super::tests::{Call, PART, World, follows_its_path, install_sine_table, part_world};
use super::super::{HIDDEN, SPIT};
use super::*;
use bt_game_core::actors::framework::markers::MarkerId;

const HOME: f32 = 100.0;

/// A pod in a state, at a height, beside a dragon that fights.
fn pod(state: AnimationIndex, height: f32) -> World {
    let mut world = part_world(
        SPIT,
        ArenaPodLocal {
            home: Vec3::new(0.0, HOME, 0.0),
            speed: 0.0,
        },
    );
    let pod = world.framework.actors.get_mut(PART);
    pod.position.y = height;
    pod.territory.set_kind_state(state.0);
    world
}

fn collidable(world: &World) -> bool {
    let pod = world.framework.actors.get(PART).marker.expect("a marker");
    world.framework.markers.get(pod).packed.collidable()
}

#[test]
fn the_descriptor_holds_the_hooks_of_the_module() {
    let info = info::<World>();
    assert!(follows_its_path(&info));
    assert_eq!(info.handlers, Some(HandlersRef::DAMAGEABLE));
    let hook = |hook: Option<fn(&mut World, ActorIndex)>| hook.map(|hook| hook as usize);
    let own = |hook: fn(&mut World, ActorIndex)| Some(hook as usize);
    assert_eq!(hook(info.update), own(update::<World>));
    assert_eq!(hook(info.first_update), own(first_update::<World>));
}

#[test]
fn only_an_open_pod_can_be_hit() {
    let mut world = pod(OPENING, HOME);
    set_state(&mut world, PART, OPEN);
    assert!(collidable(&world));
    set_state(&mut world, PART, THROWING);
    assert!(!collidable(&world));
}

#[test]
fn a_state_begins_with_its_speed_and_its_time() {
    let mut world = pod(LOWERED, HOME);
    for (state, speed) in [
        (RISING, RISE_SPEED),
        (SINKING, SINK_SPEED),
        (HIDING, SINK_SPEED),
    ] {
        local_mut::<World, ArenaPodLocal>(&mut world, PART).speed = 0.0;
        set_state(&mut world, PART, state);
        assert_eq!(local::<World, ArenaPodLocal>(&world, PART).speed, speed);
    }
    world.framework.actors.get_mut(PART).timer = 3.0;
    set_state(&mut world, PART, OPEN);
    assert_eq!(world.framework.actors.get(PART).timer, 3.0);
    set_state(&mut world, PART, THROWING);
    assert_eq!(world.framework.actors.get(PART).timer, 0.0);
}

#[test]
fn a_raised_pod_rises_to_its_home_and_opens_there() {
    let mut world = pod(LOWERED, HOME - LOWERED_DEPTH);
    world.delta = 0.1;
    let dragon = dragon_of(&world, PART);
    dragon_mut(&mut world, dragon).pod_commands[0] = PodCommand::RAISED;
    update(&mut world, PART);
    assert_eq!(state(&world, PART), RISING);
    let mut frames = 0;
    while state(&world, PART) == RISING {
        update(&mut world, PART);
        frames += 1;
        assert!(frames < 100, "the pod arrives");
    }
    assert_eq!(state(&world, PART), OPENING);
    assert!(position(&world, PART).y >= HOME);
}

#[test]
fn a_pod_takes_three_eggs() {
    let mut world = pod(OPEN, HOME);
    let dragon_at = dragon_of(&world, PART);
    for eggs in [1, 2, 3, 3] {
        egg_landed(&mut world, PART, BEFORE_FIRST_EGG + 2);
        let dragon = dragon(&world, dragon_at);
        assert_eq!((dragon.eggs_at_pod[0], dragon.last_egg_type), (eggs, 2));
    }
    // A dragon that does not fight has them closed.
    let mut world = part_world(HIDDEN, ArenaPodLocal::default());
    let pod = world.framework.actors.get_mut(PART);
    pod.territory.set_kind_state(OPEN.0);
    egg_landed(&mut world, PART, BEFORE_FIRST_EGG + 2);
    assert_eq!(state(&world, PART), OPEN);
}

#[test]
#[should_panic(expected = "the pod's egg shot is spawned")]
fn a_pod_whose_egg_shot_is_not_spawned_panics() {
    install_sine_table();
    on_message(&mut pod(THROWING, HOME), PART, Message::AFTER_LOOP, 0);
}

#[test]
fn a_raised_pod_shows_its_inside() {
    let mut world = pod(OPEN, HOME);
    for (raised, shown) in [(false, 0), (true, 1)] {
        let pod = world.framework.actors.get_mut(PART);
        pod.lifecycle.set_kind_latch(raised);
        world.calls.clear();
        draw(&mut world, PART, &mut DisplayList::default());
        assert_eq!(world.calls, [Call::SetPart(1, shown), Call::Draw(PART)]);
    }
    assert_eq!(world.framework.actors.get(PART).marker, Some(MarkerId(5)));
}
