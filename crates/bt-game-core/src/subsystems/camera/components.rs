//! Seven of the dynamic camera's components: the target, the roll, the yaw,
//! the C-button turn, the distance, the pitch and the sway
//! (`core2/1EEBA50.c`, `1EEBEA0.c`, `1EEC090.c`, `1EEE680.c`, `1EEEC40.c`,
//! `1EEEF00.c`, `1EEF790.c`).
//!
//! Skeleton of wave 4b's step K0-D: the records `g3/components.md` T1 to T10.
//! The plan puts each component in a file of its own
//! (`components/{target,roll,yaw,c_button,distance,pitch,sway}.rs`); the
//! mapping's tree check allows one file. The collision (component 10) is
//! [`collision`](super::collision), the spring (13) is in
//! [`dynamic`](super::dynamic). The functions are ported by the rest of that
//! plan.

use bt_core::math::vec3::Vec3;

// =================================================================== target (component 12, 0x34 bytes)

/// T1 \[fixed\]. How the target is found (`s32` at +0x00) [O2: a newtype;
/// stored by `set_mode`, whose callers are the leaves (4d) and the reset].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TargetMode(pub i32);

impl TargetMode {
    pub const RESET: Self = Self(0);
    /// 1 and 5: the player's target sphere.
    pub const PLAYER: Self = Self(1);
    /// 2: the sphere with the other player's flat position.
    pub const SHARED: Self = Self(2);
    /// 3: the sphere raised by a pitch- and distance-dependent offset.
    pub const RAISED: Self = Self(3);
    /// 4: the player's position.
    pub const POSITION: Self = Self(4);
    pub const PLAYER_ALSO: Self = Self(5);
    /// 6: the sphere with the flat position stored at the switch.
    pub const HELD: Self = Self(6);
}

/// T2 \[fixed\]. Component 12, the target.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Target {
    /// +0x00.
    pub mode: TargetMode,
    /// +0x04: the focus the camera looks at.
    pub focus: Vec3,
    /// +0x10, +0x14: the flat speed and the height's velocity of the focus's
    /// approach.
    pub speed: f32,
    pub height_velocity: f32,
    /// +0x18, +0x24: stored by `set_extra` (callers: the leaves); no reader
    /// in the core (Q-4b3-10).
    pub unknown_18: Vec3,
    pub unknown_24: f32,
    /// +0x28: the held point (mode 6).
    pub held: Vec3,
}

// =================================================================== roll (component 19, 0x10 bytes)

/// T3 \[fixed\]. Component 19, the roll.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Roll {
    /// +0x0: the player's lean, folded into -90 to 90.
    pub lean: f32,
    /// +0x4: the player's speed factor, 0 when standing.
    pub speed: f32,
    /// +0x8: the factor (`set_factor`).
    pub factor: f32,
    /// +0xC: the roll.
    pub roll: f32,
}

// =================================================================== yaw (component 24, 0x24 bytes)

/// T4 \[fixed\]. The yaw's limit (`s32` at +0x08) [O2: values 0 to 5 written
/// by the yaw's update (0, 5) and by the leaves through `set_limit`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct YawLimit(pub i32);

/// T5 \[fixed\]. Component 24, the yaw.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Yaw {
    /// +0x00, +0x04, +0x08: the limit's two angles and its kind.
    pub limit_from: f32,
    pub limit_to: f32,
    pub limit: YawLimit,
    /// +0x0C: the request's kind (0 none, 1 by the profile, else by
    /// acceleration) [O2: the raw `s16`; `mode()` returns it].
    pub request: i16,
    /// +0x0E.
    pub priority: i16,
    /// +0x10 to +0x20.
    pub target_yaw: f32,
    pub yaw: f32,
    pub speed: f32,
    pub elapsed: f32,
    pub duration: f32,
}

// =================================================================== C-button turn (component 2, 8 bytes)

/// T6 \[fixed\]. Component 2: per direction (left, right) the frames held and
/// whether it was pressed this frame [O1: the pressed halfwords are stored
/// 1 or copied; kept as `i16` with the counts].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CButtonTurn {
    pub held: [i16; 2],
    pub pressed: [i16; 2],
}

// =================================================================== distance (component 5, 0x1C bytes)

/// T7 \[fixed\]. Component 5, the distance.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Distance {
    /// +0x00 to +0x08: the near and far flat distance and the height.
    pub near: f32,
    pub far: f32,
    pub height: f32,
    /// +0x0C, +0x10: the range this frame.
    pub current_min: f32,
    pub current_max: f32,
    /// +0x14, +0x18: the range.
    pub min: f32,
    pub max: f32,
}

// =================================================================== pitch (component 15, 0x38 bytes)

/// T8 \[fixed\]. The pitch's band (`s32` at +0x0C) [O2: 1 the stored band,
/// 2 the wide band; others none; stored by the leaves through `set_band_mode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PitchBand(pub i32);

/// T9 \[fixed\]. Component 15, the pitch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pitch {
    /// +0x00, +0x04: the frame's minimum and maximum.
    pub min: f32,
    pub max: f32,
    /// +0x08: the slope's offset.
    pub slope_offset: f32,
    /// +0x0C.
    pub band: PitchBand,
    /// +0x10: the slope limit is on [O1: stored 0/1 by `set_slope_offset`].
    pub slope_on: bool,
    /// +0x11, +0x12 \[O1\].
    pub has_min: bool,
    pub has_max: bool,
    /// +0x14, +0x18: the band.
    pub low: f32,
    pub high: f32,
    /// +0x1C: suppresses the slope limit [O1: stored as the caller's word
    /// (`func_80115864` through `func_80110D08`), kept as the byte].
    pub slope_suppressed: u8,
    /// +0x1D: a request runs \[O1\].
    pub turning: bool,
    /// +0x20 to +0x30: the request.
    pub target: f32,
    pub current: f32,
    pub velocity: f32,
    pub elapsed: f32,
    pub duration: f32,
}

// =================================================================== sway (component 1, 0x5C bytes)

/// T10 \[fixed\]. Component 1, the sway [L1: the bytes +0x00 to +0x27 that
/// this unit touches are named by their stores; O3: +0x04 is both the
/// second word of the vector the reset clears and the amount].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sway {
    /// +0x00: cleared by the reset; +0x04 is the amount (`set_amount`).
    pub unknown_00: [f32; 3],
    /// +0x0C, +0x10: copies of the override (`set_override`); no reader in
    /// the core (Q-4b3-10).
    pub unknown_0c: f32,
    pub unknown_10: u8,
    /// +0x14: cleared by the reset; +0x18 is half the amount.
    pub unknown_14: [f32; 3],
    /// +0x20, +0x24: the override's value and flag as stored first.
    pub unknown_20: f32,
    pub unknown_24: u8,
    /// +0x28, +0x2C: the reference yaw and whether it is set this frame.
    pub reference_yaw: f32,
    pub has_reference_yaw: bool,
    /// +0x2E \[O1: stored as the caller's word, tested; kept\].
    pub enabled: i16,
    /// +0x34, +0x3C: the offset and its velocity.
    pub offset: f32,
    pub offset_velocity: f32,
    /// +0x40: the target (the amount).
    pub target: f32,
    /// +0x44, +0x48: the override for one frame.
    pub override_target: f32,
    pub override_set: bool,
    /// +0x4C, +0x50: the flat speed and position of the sway.
    pub speed: f32,
    pub position: [f32; 2],
    /// +0x58.
    pub scale: f32,
}
