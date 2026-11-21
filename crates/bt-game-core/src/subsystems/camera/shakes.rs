//! The camera shakes: ten records, their start, their update and their offset
//! of every camera's pose (`D_8012CF90`, `core2/1EBAA10.c`).
//!
//! Skeleton of wave 4b's step K0-D: the records `g3/shakes.md` T1 to T6, which
//! [`Cameras::shakes`](super::Cameras::shakes) holds. The functions are ported
//! by the rest of that plan.

use bt_core::math::vec3::Vec3;

/// The shake records (`D_8012CF90`, ten of 0x7C bytes).
pub const SHAKE_COUNT: usize = 10;

/// The points of a shake's curve (`func_800E14F8` copies `count` pairs).
pub const CURVE_POINTS: usize = 8;

/// T1 \[fixed\]. A shake's index (the original's slot number, returned by the
/// starters and handed back by the callers) [O14: the record's index; a
/// value outside 0 to 9 reads beside the block: panic "shake out of
/// range", DEVIATIONS row V8].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShakeRef(pub i32);

/// T2 \[fixed\]. The shake's direction (`u8` at +0x75) [O2: a newtype; 0 up,
/// 1 sideways, 2 forwards (each turned by the view's rotation), 3 the
/// world's height; other values move nothing; callers pass literals,
/// Q-4b3-6].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShakeAxis(pub u8);

impl ShakeAxis {
    pub const UP: Self = Self(0);
    pub const SIDEWAYS: Self = Self(1);
    pub const FORWARDS: Self = Self(2);
    pub const HEIGHT: Self = Self(3);
}

/// T3 \[fixed\]. The record's state (`u8` at +0x74) [O2: an enum; written
/// only by this unit].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShakeState {
    /// 0: the zeroed block before `init_shakes` (never read as a case).
    #[default]
    Cleared = 0,
    /// 1: free.
    Free = 1,
    /// 2: started this frame (the offset is unsigned).
    Started = 2,
    /// 3: swinging, decaying or ramping.
    Swinging = 3,
    /// 4: following its curve.
    Curve = 4,
}

/// T4 \[fixed\]. A point of a shake's curve (`bt_core::math::curve_lookup`'s
/// `CurvePoint`, eight bytes).
pub type CurvePoint = bt_core::math::curve_lookup::CurvePoint;

/// T5 \[fixed\]. A shake record (0x7C bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shake {
    /// +0x00: the source's position (when `has_position`).
    pub position: Vec3,
    /// +0x0C, +0x10, +0x14: the distance range of the fall-off and the
    /// smallest factor.
    pub near: f32,
    pub far: f32,
    pub min_scale: f32,
    /// +0x18: the ramp's or the curve's length.
    pub duration: f32,
    /// +0x1C: the factor per swing pair.
    pub decay: f32,
    /// +0x20, +0x24: the ramp's end and start (the curve's peak at +0x20).
    pub peak: f32,
    pub ramp_start: f32,
    /// +0x28, +0x2C: the offset and its sign.
    pub amplitude: f32,
    pub sign: f32,
    /// +0x30: the ramp's or the curve's clock.
    pub timer: f32,
    /// +0x34: the curve (`curve_count` points used).
    pub curve: [CurvePoint; CURVE_POINTS],
    /// +0x74 to +0x78.
    pub state: ShakeState,
    pub axis: ShakeAxis,
    /// +0x76 \[O1: stored 0/1\].
    pub has_position: bool,
    /// +0x77: every other frame decays [O1: toggled with `^ 1`, tested].
    pub phase: bool,
    /// +0x78.
    pub curve_count: u8,
}

/// T6 \[fixed\]. The shakes (`D_8012CF90`), a field of `Cameras`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shakes {
    pub records: [Shake; SHAKE_COUNT],
}
