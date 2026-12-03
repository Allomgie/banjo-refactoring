//! `subsystems::ui::option_menu` (TU `gc/newoption.c`): a list of up to 30 options shown in up to five
//! zoomboxes under a title zoombox. The menu opens its boxes one after the other, moves the selection with the
//! stick (the boxes scroll and wrap around), reports A, B and the stick to a handler and closes again. Warp
//! pads, Chuffy, the jukebox, the silos, the quiz, the cheat menus, the game select and the pause menu use it.
//!
//! # Shape
//!
//! [`OptionMenu`] is a plain record (the original's 0x260 bytes); who holds it is the world's business
//! ([`OptionMenuAt`], resolved by [`OptionMenuServices::option_menu`]). The handler's message lets the owner
//! read and change the menu in the middle of an update, so every function that calls the handler or a
//! zoombox function with the world is a free function that addresses the menu through its [`OptionMenuAt`]
//! and looks it up again after each such call. Setters and readers that touch only the record are methods.
//! The box steps are in [`boxes`]; a box is taken out of the record around the call that needs the world and
//! put back.
//!
//! The handler (+0x244) and the inner handler (+0x248) are a closed set ([`OptionHandler`]); the zoombox
//! functions are the L3 module's, called directly. The rest of what a menu needs of the game (the block it
//! lives in, the pads, the random numbers, the language, the strings, the owner's message, the handlers of
//! two other modules) is the narrow trait [`OptionMenuServices`].
//!
//! # Equivalence decisions
//!
//! * `gcnewoption_entrypoint_2` (the size of the record) is dropped with the heap (D-20); the alias sits on
//!   [`OptionMenu`].
//! * The status caches of the original (+0x24, +0x94) hold 0xFF (-1) for "none seen" and are compared by
//!   equality or as signed bytes only: [`Option<ZoomboxStatus>`] with `None` for none.
//! * `gcnewoption_entrypoint_15` and `_16` (the toggle and the forwarding handler) call the inner handler
//!   with registers the original leaves in place: it gets the menu's context, the menu, the index and the
//!   event of their own caller (category D, read from the assembly).
//! * The title cycle wraps to `first - 1` after the last text (as written in the original).
//! * A portrait above 255 makes a box refresh every frame (the shown portrait is a byte compared with the
//!   option's `i16`), as in the original.
//!
//! # Glitch candidates
//!
//! A handler that destroys its menu during an update (the original goes on writing into the freed block)
//! panics at the next lookup of [`OptionMenuServices::option_menu`]; a box that is missing where the
//! original dereferences it panics "option menu: no box in the slot"; more than five boxes or 30 options
//! panic where the original writes into the next fields; a string table without a marked answer panics
//! "option menu: no marked answer"; a menu without a handler where the original calls it panics
//! "option menu: no handler".

pub mod boxes;
#[cfg(test)]
mod tests;

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::subsystems::dialog::zoombox::draw::{ZoomboxDrawWorld, draw_zoombox};
use crate::subsystems::dialog::zoombox::frame::{
    ZoomboxListenerWorld, ZoomboxWorld, update_zoombox,
};
use crate::subsystems::dialog::zoombox::record::{TextRef, Zoombox};
use crate::subsystems::dialog::zoombox::voice::set_zoombox_portrait;
use crate::subsystems::dialog::zoombox_data::{has_portrait, portrait_asset};
use crate::subsystems::dialog::{Portrait, ZoomboxStatus};
use bt_assets::cache::AssetData;
use bt_core::math::float::truncate_to_i32;
use bt_render::gfx::display_list::DisplayList;

/// The boxes of a menu; more panics (the original writes into the next fields).
pub const VISIBLE_CAPACITY: usize = 5;
/// The options of a menu; more panics (the original writes into the next fields).
pub const OPTION_CAPACITY: usize = 30;

/// An option menu's event, packed with the option's index into the message's argument
/// (L4 `option_menu.md`; the owner names and numbers the events).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum OptionEvent {
    /// The menu opened.
    #[default]
    Opened = 0,
    /// An option was toggled.
    Toggled = 1,
    /// The menu was cancelled.
    Cancelled = 2,
    /// An option was chosen.
    Chosen = 3,
    /// The choice was confirmed.
    Confirmed = 4,
    /// The menu went back.
    Back = 5,
    /// The stick went left.
    Left = 6,
    /// The stick went right.
    Right = 7,
    /// The menu is ready.
    Ready = 8,
    /// The title is shown.
    TitleShown = 9,
    /// The menu settled.
    Settled = 10,
}

impl OptionEvent {
    /// The event of the original's number, `None` beyond the literals of the TU.
    #[must_use]
    pub fn from_number(number: i32) -> Option<Self> {
        Some(match number {
            0 => Self::Opened,
            1 => Self::Toggled,
            2 => Self::Cancelled,
            3 => Self::Chosen,
            4 => Self::Confirmed,
            5 => Self::Back,
            6 => Self::Left,
            7 => Self::Right,
            8 => Self::Ready,
            9 => Self::TitleShown,
            10 => Self::Settled,
            _ => return None,
        })
    }
}

/// The function an option menu calls back (the owner fixes the parameters; R-hook): the actor that
/// shows the menu and two words.
pub type OptionMenuHook<W> = fn(&mut W, crate::actors::framework::array::ActorIndex, i32, i32);

/// Where a menu lives; resolved by [`OptionMenuServices::option_menu`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionMenuAt {
    /// A block of an actor's data (the owner and the block's number).
    Block {
        /// The actor that shows the menu.
        owner: ActorIndex,
        /// The number of its data block.
        block: i16,
    },
    /// The pause menu's own menu.
    PauseMenu,
}

/// The handler (+0x244) and the inner handler (+0x248): every caller of `gcnewoption_entrypoint_4` and `_5`
/// passes one of these (R-4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionHandler {
    /// `gcnewoption_entrypoint_35`: the message to the owner ([`message_option_owner`]).
    MessageOwner,
    /// `gcnewoption_entrypoint_15` ([`toggle_then_forward`]).
    ToggleThenForward,
    /// `gcnewoption_entrypoint_16` ([`forward_others`]).
    ForwardOthers,
    /// `gcnewpause_entrypoint_4`: the pause menu's own handler (unit U2).
    PauseMenu,
    /// `chmole_training_entrypoint_0`: Mole's training (a minigame's).
    MoleTraining,
}

/// The state number (+0x00; only this TU writes it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum OptionMenuState {
    /// 0: nothing yet.
    #[default]
    Idle = 0,
    /// 1: started, the boxes are made next.
    Start = 1,
    /// 2: the boxes are made.
    Created = 2,
    /// 3: the boxes open one after the other.
    Opening = 3,
    /// 4: the boxes are shown and the menu takes no input (the display mode).
    Showing = 4,
    /// 5: the menu takes input.
    Choosing = 5,
    /// 6: all boxes close.
    Closing = 6,
    /// 7: the other boxes close, the chosen one stays.
    ClosingOthers = 7,
    /// 8: the chosen box closes.
    ClosingChosen = 8,
    /// 9: the other boxes hide.
    HidingOthers = 9,
    /// 10: the other boxes show again.
    ShowingOthers = 10,
    /// 11: the boxes are closed and are freed next.
    Closed = 11,
    /// 12: the boxes are freed, the handler is told next.
    Finished = 12,
    /// 13: nothing more happens.
    Done = 13,
}

impl OptionMenuState {
    /// The state of the original's number.
    #[must_use]
    pub fn from_number(number: i32) -> Option<Self> {
        Some(match number {
            0 => Self::Idle,
            1 => Self::Start,
            2 => Self::Created,
            3 => Self::Opening,
            4 => Self::Showing,
            5 => Self::Choosing,
            6 => Self::Closing,
            7 => Self::ClosingOthers,
            8 => Self::ClosingChosen,
            9 => Self::HidingOthers,
            10 => Self::ShowingOthers,
            11 => Self::Closed,
            12 => Self::Finished,
            13 => Self::Done,
            _ => return None,
        })
    }
}

/// The mode: the three low bits of +0x1C (the callers of `gcnewoption_entrypoint_10` pass 0 to 3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum OptionMode {
    /// 0: A chooses (an option of value -1 reports `Chosen` without closing).
    #[default]
    Pick = 0,
    /// 1: A toggles the option.
    Toggle = 1,
    /// 2: A reports `Confirmed`, B `Back`; left and right report as events.
    Confirm = 2,
    /// 3: no input, the boxes stay lit.
    Display = 3,
}

impl OptionMode {
    /// The mode of the original's number.
    #[must_use]
    pub fn from_number(number: u8) -> Option<Self> {
        Some(match number {
            0 => Self::Pick,
            1 => Self::Toggle,
            2 => Self::Confirm,
            3 => Self::Display,
            _ => return None,
        })
    }
}

/// The bits of +0x1C above the mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuFlags(pub u8);

impl MenuFlags {
    /// A box is still moving this frame (cleared at the start of each update).
    pub const MOVING: u8 = 0x80;
    /// The stick has been moved sideways and not yet back (the confirm mode).
    pub const STICK_HELD: u8 = 0x40;
    /// The menu closes because B was pressed.
    pub const CANCELLED: u8 = 0x20;
    /// The menu has no title box.
    pub const NO_TITLE: u8 = 0x10;
    /// The boxes but the chosen one are hidden.
    pub const OTHERS_HIDDEN: u8 = 0x08;

    /// Whether all of `bits` are set.
    #[must_use]
    pub fn contains(self, bits: u8) -> bool {
        self.0 & bits == bits
    }

    /// Sets or clears `bits`.
    pub fn set(&mut self, bits: u8, on: bool) {
        if on {
            self.0 |= bits;
        } else {
            self.0 &= !bits;
        }
    }
}

/// The bits of +0x1D.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuLook(pub u8);

impl MenuLook {
    /// The boxes are drawn translucent (stored inverted: set means "not shown").
    pub const TRANSLUCENT: u8 = 0x80;
    /// The menu is frozen (stored inverted: set means "frozen").
    pub const FROZEN: u8 = 0x40;
    /// The boxes open with the slow wave.
    pub const WAVY: u8 = 0x20;
    /// The title is shown after the boxes.
    pub const TITLE_LATER: u8 = 0x10;
    /// Only the selected box is lit.
    pub const SELECTION_LIT: u8 = 0x08;
    /// The title's text is set.
    pub const TITLE_SET: u8 = 0x04;
    /// The boxes are on the right side of the screen.
    pub const RIGHT_SIDE: u8 = 0x02;

    /// Whether all of `bits` are set.
    #[must_use]
    pub fn contains(self, bits: u8) -> bool {
        self.0 & bits == bits
    }

    /// Sets or clears `bits`.
    pub fn set(&mut self, bits: u8, on: bool) {
        if on {
            self.0 |= bits;
        } else {
            self.0 &= !bits;
        }
    }
}

/// One visible box (the parallel arrays at +0x3C to +0xB0 of the original).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OptionBox {
    /// +0x3C: the zoombox, `None` before the menu makes its boxes and after it frees them.
    pub zoombox: Option<Box<Zoombox>>,
    /// +0x50: the text the box shows (-1: none shown).
    pub shown_text: i16,
    /// +0x5A: the colour the box shows.
    pub shown_colour: [i16; 3],
    /// +0x78: the low byte of the portrait the box shows (compared as stored).
    pub shown_portrait: u8,
    /// +0x80: the box's y relative to the menu.
    pub y: f32,
    /// +0x94: the status last seen (-1: none; compared by equality or as a signed byte).
    pub status: Option<ZoomboxStatus>,
    /// +0x9C: the seconds before the next box slides in.
    pub delay: f32,
}

/// One option (+0xB0 to +0x236, one array per field).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OptionEntry {
    /// +0xB0: 0 off, 1 on, -1 not selectable; callers store any `i16` through `set_value`.
    pub value: i16,
    /// +0xEC: the string's number in the menu's table.
    pub text: i16,
    /// +0x128: the colour of the text.
    pub colour: [i16; 3],
    /// +0x1DC: the portrait (L3's).
    pub portrait: Portrait,
    /// +0x218: the highlight, passed to the box as stored.
    pub lit: u8,
}

/// The acquired string table of a menu (+0x23C): the asset, equal by block.
#[derive(Clone, Debug, Default)]
pub struct MenuStrings(pub AssetData);

impl PartialEq for MenuStrings {
    fn eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
}

/// An option menu (`gc/newoption.c`, 0x260 bytes). Owner: group L4. Held by the data block of an actor, by
/// the pause menu and by some kinds' own state. `gcnewoption_entrypoint_2` (the size) is dropped with the
/// heap (D-20).
#[doc(alias = "gcnewoption_entrypoint_2")]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OptionMenu {
    /// +0x00.
    pub state: OptionMenuState,
    /// +0x02: the boxes.
    pub visible_count: i16,
    /// +0x04: the options.
    pub option_count: i16,
    /// +0x06: the selected option.
    pub selected: i16,
    /// +0x08: the first visible option.
    pub first_visible: i16,
    /// +0x0A: the box of the first visible option.
    pub first_box: i16,
    /// +0x0C: the language the boxes were made in.
    pub language: i16,
    /// +0x10: the seconds before input is read again.
    pub input_delay: f32,
    /// +0x14: the distance of two boxes.
    pub spacing: f32,
    /// +0x18: the delay of the first box (and the title).
    pub open_delay: f32,
    /// +0x1C, the low three bits: the mode ([`OptionMode`]; the original compares the bits, so the others
    /// are a mode no input matches).
    pub mode: u8,
    /// +0x1C, the high bits.
    pub flags: MenuFlags,
    /// +0x1D.
    pub look: MenuLook,
    /// +0x20: the title box.
    pub title: Option<Box<Zoombox>>,
    /// +0x24: the status of the title last seen.
    pub title_status: Option<ZoomboxStatus>,
    /// +0x26: the title's text.
    pub title_text: i16,
    /// +0x28: the first text of the title's cycle (0 with `title_last`: no cycle).
    pub title_first: i16,
    /// +0x2A: the last text of the cycle.
    pub title_last: i16,
    /// +0x2C: the seconds a text of the cycle stays.
    pub title_period: f32,
    /// +0x30: the seconds left of the text.
    pub title_timer: f32,
    /// +0x34: the alpha of a box that wraps around.
    pub fade: i16,
    /// +0x38: the seconds before the title slides in.
    pub title_delay: f32,
    /// +0x3C to +0xB0: the visible boxes.
    pub boxes: [OptionBox; VISIBLE_CAPACITY],
    /// +0xB0 to +0x236: the options.
    pub options: [OptionEntry; OPTION_CAPACITY],
    /// +0x236: the title's portrait.
    pub title_portrait: Portrait,
    /// +0x238: whether the boxes make no sound.
    pub silent: bool,
    /// +0x23C: the acquired strings.
    pub strings: Option<MenuStrings>,
    /// +0x240: the asset number of the strings.
    pub strings_id: i16,
    /// +0x244: the handler.
    pub handler: Option<OptionHandler>,
    /// +0x248: the inner handler (the toggle and forward handlers call it).
    pub inner: Option<OptionHandler>,
    /// +0x24C: the owner's marker (none for the pause menu).
    pub context: Option<MarkerId>,
    /// +0x250: the pad that controls the menu (-1: none).
    pub controller: i8,
    /// +0x254: the boxes' x.
    pub box_x: i16,
    /// +0x256: the boxes' y.
    pub box_y: i16,
    /// +0x258: the boxes' scale.
    pub box_scale: f32,
    /// +0x25C: the boxes' open extent.
    pub box_open_extent: f32,
}

/// What a menu needs of the rest of the game: where it lives, the pads, random numbers, the language, the
/// strings, the owner's message and the handlers of other modules.
pub trait OptionMenuServices {
    /// The menu at `at` (`func_80100094` for a block of an actor).
    ///
    /// # Panics
    ///
    /// When there is none (a handler freed it).
    fn option_menu(&mut self, at: OptionMenuAt) -> &mut OptionMenu;
    /// `func_80100074(owner, block, 0x260)`: makes the block the menu lives in.
    fn allocate_option_block(&mut self, owner: ActorIndex, block: i16);
    /// `func_80100094`: the place of the menu in a block (the block must exist).
    fn locate_option_menu(&mut self, owner: ActorIndex, block: i16) -> OptionMenuAt;
    /// `func_80100074(owner, block, 0)`: frees the block.
    fn release_option_block(&mut self, owner: ActorIndex, block: i16);
    /// The marker of the actor (the first word of its record).
    fn owner_marker(&mut self, owner: ActorIndex) -> Option<MarkerId>;
    /// `func_80015E80`: the hold frames of A, B and the four C buttons of a pad.
    fn face_hold_frames(&mut self, pad: usize) -> [i32; 6];
    /// `func_80016068`: the stick of a pad (x, y).
    fn stick(&mut self, pad: usize) -> [f32; 2];
    /// `func_800DC128`: an integer from `low` towards `high`.
    fn random_in(&mut self, low: i32, high: i32) -> i32;
    /// `_gldialog_entrypoint_0`: the language.
    fn language(&mut self) -> i32;
    /// `_gldbstring_entrypoint_0`: loads and holds a string table.
    fn acquire_strings(&mut self, asset: i16) -> Option<AssetData>;
    /// `_gldbstring_entrypoint_1`: the text of a string number in a table, in the world's language.
    fn find_menu_string(&mut self, table: &AssetData, id: i16) -> Option<TextRef>;
    /// `_gldbstring_entrypoint_2`: lets a string table go.
    fn release_strings(&mut self, asset: i16);
    /// `func_80101074` and `func_8010114C`: the message 0x20 to the owner with the option's index and the
    /// event packed into its argument; the owner reads the menu through `reply`.
    fn send_option_event(
        &mut self,
        owner: Option<MarkerId>,
        reply: OptionMenuAt,
        index: i32,
        event: OptionEvent,
    );
    /// The heap takes the block of a box back (`heap_free`, the last step of `gczoombox_entrypoint_0`): the box
    /// is released by then. A world that keeps no record of freed blocks drops it.
    fn free_zoombox_block(&mut self, zoombox: Box<Zoombox>);
    /// `gcnewpause_entrypoint_4`: the pause menu's handler.
    fn pause_menu_option_event(
        &mut self,
        at: OptionMenuAt,
        context: Option<MarkerId>,
        index: i32,
        event: OptionEvent,
    );
    /// `chmole_training_entrypoint_0`: Mole's training handler.
    fn mole_training_option_event(
        &mut self,
        at: OptionMenuAt,
        context: Option<MarkerId>,
        index: i32,
        event: OptionEvent,
    );
}

/// What the functions of this module need: the zoombox, its listener's world and the menu's services.
pub trait OptionMenuBounds: ZoomboxWorld + ZoomboxListenerWorld + OptionMenuServices {}

impl<W> OptionMenuBounds for W where W: ZoomboxWorld + ZoomboxListenerWorld + OptionMenuServices {}

/// The message of a panic where the original dereferences a box that is not there.
pub(crate) const NO_BOX: &str = "option menu: no box in the slot";

/// The seconds a menu waits after a press (A or B).
const PRESS_DELAY: f32 = 0.6;
/// The seconds a menu waits after the stick moved the selection.
const MOVE_DELAY: f32 = 0.2;
/// How far the stick must be pushed.
const STICK_THRESHOLD: f32 = 0.8;

/// The array index of an option (a number outside the options panics where the original writes beside its
/// arrays).
pub(crate) fn option_index(item: i32) -> usize {
    match usize::try_from(item) {
        Ok(index) if index < OPTION_CAPACITY => index,
        _ => panic!("option menu: option index beside the options"),
    }
}

/// The pad of the controller (the callers check that it is not negative).
fn pad_of(controller: i8) -> usize {
    usize::try_from(controller).expect("option menu: no controller")
}

// ---------------------------------------------------------------- F1, F3

/// F1, `gcnewoption_entrypoint_0`: a frame of the menu: the state machine, one step of the boxes, the
/// handler's events. The handler may change or read the menu (its message reaches the owner): the menu is
/// looked up again after each call.
#[doc(alias = "gcnewoption_entrypoint_0")]
pub fn update_option_menu<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt) {
    let menu = world.option_menu(at);
    menu.flags.set(MenuFlags::MOVING, false);
    let previous_title_status = menu.title.is_some().then_some(menu.title_status);
    match menu.state {
        OptionMenuState::Idle | OptionMenuState::Done => {}
        OptionMenuState::Start => {
            boxes::create_boxes(world, at);
            call_handler(world, at, OptionEvent::Opened);
            world.option_menu(at).state = OptionMenuState::Created;
        }
        OptionMenuState::Created => menu.state = OptionMenuState::Opening,
        OptionMenuState::Opening => {
            if boxes::open_boxes(world, at) {
                if world.option_menu(at).mode_is(OptionMode::Display) {
                    world.option_menu(at).state = OptionMenuState::Showing;
                } else {
                    world.option_menu(at).state = OptionMenuState::Choosing;
                    call_handler(world, at, OptionEvent::Ready);
                    call_handler(world, at, OptionEvent::Settled);
                }
            }
            boxes::update_boxes(world, at);
        }
        OptionMenuState::Showing => {
            let count = i32::from(menu.visible_count);
            for slot in 0..count {
                let box_index = world.option_menu(at).box_of_slot(slot);
                boxes::refresh_box(world, at, slot);
                boxes::with_box(world, at, box_index, |world, zoombox| {
                    update_zoombox(world, zoombox);
                });
            }
            world.option_menu(at).slide_boxes();
            if world.option_menu(at).title.is_some() {
                boxes::with_title(world, at, |world, zoombox| update_zoombox(world, zoombox));
            }
            boxes::cycle_title(world, at);
        }
        OptionMenuState::Choosing => {
            if !choosing(world, at) {
                return;
            }
        }
        OptionMenuState::Closing => {
            boxes::update_boxes(world, at);
            if boxes::close_all(world, at) {
                world.option_menu(at).state = OptionMenuState::Closed;
            }
        }
        OptionMenuState::ClosingOthers => {
            boxes::update_boxes(world, at);
            if boxes::close_others(world, at) {
                let menu = world.option_menu(at);
                menu.forget_statuses();
                menu.state = OptionMenuState::ClosingChosen;
            }
        }
        OptionMenuState::ClosingChosen => {
            boxes::update_boxes(world, at);
            if boxes::close_chosen(world, at) {
                world.option_menu(at).state = OptionMenuState::Closed;
            }
        }
        OptionMenuState::Closed => {
            boxes::free_boxes(world, at);
            world.option_menu(at).state = OptionMenuState::Finished;
        }
        OptionMenuState::Finished => {
            menu.state = OptionMenuState::Done;
            if menu.handler.is_some() {
                let event = if menu.flags.contains(MenuFlags::CANCELLED) {
                    OptionEvent::Cancelled
                } else {
                    OptionEvent::Chosen
                };
                call_handler(world, at, event);
                return;
            }
        }
        OptionMenuState::HidingOthers => {
            boxes::update_boxes(world, at);
            if boxes::hide_others_step(world, at) {
                let menu = world.option_menu(at);
                menu.state = OptionMenuState::Choosing;
                if menu.handler.is_some() {
                    call_handler(world, at, OptionEvent::Settled);
                }
            }
        }
        OptionMenuState::ShowingOthers => {
            boxes::update_boxes(world, at);
            if boxes::show_others_step(world, at) {
                let menu = world.option_menu(at);
                menu.state = OptionMenuState::Choosing;
                menu.set_others_hidden(false);
                if menu.handler.is_some() {
                    call_handler(world, at, OptionEvent::Settled);
                }
            }
        }
    }
    // The title reports itself once, when its page is done while the menu opens, waits or shows again.
    let menu = world.option_menu(at);
    if menu.title.is_some()
        && matches!(
            menu.state,
            OptionMenuState::Opening | OptionMenuState::Choosing | OptionMenuState::ShowingOthers
        )
        && previous_title_status.expect("option menu: the title appeared during the update")
            != Some(ZoomboxStatus::PAGE_DONE)
        && menu.title_status == Some(ZoomboxStatus::PAGE_DONE)
    {
        call_handler(world, at, OptionEvent::TitleShown);
    }
}

/// The choosing state (case 5) of [`update_option_menu`]: the boxes, the title's cycle, the buttons and the
/// stick. `false` where the original returns from the update at once (the handler took a chosen
/// unselectable option); the end of the update (the title's event) is skipped then.
fn choosing<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt) -> bool {
    boxes::update_boxes(world, at);
    boxes::cycle_title(world, at);
    let menu = world.option_menu(at);
    if menu.input_delay <= 0.0 && menu.controller >= 0 {
        let pad = pad_of(menu.controller);
        let buttons = world.face_hold_frames(pad);
        let menu = world.option_menu(at);
        if buttons[1] == 1 {
            if menu.mode_is(OptionMode::Confirm) {
                if menu.handler.is_some() {
                    call_handler(world, at, OptionEvent::Back);
                }
            } else {
                menu.flags.set(MenuFlags::CANCELLED, true);
                menu.forget_statuses();
                menu.state = OptionMenuState::Closing;
            }
        } else if buttons[0] == 1 {
            match OptionMode::from_number(menu.mode) {
                Some(OptionMode::Pick) => {
                    if menu.options[option_index(i32::from(menu.selected))].value == -1 {
                        if menu.handler.is_some() {
                            call_handler(world, at, OptionEvent::Chosen);
                            return false;
                        }
                    } else {
                        menu.forget_statuses();
                        menu.state = OptionMenuState::Closing;
                    }
                }
                Some(OptionMode::Toggle) => {
                    if menu.handler.is_some() {
                        call_handler(world, at, OptionEvent::Toggled);
                    }
                }
                Some(OptionMode::Confirm) => {
                    if menu.handler.is_some() {
                        call_handler(world, at, OptionEvent::Confirmed);
                    }
                }
                Some(OptionMode::Display) | None => {}
            }
            world.option_menu(at).input_delay = PRESS_DELAY;
        }
        let menu = world.option_menu(at);
        if menu.state != OptionMenuState::Choosing {
            return true;
        }
        if !menu.flags.contains(MenuFlags::MOVING)
            && !menu.flags.contains(MenuFlags::OTHERS_HIDDEN)
            && menu.controller >= 0
        {
            let pad = pad_of(menu.controller);
            let stick = world.stick(pad);
            let menu = world.option_menu(at);
            if STICK_THRESHOLD < stick[1] {
                if menu.move_up() {
                    menu.input_delay = MOVE_DELAY;
                }
            } else if stick[1] < -STICK_THRESHOLD && menu.move_down() {
                menu.input_delay = MOVE_DELAY;
            }
        }
        let menu = world.option_menu(at);
        if menu.mode_is(OptionMode::Confirm) && menu.flags.contains(MenuFlags::OTHERS_HIDDEN) {
            let pad = pad_of(menu.controller);
            let stick = world.stick(pad);
            let menu = world.option_menu(at);
            if menu.flags.contains(MenuFlags::STICK_HELD) {
                if stick[0].abs() < STICK_THRESHOLD {
                    menu.flags.set(MenuFlags::STICK_HELD, false);
                }
            } else if STICK_THRESHOLD < stick[0] {
                if menu.handler.is_some() {
                    call_handler(world, at, OptionEvent::Right);
                }
                world.option_menu(at).flags.set(MenuFlags::STICK_HELD, true);
            } else if stick[0] < -STICK_THRESHOLD {
                if menu.handler.is_some() {
                    call_handler(world, at, OptionEvent::Left);
                }
                world.option_menu(at).flags.set(MenuFlags::STICK_HELD, true);
            }
        }
    } else if 0.0 < menu.input_delay {
        let delta = world.frame_delta();
        world.option_menu(at).input_delay -= delta;
    }
    true
}

/// F3, `gcnewoption_entrypoint_1`: draws the menu in the states 2 to 11; a box that scrolls past an end is
/// drawn again on the other side.
#[doc(alias = "gcnewoption_entrypoint_1")]
pub fn draw_option_menu<W: OptionMenuBounds + ZoomboxDrawWorld>(
    world: &mut W,
    at: OptionMenuAt,
    gfx: &mut DisplayList,
) {
    let menu = world.option_menu(at);
    if !(OptionMenuState::Created..OptionMenuState::Finished).contains(&menu.state) {
        return;
    }
    let count = i32::from(menu.visible_count);
    for slot in 0..count {
        let menu = world.option_menu(at);
        let box_index = menu.box_of_slot(slot);
        let spacing = menu.spacing;
        let y = menu.boxes[box_index].y;
        let fade = menu.fade;
        let box_y = f32::from(menu.box_y);
        let span = spacing * count as f32;
        boxes::with_box(world, at, slot as usize, |world, zoombox| {
            draw_zoombox(world, zoombox, gfx);
        });
        let home = truncate_to_i32(box_y + y);
        if y < spacing {
            draw_wrapped(
                world,
                at,
                box_index,
                fade,
                truncate_to_i32(y + span + box_y),
                home,
                gfx,
            );
        }
        if span < y {
            draw_wrapped(
                world,
                at,
                box_index,
                fade,
                truncate_to_i32(y - span + box_y),
                home,
                gfx,
            );
        }
    }
    if world.option_menu(at).title.is_some() {
        boxes::with_title(world, at, |world, zoombox| {
            draw_zoombox(world, zoombox, gfx)
        });
    }
}

/// A box drawn again on the other side of the list: at `wrapped_y` with the menu's fade alpha, then back at
/// `home_y` with its own alpha.
fn draw_wrapped<W: OptionMenuBounds + ZoomboxDrawWorld>(
    world: &mut W,
    at: OptionMenuAt,
    box_index: usize,
    fade: i16,
    wrapped_y: i32,
    home_y: i32,
    gfx: &mut DisplayList,
) {
    boxes::with_box(world, at, box_index, |world, zoombox| {
        let saved = zoombox.alpha();
        zoombox.set_alpha(fade);
        zoombox.set_y(wrapped_y);
        draw_zoombox(world, zoombox, gfx);
        zoombox.set_y(home_y);
        zoombox.set_alpha(saved);
    });
}

// ---------------------------------------------------------------- the handlers

/// The handler of the menu, called as `menu->handler(menu->context, menu, menu->selected, event)`.
///
/// # Panics
///
/// "option menu: no handler" without one (the callers that check have checked).
fn call_handler<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt, event: OptionEvent) {
    let menu = world.option_menu(at);
    let handler = menu.handler.expect("option menu: no handler");
    let (context, index) = (menu.context, i32::from(menu.selected));
    run_handler(world, handler, at, context, index, event);
}

/// The dispatch of a handler word (R-4.3): the handler gets the context, the menu, the index and the event.
pub fn run_handler<W: OptionMenuBounds>(
    world: &mut W,
    handler: OptionHandler,
    at: OptionMenuAt,
    context: Option<MarkerId>,
    index: i32,
    event: OptionEvent,
) {
    match handler {
        OptionHandler::MessageOwner => message_option_owner(world, at, context, index, event),
        OptionHandler::ToggleThenForward => toggle_then_forward(world, at, context, index, event),
        OptionHandler::ForwardOthers => forward_others(world, at, context, index, event),
        OptionHandler::PauseMenu => world.pause_menu_option_event(at, context, index, event),
        OptionHandler::MoleTraining => world.mole_training_option_event(at, context, index, event),
    }
}

/// F25, `gcnewoption_entrypoint_35`: the message 0x20 to the owner with the option's index and the event
/// packed into its argument as two halfwords; the owner reads the menu through the reply.
#[doc(alias = "gcnewoption_entrypoint_35")]
pub fn message_option_owner<W: OptionMenuBounds>(
    world: &mut W,
    at: OptionMenuAt,
    context: Option<MarkerId>,
    index: i32,
    event: OptionEvent,
) {
    world.send_option_event(context, at, index, event);
}

/// F13, `gcnewoption_entrypoint_15`: the toggle handler. On the event `Toggled` the option's value flips
/// (off to on, on to off; not selectable stays) and the inner handler is told; the sound of the new value
/// plays. On any other event the inner handler is told. The inner handler gets the menu's own context (the
/// argument's is not used) and the index and event of the caller (category D).
///
/// # Panics
///
/// "option menu: no inner handler" where the original calls it without one (every caller passes one).
#[doc(alias = "gcnewoption_entrypoint_15")]
pub fn toggle_then_forward<W: OptionMenuBounds>(
    world: &mut W,
    at: OptionMenuAt,
    _context: Option<MarkerId>,
    index: i32,
    event: OptionEvent,
) {
    if event == OptionEvent::Toggled {
        let slot = option_index(index);
        let menu = world.option_menu(at);
        match menu.options[slot].value {
            0 => {
                menu.options[slot].value = 1;
                forward_to_inner(world, at, index, event);
            }
            1 => {
                menu.options[slot].value = 0;
                forward_to_inner(world, at, index, event);
            }
            -1 => forward_to_inner(world, at, index, event),
            _ => {}
        }
        let value = world.option_menu(at).options[slot].value;
        boxes::play_toggle_sound(world, value);
        return;
    }
    forward_to_inner(world, at, index, event);
}

/// F14, `gcnewoption_entrypoint_16`: the forwarding handler: every event but `Toggled` goes to the inner
/// handler (with the menu's context, the index and the event register left in place, category D).
///
/// # Panics
///
/// "option menu: no inner handler" without one.
#[doc(alias = "gcnewoption_entrypoint_16")]
pub fn forward_others<W: OptionMenuBounds>(
    world: &mut W,
    at: OptionMenuAt,
    _context: Option<MarkerId>,
    index: i32,
    event: OptionEvent,
) {
    if event != OptionEvent::Toggled {
        forward_to_inner(world, at, index, event);
    }
}

/// The call of the inner handler (+0x248) with the menu's own context.
fn forward_to_inner<W: OptionMenuBounds>(
    world: &mut W,
    at: OptionMenuAt,
    index: i32,
    event: OptionEvent,
) {
    let menu = world.option_menu(at);
    let inner = menu.inner.expect("option menu: no inner handler");
    let context = menu.context;
    run_handler(world, inner, at, context, index, event);
}

// ---------------------------------------------------------------- creating and destroying

/// F6, `gcnewoption_entrypoint_4`: makes the block of the menu in an actor and sets the menu to its defaults
/// ([`reset_option_menu`]) with the actor's marker as the context.
#[doc(alias = "gcnewoption_entrypoint_4")]
pub fn create_option_menu<W: OptionMenuBounds>(
    world: &mut W,
    owner: ActorIndex,
    block: i16,
    handler: OptionHandler,
    inner: Option<OptionHandler>,
    strings: i16,
) {
    world.allocate_option_block(owner, block);
    let at = world.locate_option_menu(owner, block);
    let context = world.owner_marker(owner);
    reset_option_menu(world, at, handler, inner, strings, context);
}

/// F7, `gcnewoption_entrypoint_5`: sets the menu to its defaults, as the original writes them: the state 0,
/// the strings, the handlers and the context, the title's portrait 13, the language, the box layout (x 44,
/// y 28, spacing 50, scale and extent 1), the controller 0, the open delay 0, the flags the original clears
/// (the others stay) and 30 empty options (value 0, no text, white, portrait 12).
#[doc(alias = "gcnewoption_entrypoint_5")]
pub fn reset_option_menu<W: OptionMenuBounds>(
    world: &mut W,
    at: OptionMenuAt,
    handler: OptionHandler,
    inner: Option<OptionHandler>,
    strings_id: i16,
    context: Option<MarkerId>,
) {
    world.option_menu(at).state = OptionMenuState::Idle;
    let table = world.acquire_strings(strings_id);
    let menu = world.option_menu(at);
    menu.strings = table.map(MenuStrings);
    menu.strings_id = strings_id;
    menu.handler = Some(handler);
    menu.inner = inner;
    menu.context = context;
    menu.flags.set(MenuFlags::NO_TITLE, false);
    menu.flags.set(MenuFlags::OTHERS_HIDDEN, false);
    for bit in [
        MenuLook::TITLE_LATER,
        MenuLook::FROZEN,
        MenuLook::TRANSLUCENT,
        MenuLook::WAVY,
        MenuLook::SELECTION_LIT,
        MenuLook::TITLE_SET,
        MenuLook::RIGHT_SIDE,
    ] {
        menu.look.set(bit, false);
    }
    menu.silent = false;
    menu.title_portrait = Portrait(0xD);
    let language = world.language();
    let menu = world.option_menu(at);
    menu.language = language as i16;
    menu.set_box_layout(0x2C, 0x1C, 0x32, 1.0, 1.0);
    menu.controller = 0;
    menu.open_delay = 0.0;
    for option in &mut menu.options {
        *option = OptionEntry {
            value: 0,
            text: -1,
            colour: [0xFF; 3],
            portrait: Portrait(0xC),
            lit: 0,
        };
    }
}

/// F8, `gcnewoption_entrypoint_6`: destroys the menu ([`free_option_menu`]) and frees its block.
#[doc(alias = "gcnewoption_entrypoint_6")]
pub fn destroy_option_menu<W: OptionMenuBounds>(world: &mut W, owner: ActorIndex, block: i16) {
    let at = world.locate_option_menu(owner, block);
    free_option_menu(world, at);
    world.release_option_block(owner, block);
}

/// F9, `gcnewoption_entrypoint_7`: frees the boxes unless the menu is done and has no title, and lets the
/// strings go.
#[doc(alias = "gcnewoption_entrypoint_7")]
pub fn free_option_menu<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt) {
    let menu = world.option_menu(at);
    if menu.state != OptionMenuState::Done || menu.title.is_some() {
        boxes::free_boxes(world, at);
    }
    let asset = world.option_menu(at).strings_id;
    world.release_strings(asset);
}

// ---------------------------------------------------------------- the setters that need the world

/// F21, `gcnewoption_entrypoint_30`: gives every option a random portrait that differs (by the portrait's
/// asset) from the title's, the excluded ones (a list that ends at the first -1) and the options before it.
#[doc(alias = "gcnewoption_entrypoint_30")]
pub fn pick_random_portraits<W: OptionMenuBounds>(
    world: &mut W,
    at: OptionMenuAt,
    exclude: Option<&[Portrait]>,
) {
    let count = world.option_menu(at).option_count;
    let mut chosen: Vec<Portrait> = Vec::new();
    for i in 0..count {
        let portrait = loop {
            let candidate = Portrait(world.random_in(12, 210) as i16);
            if !has_portrait(world, candidate) {
                continue;
            }
            let key = portrait_asset(world, candidate);
            let title = world.option_menu(at).title_portrait;
            if portrait_asset(world, title) == key {
                continue;
            }
            let mut unique = true;
            for &excluded in exclude.unwrap_or_default() {
                if excluded.0 == -1 {
                    break;
                }
                if portrait_asset(world, excluded) == key {
                    unique = false;
                    break;
                }
            }
            if unique {
                for &earlier in chosen.iter().rev() {
                    if portrait_asset(world, earlier) == key {
                        unique = false;
                        break;
                    }
                }
            }
            if unique {
                break candidate;
            }
        };
        world
            .option_menu(at)
            .set_option_portrait(option_index(i32::from(i)), portrait);
        chosen.push(portrait);
    }
}

/// F22, `gcnewoption_entrypoint_32`: stores the title's portrait and hands it to the title's box.
///
/// # Panics
///
/// "option menu: no box in the slot" without a title (the original dereferences it).
#[doc(alias = "gcnewoption_entrypoint_32")]
pub fn set_title_portrait<W: OptionMenuBounds>(
    world: &mut W,
    at: OptionMenuAt,
    portrait: Portrait,
) {
    world.option_menu(at).title_portrait = portrait;
    boxes::with_title(world, at, |world, zoombox| {
        set_zoombox_portrait(world, zoombox, portrait);
    });
}

/// F24, `gcnewoption_entrypoint_34`: replaces the title's text; nothing without a title.
#[doc(alias = "gcnewoption_entrypoint_34")]
pub fn set_title<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt, text: i16) {
    if world.option_menu(at).title.is_none() {
        return;
    }
    boxes::with_title(world, at, |_, zoombox| {
        zoombox.clear();
    });
    let line = boxes::text_of(world, at, text);
    boxes::with_title(world, at, |_, zoombox| {
        zoombox.set_string(line);
    });
    let menu = world.option_menu(at);
    menu.look.set(MenuLook::TITLE_SET, true);
    menu.title_timer = menu.title_period;
}

/// F29, `gcnewoption_entrypoint_41`: selects an option, centres it in the visible window and plays its
/// portrait's voice.
#[doc(alias = "gcnewoption_entrypoint_41")]
pub fn select_option<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt, index: i32) {
    let menu = world.option_menu(at);
    menu.selected = index as i16;
    menu.first_box = 0;
    let visible = i32::from(menu.visible_count);
    let mut first = (index - (visible - 1) / 2) as i16;
    if first < 0 {
        first = 0;
    }
    if i32::from(first) > i32::from(menu.option_count) - visible {
        first = (i32::from(menu.option_count) - visible) as i16;
    }
    menu.first_visible = first;
    boxes::play_option_voice(world, at, index);
}

/// F30, `gcnewoption_entrypoint_44`: shows the title after the boxes (`on`) or at once.
///
/// # Panics
///
/// "option menu: no box in the slot" without a title (the original dereferences it).
#[doc(alias = "gcnewoption_entrypoint_44")]
pub fn set_title_later<W: OptionMenuBounds>(world: &mut W, at: OptionMenuAt, on: bool) {
    world.option_menu(at).look.set(MenuLook::TITLE_LATER, on);
    if on {
        boxes::with_title(world, at, |_, zoombox| {
            zoombox.configure(0.0, 0, 2, 0.1, false, false);
        });
    } else {
        if !world.option_menu(at).look.contains(MenuLook::TITLE_SET) {
            boxes::with_title(world, at, |_, zoombox| {
                zoombox.clear();
            });
            let text = world.option_menu(at).title_text;
            let line = boxes::text_of(world, at, text);
            boxes::with_title(world, at, |_, zoombox| {
                zoombox.set_string(line);
            });
            world.option_menu(at).look.set(MenuLook::TITLE_SET, true);
        }
        let duration = if world.option_menu(at).look.contains(MenuLook::WAVY) {
            30.0
        } else {
            15.0
        };
        boxes::with_title(world, at, |_, zoombox| {
            zoombox.configure(duration, 0, 2, 0.1, false, false);
        });
    }
}

// ---------------------------------------------------------------- the methods

impl OptionMenu {
    /// F5, `gcnewoption_entrypoint_3`: the number of the answer a string table marks (the record 0x8D): its
    /// digit minus the code of `'1'`. The table is the menu's strings; the walk has no bound in the original.
    ///
    /// # Panics
    ///
    /// "option menu: no marked answer" for a table without a marked record or a menu without strings.
    #[must_use]
    #[doc(alias = "gcnewoption_entrypoint_3")]
    pub fn marked_answer(&self) -> i32 {
        let strings = self
            .strings
            .as_ref()
            .expect("option menu: no marked answer");
        let bytes = strings.0.bytes();
        // The original's pointer lies one byte into the asset.
        let at = |offset: usize| -> i32 {
            i32::from(
                *bytes
                    .get(offset + 1)
                    .unwrap_or_else(|| panic!("option menu: no marked answer")),
            )
        };
        let mut offset = 3;
        while at(offset) != 0x8D {
            offset += at(offset + 1) as usize + 2;
        }
        at(offset + 2) - 0x31
    }

    /// F10, `gcnewoption_entrypoint_8`: the number of boxes.
    ///
    /// # Panics
    ///
    /// "option menu: more than five boxes" (the original writes into the next fields).
    #[doc(alias = "gcnewoption_entrypoint_8")]
    pub fn set_visible_count(&mut self, count: i16) {
        assert!(
            usize::try_from(count).is_ok_and(|count| count <= VISIBLE_CAPACITY),
            "option menu: more than five boxes"
        );
        self.visible_count = count;
    }

    /// F10, `gcnewoption_entrypoint_9`: the number of options.
    ///
    /// # Panics
    ///
    /// "option menu: more than 30 options".
    #[doc(alias = "gcnewoption_entrypoint_9")]
    pub fn set_option_count(&mut self, count: i16) {
        assert!(
            usize::try_from(count).is_ok_and(|count| count <= OPTION_CAPACITY),
            "option menu: more than 30 options"
        );
        self.option_count = count;
    }

    /// F10, `gcnewoption_entrypoint_10`: the mode.
    #[doc(alias = "gcnewoption_entrypoint_10")]
    pub fn set_mode(&mut self, mode: OptionMode) {
        self.mode = mode as u8;
    }

    /// Whether the mode bits are `mode`.
    #[must_use]
    pub fn mode_is(&self, mode: OptionMode) -> bool {
        self.mode == mode as u8
    }

    /// F10, `gcnewoption_entrypoint_11`: starts the menu (the state 1).
    #[doc(alias = "gcnewoption_entrypoint_11")]
    pub fn start(&mut self) {
        self.state = OptionMenuState::Start;
    }

    /// F11, `gcnewoption_entrypoint_12`: an option's text.
    #[doc(alias = "gcnewoption_entrypoint_12")]
    pub fn set_option_text(&mut self, index: usize, text: i16) {
        self.options[index].text = text;
    }

    /// F11, `gcnewoption_entrypoint_13`: an option's colour.
    #[doc(alias = "gcnewoption_entrypoint_13")]
    pub fn set_option_colour(&mut self, index: usize, colour: [i16; 3]) {
        self.options[index].colour = colour;
    }

    /// F11, `gcnewoption_entrypoint_31`: an option's portrait.
    #[doc(alias = "gcnewoption_entrypoint_31")]
    pub fn set_option_portrait(&mut self, index: usize, portrait: Portrait) {
        self.options[index].portrait = portrait;
    }

    /// F12, `gcnewoption_entrypoint_14`: the title's text cycle: the text, the first and last of the cycle
    /// and the seconds each stays (also the seconds left of the first).
    #[doc(alias = "gcnewoption_entrypoint_14")]
    pub fn set_title_cycle(&mut self, text: i16, first: i16, last: i16, period: f32) {
        self.title_text = text;
        self.title_first = first;
        self.title_last = last;
        self.title_period = period;
        self.title_timer = period;
    }

    /// F15, `gcnewoption_entrypoint_17`: whether an option is off.
    #[must_use]
    #[doc(alias = "gcnewoption_entrypoint_17")]
    pub fn is_off(&self, index: usize) -> bool {
        self.options[index].value == 0
    }

    /// F15, `gcnewoption_entrypoint_18`: whether an option is on.
    #[must_use]
    #[doc(alias = "gcnewoption_entrypoint_18")]
    pub fn is_on(&self, index: usize) -> bool {
        self.options[index].value == 1
    }

    /// F15, `gcnewoption_entrypoint_19`: whether an option is not selectable.
    #[must_use]
    #[doc(alias = "gcnewoption_entrypoint_19")]
    pub fn is_unselectable(&self, index: usize) -> bool {
        self.options[index].value == -1
    }

    /// F15, `gcnewoption_entrypoint_20`: an option's value.
    #[must_use]
    #[doc(alias = "gcnewoption_entrypoint_20")]
    pub fn value(&self, index: usize) -> i16 {
        self.options[index].value
    }

    /// F15, `gcnewoption_entrypoint_21`: switches an option off.
    #[doc(alias = "gcnewoption_entrypoint_21")]
    pub fn set_off(&mut self, index: usize) {
        self.options[index].value = 0;
    }

    /// F15, `gcnewoption_entrypoint_22`: switches an option on.
    #[doc(alias = "gcnewoption_entrypoint_22")]
    pub fn set_on(&mut self, index: usize) {
        self.options[index].value = 1;
    }

    /// F15, `gcnewoption_entrypoint_23`: makes an option not selectable.
    #[doc(alias = "gcnewoption_entrypoint_23")]
    pub fn set_unselectable(&mut self, index: usize) {
        self.options[index].value = -1;
    }

    /// F15, `gcnewoption_entrypoint_24`: an option's value (any `i16`).
    #[doc(alias = "gcnewoption_entrypoint_24")]
    pub fn set_value(&mut self, index: usize, value: i16) {
        self.options[index].value = value;
    }

    /// F16, `gcnewoption_entrypoint_25`: freezes the menu or lets it go; the original stores the inverse (a
    /// non-zero argument clears the frozen bit).
    #[doc(alias = "gcnewoption_entrypoint_25")]
    pub fn set_frozen(&mut self, on: bool) {
        self.look.set(MenuLook::FROZEN, !on);
    }

    /// F17, `gcnewoption_entrypoint_26`: shows or hides the boxes; the original stores the inverse in the
    /// translucent bit and passes the inverse to each box that is there.
    #[doc(alias = "gcnewoption_entrypoint_26")]
    pub fn set_visible(&mut self, on: bool) {
        self.look.set(MenuLook::TRANSLUCENT, !on);
        for slot in 0..i32::from(self.visible_count) {
            let box_index = self.box_of_slot(slot);
            if let Some(zoombox) = self.boxes[box_index].zoombox.as_deref_mut() {
                zoombox.set_translucent(!on);
            }
        }
    }

    /// F18, `gcnewoption_entrypoint_27`: an option's highlight, also on its box when it is visible and made.
    #[doc(alias = "gcnewoption_entrypoint_27")]
    pub fn set_option_lit(&mut self, index: usize, lit: u8) {
        self.options[index].lit = lit;
        let slot = self.slot_of_option(index as i32);
        if slot != -1 {
            let box_index = self.box_of_slot(slot);
            if let Some(zoombox) = self.boxes[box_index].zoombox.as_deref_mut() {
                zoombox.set_highlighted(lit != 0);
            }
        }
    }

    /// F19, `gcnewoption_entrypoint_28`: the open delay 0.1 and the wavy bit; the title and each box that
    /// is there are configured to slide with the wave.
    #[doc(alias = "gcnewoption_entrypoint_28")]
    pub fn wave_out(&mut self) {
        self.set_open_delay(0.1);
        self.look.set(MenuLook::WAVY, true);
        if let Some(title) = self.title.as_deref_mut() {
            title.configure(30.0, 0, 2, 0.1, false, false);
        }
        for slot in 0..usize::try_from(self.visible_count).unwrap_or(0) {
            if let Some(zoombox) = self.boxes[slot].zoombox.as_deref_mut() {
                zoombox.configure(100.0, 0, 2, 0.1, false, false);
            }
        }
    }

    /// F20, `gcnewoption_entrypoint_29`: whether only the selected box is lit.
    #[doc(alias = "gcnewoption_entrypoint_29")]
    pub fn set_selection_lit(&mut self, on: bool) {
        self.look.set(MenuLook::SELECTION_LIT, on);
    }

    /// F20, `gcnewoption_entrypoint_49`: whether the boxes are on the right side.
    #[doc(alias = "gcnewoption_entrypoint_49")]
    pub fn set_right_side(&mut self, on: bool) {
        self.look.set(MenuLook::RIGHT_SIDE, on);
    }

    /// F23, `gcnewoption_entrypoint_33`: the menu makes no sound.
    ///
    /// # Panics
    ///
    /// "option menu: no box in the slot" for a visible slot without a box (the original dereferences it).
    #[doc(alias = "gcnewoption_entrypoint_33")]
    pub fn silence(&mut self) {
        self.silent = true;
        if let Some(title) = self.title.as_deref_mut() {
            title.set_sounds(false);
        }
        for slot in 0..usize::try_from(self.visible_count).unwrap_or(0) {
            self.boxes[slot]
                .zoombox
                .as_deref_mut()
                .expect(NO_BOX)
                .set_sounds(false);
        }
    }

    /// F26, `gcnewoption_entrypoint_36`: the menu has no title box.
    #[doc(alias = "gcnewoption_entrypoint_36")]
    pub fn set_no_title(&mut self) {
        self.flags.set(MenuFlags::NO_TITLE, true);
    }

    /// F27, `gcnewoption_entrypoint_37`: closes the menu from the choosing or the display state; `cancelled`
    /// is what the handler is told when the menu has closed.
    #[doc(alias = "gcnewoption_entrypoint_37")]
    pub fn close(&mut self, cancelled: bool) -> bool {
        if matches!(
            self.state,
            OptionMenuState::Choosing | OptionMenuState::Showing
        ) {
            self.flags.set(MenuFlags::CANCELLED, cancelled);
            self.forget_statuses();
            self.state = OptionMenuState::Closing;
            return true;
        }
        false
    }

    /// F27, `gcnewoption_entrypoint_38`: hides the boxes but the chosen one (`slow`: its box is slowed);
    /// only from the choosing or the showing-others state.
    ///
    /// # Panics
    ///
    /// "option menu: no box in the slot" for `slow` without the selected box.
    #[doc(alias = "gcnewoption_entrypoint_38")]
    pub fn hide_others(&mut self, slow: bool) -> bool {
        if matches!(
            self.state,
            OptionMenuState::Choosing | OptionMenuState::ShowingOthers
        ) {
            let slot = self.box_of_slot(self.slot_of_option(i32::from(self.selected)));
            self.forget_statuses();
            self.state = OptionMenuState::HidingOthers;
            self.set_others_hidden(true);
            if slow {
                self.boxes[slot]
                    .zoombox
                    .as_deref_mut()
                    .expect(NO_BOX)
                    .set_duration(1000.0);
            }
            return true;
        }
        false
    }

    /// F27, `gcnewoption_entrypoint_39`: shows the other boxes again, from the choosing or the hiding state.
    ///
    /// # Panics
    ///
    /// "option menu: no box in the slot" without the selected box.
    #[doc(alias = "gcnewoption_entrypoint_39")]
    pub fn show_others(&mut self) -> bool {
        if matches!(
            self.state,
            OptionMenuState::Choosing | OptionMenuState::HidingOthers
        ) {
            let slot = self.box_of_slot(self.slot_of_option(i32::from(self.selected)));
            self.forget_statuses();
            self.state = OptionMenuState::ShowingOthers;
            self.boxes[slot]
                .zoombox
                .as_deref_mut()
                .expect(NO_BOX)
                .set_duration(45.0);
            return true;
        }
        false
    }

    /// F28, `gcnewoption_entrypoint_40`: the boxes' x, y and spacing, scale and open extent.
    #[doc(alias = "gcnewoption_entrypoint_40")]
    pub fn set_box_layout(&mut self, x: i32, y: i32, spacing: i32, scale: f32, open_extent: f32) {
        self.box_x = x as i16;
        self.box_y = y as i16;
        self.spacing = spacing as f32;
        self.box_scale = scale;
        self.box_open_extent = open_extent;
    }

    /// F29, `gcnewoption_entrypoint_42`: the seconds before the first box slides in.
    #[doc(alias = "gcnewoption_entrypoint_42")]
    pub fn set_open_delay(&mut self, delay: f32) {
        self.open_delay = delay;
    }

    /// F29, `gcnewoption_entrypoint_43`: lights an option's box when it is visible; whether it was.
    ///
    /// # Panics
    ///
    /// "option menu: no box in the slot" for a visible option without a box.
    #[doc(alias = "gcnewoption_entrypoint_43")]
    pub fn set_option_box_lit(&mut self, index: usize, on: bool) -> bool {
        let slot = self.slot_of_option(index as i32);
        if slot != -1 {
            let box_index = self.box_of_slot(slot);
            self.boxes[box_index]
                .zoombox
                .as_deref_mut()
                .expect(NO_BOX)
                .set_lit(on);
            return true;
        }
        false
    }

    /// F31, `gcnewoption_entrypoint_45`: the selected option.
    #[must_use]
    #[doc(alias = "gcnewoption_entrypoint_45")]
    pub fn selected(&self) -> i16 {
        self.selected
    }

    /// F31, `gcnewoption_entrypoint_46`: the pad that controls the menu.
    #[doc(alias = "gcnewoption_entrypoint_46")]
    pub fn set_controller(&mut self, controller: i8) {
        self.controller = controller;
    }

    /// F31, `gcnewoption_entrypoint_47`: whether the title's page is done.
    #[must_use]
    #[doc(alias = "gcnewoption_entrypoint_47")]
    pub fn title_opened(&self) -> bool {
        self.title_status == Some(ZoomboxStatus::PAGE_DONE)
    }

    /// F31, `gcnewoption_entrypoint_48`: whether the menu is in the states 3 to 10.
    #[must_use]
    #[doc(alias = "gcnewoption_entrypoint_48")]
    pub fn is_open(&self) -> bool {
        (OptionMenuState::Opening..OptionMenuState::Closed).contains(&self.state)
    }
}
