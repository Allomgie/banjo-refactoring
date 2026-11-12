//! Sound sources: the game's sound effects with a position, a volume
//! envelope, a pitch mode and a release policy, played through the sound
//! player; the sound-script interpreter; the pooled positional channels; the
//! footsteps; and the overlay's list of interface sounds.
//!
//! # What is ported
//!
//! Decomp `dd255b2`. Four TUs of the resident code and one overlay:
//!
//! | TU | Functions | Rust |
//! |---|---|---|
//! | `core2/1E9A960.c` | the source pool, the per-frame update, the voice handles, the play helpers | this file ([`SoundSources`], [`SoundSource`], [`VoiceTable`], the free functions) |
//! | `core2/1E9A960.c` | `func_800C4350`, `func_800C4AF0` | [`script`] |
//! | `core2/1EB5C70.c` | the wrappers of the sound player | [`sound_api`] |
//! | `core2/1EE7080.c` | the pool of positional channels | [`channel_pool`] |
//! | `core2/1EDDC40.c` | `func_80105230`, `func_801053D4` (footsteps by floor material) | [`footsteps`] |
//! | `overlays/gc/audiolist.c` | the list of interface sounds | [`sound_list`] |
//!
//! The functions of `core2/1EDDC40.c` that are not here (the per-actor floor
//! record, the ground tint) belong to `bt_game::actors::framework`.
//!
//! # State: which global became which field
//!
//! | Original | Rust |
//! |---|---|
//! | `D_80128B90` (60 sources of 0x80 bytes, source 0 never handed out) | [`SoundSources::sources`] |
//! | `D_80128B10` (16 voice handles of 8 bytes) | [`SoundSources::voices`] |
//! | `D_8011A870`, `D_8011A874`, `D_8011A878` | [`SourceSettings::reverb_offset`], [`SourceSettings::reverb_scale`], [`SourceSettings::duck_factor`] |
//! | `D_8012A990`, `D_8012A994`, `D_8012A996` | [`SourceSettings::default_pitch`], [`SourceSettings::default_volume`], [`SourceSettings::default_sound`] |
//! | `D_80136F90`, `D_80124730` | [`channel_pool::ChannelPool`] |
//!
//! `D_80128B0C`, `D_80128C08` and `D_80128C10` are the same memory as the two
//! arrays (the decomp's notes say so): the voice handle table seen from one
//! entry earlier, and the in-use byte and the first source seen as separate
//! globals.
//!
//! # The sources
//!
//! A source is 0x80 bytes in the original and one [`SoundSource`] here. Its
//! fields are named for what the functions do with them; the bit field at
//! +0x78 and the halfword of pending changes at +0x7C are typed fields
//! ([`SourceState`], [`ReleasePolicy`], [`PitchMode`], [`SourceFlags`]).
//! A source is named by a [`SourceId`], a byte whose 0 means none, as in the
//! original; the pool has room for [`SOURCE_COUNT`] and hands out 1 to 59.
//!
//! A game object allocates a source ([`SoundSources::allocate_source`]), sets
//! what it wants (sound, volume, pitch, position, reverb, release policy) and
//! starts it ([`SoundSources::play`]). The setters only store the value and
//! mark it pending ([`SourceFlags`]); the per-frame update
//! ([`SoundSources::update`], `func_800C2718`) steps the volume envelope and
//! the pitch mode, applies the pending changes to the voice
//! ([`SoundSources::update_voice`]) and frees sources by their release policy.
//! The voice is the sound player's sound, named by a handle of the
//! [`VoiceTable`] that the sound player clears itself when the sound ends.
//!
//! # The interfaces
//!
//! Everything outside this module is reached through [`Environment`]: the
//! sound player, the listener (the camera and the players), the map, the
//! frame time and the random stream, the music, and the thread priority. It
//! has one method per call of the original into another module, with the
//! typed arguments of the call (the sound player's methods and the music's are
//! the two groups the module's own traits [`SoundPlayback`] and
//! [`MusicRequests`] name). The oracle replaces those callees with stubs
//! (R-7.4), except the music's duck requests: [`crate::music::MusicLink`]
//! carries them out with the music's own functions, which run for real in the
//! oracle (`bt_audio::music`, "The two modules"). The wave cache of
//! `bt_assets::sound` runs for real: the functions that look a sound up take
//! it in a [`Context`].
//!
//! # Equivalence decisions
//!
//! - **Pointers to sources are references.** The functions of the original
//!   that take a pointer to a source (`func_800C16F8`, `func_800C1860`, the
//!   bit accessors) take `&mut SoundSource`; the ones that take an id use the
//!   pool. A source id of 60 or more reads memory behind the array in the
//!   original; the port panics (no caller passes one: ids come from
//!   [`SoundSources::allocate_source`]).
//! - **A voice handle is 1 to 16.** The original indexes the table at
//!   `handle - 1` unchecked; handle 0 is the "none" that every caller tests
//!   first. The port indexes with the bounds check.
//! - **The busy waits.** `func_800C15BC` spins until the audio thread has
//!   cleared a handle's sound; `func_800C2AB8` and `func_800C2900` wait for
//!   the audio thread to finish the sounds of released sources. The port has
//!   one thread: where the original would spin on state that nothing in the
//!   loop can change, the port panics with a message ([`VOICE_WAIT`],
//!   [`SOURCE_WAIT`]); the loop of `func_800C2900` runs the update each time
//!   round and gives up after [`WAIT_ROUNDS`] rounds. The oracle reports such
//!   a case as undefined in the port.
//! - **The thread priority.** The original raises the audio thread's
//!   priority (`osSetThreadPri(0, 0x33)`) around the start of a voice and
//!   lowers it (`0x14`) afterwards. With one thread there is nothing to
//!   guard, but the call is compared as a stub, so it stays a call of the
//!   environment ([`Environment::set_audio_thread_priority`]) at the same two
//!   places.
//! - **Unreadable stack.** `func_800C1AA4` reads the pan angle from a local
//!   that it only writes when the source is not marked "behind" and the
//!   rotated offset has a horizontal part. For a source that is always behind
//!   the listener (script opcode 31), and for an offset straight above or
//!   below, the original reads whatever the stack held. The port panics
//!   ([`UNREAD_ANGLE`]) and the oracle reports such a case as undefined. A
//!   finding (G, reachability unknown).
//! - **The listener reaches the sources through the environment.** The
//!   multiplayer path of `func_800C1070` and `func_800C1104` calls into the
//!   player and camera modules and an overlay; they are methods of
//!   [`Environment`].
//! - **The stop callback is a name.** The original stores the address of a
//!   function (one is ever registered, by the player's sound code) and calls
//!   it with the source and an argument; the port stores a [`StopCallback`]
//!   and the environment calls it ([`Environment::call_stop_callback`]).
//! - **Copies stay copies where they differ.** `func_800C2C4C` and
//!   `func_800C2E40` set the same defaults, but the second keeps the voice
//!   handle and the "behind" flags and stops the source first; they share a
//!   private helper for the common part. `func_800C427C` is
//!   [`SoundSources::update`] (it calls `func_800C2718`), and
//!   `func_800C4104`, `func_800C4208` and `func_800C4244` are
//!   [`SoundSources::play_positional`] with the listener modes 2, 1 and 0.
//! - **Initialised data is ROM content.** The three words the original
//!   initialises (`D_8011A870`, `D_8011A874`, `D_8011A878`) are an argument
//!   of [`SoundSources::new`]; the caller reads them from the ROM.
//!
//! # Findings
//!
//! See `reports/porting/bt_audio/sfx.md`.

pub mod channel_pool;
pub mod footsteps;
pub mod script;
pub mod sound_api;
pub mod sound_list;

use core::ops::ControlFlow;

use bt_assets::RomSource;
use bt_assets::sound::SoundBanks;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{clamp_f32, max_f32, max_i32, min_f32, remap_clamped};
use bt_core::math::vec3::{self, Vec3};
use bt_core::time::FrameCounter;

use crate::engine::sndplayer::{
    HandleId, PlayParams, PlayerConfig, SoundEventKind, SoundHandles, SoundId,
};

/// Sources in the pool (`D_80128B90`), source 0 included, which is never
/// handed out.
pub const SOURCE_COUNT: usize = 60;
/// Voice handles in the table (`D_80128B10`).
pub const VOICE_HANDLE_COUNT: usize = 16;
/// The volume a new source has (`0x55F0`).
pub const DEFAULT_VOLUME: i16 = 0x55F0;
/// The panic message of [`VoiceTable::allocate`] when the original would
/// wait for the audio thread.
pub const VOICE_WAIT: &str = "no voice handle is free and the original waits for the audio thread";
/// The panic message of the functions that wait for the audio thread to
/// finish the sounds of released sources.
pub const SOURCE_WAIT: &str =
    "a released source still has a voice and the original waits for the audio thread";
/// The rounds [`SoundSources::stop_all_and_wait`] runs before it gives up.
pub const WAIT_ROUNDS: usize = 64;
/// The panic message of [`update_pan`] for a pan angle that the
/// original reads from an uninitialised local (see the module documentation).
pub const UNREAD_ANGLE: &str = "the pan angle is an uninitialised local in the original";

/// The countdown of [`SoundSources::set_countdown`] that never runs out.
pub const NO_COUNTDOWN: i32 = 255;

/// A source of the pool, by its number; 0 means none, as in the original.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub struct SourceId(pub u8);

impl SourceId {
    /// No source.
    pub const NONE: SourceId = SourceId(0);

    /// Whether this names no source.
    pub const fn is_none(self) -> bool {
        self.0 == 0
    }
}

/// A voice handle: 1 to 16, the number of an entry of the [`VoiceTable`]
/// counted from 1; 0 means none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct VoiceHandle(pub u8);

impl VoiceHandle {
    /// No voice handle.
    pub const NONE: VoiceHandle = VoiceHandle(0);

    /// The variable of the sound player's `owner` argument for the handle:
    /// its entry's number counted from 0 (the original returns the entry's
    /// address). [`VoiceHandle::NONE`] gives the number before the first,
    /// wrapped (`u32::MAX`), as the original's address before the table.
    #[doc(alias = "func_800C1430")]
    pub fn owner(self) -> HandleId {
        HandleId(u32::from(self.0).wrapping_sub(1))
    }

    /// The table entry of the handle.
    fn index(self) -> usize {
        assert!(
            (1..=VOICE_HANDLE_COUNT).contains(&usize::from(self.0)),
            "voice handle {} is outside the table",
            self.0
        );
        usize::from(self.0) - 1
    }
}

/// What a source does with its voice (bits 0 to 2 of the state field, as the
/// original's byte at +0x7A holds them in bits 4 to 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SourceState(pub u8);

impl SourceState {
    /// The state of the low three bits of `bits`, as the field stores them.
    pub fn from_bits(bits: u32) -> SourceState {
        SourceState((bits & 7) as u8)
    }

    /// Not started, or its voice was given back to wait for a better time.
    pub const IDLE: SourceState = SourceState(0);
    /// The voice plays.
    pub const PLAYING: SourceState = SourceState(1);
    /// The voice was asked to stop.
    pub const STOPPING: SourceState = SourceState(2);
    /// Finished: the pool frees the source once its voice is gone.
    pub const FINISHED: SourceState = SourceState(3);
}

/// When the pool frees a source by itself (the three high bits of the byte at
/// +0x7A).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReleasePolicy(pub u8);

impl ReleasePolicy {
    /// The policy of the low three bits of `bits`, as the field stores them.
    pub fn from_bits(bits: i32) -> ReleasePolicy {
        ReleasePolicy((bits & 7) as u8)
    }

    /// The owner frees the source.
    pub const MANUAL: ReleasePolicy = ReleasePolicy(0);
    /// Free it when its voice has ended.
    pub const WHEN_ENDED: ReleasePolicy = ReleasePolicy(1);
    /// Stop it when the owner has not played it again since the last frame.
    pub const WHEN_NOT_REFRESHED: ReleasePolicy = ReleasePolicy(2);
    /// Nothing: the owner keeps the source (the channel pool uses it).
    pub const HELD: ReleasePolicy = ReleasePolicy(3);
}

/// How the pitch changes over time (the four bits at +0x7A and +0x7B).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PitchMode(pub u8);

impl PitchMode {
    /// The mode of the low four bits of `bits`, as the field stores them.
    pub fn from_bits(bits: u32) -> PitchMode {
        PitchMode((bits & 0xF) as u8)
    }

    /// The pitch stays what was set.
    pub const CONSTANT: PitchMode = PitchMode(0);
    /// The pitch moves with a speed until it reaches a limit.
    pub const SWEEP: PitchMode = PitchMode(1);
    /// A random walk between two bounds.
    pub const WOBBLE: PitchMode = PitchMode(2);
    /// The pitch follows a ramp over the source's time.
    pub const CURVE: PitchMode = PitchMode(3);
    /// Rise, hold, fall.
    pub const RISE_HOLD_FALL: PitchMode = PitchMode(4);
}

/// What each slot of [`SoundSource::pitch_parameters`] holds, by pitch mode.
pub mod pitch_slot {
    /// [`PitchMode::SWEEP`](super::PitchMode::SWEEP): the change per second.
    pub const SWEEP_SPEED: usize = 0;
    /// The pitch the sweep stops at.
    pub const SWEEP_LIMIT: usize = 1;
    /// [`PitchMode::WOBBLE`](super::PitchMode::WOBBLE): the upper bound.
    pub const WOBBLE_HIGH: usize = 0;
    /// The lower bound.
    pub const WOBBLE_LOW: usize = 1;
    /// The largest step per second.
    pub const WOBBLE_STEP: usize = 2;
    /// [`PitchMode::CURVE`](super::PitchMode::CURVE): when the ramp starts.
    pub const CURVE_START_TIME: usize = 0;
    /// When it ends.
    pub const CURVE_END_TIME: usize = 1;
    /// The pitch at its start.
    pub const CURVE_START_PITCH: usize = 2;
    /// The pitch at its end.
    pub const CURVE_END_PITCH: usize = 3;
    /// [`PitchMode::RISE_HOLD_FALL`](super::PitchMode::RISE_HOLD_FALL): how
    /// long the pitch rises.
    pub const RISE_TIME: usize = 0;
    /// How long it holds.
    pub const HOLD_TIME: usize = 1;
    /// How long it falls.
    pub const FALL_TIME: usize = 2;
    /// The pitch the rise starts from.
    pub const RISE_PITCH: usize = 3;
    /// The pitch it holds.
    pub const HOLD_PITCH: usize = 4;
    /// The pitch the fall ends at.
    pub const FALL_PITCH: usize = 5;
}

/// The flags of a source, the halfword at +0x7C: changes not applied to its
/// voice yet (`PITCH`, `VOLUME`, `REVERB`, `PAN`), the state of the release
/// policy and of a sustained sound (`REFRESHED`, `WAITING_FOR_VOICE`), and
/// modes that last (`POSITIONAL`, `LISTENER_VOLUME`, `LISTENER_UNDERWATER`,
/// `UNSCALED_VOLUME`, `RAW_REVERB`, `ALWAYS_AUDIBLE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SourceFlags(pub u16);

impl SourceFlags {
    /// The owner played the source since the last frame (policy 2).
    pub const REFRESHED: SourceFlags = SourceFlags(0x1);
    /// The source is positional: its volume and pan follow the listener.
    pub const POSITIONAL: SourceFlags = SourceFlags(0x2);
    /// The pitch changed.
    pub const PITCH: SourceFlags = SourceFlags(0x4);
    /// The volume changed.
    pub const VOLUME: SourceFlags = SourceFlags(0x8);
    /// The reverb changed.
    pub const REVERB: SourceFlags = SourceFlags(0x10);
    /// The sustained sound waits for a voice.
    pub const WAITING_FOR_VOICE: SourceFlags = SourceFlags(0x20);
    /// The volume depends on whether the listener is under water (see
    /// [`SoundSource::listener_volume`]).
    pub const LISTENER_VOLUME: SourceFlags = SourceFlags(0x40);
    /// With [`SourceFlags::LISTENER_VOLUME`]: the volume is scaled while the
    /// listener is under water, not while it is above.
    pub const LISTENER_UNDERWATER: SourceFlags = SourceFlags(0x80);
    /// The fixed pan changed.
    pub const PAN: SourceFlags = SourceFlags(0x100);
    /// The volume is not scaled by the duck factor.
    pub const UNSCALED_VOLUME: SourceFlags = SourceFlags(0x200);
    /// The reverb value is the effect mix itself.
    pub const RAW_REVERB: SourceFlags = SourceFlags(0x400);
    /// Audible whatever the distance.
    pub const ALWAYS_AUDIBLE: SourceFlags = SourceFlags(0x800);

    /// Whether all of `flags` are set.
    pub fn contains(self, flags: SourceFlags) -> bool {
        self.0 & flags.0 == flags.0
    }

    /// Sets `flags`.
    pub fn insert(&mut self, flags: SourceFlags) {
        self.0 |= flags.0;
    }

    /// Clears `flags`.
    pub fn remove(&mut self, flags: SourceFlags) {
        self.0 &= !flags.0;
    }
}

impl core::ops::BitOr for SourceFlags {
    type Output = SourceFlags;

    fn bitor(self, other: SourceFlags) -> SourceFlags {
        SourceFlags(self.0 | other.0)
    }
}

/// A function of the game that the source calls when its voice is stopped.
/// The original stores the function's address; the environment knows what it
/// is ([`Environment::call_stop_callback`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StopCallback(pub core::num::NonZeroU32);

/// One sound source (0x80 bytes).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoundSource {
    /// Where the sound comes from (+0x0).
    pub position: Vec3,
    /// The squared distance up to which the sound is at full volume (+0xC).
    pub inner_radius_squared: f32,
    /// The squared distance from which the sound is at its far volume (+0x10).
    pub outer_radius_squared: f32,
    /// The pan, 0 (left) to 127 (right), as the smoothing keeps it (+0x14).
    pub pan: f32,
    /// The volume beyond the outer radius (+0x18).
    pub far_volume: i16,
    /// Nonzero: the pan moves towards its target a little each update (+0x1A).
    pub smooth_pan: u8,
    /// Nonzero: the source is positional (+0x1B).
    pub positional: u8,
    /// Nonzero: the source is behind the listener (+0x1C).
    pub behind_listener: u8,
    /// Nonzero: the source counts as behind the listener always (+0x1D).
    pub always_behind: u8,
    /// The map section group the source is in, cached for the zone query
    /// (+0x20).
    pub zone_group: i32,
    /// The volume inside that group, cached likewise (+0x24).
    pub zone_volume: i32,
    /// The parameters of the pitch mode (+0x28 to +0x3C), by the slots of
    /// [`pitch_slot`]. A slot means something else in each mode, and a mode
    /// leaves the slots it does not use as they were.
    pub pitch_parameters: [f32; 6],
    /// Seconds of the volume envelope's attack (+0x40).
    pub attack: f32,
    /// Seconds of its decay (+0x44).
    pub decay: f32,
    /// Seconds of its hold (+0x48).
    pub hold: f32,
    /// The lower bound of the envelope's volume (+0x4C).
    pub minimum_volume: i16,
    /// The upper bound of the envelope's volume (+0x4E).
    pub maximum_volume: i16,
    /// How far the volume drifts at random during the hold (+0x50).
    pub drift: f32,
    /// Seconds since the source started (+0x54).
    pub elapsed: f32,
    /// The game's sound number, from 1001 on (+0x58).
    pub sound: i16,
    /// The volume the owner set (+0x5A).
    pub volume: i16,
    /// The volume last given to the voice (+0x5C).
    pub applied_volume: i16,
    /// The map the source belongs to (+0x5E).
    pub context: i16,
    /// The reverb (+0x60).
    pub reverb: u8,
    /// The pan of a source that has a fixed one (+0x61).
    pub fixed_pan: u8,
    /// Updates until the source stops; 255 means never (+0x62).
    pub countdown: u8,
    /// Nonzero: the volume falls off with the distance (+0x63).
    pub distance_falloff: u8,
    /// The function called when the voice stops (+0x64).
    pub stop_callback: Option<StopCallback>,
    /// What the function is given (+0x68).
    pub callback_argument: i32,
    /// The pitch factor (+0x6C).
    pub pitch: f32,
    /// The volume factors for a listener above and below the water (+0x70).
    pub listener_volume: [f32; 2],
    /// Whether the source is allocated (+0x78).
    pub in_use: bool,
    /// The voice handle (+0x79).
    pub voice_handle: VoiceHandle,
    /// The release policy.
    pub policy: ReleasePolicy,
    /// What the source does with its voice.
    pub state: SourceState,
    /// How the pitch changes.
    pub mode: PitchMode,
    /// The volume ramps down to the end (bit 5 of +0x7A).
    pub stopping: bool,
    /// The source's end is timed by its envelope (bit 4).
    pub timed: bool,
    /// The volume follows the envelope (bit 3).
    pub envelope: bool,
    /// The source ducks the music while it plays (bit 2).
    pub ducks_music: bool,
    /// The source is freed when its timed envelope ends (bit 1).
    pub release_when_timed_out: bool,
    /// The lowest bit of +0x7B, which no function touches.
    pub unused_flag: bool,
    /// The flags of the halfword at +0x7C.
    pub flags: SourceFlags,
}

impl Default for SoundSource {
    fn default() -> SoundSource {
        SoundSource {
            position: Vec3::ZERO,
            inner_radius_squared: 0.0,
            outer_radius_squared: 0.0,
            pan: 0.0,
            far_volume: 0,
            smooth_pan: 0,
            positional: 0,
            behind_listener: 0,
            always_behind: 0,
            zone_group: 0,
            zone_volume: 0,
            pitch_parameters: [0.0; 6],
            attack: 0.0,
            decay: 0.0,
            hold: 0.0,
            minimum_volume: 0,
            maximum_volume: 0,
            drift: 0.0,
            elapsed: 0.0,
            sound: 0,
            volume: 0,
            applied_volume: 0,
            context: 0,
            reverb: 0,
            fixed_pan: 0,
            countdown: 0,
            distance_falloff: 0,
            stop_callback: None,
            callback_argument: 0,
            pitch: 0.0,
            listener_volume: [1.0; 2],
            in_use: false,
            voice_handle: VoiceHandle::NONE,
            policy: ReleasePolicy::MANUAL,
            state: SourceState::IDLE,
            mode: PitchMode::CONSTANT,
            stopping: false,
            timed: false,
            envelope: false,
            ducks_music: false,
            release_when_timed_out: false,
            unused_flag: false,
            flags: SourceFlags(0),
        }
    }
}

impl SoundSource {
    // The original's accessors of the bit fields, with its raw values; the
    // module itself uses the typed fields.

    /// Sets the release policy: the low three bits of `policy`.
    #[doc(alias = "func_800C11F8")]
    pub fn set_release_policy(&mut self, policy: i32) {
        self.policy = ReleasePolicy::from_bits(policy);
    }

    /// Sets the state: the low three bits of `state`.
    #[doc(alias = "func_800C1210")]
    pub fn set_state(&mut self, state: u32) {
        self.state = SourceState::from_bits(state);
    }

    /// Sets the flags of `mask` that fit in the halfword.
    #[doc(alias = "func_800C13A0")]
    pub fn set_flags(&mut self, mask: u32) {
        self.flags.0 |= mask as u16;
    }

    /// Clears the flags of `mask`.
    #[doc(alias = "func_800C13B0")]
    pub fn clear_flags(&mut self, mask: u32) {
        self.flags.0 &= !(mask as u16);
    }

    /// The flags among `mask` that are set (nonzero if any is).
    #[doc(alias = "func_800C13C4")]
    pub fn flags_among(&self, mask: u32) -> u32 {
        u32::from(self.flags.0) & mask
    }

    /// Whether none of the flags in `mask` is set.
    #[doc(alias = "func_800C13D0")]
    pub fn no_flags_among(&self, mask: i32) -> bool {
        (i32::from(self.flags.0) & mask) == 0
    }

    /// Whether the source is positional and behind the listener: its effect
    /// mix is in the upper half (see [`SourceSettings::reverb_mix`]).
    pub fn sounds_behind(&self) -> bool {
        self.positional != 0 && self.behind_listener != 0
    }
}

/// One entry of the voice handle table (8 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VoiceEntry {
    /// The sound player's sound that the handle follows. The sound player
    /// sets it when the sound starts and clears it when the sound ends.
    pub sound: Option<SoundId>,
    /// Whether a source holds the handle.
    pub in_use: bool,
}

/// The voice handles (`D_80128B10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VoiceTable {
    /// The entries; the handle `n` is entry `n - 1`.
    pub entries: [VoiceEntry; VOICE_HANDLE_COUNT],
}

impl VoiceTable {
    /// The sound the handle follows, if it is still alive.
    #[doc(alias = "func_800C1448")]
    pub fn sound(&self, handle: VoiceHandle) -> Option<SoundId> {
        self.entries[handle.index()].sound
    }

    /// Gives the handle back (clears the in-use word; the sound stays).
    #[doc(alias = "func_800C1568")]
    pub fn release(&mut self, handle: VoiceHandle) {
        self.entries[handle.index()].in_use = false;
    }

    /// Clears the whole table.
    #[doc(alias = "func_800C157C")]
    pub fn clear(&mut self) {
        self.entries = [VoiceEntry::default(); VOICE_HANDLE_COUNT];
    }

    /// Takes a free handle: an entry that no source holds and whose sound is
    /// gone. Returns [`VoiceHandle::NONE`] if all 16 are held.
    ///
    /// The original repeats the scan while some entry is neither held nor
    /// free (its sound has not ended yet), until the audio thread clears it.
    ///
    /// # Panics
    ///
    /// With [`VOICE_WAIT`] in that case.
    #[doc(alias = "func_800C15BC")]
    pub fn allocate(&mut self) -> VoiceHandle {
        let mut used = 0;
        for (index, entry) in self.entries.iter_mut().enumerate() {
            if entry.in_use {
                used += 1;
            } else if entry.sound.is_none() {
                entry.in_use = true;
                return VoiceHandle((index + 1) as u8);
            }
        }
        assert!(used >= VOICE_HANDLE_COUNT, "{VOICE_WAIT}");
        VoiceHandle::NONE
    }
}

impl SoundHandles for VoiceTable {
    fn get(&self, handle: HandleId) -> Option<SoundId> {
        self.entries[handle.0 as usize].sound
    }

    fn set(&mut self, handle: HandleId, sound: Option<SoundId>) {
        self.entries[handle.0 as usize].sound = sound;
    }
}

/// The words of the original's globals that configure the sources.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SourceSettings {
    /// Added to the reverb of a source that is not positional behind the
    /// listener, times 127 (`D_8011A870`).
    pub reverb_offset: f32,
    /// The factor of that reverb (`D_8011A874`).
    pub reverb_scale: f32,
    /// The factor on the volume of every source: eased down to 0.5 while a
    /// dialog is active and back up to 1 (`D_8011A878`).
    pub duck_factor: f32,
    /// The pitch that sound-script opcode 29 sets (`D_8012A990`).
    pub default_pitch: f32,
    /// The volume that opcode 30 sets (`D_8012A994`).
    pub default_volume: i16,
    /// The sound number that opcode 33 sets (`D_8012A996`).
    pub default_sound: i16,
}

/// The initial values of the three settings the original initialises
/// (`D_8011A870`, `D_8011A874`, `D_8011A878`): ROM content, supplied by the
/// caller.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InitialSettings {
    /// `D_8011A870`.
    pub reverb_offset: f32,
    /// `D_8011A874`.
    pub reverb_scale: f32,
    /// `D_8011A878`.
    pub duck_factor: f32,
}

impl SourceSettings {
    /// The effect mix of a voice from a source's reverb and its flags: with
    /// `raw` the reverb itself, otherwise the reverb moved by the offset and
    /// the scale and clamped to 0 to 127; 128 is added for a positional
    /// source behind the listener.
    #[doc(alias = "func_800C122C")]
    pub fn reverb_mix(&self, reverb: i32, behind: bool, raw: bool) -> i32 {
        if raw {
            return if behind {
                reverb.wrapping_add(128)
            } else {
                reverb
            };
        }
        let value = (reverb as f32 + self.reverb_offset * 127.0) * self.reverb_scale;
        // The original's MAX_C(0, MIN_C(127, value)).
        let clamped = max_f32(0.0, min_f32(127.0, value));
        if behind {
            truncate_to_i32(clamped + 128.0)
        } else {
            truncate_to_i32(clamped)
        }
    }
}

/// What the sound player does for the sources (the original's calls of
/// `func_80020790`, `func_80020760`, `func_80020A60` and `func_80020C08`,
/// which `bt_audio::engine::sndplayer::SoundPlayer` ports).
pub trait SoundPlayback {
    /// Creates the sound player with a configuration: the original allocates
    /// the player's heap block (`func_80012EDC`) and starts the player
    /// (`func_8001EB10`, `SoundPlayer::new`).
    fn create_sound_player(&mut self, config: &PlayerConfig);

    /// Starts a sound and stores it in the voice handle `owner` (the
    /// original's `func_80020790`; the sound player stores the sound there
    /// itself and clears it when the sound ends).
    // The sound player's own arguments (`SoundPlayer::play`): the wave cache,
    // the ROM and the frame counter its lookups need, the handles, the sound,
    // its parameters and the handle that follows it.
    #[allow(clippy::too_many_arguments)]
    fn play_sound<R: RomSource>(
        &mut self,
        banks: &mut SoundBanks,
        rom: &R,
        frames: &FrameCounter,
        voices: &mut VoiceTable,
        id: i16,
        params: PlayParams,
        owner: HandleId,
    );

    /// Where the sound is in its life, as the original's byte (`func_80020760`):
    /// 0 once it has ended.
    fn sound_phase(&mut self, sound: SoundId) -> u8;

    /// Asks the sound to stop (`func_80020A60`).
    fn stop_sound(&mut self, sound: SoundId);

    /// Posts an event for the sound (`func_80020C08`); the original does
    /// nothing for a missing sound.
    fn post_sound_event(&mut self, sound: Option<SoundId>, kind: SoundEventKind, data: u32);
}

/// What the sources ask of the music. [`crate::music::MusicLink`] implements
/// it for a [`crate::music::Music`] and its environment, so that the requests
/// are carried out by the music's own functions; the game's environment for
/// the sources holds the link. (The sources do not own the music, hence the
/// trait.)
pub trait MusicRequests {
    /// Lowers the music for a source that ducks it (`func_800FEC60`).
    fn duck_music(&mut self, request: i32);

    /// Ends that (`func_800FECB8`).
    fn restore_music(&mut self, request: i32);

    /// Stops every music slot and waits until the players are idle
    /// (`func_80017244`).
    fn stop_all_music(&mut self);

    /// Unloads the music assets that are not in use (`func_80016E7C`).
    fn unload_unused_music(&mut self);
}

/// Everything the sources ask of the rest of the game. One method per call
/// of the original; the doc names the original's function. These functions
/// belong to other modules (some are not ported yet), so no method carries
/// an alias.
pub trait Environment: SoundPlayback + MusicRequests {
    /// The game's time step in seconds (`func_800D8FF8`, `bt_core::time`).
    fn frame_delta(&mut self) -> f32;

    /// A random float between the bounds from the secondary stream
    /// (`func_800DC264`, `bt_core::math::rng`).
    fn random_float(&mut self, low: f32, high: f32) -> f32;

    /// A random integer between the bounds from the secondary stream
    /// (`func_800DC214`).
    fn random_int(&mut self, low: i32, high: i32) -> i32;

    /// Writes the camera's position to `out` (`func_800E3980`,
    /// `bt_render::camera`). An out-parameter, not a return value: the
    /// original passes the caller's vector, which can be one of the
    /// source's, and the verification compares that pointer.
    fn camera_position(&mut self, out: &mut Vec3);

    /// Writes the camera's rotation in degrees to `out` (`func_800E3A58`;
    /// an out-parameter as for [`Environment::camera_position`]).
    fn camera_rotation(&mut self, out: &mut Vec3);

    /// The number of players in the game (`func_800F5310`).
    fn player_count(&mut self) -> i32;

    /// Whether the map section has the flag (`func_800EA068`).
    fn section_flag(&mut self, flag: i32) -> bool;

    /// The player nearest to `point`; writes its position to `out`
    /// (`_plsu_entrypoint_0`, the overlay `pl/su`).
    fn nearest_player(&mut self, out: &mut Vec3, point: &Vec3) -> i32;

    /// The camera of a player (`func_800F5EF8`; the decomp declares it
    /// `void`, and the callers use its result).
    fn player_camera(&mut self, player: i32) -> i32;

    /// The mode of a camera (`func_8010FFA8`).
    fn camera_mode(&mut self, camera: i32) -> i32;

    /// The position of a camera, written to `out` (`func_8010FFB0`, which the
    /// decomp declares with one parameter; the original passes it the output
    /// vector and a second one that it does not use).
    fn camera_view_position(&mut self, camera: i32, out: &mut Vec3);

    /// Whether the camera is submerged (`func_8010FFD8`).
    fn camera_submerged(&mut self, camera: i32) -> bool;

    /// The swimming state of a player: 2 under water (`func_800F5D18`; the
    /// decomp declares it `void`, and the callers use its result).
    fn player_swim_state(&mut self, player: i32) -> i32;

    /// Whether the current player's camera is submerged (`func_800A5490`).
    fn current_camera_submerged(&mut self) -> bool;

    /// The map the game is on (`func_800EA05C`).
    fn map_id(&mut self) -> i16;

    /// A state of the scene; 4 makes every source count as quiet
    /// (`func_800A8184`).
    fn scene_mode(&mut self) -> i16;

    /// Whether a dialog is active (`func_800C0638`).
    fn dialog_active(&mut self) -> bool;

    /// Looks the position up in the map's zones, with the cache the source
    /// keeps (`func_800CCEF4`): `group` and `volume` are read and written.
    /// Whether the position is in a zone.
    fn zone_lookup(&mut self, position: &Vec3, group: &mut i32, volume: &mut i32) -> bool;

    /// Whether a zone group has the reverb flag (`func_800CBC00`).
    fn zone_group_flag(&mut self, group: i32) -> bool;

    /// The kind of a zone group (`func_800CBBE0`): 2 to 6 set the reverb
    /// of a new voice to 25, 20, 15, 10 and 5.
    fn zone_group_kind(&mut self, group: i32) -> i32;

    /// Sets the priority of the audio thread (`osSetThreadPri(0, priority)`,
    /// `bt_platform::os`).
    fn set_audio_thread_priority(&mut self, priority: i32);

    /// Calls the function a source registered for its voice's stop
    /// (the original calls the stored address with the source's handle and
    /// argument).
    fn call_stop_callback(&mut self, callback: StopCallback, source: SourceId, argument: i32);
}

/// What the functions that look a sound up need on top of the
/// environment: the wave cache, the ROM it reads on a miss, and the frame
/// counter it stamps on a slot.
pub struct Context<'a, E, R> {
    /// The environment.
    pub env: &'a mut E,
    /// The instrument table and the wave cache.
    pub banks: &'a mut SoundBanks,
    /// The ROM, read when the cache misses.
    pub rom: &'a R,
    /// The game's frame counter.
    pub frames: &'a FrameCounter,
}

/// The position of the listener for a sound at `position`: the camera, or in
/// a multiplayer game the nearest player's. `listener` keeps its value where
/// the original writes nothing.
#[doc(alias = "func_800C1070")]
pub fn listener_position(env: &mut impl Environment, listener: &mut Vec3, position: &Vec3) {
    if env.player_count() != 0 {
        if env.section_flag(0x20) {
            env.nearest_player(listener, position);
            return;
        }
        let nearest = env.nearest_player(listener, position);
        let camera = env.player_camera(nearest);
        if env.camera_mode(camera) != 2 {
            env.camera_view_position(camera, listener);
        }
    } else {
        env.camera_position(listener);
    }
}

/// Whether the listener for a sound at `position` is under water.
#[doc(alias = "func_800C1104")]
pub fn listener_is_underwater(env: &mut impl Environment, position: &Vec3) -> bool {
    let mut unused = Vec3::ZERO;
    if env.player_count() != 0 {
        if env.section_flag(0x20) {
            let player = env.nearest_player(&mut unused, position);
            return env.player_swim_state(player) == 2;
        }
        let player = env.nearest_player(&mut unused, position);
        let camera = env.player_camera(player);
        if env.camera_mode(camera) == 2 {
            return env.player_swim_state(player) == 2;
        }
        return env.camera_submerged(camera);
    }
    env.current_camera_submerged()
}

/// The sound sources and the voice handles.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundSources {
    /// The pool; source 0 is never handed out.
    pub sources: [SoundSource; SOURCE_COUNT],
    /// The voice handles.
    pub voices: VoiceTable,
    /// The settings the sources share.
    pub settings: SourceSettings,
}

impl SoundSources {
    /// The state of the game before its first update: every source free, no
    /// voice handle held, the settings the original's data starts with
    /// (`initial`) and the others zero.
    pub fn new(initial: &InitialSettings) -> SoundSources {
        SoundSources {
            sources: [SoundSource::default(); SOURCE_COUNT],
            voices: VoiceTable::default(),
            settings: SourceSettings {
                reverb_offset: initial.reverb_offset,
                reverb_scale: initial.reverb_scale,
                duck_factor: initial.duck_factor,
                default_pitch: 0.0,
                default_volume: 0,
                default_sound: 0,
            },
        }
    }

    /// The source with this number (`func_800C1414`).
    #[doc(alias = "func_800C1414")]
    pub fn source(&self, id: SourceId) -> &SoundSource {
        &self.sources[usize::from(id.0)]
    }

    /// The source with this number, to change.
    pub fn source_mut(&mut self, id: SourceId) -> &mut SoundSource {
        &mut self.sources[usize::from(id.0)]
    }

    /// The source with this number, to change; `None` for
    /// [`SourceId::NONE`], which the original's setters skip.
    pub fn get_mut(&mut self, id: SourceId) -> Option<&mut SoundSource> {
        (!id.is_none()).then(|| &mut self.sources[usize::from(id.0)])
    }

    /// Marks every source free.
    #[doc(alias = "func_800C13E4")]
    pub fn clear_all_sources(&mut self) {
        for source in &mut self.sources {
            source.in_use = false;
        }
    }

    /// Takes the first free source from 1 to 59, or [`SourceId::NONE`].
    #[doc(alias = "func_800C145C")]
    pub fn allocate_id(&mut self) -> SourceId {
        for index in 1..SOURCE_COUNT {
            if !self.sources[index].in_use {
                self.sources[index].in_use = true;
                return SourceId(index as u8);
            }
        }
        SourceId::NONE
    }

    /// Frees a source and its voice handle.
    #[doc(alias = "func_800C16A4")]
    pub fn release_source(&mut self, id: SourceId) {
        let source = &mut self.sources[usize::from(id.0)];
        if source.voice_handle != VoiceHandle::NONE {
            self.voices.release(source.voice_handle);
            source.voice_handle = VoiceHandle::NONE;
        }
        source.in_use = false;
    }

    /// Resets the voice handles and the sources.
    #[doc(alias = "func_800C28D8")]
    pub fn reset(&mut self) {
        self.voices.clear();
        self.clear_all_sources();
    }

    /// Sets the reverb offset and scale (`D_8011A870`, `D_8011A874`).
    #[doc(alias = "func_800C4308")]
    pub fn set_reverb_settings(&mut self, offset: f32, scale: f32) {
        self.settings.reverb_offset = offset;
        self.settings.reverb_scale = scale;
    }

    /// Sets the pitch that script opcode 29 uses.
    #[doc(alias = "func_800C4B64")]
    pub fn set_default_pitch(&mut self, pitch: f32) {
        self.settings.default_pitch = pitch;
    }

    /// Sets the volume that script opcode 30 uses (the low 16 bits).
    #[doc(alias = "func_800C4B70")]
    pub fn set_default_volume(&mut self, volume: i32) {
        self.settings.default_volume = volume as i16;
    }

    /// Sets the sound that script opcode 33 uses (the low 16 bits).
    #[doc(alias = "func_800C4B7C")]
    pub fn set_default_sound(&mut self, sound: u32) {
        self.settings.default_sound = sound as i16;
    }
}

/// Stops the voice of a source that is playing: the source goes to the
/// stopping state and its sound is asked to stop (`func_800C1860`).
#[doc(alias = "func_800C1860")]
pub fn stop_voice(source: &mut SoundSource, voices: &VoiceTable, env: &mut impl Environment) {
    if source.state == SourceState::PLAYING {
        source.flags.remove(SourceFlags::WAITING_FOR_VOICE);
        source.state = SourceState::STOPPING;
        let handle = source.voice_handle;
        if handle != VoiceHandle::NONE {
            sound_api::stop_sound_if_alive(env, voices.sound(handle));
        }
    }
}

/// Sets the effect mix of a voice from a source's reverb and flags
/// (`func_800C18C8`; the original's `positional` and `behind` arguments
/// count only together, as `behind`).
#[doc(alias = "func_800C18C8")]
pub fn set_voice_effect_mix(
    voices: &VoiceTable,
    settings: &SourceSettings,
    env: &mut impl Environment,
    handle: VoiceHandle,
    reverb: i32,
    behind: bool,
    raw: bool,
) {
    if handle != VoiceHandle::NONE {
        let mix = settings.reverb_mix(reverb, behind, raw);
        sound_api::set_sound_fx_mix(env, voices.sound(handle), mix);
    }
}

/// Sets the pan of a voice (`func_800C191C`).
#[doc(alias = "func_800C191C")]
pub fn set_voice_pan(
    voices: &VoiceTable,
    env: &mut impl Environment,
    handle: VoiceHandle,
    pan: i32,
) {
    if handle != VoiceHandle::NONE {
        sound_api::set_sound_pan(env, voices.sound(handle), pan);
    }
}

/// Sets the pitch of a voice (`func_800C1950`); the original passes the
/// factor's bits as an integer.
#[doc(alias = "func_800C1950")]
pub fn set_voice_pitch(
    voices: &VoiceTable,
    env: &mut impl Environment,
    handle: VoiceHandle,
    pitch: f32,
) {
    if handle != VoiceHandle::NONE {
        sound_api::set_sound_pitch(env, voices.sound(handle), pitch);
    }
}

/// Sets the volume of a voice (`func_800C1984`), scaled by the duck factor
/// unless `unscaled`.
#[doc(alias = "func_800C1984")]
pub fn set_voice_volume(
    voices: &VoiceTable,
    settings: &SourceSettings,
    env: &mut impl Environment,
    handle: VoiceHandle,
    volume: i32,
    unscaled: bool,
) {
    if handle != VoiceHandle::NONE {
        let mut volume = volume;
        if !unscaled {
            volume = truncate_to_i32(volume as f32 * settings.duck_factor);
        }
        sound_api::set_sound_volume(env, voices.sound(handle), (volume & 0xFFFF) as u16);
    }
}

/// The volume of a source at its distance from the listener: `volume`
/// inside the inner radius, the far volume beyond the outer one, a linear
/// blend of the two between (the radii are squared).
#[doc(alias = "func_800C19E4")]
pub fn distance_volume(env: &mut impl Environment, source: &SoundSource, volume: i32) -> i32 {
    let mut listener = Vec3::ZERO;
    listener_position(env, &mut listener, &source.position);
    let mut delta = Vec3::ZERO;
    vec3::subtract(&mut delta, &source.position, &listener);
    let distance_squared = vec3::length_squared(&delta);
    let inner = source.inner_radius_squared;
    if distance_squared < inner {
        return volume;
    }
    let outer = source.outer_radius_squared;
    if distance_squared < outer {
        let far = i32::from(source.far_volume);
        let scaled =
            ((outer - distance_squared) / (outer - inner)) * (volume.wrapping_sub(far) as f32);
        return truncate_to_i32(far as f32 + scaled);
    }
    i32::from(source.far_volume)
}

/// The pan of a positional source from its angle to the camera, given to the
/// voice (`func_800C1AA4`).
#[doc(alias = "func_800C1AA4")]
pub fn update_pan(
    voices: &VoiceTable,
    settings: &SourceSettings,
    env: &mut impl Environment,
    source: &mut SoundSource,
) {
    let mut camera_position = Vec3::ZERO;
    env.camera_position(&mut camera_position);
    let mut delta = Vec3::ZERO;
    vec3::subtract(&mut delta, &source.position, &camera_position);
    if delta.x * delta.x + delta.y * delta.y + delta.z * delta.z < 10.0 {
        source.pan = 64.0;
    } else {
        // The original's `angles[0]` is written only on one path (see the
        // module documentation); the other paths read the stack.
        let mut angle = None;
        source.behind_listener = source.always_behind;
        if source.behind_listener == 0 {
            let mut camera_rotation = Vec3::ZERO;
            env.camera_rotation(&mut camera_rotation);
            let rotation = Vec3::new(-camera_rotation.x, -camera_rotation.y, -camera_rotation.z);
            let mut rotated = Vec3::ZERO;
            vec3::rotate_yxz(&mut rotated, &rotation, delta.x, delta.y, delta.z);
            let mut yaw = bt_core::math::angle::yaw_of_xz_vector(&rotated);
            if let Some(value) = yaw.as_mut() {
                *value = 180.0 - *value;
                if *value < -90.0 {
                    *value = -180.0 - *value;
                    if source.positional != 0 {
                        source.behind_listener = 1;
                    }
                } else if *value > 90.0 {
                    *value = 180.0 - *value;
                    if source.positional != 0 {
                        source.behind_listener = 1;
                    }
                }
            }
            angle = yaw;
        }
        set_voice_effect_mix(
            voices,
            settings,
            env,
            source.voice_handle,
            i32::from(source.reverb),
            source.sounds_behind(),
            source.flags.contains(SourceFlags::RAW_REVERB),
        );
        let angle = angle.unwrap_or_else(|| panic!("{UNREAD_ANGLE}"));
        let target = truncate_to_i32(angle * 0.7 + 64.0);
        if source.smooth_pan != 0 {
            source.pan += 0.07 * (target as f32 - source.pan);
        } else {
            source.pan = target as f32;
        }
    }
    set_voice_pan(
        voices,
        env,
        source.voice_handle,
        truncate_to_i32(source.pan),
    );
}

/// Scales a source's volume for the listener above or under water
/// (`func_800C1CCC`).
#[doc(alias = "func_800C1CCC")]
pub fn scale_volume_for_listener(
    env: &mut impl Environment,
    source: &SoundSource,
    volume: i32,
) -> i32 {
    let mut volume = volume;
    if source.flags.contains(SourceFlags::LISTENER_VOLUME) {
        let underwater = listener_is_underwater(env, &source.position);
        if source.flags.contains(SourceFlags::LISTENER_UNDERWATER) {
            if underwater {
                volume = truncate_to_i32(volume as f32 * source.listener_volume[1]);
            }
        } else if !underwater {
            volume = truncate_to_i32(volume as f32 * source.listener_volume[0]);
        }
    }
    volume
}

/// Whether the sound effect is a sustained one: its wave record has no decay
/// (`func_800DC548`, which `func_800C42E0` calls for sound `sound`).
#[doc(alias = "func_800C42E0")]
pub fn is_sustained_sound<E, R: RomSource>(ctx: &mut Context<'_, E, R>, sound: i32) -> bool {
    sound_api::wave_is_sustained(ctx.banks, ctx.rom, ctx.frames, 0, sound.wrapping_sub(0x3E9))
}

impl SoundSources {
    /// Applies the pending changes of a source to its voice and returns how
    /// quiet the source is: nonzero when its volume is below 100, plus one
    /// while the scene mode is 4 (`func_800C1D80`).
    #[doc(alias = "func_800C1D80")]
    pub fn update_voice(&mut self, env: &mut impl Environment, id: SourceId) -> i32 {
        let source = &mut self.sources[usize::from(id.0)];
        update_voice(&mut self.voices, &self.settings, env, source)
    }
}

/// The body of [`SoundSources::update_voice`] on a source.
fn update_voice(
    voices: &mut VoiceTable,
    settings: &SourceSettings,
    env: &mut impl Environment,
    source: &mut SoundSource,
) -> i32 {
    let mut quiet = 0;
    if source.state == SourceState::PLAYING && source.voice_handle != VoiceHandle::NONE {
        let handle = source.voice_handle;
        let context_changed = i32::from(env.map_id()) != i32::from(source.context);
        if source.flags.contains(SourceFlags::PITCH) {
            set_voice_pitch(voices, env, handle, source.pitch);
        }
        if source.flags.contains(SourceFlags::REVERB) && source.positional == 0 {
            set_voice_effect_mix(
                voices,
                settings,
                env,
                handle,
                i32::from(source.reverb),
                source.sounds_behind(),
                source.flags.contains(SourceFlags::RAW_REVERB),
            );
        }
        if source.flags.contains(SourceFlags::POSITIONAL) {
            if context_changed {
                set_voice_volume(
                    voices,
                    settings,
                    env,
                    handle,
                    i32::from(source.applied_volume),
                    source.flags.contains(SourceFlags::UNSCALED_VOLUME),
                );
            } else {
                let mut volume = if source.distance_falloff != 0 {
                    distance_volume(env, source, i32::from(source.volume))
                } else {
                    i32::from(source.volume)
                };
                if volume < 0x64 {
                    quiet = 1;
                }
                volume = scale_volume_for_listener(env, source, volume);
                source.applied_volume = volume as i16;
                set_voice_volume(
                    voices,
                    settings,
                    env,
                    handle,
                    volume,
                    source.flags.contains(SourceFlags::UNSCALED_VOLUME),
                );
                if !env.section_flag(0x20) {
                    update_pan(voices, settings, env, source);
                }
            }
        } else {
            if source.flags.contains(SourceFlags::PAN) {
                set_voice_pan(voices, env, handle, i32::from(source.fixed_pan));
            }
            if context_changed {
                set_voice_volume(
                    voices,
                    settings,
                    env,
                    handle,
                    i32::from(source.applied_volume),
                    source.flags.contains(SourceFlags::UNSCALED_VOLUME),
                );
            } else if source.flags.contains(SourceFlags::VOLUME) {
                let volume = scale_volume_for_listener(env, source, i32::from(source.volume));
                source.applied_volume = volume as i16;
                if volume < 0x64 {
                    quiet = 1;
                }
                set_voice_volume(
                    voices,
                    settings,
                    env,
                    handle,
                    volume,
                    source.flags.contains(SourceFlags::UNSCALED_VOLUME),
                );
            }
        }
        source.flags.remove(SourceFlags::PITCH);
        source.flags.remove(SourceFlags::VOLUME);
        source.flags.remove(SourceFlags::REVERB);
    }
    if env.scene_mode() == 4 {
        quiet += 1;
    }
    quiet
}

/// Stops a source's voice, runs its stop callback and ends the music duck
/// (`func_800C3CE8`).
fn stop_with_callback(
    source: &mut SoundSource,
    id: SourceId,
    voices: &VoiceTable,
    env: &mut impl Environment,
) {
    if id.is_none() {
        return;
    }
    if source.state != SourceState::PLAYING {
        return;
    }
    stop_voice(source, voices, env);
    if source.ducks_music {
        env.restore_music(4);
    }
    if let Some(callback) = source.stop_callback {
        env.call_stop_callback(callback, id, source.callback_argument);
    }
}

/// Finishes a source: stops it (with its callback) and marks it for the pool
/// to free (`func_800C2FDC`).
fn finish_source(
    source: &mut SoundSource,
    id: SourceId,
    voices: &VoiceTable,
    env: &mut impl Environment,
) {
    stop_with_callback(source, id, voices, env);
    source.state = SourceState::FINISHED;
}

impl SoundSources {
    /// Stops a source's voice and runs its stop callback (`func_800C3CE8`).
    #[doc(alias = "func_800C3CE8")]
    pub fn stop(&mut self, env: &mut impl Environment, id: SourceId) {
        if id.is_none() {
            return;
        }
        let source = &mut self.sources[usize::from(id.0)];
        stop_with_callback(source, id, &self.voices, env);
    }

    /// Stops a source and marks it finished; the update frees it once its
    /// voice is gone (`func_800C2FDC`). Returns 0.
    #[doc(alias = "func_800C2FDC")]
    pub fn finish(&mut self, env: &mut impl Environment, id: SourceId) -> i32 {
        let source = &mut self.sources[usize::from(id.0)];
        finish_source(source, id, &self.voices, env);
        0
    }

    /// Whether a finished source has no live voice left (`func_800C269C`).
    #[doc(alias = "func_800C269C")]
    pub fn is_finished_and_silent(&self, id: SourceId) -> bool {
        let source = self.source(id);
        if source.state != SourceState::FINISHED {
            return false;
        }
        if source.voice_handle == VoiceHandle::NONE {
            return true;
        }
        self.voices.sound(source.voice_handle).is_none()
    }

    /// The per-frame update of one source: the volume, the end of a timed
    /// envelope, the pitch mode, the release policy, and the voice of a
    /// sustained sound (`func_800C2000`). A source that finishes on the way
    /// is not updated further.
    #[doc(alias = "func_800C2000")]
    pub fn update_source<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        id: SourceId,
    ) {
        let dt = ctx.env.frame_delta();
        let index = usize::from(id.0);
        let source = &mut self.sources[index];
        source.elapsed += dt;
        if step_volume(source, id, &self.voices, ctx.env, dt).is_break()
            || end_timed_envelope(source, id, &self.voices, ctx.env).is_break()
        {
            return;
        }
        if source.voice_handle != VoiceHandle::NONE
            && source.state == SourceState::PLAYING
            && self.voices.sound(source.voice_handle).is_some()
        {
            update_pitch(source, dt, ctx.env);
        }
        if apply_release_policy(source, id, &self.voices, ctx.env).is_break() {
            return;
        }
        let quiet = update_voice(
            &mut self.voices,
            &self.settings,
            ctx.env,
            &mut self.sources[index],
        );
        self.manage_sustained_voice(ctx, index, quiet);
        let source = &mut self.sources[index];
        if source.voice_handle != VoiceHandle::NONE
            && self.voices.sound(source.voice_handle).is_none()
        {
            self.voices.release(source.voice_handle);
            source.voice_handle = VoiceHandle::NONE;
        }
    }

    /// The voice of a playing sustained sound (part of `func_800C2000`):
    /// given back while the source is quiet, taken again once it is not.
    fn manage_sustained_voice<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        index: usize,
        quiet: i32,
    ) {
        let sound = i32::from(self.sources[index].sound);
        if self.sources[index].state != SourceState::PLAYING || !is_sustained_sound(ctx, sound) {
            return;
        }
        if self.sources[index]
            .flags
            .contains(SourceFlags::WAITING_FOR_VOICE)
        {
            if quiet == 0 {
                let handle = self.voices.allocate();
                ctx.env.set_audio_thread_priority(0x33);
                start_voice(
                    &mut self.sources[index],
                    &mut self.voices,
                    &self.settings,
                    ctx,
                    handle,
                );
                self.sources[index]
                    .flags
                    .remove(SourceFlags::WAITING_FOR_VOICE);
                update_voice(
                    &mut self.voices,
                    &self.settings,
                    ctx.env,
                    &mut self.sources[index],
                );
                ctx.env.set_audio_thread_priority(0x14);
            }
        } else if quiet != 0 {
            let source = &mut self.sources[index];
            stop_voice(source, &self.voices, ctx.env);
            source.state = SourceState::PLAYING;
            source.flags.insert(SourceFlags::WAITING_FOR_VOICE);
        }
    }
}

/// The volume of a source that fades out or follows its envelope (part of
/// `func_800C2000`). Breaks when the fade-out has finished the source.
fn step_volume(
    source: &mut SoundSource,
    id: SourceId,
    voices: &VoiceTable,
    env: &mut impl Environment,
    dt: f32,
) -> ControlFlow<()> {
    if source.stopping {
        if source.decay == 0.0 {
            source.volume = 0;
        } else {
            source.volume = truncate_to_i32(
                f32::from(source.volume) - (f32::from(source.maximum_volume) / source.decay) * dt,
            ) as i16;
            source.volume = max_i32(0, i32::from(source.volume)) as i16;
            cap_applied_volume(source, env);
        }
        if source.volume <= 0 {
            finish_source(source, id, voices, env);
            return ControlFlow::Break(());
        }
    } else if source.envelope {
        follow_envelope(source, env);
        cap_applied_volume(source, env);
    } else {
        return ControlFlow::Continue(());
    }
    source.flags.insert(SourceFlags::VOLUME);
    ControlFlow::Continue(())
}

/// The volume of the envelope at the source's time: rising during the
/// attack, drifting at random within its bounds during the hold, falling
/// during the decay.
fn follow_envelope(source: &mut SoundSource, env: &mut impl Environment) {
    let span = i32::from(source.minimum_volume) + i32::from(source.maximum_volume);
    if source.elapsed < source.attack {
        let volume = truncate_to_i32((source.elapsed / source.attack) * span as f32 / 2.0);
        source.volume = volume as i16;
    } else if source.elapsed <= source.attack + source.hold {
        if source.volume < source.minimum_volume || source.maximum_volume < source.volume {
            source.volume = (span / 2) as i16;
        }
        let drift = env.random_float(-1.0, 1.0) * source.drift;
        let volume = truncate_to_i32(f32::from(source.volume) + drift);
        source.volume = volume as i16;
        // Not `clamp`, which panics for bounds the wrong way round.
        source.volume = source
            .volume
            .min(source.maximum_volume)
            .max(source.minimum_volume);
    } else {
        source.volume = truncate_to_i32(
            (1.0 - (source.elapsed - source.attack - source.hold) / source.decay) * span as f32
                / 2.0,
        ) as i16;
    }
}

/// On another map than the source's, the volume last given to the voice
/// does not stay above the source's volume.
fn cap_applied_volume(source: &mut SoundSource, env: &mut impl Environment) {
    if env.map_id() != source.context {
        source.applied_volume = source.applied_volume.min(source.volume);
    }
}

/// The end of a timed envelope (part of `func_800C2000`): the source is
/// finished, or only its voice stops. Breaks when the source finished.
fn end_timed_envelope(
    source: &mut SoundSource,
    id: SourceId,
    voices: &VoiceTable,
    env: &mut impl Environment,
) -> ControlFlow<()> {
    if source.timed && source.attack + source.hold + source.decay <= source.elapsed {
        if source.release_when_timed_out {
            finish_source(source, id, voices, env);
            return ControlFlow::Break(());
        }
        stop_voice(source, voices, env);
    }
    ControlFlow::Continue(())
}

/// What the release policy does each frame (part of `func_800C2000`):
/// "when ended" finishes a source that is idle or has lost its voice, "when
/// not refreshed" stops a playing source that its owner has not played
/// again since the last frame. Breaks when the source finished.
fn apply_release_policy(
    source: &mut SoundSource,
    id: SourceId,
    voices: &VoiceTable,
    env: &mut impl Environment,
) -> ControlFlow<()> {
    match source.policy {
        ReleasePolicy::WHEN_ENDED => {
            if source.state == SourceState::IDLE
                || (source.state == SourceState::PLAYING
                    && source.voice_handle == VoiceHandle::NONE)
            {
                finish_source(source, id, voices, env);
                return ControlFlow::Break(());
            }
        }
        ReleasePolicy::WHEN_NOT_REFRESHED => {
            if source.state == SourceState::PLAYING
                && !source.flags.contains(SourceFlags::REFRESHED)
            {
                stop_with_callback(source, id, voices, env);
            } else {
                source.flags.remove(SourceFlags::REFRESHED);
            }
        }
        _ => {}
    }
    ControlFlow::Continue(())
}

/// Steps a source's pitch by its mode (`func_800C2000`).
fn update_pitch(source: &mut SoundSource, dt: f32, env: &mut impl Environment) {
    use pitch_slot::*;
    let p = source.pitch_parameters;
    match source.mode {
        PitchMode::SWEEP => {
            source.pitch += p[SWEEP_SPEED] * dt;
            if p[SWEEP_SPEED] > 0.0 {
                source.pitch = min_f32(source.pitch, p[SWEEP_LIMIT]);
            } else {
                source.pitch = max_f32(source.pitch, p[SWEEP_LIMIT]);
            }
            source.flags.insert(SourceFlags::PITCH);
        }
        PitchMode::WOBBLE => {
            let step = p[WOBBLE_STEP];
            source.pitch += env.random_float(-step, step) * dt;
            source.pitch = clamp_f32(source.pitch, p[WOBBLE_LOW], p[WOBBLE_HIGH]);
            source.flags.insert(SourceFlags::PITCH);
        }
        PitchMode::CURVE => {
            source.pitch = remap_clamped(
                source.elapsed,
                p[CURVE_START_TIME],
                p[CURVE_END_TIME],
                p[CURVE_START_PITCH],
                p[CURVE_END_PITCH],
            );
            source.flags.insert(SourceFlags::PITCH);
        }
        PitchMode::RISE_HOLD_FALL => {
            let t = source.elapsed;
            let (rise, hold) = (p[RISE_TIME], p[HOLD_TIME]);
            if t < rise {
                source.pitch = remap_clamped(t, 0.0, rise, p[RISE_PITCH], p[HOLD_PITCH]);
            } else if t < rise + hold {
                source.pitch = p[HOLD_PITCH];
            } else {
                source.pitch = remap_clamped(
                    t - (rise + hold),
                    0.0,
                    p[FALL_TIME],
                    p[HOLD_PITCH],
                    p[FALL_PITCH],
                );
            }
            source.flags.insert(SourceFlags::PITCH);
        }
        _ => {}
    }
}

/// Starts the voice of a source with the voice handle (`func_800C16F8`); a
/// handle of 0 does nothing.
#[doc(alias = "func_800C16F8")]
pub fn start_voice<E: Environment, R: RomSource>(
    source: &mut SoundSource,
    voices: &mut VoiceTable,
    settings: &SourceSettings,
    ctx: &mut Context<'_, E, R>,
    handle: VoiceHandle,
) {
    if handle == VoiceHandle::NONE {
        return;
    }
    if source.voice_handle != VoiceHandle::NONE {
        voices.release(source.voice_handle);
    }
    source.voice_handle = handle;
    source.state = SourceState::PLAYING;
    source.flags.insert(SourceFlags::PITCH);
    source.flags.insert(SourceFlags::VOLUME);
    source.flags.insert(SourceFlags::REVERB);
    source.zone_group = -1;
    source.zone_volume = -1;
    if ctx.env.zone_lookup(
        &source.position,
        &mut source.zone_group,
        &mut source.zone_volume,
    ) && ctx.env.zone_group_flag(source.zone_group)
    {
        match ctx.env.zone_group_kind(source.zone_group) {
            2 => source.reverb = 25,
            3 => source.reverb = 20,
            4 => source.reverb = 15,
            5 => source.reverb = 10,
            6 => source.reverb = 5,
            _ => {}
        }
    }
    let mix = settings.reverb_mix(
        i32::from(source.reverb),
        source.sounds_behind(),
        source.flags.contains(SourceFlags::RAW_REVERB),
    );
    let owner = source.voice_handle.owner();
    sound_api::start_sound(
        ctx,
        voices,
        i32::from(source.sound).wrapping_sub(1001),
        source.pitch,
        source.volume as u16,
        source.fixed_pan,
        mix as u8,
        owner,
    );
}

/// How a source's volume depends on the listener being under water
/// ([`SoundSources::set_listener_mode`]).
/// The original passes it as an integer; a value other than these three
/// changes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListenerMode(pub i32);

impl ListenerMode {
    /// The volume does not depend on the listener.
    pub const UNAFFECTED: ListenerMode = ListenerMode(0);
    /// The volume is scaled while the listener is above the water (a sound
    /// from under the water).
    pub const MUFFLED_ABOVE_WATER: ListenerMode = ListenerMode(1);
    /// The volume is scaled while the listener is under water (a sound from
    /// the air).
    pub const MUFFLED_UNDERWATER: ListenerMode = ListenerMode(2);
}

/// Whether a source is loud enough to be worth a voice: always for
/// [`SourceFlags::ALWAYS_AUDIBLE`], else by its volume (at its distance
/// for a positional source) being at least 101 (`func_800C39D0`).
#[doc(alias = "func_800C39D0")]
pub fn is_audible(env: &mut impl Environment, source: &SoundSource) -> bool {
    if source.flags.contains(SourceFlags::ALWAYS_AUDIBLE) {
        return true;
    }
    let volume = if source.distance_falloff != 0 && source.flags.contains(SourceFlags::POSITIONAL) {
        distance_volume(env, source, i32::from(source.volume))
    } else {
        i32::from(source.volume)
    };
    volume >= 0x65
}

impl SoundSources {
    /// Starts a source's voice (`func_800C3BDC`): the voice is started
    /// unless the source is quiet and not sustained; a source with the
    /// policy "when not refreshed" that already plays only notes that it was
    /// played again.
    #[doc(alias = "func_800C3BDC")]
    pub fn play<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        id: SourceId,
    ) {
        if id.is_none() {
            return;
        }
        let index = usize::from(id.0);
        if self.sources[index].ducks_music {
            ctx.env.duck_music(4);
        }
        let sound = i32::from(self.sources[index].sound);
        if is_audible(ctx.env, &self.sources[index]) || is_sustained_sound(ctx, sound) {
            let source = &mut self.sources[index];
            if source.policy == ReleasePolicy::WHEN_NOT_REFRESHED {
                source.flags.insert(SourceFlags::REFRESHED);
                if source.state == SourceState::PLAYING {
                    return;
                }
            } else if source.state == SourceState::PLAYING {
                stop_with_callback(source, id, &self.voices, ctx.env);
            }
            let voice = self.voices.allocate();
            ctx.env.set_audio_thread_priority(0x33);
            start_voice(
                &mut self.sources[index],
                &mut self.voices,
                &self.settings,
                ctx,
                voice,
            );
            update_voice(
                &mut self.voices,
                &self.settings,
                ctx.env,
                &mut self.sources[index],
            );
            ctx.env.set_audio_thread_priority(0x14);
        }
    }

    /// The per-frame update of every source: eases the duck factor, then
    /// updates each source in use and frees the finished ones whose voice
    /// has ended (`func_800C2718`, `func_800C427C`).
    #[doc(alias = "func_800C2718")]
    #[doc(alias = "func_800C427C")]
    pub fn update<E: Environment, R: RomSource>(&mut self, ctx: &mut Context<'_, E, R>) {
        if ctx.env.dialog_active() {
            self.settings.duck_factor -= ctx.env.frame_delta();
            if self.settings.duck_factor < 0.5 {
                self.settings.duck_factor = 0.5;
            }
        } else {
            self.settings.duck_factor += ctx.env.frame_delta();
            if self.settings.duck_factor > 1.0 {
                self.settings.duck_factor = 1.0;
            }
        }
        for index in 1..SOURCE_COUNT {
            let id = SourceId(index as u8);
            if self.sources[index].in_use {
                if self.sources[index].state != SourceState::FINISHED {
                    self.update_source(ctx, id);
                }
                if self.is_finished_and_silent(id) {
                    self.release_source(id);
                }
            }
        }
    }

    /// Finishes every source and updates until none is left
    /// (`func_800C2900`).
    ///
    /// # Panics
    ///
    /// With [`SOURCE_WAIT`] after [`WAIT_ROUNDS`] rounds: the original waits
    /// for the audio thread to end the voices.
    #[doc(alias = "func_800C2900")]
    pub fn stop_all_and_wait<E: Environment, R: RomSource>(&mut self, ctx: &mut Context<'_, E, R>) {
        for index in 1..SOURCE_COUNT {
            if self.sources[index].in_use {
                self.finish(ctx.env, SourceId(index as u8));
            }
        }
        for _ in 0..WAIT_ROUNDS {
            self.update(ctx);
            let active = self.sources[1..].iter().filter(|s| s.in_use).count();
            if active == 0 {
                return;
            }
        }
        panic!("{SOURCE_WAIT}");
    }

    /// Stops all sources and the music, for a map change (`func_800C2A90`).
    #[doc(alias = "func_800C2A90")]
    pub fn shut_down<E: Environment, R: RomSource>(&mut self, ctx: &mut Context<'_, E, R>) {
        self.stop_all_and_wait(ctx);
        unload_music(ctx.env);
    }

    /// Frees the finished sources whose voice has ended after ticking the
    /// countdowns (`func_800C2AB8`).
    ///
    /// # Panics
    ///
    /// With [`SOURCE_WAIT`] if a finished source still has a voice: the
    /// original repeats the scan until the audio thread has ended it.
    #[doc(alias = "func_800C2AB8")]
    pub fn free_finished_sources(&mut self, env: &mut impl Environment) {
        self.tick_countdowns(env);
        let mut pending = 0;
        for index in 1..SOURCE_COUNT {
            let id = SourceId(index as u8);
            if self.sources[index].in_use && self.sources[index].state == SourceState::FINISHED {
                if self.is_finished_and_silent(id) {
                    self.release_source(id);
                } else {
                    pending += 1;
                }
            }
        }
        assert!(pending == 0, "{SOURCE_WAIT}");
    }

    /// Counts the countdowns of the sources down (255 means none): a source
    /// at zero is finished, one that reaches zero starts to fade out
    /// (`func_800C2B80`).
    #[doc(alias = "func_800C2B80")]
    pub fn tick_countdowns(&mut self, env: &mut impl Environment) {
        for index in 1..SOURCE_COUNT {
            let source = &mut self.sources[index];
            if !source.in_use || source.state == SourceState::FINISHED || source.countdown == 255 {
                continue;
            }
            if source.countdown == 0 {
                finish_source(source, SourceId(index as u8), &self.voices, env);
            } else {
                source.countdown -= 1;
                if source.countdown == 0 {
                    source.elapsed = 0.0;
                    source.stopping = true;
                }
            }
        }
    }

    /// The values every new source starts with, apart from the voice handle
    /// and the flags that only a new source resets.
    fn set_source_defaults(&mut self, env: &mut impl Environment, id: SourceId) {
        let context = env.map_id();
        let source = self.source_mut(id);
        source.stop_callback = None;
        source.sound = -1;
        source.applied_volume = 0;
        source.volume = DEFAULT_VOLUME;
        source.reverb = 0;
        source.fixed_pan = 0x3F;
        source.countdown = 0xFF;
        source.pitch = 1.0;
        source.context = context;
        source.distance_falloff = 1;
        source.mode = PitchMode::CONSTANT;
        source.timed = false;
        source.hold = 3.0;
        source.release_when_timed_out = true;
        source.envelope = false;
        source.stopping = false;
        source.ducks_music = false;
        source.attack = 1.0;
        source.decay = 1.0;
        source.elapsed = 0.0;
        source.state = SourceState::IDLE;
        source.policy = ReleasePolicy::MANUAL;
        source.flags.insert(
            SourceFlags::REFRESHED | SourceFlags::PITCH | SourceFlags::VOLUME | SourceFlags::REVERB,
        );
        source.inner_radius_squared = 6.25e4;
        source.outer_radius_squared = 1.44e6;
        source.pan = 64.0;
        source.far_volume = 10;
        source.smooth_pan = 0;
        source.positional = 0;
        vec3::clear(&mut source.position);
        source
            .flags
            .remove(SourceFlags::POSITIONAL | SourceFlags::WAITING_FOR_VOICE);
    }

    /// Sets a newly allocated source to its defaults (`func_800C2C4C`).
    #[doc(alias = "func_800C2C4C")]
    pub fn initialize_source(&mut self, env: &mut impl Environment, id: SourceId) {
        self.set_source_defaults(env, id);
        let source = self.source_mut(id);
        source.voice_handle = VoiceHandle::NONE;
        source.behind_listener = 0;
        source.always_behind = 0;
        source
            .flags
            .remove(SourceFlags::UNSCALED_VOLUME | SourceFlags::RAW_REVERB);
        self.set_listener_mode(id, ListenerMode::MUFFLED_UNDERWATER);
        self.set_listener_volume(id, 0.2, 0.1);
    }

    /// Allocates and initialises a source; [`SourceId::NONE`] if the pool is
    /// full (`func_800C2E04`).
    #[doc(alias = "func_800C2E04")]
    pub fn allocate_source(&mut self, env: &mut impl Environment) -> SourceId {
        let id = self.allocate_id();
        if id.is_none() {
            return SourceId::NONE;
        }
        self.initialize_source(env, id);
        id
    }

    /// Stops a source and gives it its defaults again, keeping its voice
    /// handle (`func_800C2E40`).
    #[doc(alias = "func_800C2E40")]
    pub fn reinitialize_source<E: Environment>(&mut self, env: &mut E, id: SourceId) {
        self.stop(env, id);
        self.set_source_defaults(env, id);
        self.set_listener_mode(id, ListenerMode::MUFFLED_UNDERWATER);
        self.set_listener_volume(id, 0.2, 0.1);
    }

    /// Initialises the sources for a new game: the handles and sources are
    /// reset, and the reverb settings and script defaults are set
    /// (`func_800C2A08`).
    #[doc(alias = "func_800C2A08")]
    pub fn init(&mut self) {
        self.reset();
        self.set_reverb_settings(0.0, 1.0);
        self.set_default_pitch(1.0);
        self.set_default_volume(i32::from(DEFAULT_VOLUME));
        self.set_default_sound(u32::MAX);
    }

    // ---- setters ----

    /// Sets the sound of a source (`func_800C301C`).
    #[doc(alias = "func_800C301C")]
    pub fn set_sound(&mut self, id: SourceId, sound: i32) {
        if let Some(source) = self.get_mut(id) {
            source.sound = sound as i16;
        }
    }

    /// Sets the volume; without an envelope its bounds follow it
    /// (`func_800C3058`).
    #[doc(alias = "func_800C3058")]
    pub fn set_volume(&mut self, id: SourceId, volume: u32) {
        if let Some(source) = self.get_mut(id) {
            source.volume = volume as i16;
            if !source.envelope {
                source.minimum_volume = volume as i16;
                source.maximum_volume = volume as i16;
                source.drift = 0.0;
            }
            source.flags.insert(SourceFlags::VOLUME);
        }
    }

    /// Sets the volume by the distance of `position` from the listener:
    /// full up to `near_distance`, falling to silence at `far_distance`
    /// (`func_800C30B8`).
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800C30B8")]
    pub fn set_volume_by_distance(
        &mut self,
        env: &mut impl Environment,
        id: SourceId,
        volume: i32,
        position: &Vec3,
        near_distance: f32,
        far_distance: f32,
    ) {
        let mut listener = Vec3::ZERO;
        listener_position(env, &mut listener, position);
        let distance = vec3::distance(position, &listener);
        let scale = if far_distance <= distance {
            0.0
        } else if near_distance <= distance {
            1.0 - (distance - near_distance) / (far_distance - near_distance)
        } else {
            1.0
        };
        let scaled = truncate_to_i32(volume as f32 * scale);
        self.set_volume(id, scaled as u32);
    }

    /// Switches the volume envelope on with its bounds and drift
    /// (`func_800C316C`).
    #[doc(alias = "func_800C316C")]
    pub fn enable_envelope(&mut self, id: SourceId, minimum: i32, maximum: i32, drift: f32) {
        if let Some(source) = self.get_mut(id) {
            source.envelope = true;
            source.minimum_volume = minimum as i16;
            source.maximum_volume = maximum as i16;
            source.drift = drift;
            source.volume = 0;
            source.flags.insert(SourceFlags::VOLUME);
        }
    }

    /// Sets the pitch (`func_800C31DC`).
    #[doc(alias = "func_800C31DC")]
    pub fn set_pitch(&mut self, id: SourceId, pitch: f32) {
        if let Some(source) = self.get_mut(id) {
            source.pitch = pitch;
            source.flags.insert(SourceFlags::PITCH);
        }
    }

    /// The pitch of a source; 1 for none (`func_800C395C`).
    #[doc(alias = "func_800C395C")]
    pub fn pitch(&self, id: SourceId) -> f32 {
        if id.is_none() {
            return 1.0;
        }
        self.source(id).pitch
    }

    /// Moves the pitch by a random step within `minimum` and `maximum`, or a
    /// fixed step back into the range (`func_800C3224`).
    #[doc(alias = "func_800C3224")]
    pub fn wander_pitch(
        &mut self,
        env: &mut impl Environment,
        id: SourceId,
        minimum: f32,
        maximum: f32,
        step: f32,
    ) {
        let mut pitch = self.pitch(id);
        if pitch < minimum {
            pitch += step;
        } else if maximum < pitch {
            pitch -= step;
        } else {
            pitch += env.random_float(-step, step);
            pitch = clamp_f32(pitch, minimum, maximum);
        }
        self.set_pitch(id, pitch);
    }

    /// Sets the reverb (`func_800C32C4`).
    #[doc(alias = "func_800C32C4")]
    pub fn set_reverb(&mut self, id: SourceId, reverb: i32) {
        if let Some(source) = self.get_mut(id) {
            source.reverb = reverb as u8;
            source.flags.insert(SourceFlags::REVERB);
        }
    }

    /// Sets the release policy (`func_800C330C`, which takes the bits:
    /// [`ReleasePolicy::from_bits`]).
    #[doc(alias = "func_800C330C")]
    pub fn set_policy(&mut self, id: SourceId, policy: ReleasePolicy) {
        if let Some(source) = self.get_mut(id) {
            source.policy = policy;
        }
    }

    /// Sets a fixed pan (`func_800C334C`).
    #[doc(alias = "func_800C334C")]
    pub fn set_fixed_pan(&mut self, id: SourceId, pan: i32) {
        if let Some(source) = self.get_mut(id) {
            source.fixed_pan = pan as u8;
            source.flags.insert(SourceFlags::PAN);
        }
    }

    /// Registers the function called when the voice stops, and its argument
    /// (`func_800C3394`).
    #[doc(alias = "func_800C3394")]
    pub fn set_stop_callback(
        &mut self,
        id: SourceId,
        callback: Option<StopCallback>,
        argument: i32,
    ) {
        if let Some(source) = self.get_mut(id) {
            source.stop_callback = callback;
            source.callback_argument = argument;
        }
    }

    /// Sets whether the source is positional (`func_800C33DC`: the flag byte
    /// only; [`SoundSources::set_positional`] also marks the change).
    #[doc(alias = "func_800C33DC")]
    pub fn set_positional_flag(&mut self, id: SourceId, positional: i32) {
        if let Some(source) = self.get_mut(id) {
            source.positional = positional as u8;
        }
    }

    /// Sets how the volume depends on the listener being under water: one
    /// of the [`ListenerMode`] values (`func_800C3418`); another value does
    /// nothing.
    #[doc(alias = "func_800C3418")]
    pub fn set_listener_mode(&mut self, id: SourceId, mode: ListenerMode) {
        if let Some(source) = self.get_mut(id) {
            match mode {
                ListenerMode::UNAFFECTED => {
                    source.flags.remove(SourceFlags::LISTENER_VOLUME);
                    source.flags.remove(SourceFlags::LISTENER_UNDERWATER);
                }
                ListenerMode::MUFFLED_ABOVE_WATER => {
                    source.flags.insert(SourceFlags::LISTENER_VOLUME);
                    source.flags.remove(SourceFlags::LISTENER_UNDERWATER);
                }
                ListenerMode::MUFFLED_UNDERWATER => {
                    source.flags.insert(SourceFlags::LISTENER_VOLUME);
                    source.flags.insert(SourceFlags::LISTENER_UNDERWATER);
                }
                _ => {}
            }
        }
    }

    /// Whether the volume follows the duck factor: with a flag it does, else
    /// it is applied as it is (`func_800C34CC`).
    #[doc(alias = "func_800C34CC")]
    pub fn set_volume_ducked(&mut self, id: SourceId, ducked: i32) {
        if let Some(source) = self.get_mut(id) {
            if ducked != 0 {
                source.flags.remove(SourceFlags::UNSCALED_VOLUME);
            } else {
                source.flags.insert(SourceFlags::UNSCALED_VOLUME);
            }
        }
    }

    /// Whether the reverb is the effect mix itself (`func_800C3528`).
    #[doc(alias = "func_800C3528")]
    pub fn set_reverb_raw(&mut self, id: SourceId, raw: i32) {
        if let Some(source) = self.get_mut(id) {
            if raw != 0 {
                source.flags.insert(SourceFlags::RAW_REVERB);
            } else {
                source.flags.remove(SourceFlags::RAW_REVERB);
            }
        }
    }

    /// Sets the distances of full volume and silence and makes the source
    /// positional (`func_800C3584`).
    #[doc(alias = "func_800C3584")]
    pub fn set_audible_range(&mut self, id: SourceId, near_distance: f32, far_distance: f32) {
        if let Some(source) = self.get_mut(id) {
            source.inner_radius_squared = near_distance * near_distance;
            source.outer_radius_squared = far_distance * far_distance;
            self.set_positional(id, 1);
        }
    }

    /// Sets the position, makes the source positional and records the map
    /// it is on (`func_800C35E8`).
    #[doc(alias = "func_800C35E8")]
    pub fn set_position(&mut self, env: &mut impl Environment, id: SourceId, position: &Vec3) {
        if let Some(source) = self.get_mut(id) {
            vec3::copy(&mut source.position, position);
            self.set_positional(id, 1);
            self.source_mut(id).context = env.map_id();
        }
    }

    /// Records the map the source is on (`func_800C3648`).
    #[doc(alias = "func_800C3648")]
    pub fn set_context_to_current_map(&mut self, env: &mut impl Environment, id: SourceId) {
        if let Some(source) = self.get_mut(id) {
            source.context = env.map_id();
        }
    }

    /// Makes the source positional or not (`func_800C368C`).
    #[doc(alias = "func_800C368C")]
    pub fn set_positional(&mut self, id: SourceId, positional: i32) {
        if let Some(source) = self.get_mut(id) {
            if positional != 0 {
                source.flags.insert(SourceFlags::POSITIONAL);
            } else {
                source.flags.remove(SourceFlags::POSITIONAL);
            }
            self.set_positional_flag(id, positional);
        }
    }

    /// Sets the countdown in updates ([`NO_COUNTDOWN`] for none)
    /// (`func_800C36F4`).
    #[doc(alias = "func_800C36F4")]
    pub fn set_countdown(&mut self, id: SourceId, updates: i32) {
        if let Some(source) = self.get_mut(id) {
            source.countdown = updates as u8;
        }
    }

    /// Starts a pitch sweep: the pitch moves with `speed` per second until
    /// it reaches `limit` (`func_800C3730`).
    #[doc(alias = "func_800C3730")]
    pub fn set_pitch_sweep(&mut self, id: SourceId, pitch: f32, limit: f32, speed: f32) {
        if let Some(source) = self.get_mut(id) {
            source.mode = PitchMode::SWEEP;
            source.pitch_parameters[pitch_slot::SWEEP_SPEED] = speed;
            source.pitch_parameters[pitch_slot::SWEEP_LIMIT] = limit;
            self.set_pitch(id, pitch);
        }
    }

    /// Sets the volume factors for a listener above and under water
    /// (`func_800C3798`).
    #[doc(alias = "func_800C3798")]
    pub fn set_listener_volume(&mut self, id: SourceId, above: f32, underwater: f32) {
        if let Some(source) = self.get_mut(id) {
            source.listener_volume = [above, underwater];
        }
    }

    /// Starts a pitch wobble between two pitches with a step per second
    /// (`func_800C37E0`).
    #[doc(alias = "func_800C37E0")]
    pub fn set_pitch_wobble(&mut self, id: SourceId, low: f32, high: f32, step: f32) {
        if let Some(source) = self.get_mut(id) {
            source.mode = PitchMode::WOBBLE;
            source.pitch_parameters[pitch_slot::WOBBLE_STEP] = step;
            source.pitch_parameters[pitch_slot::WOBBLE_LOW] = low;
            source.pitch_parameters[pitch_slot::WOBBLE_HIGH] = high;
            self.set_pitch(id, (low + high) * 0.5);
        }
    }

    /// Starts a pitch curve (`func_800C3868`).
    #[doc(alias = "func_800C3868")]
    pub fn set_pitch_curve(
        &mut self,
        id: SourceId,
        start_time: f32,
        end_time: f32,
        pitch: f32,
        end_pitch: f32,
    ) {
        if let Some(source) = self.get_mut(id) {
            source.mode = PitchMode::CURVE;
            source.pitch_parameters[pitch_slot::CURVE_START_TIME] = start_time;
            source.pitch_parameters[pitch_slot::CURVE_END_TIME] = end_time;
            source.pitch_parameters[pitch_slot::CURVE_START_PITCH] = pitch;
            source.pitch_parameters[pitch_slot::CURVE_END_PITCH] = end_pitch;
            self.set_pitch(id, pitch);
        }
    }

    /// The sound of a source; 0 for none (`func_800C38E4`).
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800C38E4")]
    pub fn sound(&self, id: SourceId) -> i16 {
        if id.is_none() {
            return 0;
        }
        self.source(id).sound
    }

    /// The volume of a source; 0 for none (`func_800C3920`).
    #[doc(alias = "func_800C3920")]
    pub fn volume(&self, id: SourceId) -> i16 {
        if id.is_none() {
            return 0;
        }
        self.source(id).volume
    }

    /// The release policy of a source (`func_800C39A0`; source 0 for none).
    #[doc(alias = "func_800C39A0")]
    pub fn release_policy(&self, id: SourceId) -> ReleasePolicy {
        self.source(id).policy
    }

    /// Starts a timed volume envelope: attack, hold and decay in seconds
    /// (`func_800C3A40`). The volume becomes the envelope's bounds the first
    /// time.
    #[doc(alias = "func_800C3A40")]
    pub fn start_envelope(&mut self, id: SourceId, attack: f32, hold: f32, decay: f32) {
        if id.is_none() {
            return;
        }
        let source = self.source_mut(id);
        source.timed = true;
        source.release_when_timed_out = true;
        source.attack = attack;
        source.decay = decay;
        source.hold = hold;
        source.elapsed = 0.0;
        if !source.envelope {
            source.envelope = true;
            source.minimum_volume = source.volume;
            source.maximum_volume = source.volume;
            source.volume = 0;
            source.drift = 0.0;
        }
    }

    /// Scales the volume of a source, or the bounds of its envelope
    /// (`func_800C3AE0`).
    #[doc(alias = "func_800C3AE0")]
    pub fn scale_volume(&mut self, id: SourceId, scale: f32) {
        if id.is_none() {
            return;
        }
        let scaled = |volume: i16| {
            let volume = truncate_to_i32(f32::from(volume) * scale);
            volume as i16
        };
        let source = self.source_mut(id);
        if source.envelope {
            source.minimum_volume = scaled(source.minimum_volume);
            source.maximum_volume = scaled(source.maximum_volume);
        } else {
            source.volume = scaled(source.volume);
        }
    }

    /// Sets whether the source is freed when its timed envelope ends
    /// (`func_800C3B8C`; only the lowest bit of `flag` counts).
    #[doc(alias = "func_800C3B8C")]
    pub fn set_release_when_timed_out(&mut self, id: SourceId, flag: i32) {
        if let Some(source) = self.get_mut(id) {
            source.release_when_timed_out = flag & 1 != 0;
        }
    }

    /// Whether the source's voice is playing (`func_800C3D78`).
    #[doc(alias = "func_800C3D78")]
    pub fn is_playing(&self, id: SourceId) -> bool {
        if id.is_none() {
            return false;
        }
        let source = self.source(id);
        source.state == SourceState::PLAYING
            && source.voice_handle != VoiceHandle::NONE
            && self.voices.sound(source.voice_handle).is_some()
    }

    /// Whether a source in use is playing sound `sound` (`func_800C3E00`).
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800C3E00")]
    pub fn is_sound_playing(&self, sound: i32) -> bool {
        (1..SOURCE_COUNT).any(|index| {
            self.sources[index].in_use
                && self.is_playing(SourceId(index as u8))
                && sound == i32::from(self.sources[index].sound)
        })
    }

    /// Sets whether the volume falls off with the distance; no check of the
    /// handle (`func_800C431C`).
    #[doc(alias = "func_800C431C")]
    pub fn set_distance_falloff(&mut self, id: SourceId, falloff: i32) {
        self.source_mut(id).distance_falloff = falloff as u8;
    }

    /// Allocates a source, sets its sound and release policy, and returns
    /// its handle (`func_800C429C`).
    #[doc(alias = "func_800C429C")]
    pub fn allocate_with_sound(
        &mut self,
        env: &mut impl Environment,
        sound: i32,
        policy: ReleasePolicy,
    ) -> SourceId {
        let id = self.allocate_source(env);
        self.set_sound(id, sound);
        self.set_policy(id, policy);
        id
    }

    // ---- play helpers ----

    /// Plays a sound with the given pitch, volume and reverb on a new
    /// source with the listener mode `listener_mode` (`func_800C2840`).
    #[doc(alias = "func_800C2840")]
    pub fn play_sound<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        sound: i32,
        pitch: f32,
        volume: i32,
        reverb: i32,
        listener_mode: ListenerMode,
    ) {
        let id = self.allocate_source(ctx.env);
        if !id.is_none() {
            self.set_sound(id, sound);
            self.set_volume(id, volume as u32);
            self.set_pitch(id, pitch);
            self.set_reverb(id, reverb);
            self.set_policy(id, ReleasePolicy::WHEN_ENDED);
            self.set_listener_mode(id, listener_mode);
            self.set_countdown(id, 0);
            self.play(ctx, id);
        }
    }

    /// Plays a sound at the default pitch and volume, quieter underwater
    /// (`func_800C3E88`).
    #[doc(alias = "func_800C3E88")]
    pub fn play_default<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        sound: i32,
    ) {
        self.play_sound(
            ctx,
            sound,
            1.0,
            i32::from(DEFAULT_VOLUME),
            0,
            ListenerMode::MUFFLED_UNDERWATER,
        );
    }

    /// Plays a sound at the default pitch and volume, whatever the
    /// listener (`func_800C3EB8`).
    #[doc(alias = "func_800C3EB8")]
    pub fn play_default_unaffected<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        sound: i32,
    ) {
        self.play_sound(
            ctx,
            sound,
            1.0,
            i32::from(DEFAULT_VOLUME),
            0,
            ListenerMode::UNAFFECTED,
        );
    }

    /// Plays a sound at a volume (`func_800C3EE4`).
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800C3EE4")]
    pub fn play_with_volume<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        sound: i32,
        volume: i32,
    ) {
        self.play_sound(ctx, sound, 1.0, volume, 0, ListenerMode::MUFFLED_UNDERWATER);
    }

    /// Plays a sound at a pitch (`func_800C3F14`).
    #[doc(alias = "func_800C3F14")]
    pub fn play_with_pitch<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        sound: i32,
        pitch: f32,
    ) {
        self.play_sound(
            ctx,
            sound,
            pitch,
            i32::from(DEFAULT_VOLUME),
            0,
            ListenerMode::MUFFLED_UNDERWATER,
        );
    }

    /// Plays the sound of a packed word: the sound in bits 0 to 10, the
    /// volume in bits 11 to 20 (as bits 5 to 14 of the volume), the pitch in
    /// 1/1024 in bits 21 to 31 (`func_800C3F48`).
    #[doc(alias = "func_800C3F48")]
    pub fn play_packed<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        packed: u32,
    ) {
        let (sound, volume, pitch) = unpack_sound(packed);
        self.play_sound(
            ctx,
            sound as i32,
            pitch,
            volume as i32,
            0,
            ListenerMode::MUFFLED_UNDERWATER,
        );
    }

    /// Plays a sound at a pitch and volume (`func_800C3FC0`).
    #[doc(alias = "func_800C3FC0")]
    pub fn play_with_pitch_and_volume<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        sound: i32,
        pitch: f32,
        volume: i32,
    ) {
        self.play_sound(
            ctx,
            sound,
            pitch,
            volume,
            0,
            ListenerMode::MUFFLED_UNDERWATER,
        );
    }

    /// Plays a sound at a pitch and volume, whatever the listener
    /// (`func_800C3FF0`).
    #[doc(alias = "func_800C3FF0")]
    pub fn play_with_pitch_and_volume_unaffected<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        sound: i32,
        pitch: f32,
        volume: i32,
    ) {
        self.play_sound(ctx, sound, pitch, volume, 0, ListenerMode::UNAFFECTED);
    }

    /// Plays a positional sound unless the listener is `far_distance` or
    /// more away (`func_800C401C`). `func_800C4104`, `func_800C4208` and
    /// `func_800C4244` are this with the listener mode 2, 1 and 0.
    #[doc(alias = "func_800C401C")]
    #[doc(alias = "func_800C4104")]
    #[doc(alias = "func_800C4208")]
    #[doc(alias = "func_800C4244")]
    #[allow(clippy::too_many_arguments)]
    pub fn play_positional<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        sound: i32,
        pitch: f32,
        volume: i32,
        position: &Vec3,
        near_distance: f32,
        far_distance: f32,
        listener_mode: ListenerMode,
    ) {
        let mut listener = Vec3::ZERO;
        listener_position(ctx.env, &mut listener, position);
        // The original's `!(max <= distance)`, which differs from `max > distance`
        // for a NaN.
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        let in_range = !(far_distance <= vec3::distance(&listener, position));
        if in_range {
            let id = self.allocate_source(ctx.env);
            if !id.is_none() {
                self.set_listener_mode(id, listener_mode);
                self.set_sound(id, sound);
                self.set_volume(id, volume as u32);
                self.set_pitch(id, pitch);
                self.set_audible_range(id, near_distance, far_distance);
                self.set_position(ctx.env, id, position);
                self.set_policy(id, ReleasePolicy::WHEN_ENDED);
                self.set_positional_flag(id, 1);
                self.set_countdown(id, 0);
                self.play(ctx, id);
            }
        }
    }

    /// Plays a positional sound whose sound, volume and pitch are packed as
    /// in [`SoundSources::play_packed`] and whose distances are the two
    /// halves of a word: the near distance in the low 16 bits, the far one
    /// in the high 16 (`func_800C4140`).
    #[doc(alias = "func_800C4140")]
    pub fn play_packed_positional<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        packed_sound: i32,
        position: &Vec3,
        packed_distances: i32,
    ) {
        let (sound, volume, pitch) = unpack_sound(packed_sound as u32);
        let distances = packed_distances as u32;
        self.play_positional(
            ctx,
            sound as i32,
            pitch,
            volume as i32,
            position,
            (distances & 0xFFFF) as f32,
            ((distances >> 16) & 0xFFFF) as f32,
            ListenerMode::MUFFLED_UNDERWATER,
        );
    }
}

/// The sound, the volume and the pitch of a packed sound word.
fn unpack_sound(packed: u32) -> (u32, u32, f32) {
    let sound = packed & 0x7FF;
    let volume = (packed >> 6) & 0x7FE0;
    let pitch = ((packed >> 21) & 0x7FF) as f32 / 1024.0;
    (sound, volume, pitch)
}

/// Unloads the music assets that are not in use after the music has stopped
/// (`func_800C2A68`).
#[doc(alias = "func_800C2A68")]
pub fn unload_music(env: &mut impl MusicRequests) {
    env.stop_all_music();
    env.unload_unused_music();
}

/// Does nothing (`func_800C2A5C`; the original is empty).
#[doc(alias = "func_800C2A5C")]
pub fn unused_source_hook(_: i32, _: i32) {}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// An environment for the unit tests: the camera at the origin, no other
    /// player, a map 1, and a log of the calls the sources make.
    #[derive(Default)]
    pub(crate) struct Mock {
        pub(crate) log: Vec<String>,
        pub(crate) delta: f32,
        pub(crate) dialog: bool,
        pub(crate) next_sound: Option<SoundId>,
    }

    impl SoundPlayback for Mock {
        fn create_sound_player(&mut self, _config: &PlayerConfig) {
            self.log.push("create".into());
        }

        fn play_sound<R: RomSource>(
            &mut self,
            _banks: &mut SoundBanks,
            _rom: &R,
            _frames: &FrameCounter,
            voices: &mut VoiceTable,
            id: i16,
            _params: PlayParams,
            owner: HandleId,
        ) {
            self.log.push(format!("play {id}"));
            voices.set(owner, self.next_sound);
        }

        fn sound_phase(&mut self, _sound: SoundId) -> u8 {
            1
        }

        fn stop_sound(&mut self, sound: SoundId) {
            self.log.push(format!("stop {}", sound.0));
        }

        fn post_sound_event(&mut self, sound: Option<SoundId>, kind: SoundEventKind, data: u32) {
            self.log.push(format!(
                "post {:?} {:#x} {data}",
                sound.map(|s| s.0),
                kind.0
            ));
        }
    }

    impl MusicRequests for Mock {
        fn duck_music(&mut self, request: i32) {
            self.log.push(format!("duck {request}"));
        }

        fn restore_music(&mut self, request: i32) {
            self.log.push(format!("restore {request}"));
        }

        fn stop_all_music(&mut self) {
            self.log.push("stop music".into());
        }

        fn unload_unused_music(&mut self) {
            self.log.push("unload music".into());
        }
    }

    impl Environment for Mock {
        fn frame_delta(&mut self) -> f32 {
            self.delta
        }

        fn random_float(&mut self, low: f32, _high: f32) -> f32 {
            low
        }

        fn random_int(&mut self, low: i32, _high: i32) -> i32 {
            low
        }

        fn camera_position(&mut self, out: &mut Vec3) {
            *out = Vec3::ZERO;
        }

        fn camera_rotation(&mut self, out: &mut Vec3) {
            *out = Vec3::ZERO;
        }

        fn player_count(&mut self) -> i32 {
            0
        }

        fn section_flag(&mut self, _flag: i32) -> bool {
            false
        }

        fn nearest_player(&mut self, _out: &mut Vec3, _point: &Vec3) -> i32 {
            0
        }

        fn player_camera(&mut self, _player: i32) -> i32 {
            0
        }

        fn camera_mode(&mut self, _camera: i32) -> i32 {
            0
        }

        fn camera_view_position(&mut self, _camera: i32, _out: &mut Vec3) {}

        fn camera_submerged(&mut self, _camera: i32) -> bool {
            false
        }

        fn player_swim_state(&mut self, _player: i32) -> i32 {
            0
        }

        fn current_camera_submerged(&mut self) -> bool {
            false
        }

        fn map_id(&mut self) -> i16 {
            1
        }

        fn scene_mode(&mut self) -> i16 {
            0
        }

        fn dialog_active(&mut self) -> bool {
            self.dialog
        }

        fn zone_lookup(&mut self, _position: &Vec3, _group: &mut i32, _volume: &mut i32) -> bool {
            false
        }

        fn zone_group_flag(&mut self, _group: i32) -> bool {
            false
        }

        fn zone_group_kind(&mut self, _group: i32) -> i32 {
            0
        }

        fn set_audio_thread_priority(&mut self, priority: i32) {
            self.log.push(format!("priority {priority}"));
        }

        fn call_stop_callback(&mut self, _callback: StopCallback, source: SourceId, argument: i32) {
            self.log.push(format!("callback {} {argument}", source.0));
        }
    }

    pub(crate) fn sources() -> SoundSources {
        SoundSources::new(&InitialSettings {
            reverb_offset: 0.0,
            reverb_scale: 1.0,
            duck_factor: 1.0,
        })
    }

    #[test]
    fn sources_are_handed_out_from_one_in_order_and_freed() {
        let mut env = Mock::default();
        let mut pool = sources();
        assert_eq!(pool.allocate_source(&mut env), SourceId(1));
        assert_eq!(pool.allocate_source(&mut env), SourceId(2));
        pool.release_source(SourceId(1));
        assert_eq!(pool.allocate_source(&mut env), SourceId(1));
        for _ in 3..SOURCE_COUNT {
            assert!(!pool.allocate_source(&mut env).is_none());
        }
        assert_eq!(pool.allocate_source(&mut env), SourceId::NONE);
    }

    #[test]
    fn a_new_source_has_the_original_defaults() {
        let mut env = Mock::default();
        let mut pool = sources();
        let id = pool.allocate_source(&mut env);
        let source = pool.source(id);
        assert_eq!(source.sound, -1);
        assert_eq!(source.volume, DEFAULT_VOLUME);
        assert_eq!(source.pitch, 1.0);
        assert_eq!(source.countdown, 255);
        assert_eq!(source.inner_radius_squared, 62_500.0);
        assert_eq!(source.outer_radius_squared, 1_440_000.0);
        assert_eq!(source.context, 1);
        assert_eq!(source.listener_volume, [0.2, 0.1]);
        assert!(source.release_when_timed_out);
        assert_eq!(
            source.flags,
            SourceFlags::REFRESHED
                | SourceFlags::PITCH
                | SourceFlags::VOLUME
                | SourceFlags::REVERB
                | SourceFlags::LISTENER_VOLUME
                | SourceFlags::LISTENER_UNDERWATER
        );
    }

    #[test]
    fn a_voice_handle_is_the_first_free_entry() {
        let mut table = VoiceTable::default();
        assert_eq!(table.allocate(), VoiceHandle(1));
        assert_eq!(table.allocate(), VoiceHandle(2));
        table.release(VoiceHandle(1));
        assert_eq!(table.allocate(), VoiceHandle(1));
        for _ in 3..=VOICE_HANDLE_COUNT {
            table.allocate();
        }
        assert_eq!(table.allocate(), VoiceHandle::NONE);
    }

    #[test]
    #[should_panic(expected = "waits for the audio thread")]
    fn a_released_handle_with_a_live_sound_makes_the_original_wait() {
        let mut table = VoiceTable::default();
        for entry in &mut table.entries {
            entry.sound = Some(SoundId(1));
        }
        table.allocate();
    }

    #[test]
    fn the_reverb_is_moved_scaled_and_clamped() {
        let mut settings = sources().settings;
        settings.reverb_offset = 0.5;
        settings.reverb_scale = 2.0;
        // (10 + 63.5) * 2 = 147, clamped to 127.
        assert_eq!(settings.reverb_mix(10, false, false), 127);
        settings.reverb_offset = 0.0;
        settings.reverb_scale = 1.0;
        assert_eq!(settings.reverb_mix(10, false, false), 10);
        // A positional source behind the listener adds the sound's own bit 7.
        assert_eq!(settings.reverb_mix(10, true, false), 138);
        // The raw reverb is passed on, with 128 added the same way.
        assert_eq!(settings.reverb_mix(300, true, true), 428);
        assert_eq!(settings.reverb_mix(300, false, true), 300);
    }

    #[test]
    fn a_packed_sound_unpacks_to_its_three_fields() {
        let packed = 0x400 << 21 | 0x1F << 11 | 1001;
        let (sound, volume, pitch) = unpack_sound(packed);
        assert_eq!(sound, 1001);
        assert_eq!(pitch, 1.0);
        assert_eq!(volume, (0x1F << 11 >> 6) & 0x7FE0);
    }

    #[test]
    fn the_volume_bounds_follow_the_volume_unless_there_is_an_envelope() {
        let mut env = Mock::default();
        let mut pool = sources();
        let id = pool.allocate_source(&mut env);
        pool.set_volume(id, 1234);
        assert_eq!(pool.source(id).minimum_volume, 1234);
        assert_eq!(pool.source(id).maximum_volume, 1234);
        pool.enable_envelope(id, 10, 20, 0.5);
        pool.set_volume(id, 99);
        assert_eq!(pool.source(id).volume, 99);
        assert_eq!(pool.source(id).minimum_volume, 10);
    }

    #[test]
    fn a_countdown_of_one_starts_the_fade_and_zero_finishes_the_source() {
        let mut env = Mock::default();
        let mut pool = sources();
        let a = pool.allocate_source(&mut env);
        let b = pool.allocate_source(&mut env);
        pool.set_countdown(a, 1);
        pool.set_countdown(b, 0);
        pool.sources[usize::from(a.0)].elapsed = 3.0;
        pool.tick_countdowns(&mut env);
        assert!(pool.source(a).stopping);
        assert_eq!(pool.source(a).elapsed, 0.0);
        assert_eq!(pool.source(b).state, SourceState::FINISHED);
    }

    #[test]
    fn a_finished_source_is_freed_once_its_voice_is_gone() {
        let mut env = Mock::default();
        let mut pool = sources();
        let id = pool.allocate_source(&mut env);
        pool.finish(&mut env, id);
        assert!(pool.is_finished_and_silent(id));
        pool.release_source(id);
        assert!(!pool.source(id).in_use);
    }

    #[test]
    fn the_pending_changes_are_masked_to_sixteen_bits() {
        let mut source = SoundSource::default();
        source.set_flags(0x1_0004);
        assert_eq!(source.flags.0, 4);
        assert_eq!(source.flags_among(0xFFFF_0004), 4);
        source.clear_flags(0xFFFF_FFFF);
        assert_eq!(source.flags.0, 0);
        assert!(source.no_flags_among(-1));
    }

    #[test]
    fn the_release_policy_and_state_keep_their_low_bits() {
        let mut source = SoundSource::default();
        source.set_release_policy(9);
        source.set_state(0xFFFF_FFFF);
        assert_eq!(source.policy, ReleasePolicy(1));
        assert_eq!(source.state, SourceState(7));
    }

    #[test]
    fn a_sound_that_is_not_loud_enough_is_not_audible() {
        let mut env = Mock::default();
        let mut pool = sources();
        let id = pool.allocate_source(&mut env);
        let source = pool.source_mut(id);
        source.volume = 100;
        source.distance_falloff = 0;
        assert!(!is_audible(&mut env, pool.source(id)));
        pool.source_mut(id).volume = 101;
        assert!(is_audible(&mut env, pool.source(id)));
        pool.source_mut(id).volume = 0;
        pool.source_mut(id)
            .flags
            .insert(SourceFlags::ALWAYS_AUDIBLE);
        assert!(is_audible(&mut env, pool.source(id)));
    }

    #[test]
    fn the_duck_factor_eases_down_during_a_dialog_and_back_up() {
        let mut env = Mock {
            delta: 0.25,
            dialog: true,
            ..Mock::default()
        };
        let mut pool = sources();
        let mut banks =
            SoundBanks::new(bt_assets::sound::PoolLimits::from_words([0, 32], [32, 79]).unwrap());
        struct NoRom;
        impl RomSource for NoRom {
            fn read(&self, _offset: u32, _dst: &mut [u8]) {
                unreachable!("no wave is looked up")
            }
        }
        let frames = FrameCounter::new();
        let mut ctx = Context {
            env: &mut env,
            banks: &mut banks,
            rom: &NoRom,
            frames: &frames,
        };
        pool.update(&mut ctx);
        pool.update(&mut ctx);
        pool.update(&mut ctx);
        assert_eq!(pool.settings.duck_factor, 0.5);
        ctx.env.dialog = false;
        pool.update(&mut ctx);
        assert_eq!(pool.settings.duck_factor, 0.75);
    }

    #[test]
    fn the_stop_of_a_source_that_ducks_the_music_restores_it() {
        let mut env = Mock::default();
        let mut pool = sources();
        let id = pool.allocate_source(&mut env);
        {
            let source = pool.source_mut(id);
            source.state = SourceState::PLAYING;
            source.ducks_music = true;
            source.stop_callback = Some(StopCallback(core::num::NonZeroU32::new(1).unwrap()));
            source.callback_argument = 7;
        }
        pool.stop(&mut env, id);
        assert_eq!(pool.source(id).state, SourceState::STOPPING);
        assert_eq!(env.log, ["restore 4", "callback 1 7"]);
    }

    #[test]
    fn finished_sources_without_a_voice_are_freed_and_one_with_a_voice_waits() {
        let mut env = Mock::default();
        let mut pool = sources();
        let a = pool.allocate_source(&mut env);
        let b = pool.allocate_source(&mut env);
        pool.finish(&mut env, a);
        pool.finish(&mut env, b);
        pool.free_finished_sources(&mut env);
        assert!(!pool.source(a).in_use && !pool.source(b).in_use);
        let c = pool.allocate_source(&mut env);
        pool.finish(&mut env, c);
        pool.source_mut(c).voice_handle = VoiceHandle(1);
        pool.voices.entries[0].sound = Some(SoundId(1));
        let waited = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
            pool.free_finished_sources(&mut env);
        }));
        assert!(waited.is_err());
    }
}
