use bt_game_core::actors::framework::messages::Message;

use crate::collectibles::glowbo::tests::{A, World};
use crate::collectibles::stop_n_swop::test_world::actor_of;

use super::{ICE_KEY, IceKeyData, on_message as key_message};

#[test]
fn a_touched_key_bursts_gives_the_key_talks_plays_the_jingle_and_deletes_its_marker_in_that_order()
{
    let mut world = World::new(actor_of(ICE_KEY));
    world.content.collectibles.ice_key = IceKeyData::default();
    assert_eq!(key_message(&mut world, A, Message::TOUCHED, 0), 1);
    assert_eq!(
        world.take(),
        [
            "burst",
            "add_item 83",
            "start_talk 0x1550 4 111",
            "start_track 14",
            "mark_marker_for_deletion 0"
        ]
    );
}

#[test]
fn a_key_answers_no_other_message() {
    let mut world = World::new(actor_of(ICE_KEY));
    assert_eq!(key_message(&mut world, A, Message::PRE_DRAW, 0), 0);
    assert!(world.take().is_empty());
}
