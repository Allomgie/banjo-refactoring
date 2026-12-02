//! `subsystems::paths::spline_follower` (TU `overlays/su/spline.c`, overlay `suspline`): the spline
//! follower.
//!
//! A spline follower is a record its holder keeps (the pod's node camera; the saucer of peril of
//! wave 5): up to four vector channels and up to four scalar channels of `count` control points
//! each, a progress from 0 to 1 that advances by arc length along one vector channel at a speed
//! sampled from one scalar channel, and the samples of every channel at the progress. Keys can be
//! marked as cuts (the sample jumps over the segment after them), vector channels as angles
//! (unwrapped before they are sampled).
//!
//! **Provenance.** The original keeps the record in a block of its holder: a header of 0x8C bytes
//! and the channels behind it, with the channel offsets and counts in the header. The port is one
//! plain struct, [`SplineFollower`], with the channels as owned `Vec`s (D-20): the offsets and the
//! channel counts (+0x68 to +0x77, +0x88, +0x89) are derived from them, and the constructor
//! [`SplineFollower::new`] merges the original's size function, its initialiser and its
//! offset-table filler (`suspline_entrypoint_18`, `_19`, `func_80800C8C_suspline`). The TU has no
//! globals. The literals 0.99, 0.9999, 0.05, 0.333, 0.666 and 0.9998999834 are code.
//!
//! **Equivalence decisions.**
//! - The original's functions take the record's address; here the methods take `self`, and the
//!   window function ([`SplineFollower::key_window`]) returns its results (the key window with the
//!   progress a cut key moves it to) instead of writing through two pointers. Its callers store
//!   them in the original's order: nothing can stop between those stores.
//! - The key bits (+0x7E to +0x87) are one array of ten bytes. The unwrap bits of the vector
//!   channels are the bits 72 to 79 of the same array (the original reads them at +0x87 plus the
//!   channel divided by eight), so a cut key 72 to 79 marks a channel as an angle too.
//! - The fourth scalar channel's sample lands in `position.x` (the original's samples are laid out
//!   at +0x30, three scalars, and the position follows at +0x3C): the node camera's kind 6 has four
//!   scalar channels and reads the position later ([`SplineFollower::sample`],
//!   [`SplineFollower::scalar`]).
//! - A spline of fewer than two points has no linear evaluator; the original reads the next
//!   channel's first point (or the heap beyond the block). The port panics (G4).
//!
//! **Glitch candidates** (the original reads or writes beside its tables; the port panics with the
//! message named, a DEVIATIONS row each, reachability unknown): G1 a key bit from 80 on, or an
//! unwrap bit from 8 on; G2 a window key outside the channel (a progress outside 0 to 1, or a
//! non-looping progress above 1); G3 a channel index at or beyond the channel count; G4 a linear
//! evaluator over fewer than two points.
//!
//! The record's block in the world (`new_spline_follower_block`) is the saucer's: the function
//! resizes the actor's data block 1 as the original does and returns the record, which the holder
//! keeps until the typed block access of the kinds exists.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::world::ActorWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{remap_clamped, unwrap_keyframe_angles};
use bt_core::math::spline::{
    SplineKind, catmull_rom_position, catmull_rom_position_1d, linear_position, linear_position_1d,
    parameter_after_arc_length, quadratic_position, quadratic_position_1d,
};
use bt_core::math::vec3::{Vec3, distance, equal};

/// The most vector channels a follower has (the original's offset table has four slots).
pub const MAX_VECTOR_CHANNELS: usize = 4;
/// The most scalar channels a follower has.
pub const MAX_SCALAR_CHANNELS: usize = 4;
/// The number of cut keys a follower can mark (ten bytes of bits).
pub const KEY_BITS: usize = 80;

/// The size of the original's header; the block is this plus the channels.
const HEADER_SIZE: u32 = 0x8C;
/// The follower is finished from this progress on.
const FINISHED_FROM: f32 = 0.99;
/// The follower stops advancing from this progress on.
const ADVANCE_BELOW: f32 = 0.9999;
/// The sampling never goes beyond this progress (the original's literal 0.9998999834 is the same
/// float as 0.9999).
const SAMPLE_CLAMP: f32 = 0.9999;
/// The speed scale is never below this.
const MIN_SPEED_SCALE: f32 = 0.05;

/// T19. A follower of a spline with its own key data (`su/spline.c`: a header of 0x8C bytes and the
/// channels behind it). Owner: group L8. Held by the pod's node camera (L1, P4-13) and the kinds of
/// wave 5. The channels are owned `Vec`s, the offsets disappear (D-20).
///
/// Invariant: every channel holds `count` points.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SplineFollower {
    /// The samples of the vector channels at the progress (+0x00): the channel's position.
    pub vector_samples: [Vec3; MAX_VECTOR_CHANNELS],
    /// The samples of the first three scalar channels (+0x30); the fourth goes to `position.x`.
    pub scalar_samples: [f32; 3],
    /// The holder's current position (+0x3C).
    pub position: Vec3,
    /// The position before the last sample (+0x48).
    pub previous_position: Vec3,
    /// The factor on the speed, corrected towards a constant speed (+0x54).
    pub speed_scale: f32,
    /// The progress along the spline, 0 to 1 (+0x58).
    pub progress: f32,
    /// The progress before the last change (+0x5C).
    pub previous_progress: f32,
    /// The sampled speed (+0x60).
    pub speed: f32,
    /// The speed times the frame's time (+0x64).
    pub step: f32,
    /// The vector channels (the offsets +0x68 to +0x6F and the count +0x88 become the `Vec`s).
    pub vector_channels: Vec<Vec<Vec3>>,
    /// The scalar channels (the offsets +0x70 to +0x77 and the count +0x89).
    pub scalar_channels: Vec<Vec<f32>>,
    /// The number of points of every channel (+0x78).
    pub count: i16,
    /// The vector channel the progress advances along (+0x7A).
    pub path_channel: i16,
    /// The scalar channel the speed is sampled from (+0x7C).
    pub speed_channel: i16,
    /// The cut keys, one bit per key (+0x7E to +0x87); bits 72 to 79 are also the unwrap bits.
    pub key_bits: [u8; 10],
    /// Bit 0: paused. Bit 1: loops (+0x8A).
    pub flags: u8,
    /// Whether the last window jumped over a cut key: 0 or 1 (+0x8B).
    pub cut_jumped: u8,
}

/// The result of the key window ([`SplineFollower::key_window`]): the four keys around the
/// progress, the parameter inside the segment and the progress a cut moved to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyWindow {
    /// The four keys (previous, this, next, the one after).
    pub keys: [i16; 4],
    /// The parameter inside the segment, 0.333 to 0.666.
    pub t: f32,
    /// The progress after a cut first key: the start of the next segment. `None` when no cut.
    pub jumped_to: Option<f32>,
}

impl SplineFollower {
    /// A follower of `count` points per channel, with `vector_channels` vector channels and
    /// `scalar_channels` scalar channels: the original's size, initialiser and offset-table filler
    /// in one. The channels' points are zero; the holder fills every point.
    ///
    /// `path_channel` and `speed_channel` are the channels the progress follows and the speed is
    /// sampled from; the original stores them as halfwords.
    ///
    /// # Panics
    ///
    /// For a `count` below 1 or above 32767, or more than four vector or four scalar channels (the
    /// original's header holds four offset slots of each).
    #[doc(alias = "suspline_entrypoint_19")]
    #[doc(alias = "suspline_entrypoint_18")]
    #[doc(alias = "func_80800C8C_suspline")]
    pub fn new(
        count: i32,
        vector_channels: i32,
        scalar_channels: i32,
        path_channel: i32,
        speed_channel: i32,
    ) -> SplineFollower {
        let points = usize::try_from(count)
            .ok()
            .filter(|n| (1..=i16::MAX as usize).contains(n))
            .unwrap_or_else(|| panic!("a spline follower of {count} points per channel"));
        let channels = |n: i32, most: usize| {
            usize::try_from(n)
                .ok()
                .filter(|n| *n <= most)
                .unwrap_or_else(|| panic!("a spline follower of {n} channels of one kind"))
        };
        let vectors = channels(vector_channels, MAX_VECTOR_CHANNELS);
        let scalars = channels(scalar_channels, MAX_SCALAR_CHANNELS);
        SplineFollower {
            speed_scale: 1.0,
            previous_progress: -0.01,
            vector_channels: vec![vec![Vec3::ZERO; points]; vectors],
            scalar_channels: vec![vec![0.0; points]; scalars],
            count: count as i16,
            path_channel: path_channel as i16,
            speed_channel: speed_channel as i16,
            ..SplineFollower::default()
        }
    }

    /// Marks key `key` as a cut (or clears the mark): the sample jumps over the segment after it.
    ///
    /// # Panics
    ///
    /// G1: a key outside 0 to 79 (the original writes beside the bit set).
    #[doc(alias = "suspline_entrypoint_0")]
    pub fn set_cut_key(&mut self, key: i32, on: bool) {
        let (byte, bit) = Self::key_bit(key);
        if on {
            self.key_bits[byte] |= 1 << bit;
        } else {
            self.key_bits[byte] &= !(1 << bit);
        }
    }

    /// Whether key `key` is a cut.
    ///
    /// # Panics
    ///
    /// G1: a key outside 0 to 79.
    #[doc(alias = "func_80800074_suspline")]
    pub fn is_cut_key(&self, key: i32) -> bool {
        let (byte, bit) = Self::key_bit(key);
        self.key_bits[byte] & (1 << bit) != 0
    }

    /// Whether vector channel `channel` holds angles (unwrapped before it is sampled): the unwrap
    /// bit of the channel, the bits 72 to 79 of the key bits.
    ///
    /// # Panics
    ///
    /// G1: a channel from 8 on (the original reads the channel counts and the flags).
    #[doc(alias = "func_808000B4_suspline")]
    pub fn unwraps_channel(&self, channel: i32) -> bool {
        assert!(
            (0..8).contains(&channel),
            "G1: unwrap bit {channel} is outside the 8 bits of the original's byte"
        );
        self.key_bits[9] & (1 << channel) != 0
    }

    /// The byte and the bit of a key.
    fn key_bit(key: i32) -> (usize, u32) {
        assert!(
            (0..KEY_BITS as i32).contains(&key),
            "G1: cut key {key} is outside the {KEY_BITS} bits of the key set"
        );
        ((key / 8) as usize, (key & 7) as u32)
    }

    /// Whether the progress has reached the end (0.99).
    #[doc(alias = "suspline_entrypoint_1")]
    pub fn is_finished(&self) -> bool {
        self.progress >= FINISHED_FROM
    }

    /// Whether `mark` lies between the previous progress (included) and the progress (excluded).
    #[doc(alias = "suspline_entrypoint_2")]
    pub fn passed(&self, mark: f32) -> bool {
        self.previous_progress <= mark && mark < self.progress
    }

    /// The sample of vector channel `channel` at the progress (the position of the channel).
    ///
    /// # Panics
    ///
    /// G3: a channel beyond the four samples.
    #[doc(alias = "suspline_entrypoint_3")]
    pub fn vector_sample(&self, channel: i32) -> Vec3 {
        usize::try_from(channel)
            .ok()
            .and_then(|channel| self.vector_samples.get(channel))
            .copied()
            .unwrap_or_else(|| panic!("G3: vector sample {channel} is beyond the four samples"))
    }

    /// The sample of scalar channel `channel`; the fourth is held in `position.x` (see the module
    /// documentation).
    ///
    /// # Panics
    ///
    /// G3: a channel beyond the four samples.
    #[doc(alias = "suspline_entrypoint_4")]
    pub fn scalar(&self, channel: i32) -> f32 {
        match channel {
            0..=2 => self.scalar_samples[channel as usize],
            3 => self.position.x,
            _ => panic!("G3: scalar sample {channel} is beyond the four samples"),
        }
    }

    /// Stores the sample of scalar channel `channel`; the fourth goes into `position.x`.
    fn store_scalar_sample(&mut self, channel: usize, value: f32) {
        match self.scalar_samples.get_mut(channel) {
            Some(slot) => *slot = value,
            None => self.position.x = value,
        }
    }

    /// Sets the holder's position.
    #[doc(alias = "suspline_entrypoint_5")]
    pub fn set_position(&mut self, position: &Vec3) {
        self.position = *position;
    }

    /// The progress.
    #[doc(alias = "suspline_entrypoint_6")]
    pub fn progress(&self) -> f32 {
        self.progress
    }

    /// Whether the last window jumped over a cut key (the raw byte).
    #[doc(alias = "suspline_entrypoint_7")]
    pub fn cut_jumped(&self) -> u8 {
        self.cut_jumped
    }

    /// Sets the progress.
    #[doc(alias = "suspline_entrypoint_8")]
    pub fn set_progress(&mut self, progress: f32) {
        self.progress = progress;
    }

    /// Sets the previous progress.
    #[doc(alias = "suspline_entrypoint_9")]
    pub fn set_previous_progress(&mut self, progress: f32) {
        self.previous_progress = progress;
    }

    /// The control points of vector channel `channel`.
    ///
    /// # Panics
    ///
    /// G3: a channel at or beyond the channel count.
    #[doc(alias = "suspline_entrypoint_10")]
    pub fn vector_channel(&self, channel: i32) -> &[Vec3] {
        let count = self.vector_channels.len();
        usize::try_from(channel)
            .ok()
            .and_then(|channel| self.vector_channels.get(channel))
            .unwrap_or_else(|| panic!("G3: vector channel {channel} of {count} channels"))
    }

    /// The control points of vector channel `channel`, to change them.
    ///
    /// # Panics
    ///
    /// As [`SplineFollower::vector_channel`].
    pub fn vector_channel_mut(&mut self, channel: i32) -> &mut [Vec3] {
        let count = self.vector_channels.len();
        usize::try_from(channel)
            .ok()
            .and_then(|channel| self.vector_channels.get_mut(channel))
            .unwrap_or_else(|| panic!("G3: vector channel {channel} of {count} channels"))
    }

    /// The control points of scalar channel `channel`.
    ///
    /// # Panics
    ///
    /// G3: a channel at or beyond the channel count.
    #[doc(alias = "suspline_entrypoint_11")]
    pub fn scalar_channel(&self, channel: i32) -> &[f32] {
        let count = self.scalar_channels.len();
        usize::try_from(channel)
            .ok()
            .and_then(|channel| self.scalar_channels.get(channel))
            .unwrap_or_else(|| panic!("G3: scalar channel {channel} of {count} channels"))
    }

    /// The control points of scalar channel `channel`, to change them.
    ///
    /// # Panics
    ///
    /// As [`SplineFollower::scalar_channel`].
    pub fn scalar_channel_mut(&mut self, channel: i32) -> &mut [f32] {
        let count = self.scalar_channels.len();
        usize::try_from(channel)
            .ok()
            .and_then(|channel| self.scalar_channels.get_mut(channel))
            .unwrap_or_else(|| panic!("G3: scalar channel {channel} of {count} channels"))
    }

    /// Sets the flags byte (the low byte of `flags`; no caller in the game).
    #[doc(alias = "suspline_entrypoint_12")]
    pub fn set_flags(&mut self, flags: i32) {
        self.flags = flags as u8;
    }

    /// Whether the follower is paused (flag bit 0): it neither advances nor samples its speed.
    pub fn is_paused(&self) -> bool {
        self.flags & 1 != 0
    }

    /// Whether the spline loops (flag bit 1).
    pub fn loops(&self) -> bool {
        self.flags & 2 != 0
    }

    /// The four keys around `progress` (wrapped when the spline loops, else clamped at the ends),
    /// the parameter inside the segment, and the progress a cut moves to; `None` below four
    /// points, where no window is used. The caller stores `jumped_to` into its progress and sets
    /// [`SplineFollower::cut_jumped`] to whether there is one.
    ///
    /// The cut bits: a cut first key moves the progress to the start of the next segment, a cut
    /// second key ends the window there, a cut previous key starts it at the first.
    ///
    /// # Panics
    ///
    /// When `count` (or `count` - 1) times the progress does not convert to an integer (NaN,
    /// beyond 2^31); G2: a first key outside the channel (a progress outside 0 to 1, or a
    /// non-looping progress above 1).
    #[doc(alias = "func_80800224_suspline")]
    pub fn key_window(&self, progress: f32) -> Option<KeyWindow> {
        let count = i32::from(self.count);
        if count < 4 {
            return None;
        }
        let loops = self.loops();
        // A key past the end wraps (looping) or stops at the last (else).
        let fit = |key: i16| -> i16 {
            if i32::from(key) < count {
                key
            } else if loops {
                (i32::from(key) - count) as i16
            } else {
                (count - 1) as i16
            }
        };
        let scale = if loops { count } else { count - 1 };
        let truncated = truncate_to_i32(scale as f32 * progress);
        let key = truncated as i16;
        assert!(
            (0..count).contains(&i32::from(key)),
            "G2: window key {key} is outside the {count} points of the channel"
        );
        let mut keys = [0; 4];
        keys[1] = key;
        keys[0] = key.wrapping_sub(1);
        keys[2] = fit(key.wrapping_add(1));
        keys[3] = fit(keys[2].wrapping_add(1));
        if keys[0] < 0 {
            keys[0] = if loops {
                (i32::from(keys[0]) + count) as i16
            } else {
                0
            };
        }
        let points = count as f32;
        let segments = (count - 1) as f32;
        let mut progress = progress;
        let jumped_to = if self.is_cut_key(i32::from(keys[1])) {
            let next = (i32::from(keys[1]) + 1) as f32;
            progress = if loops {
                next / points
            } else {
                next / segments
            };
            Some(progress)
        } else {
            None
        };
        if self.is_cut_key(i32::from(keys[2])) {
            keys[3] = keys[2];
        }
        if self.is_cut_key(i32::from(keys[0])) {
            keys[0] = keys[1];
        }
        let t = if loops {
            remap_clamped(
                progress,
                f32::from(keys[1]) / points,
                (i32::from(keys[1]) + 1) as f32 / points,
                0.333,
                0.666,
            )
        } else {
            remap_clamped(
                progress,
                f32::from(keys[1]) / segments,
                f32::from(keys[2]) / segments,
                0.333,
                0.666,
            )
        };
        Some(KeyWindow { keys, t, jumped_to })
    }

    /// Samples the speed from the speed channel at the progress into `speed`, keeps the speed
    /// scale at 0.05 or more and sets `step` to the speed times `frame_time`. Does nothing while
    /// paused.
    ///
    /// # Panics
    ///
    /// As [`SplineFollower::key_window`]; G3: a speed channel beyond the scalar channels; G4: a
    /// single point.
    #[doc(alias = "suspline_entrypoint_13")]
    pub fn sample_speed(&mut self, frame_time: f32) {
        if self.is_paused() {
            return;
        }
        let count = i32::from(self.count);
        let points = self.scalar_channel(i32::from(self.speed_channel));
        let speed = if count >= 4 {
            let window = self
                .key_window(self.progress)
                .expect("a window of four or more points");
            let speed = {
                let at = |i: usize| points[window.keys[i] as usize];
                catmull_rom_position_1d(window.t, &[at(0), at(1), at(2), at(3)])
            };
            self.progress = window.jumped_to.unwrap_or(self.progress);
            self.cut_jumped = u8::from(window.jumped_to.is_some());
            speed
        } else if count == 3 {
            quadratic_position_1d(self.progress, points)
        } else {
            assert!(count >= 2, "G4: a linear evaluator over {count} point");
            linear_position_1d(self.progress, points)
        };
        self.speed = speed;
        if self.speed_scale < MIN_SPEED_SCALE {
            self.speed_scale = MIN_SPEED_SCALE;
        }
        self.step = self.speed * frame_time;
    }

    /// Advances the progress along the path channel by the arc length `speed_scale` times `step`.
    /// Does nothing from the progress 0.9999 on, or while paused.
    ///
    /// # Panics
    ///
    /// As [`SplineFollower::advance_by`].
    #[doc(alias = "suspline_entrypoint_14")]
    pub fn advance(&mut self) {
        self.advance_along(self.speed_scale * self.step);
    }

    /// [`SplineFollower::advance`] with the arc length `step` passed in.
    ///
    /// # Panics
    ///
    /// G3: a path channel beyond the vector channels; G4: a single point; the panics of
    /// `parameter_after_arc_length`.
    #[doc(alias = "suspline_entrypoint_15")]
    pub fn advance_by(&mut self, step: f32) {
        self.advance_along(step);
    }

    /// The advance of [`SplineFollower::advance`] and [`SplineFollower::advance_by`], which differ
    /// only in the arc length.
    fn advance_along(&mut self, arc_length: f32) {
        if self.progress < ADVANCE_BELOW && !self.is_paused() {
            let count = i32::from(self.count);
            let points = self.vector_channel(i32::from(self.path_channel));
            let kind = match count {
                4.. => SplineKind::CatmullRom,
                3 => SplineKind::Quadratic,
                _ => {
                    assert!(count >= 2, "G4: a linear evaluator over {count} point");
                    SplineKind::Linear
                }
            };
            let progress =
                parameter_after_arc_length(count, self.progress, arc_length, 1.0, &|t| {
                    kind.derivative(t, points)
                });
            self.progress = progress;
        }
    }

    /// Corrects the speed scale towards a constant speed: the step over the distance the position
    /// really moved. Does nothing when finished, at a step of 0, or when the position did not move.
    #[doc(alias = "suspline_entrypoint_16")]
    pub fn correct_speed(&mut self) {
        if !self.is_finished()
            && self.step != 0.0
            && !equal(&self.previous_position, &self.position)
        {
            self.speed_scale *= self.step / distance(&self.previous_position, &self.position);
        }
    }

    /// Samples every channel at the progress: the vector samples, the scalar samples (the fourth in
    /// `position.x`), `previous_position` (the position before) and the progress, which is kept
    /// below 0.9999 (a cut first key moves it to the next segment).
    ///
    /// # Panics
    ///
    /// As [`SplineFollower::key_window`]; G4: a single point.
    #[doc(alias = "suspline_entrypoint_17")]
    pub fn sample(&mut self) {
        let mut progress = self.progress;
        self.previous_position = self.position;
        let count = i32::from(self.count);
        if count >= 4 {
            let window = self
                .key_window(progress)
                .expect("a window of four or more points");
            progress = window.jumped_to.unwrap_or(progress);
            self.cut_jumped = u8::from(window.jumped_to.is_some());
            for channel in 0..self.vector_channels.len() {
                let points = self.window_points(channel, &window.keys);
                self.vector_samples[channel] = catmull_rom_position(window.t, &points);
            }
            for channel in 0..self.scalar_channels.len() {
                let points = &self.scalar_channels[channel];
                let at = |i: usize| points[window.keys[i] as usize];
                let sample = catmull_rom_position_1d(window.t, &[at(0), at(1), at(2), at(3)]);
                self.store_scalar_sample(channel, sample);
            }
        } else if count == 3 {
            for channel in 0..self.vector_channels.len() {
                self.vector_samples[channel] =
                    quadratic_position(progress, &self.vector_channels[channel]);
            }
            for channel in 0..self.scalar_channels.len() {
                let sample = quadratic_position_1d(progress, &self.scalar_channels[channel]);
                self.store_scalar_sample(channel, sample);
            }
        } else {
            assert!(
                count >= 2 || (self.vector_channels.is_empty() && self.scalar_channels.is_empty()),
                "G4: a linear evaluator over {count} point"
            );
            for channel in 0..self.vector_channels.len() {
                self.vector_samples[channel] =
                    linear_position(progress, &self.vector_channels[channel]);
            }
            for channel in 0..self.scalar_channels.len() {
                let sample = linear_position_1d(progress, &self.scalar_channels[channel]);
                self.store_scalar_sample(channel, sample);
            }
        }
        if progress > SAMPLE_CLAMP {
            progress = SAMPLE_CLAMP;
        }
        self.progress = progress;
    }

    /// The four points of vector channel `channel` at the window's keys, as a copy; unwrapped (as
    /// angles, each against its predecessor) when the channel holds angles.
    fn window_points(&self, channel: usize, keys: &[i16; 4]) -> [Vec3; 4] {
        let points = &self.vector_channels[channel];
        let mut window = keys.map(|key| points[key as usize]);
        if self.unwraps_channel(channel as i32) {
            let mut angles = [0.0; 12];
            for (point, angles) in window.iter().zip(angles.chunks_exact_mut(3)) {
                angles.copy_from_slice(&[point.x, point.y, point.z]);
            }
            unwrap_keyframe_angles(4, &mut angles);
            for (point, angles) in window.iter_mut().zip(angles.chunks_exact(3)) {
                *point = Vec3::new(angles[0], angles[1], angles[2]);
            }
        }
        window
    }
}

/// Makes the actor's data block 1 the size of a follower with `count` points per channel, as the
/// original does, and returns the follower (the original initialises the block in place; the
/// holder keeps the record until the typed block access of the kinds exists).
///
/// `path_channel` and `speed_channel` are those of [`SplineFollower::new`].
///
/// # Panics
///
/// As [`SplineFollower::new`].
#[doc(alias = "suspline_entrypoint_20")]
pub fn new_spline_follower_block<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    count: i32,
    vector_channels: i32,
    scalar_channels: i32,
    path_channel: i32,
    speed_channel: i32,
) -> SplineFollower {
    let follower = SplineFollower::new(
        count,
        vector_channels,
        scalar_channels,
        path_channel,
        speed_channel,
    );
    // The size of the original's block: the channels' bytes behind the header, in 32 bits.
    let per_point = (vector_channels as u32)
        .wrapping_mul(12)
        .wrapping_add((scalar_channels as u32).wrapping_mul(4));
    let size = (count as u32)
        .wrapping_mul(per_point)
        .wrapping_add(HEADER_SIZE);
    world.actors_mut().get_mut(actor).resize_local_data(1, size);
    follower
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A follower of `count` points on the x axis, 10 apart; one vector channel, one scalar channel
    /// that rises by 1 per point.
    fn line(count: i32) -> SplineFollower {
        let mut f = SplineFollower::new(count, 1, 1, 0, 0);
        for i in 0..count as usize {
            f.vector_channels[0][i] = Vec3::new(10.0 * i as f32, 0.0, 0.0);
            f.scalar_channels[0][i] = i as f32;
        }
        f
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.05
    }

    #[test]
    fn a_new_follower_has_its_channels_and_its_starting_values() {
        let f = SplineFollower::new(5, 3, 2, 2, 1);
        assert_eq!(f.count, 5);
        assert_eq!(f.vector_channels.len(), 3);
        assert_eq!(f.scalar_channels.len(), 2);
        assert!(f.vector_channels.iter().all(|c| c.len() == 5));
        assert!(f.scalar_channels.iter().all(|c| c.len() == 5));
        assert_eq!((f.path_channel, f.speed_channel), (2, 1));
        assert_eq!(f.speed_scale, 1.0);
        assert_eq!(f.progress, 0.0);
        assert_eq!(f.previous_progress, -0.01);
        assert_eq!(f.key_bits, [0; 10]);
        assert_eq!((f.flags, f.cut_jumped), (0, 0));
        assert_eq!(f.position, Vec3::ZERO);
    }

    #[test]
    fn the_channel_indices_are_stored_as_halfwords() {
        let f = SplineFollower::new(2, 1, 1, 65536 + 3, -1);
        assert_eq!((f.path_channel, f.speed_channel), (3, -1));
    }

    #[test]
    #[should_panic(expected = "a spline follower of 0 points per channel")]
    fn a_follower_of_no_points_panics() {
        let _ = SplineFollower::new(0, 1, 1, 0, 0);
    }

    #[test]
    fn the_largest_count_is_allowed() {
        let follower = SplineFollower::new(i32::from(i16::MAX), 0, 0, 0, 0);
        assert_eq!(follower.count, i16::MAX);
    }

    #[test]
    #[should_panic(expected = "a spline follower of 32768 points per channel")]
    fn a_count_beyond_the_largest_panics() {
        let _ = SplineFollower::new(i32::from(i16::MAX) + 1, 0, 0, 0, 0);
    }

    #[test]
    #[should_panic(expected = "a spline follower of 5 channels of one kind")]
    fn five_vector_channels_panic() {
        let _ = SplineFollower::new(2, 5, 1, 0, 0);
    }

    #[test]
    #[should_panic(expected = "a spline follower of 5 channels of one kind")]
    fn five_scalar_channels_panic() {
        let _ = SplineFollower::new(2, 1, 5, 0, 0);
    }

    #[test]
    fn cut_keys_are_bits_of_the_ten_bytes() {
        let mut f = line(4);
        for key in [0, 7, 8, 33, 79] {
            assert!(!f.is_cut_key(key));
            f.set_cut_key(key, true);
            assert!(f.is_cut_key(key));
        }
        assert_eq!(f.key_bits[0], 0x81);
        assert_eq!(f.key_bits[1], 0x01);
        assert_eq!(f.key_bits[4], 0x02);
        assert_eq!(f.key_bits[9], 0x80);
        f.set_cut_key(7, false);
        assert!(!f.is_cut_key(7));
        assert!(f.is_cut_key(0));
    }

    #[test]
    fn the_unwrap_bits_are_the_bits_72_to_79() {
        let mut f = line(4);
        f.set_cut_key(72 + 2, true);
        assert!(f.unwraps_channel(2));
        assert!(!f.unwraps_channel(1));
        assert!(f.is_cut_key(74));
    }

    #[test]
    #[should_panic(expected = "G1: cut key 80")]
    fn a_key_from_80_on_panics() {
        line(4).set_cut_key(80, true);
    }

    #[test]
    #[should_panic(expected = "G1: cut key -1")]
    fn a_negative_key_panics() {
        let _ = line(4).is_cut_key(-1);
    }

    #[test]
    #[should_panic(expected = "G1: unwrap bit 8")]
    fn an_unwrap_bit_from_8_on_panics() {
        let _ = line(4).unwraps_channel(8);
    }

    #[test]
    fn finished_from_0_99_on() {
        let mut f = line(2);
        f.progress = 0.99;
        assert!(f.is_finished());
        f.progress = f32::from_bits(0.99_f32.to_bits() - 1);
        assert!(!f.is_finished());
    }

    #[test]
    fn a_mark_passed_is_in_the_previous_progress_and_below_the_progress() {
        let mut f = line(2);
        f.previous_progress = 0.25;
        f.progress = 0.5;
        assert!(f.passed(0.25));
        assert!(f.passed(0.4));
        assert!(!f.passed(0.5));
        assert!(!f.passed(0.2));
    }

    #[test]
    fn the_samples_are_read_back_and_the_fourth_scalar_is_the_position_x() {
        let mut f = SplineFollower::new(2, 1, 4, 0, 0);
        f.vector_samples[2] = Vec3::new(1.0, 2.0, 3.0);
        f.scalar_samples = [4.0, 5.0, 6.0];
        f.position.x = 7.0;
        assert_eq!(f.vector_sample(2), Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(
            [f.scalar(0), f.scalar(1), f.scalar(2), f.scalar(3)],
            [4.0, 5.0, 6.0, 7.0]
        );
        for channel in 0..4 {
            f.scalar_channels[channel][0] = 1.0 + channel as f32;
            f.scalar_channels[channel][1] = 1.0 + channel as f32;
        }
        f.progress = 0.5;
        f.sample();
        assert_eq!(
            [f.scalar(0), f.scalar(1), f.scalar(2), f.scalar(3)],
            [1.0, 2.0, 3.0, 4.0]
        );
        assert_eq!(f.position.x, 4.0);
    }

    #[test]
    #[should_panic(expected = "G3: vector sample 4")]
    fn a_vector_sample_beyond_the_four_panics() {
        let _ = line(2).vector_sample(4);
    }

    #[test]
    #[should_panic(expected = "G3: scalar sample 4")]
    fn a_scalar_sample_beyond_the_four_panics() {
        let _ = line(2).scalar(4);
    }

    #[test]
    fn the_setters_and_getters_keep_their_values() {
        let mut f = line(2);
        f.set_position(&Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(f.position, Vec3::new(1.0, 2.0, 3.0));
        f.set_progress(0.3);
        f.set_previous_progress(0.2);
        assert_eq!((f.progress(), f.previous_progress), (0.3, 0.2));
        f.cut_jumped = 9;
        assert_eq!(f.cut_jumped(), 9);
        f.set_flags(0x1_03);
        assert_eq!(f.flags, 3);
        assert!(f.is_paused() && f.loops());
        f.set_flags(0);
        assert!(!f.is_paused() && !f.loops());
    }

    #[test]
    fn the_channels_are_reached_by_index() {
        let mut f = SplineFollower::new(3, 2, 2, 0, 0);
        f.vector_channel_mut(1)[2] = Vec3::new(1.0, 2.0, 3.0);
        f.scalar_channel_mut(1)[0] = 4.0;
        assert_eq!(f.vector_channel(1)[2], Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(f.scalar_channel(1)[0], 4.0);
        assert_eq!(f.vector_channel(0)[2], Vec3::ZERO);
        assert_eq!(f.vector_channel(0).len(), 3);
        assert_eq!(f.scalar_channel(0).len(), 3);
    }

    #[test]
    #[should_panic(expected = "G3: vector channel 2 of 2 channels")]
    fn a_vector_channel_beyond_the_count_panics() {
        let _ = SplineFollower::new(3, 2, 2, 0, 0).vector_channel(2);
    }

    #[test]
    #[should_panic(expected = "G3: scalar channel -1 of 2 channels")]
    fn a_negative_scalar_channel_panics() {
        let _ = SplineFollower::new(3, 2, 2, 0, 0).scalar_channel(-1);
    }

    #[test]
    #[should_panic(expected = "G3: vector channel 2 of 2 channels")]
    fn a_mutable_vector_channel_beyond_the_count_panics() {
        let _ = SplineFollower::new(3, 2, 2, 0, 0).vector_channel_mut(2);
    }

    #[test]
    #[should_panic(expected = "G3: scalar channel 2 of 2 channels")]
    fn a_mutable_scalar_channel_beyond_the_count_panics() {
        let _ = SplineFollower::new(3, 2, 2, 0, 0).scalar_channel_mut(2);
    }

    #[test]
    fn a_window_is_none_below_four_points() {
        assert_eq!(line(3).key_window(0.5), None);
    }

    #[test]
    fn the_window_of_a_clamped_spline_stops_at_the_ends() {
        let f = line(5);
        let w = f.key_window(0.0).unwrap();
        assert_eq!(w.keys, [0, 0, 1, 2]);
        assert_eq!(w.jumped_to, None);
        let w = f.key_window(0.5).unwrap();
        assert_eq!(w.keys, [1, 2, 3, 4]);
        assert!(near(w.t, 0.333 + (0.666 - 0.333) * 0.0));
        let w = f.key_window(0.99999994).unwrap();
        assert_eq!(w.keys, [2, 3, 4, 4]);
    }

    #[test]
    fn the_window_of_a_looping_spline_wraps() {
        let mut f = line(5);
        f.flags = 2;
        let w = f.key_window(0.0).unwrap();
        assert_eq!(w.keys, [4, 0, 1, 2]);
        let w = f.key_window(0.99999994).unwrap();
        assert_eq!(w.keys, [3, 4, 0, 1]);
        let w = f.key_window(0.7).unwrap();
        assert_eq!(w.keys, [2, 3, 4, 0]);
    }

    #[test]
    fn a_cut_first_key_jumps_to_the_next_segment() {
        let mut f = line(5);
        f.set_cut_key(1, true);
        let w = f.key_window(0.3).unwrap();
        assert_eq!(w.keys[1], 1);
        assert_eq!(w.jumped_to, Some(0.5));
        f.flags = 2;
        let w = f.key_window(0.3).unwrap();
        assert_eq!(w.jumped_to, Some(0.4));
    }

    #[test]
    fn a_cut_second_key_ends_the_window_there_and_a_cut_previous_key_starts_it_at_the_first() {
        let mut f = line(6);
        f.set_cut_key(2, true);
        let w = f.key_window(0.3).unwrap();
        assert_eq!(w.keys, [0, 1, 2, 2]);
        assert_eq!(w.jumped_to, None);
        let mut f = line(6);
        f.set_cut_key(1, true);
        let w = f.key_window(0.5).unwrap();
        assert_eq!(w.keys, [2, 2, 3, 4]);
    }

    #[test]
    #[should_panic(expected = "G2: window key 4")]
    fn a_window_beyond_the_channel_panics() {
        let _ = line(4).key_window(1.5);
    }

    #[test]
    #[should_panic(expected = "G2: window key -1")]
    fn a_window_before_the_channel_panics() {
        let _ = line(4).key_window(-0.5);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn the_window_of_a_nan_progress_traps() {
        let _ = line(4).key_window(f32::NAN);
    }

    #[test]
    fn four_points_are_sampled_along_the_curve() {
        let mut f = line(4);
        f.progress = 0.5;
        f.sample();
        assert!(
            near(f.vector_samples[0].x, 15.0),
            "{:?}",
            f.vector_samples[0]
        );
        assert!(near(f.scalar_samples[0], 1.5));
        assert_eq!(f.cut_jumped, 0);
        assert_eq!(f.progress, 0.5);
    }

    #[test]
    fn the_sample_keeps_the_previous_position_and_clamps_the_progress() {
        let mut f = line(4);
        f.position = Vec3::new(1.0, 2.0, 3.0);
        f.progress = 0.99999994;
        f.sample();
        assert_eq!(f.previous_position, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(f.progress, 0.9999);
        // The window of the last segment ends at its last point (the curve of four points covers
        // the middle segment between 0.333 and 0.666).
        assert!(
            near(f.vector_samples[0].x, 30.0),
            "{:?}",
            f.vector_samples[0]
        );
    }

    #[test]
    fn a_cut_moves_the_progress_in_the_sample() {
        let mut f = line(5);
        f.set_cut_key(1, true);
        f.progress = 0.3;
        f.cut_jumped = 0;
        f.sample();
        assert_eq!(f.progress, 0.5);
        assert_eq!(f.cut_jumped, 1);
    }

    #[test]
    fn three_and_two_points_use_the_whole_channel() {
        let mut f = line(3);
        f.progress = 0.5;
        f.sample();
        assert!(near(f.vector_samples[0].x, 10.0));
        assert!(near(f.scalar_samples[0], 1.0));
        let mut f = line(2);
        f.progress = 0.25;
        f.sample();
        assert!(near(f.vector_samples[0].x, 2.5));
        assert!(near(f.scalar_samples[0], 0.25));
    }

    #[test]
    fn an_angle_channel_is_unwrapped_before_it_is_sampled() {
        let mut f = SplineFollower::new(4, 2, 0, 0, 0);
        let angles = [10.0, 350.0, 20.0, 340.0];
        for (i, angle) in angles.iter().enumerate() {
            f.vector_channels[0][i] = Vec3::new(*angle, 0.0, 0.0);
            f.vector_channels[1][i] = Vec3::new(*angle, 0.0, 0.0);
        }
        f.set_cut_key(72, true);
        f.progress = 0.5;
        f.sample();
        // The first channel is unwrapped (10, -10, 20, -20), the second is not.
        assert!(
            (f.vector_samples[0].x - 6.25).abs() < 0.1,
            "{:?}",
            f.vector_samples[0]
        );
        assert!(f.vector_samples[1].x > 100.0, "{:?}", f.vector_samples[1]);
    }

    #[test]
    fn a_sample_below_four_points_of_no_channel_needs_no_evaluator() {
        let mut f = SplineFollower::new(1, 0, 0, 0, 0);
        f.progress = 0.5;
        f.sample();
        assert_eq!(f.progress, 0.5);
    }

    #[test]
    #[should_panic(expected = "G4: a linear evaluator over 1 point")]
    fn a_single_point_has_no_linear_evaluator() {
        let mut f = SplineFollower::new(1, 1, 0, 0, 0);
        f.sample();
    }

    #[test]
    fn the_speed_is_sampled_and_scaled_by_the_frame_time() {
        let mut f = line(4);
        f.scalar_channels[0] = vec![1.0, 2.0, 3.0, 4.0];
        f.progress = 0.5;
        f.speed_scale = 0.01;
        f.sample_speed(0.5);
        assert!(near(f.speed, 2.5), "{}", f.speed);
        assert!(near(f.step, 1.25));
        assert_eq!(f.speed_scale, 0.05);
        f.speed_scale = 2.0;
        f.sample_speed(0.5);
        assert_eq!(f.speed_scale, 2.0);
    }

    #[test]
    fn a_cut_in_the_speed_window_moves_the_progress() {
        let mut f = line(5);
        f.set_cut_key(1, true);
        f.progress = 0.3;
        f.sample_speed(0.1);
        assert_eq!(f.progress, 0.5);
        assert_eq!(f.cut_jumped, 1);
        f.progress = 0.9;
        f.sample_speed(0.1);
        assert_eq!(f.cut_jumped, 0);
        assert_eq!(f.progress, 0.9);
    }

    #[test]
    fn the_speed_of_three_and_two_points_uses_the_whole_channel() {
        let mut f = line(3);
        f.progress = 0.5;
        f.sample_speed(1.0);
        assert!(near(f.speed, 1.0));
        let mut f = line(2);
        f.progress = 0.5;
        f.sample_speed(1.0);
        assert!(near(f.speed, 0.5));
    }

    #[test]
    fn a_paused_follower_neither_samples_nor_advances() {
        let mut f = line(4);
        f.flags = 1;
        f.progress = 0.5;
        f.speed = 7.0;
        f.step = 1.0;
        f.sample_speed(1.0);
        f.advance();
        f.advance_by(5.0);
        assert_eq!((f.speed, f.step, f.progress), (7.0, 1.0, 0.5));
    }

    #[test]
    #[should_panic(expected = "G4: a linear evaluator over 1 point")]
    fn the_speed_of_a_single_point_panics() {
        let mut f = SplineFollower::new(1, 1, 1, 0, 0);
        f.sample_speed(0.1);
    }

    #[test]
    fn advancing_moves_the_progress_along_the_arc() {
        for count in [2, 3] {
            let mut f = line(count);
            f.progress = 0.1;
            f.advance_by(5.0);
            let end = 10.0 * (count - 1) as f32;
            assert!(near(f.progress, 0.1 + 5.0 / end), "{count}: {}", f.progress);
        }
        // From four points on the stepping goes by the curve's own parameter.
        let mut f = line(4);
        f.speed_scale = 2.0;
        f.step = 2.5;
        let mut by = line(4);
        by.advance_by(5.0);
        f.advance();
        assert!(by.progress > 0.0 && by.progress < 1.0, "{}", by.progress);
        assert_eq!(f.progress, by.progress);
    }

    #[test]
    fn advancing_stops_at_the_end() {
        let mut f = line(4);
        f.progress = 0.9999;
        f.advance_by(5.0);
        assert_eq!(f.progress, 0.9999);
        f.progress = 1.5;
        f.advance();
        assert_eq!(f.progress, 1.5);
    }

    #[test]
    fn the_path_channel_is_the_one_that_advances() {
        let mut f = SplineFollower::new(2, 2, 0, 1, 0);
        f.vector_channels[0] = vec![Vec3::ZERO, Vec3::new(100.0, 0.0, 0.0)];
        f.vector_channels[1] = vec![Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0)];
        f.advance_by(5.0);
        assert!(near(f.progress, 0.5), "{}", f.progress);
    }

    #[test]
    #[should_panic(expected = "G4: a linear evaluator over 1 point")]
    fn advancing_over_a_single_point_panics() {
        let mut f = SplineFollower::new(1, 1, 0, 0, 0);
        f.advance_by(1.0);
    }

    #[test]
    #[should_panic(expected = "G3: vector channel 3 of 1 channels")]
    fn advancing_along_a_missing_channel_panics() {
        let mut f = line(4);
        f.path_channel = 3;
        f.advance_by(1.0);
    }

    #[test]
    fn the_speed_scale_is_corrected_by_the_distance_moved() {
        let mut f = line(4);
        f.previous_position = Vec3::ZERO;
        f.position = Vec3::new(4.0, 0.0, 0.0);
        f.step = 2.0;
        f.speed_scale = 1.0;
        f.correct_speed();
        assert_eq!(f.speed_scale, 0.5);
        // Nothing moved, no step, or finished: unchanged.
        f.position = Vec3::ZERO;
        f.correct_speed();
        assert_eq!(f.speed_scale, 0.5);
        f.position = Vec3::new(4.0, 0.0, 0.0);
        f.step = 0.0;
        f.correct_speed();
        assert_eq!(f.speed_scale, 0.5);
        f.step = 2.0;
        f.progress = 0.99;
        f.correct_speed();
        assert_eq!(f.speed_scale, 0.5);
    }
}
