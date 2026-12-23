//! The parts of the boxing glove and its base the oracle's cases cannot reach.

use super::base::{BASE, BASE_DATA};
use super::test_world::TestWorld;
use super::{
    AvoidedSpheres, BOXING_GLOVE, BOXING_GLOVE_DATA, OVERLAY, boxing_glove_kinds, enter_state,
    first_update, info, remove_if_done, state,
};
use bt_game_core::actors::framework::array::ActorIndex;

const GLOVE: ActorIndex = ActorIndex(0);

#[test]
fn the_kinds_have_their_ids_descriptors_and_hooks() {
    let kinds = boxing_glove_kinds::<TestWorld>();
    let named: Vec<_> = kinds.iter().map(|(id, kind)| (*id, kind.data)).collect();
    assert_eq!(
        named,
        [(BOXING_GLOVE, BOXING_GLOVE_DATA), (BASE, BASE_DATA)]
    );
    assert_eq!(OVERLAY, 241);
    for (_, kind) in kinds {
        let info = (kind.info)();
        assert_eq!(kind.data.overlay.0, OVERLAY);
        assert!(info.spawn.is_none(), "the standard constructor");
        assert!(info.update.is_some() && info.first_update.is_some());
        assert!(info.draw.is_none() && info.on_message.is_none());
    }
}

#[test]
fn the_constructor_makes_the_glove_empty_spheres() {
    let [Some(avoided), None] = info::<TestWorld>().data_blocks else {
        panic!("one data block");
    };
    assert_eq!(avoided().expect::<AvoidedSpheres>(), &Default::default());
}

#[test]
#[should_panic(expected = "boxing glove: no base")]
fn a_glove_without_a_base_in_the_map_panics() {
    first_update(&mut TestWorld::new(), GLOVE);
}

#[test]
#[should_panic(expected = "the boxing glove has a base")]
fn a_glove_without_a_base_enters_no_state() {
    enter_state(&mut TestWorld::new(), GLOVE, state::WAIT);
}

#[test]
#[should_panic(expected = "the boxing glove has a base")]
fn a_glove_without_a_base_cannot_be_removed() {
    let mut world = TestWorld::new();
    assert!(!remove_if_done(&mut world, GLOVE));
    world.done = true;
    remove_if_done(&mut world, GLOVE);
}
