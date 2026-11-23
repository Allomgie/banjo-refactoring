//! The dialog front end.
//!
//! **Wave 4b's step K0-D declared this module's shared items** (the dialog id
//! [`DialogId`] (T28) and the hooks [`DialogHooks`] of who starts a dialog, the
//! state [`Dialog`] (S13, generic over the world) with [`Conversation`], the
//! state trait [`DialogState`] (F13) and the service trait [`DialogWorld`] (F33
//! and the methods `g4/dialog.md` adds)). The module is one file (`g4/dialog.md`
//! section 6), which the functions of `core2/1E99980.c` (the dialog part),
//! `core2/1EAEB40.c` and `overlays/ba/dialog.c` fill.
//!
//! # The first rest, `rest_dialog_a`
//!
//! | Original | Port |
//! |---|---|
//! | `func_800C0090` | [`owner_matches`] |
//! | `func_800C00BC`, `func_800C00E0` | [`init_dialog`], [`free_dialog`] |
//! | `func_800C0130` | [`draw_dialog`] |
//! | `func_800C01A8` | [`set_dialog_camera`] |
//! | `func_800C01D8`, `func_800C0658` | [`conversation_box_status`], [`close_conversation`] (forwards into the leaf, called by the leaf) |
//! | `func_800C0208` | [`dialog_owner`] |
//! | `func_800C0258` | [`Conversation::text_line`] |
//! | `func_800C0284`, `func_800C0308`, `func_800C0438` | [`update_conversation`], [`slide_step`], [`update_dialog`] |
//! | `func_800C04C8` | [`start_script_dialog`] |
//! | `func_800C0638`, `func_800C064C` | [`Conversation::active`], [`Conversation::current`] |
//! | `func_800C067C` | [`end_dialog_if`] |
//! | `func_800C06C4` | [`Conversation::next_page`] |
//! | `func_800D5250` | [`Dialog::reset_line`] (the one body of `func_800D5250` and `func_800D52B0`) |
//!
//! # The second rest, `rest_dialog_b`
//!
//! | Original | Port |
//! |---|---|
//! | `func_800C0534`, `func_800C05B8` | [`start_dialog`], [`start_dialog_without_choice`] (D-4b-12: [`StartRequest`] got its fields, [`StartOptions`] is declared here) |
//! | `func_800C0710` | [`Conversation::previous_page`] |
//! | `func_800C07F4`, `func_800C082C` | [`Conversation::side_bit`], [`Conversation::set_side_flag`] |
//! | `func_800C0808`, `func_800C0890` | [`next_conversation_line`], [`extra_box_status`] (forwards into the leaf) |
//! | `func_800C0850` | [`clear_dialog_choice`] |
//! | `func_800D5270`, `func_800D527C`, `func_800D5298` | [`Dialog::end_line`], [`Dialog::start_line`], [`Dialog::line_started`] |
//! | `func_800D52A4`, `func_800D52F4`, `func_800D52CC` | [`Dialog::expression`], [`Dialog::speaker`], [`Dialog::set_speaker`] |
//! | `func_800D52B0` | [`Dialog::reset_line`] (one body with `func_800D5250`) |
//! | `badialog_entrypoint_0` to `_4` (`overlays/ba/dialog.c`) | [`player_dialog_closed`], [`player_dialog_page`], [`player_dialog_choice`], [`start_player_dialog`], [`start_player_dialog_once`] |
//!
//! `func_800C075C` (the defragmentation of the conversation's handles) is
//! dropped (D-20); its alias is on [`Conversation`].
//!
//! **Equivalence decisions of the second rest.**
//! - `func_800C05B8` reads its dialog back as the caller's whole word (the
//!   original declares the parameter `s16` but the function stores the whole
//!   register and reads the word again, the machine code of `oracle_build/us`):
//!   [`start_dialog_without_choice`] takes an `i32`. The trait method
//!   [`DialogWorld::start_dialog_without_choice`] (K0-D) keeps its `i16`.
//! - The options of a start are the leaf's halfword
//!   ([`StartOptions`], 4d L3 T4, fixed): a word above 16 bits panics.
//! - The player's close hook of `ba/dialog.c` reads the owner marker's
//!   halfword at +0x1A; the owner of a dialog the player started is the
//!   player's marker, which may be missing: the original reads beside NULL, the
//!   port panics (glitch candidate).
//! - The roster's record of a player (`func_800F53D0`) is not a call of the
//!   port: the slot stands for it (4c merges `Players::get` into the slot-based
//!   world methods).
//!
//! **Original globals.** `D_801288B0` is [`Dialog::conversation`] (the block
//! through +0x180; the leaf's own bytes are [`Conversation::exec`]),
//! `D_8012B430` to `D_8012B432` are [`Dialog::expression`],
//! [`Dialog::line_started`] and [`Dialog::speaker`]. `D_8011A7C0` (the slide
//! table) is [`DialogTables::slide_steps`], reached through
//! [`DialogTableSource`].
//!
//! **Equivalence decisions.**
//! - The aliases into the block (`D_80128A0C`, `D_80128A11`, `D_80128A12`,
//!   `D_80128A18`, `D_80128A30`, `D_801288B8`, `D_801289DC`) are the fields of
//!   [`Conversation`] (O8). `D_801288B8` is the end of the two-pointer loop of
//!   `func_800C0130` and `func_800C0284`: the two sides.
//! - "No dialog" is `current == -1`: `func_800C0638` compares the halfword plus
//!   one with 0 (the assembly of `oracle_build/us`; the C's constant `-0x7FFF`
//!   is folded by the compiler to -1, as 4d L3's Q-4dL3-7 expected). The plan's
//!   `-0x7FFF` is replaced; every other value, `-0x7FFF` included, is a dialog
//!   ([`Conversation::active`]).
//! - The slide's step reads the table `D_8011A7C0` by `step` after it moved.
//!   The original reads beside the table when the step leaves 0 to 15; the
//!   port panics (glitch candidate, [`slide_step`]).
//! - The up-calls into the zoomboxes (`_gczoombox_entrypoint_2`, `_4`, `_38`)
//!   are service methods of [`DialogWorld`] that name the box by its place
//!   ([`ConversationBox`]): the boxes are state of the dialog and the leaf is
//!   the one that may free them between two calls.
//!
//! The records of 4d L3's leaves are provisional.

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::MusicWorld;
use crate::actors::framework::world::PlayerWorld;
use crate::actors::player::PlayerSlot;
use crate::session::SessionWorld;
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// A dialog: the first word `func_800C0534` takes (T28 of the 4b interface
/// plan; O2: the callers pass a number, and a negative one is resolved by the
/// asking actor first).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DialogId(pub u32);

/// A dialog's hook: the owner's marker and two words (4b's T23, fixed).
pub type DialogHook<W> = fn(&mut W, Option<MarkerId>, i32, i32);

/// The hook that answers with a word (4b's T23, fixed).
pub type DialogChoiceHook<W> = fn(&mut W, Option<MarkerId>, i32, i32) -> i32;

/// The hooks of who starts a dialog: the three functions `func_800C0534`
/// takes after its owner (arguments 5 to 7). `Copy`; `Default` has none
/// (`kit::talk` passes no hooks, the player's dialog passes them).
pub struct DialogHooks<W> {
    /// Called when the dialog closes.
    pub on_close: Option<DialogHook<W>>,
    /// Called when the dialog turns a page.
    pub on_page: Option<DialogHook<W>>,
    /// Called to answer a choice.
    pub on_choice: Option<DialogChoiceHook<W>>,
}

impl<W> Clone for DialogHooks<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for DialogHooks<W> {}

impl<W> Default for DialogHooks<W> {
    fn default() -> Self {
        DialogHooks {
            on_close: None,
            on_page: None,
            on_choice: None,
        }
    }
}

/// A zoombox of the conversation. **Provisional declaration of wave 4b's step K0-D** (owner: 4d L3 (`dialog::exec`, `dialog::zoombox`, `dialog::camera`);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Zoombox {}

/// The conversation's script interpreter state (L3 T9). **Provisional declaration of wave 4b's step K0-D** (owner: 4d L3 (`dialog::exec`, `dialog::zoombox`, `dialog::camera`);
/// it completes it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConversationScript {}

/// The provisional types of 4d L3 (`dialog::exec` T1, T3, T5, T7 to T9,
/// `StartRequest`, `dialog::zoombox`, `dialog::camera`): the fields of the
/// conversation and the arguments of the leaf calls (P4-07). **Provisional
/// declarations of wave 4b's step K0-D**; each is completed by 4d.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LineCode(pub i16);

/// See [`LineCode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ConversationPhase(pub u8);

/// See [`LineCode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SideFlags(pub u8);

/// See [`LineCode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct QueueCursor(pub u8);

/// See [`LineCode`]: one queued dialog (L3 T8).
pub struct QueuedDialog<W> {
    marker: std::marker::PhantomData<fn(&mut W)>,
}

impl<W> Default for QueuedDialog<W> {
    fn default() -> Self {
        QueuedDialog {
            marker: std::marker::PhantomData,
        }
    }
}

/// What the start of a dialog and the queue carry: the eight words of
/// `_gcdialogexec_entrypoint_0` (4d L3's compiled form; `rest_dialog_b`,
/// D-4b-12 gave the record its fields). **Provisional declaration of wave 4b's
/// step K0-D**, completed by 4d.
pub struct StartRequest<W> {
    /// The dialog, the caller's whole word.
    pub dialog: i32,
    /// The start options (+0x15A of the running dialog).
    pub options: StartOptions,
    /// Where the camera looks; `None` where the caller passes NULL.
    pub camera_target: Option<Vec3>,
    /// Who starts the dialog.
    pub owner: Option<MarkerId>,
    /// The close, page and choice hooks.
    pub hooks: DialogHooks<W>,
    /// The portrait argument, the low halfword of the caller's last word.
    pub portrait: i16,
}

/// The start options of a dialog (4d L3 T4, fixed): the halfword at +0x15A of
/// the running dialog. **Declared by `rest_dialog_b`** (D-4b-12) with the
/// names of L3's compiled form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct StartOptions(pub u16);

impl StartOptions {
    /// Bit 0: the player may skip with B.
    pub const SKIP_WITH_B: u16 = 0x1;
    /// Bit 1: the dialog answers input.
    pub const ANSWERS_INPUT: u16 = 0x2;
    /// Bit 2: queue the dialog when one runs.
    pub const QUEUE: u16 = 0x4;
    /// Bit 3: the player talks.
    pub const PLAYER_TALKS: u16 = 0x8;
    /// Bit 5: replace a running dialog.
    pub const REPLACE: u16 = 0x20;
    /// Bit 6: no advance.
    pub const NO_ADVANCE: u16 = 0x40;
    /// Bit 7: menu input.
    pub const MENU_INPUT: u16 = 0x80;
    /// Bit 8: no voice falloff.
    pub const NO_VOICE_FALLOFF: u16 = 0x100;
    /// Bit 9: no camera.
    pub const NO_CAMERA: u16 = 0x200;
    /// Bit 10: voice reverb.
    pub const VOICE_REVERB: u16 = 0x400;
}

/// See [`LineCode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Portrait(pub i16);

/// See [`LineCode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ZoomboxStatus(pub u8);

/// See [`LineCode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ShotCode(pub i32);

/// See [`LineCode`]: one of the conversation's boxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConversationBox {
    /// A side box.
    Side(usize),
    /// The extra box.
    Extra,
}

/// T20 \[fixed 4b S13; fields preferred\]. The state of `subsystems::dialog`.
pub struct Dialog<W> {
    /// `D_801288B0`: the conversation's block (4b §3.2), shared with the leaf
    /// `dialog::exec` (R-leaf).
    pub conversation: Conversation,
    /// `D_8012B430` \[fixed 4b\]: the expression asked of the speaker plus one (0: none).
    pub expression: u8,
    /// `D_8012B431` \[fixed 4b, O1 checked: the three writers store 0 or 1\]:
    /// a line started this frame. 4b planned `u8` pending this check: `bool`.
    pub line_started: bool,
    /// `D_8012B432` \[fixed 4b\]: the speaker, -1 for none (callers read the raw value).
    pub speaker: i16,
    /// The hooks of the running dialog (inside `D_801288B0`) \[fixed 4b\].
    pub hooks: DialogHooks<W>,
    /// +0x184 of the block (4 × 0x2C) \[P4-07: Q-4dL3-5; R-field\]: the queued
    /// dialogs, L3's `QueuedDialog` (generic for its hooks).
    pub queue: [QueuedDialog<W>; 4],
}

/// T21 [preferred; the leaf's planner (4d L3) adds the fields only it touches,
/// R-leaf; L3's renames and retypes, P4-07: Q-4dL3-6]. The conversation's
/// block (`D_801288B0`, through +0x180), by the fields the root reads or
/// writes, and the leaf's script state (`exec`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conversation {
    /// +0x000 to +0x116, +0x130 to +0x15A and the leaf's other bytes [P4-07:
    /// Q-4dL3-5]: L3's `ConversationScript` (its `PartialEq` is manual: the
    /// text block has none). The root only defragments +0x104, +0x108 (dropped).
    pub exec: ConversationScript,
    /// +0x118 (`s16[2]`) [was `text_top`]: each side's current line code
    /// (`func_800C0258` adds 12: the code's portrait).
    pub line_codes: [LineCode; 2],
    /// +0x11C, +0x11D [was `side_options`]: each side's flags; bits 6 and 7
    /// are the choice (`func_800C0850` clears).
    pub sides: [SideFlags; 2],
    /// +0x120 \[O4\]: the two sides' zoomboxes (4d T17, R-object).
    pub zoomboxes: [Option<Box<Zoombox>>; 2],
    /// +0x128 [was `box_x`]: the sides' vertical places (slid by
    /// `func_800C0308`; the boxes rest at 0xC8 and 0x1C).
    pub box_y: [i16; 2],
    /// +0x12C (`D_801289DC`) \[O4\]: the third zoombox.
    pub extra_zoombox: Option<Box<Zoombox>>,
    /// +0x15C (`D_80128A0C`'s first byte) [was `running`]: the conversation's
    /// phase (tested against 0 by `func_800C0284`, cleared by `func_800C00E0`).
    pub phase: ConversationPhase,
    /// +0x15E (the bit fields of `D_80128A0C`'s word and of two local views,
    /// which disagree in their names: Q-4b4-10, P2-52) [O3: one byte, named
    /// bits; the leaf's bits from L3, Q-4dL3-6].
    pub flags: ConversationFlags,
    /// +0x161 (`D_80128A11`) [was `queued`]: the queue's two nibbles, the
    /// high one the dialogs waiting (`func_800C0438` tests > 0).
    pub queue: QueueCursor,
    /// +0x162 (`D_80128A12`) [O4 kept raw: -0x7FFF is "none"; `func_800C064C`
    /// hands the raw value out]: the running dialog.
    pub current: i16,
    /// +0x166: the slide's step, 0..=12, the slide table's index (one view
    /// calls it the page: Q-4b4-10).
    pub slide_step: i8,
    /// +0x168 (`D_80128A18`), +0x16C: who started it and that marker's id.
    pub owner: Option<MarkerId>,
    pub owner_id: i32,
    /// +0x180 (`D_80128A30`) \[O1\]: dialogs may start.
    pub enabled: u8,
}

/// T24 \[preferred; O3\]. The byte +0x15E of the conversation (big-endian bit
/// fields: the first declared is bit 7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ConversationFlags(pub u8);

impl ConversationFlags {
    /// Bit 7: the side whose text line `func_800C0258` gives.
    pub const SECOND_SIDE: u8 = 0x80;
    /// Bit 6 \[L3, Q-4dL3-6\]: the next dialog opens on the boxes kept.
    pub const OPEN_NEXT: u8 = 0x40;
    /// Bit 5 (`busy`, `page_changed`): the boxes slide.
    pub const SLIDING: u8 = 0x20;
    /// Bit 4 (`opening`, `going_back`): they slide in (else out).
    pub const OPENING: u8 = 0x10;
    /// Bit 3 \[P, Q-4b4-10; L3's meaning, Q-4dL3-6\]: "unattended in a special
    /// sequence", set at init; written by `func_800C082C` (the jigsaw game
    /// clears it around its result line and sets it after), read by the leaf.
    pub const RESULT_LINE_GUARD: u8 = 0x08;
    /// Bit 2 [L3's name, Q-4dL3-6; was `TALKER_QUERY`]: set while phase 6
    /// runs; read by `func_800C07F4` (three talkers test it).
    pub const ADVANCING: u8 = 0x04;
    /// Bits 1..0 \[L3, Q-4dL3-6\]: the substitution counter.
    pub const SUBSTITUTIONS: u8 = 0x03;
}

/// T22 \[fixed R-1.10\]. The slide's steps (`D_8011A7C0`, `s8[16]`), read from
/// the ROM by `bt_game`'s loader.
#[derive(Clone, Debug, PartialEq)]
pub struct DialogTables {
    pub slide_steps: [i8; 16],
}

/// The scripted dialog's value hook \[P2-58: Q-4dL8-10; R-hook\]: the three
/// words in, the value the line shows out (L8's jiggy count).
pub type ScriptDialogHook<W> = fn(&mut W, i32, i32, i32) -> i32;

/// The state trait \[fixed 4b F13\].
#[allow(clippy::too_many_arguments)]
pub trait DialogState: Sized {
    fn dialog(&self) -> &Dialog<Self>;
    fn dialog_mut(&mut self) -> &mut Dialog<Self>;
}

impl<W> Default for Dialog<W> {
    fn default() -> Self {
        Dialog {
            conversation: Conversation::default(),
            expression: 0,
            line_started: false,
            speaker: 0,
            hooks: DialogHooks::default(),
            queue: std::array::from_fn(|_| QueuedDialog::default()),
        }
    }
}

/// Up-calls into `subsystems::dialog` and its leaves (`exec`, `camera`,
/// the zoombox library's holder; 4b's F33 with the methods the plans add by
/// R-up and R-leaf). The first five methods are 4a's committed ones, the
/// next two the interface plan's, the rest `g4/dialog.md`'s additions and
/// the root's calls into its leaves (L3's names and types, P4-07).
#[allow(clippy::too_many_arguments)]
pub trait DialogWorld: Sized {
    /// Starts a dialog and answers the word the dialog system answers
    /// (`func_800C0534`). `camera_target` is `None` where the caller passes
    /// none (the original tests it for NULL; P2-57).
    fn start_dialog(
        &mut self,
        dialog: DialogId,
        options: u32,
        camera_target: Option<&Vec3>,
        owner: Option<MarkerId>,
        hooks: DialogHooks<Self>,
        argument: i16,
    ) -> u32;
    /// Whether a dialog runs (`func_800C0638`).
    fn dialog_active(&mut self) -> bool;
    /// The model of the dialog's speaker (`func_800D52F4`).
    fn dialog_speaker(&mut self) -> i32;
    /// The expression the dialog asks of its speaker, plus one; 0 for none
    /// (`func_800D52A4`).
    fn dialog_expression(&mut self) -> i32;
    /// Whether a line started in this frame (`func_800D5298`).
    fn dialog_line_started(&mut self) -> bool;
    /// `func_800C0438` \[fixed 4b\].
    fn update_dialog(&mut self);
    /// `func_800D5270` \[fixed 4b\].
    fn end_dialog_line(&mut self);
    // -- NEW: the root's other functions with a caller outside the unit
    /// `func_800C00BC`, `func_800C00E0`, `func_800C0130`.
    fn init_dialog(&mut self);
    fn free_dialog(&mut self);
    fn draw_dialog(&mut self, gfx: &mut DisplayList);
    /// `func_800C01A8` (5-0's demand): the dialog camera's shot.
    fn set_dialog_camera(&mut self, shot: i16, argument: i32);
    /// `func_800C04C8`: a scripted dialog (the paths' scripts): the dialog,
    /// three words and the value hook (P2-58: Q-4dL8-10).
    fn start_script_dialog(
        &mut self,
        dialog: i32,
        first: i32,
        second: i32,
        third: i32,
        hook: Option<ScriptDialogHook<Self>>,
    ) -> i32;
    /// `func_800C05B8`: `start_dialog` without the choice hook.
    fn start_dialog_without_choice(
        &mut self,
        dialog: i16,
        options: u32,
        camera_target: Option<&Vec3>,
        owner: Option<MarkerId>,
        on_close: Option<DialogHook<Self>>,
        on_page: Option<DialogHook<Self>>,
        argument: i16,
    ) -> i32;
    /// `func_800C064C`, `func_800C0658`, `func_800C06C4`, `func_800C0710`, `func_800C07F4`, `func_800C0850`.
    fn current_dialog(&mut self) -> i16;
    fn close_dialog(&mut self);
    fn next_dialog_page(&mut self);
    fn previous_dialog_page(&mut self);
    fn dialog_side_bit(&mut self) -> bool;
    fn clear_dialog_choice(&mut self);
    /// `func_800C082C` (the jigsaw game, wave 5).
    fn set_result_line_guard(&mut self, value: u32);
    /// `func_800D5250`.
    fn reset_dialog_line(&mut self);
    // -- NEW: the root's calls into its leaves (R-leaf; L3's names and types,
    // P4-07: Q-4dL3-8)
    /// `_gcdialogexec_entrypoint_0` (L3 F19): the request of `func_800C0534`.
    fn start_or_queue_dialog(&mut self, request: StartRequest<Self>) -> u32;
    /// `_1`, `_2`, `_3` (F20 to F22). The value hook: P2-58's form (L3 still
    /// declares `DialogChoiceHook`; `APPLY_A.md`, requests).
    fn start_next_queued_dialog(&mut self);
    fn close_conversation(&mut self);
    fn start_scripted_dialog(
        &mut self,
        text: i32,
        first: i32,
        second: i32,
        third: i32,
        value_hook: Option<ScriptDialogHook<Self>>,
    ) -> u32;
    /// `_5` (F12; no result: \[D\], nothing reads it), `_9` (F13): the forwards
    /// `func_800C01D8`, `func_800C0890` serve `zoombox_status_changed`.
    fn conversation_box_status(&mut self, portrait: Portrait, status: ZoomboxStatus);
    fn extra_box_status(&mut self, portrait: Portrait, status: ZoomboxStatus);
    /// `_6` (F11), `_7` (F4), `_8` (F23), `_10` (F26).
    fn enter_conversation_phase(&mut self, phase: ConversationPhase);
    fn reset_conversation(&mut self);
    fn next_conversation_line(&mut self);
    fn update_conversation_script(&mut self);
    /// `_gcdialogDll_entrypoint_0` (F28).
    fn init_conversation(&mut self);
    /// `_gcdialogcamera_entrypoint_10`.
    fn switch_dialog_shot(&mut self, code: ShotCode, flags: u32);
    /// L3's door for the conversation's boxes (P4-07: Q-4dL3-4):
    /// `func_800C0284` updates the side boxes and the extra box through it.
    fn update_conversation_zoombox(&mut self, which: ConversationBox);
    /// `_gczoombox_entrypoint_2` [NEW by `rest_dialog_a`, D-4b-5; owner 4d L3,
    /// whose `draw_zoombox` takes the box itself: the conversation's boxes are
    /// state of the dialog, so, as for `update_conversation_zoombox`, the
    /// world is asked for the box by its place]. Draws one of the conversation's
    /// boxes into `gfx`; `func_800C0130` asks for each box that is there.
    fn draw_conversation_zoombox(&mut self, which: ConversationBox, gfx: &mut DisplayList);
    /// `_gczoombox_entrypoint_38` [NEW by `rest_dialog_a`, D-4b-5; owner 4d L3,
    /// where it is `Zoombox::set_y` (a method of the record, P3-15). The
    /// door stays for the root: the box is state of the dialog and the oracle
    /// compares the call]. Stores the height of one of the conversation's
    /// boxes; `func_800C0308` slides each box that is there.
    fn set_conversation_zoombox_y(&mut self, which: ConversationBox, y: i16);
}

// ====================================================================== additions of `rest_dialog_a`

/// The id of a marker (`Marker +0x12 >> 1`, 15 bits): state of the marker the
/// owner points to, not a call (`g4/dialog.md` F91, 4b interface plan §5.5).
pub trait MarkerQuery {
    /// The marker's id, `0..=0x7FFF`.
    fn marker_id(&self, marker: MarkerId) -> i32;
}

/// The dialog's ROM table `D_8011A7C0`, which the world holds beside its state
/// (T22). A query trait of this plan only (`g4/dialog.md` §4: the plan's
/// signatures of [`slide_step`] and [`update_dialog`] name no place for it).
pub trait DialogTableSource {
    /// The slide's steps.
    fn dialog_tables(&self) -> &DialogTables;
}

/// F91 \[fixed\]. `func_800C0090`: whether `marker`'s id is `id` (`false` for
/// -1, whatever the marker holds).
#[doc(alias = "func_800C0090")]
pub fn owner_matches<W: MarkerQuery>(world: &mut W, marker: MarkerId, id: i32) -> bool {
    id != -1 && id == world.marker_id(marker)
}

/// F92 \[fixed\]. `func_800C00BC`: sets the conversation up through the leaf.
#[doc(alias = "func_800C00BC")]
pub fn init_dialog<W: DialogState + DialogWorld>(world: &mut W) {
    world.init_conversation();
}

/// F92 \[fixed\]. `func_800C00E0`: while a dialog runs, the music's duck 0 is
/// removed; then the conversation is closed and the leaf frees it, and `phase`
/// and `enabled` are cleared.
#[doc(alias = "func_800C00E0")]
pub fn free_dialog<W: DialogState + DialogWorld + MusicWorld>(world: &mut W) {
    if world.dialog().conversation.active() {
        world.remove_duck(0);
    }
    close_conversation(world);
    world.reset_conversation();
    let conversation = &mut world.dialog_mut().conversation;
    conversation.phase = ConversationPhase(0);
    conversation.enabled = 0;
}

/// F93 \[fixed\]. `func_800C0130`: draws each side's zoombox that is there,
/// then the extra one.
#[doc(alias = "func_800C0130")]
pub fn draw_dialog<W: DialogState + DialogWorld>(world: &mut W, gfx: &mut DisplayList) {
    for side in 0..2 {
        if world.dialog().conversation.zoomboxes[side].is_some() {
            world.draw_conversation_zoombox(ConversationBox::Side(side), gfx);
        }
    }
    if world.dialog().conversation.extra_zoombox.is_some() {
        world.draw_conversation_zoombox(ConversationBox::Extra, gfx);
    }
}

/// F94 \[fixed\]. `func_800C01A8`: the dialog camera's shot (the leaf's
/// `_gcdialogcamera_entrypoint_10`); the second word is the shot's flags as
/// they come. No result is read.
#[doc(alias = "func_800C01A8")]
pub fn set_dialog_camera<W: DialogWorld>(world: &mut W, shot: i16, argument: i32) {
    world.switch_dialog_shot(ShotCode(i32::from(shot)), argument as u32);
}

/// F94 \[fixed\]. `func_800C01D8`: the forward of `_gcdialogexec_entrypoint_5`
/// (a side box changed its status), which the zoombox's listener calls. The
/// original returns the leaf's word; nothing reads it.
#[doc(alias = "func_800C01D8")]
pub fn conversation_box_status<W: DialogWorld>(
    world: &mut W,
    portrait: Portrait,
    status: ZoomboxStatus,
) {
    world.conversation_box_status(portrait, status);
}

/// F94 \[fixed\]. `func_800C0658`: the forward of `_gcdialogexec_entrypoint_2`:
/// the leaf closes the conversation.
#[doc(alias = "func_800C0658")]
pub fn close_conversation<W: DialogWorld>(world: &mut W) {
    world.close_conversation();
}

/// F95 \[fixed\]. `func_800C0208`: the owner, when its marker still has the
/// id stored with it.
#[doc(alias = "func_800C0208")]
pub fn dialog_owner<W: DialogState + MarkerQuery>(world: &mut W) -> Option<MarkerId> {
    let conversation = &world.dialog().conversation;
    let (owner, id) = (conversation.owner?, conversation.owner_id);
    owner_matches(world, owner, id).then_some(owner)
}

impl Conversation {
    /// F96 \[fixed\]. `func_800C0258`: the line code of the side
    /// [`SECOND_SIDE`](ConversationFlags::SECOND_SIDE) picks, plus 12 (the
    /// code's portrait; 16 bits, wrapping).
    #[doc(alias = "func_800C0258")]
    pub fn text_line(&self) -> i16 {
        let side = usize::from(self.flags.0 & ConversationFlags::SECOND_SIDE != 0);
        self.line_codes[side].0.wrapping_add(12)
    }

    /// F98 \[fixed\]. `func_800C0638`: whether a dialog runs, that is,
    /// whether `current` is not -1 (the original adds one to the halfword and
    /// tests for 0).
    #[doc(alias = "func_800C0638")]
    pub fn active(&self) -> bool {
        self.current != -1
    }

    /// F98 \[fixed\]. `func_800C064C`: the running dialog as it is stored,
    /// -1 for none.
    #[doc(alias = "func_800C064C")]
    pub fn current(&self) -> i16 {
        self.current
    }

    /// F99 \[fixed\]. `func_800C06C4`: while a dialog runs, the boxes slide:
    /// [`SLIDING`](ConversationFlags::SLIDING) set,
    /// [`OPENING`](ConversationFlags::OPENING) clear (they slide out) and the
    /// step one further (8 bits, wrapping).
    #[doc(alias = "func_800C06C4")]
    pub fn next_page(&mut self) {
        if self.active() {
            self.flags.0 =
                (self.flags.0 | ConversationFlags::SLIDING) & !ConversationFlags::OPENING;
            self.slide_step = self.slide_step.wrapping_add(1);
        }
    }
}

/// F97a \[fixed\]. `func_800C0308`: the two side boxes slide one step. The step
/// moves first (by one in 8 bits: up while the boxes open, down while they
/// close) and the table gives the distance: the first box's `box_y` loses it
/// and the second's gains it while opening, the other way round while closing.
/// Each box that is there gets its `box_y` (16 bits, wrapping). At the step 12
/// (opening) or 0 (closing) [`SLIDING`](ConversationFlags::SLIDING) is cleared.
///
/// # Panics
///
/// When the step, after it moved, is not an index of the 16-entry table: the
/// original reads the bytes beside the table (glitch candidate: paging moves
/// the step without bounds, `next_page`).
#[doc(alias = "func_800C0308")]
pub fn slide_step<W: DialogState + DialogWorld + DialogTableSource>(world: &mut W) {
    let steps = world.dialog_tables().slide_steps;
    let conversation = &mut world.dialog_mut().conversation;
    let opening = conversation.flags.0 & ConversationFlags::OPENING != 0;
    let step = if opening {
        conversation.slide_step.wrapping_add(1)
    } else {
        conversation.slide_step.wrapping_sub(1)
    };
    conversation.slide_step = step;
    let Some(&distance) = usize::try_from(step)
        .ok()
        .and_then(|index| steps.get(index))
    else {
        panic!(
            "dialog slide step {step} is outside the 16-entry table: the original reads beside it (glitch candidate)"
        );
    };
    let distance = i16::from(distance);
    for side in 0..2 {
        let conversation = &mut world.dialog_mut().conversation;
        if conversation.zoomboxes[side].is_none() {
            continue;
        }
        let y = conversation.box_y[side];
        let y = if (side == 0) == opening {
            y.wrapping_sub(distance)
        } else {
            y.wrapping_add(distance)
        };
        conversation.box_y[side] = y;
        world.set_conversation_zoombox_y(ConversationBox::Side(side), y);
    }
    let end = if opening { 12 } else { 0 };
    if step == end {
        world.dialog_mut().conversation.flags.0 &= !ConversationFlags::SLIDING;
    }
}

/// F97 \[fixed\]. `func_800C0284`: the conversation's frame: the leaf's frame
/// when a phase runs, then the frame of each side box that is there and of the
/// extra box (the leaf may have freed one: each is asked for after it).
#[doc(alias = "func_800C0284")]
pub fn update_conversation<W: DialogState + DialogWorld>(world: &mut W) {
    if world.dialog().conversation.phase != ConversationPhase(0) {
        world.update_conversation_script();
    }
    for side in 0..2 {
        if world.dialog().conversation.zoomboxes[side].is_some() {
            world.update_conversation_zoombox(ConversationBox::Side(side));
        }
    }
    if world.dialog().conversation.extra_zoombox.is_some() {
        world.update_conversation_zoombox(ConversationBox::Extra);
    }
}

/// F97 \[fixed\]. `func_800C0438`: the dialog's frame: a slide step while
/// [`SLIDING`](ConversationFlags::SLIDING) is set; then, when the game runs
/// and nothing slides (asked again: the step may have ended it), the next
/// queued dialog if none runs and the queue's high nibble is not 0, else the
/// conversation's frame.
#[doc(alias = "func_800C0438")]
pub fn update_dialog<W: DialogState + DialogWorld + SessionWorld + DialogTableSource>(
    world: &mut W,
) {
    fn sliding<W: DialogState>(world: &W) -> bool {
        world.dialog().conversation.flags.0 & ConversationFlags::SLIDING != 0
    }
    if sliding(world) {
        slide_step(world);
    }
    if world.game_running() && !sliding(world) {
        let conversation = &world.dialog().conversation;
        if !conversation.active() && conversation.queue.0 >> 4 > 0 {
            world.start_next_queued_dialog();
        } else {
            update_conversation(world);
        }
    }
}

/// F101 \[fixed\]. `func_800C04C8`: a scripted dialog (the paths' scripts) while
/// dialogs may start (`enabled` not 0), else 0. The leaf's word is handed out
/// as the `int` the original returns.
#[doc(alias = "func_800C04C8")]
pub fn start_script_dialog<W: DialogState + DialogWorld>(
    world: &mut W,
    dialog: i32,
    first: i32,
    second: i32,
    third: i32,
    hook: Option<ScriptDialogHook<W>>,
) -> i32 {
    if world.dialog().conversation.enabled == 0 {
        return 0;
    }
    world.start_scripted_dialog(dialog, first, second, third, hook) as i32
}

/// F102 \[fixed\]. `func_800C067C`: ends the dialog `id` (the leaf enters the
/// phase 6) if it is the one that runs; `true` then.
#[doc(alias = "func_800C067C")]
pub fn end_dialog_if<W: DialogState + DialogWorld>(world: &mut W, id: i32) -> bool {
    if i32::from(world.dialog().conversation.current()) != id {
        return false;
    }
    world.enter_conversation_phase(ConversationPhase(6));
    true
}

impl<W> Dialog<W> {
    /// F104 \[fixed\]. `func_800D5250` (which calls `func_800D52B0`): no
    /// expression, no line started, no speaker (-1).
    #[doc(alias = "func_800D5250")]
    #[doc(alias = "func_800D52B0")]
    pub fn reset_line(&mut self) {
        self.expression = 0;
        self.line_started = false;
        self.speaker = -1;
    }
}

// ====================================================================== additions of `rest_dialog_b`

/// F101 \[fixed\]. `func_800C0534`: hands the request to the leaf while
/// dialogs may start (`enabled` not 0), else 0; the leaf's word as it is.
/// `argument` is the portrait (the low halfword of the original's last word).
///
/// # Panics
///
/// When `options` does not fit 16 bits: the leaf keeps the options in a
/// halfword (4d L3's `StartOptions`, fixed), so the port does not cut the word
/// silently (narrowed domain: the options are the leaf's flag bits, 0x1 to 0x400).
#[doc(alias = "func_800C0534")]
pub fn start_dialog<W: DialogState + DialogWorld>(
    world: &mut W,
    dialog: DialogId,
    options: u32,
    camera_target: Option<&Vec3>,
    owner: Option<MarkerId>,
    hooks: DialogHooks<W>,
    argument: i16,
) -> u32 {
    if world.dialog().conversation.enabled == 0 {
        return 0;
    }
    let options = u16::try_from(options).unwrap_or_else(|_| {
        panic!("dialog start options {options:#x} do not fit the leaf's halfword (narrowed domain)")
    });
    world.start_or_queue_dialog(StartRequest {
        dialog: dialog.0 as i32,
        options: StartOptions(options),
        camera_target: camera_target.copied(),
        owner,
        hooks,
        portrait: argument,
    })
}

/// F101 \[fixed\]. `func_800C05B8`: as [`start_dialog`] without the choice
/// hook. The dialog is the caller's whole register (the original's parameter
/// is declared `s16` but the function reads its stack slot back as a word),
/// the portrait the low halfword of `argument`'s word.
///
/// # Panics
///
/// As [`start_dialog`], for `options`.
#[doc(alias = "func_800C05B8")]
#[allow(clippy::too_many_arguments)] // the original's seven words and the world
pub fn start_dialog_without_choice<W: DialogState + DialogWorld>(
    world: &mut W,
    dialog: i32,
    options: u32,
    camera_target: Option<&Vec3>,
    owner: Option<MarkerId>,
    on_close: Option<DialogHook<W>>,
    on_page: Option<DialogHook<W>>,
    argument: i16,
) -> i32 {
    let hooks = DialogHooks {
        on_close,
        on_page,
        on_choice: None,
    };
    start_dialog(
        world,
        DialogId(dialog as u32),
        options,
        camera_target,
        owner,
        hooks,
        argument,
    ) as i32
}

/// F94 \[fixed\]. `func_800C0808`: the forward of
/// `_gcdialogexec_entrypoint_8` (the next line), which the leaf's own callers
/// use.
#[doc(alias = "func_800C0808")]
pub fn next_conversation_line<W: DialogWorld>(world: &mut W) {
    world.next_conversation_line();
}

/// F94 \[fixed\]. `func_800C0890`: the forward of
/// `_gcdialogexec_entrypoint_9` (the extra box changed its status). The
/// original returns the leaf's word; nothing reads it.
#[doc(alias = "func_800C0890")]
pub fn extra_box_status<W: DialogWorld>(world: &mut W, portrait: Portrait, status: ZoomboxStatus) {
    world.extra_box_status(portrait, status);
}

/// F103 \[fixed\]. `func_800C0850`: clears the choice bits (7 and 6) of both
/// sides' flags, then the leaf enters the phase 6.
#[doc(alias = "func_800C0850")]
pub fn clear_dialog_choice<W: DialogState + DialogWorld>(world: &mut W) {
    for side in &mut world.dialog_mut().conversation.sides {
        side.0 &= !0xC0;
    }
    world.enter_conversation_phase(ConversationPhase(6));
}

impl Conversation {
    /// F99 \[fixed\]. `func_800C0710`: while a dialog runs, the boxes slide
    /// back: [`SLIDING`](ConversationFlags::SLIDING) and
    /// [`OPENING`](ConversationFlags::OPENING) set (they slide in) and the
    /// step one less (8 bits, wrapping).
    #[doc(alias = "func_800C0710")]
    pub fn previous_page(&mut self) {
        if self.active() {
            self.flags.0 |= ConversationFlags::SLIDING | ConversationFlags::OPENING;
            self.slide_step = self.slide_step.wrapping_sub(1);
        }
    }

    /// F100 \[fixed\]. `func_800C07F4`: bit 2
    /// ([`ADVANCING`](ConversationFlags::ADVANCING)) of the flags byte.
    #[doc(alias = "func_800C07F4")]
    pub fn side_bit(&self) -> bool {
        self.flags.0 & ConversationFlags::ADVANCING != 0
    }

    /// F100 \[fixed\]. `func_800C082C`: bit 3
    /// ([`RESULT_LINE_GUARD`](ConversationFlags::RESULT_LINE_GUARD)) becomes
    /// bit 0 of `value`.
    #[doc(alias = "func_800C082C")]
    pub fn set_side_flag(&mut self, value: u32) {
        let bit = if value & 1 != 0 {
            ConversationFlags::RESULT_LINE_GUARD
        } else {
            0
        };
        self.flags.0 = (self.flags.0 & !ConversationFlags::RESULT_LINE_GUARD) | bit;
    }
}

impl<W> Dialog<W> {
    /// F105 \[fixed\]. `func_800D5270`: the line ended (no line started).
    #[doc(alias = "func_800D5270")]
    pub fn end_line(&mut self) {
        self.line_started = false;
    }

    /// F106 \[fixed\]. `func_800D527C`: a line with the expression `id`
    /// starts: the expression is the id's low byte plus one (8 bits) and the
    /// line is started.
    #[doc(alias = "func_800D527C")]
    pub fn start_line(&mut self, id: i32) {
        self.expression = (id as u8).wrapping_add(1);
        self.line_started = true;
    }

    /// F107 \[fixed\]. `func_800D5298`: whether a line started.
    #[doc(alias = "func_800D5298")]
    pub fn line_started(&self) -> bool {
        self.line_started
    }

    /// F107 \[fixed\]. `func_800D52A4`: the expression plus one, 0 for none.
    #[doc(alias = "func_800D52A4")]
    pub fn expression(&self) -> i32 {
        i32::from(self.expression)
    }

    /// F107 \[fixed\]. `func_800D52F4`: the speaker, -1 for none (the halfword
    /// sign-extended).
    #[doc(alias = "func_800D52F4")]
    pub fn speaker(&self) -> i32 {
        i32::from(self.speaker)
    }

    /// F108 \[fixed\]. `func_800D52CC`: the line state is reset (which also
    /// stores -1 for the speaker), then the speaker is stored.
    #[doc(alias = "func_800D52CC")]
    pub fn set_speaker(&mut self, speaker: i16) {
        self.reset_line();
        self.speaker = speaker;
    }
}

// ---------------------------------------------------------------- the player's dialog (`ba/dialog.c`)

/// The player of a marker (the marker's halfword at +0x1A, bits 15 to 5):
/// state of the marker, not a call (`g4/dialog.md` F109, 4b interface plan
/// §5.5).
pub trait MarkerPlayer {
    /// The slot the marker belongs to.
    fn marker_player(&self, marker: MarkerId) -> PlayerSlot;
}

/// F109 \[fixed\]. `badialog_entrypoint_0`: the close hook of a dialog the
/// player started: the owner marker's player gets the two words and the
/// interrupt 0x81. The original returns nothing it defines.
///
/// # Panics
///
/// When the dialog has no owner: the original reads the halfword at address
/// 0x1A (glitch candidate; the hook is installed together with the player's
/// own marker as the owner, which a player without a marker lacks).
///
/// The three hooks are never inlined: a dialog stores them as function
/// pointers, and a tiny generic function inlined into a codegen unit may
/// exist in several copies whose addresses differ.
#[doc(alias = "_badialog_entrypoint_0")]
#[doc(alias = "badialog_entrypoint_0")]
#[inline(never)]
pub fn player_dialog_closed<W: PlayerWorld + MarkerPlayer>(
    world: &mut W,
    owner: Option<MarkerId>,
    first: i32,
    second: i32,
) {
    let Some(owner) = owner else {
        panic!(
            "the player's close hook of a dialog without an owner reads beside the marker (glitch candidate)"
        );
    };
    let player = world.marker_player(owner);
    world.set_dialog_value_a(player, first);
    world.set_dialog_value_b(player, second);
    world.interrupt_player(player, 0x81);
}

/// F110 \[fixed\]. `badialog_entrypoint_1`: the page hook; it does nothing.
#[doc(alias = "_badialog_entrypoint_1")]
#[doc(alias = "badialog_entrypoint_1")]
#[inline(never)]
pub fn player_dialog_page<W>(_world: &mut W, _owner: Option<MarkerId>, _first: i32, _second: i32) {}

/// F110 \[fixed\]. `badialog_entrypoint_2`: the choice hook; it answers 0.
#[doc(alias = "_badialog_entrypoint_2")]
#[doc(alias = "badialog_entrypoint_2")]
#[inline(never)]
pub fn player_dialog_choice<W>(
    _world: &mut W,
    _owner: Option<MarkerId>,
    _first: i32,
    _second: i32,
) -> i32 {
    0
}

/// F111 \[fixed\]. `badialog_entrypoint_3`: starts a dialog at the player,
/// the camera on the player's position, the player's marker as the owner and
/// the three hooks above, with the portrait argument 0. The word is the
/// dialog system's (the original has no `return`: its value is the call's).
#[doc(alias = "_badialog_entrypoint_3")]
#[doc(alias = "badialog_entrypoint_3")]
pub fn start_player_dialog<W: PlayerWorld + DialogWorld + MarkerPlayer>(
    world: &mut W,
    player: PlayerSlot,
    dialog: DialogId,
    options: u32,
) -> u32 {
    let position = world.player_own_position(player);
    let owner = world.player_marker(player);
    let hooks = DialogHooks {
        on_close: Some(player_dialog_closed::<W> as DialogHook<W>),
        on_page: Some(player_dialog_page::<W> as DialogHook<W>),
        on_choice: Some(player_dialog_choice::<W> as DialogChoiceHook<W>),
    };
    world.start_dialog(dialog, options, Some(&position), owner, hooks, 0)
}

/// F112 \[fixed\]. `badialog_entrypoint_4`: as [`start_player_dialog`], once
/// per game flag: nothing happens while the flag is set; when the dialog
/// started, the flag is stored 1. The answer is the flag afterwards.
#[doc(alias = "_badialog_entrypoint_4")]
#[doc(alias = "badialog_entrypoint_4")]
pub fn start_player_dialog_once<W: PlayerWorld + DialogWorld + MarkerPlayer + ProgressWorld>(
    world: &mut W,
    player: PlayerSlot,
    dialog: DialogId,
    options: u32,
    flag: GameFlag,
) -> bool {
    if world.progress_flag(flag) {
        return false;
    }
    if start_player_dialog(world, player, dialog, options) != 0 {
        world.store_progress_flag(flag, 1);
    }
    world.progress_flag(flag)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world that logs the calls the functions make, and nothing else.
    struct World {
        dialog: Dialog<World>,
        tables: DialogTables,
        running: bool,
        /// The marker ids of `MarkerId(0)` and `MarkerId(1)`.
        marker_ids: [i32; 2],
        log: Vec<String>,
        /// The requests the leaf got.
        requests: Vec<StartRequest<World>>,
        /// The player of a marker, for the player's hooks.
        marker_player: PlayerSlot,
        /// The player's marker, or none.
        player_marker: Option<MarkerId>,
        /// The progress flag's answers, in order (the last repeats).
        flag_answers: Vec<bool>,
    }

    impl World {
        fn new() -> World {
            let mut steps = [0; 16];
            for (i, step) in steps.iter_mut().enumerate() {
                *step = i as i8 * 3 - 5;
            }
            World {
                dialog: Dialog::default(),
                tables: DialogTables { slide_steps: steps },
                running: true,
                marker_ids: [7, 9],
                log: Vec::new(),
                requests: Vec::new(),
                marker_player: PlayerSlot(3),
                player_marker: Some(MarkerId(1)),
                flag_answers: vec![false],
            }
        }

        fn conversation(&mut self) -> &mut Conversation {
            &mut self.dialog.conversation
        }

        fn take_log(&mut self) -> Vec<String> {
            std::mem::take(&mut self.log)
        }
    }

    macro_rules! unreached {
        ($($name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)?;)*) => {$(
            #[allow(unused_variables)]
            fn $name(&mut self $(, $arg: $ty)*) $(-> $ret)? {
                unreachable!(concat!(stringify!($name), " is not called by the unit tests"))
            }
        )*};
    }

    impl DialogState for World {
        fn dialog(&self) -> &Dialog<World> {
            &self.dialog
        }
        fn dialog_mut(&mut self) -> &mut Dialog<World> {
            &mut self.dialog
        }
    }

    impl DialogTableSource for World {
        fn dialog_tables(&self) -> &DialogTables {
            &self.tables
        }
    }

    impl MarkerQuery for World {
        fn marker_id(&self, marker: MarkerId) -> i32 {
            self.marker_ids[usize::from(marker.0)]
        }
    }

    impl SessionWorld for World {
        #[allow(unused_variables)]
        fn set_status_map(&mut self, map: crate::world::manager::MapId) {
            unreachable!("SessionWorld::set_status_map is not called by this test world")
        }
        fn return_to_replay_menu(&mut self) {
            unreachable!("SessionWorld::return_to_replay_menu is not called by this test world")
        }
        fn game_running(&mut self) -> bool {
            self.log.push("game_running".into());
            self.running
        }
        unreached! {
            in_special_sequence() -> bool;
            special_sequence() -> u8;
            in_story_mode() -> bool;
            in_replay_mode() -> bool;
            replay_entry_unlocked(entry: i32) -> bool;
            population_suppressed() -> bool;
            in_multiplayer() -> bool;
            game_mode() -> i16;
            player_count() -> i32;
            end_special_sequence();
            game_sub_mode() -> i16;
        }
        fn free_game(&mut self) {
            unreachable!("free_game is not called by dialog")
        }
        fn set_game_mode(&mut self, _: i16, _: i32) {
            unreachable!("set_game_mode is not called by dialog")
        }
        fn init_game(&mut self, _: bool) {
            unreachable!("init_game is not called by dialog")
        }
    }

    impl MusicWorld for World {
        #[allow(unused_variables)]
        fn fade_track(&mut self, track: i32, volume: i32, step: i32) {
            unreachable!("MusicWorld::fade_track is not called by this test world")
        }
        #[allow(unused_variables)]
        fn start_track_at(&mut self, track: i32, volume: i32) {
            unreachable!("MusicWorld::start_track_at is not called by this test world")
        }
        fn remove_duck(&mut self, request: u32) {
            self.log.push(format!("remove_duck {request}"));
        }
        unreached! {
            start_track(track: i32);
            start_track_if_free(track: i32);
            stop_theme();
            switch_level_theme(new_map: i32);
        }
        fn set_theme_volume_enabled(&mut self, _: bool) {
            unreachable!("set_theme_volume_enabled is not called by dialog")
        }
        fn update_music(&mut self) {
            unreachable!("update_music is not called by dialog")
        }
        fn set_default_pair(&mut self, _: bool, _: f32) {
            unreachable!("set_default_pair is not called by dialog")
        }
        fn preload_level_theme(&mut self, _: crate::world::manager::MapId) {
            unreachable!("preload_level_theme is not called by dialog")
        }
        fn set_theme_volume(&mut self, _: f32) {
            unreachable!("set_theme_volume is not called by dialog")
        }
        fn stop_track(&mut self, _: i32) {
            unreachable!("stop_track is not called by dialog")
        }
        fn set_track_tempo(&mut self, _: i32, _: i32) {
            unreachable!("set_track_tempo is not called by dialog")
        }
    }

    impl DialogWorld for World {
        fn init_conversation(&mut self) {
            self.log.push("init_conversation".into());
        }
        fn reset_conversation(&mut self) {
            self.log.push("reset_conversation".into());
        }
        fn close_conversation(&mut self) {
            self.log.push("close_conversation".into());
        }
        fn draw_conversation_zoombox(&mut self, which: ConversationBox, _gfx: &mut DisplayList) {
            self.log.push(format!("draw {which:?}"));
        }
        fn set_conversation_zoombox_y(&mut self, which: ConversationBox, y: i16) {
            self.log.push(format!("set_y {which:?} {y}"));
        }
        fn update_conversation_zoombox(&mut self, which: ConversationBox) {
            self.log.push(format!("update {which:?}"));
        }
        fn update_conversation_script(&mut self) {
            self.log.push("update_conversation_script".into());
        }
        fn start_next_queued_dialog(&mut self) {
            self.log.push("start_next_queued_dialog".into());
        }
        fn start_scripted_dialog(
            &mut self,
            text: i32,
            first: i32,
            second: i32,
            third: i32,
            value_hook: Option<ScriptDialogHook<Self>>,
        ) -> u32 {
            let hook = value_hook.map(|hook| hook(self, 1, 2, 3));
            self.log
                .push(format!("scripted {text} {first} {second} {third} {hook:?}"));
            0xFFFF_FFF0
        }
        fn enter_conversation_phase(&mut self, phase: ConversationPhase) {
            self.log.push(format!("phase {}", phase.0));
        }
        fn switch_dialog_shot(&mut self, code: ShotCode, flags: u32) {
            self.log.push(format!("shot {} {flags}", code.0));
        }
        fn conversation_box_status(&mut self, portrait: Portrait, status: ZoomboxStatus) {
            self.log.push(format!("status {} {}", portrait.0, status.0));
        }
        fn extra_box_status(&mut self, portrait: Portrait, status: ZoomboxStatus) {
            self.log
                .push(format!("extra status {} {}", portrait.0, status.0));
        }
        fn next_conversation_line(&mut self) {
            self.log.push("next_conversation_line".into());
        }
        fn start_or_queue_dialog(&mut self, request: StartRequest<Self>) -> u32 {
            self.log.push("start_or_queue_dialog".into());
            self.requests.push(request);
            0xFFFF_FFF1
        }
        fn start_dialog(
            &mut self,
            dialog: DialogId,
            options: u32,
            camera_target: Option<&Vec3>,
            owner: Option<MarkerId>,
            hooks: DialogHooks<Self>,
            argument: i16,
        ) -> u32 {
            self.log.push(format!(
                "start_dialog {} {options} {camera_target:?} {owner:?} {} {} {} {argument}",
                dialog.0,
                hooks.on_close.is_some_and(|hook| std::ptr::fn_addr_eq(
                    hook,
                    player_dialog_closed::<World> as DialogHook<World>
                )),
                hooks.on_page.is_some_and(|hook| std::ptr::fn_addr_eq(
                    hook,
                    player_dialog_page::<World> as DialogHook<World>
                )),
                hooks.on_choice.is_some_and(|hook| std::ptr::fn_addr_eq(
                    hook,
                    player_dialog_choice::<World> as DialogChoiceHook<World>
                )),
            ));
            u32::from(self.flag_answers.len() != 1)
        }
        unreached! {
            dialog_active() -> bool;
            dialog_speaker() -> i32;
            dialog_expression() -> i32;
            dialog_line_started() -> bool;
            update_dialog();
            end_dialog_line();
            init_dialog();
            free_dialog();
            draw_dialog(gfx: &mut DisplayList);
            set_dialog_camera(shot: i16, argument: i32);
            start_script_dialog(dialog: i32, first: i32, second: i32, third: i32, hook: Option<ScriptDialogHook<Self>>) -> i32;
            start_dialog_without_choice(dialog: i16, options: u32, camera_target: Option<&Vec3>, owner: Option<MarkerId>, on_close: Option<DialogHook<Self>>, on_page: Option<DialogHook<Self>>, argument: i16) -> i32;
            current_dialog() -> i16;
            close_dialog();
            next_dialog_page();
            previous_dialog_page();
            dialog_side_bit() -> bool;
            clear_dialog_choice();
            set_result_line_guard(value: u32);
            reset_dialog_line();
        }
    }

    impl MarkerPlayer for World {
        fn marker_player(&self, _: MarkerId) -> PlayerSlot {
            self.marker_player
        }
    }

    impl PlayerWorld for World {
        unreached! {
            main_player() -> PlayerSlot;
            player_position() -> Vec3;
            player_position_of(slot: PlayerSlot) -> Vec3;
            main_player_present() -> i32;
            main_player_noticeable() -> i32;
            main_player_transformation() -> i32;
            main_player_movement_class() -> i32;
            player_point(point: i32) -> Vec3;
            slot_count() -> i32;
            is_present(slot: PlayerSlot) -> bool;
            hit_sphere_count(slot: PlayerSlot) -> i32;
            hit_sphere(slot: PlayerSlot, index: i32) -> (Vec3, f32);
            main_player_hit_sphere() -> (Vec3, f32);
            anchor_position(slot: PlayerSlot, anchor: i32) -> Vec3;
            has_transformation_in(slot: PlayerSlot, transformations: u32) -> bool;
            add_aim_offset(slot: PlayerSlot, point: &mut Vec3) -> f32;
            can_interact(slot: PlayerSlot) -> bool;
            can_talk(slot: PlayerSlot, transformations: u32, classes: u32) -> bool;
            can_talk_on_button(slot: PlayerSlot, transformations: u32, classes: u32) -> i32;
            yaw_of(slot: PlayerSlot) -> f32;
            cancel_talk(slot: PlayerSlot);
            attack_on(slot: PlayerSlot, target: MarkerId) -> i32;
            standing_on(slot: PlayerSlot) -> Option<MarkerId>;
            set_control_lock(slot: PlayerSlot, mode: i32);
            set_control_lock_with(slot: PlayerSlot, mode: i32, argument: i32);
            force_state(slot: PlayerSlot, state: i32);
            place(slot: PlayerSlot, position: &Vec3);
            set_rotation(slot: PlayerSlot, rotation: &Vec3);
            move_to(slot: PlayerSlot, position: &Vec3);
            camera_of(slot: PlayerSlot) -> Option<crate::subsystems::camera::CameraRef>;
            eggs_have_owners() -> bool;
            egg_owner(egg: MarkerId) -> PlayerSlot;
            offers_item(position: &Vec3, radius: f32, item: i32, receiver: MarkerId) -> bool;
            held_item() -> i32;
            held_item_marker() -> Option<MarkerId>;
            held_item_ready() -> bool;
            hand_over_to(position: &Vec3);
            set_input_frozen(frozen: bool);
            init_taxi_pack();
            free_taxi_pack();
            slot_in_use(slot: PlayerSlot) -> bool;
            party_mode() -> u8;
            character_is_parked(character: i32) -> bool;
            player_transformation(slot: PlayerSlot) -> i32;
            player_roll_kinds(slot: PlayerSlot) -> (i32, i32);
            set_appearance_camera_switch(slot: PlayerSlot, on: bool);
            appearance_heading(slot: PlayerSlot) -> Option<f32>;
            aim_offset(slot: PlayerSlot) -> (Vec3, f32);
            pitch_of(slot: PlayerSlot) -> f32;
            stick_angle_of(slot: PlayerSlot) -> f32;
            stick_distance_of(slot: PlayerSlot) -> f32;
            control_lock_of(slot: PlayerSlot) -> i32;
            player_velocity(slot: PlayerSlot) -> Vec3;
            ideal_yaw_of(slot: PlayerSlot) -> f32;
            size_factor(slot: PlayerSlot) -> f32;
            climb_bottom_of(slot: PlayerSlot) -> Vec3;
            model_to_world(slot: PlayerSlot, vector: &Vec3) -> Vec3;
            player_facing_of(slot: PlayerSlot) -> Vec3;
            is_drawn(slot: PlayerSlot) -> bool;
            model_shown_in_own_view(slot: PlayerSlot) -> i32;
            health(transformation: i32) -> u8;
            max_health(transformation: i32) -> u8;
            refill_health_on_change(from: i32, to: i32);
            init_health();
            health_display_style(transformation: i32) -> u8;
            starting_transformation() -> i32;
            party_swapped_on_entry() -> bool;
            swap_running() -> bool;
            show_air_meter(show: bool);
            extent_box(slot: PlayerSlot) -> (Vec3, Vec3);
            next_position(slot: PlayerSlot) -> Vec3;
            extent(slot: PlayerSlot) -> crate::actors::player::PlayerExtent;
            sphere_extent(slot: PlayerSlot) -> (f32, f32);
            state_lacks_trait_200000(slot: PlayerSlot) -> bool;
            first_hit_sphere(slot: PlayerSlot) -> (Vec3, f32);
        }
        fn player_marker(&mut self, slot: PlayerSlot) -> Option<MarkerId> {
            self.log.push(format!("player_marker {}", slot.0));
            self.player_marker
        }
        fn set_dialog_value_a(&mut self, slot: PlayerSlot, value: i32) {
            self.log.push(format!("value_a {} {value}", slot.0));
        }
        fn set_dialog_value_b(&mut self, slot: PlayerSlot, value: i32) {
            self.log.push(format!("value_b {} {value}", slot.0));
        }
        fn interrupt_player(&mut self, slot: PlayerSlot, interrupt: u32) {
            self.log
                .push(format!("interrupt {} {interrupt:#x}", slot.0));
        }
        fn player_own_position(&mut self, slot: PlayerSlot) -> Vec3 {
            self.log.push(format!("position {}", slot.0));
            Vec3::new(1.0, 2.0, 3.0)
        }
        fn input_frozen(&mut self, _: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("input_frozen is not called by dialog")
        }
        fn model_point(
            &mut self,
            _: crate::actors::player::PlayerSlot,
            _: i32,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!("model_point is not called by dialog")
        }
        fn is_locked(&mut self, _: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("is_locked is not called by dialog")
        }
        fn push_out_of_cylinder(
            &mut self,
            _: crate::actors::player::PlayerSlot,
            _: &bt_core::math::vec3::Vec3,
            _: f32,
            _: f32,
            _: f32,
        ) {
            unreachable!("push_out_of_cylinder is not called by dialog")
        }
        fn push_out_of_sphere(
            &mut self,
            _: crate::actors::player::PlayerSlot,
            _: &bt_core::math::vec3::Vec3,
            _: f32,
            _: f32,
        ) {
            unreachable!("push_out_of_sphere is not called by dialog")
        }
        fn push_main_player_out_of_sphere(
            &mut self,
            _: &bt_core::math::vec3::Vec3,
            _: f32,
            _: f32,
        ) {
            unreachable!("push_main_player_out_of_sphere is not called by dialog")
        }
        fn can_be_interrupted(&mut self, _: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("can_be_interrupted is not called by dialog")
        }
        fn is_walking_as_drone(&mut self, _: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("is_walking_as_drone is not called by dialog")
        }
        fn collision_point(&mut self, _: crate::actors::player::PlayerSlot) -> (Vec3, f32) {
            unreachable!("collision_point is not called by dialog")
        }
        fn is_not_drone(&mut self, _: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("is_not_drone is not called by dialog")
        }
        fn player_own_yaw(&mut self, _: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!("player_own_yaw is not called by dialog")
        }
        fn water_found(&mut self, _: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("water_found is not called by dialog")
        }
        fn change_health(&mut self, _: crate::actors::player::PlayerSlot, _: i32) {
            unreachable!("change_health is not called by dialog")
        }
        fn water_height(&mut self, _: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!("water_height is not called by dialog")
        }
        fn water_flags(&mut self, _: crate::actors::player::PlayerSlot) -> u32 {
            unreachable!("water_flags is not called by dialog")
        }
        fn is_stable(&mut self, _: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("is_stable is not called by dialog")
        }
        fn floor_normal_of(
            &mut self,
            _: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!("floor_normal_of is not called by dialog")
        }
        fn park_member(&mut self, _: crate::actors::player::PlayerSlot) {
            unreachable!("park_member is not called by dialog")
        }
        fn send_interrupt_with_word(
            &mut self,
            _: crate::actors::player::PlayerSlot,
            _: u32,
            _: i32,
        ) -> i32 {
            unreachable!("send_interrupt_with_word is not called by dialog")
        }
        fn follower_transformation(&mut self) -> i32 {
            unreachable!("follower_transformation is not called by dialog")
        }
        fn controlled_member(&mut self) -> i32 {
            unreachable!("controlled_member is not called by dialog")
        }
        fn set_main_player_control_lock(&mut self, _: i32) {
            unreachable!("set_main_player_control_lock is not called by dialog")
        }
        fn unpark_member(&mut self, _: i32) {
            unreachable!("unpark_member is not called by dialog")
        }
        fn parked_map(&mut self, _: i32) -> i16 {
            unreachable!("parked_map is not called by dialog")
        }
        fn set_member_controlled(&mut self, _: i32, _: i32) {
            unreachable!("set_member_controlled is not called by dialog")
        }
        fn player_camera_blocks(
            &mut self,
            _: crate::actors::player::PlayerSlot,
        ) -> (
            crate::subsystems::camera::region_tracker::RegionTracker,
            crate::subsystems::camera::player_control::PlayerCameraControl,
        ) {
            unreachable!("player_camera_blocks is not called by dialog")
        }
        fn store_player_camera_control(
            &mut self,
            _: crate::actors::player::PlayerSlot,
            _: crate::subsystems::camera::player_control::PlayerCameraControl,
        ) {
            unreachable!("store_player_camera_control is not called by dialog")
        }
        fn interrupt_58_at(
            &mut self,
            _: &bt_core::math::vec3::ShortVec3,
            _: crate::actors::framework::markers::MarkerId,
        ) {
            unreachable!("interrupt_58_at is not called by dialog")
        }
        fn main_player_camera(&mut self) -> Option<crate::subsystems::camera::CameraRef> {
            unreachable!("main_player_camera is not called by dialog")
        }
        #[allow(unused_variables)]
        fn is_controlled(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("PlayerWorld::is_controlled is not called by dialog")
        }
        #[allow(unused_variables)]
        fn water_byte_1(&mut self, slot: crate::actors::player::PlayerSlot) -> u8 {
            unreachable!("PlayerWorld::water_byte_1 is not called by dialog")
        }
        #[allow(unused_variables)]
        fn movement_class(&mut self, slot: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!("PlayerWorld::movement_class is not called by dialog")
        }
        #[allow(unused_variables)]
        fn medium_class(&mut self, slot: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!("PlayerWorld::medium_class is not called by dialog")
        }
        #[allow(unused_variables)]
        fn current_state(&mut self, slot: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!("PlayerWorld::current_state is not called by dialog")
        }
        #[allow(unused_variables)]
        fn state_has(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            state: i32,
            traits: u32,
        ) -> bool {
            unreachable!("PlayerWorld::state_has is not called by dialog")
        }
        #[allow(unused_variables)]
        fn holds_r(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("PlayerWorld::holds_r is not called by dialog")
        }
        #[allow(unused_variables)]
        fn wants_to_exit_first_person(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("PlayerWorld::wants_to_exit_first_person is not called by dialog")
        }
        #[allow(unused_variables)]
        fn wants_to_rotate_camera_left(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("PlayerWorld::wants_to_rotate_camera_left is not called by dialog")
        }
        #[allow(unused_variables)]
        fn wants_to_rotate_camera_right(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> bool {
            unreachable!("PlayerWorld::wants_to_rotate_camera_right is not called by dialog")
        }
        #[allow(unused_variables)]
        fn play_sound(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            sound: i32,
            pitch: f32,
            volume: i32,
        ) {
            unreachable!("PlayerWorld::play_sound is not called by dialog")
        }
        #[allow(unused_variables)]
        fn step_timer(&mut self, slot: crate::actors::player::PlayerSlot, timer: u8) -> f32 {
            unreachable!("PlayerWorld::step_timer is not called by dialog")
        }
        #[allow(unused_variables)]
        fn set_step_timer(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            timer: u8,
            value: f32,
        ) {
            unreachable!("PlayerWorld::set_step_timer is not called by dialog")
        }
        #[allow(unused_variables)]
        fn decrement_step_timer(&mut self, slot: crate::actors::player::PlayerSlot, timer: u8) {
            unreachable!("PlayerWorld::decrement_step_timer is not called by dialog")
        }
    }

    impl ProgressWorld for World {
        fn progress_flag(&mut self, flag: GameFlag) -> bool {
            self.log.push(format!("flag {}", flag.0));
            if self.flag_answers.len() > 1 {
                self.flag_answers.remove(0)
            } else {
                self.flag_answers[0]
            }
        }
        fn store_progress_flag(&mut self, flag: GameFlag, value: i32) {
            self.log.push(format!("store {} {value}", flag.0));
        }
        unreached! {
            set_progress_flag(flag: GameFlag);
            clear_progress_flag(flag: GameFlag);
            replace_progress_flag(flag: GameFlag, on: bool) -> bool;
            update_play_time();
            progress_counter(first: GameFlag, bits: i32) -> i32;
            set_progress_counter(first: GameFlag, value: i32, bits: i32);
            increment_progress_counter(first: GameFlag, bits: i32) -> i32;
            count_progress_flags(first: GameFlag, count: i32) -> i32;
            ability_learned(ability: crate::actors::player::AbilityId) -> bool;
            ability_used(ability: crate::actors::player::AbilityId) -> bool;
            use_ability(ability: crate::actors::player::AbilityId);
            learn_ability_announced(ability: crate::actors::player::AbilityId, learned: i32);
            set_ability_learned(ability: crate::actors::player::AbilityId, learned: i32);
            set_ability_used(ability: crate::actors::player::AbilityId, used: i32);
            save_settings_if_changed() -> i32;
            widescreen_enabled() -> bool;
            abilities_hook();
            progress_word() -> i32;
            set_progress_word(word: i32);
            saved_flag(save: &[u8], flag: GameFlag) -> Option<bool>;
            saved_total_time(save: &[u8]) -> Option<i32>;
            saved_level_time(save: &[u8], level: crate::world::manager::LevelId) -> Option<i32>;
        }
    }

    #[test]
    fn a_hook_table_is_copy_and_defaults_to_no_hooks() {
        let hooks = DialogHooks::<World>::default();
        let copy = hooks;
        assert!(hooks.on_close.is_none() && copy.on_page.is_none() && copy.on_choice.is_none());
    }

    fn with_boxes(world: &mut World, boxes: [bool; 3]) {
        let conversation = world.conversation();
        for (slot, present) in conversation.zoomboxes.iter_mut().zip(boxes) {
            *slot = present.then(|| Box::new(Zoombox::default()));
        }
        conversation.extra_zoombox = boxes[2].then(|| Box::new(Zoombox::default()));
    }

    #[test]
    fn a_marker_owns_a_dialog_by_its_id_and_never_by_minus_one() {
        let mut world = World::new();
        assert!(owner_matches(&mut world, MarkerId(0), 7));
        assert!(!owner_matches(&mut world, MarkerId(0), 9));
        world.marker_ids[1] = -1;
        assert!(!owner_matches(&mut world, MarkerId(1), -1));
    }

    #[test]
    fn the_owner_is_given_back_only_while_its_marker_has_the_stored_id() {
        let mut world = World::new();
        assert_eq!(dialog_owner(&mut world), None);
        world.conversation().owner = Some(MarkerId(1));
        world.conversation().owner_id = 9;
        assert_eq!(dialog_owner(&mut world), Some(MarkerId(1)));
        world.conversation().owner_id = 7;
        assert_eq!(dialog_owner(&mut world), None);
        world.conversation().owner_id = -1;
        assert_eq!(dialog_owner(&mut world), None);
    }

    #[test]
    fn init_asks_the_leaf_and_free_removes_the_duck_only_while_a_dialog_runs() {
        let mut world = World::new();
        init_dialog(&mut world);
        assert_eq!(world.take_log(), ["init_conversation"]);
        let conversation = world.conversation();
        conversation.current = -1;
        conversation.phase = ConversationPhase(5);
        conversation.enabled = 1;
        free_dialog(&mut world);
        assert_eq!(
            world.take_log(),
            ["close_conversation", "reset_conversation"]
        );
        assert_eq!(world.conversation().phase, ConversationPhase(0));
        assert_eq!(world.conversation().enabled, 0);
        world.conversation().current = -0x7FFF;
        free_dialog(&mut world);
        assert_eq!(
            world.take_log(),
            ["remove_duck 0", "close_conversation", "reset_conversation"]
        );
    }

    #[test]
    fn a_dialog_runs_unless_current_is_minus_one() {
        let mut conversation = Conversation::default();
        for (current, active) in [
            (-1, false),
            (0, true),
            (-0x7FFF, true),
            (i16::MIN, true),
            (i16::MAX, true),
        ] {
            conversation.current = current;
            assert_eq!(conversation.active(), active, "{current}");
            assert_eq!(conversation.current(), current);
        }
    }

    #[test]
    fn the_text_line_takes_the_side_of_bit_seven_and_wraps() {
        let mut conversation = Conversation {
            line_codes: [LineCode(100), LineCode(i16::MAX - 5)],
            ..Conversation::default()
        };
        assert_eq!(conversation.text_line(), 112);
        conversation.flags = ConversationFlags(ConversationFlags::SECOND_SIDE);
        assert_eq!(conversation.text_line(), i16::MIN + 6);
        conversation.flags = ConversationFlags(!ConversationFlags::SECOND_SIDE);
        assert_eq!(conversation.text_line(), 112);
    }

    #[test]
    fn paging_forward_starts_a_slide_out_only_while_a_dialog_runs() {
        let mut conversation = Conversation {
            flags: ConversationFlags(ConversationFlags::OPENING | 0x85),
            slide_step: 127,
            ..Conversation::default()
        };
        conversation.next_page();
        assert_eq!(
            (conversation.flags.0, conversation.slide_step),
            (0xA5, -128)
        );
        conversation.current = -1;
        conversation.flags = ConversationFlags(0);
        conversation.slide_step = 3;
        conversation.next_page();
        assert_eq!((conversation.flags.0, conversation.slide_step), (0, 3));
    }

    #[test]
    fn the_boxes_slide_in_opposite_directions_and_the_slide_ends_at_the_two_ends() {
        let mut world = World::new();
        with_boxes(&mut world, [true, true, false]);
        let conversation = world.conversation();
        conversation.flags =
            ConversationFlags(ConversationFlags::SLIDING | ConversationFlags::OPENING);
        conversation.slide_step = 11;
        conversation.box_y = [0xC8, 0x1C];
        slide_step(&mut world);
        // The table's entry 12 is 12 * 3 - 5 = 31.
        assert_eq!(world.take_log(), ["set_y Side(0) 169", "set_y Side(1) 59"]);
        assert_eq!(world.conversation().flags.0, ConversationFlags::OPENING);
        assert_eq!(world.conversation().slide_step, 12);

        let conversation = world.conversation();
        conversation.flags = ConversationFlags(ConversationFlags::SLIDING);
        conversation.slide_step = 1;
        slide_step(&mut world);
        // Entry 0 is -5: closing, the first box gains it and the second loses it.
        assert_eq!(world.take_log(), ["set_y Side(0) 164", "set_y Side(1) 64"]);
        assert_eq!(world.conversation().flags.0, 0);
        assert_eq!(world.conversation().box_y, [164, 64]);
    }

    #[test]
    fn a_slide_keeps_sliding_before_its_end_and_moves_only_the_boxes_that_are_there() {
        let mut world = World::new();
        with_boxes(&mut world, [false, true, true]);
        let conversation = world.conversation();
        conversation.flags =
            ConversationFlags(ConversationFlags::SLIDING | ConversationFlags::OPENING);
        conversation.slide_step = 4;
        conversation.box_y = [i16::MAX, i16::MAX];
        slide_step(&mut world);
        // Entry 5 is 10; the box on the right gains it, in 16 bits.
        assert_eq!(
            world.take_log(),
            [format!("set_y Side(1) {}", i16::MAX.wrapping_add(10))]
        );
        assert_eq!(
            world.conversation().box_y,
            [i16::MAX, i16::MAX.wrapping_add(10)]
        );
        assert_eq!(
            world.conversation().flags.0,
            ConversationFlags::SLIDING | ConversationFlags::OPENING
        );
    }

    #[test]
    #[should_panic(expected = "outside the 16-entry table")]
    fn opening_past_the_table_panics() {
        let mut world = World::new();
        let conversation = world.conversation();
        conversation.flags =
            ConversationFlags(ConversationFlags::SLIDING | ConversationFlags::OPENING);
        conversation.slide_step = 15;
        slide_step(&mut world);
    }

    #[test]
    #[should_panic(expected = "outside the 16-entry table")]
    fn closing_below_the_table_panics() {
        let mut world = World::new();
        world.conversation().slide_step = 0;
        slide_step(&mut world);
    }

    #[test]
    fn the_frame_slides_first_and_runs_the_leaf_only_when_the_game_runs_and_nothing_slides() {
        let mut world = World::new();
        with_boxes(&mut world, [true, false, true]);
        let conversation = world.conversation();
        conversation.flags =
            ConversationFlags(ConversationFlags::SLIDING | ConversationFlags::OPENING);
        conversation.slide_step = 11;
        conversation.phase = ConversationPhase(2);
        update_dialog(&mut world);
        // The slide ends at 12: the frame goes on in the same call.
        assert_eq!(
            world.take_log(),
            [
                "set_y Side(0) -31",
                "game_running",
                "update_conversation_script",
                "update Side(0)",
                "update Extra",
            ]
        );
    }

    #[test]
    fn the_frame_starts_a_queued_dialog_when_none_runs_and_the_high_nibble_is_set() {
        let mut world = World::new();
        world.conversation().current = -1;
        world.conversation().queue = QueueCursor(0x0F);
        update_dialog(&mut world);
        assert_eq!(world.take_log(), ["game_running"]);
        world.conversation().queue = QueueCursor(0x10);
        update_dialog(&mut world);
        assert_eq!(
            world.take_log(),
            ["game_running", "start_next_queued_dialog"]
        );
        world.conversation().current = 0x1234;
        update_dialog(&mut world);
        assert_eq!(world.take_log(), ["game_running"]);
        world.running = false;
        world.conversation().current = -1;
        update_dialog(&mut world);
        assert_eq!(world.take_log(), ["game_running"]);
    }

    #[test]
    fn a_sliding_frame_asks_whether_the_game_runs_but_does_nothing_else() {
        let mut world = World::new();
        world.conversation().flags =
            ConversationFlags(ConversationFlags::SLIDING | ConversationFlags::OPENING);
        world.conversation().slide_step = 3;
        update_dialog(&mut world);
        assert_eq!(world.take_log(), ["game_running"]);
        assert_eq!(world.conversation().slide_step, 4);
    }

    #[test]
    fn the_drawing_and_the_conversation_frame_visit_each_box_that_is_there() {
        let mut world = World::new();
        let mut gfx = DisplayList::new();
        draw_dialog(&mut world, &mut gfx);
        update_conversation(&mut world);
        assert_eq!(world.take_log(), Vec::<String>::new());
        with_boxes(&mut world, [false, true, true]);
        draw_dialog(&mut world, &mut gfx);
        update_conversation(&mut world);
        assert_eq!(
            world.take_log(),
            [
                "draw Side(1)",
                "draw Extra",
                "update Side(1)",
                "update Extra"
            ]
        );
    }

    #[test]
    fn a_scripted_dialog_starts_only_while_dialogs_may() {
        fn hook(_: &mut World, a: i32, b: i32, c: i32) -> i32 {
            a * 100 + b * 10 + c
        }
        let mut world = World::new();
        assert_eq!(start_script_dialog(&mut world, 1, 2, 3, 4, None), 0);
        assert!(world.take_log().is_empty());
        world.conversation().enabled = 0xFF;
        assert_eq!(start_script_dialog(&mut world, 1, 2, 3, 4, Some(hook)), -16);
        assert_eq!(world.take_log(), ["scripted 1 2 3 4 Some(123)"]);
    }

    #[test]
    fn the_running_dialog_is_ended_by_its_own_id_only() {
        let mut world = World::new();
        world.conversation().current = 0x129E;
        assert!(!end_dialog_if(&mut world, 0x129F));
        assert!(world.take_log().is_empty());
        assert!(end_dialog_if(&mut world, 0x129E));
        assert_eq!(world.take_log(), ["phase 6"]);
        world.conversation().current = -1;
        assert!(end_dialog_if(&mut world, -1));
    }

    #[test]
    fn the_forwards_and_the_camera_hand_their_words_on() {
        let mut world = World::new();
        set_dialog_camera(&mut world, -2, -1);
        conversation_box_status(&mut world, Portrait(-3), ZoomboxStatus(4));
        close_conversation(&mut world);
        assert_eq!(
            world.take_log(),
            ["shot -2 4294967295", "status -3 4", "close_conversation"]
        );
    }

    #[test]
    fn the_line_state_resets_to_no_expression_no_line_and_no_speaker() {
        let mut dialog = Dialog::<World> {
            expression: 9,
            line_started: true,
            speaker: 3,
            ..Dialog::default()
        };
        dialog.reset_line();
        assert_eq!(
            (dialog.expression, dialog.line_started, dialog.speaker),
            (0, false, -1)
        );
    }

    fn close_hook(world: &mut World, _: Option<MarkerId>, a: i32, b: i32) {
        world.log.push(format!("close {a} {b}"));
    }
    fn page_hook(world: &mut World, _: Option<MarkerId>, a: i32, b: i32) {
        world.log.push(format!("page {a} {b}"));
    }
    fn choice_hook(world: &mut World, _: Option<MarkerId>, a: i32, b: i32) -> i32 {
        world.log.push(format!("choice {a} {b}"));
        7
    }

    #[test]
    fn a_dialog_starts_only_while_dialogs_may_and_the_request_carries_every_word() {
        let mut world = World::new();
        let hooks = DialogHooks {
            on_close: Some(close_hook as DialogHook<World>),
            on_page: Some(page_hook as DialogHook<World>),
            on_choice: Some(choice_hook as DialogChoiceHook<World>),
        };
        let target = Vec3::new(4.0, 5.0, 6.0);
        let start = |world: &mut World| {
            start_dialog(
                world,
                DialogId(0x133A),
                0x404,
                Some(&target),
                Some(MarkerId(1)),
                hooks,
                -0xA3,
            )
        };
        assert_eq!(start(&mut world), 0);
        assert!(world.requests.is_empty());
        world.conversation().enabled = 0xFF;
        assert_eq!(start(&mut world), 0xFFFF_FFF1);
        let request = world.requests.pop().unwrap();
        assert_eq!(request.dialog, 0x133A);
        assert_eq!(request.options, StartOptions(0x404));
        assert_eq!(request.camera_target, Some(target));
        assert_eq!(request.owner, Some(MarkerId(1)));
        assert_eq!(request.portrait, -0xA3);
        world.take_log();
        (request.hooks.on_close.unwrap())(&mut world, None, 1, 2);
        (request.hooks.on_page.unwrap())(&mut world, None, 3, 4);
        assert_eq!(
            (request.hooks.on_choice.unwrap())(&mut world, None, 5, 6),
            7
        );
        assert_eq!(world.take_log(), ["close 1 2", "page 3 4", "choice 5 6"]);
        assert_eq!(
            start_dialog(
                &mut world,
                DialogId(u32::MAX),
                0,
                None,
                None,
                DialogHooks::default(),
                0
            ),
            0xFFFF_FFF1
        );
        let request = world.requests.pop().unwrap();
        assert_eq!(request.dialog, -1);
        assert!(request.camera_target.is_none() && request.owner.is_none());
        assert!(request.hooks.on_close.is_none() && request.hooks.on_choice.is_none());
    }

    #[test]
    #[should_panic(expected = "do not fit the leaf's halfword")]
    fn start_options_above_sixteen_bits_panic() {
        let mut world = World::new();
        world.conversation().enabled = 1;
        start_dialog(
            &mut world,
            DialogId(1),
            0x1_0000,
            None,
            None,
            DialogHooks::default(),
            0,
        );
    }

    #[test]
    fn a_dialog_without_choice_reads_its_whole_word_and_has_no_choice_hook() {
        let mut world = World::new();
        assert_eq!(
            start_dialog_without_choice(&mut world, 5, 1, None, None, None, None, 0),
            0
        );
        world.conversation().enabled = 1;
        let target = Vec3::new(1.0, 2.0, 3.0);
        let result = start_dialog_without_choice(
            &mut world,
            0x7FFF_8000,
            0x44,
            Some(&target),
            Some(MarkerId(0)),
            Some(close_hook as DialogHook<World>),
            Some(page_hook as DialogHook<World>),
            -3,
        );
        assert_eq!(result, -15);
        let request = world.requests.pop().unwrap();
        assert_eq!(request.dialog, 0x7FFF_8000);
        assert_eq!(request.options, StartOptions(0x44));
        assert_eq!(request.camera_target, Some(target));
        assert_eq!(request.owner, Some(MarkerId(0)));
        assert_eq!(request.portrait, -3);
        assert!(request.hooks.on_close.is_some() && request.hooks.on_page.is_some());
        assert!(request.hooks.on_choice.is_none());
    }

    #[test]
    fn paging_back_slides_the_boxes_in_one_step_down_and_only_while_a_dialog_runs() {
        let mut conversation = Conversation {
            flags: ConversationFlags(0x85),
            slide_step: -128,
            ..Conversation::default()
        };
        conversation.previous_page();
        assert_eq!((conversation.flags.0, conversation.slide_step), (0xB5, 127));
        conversation.current = -1;
        conversation.flags = ConversationFlags(0);
        conversation.slide_step = 3;
        conversation.previous_page();
        assert_eq!((conversation.flags.0, conversation.slide_step), (0, 3));
    }

    #[test]
    fn the_side_bit_is_bit_two_and_the_guard_follows_bit_zero_of_the_value() {
        let mut conversation = Conversation::default();
        assert!(!conversation.side_bit());
        conversation.flags = ConversationFlags(ConversationFlags::ADVANCING);
        assert!(conversation.side_bit());
        conversation.flags = ConversationFlags(!ConversationFlags::ADVANCING);
        assert!(!conversation.side_bit());
        conversation.flags = ConversationFlags(0xF7);
        conversation.set_side_flag(0x10001);
        assert_eq!(conversation.flags.0, 0xFF);
        conversation.set_side_flag(0xFFFE);
        assert_eq!(conversation.flags.0, 0xF7);
        conversation.set_side_flag(0);
        assert_eq!(conversation.flags.0, 0xF7);
    }

    #[test]
    fn the_choice_bits_of_both_sides_are_cleared_before_the_leaf_enters_phase_six() {
        let mut world = World::new();
        world.conversation().sides = [SideFlags(0xFF), SideFlags(0xC5)];
        clear_dialog_choice(&mut world);
        assert_eq!(
            world.conversation().sides,
            [SideFlags(0x3F), SideFlags(0x05)]
        );
        assert_eq!(world.take_log(), ["phase 6"]);
    }

    #[test]
    fn the_leafs_forwards_hand_their_words_on() {
        let mut world = World::new();
        next_conversation_line(&mut world);
        extra_box_status(&mut world, Portrait(-1), ZoomboxStatus(255));
        assert_eq!(
            world.take_log(),
            ["next_conversation_line", "extra status -1 255"]
        );
    }

    #[test]
    fn the_line_state_starts_ends_and_answers() {
        let mut dialog = Dialog::<World>::default();
        dialog.start_line(0xFE);
        assert_eq!((dialog.expression(), dialog.line_started()), (0xFF, true));
        dialog.start_line(0x1FF);
        assert_eq!(dialog.expression(), 0);
        dialog.start_line(-1);
        assert_eq!(dialog.expression(), 0);
        dialog.end_line();
        assert!(!dialog.line_started());
        assert_eq!(dialog.expression(), 0);
        dialog.set_speaker(-5);
        assert_eq!(dialog.speaker(), -5);
        dialog.start_line(3);
        dialog.set_speaker(0x7FFF);
        assert_eq!(
            (dialog.expression(), dialog.line_started(), dialog.speaker()),
            (0, false, 0x7FFF)
        );
    }

    #[test]
    fn the_close_hook_hands_the_words_and_the_interrupt_to_the_owners_player() {
        let mut world = World::new();
        player_dialog_closed(&mut world, Some(MarkerId(0)), 11, -12);
        assert_eq!(
            world.take_log(),
            ["value_a 3 11", "value_b 3 -12", "interrupt 3 0x81"]
        );
    }

    #[test]
    #[should_panic(expected = "without an owner")]
    fn the_close_hook_without_an_owner_panics() {
        let mut world = World::new();
        player_dialog_closed(&mut world, None, 0, 0);
    }

    #[test]
    fn the_page_hook_does_nothing_and_the_choice_hook_answers_zero() {
        let mut world = World::new();
        player_dialog_page(&mut world, Some(MarkerId(0)), 1, 2);
        assert_eq!(player_dialog_choice(&mut world, None, 3, 4), 0);
        assert!(world.take_log().is_empty());
    }

    #[test]
    fn a_player_dialog_looks_at_the_player_with_the_markers_and_the_three_own_hooks() {
        let mut world = World::new();
        world.flag_answers = vec![false, true];
        let result = start_player_dialog(&mut world, PlayerSlot(2), DialogId(0x11E8), 4);
        assert_eq!(result, 1);
        assert_eq!(
            world.take_log(),
            [
                "position 2",
                "player_marker 2",
                "start_dialog 4584 4 Some(Vec3 { x: 1.0, y: 2.0, z: 3.0 }) Some(MarkerId(1)) true true true 0",
            ]
        );
        world.player_marker = None;
        start_player_dialog(&mut world, PlayerSlot(0), DialogId(1), 0);
        assert!(world.take_log()[2].contains("None true true true"));
    }

    #[test]
    fn a_player_dialog_once_per_flag_stores_the_flag_only_when_it_started() {
        let mut world = World::new();
        world.flag_answers = vec![true];
        assert!(!start_player_dialog_once(
            &mut world,
            PlayerSlot(0),
            DialogId(1),
            0,
            GameFlag(0x51)
        ));
        assert_eq!(world.take_log(), ["flag 81"]);
        // The flag is clear, the dialog is refused (the test world answers 0
        // while one answer is left), then the flag is asked again.
        world.flag_answers = vec![false];
        assert!(!start_player_dialog_once(
            &mut world,
            PlayerSlot(0),
            DialogId(1),
            0,
            GameFlag(0x51)
        ));
        let log = world.take_log();
        assert_eq!(log.first().map(String::as_str), Some("flag 81"));
        assert!(!log.iter().any(|entry| entry.starts_with("store")));
        assert_eq!(log.last().map(String::as_str), Some("flag 81"));
    }
}
