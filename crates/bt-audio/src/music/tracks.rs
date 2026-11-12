//! The track manager: six track slots with fades, volume requests per owner,
//! and the play and stop calls of the game.
//!
//! # What is ported
//!
//! From `core2/1ED4E30.c` (decomp `dd255b2`), 45 of its 47 functions:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800FB540`, `func_800FB5BC` | [`Music::mark_track_heard`], [`Music::clear_track_heard`] |
//! | `func_800FB5F8` | [`Music::track_slot_for`] |
//! | `func_800FB650`, `func_800FB6C0` | [`Music::reset_requests`] |
//! | `func_800FB6E0` | [`Music::reset_track_slot`] |
//! | `func_800FB774` | [`Music::stop_track_slot`] |
//! | `func_800FB808`, `func_800FB908` | [`Music::start_tracks`], [`Music::shut_down_tracks`] |
//! | `func_800FBEC8`, `func_800FBF9C` | [`Music::lowest_request`], [`Music::add_volume_request`] |
//! | `func_800FC124`, `func_800FC1A8` | [`Music::play_dedicated_track`], [`Music::stop_dedicated_track`] |
//! | `func_800FC1CC` | [`Music::fade_all_but_dedicated`] |
//! | `func_800FC240`, `func_800FC348` | [`Music::fade_non_theme_tracks`] |
//! | `func_800FC2C4` | [`Music::fade_unmarked_tracks`] |
//! | `func_800FC3D8`, `func_800FC4B0` | [`fade_step`], [`Music::fade_step_of_track`] |
//! | `func_800FC508`, `func_800FC618`, `func_800FC63C`, `func_800FC660`, `func_800FC688` | [`Music::start_track_at`] |
//! | `func_800FC6B0` | [`Music::start_track_if_free`] |
//! | `func_800FC74C`, `func_800FC788` | [`Music::stop_track`], [`Music::set_keep_mark`] |
//! | `func_800FC7C4`, `func_800FC81C`, `func_800FC884` | [`Music::stop_all_tracks`], [`Music::stop_non_theme_tracks`], [`Music::stop_unmarked_tracks`] |
//! | `func_800FC8EC`, `func_800FC934`, `func_800FC97C` | [`Music::reset_pairs`], [`Music::set_normal_pair`], [`Music::set_paused_pair`] |
//! | `func_800FC9B4` | [`Music::set_default_pair`] |
//! | `func_800FCA90` | [`Music::stop_track_at_zero`] |
//! | `func_800FCAE0`, `func_800FCB00`, `func_800FCB54`, `func_800FCB9C` | [`Music::fade_track`] |
//! | `func_800FCCD4`, `func_800FCD14` | [`Music::is_track_playing`], [`Music::set_track_tempo`] |
//! | `func_800FCDB4` | [`Music::track_channel_mask`] |
//! | `func_800FCDE0`, `func_800FCED0` | [`Music::set_track_channels`], [`Music::ramp_track_tempo`] |
//! | `func_800FCF50` | [`Music::track_progress_flag`] |
//!
//! Deferred: `func_800FB968`, the per-frame update, which calls the theme
//! controller's per-frame update (`func_800FDC58` of `core2/1ED68A0.c`).
//! Dropped: `func_800FCD5C`, which defragments the slots' request lists
//! (ARCHITECTURE §5, the lists are owned values here).
//!
//! # Equivalence decisions
//!
//! - **Merged wrappers** (porting guide §6.7). `func_800FC508` and its four
//!   thin wrappers are one method with the wrappers' constants as arguments,
//!   likewise `func_800FCB9C` and its three wrappers (`func_800FCB54` takes
//!   a delay and ignores it), and `func_800FC240` is `func_800FC348` with
//!   the owner 1. Each original stays in the specification and is compared
//!   against that one method.
//! - **Missing arguments (D).** Several functions are declared without
//!   parameters (`func_800FCDB4`, `func_800FC8EC`, `func_800FC4B0`'s call of
//!   `func_800FB5F8`, ...) and pass on the track number their caller left in
//!   `$a0` to the slot search. The port passes it explicitly.
//! - **A request number is an owner.** `func_800FCB00` and its siblings take
//!   the address of a request number inside the slot (`slot + 0x3C + 4 *
//!   owner`); the port takes the owner (0 to 4) and panics for another,
//!   where the original would write into the next slot (G, latent: the
//!   callers pass 0 or 1).
//! - **The two nibbles of the byte at +0x30.** The high nibble is a mark that
//!   keeps a track out of the bulk fades and stops
//!   ([`TrackSlot::keep_mark`]); the low nibble says that the track's normal
//!   pair was set by the game ([`TrackSlot::custom_pair`], a `bool`: the
//!   game writes 0 and 1, and the original only tests it against 0). The
//!   decomp declares them as bitfields named for neither.
//! - **Defaults as `Option`s.** The original passes -1 for "the track's
//!   default volume" and "the slot's volume", and a negative volume for "take
//!   my request away". Where a caller passes the -1 as a constant, the port
//!   takes an `Option` ([`Music::start_track_at`],
//!   [`Music::fade_step_of_track`]'s current volume) or a [`VolumeChange`]
//!   ([`Music::add_volume_request`]). The target of [`fade_step`] keeps the
//!   -1: its callers pass a volume they computed, which the original also
//!   reads as the default when it comes out as -1.
//! - **Heard tracks and the progress flags** are the game's: the port
//!   asks the environment ([`MusicEnvironment::set_progress_flag`],
//!   [`MusicEnvironment::progress_flag`]); which track sets which flag is
//!   ROM content ([`MusicTables::progress_tracks`]).

use bt_core::collections::FreeListPool;
use bt_core::math::float::truncate_to_i32;

use super::{Music, MusicEnvironment, MusicTables, SLOT_COUNT};
use crate::engine::seqplayer::PlayerState;

/// The first progress flag a heard track sets: flag `FIRST_PROGRESS_FLAG + n`
/// belongs to the track at index `n` of the progress table.
pub const FIRST_PROGRESS_FLAG: i32 = 0x53E;

/// The number of entries of the progress table.
pub const PROGRESS_TRACKS: usize = 0x30;

/// The slot the dedicated track (`func_800FC124`) plays in.
pub const DEDICATED_SLOT: usize = SLOT_COUNT - 1;

/// The number of owners that can hold a volume request on a track.
pub const REQUEST_OWNERS: usize = 5;

/// The capacity of a slot's list of volume requests.
const REQUEST_CAPACITY: i32 = 4;

/// What [`fade_step`] returns for a fade of no time: the largest step.
pub const INSTANT_STEP: i32 = 0x7FFF;

/// The volume a request list starts the search for the lowest at.
const NO_VOLUME: i32 = 0x7FFF;

/// The step the search for the lowest request starts at.
const NO_STEP: i32 = 0x4000_0000;

/// The frames a second the fade steps are counted in.
const FADE_FRAMES_PER_SECOND: f32 = 30.0;

/// The target volume of [`fade_step`] that stands for the track's default
/// volume.
pub const DEFAULT_VOLUME: i32 = -1;

/// What an owner asks of a track's volume ([`Music::add_volume_request`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeChange {
    /// A request for this volume, new or in place of the owner's last one.
    Set(i32),
    /// The owner's request goes. An owner that holds none asks instead for
    /// the higher of the track's default volume and the list's first
    /// request.
    Remove,
}

impl VolumeChange {
    /// The original's argument: a negative volume takes the request away.
    pub fn from_volume(volume: i32) -> Self {
        if volume < 0 {
            Self::Remove
        } else {
            Self::Set(volume)
        }
    }
}

/// A volume request on a track: the volume and the step of its fade (the
/// original's `R_FB650`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VolumeRequest {
    /// The volume asked for.
    pub volume: i32,
    /// The step of the fade towards it.
    pub step: i32,
}

/// One slot of the track manager (0x50 bytes in the original, `D_801357D0`).
/// The default is the zeroed `.bss` the game starts with.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TrackSlot {
    /// Seconds the fade waits before it starts (+0x0).
    pub delay: f32,
    /// Seconds since the track was started or last asked for (+0x4).
    pub elapsed: f32,
    /// The pair of values the track's tempo and effect mix move to while
    /// the game runs (+0x8, +0xC).
    pub normal: [f32; 2],
    /// The same pair while the game is paused (+0x10, +0x14).
    pub paused: [f32; 2],
    /// The pair as it is now (+0x18, +0x1C).
    pub current: [f32; 2],
    /// The track's volume (+0x20).
    pub volume: i32,
    /// The volume the fade moves to (+0x24).
    pub target: i32,
    /// The track the slot plays, or -1 (+0x28).
    pub track: i16,
    /// The step of the fade; below 0 a fade out (+0x2A).
    pub step: i16,
    /// The channels of the track that are switched on (+0x2C).
    pub mask: u32,
    /// The high nibble of the byte at +0x30: a mark other than 0 keeps the
    /// track out of the bulk fade and stop of the unmarked tracks.
    pub keep_mark: u8,
    /// The low nibble of the byte at +0x30: the game has set the track's
    /// normal pair ([`Music::set_normal_pair`]).
    pub custom_pair: bool,
    /// The track stops when its fade reaches 0 (+0x31).
    pub stop_at_zero: bool,
    /// Whether the channel mask of [`Music::set_track_channels`] has been
    /// applied to the slot's player (+0x32).
    pub mask_applied: bool,
    /// The track has been heard (+0x33).
    pub heard: bool,
    /// The slot's player is muted (+0x34).
    pub muted: bool,
    /// The requests for the track's volume (+0x38).
    pub requests: FreeListPool<VolumeRequest>,
    /// Five words at +0x3C: the number of the request each owner holds, or
    /// 0 for none.
    pub request_numbers: [i32; REQUEST_OWNERS],
}

/// How many steps a fade of `seconds` from `current` to `target` takes per
/// frame, or [`INSTANT_STEP`] for no time and 1 for no distance. A target of
/// [`DEFAULT_VOLUME`] stands for the track's default volume, which the caller
/// looks up (`default_volume`).
///
/// # Panics
///
/// Where the conversion of the steps stops the console.
#[doc(alias = "func_800FC3D8")]
pub fn fade_step(default_volume: u16, current: i32, target: i32, seconds: f32) -> i32 {
    if seconds == 0.0 {
        return INSTANT_STEP;
    }
    let target = if target == DEFAULT_VOLUME {
        i32::from(default_volume)
    } else {
        target
    };
    if current == target {
        return 1;
    }
    let steps = truncate_to_i32(
        (current.wrapping_sub(target)) as f32 / (seconds * FADE_FRAMES_PER_SECOND) + 1.0,
    );
    if steps < 0 {
        steps.wrapping_neg()
    } else if steps == 0 {
        1
    } else {
        steps
    }
}

impl MusicTables {
    /// Whether `track` is one of the tracks that set a progress flag when
    /// they are heard, and which: the index of the track in the table.
    fn progress_index(&self, track: i32) -> Option<usize> {
        self.progress_tracks
            .iter()
            .take(PROGRESS_TRACKS)
            .position(|&entry| i32::from(entry) == track)
    }
}

impl Music {
    /// The track the slot plays, if it plays one (a track of 0 or more).
    fn playing_track(&self, slot: usize) -> Option<i32> {
        let track = i32::from(self.tracks[slot].track);
        (track >= 0).then_some(track)
    }

    /// The track manager's slot that plays `track`, else its first free one
    /// (a slot whose track is below 0), else none.
    #[doc(alias = "func_800FB5F8")]
    pub fn track_slot_for(&self, track: i32) -> Option<usize> {
        let mut free = None;
        for (index, slot) in self.tracks.iter().enumerate() {
            if track == i32::from(slot.track) {
                return Some(index);
            }
            if free.is_none() && slot.track < 0 {
                free = Some(index);
            }
        }
        free
    }

    /// The channels switched on for `track`: the mask of its slot, 0 if no
    /// slot plays it and none is free.
    ///
    /// The original, `func_800FCDB4()`, is declared without parameters and
    /// passes on the track number that its caller left in `$a0` to
    /// `func_800FB5F8`.
    #[doc(alias = "func_800FCDB4")]
    pub fn track_channel_mask(&self, track: i32) -> u32 {
        self.track_slot_for(track)
            .map_or(0, |slot| self.tracks[slot].mask)
    }

    /// Marks the slot's track as heard: asks the theme to duck for it and,
    /// for a track that has a progress flag, sets the flag. Does nothing for
    /// a track that has been heard.
    #[doc(alias = "func_800FB540")]
    pub fn mark_track_heard(&mut self, env: &mut dyn MusicEnvironment, slot: usize) {
        if self.tracks[slot].heard {
            return;
        }
        let track = i32::from(self.tracks[slot].track);
        self.add_duck_for_track(track);
        self.tracks[slot].heard = true;
        if let Some(index) = self.tables.progress_index(track) {
            env.set_progress_flag(FIRST_PROGRESS_FLAG + index as i32);
        }
    }

    /// Takes the heard mark off the slot's track and ends the duck it asked
    /// for.
    #[doc(alias = "func_800FB5BC")]
    pub fn clear_track_heard(&mut self, slot: usize) {
        if self.tracks[slot].heard {
            let track = self.tracks[slot].track;
            self.remove_duck_for_track(i32::from(track));
            self.tracks[slot].heard = false;
        }
    }

    /// Empties the slot's list of volume requests and puts one request in it
    /// (`volume`, `step`), the first slot of the list; the owners hold no
    /// request number any more.
    ///
    /// `func_800FB6C0` is the same with the volume as the step.
    #[doc(alias = "func_800FB650")]
    #[doc(alias = "func_800FB6C0")]
    pub fn reset_requests(&mut self, slot: usize, volume: i32, step: i32) {
        let entry = &mut self.tracks[slot];
        entry.requests.clear();
        entry.request_numbers = [0; REQUEST_OWNERS];
        let (_, request) = entry.requests.take_slot();
        request.volume = volume;
        request.step = step;
    }

    /// Resets a slot to its defaults: the normal and current pair the game
    /// set last ([`Music::set_default_pair`]), no track, every channel on, no
    /// stop at zero. The heard mark stays if `keep_heard` is set.
    #[doc(alias = "func_800FB6E0")]
    pub fn reset_track_slot(&mut self, slot: usize, keep_heard: bool) {
        let pair = self.default_pair;
        let entry = &mut self.tracks[slot];
        entry.delay = 0.0;
        entry.elapsed = 0.0;
        entry.normal = pair;
        entry.current = pair;
        entry.volume = 0;
        entry.target = 0;
        entry.track = -1;
        entry.step = 0;
        entry.mask = u32::MAX;
        entry.custom_pair = false;
        entry.stop_at_zero = false;
        entry.mask_applied = false;
        entry.muted = false;
        entry.paused = [0.0, 1.0];
        if !keep_heard {
            entry.heard = false;
        }
    }

    /// Stops the slot's track and resets the slot: the request list starts
    /// again from the track's default volume, the heard mark goes, the
    /// slot's music slot is given the volume and queued with track -1.
    #[doc(alias = "func_800FB774")]
    pub fn stop_track_slot(&mut self, slot: usize) {
        let default_volume = self.tables.track_volume(i32::from(self.tracks[slot].track));
        self.reset_requests(slot, i32::from(default_volume), i32::from(default_volume));
        self.clear_track_heard(slot);
        self.tracks[slot].track = -1;
        self.tracks[slot].keep_mark = 0;
        let volume = self.tracks[slot].volume as i16;
        self.set_volume(slot, volume);
        self.reset_track_slot(slot, false);
        self.queue_track(slot, -1);
    }

    /// Starts the track manager: stops what runs if it was up, gives every
    /// slot its defaults and a list of four volume requests, and resets the
    /// theme and the channel state.
    #[doc(alias = "func_800FB808")]
    pub fn start_tracks(&mut self, env: &mut dyn MusicEnvironment) {
        if self.tracks_ready {
            self.shut_down_tracks(env);
        }
        self.tracks_ready = true;
        self.default_pair = [0.0, 1.0];
        for slot in 0..SLOT_COUNT {
            // The original also clears the track, the volumes, the step and
            // the time here, which the reset sets again.
            let entry = &mut self.tracks[slot];
            entry.keep_mark = 0;
            entry.requests = FreeListPool::new(REQUEST_CAPACITY);
            entry.request_numbers = [0; REQUEST_OWNERS];
            self.reset_track_slot(slot, false);
        }
        self.reset_theme();
        self.reset_channel_state();
    }

    /// Shuts the track manager down: stops every player, gives back the
    /// tracks no slot plays, and frees the slots' lists.
    #[doc(alias = "func_800FB908")]
    pub fn shut_down_tracks(&mut self, env: &mut dyn MusicEnvironment) {
        self.stop_all(env);
        self.unload_unused_tracks(env);
        for entry in &mut self.tracks {
            entry.requests = FreeListPool::default();
        }
        self.tracks_ready = false;
    }

    /// The request of the slot's list with the lowest volume, the lowest
    /// step among equal volumes: its volume and step (`NO_VOLUME`, 0x7FFF, and
    /// `NO_STEP`, 0x40000000, for a list with no request).
    #[doc(alias = "func_800FBEC8")]
    pub fn lowest_request(&self, slot: usize) -> (i32, i32) {
        let requests = &self.tracks[slot].requests;
        let capacity = i32::from(requests.capacity());
        let mut volume = NO_VOLUME;
        let mut step = NO_STEP;
        for index in 1..capacity {
            if requests.is_element_alive(index) {
                let entry = requests.at(index);
                if entry.volume < volume || (volume == entry.volume && entry.step < step) {
                    volume = entry.volume;
                    step = entry.step;
                }
            }
        }
        (volume, step)
    }

    /// Adds, changes or removes the request of an owner on the slot's
    /// track, and returns the winning request: the volume and step of
    /// [`Music::lowest_request`], or, for a removal, the step of the request
    /// that went.
    ///
    /// The owner's request number is
    /// [`TrackSlot::request_numbers`]`[owner]`; a number whose request is no
    /// longer alive counts as none. The original takes a volume, a negative
    /// one for [`VolumeChange::Remove`] ([`VolumeChange::from_volume`]).
    ///
    /// # Panics
    ///
    /// For an owner of [`REQUEST_OWNERS`] or more (see the module
    /// documentation).
    #[doc(alias = "func_800FBF9C")]
    pub fn add_volume_request(
        &mut self,
        slot: usize,
        change: VolumeChange,
        step: i32,
        owner: usize,
    ) -> (i32, i32) {
        let number = self.tracks[slot].request_numbers[owner];
        if number != 0 && !self.tracks[slot].requests.is_element_alive(number) {
            self.tracks[slot].request_numbers[owner] = 0;
        }
        let volume = match change {
            VolumeChange::Set(volume) => volume,
            VolumeChange::Remove => {
                // Looked up before the removal, as in the original: the
                // table of default volumes may have no entry for the track.
                let first = self.tracks[slot].requests.at(1).volume;
                let default_volume =
                    i32::from(self.tables.track_volume(i32::from(self.tracks[slot].track)));
                let number = self.tracks[slot].request_numbers[owner];
                if number != 0 {
                    let removed_step = self.tracks[slot].requests.at(number).step;
                    self.tracks[slot].requests.erase(number);
                    self.tracks[slot].request_numbers[owner] = 0;
                    let (lowest, _) = self.lowest_request(slot);
                    return (lowest, removed_step);
                }
                first.max(default_volume)
            }
        };
        if self.tracks[slot].request_numbers[owner] == 0 {
            let first = *self.tracks[slot].requests.at(1);
            if first.volume < volume || (volume == first.volume && step >= first.step) {
                self.reset_requests(slot, volume, step);
            } else {
                let (number, _) = self.tracks[slot].requests.take_slot();
                self.tracks[slot].request_numbers[owner] = number;
            }
        }
        let number = self.tracks[slot].request_numbers[owner];
        if number != 0 {
            *self.tracks[slot].requests.at_mut(number) = VolumeRequest { volume, step };
        }
        self.lowest_request(slot)
    }

    /// Plays `track` in the dedicated slot (the last one) unless it plays
    /// there already.
    #[doc(alias = "func_800FC124")]
    pub fn play_dedicated_track(&mut self, track: i32) {
        let slot = DEDICATED_SLOT;
        if track != i32::from(self.tracks[slot].track) {
            self.reset_track_slot(slot, false);
            self.queue_track(slot, track);
            self.tracks[slot].track = track as i16;
            let volume = i32::from(self.tables.track_volume(track));
            self.tracks[slot].volume = volume;
            self.tracks[slot].step = 0;
            self.tracks[slot].elapsed = 0.0;
            self.reset_requests(slot, volume, volume);
        }
    }

    /// Stops the dedicated track.
    #[doc(alias = "func_800FC1A8")]
    pub fn stop_dedicated_track(&mut self) {
        self.stop_track_slot(DEDICATED_SLOT);
    }

    /// Fades every track but the dedicated one: owner 1's request for
    /// (`volume`, `step`) on each slot that plays.
    #[doc(alias = "func_800FC1CC")]
    pub fn fade_all_but_dedicated(
        &mut self,
        env: &mut dyn MusicEnvironment,
        volume: i32,
        step: i32,
    ) {
        for slot in 0..DEDICATED_SLOT {
            if let Some(track) = self.playing_track(slot) {
                self.fade_track(env, track, volume, step, 0.0, 1);
            }
        }
    }

    /// Fades every track but the dedicated one that is not a theme track
    /// ([`Music::is_theme_track`]): the request of `owner` for (`volume`,
    /// `step`).
    ///
    /// `func_800FC240` is this with owner 1.
    #[doc(alias = "func_800FC348")]
    #[doc(alias = "func_800FC240")]
    pub fn fade_non_theme_tracks(
        &mut self,
        env: &mut dyn MusicEnvironment,
        volume: i32,
        step: i32,
        owner: usize,
    ) {
        for slot in 0..DEDICATED_SLOT {
            if let Some(track) = self.playing_track(slot)
                && !self.is_theme_track(track)
            {
                self.fade_track(env, track, volume, step, 0.0, owner);
            }
        }
    }

    /// Fades every track but the dedicated one whose keep mark is 0: owner
    /// 1's request for (`volume`, `step`).
    #[doc(alias = "func_800FC2C4")]
    pub fn fade_unmarked_tracks(&mut self, env: &mut dyn MusicEnvironment, volume: i32, step: i32) {
        for slot in 0..DEDICATED_SLOT {
            if let Some(track) = self.playing_track(slot)
                && self.tracks[slot].keep_mark == 0
            {
                self.fade_track(env, track, volume, step, 0.0, 1);
            }
        }
    }

    /// The step of a fade of `track` from `current` (`None`: the volume of
    /// the track's slot; the original passes -1) to `target`, as
    /// [`fade_step`]; 0 for no current volume and no slot to take it from.
    ///
    /// # Panics
    ///
    /// Where [`fade_step`] does.
    #[doc(alias = "func_800FC4B0")]
    pub fn fade_step_of_track(
        &self,
        track: i32,
        current: Option<i32>,
        target: i32,
        seconds: f32,
    ) -> i32 {
        let current = match current {
            Some(current) => current,
            None => {
                let Some(slot) = self.track_slot_for(track) else {
                    return 0;
                };
                self.tracks[slot].volume
            }
        };
        fade_step(self.tables.track_volume(track), current, target, seconds)
    }

    /// Starts `track` in its slot, or in a free one, and sets its volume.
    ///
    /// If the slot is free, or `force` is set, the slot is reset (the heard
    /// mark stays with `force`), the track is set, the request list restarts
    /// from `base_volume` (`None`: `volume`) and the music slot is queued.
    /// The volume `None` stands for the track's default volume. Unless the
    /// slot is muted, the music slot gets the volume at once; the track is
    /// marked as heard. (The original passes -1 for `None`.)
    ///
    /// The wrappers of the original are this with constants:
    /// `func_800FC618` has `force` off and no base volume,
    /// `func_800FC63C` `force` on and none, `func_800FC660` also no volume,
    /// and `func_800FC688` the volume 1 and `force` on.
    ///
    /// The calls `func_80017764()` of the original take the track number
    /// from `$a0` (D).
    #[doc(alias = "func_800FC508")]
    #[doc(alias = "func_800FC618")]
    #[doc(alias = "func_800FC63C")]
    #[doc(alias = "func_800FC660")]
    #[doc(alias = "func_800FC688")]
    pub fn start_track_at(
        &mut self,
        env: &mut dyn MusicEnvironment,
        track: i32,
        volume: Option<i32>,
        force: bool,
        base_volume: Option<i32>,
    ) {
        let volume = volume.unwrap_or_else(|| i32::from(self.tables.track_volume(track)));
        let base_volume = base_volume.unwrap_or(volume);
        let Some(slot) = self.track_slot_for(track) else {
            return;
        };
        if self.tracks[slot].track < 0 || force {
            self.reset_track_slot(slot, force);
            let entry = &mut self.tracks[slot];
            entry.track = track as i16;
            entry.step = 0;
            entry.stop_at_zero = false;
            entry.elapsed = 0.0;
            self.reset_requests(slot, base_volume, base_volume);
            self.queue_track(slot, track);
        }
        if !self.tracks[slot].muted {
            self.set_volume(slot, volume as i16);
        }
        self.tracks[slot].volume = volume;
        self.mark_track_heard(env, slot);
    }

    /// Starts `track` at its default volume in a free slot, if it is not
    /// playing yet, and marks it as heard. Does nothing if no slot is free
    /// or plays it.
    #[doc(alias = "func_800FC6B0")]
    pub fn start_track_if_free(&mut self, env: &mut dyn MusicEnvironment, track: i32) {
        let Some(slot) = self.track_slot_for(track) else {
            return;
        };
        if self.tracks[slot].track < 0 {
            self.reset_track_slot(slot, false);
            self.tracks[slot].step = 0;
            self.tracks[slot].track = track as i16;
            self.tracks[slot].elapsed = 0.0;
            self.queue_track(slot, track);
            let volume = i32::from(self.tables.track_volume(track));
            self.tracks[slot].volume = volume;
            self.reset_requests(slot, volume, volume);
        }
        self.mark_track_heard(env, slot);
    }

    /// Stops the track if it is playing.
    #[doc(alias = "func_800FC74C")]
    pub fn stop_track(&mut self, track: i32) {
        if let Some(slot) = self.track_slot_for(track)
            && self.playing_track(slot).is_some()
        {
            self.stop_track_slot(slot);
        }
    }

    /// Sets the keep mark of the track's slot (4 bits).
    #[doc(alias = "func_800FC788")]
    pub fn set_keep_mark(&mut self, track: i32, mark: i32) {
        if let Some(slot) = self.track_slot_for(track) {
            self.tracks[slot].keep_mark = (mark & 0xF) as u8;
        }
    }

    /// Stops every track.
    #[doc(alias = "func_800FC7C4")]
    pub fn stop_all_tracks(&mut self) {
        for slot in 0..SLOT_COUNT {
            if self.playing_track(slot).is_some() {
                self.stop_track_slot(slot);
            }
        }
    }

    /// Stops every track that is not a theme track.
    #[doc(alias = "func_800FC81C")]
    pub fn stop_non_theme_tracks(&mut self) {
        for slot in 0..SLOT_COUNT {
            if let Some(track) = self.playing_track(slot)
                && !self.is_theme_track(track)
            {
                self.stop_track_slot(slot);
            }
        }
    }

    /// Stops every track whose keep mark is 0.
    #[doc(alias = "func_800FC884")]
    pub fn stop_unmarked_tracks(&mut self) {
        for slot in 0..SLOT_COUNT {
            if self.playing_track(slot).is_some() && self.tracks[slot].keep_mark == 0 {
                self.stop_track_slot(slot);
            }
        }
    }

    /// Sets the track's normal and paused pairs to their defaults, (0, 1)
    /// and (0.25, 1).
    ///
    /// The original, `func_800FC8EC()`, is declared without parameters and
    /// is called with the track number.
    #[doc(alias = "func_800FC8EC")]
    pub fn reset_pairs(&mut self, track: i32) {
        if let Some(slot) = self.track_slot_for(track) {
            let entry = &mut self.tracks[slot];
            entry.normal = [0.0, 1.0];
            entry.paused = [0.25, 1.0];
        }
    }

    /// Sets the track's normal pair and marks it as set by the game.
    #[doc(alias = "func_800FC934")]
    pub fn set_normal_pair(&mut self, track: i32, first: f32, second: f32) {
        if let Some(slot) = self.track_slot_for(track) {
            let entry = &mut self.tracks[slot];
            entry.normal = [first, second];
            entry.custom_pair = true;
        }
    }

    /// Sets the track's paused pair.
    #[doc(alias = "func_800FC97C")]
    pub fn set_paused_pair(&mut self, track: i32, first: f32, second: f32) {
        if let Some(slot) = self.track_slot_for(track) {
            self.tracks[slot].paused = [first, second];
        }
    }

    /// Sets the default pair that new slots start with, (`value`, 1) when
    /// `enable` is set and (0, 1) otherwise, and gives it to the normal pair
    /// of the first five tracks that are not theme tracks and whose normal
    /// pair the game has not set.
    #[doc(alias = "func_800FC9B4")]
    pub fn set_default_pair(&mut self, enable: bool, value: f32) {
        self.default_pair = if enable { [value, 1.0] } else { [0.0, 1.0] };
        for slot in 0..DEDICATED_SLOT {
            if let Some(track) = self.playing_track(slot)
                && !self.is_theme_track(track)
                && !self.tracks[slot].custom_pair
            {
                self.tracks[slot].normal = self.default_pair;
            }
        }
    }

    /// Stops the track once its volume is 0: at once if it is 0 or the slot
    /// is muted.
    #[doc(alias = "func_800FCA90")]
    pub fn stop_track_at_zero(&mut self, track: i32) {
        if let Some(slot) = self.track_slot_for(track) {
            self.tracks[slot].stop_at_zero = true;
            if self.tracks[slot].volume == 0 || self.tracks[slot].muted {
                self.stop_track_slot(slot);
            }
        }
    }

    /// Fades a track: the request of `owner` for `volume` with the step
    /// `step`, starting the track first if it is not playing and the volume
    /// is not 0. The track's fade waits `delay` seconds. The track is
    /// marked as heard if the winning volume is not 0, and the mark is taken
    /// away if it is.
    ///
    /// `func_800FCB00` is this with no delay, `func_800FCB54` with no delay
    /// and owner 0 (it takes a delay and ignores it), and `func_800FCAE0`
    /// the same with the volume and the step it is given.
    ///
    /// # Panics
    ///
    /// For an owner of [`REQUEST_OWNERS`] or more.
    #[doc(alias = "func_800FCB9C")]
    #[doc(alias = "func_800FCB00")]
    #[doc(alias = "func_800FCB54")]
    #[doc(alias = "func_800FCAE0")]
    pub fn fade_track(
        &mut self,
        env: &mut dyn MusicEnvironment,
        track: i32,
        volume: i32,
        step: i32,
        delay: f32,
        owner: usize,
    ) {
        let Some(slot) = self.track_slot_for(track) else {
            return;
        };
        if self.tracks[slot].track < 0 {
            if volume == 0 {
                return;
            }
            self.reset_track_slot(slot, false);
            self.queue_track(slot, track);
            self.tracks[slot].track = track as i16;
            self.tracks[slot].volume = 0;
            self.tracks[slot].elapsed = 0.0;
            self.reset_requests(slot, 0, 0);
            if !self.tracks[slot].muted {
                self.set_volume(slot, 0);
            }
        }
        let (volume, step) =
            self.add_volume_request(slot, VolumeChange::from_volume(volume), step, owner);
        let entry = &mut self.tracks[slot];
        entry.delay = delay;
        entry.step = if entry.volume < volume {
            step as i16
        } else {
            step.wrapping_neg() as i16
        };
        entry.target = volume;
        if volume != 0 {
            self.mark_track_heard(env, slot);
        } else {
            self.clear_track_heard(slot);
        }
        self.fades_pending = true;
    }

    /// Whether the track is playing: a slot has it.
    #[doc(alias = "func_800FCCD4")]
    pub fn is_track_playing(&self, track: i32) -> bool {
        match self.track_slot_for(track) {
            Some(slot) => self.tracks[slot].track != -1,
            None => false,
        }
    }

    /// Sets the tempo of the track's player ([`Music::set_tempo`]).
    #[doc(alias = "func_800FCD14")]
    pub fn set_track_tempo(&mut self, track: i32, tempo: i32) {
        if let Some(slot) = self.track_slot_for(track) {
            self.set_tempo(slot, tempo);
        }
    }

    /// Switches the channels of the track's player on and off
    /// ([`Music::set_channel_mask`]), if its slot plays the track and the
    /// player plays or is muted; remembers the mask. Returns whether the
    /// mask is applied (it is also when the slot has it already).
    #[doc(alias = "func_800FCDE0")]
    pub fn set_track_channels(&mut self, track: i32, mask: u32, seconds: f32) -> bool {
        let Some(slot) = self.track_slot_for(track) else {
            return false;
        };
        if self.tracks[slot].mask_applied && self.tracks[slot].mask == mask {
            return true;
        }
        if i32::from(self.slot_track(slot)) == track
            && (self.slots[slot].player.state == PlayerState::Playing
                || self.is_muted_and_idle(slot))
            && self.set_channel_mask(slot, mask, seconds)
        {
            self.tracks[slot].mask = mask;
            self.tracks[slot].mask_applied = true;
            return true;
        }
        self.tracks[slot].mask = mask;
        self.tracks[slot].mask_applied = false;
        false
    }

    /// Ramps the tempo of the track's player ([`Music::ramp_tempo`]) if its
    /// slot plays the track; whether the player has a sequence.
    #[doc(alias = "func_800FCED0")]
    pub fn ramp_track_tempo(&mut self, track: i32, tempo: i32, seconds: f32) -> bool {
        let Some(slot) = self.track_slot_for(track) else {
            return false;
        };
        if i32::from(self.slot_track(slot)) != track {
            return false;
        }
        self.ramp_tempo(slot, tempo, seconds)
    }

    /// The progress flag of a track: 1 if the flag of the track's entry in
    /// the progress table is set, 0 if not, 1 for a track that has none.
    #[doc(alias = "func_800FCF50")]
    pub fn track_progress_flag(&self, env: &mut dyn MusicEnvironment, track: i32) -> i32 {
        match self.tables.progress_index(track) {
            Some(index) => i32::from(env.progress_flag(FIRST_PROGRESS_FLAG + index as i32)),
            None => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{INSTANT_STEP, VolumeChange, fade_step};
    use crate::music::slots::tests::started;

    #[test]
    fn a_fade_without_time_is_the_largest_step() {
        assert_eq!(fade_step(0x55F0, 100, 200, 0.0), INSTANT_STEP);
    }

    #[test]
    fn a_fade_without_distance_is_one_step_and_a_target_of_minus_one_is_the_default() {
        assert_eq!(fade_step(0x55F0, 0x55F0, -1, 1.0), 1);
        assert_eq!(fade_step(0x55F0, 0x55F0, 0x55F0, 1.0), 1);
    }

    #[test]
    fn a_fade_takes_steps_of_the_distance_over_thirty_frames_a_second_plus_one() {
        // 3000 over 1 s down: 3000 / 30 + 1 = 101. Up it is -3000 / 30 + 1 =
        // -99, made positive: 99 (the original's rounding of the +1).
        assert_eq!(fade_step(0, 3000, 0, 1.0), 101);
        assert_eq!(fade_step(0, 0, 3000, 1.0), 99);
    }

    #[test]
    fn the_request_list_starts_with_the_base_request_and_takes_the_lowest() {
        let mut music = started();
        music.reset_requests(0, 0x5000, 7);
        assert_eq!(music.lowest_request(0), (0x5000, 7));
        // A lower request of owner 1 wins; its number is kept.
        let (volume, step) = music.add_volume_request(0, VolumeChange::Set(0x2000), 3, 1);
        assert_eq!((volume, step), (0x2000, 3));
        assert_ne!(music.tracks[0].request_numbers[1], 0);
        // A removal takes it away again and gives back its step.
        let (volume, step) = music.add_volume_request(0, VolumeChange::Remove, 9, 1);
        assert_eq!((volume, step), (0x5000, 3));
        assert_eq!(music.tracks[0].request_numbers[1], 0);
    }

    #[test]
    fn a_negative_volume_is_a_removal() {
        assert_eq!(VolumeChange::from_volume(-2), VolumeChange::Remove);
        assert_eq!(VolumeChange::from_volume(0), VolumeChange::Set(0));
    }

    #[test]
    fn the_slot_search_prefers_the_track_then_the_first_free_slot() {
        let mut music = started();
        music.tracks[2].track = 5;
        music.tracks[4].track = 5;
        assert_eq!(music.track_slot_for(5), Some(2));
        // No slot has track 9: the first free one (a track below 0).
        for slot in 0..6 {
            music.tracks[slot].track = if slot == 3 || slot == 5 {
                -1
            } else {
                slot as i16
            };
        }
        assert_eq!(music.track_slot_for(9), Some(3));
        for slot in 0..6 {
            music.tracks[slot].track = slot as i16;
        }
        assert_eq!(music.track_slot_for(9), None);
    }
}
