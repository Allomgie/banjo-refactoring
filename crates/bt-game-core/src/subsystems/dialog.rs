//! The dialog front end.
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the dialog id [`DialogId`] (T28) and
//! the hooks [`DialogHooks`] of who starts a dialog, the state [`Dialog`] (S13,
//! generic over the world) with [`Conversation`], the state trait
//! [`DialogState`] (F13) and the service trait [`DialogWorld`] (F33 and the
//! methods `g4/dialog.md` adds). The module is one file (`g4/dialog.md` section
//! 6), which the functions of `core2/1E99980.c` (the dialog part),
//! `core2/1EAEB40.c` and `overlays/ba/dialog.c` fill.
//!
//! Original globals: `D_8012B430` to `D_8012B432` and `D_801288B0` are
//! [`Dialog`]. The records of 4d L3's leaves are provisional.

use crate::actors::framework::markers::MarkerId;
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

/// See [`LineCode`]: what the start of a dialog and the queue carry.
pub struct StartRequest<W> {
    marker: std::marker::PhantomData<fn(&mut W)>,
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
}

#[cfg(test)]
mod tests {
    use super::*;

    struct World;

    #[test]
    fn a_hook_table_is_copy_and_defaults_to_no_hooks() {
        let hooks = DialogHooks::<World>::default();
        let copy = hooks;
        assert!(hooks.on_close.is_none() && copy.on_page.is_none() && copy.on_choice.is_none());
    }
}
