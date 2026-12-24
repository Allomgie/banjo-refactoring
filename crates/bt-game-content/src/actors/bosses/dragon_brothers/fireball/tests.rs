//! Unit tests of the fireball: the descriptor's hooks, which brother has which content, and a reply register without an exploder.

use super::super::SPIT;
use super::super::tests::{Call, PART, World, follows_its_path, part_world};
use super::*;
use bt_game_core::actors::framework::world::SoundScriptRef;

/// A ball in flight whose brothers' contents are all different.
fn ball(is_ice: bool) -> World {
    let mut world = part_world(SPIT, Motion::default());
    let content = |first: u16| BallData {
        impact_sound: SoundScriptRef(first),
        flight_sound: SoundScriptRef(first + 1),
        trail: ParticleScriptRef(first),
        burst: ParticleScriptRef(first + 1),
    };
    let data = &mut world.content.bosses.dragon_brothers.fireball;
    data.fire = content(10);
    data.ice = content(20);
    data.ice_flakes = ParticleScriptRef(30);
    let ball = world.framework.actors.get_mut(PART);
    ball.territory.set_kind_state(FLYING.0);
    ball.presentation.set_presentation_bit_8(is_ice);
    ball.position = Vec3::new(1.0, 2.0, 3.0);
    world
}

#[test]
fn the_descriptor_holds_the_hooks_of_the_module() {
    let info = info::<World>();
    assert!(follows_its_path(&info));
    assert_eq!(info.handlers, Some(HandlersRef::CONTACT_ONLY));
}

#[test]
fn the_ball_leaves_its_brothers_trail_and_is_heard_once() {
    let at = Vec3::new(1.0, 2.0, 3.0);
    for (is_ice, first, trail) in [(false, 10, vec![10]), (true, 20, vec![20, 30])] {
        let mut world = ball(is_ice);
        world.framework.actors.get_mut(PART).timer = HEARD_FROM + 0.1;
        let trail: Vec<Call> = trail
            .into_iter()
            .map(|script| Call::Particles(at, ParticleScriptRef(script)))
            .collect();
        update(&mut world, PART);
        let (sound, particles) = world.calls.split_last().expect("calls");
        assert_eq!(*sound, Call::Sound(at, SoundScriptRef(first + 1)));
        assert_eq!(particles, trail);
        world.calls.clear();
        update(&mut world, PART);
        assert_eq!(world.calls, trail);
    }
}

#[test]
fn the_ball_bursts_on_what_it_hits() {
    let mut world = ball(false);
    world.hits = true;
    update(&mut world, PART);
    let at = Vec3::new(1.0, 2.0, 3.0);
    let expected = [Call::Explode(PART), Call::Sound(at, SoundScriptRef(10))];
    assert_eq!(world.calls, expected);
}

#[test]
#[should_panic(expected = "the reply register names the fireball's exploder")]
fn an_explosion_without_an_exploder_panics() {
    on_message(&mut ball(false), PART, Message::EXPLODED, 0);
}
