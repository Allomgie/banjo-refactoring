//! The phial's flight and its trail as wholes, and what the oracle's cases cannot reach.

use super::super::test_world::{PART, TRAIL, TestWorld};
use super::{
    FLYING, PhialMotion, PhialTrail, TRAIL_CAPACITY, TrailSprite, add_trail_sprite, first_update,
    trail_draw, trail_on_message, trail_update, update,
};
use crate::actor_ids::{KLUNGO_PHIAL, KLUNGO_PHIAL_TRAIL};
use crate::kind::{block, local_mut};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::subsystems::physics::steps::Motion;
use bt_render::gfx::display_list::DisplayList;

/// The seconds of the flight, and the frame.
const FLIGHT_TIME: f32 = 2.0;
const DELTA: f32 = 0.01;

/// A world whose phial Klungo has just thrown from the origin of the map.
fn thrown() -> TestWorld {
    let mut world = TestWorld::new();
    world.time.set_delta(DELTA);
    world.target = Vec3::new(700.0, -130.0, 250.0);
    let phial = world.framework.actors.get_mut(PART);
    phial.timer = FLIGHT_TIME;
    phial.territory.set_kind_state(FLYING);
    *local_mut::<_, Motion>(&mut world, PART).flight_time() = FLIGHT_TIME;
    world
}

fn sprites(world: &TestWorld) -> &[TrailSprite] {
    &block::<_, PhialTrail>(world, TRAIL, 0).sprites
}

#[test]
fn a_thrown_phial_arrives_where_the_player_is_going_to_be() {
    let mut world = thrown();
    first_update(&mut world, PART);
    assert_eq!(world.lead, FLIGHT_TIME);
    let frames = (FLIGHT_TIME / DELTA).round() as usize;
    let mut highest = 0.0_f32;
    for _ in 0..frames {
        update(&mut world, PART);
        highest = highest.max(world.framework.actors.get(PART).position.y);
    }
    let Vec3 { x, y, z } = world.framework.actors.get(PART).position;
    let Vec3 {
        x: to_x,
        y: to_y,
        z: to_z,
    } = world.target;
    // The steps of a frame lose half a frame's fall each: the last is 8 units off.
    assert!((x - to_x).abs() < 1.0 && (z - to_z).abs() < 1.0, "{x} {z}");
    assert!((y - to_y).abs() < 10.0, "{y}");
    assert!(highest > 100.0, "it is thrown up: {highest}");
}

#[test]
fn only_the_first_phial_asks_for_a_trail() {
    let mut world = thrown();
    first_update(&mut world, PART);
    assert_eq!(world.spawned, [KLUNGO_PHIAL_TRAIL]);
    let trail = world.framework.actors.get_mut(TRAIL);
    trail.ids.set_actor_id(KLUNGO_PHIAL_TRAIL);
    first_update(&mut world, PART);
    assert_eq!(world.spawned, [KLUNGO_PHIAL_TRAIL], "there is one now");
}

#[test]
fn a_flying_phial_leaves_sprites_that_the_trail_draws_until_they_are_gone() {
    let mut world = thrown();
    world
        .framework
        .actors
        .get_mut(PART)
        .ids
        .set_actor_id(KLUNGO_PHIAL);
    let trail = world.framework.actors.get_mut(TRAIL);
    trail.ids.set_actor_id(KLUNGO_PHIAL_TRAIL);
    first_update(&mut world, PART);
    update(&mut world, PART);
    let place = world.framework.actors.get(PART).position;
    assert_eq!(sprites(&world).len(), 1);
    trail_draw(&mut world, TRAIL, &mut DisplayList::default());
    assert_eq!(world.drawn, [(0, place)]);
    // Dismissed, the trail stays until the sprite has run through its frames.
    assert_eq!(trail_on_message(&mut world, TRAIL, Message::DISMISS, 0), 1);
    let is_gone = |world: &TestWorld| world.framework.actors.get(TRAIL).lifecycle.pending_delete();
    trail_update(&mut world, TRAIL);
    assert!(!is_gone(&world));
    for _ in 0..1000 {
        trail_update(&mut world, TRAIL);
    }
    assert!(sprites(&world).is_empty() && is_gone(&world));
}

#[test]
fn a_full_trail_takes_no_sprite() {
    let mut world = TestWorld::new();
    let point = Vec3::new(1.0, 2.0, 3.0);
    for _ in 0..TRAIL_CAPACITY {
        assert!(add_trail_sprite(&mut world, TRAIL, &point, 0.5));
    }
    assert!(!add_trail_sprite(&mut world, TRAIL, &point, 0.5));
    assert_eq!(sprites(&world).len(), TRAIL_CAPACITY);
}

#[test]
#[should_panic(expected = "the phial has a marker")]
fn a_phial_without_a_marker_leaves_no_sprite() {
    let mut world = thrown();
    let trail = world.framework.actors.get_mut(TRAIL);
    trail.ids.set_actor_id(KLUNGO_PHIAL_TRAIL);
    first_update(&mut world, PART);
    world.framework.actors.get_mut(PART).marker = None;
    update(&mut world, PART);
}
