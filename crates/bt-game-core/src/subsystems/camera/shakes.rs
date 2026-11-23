//! The camera shakes: ten records, their start, their update and their offset
//! of every camera's pose (`D_8012CF90`, `core2/1EBAA10.c`).
//!
//! Records `g3/shakes.md` T1 to T6, which
//! [`Cameras::shakes`](super::Cameras::shakes) holds.
//!
//! Ported here: the three offsets of a pose along one axis, turned by the
//! pose's rotation ([`offset_up`], [`offset_forwards`], [`offset_sideways`]:
//! `func_800E1120`, `func_800E119C`, `func_800E1218`; step K0-camera-b), the
//! dispatch on the axis ([`offset_along`], `func_800E1294`, step K1a), the offset
//! of a pose by every running shake ([`apply_shakes`], `func_800E1A58`, step
//! K1b), and, in step `rest_camera_shakes`, the rest of the plan: the stores of a
//! record (the [`Shakes`] methods, `func_800E1338` to `func_800E14F8`,
//! `func_800E1720`), the defaults ([`set_defaults`]), the starters
//! ([`acquire_shake`], [`start_shake`], [`start_shake_at`], [`start_curve_shake`]),
//! the stop of all ten ([`stop_all_shakes`]), the map's load ([`init_shakes`]) and
//! the frame's update ([`update_shakes`]). Nothing of the plan is deferred.
//!
//! Original globals: `D_8012CF90` (the ten records) is
//! [`Cameras::shakes`](super::Cameras::shakes); the original's other names for
//! its fields (`D_8012CFB8`, `D_8012CFAC`, `D_8012CFA4`, `D_8012D004`) are
//! offsets into the same block.
//!
//! Equivalence decisions:
//! - The original rotates its local vector in place (`dst` is `src`); the
//!   port copies it first, as `bt_core::math::vec3::rotate_x` documents.
//! - The rotation is the pose's pitch (`rotation.x`) about the X axis, then
//!   its yaw (`rotation.y`) about the Y axis; the roll is not used.
//! - [`apply_shakes`] takes the records (`D_8012CF90`) as an argument, the
//!   plan's form; the fall-off's distance is measured from a copy of the
//!   position taken before any shake moves it, as the original does.
//! - The functions that need the clock, the random number or the map's option
//!   take the world: the frame time and the random stream through
//!   [`EngineWorld`] (the plan's `ClockWorld` and `RngWorld` are not on main; every
//!   other module of this crate reaches both through `EngineWorld`), the option
//!   0x20 through [`ManagerWorld::map_has`] ([`MapOptions::SPLIT_SCREEN`]).
//! - A shake outside 0 to 9 panics ("shake out of range": the original reads
//!   beside the block, glitch candidate, row V8); a curve of more than eight
//!   points panics ("shake curve too long", V8, one caller, a literal list).
//! - [`acquire_shake`] does not clear a record's source position: a record taken
//!   at random while it still runs keeps it, as in the original.
//! - Without a stored curve (`curve_count` 0) a curve shake's frame has no value
//!   to take: `curve_lookup::evaluate` panics (the original reads before the
//!   table); no function here stores such a curve.

use super::CameraState;
use crate::actors::framework::world::EngineWorld;
use crate::world::manager::{ManagerWorld, MapOptions};
use bt_core::math::curve_lookup;
use bt_core::math::scalar::{abs_f32, max_f32, min_f32, remap_clamped};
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

// =================================================================== the records

/// The record of a shake: a [`ShakeRef`] outside 0 to 9 reads beside the
/// block in the original (row V8, glitch candidate).
fn slot_of(shake: ShakeRef) -> usize {
    match usize::try_from(shake.0) {
        Ok(slot) if slot < SHAKE_COUNT => slot,
        _ => panic!("shake out of range"),
    }
}

impl Shakes {
    /// F3 \[fixed\]. The record of a shake.
    ///
    /// # Panics
    ///
    /// "shake out of range" for a shake outside 0 to 9 (glitch candidate, row
    /// V8: the original reads beside the block).
    pub fn record(&self, shake: ShakeRef) -> &Shake {
        &self.records[slot_of(shake)]
    }

    /// F3 \[fixed\]. The record of a shake, to change.
    ///
    /// # Panics
    ///
    /// As [`Shakes::record`].
    pub fn record_mut(&mut self, shake: ShakeRef) -> &mut Shake {
        &mut self.records[slot_of(shake)]
    }

    /// F4 \[fixed\]. The shake's offset now.
    ///
    /// # Panics
    ///
    /// As [`Shakes::record`].
    #[doc(alias = "func_800E1338")]
    pub fn amplitude(&self, shake: ShakeRef) -> f32 {
        self.record(shake).amplitude
    }

    /// F4 \[fixed\]. Whether the shake runs: its state is not free.
    ///
    /// # Panics
    ///
    /// As [`Shakes::record`].
    #[doc(alias = "func_800E1354")]
    pub fn is_running(&self, shake: ShakeRef) -> bool {
        self.record(shake).state != ShakeState::Free
    }

    /// F5 \[fixed\]. Sets the shake's offset.
    ///
    /// # Panics
    ///
    /// As [`Shakes::record`].
    #[doc(alias = "func_800E13F0")]
    pub fn set_amplitude(&mut self, shake: ShakeRef, amplitude: f32) {
        self.record_mut(shake).amplitude = amplitude;
    }

    /// F5 \[fixed\]. A ramp from the offset now to the offset plus `change`
    /// over `duration`: the start is the offset now, the end the offset plus
    /// `change`, and the clock and the length are `duration`.
    ///
    /// # Panics
    ///
    /// As [`Shakes::record`].
    #[doc(alias = "func_800E1410")]
    pub fn ramp(&mut self, shake: ShakeRef, change: f32, duration: f32) {
        let record = self.record_mut(shake);
        let current = record.amplitude;
        let target = current + change;
        record.ramp_start = current;
        record.timer = duration;
        record.peak = target;
        record.duration = duration;
    }

    /// F5 \[fixed\]. Sets the factor per swing pair.
    ///
    /// # Panics
    ///
    /// As [`Shakes::record`].
    #[doc(alias = "func_800E144C")]
    pub fn set_decay(&mut self, shake: ShakeRef, decay: f32) {
        self.record_mut(shake).decay = decay;
    }

    /// F5 \[fixed\]. Sets the smallest fall-off factor.
    ///
    /// # Panics
    ///
    /// As [`Shakes::record`].
    #[doc(alias = "func_800E146C")]
    pub fn set_min_scale(&mut self, shake: ShakeRef, min_scale: f32) {
        self.record_mut(shake).min_scale = min_scale;
    }

    /// F5 \[fixed\]. Sets the distances of the fall-off.
    ///
    /// # Panics
    ///
    /// As [`Shakes::record`].
    #[doc(alias = "func_800E148C")]
    pub fn set_range(&mut self, shake: ShakeRef, near: f32, far: f32) {
        let record = self.record_mut(shake);
        record.near = near;
        record.far = far;
    }

    /// F5 \[fixed\]. Gives the shake a source position (the fall-off then
    /// applies).
    ///
    /// # Panics
    ///
    /// As [`Shakes::record`].
    #[doc(alias = "func_800E14B8")]
    pub fn set_position(&mut self, shake: ShakeRef, position: &Vec3) {
        let record = self.record_mut(shake);
        vec3::copy(&mut record.position, position);
        record.has_position = true;
    }

    /// F5 \[fixed\]. Stores a curve of `count` points (the first `count` of
    /// `curve`).
    ///
    /// # Panics
    ///
    /// "shake curve too long" for a `count` outside 0 to 8 (the original
    /// writes beside the record, row V8; the one caller, the intro cutscene,
    /// passes a literal list, so this is not a glitch candidate; a negative
    /// count is a huge copy in the original and is the same panic), and "shake
    /// curve shorter than its count" when `curve` has fewer points than
    /// `count`; as [`Shakes::record`].
    #[doc(alias = "func_800E14F8")]
    pub fn set_curve(&mut self, shake: ShakeRef, curve: &[CurvePoint], count: i16) {
        let record = self.record_mut(shake);
        let points = match usize::try_from(count) {
            Ok(points) if points <= CURVE_POINTS => points,
            _ => panic!("shake curve too long"),
        };
        assert!(curve.len() >= points, "shake curve shorter than its count");
        record.curve_count = points as u8;
        record.curve[..points].copy_from_slice(&curve[..points]);
    }

    /// F6 \[fixed\]. Stops a shake: free, without a source position.
    ///
    /// # Panics
    ///
    /// As [`Shakes::record`].
    #[doc(alias = "func_800E1720")]
    pub fn stop(&mut self, shake: ShakeRef) {
        let record = self.record_mut(shake);
        record.state = ShakeState::Free;
        record.has_position = false;
    }
}

// =================================================================== the starters

/// F7 \[fixed\]. A shake's defaults: the offset 30, the decay 0.65, the range
/// 1000 to 2000, and the smallest factor 0 when the map has the option 0x20
/// ([`MapOptions::SPLIT_SCREEN`]), else a half. The map is asked after the
/// range is set, as the original does.
///
/// # Panics
///
/// As [`Shakes::record`].
#[doc(alias = "func_800E1378")]
pub fn set_defaults<W: CameraState + ManagerWorld>(world: &mut W, shake: ShakeRef) {
    let shakes = &mut world.cameras_mut().shakes;
    shakes.set_amplitude(shake, 30.0);
    shakes.set_decay(shake, 0.65);
    shakes.set_range(shake, 1000.0, 2000.0);
    let min_scale = if world.map_has(MapOptions::SPLIT_SCREEN) {
        0.0
    } else {
        0.5
    };
    world.cameras_mut().shakes.set_min_scale(shake, min_scale);
}

/// F8 \[fixed\]. Takes the first free record, or, when all ten run, a random
/// one (`Rng::next_int_in(0, 10)`); sets its axis, its state started and its
/// phase clear, and returns it. The source position of a record that was
/// running stays.
#[doc(alias = "func_800E1540")]
pub fn acquire_shake<W: CameraState + EngineWorld>(world: &mut W, axis: ShakeAxis) -> ShakeRef {
    let free = world
        .cameras()
        .shakes
        .records
        .iter()
        .position(|record| record.state == ShakeState::Free);
    let slot = match free {
        Some(slot) => slot as i32,
        None => world.rng_mut().next_int_in(0, SHAKE_COUNT as i32),
    };
    let shake = ShakeRef(slot);
    let record = world.cameras_mut().shakes.record_mut(shake);
    record.axis = axis;
    record.state = ShakeState::Started;
    record.phase = false;
    shake
}

/// F9 \[fixed\]. Starts a shake of `amplitude` that decays by `decay`.
#[doc(alias = "func_800E15CC")]
pub fn start_shake<W: CameraState + EngineWorld>(
    world: &mut W,
    axis: ShakeAxis,
    amplitude: f32,
    decay: f32,
) -> ShakeRef {
    let shake = acquire_shake(world, axis);
    let shakes = &mut world.cameras_mut().shakes;
    shakes.set_amplitude(shake, amplitude);
    shakes.set_decay(shake, decay);
    shake
}

/// F9 \[fixed\]. Starts a shake of `amplitude` that decays by `decay`, with a
/// source at `position` (the fall-off by the camera's distance applies).
#[doc(alias = "func_800E1610")]
pub fn start_shake_at<W: CameraState + EngineWorld>(
    world: &mut W,
    axis: ShakeAxis,
    amplitude: f32,
    decay: f32,
    position: &Vec3,
) -> ShakeRef {
    let shake = acquire_shake(world, axis);
    let shakes = &mut world.cameras_mut().shakes;
    shakes.set_amplitude(shake, amplitude);
    shakes.set_decay(shake, decay);
    shakes.set_position(shake, position);
    shake
}

/// F9 \[fixed\]. Starts a shake that follows a curve of `count` points: state
/// [`ShakeState::Curve`], the peak, the clock 0, the length `duration`, the
/// sign of the peak (1 for 0 and above), and the source position when given.
///
/// # Panics
///
/// As [`Shakes::set_curve`].
#[doc(alias = "func_800E1664")]
pub fn start_curve_shake<W: CameraState + EngineWorld>(
    world: &mut W,
    axis: ShakeAxis,
    peak: f32,
    duration: f32,
    position: Option<&Vec3>,
    curve: &[CurvePoint],
    count: i16,
) -> ShakeRef {
    let shake = acquire_shake(world, axis);
    let shakes = &mut world.cameras_mut().shakes;
    shakes.set_curve(shake, curve, count);
    let record = shakes.record_mut(shake);
    record.state = ShakeState::Curve;
    record.peak = peak;
    record.timer = 0.0;
    record.duration = duration;
    record.sign = if peak >= 0.0 { 1.0 } else { -1.0 };
    if let Some(position) = position {
        shakes.set_position(shake, position);
    }
    shake
}

/// F10 \[fixed\]. Stops the ten shakes (the original returns nothing useful
/// \[D: no return value\]).
#[doc(alias = "func_800E1748")]
pub fn stop_all_shakes<W: CameraState>(world: &mut W) {
    let shakes = &mut world.cameras_mut().shakes;
    for slot in 0..SHAKE_COUNT {
        shakes.stop(ShakeRef(slot as i32));
    }
}

/// F11 \[fixed\]. The map's load (`CameraWorld::init_shakes`): every record
/// free, its clock 0, without a source position, its position cleared, and
/// the defaults ([`set_defaults`]), one record after the other.
#[doc(alias = "func_800E1788")]
pub fn init_shakes<W: CameraState + ManagerWorld>(world: &mut W) {
    for slot in 0..SHAKE_COUNT {
        let shake = ShakeRef(slot as i32);
        let record = world.cameras_mut().shakes.record_mut(shake);
        record.state = ShakeState::Free;
        record.timer = 0.0;
        record.has_position = false;
        vec3::clear(&mut record.position);
        set_defaults(world, shake);
    }
}

/// F12 \[fixed\]. A frame of the ten shakes (`CameraWorld::update_shakes`),
/// with the frame's time step. A started shake takes the sign of its offset
/// and becomes a swinging one. A swinging one: with a clock, the clock runs
/// down (not below 0) and, every other frame, the offset follows the ramp
/// (from the start at the clock's end to the end at its beginning); without
/// one, the offset is multiplied by the square of the decay every other frame;
/// then the phase and the sign flip, and the shake stops when its decay is
/// not 1 and its offset is below 0.001 in size. A curve shake runs its clock
/// up to its length, takes the curve's value at the clock's share of the
/// length times the peak, and flips the sign, and stops once the clock has
/// reached the length.
///
/// # Panics
///
/// "shake curve too long" for a curve shake whose `curve_count` is above eight,
/// and `curve_lookup::evaluate`'s panic for one without points: no function
/// here stores either.
#[doc(alias = "func_800E1804")]
pub fn update_shakes<W: CameraState + EngineWorld>(world: &mut W) {
    let step = world.frame_time().delta();
    let shakes = &mut world.cameras_mut().shakes;
    for slot in 0..SHAKE_COUNT {
        let record = &mut shakes.records[slot];
        match record.state {
            ShakeState::Started => {
                record.sign = if record.amplitude >= 0.0 { 1.0 } else { -1.0 };
                record.state = ShakeState::Swinging;
                record.phase = false;
            }
            ShakeState::Swinging => {
                if record.timer != 0.0 {
                    record.timer = max_f32(0.0, record.timer - step);
                    if record.phase {
                        record.amplitude = remap_clamped(
                            record.timer,
                            record.duration,
                            0.0,
                            record.ramp_start,
                            record.peak,
                        );
                    }
                } else if record.phase {
                    record.amplitude *= record.decay * record.decay;
                }
                record.phase = !record.phase;
                record.sign = -record.sign;
                if record.decay != 1.0 && abs_f32(record.amplitude) < 0.001 {
                    shakes.stop(ShakeRef(slot as i32));
                }
            }
            ShakeState::Curve => {
                if record.timer < record.duration {
                    record.timer = min_f32(record.duration, record.timer + step);
                    let count = usize::from(record.curve_count);
                    assert!(count <= CURVE_POINTS, "shake curve too long");
                    record.amplitude = curve_lookup::evaluate(
                        &record.curve[..count],
                        record.timer / record.duration,
                    ) * record.peak;
                    record.sign = -record.sign;
                } else {
                    shakes.stop(ShakeRef(slot as i32));
                }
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

    #[test]
    fn a_shake_outside_the_ten_panics() {
        let shakes = Shakes::default();
        for shake in [-1, 10, i32::MAX] {
            let caught = std::panic::catch_unwind(|| shakes.amplitude(ShakeRef(shake)));
            let message = *caught.unwrap_err().downcast::<&str>().unwrap();
            assert_eq!(message, "shake out of range");
        }
    }

    #[test]
    fn the_stores_set_their_fields_and_stop_frees_the_record() {
        let mut shakes = Shakes::default();
        let shake = ShakeRef(3);
        shakes.set_amplitude(shake, 5.0);
        shakes.set_decay(shake, 0.5);
        shakes.set_min_scale(shake, 0.25);
        shakes.set_range(shake, 10.0, 20.0);
        shakes.set_position(shake, &Vec3::new(1.0, 2.0, 3.0));
        let record = shakes.record(shake);
        assert_eq!(
            (record.amplitude, record.decay, record.min_scale),
            (5.0, 0.5, 0.25)
        );
        assert_eq!((record.near, record.far), (10.0, 20.0));
        assert!(record.has_position);
        assert_eq!(record.position, Vec3::new(1.0, 2.0, 3.0));
        shakes.record_mut(shake).state = ShakeState::Swinging;
        assert!(shakes.is_running(shake));
        shakes.stop(shake);
        assert!(!shakes.is_running(shake));
        assert!(!shakes.record(shake).has_position);
        assert_eq!(shakes.amplitude(shake), 5.0);
    }

    #[test]
    fn a_ramp_runs_from_the_offset_now_by_the_change() {
        let mut shakes = Shakes::default();
        let shake = ShakeRef(0);
        shakes.set_amplitude(shake, 10.0);
        shakes.ramp(shake, -4.0, 2.5);
        let record = shakes.record(shake);
        assert_eq!((record.ramp_start, record.peak), (10.0, 6.0));
        assert_eq!((record.timer, record.duration), (2.5, 2.5));
    }

    #[test]
    fn a_curve_of_up_to_eight_points_is_stored() {
        let mut shakes = Shakes::default();
        let curve: Vec<CurvePoint> = (0..8)
            .map(|i| CurvePoint {
                x: i as f32,
                y: 2.0 * i as f32,
            })
            .collect();
        shakes.set_curve(ShakeRef(1), &curve, 8);
        assert_eq!(shakes.record(ShakeRef(1)).curve_count, 8);
        assert_eq!(shakes.record(ShakeRef(1)).curve[7], curve[7]);
        shakes.set_curve(ShakeRef(1), &curve, 2);
        assert_eq!(shakes.record(ShakeRef(1)).curve_count, 2);
        assert_eq!(
            shakes.record(ShakeRef(1)).curve[7],
            curve[7],
            "the rest stays"
        );
        for count in [9, -1] {
            let caught = std::panic::catch_unwind(|| {
                Shakes::default().set_curve(ShakeRef(0), &[CurvePoint::default(); 8], count);
            });
            let message = *caught.unwrap_err().downcast::<&str>().unwrap();
            assert_eq!(message, "shake curve too long");
        }
    }
}
