//! The per-map fog: which ranges a map enables, and the two commands that
//! hand the fog to the RSP and the RDP.
//!
//! Ported from `core2/1EAC200.c` (decomp `dd255b2`): the six functions of
//! the fog. The rest of that file counts the props of the cube grid per
//! height layer (`bt_game::world`).
//!
//! # What the original does
//!
//! A map's table entry (`D_8011B530`, initialised data of the build and so
//! ROM content: an argument here) gives up to two fog ranges, each a colour
//! and a near and far distance. The block `D_8012B320` keeps the enabled
//! ranges, the number of them, the colour that was chosen last, and one
//! flag, `status`, that says whether the fog colour has been put into the
//! display list since the fog last changed.
//!
//! Each frame the fog factor is written first: the camera's near and far
//! clip distances and the chosen range's near and far distance give a
//! multiplier and an offset, which the RSP turns the depth of a vertex into
//! a fog factor with. The fog colour follows once, with the first
//! [`FogState::emit_fog_color`] after the flag was cleared. The flag is
//! cleared by every fog factor, and by every screen tint
//! ([`super::tint`]), which draws in the RDP's fog colour and so loses the
//! chosen one ([`FogState::invalidate_color`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800D2910` | [`FogState::enable_range`] |
//! | `func_800D2970` | [`FogState::reset`] |
//! | `func_800D298C` | [`FogState::load_map`] |
//! | `func_800D2A44` | [`FogState::emit_fog_factor`] |
//! | `func_800D2C54` | [`FogState::emit_fog_color`] |
//! | `func_800D2CC4` | [`FogState::invalidate_color`] |
//!
//! Nothing is deferred.
//!
//! # Equivalence decisions
//!
//! - **The block `D_8012B320`** is [`FogState`]: the count of enabled
//!   ranges at +0, the flag at +1, the two ranges of 0x14 bytes from +4 and
//!   the chosen colour at +0x2C. The two bytes of the ranges the original
//!   never writes (+1 and +0xA of each) are not modelled. The flag and the
//!   `enabled` byte of a range are booleans: the original only ever stores 0
//!   and 1 there, and only tests them.
//! - **The index of a range** is [`FogRangeSlot`], not an integer:
//!   `func_800D2910` is called with 0 and 1 only (its one caller is
//!   `func_800D298C`), and a larger index would write past the block.
//! - **The table entry** is [`FogMapEntry`], decoded from the 16 bytes of
//!   the build's table. The table ends with an entry whose map is -1;
//!   [`FogState::load_map`] stops there, or at the end of the slice.
//! - **Calls into the rest of the game** go through [`FogEnvironment`], in
//!   the original's order and only on the paths where it calls: the
//!   current map, the chain that finds the player of the current pane and
//!   its camera, and the camera's clip range (`func_800E3CB8`, which
//!   `bt_render::camera::view::View::clip_range` ports; the specification
//!   stubs it). The `void *` that `func_800A9478` and `func_800A93E4` appear
//!   to take and return in this file are player indices and a handle
//!   (see the report).
//! - **Float to integer.** The multiplier and the offset are converted with
//!   `truncate_to_i32` (R-4.5b): a clip range for which the quotients
//!   leave the `i32` range stops the game on the console and panics here.
//!   Both are then clamped to ±0x7FFF, which is what the 16-bit halves of
//!   the command hold.

use bt_core::math::color::Rgba8;
use bt_core::math::float::truncate_to_i32;

use crate::gfx::display_list::{Command, DisplayList};

/// The ranges a map can enable (the array in `D_8012B320`).
pub const FOG_RANGE_COUNT: usize = 2;

/// The end of the map table: the `map` of the last entry.
const END_OF_TABLE: i16 = -1;

/// The largest magnitude of the multiplier and the offset: the command
/// holds 16 bits, and the original keeps both out of -0x8000.
const FOG_FACTOR_LIMIT: i32 = 0x7FFF;

/// Which of a map's two fog ranges.
///
/// The original picks the second range when the player's camera reports the
/// underwater flag (`func_8010FFD8`) or when there is no player at all, and
/// the first range when it reports none. The flag is the `submerged` byte
/// of the camera's underwater effect (`+0xC`, set by `func_801151C4` from a
/// ray up to the water surface, `bt_render::effects::underwater`), so the
/// names are right: the second range is the one under water.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FogRangeSlot {
    /// The first range (index 0): the camera is not underwater.
    Surface,
    /// The second range (index 1): the camera is underwater, or there is no
    /// player.
    Submerged,
}

impl FogRangeSlot {
    /// The slot of the original's index 0 or 1.
    pub const fn from_index(index: usize) -> Option<FogRangeSlot> {
        match index {
            0 => Some(FogRangeSlot::Surface),
            1 => Some(FogRangeSlot::Submerged),
            _ => None,
        }
    }

    /// The original's index.
    pub const fn index(self) -> usize {
        match self {
            FogRangeSlot::Surface => 0,
            FogRangeSlot::Submerged => 1,
        }
    }
}

/// One entry of the build's per-map fog table (`D_8011B530`, 16 bytes).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FogMapEntry {
    /// The map the entry is for; -1 ends the table.
    pub map: i16,
    /// Bit 0 enables the first range, bit 1 the second.
    pub flags: u8,
    /// The distance at which the fog starts.
    pub near: f32,
    /// The distance at which the fog is full.
    pub far: f32,
    /// The fog colour: red, green, blue, alpha.
    pub color: [u8; 4],
}

/// One fog range of the state block (0x14 bytes).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FogRange {
    /// Whether the map enables this range.
    pub enabled: bool,
    /// The colour: red, green, blue, alpha, each in an `s16`.
    pub color: [i16; 4],
    /// The distance at which the fog starts.
    pub near: f32,
    /// The distance at which the fog is full.
    pub far: f32,
}

/// What the fog asks of the rest of the game. The methods name the
/// originals; they carry no `doc(alias)` (porting guide §5).
pub trait FogEnvironment {
    /// The id of the current map. The original's `func_800EA05C`.
    fn current_map(&mut self) -> i32;

    /// The index of the pane that is drawn now. The original's
    /// `func_800A89F8` (`bt_render::gfx::split_screen::SplitScreen::current`).
    fn current_pane(&mut self) -> i32;

    /// The player whose pane it is, or -1. The original's `func_800A9478`.
    fn pane_player(&mut self, pane: i32) -> i32;

    /// Whether `player` is a player in use (0 to 7). The original's
    /// `func_800F6BE4`; the fog tests its answer against 0.
    fn player_in_use(&mut self, player: i32) -> bool;

    /// The camera handle of `player`. The original's `func_800A93E4`.
    fn player_camera(&mut self, player: i32) -> i32;

    /// Whether the camera has its underwater effect. The original's
    /// `func_8010FFD8`; the fog tests its answer against 0.
    fn camera_underwater(&mut self, camera: i32) -> bool;

    /// The camera's near and far clip distances. The original's
    /// `func_800E3CB8` (`View::clip_range` of `bt_render::camera::view`).
    fn clip_range(&mut self) -> (f32, f32);
}

/// The fog of the frame: the block `D_8012B320`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FogState {
    /// How many ranges the map enabled (+0).
    pub enabled_ranges: u8,
    /// Whether the fog colour is in the display list already (+1).
    pub color_sent: bool,
    /// The two ranges (+4, +0x18).
    pub ranges: [FogRange; FOG_RANGE_COUNT],
    /// The colour chosen by the last [`FogState::emit_fog_factor`] (+0x2C).
    pub color: [i16; 4],
}

impl FogState {
    /// A state of zeroed memory.
    pub const fn new() -> FogState {
        FogState {
            enabled_ranges: 0,
            color_sent: false,
            ranges: [FogRange {
                enabled: false,
                color: [0; 4],
                near: 0.0,
                far: 0.0,
            }; FOG_RANGE_COUNT],
            color: [0; 4],
        }
    }

    /// Enables a range from a table entry and counts it. The colour bytes
    /// of the entry become the `s16` values of the range.
    #[doc(alias = "func_800D2910")]
    pub fn enable_range(&mut self, slot: FogRangeSlot, entry: &FogMapEntry) {
        let range = &mut self.ranges[slot.index()];
        range.enabled = true;
        range.color = entry.color.map(i16::from);
        range.near = entry.near;
        range.far = entry.far;
        self.enabled_ranges = self.enabled_ranges.wrapping_add(1);
    }

    /// Switches the fog off: both ranges, the flag and the count.
    #[doc(alias = "func_800D2970")]
    pub fn reset(&mut self) {
        for range in &mut self.ranges {
            range.enabled = false;
        }
        self.color_sent = false;
        self.enabled_ranges = 0;
    }

    /// Switches the fog off and enables the ranges the table gives the
    /// current map: every entry for it, in table order, up to the entry
    /// whose map is -1.
    #[doc(alias = "func_800D298C")]
    pub fn load_map(&mut self, env: &mut impl FogEnvironment, table: &[FogMapEntry]) {
        let map = env.current_map();
        self.reset();
        for entry in table.iter().take_while(|entry| entry.map != END_OF_TABLE) {
            if i32::from(entry.map) == map {
                if entry.flags & 1 != 0 {
                    self.enable_range(FogRangeSlot::Surface, entry);
                }
                if entry.flags & 2 != 0 {
                    self.enable_range(FogRangeSlot::Submerged, entry);
                }
            }
        }
    }

    /// Writes the RSP's fog factor for the range that applies to the
    /// current pane, and remembers the range's colour.
    ///
    /// Nothing happens when the fog is off, when the range that applies is
    /// not enabled, or when the camera's near and far distance are equal.
    ///
    /// # Panics
    ///
    /// Where the console stops in a float-to-integer conversion (R-4.5b).
    #[doc(alias = "func_800D2A44")]
    pub fn emit_fog_factor(&mut self, list: &mut DisplayList, env: &mut impl FogEnvironment) {
        if self.enabled_ranges == 0 {
            return;
        }
        let pane = env.current_pane();
        let player = env.pane_player(pane);
        // Without a player the submerged range applies.
        let underwater = if env.player_in_use(player) {
            let camera = env.player_camera(player);
            env.camera_underwater(camera)
        } else {
            true
        };
        let slot = if underwater {
            FogRangeSlot::Submerged
        } else {
            FogRangeSlot::Surface
        };
        if !self.ranges[slot.index()].enabled {
            return;
        }
        let (near_z, far_z) = env.clip_range();
        let depth_range = far_z - near_z;
        if far_z == near_z {
            return;
        }
        let range = self.ranges[slot.index()];
        self.color = range.color;
        let (multiplier, offset) = if far_z < range.near {
            (0, 0)
        } else {
            let scale = (2.0 * far_z) / depth_range;
            let fog_at_near = (1.0 - near_z / range.near) * scale - 1.0;
            let fog_at_far = (1.0 - near_z / range.far) * scale - 1.0;
            let inverse = 1.0 / (fog_at_far - fog_at_near);
            (
                truncate_to_i32(256.0 * inverse),
                truncate_to_i32(-256.0 * fog_at_near * inverse),
            )
        };
        let multiplier = multiplier.clamp(-FOG_FACTOR_LIMIT, FOG_FACTOR_LIMIT);
        let offset = offset.clamp(-FOG_FACTOR_LIMIT, FOG_FACTOR_LIMIT);
        list.push(Command::SetFogFactor {
            multiplier: multiplier as i16,
            offset: offset as i16,
        });
        self.invalidate_color();
    }

    /// Writes the fog colour, once: it does nothing while the flag says the
    /// colour is in the list.
    #[doc(alias = "func_800D2C54")]
    pub fn emit_fog_color(&mut self, list: &mut DisplayList) {
        if !self.color_sent {
            list.push(Command::SetFogColor(Rgba8::new(
                self.color[0] as u8,
                self.color[1] as u8,
                self.color[2] as u8,
                self.color[3] as u8,
            )));
            self.color_sent = true;
        }
    }

    /// Notes that the RDP's fog colour is no longer the chosen one, so that
    /// the next [`FogState::emit_fog_color`] writes it again.
    #[doc(alias = "func_800D2CC4")]
    pub fn invalidate_color(&mut self) {
        self.color_sent = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Env {
        map: i32,
        player: bool,
        underwater: bool,
        clip: (f32, f32),
    }

    impl FogEnvironment for Env {
        fn current_map(&mut self) -> i32 {
            self.map
        }
        fn current_pane(&mut self) -> i32 {
            0
        }
        fn pane_player(&mut self, pane: i32) -> i32 {
            pane
        }
        fn player_in_use(&mut self, _player: i32) -> bool {
            self.player
        }
        fn player_camera(&mut self, player: i32) -> i32 {
            player
        }
        fn camera_underwater(&mut self, _camera: i32) -> bool {
            self.underwater
        }
        fn clip_range(&mut self) -> (f32, f32) {
            self.clip
        }
    }

    fn entry(map: i16, flags: u8) -> FogMapEntry {
        FogMapEntry {
            map,
            flags,
            near: 100.0,
            far: 900.0,
            color: [1, 2, 3, 4],
        }
    }

    fn env() -> Env {
        Env {
            map: 3,
            player: true,
            underwater: false,
            clip: (10.0, 1000.0),
        }
    }

    #[test]
    fn a_map_enables_the_ranges_its_flags_name() {
        let mut state = FogState::new();
        state.load_map(&mut env(), &[entry(2, 3), entry(3, 2), entry(-1, 3)]);
        assert_eq!(state.enabled_ranges, 1);
        assert!(!state.ranges[0].enabled && state.ranges[1].enabled);
        assert_eq!(state.ranges[1].color, [1, 2, 3, 4]);
    }

    #[test]
    fn the_table_ends_at_the_entry_for_no_map() {
        let mut state = FogState::new();
        state.load_map(&mut env(), &[entry(-1, 3), entry(3, 3)]);
        assert_eq!(state.enabled_ranges, 0);
    }

    #[test]
    fn the_fog_colour_is_written_once() {
        let mut state = FogState::new();
        state.color = [255, 256, -1, 0x1234];
        let mut list = DisplayList::new();
        state.emit_fog_color(&mut list);
        state.emit_fog_color(&mut list);
        assert_eq!(
            list.commands(),
            [Command::SetFogColor(Rgba8::new(255, 0, 255, 0x34))]
        );
        state.invalidate_color();
        state.emit_fog_color(&mut list);
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn equal_clip_distances_write_nothing() {
        let mut state = FogState::new();
        state.load_map(&mut env(), &[entry(3, 1), entry(-1, 0)]);
        let mut list = DisplayList::new();
        let mut env = env();
        env.clip = (5.0, 5.0);
        state.emit_fog_factor(&mut list, &mut env);
        assert!(list.is_empty());
    }

    #[test]
    fn a_range_that_is_not_enabled_writes_nothing() {
        let mut state = FogState::new();
        state.load_map(&mut env(), &[entry(3, 1), entry(-1, 0)]);
        let mut list = DisplayList::new();
        let mut env = env();
        env.underwater = true;
        state.emit_fog_factor(&mut list, &mut env);
        assert!(list.is_empty());
    }

    #[test]
    fn a_fog_that_starts_beyond_the_far_plane_has_no_effect() {
        let mut state = FogState::new();
        state.load_map(&mut env(), &[entry(3, 1), entry(-1, 0)]);
        state.ranges[0].near = 5000.0;
        let mut list = DisplayList::new();
        state.emit_fog_factor(&mut list, &mut env());
        assert_eq!(
            list.commands(),
            [Command::SetFogFactor {
                multiplier: 0,
                offset: 0
            }]
        );
    }
}
