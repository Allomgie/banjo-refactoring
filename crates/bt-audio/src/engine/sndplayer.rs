//! The sound player: sound effects by id, chained sounds, the volume
//! envelope of each sound and the volume groups.
//!
//! # What is ported
//!
//! `core1/1E36640.c` (decomp `dd255b2`), Rare's version of libultra's sound
//! player, 20 of its 22 functions. The other two (`func_80020D80` and
//! `func_80020DEC`, which create and delete the synthesizer) belong to
//! `bt_platform::audio_backend`.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8001EB10` | [`SoundPlayer::new`] |
//! | `func_8001ED68` | [`SoundPlayer::run`] |
//! | `func_8001EE34` | [`SoundPlayer::handle_event`] |
//! | `func_800200B8` | [`SoundPlayer::free_sound`] |
//! | `func_80020128` | [`SoundPlayer::post_pitch_slide`] |
//! | `func_800201A4` | [`SoundPlayer::remove_events`] |
//! | `func_80020298` | [`SoundPlayer::count_lists`] |
//! | `func_8002039C` | [`SoundPlayer::allocate_state`] |
//! | `func_800205D0` | [`SoundPlayer::release_state`] |
//! | `func_80020738` | [`SoundPlayer::set_priority`] |
//! | `func_80020760` | [`SoundPlayer::phase`] |
//! | `func_80020790` | [`SoundPlayer::play`] |
//! | `func_80020A60` | [`SoundPlayer::stop`] |
//! | `func_80020AD0`, `func_80020B90`, `func_80020BB8`, `func_80020BE0` | [`SoundPlayer::stop_matching`] |
//! | `func_80020C08` | [`SoundPlayer::post_event`] |
//! | `func_80020C74` | [`SoundPlayer::group_volume`] |
//! | `func_80020CA0` | [`SoundPlayer::set_group_volume`] |
//!
//! # What the player does
//!
//! A sound effect is a wave record of instrument 0 of the sound table
//! (`bt_assets::sound`), read here as a [`SoundDefinition`]: a three-step
//! volume envelope (attack, decay, release), a key and detune, pan, volume,
//! a volume group, and a link to a next sound. [`SoundPlayer::play`] takes a
//! sound state from the pool for the sound and for every sound linked behind
//! it, and posts a [`SoundEventKind::PLAY`] event for each. The player's handler
//! ([`SoundPlayer::run`], called by the owner of the players once per audio
//! update) takes the events that are due from the queue and carries them
//! out: it allocates and starts a voice, steps the envelope with further
//! events, and frees the state when the sound has ended. The game changes a
//! playing sound by posting events ([`SoundPlayer::post_event`],
//! [`SoundPlayer::stop`]); the handle it holds is the last state of the
//! chain, and an event for it also reaches the states before it.
//!
//! # State: which global became which field
//!
//! | Original | Field of [`SoundPlayer`] |
//! |---|---|
//! | `D_800411DC` (a pointer to the player, `D_8007E9C0`) | the value itself |
//! | player +0x00, +0x04, +0x08 (the synthesizer's client node: next, the player, its handler) | [`SoundPlayer::client`] |
//! | player +0x14 (the event queue) | [`SoundPlayer::queue`] |
//! | player +0x28 (the event being handled) | [`SoundPlayer::current_event`] |
//! | player +0x3C (the state allocated last) | [`SoundPlayer::last_allocated`] |
//! | player +0x40 (the pool of sound states) | [`SoundPlayer::states`], [`SoundPlayer::links`] |
//! | player +0x44 | [`SoundPlayer::max_voices`] |
//! | player +0x48 | [`SoundPlayer::update_interval`] |
//! | player +0x4C | [`SoundPlayer::next_delta`] |
//! | player +0x50 | [`SoundPlayer::time`] |
//! | `D_800411D0`, `D_800411D4` | [`SoundPlayer::playing_head`], [`SoundPlayer::playing_tail`] |
//! | `D_800411D8` | [`SoundPlayer::free_head`] |
//! | `D_800411E0` | [`SoundPlayer::active_voices`] |
//! | `D_8007EA24` (a pointer to the table) | [`SoundPlayer::group_volumes`] |
//! | `D_800411F4` (the synthesizer) | the `Synthesizer` the caller passes |
//!
//! # Equivalence decisions
//!
//! - **Indices for pointers.** A sound state is a [`SoundId`], its
//!   definition a `WaveSlot` of the wave cache, its voice a `VoiceId`
//!   (module doc of [`super`]). The three lists of sound states keep the
//!   original's links as indices (`bt_core::collections`), with the same
//!   order: a new sound goes to the front of the playing list, a freed one
//!   to the front of the free list.
//! - **The caller's variable is a handle.** `func_80020790` takes the address
//!   of a variable of the caller, stores the sound there, and the player
//!   clears the variable when the sound is freed (if it still holds that
//!   sound) and rewrites it when a looping chain restarts. The port names
//!   such a variable by a [`HandleId`] and reads and writes it through
//!   [`SoundHandles`], which the owner of the variables implements.
//! - **Events are typed.** An event is 16 bytes in the original: a type code,
//!   a sound, one word of data. [`SoundEvent`] has the three fields. The type
//!   codes are single bits that the code also tests with masks, and the game
//!   may post any code, so [`SoundEventKind`] is a `u16` with named constants and
//!   not an enum. The data word of an event that carries none is zero here;
//!   the original copies whatever the stack held (assumption A: the handler
//!   reads the word only for the kinds that carry data). The same holds for
//!   the six padding bytes.
//! - **No interrupt masking**, as in the event queue.
//! - **The null checks of the entry points are the caller's `Option`.**
//!   `func_80020738`, `func_80020760`, `func_80020A60` and `func_80020C08`
//!   do nothing (or return 0) for a null sound. A [`SoundId`] always names a
//!   state.
//! - **The heap disappears.** `func_8001EB10` takes its three blocks from
//!   the audio heap (`func_80020EE4`); [`SoundPlayer::new`] makes three
//!   `Vec`s (D-20). The audio heap is cleared at boot, and the port's fresh
//!   states are the same zeros (the end of the free list is the zero link of
//!   state 0). `new` builds the whole player; the original leaves the
//!   playing list, the voice count and the time as they are, which is their
//!   initial zero, because it runs once.
//! - **The handler works on the current event.** `func_8001EE34` takes a
//!   pointer to an event; its only caller passes the player's current one,
//!   and the handler writes into it (a decay end becomes
//!   [`SoundEventKind::STOP_SUSTAINED`] for the rest of the chain).
//! - **The dead list count is not called.** With a sound without a
//!   definition the handler calls `func_80020298` and ignores the result;
//!   the port returns at once.
//! - **A store of the same value is dropped.** After a voice allocation
//!   the original writes the config's effect bus back into the state it took
//!   it from; the allocation does not change the config.
//! - **One computation instead of two.** After a voice start the original
//!   computes the attack time a second time, from the same values, for the
//!   delay of the event that ends the attack; the port uses the first
//!   result. The volume expression that the original writes twice (in the
//!   test and in the value) is [`SoundPlayer::voice_volume`].
//! - **An empty queue stops the handler.** `func_8001ED68` loops while the
//!   next event has no delay, and an empty queue reports no delay, so the
//!   original never returns from it. [`SoundPlayer::run`] panics with
//!   [`QUEUE_RAN_EMPTY`]. The player's timer event is always in the queue
//!   (it posts itself again with the item kept for it), so this needs a
//!   queue without items.
//! - **Thin wrappers are one method.** `func_80020B90`, `func_80020BB8` and
//!   `func_80020BE0` call `func_80020AD0` with the masks
//!   [`SoundFlags::LAST_OF_CHAIN`], `LAST_OF_CHAIN | RESTARTS` and
//!   `LAST_OF_CHAIN | SUSTAINED`.
//! - **Float order and traps.** The envelope times are divided by the two
//!   pitch factors in the original's order (it differs between the attack
//!   and the other two), in `f32`, and converted with
//!   `truncate_to_i32`, which panics where the console stops (a pitch of
//!   zero). Subnormal results differ from the console (B-10) only for pitch
//!   factors that no sound has; see `docs/DEVIATIONS.md` §5.
//! - **The ROM.** A lookup of the wave cache that misses reads the ROM.
//!   [`SoundPlayer::play`] takes the ROM and the frame counter, and the
//!   handler gets them in its [`Context`]; the player calls
//!   `SoundBanks::wave` with them and never reads the ROM itself (R-3.2,
//!   D-26). `bt_audio` names the ROM through `bt_assets::RomSource`.
//! - **Functions without a caller** (decomp `dd255b2`):
//!   [`SoundPlayer::set_priority`], [`SoundPlayer::group_volume`],
//!   [`SoundPlayer::set_group_volume`] and the three stop wrappers have
//!   none; [`SoundPlayer::count_lists`] is only called where its result is
//!   ignored.
//!
//! # Findings
//!
//! See `reports/porting/bt_audio/engine/sndplayer.md`.

use bt_assets::RomSource;
use bt_assets::sound::{Pool, SoundBanks, WaveRecord, WaveSlot};
use bt_core::collections::{LinkNode, link_insert_after, link_remove};
use bt_core::math::float::truncate_to_i32;
use bt_core::time::FrameCounter;

use super::evtq::EventQueue;
use super::{ClientId, Synthesizer, VoiceConfig, VoiceId, VoiceStart, cents_to_ratio};

/// Microseconds between two runs of the player's timer event.
pub const UPDATE_INTERVAL: i32 = 0x3E80;
/// Microseconds of one tick of a sound's start delay (a thirtieth of a
/// second).
pub const TICK: i32 = 33_333;
/// Microseconds after which a sound that got no voice tries again, and after
/// which a pitch slide takes its next step (one tick).
pub const RETRY_DELAY: i32 = 0x8235;
/// Microseconds over which a stolen voice fades out.
pub const STEAL_FADE: i32 = 0x3E8;
/// Microseconds after which the sound that stole a voice tries again.
pub const RETRY_AFTER_STEAL: i32 = 0x3E9;
/// The shortest ramp of a volume change, in microseconds.
pub const MIN_VOLUME_RAMP: i32 = 0x3E8;
/// The tries a sound has left when it is allocated, and again after it has
/// stolen a voice.
pub const START_RETRIES: i32 = 2;
/// The volume of a group after start-up.
pub const FULL_GROUP_VOLUME: i16 = 0x7FFF;
/// The instrument of the sound table whose waves are the sound effects.
pub const SOUND_EFFECT_INSTRUMENT: i32 = 0;

/// Message of the panic of [`SoundPlayer::run`] when the queue is empty,
/// where the original never returns.
pub const QUEUE_RAN_EMPTY: &str = "the sound player's event queue ran empty";
/// Message of the panic of [`SoundPlayer::handle_event`] for an event that
/// names no sound, where the original reads through a null pointer.
pub const EVENT_WITHOUT_SOUND: &str = "a sound event without a sound";

/// The flags of a sound state (the byte at +0x44). The upper four bits come
/// from the definition; bits 6 and 7 are carried and never read here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SoundFlags(pub u8);

impl SoundFlags {
    /// The state is the last of its chain: the one the caller's handle
    /// names. An event for it also reaches the states behind it in the
    /// playing list, up to the next state with this flag.
    pub const LAST_OF_CHAIN: SoundFlags = SoundFlags(0x01);
    /// The sound has no decay (a decay time of -1): it stays at its attack
    /// volume until it is stopped.
    pub const SUSTAINED: SoundFlags = SoundFlags(0x02);
    /// The state has a voice.
    pub const HAS_VOICE: SoundFlags = SoundFlags(0x04);
    /// The chain starts again from this sound when it has played. Set in a
    /// definition; while the chain plays, the flag sits on the chain's last
    /// state.
    pub const RESTARTS: SoundFlags = SoundFlags(0x10);
    /// The sound's detune is not part of its pitch but a step: one tick
    /// after every pitch change the pitch is multiplied by the detune's
    /// ratio again.
    pub const PITCH_SLIDE: SoundFlags = SoundFlags(0x20);

    /// Whether all of `flags` are set.
    pub fn contains(self, flags: SoundFlags) -> bool {
        self.0 & flags.0 == flags.0
    }

    /// Whether any of `flags` is set.
    pub fn intersects(self, flags: SoundFlags) -> bool {
        self.0 & flags.0 != 0
    }

    /// Sets `flags`.
    pub fn insert(&mut self, flags: SoundFlags) {
        self.0 |= flags.0;
    }

    /// Clears `flags`.
    pub fn remove(&mut self, flags: SoundFlags) {
        self.0 &= !flags.0;
    }
}

impl core::ops::BitOr for SoundFlags {
    type Output = SoundFlags;

    fn bitor(self, other: SoundFlags) -> SoundFlags {
        SoundFlags(self.0 | other.0)
    }
}

/// The type code of a sound event. The codes are single bits; the game may
/// post any code, and one the handler does not know does nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SoundEventKind(pub u16);

impl SoundEventKind {
    /// Start the sound: allocate a voice and begin the attack.
    pub const PLAY: SoundEventKind = SoundEventKind(0x1);
    /// The decay has ended: release the sound.
    pub const DECAY_END: SoundEventKind = SoundEventKind(0x2);
    /// Set the pan (data: the pan).
    pub const SET_PAN: SoundEventKind = SoundEventKind(0x4);
    /// Set the volume (data: the volume).
    pub const SET_VOLUME: SoundEventKind = SoundEventKind(0x8);
    /// Set the pitch (data: the bits of the pitch factor).
    pub const SET_PITCH: SoundEventKind = SoundEventKind(0x10);
    /// The player's own timer; it posts itself again.
    pub const TIMER: SoundEventKind = SoundEventKind(0x20);
    /// The attack has ended: begin the decay.
    pub const ATTACK_END: SoundEventKind = SoundEventKind(0x40);
    /// The release, or the fade of a stolen voice, has ended: free the
    /// state.
    pub const RELEASE_END: SoundEventKind = SoundEventKind(0x80);
    /// Set the effect mix (data: the mix).
    pub const SET_FX_MIX: SoundEventKind = SoundEventKind(0x100);
    /// Start the chain again (data: the id of its first sound).
    pub const RESTART_CHAIN: SoundEventKind = SoundEventKind(0x200);
    /// Stop the sound: release it.
    pub const STOP: SoundEventKind = SoundEventKind(0x400);
    /// The volume of the sound's group has changed.
    pub const GROUP_VOLUME: SoundEventKind = SoundEventKind(0x800);
    /// Release the sound if it is sustained. A [`SoundEventKind::DECAY_END`]
    /// becomes this for the other states of the chain.
    pub const STOP_SUSTAINED: SoundEventKind = SoundEventKind(0x1000);
    /// Set the effect bus (data: the bus).
    pub const SET_FX_BUS: SoundEventKind = SoundEventKind(0x2000);
    /// The mark of "no event": the queue was empty.
    pub const NONE: SoundEventKind = SoundEventKind(0xFFFF);
}

/// A set of event kinds, as the code tests them: a kind is in the set if its
/// code has a bit of the mask (a code the game posts may have several).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoundEventMask(pub u16);

impl SoundEventMask {
    /// Every kind.
    pub const ALL: SoundEventMask = SoundEventMask(0xFFFF);
    /// The kinds that are for one state only. After one of them the handler
    /// does not go on to the other states of the chain.
    pub const SINGLE_STATE: SoundEventMask = SoundEventMask(
        SoundEventKind::PLAY.0
            | SoundEventKind::SET_PITCH.0
            | SoundEventKind::ATTACK_END.0
            | SoundEventKind::RELEASE_END.0
            | SoundEventKind::RESTART_CHAIN.0,
    );

    /// Whether the code of `kind` has a bit of the mask.
    pub fn matches(self, kind: SoundEventKind) -> bool {
        self.0 & kind.0 != 0
    }
}

impl From<SoundEventKind> for SoundEventMask {
    fn from(kind: SoundEventKind) -> SoundEventMask {
        SoundEventMask(kind.0)
    }
}

/// A sound state of the pool, by its index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SoundId(pub usize);

/// A variable of the game that holds a sound (see [`SoundHandles`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HandleId(pub u32);

/// The variables in which the game keeps the sounds it started.
///
/// The original gets the address of such a variable in `func_80020790` and
/// reads and writes through it later. The owner of the variables implements
/// this; a [`HandleId`] is whatever names a variable to it.
pub trait SoundHandles {
    /// The sound the variable holds.
    fn get(&self, handle: HandleId) -> Option<SoundId>;
    /// Stores a sound, or none, in the variable.
    fn set(&mut self, handle: HandleId, sound: Option<SoundId>);
}

/// An event of the sound player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SoundEvent {
    /// What to do.
    pub kind: SoundEventKind,
    /// The sound state it is for. The timer event has none.
    pub sound: Option<SoundId>,
    /// The value of a set event, or the sound id of a chain restart; zero
    /// for the other kinds.
    pub data: u32,
}

/// Where a sound state is in its life (the byte at +0x45).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    /// The state is in the free list.
    #[default]
    Free = 0,
    /// The voice is playing: attack, decay or sustain.
    Playing = 1,
    /// The voice is fading out after a stop.
    Releasing = 2,
    /// The voice is fading out because another sound took it.
    Stolen = 3,
    /// The sound got no voice and waits to try again.
    WaitingForVoice = 4,
    /// The state is allocated and its play event is in the queue.
    Starting = 5,
}

impl Phase {
    /// The phase of the original's byte, if it is one.
    pub const fn from_byte(byte: u8) -> Option<Phase> {
        Some(match byte {
            0 => Phase::Free,
            1 => Phase::Playing,
            2 => Phase::Releasing,
            3 => Phase::Stolen,
            4 => Phase::WaitingForVoice,
            5 => Phase::Starting,
            _ => return None,
        })
    }
}

/// A sound effect's definition: the fields of its wave record that the
/// sound player reads. libultra's envelope, key map and sound in one record,
/// with the key map's velocity and key ranges used for Rare's link, delay,
/// group and flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoundDefinition {
    /// Microseconds of the attack (+0x0).
    pub attack_time: i32,
    /// Microseconds of the decay (+0x4); -1 for a sound without one.
    pub decay_time: i32,
    /// Microseconds of the release (+0x8).
    pub release_time: i32,
    /// The envelope's volume at the end of the attack (+0xC).
    pub attack_volume: u8,
    /// The envelope's volume at the end of the decay (+0xD).
    pub decay_volume: u8,
    /// The id of the sound that follows in the chain, or 0 (+0x10 and the
    /// two top bits of +0x12).
    pub next_id: i16,
    /// Ticks before the sound's play event is due; for the sound that
    /// restarts its chain, the ticks until the chain starts again (+0x11).
    pub start_delay: u8,
    /// The volume group, 0 to 31 (the low five bits of +0x12).
    pub group: u8,
    /// The flags the state starts with (the high four bits of +0x13).
    pub flags: SoundFlags,
    /// The effect mix in steps of 8 (the low four bits of +0x13).
    pub fx_mix: u8,
    /// The key the sound plays at; 60 is the sample's own pitch (+0x14).
    pub key: u8,
    /// Cents on top of the key (+0x15).
    pub detune: i8,
    /// The pan of the sample (+0xD4).
    pub pan: u8,
    /// The volume of the sample (+0xD5).
    pub volume: u8,
}

impl SoundDefinition {
    /// Reads the definition from its wave record.
    pub fn parse(record: &WaveRecord) -> SoundDefinition {
        let bytes = record.as_bytes();
        let word = |at: usize| {
            i32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
        };
        SoundDefinition {
            attack_time: word(0x0),
            decay_time: word(0x4),
            release_time: word(0x8),
            attack_volume: bytes[0xC],
            decay_volume: bytes[0xD],
            next_id: i16::from(bytes[0x10]) + ((i16::from(bytes[0x12]) & 0xC0) << 2),
            start_delay: bytes[0x11],
            group: bytes[0x12] & 0x1F,
            flags: SoundFlags(bytes[0x13] & 0xF0),
            fx_mix: bytes[0x13] & 0xF,
            key: bytes[0x14],
            detune: bytes[0x15] as i8,
            pan: bytes[0xD4],
            volume: bytes[0xD5],
        }
    }

    /// Whether the sound has no decay.
    pub const fn is_sustained(&self) -> bool {
        self.decay_time == -1
    }
}

/// One sound state: a sound that is starting, playing or ending (0x48 bytes
/// in the original; the links are in [`SoundPlayer::links`], the voice
/// record is the synthesizer's).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SoundState {
    /// The definition, as the slot of the wave cache that holds it (+0x8).
    /// A state that was never used has none; a freed state keeps its last.
    pub definition: Option<WaveSlot>,
    /// The pitch factor of the sound's key and detune (+0x28).
    pub base_pitch: f32,
    /// The pitch factor the caller set (+0x2C).
    pub pitch: f32,
    /// The caller's variable that follows the sound (+0x30).
    pub owner: Option<HandleId>,
    /// The tries left to get a voice (+0x34).
    pub retries: i32,
    /// The volume the caller set (+0x38).
    pub volume: i16,
    /// The envelope's volume: the attack volume, then the decay volume
    /// (+0x3A).
    pub envelope_volume: i16,
    /// The player's time at which the current envelope step ends (+0x3C).
    pub envelope_end: i32,
    /// The priority of the voice (+0x40).
    pub priority: u8,
    /// The pan the caller set; 0x40 is the centre (+0x41).
    pub pan: u8,
    /// The effect mix the caller set (+0x42).
    pub fx_mix: u8,
    /// The effect bus (+0x43).
    pub fx_bus: u8,
    /// The flags (+0x44).
    pub flags: SoundFlags,
    /// The phase (+0x45).
    pub phase: Phase,
}

/// The sizes [`SoundPlayer::new`] is given (the original's config; its heap
/// pointer has no counterpart).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerConfig {
    /// The number of sound states.
    pub sound_count: u32,
    /// The number of items of the event queue.
    pub event_count: u32,
    /// The voices the player may use at once.
    pub max_voices: i32,
    /// The number of volume groups.
    pub group_count: u16,
}

/// What the caller of [`SoundPlayer::play`] sets for the sounds of a chain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayParams {
    /// The volume, 0 to 0x7FFF (the game clamps it).
    pub volume: u16,
    /// The pan; 0x40 is the centre.
    pub pan: u8,
    /// The pitch factor.
    pub pitch: f32,
    /// The effect mix.
    pub fx_mix: u8,
    /// The effect bus.
    pub fx_bus: u8,
}

/// The lengths of the lists of sound states ([`SoundPlayer::count_lists`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListCounts {
    /// States in the free list.
    pub free: u16,
    /// States in the playing list, counted from its head.
    pub playing: u16,
    /// States in the playing list, counted from its tail backwards (the
    /// original's return value).
    pub playing_from_tail: u16,
}

/// What the handler needs besides the player: the synthesizer, the game's
/// sound variables, the sound banks, and the ROM and the frame counter for
/// the lookups of the wave cache.
pub struct Context<'a, S, H, R> {
    /// The synthesizer.
    pub synth: &'a mut S,
    /// The variables that follow sounds.
    pub handles: &'a mut H,
    /// The instrument table and the wave cache.
    pub banks: &'a mut SoundBanks,
    /// The ROM, which a lookup of the wave cache reads when it misses.
    pub rom: &'a R,
    /// The game's frame counter, which a lookup of the wave cache stamps on
    /// the slot.
    pub frames: &'a FrameCounter,
}

/// The sound player.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundPlayer {
    /// The player's name at the synthesizer.
    pub client: ClientId,
    /// The events that are due later.
    pub queue: EventQueue<SoundEvent>,
    /// The event the handler works on.
    pub current_event: SoundEvent,
    /// The state [`SoundPlayer::play`] allocated last. Nothing reads it.
    pub last_allocated: Option<SoundId>,
    /// The pool of sound states.
    pub states: Vec<SoundState>,
    /// The links of the sound states in the playing list or the free list.
    pub links: Vec<LinkNode>,
    /// The voices the player may use at once.
    pub max_voices: i32,
    /// Microseconds between two timer events ([`UPDATE_INTERVAL`]).
    pub update_interval: i32,
    /// The delay of the event that follows the current one.
    pub next_delta: i32,
    /// The player's clock in microseconds: the sum of the delays
    /// [`SoundPlayer::run`] has returned.
    pub time: i32,
    /// The newest state of the playing list.
    pub playing_head: Option<SoundId>,
    /// The oldest state of the playing list.
    pub playing_tail: Option<SoundId>,
    /// The first state of the free list.
    pub free_head: Option<SoundId>,
    /// The number of states that have a voice.
    pub active_voices: i16,
    /// The volume of each group, up to 0x7FFF.
    pub group_volumes: Vec<i16>,
}

impl SoundPlayer {
    /// Creates the player: the pool of sound states (all free, in order),
    /// the event queue and the group volumes (all full), registers it with
    /// the synthesizer, and starts its timer.
    #[doc(alias = "func_8001EB10")]
    pub fn new(config: &PlayerConfig, synth: &mut impl Synthesizer) -> SoundPlayer {
        let sound_count = config.sound_count as usize;
        let mut player = SoundPlayer {
            client: ClientId::default(),
            queue: EventQueue::new(config.event_count as usize),
            current_event: SoundEvent::default(),
            last_allocated: None,
            states: vec![SoundState::default(); sound_count],
            links: vec![LinkNode::default(); sound_count],
            max_voices: config.max_voices,
            update_interval: UPDATE_INTERVAL,
            next_delta: 0,
            time: 0,
            playing_head: None,
            playing_tail: None,
            // The original points at the block of the states, also when it
            // holds none (the start-up's result, which the harness compares);
            // `allocate_state` then panics where the original takes the next
            // block for a state.
            free_head: Some(SoundId(0)),
            active_voices: 0,
            group_volumes: vec![FULL_GROUP_VOLUME; usize::from(config.group_count)],
        };
        for state in 1..sound_count {
            link_insert_after(&mut player.links, state, state - 1);
        }
        player.client = synth.add_client();
        player.post_timer();
        player.advance_queue();
        player
    }

    /// The player's handler: carries out the current event and every event
    /// that is due at the same time, and returns the microseconds until the
    /// next one. The owner calls it again after that time.
    ///
    /// # Panics
    ///
    /// With [`QUEUE_RAN_EMPTY`] if the queue is empty, where the original
    /// never returns; and where [`SoundPlayer::handle_event`] does.
    #[doc(alias = "func_8001ED68")]
    pub fn run<S, H, R>(&mut self, ctx: &mut Context<'_, S, H, R>) -> i32
    where
        S: Synthesizer,
        H: SoundHandles,
        R: RomSource,
    {
        loop {
            if self.current_event.kind == SoundEventKind::TIMER {
                self.post_timer();
            } else {
                self.handle_event(ctx);
            }
            let advanced = self.advance_queue();
            assert!(advanced, "{QUEUE_RAN_EMPTY}");
            if self.next_delta != 0 {
                break;
            }
        }
        self.time = self.time.wrapping_add(self.next_delta);
        self.next_delta
    }

    /// Posts the timer event, with the queue's last item if need be.
    fn post_timer(&mut self) {
        let timer = SoundEvent {
            kind: SoundEventKind::TIMER,
            sound: None,
            data: 0,
        };
        self.queue.post_with_last_item(timer, self.update_interval);
    }

    /// Makes the next event of the queue the current one. With an empty
    /// queue the current event is marked [`SoundEventKind::NONE`], the delay is
    /// 0, and the result is `false`.
    fn advance_queue(&mut self) -> bool {
        match self.queue.next_event() {
            Some((event, delta)) => {
                self.current_event = event;
                self.next_delta = delta;
                true
            }
            None => {
                self.current_event.kind = SoundEventKind::NONE;
                self.next_delta = 0;
                false
            }
        }
    }

    /// Posts an event for a sound.
    fn post(&mut self, kind: SoundEventKind, sound: SoundId, data: u32, delay: i32) {
        let event = SoundEvent {
            kind,
            sound: Some(sound),
            data,
        };
        self.queue.post(event, delay);
    }

    fn voice(&self, sound: SoundId) -> VoiceId {
        VoiceId {
            client: self.client,
            index: sound.0,
        }
    }

    /// The volume of a sound's voice: the envelope's volume times the
    /// sound's, the sample's and the group's, each as a fraction (of 127,
    /// 0x7FFF, 127 and 0x7FFF), less one, and never below zero; its low 16
    /// bits, as the voice takes it.
    pub fn voice_volume(&self, sound: SoundId, definition: &SoundDefinition) -> i16 {
        let state = &self.states[sound.0];
        let level = (i32::from(state.envelope_volume) * i32::from(state.volume))
            .wrapping_mul(i32::from(definition.volume))
            / 16129;
        let group = i32::from(self.group_volumes[usize::from(definition.group)]);
        let scaled = level.wrapping_mul(group) / 32767;
        (if scaled <= 0 { 0 } else { scaled - 1 }) as i16
    }

    /// The pan of a sound's voice: the sample's pan moved by the sound's
    /// offset from the centre, within 0 to 127.
    fn voice_pan(&self, sound: SoundId, definition: &SoundDefinition) -> u8 {
        let pan = i32::from(definition.pan) + i32::from(self.states[sound.0].pan) - 0x40;
        pan.clamp(0, 0x7F) as u8
    }

    /// The effect mix of a sound's voice: the definition's (in steps of 8)
    /// plus the sound's low seven bits, at most 127; the sound's bit 7 is
    /// passed on.
    fn voice_fx_mix(&self, sound: SoundId, definition: &SoundDefinition) -> u8 {
        let own = self.states[sound.0].fx_mix;
        let mix = i32::from(definition.fx_mix) * 8 + i32::from(own & 0x7F);
        mix.clamp(0, 127) as u8 | (own & 0x80)
    }

    /// Carries out the current event for its sound and, unless the event is
    /// for one state only, for the states behind it in the playing list up
    /// to the next chain.
    ///
    /// # Panics
    ///
    /// With [`EVENT_WITHOUT_SOUND`] if the current event names no sound, and
    /// where an envelope time cannot be converted (a pitch factor of zero),
    /// which stops the console too.
    #[doc(alias = "func_8001EE34")]
    pub fn handle_event<S, H, R>(&mut self, ctx: &mut Context<'_, S, H, R>)
    where
        S: Synthesizer,
        H: SoundHandles,
        R: RomSource,
    {
        let mut event = self.current_event;
        let mut sound = event.sound.expect(EVENT_WITHOUT_SOUND);
        loop {
            let Some(slot) = self.states[sound.0].definition else {
                return;
            };
            let definition = SoundDefinition::parse(&ctx.banks.waves[slot.index()]);
            let next = self.links[sound.0].next;
            let voice = self.voice(sound);
            let playing = self.states[sound.0].phase == Phase::Playing;

            match event.kind {
                SoundEventKind::PLAY => {
                    self.start(ctx, sound, slot, &definition, event.data);
                    return;
                }
                SoundEventKind::DECAY_END
                | SoundEventKind::STOP
                | SoundEventKind::STOP_SUSTAINED => {
                    let state = self.states[sound.0];
                    if event.kind != SoundEventKind::STOP_SUSTAINED
                        || state.flags.contains(SoundFlags::SUSTAINED)
                    {
                        match state.phase {
                            Phase::Playing => {
                                self.remove_events(sound, SoundEventKind::ATTACK_END.into());
                                let release = truncate_to_i32(
                                    (definition.release_time as f32 / state.base_pitch)
                                        / state.pitch,
                                );
                                ctx.synth.set_volume(voice, 0, release);
                                if release != 0 {
                                    self.post(SoundEventKind::RELEASE_END, sound, 0, release);
                                    self.states[sound.0].phase = Phase::Releasing;
                                } else {
                                    self.free_sound(ctx.synth, ctx.handles, ctx.banks, sound);
                                }
                            }
                            Phase::WaitingForVoice | Phase::Starting => {
                                self.free_sound(ctx.synth, ctx.handles, ctx.banks, sound);
                            }
                            Phase::Free | Phase::Releasing | Phase::Stolen => {}
                        }
                        if event.kind == SoundEventKind::DECAY_END {
                            // Always in the first turn: the event is still
                            // the player's own.
                            event.kind = SoundEventKind::STOP_SUSTAINED;
                            self.current_event.kind = SoundEventKind::STOP_SUSTAINED;
                        }
                    }
                }
                SoundEventKind::SET_PAN => {
                    self.states[sound.0].pan = event.data as u8;
                    if playing {
                        ctx.synth.set_pan(voice, self.voice_pan(sound, &definition));
                    }
                }
                SoundEventKind::SET_PITCH => {
                    self.states[sound.0].pitch = f32::from_bits(event.data);
                    if playing {
                        let state = self.states[sound.0];
                        ctx.synth.set_pitch(voice, state.base_pitch * state.pitch);
                        if state.flags.contains(SoundFlags::PITCH_SLIDE) {
                            self.post_pitch_slide(sound, &definition);
                        }
                    }
                }
                SoundEventKind::SET_FX_MIX => {
                    self.states[sound.0].fx_mix = event.data as u8;
                    if playing {
                        ctx.synth
                            .set_fx_mix(voice, self.voice_fx_mix(sound, &definition));
                    }
                }
                SoundEventKind::SET_FX_BUS => {
                    let mut bus = event.data as u8;
                    if i32::from(bus) >= ctx.synth.fx_bus_count() {
                        bus = 0;
                    }
                    self.states[sound.0].fx_bus = bus;
                    if playing {
                        ctx.synth.set_fx_bus(voice, i16::from(bus));
                    }
                }
                SoundEventKind::SET_VOLUME => {
                    self.states[sound.0].volume = event.data as i16;
                    if playing {
                        let volume = self.voice_volume(sound, &definition);
                        let left = self.states[sound.0].envelope_end.wrapping_sub(self.time);
                        ctx.synth
                            .set_volume(voice, volume, left.max(MIN_VOLUME_RAMP));
                    }
                }
                SoundEventKind::GROUP_VOLUME => {
                    if playing {
                        let state = self.states[sound.0];
                        let ramp = truncate_to_i32(
                            (definition.release_time as f32 / state.base_pitch) / state.pitch,
                        );
                        let volume = self.voice_volume(sound, &definition);
                        ctx.synth.set_volume(voice, volume, ramp);
                    }
                }
                SoundEventKind::ATTACK_END => {
                    if !self.states[sound.0].flags.contains(SoundFlags::SUSTAINED) {
                        self.begin_decay(ctx.synth, sound, &definition);
                    }
                }
                SoundEventKind::RELEASE_END => {
                    self.free_sound(ctx.synth, ctx.handles, ctx.banks, sound);
                }
                SoundEventKind::RESTART_CHAIN => {
                    let state = self.states[sound.0];
                    if state.flags.contains(SoundFlags::RESTARTS) {
                        let params = PlayParams {
                            volume: state.volume as u16,
                            pan: state.pan,
                            pitch: state.pitch,
                            fx_mix: state.fx_mix,
                            fx_bus: state.fx_bus,
                        };
                        self.play(
                            ctx.banks,
                            ctx.rom,
                            ctx.frames,
                            ctx.handles,
                            event.data as i16,
                            params,
                            state.owner,
                        );
                    }
                }
                _ => {}
            }

            if SoundEventMask::SINGLE_STATE.matches(event.kind) {
                return;
            }
            match next {
                Some(next) if !self.states[next].flags.contains(SoundFlags::LAST_OF_CHAIN) => {
                    sound = SoundId(next);
                }
                _ => return,
            }
        }
    }

    /// The play event: gets a voice and starts it, or arranges another try.
    ///
    /// Without a voice, a sound that restarts or is sustained, or that has
    /// tries left, waits one tick. Otherwise, if the player is at its voice
    /// limit, the oldest sound that may be interrupted (it has a voice, is
    /// neither sustained nor restarting, and is not fading already) fades
    /// out and this one tries again right after; if there is none, or the
    /// synthesizer refused below the limit, the sound is dropped.
    fn start<S, H, R>(
        &mut self,
        ctx: &mut Context<'_, S, H, R>,
        sound: SoundId,
        slot: WaveSlot,
        definition: &SoundDefinition,
        event_data: u32,
    ) where
        S: Synthesizer,
        H: SoundHandles,
        R: RomSource,
    {
        let state = self.states[sound.0];
        if state.phase != Phase::Starting && state.phase != Phase::WaitingForVoice {
            return;
        }
        let voice = self.voice(sound);
        let config = VoiceConfig {
            priority: i16::from(state.priority),
            fx_bus: i16::from(state.fx_bus),
            unity_pitch: false,
        };
        let at_limit = i32::from(self.active_voices) >= self.max_voices;
        let granted = (!at_limit || state.flags.contains(SoundFlags::RESTARTS))
            && ctx.synth.allocate_voice(voice, config);
        if !granted {
            if state
                .flags
                .intersects(SoundFlags::RESTARTS | SoundFlags::SUSTAINED)
                || state.retries > 0
            {
                self.states[sound.0].phase = Phase::WaitingForVoice;
                self.states[sound.0].retries = state.retries.wrapping_sub(1);
                self.post(SoundEventKind::PLAY, sound, event_data, RETRY_DELAY);
            } else if at_limit {
                if self.steal_voice(ctx.synth) {
                    self.states[sound.0].retries = START_RETRIES;
                    self.post(SoundEventKind::PLAY, sound, event_data, RETRY_AFTER_STEAL);
                } else {
                    self.free_sound(ctx.synth, ctx.handles, ctx.banks, sound);
                }
            } else {
                self.free_sound(ctx.synth, ctx.handles, ctx.banks, sound);
            }
            return;
        }

        self.states[sound.0].flags.insert(SoundFlags::HAS_VOICE);
        self.states[sound.0].envelope_volume = i16::from(definition.attack_volume);
        let attack =
            truncate_to_i32((definition.attack_time as f32 / state.pitch) / state.base_pitch);
        self.states[sound.0].envelope_end = self.time.wrapping_add(attack);
        let start = VoiceStart {
            wave: slot,
            pitch: state.base_pitch * state.pitch,
            volume: self.voice_volume(sound, definition),
            pan: self.voice_pan(sound, definition),
            fx_mix: self.voice_fx_mix(sound, definition),
            attack_time: attack,
            filter_enabled: 0,
            filter_frequency: 0.0,
            delay: 0,
        };
        ctx.synth.start_voice(voice, start);
        self.states[sound.0].phase = Phase::Playing;
        self.active_voices = self.active_voices.wrapping_add(1);
        if !state.flags.contains(SoundFlags::SUSTAINED) {
            if attack == 0 {
                self.begin_decay(ctx.synth, sound, definition);
            } else {
                self.post(SoundEventKind::ATTACK_END, sound, 0, attack);
            }
        }
    }

    /// Fades out the oldest playing sound that may be interrupted, and
    /// posts the event that frees it. Returns whether there was one.
    fn steal_voice(&mut self, synth: &mut impl Synthesizer) -> bool {
        // The original starts at the tail without a test: the sound that
        // asks is in the playing list itself.
        let mut candidate = Some(self.playing_tail.expect("the playing list is empty"));
        while let Some(victim) = candidate {
            let state = &mut self.states[victim.0];
            if !state
                .flags
                .intersects(SoundFlags::RESTARTS | SoundFlags::SUSTAINED)
                && state.flags.contains(SoundFlags::HAS_VOICE)
                && state.phase != Phase::Stolen
            {
                state.phase = Phase::Stolen;
                self.post(SoundEventKind::RELEASE_END, victim, 0, STEAL_FADE);
                synth.set_volume(self.voice(victim), 0, STEAL_FADE);
                return true;
            }
            candidate = self.links[victim.0].prev.map(SoundId);
        }
        false
    }

    /// The step from the attack to the decay: the envelope goes to the decay
    /// volume over the decay time, and an event ends the decay.
    fn begin_decay(
        &mut self,
        synth: &mut impl Synthesizer,
        sound: SoundId,
        definition: &SoundDefinition,
    ) {
        self.states[sound.0].envelope_volume = i16::from(definition.decay_volume);
        let volume = self.voice_volume(sound, definition);
        let state = self.states[sound.0];
        let decay =
            truncate_to_i32((definition.decay_time as f32 / state.base_pitch) / state.pitch);
        self.states[sound.0].envelope_end = self.time.wrapping_add(decay);
        synth.set_volume(self.voice(sound), volume, decay);
        self.post(SoundEventKind::DECAY_END, sound, 0, decay);
        if state.flags.contains(SoundFlags::PITCH_SLIDE) {
            self.post_pitch_slide(sound, definition);
        }
    }

    /// Ends a sound at once: stops and frees its voice if it has one, frees
    /// its state, and removes its events from the queue.
    #[doc(alias = "func_800200B8")]
    pub fn free_sound(
        &mut self,
        synth: &mut impl Synthesizer,
        handles: &mut impl SoundHandles,
        banks: &mut SoundBanks,
        sound: SoundId,
    ) {
        if self.states[sound.0].flags.contains(SoundFlags::HAS_VOICE) {
            let voice = self.voice(sound);
            synth.stop_voice(voice);
            synth.free_voice(voice);
        }
        self.release_state(handles, banks, sound);
        self.remove_events(sound, SoundEventMask::ALL);
    }

    /// Posts the next step of a pitch slide: one tick from now the sound's
    /// pitch factor is multiplied by the ratio of the definition's detune.
    #[doc(alias = "func_80020128")]
    pub fn post_pitch_slide(&mut self, sound: SoundId, definition: &SoundDefinition) {
        let pitch = cents_to_ratio(i32::from(definition.detune)) * self.states[sound.0].pitch;
        self.post(
            SoundEventKind::SET_PITCH,
            sound,
            pitch.to_bits(),
            RETRY_DELAY,
        );
    }

    /// Removes the posted events of `sound` whose kind is in `kinds`.
    #[doc(alias = "func_800201A4")]
    pub fn remove_events(&mut self, sound: SoundId, kinds: SoundEventMask) {
        self.queue
            .remove_where(|event| event.sound == Some(sound) && kinds.matches(event.kind));
    }

    /// Counts the states in the free list and in the playing list, the
    /// latter from both ends.
    ///
    /// The game calls it in one place and ignores the result (decomp
    /// `dd255b2`).
    #[doc(alias = "func_80020298")]
    pub fn count_lists(&self) -> ListCounts {
        let walk = |start: Option<SoundId>, backwards: bool| {
            let mut count = 0u16;
            let mut current = start.map(|sound| sound.0);
            while let Some(state) = current {
                count = count.wrapping_add(1);
                current = if backwards {
                    self.links[state].prev
                } else {
                    self.links[state].next
                };
            }
            count
        };
        ListCounts {
            free: walk(self.free_head, false),
            playing: walk(self.playing_head, false),
            playing_from_tail: walk(self.playing_tail, true),
        }
    }

    /// Takes a state from the free list for the sound in `slot`, puts it at
    /// the front of the playing list, and sets it up from the definition:
    /// full volume, centre pan, no effect mix, a pitch factor of 1, and the
    /// base pitch of the key (and of the detune, unless it is a slide's
    /// step). The wave record gets one more holder. `None` if no state is
    /// free.
    ///
    /// # Panics
    ///
    /// For a player without states, whose free list names state 0 as the
    /// original's names the empty block ([`SoundPlayer::new`]).
    #[doc(alias = "func_8002039C")]
    pub fn allocate_state(&mut self, banks: &mut SoundBanks, slot: WaveSlot) -> Option<SoundId> {
        let sound = self.free_head?;
        self.free_head = self.links[sound.0].next.map(SoundId);
        link_remove(&mut self.links, sound.0);
        match self.playing_head {
            Some(head) => {
                self.links[sound.0].next = Some(head.0);
                self.links[sound.0].prev = None;
                self.links[head.0].prev = Some(sound.0);
                self.playing_head = Some(sound);
            }
            None => {
                self.links[sound.0] = LinkNode::default();
                self.playing_head = Some(sound);
                self.playing_tail = Some(sound);
            }
        }
        banks.retain_wave(slot);

        let definition = SoundDefinition::parse(&banks.waves[slot.index()]);
        let sustained = definition.is_sustained();
        let state = &mut self.states[sound.0];
        state.definition = Some(slot);
        state.priority = 0x40 + u8::from(sustained);
        state.phase = Phase::Starting;
        state.pitch = 1.0;
        state.retries = START_RETRIES;
        state.flags = definition.flags;
        state.owner = None;
        let key_cents = i32::from(definition.key) * 100 - 6000;
        state.base_pitch = if state.flags.contains(SoundFlags::PITCH_SLIDE) {
            cents_to_ratio(key_cents)
        } else {
            cents_to_ratio(key_cents + i32::from(definition.detune))
        };
        if sustained {
            state.flags.insert(SoundFlags::SUSTAINED);
        }
        state.fx_mix = 0;
        state.pan = 0x40;
        state.volume = 0x7FFF;
        Some(sound)
    }

    /// Moves a state from the playing list to the front of the free list,
    /// clears the caller's variable if it still holds this sound, and gives
    /// up the hold on the wave record.
    ///
    /// The state keeps its definition and its flags; a state that has a
    /// voice counts one voice less.
    ///
    /// # Panics
    ///
    /// If the state never had a definition, where the original computes a
    /// cache slot from a null pointer.
    #[doc(alias = "func_800205D0")]
    pub fn release_state(
        &mut self,
        handles: &mut impl SoundHandles,
        banks: &mut SoundBanks,
        sound: SoundId,
    ) {
        if self.playing_head == Some(sound) {
            self.playing_head = self.links[sound.0].next.map(SoundId);
        }
        if self.playing_tail == Some(sound) {
            self.playing_tail = self.links[sound.0].prev.map(SoundId);
        }
        link_remove(&mut self.links, sound.0);
        match self.free_head {
            Some(head) => {
                self.links[sound.0].next = Some(head.0);
                self.links[sound.0].prev = None;
                self.links[head.0].prev = Some(sound.0);
            }
            None => self.links[sound.0] = LinkNode::default(),
        }
        self.free_head = Some(sound);

        let state = &mut self.states[sound.0];
        if state.flags.contains(SoundFlags::HAS_VOICE) {
            self.active_voices = self.active_voices.wrapping_sub(1);
        }
        state.phase = Phase::Free;
        if let Some(owner) = state.owner.take()
            && handles.get(owner) == Some(sound)
        {
            handles.set(owner, None);
        }
        let slot = state
            .definition
            .expect("a sound state without a definition is released");
        banks.release_wave(slot);
    }

    /// Sets the priority of a sound's voice. It takes effect when the voice
    /// is allocated.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80020738")]
    pub fn set_priority(&mut self, sound: SoundId, priority: u8) {
        self.states[sound.0].priority = priority;
    }

    /// The phase of a sound; [`Phase::Free`] once it has ended.
    #[doc(alias = "func_80020760")]
    pub fn phase(&self, sound: SoundId) -> Phase {
        self.states[sound.0].phase
    }

    /// Starts sound `id` and the sounds linked behind it, and returns the
    /// state of the last one, which stands for the chain; `None` for id 0 or
    /// if no state was free. `owner` is set to the result and follows the
    /// sound from then on.
    ///
    /// Each sound of the chain gets a state and a play event, due one
    /// microsecond after its start delay. A sound that restarts is due at
    /// once after the delays of the sounds before it; its flag moves to the
    /// last state, and an event starts the chain again from that sound after
    /// its own delay. The chain ends early if the pool runs out.
    ///
    /// The definitions are looked up in the wave cache of `banks`, which
    /// reads a definition that is not cached from `rom` and stamps the slot
    /// with the frame of `frames`.
    ///
    /// # Panics
    ///
    /// As [`SoundPlayer::allocate_state`] for a player without states.
    #[doc(alias = "func_80020790")]
    // The original's arguments, the sound banks and the variables, and the
    // ROM and the frame counter that the wave cache needs.
    #[allow(clippy::too_many_arguments)]
    pub fn play(
        &mut self,
        banks: &mut SoundBanks,
        rom: &impl RomSource,
        frames: &FrameCounter,
        handles: &mut impl SoundHandles,
        id: i16,
        params: PlayParams,
        owner: Option<HandleId>,
    ) -> Option<SoundId> {
        let mut last = None;
        let mut restart_id = 0i16;
        let mut restart_delay = 0i32;
        let mut elapsed = 0i32;
        let mut id = id;
        while id != 0 {
            let slot = banks.wave(
                rom,
                frames,
                SOUND_EFFECT_INSTRUMENT,
                i32::from(id) - 1,
                Pool::SoundEffects,
            );
            // The chain ends where the pool runs out.
            let Some(sound) = self.allocate_state(banks, slot) else {
                break;
            };
            let definition = SoundDefinition::parse(&banks.waves[slot.index()]);
            self.last_allocated = Some(sound);
            let state = &mut self.states[sound.0];
            let pan = i32::from(params.pan) + i32::from(state.pan) - 0x40;
            state.pan = pan.clamp(0, 0x7F) as u8;
            state.volume =
                ((i32::from(params.volume) * i32::from(state.volume)) as u32 >> 15) as i16;
            state.pitch *= params.pitch;
            state.fx_mix = params.fx_mix;
            state.fx_bus = params.fx_bus;
            let delay = i32::from(definition.start_delay) * TICK;
            if state.flags.contains(SoundFlags::RESTARTS) {
                state.flags.remove(SoundFlags::RESTARTS);
                self.post(SoundEventKind::PLAY, sound, 0, elapsed.wrapping_add(1));
                restart_delay = delay + 1;
                restart_id = id;
            } else {
                self.post(SoundEventKind::PLAY, sound, 0, delay + 1);
            }
            last = Some(sound);
            elapsed = elapsed.wrapping_add(delay);
            id = definition.next_id;
        }
        if let Some(last) = last {
            self.states[last.0].flags.insert(SoundFlags::LAST_OF_CHAIN);
            self.states[last.0].owner = owner;
            if restart_id != 0 {
                self.states[last.0].flags.insert(SoundFlags::RESTARTS);
                self.post(
                    SoundEventKind::RESTART_CHAIN,
                    last,
                    restart_id as u32,
                    restart_delay,
                );
            }
        }
        if let Some(owner) = owner {
            handles.set(owner, last);
        }
        last
    }

    /// Asks a sound to stop: it is released when the handler gets to the
    /// event. A chain that restarts no longer does.
    #[doc(alias = "func_80020A60")]
    pub fn stop(&mut self, sound: SoundId) {
        self.states[sound.0].flags.remove(SoundFlags::RESTARTS);
        self.post(SoundEventKind::STOP, sound, 0, 0);
    }

    /// Stops every playing sound that has all the flags of `required`
    /// ([`SoundPlayer::stop`]). The game's three entry points pass
    /// [`SoundFlags::LAST_OF_CHAIN`] alone (every sound), with
    /// [`SoundFlags::RESTARTS`], and with [`SoundFlags::SUSTAINED`].
    ///
    /// The three entry points have no caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80020AD0")]
    #[doc(alias = "func_80020B90")]
    #[doc(alias = "func_80020BB8")]
    #[doc(alias = "func_80020BE0")]
    pub fn stop_matching(&mut self, required: SoundFlags) {
        let mut current = self.playing_head;
        while let Some(sound) = current {
            if self.states[sound.0].flags.contains(required) {
                self.stop(sound);
            }
            current = self.links[sound.0].next.map(SoundId);
        }
    }

    /// Posts an event for a sound, due at once. The game uses it to set the
    /// pan, the volume, the pitch and the effect mix of a sound it started.
    #[doc(alias = "func_80020C08")]
    pub fn post_event(&mut self, sound: SoundId, kind: SoundEventKind, data: u32) {
        self.post(kind, sound, data, 0);
    }

    /// The volume of a group.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80020C74")]
    pub fn group_volume(&self, group: u8) -> u16 {
        self.group_volumes[usize::from(group)] as u16
    }

    /// Sets the volume of a group and posts a [`SoundEventKind::GROUP_VOLUME`]
    /// event for every playing sound of the group.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80020CA0")]
    pub fn set_group_volume(&mut self, banks: &SoundBanks, group: u8, volume: u16) {
        self.group_volumes[usize::from(group)] = volume as i16;
        let mut current = self.playing_head;
        while let Some(sound) = current {
            let slot = self.states[sound.0]
                .definition
                .expect("a playing sound has a definition");
            if SoundDefinition::parse(&banks.waves[slot.index()]).group == group {
                self.post(SoundEventKind::GROUP_VOLUME, sound, 0, 0);
            }
            current = self.links[sound.0].next.map(SoundId);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_assets::sound::{PoolLimits, WAVE_RECORD_SIZE, WAVE_SLOTS};

    /// A ROM that must not be read: every wave the tests ask for is cached.
    struct NoRom;

    impl RomSource for NoRom {
        fn read(&self, offset: u32, _: &mut [u8]) {
            panic!("the test read the ROM at {offset:#x}");
        }
    }

    const FRAMES: FrameCounter = FrameCounter::from_frames(0);

    /// Sound banks with wave `n` of instrument 0 cached in slot `47 + n` of
    /// the sound-effect pool, for the waves of `records`.
    fn banks_with(records: &[WaveRecord]) -> SoundBanks {
        let mut banks = SoundBanks::new(test_limits());
        for (wave, record) in records.iter().enumerate() {
            let slot = WaveSlot::new(47 + wave).unwrap();
            banks.waves[slot.index()] = *record;
            banks.slot_of[wave][Pool::SoundEffects.index()] = Some(slot);
        }
        banks
    }

    /// Made-up pool limits, as the unit tests of `bt_assets::sound` use.
    fn test_limits() -> PoolLimits {
        PoolLimits::from_words([50, 0], [WAVE_SLOTS as i32, 50]).unwrap()
    }

    #[derive(Default)]
    struct Recorder {
        calls: Vec<String>,
        grant: bool,
    }

    impl Synthesizer for Recorder {
        fn add_client(&mut self) -> ClientId {
            self.calls.push("add".into());
            ClientId(7)
        }
        fn fx_bus_count(&self) -> i32 {
            2
        }
        fn allocate_voice(&mut self, voice: VoiceId, _: VoiceConfig) -> bool {
            self.calls.push(format!("allocate {}", voice.index));
            self.grant
        }
        fn start_voice(&mut self, voice: VoiceId, start: VoiceStart) {
            self.calls
                .push(format!("start {} {}", voice.index, start.volume));
        }
        fn set_volume(&mut self, voice: VoiceId, volume: i16, ramp: i32) {
            self.calls
                .push(format!("volume {} {volume} {ramp}", voice.index));
        }
        fn set_pan(&mut self, voice: VoiceId, pan: u8) {
            self.calls.push(format!("pan {} {pan}", voice.index));
        }
        fn set_pitch(&mut self, voice: VoiceId, _: f32) {
            self.calls.push(format!("pitch {}", voice.index));
        }
        fn set_fx_mix(&mut self, voice: VoiceId, mix: u8) {
            self.calls.push(format!("mix {} {mix}", voice.index));
        }
        fn set_fx_bus(&mut self, voice: VoiceId, bus: i16) {
            self.calls.push(format!("bus {} {bus}", voice.index));
        }
        fn stop_voice(&mut self, voice: VoiceId) {
            self.calls.push(format!("stop {}", voice.index));
        }
        fn free_voice(&mut self, voice: VoiceId) {
            self.calls.push(format!("free {}", voice.index));
        }
        // The operations of the sequence player: the sound player calls
        // none of them.
        fn set_priority(&mut self, _: VoiceId, _: i16) {
            unreachable!("the sound player sets no priority");
        }
        fn set_filter_enabled(&mut self, _: VoiceId, _: u8) {
            unreachable!("the sound player has no filter");
        }
        fn set_filter_frequency(&mut self, _: VoiceId, _: f32) {
            unreachable!("the sound player has no filter");
        }
        fn set_delay(&mut self, _: VoiceId, _: u8) {
            unreachable!("the sound player sets no delay");
        }
        fn set_fx_parameter(&mut self, _: u8, _: i16, _: i32) {
            unreachable!("the sound player sets no effect parameter");
        }
        fn set_fx_filter_parameter(&mut self, _: u8, _: u8, _: i32) {
            unreachable!("the sound player sets no effect parameter");
        }
        fn samples_left(&self, _: ClientId) -> i32 {
            unreachable!("the sound player does not read the frame position");
        }
    }

    #[derive(Default)]
    struct Cells(Vec<Option<SoundId>>);

    impl SoundHandles for Cells {
        fn get(&self, handle: HandleId) -> Option<SoundId> {
            self.0[handle.0 as usize]
        }
        fn set(&mut self, handle: HandleId, sound: Option<SoundId>) {
            self.0[handle.0 as usize] = sound;
        }
    }

    /// A definition: attack and release of 1000 microseconds, a decay of
    /// `decay`, full volumes, key 60, centre pan.
    fn record(decay: i32, next_id: u8, flags: u8) -> WaveRecord {
        let mut bytes = [0u8; WAVE_RECORD_SIZE];
        bytes[0x0..0x4].copy_from_slice(&1000i32.to_be_bytes());
        bytes[0x4..0x8].copy_from_slice(&decay.to_be_bytes());
        bytes[0x8..0xC].copy_from_slice(&1000i32.to_be_bytes());
        bytes[0xC] = 127;
        bytes[0xD] = 100;
        bytes[0x10] = next_id;
        bytes[0x13] = flags;
        bytes[0x14] = 60;
        bytes[0xD4] = 0x40;
        bytes[0xD5] = 127;
        WaveRecord::from_bytes(bytes)
    }

    fn player(synth: &mut Recorder) -> SoundPlayer {
        let config = PlayerConfig {
            sound_count: 4,
            event_count: 16,
            max_voices: 2,
            group_count: 32,
        };
        SoundPlayer::new(&config, synth)
    }

    fn params() -> PlayParams {
        PlayParams {
            volume: 0x7FFF,
            pan: 0x40,
            pitch: 1.0,
            fx_mix: 0,
            fx_bus: 0,
        }
    }

    #[test]
    fn a_new_player_has_its_timer_as_the_current_event() {
        let mut synth = Recorder::default();
        let player = player(&mut synth);
        assert_eq!(synth.calls, ["add"]);
        assert_eq!(player.client, ClientId(7));
        assert_eq!(player.current_event.kind, SoundEventKind::TIMER);
        assert_eq!(player.next_delta, UPDATE_INTERVAL);
        assert_eq!(player.count_lists().free, 4);
        assert_eq!(player.group_volume(31), 0x7FFF);
    }

    #[test]
    fn a_sound_plays_through_its_envelope_and_frees_its_state() {
        let mut synth = Recorder {
            grant: true,
            ..Recorder::default()
        };
        let mut player = player(&mut synth);
        let mut banks = banks_with(&[record(2000, 0, 0)]);
        let mut cells = Cells(vec![None]);
        let sound = player
            .play(
                &mut banks,
                &NoRom,
                &FRAMES,
                &mut cells,
                1,
                params(),
                Some(HandleId(0)),
            )
            .unwrap();
        assert_eq!(cells.0[0], Some(sound));
        assert_eq!(banks.refcount[47], 1);
        assert_eq!(player.phase(sound), Phase::Starting);

        let mut ctx = Context {
            synth: &mut synth,
            handles: &mut cells,
            banks: &mut banks,
            rom: &NoRom,
            frames: &FRAMES,
        };
        // The play event is due after one microsecond, the attack ends 1000
        // later, the decay 2000 after that, the release 1000 after that.
        let mut elapsed = 0;
        while player.phase(sound) != Phase::Free {
            elapsed += player.run(&mut ctx);
            assert!(elapsed < 100_000);
        }
        assert_eq!(
            synth.calls,
            [
                "add",
                "allocate 0",
                "start 0 32765",
                "volume 0 25799 2000",
                "volume 0 0 1000",
                "stop 0",
                "free 0"
            ]
        );
        assert_eq!(cells.0[0], None);
        assert_eq!(banks.refcount[47], 0);
        assert_eq!(player.active_voices, 0);
        assert_eq!(player.count_lists().free, 4);
    }

    #[test]
    fn a_chain_is_reached_through_its_last_state() {
        let mut synth = Recorder::default();
        let mut player = player(&mut synth);
        let mut banks = banks_with(&[record(-1, 2, 0), record(-1, 0, 0)]);
        let mut cells = Cells::default();
        let last = player
            .play(&mut banks, &NoRom, &FRAMES, &mut cells, 1, params(), None)
            .unwrap();
        assert_eq!(last, SoundId(1));
        assert_eq!(
            player.states[1].flags,
            SoundFlags::LAST_OF_CHAIN | SoundFlags::SUSTAINED
        );
        assert_eq!(player.states[0].flags, SoundFlags::SUSTAINED);
        assert_eq!(player.states[0].priority, 0x41);

        // A volume event for the last state reaches both.
        player.current_event = SoundEvent {
            kind: SoundEventKind::SET_VOLUME,
            sound: Some(last),
            data: 0x1234,
        };
        let mut ctx = Context {
            synth: &mut synth,
            handles: &mut cells,
            banks: &mut banks,
            rom: &NoRom,
            frames: &FRAMES,
        };
        player.handle_event(&mut ctx);
        assert_eq!(player.states[0].volume, 0x1234);
        assert_eq!(player.states[1].volume, 0x1234);

        // A stop frees both (they have no voice yet), and their events.
        player.current_event = SoundEvent {
            kind: SoundEventKind::STOP,
            sound: Some(last),
            data: 0,
        };
        player.handle_event(&mut ctx);
        assert_eq!(player.count_lists().playing, 0);
        assert_eq!(player.count_lists().free, 4);
        assert!(player.queue.is_empty());
    }

    #[test]
    fn a_sound_without_a_voice_at_the_limit_interrupts_the_oldest() {
        let mut synth = Recorder::default();
        let mut player = player(&mut synth);
        player.max_voices = 1;
        let mut banks = banks_with(&[record(2000, 0, 0)]);
        let mut cells = Cells::default();
        let old = player
            .play(&mut banks, &NoRom, &FRAMES, &mut cells, 1, params(), None)
            .unwrap();
        player.states[old.0].flags.insert(SoundFlags::HAS_VOICE);
        player.states[old.0].phase = Phase::Playing;
        player.active_voices = 1;
        let new = player
            .play(&mut banks, &NoRom, &FRAMES, &mut cells, 1, params(), None)
            .unwrap();
        player.states[new.0].retries = 0;
        player.current_event = SoundEvent {
            kind: SoundEventKind::PLAY,
            sound: Some(new),
            data: 0,
        };
        let mut ctx = Context {
            synth: &mut synth,
            handles: &mut cells,
            banks: &mut banks,
            rom: &NoRom,
            frames: &FRAMES,
        };
        player.handle_event(&mut ctx);
        assert_eq!(synth.calls, ["add", "volume 0 0 1000"]);
        assert_eq!(player.phase(old), Phase::Stolen);
        assert_eq!(player.states[new.0].retries, START_RETRIES);
    }

    #[test]
    #[should_panic(expected = "ran empty")]
    fn a_queue_without_items_stops_the_handler() {
        let mut synth = Recorder::default();
        let config = PlayerConfig {
            sound_count: 1,
            event_count: 0,
            max_voices: 1,
            group_count: 1,
        };
        let mut player = SoundPlayer::new(&config, &mut synth);
        player.current_event.kind = SoundEventKind::TIMER;
        let mut banks = SoundBanks::new(test_limits());
        let mut cells = Cells::default();
        let mut ctx = Context {
            synth: &mut synth,
            handles: &mut cells,
            banks: &mut banks,
            rom: &NoRom,
            frames: &FRAMES,
        };
        player.run(&mut ctx);
    }
}
