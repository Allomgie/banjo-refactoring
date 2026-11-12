//! The zone music layer: the alternative track of a zone (a cross-fade to the
//! zone's own tune), its suspension for warp pads and cutscenes, and its
//! restart.
//!
//! # What is ported
//!
//! The ten music functions of `core2/1EA0AA0.c` (decomp `dd255b2`); the
//! other functions of the TU (the map markers' environment settings and the
//! frame-rate divisor) are `bt_game::world::manager`.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800C75A0` | [`MusicTables::zone_track`] |
//! | `func_800C75B4` | [`Music::zone_state`] |
//! | `func_800C75C0`, `func_800C75E8` | [`Music::end_zone_music`], [`Music::reset_zone_music`] |
//! | `func_800C7618` | [`Music::fade_zone_track`] |
//! | `func_800C76E8`, `func_800C775C`, `func_800C78CC` | [`Music::suspend_zone_music`], [`Music::resume_zone_music`], [`Music::suspend_or_resume_zone_music`] |
//! | `func_800C77DC` | [`Music::set_zone_state`] |
//! | `func_800C7900` | [`Music::restart_zone_track`] |
//!
//! # State
//!
//! `D_8012760C` is two bytes: the zone state (0 none, 1 the main theme, 2 to
//! 8 a zone with its own track, [`MusicTables::zone_track`]) and a suspend
//! counter that nests ([`ZoneState`]). The table of the zones' tracks
//! (`D_8011A910`) is ROM content.

use bt_core::time::FrameCounter;

use super::{Music, MusicEnvironment, MusicTables};

/// The state of the zone music layer (`D_8012760C`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ZoneState {
    /// 0 none, 1 the main theme, 2 to 8 a zone with a track of its own.
    pub state: u8,
    /// How many times the layer has been suspended, nesting (+1).
    pub suspended: i8,
}

impl ZoneState {
    /// Whether the state is above the main theme's. The suspension, the
    /// resumption and the restart test this; the switch of
    /// [`Music::set_zone_state`] takes only the states 2 to 8, as the
    /// original's `switch` does.
    fn above_main_theme(&self) -> bool {
        i32::from(self.state) > MAIN_THEME_STATE
    }
}

/// The seconds the channels of a zone track take to switch.
const ZONE_CHANNEL_FADE_SECONDS: f32 = 1.5;

/// The step of the volume fade of a zone track.
const ZONE_FADE_STEP: i32 = 0x3E8;

/// The duck category the zone music uses while the main theme is not
/// playing.
const ZONE_DUCK: u32 = 10;

/// The zone state of the main theme; the states above it have a track of
/// their own.
pub const MAIN_THEME_STATE: i32 = 1;

/// The mode of [`Music::fade_zone_track`] that fades the track to 0 and
/// stops it.
pub const ZONE_FADE_OUT: i32 = 0;

/// The mode of [`Music::fade_zone_track`] that switches the track's channels
/// off and asks for the volume 1: the zone's track goes quiet but keeps
/// playing.
pub const ZONE_HIDE: i32 = 1;

/// The mode of [`Music::fade_zone_track`] that switches the track's channels
/// on and takes the zone's volume request away (a negative volume is
/// [`VolumeChange::Remove`](super::tracks::VolumeChange::Remove)).
pub const ZONE_SHOW: i32 = -1;

impl MusicTables {
    /// The track of a zone state (an entry of the table of 16 halfwords, as
    /// the original reads it: unchecked).
    ///
    /// # Panics
    ///
    /// For a state the table has no entry for.
    #[doc(alias = "func_800C75A0")]
    pub fn zone_track(&self, state: i32) -> i32 {
        i32::from(self.zone_tracks[state as usize])
    }
}

impl Music {
    /// The zone state.
    #[doc(alias = "func_800C75B4")]
    pub fn zone_state(&self) -> u8 {
        self.zone.state
    }

    /// Puts the layer back on the main theme (state 1) and stops the tracks
    /// that are not the theme's.
    #[doc(alias = "func_800C75C0")]
    pub fn end_zone_music(&mut self, env: &mut dyn MusicEnvironment) {
        self.set_zone_state(env, MAIN_THEME_STATE);
        self.stop_non_theme_tracks();
    }

    /// Clears the zone state and the suspend counter and sets the main
    /// theme.
    #[doc(alias = "func_800C75E8")]
    pub fn reset_zone_music(&mut self, env: &mut dyn MusicEnvironment) {
        self.zone.state = 0;
        self.zone.suspended = 0;
        self.set_zone_state(env, MAIN_THEME_STATE);
    }

    /// Fades a zone's track by `mode`, which is also the volume asked of
    /// the track: [`ZONE_FADE_OUT`] fades it to 0 and stops it; any other
    /// mode starts a track that is not playing (at its default volume) and
    /// fades one that is to the volume `mode`, its channels off for
    /// [`ZONE_HIDE`] and on for any other ([`ZONE_SHOW`]).
    ///
    /// # Panics
    ///
    /// Where the console stops the game: a float-to-integer conversion of
    /// the fade out of range
    /// ([`truncate_to_i32`](bt_core::math::float::truncate_to_i32)).
    #[doc(alias = "func_800C7618")]
    pub fn fade_zone_track(&mut self, env: &mut dyn MusicEnvironment, track: i32, mode: i32) {
        match mode {
            ZONE_FADE_OUT => {
                self.fade_track(env, track, mode, ZONE_FADE_STEP, 0.0, 0);
                self.stop_track_at_zero(track);
                self.set_keep_mark(track, 0);
            }
            _ if self.is_track_playing(track) => {
                let mask = if mode == ZONE_HIDE { 0 } else { u32::MAX };
                self.set_track_channels(track, mask, ZONE_CHANNEL_FADE_SECONDS);
                self.fade_track(env, track, mode, ZONE_FADE_STEP, 0.0, 0);
            }
            _ => {
                self.start_track_at(env, track, None, true, None);
                self.set_keep_mark(track, 1);
            }
        }
    }

    /// Suspends the layer (a warp pad, a cutscene): nests by a counter. The
    /// first suspension of a zone with a track of its own fades the track
    /// in the other direction and lifts the duck.
    ///
    /// # Panics
    ///
    /// Where the console stops the game: a float-to-integer conversion of
    /// the fade out of range
    /// ([`truncate_to_i32`](bt_core::math::float::truncate_to_i32)).
    #[doc(alias = "func_800C76E8")]
    pub fn suspend_zone_music(&mut self, env: &mut dyn MusicEnvironment) {
        if self.zone.suspended == 0 && self.zone.above_main_theme() {
            let track = self.tables.zone_track(i32::from(self.zone.state));
            self.fade_zone_track(env, track, ZONE_HIDE);
            self.remove_duck(env, ZONE_DUCK);
        }
        self.zone.suspended = self.zone.suspended.wrapping_add(1);
    }

    /// Resumes the layer: the counterpart of [`Music::suspend_zone_music`].
    ///
    /// # Panics
    ///
    /// Where the console stops the game: a float-to-integer conversion of
    /// the fade out of range
    /// ([`truncate_to_i32`](bt_core::math::float::truncate_to_i32)).
    #[doc(alias = "func_800C775C")]
    pub fn resume_zone_music(&mut self, env: &mut dyn MusicEnvironment) {
        if self.zone.suspended == 1 && self.zone.above_main_theme() {
            let track = self.tables.zone_track(i32::from(self.zone.state));
            self.fade_zone_track(env, track, ZONE_SHOW);
            self.add_duck(env, ZONE_DUCK);
        }
        self.zone.suspended = self.zone.suspended.wrapping_sub(1);
        if self.zone.suspended < 0 {
            self.zone.suspended = 0;
        }
    }

    /// Switches the layer to `new_state`: the track of the old zone is
    /// faded out, and unless the layer is suspended, the new zone's track
    /// is faded in (or the duck of the main theme is lifted).
    #[doc(alias = "func_800C77DC")]
    pub fn set_zone_state(&mut self, env: &mut dyn MusicEnvironment, new_state: i32) {
        match self.zone.state {
            2..=8 => {
                let track = self.tables.zone_track(i32::from(self.zone.state));
                self.fade_zone_track(env, track, ZONE_FADE_OUT);
            }
            _ => {
                if self.zone.suspended == 0 {
                    self.add_duck(env, ZONE_DUCK);
                }
            }
        }
        self.zone.state = new_state as u8;
        if self.zone.suspended == 0 {
            match self.zone.state {
                2..=8 => {
                    let track = self.tables.zone_track(i32::from(self.zone.state));
                    self.fade_zone_track(env, track, ZONE_SHOW);
                }
                _ => self.remove_duck(env, ZONE_DUCK),
            }
        }
    }

    /// Suspends the layer if `suspend` is not 0, otherwise resumes it.
    ///
    /// # Panics
    ///
    /// Where the console stops the game: a float-to-integer conversion of
    /// the fade out of range
    /// ([`truncate_to_i32`](bt_core::math::float::truncate_to_i32)).
    #[doc(alias = "func_800C78CC")]
    pub fn suspend_or_resume_zone_music(&mut self, env: &mut dyn MusicEnvironment, suspend: u32) {
        if suspend != 0 {
            self.suspend_zone_music(env);
        } else {
            self.resume_zone_music(env);
        }
    }

    /// Starts the zone's track again if it stopped playing: not while the
    /// layer is suspended, for a zone with a track of its own, and only on
    /// the frames the counter masked with 3 is not 0.
    #[doc(alias = "func_800C7900")]
    pub fn restart_zone_track(&mut self, env: &mut dyn MusicEnvironment, frames: &FrameCounter) {
        if self.zone.suspended == 0 && self.zone.above_main_theme() && frames.masked(3) != 0 {
            let track = self.tables.zone_track(i32::from(self.zone.state));
            if !self.is_track_playing(track) {
                self.fade_zone_track(env, track, ZONE_SHOW);
            }
        }
    }
}
