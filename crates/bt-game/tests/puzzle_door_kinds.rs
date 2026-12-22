//! The registration of the puzzle doors (the vault of the ice key, the vans' doors, the small T. rex's door, the mermaid
//! statues and their door, the lockers' doors in Davy Jones' Locker, Old King Coal's door, the plant grill and the
//! tent door): each actor id is registered once, with the descriptor the original's getter names (overlay index and the
//! descriptor's offset in its data) and with the hooks the original's descriptor holds.

use bt_game::world::World;
use bt_game_content::interactables::interactable_kinds;
use bt_game_core::actors::framework::kind::ActorId;

/// One registered kind: its actor id, overlay index, offset of the descriptor, and whether the original's descriptor
/// has an update, a first update, a message, a draw and a removal hook.
type Kind = (u16, u16, u32, [bool; 5]);

const KINDS: [Kind; 9] = [
    (0x512, 625, 0x930, [true, false, true, true, false]),
    (0x3CC, 298, 0x640, [true, true, true, false, false]),
    (0x28F, 574, 0x2E0, [true, true, true, false, false]),
    (0x3C0, 292, 0x354, [true, true, true, true, false]),
    (0x3C1, 292, 0x39C, [true, true, true, false, false]),
    (0x496, 516, 0x45C, [false, true, true, true, false]),
    (0x46D, 360, 0x0F0, [true, true, true, false, false]),
    (0x4EA, 371, 0x0F0, [true, true, true, false, false]),
    (0x3D4, 234, 0xB98, [true, true, true, false, false]),
];

#[test]
fn the_puzzle_doors_are_registered_once_with_the_originals_descriptors() {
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
