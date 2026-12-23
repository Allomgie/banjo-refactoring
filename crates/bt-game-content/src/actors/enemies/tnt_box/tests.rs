//! The parts of the TNT box and its stick the oracle's cases cannot reach.

use super::stick::{STICK, STICK_DATA};
use super::{OVERLAY, TNT_BOX, TNT_BOX_DATA, throw_stick, tnt_box_kinds};
use crate::actors::enemies::boxing_glove::test_world::TestWorld;
use bt_game_core::actors::framework::array::ActorIndex;

#[test]
fn the_kinds_have_their_ids_descriptors_and_hooks() {
    let kinds = tnt_box_kinds::<TestWorld>();
    let named: Vec<_> = kinds.iter().map(|(id, kind)| (*id, kind.data)).collect();
    assert_eq!(named, [(TNT_BOX, TNT_BOX_DATA), (STICK, STICK_DATA)]);
    assert_eq!(OVERLAY, 481);
    let hooks: Vec<_> = kinds
        .iter()
        .map(|(_, kind)| {
            let info = (kind.info)();
            assert_eq!(kind.data.overlay.0, OVERLAY);
            assert!(info.spawn.is_none(), "the standard constructor");
            [
                info.update.is_some(),
                info.draw.is_some(),
                info.first_update.is_some(),
                info.on_message.is_some(),
            ]
        })
        .collect();
    assert_eq!(hooks, [[true; 4], [true, false, false, false]]);
}

#[test]
#[should_panic(expected = "TNT box: stick spawn failed")]
fn a_stick_that_cannot_be_made_panics() {
    throw_stick(&mut TestWorld::new(), ActorIndex(0));
}
