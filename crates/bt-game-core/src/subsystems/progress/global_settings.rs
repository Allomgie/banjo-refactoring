//! `subsystems::progress::global_settings`: the options that belong to no game file, and their EEPROM copies (TUs `gl/obaldata.c`
//! and `gl/obalsettings.c`, wave 4d unit `l4/saves`).
//!
//! The options are the widescreen switch, the screen offset and the sound mode. They live in global game flags (0xBB9, 0xBBA,
//! 0xBC0, 0xBC6) and are saved as a 0x80-byte image in one of two EEPROM copies: a version byte, the global flags' bytes, the
//! minigames' global bytes, and the checksum. A save writes the copy that is not the valid one and erases the other.
//!
//! Ported here: the 21 originals of the two TUs.
//! - `glglobaldata_entrypoint_0` → [`settings_image_len`] (no caller reads it).
//! - `glglobaldata_entrypoint_1`, `func_80800124_glglobaldata` → [`settings_version_matches`], the version byte of the build.
//! - `glglobaldata_entrypoint_2`, `_3`, `_4` → [`apply_settings_image`], [`build_settings_image`], [`clear_settings_image`].
//! - `glglobalsettings_entrypoint_0`, `func_80800034_glglobalsettings` → [`reset_settings`], [`reapply_settings`].
//! - `func_80800084_glglobalsettings` (an allocation) → the arrays and `Box`es of the callers.
//! - `func_808000A4_glglobalsettings`, `func_80800114_glglobalsettings`, `func_80800168_glglobalsettings` →
//!   [`load_settings_copy`], [`erase_other_copies`], [`best_settings_copy`].
//! - `glglobalsettings_entrypoint_1`, `func_80800278_glglobalsettings`, `_2` → [`load_settings`], [`store_settings_copy`],
//!   [`save_settings_if_changed`].
//! - `glglobalsettings_entrypoint_3` to `_8` → [`widescreen_enabled`], [`set_widescreen`], [`screen_offset`], [`set_screen_offset`],
//!   [`sound_mode`], [`set_sound_mode`].
//!
//! Equivalence decisions:
//! - **`best_settings_copy` answers the last valid copy.** When both copies are valid the other one is erased (inside a load).
//!   The original passes the image back through a swapped buffer; the port returns it.
//! - **`save_settings_if_changed`** writes copy 0 unless copy 0 is the valid one, then copy 1; with no valid copy it writes copy 0.
//! - **`set_screen_offset` clamps above only** (0x3F after the bias): the only caller clamps the offset before. The arithmetic of
//!   the bias wraps like the original's 32-bit one.
//! - **A sound mode outside 0 to 3** indexes the original's table beside its end; the port panics (index out of range). The
//!   callers pass 0 to 3 (the mode comes from a 2-bit counter or from the menu).

use super::save_checksum::write_checksum;
use super::save_data::SaveProviders;
use super::save_store::{
    SaveError, SettingsImage, StorageWorld, erase_settings, read_settings, with_retries,
    write_settings,
};
use crate::subsystems::progress::{GameFlag, ProgressState, ProgressWorld};

/// The widescreen switch (`GFLAG_BB9_WIDESCREEN_ENABLED`).
const WIDESCREEN: GameFlag = GameFlag(0xBB9);
/// The screen offset's x, a 6-bit counter from this flag.
const SCREEN_OFFSET_X: GameFlag = GameFlag(0xBBA);
/// The screen offset's y, a 6-bit counter from this flag.
const SCREEN_OFFSET_Y: GameFlag = GameFlag(0xBC0);
/// The sound mode, a 2-bit counter from this flag.
const SOUND_MODE: GameFlag = GameFlag(0xBC6);

/// The bits of an offset counter.
const OFFSET_BITS: i32 = 6;
/// The bits of the sound mode.
const SOUND_MODE_BITS: i32 = 2;
/// The bias that makes the offsets non-negative in their counters.
const BIAS_X: i32 = 0x20;
const BIAS_Y: i32 = 0x28;
/// The largest biased offset a counter holds.
const OFFSET_MAX: i32 = 0x3F;
/// The sound mode the defaults select.
const DEFAULT_SOUND_MODE: i32 = 1;

/// The version byte of the settings image.
const VERSION: u8 = 8;
/// The settings copies of the EEPROM.
const COPIES: u8 = 2;

/// A row of the sound-mode table: what the audio output takes for a mode (the original's `D_80800560_glglobalsettings`, ROM
/// content read by the loader, D-11).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoundModeRow {
    /// The argument of `func_80012F0C`.
    pub output: i16,
    /// The second argument of `func_80012F34` for both channels.
    pub volume: i16,
}

/// The settings' initialised data (ROM content: wave 4d unit `l4/saves`, T2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaveTables {
    /// `D_80800560_glglobalsettings`: the four sound modes.
    pub sound_modes: [SoundModeRow; 4],
}

/// The world's copy of [`SaveTables`].
pub trait SaveTablesWorld {
    /// The settings' tables.
    fn save_tables(&self) -> &SaveTables;
}

/// The audio output's two settings (`core1/1E2A0E0`; `bt_audio`, not yet ported).
pub trait AudioBackendWorld {
    /// `func_80012F0C`: the output mode.
    fn set_output_mode(&mut self, output: i16);
    /// `func_80012F34`: the volume of a channel (0 or 1).
    fn set_channel_volume(&mut self, channel: u8, volume: i16);
}

/// The video output's settings (`core1/1E2C940`; `bt_render`, not yet ported).
pub trait GfxBackendWorld {
    /// `set_widescreen` ([`bt_render`'s `WidescreenSetting::set`]).
    fn set_widescreen(&mut self, enabled: bool);
    /// `func_80015670`: puts the picture at its default position before an offset is set.
    fn reset_screen_position(&mut self);
}

/// The environment of the settings: the game flags, the EEPROM, the section providers, the audio and video outputs and the tables.
pub trait SettingsWorld:
    ProgressWorld
    + ProgressState
    + StorageWorld
    + SaveProviders
    + AudioBackendWorld
    + GfxBackendWorld
    + SaveTablesWorld
{
}

impl<
    W: ProgressWorld
        + ProgressState
        + StorageWorld
        + SaveProviders
        + AudioBackendWorld
        + GfxBackendWorld
        + SaveTablesWorld,
> SettingsWorld for W
{
}

/// The two byte blocks the image carries after its version byte, in order (the original's table `D_80800230_glglobaldata`).
#[derive(Clone, Copy)]
enum Provider {
    /// The global flags' bytes (`func_800DABF0`).
    GlobalFlags,
    /// The minigames' global bytes (`func_800D21B0`).
    MinigameGlobals,
}

impl Provider {
    const ALL: [Self; 2] = [Self::GlobalFlags, Self::MinigameGlobals];

    /// The provider's bytes.
    fn bytes<W: ProgressState + SaveProviders>(self, world: &mut W) -> &mut [u8] {
        match self {
            Self::GlobalFlags => world.progress_mut().flags.global_bytes(),
            Self::MinigameGlobals => world.minigames_global_bytes(),
        }
    }
}

/// The bytes of the image without its checksum: the version byte and every provider's block (`glglobaldata_entrypoint_0`; the
/// original's callers do not read the result).
#[doc(alias = "glglobaldata_entrypoint_0")]
pub fn settings_image_len<W: ProgressState + SaveProviders>(world: &mut W) -> usize {
    1 + Provider::ALL
        .into_iter()
        .map(|provider| provider.bytes(world).len())
        .sum::<usize>()
}

/// Whether the image's version byte is the current one (`glglobaldata_entrypoint_1`).
#[doc(alias = "glglobaldata_entrypoint_1")]
pub fn settings_version_matches(image: &SettingsImage) -> bool {
    image[0] == VERSION
}

/// Applies the image: copies each provider's block out of it (`glglobaldata_entrypoint_2`).
///
/// # Panics
///
/// When the providers' blocks do not fit the image (the original reads beside its buffer).
#[doc(alias = "glglobaldata_entrypoint_2")]
pub fn apply_settings_image<W: ProgressState + SaveProviders>(
    world: &mut W,
    image: &SettingsImage,
) {
    let mut offset = 1;
    for provider in Provider::ALL {
        let bytes = provider.bytes(world);
        bytes.copy_from_slice(&image[offset..offset + bytes.len()]);
        offset += bytes.len();
    }
}

/// Builds the image of the running settings: the version byte, every provider's block and the checksum
/// (`glglobaldata_entrypoint_3`, `func_80800124_glglobaldata`).
///
/// # Panics
///
/// When the providers' blocks do not fit the image.
#[doc(alias = "glglobaldata_entrypoint_3")]
#[doc(alias = "func_80800124_glglobaldata")]
pub fn build_settings_image<W: ProgressState + SaveProviders>(
    world: &mut W,
    image: &mut SettingsImage,
) {
    clear_settings_image(image);
    image[0] = VERSION;
    let mut offset = 1;
    for provider in Provider::ALL {
        let bytes = provider.bytes(world);
        image[offset..offset + bytes.len()].copy_from_slice(bytes);
        offset += bytes.len();
    }
    write_checksum(image);
}

/// Clears the image (`glglobaldata_entrypoint_4`).
#[doc(alias = "glglobaldata_entrypoint_4")]
pub fn clear_settings_image(image: &mut SettingsImage) {
    *image = [0; 0x80];
}

/// Sets the defaults: widescreen off, the screen at its default position, sound mode 1 (`glglobalsettings_entrypoint_0`).
#[doc(alias = "glglobalsettings_entrypoint_0")]
pub fn reset_settings<W: SettingsWorld>(world: &mut W) {
    set_widescreen(world, false);
    set_screen_offset(world, 0, 0);
    set_sound_mode(world, DEFAULT_SOUND_MODE);
}

/// Applies the stored options to the outputs: widescreen, the sound mode, the screen offset (`func_80800034_glglobalsettings`).
#[doc(alias = "func_80800034_glglobalsettings")]
pub fn reapply_settings<W: SettingsWorld>(world: &mut W) {
    let widescreen = widescreen_enabled(world);
    set_widescreen(world, widescreen);
    let mode = sound_mode(world);
    set_sound_mode(world, mode);
    let (x, y) = screen_offset(world);
    set_screen_offset(world, x, y);
}

/// Reads one settings copy, up to three tries; the image is cleared when no try succeeds (`func_808000A4_glglobalsettings`).
///
/// # Errors
///
/// The last read's error.
#[doc(alias = "func_808000A4_glglobalsettings")]
pub fn load_settings_copy<W: StorageWorld>(
    world: &mut W,
    copy: u8,
    image: &mut SettingsImage,
) -> Result<(), SaveError> {
    let result = with_retries(|| read_settings(world, copy, image));
    if result.is_err() {
        clear_settings_image(image);
    }
    result
}

/// Erases every settings copy but `keep` (`func_80800114_glglobalsettings`); the erase's errors are ignored.
#[doc(alias = "func_80800114_glglobalsettings")]
pub fn erase_other_copies<W: StorageWorld>(world: &mut W, keep: Option<u8>) {
    for copy in (0..COPIES).filter(|&copy| Some(copy) != keep) {
        let _ = erase_settings(world, copy);
    }
}

/// Reads both copies and answers the last valid one with its image; with two valid copies the other one is erased
/// (`func_80800168_glglobalsettings`).
#[doc(alias = "func_80800168_glglobalsettings")]
#[doc(alias = "func_80800084_glglobalsettings")]
pub fn best_settings_copy<W: StorageWorld>(world: &mut W) -> Option<(u8, Box<SettingsImage>)> {
    let mut best = None;
    let mut valid = 0;
    for copy in 0..COPIES {
        let mut image = Box::new([0; 0x80]);
        if load_settings_copy(world, copy, &mut image).is_ok() {
            best = Some((copy, image));
            valid += 1;
        }
    }
    if let (Some((copy, _)), true) = (&best, valid >= 2) {
        erase_other_copies(world, Some(*copy));
    }
    best
}

/// Loads the settings from the EEPROM and applies them; without a valid copy the defaults are set (`glglobalsettings_entrypoint_1`).
#[doc(alias = "glglobalsettings_entrypoint_1")]
pub fn load_settings<W: SettingsWorld>(world: &mut W) {
    match best_settings_copy(world) {
        None => reset_settings(world),
        Some((_, image)) => {
            apply_settings_image(world, &image);
            reapply_settings(world);
        }
    }
}

/// Writes an image to a settings copy, up to three tries, and reads it back (the read's result is ignored)
/// (`func_80800278_glglobalsettings`).
///
/// # Errors
///
/// The last write's error.
#[doc(alias = "func_80800278_glglobalsettings")]
pub fn store_settings_copy<W: StorageWorld>(
    world: &mut W,
    copy: u8,
    image: &SettingsImage,
) -> Result<(), SaveError> {
    with_retries(|| {
        write_settings(world, copy, image)?;
        let mut verify = [0u8; 0x80];
        let _ = load_settings_copy(world, copy, &mut verify);
        Ok(())
    })
}

/// Saves the settings to the copy that is not the valid one and erases the stale copy, when the "global flags changed" flag is set;
/// the flag is cleared after a successful save (`glglobalsettings_entrypoint_2`).
///
/// # Errors
///
/// The error of the write.
#[doc(alias = "glglobalsettings_entrypoint_2")]
pub fn save_settings_if_changed<W: SettingsWorld>(world: &mut W) -> Result<(), SaveError> {
    if !world.progress_flag(GameFlag::GLOBAL_FLAGS_CHANGED) {
        return Ok(());
    }
    let valid = best_settings_copy(world).map(|(copy, _)| copy);
    let mut image = [0u8; 0x80];
    build_settings_image(world, &mut image);
    let target = u8::from(valid == Some(0));
    store_settings_copy(world, target, &image)?;
    erase_other_copies(world, Some(target));
    world.clear_progress_flag(GameFlag::GLOBAL_FLAGS_CHANGED);
    Ok(())
}

/// Whether the widescreen option is on (`glglobalsettings_entrypoint_3`).
#[doc(alias = "glglobalsettings_entrypoint_3")]
pub fn widescreen_enabled<W: ProgressWorld>(world: &mut W) -> bool {
    world.progress_flag(WIDESCREEN)
}

/// Switches the widescreen option, on the video output and in its flag (`glglobalsettings_entrypoint_4`).
#[doc(alias = "glglobalsettings_entrypoint_4")]
pub fn set_widescreen<W: ProgressWorld + GfxBackendWorld>(world: &mut W, enabled: bool) {
    GfxBackendWorld::set_widescreen(world, enabled);
    world.store_progress_flag(WIDESCREEN, i32::from(enabled));
}

/// The screen offset: the two counters less their biases (`glglobalsettings_entrypoint_5`).
#[doc(alias = "glglobalsettings_entrypoint_5")]
pub fn screen_offset<W: ProgressWorld>(world: &mut W) -> (i32, i32) {
    let x = world
        .progress_counter(SCREEN_OFFSET_X, OFFSET_BITS)
        .wrapping_sub(BIAS_X);
    let y = world
        .progress_counter(SCREEN_OFFSET_Y, OFFSET_BITS)
        .wrapping_sub(BIAS_Y);
    (x, y)
}

/// Sets the screen offset: resets the picture's position, then stores the biased offsets, each capped at 0x3F
/// (`glglobalsettings_entrypoint_6`). A value below the bias is not clamped (as the original).
#[doc(alias = "glglobalsettings_entrypoint_6")]
pub fn set_screen_offset<W: ProgressWorld + GfxBackendWorld>(world: &mut W, x: i32, y: i32) {
    world.reset_screen_position();
    let x = x.wrapping_add(BIAS_X).min(OFFSET_MAX);
    let y = y.wrapping_add(BIAS_Y).min(OFFSET_MAX);
    world.set_progress_counter(SCREEN_OFFSET_X, x, OFFSET_BITS);
    world.set_progress_counter(SCREEN_OFFSET_Y, y, OFFSET_BITS);
}

/// The sound mode, 0 to 3 (`glglobalsettings_entrypoint_7`).
#[doc(alias = "glglobalsettings_entrypoint_7")]
pub fn sound_mode<W: ProgressWorld>(world: &mut W) -> i32 {
    world.progress_counter(SOUND_MODE, SOUND_MODE_BITS)
}

/// Sets the sound mode: the audio output takes the mode's row, both channels its volume, and the counter stores the mode
/// (`glglobalsettings_entrypoint_8`).
///
/// # Panics
///
/// For a mode outside 0 to 3 (the original reads beside its table).
#[doc(alias = "glglobalsettings_entrypoint_8")]
pub fn set_sound_mode<W: ProgressWorld + AudioBackendWorld + SaveTablesWorld>(
    world: &mut W,
    mode: i32,
) {
    let row = world.save_tables().sound_modes[usize::try_from(mode).expect("sound mode below 0")];
    world.set_output_mode(row.output);
    world.set_channel_volume(0, row.volume);
    world.set_channel_volume(1, row.volume);
    world.set_progress_counter(SOUND_MODE, mode, SOUND_MODE_BITS);
}

#[cfg(test)]
mod tests {
    use super::super::save_checksum::{checksum_matches, write_checksum};
    use super::super::save_slots::test_support::World;
    use super::*;
    use crate::actors::player::AbilityId;
    use crate::subsystems::progress::{LevelId, Progress, ProgressState};

    /// The test world of the save code, with the settings' services: audio and video calls are logged.
    struct Settings {
        base: World,
        tables: SaveTables,
        log: Vec<String>,
    }

    impl Settings {
        fn new() -> Self {
            let row = |output, volume| SoundModeRow { output, volume };
            Self {
                base: World::new(),
                tables: SaveTables {
                    sound_modes: [row(10, 11), row(20, 21), row(30, 31), row(40, 41)],
                },
                log: Vec::new(),
            }
        }
    }

    impl ProgressState for Settings {
        fn progress(&self) -> &Progress {
            &self.base.progress
        }
        fn progress_mut(&mut self) -> &mut Progress {
            &mut self.base.progress
        }
    }

    impl StorageWorld for Settings {
        fn eeprom_read(&mut self, offset: u32, buf: &mut [u8]) -> bool {
            self.base.eeprom_read(offset, buf)
        }
        fn eeprom_write(&mut self, offset: u32, buf: &[u8]) -> bool {
            self.base.eeprom_write(offset, buf)
        }
        fn eeprom_kind(&mut self) -> u8 {
            self.base.eeprom_kind()
        }
    }

    impl SaveProviders for Settings {
        fn collectibles_save_len(&mut self) -> usize {
            unimplemented!()
        }
        fn collectibles_save_read(&mut self, _: &[u8]) {
            unimplemented!()
        }
        fn collectibles_save_write(&mut self, _: &mut [u8]) {
            unimplemented!()
        }
        fn minigames_save_len(&mut self) -> usize {
            unimplemented!()
        }
        fn minigames_save_read(&mut self, _: &[u8]) {
            unimplemented!()
        }
        fn minigames_save_write(&mut self, _: &mut [u8]) {
            unimplemented!()
        }
        fn minigames_global_bytes(&mut self) -> &mut [u8] {
            self.base.minigames_global_bytes()
        }
    }

    impl AudioBackendWorld for Settings {
        fn set_output_mode(&mut self, output: i16) {
            self.log.push(format!("output {output}"));
        }
        fn set_channel_volume(&mut self, channel: u8, volume: i16) {
            self.log.push(format!("volume {channel} {volume}"));
        }
    }

    impl GfxBackendWorld for Settings {
        fn set_widescreen(&mut self, enabled: bool) {
            self.log.push(format!("widescreen {enabled}"));
        }
        fn reset_screen_position(&mut self) {
            self.log.push("position".to_string());
        }
    }

    impl SaveTablesWorld for Settings {
        fn save_tables(&self) -> &SaveTables {
            &self.tables
        }
    }

    impl ProgressWorld for Settings {
        fn progress_flag(&mut self, flag: GameFlag) -> bool {
            self.base.progress.flags.get(flag)
        }
        fn set_progress_flag(&mut self, flag: GameFlag) {
            self.base.progress.flags.set(flag);
        }
        fn clear_progress_flag(&mut self, flag: GameFlag) {
            self.base.progress.flags.clear(flag);
        }
        fn replace_progress_flag(&mut self, _: GameFlag, _: bool) -> bool {
            unimplemented!()
        }
        fn update_play_time(&mut self) {
            unimplemented!()
        }
        fn store_progress_flag(&mut self, flag: GameFlag, value: i32) {
            self.base.progress.flags.store(flag, value);
        }
        fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32 {
            self.base.progress.flags.counter(first, bits)
        }
        fn set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32) {
            self.base.progress.flags.set_counter(first, value, bits);
        }
        fn increment_progress_counter(&mut self, _: GameFlag, _: i32) -> i32 {
            unimplemented!()
        }
        fn count_progress_flags(&mut self, _: GameFlag, _: i32) -> i32 {
            unimplemented!()
        }
        fn ability_learned(&mut self, _: AbilityId) -> bool {
            unimplemented!()
        }
        fn ability_used(&mut self, _: AbilityId) -> bool {
            unimplemented!()
        }
        fn use_ability(&mut self, _: AbilityId) {
            unimplemented!()
        }
        fn learn_ability_announced(&mut self, _: AbilityId, _: i32) {
            unimplemented!()
        }
        fn set_ability_learned(&mut self, _: AbilityId, _: i32) {
            unimplemented!()
        }
        fn set_ability_used(&mut self, _: AbilityId, _: i32) {
            unimplemented!()
        }
        fn save_settings_if_changed(&mut self) -> i32 {
            unimplemented!()
        }
        fn widescreen_enabled(&mut self) -> bool {
            unimplemented!()
        }
        fn abilities_hook(&mut self) {
            unimplemented!()
        }
        fn progress_word(&mut self) -> i32 {
            unimplemented!()
        }
        fn set_progress_word(&mut self, _: i32) {
            unimplemented!()
        }
        fn saved_flag(&mut self, _: &[u8], _: GameFlag) -> Option<bool> {
            unimplemented!()
        }
        fn saved_total_time(&mut self, _: &[u8]) -> Option<i32> {
            unimplemented!()
        }
        fn saved_level_time(&mut self, _: &[u8], _: LevelId) -> Option<i32> {
            unimplemented!()
        }
    }

    /// Puts a valid settings copy with the marker byte into the EEPROM.
    fn put_copy(world: &mut Settings, copy: usize, marker: u8) {
        let mut image = [0u8; 0x80];
        image[0] = 8;
        image[1..13].fill(marker);
        image[13..18].fill(marker);
        write_checksum(&mut image);
        world.base.eeprom[copy * 0x80..copy * 0x80 + 0x80].copy_from_slice(&image);
    }

    #[test]
    fn the_defaults_are_widescreen_off_no_offset_and_sound_mode_one() {
        let mut world = Settings::new();
        reset_settings(&mut world);
        assert_eq!(
            world.log,
            [
                "widescreen false",
                "position",
                "output 20",
                "volume 0 21",
                "volume 1 21"
            ]
        );
        assert!(!widescreen_enabled(&mut world));
        assert_eq!(screen_offset(&mut world), (0, 0));
        assert_eq!(sound_mode(&mut world), 1);
    }

    #[test]
    fn the_widescreen_option_goes_to_the_video_output_and_its_flag() {
        let mut world = Settings::new();
        set_widescreen(&mut world, true);
        assert_eq!(world.log, ["widescreen true"]);
        assert!(world.base.progress.flags.get(WIDESCREEN));
        set_widescreen(&mut world, false);
        assert!(!widescreen_enabled(&mut world));
    }

    #[test]
    fn the_screen_offset_is_stored_with_its_bias() {
        let mut world = Settings::new();
        set_screen_offset(&mut world, 5, -7);
        assert_eq!(world.log, ["position"]);
        assert_eq!(world.base.progress.flags.counter(SCREEN_OFFSET_X, 6), 0x25);
        assert_eq!(world.base.progress.flags.counter(SCREEN_OFFSET_Y, 6), 0x21);
        assert_eq!(screen_offset(&mut world), (5, -7));
    }

    #[test]
    fn the_screen_offset_is_capped_above_only() {
        let mut world = Settings::new();
        set_screen_offset(&mut world, 0x1F, 0x17);
        assert_eq!(screen_offset(&mut world), (0x1F, 0x17));
        set_screen_offset(&mut world, 0x20, 0x18);
        assert_eq!(screen_offset(&mut world), (0x1F, 0x17));
        set_screen_offset(&mut world, 1000, 1000);
        assert_eq!(screen_offset(&mut world), (0x1F, 0x17));
        // Below the bias the biased value is negative: the counter keeps its low bits.
        set_screen_offset(&mut world, -0x20, -0x28);
        assert_eq!(screen_offset(&mut world), (-0x20, -0x28));
    }

    #[test]
    fn the_sound_mode_sets_the_output_both_channels_and_its_counter() {
        let mut world = Settings::new();
        set_sound_mode(&mut world, 3);
        assert_eq!(world.log, ["output 40", "volume 0 41", "volume 1 41"]);
        assert_eq!(sound_mode(&mut world), 3);
        set_sound_mode(&mut world, 0);
        assert_eq!(world.log[3..], ["output 10", "volume 0 11", "volume 1 11"]);
        assert_eq!(sound_mode(&mut world), 0);
    }

    #[test]
    #[should_panic(expected = "sound mode below 0")]
    fn a_negative_sound_mode_panics_with_its_message() {
        set_sound_mode(&mut Settings::new(), -1);
    }

    #[test]
    #[should_panic]
    fn a_sound_mode_beyond_the_table_panics() {
        set_sound_mode(&mut Settings::new(), 4);
    }

    #[test]
    fn reapplying_sets_widescreen_then_the_sound_mode_then_the_offset() {
        let mut world = Settings::new();
        world.base.progress.flags.set(WIDESCREEN);
        world.base.progress.flags.set_counter(SOUND_MODE, 2, 2);
        world
            .base
            .progress
            .flags
            .set_counter(SCREEN_OFFSET_X, 0x30, 6);
        world
            .base
            .progress
            .flags
            .set_counter(SCREEN_OFFSET_Y, 0x10, 6);
        reapply_settings(&mut world);
        assert_eq!(
            world.log,
            [
                "widescreen true",
                "output 30",
                "volume 0 31",
                "volume 1 31",
                "position"
            ]
        );
        assert_eq!(screen_offset(&mut world), (0x10, -0x18));
    }

    #[test]
    fn the_image_holds_the_version_the_global_flags_the_minigame_bytes_and_a_checksum() {
        let mut world = Settings::new();
        world.base.progress.flags.global.fill(0x5A);
        world.base.minigame_globals = [1, 2, 3, 4, 5];
        let mut image = [0xEEu8; 0x80];
        build_settings_image(&mut world, &mut image);
        assert_eq!(image[0], 8);
        assert_eq!(image[1..13], [0x5A; 12]);
        assert_eq!(image[13..18], [1, 2, 3, 4, 5]);
        assert_eq!(image[18..0x78], [0; 0x78 - 18]);
        assert!(checksum_matches(&image));
        assert!(settings_version_matches(&image));
        assert_eq!(settings_image_len(&mut world), 18);
        // An apply restores both blocks.
        let mut other = Settings::new();
        apply_settings_image(&mut other, &image);
        assert_eq!(other.base.progress.flags.global, [0x5A; 12]);
        assert_eq!(other.base.minigame_globals, [1, 2, 3, 4, 5]);
        clear_settings_image(&mut image);
        assert_eq!(image, [0; 0x80]);
        assert!(!settings_version_matches(&image));
    }

    #[test]
    fn a_copy_of_another_version_does_not_match() {
        let mut image = [0u8; 0x80];
        image[0] = 9;
        assert!(!settings_version_matches(&image));
        image[0] = 8;
        assert!(settings_version_matches(&image));
    }

    #[test]
    fn no_valid_copy_means_no_best_copy() {
        let mut world = Settings::new();
        assert!(best_settings_copy(&mut world).is_none());
    }

    #[test]
    fn the_best_copy_is_the_last_valid_one_and_a_second_valid_copy_erases_the_other() {
        let mut world = Settings::new();
        put_copy(&mut world, 0, 7);
        let (copy, image) = best_settings_copy(&mut world).unwrap();
        assert_eq!((copy, image[1]), (0, 7));
        assert!(world.base.calls.iter().all(|call| !call.0));
        put_copy(&mut world, 1, 9);
        world.base.calls.clear();
        let (copy, image) = best_settings_copy(&mut world).unwrap();
        assert_eq!((copy, image[1]), (1, 9));
        assert_eq!(world.base.calls.last(), Some(&(true, 0, 8)));
        assert_eq!(world.base.calls.iter().filter(|call| call.0).count(), 1);
    }

    #[test]
    fn a_copy_that_fails_to_read_is_tried_three_times_and_cleared() {
        let mut world = Settings::new();
        put_copy(&mut world, 0, 7);
        world.base.fail_reads = 2;
        let mut image = [1u8; 0x80];
        assert_eq!(load_settings_copy(&mut world, 0, &mut image), Ok(()));
        world.base.fail_reads = 3;
        assert_eq!(
            load_settings_copy(&mut world, 0, &mut image),
            Err(SaveError::ReadFailed)
        );
        assert_eq!(image, [0; 0x80]);
    }

    #[test]
    fn loading_without_a_valid_copy_sets_the_defaults() {
        let mut world = Settings::new();
        load_settings(&mut world);
        assert_eq!(world.log.len(), 5);
        assert_eq!(sound_mode(&mut world), 1);
    }

    #[test]
    fn loading_a_valid_copy_applies_the_flags_and_the_outputs() {
        let mut world = Settings::new();
        let mut source = Settings::new();
        source.base.progress.flags.set(WIDESCREEN);
        source.base.progress.flags.set_counter(SOUND_MODE, 3, 2);
        let mut image = [0u8; 0x80];
        build_settings_image(&mut source, &mut image);
        world.base.eeprom[0x80..0x100].copy_from_slice(&image);
        load_settings(&mut world);
        assert!(world.base.progress.flags.get(WIDESCREEN));
        assert_eq!(sound_mode(&mut world), 3);
        assert_eq!(world.log[0], "widescreen true");
        assert_eq!(world.log[1], "output 40");
    }

    #[test]
    fn nothing_is_saved_while_the_changed_flag_is_clear() {
        let mut world = Settings::new();
        assert_eq!(save_settings_if_changed(&mut world), Ok(()));
        assert!(world.base.calls.is_empty());
    }

    #[test]
    fn a_save_without_a_valid_copy_writes_copy_zero() {
        let mut world = Settings::new();
        world
            .base
            .progress
            .flags
            .set(GameFlag::GLOBAL_FLAGS_CHANGED);
        assert_eq!(save_settings_if_changed(&mut world), Ok(()));
        let writes: Vec<_> = world.base.calls.iter().filter(|call| call.0).collect();
        assert_eq!(writes, [&(true, 0, 0x80), &(true, 0x80, 8)]);
        assert!(
            !world
                .base
                .progress
                .flags
                .get(GameFlag::GLOBAL_FLAGS_CHANGED)
        );
        assert!(checksum_matches(&world.base.eeprom[..0x80]));
    }

    #[test]
    fn a_save_writes_the_copy_that_is_not_the_valid_one() {
        let mut world = Settings::new();
        put_copy(&mut world, 0, 7);
        world
            .base
            .progress
            .flags
            .set(GameFlag::GLOBAL_FLAGS_CHANGED);
        assert_eq!(save_settings_if_changed(&mut world), Ok(()));
        let writes: Vec<_> = world.base.calls.iter().filter(|call| call.0).collect();
        assert_eq!(writes, [&(true, 0x80, 0x80), &(true, 0, 8)]);
        let mut world = Settings::new();
        put_copy(&mut world, 1, 7);
        world
            .base
            .progress
            .flags
            .set(GameFlag::GLOBAL_FLAGS_CHANGED);
        assert_eq!(save_settings_if_changed(&mut world), Ok(()));
        let writes: Vec<_> = world.base.calls.iter().filter(|call| call.0).collect();
        assert_eq!(writes, [&(true, 0, 0x80), &(true, 0x80, 8)]);
    }

    #[test]
    fn a_failed_save_keeps_the_changed_flag() {
        let mut world = Settings::new();
        world
            .base
            .progress
            .flags
            .set(GameFlag::GLOBAL_FLAGS_CHANGED);
        world.base.fail_writes = 3;
        assert_eq!(
            save_settings_if_changed(&mut world),
            Err(SaveError::WriteFailed)
        );
        assert!(
            world
                .base
                .progress
                .flags
                .get(GameFlag::GLOBAL_FLAGS_CHANGED)
        );
    }

    #[test]
    fn the_other_copy_is_erased_except_the_kept_one() {
        let mut world = Settings::new();
        erase_other_copies(&mut world, Some(1));
        erase_other_copies(&mut world, Some(0));
        erase_other_copies(&mut world, None);
        assert_eq!(
            world.base.calls,
            [(true, 0, 8), (true, 0x80, 8), (true, 0, 8), (true, 0x80, 8)][..1]
                .iter()
                .chain(&[(true, 0x80, 8), (true, 0, 8), (true, 0x80, 8)])
                .copied()
                .collect::<Vec<_>>()
        );
    }
}
