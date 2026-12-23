//! The parts of the stone dart gun the oracle's cases cannot reach.

use super::dart::{self, DART, DART_DATA};
use super::{STONE_DART_GUN, STONE_DART_GUN_DATA, fire_dart, first_update, stone_dart_gun_kinds};
use crate::actors::enemies::gargoyle::test_world::TestWorld;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::subsystems::physics::steps::Motion;

const ACTOR: ActorIndex = ActorIndex(0);

#[test]
fn the_kinds_have_their_ids_descriptors_and_hooks() {
    let kinds = stone_dart_gun_kinds::<TestWorld>();
    let named: Vec<_> = kinds.iter().map(|(id, entry)| (*id, entry.data)).collect();
    assert_eq!(
        named,
        [(STONE_DART_GUN, STONE_DART_GUN_DATA), (DART, DART_DATA)]
    );
    assert!(kinds.iter().all(|(_, kind)| kind.data.overlay.0 == 475));
    let hooks: Vec<_> = kinds
        .iter()
        .map(|(_, entry)| {
            let info = (entry.info)();
            assert!(info.spawn.is_none(), "the standard constructor");
            [
                info.update.is_some(),
                info.first_update.is_some(),
                info.on_message.is_some(),
                info.draw.is_some(),
            ]
        })
        .collect();
    assert_eq!(hooks, [[true, true, true, true], [true, true, true, false]]);
}

#[test]
#[should_panic(expected = "stone dart gun: dart spawn failed")]
fn a_dart_that_cannot_be_made_panics() {
    fire_dart(&mut TestWorld::new(), ACTOR);
}

#[test]
#[should_panic(expected = "stone dart gun: no base prop")]
fn a_gun_without_a_base_prop_panics() {
    first_update(&mut TestWorld::new(), ACTOR);
}

#[test]
fn the_search_for_a_missing_base_goes_on_at_the_origin() {
    let mut world = TestWorld::new();
    let search = std::panic::AssertUnwindSafe(|| first_update(&mut world, ACTOR));
    assert!(std::panic::catch_unwind(search).is_err());
    assert_eq!(world.searched, [Vec3::ZERO]);
}

#[test]
fn a_falling_dart_keeps_the_motion_its_steps_leave() {
    let mut world = TestWorld::new();
    let this = world.framework.actors.get_mut(ACTOR);
    this.territory.set_kind_state(dart::state::FALL.0);
    this.timer = 1.0;
    this.local.set(Motion::default());
    dart::update(&mut world, ACTOR);
    let this = world.framework.actors.get(ACTOR);
    assert_eq!(this.local.expect::<Motion>(), &TestWorld::MOVED);
}
