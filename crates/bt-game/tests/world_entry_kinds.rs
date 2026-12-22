//! The registration of the world entrances (the gates, doors and barriers that open a world, the
//! controller of the opening sequence and the Cauldron Keep energy bars) in the interactables'
//! list: each actor id is registered once, with the descriptor the original's getter names
//! (overlay index and the descriptor's offset in its data), and with the hooks the original's
//! descriptor holds.

use bt_game::world::World;
use bt_game_content::interactables::interactable_kinds;
use bt_game_core::actors::framework::kind::ActorId;

/// One registered kind: its actor id, overlay index, offset of the descriptor, and whether the
/// original's descriptor has an update, a first update, a message, a draw and a removal hook.
type Kind = (u16, u16, u32, [bool; 5]);

const KINDS: [Kind; 10] = [
    (0x392, 500, 0x150, [true, true, true, false, false]),
    (0x391, 505, 0x0E0, [true, true, true, false, false]),
    (0x489, 511, 0x1F0, [true, true, true, false, false]),
    (0x48B, 512, 0x2B0, [true, true, true, false, false]),
    (0x4DB, 512, 0x3A0, [true, true, true, false, false]),
    (0x394, 508, 0x1A4, [false, true, true, false, false]),
    (0x393, 507, 0x194, [false, true, true, false, false]),
    (0x396, 510, 0x1A4, [false, true, true, false, false]),
    (0x51B, 627, 0xA04, [true, false, true, true, true]),
    (0x48D, 514, 0x2D4, [true, true, true, false, false]),
];

#[test]
fn the_entrances_are_registered_once_with_the_originals_descriptors() {
    let kinds = interactable_kinds::<World>();
    for (id, overlay, offset, hooks) in KINDS {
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
        let set = [
            info.update.is_some(),
            info.first_update.is_some(),
            info.on_message.is_some(),
            info.draw.is_some(),
            info.on_remove.is_some(),
        ];
        assert_eq!(set, hooks, "the hooks of {id:#x}");
    }
}
