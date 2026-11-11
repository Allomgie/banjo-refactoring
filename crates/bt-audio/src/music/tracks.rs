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
//!   pair was set by the game ([`TrackSlot::custom_pair`]). The decomp
//!   declares them as bitfields named for neither.
//! - **Heard tracks and the progress flags** are the game's: the port
//!   asks the environment ([`MusicEnvironment::set_progress_flag`],
//!   [`MusicEnvironment::progress_flag`]); which track sets which flag is
//!   ROM content ([`MusicTables::progress_tracks`]).

use bt_core::collections::FreeListPool;
use bt_core::math::float::truncate_to_i32;

use super::{Music, MusicEnvironment, MusicTables, SLOT_COUNT};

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
    /// The low nibble of the byte at +0x30: not 0 once the game has set the
    /// track's normal pair ([`Music::set_normal_pair`]).
    pub custom_pair: u8,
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
/// -1 stands for the track's default volume, which the caller looks up
/// (`default_volume`).
///
/// # Panics
///
/// Where the conversion of the steps stops the console.
#[doc(alias = "func_800FC3D8")]
pub fn fade_step(default_volume: u16, current: i32, target: i32, seconds: f32) -> i32 {
    if seconds == 0.0 {
        return INSTANT_STEP;
    }
    let target = if target == -1 {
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
    fn progress_index(&self, track: i16) -> Option<usize> {
        self.progress_tracks
            .iter()
            .take(PROGRESS_TRACKS)
            .position(|&entry| entry == track)
    }
}

impl Music {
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
        let track = self.tracks[slot].track;
        self.add_duck_for_track(i32::from(track));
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
        entry.custom_pair = 0;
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
        self.queue_track(slot, u32::MAX);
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
            let entry = &mut self.tracks[slot];
            entry.track = -1;
            entry.volume = 0;
            entry.step = 0;
            entry.target = 0;
            entry.elapsed = 0.0;
            entry.keep_mark = 0;
            entry.requests = FreeListPool::new(REQUEST_CAPACITY);
            self.reset_track_slot(slot, false);
            self.tracks[slot].request_numbers = [0; REQUEST_OWNERS];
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
        let mut index = 1;
        if capacity >= 2 {
            loop {
                if requests.is_element_alive(index) {
                    let entry = requests.at(index);
                    if entry.volume < volume || (volume == entry.volume && entry.step < step) {
                        volume = entry.volume;
                        step = entry.step;
                    }
                }
                index += 1;
                if index >= capacity {
                    break;
                }
            }
        }
        (volume, step)
    }

    /// Adds, changes or (with a negative volume) removes the request of an
    /// owner on the slot's track, and returns the winning request: the
    /// volume and step of [`Music::lowest_request`], or, for a removal, the
    /// step of the request that went.
    ///
    /// The owner's request number is
    /// [`TrackSlot::request_numbers`]`[owner]`; a number whose request is no
    /// longer alive counts as none.
    ///
    /// # Panics
    ///
    /// For an owner of [`REQUEST_OWNERS`] or more (see the module
    /// documentation).
    #[doc(alias = "func_800FBF9C")]
    pub fn add_volume_request(
        &mut self,
        slot: usize,
        mut volume: i32,
        step: i32,
        owner: usize,
    ) -> (i32, i32) {
        let number = self.tracks[slot].request_numbers[owner];
        if number != 0 && !self.tracks[slot].requests.is_element_alive(number) {
            self.tracks[slot].request_numbers[owner] = 0;
        }
        if volume < 0 {
            let first = *self.tracks[slot].requests.at(1);
            let default_volume =
                i32::from(self.tables.track_volume(i32::from(self.tracks[slot].track)));
            volume = if first.volume < default_volume {
                default_volume
            } else {
                first.volume
            };
            let number = self.tracks[slot].request_numbers[owner];
            if number != 0 {
                let removed_step = self.tracks[slot].requests.at(number).step;
                self.tracks[slot].requests.erase(number);
                self.tracks[slot].request_numbers[owner] = 0;
                let (lowest, _) = self.lowest_request(slot);
                return (lowest, removed_step);
            }
        }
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
            self.tracks[slot].requests.slots[number as usize].value =
                VolumeRequest { volume, step };
        }
        self.lowest_request(slot)
    }

    /// Plays `track` in the dedicated slot (the last one) unless it plays
    /// there already.
    #[doc(alias = "func_800FC124")]
    pub fn play_dedicated_track(&mut self, track: u32) {
        let slot = DEDICATED_SLOT;
        if track != i32::from(self.tracks[slot].track) as u32 {
            self.reset_track_slot(slot, false);
            self.queue_track(slot, track);
            self.tracks[slot].track = track as i16;
            let volume = i32::from(self.tables.track_volume(track as i32));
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
            if self.tracks[slot].track >= 0 {
                let track = i32::from(self.tracks[slot].track);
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
            let track = i32::from(self.tracks[slot].track);
            if track >= 0 && !self.is_theme_track(track) {
                self.fade_track(env, track, volume, step, 0.0, owner);
            }
        }
    }

    /// Fades every track but the dedicated one whose keep mark is 0: owner
    /// 1's request for (`volume`, `step`).
    #[doc(alias = "func_800FC2C4")]
    pub fn fade_unmarked_tracks(&mut self, env: &mut dyn MusicEnvironment, volume: i32, step: i32) {
        for slot in 0..DEDICATED_SLOT {
            let track = i32::from(self.tracks[slot].track);
            if track >= 0 && self.tracks[slot].keep_mark == 0 {
                self.fade_track(env, track, volume, step, 0.0, 1);
            }
        }
    }

    /// The step of a fade of `track` from `current` (-1: the volume of the
    /// track's slot) to `target`, as [`fade_step`]; 0 for a current volume
    /// of -1 and no slot to take it from.
    ///
    /// # Panics
    ///
    /// Where [`fade_step`] does.
    #[doc(alias = "func_800FC4B0")]
    pub fn fade_step_of_track(
        &self,
        track: i32,
        mut current: i32,
        target: i32,
        seconds: f32,
    ) -> i32 {
        if current == -1 {
            let Some(slot) = self.track_slot_for(track) else {
                return 0;
            };
            current = self.tracks[slot].volume;
        }
        fade_step(self.tables.track_volume(track), current, target, seconds)
    }

    /// Starts `track` in its slot, or in a free one, and sets its volume.
    ///
    /// If the slot is free, or `force` is set, the slot is reset (the heard
    /// mark stays with `force`), the track is set, the request list restarts
    /// from `base_volume` (-1: `volume`) and the music slot is queued. The
    /// volume -1 stands for the track's default volume. Unless the slot is
    /// muted, the music slot gets the volume at once; the track is marked as
    /// heard.
    ///
    /// The wrappers of the original are this with constants:
    /// `func_800FC618` has `force` off and the base volume -1,
    /// `func_800FC63C` `force` on and -1, `func_800FC660` also the volume
    /// -1, and `func_800FC688` the volume 1 and `force` on.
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
        mut volume: i32,
        force: bool,
        mut base_volume: i32,
    ) {
        if volume == -1 {
            volume = i32::from(self.tables.track_volume(track));
        }
        if base_volume == -1 {
            base_volume = volume;
        }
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
            self.queue_track(slot, track as u32);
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
    pub fn start_track_if_free(&mut self, env: &mut dyn MusicEnvironment, track: u32) {
        let Some(slot) = self.track_slot_for(track as i32) else {
            return;
        };
        if self.tracks[slot].track < 0 {
            self.reset_track_slot(slot, false);
            self.tracks[slot].step = 0;
            self.tracks[slot].track = track as i16;
            self.tracks[slot].elapsed = 0.0;
            self.queue_track(slot, track);
            let volume = i32::from(self.tables.track_volume(track as i32));
            self.tracks[slot].volume = volume;
            self.reset_requests(slot, volume, volume);
        }
        self.mark_track_heard(env, slot);
    }

    /// Stops the track if it is playing.
    #[doc(alias = "func_800FC74C")]
    pub fn stop_track(&mut self, track: u32) {
        if let Some(slot) = self.track_slot_for(track as i32)
            && self.tracks[slot].track >= 0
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
            if self.tracks[slot].track >= 0 {
                self.stop_track_slot(slot);
            }
        }
    }

    /// Stops every track that is not a theme track.
    #[doc(alias = "func_800FC81C")]
    pub fn stop_non_theme_tracks(&mut self) {
        for slot in 0..SLOT_COUNT {
            let track = i32::from(self.tracks[slot].track);
            if track >= 0 && !self.is_theme_track(track) {
                self.stop_track_slot(slot);
            }
        }
    }

    /// Stops every track whose keep mark is 0.
    #[doc(alias = "func_800FC884")]
    pub fn stop_unmarked_tracks(&mut self) {
        for slot in 0..SLOT_COUNT {
            if self.tracks[slot].track >= 0 && self.tracks[slot].keep_mark == 0 {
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
            entry.custom_pair = 1;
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
            let track = i32::from(self.tracks[slot].track);
            if track >= 0 && !self.is_theme_track(track) && self.tracks[slot].custom_pair == 0 {
                self.tracks[slot].normal = self.default_pair;
            }
        }
    }

    /// Stops the track once its volume is 0: at once if it is 0 or the slot
    /// is muted.
    #[doc(alias = "func_800FCA90")]
    pub fn stop_track_at_zero(&mut self, track: u32) {
        if let Some(slot) = self.track_slot_for(track as i32) {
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
            self.queue_track(slot, track as u32);
            self.tracks[slot].track = track as i16;
            self.tracks[slot].volume = 0;
            self.tracks[slot].elapsed = 0.0;
            self.reset_requests(slot, 0, 0);
            if !self.tracks[slot].muted {
                self.set_volume(slot, 0);
            }
        }
        let (volume, step) = self.add_volume_request(slot, volume, step, owner);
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
            && (self.slot_player_state(slot) == 1 || self.is_muted_and_idle(slot))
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

    /// The progress flag of a track: the value of the flag of the track's
    /// entry in the progress table, 1 for a track that has none.
    #[doc(alias = "func_800FCF50")]
    pub fn track_progress_flag(&self, env: &mut dyn MusicEnvironment, track: i32) -> i32 {
        for (index, &entry) in self.tables.progress_tracks.iter().enumerate() {
            if index >= PROGRESS_TRACKS {
                break;
            }
            if track == i32::from(entry) {
                return env.progress_flag(FIRST_PROGRESS_FLAG + index as i32);
            }
        }
        1
    }
}
