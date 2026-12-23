//! The parts of the Stomping Plains foot the oracle's cases cannot reach.

use super::{
    OVERLAY, STOMPING_PLAINS_FOOT, STOMPING_PLAINS_FOOT_DATA, draw, on_message,
    stomping_plains_foot_kinds,
};
use crate::actors::enemies::boxing_glove::test_world::TestWorld;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::messages::Message;
use bt_render::gfx::display_list::DisplayList;

#[test]
fn the_kind_has_its_id_descriptor_and_hooks() {
    let kinds = stomping_plains_foot_kinds::<TestWorld>();
    let [(id, entry)] = kinds.as_slice() else {
        panic!("one kind");
    };
    assert_eq!(
        (*id, entry.data),
        (STOMPING_PLAINS_FOOT, STOMPING_PLAINS_FOOT_DATA)
    );
    assert_eq!((OVERLAY, entry.data.overlay.0), (265, 265));
    let info = (entry.info)();
    assert!(info.spawn.is_none(), "the standard constructor");
    assert!(info.update.is_some() && info.draw.is_some());
    assert!(info.first_update.is_some() && info.on_message.is_some());
}

#[test]
#[should_panic(expected = "a touch names its marker")]
fn a_touch_by_nothing_panics() {
    on_message(&mut TestWorld::new(), ActorIndex(0), Message::STRUCK, 0);
}

/// The oracle's stub of the draw sees no alpha.
#[test]
fn the_foot_is_drawn_opaque_and_keeps_its_alpha() {
    let mut world = TestWorld::new();
    let foot = ActorIndex(0);
    let this = world.framework.actors.get_mut(foot);
    this.set_alpha_and_stop_fade(0x4D);
    draw(&mut world, foot, &mut DisplayList::default());
    assert_eq!(world.drawn_alpha, Some(0xFF));
    assert_eq!(world.framework.actors.get(foot).alpha(), 0x4D);
}
