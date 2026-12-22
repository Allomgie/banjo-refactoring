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

pub mod camera;
pub mod exec;
pub mod first_time;
pub mod state;
pub mod zoombox;
pub mod zoombox_data;

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::MusicWorld;
use crate::actors::framework::world::PlayerWorld;
use crate::actors::player::InterruptId;
use crate::actors::player::PlayerSlot;
use crate::actors::player::collision::PlayerCollisionWorld;
use crate::actors::player::movement::MovementWorld;
use crate::actors::player::state_machine::StateMachineWorld;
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

/// A zoombox of the conversation (T17; its record is declared in `dialog::zoombox::record`, its owner L3's file).
pub use zoombox::record::Zoombox;

/// The interpreter's types, owned by `dialog::exec` (4d L3): the conversation's script state (T9), a line's code
/// (T1), the phase (T3), a side's flags (T5) and the queue's cursor and entries (T7, T8). Re-exported here, where the
/// root's fields name them.
pub use exec::phases::ConversationPhase;
pub use exec::script::{ConversationScript, LineCode, SideFlags};
pub use exec::start::{QueueCursor, QueuedDialog};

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
    /// +0x178 of the block, when the dialog is a scripted one \[4d L3, exec\]: the value hook
    /// (`ScriptDialogHook`), which shares the original's one slot with the choice hook (`hooks.on_choice`); at
    /// most one of the two is set.
    pub script_hook: Option<ScriptDialogHook<W>>,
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
            script_hook: None,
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

    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `_sudialog_entrypoint_0`. Shows a first-time text once: nothing if its flag is set; the flag is set when the text starts \[D\].
    fn show_first_time_text(
        &mut self,
        flag: crate::subsystems::progress::GameFlag,
        argument: i32,
    ) -> bool;
    /// `_gcdialogcamera_entrypoint_8`. Places the dialog camera's shot 1 from the main player.
    fn place_dialog_camera_at_player(&mut self);
    /// `_gczoombox_entrypoint_5`. A new zoombox in its closed state: its height, portrait, voice mode, side and listener (L3's typed form; P2-107).
    fn new_zoombox(
        &mut self,
        y: i32,
        portrait: crate::subsystems::dialog::Portrait,
        voice_mode: crate::subsystems::dialog::zoombox::VoiceMode,
        right_side: bool,
        listener: Option<crate::subsystems::dialog::zoombox::ZoomboxListener>,
    ) -> Box<crate::subsystems::dialog::Zoombox>;
    /// `_gczoombox_entrypoint_0`. Frees a zoombox and what it holds; nothing for none.
    fn free_zoombox(&mut self, zoombox: Option<Box<crate::subsystems::dialog::Zoombox>>);
    /// `_gczoombox_entrypoint_4`. A frame of a zoombox.
    fn update_zoombox(&mut self, zoombox: &mut crate::subsystems::dialog::Zoombox);
    /// `_gczoombox_entrypoint_2`. Draws a zoombox.
    fn draw_zoombox(
        &mut self,
        zoombox: &mut crate::subsystems::dialog::Zoombox,
        gfx: &mut bt_render::gfx::display_list::DisplayList,
    );
    /// `_gczoombox_entrypoint_37`. Changes the portrait; `false` if it is the same or the box cannot change now.
    fn set_zoombox_portrait(
        &mut self,
        zoombox: &mut crate::subsystems::dialog::Zoombox,
        portrait: i16,
    ) -> bool;
    /// `_gczoomboxdata_entrypoint_0`. Plays a voice sound of a portrait, drawn at random, or its jingle.
    fn play_portrait_voice(&mut self, portrait: i32);
    /// `_gczoomboxdata_entrypoint_5`. A portrait's asset; 0 for none.
    fn portrait_asset(&mut self, portrait: i32) -> u16;
    /// `_gczoomboxdata_entrypoint_6`. Whether a portrait has a picture of its own.
    fn has_portrait(&mut self, portrait: i32) -> bool;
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
#[doc(alias = "func_808006B4_gczoombox")]
#[doc(alias = "func_80800000_gcdialogexec")]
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
pub fn player_dialog_closed<W: PlayerWorld + StateMachineWorld + MarkerPlayer>(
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
    world.send_interrupt(player, InterruptId(0x81));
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
pub fn start_player_dialog<
    W: PlayerWorld
        + StateMachineWorld
        + MovementWorld
        + PlayerCollisionWorld
        + DialogWorld
        + MarkerPlayer,
>(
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
pub fn start_player_dialog_once<
    W: PlayerWorld
        + StateMachineWorld
        + MovementWorld
        + PlayerCollisionWorld
        + DialogWorld
        + MarkerPlayer
        + ProgressWorld,
>(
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
        fn game_timer(&mut self) -> f32 {
            unreachable!("SessionWorld::game_timer is not called by this test world")
        }
        fn flush_saved_game(&mut self) {
            unreachable!("SessionWorld::flush_saved_game is not called by this test world")
        }
        fn session_start_transformation(&mut self) -> crate::actors::player::TransformationId {
            unreachable!(
                "SessionWorld::session_start_transformation is not called by this test world"
            )
        }
        fn current_replay_entry(&mut self) -> crate::session::ReplayEntry {
            unreachable!("SessionWorld::current_replay_entry is not called by this test world")
        }
        fn player_controller(&mut self, _: i32) -> i32 {
            unreachable!("SessionWorld::player_controller is not called by this test world")
        }
        fn joined_player_count(&mut self) -> i32 {
            unreachable!("SessionWorld::joined_player_count is not called by this test world")
        }
        fn character_of(&mut self, _: i32) -> i32 {
            unreachable!("SessionWorld::character_of is not called by this test world")
        }
        fn game_kind(&mut self) -> i32 {
            unreachable!("SessionWorld::game_kind is not called by this test world")
        }
        fn designated_player(&mut self) -> i32 {
            unreachable!("SessionWorld::designated_player is not called by this test world")
        }
        fn team_of(&mut self, _: i32) -> i32 {
            unreachable!("SessionWorld::team_of is not called by this test world")
        }
        fn time_limit(&mut self) -> i32 {
            unreachable!("SessionWorld::time_limit is not called by this test world")
        }
        fn score_limit(&mut self) -> i32 {
            unreachable!("SessionWorld::score_limit is not called by this test world")
        }
        fn weapon_set(&mut self) -> i32 {
            unreachable!("SessionWorld::weapon_set is not called by this test world")
        }
        fn match_mode(&mut self) -> i32 {
            unreachable!("SessionWorld::match_mode is not called by this test world")
        }
        fn first_replay_entry(&mut self, _: i32) -> crate::session::ReplayEntry {
            unreachable!("SessionWorld::first_replay_entry is not called by this test world")
        }
        fn start_replay_entry(&mut self, _: crate::session::ReplayEntry, _: i32) {
            unreachable!("SessionWorld::start_replay_entry is not called by this test world")
        }
        fn leave_replay_entry(&mut self) {
            unreachable!("SessionWorld::leave_replay_entry is not called by this test world")
        }
        fn restart_replay_entry(&mut self) {
            unreachable!("SessionWorld::restart_replay_entry is not called by this test world")
        }
        fn quit_to_title(&mut self) {
            unreachable!("SessionWorld::quit_to_title is not called by this test world")
        }
        fn prepare_special_sequence(&mut self) {
            unreachable!("SessionWorld::prepare_special_sequence is not called by this test world")
        }
        fn set_special_sequence_return(&mut self, _: crate::world::manager::MapId, _: i32) {
            unreachable!(
                "SessionWorld::set_special_sequence_return is not called by this test world"
            )
        }
        fn start_special_sequence(
            &mut self,
            _: crate::session::SequenceKind,
            _: crate::world::manager::MapId,
            _: i32,
        ) {
            unreachable!("SessionWorld::start_special_sequence is not called by this test world")
        }
        fn return_from_special_sequence(&mut self) {
            unreachable!(
                "SessionWorld::return_from_special_sequence is not called by this test world"
            )
        }
        fn start_attract_mode(&mut self, _: i32) {
            unreachable!("SessionWorld::start_attract_mode is not called by this test world")
        }
        fn show_attract_banner(&mut self, _: i32) {
            unreachable!("SessionWorld::show_attract_banner is not called by this test world")
        }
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
            in_bottles_revenge() -> bool;
            in_replay_mode() -> bool;
            replay_entry_unlocked(entry: crate::session::ReplayEntry) -> bool;
            population_suppressed() -> bool;
            in_multiplayer() -> bool;
            game_mode() -> i16;
            player_count() -> i32;
            end_special_sequence();
            memory_purged() -> i16;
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
        fn unlock_frontend_entry(&mut self, _: i32) {
            unreachable!("SessionWorld::unlock_frontend_entry is not called by this test world")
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
        #[allow(unused_variables)]
        fn show_first_time_text(
            &mut self,
            flag: crate::subsystems::progress::GameFlag,
            argument: i32,
        ) -> bool {
            unreachable!("DialogWorld::show_first_time_text is not called by the test world")
        }
        #[allow(unused_variables)]
        fn place_dialog_camera_at_player(&mut self) {
            unreachable!(
                "DialogWorld::place_dialog_camera_at_player is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn new_zoombox(
            &mut self,
            y: i32,
            portrait: crate::subsystems::dialog::Portrait,
            voice_mode: crate::subsystems::dialog::zoombox::VoiceMode,
            right_side: bool,
            listener: Option<crate::subsystems::dialog::zoombox::ZoomboxListener>,
        ) -> Box<crate::subsystems::dialog::Zoombox> {
            unreachable!("DialogWorld::new_zoombox is not called by the test world")
        }
        #[allow(unused_variables)]
        fn free_zoombox(&mut self, zoombox: Option<Box<crate::subsystems::dialog::Zoombox>>) {
            unreachable!("DialogWorld::free_zoombox is not called by the test world")
        }
        #[allow(unused_variables)]
        fn update_zoombox(&mut self, zoombox: &mut crate::subsystems::dialog::Zoombox) {
            unreachable!("DialogWorld::update_zoombox is not called by the test world")
        }
        #[allow(unused_variables)]
        fn draw_zoombox(
            &mut self,
            zoombox: &mut crate::subsystems::dialog::Zoombox,
            gfx: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!("DialogWorld::draw_zoombox is not called by the test world")
        }
        #[allow(unused_variables)]
        fn set_zoombox_portrait(
            &mut self,
            zoombox: &mut crate::subsystems::dialog::Zoombox,
            portrait: i16,
        ) -> bool {
            unreachable!("DialogWorld::set_zoombox_portrait is not called by the test world")
        }
        #[allow(unused_variables)]
        fn play_portrait_voice(&mut self, portrait: i32) {
            unreachable!("DialogWorld::play_portrait_voice is not called by the test world")
        }
        #[allow(unused_variables)]
        fn portrait_asset(&mut self, portrait: i32) -> u16 {
            unreachable!("DialogWorld::portrait_asset is not called by the test world")
        }
        #[allow(unused_variables)]
        fn has_portrait(&mut self, portrait: i32) -> bool {
            unreachable!("DialogWorld::has_portrait is not called by the test world")
        }
    }

    impl MarkerPlayer for World {
        fn marker_player(&self, _: MarkerId) -> PlayerSlot {
            self.marker_player
        }
    }

    impl PlayerWorld for World {
        unreached! {
        player_position() -> bt_core::math::vec3::Vec3;
        player_position_of(player: crate::actors::player::PlayerSlot) -> bt_core::math::vec3::Vec3;
        main_player_present() -> i32;
        main_player_noticeable() -> i32;
        main_player_transformation() -> crate::actors::player::TransformationId;
        main_player_movement_class() -> crate::actors::player::MovementClass;
        main_player_anchor(anchor: crate::actors::player::AnchorId) -> bt_core::math::vec3::Vec3;
        is_present(player: crate::actors::player::PlayerSlot) -> bool;
        hit_sphere_count(player: crate::actors::player::PlayerSlot) -> i32;
        hit_sphere(player: crate::actors::player::PlayerSlot, index: i32) -> (bt_core::math::vec3::Vec3, f32);
        main_player_hit_sphere() -> (bt_core::math::vec3::Vec3, f32);
        anchor_position(player: crate::actors::player::PlayerSlot, anchor: crate::actors::player::AnchorId) -> bt_core::math::vec3::Vec3;
        has_transformation_in(player: crate::actors::player::PlayerSlot, transformations: crate::actors::player::TransformationMask) -> bool;
        add_aim_offset(player: crate::actors::player::PlayerSlot, point: &mut bt_core::math::vec3::Vec3) -> f32;
        can_interact(player: crate::actors::player::PlayerSlot) -> bool;
        can_talk(player: crate::actors::player::PlayerSlot, transformations: crate::actors::player::TransformationMask, classes: u32) -> bool;
        can_talk_on_button(player: crate::actors::player::PlayerSlot, transformations: crate::actors::player::TransformationMask, classes: u32) -> bool;
        yaw_of(player: crate::actors::player::PlayerSlot) -> f32;
        cancel_talk(player: crate::actors::player::PlayerSlot) -> bool;
        attack_on(player: crate::actors::player::PlayerSlot, target: Option<crate::actors::framework::markers::MarkerId>) -> crate::actors::player::AttackKind;
        standing_on(player: crate::actors::player::PlayerSlot) -> Option<crate::actors::framework::markers::MarkerId>;
        set_control_lock(player: crate::actors::player::PlayerSlot, lock: crate::actors::player::ControlLock);
        set_control_lock_at(player: crate::actors::player::PlayerSlot, lock: crate::actors::player::ControlLock, target: Option<&bt_core::math::vec3::Vec3>);
        place(player: crate::actors::player::PlayerSlot, position: &bt_core::math::vec3::Vec3);
        set_rotation(player: crate::actors::player::PlayerSlot, rotation: &bt_core::math::vec3::Vec3);
        move_to(player: crate::actors::player::PlayerSlot, position: &bt_core::math::vec3::Vec3);
        camera_of(player: crate::actors::player::PlayerSlot) -> Option<crate::subsystems::camera::CameraRef>;
        offers_item(position: &bt_core::math::vec3::Vec3, radius: f32, item: i32, receiver: crate::actors::framework::markers::MarkerId) -> bool;
        held_item() -> i32;
        held_item_marker() -> Option<crate::actors::framework::markers::MarkerId>;
        held_item_ready() -> bool;
        hand_over_to(position: &bt_core::math::vec3::Vec3);
        set_input_frozen(frozen: bool);
        transformation_of(player: crate::actors::player::PlayerSlot) -> crate::actors::player::TransformationId;
        aim_offset(player: crate::actors::player::PlayerSlot) -> (bt_core::math::vec3::Vec3, f32);
        pitch_of(player: crate::actors::player::PlayerSlot) -> f32;
        stick_angle_of(player: crate::actors::player::PlayerSlot) -> f32;
        stick_distance_of(player: crate::actors::player::PlayerSlot) -> f32;
        control_lock_of(player: crate::actors::player::PlayerSlot) -> crate::actors::player::ControlLock;
        ideal_yaw_of(player: crate::actors::player::PlayerSlot) -> f32;
        climb_bottom_of(player: crate::actors::player::PlayerSlot) -> bt_core::math::vec3::Vec3;
        model_to_world(player: crate::actors::player::PlayerSlot, vector: &bt_core::math::vec3::Vec3) -> bt_core::math::vec3::Vec3;
        player_facing_of(slot: crate::actors::player::PlayerSlot) -> bt_core::math::vec3::Vec3;
        is_drawn(player: crate::actors::player::PlayerSlot) -> bool;
        model_shown_in_own_view(player: crate::actors::player::PlayerSlot) -> i32;
        state_lacks_trait_200000(player: crate::actors::player::PlayerSlot) -> bool;
        first_hit_sphere(player: crate::actors::player::PlayerSlot) -> (bt_core::math::vec3::Vec3, f32);
        }
        fn input_frozen(&mut self, _: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("input_frozen is not called by dialog")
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
        ) -> bool {
            unreachable!("push_out_of_cylinder is not called by dialog")
        }
        fn push_out_of_sphere(
            &mut self,
            _: crate::actors::player::PlayerSlot,
            _: &bt_core::math::vec3::Vec3,
            _: f32,
            _: f32,
        ) -> bool {
            unreachable!("push_out_of_sphere is not called by dialog")
        }
        fn push_main_player_out_of_sphere(
            &mut self,
            _: &bt_core::math::vec3::Vec3,
            _: f32,
            _: f32,
        ) -> bool {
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
        fn change_health(&mut self, _: crate::actors::player::PlayerSlot, _: i32) {
            unreachable!("change_health is not called by dialog")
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
        fn set_main_player_control_lock(&mut self, _: crate::actors::player::ControlLock) {
            unreachable!("set_main_player_control_lock is not called by dialog")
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
        fn water_byte_of(&mut self, slot: crate::actors::player::PlayerSlot) -> u8 {
            unreachable!("PlayerWorld::water_byte_1 is not called by dialog")
        }
        #[allow(unused_variables)]
        fn is_noticeable(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::is_noticeable is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn take_talk_button(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::take_talk_button is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn advance_by_velocity(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            velocity: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "PlayerWorld::advance_by_velocity is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn state_lacks_trait_20000(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::state_lacks_trait_20000 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn can_use_current(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::can_use_current is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn push_out_of_box(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            min: &bt_core::math::vec3::Vec3,
            max: &bt_core::math::vec3::Vec3,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::push_out_of_box is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn push_out_of_centred_box(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            centre: &bt_core::math::vec3::Vec3,
            half_x: f32,
            half_y: f32,
            half_z: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::push_out_of_centred_box is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn push_out_of_turned_box(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            position: &bt_core::math::vec3::Vec3,
            rotation: &bt_core::math::vec3::Vec3,
            min: &bt_core::math::vec3::Vec3,
            max: &bt_core::math::vec3::Vec3,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::push_out_of_turned_box is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn first_person_view(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::first_person_view is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn transformation_mask_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::TransformationMask {
            unreachable!(concat!(
                "PlayerWorld::transformation_mask_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn state_timer_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            timer: crate::actors::player::PlayerStateTimerId,
        ) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::state_timer_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn held_kind(&mut self, player: crate::actors::player::PlayerSlot) -> u32 {
            unreachable!(concat!(
                "PlayerWorld::held_kind is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn floor_contact(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::floor_contact is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn whole_position_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            out: &mut [i32; 3],
        ) {
            unreachable!(concat!(
                "PlayerWorld::whole_position_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn extent_bounds_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (f32, f32, f32) {
            unreachable!(concat!(
                "PlayerWorld::extent_bounds_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn snowball_size_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::snowball_size_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn ideal_rotation_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::ideal_rotation_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn surface_height_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::surface_height_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn lock_jump_button(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerWorld::lock_jump_button is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn in_state_traits_400000(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_state_traits_400000 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn stands_still(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::stands_still is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn in_class_a(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_class_a is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn is_coughing(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::is_coughing is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn in_state_6f(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_state_6f is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn in_first_person_family(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_first_person_family is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn in_state_traits_200(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_state_traits_200 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn has_flag_17(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::has_flag_17 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn high_above_water(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::high_above_water is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn stable_on_water_floor(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::stable_on_water_floor is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn swimming_at_surface(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::swimming_at_surface is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn in_climb_state(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_climb_state is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn looks_in_first_person(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::looks_in_first_person is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn strong_snowball(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::strong_snowball is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn has_hook(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::has_hook is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn in_class_2(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_class_2 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn is_busy(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::is_busy is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn locked_and_shrugging(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::locked_and_shrugging is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn in_class_12(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_class_12 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn clockwork_fits_at(&mut self, position: &bt_core::math::vec3::Vec3) -> bool {
            unreachable!(concat!(
                "PlayerWorld::clockwork_fits_at is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn in_state_traits_100000(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_state_traits_100000 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn in_class_13(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_class_13 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn drone_mode_is_9(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::drone_mode_is_9 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn resting_for_sub_game(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::resting_for_sub_game is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn in_class_8(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_class_8 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn shoes_worn(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::shoes_worn is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn in_class_e(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_class_e is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn not_fully_invulnerable(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::not_fully_invulnerable is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn has_egg_kind_7(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::has_egg_kind_7 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn drone_mode_is_e(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::drone_mode_is_e is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn offers_item_at_height(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            position: &bt_core::math::vec3::Vec3,
            radius: f32,
            tolerance: f32,
            item: i32,
            receiver: crate::actors::framework::markers::MarkerId,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::offers_item_at_height is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn on_floor_or_flag_26(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::on_floor_or_flag_26 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn clear_model_word_84(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerWorld::clear_model_word_84 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn learn_ability(&mut self, ability: crate::actors::player::AbilityId) {
            unreachable!(concat!(
                "PlayerWorld::learn_ability is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn become_transformation(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            transformation: crate::actors::player::TransformationId,
        ) {
            unreachable!(concat!(
                "PlayerWorld::become_transformation is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn enter_spline_camera(&mut self, player: crate::actors::player::PlayerSlot, enter: i32) {
            unreachable!(concat!(
                "PlayerWorld::enter_spline_camera is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_egg_block(&mut self, player: crate::actors::player::PlayerSlot, allowed: i32) {
            unreachable!(concat!(
                "PlayerWorld::set_egg_block is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_ideal_rotation(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            rotation: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "PlayerWorld::set_ideal_rotation is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_change_health(&mut self, delta: i32) {
            unreachable!(concat!(
                "PlayerWorld::main_player_change_health is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_lose_health(&mut self) {
            unreachable!(concat!(
                "PlayerWorld::main_player_lose_health is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_gain_health(&mut self) {
            unreachable!(concat!(
                "PlayerWorld::main_player_gain_health is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn show_health_display(&mut self, show: i32) {
            unreachable!(concat!(
                "PlayerWorld::show_health_display is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_health(&mut self) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::main_player_health is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_max_health(&mut self) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::main_player_max_health is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_main_player_health(&mut self, value: i32) {
            unreachable!(concat!(
                "PlayerWorld::set_main_player_health is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_locked(&mut self) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_locked is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn drone_walk_sequence(
            &mut self,
            target: &bt_core::math::vec3::Vec3,
            pace: crate::actors::player::state_machine::WalkPace,
            hook: Option<crate::actors::player::state_machine::drone::ArrivalHook<Self>>,
            argument: i32,
        ) {
            unreachable!(concat!(
                "PlayerWorld::drone_walk_sequence is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_throw_default(&mut self, point: &bt_core::math::vec3::Vec3) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_throw_default is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn state_has_interrupt_hook(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::state_has_interrupt_hook is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_input_frozen_of(&mut self, player: crate::actors::player::PlayerSlot, frozen: bool) {
            unreachable!(concat!(
                "PlayerWorld::set_input_frozen_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_drone_byte_04(&mut self, player: crate::actors::player::PlayerSlot, value: u8) {
            unreachable!(concat!(
                "PlayerWorld::set_drone_byte_04 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_drone_byte_05(&mut self, player: crate::actors::player::PlayerSlot, value: u8) {
            unreachable!(concat!(
                "PlayerWorld::set_drone_byte_05 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_drone_on_arrival(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            hook: Option<crate::actors::player::state_machine::drone::ArrivalHook<Self>>,
            argument: i32,
        ) {
            unreachable!(concat!(
                "PlayerWorld::set_drone_on_arrival is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn animation_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::appearance::animation::AnimControllerRef {
            unreachable!(concat!(
                "PlayerWorld::animation_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn model_scale_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::model_scale_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn bounds_points_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "PlayerWorld::bounds_points_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn common_vector_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::common_vector_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn common_byte_3c_of(&mut self, player: crate::actors::player::PlayerSlot) -> u8 {
            unreachable!(concat!(
                "PlayerWorld::common_byte_3c_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn in_first_person_class_of(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_first_person_class_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn item_word(&mut self, player: crate::actors::player::PlayerSlot, item: i32) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::item_word is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn show_item(&mut self, player: crate::actors::player::PlayerSlot, item: i32) {
            unreachable!(concat!(
                "PlayerWorld::show_item is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn item_count(&mut self, player: crate::actors::player::PlayerSlot, item: i32) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::item_count is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn offer_climb(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            bottom: &bt_core::math::vec3::Vec3,
            top: &bt_core::math::vec3::Vec3,
            radius: f32,
            first: i32,
            second: i32,
        ) {
            unreachable!(concat!(
                "PlayerWorld::offer_climb is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn offer_climb_at(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            bottom: &bt_core::math::vec3::Vec3,
            top: &bt_core::math::vec3::Vec3,
            radius: f32,
            first: i32,
            second: i32,
            facing: f32,
        ) {
            unreachable!(concat!(
                "PlayerWorld::offer_climb_at is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_model_banjo_alone(&mut self, player: crate::actors::player::PlayerSlot, value: u8) {
            unreachable!(concat!(
                "PlayerWorld::set_model_banjo_alone is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_model_shown_in_own_view(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            value: u8,
        ) {
            unreachable!(concat!(
                "PlayerWorld::set_model_shown_in_own_view is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_fixed_angles_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            value: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "PlayerWorld::set_fixed_angles_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_carry_offsets(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            height: f32,
            second: f32,
        ) {
            unreachable!(concat!(
                "PlayerWorld::set_carry_offsets is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn move_to_prop(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerWorld::move_to_prop is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_reset_drone_walk(&mut self) {
            unreachable!(concat!(
                "PlayerWorld::main_player_reset_drone_walk is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_drone_byte_04(&mut self, value: u8) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_drone_byte_04 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_drone_on_arrival(
            &mut self,
            hook: Option<crate::actors::player::state_machine::drone::ArrivalHook<Self>>,
            argument: i32,
        ) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_drone_on_arrival is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_drone_byte_05(&mut self, value: u8) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_drone_byte_05 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_retarget_walk(&mut self, target: &bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "PlayerWorld::main_player_retarget_walk is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_walk_to(
            &mut self,
            target: &bt_core::math::vec3::Vec3,
            pace: crate::actors::player::state_machine::WalkPace,
        ) {
            unreachable!(concat!(
                "PlayerWorld::main_player_walk_to is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_can_talk(
            &mut self,
            transformations: crate::actors::player::TransformationMask,
            classes: u32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_can_talk is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_can_talk_on_button(
            &mut self,
            transformations: crate::actors::player::TransformationMask,
            classes: u32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_can_talk_on_button is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_push_out_of_box(
            &mut self,
            min: &bt_core::math::vec3::Vec3,
            max: &bt_core::math::vec3::Vec3,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_push_out_of_box is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_push_out_of_centred_box(
            &mut self,
            centre: &bt_core::math::vec3::Vec3,
            half_x: f32,
            half_y: f32,
            half_z: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_push_out_of_centred_box is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_push_out_of_cylinder(
            &mut self,
            centre: &bt_core::math::vec3::Vec3,
            top: f32,
            bottom: f32,
            radius: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_push_out_of_cylinder is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_rest_and_lock(&mut self, lock: crate::actors::player::ControlLock) {
            unreachable!(concat!(
                "PlayerWorld::main_player_rest_and_lock is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_attack_on(
            &mut self,
            target: Option<crate::actors::framework::markers::MarkerId>,
        ) -> crate::actors::player::AttackKind {
            unreachable!(concat!(
                "PlayerWorld::main_player_attack_on is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_touch_attack(&mut self) -> crate::actors::player::AttackKind {
            unreachable!(concat!(
                "PlayerWorld::main_player_touch_attack is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_animation(
            &mut self,
        ) -> crate::actors::player::appearance::animation::AnimControllerRef {
            unreachable!(concat!(
                "PlayerWorld::main_player_animation is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_transformation_mask(&mut self) -> crate::actors::player::TransformationMask {
            unreachable!(concat!(
                "PlayerWorld::main_player_transformation_mask is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_floor_flags(&mut self) -> u32 {
            unreachable!(concat!(
                "PlayerWorld::main_player_floor_flags is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_pitch(&mut self) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::main_player_pitch is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_control_lock(&mut self) -> crate::actors::player::ControlLock {
            unreachable!(concat!(
                "PlayerWorld::main_player_control_lock is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_rotation(&mut self) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::main_player_rotation is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_medium_class(&mut self) -> crate::actors::player::MediumClass {
            unreachable!(concat!(
                "PlayerWorld::main_player_medium_class is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_velocity(&mut self) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::main_player_velocity is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_yaw(&mut self) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::main_player_yaw is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_take_talk_button(&mut self) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_take_talk_button is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_use_held_item(&mut self, item: i32) {
            unreachable!(concat!(
                "PlayerWorld::main_player_use_held_item is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_has_transformation_in(
            &mut self,
            transformations: crate::actors::player::TransformationMask,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_has_transformation_in is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_faces_away_from(
            &mut self,
            target: &bt_core::math::vec3::Vec3,
            tolerance: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_faces_away_from is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_stable(&mut self) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_stable is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_busy(&mut self) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_busy is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_learn_ability(&mut self, ability: crate::actors::player::AbilityId) {
            unreachable!(concat!(
                "PlayerWorld::main_player_learn_ability is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_hit(
            &mut self,
            kind: i32,
            from: crate::actors::player::state_machine::HitSource<'_>,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_hit is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_send_interrupt(
            &mut self,
            interrupt: crate::actors::player::InterruptId,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "PlayerWorld::main_player_send_interrupt is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_send_interrupt_from(
            &mut self,
            interrupt: crate::actors::player::InterruptId,
            marker: Option<crate::actors::framework::markers::MarkerId>,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "PlayerWorld::main_player_send_interrupt_from is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_send_interrupt_with_word(
            &mut self,
            interrupt: crate::actors::player::InterruptId,
            word: i32,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "PlayerWorld::main_player_send_interrupt_with_word is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_send_interrupt_at(
            &mut self,
            interrupt: crate::actors::player::InterruptId,
            position: &bt_core::math::vec3::Vec3,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "PlayerWorld::main_player_send_interrupt_at is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_held(&mut self, held: i32) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_held is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_place(&mut self, position: &bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "PlayerWorld::main_player_place is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_rotation(&mut self, rotation: &bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_rotation is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_control_lock_at(
            &mut self,
            lock: crate::actors::player::ControlLock,
            target: Option<&bt_core::math::vec3::Vec3>,
        ) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_control_lock_at is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_next_position(&mut self) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::main_player_next_position is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_move_to(&mut self, position: &bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "PlayerWorld::main_player_move_to is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_transform(
            &mut self,
            transformation: crate::actors::player::TransformationId,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_transform is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_lock_target(&mut self, target: Option<&bt_core::math::vec3::Vec3>) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_lock_target is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_model_banjo_alone(&mut self, value: u8) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_model_banjo_alone is not called by ",
                "the adapter of World"
            ))
        }
    }

    impl crate::actors::player::state_machine::StateTableWorld for World {
        #[allow(unused_variables)]
        fn state_hook(
            &mut self,
            state: crate::actors::player::PlayerStateId,
            script: crate::actors::player::StateScript,
        ) -> Option<crate::actors::player::StateHook<Self>> {
            unreachable!(concat!(
                "StateTableWorld::state_hook is not called by ",
                "the adapter of World"
            ))
        }
    }

    impl crate::actors::player::party::PartyWorld for World {
        unreached! {
        main_player() -> crate::actors::player::PlayerSlot;
        slot_count() -> i32;
        slot_in_use(player: crate::actors::player::PlayerSlot) -> bool;
        party_mode() -> crate::actors::player::PartyMode;
        member_is_parked(who: crate::actors::player::TransformationId) -> bool;
        velocity_of(player: crate::actors::player::PlayerSlot) -> bt_core::math::vec3::Vec3;
        party_swapped_on_entry() -> bool;
        swap_running() -> bool;
        next_position_of(player: crate::actors::player::PlayerSlot) -> bt_core::math::vec3::Vec3;
        }
        fn park_member(&mut self, _: crate::actors::player::PlayerSlot) {
            unreachable!("park_member is not called by dialog")
        }
        fn follower_transformation(&mut self) -> crate::actors::player::TransformationId {
            unreachable!("follower_transformation is not called by dialog")
        }
        fn controlled_member(&mut self) -> crate::actors::player::TransformationId {
            unreachable!("controlled_member is not called by dialog")
        }
        fn unpark_member(&mut self, _: crate::actors::player::TransformationId) {
            unreachable!("unpark_member is not called by dialog")
        }
        fn parked_map(&mut self, _: crate::actors::player::TransformationId) -> i16 {
            unreachable!("parked_map is not called by dialog")
        }
        fn set_member_controlled(&mut self, _: crate::actors::player::TransformationId, _: i32) {
            unreachable!("set_member_controlled is not called by dialog")
        }
        #[allow(unused_variables)]
        fn is_controlled(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("PlayerWorld::is_controlled is not called by dialog")
        }
        #[allow(unused_variables)]
        fn unpark_player(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PartyWorld::unpark_player is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn party_byte_f9(&mut self) -> i32 {
            unreachable!(concat!(
                "PartyWorld::party_byte_f9 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn init_players(&mut self, count: i32) {
            unreachable!(concat!(
                "PartyWorld::init_players is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn remove_all_players(&mut self) {
            unreachable!(concat!(
                "PartyWorld::remove_all_players is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn spawn_player(&mut self, controller: i32) -> crate::actors::player::PlayerSlot {
            unreachable!(concat!(
                "PartyWorld::spawn_player is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn spawn_partner(
            &mut self,
            of: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerSlot {
            unreachable!(concat!(
                "PartyWorld::spawn_partner is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn remove_player(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PartyWorld::remove_player is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_main_player(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PartyWorld::set_main_player is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn duo_partner(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerSlot {
            unreachable!(concat!(
                "PartyWorld::duo_partner is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_duo_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            state: crate::actors::player::DuoState,
        ) {
            unreachable!(concat!(
                "PartyWorld::set_duo_state is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn split_off(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            how: crate::actors::player::party::duo::SplitOff,
            at: &bt_core::math::vec3::Vec3,
            yaw: f32,
        ) {
            unreachable!(concat!(
                "PartyWorld::split_off is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn rejoin_after_mumbo(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PartyWorld::rejoin_after_mumbo is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn member_died(&mut self) -> i32 {
            unreachable!(concat!(
                "PartyWorld::member_died is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_entered_where_left(&mut self, value: i32) {
            unreachable!(concat!(
                "PartyWorld::set_entered_where_left is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn nearest_player(
            &mut self,
            point: &bt_core::math::vec3::Vec3,
        ) -> (crate::actors::player::PlayerSlot, bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "PartyWorld::nearest_player is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn player_standing_on(
            &mut self,
            marker: crate::actors::framework::markers::MarkerId,
        ) -> crate::actors::player::PlayerSlot {
            unreachable!(concat!(
                "PartyWorld::player_standing_on is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn player_count(&mut self) -> i32 {
            unreachable!(concat!(
                "PartyWorld::player_count is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn recall_clockwork_kazooie(&mut self) {
            unreachable!(concat!(
                "PartyWorld::recall_clockwork_kazooie is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn prepare_player_models(&mut self) {
            unreachable!(concat!(
                "PartyWorld::prepare_player_models is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn finish_player_models(&mut self) {
            unreachable!(concat!(
                "PartyWorld::finish_player_models is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn interrupt_all_players(&mut self) {
            unreachable!(concat!(
                "PartyWorld::interrupt_all_players is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn init_party(&mut self) {
            unreachable!(concat!(
                "PartyWorld::init_party is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn free_party(&mut self) {
            unreachable!(concat!(
                "PartyWorld::free_party is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn party_section_started(&mut self) {
            unreachable!(concat!(
                "PartyWorld::party_section_started is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn leave_at(
            &mut self,
            who: crate::actors::player::TransformationId,
            point: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "PartyWorld::leave_at is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn end_clockwork_kazooie(&mut self) {
            unreachable!(concat!(
                "PartyWorld::end_clockwork_kazooie is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn return_from_clockwork_kazooie(&mut self) {
            unreachable!(concat!(
                "PartyWorld::return_from_clockwork_kazooie is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn hand_back_from_clockwork_kazooie(&mut self) {
            unreachable!(concat!(
                "PartyWorld::hand_back_from_clockwork_kazooie is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn leave_clockwork_kazooie_cutscene(&mut self) {
            unreachable!(concat!(
                "PartyWorld::leave_clockwork_kazooie_cutscene is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn request_rejoin(&mut self) {
            unreachable!(concat!(
                "PartyWorld::request_rejoin is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn hand_back(&mut self, from: crate::actors::player::PlayerSlot, to: i32) {
            unreachable!(concat!(
                "PartyWorld::hand_back is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn start_swap(&mut self) {
            unreachable!(concat!(
                "PartyWorld::start_swap is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn request_regroup(&mut self) {
            unreachable!(concat!(
                "PartyWorld::request_regroup is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn detach_player(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PartyWorld::detach_player is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn reset_drone_walk(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PartyWorld::reset_drone_walk is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn push_control_mask(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            mask: crate::actors::player::ControlMask,
        ) {
            unreachable!(concat!(
                "PartyWorld::push_control_mask is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn pop_control_mask(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PartyWorld::pop_control_mask is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn floor_flags_of(&mut self, player: crate::actors::player::PlayerSlot) -> u32 {
            unreachable!(concat!(
                "PartyWorld::floor_flags_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn floor_height_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PartyWorld::floor_height_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn rotation_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PartyWorld::rotation_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn height_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PartyWorld::height_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_state_timer(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            timer: crate::actors::player::PlayerStateTimerId,
            time: f32,
        ) {
            unreachable!(concat!(
                "PartyWorld::set_state_timer is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_vertical_velocity(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            velocity: f32,
        ) {
            unreachable!(concat!(
                "PartyWorld::set_vertical_velocity is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_physics_scale(&mut self, player: crate::actors::player::PlayerSlot, scale: f32) {
            unreachable!(concat!(
                "PartyWorld::set_physics_scale is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_lock_target(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            target: Option<&bt_core::math::vec3::Vec3>,
        ) {
            unreachable!(concat!(
                "PartyWorld::set_lock_target is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn restore_member_camera(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            who: crate::actors::player::TransformationId,
        ) {
            unreachable!(concat!(
                "PartyWorld::restore_member_camera is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_previous_main(&mut self, main: i32, transformation: i32) {
            unreachable!(concat!(
                "PartyWorld::set_previous_main is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn let_duo_rejoin(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PartyWorld::let_duo_rejoin is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn slot_of_transformation(
            &mut self,
            transformation: crate::actors::player::TransformationId,
        ) -> crate::actors::player::PlayerSlot {
            unreachable!(concat!(
                "PartyWorld::slot_of_transformation is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn is_split_up(&mut self) -> bool {
            unreachable!(concat!(
                "PartyWorld::is_split_up is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn place_parked_pair(&mut self) {
            unreachable!(concat!(
                "PartyWorld::place_parked_pair is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn parked_entrance(&mut self, who: crate::actors::player::TransformationId) -> u8 {
            unreachable!(concat!(
                "PartyWorld::parked_entrance is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn left_at(
            &mut self,
            who: crate::actors::player::TransformationId,
        ) -> (bt_core::math::vec3::Vec3, i32) {
            unreachable!(concat!(
                "PartyWorld::left_at is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_party_byte_fd(&mut self, value: i32) {
            unreachable!(concat!(
                "PartyWorld::set_party_byte_fd is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn update_players(&mut self) {
            unreachable!(concat!(
                "PartyWorld::update_players is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn draw_players(&mut self, list: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!(
                "PartyWorld::draw_players is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn draw_players_last(&mut self, list: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!(
                "PartyWorld::draw_players_last is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn draw_player_overlays(&mut self) {
            unreachable!(concat!(
                "PartyWorld::draw_player_overlays is not called by ",
                "the adapter of World"
            ))
        }
    }

    impl crate::actors::player::input::PlayerInputWorld for World {
        #[allow(unused_variables)]
        fn holds_r(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("PlayerWorld::holds_r is not called by dialog")
        }
        #[allow(unused_variables)]
        fn wants(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            _intent: crate::actors::player::input::Intent,
        ) -> bool {
            unreachable!("PlayerWorld::wants_to_exit_first_person is not called by dialog")
        }
        #[allow(unused_variables)]
        fn button_held(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            button: bt_input::mapping::ControllerButton,
        ) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::button_held is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn button_pressed(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            button: bt_input::mapping::ControllerButton,
        ) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::button_pressed is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn controller_of(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "PlayerInputWorld::controller_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_controller(&mut self, player: crate::actors::player::PlayerSlot, controller: i32) {
            unreachable!(concat!(
                "PlayerInputWorld::set_controller is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn stick_angle_in_view(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PlayerInputWorld::stick_angle_in_view is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn tapped_r(&mut self, player: crate::actors::player::PlayerSlot, frames: i32) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::tapped_r is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn move_ready(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            which: crate::actors::player::input::MoveCheck,
        ) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::move_ready is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn can_rejoin(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::can_rejoin is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn may_move(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::may_move is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn faces_away_from(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            target: &bt_core::math::vec3::Vec3,
            tolerance: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::faces_away_from is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn aims_at(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            target: &bt_core::math::vec3::Vec3,
            tolerance: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::aims_at is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn rumble(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            request: crate::actors::player::input::RumbleRequest,
        ) {
            unreachable!(concat!(
                "PlayerInputWorld::rumble is not called by ",
                "the adapter of World"
            ))
        }
    }

    impl crate::actors::player::vitals::VitalsWorld for World {
        unreached! {
        health_of(transformation: crate::actors::player::TransformationId) -> u8;
        max_health_of(transformation: crate::actors::player::TransformationId) -> u8;
        refill_health_on_change(from: crate::actors::player::TransformationId, to: crate::actors::player::TransformationId);
        init_health();
        health_hud_icon(transformation: crate::actors::player::TransformationId) -> u8;
        show_air_meter(show: bool);
        }
        #[allow(unused_variables)]
        fn health(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "VitalsWorld::health is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn max_health(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "VitalsWorld::max_health is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_health(&mut self, player: crate::actors::player::PlayerSlot, value: i32) {
            unreachable!(concat!(
                "VitalsWorld::set_health is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn pause_air(&mut self, paused: i32) {
            unreachable!(concat!(
                "VitalsWorld::pause_air is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn reset_fall_height(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "VitalsWorld::reset_fall_height is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn enter_water(&mut self, water: i32) {
            unreachable!(concat!(
                "VitalsWorld::enter_water is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn leave_water(&mut self) {
            unreachable!(concat!(
                "VitalsWorld::leave_water is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn init_air(&mut self) {
            unreachable!(concat!(
                "VitalsWorld::init_air is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn save_air(&mut self) {
            unreachable!(concat!(
                "VitalsWorld::save_air is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn forget_air(&mut self) {
            unreachable!(concat!(
                "VitalsWorld::forget_air is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn learn_air_upgrade(&mut self) {
            unreachable!(concat!(
                "VitalsWorld::learn_air_upgrade is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_damage_blocked(&mut self, blocked: i32) {
            unreachable!(concat!(
                "VitalsWorld::set_damage_blocked is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn init_deathmatch_health(&mut self, player: crate::actors::player::PlayerSlot, max: i32) {
            unreachable!(concat!(
                "VitalsWorld::init_deathmatch_health is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_shared_health(&mut self, shared: i32) {
            unreachable!(concat!(
                "VitalsWorld::set_shared_health is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn shared_health(&mut self) -> i32 {
            unreachable!(concat!(
                "VitalsWorld::shared_health is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn update_air(&mut self) {
            unreachable!(concat!(
                "VitalsWorld::update_air is not called by ",
                "the adapter of World"
            ))
        }
    }

    impl crate::actors::player::lifecycle::LifecycleWorld for World {
        unreached! {
        size_factor(player: crate::actors::player::PlayerSlot) -> f32;
        starting_transformation() -> crate::actors::player::TransformationId;
        extent_box(player: crate::actors::player::PlayerSlot) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3);
        extent(player: crate::actors::player::PlayerSlot) -> crate::actors::player::PlayerExtent;
        sphere_extent(player: crate::actors::player::PlayerSlot) -> (f32, f32);
        }
        #[allow(unused_variables)]
        fn movement_class(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::MovementClass {
            unreachable!("PlayerWorld::movement_class is not called by dialog")
        }
        #[allow(unused_variables)]
        fn medium_class(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::MediumClass {
            unreachable!("PlayerWorld::medium_class is not called by dialog")
        }
        #[allow(unused_variables)]
        fn run_step(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            step: crate::actors::player::lifecycle::LifecycleStep,
        ) {
            unreachable!(concat!(
                "LifecycleWorld::run_step is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn new_player(&mut self, slot: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "LifecycleWorld::new_player is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn free_player(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "LifecycleWorld::free_player is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn update_player(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "LifecycleWorld::update_player is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn draw_player(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            list: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!(
                "LifecycleWorld::draw_player is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn draw_overlays(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "LifecycleWorld::draw_overlays is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_active(&mut self, player: crate::actors::player::PlayerSlot, active: i32) {
            unreachable!(concat!(
                "LifecycleWorld::set_active is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn enter_map(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "LifecycleWorld::enter_map is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_transformation(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            transformation: crate::actors::player::TransformationId,
        ) {
            unreachable!(concat!(
                "LifecycleWorld::set_transformation is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn hurt_sound(&mut self, player: crate::actors::player::PlayerSlot, sound: i32) -> bool {
            unreachable!(concat!(
                "LifecycleWorld::hurt_sound is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn is_dragon_kazooie(&mut self) -> bool {
            unreachable!(concat!(
                "LifecycleWorld::is_dragon_kazooie is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn defer_call(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            hook: fn(&mut Self, i32),
            argument: i32,
        ) where
            Self: Sized,
        {
            unreachable!(concat!(
                "LifecycleWorld::defer_call is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn reset_handover_for_game(&mut self) {
            unreachable!(concat!(
                "LifecycleWorld::reset_handover_for_game is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn reset_handover_for_session(&mut self) {
            unreachable!(concat!(
                "LifecycleWorld::reset_handover_for_session is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn clear_shoe_times(&mut self) {
            unreachable!(concat!(
                "LifecycleWorld::clear_shoe_times is not called by ",
                "the adapter of World"
            ))
        }
    }

    impl crate::actors::player::state_machine::StateMachineWorld for World {
        unreached! {
        force_state(player: crate::actors::player::PlayerSlot, way: i32);
        }
        fn set_dialog_value_a(&mut self, slot: PlayerSlot, value: i32) {
            self.log.push(format!("value_a {} {value}", slot.0));
        }
        fn set_dialog_value_b(&mut self, slot: PlayerSlot, value: i32) {
            self.log.push(format!("value_b {} {value}", slot.0));
        }
        fn send_interrupt(
            &mut self,
            slot: PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
        ) -> crate::actors::player::InterruptReply {
            let interrupt = interrupt.0 as u32;
            self.log
                .push(format!("interrupt {} {interrupt:#x}", slot.0));
            crate::actors::player::InterruptReply::ACCEPTED
        }
        fn send_interrupt_with_word(
            &mut self,
            _: crate::actors::player::PlayerSlot,
            _: crate::actors::player::InterruptId,
            _: i32,
        ) -> crate::actors::player::InterruptReply {
            unreachable!("send_interrupt_with_word is not called by dialog")
        }
        #[allow(unused_variables)]
        fn current_state(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!("PlayerWorld::current_state is not called by dialog")
        }
        #[allow(unused_variables)]
        fn state_has(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            state: crate::actors::player::PlayerStateId,
            traits: crate::actors::player::StateTraits,
        ) -> bool {
            unreachable!("PlayerWorld::state_has is not called by dialog")
        }
        #[allow(unused_variables)]
        fn step_timer(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            timer: crate::actors::player::StepTimerId,
        ) -> f32 {
            unreachable!("PlayerWorld::step_timer is not called by dialog")
        }
        #[allow(unused_variables)]
        fn set_step_timer(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            timer: crate::actors::player::StepTimerId,
            value: f32,
        ) {
            unreachable!("PlayerWorld::set_step_timer is not called by dialog")
        }
        #[allow(unused_variables)]
        fn decrement_step_timer(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            timer: crate::actors::player::StepTimerId,
        ) {
            unreachable!("PlayerWorld::decrement_step_timer is not called by dialog")
        }
        #[allow(unused_variables)]
        fn set_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            state: crate::actors::player::PlayerStateId,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::set_state is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn send_interrupt_with_value(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
            value: f32,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "StateMachineWorld::send_interrupt_with_value is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn send_interrupt_at(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
            position: &bt_core::math::vec3::Vec3,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "StateMachineWorld::send_interrupt_at is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn send_interrupt_from(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
            marker: Option<crate::actors::framework::markers::MarkerId>,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "StateMachineWorld::send_interrupt_from is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn queue_interrupt(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::queue_interrupt is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn answer_interrupt(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "StateMachineWorld::answer_interrupt is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn answer_interrupt_carrying(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "StateMachineWorld::answer_interrupt_carrying is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn answer_interrupt_later(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "StateMachineWorld::answer_interrupt_later is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn rest_and_lock(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            lock: crate::actors::player::ControlLock,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::rest_and_lock is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn give_item(&mut self, player: crate::actors::player::PlayerSlot, item: i32, amount: i32) {
            unreachable!(concat!(
                "StateMachineWorld::give_item is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn hit(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            kind: i32,
            from: crate::actors::player::state_machine::HitSource<'_>,
        ) -> bool {
            unreachable!(concat!(
                "StateMachineWorld::hit is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn push(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            kind: i32,
            from: crate::actors::player::state_machine::HitSource<'_>,
        ) -> bool {
            unreachable!(concat!(
                "StateMachineWorld::push is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn throw_from(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            point: &bt_core::math::vec3::Vec3,
            speed: f32,
            fall: f32,
            strong: bool,
        ) -> bool {
            unreachable!(concat!(
                "StateMachineWorld::throw_from is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn shoot(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            shooter: i32,
            kind: i32,
            damage: i32,
            from: &bt_core::math::vec3::Vec3,
        ) -> bool {
            unreachable!(concat!(
                "StateMachineWorld::shoot is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn interrupt_48(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            marker: Option<crate::actors::framework::markers::MarkerId>,
            word: i32,
        ) -> bool {
            unreachable!(concat!(
                "StateMachineWorld::interrupt_48 is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn transform(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            transformation: crate::actors::player::TransformationId,
        ) -> bool {
            unreachable!(concat!(
                "StateMachineWorld::transform is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn held_item_ready_of(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "StateMachineWorld::held_item_ready_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn fall_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::fall_state is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn jump_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::jump_state is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn attack_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            state: crate::actors::player::PlayerStateId,
            in_air: bool,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::attack_state is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn state_from_buttons(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            state: crate::actors::player::PlayerStateId,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::state_from_buttons is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn state_from_flags(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            state: crate::actors::player::PlayerStateId,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::state_from_flags is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_modes(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            animation: crate::actors::player::PlayerAnimUpdateMode,
            yaw: crate::actors::player::YawUpdateMode,
            turn: crate::actors::player::TurnMode,
            physics: crate::actors::player::PlayerPhysicsMode,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::set_modes is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn signal_death(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "StateMachineWorld::signal_death is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn walk_to(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            target: &bt_core::math::vec3::Vec3,
            pace: crate::actors::player::state_machine::WalkPace,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::walk_to is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn retarget_walk(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            target: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::retarget_walk is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn drone_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            request: crate::actors::player::state_machine::DroneRequest<'_>,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::drone_state is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn death_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::death_state is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn hurt_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::hurt_state is not called by ",
                "the adapter of World"
            ))
        }
    }

    impl crate::actors::player::movement::MovementWorld for World {
        unreached! {
        turn_mode(player: crate::actors::player::PlayerSlot) -> crate::actors::player::TurnMode;
        }
        fn player_own_position(&mut self, slot: PlayerSlot) -> Vec3 {
            self.log.push(format!("position {}", slot.0));
            Vec3::new(1.0, 2.0, 3.0)
        }
        fn player_own_yaw(&mut self, _: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!("player_own_yaw is not called by dialog")
        }
        #[allow(unused_variables)]
        fn physics_mode(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerPhysicsMode {
            unreachable!(concat!(
                "MovementWorld::physics_mode is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn path_tangent(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "MovementWorld::path_tangent is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn leave_path(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "MovementWorld::leave_path is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn enter_path_at(&mut self, player: crate::actors::player::PlayerSlot, progress: f32) {
            unreachable!(concat!(
                "MovementWorld::enter_path_at is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_physics_mode(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            mode: crate::actors::player::PlayerPhysicsMode,
        ) {
            unreachable!(concat!(
                "MovementWorld::set_physics_mode is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn update_ground_tracker(
            &mut self,
            tracker: crate::actors::player::movement::GroundTrackerRef,
        ) {
            unreachable!(concat!(
                "MovementWorld::update_ground_tracker is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn tracker_floor_height(
            &mut self,
            tracker: crate::actors::player::movement::GroundTrackerRef,
        ) -> f32 {
            unreachable!(concat!(
                "MovementWorld::tracker_floor_height is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn tracker_floor_normal(
            &mut self,
            tracker: crate::actors::player::movement::GroundTrackerRef,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "MovementWorld::tracker_floor_normal is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn tracker_step_height(
            &mut self,
            tracker: crate::actors::player::movement::GroundTrackerRef,
        ) -> f32 {
            unreachable!(concat!(
                "MovementWorld::tracker_step_height is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_tracker_position(
            &mut self,
            tracker: crate::actors::player::movement::GroundTrackerRef,
            position: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "MovementWorld::set_tracker_position is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_tracker_skip(
            &mut self,
            tracker: crate::actors::player::movement::GroundTrackerRef,
            skip: crate::world::spatial::SurfaceFlags,
        ) {
            unreachable!(concat!(
                "MovementWorld::set_tracker_skip is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn mover_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::subsystems::collision::mover::MoverState<Self> {
            unreachable!(concat!(
                "MovementWorld::mover_state is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_mover_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            state: crate::subsystems::collision::mover::MoverState<Self>,
        ) {
            unreachable!(concat!(
                "MovementWorld::set_mover_state is not called by ",
                "the adapter of World"
            ))
        }
    }

    impl crate::actors::player::collision::PlayerCollisionWorld for World {
        fn player_marker(&mut self, slot: PlayerSlot) -> Option<MarkerId> {
            self.log.push(format!("player_marker {}", slot.0));
            self.player_marker
        }
        fn water_found(&mut self, _: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("water_found is not called by dialog")
        }
        fn water_height(&mut self, _: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!("water_height is not called by dialog")
        }
        fn water_flags(&mut self, _: crate::actors::player::PlayerSlot) -> u32 {
            unreachable!("water_flags is not called by dialog")
        }
        #[allow(unused_variables)]
        fn marker_collidable(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerCollisionWorld::marker_collidable is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn water_triangle_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::world::spatial::CollisionTriangle {
            unreachable!(concat!(
                "PlayerCollisionWorld::water_triangle_of is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn surface_kind(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "PlayerCollisionWorld::surface_kind is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn hit_sphere_position(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            sphere: usize,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerCollisionWorld::hit_sphere_position is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn can_grab_ledge(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerCollisionWorld::can_grab_ledge is not called by ",
                "the adapter of World"
            ))
        }
    }

    impl crate::actors::player::appearance::AppearanceWorld for World {
        unreached! {
        set_appearance_camera_switch(slot: crate::actors::player::PlayerSlot, on: bool);
        appearance_heading(slot: crate::actors::player::PlayerSlot) -> Option<f32>;
        }
        fn model_point(
            &mut self,
            _: crate::actors::player::PlayerSlot,
            _: i32,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!("model_point is not called by dialog")
        }
        #[allow(unused_variables)]
        fn model_mid_point(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "AppearanceWorld::model_mid_point is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn bone_position(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            bone: i32,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "AppearanceWorld::bone_position is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn model_alpha(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "AppearanceWorld::model_alpha is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn reload_model(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "AppearanceWorld::reload_model is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn draw_model(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            list: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!(
                "AppearanceWorld::draw_model is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_expression(&mut self, player: crate::actors::player::PlayerSlot, expression: i32) {
            unreachable!(concat!(
                "AppearanceWorld::set_expression is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_backpack_pose(&mut self, player: crate::actors::player::PlayerSlot, mode: u32) {
            unreachable!(concat!(
                "AppearanceWorld::set_backpack_pose is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn make_invisible(&mut self, player: crate::actors::player::PlayerSlot, time: f32) {
            unreachable!(concat!(
                "AppearanceWorld::make_invisible is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn squash(&mut self, player: crate::actors::player::PlayerSlot, kind: i32) {
            unreachable!(concat!(
                "AppearanceWorld::squash is not called by ",
                "the adapter of World"
            ))
        }
    }

    impl crate::actors::player::effects::PlayerEffectsWorld for World {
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
        fn play_sound_plain(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            sound: i32,
            pitch: f32,
        ) {
            unreachable!(concat!(
                "PlayerEffectsWorld::play_sound_plain is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn play_voice(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            sound: i32,
            pitch: f32,
        ) {
            unreachable!(concat!(
                "PlayerEffectsWorld::play_voice is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn play_step_sound(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            second_list: bool,
        ) {
            unreachable!(concat!(
                "PlayerEffectsWorld::play_step_sound is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn start_source(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            source: Option<bt_audio::sfx::SourceId>,
            script: crate::actors::framework::world::SoundScriptRef,
        ) -> bt_audio::sfx::SourceId {
            unreachable!(concat!(
                "PlayerEffectsWorld::start_source is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn refresh_footsteps(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerEffectsWorld::refresh_footsteps is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn alarm_beep(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            previous: f32,
            time: f32,
        ) {
            unreachable!(concat!(
                "PlayerEffectsWorld::alarm_beep is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_cough(&mut self, player: crate::actors::player::PlayerSlot, state: i32) {
            unreachable!(concat!(
                "PlayerEffectsWorld::set_cough is not called by ",
                "the adapter of World"
            ))
        }
    }

    impl crate::actors::player::abilities::AbilitiesWorld for World {
        unreached! {
        is_egg(marker: crate::actors::framework::markers::MarkerId) -> bool;
        egg_owner(egg: crate::actors::framework::markers::MarkerId) -> crate::actors::player::PlayerSlot;
        init_taxi_pack();
        free_taxi_pack();
        }
        #[allow(unused_variables)]
        fn touch_attack(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::AttackKind {
            unreachable!(concat!(
                "AbilitiesWorld::touch_attack is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn walk_to_actor(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            point: &bt_core::math::vec3::Vec3,
            actor: crate::actors::framework::markers::MarkerId,
        ) {
            unreachable!(concat!(
                "AbilitiesWorld::walk_to_actor is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn hand_item(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            item: i32,
            receiver: crate::actors::framework::markers::MarkerId,
        ) -> bool {
            unreachable!(concat!(
                "AbilitiesWorld::hand_item is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn hold_item(&mut self, player: crate::actors::player::PlayerSlot, item: i32) {
            unreachable!(concat!(
                "AbilitiesWorld::hold_item is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn use_held_item(&mut self, player: crate::actors::player::PlayerSlot, item: i32) {
            unreachable!(concat!(
                "AbilitiesWorld::use_held_item is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn release_held(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "AbilitiesWorld::release_held is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn select_egg(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            wanted: crate::actors::player::EggKind,
        ) {
            unreachable!(concat!(
                "AbilitiesWorld::select_egg is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_unlimited_eggs(&mut self, player: crate::actors::player::PlayerSlot, time: f32) {
            unreachable!(concat!(
                "AbilitiesWorld::set_unlimited_eggs is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_shoes(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            mode: crate::actors::player::ShoesMode,
        ) {
            unreachable!(concat!(
                "AbilitiesWorld::set_shoes is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn set_first_person(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            mode: crate::actors::player::FirstPersonMode,
        ) {
            unreachable!(concat!(
                "AbilitiesWorld::set_first_person is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn allow_first_person(&mut self, player: crate::actors::player::PlayerSlot, allowed: i32) {
            unreachable!(concat!(
                "AbilitiesWorld::allow_first_person is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn shot_ray(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "AbilitiesWorld::shot_ray is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn change_ammo(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            egg: crate::actors::player::EggKind,
            delta: i32,
        ) -> i16 {
            unreachable!(concat!(
                "AbilitiesWorld::change_ammo is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn spend_item(
            &mut self,
            state: &mut i32,
            failure: i32,
            success: i32,
            item: i32,
            amount: i32,
        ) {
            unreachable!(concat!(
                "AbilitiesWorld::spend_item is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn egg_impact(
            &mut self,
            egg: crate::actors::framework::markers::MarkerId,
        ) -> (
            bt_core::math::vec3::Vec3,
            crate::actors::player::EggKind,
            i16,
        ) {
            unreachable!(concat!(
                "AbilitiesWorld::egg_impact is not called by ",
                "the adapter of World"
            ))
        }
        #[allow(unused_variables)]
        fn egg_hit_kind(&mut self, egg: crate::actors::player::EggKind) -> u8 {
            unreachable!(concat!(
                "AbilitiesWorld::egg_hit_kind is not called by ",
                "the adapter of World"
            ))
        }
    }

    impl crate::actors::player::states::PlayerStatesWorld for World {
        #[allow(unused_variables)]
        fn drone_enter(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::drone_enter is not called by the test world")
        }
        #[allow(unused_variables)]
        fn drone_update(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::drone_update is not called by the test world")
        }
        #[allow(unused_variables)]
        fn drone_exit(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::drone_exit is not called by the test world")
        }
        #[allow(unused_variables)]
        fn drone_interrupt(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::drone_interrupt is not called by the test world")
        }
        #[allow(unused_variables)]
        fn clamp_look_pitch(&mut self, pitch: f32) -> f32 {
            unreachable!("PlayerStatesWorld::clamp_look_pitch is not called by the test world")
        }
        #[allow(unused_variables)]
        fn trigger_death(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::trigger_death is not called by the test world")
        }
        #[allow(unused_variables)]
        fn announce_death(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::announce_death is not called by the test world")
        }
        #[allow(unused_variables)]
        fn start_death(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            speed: f32,
            vertical_velocity: f32,
            gravity: f32,
        ) {
            unreachable!("PlayerStatesWorld::start_death is not called by the test world")
        }
        #[allow(unused_variables)]
        fn start_death_with_camera(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            speed: f32,
            vertical_velocity: f32,
            gravity: f32,
            camera_height: f32,
        ) {
            unreachable!(
                "PlayerStatesWorld::start_death_with_camera is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn update_death(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::update_death is not called by the test world")
        }
        #[allow(unused_variables)]
        fn leave_death(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::leave_death is not called by the test world")
        }
        #[allow(unused_variables)]
        fn start_death_in_place(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            camera_height: f32,
        ) {
            unreachable!("PlayerStatesWorld::start_death_in_place is not called by the test world")
        }
        #[allow(unused_variables)]
        fn update_death_in_place(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::update_death_in_place is not called by the test world")
        }
        #[allow(unused_variables)]
        fn leave_death_in_place(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::leave_death_in_place is not called by the test world")
        }
        #[allow(unused_variables)]
        fn answer_death_interrupt(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(
                "PlayerStatesWorld::answer_death_interrupt is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn set_death_terminal_velocity(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(
                "PlayerStatesWorld::set_death_terminal_velocity is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn land_hard(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::land_hard is not called by the test world")
        }
        #[allow(unused_variables)]
        fn crouch_next_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            next: crate::actors::player::PlayerStateId,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!("PlayerStatesWorld::crouch_next_state is not called by the test world")
        }
        #[allow(unused_variables)]
        fn stand_next_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            next: crate::actors::player::PlayerStateId,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!("PlayerStatesWorld::stand_next_state is not called by the test world")
        }
        #[allow(unused_variables)]
        fn apply_walk_speed(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::apply_walk_speed is not called by the test world")
        }
        #[allow(unused_variables)]
        fn walk_max_speed(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!("PlayerStatesWorld::walk_max_speed is not called by the test world")
        }
        #[allow(unused_variables)]
        fn jump_scratch_word(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!("PlayerStatesWorld::jump_scratch_word is not called by the test world")
        }
        #[allow(unused_variables)]
        fn enter_kazooie_state(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::enter_kazooie_state is not called by the test world")
        }
        #[allow(unused_variables)]
        fn leave_kazooie_state(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::leave_kazooie_state is not called by the test world")
        }
        #[allow(unused_variables)]
        fn apply_kazooie_walk_speed(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(
                "PlayerStatesWorld::apply_kazooie_walk_speed is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn kazooie_jump_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!("PlayerStatesWorld::kazooie_jump_state is not called by the test world")
        }
        #[allow(unused_variables)]
        fn kazooie_stand_next_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            next: crate::actors::player::PlayerStateId,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(
                "PlayerStatesWorld::kazooie_stand_next_state is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn answer_first_person_interrupt(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(
                "PlayerStatesWorld::answer_first_person_interrupt is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn link_clockwork(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            other: crate::actors::player::PlayerSlot,
        ) {
            unreachable!("PlayerStatesWorld::link_clockwork is not called by the test world")
        }
        #[allow(unused_variables)]
        fn first_person_profile_values(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (f32, f32, f32) {
            unreachable!(
                "PlayerStatesWorld::first_person_profile_values is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn first_person_aim_values(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (f32, f32) {
            unreachable!(
                "PlayerStatesWorld::first_person_aim_values is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn apply_first_person_camera(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(
                "PlayerStatesWorld::apply_first_person_camera is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn touch_other_players(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerStatesWorld::touch_other_players is not called by the test world")
        }
        #[allow(unused_variables)]
        fn update_first_person_movement(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(
                "PlayerStatesWorld::update_first_person_movement is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn pace_first_person_animation(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            speed: f32,
        ) {
            unreachable!(
                "PlayerStatesWorld::pace_first_person_animation is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn first_person_view_model_placement(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3) {
            unreachable!(
                "PlayerStatesWorld::first_person_view_model_placement is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn evaluate_first_person_animation(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            which: i32,
        ) {
            unreachable!(
                "PlayerStatesWorld::evaluate_first_person_animation is not called by the test world"
            )
        }
        #[allow(unused_variables)]
        fn draw_first_person_overlay(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(
                "PlayerStatesWorld::draw_first_person_overlay is not called by the test world"
            )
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
