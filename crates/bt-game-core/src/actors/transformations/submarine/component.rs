//! The submarine's block (`SubmarineForm`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4d/INTERFACE.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::framework::markers::MarkerId;
use bt_audio::sfx::SourceId;

/// T7. +0x130 (0x6C bytes, `ba/sub.c`): the submarine. Owner: group T3; no other user.
/// The fields are T3's §4 (P2-124).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SubmarineForm {
    pub boost_speed: f32,        // +0x00
    pub boost_left: f32,         // +0x04
    pub boost_duration: f32,     // +0x08
    pub engine_source: SourceId, // +0x0C
    pub engine_pitch: f32,       // +0x10
    pub fin_angle: f32,          // +0x14
    pub fin_target: f32,         // +0x18
    pub ping_cooldown: f32,      // +0x1C
    pub propeller_angle: f32,    // +0x20
    pub propeller_speed: f32,    // +0x24
    pub torpedo_count: i32,      // +0x28
    /// +0x2C: the torpedoes alive \[O4\].
    pub torpedoes: [Option<MarkerId>; 10],
    pub burst_timer: f32,          // +0x54
    pub queue_window: f32,         // +0x58
    pub shots_left: u8,            // +0x5C
    pub burst_state: TorpedoBurst, // +0x5D (T3's type)
    pub queued: u8,                // +0x5E
    pub burst_size: u8,            // +0x5F
    pub burst_delay: f32,          // +0x60
    pub shot_interval: f32,        // +0x64
    pub torpedo_speed: f32,        // +0x68
}

/// T3 `submarine_component.md`: the torpedo burst's state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TorpedoBurst(pub u8);
