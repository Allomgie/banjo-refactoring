//! Animation files: the header and the bone tracks of an animation asset, and
//! the evaluation of a track list at a point in time.
//!
//! # What is ported
//!
//! All ten functions of `core2/1EB9940.c` (decomp `dd255b2`) and the getter
//! `func_800E6A00` of `core2/1EBE020.c` (the rest of that TU is the asset
//! cache and the decompression, `bt_assets::cache` and `bt_rom::compression`).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800E0050` | [`Animation::bone_transform`] |
//! | `func_800E0170` | [`Animation::write_pose`] |
//! | `func_800E02F8` | [`Animation::translation_y_values`] |
//! | `func_800E0414` | [`Animation::frame_at`] |
//! | `func_800E0440` | [`Animation::end_frame`] |
//! | `func_800E0448` | [`Animation::start_frame`] |
//! | `func_800E0450` | [`Animation::frame_count`] |
//! | `func_800E0464` | [`Animation::track_count`] |
//! | `func_800E046C` | [`Animation::normalized_time_of_frame`] |
//! | `func_800E04AC` | [`unused_hook`] |
//! | `func_800E6A00` | [`AnimationSettings::default_mode_flag`] |
//!
//! `func_800E0450`, `func_800E0464` and `func_800E04AC` are not in the unit
//! list of the wave plan, but the mapping gives the whole TU to this module
//! (`functions = "all"`), so they are here.
//!
//! # The file format
//!
//! An animation is an asset of type 6 (all 1231 assets of that type of the
//! supported ROM are animations, and no other type parses as one). Its
//! inflated bytes are big-endian:
//!
//! | Offset | Size | Field |
//! |---|---|---|
//! | 0 | 2 | first frame (signed) |
//! | 2 | 2 | last frame (signed) |
//! | 4 | 2 | number of tracks (signed) |
//! | 6 | 2 | not read by any ported function |
//! | 8 | | the tracks, one after the other |
//!
//! A track is a 4-byte header, a 12-bit bone number and a 4-bit channel code
//! (the bone number is in the upper bits) followed by a signed halfword with
//! the number of keyframes, and then that many 4-byte keyframes (a halfword
//! with the frame in the lower 14 bits and two flag bits above, and a signed
//! halfword with the value). The tracks of one bone follow each other. The
//! channel codes 0 to 8 address the nine floats of a bone's transform in the
//! order rotation x y z, scale x y z, translation x y z
//! ([`BoneTransform`]); the codes 9 to 15 address the channels 0 to 6.
//!
//! The original walks these variable-length records on every call. Here
//! [`Animation::parse`] reads the file once into an [`Animation`] (R-4.8):
//! the frame range and a list of [`Track`]s with their keyframes. Nothing of
//! the bytes is kept that the ported functions do not read.
//!
//! # The interface to the keyframe evaluator and the pose
//!
//! Two functions the evaluation calls are hand-written assembly of another
//! unit (`core2/1EB9DB0`, mapped to `bt_render::animation`, a later wave):
//!
//! - `func_800E04C0`, which interpolates one track at a frame, is the trait
//!   [`KeyframeEvaluator`]. The original gets a pointer to the track inside
//!   the file; here the evaluator gets the [`Track`], whose
//!   [`offset`](Track::offset) is where that pointer points.
//! - `func_800E084C`, which stores a bone's nine floats into a pose (the
//!   rotation becomes a quaternion), is the trait [`BonePose`].
//!
//! The functions of this module only decide which tracks are evaluated, at
//! which frame, in which order, and where the values go. The oracle test runs
//! the original with a stub for the evaluator and with `func_800E084C` for
//! real; see the report.
//!
//! # Equivalence decisions
//!
//! - **Parsed tracks.** The original walks the file by pointer arithmetic;
//!   the port walks the parsed track list in the same order. A file that the
//!   original would read past its end (a track list longer than the file, a
//!   negative count) does not parse ([`ParseError`]); all assets of the ROM
//!   do. The unread halfword at offset 6 and any bytes after the last track
//!   are dropped.
//! - **An uninitialised transform.** `func_800E0170` keeps the bone's nine
//!   floats in a local array that it fills with the defaults only when the
//!   bone number changes from the previous one, starting from 0. A file
//!   whose first track has bone number 0 therefore evaluates into stack
//!   garbage, and the final store of such a file whose tracks all have bone
//!   number 0 (or that has no tracks) stores garbage. The port keeps the
//!   values as an `Option`: writes into the uninitialised array are dropped,
//!   and the final store returns [`UninitialisedTransform`] instead. No asset
//!   of the ROM starts with bone 0 (the bone numbers are 1 to 108), so this
//!   is unreachable in the game (latent, DEVIATIONS).
//! - **The span flag.** `use_span` of the original is an `int` used as a
//!   truth value; it is a `bool` here.
//! - **The output of `func_800E02F8`** is a `Vec` of the collected values; the
//!   original writes them to the caller's array, one after the other, with no
//!   bound.
//! - **The frame for `func_800E0414`.** The original copies the start frame
//!   into a second local to match the compiler; the value is the same.
//!
//! # Global state
//!
//! `func_800E6A00` returns the byte `D_801275E0`, which nothing in the
//! decompiled C writes. It is [`AnimationSettings::default_mode_flag`], a
//! field of an owned struct whose initial value is 0 like the original's bss.
//! The animation controller's reset passes 2 as the mode of a new animation
//! when the flag is set and 0 otherwise; five more users (`core2/1EDED00.c`
//! and overlays of `gc`, `gl` and `nc`) read it for reasons the code does not
//! show. What the flag means is open (PAL? reduced frame rate?), so the name
//! only says what is known of its use.

use std::fmt;

/// The number of floats of a bone's transform.
pub const CHANNEL_COUNT: usize = 9;

/// The channel code of the tracks `func_800E02F8` collects: channel 7, the
/// y component of the translation.
const TRANSLATION_Y_CODE: u8 = 7;

/// The normalised time of the last frame: just under 1
/// (`func_800E046C`).
const LAST_FRAME_TIME: f32 = 0.999_999;

/// Size of the file header in bytes.
const HEADER_SIZE: usize = 8;
/// Size of a track header in bytes.
const TRACK_HEADER_SIZE: usize = 4;
/// Size of a keyframe in bytes.
const KEYFRAME_SIZE: usize = 4;

/// The nine floats of one bone's transform: rotation (x, y, z), scale
/// (x, y, z) and translation (x, y, z), in the order of the channel codes.
///
/// The rotation is in degrees (the pose store halves the angles and takes
/// their sines and cosines in degrees).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneTransform {
    /// Rotation about x, y and z.
    pub rotation: [f32; 3],
    /// Scale along x, y and z.
    pub scale: [f32; 3],
    /// Translation along x, y and z.
    pub translation: [f32; 3],
}

impl BoneTransform {
    /// The defaults a bone starts from: no rotation, scale 1, no translation.
    pub const IDENTITY: BoneTransform = BoneTransform {
        rotation: [0.0; 3],
        scale: [1.0; 3],
        translation: [0.0; 3],
    };

    /// The nine floats in channel order.
    pub fn to_array(&self) -> [f32; CHANNEL_COUNT] {
        let [rx, ry, rz] = self.rotation;
        let [sx, sy, sz] = self.scale;
        let [tx, ty, tz] = self.translation;
        [rx, ry, rz, sx, sy, sz, tx, ty, tz]
    }

    /// Sets the float of a channel (0 to 8).
    fn set_channel(&mut self, channel: usize, value: f32) {
        match channel {
            0..=2 => self.rotation[channel] = value,
            3..=5 => self.scale[channel - 3] = value,
            6..=8 => self.translation[channel - 6] = value,
            _ => unreachable!("a channel code never exceeds 8 after the subtraction"),
        }
    }
}

/// One keyframe of a track: a frame number with two flag bits, and a value.
///
/// The value is a fixed-point number that the keyframe evaluator
/// (`func_800E04C0`) interprets; this module only carries it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Keyframe {
    /// The frame number in the lower 14 bits, two flag bits above.
    pub frame_and_flags: u16,
    /// The value.
    pub value: i16,
}

impl Keyframe {
    /// The mask of the frame number in [`frame_and_flags`](Self::frame_and_flags).
    pub const FRAME_MASK: u16 = 0x3FFF;

    /// The frame number.
    pub fn frame(&self) -> u16 {
        self.frame_and_flags & Self::FRAME_MASK
    }
}

/// The keyframes of one channel of one bone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    /// Where the track's header lies in the animation file, in bytes. The
    /// original hands the keyframe evaluator the address of the header; this
    /// is the same place as an offset.
    pub offset: u32,
    /// The bone the track animates (12 bits, 1 to 108 in the ROM's assets).
    pub bone: u16,
    /// The channel code (4 bits): see [`Track::channel`].
    pub code: u8,
    /// The keyframes in file order.
    pub keyframes: Vec<Keyframe>,
}

impl Track {
    /// The index into the nine floats of a [`BoneTransform`] that the track
    /// writes: the code, or the code minus 9 from 9 up.
    pub fn channel(&self) -> usize {
        let code = usize::from(self.code);
        if code >= 9 { code - 9 } else { code }
    }
}

/// Why a file is not an animation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// The file is shorter than the 8-byte header.
    TruncatedHeader,
    /// The track count is negative.
    NegativeTrackCount(i16),
    /// A track (by index) has a negative keyframe count.
    NegativeKeyframeCount {
        /// The index of the track.
        track: usize,
    },
    /// The file ends inside a track (by index): the original would read
    /// beyond it.
    TruncatedTrack {
        /// The index of the track.
        track: usize,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::TruncatedHeader => write!(f, "the file is shorter than the header"),
            ParseError::NegativeTrackCount(n) => write!(f, "negative track count {n}"),
            ParseError::NegativeKeyframeCount { track } => {
                write!(f, "track {track} has a negative keyframe count")
            }
            ParseError::TruncatedTrack { track } => {
                write!(f, "the file ends inside track {track}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// The final bone of `func_800E0170` would be stored from an array that
/// nothing has filled: see the module documentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UninitialisedTransform;

impl fmt::Display for UninitialisedTransform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the animation stores a bone transform that was never initialised"
        )
    }
}

impl std::error::Error for UninitialisedTransform {}

/// The keyframe evaluator: the value of one track at a frame
/// (`func_800E04C0`, hand-written assembly of `core2/1EB9DB0`, mapped to
/// `bt_render::animation`).
pub trait KeyframeEvaluator {
    /// The value of `track` at `frame` (a frame number as a float, between the
    /// animation's first and last frame). `span` is the animation's frame
    /// span (last minus first frame) when the caller asked for it, otherwise
    /// 0.
    fn evaluate(&mut self, track: &Track, frame: f32, span: i32) -> f32;
}

/// A skeleton pose that bone transforms are stored into
/// (`func_800E084C`, hand-written assembly of `core2/1EB9DB0`, mapped to
/// `bt_render::animation`).
pub trait BonePose {
    /// Stores the transform of a bone (the original turns the rotation into a
    /// quaternion and copies scale and translation).
    fn store_bone(&mut self, bone: u16, transform: &BoneTransform);
}

/// A parsed animation file.
#[derive(Debug, Clone, PartialEq, Eq)]
#[doc(alias = "StateE0170")]
#[doc(alias = "AnimTrack")]
#[doc(alias = "EntryE0170")]
pub struct Animation {
    start_frame: i16,
    end_frame: i16,
    tracks: Vec<Track>,
}

impl Animation {
    /// Reads an animation from the inflated bytes of an asset.
    ///
    /// # Errors
    ///
    /// If the header or a track does not fit in the bytes, or a count is
    /// negative. Bytes after the last track are ignored.
    pub fn parse(bytes: &[u8]) -> Result<Animation, ParseError> {
        if bytes.len() < HEADER_SIZE {
            return Err(ParseError::TruncatedHeader);
        }
        let halfword = |offset: usize| i16::from_be_bytes([bytes[offset], bytes[offset + 1]]);
        let start_frame = halfword(0);
        let end_frame = halfword(2);
        let count = halfword(4);
        let count = usize::try_from(count).map_err(|_| ParseError::NegativeTrackCount(count))?;
        let mut tracks = Vec::new();
        let mut offset = HEADER_SIZE;
        for track in 0..count {
            let header = bytes
                .get(offset..offset + TRACK_HEADER_SIZE)
                .ok_or(ParseError::TruncatedTrack { track })?;
            let bone_and_code = u16::from_be_bytes([header[0], header[1]]);
            let keyframe_count = i16::from_be_bytes([header[2], header[3]]);
            let keyframe_count = usize::try_from(keyframe_count)
                .map_err(|_| ParseError::NegativeKeyframeCount { track })?;
            let data_start = offset + TRACK_HEADER_SIZE;
            let data_end = data_start + keyframe_count * KEYFRAME_SIZE;
            let data = bytes
                .get(data_start..data_end)
                .ok_or(ParseError::TruncatedTrack { track })?;
            let keyframes = data
                .chunks_exact(KEYFRAME_SIZE)
                .map(|k| Keyframe {
                    frame_and_flags: u16::from_be_bytes([k[0], k[1]]),
                    value: i16::from_be_bytes([k[2], k[3]]),
                })
                .collect();
            tracks.push(Track {
                offset: offset as u32,
                bone: bone_and_code >> 4,
                code: (bone_and_code & 0xF) as u8,
                keyframes,
            });
            offset = data_end;
        }
        Ok(Animation {
            start_frame,
            end_frame,
            tracks,
        })
    }

    /// The tracks in file order.
    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    /// The first frame.
    #[doc(alias = "func_800E0448")]
    pub fn start_frame(&self) -> i16 {
        self.start_frame
    }

    /// The last frame.
    #[doc(alias = "func_800E0440")]
    pub fn end_frame(&self) -> i16 {
        self.end_frame
    }

    /// The number of frames, first and last included. The original computes
    /// it in an `int` (its declaration has no return type).
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800E0450")]
    pub fn frame_count(&self) -> i32 {
        i32::from(self.end_frame) - i32::from(self.start_frame) + 1
    }

    /// The number of tracks (a signed halfword in the file).
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800E0464")]
    pub fn track_count(&self) -> i16 {
        // The parser read this many tracks, and the count came from an `i16`.
        self.tracks.len() as i16
    }

    /// The frame at a normalised time: 0 is the first frame, 1 the last.
    #[doc(alias = "func_800E0414")]
    pub fn frame_at(&self, norm_time: f32) -> f32 {
        let start = i32::from(self.start_frame);
        let span = i32::from(self.end_frame) - start;
        norm_time * span as f32 + start as f32
    }

    /// The normalised time of a frame; the last frame gives just under 1
    /// (0.999999). With a first frame equal to the last, any other frame
    /// divides by zero and gives an infinity.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800E046C")]
    pub fn normalized_time_of_frame(&self, frame: i32) -> f32 {
        let end = i32::from(self.end_frame);
        if frame == end {
            return LAST_FRAME_TIME;
        }
        let start = i32::from(self.start_frame);
        frame.wrapping_sub(start) as f32 / (end - start) as f32
    }

    /// The span handed to the evaluator: last minus first frame, or 0.
    fn span(&self, use_span: bool) -> i32 {
        if use_span {
            i32::from(self.end_frame) - i32::from(self.start_frame)
        } else {
            0
        }
    }

    /// The transform of one bone at a normalised time: the defaults, with
    /// every channel the bone's tracks animate replaced by the evaluator's
    /// value. The tracks of a bone are contiguous, so the walk stops at the
    /// first track of another bone after the bone's own. The evaluator gets a
    /// span of 0.
    ///
    /// A bone without tracks gives [`BoneTransform::IDENTITY`].
    #[doc(alias = "func_800E0050")]
    pub fn bone_transform(
        &self,
        evaluator: &mut impl KeyframeEvaluator,
        norm_time: f32,
        bone_id: i32,
    ) -> BoneTransform {
        let frame = self.frame_at(norm_time);
        let mut transform = BoneTransform::IDENTITY;
        let mut found = false;
        for track in &self.tracks {
            if bone_id != i32::from(track.bone) {
                if found {
                    return transform;
                }
            } else {
                found = true;
                let value = evaluator.evaluate(track, frame, 0);
                transform.set_channel(track.channel(), value);
            }
        }
        transform
    }

    /// Evaluates every bone at a normalised time and stores each bone's
    /// transform into the pose, in file order, each when the next bone starts
    /// and the last at the end. With `use_span` the evaluator gets the
    /// animation's frame span, otherwise 0.
    ///
    /// # Errors
    ///
    /// [`UninitialisedTransform`] where the original would store a local
    /// array that nothing has filled (see the module documentation); the
    /// bones stored before are kept.
    #[doc(alias = "func_800E0170")]
    pub fn write_pose(
        &self,
        evaluator: &mut impl KeyframeEvaluator,
        pose: &mut impl BonePose,
        norm_time: f32,
        use_span: bool,
    ) -> Result<(), UninitialisedTransform> {
        let frame = self.frame_at(norm_time);
        let span = self.span(use_span);
        // The bone being collected, 0 before the first track, and its
        // transform: `None` is the original's uninitialised local array.
        let mut current_bone: u16 = 0;
        let mut transform: Option<BoneTransform> = None;
        for track in &self.tracks {
            if current_bone != track.bone {
                if current_bone != 0 {
                    // The bone number became nonzero together with the
                    // defaults, so the array is filled.
                    let finished = transform.expect("a nonzero bone has its defaults");
                    pose.store_bone(current_bone, &finished);
                }
                current_bone = track.bone;
                transform = Some(BoneTransform::IDENTITY);
            }
            let value = evaluator.evaluate(track, frame, span);
            if let Some(transform) = transform.as_mut() {
                transform.set_channel(track.channel(), value);
            }
        }
        let last = transform.ok_or(UninitialisedTransform)?;
        pose.store_bone(current_bone, &last);
        Ok(())
    }

    /// The values of the y translation tracks (channel code 7) of the bones
    /// from `min_bone` to `max_bone`, both included, in file order. The
    /// evaluator gets the span as in [`write_pose`](Self::write_pose).
    ///
    /// What the game wants these for is unknown; the only caller is the lake
    /// monster actor, which asks for the bones 0x2A to 0x2D.
    #[doc(alias = "func_800E02F8")]
    pub fn translation_y_values(
        &self,
        evaluator: &mut impl KeyframeEvaluator,
        norm_time: f32,
        use_span: bool,
        min_bone: i32,
        max_bone: i32,
    ) -> Vec<f32> {
        let frame = self.frame_at(norm_time);
        let span = self.span(use_span);
        let mut values = Vec::new();
        for track in &self.tracks {
            let bone = i32::from(track.bone);
            if bone >= min_bone && max_bone >= bone && track.code == TRANSLATION_Y_CODE {
                values.push(evaluator.evaluate(track, frame, span));
            }
        }
        values
    }
}

/// An empty function of the original that takes a pointer and does nothing
/// (`func_800E04AC`).
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800E04AC")]
pub fn unused_hook() {}

/// The owned state of `core2/1EBE020.c` that the animation code reads: one
/// byte, `D_801275E0`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnimationSettings {
    default_mode_flag: u8,
}

impl AnimationSettings {
    /// The state with the byte set.
    pub fn new(default_mode_flag: u8) -> AnimationSettings {
        AnimationSettings { default_mode_flag }
    }

    /// The flag the animation controller reads for the default playback mode
    /// of a new animation. The original returns the byte as an `int`
    /// (zero-extended).
    #[doc(alias = "func_800E6A00")]
    pub fn default_mode_flag(&self) -> i32 {
        i32::from(self.default_mode_flag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A track of a hand-built file: bone, channel code, and keyframes as
    /// (frame, value).
    type TrackSpec<'a> = (u16, u8, &'a [(u16, i16)]);

    /// A file built by hand with the given frame range and tracks.
    fn file(start: i16, end: i16, tracks: &[TrackSpec]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(start.to_be_bytes());
        bytes.extend(end.to_be_bytes());
        bytes.extend((tracks.len() as i16).to_be_bytes());
        bytes.extend([0, 0]);
        for (bone, code, keyframes) in tracks {
            bytes.extend(((bone << 4) | u16::from(*code)).to_be_bytes());
            bytes.extend((keyframes.len() as i16).to_be_bytes());
            for (frame, value) in *keyframes {
                bytes.extend(frame.to_be_bytes());
                bytes.extend(value.to_be_bytes());
            }
        }
        bytes
    }

    /// An evaluator that answers `100 * bone + code` and records its calls.
    #[derive(Default)]
    struct Recorder {
        calls: Vec<(u32, f32, i32)>,
    }

    impl KeyframeEvaluator for Recorder {
        fn evaluate(&mut self, track: &Track, frame: f32, span: i32) -> f32 {
            self.calls.push((track.offset, frame, span));
            f32::from(track.bone) * 100.0 + f32::from(track.code)
        }
    }

    #[derive(Default)]
    struct Stored {
        bones: Vec<(u16, BoneTransform)>,
    }

    impl BonePose for Stored {
        fn store_bone(&mut self, bone: u16, transform: &BoneTransform) {
            self.bones.push((bone, *transform));
        }
    }

    fn sample() -> Animation {
        let bytes = file(
            10,
            20,
            &[
                (3, 0, &[(0, 1), (10, 2)]),
                (3, 7, &[(0, 5)]),
                (3, 12, &[]),
                (9, 4, &[(0, 1)]),
                (0x2B, 7, &[(0, 1), (4, 2), (9, 3)]),
            ],
        );
        Animation::parse(&bytes).unwrap()
    }

    #[test]
    fn the_header_and_the_tracks_are_read() {
        let animation = sample();
        assert_eq!(animation.start_frame(), 10);
        assert_eq!(animation.end_frame(), 20);
        assert_eq!(animation.frame_count(), 11);
        assert_eq!(animation.track_count(), 5);
        let tracks = animation.tracks();
        assert_eq!(tracks[0].offset, 8);
        assert_eq!(tracks[1].offset, 8 + 4 + 8);
        assert_eq!(tracks[2].offset, 8 + 4 + 8 + 4 + 4);
        assert_eq!(tracks[2].keyframes.len(), 0);
        assert_eq!((tracks[2].bone, tracks[2].code), (3, 12));
        assert_eq!(tracks[2].channel(), 3);
        assert_eq!(tracks[4].bone, 0x2B);
        assert_eq!(tracks[4].keyframes[1].frame(), 4);
        assert_eq!(tracks[4].keyframes[2].value, 3);
    }

    #[test]
    fn frame_flags_stay_out_of_the_frame_number() {
        let key = Keyframe {
            frame_and_flags: 0xC005,
            value: -1,
        };
        assert_eq!(key.frame(), 5);
    }

    #[test]
    fn broken_files_do_not_parse() {
        assert_eq!(Animation::parse(&[0; 7]), Err(ParseError::TruncatedHeader));
        let negative = file(0, 1, &[]);
        let mut negative_count = negative.clone();
        negative_count[4] = 0xFF;
        negative_count[5] = 0xFF;
        assert_eq!(
            Animation::parse(&negative_count),
            Err(ParseError::NegativeTrackCount(-1))
        );
        let mut cut = file(0, 1, &[(1, 0, &[(0, 0), (1, 1)])]);
        cut.pop();
        assert_eq!(
            Animation::parse(&cut),
            Err(ParseError::TruncatedTrack { track: 0 })
        );
        let mut negative_keyframes = file(0, 1, &[(1, 0, &[])]);
        negative_keyframes[10] = 0x80;
        assert_eq!(
            Animation::parse(&negative_keyframes),
            Err(ParseError::NegativeKeyframeCount { track: 0 })
        );
        // Bytes after the last track are ignored.
        let mut padded = file(0, 1, &[(1, 0, &[(0, 0)])]);
        padded.extend([0xAA; 5]);
        assert!(Animation::parse(&padded).is_ok());
    }

    #[test]
    fn a_frame_maps_to_normalised_time_and_back() {
        let animation = sample();
        assert_eq!(animation.frame_at(0.0), 10.0);
        assert_eq!(animation.frame_at(0.5), 15.0);
        assert_eq!(animation.frame_at(1.0), 20.0);
        assert_eq!(animation.normalized_time_of_frame(20), 0.999_999);
        assert_eq!(animation.normalized_time_of_frame(10), 0.0);
        assert_eq!(animation.normalized_time_of_frame(15), 0.5);
        assert_eq!(animation.normalized_time_of_frame(30), 2.0);
        let single = Animation::parse(&file(4, 4, &[])).unwrap();
        assert_eq!(single.normalized_time_of_frame(4), 0.999_999);
        assert_eq!(single.normalized_time_of_frame(5), f32::INFINITY);
        assert_eq!(single.normalized_time_of_frame(3), f32::NEG_INFINITY);
    }

    #[test]
    fn a_bone_gets_its_channels_over_the_defaults() {
        let animation = sample();
        let mut evaluator = Recorder::default();
        let transform = animation.bone_transform(&mut evaluator, 0.5, 3);
        // Codes 0, 7 and 12 (channel 3) of bone 3.
        assert_eq!(
            transform.to_array(),
            [300.0, 0.0, 0.0, 312.0, 1.0, 1.0, 0.0, 307.0, 0.0]
        );
        // The three tracks of bone 3, frame 15, span 0; the walk stops at bone 9.
        assert_eq!(
            evaluator.calls,
            vec![(8, 15.0, 0), (20, 15.0, 0), (28, 15.0, 0)]
        );
    }

    #[test]
    fn channel_codes_nine_and_up_write_channels_zero_to_six() {
        // 131 tracks of the ROM's assets use these codes; this test pins the mapping by hand.
        let channel = |code: u8| {
            Track {
                offset: 0,
                bone: 1,
                code,
                keyframes: Vec::new(),
            }
            .channel()
        };
        assert_eq!((channel(0), channel(8)), (0, 8));
        assert_eq!((channel(9), channel(10), channel(15)), (0, 1, 6));
        let animation = Animation::parse(&file(0, 1, &[(2, 9, &[]), (2, 15, &[])])).unwrap();
        let transform = animation.bone_transform(&mut Recorder::default(), 0.0, 2);
        assert_eq!(
            transform.to_array(),
            [209.0, 0.0, 0.0, 1.0, 1.0, 1.0, 215.0, 0.0, 0.0]
        );
    }

    #[test]
    fn the_walk_stops_at_the_end_of_a_bones_tracks_even_if_it_returns_later() {
        // The ROM's assets never repeat a bone after another, so only this
        // test sees the stop: the second group of bone 5 is not read.
        let animation =
            Animation::parse(&file(0, 1, &[(5, 0, &[]), (6, 1, &[]), (5, 2, &[])])).unwrap();
        let mut evaluator = Recorder::default();
        let transform = animation.bone_transform(&mut evaluator, 0.0, 5);
        assert_eq!(evaluator.calls.len(), 1);
        assert_eq!(transform.rotation, [500.0, 0.0, 0.0]);
    }

    #[test]
    fn a_missing_bone_is_the_identity_and_the_walk_reads_every_track() {
        let animation = sample();
        let mut evaluator = Recorder::default();
        assert_eq!(
            animation.bone_transform(&mut evaluator, 0.0, 77),
            BoneTransform::IDENTITY
        );
        assert!(evaluator.calls.is_empty());
        // The last bone's tracks end the file: no stop is needed.
        let last = animation.bone_transform(&mut evaluator, 0.0, 0x2B);
        assert_eq!(last.translation[1], 0x2B as f32 * 100.0 + 7.0);
    }

    #[test]
    fn the_pose_gets_each_bone_when_the_next_starts() {
        let animation = sample();
        let mut evaluator = Recorder::default();
        let mut pose = Stored::default();
        animation
            .write_pose(&mut evaluator, &mut pose, 1.0, true)
            .unwrap();
        let bones: Vec<u16> = pose.bones.iter().map(|(bone, _)| *bone).collect();
        assert_eq!(bones, vec![3, 9, 0x2B]);
        assert_eq!(
            pose.bones[0].1.to_array(),
            [300.0, 0.0, 0.0, 312.0, 1.0, 1.0, 0.0, 307.0, 0.0]
        );
        // Channel code 4 of bone 9: the scale y.
        assert_eq!(
            pose.bones[1].1.to_array(),
            [0.0, 0.0, 0.0, 1.0, 904.0, 1.0, 0.0, 0.0, 0.0]
        );
        // The span is 10 for every track.
        assert!(evaluator.calls.iter().all(|c| c.1 == 20.0 && c.2 == 10));
        assert_eq!(evaluator.calls.len(), 5);
        let mut without = Recorder::default();
        animation
            .write_pose(&mut without, &mut Stored::default(), 0.0, false)
            .unwrap();
        assert!(without.calls.iter().all(|c| c.2 == 0));
    }

    #[test]
    fn a_pose_from_an_empty_or_bone_zero_animation_is_not_defined() {
        let empty = Animation::parse(&file(0, 1, &[])).unwrap();
        let mut pose = Stored::default();
        assert_eq!(
            empty.write_pose(&mut Recorder::default(), &mut pose, 0.0, false),
            Err(UninitialisedTransform)
        );
        assert!(pose.bones.is_empty());
        // Bone 0 first, then bone 4: the garbage is never stored.
        let zero_first = Animation::parse(&file(0, 1, &[(0, 1, &[]), (4, 2, &[(0, 0)])])).unwrap();
        let mut evaluator = Recorder::default();
        zero_first
            .write_pose(&mut evaluator, &mut pose, 0.0, false)
            .unwrap();
        assert_eq!(evaluator.calls.len(), 2);
        assert_eq!(pose.bones.len(), 1);
        assert_eq!(pose.bones[0].0, 4);
        // Only bone 0: the final store is the garbage.
        let only_zero = Animation::parse(&file(0, 1, &[(0, 1, &[])])).unwrap();
        assert_eq!(
            only_zero.write_pose(&mut Recorder::default(), &mut Stored::default(), 0.0, false),
            Err(UninitialisedTransform)
        );
        // Bone 4 then bone 0: the second group starts from the defaults.
        let zero_last = Animation::parse(&file(0, 1, &[(4, 2, &[]), (0, 5, &[])])).unwrap();
        let mut pose = Stored::default();
        zero_last
            .write_pose(&mut Recorder::default(), &mut pose, 0.0, false)
            .unwrap();
        let bones: Vec<u16> = pose.bones.iter().map(|(bone, _)| *bone).collect();
        assert_eq!(bones, vec![4, 0]);
        // Code 5 of bone 0 is the scale z; the earlier bone left nothing behind.
        assert_eq!(pose.bones[1].1.scale, [1.0, 1.0, 5.0]);
    }

    #[test]
    fn the_translation_y_values_are_the_code_7_tracks_in_range() {
        let animation = sample();
        let mut evaluator = Recorder::default();
        let values = animation.translation_y_values(&mut evaluator, 0.0, true, 0, 0x2A);
        assert_eq!(values, vec![307.0]);
        let values = animation.translation_y_values(&mut evaluator, 0.0, false, 3, 0x2B);
        assert_eq!(values, vec![307.0, 0x2B as f32 * 100.0 + 7.0]);
        let values = animation.translation_y_values(&mut evaluator, 0.0, false, 4, 0x2A);
        assert!(values.is_empty());
        // An empty or reversed range finds nothing; the bounds are inclusive.
        assert!(
            animation
                .translation_y_values(&mut evaluator, 0.0, false, 0x2B, 3)
                .is_empty()
        );
        assert_eq!(
            animation
                .translation_y_values(&mut evaluator, 0.0, false, 0x2B, 0x2B)
                .len(),
            1
        );
    }

    #[test]
    fn the_flag_is_returned_zero_extended() {
        assert_eq!(AnimationSettings::default().default_mode_flag(), 0);
        assert_eq!(AnimationSettings::new(0xFF).default_mode_flag(), 255);
        unused_hook();
    }
}
