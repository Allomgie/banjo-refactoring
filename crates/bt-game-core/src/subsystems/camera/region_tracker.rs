//! The region tracker of a player: which region of the zone bounds the player
//! is in and whether the camera follows it (`core2/1E6A480.c`).
//!
//! Skeleton of wave 4b's step K0-D: the record `g3/player_control.md` F4's
//! block (INTERFACE 3.3). The functions are ported by the rest of that plan.

use crate::world::spatial::ZoneCursor;
use bt_core::math::vec3::Vec3;

/// The tracker of the region a player is in (R-component, INTERFACE 3.3;
/// Player +0x2C, 0x1C bytes, `core2/1E6A480.c`). 4c's `Player` holds the
/// block; the 4b function takes it beside the world and the player's slot.
#[derive(Clone, Debug, PartialEq)]
pub struct RegionTracker {
    /// +0x00, +0x04: the group and volume the player was last found in.
    pub cursor: ZoneCursor,
    /// +0x08: the set of the region the player is in, -1 for none.
    pub set: i32,
    /// +0x0C: where the player was last found.
    pub position: Vec3,
    /// +0x18 \[O1\]: the camera follows whatever the tracker finds.
    pub always_follow: u8,
    /// +0x19 \[O1\]: a region was found.
    pub found: u8,
    /// +0x1A \[O1\]: a region was found in the last frame.
    pub found_last_frame: u8,
}
