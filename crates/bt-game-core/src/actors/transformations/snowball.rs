//! The snowball (`SnowballForm`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4d/INTERFACE.md` fills it in
//! its own step (nothing is ported here yet).

/// T6. +0x110 (0x30 bytes, `ba/snowll.c`): the snowball. Owner: group T1 (the fields are
/// T1's names, P2-122). 4c reads `scale` (through `TransformationsWorld::snowball_scale`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnowballForm {
    pub rolled_distance: f32, // +0x00
    pub melt_timer: f32,      // +0x04
    pub roll_angle: f32,      // +0x08
    pub roll_speed: f32,      // +0x0C
    pub settle_speed: f32,    // +0x10
    pub roll_state: u8,       // +0x14 (T1's `RollState` byte)
    pub size_time: f32,       // +0x18
    /// +0x1C: the size factor (`_basnowball_entrypoint_4`).
    pub scale: f32,
    pub from_scale: f32,       // +0x20
    pub to_scale: f32,         // +0x24
    pub size_mode: u8,         // +0x28 (T1's `SizeMode` byte)
    pub boost_requested: bool, // +0x2C [O1]
    pub boost_mode: u8,        // +0x2D (T1's `BoostMode` byte)
}
