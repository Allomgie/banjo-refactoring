//! The parts of the wall snake the oracle's cases cannot reach.

use super::{WALL_SNAKE, WALL_SNAKE_DATA, wall_snake_kinds};
use crate::actors::enemies::lava_hand::test_world::TestWorld;

#[test]
fn the_kind_has_its_id_descriptor_and_hooks() {
    let kinds = wall_snake_kinds::<TestWorld>();
    let [(id, entry)] = kinds.as_slice() else {
        panic!("one kind");
    };
    assert_eq!((*id, entry.data), (WALL_SNAKE, WALL_SNAKE_DATA));
    assert_eq!(entry.data.overlay.0, 471);
    let info = (entry.info)();
    assert!(info.spawn.is_none(), "the standard constructor");
    assert!(info.update.is_some() && info.draw.is_some());
    assert!(info.first_update.is_some() && info.on_message.is_some());
}
