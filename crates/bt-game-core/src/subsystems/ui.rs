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
//! **Ported (the first rest `rest_ui_a`, the second `rest_ui_a2`, the third `rest_ui_b`).**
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
//! | `func_800D22E0`, `func_800D2398`, `func_800D2820`, `func_800D23E8`, `func_800D27F4` | [`show_entry`], [`counter_visible`], [`counter_settled`] |
//! | `func_800D2498`, `func_800D24E8`, `func_800D2574` | [`show_counter`], [`set_counter`], [`update_counters`] |
//! | `func_800D2748`, `func_800D2770`, `func_800D27A4`, `func_800D28E8`, `func_800D27C8` | [`Counters::set_style`], [`Counters::set_now`], [`Counters::style`], [`Counters::variant`], [`Counters::slot`] |
//! | `func_800D284C`, `func_800D28A0` | [`hide_counter`], [`flash_counter`] |
//! | `func_800FA010`, `func_800FA130`, `func_800FA240`, `func_800FA2C0`, `func_800FA508`, `func_800FA660` | [`reset_counter_slots`], [`set_slot_phase`], [`want_slot`], [`update_counter_slots`], [`draw_counter_slots`], [`free_counter_slots`] |
//! | `func_800FA6B8`, `func_800FA708`, `func_800FA818`, `func_800FA874`, `func_800FA8E8`, `func_800FA934` | [`set_slot_value`], [`show_in_slot`], [`slide_out_slot`], [`slot_settled_in`], [`slot_state`], [`slot_settled`] |
//! | `func_800FA9A8`, `func_800FA9B4`, `func_800FA9F4`, `func_800FAA34`, `func_800FAA74`, `func_800FAAB4` | [`CounterSlots::set_draw_enabled`], [`set_slot_extra`], [`set_slot_option`], [`highlight_slot`] (mode 1 and 2), [`restyle_slot`] |
//!
//! `func_800C08C0` and `func_800FA608` (the defragmentation of the pause menu's
//! record and of the counters' boxes) are dropped (D-20: the records are
//! `Box`es; nothing can observe their addresses). The module is complete: every
//! function of the plan is ported or dropped.
//!
//! The second rest declared the service methods its functions needed (decision
//! D-4b-5): nine on `PlayerWorld` (the health table, the party's bytes, the
//! air meter), `SessionWorld::game_sub_mode`, `ModelWorld::release_deferred_assets`
//! and `collect_unused_assets`, [`ScreenEffectWorld::transition_finished`]
//! (the one trait in stage F's `world.rs`, D-4b-9) and the trait
//! [`InputWorld`] of this file. The transformation travels as the original's
//! `int` (as `PlayerWorld::main_player_transformation` does): the shared type
//! `TransformationId` is not on main. The third rest added ten methods to
//! [`UiWorld`] for the infobar's record entry points (`set_infobar_style`,
//! `set_infobar_extra`, `set_infobar_tint`, `swap_infobar_item`,
//! `set_infobar_value`, `set_infobar_max`, `infobar_item`, `infobar_is_hidden`,
//! `infobar_is_shown`, `infobar_is_opening`; D-4b-5, see the decisions below).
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
//!   original (`func_800D22E0`, `func_800D2398`, `func_800D23E8` get both; every caller passes
//!   the table's entry of the item): the entry is read from the table. The
//!   oracle gives the original the entry as an object of its own, which the
//!   adapter puts into the table.
//! - \[E\] An item outside 0xC0..0x11A and a group outside the groups' table
//!   panic (the original reads beside its tables, DEVIATIONS: glitch
//!   candidates); so does `func_800D22C8` on an empty group.
//! - \[E\] `func_800D225C`'s dead load through a pointer it has not set yet is
//!   not ported (Q-4b4-9; the oracle shows no difference).
//! - \[E\] `func_800C0A34` asks the transition pool, the dialog, the player
//!   and the cutscene in the original's order, including the calls the
//!   original makes although the transition already forbids the pause
//!   (`func_800F6438` and `func_800DB9B0` run whatever the first chain gave).
//! - \[E\] `func_800FFD10(2)` of `func_800C0FD8` is `release_stale_resources(false)`
//!   (every actor: the original's argument 1 stands for ten at most).
//! - \[E\] The third part calls the counters' and the places' functions directly
//!   (R-reach): [`set_health_transformation`] and the other health functions no
//!   longer go through `UiWorld::set_counter_style`, `show_counter`,
//!   `set_counter` and `hide_counter`; [`show_entry`] and [`counter_visible`]
//!   not through `show_in_slot`, `set_slot_extra` and `slot_state`. Those
//!   methods stay for the callers in other modules.
//! - \[E\] A place's box is an `Option<Box<Infobar>>` (the original's handle,
//!   tested against 0). The record is an empty provisional type of 4d L4 with no
//!   methods yet, so the box's other entry points (the item, the variant, the
//!   value, the maximum, the option, the highlight, the swap and the three
//!   queries) are `UiWorld` methods that take the record (D-4b-5); 4d L4 turns
//!   them into the record's methods (P2-54). A call that needs the record takes
//!   it out of its place for the call (the world is borrowed meanwhile).
//! - \[E\] The draw switch `D_801357B0` is one byte in the original;
//!   [`CounterSlots::draw_enabled`] holds a byte's value (`func_800FA9A8` keeps
//!   the argument's low byte).
//! - \[E\] `func_800D2498` is `void`, but `func_800D24E8` returns what the call
//!   left in the result register, `func_800D22E0`'s answer \[D\]: the shared
//!   body returns it and [`show_counter`] drops it.
//! - \[E\] The easing `D_80123DC0` is [`HudTables::easing`]; the table has ten
//!   steps, and a step from 10 on (the original reads the padding and the data
//!   after the table) panics: "slide step beyond the easing table" (DEVIATIONS,
//!   glitch candidate; the step is 10 at most).
//! - \[E\] A place beyond the 48 panics ("counter slot beyond the 48 places");
//!   a place in phase `Shown` (unless hidden) or `SlidingOut` without a box, and
//!   a value or an item asked of a missing box, panic with their own messages
//!   where the original calls through a null record (DEVIATIONS, glitch
//!   candidates).
//! - \[E\] The pause menu is the original's word (`D_80128AF0`, tested against
//!   0) as an `Option<Box<PauseMenu>>`; the leaf's `new` never fails (plan C5).

pub mod infobar;
pub mod intro_text;
pub mod option_menu;
pub mod pause_menu;
pub mod screen_adjust;
pub mod screen_draw;

use crate::actors::framework::world::{
    EngineWorld, FrameworkWorld, ModelWorld, PlayerWorld, ScreenEffectWorld,
};
use crate::actors::player::PlayerSlot;
use crate::actors::player::TransformationId;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::vitals::VitalsWorld;
use crate::session::SessionWorld;
use crate::subsystems::cheats::{Cheat, CheatWorld};
use crate::subsystems::cutscene::CutsceneWorld;
use crate::subsystems::dialog::DialogWorld;
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use crate::subsystems::timers::{TimerSlot, TimerWorld};
use crate::world::manager::{ManagerWorld, MapId, MapOptions};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::min_f32;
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
    // -- NEW (rest_ui_b, D-4b-5): the infobar's record entry points. 4d L4 makes
    // them methods of `Infobar` (P2-54); the record is still empty on main, so the
    // root reaches them here, with the slot's record (and the original's words:
    // the style and the item travel as the `int` the original passes).
    /// `_scinfobar_entrypoint_3` (4d L4 `Infobar::set_style`): the box's variant.
    fn set_infobar_style(&mut self, infobar: &mut Infobar, style: i32);
    /// `_scinfobar_entrypoint_4` (4d L4 `Infobar::set_extra`): the box's option.
    fn set_infobar_extra(&mut self, infobar: &mut Infobar, extra: i32);
    /// `_scinfobar_entrypoint_5` (4d L4 `Infobar::set_tint`): the box's highlight.
    fn set_infobar_tint(&mut self, infobar: &mut Infobar, tint: i32);
    /// `_scinfobar_entrypoint_7` (4d L4 `Infobar::swap_item`): `false` while a
    /// swap is pending.
    fn swap_infobar_item(&mut self, infobar: &mut Infobar, item: i32) -> bool;
    /// `_scinfobar_entrypoint_8` (4d L4 `Infobar::set_value`).
    fn set_infobar_value(&mut self, infobar: &mut Infobar, value: u32);
    /// `_scinfobar_entrypoint_9` (4d L4 `Infobar::set_max`).
    fn set_infobar_max(&mut self, infobar: &mut Infobar, max: i32);
    /// `_scinfobar_entrypoint_16` (4d L4 field `Infobar::item`).
    fn infobar_item(&mut self, infobar: &Infobar) -> i32;
    /// `_scinfobar_entrypoint_21` (4d L4 `Infobar::is_hidden`).
    fn infobar_is_hidden(&mut self, infobar: &Infobar) -> bool;
    /// `_scinfobar_entrypoint_22` (4d L4 `Infobar::is_shown`).
    fn infobar_is_shown(&mut self, infobar: &Infobar) -> bool;
    /// `_scinfobar_entrypoint_23` (4d L4 `Infobar::is_opening`).
    fn infobar_is_opening(&mut self, infobar: &Infobar) -> bool;

    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `_gcnewoption_entrypoint_4`. Makes an option menu in an extra data block of an actor (P: `argument`, `strings`).
    fn create_option_menu(
        &mut self,
        owner: crate::actors::framework::array::ActorIndex,
        block: i16,
        argument: i32,
        hook: Option<crate::subsystems::ui::option_menu::OptionMenuHook<Self>>,
        strings: i32,
    );
    /// `_gcnewoption_entrypoint_6`. Frees an actor's option menu and its block.
    fn destroy_option_menu(
        &mut self,
        owner: crate::actors::framework::array::ActorIndex,
        block: i16,
    );
    /// `_gcnewoption_entrypoint_0`. A frame of an option menu.
    fn update_option_menu(&mut self, menu: &mut crate::subsystems::ui::option_menu::OptionMenu);
    /// `_gcnewoption_entrypoint_1`. Draws an option menu.
    fn draw_option_menu(
        &mut self,
        menu: &mut crate::subsystems::ui::option_menu::OptionMenu,
        gfx: &mut bt_render::gfx::display_list::DisplayList,
    );
    /// `_gcnewoption_entrypoint_32`. Stores the title's portrait and hands it to the title's zoombox (L4's name; P2-109).
    fn set_title_portrait(
        &mut self,
        menu: &mut crate::subsystems::ui::option_menu::OptionMenu,
        portrait: i16,
    );
    /// `_gcnewoption_entrypoint_35`. Sends the message 0x20 to an actor with the option's index and the event packed into its argument as two halfwords (P2-139).
    fn message_option_owner(
        &mut self,
        actor: crate::actors::framework::array::ActorIndex,
        reply: i32,
        index: i32,
        event: crate::subsystems::ui::option_menu::OptionEvent,
    );
    /// `_chintrotext_entrypoint_1`. Spawns an intro text, deferred; nothing in the special sequence (L4's parameters; P2-109).
    fn show_intro_text(
        &mut self,
        strings: u16,
        index: i16,
        timing: u8,
        placement: crate::subsystems::ui::intro_text::IntroPlacement,
    );
    /// `_fxdialog_entrypoint_0`. Resets the placement of the dialog's pictures.
    fn reset_dialog_picture_placement(&mut self);
    /// `_fxdialog_entrypoint_1`. Stores the origin of the dialog's pictures.
    fn set_dialog_picture_origin(&mut self, x: i32, y: i32);
    /// `_fxdialog_entrypoint_2`. Stores the scale of the dialog's pictures; ignores a scale of 0 or less.
    fn set_dialog_picture_scale(&mut self, scale: f32);
    /// `_fxdialog_entrypoint_3`. Draws a dialog's model into the caller's display list (`gfx` first; L4's names, P3-15).
    fn draw_dialog_model(
        &mut self,
        gfx: &mut bt_render::gfx::display_list::DisplayList,
        width: f32,
        turns: i32,
        alpha: i32,
    );
    /// `_fxdialog_entrypoint_4`. Draws a dialog's sprite at an offset, mirrored on demand (`gfx` first; L4's names, P3-15).
    fn draw_dialog_sprite(
        &mut self,
        gfx: &mut bt_render::gfx::display_list::DisplayList,
        sprite: i32,
        frame: i32,
        dx: f32,
        dy: f32,
        alpha: i32,
        flip: bool,
    );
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
pub fn set_health_transformation<W: UiState + PlayerWorld + VitalsWorld>(
    world: &mut W,
    transformation: i32,
) {
    let style = world.health_hud_icon(TransformationId(transformation as u8));
    let hud = world.hud_mut();
    hud.health.style = style;
    hud.health.transformation = transformation as u8;
    hud.counters.set_style(HudItem::HEALTH, style);
    hud.counters.set_style(HudItem::HEALTH_SECOND, style);
}

/// F42 \[fixed; callers F46, F47 only\]. `func_800A1294`: shows the health
/// counter (`at_once`, or rolling) unless the display refreshes, the game is
/// in multiplayer, flag 0x6B6 or cheat 9 suppresses it, a change of
/// transformation is pending, or the main transformation's maximum is 0.
/// Each condition is asked only when the ones before it passed.
#[doc(alias = "func_800A1294")]
pub fn show_health_display<W>(world: &mut W, at_once: bool)
where
    W: UiState + UiWorld + PlayerWorld + VitalsWorld + SessionWorld + ProgressWorld + CheatWorld,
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
    let max = world.max_health_of(character);
    if max == 0 {
        return;
    }
    let health = world.health_of(character);
    if at_once {
        show_counter(world, HudItem::HEALTH, u32::from(health), u32::from(max));
    } else {
        set_counter(world, HudItem::HEALTH, i32::from(health), i32::from(max));
    }
}

/// F43 \[fixed\]. `func_800A1364`: clears bytes 1 and 0, fills the health
/// table, then sets the starting transformation (F41).
#[doc(alias = "func_800A1364")]
pub fn reset_health_display<W: UiState + PlayerWorld + LifecycleWorld + VitalsWorld>(
    world: &mut W,
) {
    let health = &mut world.hud_mut().health;
    health.show_after_transition = 0;
    health.level_entered = 0;
    world.init_health();
    let transformation = world.starting_transformation();
    set_health_transformation(world, i32::from(transformation.0));
}

/// F45 \[fixed\]. `func_800A13B0`: bytes 1 to 5 for a new `map`. Both lookups
/// of the map's record take the argument (the original's first lookup has no
/// argument of its own: the register still holds it, \[D\] confirmed from the
/// machine code). Byte 2 and byte 5 are the record's test of the option 0x1000.
#[doc(alias = "func_800A13B0")]
pub fn prepare_health_display<W: UiState + PlayerWorld + PartyWorld + ManagerWorld>(
    world: &mut W,
    map: MapId,
) {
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
        + VitalsWorld
        + ProgressWorld
        + ScreenEffectWorld
        + TimerWorld
        + CheatWorld
        + SessionWorld,
{
    let mut show = false;
    if world.hud().health.refill_pending != 0 {
        let character = world.main_player_transformation();
        world.refill_health_on_change(TransformationId(0), character);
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
        set_health_transformation(world, i32::from(character.0));
        world.hud_mut().health.refresh_pending = 0;
    }
    if world.hud().health.show_after_transition != 0 {
        if world.transition_finished() {
            show = true;
            world.hud_mut().health.show_after_transition = 0;
        }
    } else {
        let character = world.main_player_transformation();
        let health = world.health_of(character);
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
            hide_counter(world, HudItem::TRANSFORMATION_COUNTER);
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
    W: UiState + UiWorld + PlayerWorld + VitalsWorld + SessionWorld + ProgressWorld + CheatWorld,
{
    if show != 0 {
        show_health_display(world, false);
    } else {
        hide_counter(world, HudItem::HEALTH);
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
        + PartyWorld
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
    let count = SessionWorld::player_count(world);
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
#[doc(alias = "func_800D22E0")]
pub fn show_entry<W: UiState + UiWorld>(world: &mut W, item: HudItem) -> bool {
    let hud = world.hud();
    let entry = *hud.counters.entry(item);
    let slot = hud
        .counters
        .slot_of(&hud.tables, item, entry.group)
        .or_else(|| hud.counters.free_slot(&hud.tables, entry.group))
        .unwrap_or_else(|| Counters::first_slot(&hud.tables, entry.group));
    let shown = show_in_slot(
        world,
        truncate_to_i32(entry.displayed) as u32,
        slot,
        i32::from(entry.style),
        u32::from(entry.variant),
    );
    if shown {
        set_slot_extra(world, slot, i32::from(entry.extra));
        world.hud_mut().counters.slot_items[slot] = Some(item);
    }
    shown
}

/// F62 \[fixed\]. `func_800D2398` (with its wrapper `func_800D2820`, which
/// looks the entry up and returns the callee's result \[D\]): the item's slot
/// holds its style and the slot has started to show (`func_800FA8E8` answers 1).
#[doc(alias = "func_800D2398")]
#[doc(alias = "func_800D2820")]
pub fn counter_visible<W: UiState + UiWorld>(world: &mut W, item: HudItem) -> bool {
    let hud = world.hud();
    let entry = *hud.counters.entry(item);
    let Some(slot) = hud.counters.slot_of(&hud.tables, item, entry.group) else {
        return false;
    };
    slot_state(world, slot, i32::from(entry.style)) == Some(true)
}

/// F62 \[fixed\]. `func_800D23E8` (with its wrapper `func_800D27F4`, which
/// looks the entry up and returns the callee's result \[D\]): the item's slot
/// holds its style and has settled in (`func_800FA874` answers 1).
#[doc(alias = "func_800D23E8")]
#[doc(alias = "func_800D27F4")]
pub fn counter_settled<W: UiState + UiWorld>(world: &mut W, item: HudItem) -> bool {
    let hud = world.hud();
    let entry = *hud.counters.entry(item);
    let Some(slot) = hud.counters.slot_of(&hud.tables, item, entry.group) else {
        return false;
    };
    slot_settled_in(world, slot, i32::from(entry.style))
}

/// Stores a counter's first value and shows it: the shared body of
/// `func_800D2498` and of the "unused" path of `func_800D24E8`. The original
/// is `void`, but its caller `func_800D24E8` returns whatever the call left
/// in the result register, which is `func_800D22E0`'s answer \[D\], so the
/// answer is returned here.
fn store_and_show_counter<W: UiState + UiWorld>(
    world: &mut W,
    item: HudItem,
    value: u32,
    extra: u32,
) -> bool {
    let entry = world.hud_mut().counters.entry_mut(item);
    entry.target = value as i16;
    entry.displayed = (value as i32) as f32;
    entry.extra = extra as i16;
    show_entry(world, item)
}

/// F63 \[fixed\]. `func_800D2498`: stores `value` and `extra` as halfwords
/// (they wrap), the display from the whole value, then shows the counter. The
/// original calls the entry lookup without an argument (the item passes in the
/// register \[D\]).
#[doc(alias = "func_800D2498")]
pub fn show_counter<W: UiState + UiWorld>(world: &mut W, item: HudItem, value: u32, extra: u32) {
    store_and_show_counter(world, item, value, extra);
}

/// F65 \[fixed\]. `func_800D24E8`: an unused counter (target below 0) is
/// shown as [`show_counter`] does and the answer is that call's \[D: the
/// original has no `return` there and the result register still holds the
/// show's answer, confirmed from the machine code\]; a used one takes the new
/// target and second number, is shown, and when it could not be shown its
/// display jumps to the target.
#[doc(alias = "func_800D24E8")]
pub fn set_counter<W: UiState + UiWorld>(
    world: &mut W,
    item: HudItem,
    value: i32,
    extra: i32,
) -> bool {
    let entry = world.hud_mut().counters.entry_mut(item);
    if entry.target < 0 {
        return store_and_show_counter(world, item, value as u32, extra as u32);
    }
    entry.target = value as i16;
    entry.extra = extra as i16;
    let shown = show_entry(world, item);
    if !shown {
        let entry = world.hud_mut().counters.entry_mut(item);
        entry.displayed = f32::from(entry.target);
    }
    shown
}

/// F66 \[fixed C12\]. `func_800D2574`: the frame of the counters. Per item in
/// order: a slot that lost the counter (no box, another style, or not started
/// to show) is freed; a slot that has settled in rolls the display towards the
/// target and shows it. The step is the distance (at least 8) times the frame's
/// time, at most 1.0; a falling counter always moves at the floor of 8 per
/// second.
#[doc(alias = "func_800D2574")]
pub fn update_counters<W: UiState + UiWorld + EngineWorld>(world: &mut W) {
    let delta = world.frame_time().delta();
    roll_counters(world, delta);
}

/// The body of [`update_counters`] for a frame time.
fn roll_counters<W: UiState + UiWorld>(world: &mut W, delta: f32) {
    for index in 0..HudItem::COUNT {
        let item = HudItem(HudItem::FIRST.0 + index as u32);
        let hud = world.hud();
        let entry = hud.counters.entries[index];
        let style = i32::from(entry.style);
        let Some(slot) = hud.counters.slot_of(&hud.tables, item, entry.group) else {
            continue;
        };
        if slot_state(world, slot, style) != Some(true) {
            world.hud_mut().counters.slot_items[slot] = None;
            continue;
        }
        if !slot_settled_in(world, slot, style) {
            continue;
        }
        if i32::from(entry.target) == truncate_to_i32(entry.displayed) {
            continue;
        }
        let distance = f32::from(entry.target) - entry.displayed;
        let direction = if 0.0 <= distance { 1.0 } else { -1.0 };
        // The original's `MAX(distance, 8.0)`, then `MIN(1.0, speed * delta)`.
        let speed = if distance < 8.0 { 8.0 } else { distance };
        let step = min_f32(1.0, speed * delta);
        world.hud_mut().counters.entries[index].displayed = entry.displayed + direction * step;
        show_entry(world, item);
    }
}

impl Counters {
    /// F67 \[fixed; no `return` read\]. `func_800D2748`: the item's style.
    #[doc(alias = "func_800D2748")]
    pub fn set_style(&mut self, item: HudItem, style: u8) {
        self.entry_mut(item).style = style;
    }

    /// F68 \[fixed\]. `func_800D2770`: the display and the value at once, with
    /// no rolling. The target keeps the low halfword.
    #[doc(alias = "func_800D2770")]
    pub fn set_now(&mut self, item: HudItem, value: i32) {
        let entry = self.entry_mut(item);
        entry.displayed = value as f32;
        entry.target = value as i16;
    }

    /// F69 \[fixed\]. `func_800D27A4`: the item's style.
    #[doc(alias = "func_800D27A4")]
    pub fn style(&self, item: HudItem) -> u8 {
        self.entry(item).style
    }

    /// F69 \[fixed\]. `func_800D28E8`: the item's variant.
    #[doc(alias = "func_800D28E8")]
    pub fn variant(&self, item: HudItem) -> u8 {
        self.entry(item).variant
    }

    /// F70 \[fixed; D: the original looks the entry up without an argument (the
    /// item passes in the register) and has no `return`, the lookup's result is
    /// the function's, confirmed from the machine code\]. `func_800D27C8`: the
    /// slot that shows the item, if any.
    #[doc(alias = "func_800D27C8")]
    pub fn slot(&self, tables: &HudTables, item: HudItem) -> Option<usize> {
        self.slot_of(tables, item, self.entry(item).group)
    }
}

/// F72 \[fixed\]. `func_800D284C`: slides the item's counter out; `true` if its
/// slot holds the counter's style and did.
#[doc(alias = "func_800D284C")]
pub fn hide_counter<W: UiState + UiWorld>(world: &mut W, item: HudItem) -> bool {
    let hud = world.hud();
    let entry = *hud.counters.entry(item);
    let Some(slot) = hud.counters.slot_of(&hud.tables, item, entry.group) else {
        return false;
    };
    slide_out_slot(world, slot, i32::from(entry.style))
}

/// F73 \[fixed; D as F70\]. `func_800D28A0`: highlights (mode 2) the box of the
/// item's slot; `true` if the item has a slot.
#[doc(alias = "func_800D28A0")]
pub fn flash_counter<W: UiState + UiWorld>(world: &mut W, item: HudItem) -> bool {
    let Some(slot) = world.hud().counters.slot(&world.hud().tables, item) else {
        return false;
    };
    highlight_slot(world, slot, 2);
    true
}

// =============================================================== F: slots (1ED3900)

/// The seconds a shown value stays before its place slides out again.
const SLOT_HOLD_SECONDS: f32 = 2.0;

/// The place `slot` of the screen.
///
/// # Panics
///
/// From the place 48 on: the original reads or writes beside its table
/// (DEVIATIONS, glitch candidate).
fn slot_ref<W: UiState>(world: &W, slot: usize) -> &CounterSlot {
    match world.hud().slots.slots.get(slot) {
        Some(place) => place,
        None => panic!("counter slot beyond the 48 places: {slot}"),
    }
}

fn slot_mut<W: UiState>(world: &mut W, slot: usize) -> &mut CounterSlot {
    match world.hud_mut().slots.slots.get_mut(slot) {
        Some(place) => place,
        None => panic!("counter slot beyond the 48 places: {slot}"),
    }
}

/// Runs `call` on the box of a slot, which is taken out of the slot meanwhile
/// (the world is borrowed by the call); `None` without a box.
fn with_infobar<W: UiState, R>(
    world: &mut W,
    slot: usize,
    call: impl FnOnce(&mut W, &mut Infobar) -> R,
) -> Option<R> {
    let mut infobar = slot_mut(world, slot).infobar.take()?;
    let result = call(world, &mut infobar);
    slot_mut(world, slot).infobar = Some(infobar);
    Some(result)
}

/// The easing's step `index`. The table has ten steps.
///
/// # Panics
///
/// For `index` 10 and above: the original reads the zero padding and the data
/// after its table (DEVIATIONS, glitch candidate).
fn easing_step(tables: &HudTables, index: usize) -> i32 {
    match tables.easing.get(index) {
        Some(&step) => i32::from(step),
        None => panic!("slide step beyond the easing table: {index}"),
    }
}

/// F74 \[fixed C13\]. `func_800FA010`: every place not wanted, in phase
/// `Hidden`, `hidden` and `variant` cleared, its direction from its side, one
/// full slide away from its rest (the easing's sum, truncated); drawing on.
/// Step, timer, style and box stay.
#[doc(alias = "func_800FA010")]
pub fn reset_counter_slots<W: UiState>(world: &mut W) {
    let hud = world.hud_mut();
    for slot in &mut hud.slots.slots {
        slot.wanted = 0;
    }
    // Total distance of the ten easing steps, added in order.
    let mut slide_length = 0.0_f32;
    for &step in &hud.tables.easing {
        slide_length += f32::from(step);
    }
    for slot in &mut hud.slots.slots {
        let odd = slot.side & 1 != 0;
        slot.dx = if odd {
            0
        } else {
            (1 - i32::from(slot.side)) as i8
        };
        slot.dy = if odd {
            (i32::from(slot.side) - 2) as i8
        } else {
            0
        };
        slot.phase = SlidePhase::Hidden;
        slot.hidden = 0;
        slot.variant = 0;
        let x = f32::from(slot.rest_x) - f32::from(slot.dx) * slide_length;
        let y = f32::from(slot.rest_y) - f32::from(slot.dy) * slide_length;
        let (x, y) = (truncate_to_i32(x), truncate_to_i32(y));
        slot.x = x as i16;
        slot.y = y as i16;
    }
    hud.slots.draw_enabled = 1;
}

/// F75 \[fixed\]. `func_800FA130`: moves a place to a phase and makes, shows,
/// hides or frees its box: sliding in makes a box if there is none, shown
/// snaps the place to its rest and shows the box unless the place is `hidden`,
/// sliding out hides the box, hidden frees it.
///
/// # Panics
///
/// Shown (unless `hidden`) and sliding out call the box without testing it:
/// without one the original calls through a null record. Unique messages
/// "slot slid in without a box" and "slot slid out without a box" (DEVIATIONS,
/// glitch candidates).
#[doc(alias = "func_800FA130")]
pub fn set_slot_phase<W: UiState + UiWorld>(world: &mut W, slot: usize, phase: SlidePhase) {
    let place = slot_mut(world, slot);
    if phase == place.phase {
        return;
    }
    place.phase = phase;
    match phase {
        SlidePhase::SlidingIn => {
            if place.infobar.is_none() {
                let item = InfobarItem(i16::from(place.style));
                let (layout, variant) = (place.layout, place.variant);
                let infobar = world.new_infobar(item, layout, InfobarStyle(variant));
                slot_mut(world, slot).infobar = Some(infobar);
            }
        }
        SlidePhase::Shown => {
            place.x = place.rest_x;
            place.y = place.rest_y;
            if place.hidden == 0 {
                with_infobar(world, slot, |world, infobar| {
                    world.show_infobar(infobar, true);
                })
                .unwrap_or_else(|| panic!("slot slid in without a box"));
            }
        }
        SlidePhase::SlidingOut => {
            with_infobar(world, slot, |world, infobar| {
                world.show_infobar(infobar, false);
            })
            .unwrap_or_else(|| panic!("slot slid out without a box"));
        }
        SlidePhase::Hidden => {
            if let Some(infobar) = place.infobar.take() {
                world.free_infobar(infobar);
            }
        }
    }
}

/// F76 \[fixed O1\]. `func_800FA240`: asks a place to slide in (1) or out (0),
/// storing the request. Its callers pass 0 or 1; any other value only stores.
#[doc(alias = "func_800FA240")]
pub fn want_slot<W: UiState + UiWorld>(world: &mut W, slot: usize, shown: u8) {
    let place = slot_mut(world, slot);
    place.wanted = shown;
    match shown {
        0 if place.phase != SlidePhase::Hidden => {
            set_slot_phase(world, slot, SlidePhase::SlidingOut);
        }
        1 if place.phase != SlidePhase::Shown => {
            set_slot_phase(world, slot, SlidePhase::SlidingIn);
        }
        _ => {}
    }
}

/// F77 \[fixed\]. `func_800FA2C0`: the frame of the places. First the timers of
/// the wanted places that have settled in count down and slide out at 0; then
/// every box is updated and the slides advance by the easing.
#[doc(alias = "func_800FA2C0")]
pub fn update_counter_slots<W: UiState + UiWorld + EngineWorld>(world: &mut W) {
    let delta = world.frame_time().delta();
    advance_counter_slots(world, delta);
}

/// The body of [`update_counter_slots`] for a frame time.
///
/// # Panics
///
/// A place in phase `Shown` or `SlidingOut` asks its box without testing it:
/// without one the original calls through a null record (unique message
/// "slot asked without a box", DEVIATIONS, glitch candidate); and
/// `set_slot_phase`'s panics.
fn advance_counter_slots<W: UiState + UiWorld>(world: &mut W, delta: f32) {
    for slot in 0..CounterSlots::COUNT {
        let place = slot_ref(world, slot);
        let style = i32::from(place.style);
        if place.wanted == 1 && slot_settled_in(world, slot, style) {
            let place = slot_mut(world, slot);
            if place.timer >= 0.0 {
                place.timer -= delta;
                if place.timer < 0.0 {
                    place.timer = 0.0;
                    want_slot(world, slot, 0);
                }
            }
        }
    }
    for slot in 0..CounterSlots::COUNT {
        with_infobar(world, slot, |world, infobar| world.update_infobar(infobar));
        match slot_ref(world, slot).phase {
            SlidePhase::SlidingIn => {
                let hud = world.hud_mut();
                let place = &mut hud.slots.slots[slot];
                // The original compares the step as an unsigned word: a
                // negative step is never below 10.
                if (place.step as u32) < 10 {
                    let distance = easing_step(&hud.tables, place.step as usize);
                    place.x = (i32::from(place.x) + i32::from(place.dx) * distance) as i16;
                    place.y = (i32::from(place.y) + i32::from(place.dy) * distance) as i16;
                    place.step += 1;
                }
                if (place.step as u32) >= 10 {
                    place.step = 10;
                    set_slot_phase(world, slot, SlidePhase::Shown);
                }
            }
            SlidePhase::Shown => {
                let hidden = with_infobar(world, slot, |world, infobar| {
                    world.infobar_is_hidden(infobar)
                })
                .unwrap_or_else(|| panic!("slot asked without a box"));
                if hidden && slot_ref(world, slot).hidden == 0 {
                    with_infobar(world, slot, |world, infobar| {
                        world.show_infobar(infobar, true);
                    });
                }
            }
            SlidePhase::SlidingOut => {
                let hidden = with_infobar(world, slot, |world, infobar| {
                    world.infobar_is_hidden(infobar)
                })
                .unwrap_or_else(|| panic!("slot asked without a box"));
                if hidden {
                    let hud = world.hud_mut();
                    let place = &mut hud.slots.slots[slot];
                    if place.step > 0 {
                        place.step -= 1;
                        let distance = easing_step(&hud.tables, place.step as usize);
                        place.x = (i32::from(place.x) - i32::from(place.dx) * distance) as i16;
                        place.y = (i32::from(place.y) - i32::from(place.dy) * distance) as i16;
                    }
                    if place.step <= 0 {
                        place.step = 0;
                        set_slot_phase(world, slot, SlidePhase::Hidden);
                    }
                }
            }
            SlidePhase::Hidden => {}
        }
    }
}

/// F78 \[fixed\]. `func_800FA508`: draws the places that have a box, at their
/// position; while a special sequence or a cutscene runs only the places 10,
/// 11 and 45. Nothing while drawing is off.
#[doc(alias = "func_800FA508")]
pub fn draw_counter_slots<W: UiState + UiWorld + SessionWorld + CutsceneWorld>(
    world: &mut W,
    gfx: &mut DisplayList,
) {
    if world.hud().slots.draw_enabled == 0 {
        return;
    }
    let restricted = world.in_special_sequence() || world.in_cutscene();
    for slot in 0..CounterSlots::COUNT {
        if restricted && !CounterSlots::ALWAYS_DRAWN.contains(&slot) {
            continue;
        }
        let place = slot_ref(world, slot);
        let (x, y) = (place.x, place.y);
        with_infobar(world, slot, |world, infobar| {
            world.draw_infobar(gfx, infobar, x, y);
        });
    }
}

/// F79 \[fixed\]. `func_800FA660`: frees every box. (`func_800FA608`, the
/// defrag of the boxes, is dropped: D-20.)
#[doc(alias = "func_800FA660")]
pub fn free_counter_slots<W: UiState + UiWorld>(world: &mut W) {
    for slot in 0..CounterSlots::COUNT {
        if let Some(infobar) = slot_mut(world, slot).infobar.take() {
            world.free_infobar(infobar);
        }
    }
}

/// F80 \[fixed\]. `func_800FA6B8`: the box's variant, then its value.
///
/// # Panics
///
/// Without a box the original calls through a null record: "slot value
/// without a box" (DEVIATIONS, glitch candidate; P4-07: Q-4dL4-13).
#[doc(alias = "func_800FA6B8")]
pub fn set_slot_value<W: UiState + UiWorld>(world: &mut W, slot: usize, variant: i32, value: u32) {
    with_infobar(world, slot, |world, infobar| {
        world.set_infobar_style(infobar, variant);
        world.set_infobar_value(infobar, value);
    })
    .unwrap_or_else(|| panic!("slot value without a box"));
}

/// F81 \[fixed\]. `func_800FA708`: shows `value` in a place with a style and a
/// variant and holds it for 2 s; `false` if the box refuses the change (it
/// is still opening, or a swap of its item is pending). Another style or
/// variant is only taken over when the box lets it. The place asks to slide in
/// (which makes the box if there is none).
///
/// # Panics
///
/// A place that is shown (or sliding in) without a box has none after the
/// request either, and the original asks it for its item through a null
/// record: "slot shown without a box" (DEVIATIONS, glitch candidate; P4-07:
/// Q-4dL4-13).
#[doc(alias = "func_800FA708")]
pub fn show_in_slot<W: UiState + UiWorld>(
    world: &mut W,
    value: u32,
    slot: usize,
    style: i32,
    variant: u32,
) -> bool {
    let place = slot_ref(world, slot);
    if style != i32::from(place.style) || variant != u32::from(place.variant) {
        let opening = with_infobar(world, slot, |world, infobar| {
            world.infobar_is_opening(infobar)
        });
        if opening == Some(true) {
            return false;
        }
        let swapped = with_infobar(world, slot, |world, infobar| {
            world.swap_infobar_item(infobar, style)
        });
        if swapped == Some(false) {
            return false;
        }
    }
    let place = slot_mut(world, slot);
    place.style = style as i8;
    place.hidden = 0;
    place.variant = variant as u8;
    want_slot(world, slot, 1);
    slot_mut(world, slot).timer = SLOT_HOLD_SECONDS;
    with_infobar(world, slot, |world, infobar| {
        if world.infobar_item(infobar) != style && world.infobar_is_shown(infobar) {
            world.show_infobar(infobar, false);
        }
    })
    .unwrap_or_else(|| panic!("slot shown without a box"));
    set_slot_value(world, slot, variant as i32, value);
    true
}

/// F82 \[fixed\]. `func_800FA818`: slides the place out if it has a box that
/// holds this style; `true` if it did. The style is compared with the place's
/// byte as a signed value: a style from 128 never matches.
#[doc(alias = "func_800FA818")]
pub fn slide_out_slot<W: UiState + UiWorld>(world: &mut W, slot: usize, style: i32) -> bool {
    let place = slot_ref(world, slot);
    if place.infobar.is_none() || style != i32::from(place.style) {
        return false;
    }
    want_slot(world, slot, 0);
    true
}

/// F82 \[fixed\]. `func_800FA874`: the place has a box that holds this style,
/// is in phase `Shown` and its box is shown.
#[doc(alias = "func_800FA874")]
pub fn slot_settled_in<W: UiState + UiWorld>(world: &mut W, slot: usize, style: i32) -> bool {
    let place = slot_ref(world, slot);
    if place.infobar.is_none() || style != i32::from(place.style) {
        return false;
    }
    place.phase == SlidePhase::Shown
        && with_infobar(world, slot, |world, infobar| {
            world.infobar_is_shown(infobar)
        }) == Some(true)
}

/// F83 \[fixed O4 for -1\]. `func_800FA8E8`: `None` (the original's -1) without
/// a box or with another style, else whether the place has left phase `Hidden`.
#[doc(alias = "func_800FA8E8")]
pub fn slot_state<W: UiState>(world: &mut W, slot: usize, style: i32) -> Option<bool> {
    let place = slot_ref(world, slot);
    if place.infobar.is_none() || style != i32::from(place.style) {
        return None;
    }
    Some(place.phase != SlidePhase::Hidden)
}

/// F83 \[fixed\]. `func_800FA934`: `None` without a box or with another style,
/// else whether the place is in phase `Shown` and its box is hidden (the
/// leaf's `is_hidden`, as the original asks).
#[doc(alias = "func_800FA934")]
pub fn slot_settled<W: UiState + UiWorld>(world: &mut W, slot: usize, style: i32) -> Option<bool> {
    let place = slot_ref(world, slot);
    if place.infobar.is_none() || style != i32::from(place.style) {
        return None;
    }
    let settled = place.phase == SlidePhase::Shown
        && with_infobar(world, slot, |world, infobar| {
            world.infobar_is_hidden(infobar)
        }) == Some(true);
    Some(settled)
}

impl CounterSlots {
    /// F84 \[fixed; no `return` read\]. `func_800FA9A8`: turns the drawing of
    /// the counters on or off. No caller in the game (decomp `dd255b2`). The
    /// original keeps one byte.
    #[doc(alias = "func_800FA9A8")]
    pub fn set_draw_enabled(&mut self, enabled: i32) {
        self.draw_enabled = i32::from(enabled as u8);
    }
}

/// F85 \[fixed\]. `func_800FA9B4`: the box's maximum (nothing without a box).
#[doc(alias = "func_800FA9B4")]
pub fn set_slot_extra<W: UiState + UiWorld>(world: &mut W, slot: usize, extra: i32) {
    with_infobar(world, slot, |world, infobar| {
        world.set_infobar_max(infobar, extra);
    });
}

/// F85 \[fixed\]. `func_800FA9F4`: the box's option (nothing without a box).
#[doc(alias = "func_800FA9F4")]
pub fn set_slot_option<W: UiState + UiWorld>(world: &mut W, slot: usize, value: i32) {
    with_infobar(world, slot, |world, infobar| {
        world.set_infobar_extra(infobar, value);
    });
}

/// F85 \[fixed\]. `func_800FAA34` (mode 1) and `func_800FAA74` (mode 2): the
/// box's highlight (nothing without a box).
#[doc(alias = "func_800FAA34")]
#[doc(alias = "func_800FAA74")]
pub fn highlight_slot<W: UiState + UiWorld>(world: &mut W, slot: usize, mode: i32) {
    with_infobar(world, slot, |world, infobar| {
        world.set_infobar_tint(infobar, mode);
    });
}

/// F86 \[fixed\]. `func_800FAAB4`: gives a place with a box another style, 2 s
/// of time and the `hidden` mark; `false` if there is no box or the box
/// refuses the new item. The style is stored before the box is asked.
#[doc(alias = "func_800FAAB4")]
pub fn restyle_slot<W: UiState + UiWorld>(world: &mut W, slot: usize, style: i32) -> bool {
    let place = slot_mut(world, slot);
    if place.infobar.is_none() {
        return false;
    }
    place.style = style as i8;
    want_slot(world, slot, 1);
    let swapped = with_infobar(world, slot, |world, infobar| {
        world.swap_infobar_item(infobar, style)
    });
    if swapped != Some(true) {
        return false;
    }
    let place = slot_mut(world, slot);
    place.timer = SLOT_HOLD_SECONDS;
    with_infobar(world, slot, |world, infobar| {
        world.show_infobar(infobar, false);
    });
    slot_mut(world, slot).hidden = 1;
    true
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

    // ----------------------------------------------------------- the places

    /// Implements the `UiWorld` methods a test does not reach, each with an
    /// `unreachable!` body (the service trait is large and a unit test world
    /// needs a few of its methods).
    macro_rules! unreached_ui_methods {
        ($(fn $name:ident(&mut self $(, $arg:ident: $ty:ty)*) $(-> $ret:ty)?;)*) => {$(
            #[allow(unused_variables)]
            fn $name(&mut self $(, $arg: $ty)*) $(-> $ret)? {
                unreachable!(concat!("UiWorld::", stringify!($name), " is not called by the tests"))
            }
        )*};
    }

    /// A world with a `Hud` whose infobar calls are logged.
    struct PlaceWorld {
        hud: Hud,
        log: Vec<String>,
        /// What `is_hidden`, `is_shown`, `is_opening` answer.
        hidden: bool,
        shown: bool,
        opening: bool,
        /// What the box answers to the item query and to a swap.
        item: i32,
        swap: bool,
    }

    impl PlaceWorld {
        fn new() -> PlaceWorld {
            let mut hud = Hud::default();
            hud.tables.easing = [21, 17, 13, 10, 7, 5, 3, 2, -1, -1];
            hud.tables.groups = vec![CounterGroup { slots: vec![1] }];
            PlaceWorld {
                hud,
                log: Vec::new(),
                hidden: false,
                shown: false,
                opening: false,
                item: 0,
                swap: true,
            }
        }

        fn with_box(mut self, slot: usize) -> PlaceWorld {
            self.hud.slots.slots[slot].infobar = Some(Box::default());
            self
        }

        fn phase(mut self, slot: usize, phase: SlidePhase) -> PlaceWorld {
            self.hud.slots.slots[slot].phase = phase;
            self
        }
    }

    impl UiState for PlaceWorld {
        fn hud(&self) -> &Hud {
            &self.hud
        }
        fn hud_mut(&mut self) -> &mut Hud {
            &mut self.hud
        }
    }

    impl UiWorld for PlaceWorld {
        fn new_infobar(
            &mut self,
            item: InfobarItem,
            side: u8,
            style: InfobarStyle,
        ) -> Box<Infobar> {
            self.log.push(format!("new {} {side} {}", item.0, style.0));
            Box::default()
        }
        fn free_infobar(&mut self, _: Box<Infobar>) {
            self.log.push("free".to_string());
        }
        fn update_infobar(&mut self, _: &mut Infobar) {
            self.log.push("update".to_string());
        }
        fn show_infobar(&mut self, _: &mut Infobar, shown: bool) {
            self.log.push(format!("show {shown}"));
        }
        fn set_infobar_style(&mut self, _: &mut Infobar, style: i32) {
            self.log.push(format!("style {style}"));
        }
        fn set_infobar_extra(&mut self, _: &mut Infobar, extra: i32) {
            self.log.push(format!("extra {extra}"));
        }
        fn set_infobar_tint(&mut self, _: &mut Infobar, tint: i32) {
            self.log.push(format!("tint {tint}"));
        }
        fn swap_infobar_item(&mut self, _: &mut Infobar, item: i32) -> bool {
            self.log.push(format!("swap {item}"));
            self.swap
        }
        fn set_infobar_value(&mut self, _: &mut Infobar, value: u32) {
            self.log.push(format!("value {value}"));
        }
        fn set_infobar_max(&mut self, _: &mut Infobar, max: i32) {
            self.log.push(format!("max {max}"));
        }
        fn infobar_item(&mut self, _: &Infobar) -> i32 {
            self.item
        }
        fn infobar_is_hidden(&mut self, _: &Infobar) -> bool {
            self.hidden
        }
        fn infobar_is_shown(&mut self, _: &Infobar) -> bool {
            self.shown
        }
        fn infobar_is_opening(&mut self, _: &Infobar) -> bool {
            self.opening
        }
        unreached_ui_methods! {
            fn intro_text_seen(&mut self) -> bool;
            fn spawn_intro_text(&mut self, always: bool) -> bool;
            fn update_health_display(&mut self);
            fn update_counters(&mut self);
            fn update_counter_slots(&mut self);
            fn show_counter(&mut self, item: HudItem, value: u32, extra: u32);
            fn hide_counter(&mut self, item: HudItem) -> bool;
            fn reset_health_display(&mut self);
            fn note_level_entered(&mut self);
            fn prepare_health_display(&mut self, map: MapId);
            fn set_health_display(&mut self, show: i32);
            fn request_transformation_change(&mut self, transformation: u32);
            fn request_health_hide(&mut self);
            fn transformation_change(&mut self) -> TransformationChange;
            fn hold_health_display(&mut self, hold: bool);
            fn open_pause_menu(&mut self);
            fn close_pause_menu(&mut self);
            fn update_pause_menu(&mut self) -> i32;
            fn draw_pause_layer(&mut self, gfx: &mut DisplayList);
            fn reset_pause_layer(&mut self);
            fn pause_pressed(&mut self) -> bool;
            fn reset_counters(&mut self);
            fn set_counter(&mut self, item: HudItem, value: i32, extra: i32) -> bool;
            fn set_counter_style(&mut self, item: HudItem, style: u8);
            fn set_counter_now(&mut self, item: HudItem, value: i32);
            fn counter_style(&mut self, item: HudItem) -> u8;
            fn counter_slot(&mut self, item: HudItem) -> Option<usize>;
            fn counter_settled(&mut self, item: HudItem) -> bool;
            fn flash_counter(&mut self, item: HudItem) -> bool;
            fn counter_variant(&mut self, item: HudItem) -> u8;
            fn reset_counter_slots(&mut self);
            fn draw_counter_slots(&mut self, gfx: &mut DisplayList);
            fn free_counter_slots(&mut self);
            fn show_in_slot(&mut self, value: u32, slot: usize, style: i32, variant: u32) -> bool;
            fn slide_out_slot(&mut self, slot: usize, style: i32) -> bool;
            fn slot_state(&mut self, slot: usize, style: i32) -> Option<bool>;
            fn slot_settled(&mut self, slot: usize, style: i32) -> Option<bool>;
            fn set_slot_extra(&mut self, slot: usize, extra: i32);
            fn set_slot_option(&mut self, slot: usize, value: i32);
            fn highlight_slot(&mut self, slot: usize);
            fn restyle_slot(&mut self, slot: usize, style: i32) -> bool;
            fn new_pause_menu(&mut self, player: PlayerSlot) -> Box<PauseMenu>;
            fn free_pause_menu(&mut self);
            fn run_pause_menu(&mut self) -> bool;
            fn draw_pause_menu(&mut self, gfx: &mut DisplayList);
            fn draw_infobar(&mut self, gfx: &mut DisplayList, infobar: &mut Infobar, x: i16, y: i16);
        }
        #[allow(unused_variables)]
        fn create_option_menu(
            &mut self,
            owner: crate::actors::framework::array::ActorIndex,
            block: i16,
            argument: i32,
            hook: Option<crate::subsystems::ui::option_menu::OptionMenuHook<Self>>,
            strings: i32,
        ) {
            unreachable!("UiWorld::create_option_menu is not called by the test world")
        }
        #[allow(unused_variables)]
        fn destroy_option_menu(
            &mut self,
            owner: crate::actors::framework::array::ActorIndex,
            block: i16,
        ) {
            unreachable!("UiWorld::destroy_option_menu is not called by the test world")
        }
        #[allow(unused_variables)]
        fn update_option_menu(
            &mut self,
            menu: &mut crate::subsystems::ui::option_menu::OptionMenu,
        ) {
            unreachable!("UiWorld::update_option_menu is not called by the test world")
        }
        #[allow(unused_variables)]
        fn draw_option_menu(
            &mut self,
            menu: &mut crate::subsystems::ui::option_menu::OptionMenu,
            gfx: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!("UiWorld::draw_option_menu is not called by the test world")
        }
        #[allow(unused_variables)]
        fn set_title_portrait(
            &mut self,
            menu: &mut crate::subsystems::ui::option_menu::OptionMenu,
            portrait: i16,
        ) {
            unreachable!("UiWorld::set_title_portrait is not called by the test world")
        }
        #[allow(unused_variables)]
        fn message_option_owner(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
            reply: i32,
            index: i32,
            event: crate::subsystems::ui::option_menu::OptionEvent,
        ) {
            unreachable!("UiWorld::message_option_owner is not called by the test world")
        }
        #[allow(unused_variables)]
        fn show_intro_text(
            &mut self,
            strings: u16,
            index: i16,
            timing: u8,
            placement: crate::subsystems::ui::intro_text::IntroPlacement,
        ) {
            unreachable!("UiWorld::show_intro_text is not called by the test world")
        }
        #[allow(unused_variables)]
        fn reset_dialog_picture_placement(&mut self) {
            unreachable!("UiWorld::reset_dialog_picture_placement is not called by the test world")
        }
        #[allow(unused_variables)]
        fn set_dialog_picture_origin(&mut self, x: i32, y: i32) {
            unreachable!("UiWorld::set_dialog_picture_origin is not called by the test world")
        }
        #[allow(unused_variables)]
        fn set_dialog_picture_scale(&mut self, scale: f32) {
            unreachable!("UiWorld::set_dialog_picture_scale is not called by the test world")
        }
        #[allow(unused_variables)]
        fn draw_dialog_model(
            &mut self,
            gfx: &mut bt_render::gfx::display_list::DisplayList,
            width: f32,
            turns: i32,
            alpha: i32,
        ) {
            unreachable!("UiWorld::draw_dialog_model is not called by the test world")
        }
        #[allow(unused_variables)]
        fn draw_dialog_sprite(
            &mut self,
            gfx: &mut bt_render::gfx::display_list::DisplayList,
            sprite: i32,
            frame: i32,
            dx: f32,
            dy: f32,
            alpha: i32,
            flip: bool,
        ) {
            unreachable!("UiWorld::draw_dialog_sprite is not called by the test world")
        }
    }

    #[test]
    fn a_reset_puts_each_place_one_slide_away_from_its_rest() {
        let mut world = PlaceWorld::new();
        let slots = &mut world.hud.slots.slots;
        // Side 0 slides in from the left, 2 from the right, 1 from the top,
        // 3 from the bottom.
        for (slot, side) in slots.iter_mut().zip([0, 1, 2, 3]) {
            slot.side = side;
            slot.rest_x = 100;
            slot.rest_y = 50;
            slot.wanted = 1;
            slot.hidden = 1;
            slot.variant = 9;
            slot.phase = SlidePhase::Shown;
        }
        reset_counter_slots(&mut world);
        // The easing's sum is 76.
        let at = |slot: usize| {
            let place = &world.hud.slots.slots[slot];
            (place.dx, place.dy, place.x, place.y)
        };
        assert_eq!(at(0), (1, 0, 24, 50));
        assert_eq!(at(1), (0, -1, 100, 126));
        assert_eq!(at(2), (-1, 0, 176, 50));
        assert_eq!(at(3), (0, 1, 100, -26));
        let place = &world.hud.slots.slots[0];
        assert_eq!((place.wanted, place.hidden, place.variant), (0, 0, 0));
        assert_eq!(place.phase, SlidePhase::Hidden);
        assert_eq!(world.hud.slots.draw_enabled, 1);
    }

    #[test]
    fn a_slide_in_makes_a_box_once_and_a_phase_out_frees_it() {
        let mut world = PlaceWorld::new();
        world.hud.slots.slots[2].style = -3;
        world.hud.slots.slots[2].layout = 4;
        world.hud.slots.slots[2].variant = 5;
        set_slot_phase(&mut world, 2, SlidePhase::SlidingIn);
        assert!(world.hud.slots.slots[2].infobar.is_some());
        assert_eq!(world.log, ["new -3 4 5"]);
        // The same phase again does nothing.
        set_slot_phase(&mut world, 2, SlidePhase::SlidingIn);
        assert_eq!(world.log.len(), 1);
        set_slot_phase(&mut world, 2, SlidePhase::Hidden);
        assert!(world.hud.slots.slots[2].infobar.is_none());
        assert_eq!(world.log.last().map(String::as_str), Some("free"));
    }

    #[test]
    fn a_shown_place_snaps_to_its_rest_and_shows_its_box_unless_hidden() {
        let mut world = PlaceWorld::new().with_box(3);
        let place = &mut world.hud.slots.slots[3];
        (place.rest_x, place.rest_y, place.x, place.y) = (10, 20, 1, 2);
        set_slot_phase(&mut world, 3, SlidePhase::Shown);
        let place = &world.hud.slots.slots[3];
        assert_eq!((place.x, place.y), (10, 20));
        assert_eq!(world.log, ["show true"]);
        // Hidden: no call, so no box is needed either.
        let mut world = PlaceWorld::new();
        world.hud.slots.slots[3].hidden = 1;
        set_slot_phase(&mut world, 3, SlidePhase::Shown);
        assert!(world.log.is_empty());
    }

    #[test]
    #[should_panic(expected = "slot slid in without a box")]
    fn a_shown_place_without_a_box_panics() {
        let mut world = PlaceWorld::new();
        set_slot_phase(&mut world, 0, SlidePhase::Shown);
    }

    #[test]
    #[should_panic(expected = "slot slid out without a box")]
    fn a_sliding_out_place_without_a_box_panics() {
        let mut world = PlaceWorld::new();
        set_slot_phase(&mut world, 0, SlidePhase::SlidingOut);
    }

    #[test]
    #[should_panic(expected = "counter slot beyond the 48 places: 48")]
    fn a_place_beyond_the_table_panics() {
        let mut world = PlaceWorld::new();
        want_slot(&mut world, 48, 1);
    }

    #[test]
    #[should_panic(expected = "counter slot beyond the 48 places: 48")]
    fn a_query_beyond_the_table_panics() {
        let mut world = PlaceWorld::new();
        slot_state(&mut world, 48, 0);
    }

    #[test]
    fn a_request_stores_itself_and_moves_the_phase() {
        let mut world = PlaceWorld::new().with_box(4).phase(4, SlidePhase::Shown);
        want_slot(&mut world, 4, 0);
        assert_eq!(world.hud.slots.slots[4].wanted, 0);
        assert_eq!(world.hud.slots.slots[4].phase, SlidePhase::SlidingOut);
        want_slot(&mut world, 4, 1);
        assert_eq!(world.hud.slots.slots[4].wanted, 1);
        assert_eq!(world.hud.slots.slots[4].phase, SlidePhase::SlidingIn);
        // Any other request only stores.
        want_slot(&mut world, 4, 7);
        assert_eq!(world.hud.slots.slots[4].wanted, 7);
        assert_eq!(world.hud.slots.slots[4].phase, SlidePhase::SlidingIn);
    }

    #[test]
    fn the_queries_compare_the_style_as_a_signed_byte() {
        let mut world = PlaceWorld::new().with_box(5).phase(5, SlidePhase::Shown);
        world.hud.slots.slots[5].style = -128;
        world.shown = true;
        // 0x80 is not -128 as an int: it never matches.
        assert_eq!(slot_state(&mut world, 5, 0x80), None);
        assert_eq!(slot_state(&mut world, 5, -128), Some(true));
        assert!(!slot_settled_in(&mut world, 5, 0x80));
        assert!(slot_settled_in(&mut world, 5, -128));
        world.hidden = true;
        assert_eq!(slot_settled(&mut world, 5, -128), Some(true));
        assert_eq!(slot_settled(&mut world, 5, 0), None);
        world.hud.slots.slots[5].phase = SlidePhase::SlidingIn;
        assert_eq!(slot_state(&mut world, 5, -128), Some(true));
        assert_eq!(slot_settled(&mut world, 5, -128), Some(false));
        assert!(!slot_settled_in(&mut world, 5, -128));
        world.hud.slots.slots[5].phase = SlidePhase::Hidden;
        assert_eq!(slot_state(&mut world, 5, -128), Some(false));
        // No box: none.
        assert_eq!(slot_state(&mut world, 6, 0), None);
    }

    #[test]
    fn a_value_is_shown_with_the_variant_and_two_seconds() {
        let mut world = PlaceWorld::new().with_box(2).phase(2, SlidePhase::Shown);
        world.hud.slots.slots[2].style = 7;
        world.item = 7;
        assert!(show_in_slot(&mut world, 99, 2, 7, 0));
        let place = &world.hud.slots.slots[2];
        assert_eq!(
            (place.style, place.variant, place.hidden, place.wanted),
            (7, 0, 0, 1)
        );
        assert_eq!(place.timer, 2.0);
        // The same style and variant: no swap, the box is not hidden (its item
        // is the style), then the variant and the value.
        assert_eq!(world.log, ["style 0", "value 99"]);
    }

    #[test]
    fn another_style_asks_the_box_to_swap() {
        let mut world = PlaceWorld::new().with_box(2).phase(2, SlidePhase::Shown);
        world.hud.slots.slots[2].style = 7;
        world.item = 7;
        world.shown = true;
        assert!(show_in_slot(&mut world, 1, 2, 8, 3));
        let place = &world.hud.slots.slots[2];
        assert_eq!((place.style, place.variant), (8, 3));
        // The swap, then the box still shows item 7 against style 8: hidden.
        assert_eq!(world.log, ["swap 8", "show false", "style 3", "value 1"]);
        // A box that is opening refuses before the swap; a refusing swap too.
        let mut world = PlaceWorld::new().with_box(2).phase(2, SlidePhase::Shown);
        world.opening = true;
        assert!(!show_in_slot(&mut world, 1, 2, 8, 0));
        assert!(world.log.is_empty());
        let mut world = PlaceWorld::new().with_box(2).phase(2, SlidePhase::Shown);
        world.swap = false;
        assert!(!show_in_slot(&mut world, 1, 2, 8, 0));
        assert_eq!(world.log, ["swap 8"]);
        assert_eq!(world.hud.slots.slots[2].style, 0);
    }

    #[test]
    #[should_panic(expected = "slot shown without a box")]
    fn a_shown_place_without_a_box_cannot_show_a_value() {
        let mut world = PlaceWorld::new().phase(2, SlidePhase::Shown);
        show_in_slot(&mut world, 1, 2, 0, 0);
    }

    #[test]
    #[should_panic(expected = "slot value without a box")]
    fn a_value_without_a_box_panics() {
        let mut world = PlaceWorld::new();
        set_slot_value(&mut world, 0, 1, 2);
    }

    #[test]
    fn the_setters_do_nothing_without_a_box() {
        let mut world = PlaceWorld::new();
        set_slot_extra(&mut world, 0, 5);
        set_slot_option(&mut world, 0, 5);
        highlight_slot(&mut world, 0, 1);
        assert!(!restyle_slot(&mut world, 0, 1));
        assert!(!slide_out_slot(&mut world, 0, 0));
        assert!(world.log.is_empty());
        let mut world = PlaceWorld::new().with_box(0);
        set_slot_extra(&mut world, 0, 5);
        set_slot_option(&mut world, 0, 6);
        highlight_slot(&mut world, 0, 2);
        assert_eq!(world.log, ["max 5", "extra 6", "tint 2"]);
    }

    #[test]
    fn a_restyle_stores_the_style_before_the_box_is_asked() {
        let mut world = PlaceWorld::new().with_box(0).phase(0, SlidePhase::Shown);
        world.swap = false;
        assert!(!restyle_slot(&mut world, 0, 9));
        assert_eq!(world.hud.slots.slots[0].style, 9);
        assert_eq!(world.hud.slots.slots[0].wanted, 1);
        assert_eq!(world.hud.slots.slots[0].hidden, 0);
        world.swap = true;
        assert!(restyle_slot(&mut world, 0, 10));
        let place = &world.hud.slots.slots[0];
        assert_eq!((place.style, place.hidden, place.timer), (10, 1, 2.0));
    }

    #[test]
    fn the_draw_switch_keeps_a_byte() {
        let mut slots = CounterSlots::default();
        slots.set_draw_enabled(0x100);
        assert_eq!(slots.draw_enabled, 0);
        slots.set_draw_enabled(-1);
        assert_eq!(slots.draw_enabled, 0xFF);
    }

    #[test]
    fn a_free_place_without_a_slide_steps_by_the_easing() {
        let mut world = PlaceWorld::new()
            .with_box(0)
            .phase(0, SlidePhase::SlidingIn);
        world.hud.slots.slots[0].dx = 1;
        world.hud.slots.slots[0].dy = -1;
        advance_counter_slots(&mut world, 0.0);
        let place = &world.hud.slots.slots[0];
        assert_eq!((place.x, place.y, place.step), (21, -21, 1));
        // From the ninth step on, the place is shown (phase 2) with the box.
        world.hud.slots.slots[0].step = 9;
        world.hud.slots.slots[0].hidden = 1;
        advance_counter_slots(&mut world, 0.0);
        let place = &world.hud.slots.slots[0];
        assert_eq!((place.step, place.phase), (10, SlidePhase::Shown));
        // A negative step counts as above 10: the place is shown at once.
        world.hud.slots.slots[0].step = -4;
        world.hud.slots.slots[0].phase = SlidePhase::SlidingIn;
        advance_counter_slots(&mut world, 0.0);
        assert_eq!(world.hud.slots.slots[0].step, 10);
    }

    #[test]
    fn a_sliding_out_place_waits_for_its_box_and_ends_hidden() {
        let mut world = PlaceWorld::new()
            .with_box(0)
            .phase(0, SlidePhase::SlidingOut);
        world.hud.slots.slots[0].step = 1;
        world.hud.slots.slots[0].dx = 2;
        // The box is not hidden yet: nothing moves.
        advance_counter_slots(&mut world, 0.0);
        assert_eq!(world.hud.slots.slots[0].step, 1);
        world.hidden = true;
        advance_counter_slots(&mut world, 0.0);
        let place = &world.hud.slots.slots[0];
        assert_eq!(
            (place.step, place.x, place.phase),
            (0, -42, SlidePhase::Hidden)
        );
        assert!(place.infobar.is_none());
    }

    #[test]
    #[should_panic(expected = "slot asked without a box")]
    fn a_shown_place_without_a_box_cannot_be_updated() {
        let mut world = PlaceWorld::new().phase(7, SlidePhase::Shown);
        advance_counter_slots(&mut world, 0.0);
    }

    #[test]
    #[should_panic(expected = "slide step beyond the easing table: 10")]
    fn a_step_beyond_the_easing_panics() {
        let mut world = PlaceWorld::new()
            .with_box(0)
            .phase(0, SlidePhase::SlidingOut);
        world.hud.slots.slots[0].step = 11;
        world.hidden = true;
        advance_counter_slots(&mut world, 0.0);
    }

    #[test]
    fn a_wanted_place_that_has_settled_counts_its_timer_down() {
        let mut world = PlaceWorld::new().with_box(0).phase(0, SlidePhase::Shown);
        world.shown = true;
        let place = &mut world.hud.slots.slots[0];
        (place.wanted, place.timer) = (1, 0.5);
        advance_counter_slots(&mut world, 0.25);
        assert_eq!(world.hud.slots.slots[0].timer, 0.25);
        assert_eq!(world.hud.slots.slots[0].phase, SlidePhase::Shown);
        advance_counter_slots(&mut world, 0.5);
        let place = &world.hud.slots.slots[0];
        assert_eq!(
            (place.timer, place.wanted, place.phase),
            (0.0, 0, SlidePhase::SlidingOut)
        );
        // A negative timer never runs out.
        let mut world = PlaceWorld::new().with_box(0).phase(0, SlidePhase::Shown);
        world.shown = true;
        let place = &mut world.hud.slots.slots[0];
        (place.wanted, place.timer) = (1, -1.0);
        advance_counter_slots(&mut world, 10.0);
        assert_eq!(world.hud.slots.slots[0].timer, -1.0);
    }

    // ----------------------------------------------------------- the counters

    #[test]
    fn a_first_value_wraps_into_halfwords_and_makes_an_unused_entry() {
        let mut world = PlaceWorld::new();
        // The group's place has no box and is hidden: the show makes one.
        world.hud.counters.entries[0].group = 0;
        show_counter(&mut world, HudItem(0xC0), 0x1_8001, 0x1_0005);
        let entry = world.hud.counters.entries[0];
        assert_eq!((entry.target, entry.extra), (-32767, 5));
        assert_eq!(entry.displayed, 98305.0);
        // A negative target is the "unused" mark: set_counter takes the first
        // path again.
        world.hud.counters.entries[1].target = -1;
        world.hud.counters.entries[1].group = 0;
        // The unused path returns the show's answer: the box was made.
        assert!(set_counter(&mut world, HudItem(0xC1), 7, 8));
        assert_eq!(world.hud.counters.entries[1].target, 7);
        assert_eq!(world.hud.counters.entries[1].displayed, 7.0);
    }

    #[test]
    fn a_counter_that_could_not_be_shown_jumps_to_its_target() {
        let mut world = PlaceWorld::new().with_box(1).phase(1, SlidePhase::Shown);
        world.hud.slots.slots[1].style = 3;
        world.hud.counters.entries[0] = CounterEntry {
            group: 0,
            style: 4,
            variant: 0,
            target: 5,
            extra: 0,
            displayed: 99.0,
        };
        world.opening = true;
        assert!(!set_counter(&mut world, HudItem(0xC0), 40, 9));
        let entry = world.hud.counters.entries[0];
        assert_eq!((entry.target, entry.extra, entry.displayed), (40, 9, 40.0));
        // Shown: the display stays where it was.
        world.opening = false;
        world.item = 4;
        assert!(set_counter(&mut world, HudItem(0xC0), 41, 9));
        assert_eq!(world.hud.counters.entries[0].displayed, 40.0);
        assert_eq!(world.hud.counters.slot_items[1], Some(HudItem(0xC0)));
    }

    #[test]
    fn the_display_rolls_by_at_most_one_and_a_falling_counter_at_the_floor() {
        let mut world = PlaceWorld::new().with_box(1).phase(1, SlidePhase::Shown);
        world.shown = true;
        world.item = 0;
        world.hud.counters.slot_items[1] = Some(HudItem(0xC0));
        world.hud.counters.entries[0] = CounterEntry {
            group: 0,
            style: 0,
            variant: 0,
            target: 100,
            extra: 0,
            displayed: 0.0,
        };
        // 100 away: 100 * 0.005 = 0.5 of a step.
        roll_counters(&mut world, 0.005);
        assert_eq!(world.hud.counters.entries[0].displayed, 0.5);
        // Close by: the floor of 8 per second.
        world.hud.counters.entries[0].displayed = 98.0;
        roll_counters(&mut world, 0.0625);
        assert_eq!(world.hud.counters.entries[0].displayed, 98.5);
        // Falling: always the floor, in the other direction.
        world.hud.counters.entries[0].displayed = 120.0;
        roll_counters(&mut world, 0.0625);
        assert_eq!(world.hud.counters.entries[0].displayed, 119.5);
        // A big step is cut at 1.0.
        world.hud.counters.entries[0].displayed = 0.0;
        roll_counters(&mut world, 10.0);
        assert_eq!(world.hud.counters.entries[0].displayed, 1.0);
        // On the target (after truncation) nothing moves.
        world.hud.counters.entries[0].displayed = 100.75;
        roll_counters(&mut world, 10.0);
        assert_eq!(world.hud.counters.entries[0].displayed, 100.75);
    }

    #[test]
    fn a_counter_that_lost_its_place_is_freed_in_the_frame() {
        let mut world = PlaceWorld::new().with_box(1).phase(1, SlidePhase::Hidden);
        world.hud.counters.slot_items[1] = Some(HudItem(0xC0));
        roll_counters(&mut world, 0.0);
        assert_eq!(world.hud.counters.slot_items[1], None);
    }

    #[test]
    fn the_counters_setters_and_getters_use_the_entry() {
        let mut counters = Counters::default();
        counters.set_style(HudItem(0xC2), 0x90);
        counters.entry_mut(HudItem(0xC2)).variant = 6;
        assert_eq!(
            (
                counters.style(HudItem(0xC2)),
                counters.variant(HudItem(0xC2))
            ),
            (0x90, 6)
        );
        counters.set_now(HudItem(0xC2), -70000);
        let entry = counters.entry(HudItem(0xC2));
        assert_eq!((entry.displayed, entry.target), (-70000.0, -4464));
        // The item's slot is looked up in the entry's group.
        let tables = HudTables {
            groups: vec![CounterGroup { slots: vec![4, 2] }],
            ..HudTables::default()
        };
        counters.slot_items[2] = Some(HudItem(0xC2));
        assert_eq!(counters.slot(&tables, HudItem(0xC2)), Some(2));
        assert_eq!(counters.slot(&tables, HudItem(0xC3)), None);
    }

    #[test]
    fn a_hidden_counter_asks_its_place_to_slide_out() {
        let mut world = PlaceWorld::new().with_box(1).phase(1, SlidePhase::Shown);
        world.hud.slots.slots[1].style = 5;
        world.hud.counters.slot_items[1] = Some(HudItem(0xC0));
        world.hud.counters.entries[0].style = 5;
        assert!(hide_counter(&mut world, HudItem(0xC0)));
        assert_eq!(world.hud.slots.slots[1].phase, SlidePhase::SlidingOut);
        // Another style: the place is not the counter's.
        world.hud.counters.entries[0].style = 6;
        assert!(!hide_counter(&mut world, HudItem(0xC0)));
        // A flash highlights (mode 2) the box of a counter with a place.
        assert!(flash_counter(&mut world, HudItem(0xC0)));
        assert_eq!(world.log.last().map(String::as_str), Some("tint 2"));
        assert!(!flash_counter(&mut world, HudItem(0xC1)));
        // Settled in: the place's phase 2 and its box shown.
        world.hud.slots.slots[1].phase = SlidePhase::Shown;
        world.shown = true;
        assert!(!counter_settled(&mut world, HudItem(0xC0)));
        world.hud.counters.entries[0].style = 5;
        assert!(counter_settled(&mut world, HudItem(0xC0)));
        assert!(counter_visible(&mut world, HudItem(0xC0)));
    }
}
