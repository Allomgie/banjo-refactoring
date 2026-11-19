//! `su/chase.c` (the nearest actor that chases the player): wave 4a, group 3
//! (`search_links.md`). Step K0-D declares the cache; the functions are the
//! unit's.

use crate::actors::framework::markers::MarkerId;

/// The nearest chaser of one frame (`D_808001D0_suchase`): the frame the
/// search ran in and the chaser it found.
///
/// **\[A\]** `Default` is a placeholder: the original's initial frame number
/// is initialised overlay data (ROM content) and was not read by step K0-D.
/// `kit::chase` (group 3, `search_links.md`) gives `Default` the original's
/// start value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChaseCache {
    /// The frame the search ran in (+0x00).
    pub frame: i32,
    /// The chaser nearest to the player then (+0x04).
    pub chaser: Option<MarkerId>,
}
