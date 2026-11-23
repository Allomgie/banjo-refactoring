//! The camera shakes: ten records, their start, their update and their offset
//! of every camera's pose (`D_8012CF90`, `core2/1EBAA10.c`).
//!
//! Records `g3/shakes.md` T1 to T6, which
//! [`Cameras::shakes`](super::Cameras::shakes) holds.
//!
//! Ported here (wave 4b, step K0-camera-b): the three offsets of a pose along
//! one axis, turned by the pose's rotation ([`offset_up`], [`offset_forwards`],
//! [`offset_sideways`]: `func_800E1120`, `func_800E119C`, `func_800E1218`).
//! They are pure: the position is the only thing they change. The starters,
//! the frame's update and the offset of every camera
//! (`func_800E1294` to `func_800E1A58`) are ported by the rest of that plan,
//! except [`offset_along`] (`func_800E1294`, step K1a, unit `k1a_camera`), which
//! picks one of the three offsets by the shake's axis, and [`apply_shakes`]
//! (`func_800E1A58`, step K1b, unit `k1b_camera_a`), which offsets a pose by
//! every running shake.
//!
//! Equivalence decisions:
//! - The original rotates its local vector in place (`dst` is `src`); the
//!   port copies it first, as `bt_core::math::vec3::rotate_x` documents.
//! - The rotation is the pose's pitch (`rotation.x`) about the X axis, then
//!   its yaw (`rotation.y`) about the Y axis; the roll is not used.
//! - [`apply_shakes`] takes the records (`D_8012CF90`) as an argument, the
//!   plan's form (the frame's update, `func_800E1804`, is the rest of the plan's);
//!   the fall-off's distance is measured from a copy of the position taken
//!   before any shake moves it, as the original does.

use bt_core::math::scalar::{max_f32, remap_clamped};
use bt_core::math::vec3::{self, Vec3};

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

// =================================================================== the pose's offsets

/// Adds the vector (`x`, `y`, `z`) to `position`, turned by the rotation's
/// pitch about X and then its yaw about Y: the common body of the three
/// offsets.
fn add_turned(position: &mut Vec3, rotation: &Vec3, x: f32, y: f32, z: f32) {
    let mut offset = Vec3::default();
    vec3::set(&mut offset, x, y, z);
    let turned = offset;
    vec3::rotate_x(&mut offset, &turned, rotation.x);
    let turned = offset;
    vec3::rotate_y(&mut offset, &turned, rotation.y);
    vec3::add_assign(position, &offset);
}

/// F1 \[fixed\]. Adds `amount` along the pose's up axis (the Y axis turned
/// by the rotation's pitch and yaw) to `position`.
///
/// # Panics
///
/// As [`vec3::rotate_x`], for a rotation the console cannot convert.
#[doc(alias = "func_800E1120")]
pub fn offset_up(position: &mut Vec3, rotation: &Vec3, amount: f32) {
    add_turned(position, rotation, 0.0, amount, 0.0);
}

/// F1 \[fixed\]. Adds `amount` along the pose's forward axis (the Z axis
/// turned by the rotation's pitch and yaw) to `position`.
///
/// # Panics
///
/// As [`offset_up`].
#[doc(alias = "func_800E119C")]
pub fn offset_forwards(position: &mut Vec3, rotation: &Vec3, amount: f32) {
    add_turned(position, rotation, 0.0, 0.0, amount);
}

/// F1 \[fixed\]. Adds `amount` along the pose's sideways axis (the X axis
/// turned by the rotation's pitch and yaw) to `position`.
///
/// # Panics
///
/// As [`offset_up`].
#[doc(alias = "func_800E1218")]
pub fn offset_sideways(position: &mut Vec3, rotation: &Vec3, amount: f32) {
    add_turned(position, rotation, amount, 0.0, 0.0);
}

/// F2 \[fixed\]. The shake's offset along its axis (0 up, 1 sideways, 2
/// forwards: turned by the pose's rotation; 3 the height alone); any other axis
/// leaves `position` alone.
///
/// # Panics
///
/// As [`offset_up`].
#[doc(alias = "func_800E1294")]
pub fn offset_along(axis: ShakeAxis, position: &mut Vec3, rotation: &Vec3, amount: f32) {
    match axis {
        ShakeAxis::SIDEWAYS => offset_sideways(position, rotation, amount),
        ShakeAxis::UP => offset_up(position, rotation, amount),
        ShakeAxis::FORWARDS => offset_forwards(position, rotation, amount),
        ShakeAxis::HEIGHT => position.y += amount,
        _ => {}
    }
}

/// F13 \[fixed\]. Offsets a camera's pose by every running shake: a record that
/// is free (state 1) is skipped; one with a source position is scaled by the
/// fall-off with the distance from the pose's position (as it was when the
/// function began) to the source: 1 within its near distance, 0 beyond its far
/// one, the larger of that and its smallest factor, and skipped when the factor
/// is 0. A started shake (state 2) moves the pose by its amplitude times the
/// factor, a swinging or curve one (states 3 and 4) by the sign times the
/// amplitude times the factor, along its axis ([`offset_along`]); any other state
/// moves nothing. Called by `controller::update_camera`.
///
/// # Panics
///
/// As [`offset_up`].
#[doc(alias = "func_800E1A58")]
pub fn apply_shakes(shakes: &Shakes, position: &mut Vec3, rotation: &Vec3) {
    let mut camera = Vec3::default();
    vec3::copy(&mut camera, position);
    for shake in &shakes.records {
        let mut scale = 1.0;
        if shake.state == ShakeState::Free {
            continue;
        }
        if shake.has_position {
            scale = max_f32(
                remap_clamped(
                    vec3::distance(&camera, &shake.position),
                    shake.near,
                    shake.far,
                    1.0,
                    0.0,
                ),
                shake.min_scale,
            );
            if scale == 0.0 {
                continue;
            }
        }
        match shake.state {
            ShakeState::Started => {
                offset_along(shake.axis, position, rotation, shake.amplitude * scale);
            }
            ShakeState::Swinging | ShakeState::Curve => {
                offset_along(
                    shake.axis,
                    position,
                    rotation,
                    shake.sign * shake.amplitude * scale,
                );
            }
            ShakeState::Cleared | ShakeState::Free => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_core::math::trig::{SINE_TABLE_LEN, SineTable, TWO_PI};

    /// Installs the sine table of the tests (`f32::sin`, the quarter points
    /// exact; not the game's table). Every test of this crate that needs a
    /// sine table installs this one.
    fn install_test_sine_table() {
        let words: Vec<u32> = (0..SINE_TABLE_LEN)
            .map(|k| {
                let exact = match k {
                    0 | 1024 => Some(0.0),
                    512 => Some(1.0),
                    1536 => Some(-1.0),
                    _ => None,
                };
                exact
                    .unwrap_or_else(|| (k as f32 * TWO_PI / SINE_TABLE_LEN as f32).sin())
                    .to_bits()
            })
            .collect();
        SineTable::from_words(&words).expect("2048 words").install();
    }

    fn rotation(pitch: f32, yaw: f32) -> Vec3 {
        Vec3::new(pitch, yaw, 0.0)
    }

    #[test]
    fn an_unturned_pose_offsets_along_the_axes() {
        install_test_sine_table();
        let flat = rotation(0.0, 0.0);
        let mut position = Vec3::new(1.0, 2.0, 3.0);
        offset_up(&mut position, &flat, 10.0);
        assert_eq!(position, Vec3::new(1.0, 12.0, 3.0));
        offset_forwards(&mut position, &flat, 5.0);
        assert_eq!(position, Vec3::new(1.0, 12.0, 8.0));
        offset_sideways(&mut position, &flat, -4.0);
        assert_eq!(position, Vec3::new(-3.0, 12.0, 8.0));
    }

    #[test]
    fn the_yaw_turns_the_sideways_axis_into_the_forward_one() {
        install_test_sine_table();
        let mut position = Vec3::default();
        offset_sideways(&mut position, &rotation(0.0, 90.0), 1.0);
        assert!(position.x.abs() < 1.0e-6);
        assert!((position.z + 1.0).abs() < 1.0e-6);
    }

    fn running(state: ShakeState, axis: ShakeAxis, amplitude: f32) -> Shake {
        Shake {
            state,
            axis,
            amplitude,
            sign: 1.0,
            ..Shake::default()
        }
    }

    fn shakes_of(records: &[Shake]) -> Shakes {
        let mut shakes = Shakes::default();
        for record in &mut shakes.records {
            record.state = ShakeState::Free;
        }
        shakes.records[..records.len()].copy_from_slice(records);
        shakes
    }

    #[test]
    fn free_shakes_move_nothing_and_started_ones_use_the_unsigned_offset() {
        let rotation = Vec3::ZERO;
        let mut position = Vec3::new(1.0, 2.0, 3.0);
        apply_shakes(&shakes_of(&[]), &mut position, &rotation);
        assert_eq!(position, Vec3::new(1.0, 2.0, 3.0));
        let mut started = running(ShakeState::Started, ShakeAxis::HEIGHT, 10.0);
        started.sign = -1.0;
        apply_shakes(&shakes_of(&[started]), &mut position, &rotation);
        assert_eq!(position.y, 12.0, "a started shake ignores the sign");
        let mut swinging = running(ShakeState::Swinging, ShakeAxis::HEIGHT, 10.0);
        swinging.sign = -1.0;
        apply_shakes(&shakes_of(&[swinging]), &mut position, &rotation);
        assert_eq!(position.y, 2.0, "a swinging shake uses it");
        let mut curve = running(ShakeState::Curve, ShakeAxis::HEIGHT, 4.0);
        curve.sign = 0.5;
        apply_shakes(&shakes_of(&[curve]), &mut position, &rotation);
        assert_eq!(position.y, 4.0);
        let cleared = running(ShakeState::Cleared, ShakeAxis::HEIGHT, 100.0);
        apply_shakes(&shakes_of(&[cleared]), &mut position, &rotation);
        assert_eq!(position.y, 4.0, "state 0 moves nothing");
    }

    #[test]
    fn a_shake_with_a_source_falls_off_with_the_distance_from_the_start_position() {
        let rotation = Vec3::ZERO;
        let mut near = running(ShakeState::Started, ShakeAxis::HEIGHT, 8.0);
        near.has_position = true;
        near.position = Vec3::new(100.0, 0.0, 0.0);
        near.near = 100.0;
        near.far = 300.0;
        near.min_scale = 0.0;
        // The camera is at the origin, 100 from the source: the full offset.
        let mut position = Vec3::ZERO;
        apply_shakes(&shakes_of(&[near]), &mut position, &rotation);
        assert_eq!(position.y, 8.0);
        // Half way between the near and far distances: half the offset.
        near.position = Vec3::new(200.0, 0.0, 0.0);
        position = Vec3::ZERO;
        apply_shakes(&shakes_of(&[near]), &mut position, &rotation);
        assert_eq!(position.y, 4.0);
        // Beyond the far distance the factor is 0 (the smallest factor 0): skipped.
        near.position = Vec3::new(400.0, 0.0, 0.0);
        position = Vec3::ZERO;
        apply_shakes(&shakes_of(&[near]), &mut position, &rotation);
        assert_eq!(position, Vec3::ZERO);
        // The smallest factor keeps a share.
        near.min_scale = 0.25;
        apply_shakes(&shakes_of(&[near]), &mut position, &rotation);
        assert_eq!(position.y, 2.0);
        // The distance is measured from the position at the start, whatever an
        // earlier shake moved: the second shake sees the camera at the origin.
        let mut first = running(ShakeState::Started, ShakeAxis::HEIGHT, 1000.0);
        first.has_position = false;
        let mut second = running(ShakeState::Started, ShakeAxis::HEIGHT, 8.0);
        second.has_position = true;
        second.position = Vec3::new(0.0, 0.0, 0.0);
        second.near = 10.0;
        second.far = 20.0;
        position = Vec3::ZERO;
        apply_shakes(&shakes_of(&[first, second]), &mut position, &rotation);
        assert_eq!(position.y, 1008.0);
    }
}
