//! The music: six sequence-player slots that load, start, stop, switch and
//! fade tracks, the track manager on top of them, the zone music layer and
//! the level themes.
//!
//! # What is ported
//!
//! One [`Music`] value owns the state of five translation units of the
//! original (decomp `dd255b2`) and one overlay. The functions are grouped by
//! what they do, not by the TU they came from (R-3.4):
//!
//! | Original | Rust |
//! |---|---|
//! | `core1/1E2E730.c`, the six slots | [`slots`]: [`Music`]'s methods on [`MusicSlot`] |
//! | `core1/1E2F380.c`, the music part (the channel mask and the tempo ramp) | [`slots`]: the same methods |
//! | `core2/1ED4E30.c`, the track manager | [`tracks`] |
//! | `core2/1EA0AA0.c`, the zone music layer | [`zone`] |
//! | `core2/1ED68A0.c`, the theme controller | [`theme`] |
//! | `core2/1ED68A0.c`, the ambient sound sources | [`ambient`] |
//! | `overlays/co/themedll.c`, the level theme, and the four functions of `core2/1ED68A0.c` that call it | [`level_theme`] |
//!
//! The rumble part of `core1/1E2F380.c` is `bt_input::controller` (ported),
//! the environment-marker functions of `core2/1EA0AA0.c` go to
//! `bt_game::world::manager`, and `func_800FF060` of `core2/1ED68A0.c` is
//! `bt_core::math::motion`.
//!
//! What a submodule ports is listed in its own module documentation. This
//! file holds the state and the interfaces the submodules share.
//!
//! # State: which original global became which field
//!
//! | Original | Rust |
//! |---|---|
//! | `D_80079FA0` (six slots of 0x274 bytes) | [`Music::slots`], a [`MusicSlot`] each |
//! | `D_8007AE58` (the player configuration) | no field: [`SequencePlayerConfig`](crate::engine::seqplayer::SequencePlayerConfig) is built where the players are made |
//! | `D_8007AE78` (the number of tracks) | [`Music::track_count`] |
//! | `D_8007AE80` (the level a channel returns to) | [`Music::channel_levels`] |
//! | `D_8007AEA0`, `D_8007AEB8` (tempo target and step per slot) | [`Music::tempo_target`], [`Music::tempo_step`] |
//! | `D_8007AED0` (the channels that were audible) | [`Music::audible_channels`] |
//! | `D_8007AEE8` (rewrite every channel) | [`Music::refresh_channels`] |
//! | `D_8003F600` (the default volume of each track), `D_80041720` | [`MusicTables`], ROM content the caller reads |
//! | `D_8007EA40` to `D_8007EA50` (the oscillators and note lengths the six players share) | [`Music::oscillators`], [`Music::note_lengths`] |
//! | `D_801357D0` (the track manager's six slots), `D_801359B0` to `D_801359B8`, `D_80123E40` | [`Music::tracks`], [`Music::fades_pending`], [`Music::paused`], [`Music::default_pair`], [`Music::tracks_ready`] |
//! | `D_801359C0` and the globals after it (the theme) | [`Music::theme`] |
//! | `D_8012760C` (the zone layer), `D_8011A910` (its tracks) | [`Music::zone`], [`MusicTables::zone_tracks`] |
//!
//! # The two modules: music and sound effects
//!
//! `bt_audio::music` and `bt_audio::sfx` call each other; each call is real
//! on the Rust side.
//!
//! - **The music calls the sound sources** in one place, the ambient sources
//!   of the level theme ([`ambient`]): [`Music::set_ambient_source`] and
//!   [`Music::end_level_theme`] take the [`SoundSources`](crate::sfx::SoundSources)
//!   and their [`Context`](crate::sfx::Context) as arguments and call their
//!   methods. There is no trait in between.
//! - **The sound sources call the music** in four places, which the sources'
//!   environment answers through [`MusicRequests`]
//!   (duck, restore, stop all, unload). [`MusicLink`] implements that trait
//!   for a [`Music`] and its environment; the trait stays, because the sound
//!   sources do not own the music, and the game's environment for them holds
//!   the link.
//! - **A call from the music through the sources back into the music** cannot
//!   be answered by a link to the same [`Music`]: it is borrowed for the whole
//!   call. The ambient sources the theme starts do not duck the music; one that
//!   the state names from before might. [`Music::set_ambient_source`] and
//!   [`Music::end_level_theme`] never touch the duck counters themselves, so
//!   the world can give the sources an environment whose link goes to the duck
//!   state apart from the music (the oracle does: a second music that carries
//!   the duck state of the case). That the game's world must be able to split
//!   the duck state from the [`Music`], or defer the requests, is an open
//!   question (Q-6 of the report).
//!
//! # Equivalence decisions
//!
//! - **The slots are typed.** The original reaches a slot's fields by
//!   byte offset (0x274 per slot, the flags at +2 to +5, the player at
//!   +0x1E0, the track at +0x26C and +0x26E). [`MusicSlot`] has a field for
//!   each, and the player owns its sequence struct (+8) as
//!   [`SequencePlayer::sequence`] does everywhere.
//! - **The audio thread is an interface.** The original starts a track by
//!   posting events to the player and, where it must wait for the player to
//!   have stopped, reads the clock in a loop until the audio thread has set
//!   the player's state to 0. The port keeps the loop and the clock reads
//!   ([`MusicEnvironment::clock`]); the environment's clock gets the slots,
//!   so that the audio thread can run inside it and stop the players, which
//!   is where the loop ends.
//! - **The asset cache is an interface.** The original gets the compact
//!   sequences of the tracks from the asset cache (`bt_assets::cache`) by
//!   asset id (0x1DDD plus the track). The cache needs the heap, the stream
//!   loader and the slot table, a world of its own that is verified on its
//!   own; the music asks for what it needs through [`MusicEnvironment`]
//!   (the methods named after the cache's functions), so that the oracle
//!   can put the sequence of a track into the case.
//! - **The player's messages to the game** ([`GameMessages`]) are not used
//!   by any function of the music: nothing here sets
//!   [`SequencePlayer::sends_messages`]; the answer to Q-5 of layer B is
//!   that they are dead for the music (the sound player of `bt_audio::sfx`
//!   does not use them either; a message queue is never given to a player).
//!
//! [`GameMessages`]: crate::engine::seqplayer::GameMessages

pub mod ambient;
pub mod level_theme;
pub mod slots;
pub mod theme;
pub mod tracks;
pub mod zone;

use crate::engine::seqplayer::{NoteLengths, OscillatorPool, SequencePlayer};
use crate::sfx::MusicRequests;

/// The number of sequence-player slots: the original's loops run to six.
pub const SLOT_COUNT: usize = 6;

/// The asset id of track 0; track `n` is asset `FIRST_TRACK_ASSET + n`.
pub const FIRST_TRACK_ASSET: i32 = 0x1DDD;

/// The channels (tracks of a compact sequence) of a player: the original's
/// per-slot tables hold 32.
pub const CHANNELS: usize = 32;

/// ROM content the music reads: initialised data of the original, which the
/// caller reads from the ROM (R-1.1) and hands over.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MusicTables {
    /// The volume a track starts at, indexed by track (`D_8003F600`, 168
    /// entries in the original; the last seven are 0).
    pub track_volumes: Vec<u16>,
    /// The number of microseconds in a second as the original keeps it, a
    /// `float` constant in the data of `core1/1E2F380.c` (`D_80041720`): the
    /// factor that turns the seconds of a channel fade into microseconds.
    pub microseconds_per_second: f32,
    /// The tracks that set a progress flag when they are heard
    /// (`D_80123DE0`, 48 entries): the flag `0x53E + n` belongs to the track
    /// at index `n`.
    pub progress_tracks: Vec<i16>,
    /// The track of each zone state (`D_8011A910`, 16 halfwords).
    pub zone_tracks: Vec<i16>,
    /// The theme's table of track variations (`D_80123E84`, 19 entries of 12
    /// bytes).
    pub theme_entries: Vec<theme::ThemeEntry>,
    /// The volume each category of duck limits the music to
    /// (`D_801242DC`, 14 words).
    pub duck_volumes: Vec<i32>,
    /// The fade time of each category of duck, and the time the fade out of
    /// the ducks takes to be applied (`D_80124314`, pairs of floats).
    pub duck_fades: Vec<[f32; 2]>,
    /// The ambient sounds the theme can start (`D_80123E64`, 4 records of 8
    /// bytes); sound number `n` of the theme is record `n - 1`.
    pub ambient_sounds: Vec<ambient::AmbientSound>,
    /// The tables of the overlay `overlays/co/themedll.c`: the theme of each
    /// map.
    pub level_theme: level_theme::LevelThemeTables,
}

/// One of the six slots (0x274 bytes in the original): a player, the track
/// it plays, and the flags of the change that is waiting for it.
#[derive(Debug, Clone, PartialEq)]
pub struct MusicSlot {
    /// The volume the slot asks the player for (+0x0): the default volume of
    /// the track when it is queued, 0 while the slot is muted.
    pub volume: i16,
    /// A change waits for the per-frame update (+0x2): to stop the player,
    /// to play it again, or to switch to [`MusicSlot::pending_track`].
    pub change_pending: bool,
    /// The slot is muted (+0x3): its player has been told to stop but the
    /// track stays loaded (`track` is kept), and the next volume above 0
    /// plays it again.
    pub muted: bool,
    /// Frames the update waits before it acts again (+0x4).
    pub settle_frames: u8,
    /// Holds the update off for one frame (+0x5).
    pub hold: bool,
    /// The sequence player and its sequence struct (+0x8 and +0x1E0).
    pub player: SequencePlayer,
    /// The track the slot has loaded, or -1 (+0x26C).
    pub track: i16,
    /// The track the update switches to, or -1 (+0x26E).
    pub pending_track: i16,
}

/// What the music needs from the rest of the game: the asset cache, the
/// audio thread (module documentation).
///
/// The methods stand for functions of other modules; they carry no
/// `#[doc(alias)]` (porting guide §5), and the doc names the original's
/// function.
pub trait MusicEnvironment {
    /// The type of asset `id` in the asset table. The original's
    /// `func_800D738C`; `bt_assets::cache::AssetCache::table_type` is its
    /// Rust counterpart.
    fn asset_type(&mut self, id: i32) -> u32;

    /// Whether the cache has an entry for the asset. The original's
    /// `func_800D73CC`, `AssetCache::aged.contains`.
    fn asset_is_cached(&mut self, id: i32) -> bool;

    /// Makes the next load a map asset. The original's `func_800D5B24`.
    fn mark_next_load_as_map_asset(&mut self);

    /// The bytes of the asset, loaded into the cache if they are not there.
    /// The original's `func_800D674C`, which hands out a pointer into the
    /// cache; `None` where it hands out NULL (the cache is full).
    fn load_asset(&mut self, id: i32) -> Option<Vec<u8>>;

    /// Counts a holder of the asset asked for last. The original's
    /// `func_800D70D0(1)`.
    fn hold_last_asset(&mut self);

    /// Pins the asset asked for last. The original's `func_800D71F4(1)`.
    fn pin_last_asset(&mut self);

    /// Takes the pin of the asset away. The original's `func_800D721C(id, 0)`.
    fn unpin_asset(&mut self, id: i32);

    /// Takes the holder of the asset away. The original's `func_800D70F8(id, 0)`.
    fn release_asset(&mut self, id: i32);

    /// Evicts the asset unless something holds it. The original's
    /// `func_800D6CEC`.
    fn evict_asset(&mut self, id: i32);

    /// Sets a progress flag of the game. The original's `func_800DA544`.
    fn set_progress_flag(&mut self, flag: i32);

    /// Whether a progress flag of the game is set. The original's
    /// `func_800DA298`, which returns 0 or 1.
    fn progress_flag(&mut self, flag: i32) -> bool;

    /// Clears a progress flag of the game and tells whether it was set. The
    /// original's `func_800DA9E4(flag, 0)`, which returns 0 or 1.
    fn take_progress_flag(&mut self, flag: i32) -> bool;

    /// The map the game is on. The original's `func_800EA05C`.
    fn current_map(&mut self) -> i32;

    /// The game's mode byte (`D_8012762C`), which the theme reads: 0xD is
    /// the mode in which a duck request of 0 counts in category 7.
    fn game_mode(&mut self) -> u8;

    /// The system clock. The original's `osGetTime`, which it calls where it
    /// waits for the audio thread: reads it once and then in a loop while a
    /// player's state is not 0. The audio thread runs between the reads, so
    /// the environment gets the slots and may let the players run in the
    /// call; the port's loops end when it has stopped them.
    fn clock(&mut self, slots: &mut [MusicSlot; SLOT_COUNT]) -> u64;
}

/// The music: the six slots and everything the music keeps around them.
#[derive(Debug, Clone, PartialEq)]
pub struct Music {
    /// The six slots.
    pub slots: [MusicSlot; SLOT_COUNT],
    /// The number of tracks the asset table holds (`D_8007AE78`).
    pub track_count: u16,
    /// The level a channel returns to when it is switched on again; 0xFF
    /// (`D_8007AE80`).
    pub channel_levels: [u8; CHANNELS],
    /// The tempo a slot ramps to, or -1 (`D_8007AEA0`).
    pub tempo_target: [i32; SLOT_COUNT],
    /// The tempo change per update of a slot's ramp (`D_8007AEB8`).
    pub tempo_step: [i32; SLOT_COUNT],
    /// The channels of a slot that were audible at the last change
    /// (`D_8007AED0`).
    pub audible_channels: [u32; SLOT_COUNT],
    /// The next change of a slot's channel mask writes every channel
    /// (`D_8007AEE8`).
    pub refresh_channels: [bool; SLOT_COUNT],
    /// The track manager's slots (`D_801357D0`).
    pub tracks: [tracks::TrackSlot; SLOT_COUNT],
    /// Some fade of a track still has to be stepped (`D_801359B0`).
    pub fades_pending: bool,
    /// The game is paused, as the last update saw it (`D_801359B1`).
    pub paused: bool,
    /// The pair a new track slot starts with (`D_801359B4`, `D_801359B8`).
    pub default_pair: [f32; 2],
    /// The track manager is up (`D_80123E40`).
    pub tracks_ready: bool,
    /// The level's music theme.
    pub theme: theme::ThemeState,
    /// The zone music layer (`D_8012760C`).
    pub zone: zone::ZoneState,
    /// The ROM content.
    pub tables: MusicTables,
    /// The oscillators the six players share.
    pub oscillators: OscillatorPool,
    /// The lengths of the last notes of the six players' channels.
    pub note_lengths: NoteLengths,
}

/// The music as the sound sources see it: the four requests of
/// [`MusicRequests`], carried out by a [`Music`] and its environment. The
/// game's environment for the sound sources hands out a link to its music
/// where the sources ask for it (module documentation, "The two modules").
pub struct MusicLink<'a> {
    /// The music.
    pub music: &'a mut Music,
    /// What the music asks the rest of the game for.
    pub env: &'a mut dyn MusicEnvironment,
}

impl MusicRequests for MusicLink<'_> {
    /// [`Music::add_duck`] (`func_800FEC60`).
    fn duck_music(&mut self, request: i32) {
        self.music.add_duck(self.env, request as u32);
    }

    /// [`Music::remove_duck`] (`func_800FECB8`).
    fn restore_music(&mut self, request: i32) {
        self.music.remove_duck(self.env, request as u32);
    }

    /// [`Music::stop_all`] (`func_80017244`).
    fn stop_all_music(&mut self) {
        self.music.stop_all(self.env);
    }

    /// [`Music::unload_unused_tracks`] (`func_80016E7C`).
    fn unload_unused_music(&mut self) {
        self.music.unload_unused_tracks(self.env);
    }
}
