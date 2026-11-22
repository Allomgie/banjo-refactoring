//! HUD logic, the glue to the pause menu, and counters.
//!
//! Wave 4b's step K0-D declared this module's shared items: the counter id
//! [`HudItem`] (T30), the state [`Hud`] (S12) with its records
//! ([`HealthDisplay`], [`Counters`], [`CounterSlots`], [`HudTables`]), the
//! state trait [`UiState`] (F12) and the service trait [`UiWorld`] (F32 and
//! the methods `g4/ui.md` adds by R-up and R-leaf). The module is one file
//! (`g4/ui.md` section 6), which the functions of `core2/1E7AB30.c`,
//! `core2/1E99980.c`, `core2/1EABAC0.c` and `core2/1ED3900.c` fill.
//!
//! **Ported so far (the first rest, `rest_ui_a`, and the second, `rest_ui_a2`).**
//!
//! | Original | Port |
//! |---|---|
//! | `func_800A1240`, `func_800A1294`, `func_800A1364`, `func_800A13B0`, `func_800A1450`, `func_800A1624` | [`set_health_transformation`], [`show_health_display`], [`reset_health_display`], [`prepare_health_display`], [`update_health_display`], [`set_health_display`] |
//! | `func_800A13A0`, `func_800A1658`, `func_800A1694`, `func_800A16A4`, `func_800A16B0`, `func_800A16BC` | [`HealthDisplay`]'s methods |
//! | `func_800C08F8`, `func_800C0920`, `func_800C0948` | [`open_pause_menu`], [`close_pause_menu`], [`update_pause_menu`] |
//! | `func_800C0984`, `func_800C0FD8`, `func_800C0A34` | [`draw_pause_layer`], [`show_paused_frame`], [`pause_pressed`] |
//! | `func_800C0A2C` | [`reset_pause_layer`] (empty) |
//! | `func_800C0BB4` | [`Hud::pausing_player`] |
//! | `func_800C0F8C`, `func_800C1044` | [`keep_paused_frame`], [`resume_world_drawing`] |
//! | `func_800D21D0`, `func_800D21F0`, `func_800D225C`, `func_800D22C8`, `func_800D2438` | [`Counters`]'s methods |
//! | `func_800D22E0`, `func_800D2398` | [`show_entry`], [`counter_visible`] |
//!
//! `func_800C08C0` (the defragmentation of the pause menu's record) is dropped
//! (D-20: the record is a `Box`; nothing can observe its address). The rest of
//! the plan's functions (the counters' updates and setters, the slots) belong
//! to a later part.
//!
//! The second rest declared the service methods its functions needed (decision
//! D-4b-5): nine on `PlayerWorld` (the health table, the party's bytes, the
//! air meter), `SessionWorld::game_sub_mode`, `ModelWorld::release_deferred_assets`
//! and `collect_unused_assets`, [`ScreenEffectWorld::transition_finished`]
//! (the one trait in stage F's `world.rs`, D-4b-9) and the trait
//! [`InputWorld`] of this file. The transformation travels as the original's
//! `int` (as `PlayerWorld::main_player_transformation` does): the shared type
//! `TransformationId` is not on main.
//!
//! Original globals: `D_80127090` is [`Hud::health`], `D_80128AF0`,
//! `D_80128AF4`, `D_8011A7D0` and `D_80128B00` are [`Hud::pause_menu`],
//! [`Hud::pausing_player`], [`Hud::world_drawn`] and
//! [`Hud::pause_release_countdown`], `D_8011AFB0` and `D_8012B2C0` are
//! [`Hud::counters`], `D_80123880` and `D_801357B0` are [`Hud::slots`]. The
//! records of 4d L4's leaves ([`PauseMenu`], [`Infobar`], [`DialogPictures`],
//! [`InfobarItem`], [`InfobarStyle`]) are provisional.
//!
//! **Equivalence decisions.**
//!
//! - \[E\] The counters' functions take the item, not the entry pointer of the
//!   original (`func_800D22E0`, `func_800D2398` get both; every caller passes
//!   the table's entry of the item): the entry is read from the table. The
//!   oracle gives the original the entry as an object of its own, which the
//!   adapter puts into the table.
//! - \[E\] The slots' functions that a later part ports (`func_800FA708`,
//!   `func_800FA9B4`, `func_800FA8E8`) are reached through [`UiWorld`] until
//!   then; the later part replaces the calls by direct ones.
//! - \[E\] An item outside 0xC0..0x11A and a group outside the groups' table
//!   panic (the original reads beside its tables, DEVIATIONS: glitch
//!   candidates); so does `func_800D22C8` on an empty group.
//! - \[E\] `func_800D225C`'s dead load through a pointer it has not set yet is
//!   not ported (Q-4b4-9; the oracle shows no difference).
//! - \[E\] The counter functions of the later part (`func_800D2748`,
//!   `func_800D2498`, `func_800D24E8`, `func_800D284C`) are reached through
//!   [`UiWorld`] (`set_counter_style`, `show_counter`, `set_counter`,
//!   `hide_counter`) until then; `func_800D2820` (the wrapper of
//!   `func_800D2398`, whose result passes through) is [`counter_visible`], a
//!   direct call.
//! - \[E\] `func_800C0A34` asks the transition pool, the dialog, the player
//!   and the cutscene in the original's order, including the calls the
//!   original makes although the transition already forbids the pause
//!   (`func_800F6438` and `func_800DB9B0` run whatever the first chain gave).
//! - \[E\] `func_800FFD10(2)` of `func_800C0FD8` is `release_stale_resources(false)`
//!   (every actor: the original's argument 1 stands for ten at most).
//! - \[E\] The pause menu is the original's word (`D_80128AF0`, tested against
//!   0) as an `Option<Box<PauseMenu>>`; the leaf's `new` never fails (plan C5).

use crate::actors::framework::world::{FrameworkWorld, ModelWorld, PlayerWorld, ScreenEffectWorld};
use crate::actors::player::PlayerSlot;
use crate::session::SessionWorld;
use crate::subsystems::cheats::{Cheat, CheatWorld};
use crate::subsystems::cutscene::CutsceneWorld;
use crate::subsystems::dialog::DialogWorld;
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use crate::subsystems::timers::{TimerSlot, TimerWorld};
use crate::world::manager::{ManagerWorld, MapId, MapOptions};
use bt_core::math::float::truncate_to_i32;
use bt_render::gfx::display_list::DisplayList;

// =============================================================== T: types

/// T30 \[fixed 4b T30; O5 narrowed: 0xC0..0x11B, Q-4b4-7\]. An item the counters
/// show (entry `item - 0xC0` of the counter table).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct HudItem(pub u32);

impl HudItem {
    /// N10 \[fixed\]. The first item of the table (code: the TU's offset).
    pub const FIRST: Self = Self(0xC0);
    /// N11 \[fixed\]. The table's length (code: the loops' bound 91).
    pub const COUNT: usize = 91;
    /// N12 \[preferred, Q-4b4-3\]. The health counter (health and maximum of the
    /// main player's transformation, `func_800A1294`).
    pub const HEALTH: Self = Self(0xCF);
    /// N13 \[preferred, Q-4b4-3\]. The second health counter (its style is set
    /// with the first, `func_800A1240`).
    pub const HEALTH_SECOND: Self = Self(0xCD);
    /// N14 \[preferred, Q-4b4-3\]. The counter hidden on a change of
    /// transformation unless the new one is 0x11 (`func_800A1450`).
    pub const TRANSFORMATION_COUNTER: Self = Self(0xC9);
}

/// T10 \[fixed 4b S12; fields preferred\]. The state of `subsystems::ui`.
#[derive(Clone, Debug, PartialEq)]
pub struct Hud {
    /// `D_80127090` (bytes 0 to 9).
    pub health: HealthDisplay,
    /// `D_80128AF0` \[O4: tested against 0 once per user; P2-54\]: the pause
    /// menu, 4d L4's record (R-object), made by L4's `new_pause_menu` and
    /// freed by its `free_pause_menu` (which address this field).
    pub pause_menu: Option<Box<PauseMenu>>,
    /// `D_80128AF4`: the player who paused (`func_800C0A34` stores, `func_800C0BB4` reads).
    pub pausing_player: PlayerSlot,
    /// `D_8011A7D0` \[O1: its first value is ROM content\]: the world was drawn
    /// in the last frame (`func_800C0984`).
    pub world_drawn: u8,
    /// `D_80128B00`: frames until the paused game releases its assets.
    pub pause_release_countdown: i32,
    /// `D_8011AFB0`, `D_8012B2C0`: the counters.
    pub counters: Counters,
    /// `D_80123880`, `D_801357B0`: the counters' places on the screen.
    pub slots: CounterSlots,
    /// The ROM tables of the TU parts (T15).
    pub tables: HudTables,
    /// NEW \[P2-54: Q-4dL4-14; R-leaf\]: the dialog pictures' record, 4d L4's
    /// `DialogPictures` (`screen_text` T3).
    pub dialog_pictures: DialogPictures,
}

/// T11 \[preferred\]. The health display (`D_80127090`, ten bytes, by index).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HealthDisplay {
    /// Byte 0 \[O1\]: a level was entered (`func_800A13A0`); handled next frame.
    pub level_entered: u8,
    /// Byte 1 \[O1\]: show once the screen transition has ended.
    pub show_after_transition: u8,
    /// Byte 2 \[O1\]: the map hides the display on entry (its record's flag 0x1000).
    pub hidden_on_entry: u8,
    /// Byte 3 \[O1\]: refill the health on the next frame (a party swap on entry).
    pub refill_pending: u8,
    /// Byte 4 (`D_80127094`) \[O1\]: re-read the transformation next frame.
    pub refresh_pending: u8,
    /// Byte 5 [wraps: `u8` counter, `func_800A16BC`]: the map's or callers'
    /// hold on the automatic display (0 lets it show).
    pub hold: u8,
    /// Byte 6: the transformation shown (its low byte).
    pub transformation: u8,
    /// Byte 7 (`D_80127097`) \[O2\]: a pending change of transformation.
    pub change: TransformationChange,
    /// Byte 8: the transformation to change to.
    pub next_transformation: u8,
    /// Byte 9 (`D_80127099`): the counters' style of the transformation.
    pub style: u8,
}

/// T12 [preferred; O2: newtype, a byte the callers read back raw (`func_800A16A4`)].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TransformationChange(pub u8);

impl TransformationChange {
    pub const NONE: Self = Self(0);
    /// Show the new transformation's health when the old counters are gone.
    pub const SWITCH: Self = Self(1);
    /// Only hide (`func_800A1694`, the duo's swap).
    pub const HIDE: Self = Self(2);
}

/// T13 \[preferred\]. The counters (`D_8011AFB0[91]`, `D_8012B2C0[48]`).
#[derive(Clone, Debug, PartialEq)]
pub struct Counters {
    /// `D_8011AFB0`, 12 bytes each, by `item - 0xC0`; initial values from the
    /// ROM (T15), changed at run time.
    pub entries: [CounterEntry; HudItem::COUNT],
    /// `D_8012B2C0`: the item each slot shows \[O4: -1 is the one "free" value\].
    pub slot_items: [Option<HudItem>; CounterSlots::COUNT],
}

/// T14 \[preferred\]. One counter (`D_8011AFB0` entry).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CounterEntry {
    /// +0: the group of slots it may take.
    pub group: u8,
    /// +1: its style (the infobar's sub-type; L4's `InfobarItem`).
    pub style: u8,
    /// +2: its variant (passed to the infobar on creation; L4's `InfobarStyle`).
    pub variant: u8,
    /// +3: a byte of the ROM's initial data no function reads; it travels
    /// with nothing (dropped: the table is not moved) \[O10\].
    /// +4 [O4: below 0 is "unused", `func_800D24E8`]: the value it rolls to.
    pub target: i16,
    /// +6: the second number (a maximum, passed to the infobar).
    pub extra: i16,
    /// +8: the value on the screen, rolling towards `target`.
    pub displayed: f32,
}

/// T16 \[preferred\]. The 48 places of counters (`D_80123880`, 28 bytes each).
#[derive(Clone, Debug, PartialEq)]
pub struct CounterSlots {
    pub slots: [CounterSlot; CounterSlots::COUNT],
    /// `D_801357B0` [O1: `func_800FA9A8` stores its argument]: whether the
    /// counters are drawn.
    pub draw_enabled: i32,
}

impl CounterSlots {
    /// \[fixed R-4.11\] The places (code: the loops' bound).
    pub const COUNT: usize = 48;
    /// \[fixed\] The places drawn also in a cutscene or a special sequence
    /// (`D_80123998`, `D_801239B4`, `D_80123D6C`: elements 10, 11, 45).
    pub const ALWAYS_DRAWN: [usize; 3] = [10, 11, 45];
}

/// T17 \[preferred\]. One place (`D_80123880` element).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CounterSlot {
    /// +0, +2: where it rests (ROM's initial data).
    pub rest_x: i16,
    pub rest_y: i16,
    /// +4: the side it slides in from (ROM; odd: vertical).
    pub side: u8,
    /// +5: the layout the infobar is made with (ROM): L4's `Infobar::side`;
    /// named `layout` here because the slot's own `side` (+4) is the slide's.
    pub layout: u8,
    /// +6, +8: where it is.
    pub x: i16,
    pub y: i16,
    /// +0xA, +0xB: the step's direction.
    pub dx: i8,
    pub dy: i8,
    /// +0xC \[O2\]: the slide's phase.
    pub phase: SlidePhase,
    /// +0xD: the slide's step, 0..=10 (the easing table's index).
    pub step: i8,
    /// +0xE: the style it shows (L4's `InfobarItem`; the slot keeps its names).
    pub style: i8,
    /// +0x10 [O1: `func_800FA240` stores its argument]: shown is wanted.
    pub wanted: u8,
    /// +0x11 \[O1\]: shown without its box (`func_800FAAB4`).
    pub hidden: u8,
    /// +0x12: the variant it shows (L4's `InfobarStyle`).
    pub variant: u8,
    /// +0x14: the seconds until it slides out (below 0: never).
    pub timer: f32,
    /// +0x18 \[O4: tested against 0\]: its box, 4d L4's record (R-object).
    pub infobar: Option<Box<Infobar>>,
}

/// T18 [preferred; O2 enum: every writer stores one of the four, the
/// `switch` of `func_800FA2C0` has no default].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SlidePhase {
    #[default]
    Hidden = 0,
    SlidingIn = 1,
    Shown = 2,
    SlidingOut = 3,
}

/// T15 \[fixed R-1.10\]. The TU parts' initialised data, read from the ROM by
/// `bt_game`'s loader: the counters' and slots' first values, the groups'
/// slot lists (`D_8011B45C`), the easing (`D_80123DC0`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HudTables {
    pub groups: Vec<CounterGroup>,
    pub easing: [i8; 10],
}

/// T19 \[preferred\]. A group of slots a counter may take, in the order tried.
#[derive(Clone, Debug, PartialEq)]
pub struct CounterGroup {
    pub slots: Vec<u8>,
}

/// The state trait \[fixed 4b F12\].
#[allow(clippy::too_many_arguments)]
pub trait UiState {
    fn hud(&self) -> &Hud;
    fn hud_mut(&mut self) -> &mut Hud;
}

impl Default for Counters {
    fn default() -> Self {
        Counters {
            entries: std::array::from_fn(|_| CounterEntry::default()),
            slot_items: [None; CounterSlots::COUNT],
        }
    }
}

impl Default for CounterSlots {
    fn default() -> Self {
        CounterSlots {
            slots: std::array::from_fn(|_| CounterSlot::default()),
            draw_enabled: 0,
        }
    }
}

impl Default for Hud {
    fn default() -> Self {
        Hud {
            health: HealthDisplay::default(),
            pause_menu: None,
            pausing_player: PlayerSlot::NONE,
            world_drawn: 0,
            pause_release_countdown: 0,
            counters: Counters::default(),
            slots: CounterSlots::default(),
            tables: HudTables::default(),
            dialog_pictures: DialogPictures::default(),
        }
    }
}

/// The pause menu `_gcnewpause_entrypoint_0` makes. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L4 (`ui::pause_menu`, `ui::infobar`, `screen_text`);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PauseMenu {}

/// One counter's box on the screen, made by `_scinfobar_entrypoint_0`. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L4 (`ui::pause_menu`, `ui::infobar`, `screen_text`);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Infobar {}

/// The dialog pictures' record (`screen_text` T3). **Provisional declaration of wave 4b's step K0-D** (owner: 4d L4 (`ui::pause_menu`, `ui::infobar`, `screen_text`);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DialogPictures {}

/// 4d L4: the infobar's item. **Provisional declaration of wave 4b's step K0-D**.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct InfobarItem(pub i16);

/// 4d L4: the infobar's style. **Provisional declaration of wave 4b's step K0-D**.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct InfobarStyle(pub u8);

/// Up-calls into `subsystems::ui` and its leaves (`pause_menu`, `infobar`; 4b's
/// F32 with the methods the plans add by R-up and R-leaf). The first two
/// methods are 4a's committed ones, the next five the interface plan's, the
/// rest `g4/ui.md`'s additions for the health display, the pause layer, the
/// counters and the counter slots, and the root's calls into its leaves.
#[allow(clippy::too_many_arguments)]
pub trait UiWorld {
    /// Whether the intro text has been seen (`_gcintrotext_entrypoint_1`,
    /// `_chintrotext_entrypoint_2`).
    fn intro_text_seen(&mut self) -> bool;
    /// Spawns the intro text; whether it did.
    fn spawn_intro_text(&mut self, always: bool) -> bool;
    /// `func_800A1450` \[fixed 4b\].
    fn update_health_display(&mut self);
    /// `func_800D2574`, `func_800FA2C0` \[fixed 4b\].
    fn update_counters(&mut self);
    fn update_counter_slots(&mut self);
    /// `func_800D2498` \[fixed 4b\].
    fn show_counter(&mut self, item: HudItem, value: u32, extra: u32);
    /// `func_800D284C` [fixed 4b F32, renamed by P2-28 (Q-4b4-8): it slides the
    /// counter out].
    fn hide_counter(&mut self, item: HudItem) -> bool;
    // -- NEW: the root's other functions with a caller outside the unit
    /// `func_800A1364`, `func_800A13A0`, `func_800A13B0`, `func_800A1624`,
    /// `func_800A1658`, `func_800A1694`, `func_800A16A4`, `func_800A16BC`.
    fn reset_health_display(&mut self);
    fn note_level_entered(&mut self);
    fn prepare_health_display(&mut self, map: MapId);
    fn set_health_display(&mut self, show: i32);
    fn request_transformation_change(&mut self, transformation: u32);
    fn request_health_hide(&mut self);
    fn transformation_change(&mut self) -> TransformationChange;
    fn hold_health_display(&mut self, hold: bool);
    /// `func_800C08F8`, `func_800C0920`, `func_800C0948`, `func_800C0984`,
    /// `func_800C0A2C`, `func_800C0A34`.
    fn open_pause_menu(&mut self);
    fn close_pause_menu(&mut self);
    fn update_pause_menu(&mut self) -> i32;
    fn draw_pause_layer(&mut self, gfx: &mut DisplayList);
    fn reset_pause_layer(&mut self);
    fn pause_pressed(&mut self) -> bool;
    /// `func_800D2438`, `func_800D24E8`, `func_800D2748`, `func_800D2770`,
    /// `func_800D27A4`, `func_800D27C8`, `func_800D27F4`, `func_800D28A0`,
    /// `func_800D28E8`.
    fn reset_counters(&mut self);
    fn set_counter(&mut self, item: HudItem, value: i32, extra: i32) -> bool;
    fn set_counter_style(&mut self, item: HudItem, style: u8);
    fn set_counter_now(&mut self, item: HudItem, value: i32);
    fn counter_style(&mut self, item: HudItem) -> u8;
    fn counter_slot(&mut self, item: HudItem) -> Option<usize>;
    fn counter_settled(&mut self, item: HudItem) -> bool;
    fn flash_counter(&mut self, item: HudItem) -> bool;
    fn counter_variant(&mut self, item: HudItem) -> u8;
    /// `func_800FA010`, `func_800FA508`, `func_800FA660`, `func_800FA708`,
    /// `func_800FA818`, `func_800FA8E8`, `func_800FA934`, `func_800FA9B4`,
    /// `func_800FA9F4`, `func_800FAA34`, `func_800FAAB4`.
    fn reset_counter_slots(&mut self);
    fn draw_counter_slots(&mut self, gfx: &mut DisplayList);
    fn free_counter_slots(&mut self);
    fn show_in_slot(&mut self, value: u32, slot: usize, style: i32, variant: u32) -> bool;
    fn slide_out_slot(&mut self, slot: usize, style: i32) -> bool;
    fn slot_state(&mut self, slot: usize, style: i32) -> Option<bool>;
    fn slot_settled(&mut self, slot: usize, style: i32) -> Option<bool>;
    fn set_slot_extra(&mut self, slot: usize, extra: i32);
    fn set_slot_option(&mut self, slot: usize, value: i32);
    /// `func_800FAA34`: highlight mode 1.
    fn highlight_slot(&mut self, slot: usize);
    fn restyle_slot(&mut self, slot: usize, style: i32) -> bool;
    // -- NEW: the root's calls into its leaves (R-leaf; L4's names and forms, P2-54)
    /// `_gcnewpause_entrypoint_0` .. `_3` (L4 `ui::pause_menu` F1 to F4;
    /// Q-4dL4-9): `new` never fails; the other three address `Hud::pause_menu`;
    /// the run answers `true` on the exit (the root's `update_pause_menu` hands
    /// it on as 0 or 1).
    fn new_pause_menu(&mut self, player: PlayerSlot) -> Box<PauseMenu>;
    fn free_pause_menu(&mut self);
    fn run_pause_menu(&mut self) -> bool;
    fn draw_pause_menu(&mut self, gfx: &mut DisplayList);
    /// L4 `ui::infobar`'s free functions (P2-54: Q-4dL4-11): `_scinfobar_entrypoint_0`
    /// (F1: the slot's style as the item, its layout as the side, its variant
    /// as the style), `_1` (F2), `_2` (F3), `_6` (F6), `_24` (F16). The record's
    /// entry points are `Infobar`'s methods (F4, F5, F7, F10, F11): `_3`
    /// `set_style`, `_4` `set_extra` (`func_800FA9F4`), `_5` `set_tint`, `_7`
    /// `swap_item`, `_8` `set_value`, `_9` `set_max` (`func_800FA9B4`), `_16`
    /// the field `item`, `_21` `is_hidden`, `_22` `is_shown`, `_23` `is_opening`.
    fn new_infobar(&mut self, item: InfobarItem, side: u8, style: InfobarStyle) -> Box<Infobar>;
    fn free_infobar(&mut self, infobar: Box<Infobar>);
    fn update_infobar(&mut self, infobar: &mut Infobar);
    fn show_infobar(&mut self, infobar: &mut Infobar, shown: bool);
    fn draw_infobar(&mut self, gfx: &mut DisplayList, infobar: &mut Infobar, x: i16, y: i16);
}

// =============================================================== F: the platform's frame images

/// What the pause layer draws with: the platform's frame images and their
/// copy (P4-03, Q-4b4-19). Until the lower crates hold the frame buffers
/// this trait stands for them; its methods carry no alias (they are
/// other modules' functions).
pub trait FrameImageWorld {
    /// The frame buffer's image: the original's `func_80014F00`.
    fn frame_buffer_image(&mut self) -> u32;
    /// The spare frame image: the original's `func_8001A0A8`.
    fn spare_frame_image(&mut self) -> u32;
    /// Copies one frame image over the other, writing the copy's commands
    /// into the list: the original's `func_800C0BC0`
    /// (`bt_render::gfx::frame_copy::copy_frame_image`, ported).
    fn copy_frame_image(&mut self, gfx: &mut DisplayList, destination: u32, source: u32);
}

/// The pads (`bt_input::controller`). The plan's own trait (`g4/ui.md`,
/// 4b-4); its method carries no alias.
pub trait InputWorld {
    /// How many frames a pad's Start button has been held, once the pad is
    /// ready: the original's `func_80015FA0`. The pause test compares the
    /// answer with 1.
    fn start_hold_frames_when_ready(&mut self, pad: usize) -> i32;
}

// =============================================================== F: health display (1E7AB30)

/// The map option that hides the health display on entry (the map record's
/// flag 0x1000, `func_800A13B0`).
const HIDES_HEALTH_DISPLAY: MapOptions = MapOptions(0x1000);

/// The game flag that suppresses the health display (`func_800A1294`).
const HEALTH_DISPLAY_SUPPRESSED: GameFlag = GameFlag(0x6B6);

/// The game flags the pause test reads (`func_800C0A34`): the first lets
/// every pad pause, the second takes that back.
const PAUSE_BY_ANY_PAD: GameFlag = GameFlag(0x6B6);
const PAUSE_BY_ANY_PAD_WITHDRAWN: GameFlag = GameFlag(0x6E3);

/// The game mode of the pause (`func_800C0984`).
const PAUSED_GAME_MODE: i16 = 4;

/// F41 \[fixed\]. `func_800A1240`: stores the counters' style of
/// `transformation` and the transformation's low byte, and gives both health
/// counters the style. The transformation is the original's `int`.
#[doc(alias = "func_800A1240")]
pub fn set_health_transformation<W: UiState + UiWorld + PlayerWorld>(
    world: &mut W,
    transformation: i32,
) {
    let style = world.health_display_style(transformation);
    let health = &mut world.hud_mut().health;
    health.style = style;
    health.transformation = transformation as u8;
    world.set_counter_style(HudItem::HEALTH, style);
    world.set_counter_style(HudItem::HEALTH_SECOND, style);
}

/// F42 \[fixed; callers F46, F47 only\]. `func_800A1294`: shows the health
/// counter (`at_once`, or rolling) unless the display refreshes, the game is
/// in multiplayer, flag 0x6B6 or cheat 9 suppresses it, a change of
/// transformation is pending, or the main transformation's maximum is 0.
/// Each condition is asked only when the ones before it passed.
#[doc(alias = "func_800A1294")]
pub fn show_health_display<W>(world: &mut W, at_once: bool)
where
    W: UiState + UiWorld + PlayerWorld + SessionWorld + ProgressWorld + CheatWorld,
{
    if world.hud().health.refresh_pending != 0
        || world.in_multiplayer()
        || world.progress_flag(HEALTH_DISPLAY_SUPPRESSED)
        || world.cheat_active(Cheat::HONEYKING)
        || world.hud().health.change != TransformationChange::NONE
    {
        return;
    }
    let character = world.main_player_transformation();
    let max = world.max_health(character);
    if max == 0 {
        return;
    }
    let health = world.health(character);
    if at_once {
        world.show_counter(HudItem::HEALTH, u32::from(health), u32::from(max));
    } else {
        world.set_counter(HudItem::HEALTH, i32::from(health), i32::from(max));
    }
}

/// F43 \[fixed\]. `func_800A1364`: clears bytes 1 and 0, fills the health
/// table, then sets the starting transformation (F41).
#[doc(alias = "func_800A1364")]
pub fn reset_health_display<W: UiState + UiWorld + PlayerWorld>(world: &mut W) {
    let health = &mut world.hud_mut().health;
    health.show_after_transition = 0;
    health.level_entered = 0;
    world.init_health();
    let transformation = world.starting_transformation();
    set_health_transformation(world, transformation);
}

/// F45 \[fixed\]. `func_800A13B0`: bytes 1 to 5 for a new `map`. Both lookups
/// of the map's record take the argument (the original's first lookup has no
/// argument of its own: the register still holds it, \[D\] confirmed from the
/// machine code). Byte 2 and byte 5 are the record's test of the option 0x1000.
#[doc(alias = "func_800A13B0")]
pub fn prepare_health_display<W: UiState + PlayerWorld + ManagerWorld>(world: &mut W, map: MapId) {
    let record = world.map_record(map);
    let hides = world.record_has(record, HIDES_HEALTH_DISPLAY);
    let health = &mut world.hud_mut().health;
    health.hidden_on_entry = u8::from(hides);
    health.show_after_transition = 0;
    if world.party_swapped_on_entry() {
        let health = &mut world.hud_mut().health;
        health.show_after_transition = 1;
        health.refill_pending = 1;
    }
    if world.swap_running() {
        world.hud_mut().health.show_after_transition = 1;
    }
    world.hud_mut().health.refresh_pending = 1;
    let record = world.map_record(map);
    let hold = world.record_has(record, HIDES_HEALTH_DISPLAY);
    world.hud_mut().health.hold = u8::from(hold);
}

/// F46 \[fixed\]. `func_800A1450`: the frame of the display. In the
/// original's order, one `if` per byte: a refill, a level entered, a refresh
/// of the transformation, the display's time to show (after the transition,
/// else at 1 or 2 health), a change of transformation (hides the counters and
/// switches once none is visible), and last the show itself.
#[doc(alias = "func_800A1450")]
pub fn update_health_display<W>(world: &mut W)
where
    W: UiState
        + UiWorld
        + PlayerWorld
        + ProgressWorld
        + ScreenEffectWorld
        + TimerWorld
        + CheatWorld
        + SessionWorld,
{
    let mut show = false;
    if world.hud().health.refill_pending != 0 {
        let character = world.main_player_transformation();
        world.refill_health_on_change(0, character);
        world.hud_mut().health.refill_pending = 0;
    }
    if world.hud().health.level_entered != 0 {
        if world.main_player_present() != 0 && world.hud().health.hidden_on_entry == 0 {
            world.hud_mut().health.show_after_transition = 1;
        }
        world.hud_mut().health.level_entered = 0;
    }
    if world.hud().health.refresh_pending != 0 {
        let character = world.main_player_transformation();
        set_health_transformation(world, character);
        world.hud_mut().health.refresh_pending = 0;
    }
    if world.hud().health.show_after_transition != 0 {
        if world.transition_finished() {
            show = true;
            world.hud_mut().health.show_after_transition = 0;
        }
    } else {
        let character = world.main_player_transformation();
        let health = world.health(character);
        if health != 0 && health < 3 {
            show = true;
        }
    }
    if world.hud().health.change != TransformationChange::NONE {
        show = false;
        set_health_display(world, 0);
        world.hold_timer(TimerSlot::AIR);
        world.show_air_meter(false);
        let mut visible = counter_visible(world, HudItem::HEALTH)
            || counter_visible(world, HudItem::HEALTH_SECOND);
        if world.hud().health.next_transformation != 0x11 {
            world.hide_counter(HudItem::TRANSFORMATION_COUNTER);
            visible |= counter_visible(world, HudItem::TRANSFORMATION_COUNTER);
        }
        if !visible {
            let pending = world.hud().health.change;
            world.hud_mut().health.change = TransformationChange::NONE;
            if pending == TransformationChange::SWITCH {
                let next = world.hud().health.next_transformation;
                set_health_transformation(world, i32::from(next));
                show_health_display(world, true);
                world.hud_mut().health.next_transformation = 0;
            } else {
                world.hud_mut().health.transformation = 0;
            }
        }
    }
    if world.main_player_present() != 0 && show && world.hud().health.hold == 0 {
        show_health_display(world, false);
    }
}

/// F47 \[fixed; O13 none: K&R without `return`, no caller reads it\].
/// `func_800A1624`: shows the health counter (`show` non-zero) or slides it
/// out.
#[doc(alias = "func_800A1624")]
pub fn set_health_display<W>(world: &mut W, show: i32)
where
    W: UiState + UiWorld + PlayerWorld + SessionWorld + ProgressWorld + CheatWorld,
{
    if show != 0 {
        show_health_display(world, false);
    } else {
        world.hide_counter(HudItem::HEALTH);
    }
}

impl HealthDisplay {
    /// F44 \[fixed\]. `func_800A13A0`: a level was entered; the next frame
    /// handles it.
    #[doc(alias = "func_800A13A0")]
    pub fn note_level_entered(&mut self) {
        self.level_entered = 1;
    }

    /// F48 \[fixed\]. `func_800A1658`: asks for a change of transformation
    /// unless it is the shown one and no other is pending. The argument is
    /// compared whole (a value above 0xFF always differs from the bytes) and
    /// its low byte is stored.
    #[doc(alias = "func_800A1658")]
    pub fn request_change(&mut self, transformation: u32) {
        if transformation != u32::from(self.transformation)
            || (self.next_transformation != 0
                && transformation != u32::from(self.next_transformation))
        {
            self.change = TransformationChange::SWITCH;
            self.next_transformation = transformation as u8;
        }
    }

    /// F49 \[fixed; no `return`: none read\]. `func_800A1694`: asks only to
    /// hide the display (the duo's swap).
    #[doc(alias = "func_800A1694")]
    pub fn request_hide(&mut self) {
        self.change = TransformationChange::HIDE;
    }

    /// F50 \[fixed\]. `func_800A16A4`: the pending change (byte 7), as the
    /// callers read it back.
    #[doc(alias = "func_800A16A4")]
    pub fn change(&self) -> TransformationChange {
        self.change
    }

    /// F50 \[fixed\]. `func_800A16B0`: the counters' style of the
    /// transformation (byte 9). No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800A16B0")]
    pub fn style(&self) -> u8 {
        self.style
    }

    /// F51 \[fixed, wraps\]. `func_800A16BC`: the hold on the automatic
    /// display, one more (`on`) or one less; the byte wraps.
    #[doc(alias = "func_800A16BC")]
    pub fn hold(&mut self, on: bool) {
        self.hold = if on {
            self.hold.wrapping_add(1)
        } else {
            self.hold.wrapping_sub(1)
        };
    }
}

// =============================================================== F: the pause layer (1E99980)

/// F52 \[fixed\]. `func_800C08F8`: makes the pause menu for the player who
/// paused. (`func_800C08C0`, the defrag of this record, is dropped: D-20.)
#[doc(alias = "func_800C08F8")]
pub fn open_pause_menu<W: UiState + UiWorld>(world: &mut W) {
    let player = world.hud().pausing_player;
    let menu = world.new_pause_menu(player);
    world.hud_mut().pause_menu = Some(menu);
}

/// F52 \[fixed\]. `func_800C0920`: frees the pause menu.
#[doc(alias = "func_800C0920")]
pub fn close_pause_menu<W: UiState + UiWorld>(world: &mut W) {
    world.free_pause_menu();
    world.hud_mut().pause_menu = None;
}

/// F52 \[fixed\]. `func_800C0948`: runs the pause menu; 0 without one, else
/// the menu's answer (1 on the exit).
#[doc(alias = "func_800C0948")]
pub fn update_pause_menu<W: UiState + UiWorld>(world: &mut W) -> i32 {
    if world.hud().pause_menu.is_some() {
        i32::from(world.run_pause_menu())
    } else {
        0
    }
}

/// F54 \[fixed\]. `func_800C0A2C`: empty; the original calls it at map load.
/// Kept as an entry point.
#[doc(alias = "func_800C0A2C")]
pub fn reset_pause_layer() {}

/// F53 \[fixed\]. `func_800C0984`: the paused frame's picture. Outside the
/// pause (game mode not 4) the world is drawn again (once, when it was not);
/// in the pause, and only while the sub-mode is 0: on the first frame the
/// deferred assets are released and the frame is kept, on the later ones the
/// kept frame is shown; then the pause menu, if there is one.
#[doc(alias = "func_800C0984")]
pub fn draw_pause_layer<W>(world: &mut W, gfx: &mut DisplayList)
where
    W: UiState
        + UiWorld
        + SessionWorld
        + ModelWorld
        + ManagerWorld
        + FrameworkWorld
        + FrameImageWorld,
{
    if world.game_mode() != PAUSED_GAME_MODE {
        if world.hud().world_drawn == 0 {
            resume_world_drawing(world);
        }
        world.hud_mut().world_drawn = 1;
        return;
    }
    if world.game_sub_mode() == 0 {
        if world.hud().world_drawn != 0 {
            world.release_deferred_assets();
            keep_paused_frame(world, gfx);
            world.hud_mut().world_drawn = 0;
        } else {
            show_paused_frame(world, gfx);
        }
        if world.hud().pause_menu.is_some() {
            world.draw_pause_menu(gfx);
        }
    }
}

/// F55 \[fixed; G: in single player it tests the controlled player but reads
/// pad 0 and stores slot 0\]. `func_800C0A34`: whether a player pressed Start
/// where pausing is allowed (a level, the transition ended and not covering
/// the screen, no dialog); stores that player. Single player: the main player
/// must be present and no cutscene run (both asked whatever the first chain
/// gave), can interact, and pad 0 reports a Start hold of 1 frame; multiplayer:
/// per pad, the flags let any pad pause, or its player is present and can
/// interact.
#[doc(alias = "func_800C0A34")]
pub fn pause_pressed<W>(world: &mut W) -> bool
where
    W: UiState
        + ManagerWorld
        + ScreenEffectWorld
        + DialogWorld
        + SessionWorld
        + PlayerWorld
        + CutsceneWorld
        + ProgressWorld
        + InputWorld,
{
    let mut can_pause = world.current_level().0 != 0
        && world.transition_finished()
        && !world.transition_covers_screen()
        && !world.dialog_active();
    if !world.in_multiplayer() {
        let player = world.main_player();
        let in_play = world.is_present(player) && !world.in_cutscene();
        can_pause &= in_play;
        if can_pause && world.can_interact(player) && world.start_hold_frames_when_ready(0) == 1 {
            world.hud_mut().pausing_player = PlayerSlot(0);
            return true;
        }
        return false;
    }
    if !can_pause {
        return false;
    }
    let count = world.player_count();
    let flags_allow =
        world.progress_flag(PAUSE_BY_ANY_PAD) && !world.progress_flag(PAUSE_BY_ANY_PAD_WITHDRAWN);
    for pad in 0..count {
        if world.start_hold_frames_when_ready(pad as usize) == 1
            && (flags_allow
                || (world.is_present(PlayerSlot(pad)) && world.can_interact(PlayerSlot(pad))))
        {
            world.hud_mut().pausing_player = PlayerSlot(pad);
            return true;
        }
    }
    false
}

/// F56 \[fixed\]. `func_800C0FD8`: shows the kept frame: with the countdown
/// at 0 the cache's unused assets (pass 2) and every actor's stale resources
/// are released, else the countdown counts down; then the spare image is
/// copied over the frame buffer's.
#[doc(alias = "func_800C0FD8")]
pub fn show_paused_frame<W: UiState + ModelWorld + FrameworkWorld + FrameImageWorld>(
    world: &mut W,
    gfx: &mut DisplayList,
) {
    let countdown = world.hud().pause_release_countdown;
    if countdown == 0 {
        world.collect_unused_assets(2);
        world.release_stale_resources(false);
    } else {
        world.hud_mut().pause_release_countdown = countdown.wrapping_sub(1);
    }
    let destination = world.frame_buffer_image();
    let source = world.spare_frame_image();
    world.copy_frame_image(gfx, destination, source);
}

/// F56 \[fixed\]. `func_800C0F8C`: keeps the frame: the world is not drawn,
/// the countdown to the release of the game's assets is 2, and the frame
/// buffer's image is copied into the spare image.
#[doc(alias = "func_800C0F8C")]
pub fn keep_paused_frame<W: UiState + ManagerWorld + FrameImageWorld>(
    world: &mut W,
    gfx: &mut DisplayList,
) {
    world.set_draw_enabled(0);
    world.hud_mut().pause_release_countdown = 2;
    let spare = world.spare_frame_image();
    let frame = world.frame_buffer_image();
    world.copy_frame_image(gfx, spare, frame);
}

/// F56 \[fixed\]. `func_800C1044`: the world is drawn again.
#[doc(alias = "func_800C1044")]
pub fn resume_world_drawing<W: ManagerWorld>(world: &mut W) {
    world.set_draw_enabled(1);
}

impl Hud {
    /// F87 \[fixed\]. `func_800C0BB4`: the player who paused. No caller in
    /// the game (decomp `dd255b2`).
    #[doc(alias = "func_800C0BB4")]
    pub fn pausing_player(&self) -> PlayerSlot {
        self.pausing_player
    }
}

// =============================================================== F: counters (1EABAC0)

impl Counters {
    /// F57 \[fixed R-4.11\]. `func_800D21D0`: the entry of an item.
    ///
    /// # Panics
    ///
    /// Outside the table's items 0xC0..0x11A the original computes a
    /// pointer beside the table: panics ("counter item outside the table",
    /// DEVIATIONS, glitch candidate; C11).
    #[doc(alias = "func_800D21D0")]
    pub fn entry(&self, item: HudItem) -> &CounterEntry {
        let index = Self::index_of(item);
        &self.entries[index]
    }

    /// F57 \[fixed R-4.11\]. The entry of an item, to change (the same
    /// original, `func_800D21D0`, for the callers that write).
    ///
    /// # Panics
    ///
    /// As [`entry`](Self::entry).
    pub fn entry_mut(&mut self, item: HudItem) -> &mut CounterEntry {
        let index = Self::index_of(item);
        &mut self.entries[index]
    }

    fn index_of(item: HudItem) -> usize {
        match item.0.checked_sub(HudItem::FIRST.0) {
            Some(index) if (index as usize) < HudItem::COUNT => index as usize,
            _ => panic!("counter item outside the table: {:#x}", item.0),
        }
    }

    /// F58 \[fixed O4\]. `func_800D21F0`: the slot of `group` that shows
    /// `item`, the first in the group's order; `None` for the original's -1.
    ///
    /// # Panics
    ///
    /// For a group outside the groups' table (the original reads beside it).
    #[doc(alias = "func_800D21F0")]
    pub fn slot_of(&self, tables: &HudTables, item: HudItem, group: u8) -> Option<usize> {
        group_slots(tables, group)
            .iter()
            .map(|&slot| usize::from(slot))
            .find(|&slot| self.slot_items[slot] == Some(item))
    }

    /// F59 \[fixed O4\]. `func_800D225C`: the first free slot of `group`
    /// (one that shows no item); `None` for the original's -1. The
    /// original's dead load through a pointer it has not set yet is not
    /// ported (Q-4b4-9).
    ///
    /// # Panics
    ///
    /// For a group outside the groups' table.
    #[doc(alias = "func_800D225C")]
    pub fn free_slot(&self, tables: &HudTables, group: u8) -> Option<usize> {
        group_slots(tables, group)
            .iter()
            .map(|&slot| usize::from(slot))
            .find(|&slot| self.slot_items[slot].is_none())
    }

    /// F60 \[fixed\]. `func_800D22C8`: the first slot of `group`.
    ///
    /// # Panics
    ///
    /// For a group outside the groups' table, and for an empty group (the
    /// original reads the next list's first byte: "empty counter group",
    /// DEVIATIONS, glitch candidate; C11).
    #[doc(alias = "func_800D22C8")]
    pub fn first_slot(tables: &HudTables, group: u8) -> usize {
        match group_slots(tables, group).first() {
            Some(&slot) => usize::from(slot),
            None => panic!("empty counter group {group}: the original reads the next list"),
        }
    }

    /// F64 \[fixed\]. `func_800D2438`: every counter unused (target -1,
    /// second number 0, display 0.0) and every slot free. Group, style and
    /// variant stay.
    #[doc(alias = "func_800D2438")]
    pub fn reset(&mut self) {
        for entry in &mut self.entries {
            entry.target = -1;
            entry.extra = 0;
            entry.displayed = 0.0;
        }
        self.slot_items = [None; CounterSlots::COUNT];
    }
}

/// The slots of a group, in the order they are tried.
fn group_slots(tables: &HudTables, group: u8) -> &[u8] {
    match tables.groups.get(usize::from(group)) {
        Some(group) => &group.slots,
        None => panic!("counter group outside the groups' table: {group}"),
    }
}

/// F61 \[fixed C12\]. `func_800D22E0`: shows an entry's counter in the slot
/// that shows its item, else a free one of its group, else the group's first
/// (which takes the counter over); `true` if the box accepted it. The slot's
/// item is stored only then.
///
/// The slot's own functions (`func_800FA708`, `func_800FA9B4`) belong to a
/// later part of the plan: they are reached through [`UiWorld`] until then.
#[doc(alias = "func_800D22E0")]
pub fn show_entry<W: UiState + UiWorld>(world: &mut W, item: HudItem) -> bool {
    let hud = world.hud();
    let entry = *hud.counters.entry(item);
    let slot = hud
        .counters
        .slot_of(&hud.tables, item, entry.group)
        .or_else(|| hud.counters.free_slot(&hud.tables, entry.group))
        .unwrap_or_else(|| Counters::first_slot(&hud.tables, entry.group));
    let shown = world.show_in_slot(
        truncate_to_i32(entry.displayed) as u32,
        slot,
        i32::from(entry.style),
        u32::from(entry.variant),
    );
    if shown {
        world.set_slot_extra(slot, i32::from(entry.extra));
        world.hud_mut().counters.slot_items[slot] = Some(item);
    }
    shown
}

/// F62 \[fixed\]. `func_800D2398`: the item's slot holds its style and the
/// slot has started to show (`func_800FA8E8` answers 1). The slot's
/// function belongs to a later part: it is reached through [`UiWorld`] until
/// then.
#[doc(alias = "func_800D2398")]
pub fn counter_visible<W: UiState + UiWorld>(world: &mut W, item: HudItem) -> bool {
    let hud = world.hud();
    let entry = *hud.counters.entry(item);
    let Some(slot) = hud.counters.slot_of(&hud.tables, item, entry.group) else {
        return false;
    };
    world.slot_state(slot, i32::from(entry.style)) == Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_counter_items_and_slots_have_the_plans_values() {
        assert_eq!(HudItem::FIRST, HudItem(0xC0));
        assert_eq!(HudItem::COUNT, 91);
        assert_eq!(HudItem::HEALTH, HudItem(0xCF));
        assert_eq!(HudItem::HEALTH_SECOND, HudItem(0xCD));
        assert_eq!(HudItem::TRANSFORMATION_COUNTER, HudItem(0xC9));
        assert_eq!(CounterSlots::COUNT, 48);
        assert_eq!(CounterSlots::ALWAYS_DRAWN, [10, 11, 45]);
        assert_eq!(TransformationChange::NONE.0, 0);
        assert_eq!(TransformationChange::SWITCH.0, 1);
        assert_eq!(TransformationChange::HIDE.0, 2);
    }

    fn tables() -> HudTables {
        HudTables {
            groups: vec![
                CounterGroup { slots: vec![3, 1] },
                CounterGroup { slots: vec![] },
            ],
            ..HudTables::default()
        }
    }

    #[test]
    fn a_change_is_asked_for_unless_it_is_the_shown_one() {
        let mut health = HealthDisplay {
            transformation: 0x11,
            ..HealthDisplay::default()
        };
        health.request_change(0x11);
        assert_eq!(health.change(), TransformationChange::NONE);
        // A value above a byte never equals the byte; its low byte is stored.
        health.request_change(0x111);
        assert_eq!(health.change(), TransformationChange::SWITCH);
        assert_eq!(health.next_transformation, 0x11);
        // The shown one is asked for while another is pending.
        let mut health = HealthDisplay {
            transformation: 3,
            next_transformation: 5,
            ..HealthDisplay::default()
        };
        health.request_change(3);
        assert_eq!(health.change(), TransformationChange::SWITCH);
        assert_eq!(health.next_transformation, 3);
        health.request_hide();
        assert_eq!(health.change(), TransformationChange::HIDE);
    }

    #[test]
    fn the_hold_wraps_as_a_byte() {
        let mut health = HealthDisplay::default();
        health.hold(false);
        assert_eq!(health.hold, 0xFF);
        health.hold(true);
        assert_eq!(health.hold, 0);
    }

    #[test]
    fn the_slot_searches_follow_the_groups_order() {
        let tables = tables();
        let mut counters = Counters::default();
        let item = HudItem(0xC1);
        assert_eq!(counters.slot_of(&tables, item, 0), None);
        assert_eq!(counters.free_slot(&tables, 0), Some(3));
        counters.slot_items[3] = Some(HudItem(0xC2));
        assert_eq!(counters.free_slot(&tables, 0), Some(1));
        counters.slot_items[1] = Some(item);
        counters.slot_items[3] = Some(item);
        assert_eq!(counters.slot_of(&tables, item, 0), Some(3));
        assert_eq!(counters.free_slot(&tables, 0), None);
        assert_eq!(Counters::first_slot(&tables, 0), 3);
    }

    #[test]
    fn reset_frees_every_slot_and_keeps_group_style_and_variant() {
        let mut counters = Counters::default();
        counters.entries[2] = CounterEntry {
            group: 4,
            style: 5,
            variant: 6,
            target: 7,
            extra: 8,
            displayed: 9.0,
        };
        counters.slot_items[0] = Some(HudItem(0xC0));
        counters.reset();
        let entry = counters.entry(HudItem(0xC2));
        assert_eq!((entry.group, entry.style, entry.variant), (4, 5, 6));
        assert_eq!((entry.target, entry.extra, entry.displayed), (-1, 0, 0.0));
        assert_eq!(counters.slot_items, [None; CounterSlots::COUNT]);
    }

    #[test]
    fn the_table_covers_the_items_c0_to_11a() {
        let counters = Counters::default();
        assert_eq!(counters.entry(HudItem(0xC0)), &CounterEntry::default());
        assert_eq!(counters.entry(HudItem(0x11A)), &CounterEntry::default());
    }

    #[test]
    #[should_panic(expected = "counter item outside the table")]
    fn an_item_beyond_the_table_panics() {
        let counters = Counters::default();
        let _ = counters.entry(HudItem(0x11B));
    }

    #[test]
    #[should_panic(expected = "counter item outside the table")]
    fn an_item_below_the_table_panics() {
        let counters = Counters::default();
        let _ = counters.entry(HudItem(0xBF));
    }

    #[test]
    #[should_panic(expected = "counter group outside the groups' table")]
    fn a_group_beyond_the_table_panics() {
        let counters = Counters::default();
        let _ = counters.slot_of(&tables(), HudItem(0xC0), 2);
    }

    #[test]
    #[should_panic(expected = "empty counter group 1")]
    fn an_empty_group_has_no_first_slot() {
        let _ = Counters::first_slot(&tables(), 1);
    }
}
