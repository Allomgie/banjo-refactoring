//! The saved state of a map's actors (`overlays/su/baddie/store.c`, N27): wave
//! 4a, group 2 (`autospawn_snapshot.md`, §5.2). Filled by that unit, with
//! [`kit::store`](super::kit::store).

/// The bytes of a path follower (0x48), as the snapshot keeps them, until
/// `subsystems::paths` (4b) gives them their type. Declared with the
/// snapshot's types by step K0-D because `PathWorld` hands them out and takes
/// them back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathFollowerState(pub [u8; 0x48]);
