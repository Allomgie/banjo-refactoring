//! The theme controller: the state of the level's music theme, its auxiliary
//! tracks, the volume ducks, and the small calls of the game around them.
//!
//! # What is ported
//!
//! From `core2/1ED68A0.c` (decomp `dd255b2`), so far the functions the track
//! manager calls and the plain setters:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800FE614` | [`Music::reset_theme`] |
//! | `func_800FE3EC`, `func_800FE4E4`, `func_800FE6F8` | [`Music::stop_theme_main_track`], [`Music::stop_theme`], [`Music::enable_theme`] |
//! | `func_800FEF94` | [`MusicTables::theme_entry`] |
//! | `func_800FE914` | [`Music::apply_ducks`] |
//! | `func_800FDC28` | [`Music::set_theme_phase`] |
//! | `func_800FE7A8` | [`Music::is_theme_track`] |
//! | `func_800FEC28`, `func_800FEC60`, `func_800FECB8`, `func_800FED0C`, `func_800FED70`, `func_800FED90` | [`Music::duck_category`], [`Music::add_duck`], [`Music::remove_duck`], [`Music::add_duck_for_track`], [`Music::remove_duck_for_track`] |
//! | `func_800FEC1C`, `func_800FE734`, `func_800FE844`, `func_800FE890`, `func_800FE89C`, `func_800FE8AC`, `func_800FE820`, `func_800FF000`, `func_800FF01C`, `func_800FE850`, `func_800FE870` | [`Music::set_duck_scale`], [`Music::set_theme_suspended`], [`Music::set_byte_ce`], [`Music::byte_ce`], [`Music::request_theme_retry`], [`Music::request_theme_reapply`], [`Music::set_theme_speed`], [`Music::set_theme_volume_enabled`], [`Music::set_theme_volume`], [`Music::set_theme_flag_674`], [`Music::set_theme_flag_675`] |
//!
//! `func_800FF060` is `bt_core::math::motion::motion_profile_step`.
//!
//! The ambient sound sources (`func_800FEDC4`) are in [`super::ambient`] and
//! the four functions that call the overlay of the level theme
//! (`func_800FE740`, `func_800FE8BC`, `func_800FE8EC`, `func_800FF038`) are in
//! [`super::level_theme`], with the overlay.
//!
//! Not ported yet (see the report): the per-frame update `func_800FDC58`, the
//! track variation `func_800FD2A0`, the aux track `func_800FCFB0` and the
//! retry of the entry `func_800FDBB8`. They wait for a typed reference into
//! the ROM's tables of track variations (Q-1).

use bt_core::math::float::truncate_to_i32;

use super::{Music, MusicEnvironment, MusicTables};

/// The number of auxiliary track slots of the theme.
pub const AUX_SLOTS: usize = 3;

/// The fade time of the ducks when no category has a shorter one.
const DEFAULT_DUCK_FADE_SECONDS: f32 = 1.75;

/// The number of categories of volume duck.
pub const DUCK_CATEGORIES: usize = 14;

/// The state of the level's music theme: `D_801359C0` (0x42 bytes) and the
/// globals around it, which the original reads through five overlapping
/// struct views (a union of the state of the main track, of the ducking, and
/// of the ambient sound sources). The offsets are those in `D_801359C0`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ThemeState {
    /// The volume of the theme's tracks, as a factor (+0x0).
    pub volume: f32,
    /// The tempo factor of the theme: 1 over the speed given to
    /// [`Music::set_theme_speed`] (+0x4).
    pub tempo_factor: f32,
    /// The theme's main track, or -1 (+0x8, `D_801359C8`).
    pub main_track: i16,
    /// The volume the music is limited to while no duck holds (+0xA,
    /// `D_801359CA`).
    pub volume_limit: i16,
    /// The low two bits of the level's table entry for the main track
    /// (+0xC): bit 0 tells the change of the game's state which way to
    /// restart the track (`bt_audio::music::level_theme`).
    pub track_variant: i16,
    /// The byte `func_800FE844` sets and `func_800FE890` reads (+0xE,
    /// `D_801359CE`). The level theme sets it to 1 when the next map plays
    /// the track that is playing, so that the theme is left alone.
    pub byte_ce: u8,
    /// How many times the entry is tried again; `func_800FE89C` sets 1
    /// (+0xF, `D_801359CF`).
    pub retry: u8,
    /// The variant the entry was last applied for (+0x10): 0xFF after
    /// [`Music::set_theme_speed`], which forces a new application.
    pub variant: u8,
    /// The map section the player was last in (+0x11, `D_801359D1`).
    pub section: i8,
    /// A map change started (+0x12): set by the level theme when the game
    /// changes the map, cleared when the theme is set up for a level. No
    /// function reads it.
    pub map_changed: bool,
    /// The theme's volume is set from outside (+0x13).
    pub volume_set: bool,
    /// The volume is applied to the tracks at the next update (+0x14).
    pub volume_dirty: bool,
    /// An auxiliary track was started and the ducks must reach it (+0x15,
    /// `D_801359D5`).
    pub aux_started: bool,
    /// The theme runs (+0x16, `D_801359D6`).
    pub active: bool,
    /// The theme is suspended: it does not stop (+0x17, `D_801359D7`).
    pub suspended: bool,
    /// The entry is applied to the tracks again (+0x18, `D_801359D8`).
    pub reapply: bool,
    /// A word the level theme clears when it sets the state up (+0x1C). No
    /// function reads it.
    pub cleared_word: i32,
    /// How the track variation of the level is chosen: the second column of
    /// the level theme's table of the maps, 0 for a map without an entry
    /// (+0x20); the per-frame update of the theme switches on it.
    pub variation_mode: i16,
    /// The entry of the theme table of the level for the main track (+0x22,
    /// `D_801359E2`).
    pub entry_index: i16,
    /// The volume the ducks left the tracks at last (+0x24, `D_801359E4`).
    pub last_duck_volume: i16,
    /// The zone group the player was last found in, or -1 (+0x28,
    /// `D_801359E8`; the cache words of the zone lookup).
    pub zone_group: i32,
    /// The zone volume that goes with [`ThemeState::zone_group`], or -1
    /// (+0x2C, `D_801359EC`).
    pub zone_volume: i32,
    /// The factor the volume of the third category is scaled by (+0x30,
    /// `D_801359F0`).
    pub duck_scale: f32,
    /// The handles of the two ambient sound sources, 0 for none (+0x34).
    pub ambient_handles: [u8; 2],
    /// The sounds of the ambient sources (+0x36).
    pub ambient_sounds: [i16; 2],
    /// The phase of the level the theme is in (+0x40, `D_80135A00`).
    pub phase: u8,
    /// The theme was stopped (+0x41, `D_80135A01`).
    pub stopped: bool,
    /// The tracks of the auxiliary slots, 0 for a free slot
    /// (`D_80135A20`).
    pub aux_tracks: [i32; AUX_SLOTS],
    /// The slots whose track the update of this frame still wants
    /// (`D_80135A3C`).
    pub aux_marked: [bool; AUX_SLOTS],
    /// The fade time of each auxiliary track (`D_80135A30`).
    pub aux_fade_times: [f32; AUX_SLOTS],
    /// The number of auxiliary tracks, or -1 before the first one
    /// (`D_80135A40`).
    pub aux_count: i32,
    /// How many requests of each category of duck are active
    /// (`D_80135A10`).
    pub duck_counts: [u8; DUCK_CATEGORIES],
    /// The ducks changed since the last update (`D_80123E60`).
    pub ducks_changed: bool,
    /// The longest fade time of the ducks that were active when the ducks
    /// were last applied (`D_80135A0C`).
    pub duck_fade_time: f32,
    /// The table entry the per-frame update last applied to the tracks, as
    /// the address the original keeps (`D_80135A08`, a pointer into the
    /// ROM's tables of variations), 0 for none. The per-frame update is
    /// deferred until a decision on a typed reference to a table entry (Q-1
    /// of the report); [`Music::init_level_theme`] clears it.
    pub applied_entry: u32,
}

/// One entry of the theme's table of track variations: the channel mask and
/// the tempo (beats a minute) for each of the two variants (12 bytes in the
/// original, `FDC58Entry`; a tempo of -1 leaves the tempo alone).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ThemeEntry {
    /// The channels that are on, for variant 0 and variant 1.
    pub masks: [i32; 2],
    /// The beats a minute, or -1, for variant 0 and variant 1.
    pub tempos: [i16; 2],
}

impl MusicTables {
    /// The entry `index` of the theme's table (`D_80123E84`) for `variant`
    /// (0 or not): its channel mask and tempo. The original reads the table
    /// without a check of the index.
    ///
    /// # Panics
    ///
    /// For an index the table has no entry for.
    #[doc(alias = "func_800FEF94")]
    pub fn theme_entry(&self, index: i32, variant: i32) -> (i32, i16) {
        let entry = &self.theme_entries[index as usize];
        let which = usize::from(variant != 0);
        (entry.masks[which], entry.tempos[which])
    }
}

impl Music {
    /// Resets the theme: no auxiliary tracks, no ambient sources, no ducks,
    /// the theme runs and is not suspended, and the phase 0
    /// ([`Music::set_theme_phase`]).
    #[doc(alias = "func_800FE614")]
    pub fn reset_theme(&mut self) {
        let theme = &mut self.theme;
        theme.active = true;
        theme.suspended = false;
        theme.aux_count = -1;
        theme.ambient_handles = [0; 2];
        theme.ambient_sounds = [0; 2];
        theme.aux_tracks = [0; AUX_SLOTS];
        theme.aux_fade_times = [0.0; AUX_SLOTS];
        theme.aux_marked = [false; AUX_SLOTS];
        theme.duck_counts = [0; DUCK_CATEGORIES];
        self.set_theme_phase(0);
    }

    /// Sets the phase of the level; a phase of 0 (its low byte) after a
    /// change also asks for the entry to be applied again.
    #[doc(alias = "func_800FDC28")]
    pub fn set_theme_phase(&mut self, phase: u32) {
        if phase != u32::from(self.theme.phase) {
            self.theme.phase = phase as u8;
            if phase & 0xFF == 0 {
                self.theme.reapply = true;
            }
        }
    }

    /// Stops the theme's main track once its volume is 0, and the auxiliary
    /// tracks that the update still wants; the slots of the latter are given
    /// up.
    #[doc(alias = "func_800FE3EC")]
    pub fn stop_theme_main_track(&mut self) {
        if self.theme.main_track != -1 {
            self.stop_track_at_zero(self.theme.main_track as u32);
        }
        if self.theme.aux_count <= 0 {
            return;
        }
        for slot in 0..AUX_SLOTS {
            if self.theme.aux_tracks[slot] != 0 && self.theme.aux_marked[slot] {
                self.stop_track_at_zero(self.theme.aux_tracks[slot] as u32);
                self.give_up_aux_slot(slot);
            }
        }
    }

    /// Takes an auxiliary track slot out of use.
    fn give_up_aux_slot(&mut self, slot: usize) {
        let theme = &mut self.theme;
        theme.aux_tracks[slot] = 0;
        theme.aux_marked[slot] = false;
        theme.aux_fade_times[slot] = 0.0;
        theme.aux_count -= 1;
    }

    /// Stops the theme: the zone layer goes back to the main theme, the phase
    /// to 0, the main track and the auxiliary tracks that the update wants
    /// stop at once. Does nothing (and returns `false`) while the theme is
    /// suspended.
    #[doc(alias = "func_800FE4E4")]
    pub fn stop_theme(&mut self, env: &mut dyn MusicEnvironment) -> bool {
        if self.theme.suspended {
            return false;
        }
        self.set_zone_state(env, 1);
        self.set_theme_phase(0);
        if self.theme.main_track != -1 {
            self.stop_track(self.theme.main_track as u32);
        }
        if self.theme.aux_count > 0 {
            for slot in 0..AUX_SLOTS {
                if self.theme.aux_tracks[slot] != 0 && self.theme.aux_marked[slot] {
                    self.stop_track(self.theme.aux_tracks[slot] as u32);
                    self.give_up_aux_slot(slot);
                }
            }
        }
        self.theme.stopped = true;
        true
    }

    /// Turns the theme on or off: turning it off while it runs stops it
    /// ([`Music::stop_theme`]).
    #[doc(alias = "func_800FE6F8")]
    pub fn enable_theme(&mut self, env: &mut dyn MusicEnvironment, enable: i32) {
        if enable == 0 && self.theme.active {
            self.stop_theme(env);
        }
        self.theme.active = enable as u8 != 0;
    }

    /// Applies the active ducks to the volume of the theme's tracks: the
    /// volume is the limit ([`ThemeState::volume_limit`]) turned down by every
    /// category that has a request (category 3 scales it by
    /// [`ThemeState::duck_scale`], the others limit it to a volume of the
    /// ROM), and the fade time is the shortest of the categories' (the
    /// theme's remembered longest one when the volume goes down). A change of
    /// the volume, or of the ducks, fades the main track and, for a change
    /// of the volume or a started auxiliary track, every auxiliary track
    /// that plays; with `instant` the fades take no time.
    ///
    /// # Panics
    ///
    /// Where the conversion of category 3's volume stops the console; for a
    /// table with fewer than 14 entries.
    #[doc(alias = "func_800FE914")]
    pub fn apply_ducks(&mut self, env: &mut dyn MusicEnvironment, instant: bool) {
        let limit = i32::from(self.theme.volume_limit);
        let mut volume = limit;
        let mut fade_time = DEFAULT_DUCK_FADE_SECONDS;
        for category in 0..DUCK_CATEGORIES {
            if self.theme.duck_counts[category] != 0 {
                if category == 3 {
                    let scaled = limit as f32 * self.theme.duck_scale;
                    if scaled < volume as f32 {
                        volume = truncate_to_i32(scaled);
                    }
                } else if self.tables.duck_volumes[category] < volume {
                    volume = self.tables.duck_volumes[category];
                }
                let fades = self.tables.duck_fades[category];
                if fades[0] < fade_time {
                    fade_time = fades[0];
                }
                if self.theme.duck_fade_time < fades[1] {
                    self.theme.duck_fade_time = fades[1];
                }
            }
        }
        let last = i32::from(self.theme.last_duck_volume);
        if last < volume {
            fade_time = self.theme.duck_fade_time;
        }
        if volume != last || self.theme.ducks_changed {
            let main = i32::from(self.theme.main_track);
            if main != -1 {
                if !self.is_track_playing(main) {
                    let default_volume = i32::from(self.tables.track_volume(main));
                    self.start_track_at(env, main, 1, true, default_volume);
                }
                let seconds = if instant { 0.0 } else { fade_time };
                let step = self.fade_step_of_track(main, -1, volume, seconds);
                if step != 0 {
                    self.fade_track(env, main, volume, step, 0.0, 0);
                }
            }
            self.theme.ducks_changed = false;
        }
        if volume != last || self.theme.aux_started || self.theme.ducks_changed {
            if self.theme.aux_count > 0 {
                for slot in 0..AUX_SLOTS {
                    let track = self.theme.aux_tracks[slot];
                    if track != 0 && self.theme.aux_marked[slot] && self.is_track_playing(track) {
                        let seconds = if instant {
                            0.0
                        } else {
                            fade_time = if fade_time < self.theme.aux_fade_times[slot] {
                                fade_time
                            } else {
                                self.theme.aux_fade_times[slot]
                            };
                            fade_time
                        };
                        let step = self.fade_step_of_track(track, -1, volume, seconds);
                        if step != 0 {
                            self.fade_track(env, track, volume, step, 0.0, 0);
                        }
                    }
                }
            } else {
                self.theme.duck_fade_time = 0.0;
            }
            self.theme.aux_started = false;
        }
        self.theme.last_duck_volume = volume as i16;
    }

    /// Whether the track is the theme's main track or an auxiliary track
    /// that the update of this frame still wants. (`func_800FE7A8` answers
    /// 1 or 0; the callers test it.)
    #[doc(alias = "func_800FE7A8")]
    pub fn is_theme_track(&self, track: i32) -> bool {
        let theme = &self.theme;
        if track == i32::from(theme.main_track) {
            return true;
        }
        if theme.aux_count > 0 {
            for slot in 0..AUX_SLOTS {
                if theme.aux_marked[slot] && track == theme.aux_tracks[slot] {
                    return true;
                }
            }
        }
        false
    }

    /// The category a duck request counts in: the request itself, but the
    /// request 0 counts in category 7 while the game's mode is 0xD and in
    /// category 0 otherwise.
    ///
    /// The original returns an `int`; the callers use it as an index of the
    /// 14 counters.
    #[doc(alias = "func_800FEC28")]
    pub fn duck_category(&self, env: &mut dyn MusicEnvironment, request: u32) -> i32 {
        if request == 0 {
            if env.game_mode() == 0xD {
                return 7;
            }
            return 0;
        }
        request as i32
    }

    /// Adds a duck request: the music is turned down for as long as the
    /// request holds.
    ///
    /// # Panics
    ///
    /// For a category of 14 or more (the original writes past the
    /// counters; G, latent: the callers pass 0xA and the categories of
    /// [`Music::add_duck_for_track`]).
    #[doc(alias = "func_800FEC60")]
    pub fn add_duck(&mut self, env: &mut dyn MusicEnvironment, request: u32) {
        let index = self.duck_category(env, request) as usize;
        self.theme.duck_counts[index] = self.theme.duck_counts[index].wrapping_add(1);
        if index == 3 {
            self.theme.duck_scale = 1.0;
        }
        self.theme.ducks_changed = true;
    }

    /// Takes a duck request away.
    ///
    /// # Panics
    ///
    /// As [`Music::add_duck`].
    #[doc(alias = "func_800FECB8")]
    pub fn remove_duck(&mut self, env: &mut dyn MusicEnvironment, request: u32) {
        let index = self.duck_category(env, request) as usize;
        self.theme.duck_counts[index] = self.theme.duck_counts[index].wrapping_sub(1);
        self.theme.ducks_changed = true;
    }

    /// Changes the duck count of the category a track belongs to by `delta`
    /// (as a byte). Most tracks belong to none and change nothing: category
    /// 12 is the track with the id 2 (counting from 1), category 13 is a
    /// list of 20 tracks that the game turns the music down for.
    #[doc(alias = "func_800FED0C")]
    pub fn change_track_duck(&mut self, track: i32, delta: u32) {
        let index = match (track as u32).wrapping_sub(1) {
            1 => 0xC,
            4 | 9 | 10 | 11 | 12 | 17 | 21 | 22 | 23 | 26 | 45 | 48 | 57 | 67 | 82 | 95 | 118
            | 130 | 42 | 103 => 0xD,
            _ => return,
        };
        self.theme.duck_counts[index] = self.theme.duck_counts[index].wrapping_add(delta as u8);
        self.theme.ducks_changed = true;
    }

    /// Asks the music to duck for a track that is heard (`+1`).
    #[doc(alias = "func_800FED70")]
    pub fn add_duck_for_track(&mut self, track: i32) {
        self.change_track_duck(track, 1);
    }

    /// Takes the duck of a track that is no longer heard away (`-1`).
    #[doc(alias = "func_800FED90")]
    pub fn remove_duck_for_track(&mut self, track: i32) {
        self.change_track_duck(track, u32::MAX);
    }

    /// Sets the factor the third category of duck scales the volume by.
    #[doc(alias = "func_800FEC1C")]
    pub fn set_duck_scale(&mut self, scale: f32) {
        self.theme.duck_scale = scale;
    }

    /// Suspends the theme (or not): a suspended theme does not stop.
    #[doc(alias = "func_800FE734")]
    pub fn set_theme_suspended(&mut self, suspended: u32) {
        self.theme.suspended = suspended as u8 != 0;
    }

    /// Sets `D_801359CE`.
    #[doc(alias = "func_800FE844")]
    pub fn set_byte_ce(&mut self, value: u32) {
        self.theme.byte_ce = value as u8;
    }

    /// Reads `D_801359CE`.
    #[doc(alias = "func_800FE890")]
    pub fn byte_ce(&self) -> u8 {
        self.theme.byte_ce
    }

    /// Asks the theme to try its entry again at the next update.
    #[doc(alias = "func_800FE89C")]
    pub fn request_theme_retry(&mut self) {
        self.theme.retry = 1;
    }

    /// Asks the theme to apply its entry again at the next update.
    #[doc(alias = "func_800FE8AC")]
    pub fn request_theme_reapply(&mut self) {
        self.theme.reapply = true;
    }

    /// Sets the speed of the theme: its tempo factor becomes 1 over the
    /// speed, and the variant is set to 0xFF, so that the entry is applied
    /// again.
    #[doc(alias = "func_800FE820")]
    pub fn set_theme_speed(&mut self, speed: f32) {
        self.theme.tempo_factor = 1.0 / speed;
        self.theme.variant = 0xFF;
    }

    /// Enables or disables the theme's own volume and sets it to 0.2.
    #[doc(alias = "func_800FF000")]
    pub fn set_theme_volume_enabled(&mut self, enable: u8) {
        self.theme.volume_set = enable != 0;
        self.theme.volume = 0.2;
    }

    /// Sets the theme's volume and has it applied at the next update.
    #[doc(alias = "func_800FF01C")]
    pub fn set_theme_volume(&mut self, volume: f32) {
        self.theme.volume_set = true;
        self.theme.volume_dirty = true;
        self.theme.volume = volume;
    }

    /// Sets the progress flag `FLAG2_674` the music reads.
    #[doc(alias = "func_800FE850")]
    pub fn set_theme_flag_674(&mut self, env: &mut dyn MusicEnvironment) {
        env.set_progress_flag(0x674);
    }

    /// Sets the progress flag `FLAG2_675` the music reads.
    #[doc(alias = "func_800FE870")]
    pub fn set_theme_flag_675(&mut self, env: &mut dyn MusicEnvironment) {
        env.set_progress_flag(0x675);
    }
}
