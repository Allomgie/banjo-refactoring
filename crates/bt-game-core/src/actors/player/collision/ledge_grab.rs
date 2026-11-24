//! The ledge grab (`LedgeGrab`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/collision_contact.md` fills it in
//! its own step (nothing is ported here yet).

use bt_core::math::vec3::Vec3;

/// T2. The ledge grab (+0x98).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LedgeGrab {
    pub direction: Vec3,
    pub edge: Vec3,
    pub hang_point: Vec3,
    pub aligned: bool,
    pub state: LedgeProbe,
    pub use_hang_point: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LedgeProbe {
    Unset = 0,
    Found = 1,
    NoLeftWall = 2,
    NoRightWall = 3,
    FloorBelow = 4,
    WallBelow = 5,
}
