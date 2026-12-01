//! `subsystems::dialog::zoombox_data` (TU `gc/zoomboxdata.c`, overlay
//! `gczoomboxdata`): the zoombox's portrait table and the functions that read
//! it (plan `plans/4d/l3/zoombox_data.md`).
//!
//! A portrait is a row of a table: the sprite asset of its picture, its offset
//! in the box and its voice points. A voice point is a sound with a volume and
//! a pitch, or, when the pitch is the sentinel -1.0, a jingle: a music track.
//! Seven functions of the original read the table; one of them plays a
//! portrait's voice.
//!
//! # What is ported
//!
//! | Original | Rust |
//! |---|---|
//! | `gczoomboxdata_entrypoint_0` | [`play_portrait_voice`] |
//! | `gczoomboxdata_entrypoint_1` | [`PortraitTable::asset`] |
//! | `gczoomboxdata_entrypoint_2` | [`PortraitTable::offset`] (the two out-pointers become the return value) |
//! | `gczoomboxdata_entrypoint_3` | [`PortraitTable::voice_count`] |
//! | `gczoomboxdata_entrypoint_4` | [`PortraitTable::voice_point`] (the three out-pointers become a [`VoicePoint`]) |
//! | `gczoomboxdata_entrypoint_5` | [`portrait_asset`] |
//! | `gczoomboxdata_entrypoint_6` | [`has_portrait`] |
//!
//! Nothing is deferred.
//!
//! # State
//!
//! The overlay's initialised data, `D_80800AA8_gczoomboxdata` (210 rows) and
//! the voice-point arrays its rows point to, is ROM content (R-1.10). It
//! becomes a [`PortraitTable`] that `bt_game`'s loader reads from the ROM
//! image (R-4.8); the world hands it out ([`ZoomboxDataWorld::portrait_table`]).
//! The original's NULL voice pointer is `voices: None`, and the row's count
//! byte is the length of the vector. There is no other state: every function
//! is a pure read except the voice, which draws from the secondary random
//! stream and drives a sound source.
//!
//! # Equivalence decisions
//!
//! - The original reads the table without a bounds test. A portrait beside the
//!   210 rows panics ("portrait beside the table"); no shipped caller passes
//!   one.
//! - [`PortraitTable::voice_point`] reads through the row's pointer without a
//!   test. On a row without voice points the original dereferences NULL; the
//!   port panics ("voice point of a portrait without voices", a glitch
//!   candidate: the zoombox gets there only with a voice mode other than
//!   silent for such a portrait). A point beside the row's points panics too.
//! - [`play_portrait_voice`] draws a point again while its volume is 0, with no
//!   bound, as the original does; on the shipped table every row with voice
//!   points has a point with a volume.
//! - The voice's random draws happen after the source is allocated, between
//!   the calls that set it up, exactly as the original's argument evaluation
//!   orders them: with no free source nothing is drawn after the point.

use super::Portrait;
use bt_audio::sfx::{ListenerMode, ReleasePolicy, SourceId};

impl Portrait {
    /// The portrait that has no picture (`func_80802B94`,
    /// `gczoomboxdata_entrypoint_5`).
    pub const NONE: Portrait = Portrait(0x44);
}

/// The pitch that marks a voice point as a jingle.
const JINGLE_PITCH: f32 = -1.0;

/// The portrait asset that counts as none (`gczoomboxdata_entrypoint_6`).
pub const BLANK_PORTRAIT_ASSET: u16 = 0xBAE;

/// The asset type that is no picture (`gczoomboxdata_entrypoint_5`).
pub const NON_PICTURE_ASSET_TYPE: u32 = 4;

/// How far below the point's pitch the voice's pitch may fall.
const PITCH_SPREAD_DOWN: f32 = 0.2;
/// The voice's pitch stays at or above this.
const PITCH_FLOOR: f32 = 0.1;
/// The voice's pitch range ends below this.
const PITCH_CEILING: f32 = 2.0;
/// The lower end of the pitch range when the point's pitch is too high for a
/// range.
const PITCH_MIN_LIMIT: f32 = 1.99;
/// How far below the point's volume the voice's volume may fall.
const VOLUME_SPREAD_DOWN: i32 = 6000;

/// The envelope of a sustained voice sound (attack, hold, decay).
const SUSTAIN_ENVELOPE: (f32, f32, f32) = (0.1, 0.5, 0.1);

/// One voice point of a portrait (`ZoomPt`, 8 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[doc(alias = "ZoomPt")]
pub struct VoicePoint {
    /// The sound, or the jingle's music track when the pitch is -1.0
    /// ([`VoicePoint::is_jingle`]).
    pub sound: i16,
    /// The volume; the voice draws below it. 0 means the point is never used.
    pub volume: i16,
    /// The pitch, or -1.0 for a jingle.
    pub pitch: f32,
}

impl VoicePoint {
    /// Whether this point is a jingle: its sound is a music track.
    pub fn is_jingle(&self) -> bool {
        self.pitch == JINGLE_PITCH
    }
}

/// One row of the portrait table (`ZoomEntry`, 12 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
#[doc(alias = "ZoomEntry")]
pub struct PortraitEntry {
    /// The portrait's sprite asset (0: none).
    pub asset: u16,
    /// The portrait's offset in the box.
    pub offset: [i8; 2],
    /// The voice points; `None` is the original's NULL pointer. The count byte
    /// is the vector's length.
    pub voices: Option<Vec<VoicePoint>>,
}

/// `D_80800AA8_gczoomboxdata`: the 210 rows, read from the ROM by `bt_game`'s
/// loader.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PortraitTable {
    /// The rows, indexed by portrait.
    pub rows: Vec<PortraitEntry>,
}

impl PortraitTable {
    /// The row of `portrait`.
    ///
    /// # Panics
    ///
    /// "portrait beside the table", when `portrait` is negative or past the
    /// last row (the original reads beside the table).
    pub fn row(&self, portrait: Portrait) -> &PortraitEntry {
        usize::try_from(portrait.0)
            .ok()
            .and_then(|index| self.rows.get(index))
            .expect("portrait beside the table")
    }

    /// The portrait's sprite asset, 0 for none.
    #[doc(alias = "gczoomboxdata_entrypoint_1")]
    pub fn asset(&self, portrait: Portrait) -> u16 {
        self.row(portrait).asset
    }

    /// The portrait's offset in the box.
    #[doc(alias = "gczoomboxdata_entrypoint_2")]
    pub fn offset(&self, portrait: Portrait) -> [i8; 2] {
        self.row(portrait).offset
    }

    /// The number of voice points, 0 for a portrait without.
    #[doc(alias = "gczoomboxdata_entrypoint_3")]
    pub fn voice_count(&self, portrait: Portrait) -> u8 {
        let count = self.row(portrait).voices.as_ref().map_or(0, Vec::len);
        u8::try_from(count).expect("a row's voice points fit the count byte")
    }

    /// Voice point `index` of the portrait.
    ///
    /// # Panics
    ///
    /// "voice point of a portrait without voices", on a row without points
    /// (the original reads through NULL; glitch candidate), and "voice point
    /// beside the portrait's points" past the last one.
    #[doc(alias = "gczoomboxdata_entrypoint_4")]
    pub fn voice_point(&self, portrait: Portrait, index: usize) -> VoicePoint {
        let voices = self
            .row(portrait)
            .voices
            .as_ref()
            .expect("voice point of a portrait without voices");
        *voices
            .get(index)
            .expect("voice point beside the portrait's points")
    }
}

/// What the portrait functions need of the world: the table, and for the voice
/// the music, the secondary random stream and the sound sources. Every method
/// is one original function; the voice's order of calls is behaviour.
pub trait ZoomboxDataWorld {
    /// The portrait table.
    fn portrait_table(&self) -> &PortraitTable;
    /// The type of an asset in the ROM's table (`func_800D58FC`).
    fn asset_type(&mut self, asset: u16) -> u32;
    /// Whether a music track plays (`func_800FCCD4`).
    fn is_track_playing(&mut self, track: i32) -> bool;
    /// Starts a music track unless the slot is taken (`func_800FC6B0`).
    fn start_track_if_free(&mut self, track: i32);
    /// An integer from the secondary random stream (`func_800DC214`).
    fn random_secondary_int(&mut self, low: i32, high: i32) -> i32;
    /// A float from the secondary random stream (`func_800DC264`).
    fn random_secondary_float(&mut self, low: f32, high: f32) -> f32;
    /// Takes a sound source, [`SourceId::NONE`] when the pool is full
    /// (`func_800C2E04`).
    fn allocate_source(&mut self) -> SourceId;
    /// Sets a source's sound (`func_800C301C`).
    fn set_source_sound(&mut self, source: SourceId, sound: i32);
    /// Sets a source's volume (`func_800C3058`).
    fn set_source_volume(&mut self, source: SourceId, volume: u32);
    /// Sets a source's pitch (`func_800C31DC`).
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32);
    /// Sets when a source is freed (`func_800C330C`).
    fn set_source_release_policy(&mut self, source: SourceId, policy: ReleasePolicy);
    /// Sets how the listener hears a source (`func_800C3418`).
    fn set_listener_mode(&mut self, source: SourceId, mode: ListenerMode);
    /// Whether a source's volume follows the duck factor (`func_800C34CC`).
    fn set_source_ducked(&mut self, source: SourceId, ducked: bool);
    /// Whether a sound is a sustained one (`func_800C42E0`).
    fn is_sustained_sound(&mut self, sound: i32) -> bool;
    /// Starts a source's volume envelope (`func_800C3A40`).
    fn start_source_envelope(&mut self, source: SourceId, attack: f32, hold: f32, decay: f32);
    /// Starts a source's voice (`func_800C3BDC`).
    fn play_source(&mut self, source: SourceId);
}

/// Plays a voice of the portrait: one of its voice points drawn at random
/// (again while the point's volume is 0), with its volume and pitch drawn in
/// ranges below and around the point's; or the jingle, when the first point is
/// one and its track is not playing. Nothing for a portrait without points.
#[doc(alias = "gczoomboxdata_entrypoint_0")]
pub fn play_portrait_voice<W: ZoomboxDataWorld>(world: &mut W, portrait: Portrait) {
    let count = world.portrait_table().voice_count(portrait);
    if count == 0 {
        return;
    }

    let first = world.portrait_table().voice_point(portrait, 0);
    if first.is_jingle() {
        let track = i32::from(first.sound);
        if !world.is_track_playing(track) {
            world.start_track_if_free(track);
        }
        return;
    }

    let point = loop {
        let index = world.random_secondary_int(0, i32::from(count));
        let point = world.portrait_table().voice_point(portrait, index as usize);
        if point.volume != 0 {
            break point;
        }
    };

    let volume = i32::from(point.volume);
    let pitch_min = {
        let lowered = point.pitch - PITCH_SPREAD_DOWN;
        let min = if lowered < PITCH_FLOOR {
            PITCH_FLOOR
        } else {
            lowered
        };
        if min >= PITCH_CEILING {
            PITCH_MIN_LIMIT
        } else {
            min
        }
    };
    let pitch_max = {
        let max = if point.pitch < PITCH_CEILING {
            point.pitch
        } else {
            PITCH_CEILING
        };
        if max > PITCH_FLOOR { max } else { PITCH_FLOOR }
    };

    let source = world.allocate_source();
    if source.is_none() {
        return;
    }
    world.set_source_sound(source, i32::from(point.sound));
    let volume_low = (volume - VOLUME_SPREAD_DOWN).max(0);
    let volume_high = volume.max(0);
    let drawn_volume = world.random_secondary_int(volume_low, volume_high);
    world.set_source_volume(source, drawn_volume as u32);
    let drawn_pitch = world.random_secondary_float(pitch_min, pitch_max);
    world.set_source_pitch(source, drawn_pitch);
    world.set_source_release_policy(source, ReleasePolicy::WHEN_ENDED);
    world.set_listener_mode(source, ListenerMode::UNAFFECTED);
    world.set_source_ducked(source, false);
    if world.is_sustained_sound(i32::from(point.sound)) {
        let (attack, hold, decay) = SUSTAIN_ENVELOPE;
        world.start_source_envelope(source, attack, hold, decay);
    }
    world.play_source(source);
}

/// The portrait's picture asset: 0 for [`Portrait::NONE`], for a row without
/// an asset and for an asset of the non-picture type.
#[doc(alias = "gczoomboxdata_entrypoint_5")]
pub fn portrait_asset<W: ZoomboxDataWorld>(world: &mut W, portrait: Portrait) -> u16 {
    if portrait == Portrait::NONE {
        return 0;
    }
    let asset = world.portrait_table().asset(portrait);
    if asset == 0 || world.asset_type(asset) == NON_PICTURE_ASSET_TYPE {
        return 0;
    }
    asset
}

/// Whether the portrait has a picture of its own: it has an asset that is not
/// the blank one.
#[doc(alias = "gczoomboxdata_entrypoint_6")]
pub fn has_portrait<W: ZoomboxDataWorld>(world: &mut W, portrait: Portrait) -> bool {
    !matches!(portrait_asset(world, portrait), 0 | BLANK_PORTRAIT_ASSET)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(sound: i16, volume: i16, pitch: f32) -> VoicePoint {
        VoicePoint {
            sound,
            volume,
            pitch,
        }
    }

    /// A made-up table for the tests (not the game's data).
    fn table() -> PortraitTable {
        PortraitTable {
            rows: vec![
                PortraitEntry {
                    asset: 7,
                    offset: [-3, 4],
                    voices: Some(vec![point(10, 0, 1.0), point(11, 9000, 1.5)]),
                },
                PortraitEntry {
                    asset: 0,
                    offset: [0, 0],
                    voices: None,
                },
                PortraitEntry {
                    asset: 8,
                    offset: [1, 2],
                    voices: Some(vec![point(30, 100, JINGLE_PITCH), point(31, 100, 1.0)]),
                },
            ],
        }
    }

    #[derive(Default)]
    struct World {
        table: PortraitTable,
        playing: bool,
        asset_type: u32,
        source_free: bool,
        sustained: bool,
        ints: Vec<i32>,
        floats: Vec<f32>,
        calls: Vec<String>,
    }

    impl World {
        fn new() -> World {
            World {
                table: table(),
                source_free: true,
                ..World::default()
            }
        }
    }

    impl ZoomboxDataWorld for World {
        fn portrait_table(&self) -> &PortraitTable {
            &self.table
        }
        fn asset_type(&mut self, asset: u16) -> u32 {
            self.calls.push(format!("asset_type {asset}"));
            self.asset_type
        }
        fn is_track_playing(&mut self, track: i32) -> bool {
            self.calls.push(format!("is_track_playing {track}"));
            self.playing
        }
        fn start_track_if_free(&mut self, track: i32) {
            self.calls.push(format!("start_track_if_free {track}"));
        }
        fn random_secondary_int(&mut self, low: i32, high: i32) -> i32 {
            self.calls.push(format!("int {low} {high}"));
            self.ints.remove(0)
        }
        fn random_secondary_float(&mut self, low: f32, high: f32) -> f32 {
            self.calls.push(format!("float {low} {high}"));
            self.floats.remove(0)
        }
        fn allocate_source(&mut self) -> SourceId {
            self.calls.push("allocate".into());
            if self.source_free {
                SourceId(1)
            } else {
                SourceId::NONE
            }
        }
        fn set_source_sound(&mut self, _: SourceId, sound: i32) {
            self.calls.push(format!("sound {sound}"));
        }
        fn set_source_volume(&mut self, _: SourceId, volume: u32) {
            self.calls.push(format!("volume {volume}"));
        }
        fn set_source_pitch(&mut self, _: SourceId, pitch: f32) {
            self.calls.push(format!("pitch {pitch}"));
        }
        fn set_source_release_policy(&mut self, _: SourceId, policy: ReleasePolicy) {
            self.calls.push(format!("policy {}", policy.0));
        }
        fn set_listener_mode(&mut self, _: SourceId, mode: ListenerMode) {
            self.calls.push(format!("listener {}", mode.0));
        }
        fn set_source_ducked(&mut self, _: SourceId, ducked: bool) {
            self.calls.push(format!("ducked {ducked}"));
        }
        fn is_sustained_sound(&mut self, sound: i32) -> bool {
            self.calls.push(format!("is_sustained {sound}"));
            self.sustained
        }
        fn start_source_envelope(&mut self, _: SourceId, attack: f32, hold: f32, decay: f32) {
            self.calls.push(format!("envelope {attack} {hold} {decay}"));
        }
        fn play_source(&mut self, _: SourceId) {
            self.calls.push("play".into());
        }
    }

    #[test]
    fn table_reads() {
        let table = table();
        assert_eq!(table.asset(Portrait(0)), 7);
        assert_eq!(table.offset(Portrait(0)), [-3, 4]);
        assert_eq!(table.voice_count(Portrait(0)), 2);
        assert_eq!(table.voice_count(Portrait(1)), 0);
        assert_eq!(table.voice_point(Portrait(0), 1), point(11, 9000, 1.5));
    }

    #[test]
    #[should_panic(expected = "portrait beside the table")]
    fn portrait_past_the_table_panics() {
        table().asset(Portrait(3));
    }

    #[test]
    #[should_panic(expected = "portrait beside the table")]
    fn negative_portrait_panics() {
        table().asset(Portrait(-1));
    }

    #[test]
    #[should_panic(expected = "voice point of a portrait without voices")]
    fn voice_point_without_voices_panics() {
        table().voice_point(Portrait(1), 0);
    }

    #[test]
    #[should_panic(expected = "voice point beside the portrait's points")]
    fn voice_point_past_the_points_panics() {
        table().voice_point(Portrait(0), 2);
    }

    #[test]
    fn asset_of_none_and_non_pictures_is_zero() {
        let mut world = World::new();
        world.table.rows.resize(0x45, PortraitEntry::default());
        world.table.rows[0x44].asset = 5;
        assert_eq!(portrait_asset(&mut world, Portrait::NONE), 0);
        assert!(world.calls.is_empty());
        // No asset: the type is not asked.
        assert_eq!(portrait_asset(&mut world, Portrait(1)), 0);
        assert!(world.calls.is_empty());
        world.asset_type = NON_PICTURE_ASSET_TYPE;
        assert_eq!(portrait_asset(&mut world, Portrait(0)), 0);
        world.asset_type = 0;
        assert_eq!(portrait_asset(&mut world, Portrait(0)), 7);
    }

    #[test]
    fn blank_asset_is_no_portrait() {
        let mut world = World::new();
        assert!(has_portrait(&mut world, Portrait(0)));
        assert!(!has_portrait(&mut world, Portrait(1)));
        world.table.rows[0].asset = BLANK_PORTRAIT_ASSET;
        assert!(!has_portrait(&mut world, Portrait(0)));
    }

    #[test]
    fn voice_without_points_is_silent() {
        let mut world = World::new();
        play_portrait_voice(&mut world, Portrait(1));
        assert!(world.calls.is_empty());
    }

    #[test]
    fn jingle_starts_only_when_not_playing() {
        let mut world = World::new();
        play_portrait_voice(&mut world, Portrait(2));
        assert_eq!(
            world.calls,
            ["is_track_playing 30", "start_track_if_free 30"]
        );
        world.calls.clear();
        world.playing = true;
        play_portrait_voice(&mut world, Portrait(2));
        assert_eq!(world.calls, ["is_track_playing 30"]);
    }

    #[test]
    fn voice_redraws_a_silent_point_and_draws_after_the_source() {
        let mut world = World::new();
        world.ints = vec![0, 1, 8000];
        world.floats = vec![1.25];
        world.sustained = true;
        play_portrait_voice(&mut world, Portrait(0));
        assert_eq!(
            world.calls,
            [
                "int 0 2",
                "int 0 2",
                "allocate",
                "sound 11",
                "int 3000 9000",
                "volume 8000",
                "float 1.3 1.5",
                "pitch 1.25",
                "policy 1",
                "listener 0",
                "ducked false",
                "is_sustained 11",
                "envelope 0.1 0.5 0.1",
                "play",
            ]
        );
    }

    #[test]
    fn voice_with_no_free_source_draws_no_more() {
        let mut world = World::new();
        world.source_free = false;
        world.ints = vec![1];
        play_portrait_voice(&mut world, Portrait(0));
        assert_eq!(world.calls, ["int 0 2", "allocate"]);
    }

    /// The calls of the voice of a one-point portrait whose draws answer
    /// `ints` (the point's index first).
    fn voice_calls(point: VoicePoint, ints: &[i32]) -> Vec<String> {
        let mut world = World::new();
        world.table.rows = vec![PortraitEntry {
            asset: 1,
            offset: [0, 0],
            voices: Some(vec![point]),
        }];
        world.ints = ints.to_vec();
        world.floats = vec![1.0];
        play_portrait_voice(&mut world, Portrait(0));
        world.calls
    }

    fn float_range(low: f32, high: f32) -> String {
        format!("float {low} {high}")
    }

    #[test]
    fn pitch_range_stays_above_the_floor() {
        let calls = voice_calls(point(5, 100, 0.15), &[0, 50]);
        assert_eq!(calls[5], float_range(0.1, 0.15));
    }

    #[test]
    fn pitch_range_stays_below_the_ceiling() {
        let calls = voice_calls(point(5, 100, 3.0), &[0, 50]);
        assert_eq!(calls[5], float_range(1.99, 2.0));
    }

    #[test]
    fn pitch_range_ends_at_the_ceiling_when_the_lowered_pitch_reaches_it() {
        let pitch = (0..64)
            .map(|k| f32::from_bits(2.2f32.to_bits() - 32 + k))
            .find(|pitch| pitch - PITCH_SPREAD_DOWN == PITCH_CEILING)
            .expect("a pitch whose lowered value is the ceiling");
        let calls = voice_calls(point(5, 100, pitch), &[0, 50]);
        assert_eq!(calls[5], float_range(1.99, 2.0));
    }

    #[test]
    fn volume_range_is_clamped_at_zero() {
        let calls = voice_calls(point(5, 100, 1.0), &[0, 50]);
        assert_eq!(calls[3], "int 0 100");
        // A negative volume is a volume: no redraw, and both ends clamp to 0.
        let calls = voice_calls(point(5, -5, 1.0), &[0, 0]);
        assert_eq!(calls[3], "int 0 0");
    }
}
