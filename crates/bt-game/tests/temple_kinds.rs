//! The registration of the temple's doors, the kickball lobbies' round doors and the Jade Snake
//! Grove gate in the interactables' list: each actor id is registered once, with the descriptor
//! the original's getter names (overlay index and the descriptor's offset in its data), and with
//! the hooks the original's descriptor holds.

use bt_game::world::World;
use bt_game_content::interactables::interactable_kinds;
use bt_game_core::actors::framework::kind::ActorId;

/// Actor id, overlay index, offset of the descriptor, and whether the original's descriptor has a
/// message hook and a removal hook.
const KINDS: [(u16, u16, u32, bool, bool); 8] = [
    (0x2B6, 555, 0x1C0, true, false),
    (0x2B4, 554, 0x1C0, true, false),
    (0x2B5, 556, 0x3A0, true, true),
    (0x12A, 489, 0x15C, true, false),
    (0x172, 420, 0x280, false, false),
    (0x1A4, 468, 0x280, false, false),
    (0x128, 487, 0x4B8, true, false),
    (0x129, 487, 0x500, true, false),
];

#[test]
fn the_doors_are_registered_once_with_the_originals_descriptors() {
    let kinds = interactable_kinds::<World>();
    for (id, overlay, offset, message, removal) in KINDS {
        let mut found = kinds.iter().filter(|(kind, _)| *kind == ActorId(id));
        let (_, entry) = found
            .next()
            .unwrap_or_else(|| panic!("the actor id {id:#x} is not registered"));
        assert!(
            found.next().is_none(),
            "the actor id {id:#x} is registered twice"
        );
        assert_eq!(entry.data.overlay.0, overlay, "the overlay of {id:#x}");
        assert_eq!(
            entry.data.offset, offset,
            "the descriptor's offset of {id:#x}"
        );
        let info = (entry.info)();
        // The broken door piece has no update hook; every other door has one.
        assert_eq!(
            info.update.is_some(),
            id != 0x12A,
            "the update hook of {id:#x}"
        );
        assert!(info.first_update.is_some(), "the first update of {id:#x}");
        assert_eq!(
            info.on_message.is_some(),
            message,
            "the message hook of {id:#x}"
        );
        assert_eq!(
            info.on_remove.is_some(),
            removal,
            "the removal hook of {id:#x}"
        );
    }
}
