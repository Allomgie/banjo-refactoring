//! The level theme: which music a map plays, and what the theme controller
//! does when the game enters, changes or leaves a map. The overlay
//! `overlays/co/themedll.c` (section `cothemedll`) and the four small
//! functions of the resident theme controller that call it.
//!
//! # What is ported
//!
//! Decomp `dd255b2`.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_cothemedll` | [`Music::level_theme_entry`] |
//! | `cothemedll_entrypoint_0` | [`Music::preload_level_theme`] |
//! | `cothemedll_entrypoint_1` | [`Music::variation_entry_of_map`] |
//! | `cothemedll_entrypoint_2`, `func_800FF038` (`core2/1ED68A0.c`) | [`Music::end_level_theme`] |
//! | `cothemedll_entrypoint_3`, `func_800FE740` | [`Music::set_up_level_theme`], [`Music::init_level_theme`] |
//! | `cothemedll_entrypoint_4`, `func_800FE8EC` | [`Music::switch_level_theme`] |
//! | `func_80800388_cothemedll` | [`Music::keep_theme_between_linked_maps`] |
//! | `func_80800524_cothemedll` | [`Music::recheck_theme_track`] |
//! | `cothemedll_entrypoint_5`, `func_800FE8BC` | [`Music::theme_state_changed`] |
//!
//! `func_800FF038` and `func_800FE8EC` and the other wrappers of the resident
//! controller are the same Rust functions as the entry points they call (the
//! controller's state is passed as `&mut self` instead of its address); their
//! oracle entries are in `theme_overlay.toml`.
//!
//! # State and data: which original became which item
//!
//! | Original | Rust |
//! |---|---|
//! | `D_801359C0`, the block the entry points take as `state` | [`Music::theme`](super::Music::theme) ([`ThemeState`](super::theme::ThemeState)); the offsets they write are named fields there |
//! | `D_80800730_cothemedll` (235 entries of 3 halfwords), and `D_80800732`, `D_80800734` (the same table, seen from the second and third halfword) | [`LevelThemeTables::entries`] |
//! | `D_80800D34_cothemedll` (15 entries of 3 halfwords) | [`LevelThemeTables::overrides`] |
//! | `D_80800CB4_cothemedll` (32 pairs of halfwords) | [`LevelThemeTables::variation_modes`] ([`VariationMode`]) |
//!
//! The three tables are ROM content of the overlay (R-1.10): the caller reads
//! them from the ROM and hands them over in
//! [`MusicTables::level_theme`](super::MusicTables::level_theme). Each ends
//! with the terminator the original's loops look for (a map of 0 in the first
//! two, a first halfword of -1 in the third), and the port keeps it, so that a
//! table without one fails as the original's read past the end does (a panic).
//!
//! # Equivalence decisions
//!
//! - **Calls into the rest of the music** (`func_80016DA0`, `func_800FC2C4`
//!   and so on) are calls of the same [`Music`] value, which already ports
//!   them; the environment ([`MusicEnvironment`]) answers what lies outside
//!   (the progress flags, the map, the asset cache).
//! - **The ambient sources** are the sound sources of `bt_audio::sfx`, which
//!   [`Music::end_level_theme`] is given with their [`Context`] (see
//!   [`ambient`](super::ambient)); its environment must also be a
//!   [`MusicEnvironment`], because the function asks the progress flags too.
//! - **`func_800FE740`** clears `D_80135A10[6]` only when it is not 0; the port
//!   clears it always, which has the same effect.
//! - **Missing arguments (decomp artefacts D).** `cothemedll_entrypoint_1` is
//!   declared without a parameter and calls `func_80800000_cothemedll` without
//!   an argument: the map reaches it in `$a0` from its caller, and the port
//!   takes it as a parameter. `cothemedll_entrypoint_0` and
//!   `func_800FE8EC` are called without their map in the same way (the
//!   register still holds the map of the caller); `func_800FE740` passes the
//!   map to `cothemedll_entrypoint_3` and `_1`, but the first ignores it and
//!   asks for the map itself, so the stub of `func_800EA05C` is called twice
//!   in a row. The map comes from the callers' own arguments in the port.
//! - **Table entries and tracks.** A table entry holds `track << 2 | variant`
//!   in its second halfword; the track is the arithmetic shift of the signed
//!   halfword (the entries with -4 mean no track, -1) and the variant the low
//!   two bits of the unsigned one.
//! - **Types.** The maps are `s32` in the calls and `s16` in the tables; a
//!   replacement map in `D_80800D34` is sign-extended, and the values -6 to -12
//!   are pseudo-maps that only the table of themes knows.
//! - **The entry points' state is `&mut self`.** Nothing else reads the block
//!   `D_801359C0` through the overlay's views; the views are the fields of
//!   [`ThemeState`](super::theme::ThemeState).
//!
//! # Findings
//!
//! See `reports/porting/bt_audio/music.md`.

use bt_assets::RomSource;

use super::ambient::AMBIENT_SLOTS;
use super::theme::{
    HOLD_NONE, HOLD_STATE, HOLD_TRACK, KEEP_AMBIENT_FLAG, KEEP_PHASE_FLAG, LEVEL_DUCK,
};
use super::{Music, MusicEnvironment};
use crate::sfx::{self, Context, SoundSources};

/// The maps of Mayahem Temple and its kickball maps: the game keeps the
/// ambient sources when it moves between two of them.
const MAYAHEM_MAPS: [i32; 5] = [0xB8, 0xBB, 0xC6, 0xC8, 0xC9];

/// The maps of the lava side of Hailfire Peaks and its kickball map: the same
/// holds between two of them.
const HAILFIRE_MAPS: [i32; 5] = [0x127, 0x12D, 0x12E, 0x12F, 0x130];

/// The game's state ([`Music::theme_state_changed`]) in which the other
/// tracks fade out and the music ducks ([`STATE_DUCK`]).
pub const DUCKED_STATE: i32 = 1;

/// The duck category of [`DUCKED_STATE`].
pub const STATE_DUCK: u32 = 2;

/// The owner of the volume requests of [`Music::theme_state_changed`].
const STATE_REQUEST_OWNER: usize = 4;

/// The step of the fades of [`Music::theme_state_changed`].
const STATE_FADE_STEP: i32 = 0xFA0;

/// The entries of a table of the overlay before its terminator, which
/// `is_end` recognises.
///
/// # Panics
///
/// When the walk reaches the end of a table without its terminator (the
/// original reads on past it); not before, so that the calls made for the
/// entries before happen as in the original.
fn until_terminator<'a, T>(
    table: &'a [T],
    is_end: impl Fn(&T) -> bool + 'a,
) -> impl Iterator<Item = &'a T> + 'a {
    let mut entries = table.iter();
    std::iter::from_fn(move || {
        let entry = entries
            .next()
            .expect("music: a level theme table without its terminator");
        (!is_end(entry)).then_some(entry)
    })
}

/// One entry of the table of the maps' themes (`D_80800730`, 6 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ThemeMapEntry {
    /// The map; 0 ends the table (+0x0).
    pub map: i16,
    /// The track shifted left by 2 and the variant in the low bits; -4 for
    /// no track (+0x2).
    pub track_word: i16,
    /// The entry of the theme's table of track variations the map uses
    /// ([`MusicTables::theme_entries`](super::MusicTables::theme_entries)) (+0x4).
    pub variation_entry: i16,
}

impl ThemeMapEntry {
    /// The track of the entry, or -1.
    pub fn track(&self) -> i32 {
        i32::from(self.track_word) >> 2
    }

    /// The variant of the entry: the low two bits of the track word.
    pub fn variant(&self) -> i16 {
        (self.track_word as u16 & 3) as i16
    }
}

/// One entry of the table of progress-dependent maps (`D_80800D34`, 6 bytes):
/// while the flag is set, the map counts as the replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MapOverride {
    /// The map the entry applies to; 0 ends the table (+0x0).
    pub map: i16,
    /// The map (or pseudo-map) it counts as (+0x2).
    pub replacement: i16,
    /// The progress flag (+0x4).
    pub flag: i16,
}

/// One entry of the table of how a map's track variation is chosen
/// (`D_80800CB4`, 4 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VariationMode {
    /// The map; -1 ends the table (+0x0).
    pub map: i16,
    /// How the variation is chosen
    /// ([`ThemeState::variation_mode`](super::theme::ThemeState::variation_mode))
    /// (+0x2).
    pub mode: i16,
}

/// The three tables of the overlay, ROM content.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LevelThemeTables {
    /// The theme of each map (`D_80800730`), ending with an entry of map 0.
    pub entries: Vec<ThemeMapEntry>,
    /// The maps that count as another while a flag is set (`D_80800D34`),
    /// ending with an entry of map 0.
    pub overrides: Vec<MapOverride>,
    /// How each map's track variation is chosen (`D_80800CB4`), ending
    /// with an entry of map -1.
    pub variation_modes: Vec<VariationMode>,
}

impl Music {
    /// The index of the theme entry for `map`: the map is first replaced by
    /// the override whose flag is set (the overrides are checked in order, and
    /// a replacement is looked up by the later ones), then looked up in the
    /// table; 0 if it has no entry.
    ///
    /// # Panics
    ///
    /// For a table without its terminator.
    #[doc(alias = "func_80800000_cothemedll")]
    pub fn level_theme_entry(&self, env: &mut dyn MusicEnvironment, map: i32) -> usize {
        let tables = &self.tables.level_theme;
        let mut resolved = map;
        for entry in until_terminator(&tables.overrides, |entry| entry.map == 0) {
            if resolved == i32::from(entry.map) && env.progress_flag(i32::from(entry.flag)) != 0 {
                resolved = i32::from(entry.replacement);
            }
        }
        until_terminator(&tables.entries, |entry| entry.map == 0)
            .position(|entry| resolved == i32::from(entry.map))
            .unwrap_or(0)
    }

    /// Loads the track of a map's theme before the map starts, unless the
    /// theme is held ([`Music::theme_hold`]).
    ///
    /// No caller passes the map (the decomp calls it without argument and the
    /// map is the caller's `$a0`; decomp artefact D).
    #[doc(alias = "cothemedll_entrypoint_0")]
    pub fn preload_level_theme(&mut self, env: &mut dyn MusicEnvironment, map: i32) {
        if self.theme_hold() == HOLD_NONE {
            let index = self.level_theme_entry(env, map);
            let track = self.tables.level_theme.entries[index].track();
            if track != -1 {
                self.load_track(env, track, true);
            }
        }
    }

    /// The entry of the theme's table of track variations that a map uses
    /// (the third halfword of its theme entry). The map is a parameter the
    /// original does not declare (module documentation).
    #[doc(alias = "cothemedll_entrypoint_1")]
    pub fn variation_entry_of_map(&self, env: &mut dyn MusicEnvironment, map: i32) -> i32 {
        let index = self.level_theme_entry(env, map);
        i32::from(self.tables.level_theme.entries[index].variation_entry)
    }

    /// Sets the theme's state up for the map the game is on: the main track
    /// and its variant from the map's entry, the volume limit of the track,
    /// and how the variations are chosen. Does the least while the hold
    /// is [`HOLD_STATE`], and sets the main track only while the theme
    /// runs ([`ThemeState::active`](super::theme::ThemeState::active)).
    #[doc(alias = "cothemedll_entrypoint_3")]
    pub fn set_up_level_theme(&mut self, env: &mut dyn MusicEnvironment) {
        let map = env.current_map();
        let index = self.level_theme_entry(env, map);
        let theme = &mut self.theme;
        theme.stopped = false;
        theme.zone_group = -1;
        theme.zone_volume = -1;
        theme.variant = 0xFF;
        theme.section = -1;
        if theme.hold != HOLD_STATE {
            theme.cleared_word = 0;
            theme.entry_index = 0;
            theme.variation_mode = 0;
            theme.map_changed = false;
            theme.volume_set = false;
            theme.volume_dirty = true;
            theme.aux_started = true;
            theme.tempo_factor = 1.0;
            if theme.active {
                let entry = self.tables.level_theme.entries[index];
                theme.track_variant = entry.variant();
                theme.main_track = entry.track() as i16;
                theme.volume_limit = if theme.main_track != -1 {
                    self.tables.track_volume(i32::from(theme.main_track)) as i16
                } else {
                    0x4E20
                };
                theme.last_duck_volume = 0;
                let modes = &self.tables.level_theme.variation_modes;
                for entry in until_terminator(modes, |entry| entry.map == -1) {
                    if map == i32::from(entry.map) {
                        theme.variation_mode = entry.mode;
                    }
                }
            }
        }
    }

    /// Sets the theme up for a new level (the game calls it when the map has
    /// loaded): no table entry applied yet, no volume duck of [`LEVEL_DUCK`], no
    /// remembered fade time, the state set up for the map
    /// ([`Music::set_up_level_theme`]) and the entry of the track variations
    /// for the map.
    #[doc(alias = "func_800FE740")]
    pub fn init_level_theme(&mut self, env: &mut dyn MusicEnvironment) {
        let map = env.current_map();
        self.theme.duck_counts[LEVEL_DUCK] = 0;
        self.theme.applied_entry = 0;
        self.theme.duck_fade_time = 0.0;
        self.set_up_level_theme(env);
        self.theme.entry_index = self.variation_entry_of_map(env, map) as i16;
    }

    /// Ends the theme when the game leaves a map: unloads the map's track
    /// (stopping it if it plays) unless the theme is held
    /// ([`Music::theme_hold`]), sets the phase to 0 unless
    /// [`KEEP_PHASE_FLAG`] was set, silences the two ambient sources unless
    /// [`KEEP_AMBIENT_FLAG`] was set,
    /// and marks the theme stopped. Both flags are cleared.
    ///
    /// The ambient sources are those of `sources`; `ctx` is their environment
    /// and also answers the music's.
    #[doc(alias = "cothemedll_entrypoint_2")]
    #[doc(alias = "func_800FF038")]
    pub fn end_level_theme<E, R>(
        &mut self,
        sources: &mut SoundSources,
        ctx: &mut Context<'_, E, R>,
        map: i32,
    ) where
        E: sfx::Environment + MusicEnvironment,
        R: RomSource,
    {
        if self.theme_hold() == HOLD_NONE {
            let index = self.level_theme_entry(&mut *ctx.env, map);
            let track = self.tables.level_theme.entries[index].track();
            if track != -1 {
                if self.is_track_playing(track) {
                    self.stop_track(track);
                }
                self.unload_track(&mut *ctx.env, track);
            }
        }
        if MusicEnvironment::take_progress_flag(&mut *ctx.env, KEEP_PHASE_FLAG) == 0 {
            self.set_theme_phase(0);
        }
        if MusicEnvironment::take_progress_flag(&mut *ctx.env, KEEP_AMBIENT_FLAG) == 0 {
            for slot in 0..AMBIENT_SLOTS {
                self.set_ambient_source(sources, ctx, slot, 0, 1.0, 0.0);
            }
        }
        self.theme.stopped = true;
    }

    /// The game changes the map to `new_map`: the theme keeps the music when
    /// the next map plays the same track and the theme did not stop; else the
    /// tracks fade out and the main track stops at zero ([`HOLD_TRACK`]
    /// otherwise). Unless [`KEEP_PHASE_FLAG`] is set the phase goes back to 0.
    #[doc(alias = "cothemedll_entrypoint_4")]
    #[doc(alias = "func_800FE8EC")]
    pub fn switch_level_theme(&mut self, env: &mut dyn MusicEnvironment, new_map: i32) {
        self.theme.map_changed = true;
        if env.progress_flag(KEEP_PHASE_FLAG) == 0 {
            self.set_theme_phase(0);
        }
        self.keep_theme_between_linked_maps(env, new_map);
        if self.theme_hold() == HOLD_NONE {
            let index = self.level_theme_entry(env, new_map);
            let track = self.tables.level_theme.entries[index].track();
            if track != i32::from(self.theme.main_track) || self.theme.stopped {
                self.fade_unmarked_tracks(env, 0, 0x7D0);
                self.stop_theme_main_track();
            } else {
                self.theme.hold = HOLD_TRACK;
            }
        }
        self.theme.stopped = true;
    }

    /// Keeps the ambient sources across a move between two maps of the
    /// temple of Mayahem (and its kickball map) or two of Hailfire Peaks'
    /// lava side (and its kickball map), by setting [`KEEP_AMBIENT_FLAG`].
    #[doc(alias = "func_80800388_cothemedll")]
    pub fn keep_theme_between_linked_maps(&mut self, env: &mut dyn MusicEnvironment, new_map: i32) {
        let current = env.current_map();
        for group in [&MAYAHEM_MAPS, &HAILFIRE_MAPS] {
            if group.contains(&current) {
                if group.contains(&new_map) {
                    self.keep_theme_ambient(env);
                }
                break;
            }
        }
    }

    /// Stops the tracks the theme does not own when `stop_unmarked` is set,
    /// and asks the theme to try its entry again when its main track is not
    /// playing.
    #[doc(alias = "func_80800524_cothemedll")]
    pub fn recheck_theme_track(&mut self, stop_unmarked: bool) {
        if stop_unmarked {
            self.stop_unmarked_tracks();
        }
        let track = i32::from(self.theme.main_track);
        if track != -1 && !self.is_track_playing(track) {
            self.request_theme_retry();
        }
    }

    /// The game's state changes from `from` to `to` (`gsworldDll_entrypoint_3`
    /// passes its current and next value): entering [`DUCKED_STATE`] fades
    /// the other tracks out and ducks the music ([`STATE_DUCK`]), and leaving
    /// it takes that back; entering 0 or 2 restarts the theme track, unless
    /// the theme is held (then the hold is cleared).
    #[doc(alias = "cothemedll_entrypoint_5")]
    #[doc(alias = "func_800FE8BC")]
    pub fn theme_state_changed(&mut self, env: &mut dyn MusicEnvironment, from: i32, to: i32) {
        if from == DUCKED_STATE {
            // A negative volume takes the request away.
            self.fade_non_theme_tracks(env, -1, STATE_FADE_STEP, STATE_REQUEST_OWNER);
            self.remove_duck(env, STATE_DUCK);
        }
        match to {
            DUCKED_STATE => {
                self.fade_non_theme_tracks(env, 0, STATE_FADE_STEP, STATE_REQUEST_OWNER);
                self.add_duck(env, STATE_DUCK);
            }
            0 | 2 => {
                if self.theme_hold() == HOLD_NONE {
                    let stop_unmarked = !self.theme.keeps_unmarked_tracks();
                    self.recheck_theme_track(stop_unmarked);
                } else {
                    self.theme.hold = HOLD_NONE;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::MusicSlot;
    use crate::music::slots::tests::started;

    /// An environment with scripted progress flags and map; it logs the flags
    /// the music sets.
    #[derive(Default)]
    struct Env {
        flags: Vec<i32>,
        map: i32,
        set: Vec<i32>,
        taken: Vec<i32>,
        cached: bool,
        evicted: Vec<i32>,
    }

    impl MusicEnvironment for Env {
        fn asset_type(&mut self, _: i32) -> u32 {
            9
        }
        fn asset_is_cached(&mut self, _: i32) -> bool {
            self.cached
        }
        fn mark_next_load_as_map_asset(&mut self) {}
        fn load_asset(&mut self, _: i32) -> Option<Vec<u8>> {
            None
        }
        fn hold_last_asset(&mut self) {}
        fn pin_last_asset(&mut self) {}
        fn unpin_asset(&mut self, _: i32) {}
        fn release_asset(&mut self, _: i32) {}
        fn evict_asset(&mut self, id: i32) {
            self.evicted.push(id);
        }
        fn set_progress_flag(&mut self, flag: i32) {
            self.set.push(flag);
        }
        fn progress_flag(&mut self, flag: i32) -> i32 {
            i32::from(self.flags.contains(&flag))
        }
        fn take_progress_flag(&mut self, flag: i32) -> i32 {
            self.taken.push(flag);
            let was = self.progress_flag(flag);
            self.flags.retain(|&f| f != flag);
            was
        }
        fn current_map(&mut self) -> i32 {
            self.map
        }
        fn game_mode(&mut self) -> u8 {
            0
        }
        fn clock(&mut self, _: &mut [MusicSlot; crate::music::SLOT_COUNT]) -> u64 {
            0
        }
    }

    fn entry(map: i16, track: i16, variant: i16, variation: i16) -> ThemeMapEntry {
        ThemeMapEntry {
            map,
            track_word: (track << 2) | variant,
            variation_entry: variation,
        }
    }

    /// A music whose level tables hold three maps, one override and two modes.
    fn music_with_tables() -> Music {
        let mut music = started();
        music.tables.level_theme = LevelThemeTables {
            entries: vec![
                entry(10, 3, 1, 5),
                entry(20, 7, 2, 6),
                entry(-6, 9, 0, 7),
                ThemeMapEntry::default(),
            ],
            overrides: vec![
                MapOverride {
                    map: 30,
                    replacement: -6,
                    flag: 0x4EE,
                },
                MapOverride::default(),
            ],
            variation_modes: vec![
                VariationMode { map: 20, mode: 4 },
                VariationMode { map: 10, mode: 2 },
                VariationMode { map: -1, mode: 0 },
            ],
        };
        music.tables.track_volumes = vec![0x1111; 168];
        music
    }

    #[test]
    fn a_map_counts_as_its_replacement_while_the_override_flag_is_set() {
        let music = music_with_tables();
        let mut env = Env::default();
        // Without the flag map 30 has no entry: entry 0.
        assert_eq!(music.level_theme_entry(&mut env, 30), 0);
        env.flags.push(0x4EE);
        assert_eq!(music.level_theme_entry(&mut env, 30), 2);
        assert_eq!(music.level_theme_entry(&mut env, 20), 1);
        assert_eq!(music.variation_entry_of_map(&mut env, 20), 6);
    }

    #[test]
    fn the_entry_splits_its_track_word_into_a_track_and_a_variant() {
        assert_eq!(entry(1, 12, 3, 0).track(), 12);
        assert_eq!(entry(1, 12, 3, 0).variant(), 3);
        // -4 is "no track".
        let none = ThemeMapEntry {
            map: 1,
            track_word: -4,
            variation_entry: 0,
        };
        assert_eq!(none.track(), -1);
        assert_eq!(none.variant(), 0);
    }

    #[test]
    fn setting_up_the_theme_takes_the_track_variant_and_mode_of_the_map() {
        let mut music = music_with_tables();
        music.theme.active = true;
        music.theme.hold = 0;
        let mut env = Env {
            map: 20,
            ..Env::default()
        };
        music.set_up_level_theme(&mut env);
        let theme = &music.theme;
        assert_eq!((theme.main_track, theme.track_variant), (7, 2));
        assert_eq!(theme.volume_limit, 0x1111);
        assert_eq!(theme.variation_mode, 4);
        assert_eq!((theme.zone_group, theme.zone_volume), (-1, -1));
        assert_eq!((theme.variant, theme.section), (0xFF, -1));
        assert!(theme.volume_dirty && theme.aux_started && !theme.volume_set);
        assert_eq!(theme.tempo_factor, 1.0);
    }

    #[test]
    fn a_theme_state_of_two_is_left_alone_but_for_its_zone_cache() {
        let mut music = music_with_tables();
        music.theme.active = true;
        music.theme.hold = 2;
        music.theme.main_track = 55;
        music.theme.stopped = true;
        let mut env = Env {
            map: 20,
            ..Env::default()
        };
        music.set_up_level_theme(&mut env);
        assert_eq!(music.theme.main_track, 55);
        assert!(!music.theme.stopped);
        assert_eq!(music.theme.zone_group, -1);
    }

    #[test]
    fn a_map_without_a_track_sets_the_default_volume_limit() {
        let mut music = music_with_tables();
        music.tables.level_theme.entries[1].track_word = -4;
        music.theme.active = true;
        let mut env = Env {
            map: 20,
            ..Env::default()
        };
        music.set_up_level_theme(&mut env);
        assert_eq!(music.theme.main_track, -1);
        assert_eq!(music.theme.volume_limit, 0x4E20);
    }

    #[test]
    fn the_theme_keeps_the_ambient_sources_between_maps_of_one_group() {
        let mut music = music_with_tables();
        let mut env = Env {
            map: 0xB8,
            ..Env::default()
        };
        music.keep_theme_between_linked_maps(&mut env, 0xC6);
        assert_eq!(env.set, vec![0x675]);
        music.keep_theme_between_linked_maps(&mut env, 0x127);
        music.keep_theme_between_linked_maps(&mut env, 0x1);
        assert_eq!(env.set, vec![0x675]);
        env.map = 0x12F;
        music.keep_theme_between_linked_maps(&mut env, 0x130);
        music.keep_theme_between_linked_maps(&mut env, 0xB8);
        assert_eq!(env.set, vec![0x675, 0x675]);
    }

    #[test]
    fn entering_state_one_ducks_the_music_and_leaving_it_takes_that_back() {
        let mut music = music_with_tables();
        let mut env = Env::default();
        music.theme_state_changed(&mut env, 0, 1);
        assert_eq!(music.theme.duck_counts[2], 1);
        music.theme_state_changed(&mut env, 1, 3);
        assert_eq!(music.theme.duck_counts[2], 0);
    }

    #[test]
    fn a_change_to_state_zero_restarts_the_track_unless_the_theme_is_kept() {
        let mut music = music_with_tables();
        let mut env = Env::default();
        music.theme.main_track = 7;
        music.theme.hold = 1;
        music.theme_state_changed(&mut env, 3, 0);
        assert_eq!(music.theme.hold, 0);
        assert_eq!(music.theme.retry, 0);
        // The track does not play (no track manager slot has it): retry.
        music.theme_state_changed(&mut env, 3, 2);
        assert_eq!(music.theme.retry, 1);
    }

    #[test]
    fn a_change_of_map_to_the_playing_track_keeps_the_theme() {
        let mut music = music_with_tables();
        let mut env = Env {
            map: 10,
            ..Env::default()
        };
        music.theme.main_track = 3;
        music.theme.stopped = false;
        music.switch_level_theme(&mut env, 10);
        assert_eq!(music.theme.hold, 1);
        assert!(music.theme.stopped && music.theme.map_changed);
        // The second change finds the theme stopped: it fades out instead.
        music.theme.hold = 0;
        music.switch_level_theme(&mut env, 10);
        assert_eq!(music.theme.hold, 0);
    }

    #[test]
    fn the_link_ducks_and_restores_the_music_for_the_sound_sources() {
        use crate::music::MusicLink;
        use crate::sfx::MusicRequests;

        let mut music = music_with_tables();
        let mut env = Env::default();
        {
            let mut link = MusicLink {
                music: &mut music,
                env: &mut env,
            };
            link.duck_music(4);
            link.duck_music(4);
            link.restore_music(4);
        }
        assert_eq!(music.theme.duck_counts[4], 1);
        assert!(music.theme.ducks_changed);
        // A request of 0 counts in category 7 in the game mode 0xD only; the
        // link asks the environment.
        let mut link = MusicLink {
            music: &mut music,
            env: &mut env,
        };
        link.duck_music(0);
        assert_eq!(music.theme.duck_counts[0], 1);
    }

    #[test]
    fn the_link_stops_every_slot_and_unloads_the_tracks_no_slot_plays() {
        use crate::music::{FIRST_TRACK_ASSET, MusicLink};
        use crate::sfx::MusicRequests;

        let mut music = music_with_tables();
        music.track_count = 3;
        for (k, slot) in music.slots.iter_mut().enumerate() {
            slot.track = [1, 7, 7, 9, -1, 2][k];
        }
        let mut env = Env {
            cached: true,
            ..Env::default()
        };
        {
            let mut link = MusicLink {
                music: &mut music,
                env: &mut env,
            };
            // Tracks 1 and 2 are played; only track 0 is unloaded.
            link.unload_unused_music();
        }
        assert_eq!(env.evicted, vec![FIRST_TRACK_ASSET]);
        {
            let mut link = MusicLink {
                music: &mut music,
                env: &mut env,
            };
            link.stop_all_music();
        }
        assert!(music.slots.iter().all(|slot| slot.track == -1));
    }

    #[test]
    fn setting_up_a_level_clears_the_pointers_of_the_per_frame_update() {
        let mut music = music_with_tables();
        music.theme.duck_counts[LEVEL_DUCK] = 3;
        music.theme.applied_entry = 0x1234;
        music.theme.duck_fade_time = 1.5;
        let mut env = Env {
            map: 20,
            ..Env::default()
        };
        music.init_level_theme(&mut env);
        assert_eq!(music.theme.duck_counts[LEVEL_DUCK], 0);
        assert_eq!(music.theme.applied_entry, 0);
        assert_eq!(music.theme.duck_fade_time, 0.0);
        assert_eq!(music.theme.entry_index, 6);
    }
}
