//! `su/baddie/link.c` (the tracked actor, N23): wave 4a, group 3
//! (`search_links.md`). **Step K0-D declares [`TrackedActor`]**, which other
//! units hold in their own state (group 2's homing record, 4d); its methods
//! (`clear`, `track`, `validate`, `rebind`, `actor`, `copy_to`) are the
//! unit's.

use crate::actors::framework::markers::MarkerId;

/// A weak reference to another actor, 8 bytes in the original: the marker
/// and the running number the marker had when it was tracked (decision A1:
/// a marker has no generation, the running number tells a reused slot).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrackedActor {
    /// The tracked actor's marker (+0x00); `None` for none.
    pub marker: Option<MarkerId>,
    /// The marker's running number (15 bits) as a word (+0x04); 0 with no
    /// marker.
    pub number: i32,
}
