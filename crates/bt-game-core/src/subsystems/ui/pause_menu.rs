//! `subsystems::ui::pause_menu` (TU `gc/newpause.c`): the in-game pause menu. An option menu
//! ([`OptionMenu`], unit U1) of up to five entries chosen by the
//! game mode (seven variants), the totals pages (items, Jinjos, totals, one page per level) with a sliding
//! header, the B button and the stick's arrows, the "are you sure" confirmation that cycles texts, the
//! game-over page with its fading picture, the music ducking on open and close, and the exit kinds (resume,
//! quit to the menus, restart).
//!
//! # Shape
//!
//! [`PauseMenu`] is the record `gcnewpause_entrypoint_0` makes (0x30 bytes plus the embedded option menu at
//! +0x30); [`Hud::pause_menu`](super::Hud::pause_menu) holds it. The option menu's handler reaches the
//! pause menu that holds it ([`OptionMenuAt::PauseMenu`]) while the menu's own update runs, so every
//! function that calls the world is a free function that addresses the record through
//! [`PauseMenuServices::pause_menu`] and looks it up again after each call that may run the handler. The
//! pure parts (the slides, the page tables' lookups) are methods; the tables are ROM content
//! ([`PauseTables`], read at load and handed out by [`PauseMenuServices::pause_tables`]).
//!
//! What the menu needs of the rest of the game (the frame updates, the pads, the sounds, the music, the
//! counters' slots, the progress, the session, the sprites, the kerned text) is the narrow trait
//! [`PauseMenuServices`]; its methods keep the original function's arguments and results.
//! [`PauseMenuWorld`] bundles it with the option menu's bounds.
//!
//! # Equivalence decisions
//!
//! * `gcnewpause_entrypoint_0` clears only the first 0x30 bytes and leaves the option menu to
//!   [`open_options`] (which clears it): the port's record starts with the option menu's `Default`.
//! * The record is made by [`new_pause_menu`] without the world's record present, so the opening page's
//!   effects are [`begin_opening`] (which takes no record); [`enter_page`] runs the same function when
//!   the record is there.
//! * The NON_MATCHING branch of `gcnewpause_entrypoint_2` is an empty stub; the matching branch is
//!   [`run_pause_menu`].
//! * `func_80801844` passes the total in a register (category D): its C calls `func_800FA9B4` with the
//!   slot only; the total stays in the second argument register. [`totals::slide_count_with_total`] gives
//!   [`PauseMenuServices::set_slot_extra`] the total.
//! * The original's `func_80801330` has a parameter it never reads (the page); [`PauseMenu::slide_header`]
//!   leaves it out.
//! * [`PauseVariant`] is named by what makes the variant: a held key item adds one, a found Jinjo adds two.
//!
//! # Glitch candidates
//!
//! A table row the original reads beside its table, a header without its string table, and a controller or
//! player count outside the split layouts' index panic with their own message (below); an option row's
//! action byte beyond the TU's literals does nothing, as in the original (the switch has no default).

pub mod header;
#[cfg(test)]
mod tests;
pub mod totals;

use super::option_menu::{
    OptionEvent, OptionHandler, OptionMenu, OptionMenuAt, OptionMenuBounds, OptionMode,
    reset_option_menu, select_option, update_option_menu,
};
use crate::subsystems::dialog::Portrait;
use crate::subsystems::dialog::ZoomboxStatus;
use crate::subsystems::dialog::zoombox::draw::ZoomboxDrawWorld;
use crate::subsystems::dialog::zoombox::record::TextRef;
use bt_core::math::float::truncate_to_i32;
use bt_render::gfx::display_list::DisplayList;
use bt_render::sprite::frame_animator::AnimationKey;
use std::rc::Rc;
use totals::{any_jinjo_found, any_key_item_held, show_top_counters};

/// The sound set's volume every pause menu sound is played at.
pub const SOUND_VOLUME: i32 = 0x4650;
/// The string table of the totals pages' headers.
pub const HEADER_STRINGS: i16 = 0x1864;
/// The picture of the game-over page.
pub const GAME_OVER_PICTURE: i32 = 0x640;
/// The ids of the sounds the pause menu plays (sound set).
mod sounds {
    /// The page opens.
    pub const OPEN_PAGE: i32 = 4;
    /// A page turns or the menu goes on.
    pub const TURN: i32 = 2;
    /// A page starts to close.
    pub const CLOSE: i32 = 3;
    /// The closed page is gone.
    pub const GONE: i32 = 5;
}
/// How many frames after a page opened its sound waits.
const OPEN_SOUND_DELAY: u8 = 0xB;
/// The seconds the totals page waits after it opened or turned.
const TOTALS_DELAY: f32 = 0.2;
/// The seconds the game-over page stays.
const GAME_OVER_SECONDS: f32 = 5.0;
/// The seconds the confirmation's text waits to change.
const CONFIRM_SECONDS: f32 = 1.5;
/// How far the stick must be pushed to turn a page.
const STICK_THRESHOLD: f32 = 0.75;

/// The message of a panic where the original reads the variants' rows beside the table.
pub const OPTION_OUTSIDE_ROWS: &str = "pause menu: an option index beside the variant's rows";
/// The message of a panic where the original reads the split layouts' index beside the table.
pub const SPLIT_OUTSIDE_TABLE: &str =
    "pause menu: the controller and player count name no split layout";

/// T2, +0x00 (only this TU writes it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum PausePage {
    /// 0: no page (the freshly made record; Start leaves).
    #[default]
    Closed = 0,
    /// 1: the menu opens (music, the variant).
    Opening = 1,
    /// 2: the option menu.
    Main = 2,
    /// 3: a totals page.
    Totals = 3,
    /// 4: the menu closes.
    Leaving = 4,
    /// 5: the game-over page.
    GameOver = 5,
}

impl PausePage {
    /// The page of the original's byte, `None` beyond the literals of the TU.
    #[must_use]
    pub fn from_number(number: u8) -> Option<Self> {
        Some(match number {
            0 => Self::Closed,
            1 => Self::Opening,
            2 => Self::Main,
            3 => Self::Totals,
            4 => Self::Leaving,
            5 => Self::GameOver,
            _ => return None,
        })
    }
}

/// T3, +0x02: how the menu ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum PauseExit {
    /// 0: it does not.
    #[default]
    None = 0,
    /// 1: back to the game.
    Resume = 1,
    /// 2: the game-over picture faded out and the game was left.
    GameOverDone = 2,
    /// 3: back to the menus.
    Quit = 3,
    /// 4: the game restarts.
    Restart = 4,
}

impl PauseExit {
    /// The exit of the original's byte, `None` beyond the literals of the TU.
    #[must_use]
    pub fn from_number(number: u8) -> Option<Self> {
        Some(match number {
            0 => Self::None,
            1 => Self::Resume,
            2 => Self::GameOverDone,
            3 => Self::Quit,
            4 => Self::Restart,
            _ => return None,
        })
    }
}

/// T4, +0x0D: which option set the menu shows. A held key item adds one, a found Jinjo adds two.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum PauseVariant {
    /// 0: neither.
    #[default]
    Plain = 0,
    /// 1: a key item is held.
    WithItems = 1,
    /// 2: a Jinjo was found.
    WithJinjos = 2,
    /// 3: both.
    WithBoth = 3,
    /// 4: the game runs a replay.
    Replay = 4,
    /// 5: multiplayer on one shared screen.
    MultiplayerShared = 5,
    /// 6: multiplayer on split screens.
    MultiplayerSplit = 6,
}

impl PauseVariant {
    /// The variant of the original's byte, `None` beyond the literals of the TU.
    #[must_use]
    pub fn from_number(number: i8) -> Option<Self> {
        Some(match number {
            0 => Self::Plain,
            1 => Self::WithItems,
            2 => Self::WithJinjos,
            3 => Self::WithBoth,
            4 => Self::Replay,
            5 => Self::MultiplayerShared,
            6 => Self::MultiplayerSplit,
            _ => return None,
        })
    }

    /// The index into the variants' table.
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }
}

/// T5, +0x01: a totals page: 0 the items, 1 the Jinjos, 2 the totals, 3 to 13 a level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TotalsPage(pub u8);

impl TotalsPage {
    /// The page of the items.
    pub const ITEMS: Self = Self(0);
    /// The page of the Jinjos.
    pub const JINJOS: Self = Self(1);
    /// The page of the totals.
    pub const TOTALS: Self = Self(2);
}

/// What an option row does when it is chosen (the row's byte; the TU's switch has no default).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseAction {
    /// 0: back to the game.
    Resume,
    /// 1: show a totals page.
    ShowTotals,
    /// 2: the game-over page.
    GameOver,
    /// 3: quit to the menus.
    Quit,
    /// 4: restart.
    Restart,
}

impl PauseAction {
    /// The action of a row's byte; any other byte does nothing.
    #[must_use]
    pub fn from_byte(byte: u8) -> Option<Self> {
        Some(match byte {
            0 => Self::Resume,
            1 => Self::ShowTotals,
            2 => Self::GameOver,
            3 => Self::Quit,
            4 => Self::Restart,
            _ => return None,
        })
    }
}

/// T6: a sliding element: its position and its step (how far along the slide table it is).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slide {
    /// The position (the slide table's sum when settled out).
    pub position: i16,
    /// The step, 0 to 10.
    pub step: u8,
}

/// T7: one option row of a variant (6 bytes of ROM).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PauseOptionRow {
    /// The option's portrait.
    pub portrait: i16,
    /// The option's text.
    pub text: u8,
    /// The action's byte ([`PauseAction::from_byte`]).
    pub action: u8,
    /// The totals page the row opens (below 14) or any other number for "the current level's".
    pub page: u8,
    /// Whether the row asks "are you sure" first.
    pub confirm: bool,
}

/// One variant's row of the variants' table (8 bytes of ROM and its option rows).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PauseVariantRow {
    /// The option menu's string table.
    pub strings: i16,
    /// The header motion the variant's main page starts with.
    pub header_motion: i8,
    /// The option rows (their number is the row's size byte).
    pub rows: Vec<PauseOptionRow>,
}

/// A row of the level pages' table: a level and the totals page that shows it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LevelPageRow {
    /// The level (0 ends the table).
    pub level: i16,
    /// The totals page.
    pub page: i16,
}

/// A row of the items' table: an item, the slot it is shown in and the ability that shows it (0x3C: none).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemSlotRow {
    /// The item.
    pub item: i16,
    /// The slot.
    pub slot: u8,
    /// The ability that must be learned.
    pub ability: u8,
}

/// A row of the counted collectibles' table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountRow {
    /// The collectible's type (-1 ends the table).
    pub item_type: i16,
    /// The icon (the slot's style).
    pub icon: i16,
    /// The slot.
    pub slot: i16,
}

/// A row of the learned moves' table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MoveRow {
    /// The level the move is shown in (-1 ends the table).
    pub level: i8,
    /// The ability.
    pub ability: u8,
}

/// A row of the split-screen layouts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SplitLayout {
    /// The first box's x.
    pub x: i16,
    /// The first box's y.
    pub y: i16,
    /// Whether the boxes sit on the right side.
    pub right: i16,
}

/// The sound script the music ducking plays (three words of ROM).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PauseSoundScript(pub [u32; 3]);

/// T8: the tables of the TU, ROM content of the overlay (read at load; the oracle declares them as state).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PauseTables {
    /// `D_80802070`: the seven variants' rows.
    pub variants: Vec<PauseVariantRow>,
    /// `D_808020A8`: the level pages, with the terminating row (level 0).
    pub level_pages: Vec<LevelPageRow>,
    /// `D_808020D8`: the items.
    pub items: Vec<ItemSlotRow>,
    /// `D_80802124`: the slide steps (the first ten).
    pub slide_steps: Vec<i8>,
    /// `D_80802130`: the counted collectibles, without the terminating row.
    pub counts: Vec<CountRow>,
    /// `D_8080215C`: the learned moves, without the terminating row.
    pub moves: Vec<MoveRow>,
    /// `D_80802190`: the split layouts.
    pub split_layouts: Vec<SplitLayout>,
    /// `D_808021B4`: the split layout of a controller and player count.
    pub split_layout_index: Vec<u8>,
    /// `D_808021CC` and `D_808021E4`: the arrows' animation keys.
    pub sprite_keys: [Vec<AnimationKey>; 2],
    /// `D_808021C0`: the music ducking's sound script.
    pub sound_script: PauseSoundScript,
}

impl PauseTables {
    /// The variant's row.
    ///
    /// # Panics
    ///
    /// When the table has none.
    #[must_use]
    pub fn variant(&self, variant: PauseVariant) -> &PauseVariantRow {
        &self.variants[variant.index()]
    }

    /// The sum of the slide steps, as the `i8` the record keeps.
    #[must_use]
    pub fn slide_distance(&self) -> i8 {
        self.slide_steps
            .iter()
            .take(SLIDE_STEPS)
            .fold(0_i8, |sum, &step| sum.wrapping_add(step))
    }
}

/// How many of the slide table's bytes are steps.
pub const SLIDE_STEPS: usize = 10;

/// An image the sprite cache holds (`func_800D674C`): the two fields the pause menu reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PauseImage {
    /// The cache's handle (what the draw calls take).
    pub handle: u32,
    /// +0x8.
    pub width: i16,
    /// +0xA.
    pub height: i16,
}

/// T1: the pause menu's record.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PauseMenu {
    /// +0x00.
    pub page: PausePage,
    /// +0x01.
    pub totals_page: TotalsPage,
    /// +0x02.
    pub exit: PauseExit,
    /// +0x03: 1 in, -1 out, 0 still.
    pub header_motion: i8,
    /// +0x04: leave the totals page to the game (Start) rather than to the main page.
    pub leave_with_start: bool,
    /// +0x05: the last option chosen.
    pub chosen: u8,
    /// +0x06: the sum of the slide steps.
    pub slide_distance: i8,
    /// +0x07: -1, 0 or 1.
    pub page_turn: i8,
    /// +0x08.
    pub timer: f32,
    /// +0x0C.
    pub controller: u8,
    /// +0x0D.
    pub variant: PauseVariant,
    /// +0x0E: the confirmation's text (0: none).
    pub confirm_text: u8,
    /// +0x0F: the frames before the page's opening sound.
    pub sound_delay: u8,
    /// +0x10.
    pub confirm_first: u8,
    /// +0x11: the text a confirmation's jingle belongs to.
    pub confirm_jingle: u8,
    /// +0x12: one past the last text.
    pub confirm_end: u8,
    /// +0x14: the header's string table.
    pub strings: Option<super::option_menu::MenuStrings>,
    /// +0x18 and +0x1A.
    pub header: Slide,
    /// +0x1B.
    pub header_drawn: bool,
    /// +0x1C: the B button's animator (none: 0 in the original).
    pub b_arrow: Option<u8>,
    /// +0x1D: the stick's animator.
    pub stick_arrows: Option<u8>,
    /// +0x1E.
    pub can_left: bool,
    /// +0x1F.
    pub can_right: bool,
    /// +0x24 and +0x20.
    pub left: Slide,
    /// +0x26 and +0x21.
    pub right: Slide,
    /// +0x28 and +0x22.
    pub b: Slide,
    /// +0x2A.
    pub game_over_alpha: i16,
    /// +0x2C.
    pub game_over_fading_in: bool,
    /// +0x30: the option menu (U1).
    pub options: OptionMenu,
}

/// What the pause menu needs of the rest of the game. Every method is one call of the original with its
/// arguments and result (the original's name in the docs).
pub trait PauseMenuServices {
    /// The pause menu's record (`Hud::pause_menu`).
    ///
    /// # Panics
    ///
    /// When there is none.
    fn pause_menu(&mut self) -> &mut PauseMenu;
    /// The tables of the overlay.
    fn pause_tables(&mut self) -> Rc<PauseTables>;
    /// `func_800D2574`: the frame of the counters.
    fn update_counters(&mut self);
    /// `func_800C0438`: the frame of the dialog layer.
    fn update_dialog_frame(&mut self);
    /// `func_800E8A68`: the frame animators advance.
    fn advance_animators(&mut self);
    /// `func_80015FA0`: the frames Start has been held on a pad.
    fn start_hold_frames(&mut self, pad: u8) -> i32;
    /// `func_80016B30(pad, 1)`: the frames B has been held.
    fn b_hold_frames(&mut self, pad: u8) -> i32;
    /// `func_80016068`: the stick of a pad (x, y).
    fn pad_stick(&mut self, pad: u8) -> [f32; 2];
    /// `func_800D9078`: counts a timer down by the frame's time; `true` when it reaches zero.
    fn step_timer(&mut self, timer: &mut f32) -> bool;
    /// `func_800D8FF8`: the frame's time in seconds.
    fn frame_seconds(&mut self) -> f32;
    /// `_gcaudiolist_entrypoint_0`: a sound of the sound list.
    fn play_sound_list(&mut self, sound: i32);
    /// `_gcaudiolist_entrypoint_1`: a sound of the sound set at a volume.
    fn play_sound_set(&mut self, sound: i32, volume: i32);
    /// `func_800FC348`.
    fn fade_non_theme_tracks(&mut self, track: i32, time: i32, mode: i32);
    /// `func_800FEC60`.
    fn add_duck(&mut self, request: u32);
    /// `func_800FECB8`.
    fn remove_duck(&mut self, request: u32);
    /// `func_800FC124`.
    fn play_dedicated_track(&mut self, track: i32);
    /// `func_800FC1A8`.
    fn stop_dedicated_track(&mut self);
    /// `func_800FE4E4`.
    fn stop_theme(&mut self);
    /// `func_800FCAE0`.
    fn fade_track(&mut self, track: i32, from: i32, time: i32);
    /// `func_800FCA90`.
    fn stop_track_at_zero(&mut self, track: i32);
    /// `func_800FC660`.
    fn start_track_at(&mut self, track: i32);
    /// `func_800FC6B0`.
    fn start_track_when_free(&mut self, track: i32);
    /// `func_800C4B64`: the default pitch of the sound effects.
    fn set_default_pitch(&mut self, pitch: f32);
    /// `func_800C4AF0(NULL, script)`: plays a sound script.
    fn play_sound_script(&mut self, script: &PauseSoundScript);
    /// `func_800C06C4`.
    fn dialog_next_page(&mut self);
    /// `func_800C0710`.
    fn dialog_previous_page(&mut self);
    /// `func_80018634`: stops the rumble.
    fn stop_rumble(&mut self);
    /// `_gcfrontend_entrypoint_11`: quit to the menus.
    fn quit_to_menu(&mut self);
    /// `_gcfrontend_entrypoint_12`: restart the game.
    fn restart_game(&mut self);
    /// `_gcfrontend_entrypoint_13`: the game-over page is done.
    fn game_over_done(&mut self);
    /// `func_800D395C`: whether the game runs a replay.
    fn in_replay_mode(&mut self) -> bool;
    /// `func_800D3948`: whether the game runs in multiplayer.
    fn in_multiplayer(&mut self) -> bool;
    /// `_gcstatusDll_entrypoint_11`: the number of players.
    fn player_count(&mut self) -> i32;
    /// `func_800A946C`: the number of camera panes.
    fn camera_pane_count(&mut self) -> i32;
    /// `func_800D389C`: the saved game's pending write.
    fn begin_save_write(&mut self);
    /// `func_800A7AD4(transition, entry)`: a listed warp's transition.
    fn set_warp_transition(&mut self, transition: i32, entry: i32);
    /// `func_800EA05C`: the map the player is in.
    fn current_map(&mut self) -> i32;
    /// `_chchuffycont_entrypoint_3`: the level of the map Chuffy stands in.
    fn chuffy_level(&mut self) -> u32;
    /// `D_8012762D`: the level entered last (a byte).
    fn last_entered_level(&mut self) -> u8;
    /// `_gclevel_entrypoint_3`: whether a level is open.
    fn level_open(&mut self, level: i32) -> bool;
    /// `func_800C6E38`: whether an ability is learned.
    fn ability_learned(&mut self, ability: i32) -> bool;
    /// `func_800D1A04`: how many of an item the player holds.
    fn item_count(&mut self, item: i32) -> i32;
    /// `func_800D1C5C`: the counter an item is shown in.
    fn item_counter(&mut self, item: i32) -> i32;
    /// `func_800D1A6C`: the item's total (0: none).
    fn item_total(&mut self, item: i32) -> i32;
    /// `func_800D27A4`: a counter's style.
    fn counter_style(&mut self, counter: i32) -> i32;
    /// `func_800D28E8`: a counter's variant.
    fn counter_variant(&mut self, counter: i32) -> i32;
    /// `func_800D1338`: the Jinjos of a colour the player has.
    fn jinjo_count(&mut self, colour: i32) -> i32;
    /// `func_800D129C`: the Jinjos of a colour in total.
    fn jinjo_total(&mut self, colour: i32) -> i32;
    /// `func_800D0018`: the collectibles of a type found in a level.
    fn collected_in_level(&mut self, item_type: i32, level: i32) -> i32;
    /// `func_800CFC8C`: the collectibles of a type a level holds.
    fn level_capacity(&mut self, item_type: i32, level: i32) -> i32;
    /// `func_800D035C`: the collectibles of a type found in all.
    fn collected_total(&mut self, item_type: i32) -> i32;
    /// `func_800DADEC`: the seconds played in a level.
    fn level_seconds(&mut self, level: i32) -> i32;
    /// `func_800DAD10`: the seconds played in all.
    fn total_seconds(&mut self) -> i32;
    /// `func_8008FBE0`: shows or hides the health display.
    fn show_health_display(&mut self, shown: i32);
    /// `func_800CF7F4`: shows or hides the air meter.
    fn show_air_meter(&mut self, shown: i32);
    /// `func_800D2498`: shows a counter.
    fn show_counter(&mut self, item: i32, value: i32, extra: i32);
    /// `func_800D284C`: hides a counter.
    fn hide_counter(&mut self, item: i32);
    /// `func_800FA708`: shows a value in a slot.
    fn show_in_slot(&mut self, value: i32, slot: i32, style: i32, variant: i32);
    /// `func_800FA9B4`: a slot's extra.
    fn set_slot_extra(&mut self, slot: i32, extra: i32);
    /// `func_800FAAB4`: gives a slot its style.
    fn restyle_slot(&mut self, slot: i32, style: i32);
    /// `func_800FA818`: slides a slot out.
    fn slide_out_slot(&mut self, slot: i32, style: i32);
    /// `func_800FA934`: a slot's state (0: gone).
    fn slot_state(&mut self, slot: i32, style: i32) -> i32;
    /// `func_800FA8E8`: whether a slot settled (1).
    fn slot_settled(&mut self, slot: i32, style: i32) -> i32;
    /// `func_800E8B74`: makes a frame animator for a sprite asset (0: none).
    fn create_animator(&mut self, asset: i32) -> u8;
    /// `func_800E8D28`: an animator's duration.
    fn set_animator_duration(&mut self, animator: u8, duration: f32);
    /// `func_800E8D5C`: an animator's keys.
    fn set_animator_keys(&mut self, animator: u8, keys: &[AnimationKey], count: i32);
    /// `func_800E8C58`: an animator's frame.
    fn animator_frame(&mut self, animator: u8) -> i32;
    /// `func_800E8C08`: frees an animator.
    fn destroy_animator(&mut self, animator: u8);
    /// `func_800D674C`: the image of a sprite asset.
    fn sprite_image(&mut self, asset: i32) -> PauseImage;
    /// `func_800E2568`: the sprite size of the next draw.
    fn set_sprite_size(&mut self, width: i32, height: i32);
    /// `func_800E30E0`: draws a sprite at a position.
    fn draw_sprite(
        &mut self,
        gfx: &mut DisplayList,
        image: &PauseImage,
        frame: i32,
        x: i32,
        y: i32,
    );
    /// `_fxkern_entrypoint_2`: starts a kerned text.
    fn begin_kerned_text(&mut self);
    /// `func_800B8CE0`: the gradient asset of the text.
    fn set_gradient_asset(&mut self, asset: i32);
    /// `_fxkern_entrypoint_1`: draws a kerned text at a height.
    fn draw_kerned_text(&mut self, gfx: &mut DisplayList, y: i32, text: Option<TextRef>);
    /// `func_800DF410`: the environment alpha of the next draw.
    fn set_env_alpha(&mut self, alpha: i32);
    /// `func_800DF944`: draws an image on the screen.
    fn draw_screen_image(
        &mut self,
        gfx: &mut DisplayList,
        position: [f32; 2],
        angle: f32,
        scale: f32,
        image: &PauseImage,
    );
}

/// What the functions of this module need.
pub trait PauseMenuWorld: OptionMenuBounds + ZoomboxDrawWorld + PauseMenuServices {}

impl<W> PauseMenuWorld for W where W: OptionMenuBounds + ZoomboxDrawWorld + PauseMenuServices {}

/// The place of the pause menu's option menu.
const AT: OptionMenuAt = OptionMenuAt::PauseMenu;

// ---------------------------------------------------------------- F1, F2

/// F1, `gcnewpause_entrypoint_0`: makes the pause menu for a controller: the record, the opening page's
/// effects and the sum of the slide steps.
#[doc(alias = "gcnewpause_entrypoint_0")]
pub fn new_pause_menu<W: PauseMenuWorld>(world: &mut W, controller: u8) -> Box<PauseMenu> {
    let mut menu = Box::new(PauseMenu {
        controller,
        ..PauseMenu::default()
    });
    menu.variant = begin_opening(world);
    menu.page = PausePage::Opening;
    menu.slide_distance = world.pause_tables().slide_distance();
    menu
}

/// F2, `gcnewpause_entrypoint_1`: closes the pause menu (the page it leaves from and the music); the caller
/// drops the record.
#[doc(alias = "gcnewpause_entrypoint_1")]
pub fn free_pause_menu<W: PauseMenuWorld>(world: &mut W) {
    enter_page(world, PausePage::Leaving);
}

// ---------------------------------------------------------------- F3, F4

/// F3, `gcnewpause_entrypoint_2`: a frame of the pause menu; `true` when the menu is done and the game
/// resumes. The option menu's update runs this unit's handler ([`on_option_event`]); the record is looked up
/// again afterwards.
#[doc(alias = "gcnewpause_entrypoint_2")]
pub fn run_pause_menu<W: PauseMenuWorld>(world: &mut W) -> bool {
    world.update_counters();
    world.update_dialog_frame();
    world.advance_animators();
    match world.pause_menu().page {
        PausePage::Opening => enter_page(world, PausePage::Main),
        PausePage::Main => update_main(world),
        PausePage::Totals => update_totals(world),
        PausePage::Leaving => {}
        PausePage::GameOver => update_game_over(world),
        PausePage::Closed => {
            let pad = world.pause_menu().controller;
            if world.start_hold_frames(pad) == 1 {
                world.pause_menu().exit = PauseExit::Resume;
            }
        }
    }
    world.pause_menu().exit == PauseExit::Resume
}

/// The frame of the main page: Start closes the option menu, a confirmation's text changes when its
/// timer runs out, the counters slide and the option menu runs.
fn update_main<W: PauseMenuWorld>(world: &mut W) {
    let pad = world.pause_menu().controller;
    if world.start_hold_frames(pad) == 1 && world.option_menu(AT).close(true) {
        world.pause_menu().header_motion = 0;
    }
    if world.pause_menu().confirm_text != 0 {
        let mut timer = world.pause_menu().timer;
        let done = world.step_timer(&mut timer);
        world.pause_menu().timer = timer;
        if done {
            next_confirm_text(world);
        }
    }
    let motion = world.pause_menu().header_motion;
    show_top_counters(world, i32::from(motion));
    update_option_menu(world, AT);
}

/// The frame of a totals page: the input, the slides, the counters and the leaving.
fn update_totals<W: PauseMenuWorld>(world: &mut W) {
    let pad = world.pause_menu().controller;
    let stick = world.pad_stick(pad)[0];
    let mut timer = world.pause_menu().timer;
    world.step_timer(&mut timer);
    world.pause_menu().timer = timer;
    if world.pause_menu().sound_delay != 0 {
        let menu = world.pause_menu();
        menu.sound_delay -= 1;
        if menu.sound_delay == 0 {
            world.play_sound_set(sounds::TURN, SOUND_VOLUME);
        }
    }
    let menu = world.pause_menu();
    let (idle, motion) = (menu.page_turn == 0, menu.header_motion);
    if idle && motion == 1 {
        if world.start_hold_frames(pad) == 1 {
            header::leave_totals(world, true);
        } else if world.b_hold_frames(pad) == 1 {
            header::leave_totals(world, false);
        } else {
            let menu = world.pause_menu();
            let (can_left, can_right, timer) = (menu.can_left, menu.can_right, menu.timer);
            if can_left && stick < -STICK_THRESHOLD && timer == 0.0 {
                header::turn_page(world, -1);
            } else if can_right && STICK_THRESHOLD < stick && timer == 0.0 {
                header::turn_page(world, 1);
            }
        }
    }
    let menu = world.pause_menu();
    let closing = menu.page_turn == 0 && menu.header_motion == -1;
    let (page, motion) = (menu.totals_page, menu.header_motion);
    let header_motion = if closing { 1 } else { i32::from(motion) };
    let tables = world.pause_tables();
    let menu = world.pause_menu();
    let header_drawn = menu.slide_header(&tables, header_motion);
    menu.slide_arrows(&tables);
    let mut moved = totals::show_page_counts(world, page, i32::from(motion));
    let menu = world.pause_menu();
    if menu.page_turn == 0 && menu.header_motion == -1 && !moved {
        menu.can_right = false;
        menu.header_motion = 0;
        menu.can_left = false;
        moved = true;
        world.play_sound_set(sounds::GONE, SOUND_VOLUME);
    }
    if moved || header_drawn {
        return;
    }
    let menu = world.pause_menu();
    if menu.page_turn != 0 {
        let (page, direction) = (menu.totals_page, menu.page_turn);
        let target = totals::next_page(world, page, i32::from(direction));
        totals::set_totals_page(world, target);
        let menu = world.pause_menu();
        menu.page_turn = 0;
        menu.header_motion = 1;
        menu.timer = TOTALS_DELAY;
        world.play_sound_set(sounds::TURN, SOUND_VOLUME);
    } else if menu.leave_with_start {
        menu.exit = PauseExit::Resume;
    } else {
        enter_page(world, PausePage::Main);
    }
}

/// The frame of the game-over page: the picture fades, and after the timer the game is left.
fn update_game_over<W: PauseMenuWorld>(world: &mut W) {
    let delta = world.frame_seconds();
    world.pause_menu().fade_game_over(delta);
    let mut timer = world.pause_menu().timer;
    let done = world.step_timer(&mut timer);
    world.pause_menu().timer = timer;
    if done {
        world.pause_menu().game_over_fading_in = false;
        world.fade_track(0x12, 0, 0xC8);
        world.stop_track_at_zero(0x12);
        world.set_warp_transition(1, 0);
        world.pause_menu().exit = PauseExit::GameOverDone;
        world.game_over_done();
    }
}

/// F4, `gcnewpause_entrypoint_3`: draws the page, the arrows and the header.
#[doc(alias = "gcnewpause_entrypoint_3")]
pub fn draw_pause_menu<W: PauseMenuWorld>(world: &mut W, gfx: &mut DisplayList) {
    match world.pause_menu().page {
        PausePage::Main => super::option_menu::draw_option_menu(world, AT, gfx),
        PausePage::GameOver => draw_game_over(world, gfx),
        _ => {}
    }
    header::draw_arrows(world, gfx);
    header::draw_header(world, gfx);
}

// ---------------------------------------------------------------- F5

/// F5, `gcnewpause_entrypoint_4`: the option menu's handler of the pause menu: fills the texts when it
/// opens, chooses an option, asks "are you sure" and closes.
#[doc(alias = "gcnewpause_entrypoint_4")]
pub fn on_option_event<W: PauseMenuWorld>(world: &mut W, index: i32, event: OptionEvent) {
    match event {
        OptionEvent::Opened => fill_option_texts(world),
        OptionEvent::Chosen => choose(world, index),
        OptionEvent::Confirmed => confirm_option(world, index),
        OptionEvent::Back => back_from_option(world, index),
        OptionEvent::Cancelled => world.pause_menu().exit = PauseExit::Resume,
        _ => {}
    }
}

/// The option row of the current variant.
fn option_row<W: PauseMenuWorld>(world: &mut W, index: i32) -> PauseOptionRow {
    let variant = world.pause_menu().variant;
    let tables = world.pause_tables();
    usize::try_from(index)
        .ok()
        .and_then(|index| tables.variant(variant).rows.get(index))
        .copied()
        .expect(OPTION_OUTSIDE_ROWS)
}

/// The event 4: an option was confirmed: close, or ask "are you sure" first.
fn confirm_option<W: PauseMenuWorld>(world: &mut W, index: i32) {
    let row = option_row(world, index);
    if !row.confirm || world.pause_menu().confirm_text != 0 {
        if world.option_menu(AT).close(false) {
            let menu = world.pause_menu();
            if menu.confirm_text == menu.confirm_jingle {
                world.play_sound_list(6);
            }
            let menu = world.pause_menu();
            menu.header_motion = 0;
            menu.confirm_text = 0;
        }
    } else if world.option_menu(AT).hide_others(false) {
        if PauseAction::from_byte(row.action) == Some(PauseAction::GameOver) {
            world.start_track_when_free(0xE);
            world.begin_save_write();
        }
        let menu = world.pause_menu();
        menu.chosen = index as u8;
        menu.confirm_text = 7;
        next_confirm_text(world);
    }
}

/// The event 5: back out of an option: close the menu, or end the confirmation.
fn back_from_option<W: PauseMenuWorld>(world: &mut W, index: i32) {
    if world.pause_menu().confirm_text == 0 {
        if world.option_menu(AT).close(true) {
            world.pause_menu().header_motion = 0;
        }
    } else if world.option_menu(AT).show_others() {
        let menu = world.pause_menu();
        if menu.confirm_text == menu.confirm_jingle {
            world.play_sound_list(7);
        }
        world.pause_menu().confirm_text = 0;
        let row = option_row(world, index);
        world
            .option_menu(AT)
            .set_option_text(index as usize, i16::from(row.text));
    }
}

// ---------------------------------------------------------------- F6

/// The effects of the opening page (the music, the variant): the part of `func_80800534` that targets
/// page 1. Needs no record; [`new_pause_menu`] stores the variant in the record it is making.
pub fn begin_opening<W: PauseMenuWorld>(world: &mut W) -> PauseVariant {
    world.fade_non_theme_tracks(0, 0x7D0, 2);
    world.add_duck(1);
    world.play_dedicated_track(0x24);
    duck_music(world, 1.1);
    world.dialog_next_page();
    world.stop_rumble();
    if world.in_replay_mode() {
        PauseVariant::Replay
    } else if world.in_multiplayer() {
        if world.camera_pane_count() == 1 {
            PauseVariant::MultiplayerShared
        } else {
            PauseVariant::MultiplayerSplit
        }
    } else {
        let mut variant = 0;
        if any_key_item_held(world) {
            variant += 1;
        }
        if any_jinjo_found(world) {
            variant += 2;
        }
        PauseVariant::from_number(variant).unwrap_or_default()
    }
}

/// F6, `func_80800534`: goes to another page: what the page it leaves holds is released, what the page it
/// enters needs is made.
#[doc(alias = "func_80800534")]
pub fn enter_page<W: PauseMenuWorld>(world: &mut W, target: PausePage) {
    let from = world.pause_menu().page;
    if target != from {
        match from {
            PausePage::Main => {
                show_top_counters(world, 0);
                super::option_menu::free_option_menu(world, AT);
            }
            PausePage::Totals => {
                world.release_strings(HEADER_STRINGS);
                world.pause_menu().strings = None;
                header::free_arrows(world);
            }
            _ => {}
        }
        match target {
            PausePage::Opening => {
                let variant = begin_opening(world);
                world.pause_menu().variant = variant;
            }
            PausePage::Main => {
                open_options(world);
                let variant = world.pause_menu().variant;
                let motion = world.pause_tables().variant(variant).header_motion;
                world.pause_menu().header_motion = motion;
            }
            PausePage::Totals => {
                let menu = world.pause_menu();
                menu.header_motion = 1;
                menu.page_turn = 0;
                menu.timer = TOTALS_DELAY;
                header::open_totals_header(world);
                header::create_arrows(world);
                world.play_sound_set(sounds::OPEN_PAGE, SOUND_VOLUME);
                world.pause_menu().sound_delay = OPEN_SOUND_DELAY;
            }
            PausePage::Leaving => leave_menu(world),
            PausePage::GameOver => {
                world.pause_menu().timer = GAME_OVER_SECONDS;
                world.fade_track(0x24, 0, 0x7D0);
                world.stop_track_at_zero(0x24);
                world.start_track_at(0x12);
                world.pause_menu().start_game_over_fade();
            }
            PausePage::Closed => {}
        }
        world.pause_menu().page = target;
    }
}

/// The music of the closing page, by the way the menu ends.
fn leave_menu<W: PauseMenuWorld>(world: &mut W) {
    world.remove_duck(1);
    match world.pause_menu().exit {
        PauseExit::Resume => {
            world.dialog_previous_page();
            duck_music(world, 0.9);
            world.fade_non_theme_tracks(-1, 0x7D0, 2);
            world.stop_dedicated_track();
        }
        PauseExit::GameOverDone | PauseExit::Quit | PauseExit::Restart => {
            world.fade_non_theme_tracks(-1, 0x7D0, 2);
            world.stop_dedicated_track();
            world.stop_theme();
        }
        PauseExit::None => {}
    }
}

// ---------------------------------------------------------------- F7, F8

/// F7, `func_80800A08`: sets the option menu up for the variant: the handler, the texts' strings, the
/// number of options, their portraits, the layout of the boxes and the confirmation's texts.
#[doc(alias = "func_80800A08")]
pub fn open_options<W: PauseMenuWorld>(world: &mut W) {
    // The original clears the menu to zero bytes: the statuses then read 0, not "none yet" (-1).
    let mut cleared = OptionMenu {
        title_status: Some(ZoomboxStatus(0)),
        ..OptionMenu::default()
    };
    for visible in &mut cleared.boxes {
        visible.status = Some(ZoomboxStatus(0));
    }
    world.pause_menu().options = cleared;
    let menu = world.pause_menu();
    let (variant, controller) = (menu.variant, menu.controller);
    let tables = world.pause_tables();
    let row = tables.variant(variant);
    reset_option_menu(world, AT, OptionHandler::PauseMenu, None, row.strings, None);
    let size = row.rows.len() as i16;
    let menu = world.option_menu(AT);
    menu.set_mode(OptionMode::Confirm);
    menu.set_visible_count(size);
    menu.set_option_count(size);
    menu.set_controller(controller as i8);
    for (index, option) in row.rows.iter().enumerate() {
        menu.set_option_portrait(index, Portrait(option.portrait));
    }
    menu.set_no_title();
    if variant == PauseVariant::MultiplayerSplit {
        let players = world.player_count();
        let layout = usize::try_from(i32::from(controller) * 3 + players - 2)
            .ok()
            .and_then(|index| tables.split_layout_index.get(index))
            .and_then(|&layout| tables.split_layouts.get(usize::from(layout)))
            .copied()
            .expect(SPLIT_OUTSIDE_TABLE);
        let menu = world.option_menu(AT);
        if layout.right != 0 {
            menu.set_right_side(true);
        }
        menu.set_box_layout(i32::from(layout.x), i32::from(layout.y), 0x14, 0.6, 0.6);
        let menu = world.pause_menu();
        menu.confirm_first = 5;
        menu.confirm_jingle = 5;
        menu.confirm_end = 8;
    } else {
        menu.set_box_layout(0x3C, 0x25, 0x1A, 0.65, 0.99);
        let menu = world.pause_menu();
        menu.confirm_first = 5;
        menu.confirm_jingle = 6;
        menu.confirm_end = 7;
    }
    let menu = world.option_menu(AT);
    menu.set_open_delay(0.1);
    menu.start();
}

#[doc(alias = "func_80800C54")]
/// `func_80800C54`: gives every option its text and selects the one chosen last.
pub fn fill_option_texts<W: PauseMenuWorld>(world: &mut W) {
    let variant = world.pause_menu().variant;
    let tables = world.pause_tables();
    for (index, row) in tables.variant(variant).rows.iter().enumerate() {
        world
            .option_menu(AT)
            .set_option_text(index, i16::from(row.text));
    }
    let chosen = world.pause_menu().chosen;
    select_option(world, AT, i32::from(chosen));
}

#[doc(alias = "func_80800CE4")]
/// `func_80800CE4`: an option was chosen: its action.
pub fn choose<W: PauseMenuWorld>(world: &mut W, selected: i32) {
    let row = option_row(world, selected);
    match PauseAction::from_byte(row.action) {
        Some(PauseAction::Resume) => world.pause_menu().exit = PauseExit::Resume,
        Some(PauseAction::ShowTotals) => {
            let page = if row.page < 0xE {
                i32::from(row.page)
            } else {
                totals::current_level_page(world)
            };
            totals::set_totals_page(world, page);
            enter_page(world, PausePage::Totals);
        }
        Some(PauseAction::GameOver) => enter_page(world, PausePage::GameOver),
        Some(PauseAction::Quit) => {
            world.pause_menu().exit = PauseExit::Quit;
            world.quit_to_menu();
        }
        Some(PauseAction::Restart) => {
            world.pause_menu().exit = PauseExit::Restart;
            world.restart_game();
        }
        None => {}
    }
    world.pause_menu().chosen = selected as u8;
}

/// F8, `func_80800DE0`: ducks the sound effects: the pitch and the sound script.
#[doc(alias = "func_80800DE0")]
pub fn duck_music<W: PauseMenuWorld>(world: &mut W, volume: f32) {
    world.set_default_pitch(volume);
    let tables = world.pause_tables();
    world.play_sound_script(&tables.sound_script);
}

// ---------------------------------------------------------------- F18, F19

impl PauseMenu {
    /// F18, `func_80801CCC`: starts the game-over picture's fade in.
    #[doc(alias = "func_80801CCC")]
    pub fn start_game_over_fade(&mut self) {
        self.game_over_alpha = 0;
        self.game_over_fading_in = true;
    }

    /// F18, `func_80801CDC`: a frame of the fade: 200 per second towards 255 (in) or 0 (out).
    #[doc(alias = "func_80801CDC")]
    pub fn fade_game_over(&mut self, delta: f32) {
        if self.game_over_fading_in {
            if self.game_over_alpha < 0xFF {
                self.game_over_alpha =
                    truncate_to_i16(f32::from(self.game_over_alpha) + delta * 200.0);
            }
            if self.game_over_alpha >= 0x100 {
                self.game_over_alpha = 0xFF;
            }
        } else {
            if self.game_over_alpha > 0 {
                self.game_over_alpha =
                    truncate_to_i16(f32::from(self.game_over_alpha) - delta * 200.0);
            }
            if self.game_over_alpha < 0 {
                self.game_over_alpha = 0;
            }
        }
    }
}

/// A float stored into an `i16`: converted to a 32-bit integer first ([`truncate_to_i32`], which stops where
/// the console does), then narrowed to the low 16 bits.
fn truncate_to_i16(value: f32) -> i16 {
    truncate_to_i32(value) as i16
}

/// F18, `func_80801DA0`: draws the game-over picture at the fade's alpha.
#[doc(alias = "func_80801DA0")]
pub fn draw_game_over<W: PauseMenuWorld>(world: &mut W, gfx: &mut DisplayList) {
    let alpha = world.pause_menu().game_over_alpha;
    world.set_env_alpha(i32::from(alpha));
    let image = world.sprite_image(GAME_OVER_PICTURE);
    world.draw_screen_image(gfx, [152.0, 171.0], 0.0, 0.25, &image);
}

/// F19, `func_80801E08`: the next text of the confirmation (it wraps to the first), shown in the chosen
/// option, and the seconds before the next.
#[doc(alias = "func_80801E08")]
pub fn next_confirm_text<W: PauseMenuWorld>(world: &mut W) {
    let menu = world.pause_menu();
    menu.confirm_text = menu.confirm_text.wrapping_add(1);
    if menu.confirm_text >= menu.confirm_end {
        menu.confirm_text = menu.confirm_first;
    }
    let (chosen, text) = (menu.chosen, menu.confirm_text);
    menu.timer = CONFIRM_SECONDS;
    world
        .option_menu(AT)
        .set_option_text(usize::from(chosen), i16::from(text));
}
