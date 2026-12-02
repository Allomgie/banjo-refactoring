//! `subsystems::paths::timed_spline` (TU `su/splinet.c`): a spline whose keys have times.
//!
//! Ports all 29 functions of the TU (plan `plans/4d/l8/timed_spline.md`, wave 4d, group L8; the originals are
//! the aliases of the items). A timed spline is a record its holder keeps (the pod's node camera, the mine
//! cart and the clockwork mouse): `count` keys, each with a time in frames, flags and a speed in percent, up
//! to two vector and three scalar channels of `count` points, a current time, and the samples at it. Two keys
//! at one time are a cut; a key with [`KeyFlags::BRANCH`] and the next key at the same time are a branch that
//! the time waits at until the game flag [`BRANCH_FLAG`] is set.
//!
//! # State
//!
//! The original works in one heap block (a header of 0x5C bytes, then the key tables and the channels at
//! self-relative offsets that `new` lays out). The port keeps the same data in [`TimedSpline`]: the tables
//! and channels are owned `Vec`s (D-20), the offsets and the channel counts follow from them. The holder
//! owns the record; no state lives in the root `Paths`.
//!
//! # Equivalence decisions
//!
//! - The functions that touch the game flags are free functions over [`ProgressWorld`]:
//!   [`new_timed_spline`] (`_19`, whose last step clears [`BRANCH_FLAG`]) and [`advance_timed_spline`] (`_16`).
//! - The three originals that size and lay out a block (`_18`, `func_8080111C`, `func_808011B8`) are
//!   [`TimedSpline::new`], which allocates the tables.
//! - `func_80800048` and `func_80800068` are two maskings of one halfword: [`TimedSpline::key_has`].
//! - `func_80800620` and `func_808007D0` return a window and a parameter; the original writes two locals
//!   through pointers ([`TimedKeyWindow`]).
//! - The original passes the sampling time as an integer register because of a K&R declaration; here it
//!   is an `f32`.
//!
//! # Assumptions
//!
//! \[A\] `new` leaves the key times and the header words it does not write (`flags`, the cut byte) at
//! zero; the original's block is not cleared (the carts' and the clockwork mouse's blocks are, the node
//! camera's is a heap block). No function of the game writes `flags`, so a spline never loops here
//! (DEVIATIONS row "a timed spline never loops").
//!
//! # Panics (glitch candidates)
//!
//! G1 an unwrap bit of 8 or more; G2 a spline of no keys asked for its length or searched; G3 a channel or key
//! beyond the table (the original follows an offset slot `new` never wrote); G4 `set_time` on a looping
//! spline of length 0 or less (the original loops for ever). Each has its message below.

use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{remap_clamped, unwrap_keyframe_angles};
use bt_core::math::spline::{
    catmull_rom_derivative, catmull_rom_position, catmull_rom_position_1d,
};
use bt_core::math::vec3::{self, Vec3};

use crate::subsystems::progress::{GameFlag, ProgressWorld};

/// The game flag a branch key waits for (`0x644`, cleared by [`new_timed_spline`], tested and cleared by
/// [`advance_timed_spline`]).
pub const BRANCH_FLAG: GameFlag = GameFlag(0x644);
/// The most vector channels a spline has (the original's third channel would overlap `direction`).
pub const MAX_VECTOR_CHANNELS: usize = 2;
/// The most scalar channels a spline has.
pub const MAX_SCALAR_CHANNELS: usize = 3;
/// The channels the unwrap set holds (one byte of the header).
pub const UNWRAP_BITS: i32 = 8;

/// The range of the parameter the window maps a key interval onto.
const PARAMETER_LOW: f32 = 0.333;
/// See [`PARAMETER_LOW`].
const PARAMETER_HIGH: f32 = 0.666;
/// The samples of the arc length table.
const ARC_SAMPLES: usize = 30;
/// One step of the arc length table, in the parameter.
const ARC_STEP: f32 = 0.034_482_76;

/// The flag bits of a timed spline's key (L8 `timed_spline.md`, T1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct KeyFlags(pub i16);

impl KeyFlags {
    /// A branch: the time waits here until [`BRANCH_FLAG`] is set (when the next key has the same time).
    pub const BRANCH: KeyFlags = KeyFlags(0x1);
    /// The key ends a section: the window's last key repeats it.
    pub const ENDS_SECTION: KeyFlags = KeyFlags(0x2);
    /// The key starts a section: the window's first key repeats it.
    pub const STARTS_SECTION: KeyFlags = KeyFlags(0x4);

    /// Whether any bit of `mask` is set.
    #[must_use]
    pub fn contains(self, mask: KeyFlags) -> bool {
        self.0 & mask.0 != 0
    }
}

/// The four keys around a time and where the time lies between the middle two (T3).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TimedKeyWindow {
    /// The keys before, at, after and behind the time's segment.
    pub keys: [i16; 4],
    /// The time's place between the keys 1 and 2, as a parameter of the four-point curve.
    pub t: f32,
}

/// T20. A follower of a spline whose keys have times (`su/splinet.c`: a header of 0x5C bytes). Owner:
/// group L8. Held by the pod's node camera (L1, P4-13) and the kinds of wave 5.
///
/// Every table and channel holds `count` entries (built by [`TimedSpline::new`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimedSpline {
    /// The samples of the vector channels (+0x00, +0x0C).
    pub vector_samples: [Vec3; 2],
    /// The derivative of channel 0 at the sample (+0x18).
    pub direction: Vec3,
    /// The samples of the scalar channels (+0x24).
    pub scalar_samples: [f32; 3],
    /// The time of each key, in frames.
    pub key_times: Vec<i16>,
    /// The flags of each key.
    pub key_flags: Vec<KeyFlags>,
    /// The speed of each key in percent (-1 is none).
    pub key_speeds: Vec<i16>,
    /// The points of each vector channel, a point per key.
    pub vector_channels: Vec<Vec<Vec3>>,
    /// The values of each scalar channel, a value per key.
    pub scalar_channels: Vec<Vec<f32>>,
    /// The current time (+0x44).
    pub time: f32,
    /// The time before it was last moved (+0x48).
    pub previous_time: f32,
    /// The cached segment of the last search (+0x4C).
    pub segment: i16,
    /// The number of keys (+0x4E).
    pub count: i16,
    /// The channels that unwrap their angles, a bit each (+0x50).
    pub unwrapped_channels: u8,
    /// Whether the sample crossed a cut (+0x53).
    pub cut_crossed: u8,
    /// The header word at +0x54: bit 1 makes the time loop.
    pub flags: u32,
    /// 1 while a sample is being taken (+0x58).
    pub sampling: u8,
}

impl TimedSpline {
    /// `_susplinet_entrypoint_18`, `func_8080111C_susplinet`, `func_808011B8_susplinet` and the stores of
    /// `_susplinet_entrypoint_19` without its last step: a track of `count` keys; no flags, no speeds. A
    /// holder makes one with [`new_timed_spline`], which also clears the game flag.
    ///
    /// The counts are stored low (`count` as 16 bits, the channel counts as 8).
    ///
    /// # Panics
    ///
    /// "timed spline: {n} vector channels" and "timed spline: {n} scalar channels" beyond
    /// [`MAX_VECTOR_CHANNELS`] and [`MAX_SCALAR_CHANNELS`].
    #[doc(alias = "susplinet_entrypoint_18")]
    #[doc(alias = "func_8080111C_susplinet")]
    #[doc(alias = "func_808011B8_susplinet")]
    #[must_use]
    pub fn new(count: i32, vector_channels: i32, scalar_channels: i32) -> TimedSpline {
        let count = count as i16;
        let vector_channels = usize::from(vector_channels as u8);
        let scalar_channels = usize::from(scalar_channels as u8);
        assert!(
            vector_channels <= MAX_VECTOR_CHANNELS,
            "timed spline: {vector_channels} vector channels"
        );
        assert!(
            scalar_channels <= MAX_SCALAR_CHANNELS,
            "timed spline: {scalar_channels} scalar channels"
        );
        let keys = usize::try_from(count).unwrap_or(0);
        TimedSpline {
            key_times: vec![0; keys],
            key_flags: vec![KeyFlags::default(); keys],
            key_speeds: vec![-1; keys],
            vector_channels: vec![vec![Vec3::ZERO; keys]; vector_channels],
            scalar_channels: vec![vec![0.0; keys]; scalar_channels],
            count,
            ..TimedSpline::default()
        }
    }

    /// `_susplinet_entrypoint_0`. Sets or clears flag bits of a key; clearing subtracts the mask when any
    /// of its bits is set (the original's arithmetic, 16 bits wide).
    ///
    /// # Panics
    ///
    /// "timed spline: key {key} of {count}" for a key beyond the table.
    #[doc(alias = "susplinet_entrypoint_0")]
    pub fn set_key_flags(&mut self, key: i32, mask: KeyFlags, on: bool) {
        let index = self.key_index(key);
        let flags = &mut self.key_flags[index];
        if on {
            flags.0 |= mask.0;
        } else if flags.contains(mask) {
            flags.0 = flags.0.wrapping_sub(mask.0);
        }
    }

    /// `func_80800048_susplinet` (mask [`KeyFlags::STARTS_SECTION`]) and `func_80800068_susplinet` (mask
    /// [`KeyFlags::ENDS_SECTION`]): whether a key has any bit of the mask.
    ///
    /// # Panics
    ///
    /// "timed spline: key {key} of {count}" for a key beyond the table.
    #[doc(alias = "func_80800048_susplinet")]
    #[doc(alias = "func_80800068_susplinet")]
    #[must_use]
    pub fn key_has(&self, key: i32, mask: KeyFlags) -> bool {
        self.key_flags[self.key_index(key)].contains(mask)
    }

    /// `_susplinet_entrypoint_1`. Sets or clears whether a channel unwraps its angles.
    ///
    /// # Panics
    ///
    /// "timed spline: unwrap bit {channel}" for a channel of 8 or more (G1: the original writes the
    /// bytes behind the set, the channel counts).
    #[doc(alias = "susplinet_entrypoint_1")]
    pub fn set_unwraps_channel(&mut self, channel: i32, on: bool) {
        let bit = Self::unwrap_bit(channel);
        if on {
            self.unwrapped_channels |= bit;
        } else {
            self.unwrapped_channels &= !bit;
        }
    }

    /// `func_808000FC_susplinet`. Whether a channel unwraps its angles.
    ///
    /// # Panics
    ///
    /// "timed spline: unwrap bit {channel}" for a channel of 8 or more (G1).
    #[doc(alias = "func_808000FC_susplinet")]
    #[must_use]
    pub fn unwraps_channel(&self, channel: i32) -> bool {
        self.unwrapped_channels & Self::unwrap_bit(channel) != 0
    }

    /// `_susplinet_entrypoint_2`. Whether the time has reached the last key.
    ///
    /// # Panics
    ///
    /// "timed spline: no keys" for a spline of no keys (G2: the original reads the halfword before the
    /// table).
    #[doc(alias = "susplinet_entrypoint_2")]
    #[must_use]
    pub fn is_finished(&self) -> bool {
        f32::from(self.last_key_time()) <= self.time
    }

    /// `_susplinet_entrypoint_3`. The last key's time.
    ///
    /// # Panics
    ///
    /// "timed spline: no keys" for a spline of no keys (G2).
    #[doc(alias = "susplinet_entrypoint_3")]
    #[must_use]
    pub fn length(&self) -> i32 {
        i32::from(self.last_key_time())
    }

    /// `_susplinet_entrypoint_4`. As [`TimedSpline::crossed`], with the current time moved on by one frame
    /// (`frame_time` times 100, the original's `func_800D8FF8`).
    #[doc(alias = "susplinet_entrypoint_4")]
    #[must_use]
    pub fn crosses_this_frame(&self, time: f32, frame_time: f32) -> bool {
        self.previous_time <= time && time < frame_time * 100.0 + self.time
    }

    /// `_susplinet_entrypoint_5`. Whether `time` lies between the previous and the current time.
    #[doc(alias = "susplinet_entrypoint_5")]
    #[must_use]
    pub fn crossed(&self, time: f32) -> bool {
        self.previous_time <= time && time < self.time
    }

    /// `_susplinet_entrypoint_6`. The cut byte as it is.
    #[doc(alias = "susplinet_entrypoint_6")]
    #[must_use]
    pub fn cut_crossed(&self) -> u8 {
        self.cut_crossed
    }

    /// `_susplinet_entrypoint_7`. The sample of vector channel `channel` (the original copies it out).
    ///
    /// # Panics
    ///
    /// "timed spline: vector sample {channel}" beyond the two samples.
    #[doc(alias = "susplinet_entrypoint_7")]
    #[must_use]
    pub fn vector_sample(&self, channel: i32) -> Vec3 {
        usize::try_from(channel)
            .ok()
            .and_then(|index| self.vector_samples.get(index))
            .copied()
            .unwrap_or_else(|| panic!("timed spline: vector sample {channel}"))
    }

    /// `_susplinet_entrypoint_8`. The sampled scalar of a channel.
    ///
    /// # Panics
    ///
    /// "timed spline: scalar sample {channel}" beyond the three samples.
    #[doc(alias = "susplinet_entrypoint_8")]
    #[must_use]
    pub fn scalar(&self, channel: i32) -> f32 {
        usize::try_from(channel)
            .ok()
            .and_then(|index| self.scalar_samples.get(index))
            .copied()
            .unwrap_or_else(|| panic!("timed spline: scalar sample {channel}"))
    }

    /// `_susplinet_entrypoint_9`. The current time.
    #[doc(alias = "susplinet_entrypoint_9")]
    #[must_use]
    pub fn time(&self) -> f32 {
        self.time
    }

    /// `_susplinet_entrypoint_10`. Stores the time, not below 0; a looping spline wraps it by its length.
    ///
    /// # Panics
    ///
    /// "timed spline: no keys" for a spline of no keys (G2); "timed spline: loops for ever" for a looping
    /// spline of length 0 or less with a time beyond it (G4: the original never returns).
    #[doc(alias = "susplinet_entrypoint_10")]
    pub fn set_time(&mut self, time: f32) {
        let length = self.length();
        let mut time = time;
        if time < 0.0 {
            time = 0.0;
        }
        if self.loops() {
            let length = length as f32;
            while length < time {
                assert!(length > 0.0, "timed spline: loops for ever");
                time -= length;
            }
        }
        self.time = time;
    }

    /// `_susplinet_entrypoint_11`. Stores the previous time.
    #[doc(alias = "susplinet_entrypoint_11")]
    pub fn set_previous_time(&mut self, time: f32) {
        self.previous_time = time;
    }

    /// `_susplinet_entrypoint_12`. The key times.
    #[doc(alias = "susplinet_entrypoint_12")]
    pub fn key_times_mut(&mut self) -> &mut [i16] {
        &mut self.key_times
    }

    /// `_susplinet_entrypoint_13`. The key speeds (-1 is none).
    #[doc(alias = "susplinet_entrypoint_13")]
    pub fn key_speeds_mut(&mut self) -> &mut [i16] {
        &mut self.key_speeds
    }

    /// `_susplinet_entrypoint_14`. The points of a vector channel.
    ///
    /// # Panics
    ///
    /// "timed spline: no vector channel {channel}" (G3).
    #[doc(alias = "susplinet_entrypoint_14")]
    #[must_use]
    pub fn vector_channel(&self, channel: i32) -> &[Vec3] {
        usize::try_from(channel)
            .ok()
            .and_then(|index| self.vector_channels.get(index))
            .unwrap_or_else(|| panic!("timed spline: no vector channel {channel}"))
    }

    /// `_susplinet_entrypoint_14`, for writing.
    ///
    /// # Panics
    ///
    /// "timed spline: no vector channel {channel}" (G3).
    #[doc(alias = "susplinet_entrypoint_14")]
    pub fn vector_channel_mut(&mut self, channel: i32) -> &mut [Vec3] {
        usize::try_from(channel)
            .ok()
            .and_then(|index| self.vector_channels.get_mut(index))
            .unwrap_or_else(|| panic!("timed spline: no vector channel {channel}"))
    }

    /// `_susplinet_entrypoint_15`. The values of a scalar channel.
    ///
    /// # Panics
    ///
    /// "timed spline: no scalar channel {channel}" (G3).
    #[doc(alias = "susplinet_entrypoint_15")]
    #[must_use]
    pub fn scalar_channel(&self, channel: i32) -> &[f32] {
        usize::try_from(channel)
            .ok()
            .and_then(|index| self.scalar_channels.get(index))
            .unwrap_or_else(|| panic!("timed spline: no scalar channel {channel}"))
    }

    /// `_susplinet_entrypoint_15`, for writing.
    ///
    /// # Panics
    ///
    /// "timed spline: no scalar channel {channel}" (G3).
    #[doc(alias = "susplinet_entrypoint_15")]
    pub fn scalar_channel_mut(&mut self, channel: i32) -> &mut [f32] {
        usize::try_from(channel)
            .ok()
            .and_then(|index| self.scalar_channels.get_mut(index))
            .unwrap_or_else(|| panic!("timed spline: no scalar channel {channel}"))
    }

    /// `_susplinet_entrypoint_17`. Samples the track at its current time: the vector and scalar samples,
    /// `direction` and `cut_crossed`. `sampling` is 1 while it runs.
    ///
    /// # Panics
    ///
    /// When the current time is not a number: the conversion to the segment stops (the original traps),
    /// with `sampling` left at 1.
    #[doc(alias = "susplinet_entrypoint_17")]
    pub fn sample(&mut self) {
        self.sampling = 1;
        self.sample_at(self.time);
        self.sampling = 0;
    }

    /// Whether the time loops (bit 1 of `flags`; nothing writes it, so never).
    #[must_use]
    pub fn loops(&self) -> bool {
        self.flags & 2 != 0
    }

    /// The last key's time.
    fn last_key_time(&self) -> i16 {
        *self.key_times.last().expect("timed spline: no keys")
    }

    /// The index of a key.
    fn key_index(&self, key: i32) -> usize {
        usize::try_from(key)
            .ok()
            .filter(|&index| index < self.key_flags.len())
            .unwrap_or_else(|| panic!("timed spline: key {key} of {}", self.key_flags.len()))
    }

    /// The bit of a channel in the unwrap set.
    fn unwrap_bit(channel: i32) -> u8 {
        assert!(
            (0..UNWRAP_BITS).contains(&channel),
            "timed spline: unwrap bit {channel}"
        );
        1 << channel
    }

    /// The time of a key as a float.
    fn key_time(&self, key: i16) -> f32 {
        f32::from(self.key_times[self.key_index(i32::from(key))])
    }

    /// `func_80800384_susplinet`. The segment (the last key at or below `time`), searched from the cached
    /// one forwards or backwards; the cache is stored.
    ///
    /// The original reads the halfword behind the time table when the search runs off the last key; the
    /// answer does not depend on it, the port takes a value that decides nothing.
    ///
    /// # Panics
    ///
    /// "timed spline: no keys"; "timed spline: segment {segment} of {count}" for a cache beyond the table.
    #[doc(alias = "func_80800384_susplinet")]
    fn find_segment(&mut self, time: i16) -> i16 {
        let times = &self.key_times;
        let last = i32::from(self.count) - 1;
        assert!(!times.is_empty(), "timed spline: no keys");
        let mut index = usize::try_from(self.segment)
            .ok()
            .filter(|&index| index < times.len())
            .unwrap_or_else(|| panic!("timed spline: segment {} of {}", self.segment, times.len()));
        // Behind the table the original reads another field; no result depends on it (`index < last` fails).
        let at = |index: usize| times.get(index).copied().unwrap_or(i16::MIN);
        if time < times[index] && index > 0 {
            loop {
                index -= 1;
                if !(time < times[index] && index > 0) {
                    break;
                }
            }
        }
        if at(index + 1) < time && (index as i32) < last {
            loop {
                index += 1;
                if !(at(index + 1) < time && (index as i32) < last) {
                    break;
                }
            }
        }
        self.segment = index as i16;
        self.segment
    }

    /// `func_80800620_susplinet`. The four keys around `time` (wrapping when the spline loops, a section's
    /// first and last key repeated at its ends) and the parameter between the middle two.
    ///
    /// # Panics
    ///
    /// When `time` is not a number or beyond the 32-bit range (the conversion traps).
    #[doc(alias = "func_80800620_susplinet")]
    fn key_window(&mut self, time: f32) -> TimedKeyWindow {
        let segment = self.find_segment(truncate_to_i32(time) as i16);
        let count = self.count;
        let mut keys = [segment.wrapping_sub(1), segment, segment.wrapping_add(1), 0];
        if self.loops() {
            if keys[2] >= count {
                keys[2] = keys[2].wrapping_sub(count).wrapping_add(1);
            }
            keys[3] = keys[2].wrapping_add(1);
            if keys[3] >= count {
                keys[3] = keys[3].wrapping_sub(count).wrapping_add(1);
            }
            if keys[0] < 0 {
                keys[0] = count.wrapping_add(keys[0]).wrapping_sub(1);
            }
        } else {
            if keys[2] >= count {
                keys[2] = count.wrapping_sub(1);
            }
            keys[3] = keys[2].wrapping_add(1);
            if keys[3] >= count {
                keys[3] = count.wrapping_sub(1);
            }
            if keys[0] < 0 {
                keys[0] = 0;
            }
        }
        if self.key_has(i32::from(keys[1]), KeyFlags::STARTS_SECTION) {
            keys[0] = keys[1];
        }
        if self.key_has(i32::from(keys[2]), KeyFlags::ENDS_SECTION) {
            keys[3] = keys[2];
        }
        let t = remap_clamped(
            time,
            self.key_time(keys[1]),
            self.key_time(keys[2]),
            PARAMETER_LOW,
            PARAMETER_HIGH,
        );
        TimedKeyWindow { keys, t }
    }

    /// `func_808007D0_susplinet`. The curve parameter of channel 0 at `time` when the keys have speeds: the
    /// segment's arc length from 30 samples of the curve, a trapezoid of the two keys' speeds over the
    /// segment's duration, and the sample the covered distance falls into.
    #[doc(alias = "func_808007D0_susplinet")]
    fn profiled_parameter(&self, time: f32, window: &TimedKeyWindow, points: &[Vec3; 4]) -> f32 {
        let start_time = self.key_time(window.keys[1]);
        let end_time = self.key_time(window.keys[2]);
        if end_time <= time {
            return PARAMETER_HIGH;
        }
        if time <= start_time {
            return PARAMETER_LOW;
        }
        if vec3::is_near(&points[1], &points[2], 25.0) {
            return remap_clamped(time, start_time, end_time, PARAMETER_LOW, PARAMETER_HIGH);
        }
        let arc = arc_lengths(points);
        let start_speed =
            f32::from(self.key_speeds[self.key_index(i32::from(window.keys[1]))]) * 0.01;
        let end_speed =
            f32::from(self.key_speeds[self.key_index(i32::from(window.keys[2]))]) * 0.01;
        let duration = end_time - start_time;
        let mid_speed = (((arc[ARC_SAMPLES - 1] * 4.0) / duration - start_speed) - end_speed) * 0.5;
        let fraction = remap_clamped(time, start_time, end_time, 0.0, 1.0);
        let middle = start_time + 0.5 * duration;
        let (speed, half_fraction, edge_speed) = if fraction < 0.5 {
            (
                remap_clamped(time, start_time, middle, start_speed, mid_speed),
                remap_clamped(time, start_time, middle, 0.0, 1.0),
                start_speed,
            )
        } else {
            (
                remap_clamped(time, middle, end_time, mid_speed, end_speed),
                remap_clamped(time, middle, end_time, 0.0, 1.0),
                mid_speed,
            )
        };
        // The original has the sum in both orders for either branch; they are the same sum.
        let mut distance = (edge_speed + speed) * 0.25 * duration * half_fraction;
        if 0.5 <= fraction {
            distance += (0.25 * duration) * (start_speed + mid_speed);
        }
        let mut sample = 0;
        while sample < ARC_SAMPLES - 2 && arc[sample + 1] < distance {
            sample += 1;
        }
        let distance = remap_clamped(
            distance,
            arc[sample],
            arc[sample + 1],
            sample as f32 * ARC_STEP,
            (sample + 1) as f32 * ARC_STEP,
        );
        remap_clamped(distance, 0.0, 1.0, PARAMETER_LOW, PARAMETER_HIGH)
    }

    /// `func_80800D3C_susplinet`. Samples the channels at `time` (clamped to the first and the last key); a
    /// spline of fewer than four keys samples nothing.
    ///
    /// # Panics
    ///
    /// "timed spline: no keys"; when the segment conversion traps (`time` not a number).
    #[doc(alias = "func_80800D3C_susplinet")]
    fn sample_at(&mut self, time: f32) {
        let last = f32::from(self.last_key_time());
        let first = f32::from(self.key_times[0]);
        let time = if last < time {
            last
        } else if time < first {
            first
        } else {
            time
        };
        if self.count < 4 {
            return;
        }
        let mut window = self.key_window(time);
        let keys = window.keys.map(key_slot);
        let crossed_cut = keys[0] != keys[1]
            && self.key_times[keys[0]] == self.key_times[keys[1]]
            && self.crossed(f32::from(self.key_times[keys[1]]));
        self.cut_crossed = u8::from(crossed_cut);
        for channel in 0..self.vector_channels.len() {
            let mut points = keys.map(|key| self.vector_channels[channel][key]);
            if channel == 0 && self.key_speeds[0] != -1 {
                window.t = self.profiled_parameter(time, &window, &points);
            }
            if self.unwraps_channel(channel as i32) {
                unwrap_points(&mut points);
            }
            self.vector_samples[channel] = catmull_rom_position(window.t, &points);
            if channel == 0 {
                self.direction = catmull_rom_derivative(window.t, &points);
            }
        }
        for channel in 0..self.scalar_channels.len() {
            let points = keys.map(|key| self.scalar_channels[channel][key]);
            self.scalar_samples[channel] = catmull_rom_position_1d(window.t, &points);
        }
    }
}

/// A key of a window as an index (the keys of a window are not negative).
fn key_slot(key: i16) -> usize {
    usize::try_from(key).unwrap_or_else(|_| panic!("timed spline: key {key}"))
}

/// The 30 arc lengths of the four-point curve at the parameters `PARAMETER_LOW` to `PARAMETER_HIGH`: the
/// first is 0, each next adds the distance between neighbouring samples (F21).
fn arc_lengths(points: &[Vec3; 4]) -> [f32; ARC_SAMPLES] {
    let mut arc = [0.0; ARC_SAMPLES];
    let mut previous = Vec3::ZERO;
    for index in 0..ARC_SAMPLES {
        let t = remap_clamped(
            index as f32,
            0.0,
            (ARC_SAMPLES - 1) as f32,
            PARAMETER_LOW,
            PARAMETER_HIGH,
        );
        let current = catmull_rom_position(t, points);
        arc[index] = if index > 0 {
            arc[index - 1] + vec3::distance(&previous, &current)
        } else {
            0.0
        };
        previous = current;
    }
    arc
}

/// `func_800F0EF0` on the four points of a window: each angle is moved by whole turns to lie within half a
/// turn of its predecessor's.
fn unwrap_points(points: &mut [Vec3; 4]) {
    let mut angles = [0.0; 12];
    for (point, chunk) in points.iter().zip(angles.chunks_exact_mut(3)) {
        chunk.copy_from_slice(&[point.x, point.y, point.z]);
    }
    unwrap_keyframe_angles(4, &mut angles);
    for (point, chunk) in points.iter_mut().zip(angles.chunks_exact(3)) {
        *point = Vec3::new(chunk[0], chunk[1], chunk[2]);
    }
}

/// `_susplinet_entrypoint_19`. A new timed spline of `count` keys, its game flag [`BRANCH_FLAG`] cleared
/// (the original's last step). A holder calls it through `PathWorld::new_timed_spline`.
///
/// # Panics
///
/// As [`TimedSpline::new`].
#[doc(alias = "susplinet_entrypoint_19")]
pub fn new_timed_spline<W: ProgressWorld>(
    world: &mut W,
    count: i32,
    vector_channels: i32,
    scalar_channels: i32,
) -> TimedSpline {
    let spline = TimedSpline::new(count, vector_channels, scalar_channels);
    world.clear_progress_flag(BRANCH_FLAG);
    spline
}

/// `_susplinet_entrypoint_16`. Moves a timed spline's time from `time` to `new_time`. Where `time`'s
/// segment ends at a key with [`KeyFlags::BRANCH`] and the next key has the same time, and `new_time`
/// reaches it, the game flag [`BRANCH_FLAG`] decides (and is cleared): clear, the time stays at the branch
/// key's time; set, it jumps behind the next key (plus one). Otherwise the time is `new_time` as
/// [`TimedSpline::set_time`] stores it.
///
/// # Panics
///
/// When `time` is not a number or beyond the 32-bit range (the conversion traps, nothing is stored);
/// "timed spline: no keys".
#[doc(alias = "susplinet_entrypoint_16")]
pub fn advance_timed_spline<W: ProgressWorld>(
    world: &mut W,
    spline: &mut TimedSpline,
    time: f32,
    new_time: f32,
) {
    let key = spline.find_segment(truncate_to_i32(time) as i16);
    let next = key.wrapping_add(1);
    let after = next.wrapping_add(1);
    if after >= spline.count {
        spline.set_time(new_time);
        return;
    }
    let (next_time, after_time) = (
        spline.key_times[key_slot(next)],
        spline.key_times[key_slot(after)],
    );
    if next_time != after_time || new_time < f32::from(next_time) {
        spline.set_time(new_time);
        return;
    }
    if spline.key_has(i32::from(next), KeyFlags::BRANCH) {
        if world.replace_progress_flag(BRANCH_FLAG, false) {
            spline.set_time((i32::from(after_time) + 1) as f32);
        } else {
            spline.set_time(f32::from(next_time));
        }
        return;
    }
    spline.set_time(new_time);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn four_keys() -> TimedSpline {
        let mut spline = TimedSpline::new(4, 1, 1);
        spline.key_times_mut().copy_from_slice(&[0, 10, 20, 30]);
        for (index, point) in spline.vector_channel_mut(0).iter_mut().enumerate() {
            *point = Vec3::new(index as f32, 0.0, 0.0);
        }
        spline
    }

    #[test]
    fn a_new_spline_has_no_flags_and_no_speeds() {
        let spline = TimedSpline::new(3, 2, 3);
        assert_eq!(spline.key_speeds, vec![-1; 3]);
        assert_eq!(spline.key_flags, vec![KeyFlags(0); 3]);
        assert_eq!(spline.vector_channels.len(), 2);
        assert_eq!(spline.scalar_channels.len(), 3);
        assert!(!spline.loops());
    }

    #[test]
    fn clearing_a_key_flag_subtracts_it_only_when_set() {
        let mut spline = TimedSpline::new(2, 0, 0);
        spline.set_key_flags(1, KeyFlags(7), true);
        spline.set_key_flags(1, KeyFlags::ENDS_SECTION, false);
        assert_eq!(spline.key_flags[1], KeyFlags(5));
        spline.set_key_flags(1, KeyFlags::ENDS_SECTION, false);
        assert_eq!(spline.key_flags[1], KeyFlags(5));
    }

    #[test]
    fn the_segment_search_moves_both_ways_and_caches() {
        let mut spline = four_keys();
        assert_eq!(spline.find_segment(25), 2);
        assert_eq!(spline.segment, 2);
        assert_eq!(spline.find_segment(5), 0);
        assert_eq!(spline.find_segment(100), 3);
    }

    #[test]
    fn sampling_a_straight_line_gives_the_point_between() {
        let mut spline = four_keys();
        spline.time = 15.0;
        spline.sample();
        assert_eq!(spline.sampling, 0);
        let sample = spline.vector_sample(0);
        assert!((sample.x - 1.5).abs() < 0.01, "{sample:?}");
    }

    #[test]
    #[should_panic(expected = "timed spline: unwrap bit 8")]
    fn an_unwrap_bit_of_eight_panics() {
        TimedSpline::new(1, 1, 0).set_unwraps_channel(8, true);
    }

    #[test]
    #[should_panic(expected = "timed spline: no keys")]
    fn the_length_of_no_keys_panics() {
        let _ = TimedSpline::new(0, 0, 0).length();
    }

    #[test]
    #[should_panic(expected = "timed spline: no vector channel 1")]
    fn a_channel_beyond_the_count_panics() {
        let _ = TimedSpline::new(2, 1, 0).vector_channel(1);
    }

    #[test]
    #[should_panic(expected = "timed spline: loops for ever")]
    fn a_looping_spline_of_no_length_panics() {
        let mut spline = TimedSpline::new(1, 0, 0);
        spline.flags = 2;
        spline.set_time(5.0);
    }
}
