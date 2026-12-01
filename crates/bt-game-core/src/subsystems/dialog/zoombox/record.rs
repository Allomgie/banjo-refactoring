//! `subsystems::dialog::zoombox::record`: declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l3/zoombox.md` fills it.

use bt_assets::cache::AssetData;

/// T17. A dialog box with a portrait (`gc/zoombox.c`, 0x1F8 bytes on the heap). Owner: group L3 (wave
/// 4b's K0-D declared it provisionally in `subsystems::dialog`, which re-exports it). Held by the
/// dialog (4b), the option menu and the pause menu (L4), the game select (session) and the kinds of
/// wave 5, each as `Option<Box<Zoombox>>` \[O4: every entry point tests the pointer for NULL once\].
/// The fields and the methods are the owner's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Zoombox {}

/// A string of the game's text tables as a zoombox takes it (the original's `char *` into a loaded
/// text asset or a holder's text buffer) \[O14\]: the shared block and the offset of the first byte
/// (L3's form, P2-107). The owner decides the equality (the original's pointer comparison).
#[derive(Clone, Debug)]
pub struct TextRef {
    /// The text asset (the same block is the same asset, [`AssetData::ptr_eq`]).
    pub block: AssetData,
    /// The offset of the first byte in the block.
    pub offset: usize,
}
