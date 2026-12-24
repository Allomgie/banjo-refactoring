//! Unit tests of the egg shot: the descriptor's hooks and its data block, a flight from the pod to the ground, and the guards.

use super::super::tests::{Call, PART, World, follows_its_path, install_sine_table, part_world};
use super::super::{SPIT, dragon};
use super::*;

/// An egg shot of a type with its block, in flight.
fn egg(egg_type: u32) -> World {
    let mut world = part_world(SPIT, Motion::default());
    let egg = world.framework.actors.get_mut(PART);
    egg.territory.set_kind_state(FLYING.0);
    egg.presentation.set_kind_index(egg_type);
    egg.local_data[EGG_BLOCK] = egg_block();
    world
}

#[test]
fn the_descriptor_holds_the_hooks_of_the_module() {
    let info = info::<World>();
    assert!(follows_its_path(&info));
    assert_eq!(info.handlers, None);
    let [Some(block), None] = info.data_blocks else {
        panic!("the egg shot has one block");
    };
    assert_eq!(*block().expect::<EggShot>(), EggShot::default());
}

#[test]
fn the_egg_leaves_the_pod_harmless_and_counted() {
    install_sine_table();
    let mut world = egg(egg_types::ICE);
    let sprites = &mut world.content.bosses.dragon_brothers.egg_shot.sprites;
    *sprites = [10, 11, 12, 13, 14, 15, 16, 17];
    first_update(&mut world, PART);
    let this = world.framework.actors.get(PART);
    assert_eq!((this.timer, this.scale), (HARMLESS_TIME, SCALE));
    let marker = this.marker.expect("a marker");
    assert_eq!(world.framework.markers.get(marker).model, 13);
    let dragon_at = dragon_of(&world, PART);
    assert_eq!(dragon(&world, dragon_at).eggs_in_flight, 1);
}

#[test]
fn the_egg_bursts_only_once_it_is_clear_of_the_pod() {
    let mut world = egg(egg_types::BLUE);
    world.hits = true;
    world.framework.actors.get_mut(PART).timer = HARMLESS_TIME;
    fly(&mut world, PART, HARMLESS_TIME);
    assert_eq!(world.calls, []);
    fly(&mut world, PART, HARMLESS_TIME);
    assert_eq!(world.calls, [Call::Burst(egg_types::BLUE as i32)]);
    assert!(world.framework.actors.get(PART).lifecycle.pending_delete());
}

#[test]
#[should_panic(expected = "the egg shot's marker has a prop")]
fn an_egg_without_a_prop_has_no_frame_to_show() {
    let mut world = egg(egg_types::BLUE);
    egg_mut(&mut world, PART).frame_count = 1;
    advance_frame(&mut world, PART);
}

#[test]
#[should_panic(expected = "conversion of NaN")]
fn an_egg_whose_sprite_has_no_frames_panics() {
    advance_frame(&mut egg(egg_types::BLUE), PART);
}
