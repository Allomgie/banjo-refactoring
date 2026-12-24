//! The parts of the piranha schools the oracle's cases do not see: the kinds' tables, the state the
//! real animation start sets, and the data block's life.

use super::state::{GUARD, RETREAT, ROAM};
use super::test_world::TestWorld;
use super::{
    AGGRESSIVE_DATA, AGGRESSIVE_SCHOOL, Fish, PLAIN_DATA, PLAIN_SCHOOL, SCHOOL_HEARD, School,
    WIDE_DATA, WIDE_SCHOOL, chase, fill_school, maybe_give_up, on_remove, piranha_kinds,
    start_state,
};
use crate::kind::block;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::subsystems::physics::steps::Motion;

const SCHOOL: ActorIndex = ActorIndex(0);

#[test]
fn the_kinds_have_their_ids_descriptors_and_hooks() {
    let kinds = piranha_kinds::<TestWorld>();
    let named: Vec<_> = kinds.iter().map(|(id, entry)| (*id, entry.data)).collect();
    let schools = [
        (WIDE_SCHOOL, WIDE_DATA),
        (AGGRESSIVE_SCHOOL, AGGRESSIVE_DATA),
        (PLAIN_SCHOOL, PLAIN_DATA),
    ];
    assert_eq!(named, schools);
    for (_, kind) in &kinds {
        assert_eq!(kind.data.overlay.0, 458);
        let info = (kind.info)();
        assert!(info.update.is_some() && info.draw.is_some() && info.on_remove.is_some());
        assert!(info.first_update.is_some() && info.on_message.is_some());
        assert!(info.spawn.is_none(), "the standard constructor");
    }
}

#[test]
fn a_school_is_invisible_only_while_it_hides() {
    let mut world = TestWorld::new();
    let visible = |world: &TestWorld| world.framework.actors.get(SCHOOL).lifecycle.visible();
    start_state(&mut world, SCHOOL, GUARD);
    assert!(!visible(&world));
    start_state(&mut world, SCHOOL, ROAM);
    assert!(visible(&world));
}

#[test]
fn a_filled_school_keeps_its_place_and_gets_as_many_fish_as_it_counts() {
    let mut world = TestWorld::new();
    let place = Vec3::new(1000.0, 20.0, -500.0);
    let this = world.framework.actors.get_mut(SCHOOL);
    this.ids.set_kind_value(3);
    this.local_data[0].set(School {
        place,
        fish: vec![Fish::default(); 7],
        ..School::default()
    });
    fill_school(&mut world, SCHOOL);
    let school = block::<_, School>(&world, SCHOOL, 0);
    assert_eq!(school.fish.len(), 3);
    assert_eq!(school.place, place);
    let motion = world.framework.actors.get(SCHOOL).local.expect::<Motion>();
    assert_eq!(motion.anchor, Vec3::new(1100.0, 120.0, -400.0));
}

#[test]
fn a_school_that_leaves_forgets_its_fish_and_its_guard() {
    let mut world = TestWorld::new();
    let this = world.framework.actors.get_mut(SCHOOL);
    this.partner = Some(MarkerId(1));
    this.local_data[0].set(School::default());
    on_remove(&mut world, SCHOOL);
    let this = world.framework.actors.get(SCHOOL);
    assert!(this.partner.is_none() && this.local_data[0].get::<School>().is_none());
    assert_eq!(world.flags, [(SCHOOL_HEARD, 0)]);
}

#[test]
fn a_school_that_gives_up_swims_back_at_the_retreats_speed() {
    let mut world = TestWorld::new();
    let this = world.framework.actors.get_mut(SCHOOL);
    this.local_data[0].set(School::default());
    maybe_give_up(&mut world, SCHOOL);
    let this = world.framework.actors.get(SCHOOL);
    assert_eq!(this.territory.kind_state(), RETREAT.0);
    // Any other state's highest speed is 30.
    assert_eq!(this.local.expect::<Motion>().speed, 20.0);
}

#[test]
fn a_chasing_school_tends_to_its_speed_and_keeps_it() {
    for (before, after) in [(95.0, 100.0), (100.0, 100.0), (105.0, 100.0)] {
        let mut world = TestWorld::new();
        world.in_territory = true;
        world.framework.player_sense.present = 1;
        world.framework.player_sense.noticeable = 1;
        let this = world.framework.actors.get_mut(SCHOOL);
        this.local.or_default::<Motion>().speed = before;
        let far_away = 10_000.0;
        chase(&mut world, SCHOOL, &Vec3::ZERO, far_away, 0.0);
        let motion = world.framework.actors.get(SCHOOL).local.expect::<Motion>();
        assert_eq!(motion.speed, after);
    }
}
