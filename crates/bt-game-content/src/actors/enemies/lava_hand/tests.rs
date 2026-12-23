//! The parts of the lava hand and its flames the oracle's cases cannot reach.

use super::flame::{self, FLAME, FLAME_DATA, INNER_FLAME_MODEL, OUTER_FLAME_MODEL};
use super::state::SWIPE_LEFT;
use super::test_world::TestWorld;
use super::{
    LAVA_HAND, LAVA_HAND_DATA, LavaHandLocal, PALM_BONE, lava_hand_kinds, on_message, throw_flame,
    update_light,
};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;

const HAND: ActorIndex = ActorIndex(0);
const OUTER: ActorIndex = ActorIndex(1);
const INNER: ActorIndex = ActorIndex(2);
const POINT: Vec3 = Vec3::new(1.0, 2.0, 3.0);

#[test]
fn the_kinds_have_their_ids_descriptors_and_hooks() {
    let kinds = lava_hand_kinds::<TestWorld>();
    let named: Vec<_> = kinds.iter().map(|(id, entry)| (*id, entry.data)).collect();
    assert_eq!(named, [(LAVA_HAND, LAVA_HAND_DATA), (FLAME, FLAME_DATA)]);
    assert!(kinds.iter().all(|(_, kind)| kind.data.overlay.0 == 591));
    let hooks: Vec<_> = kinds
        .iter()
        .map(|(_, entry)| {
            let info = (entry.info)();
            assert!(info.spawn.is_none(), "the standard constructor");
            [
                info.update.is_some(),
                info.draw.is_some(),
                info.first_update.is_some(),
                info.on_message.is_some(),
            ]
        })
        .collect();
    assert_eq!(hooks, [[true; 4], [true, true, false, false]]);
}

#[test]
fn a_flame_draws_nothing_by_itself() {
    let mut world = TestWorld::new();
    let draw = flame::info::<TestWorld>().draw.expect("a draw");
    draw(&mut world, OUTER, &mut DisplayList::default());
    assert!(world.drawn.is_empty());
}

#[test]
fn the_flames_and_their_hand_are_linked() {
    let mut world = TestWorld::new();
    world.spawns = vec![INNER, OUTER];
    let hand = world.framework.actors.get_mut(HAND);
    hand.activity.set_radius(500);
    assert_eq!(on_message(&mut world, HAND, Message::AFTER_LOOP, 0), 1);
    let partner = |actor| world.framework.actors.get(actor).partner;
    assert_eq!(partner(HAND), Some(MarkerId(1)));
    assert_eq!(partner(OUTER), Some(MarkerId(0)));
    assert_eq!(partner(INNER), Some(MarkerId(0)));
    let models = [(OUTER, OUTER_FLAME_MODEL), (INNER, INNER_FLAME_MODEL)];
    assert_eq!(world.models, models);
    let radius = |actor| world.framework.actors.get(actor).activity.radius();
    assert_eq!([OUTER, INNER].map(radius), [0, 500]);
}

#[test]
#[should_panic(expected = "lava hand: first flame spawn failed")]
fn a_first_flame_that_cannot_be_made_panics() {
    on_message(&mut TestWorld::new(), HAND, Message::AFTER_LOOP, 0);
}

#[test]
#[should_panic(expected = "lava hand: second flame spawn failed")]
fn a_second_flame_that_cannot_be_made_panics() {
    let mut world = TestWorld::new();
    world.spawns = vec![OUTER];
    on_message(&mut world, HAND, Message::AFTER_LOOP, 0);
}

#[test]
#[should_panic(expected = "a flame has a lava hand")]
fn a_flame_without_a_hand_panics() {
    flame::update(&mut TestWorld::new(), OUTER);
}

#[test]
fn the_draw_behind_the_last_bone_throws_no_flame() {
    let mut world = TestWorld::new();
    world.content.enemies.lava_hand.burn_bones = [7; 12];
    world.bone = Some((7, POINT));
    let hand = world.framework.actors.get_mut(HAND);
    hand.activity.set_drawn_this_frame(true);
    for (drawn, thrown) in [(11, 1), (12, 1)] {
        world.drawn_bone = drawn;
        throw_flame(&mut world, HAND);
        assert_eq!(world.thrown, thrown);
    }
}

#[test]
fn a_light_without_its_bone_stays_and_keeps_its_radii() {
    let mut world = TestWorld::new();
    let hand = world.framework.actors.get_mut(HAND);
    hand.territory.set_kind_state(SWIPE_LEFT.0);
    hand.local.set(LavaHandLocal {
        light: Some(LightId(3)),
        inner_radius: 15.0,
        outer_radius: 30.0,
        ..LavaHandLocal::default()
    });
    update_light(&mut world, HAND);
    assert!(world.light_points.is_empty());
    assert_eq!(world.light_radii, [15.0, 30.0]);
    world.bone = Some((PALM_BONE, POINT));
    update_light(&mut world, HAND);
    assert_eq!(world.light_points, [POINT]);
}

#[test]
fn a_flame_is_drawn_at_the_bones_its_hand_has() {
    let mut world = TestWorld::new();
    let flame = world.framework.actors.get_mut(OUTER);
    flame.partner = Some(MarkerId(0));
    world.framework.markers.get_mut(MarkerId(1)).model = OUTER_FLAME_MODEL;
    world.bone = Some((0x2A, POINT));
    flame::draw_on_hand(&mut world, OUTER, &mut DisplayList::default());
    assert_eq!(world.drawn, [POINT]);
    let flame = world.framework.actors.get(OUTER);
    assert!(flame.activity.drawn_this_frame());
}
