//! `subsystems::dialog::exec::script`: the conversation interpreter's data and its line-level functions
//! (`overlays/gc/dialog/exec.c`, plan `plans/4d/l3/exec.md` T1 to T6, T9, F6 to F10, F16, F24, F25).
//!
//! A dialog asset holds two sides' line tables; [`parse_script`] reads them, [`step_script`] runs the
//! commands between the lines, and [`choice_line`] and [`value_line`] put the owner's choice or numbers into
//! the line shown ([`substitute`] writes it into the conversation's output block, which a zoombox reads live).
//!
//! # Provenance
//!
//! | Original | Rust |
//! |---|---|
//! | `func_808002E4_gcdialogexec` | [`count_marks`] |
//! | `func_80800350_gcdialogexec` | [`substitute`] |
//! | `func_80800478_gcdialogexec` | [`raise_event`] |
//! | `func_8080052C_gcdialogexec` | [`open_extra_box`] |
//! | `func_8080064C_gcdialogexec` | [`step_script`] |
//! | `func_80801038_gcdialogexec` | [`parse_script`] |
//! | `func_80801DB4_gcdialogexec` | [`choice_line`] |
//! | `func_80802020_gcdialogexec` | [`value_line`] |
//!
//! The original's block `D_801289D0` (the conversation, +0x000 to +0x184) is the root's
//! [`Conversation`](crate::subsystems::dialog::Conversation) with this module's [`ConversationScript`]
//! (`exec`): the fields only the interpreter touches (the output and the extra text, the asset, the line
//! tables and their indices, the counters, the answer, the player). The line tables are vectors (D-20: the
//! heap blocks `heap_alloc(count * 8)`), each line the code and the text it points to.
//!
//! # World
//!
//! Everything the interpreter asks of the rest of the game is a method of [`ExecWorld`]: the player's talk
//! state, the music's duck, the kit's notices to the owner, the dialog asset and the string table, the
//! buttons, the camera's shots and the conversation's zoomboxes. The zoomboxes are the root's fields
//! (`Option<Box<Zoombox>>`); a request to one is a call by its place ([`ConversationBox`]), as the root's own
//! `update_conversation_zoombox` is, because the oracle compares the library's entry points as calls.
//!
//! # Equivalence decisions
//!
//! * The count of a side's lines is its vector's length; a line index beside it (the original reads
//!   beside the heap block) panics.
//! * The two sides' hooks live in the root's `Dialog::hooks` (close, page, choice) and, for a scripted
//!   dialog, in `Dialog::script_hook` (the value hook of the scripted start, a different function type
//!   in one original slot).
//!
//! # Panics (glitch candidates, DEVIATIONS)
//!
//! * "dialog text beside the output": [`substitute`] writes past the output's 0x100 bytes (the original
//!   writes on unchecked).
//! * "extra text beside its buffer": the extra box's string does not fit its 0x28 bytes.
//! * "dialog value text beside its buffer": the numbers of [`value_line`] do not fit the 16 bytes of the
//!   original's stack buffer.
//! * "line beside the side's table": a line index beside a side's table.
//! * "dialog asset read beside its block": [`parse_script`] reads past the asset.
//! * "extra string beside the scale table": the extra box's string number is not one of the 4 scales.

use bt_assets::cache::AssetData;
use bt_assets::text::dialog::{ALTERNATE_TEXT_MARKER, has_alternate_marker};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;
use bt_core::util::append_int_styled;

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::PlayerSlot;
use crate::subsystems::dialog::zoombox::record::TextRef;
use crate::subsystems::dialog::zoombox::{VoiceMode, ZoomboxListener};
use crate::subsystems::dialog::{
    ConversationBox, ConversationFlags, DialogState, MarkerQuery, Portrait, ShotCode, StartOptions,
    Zoombox, owner_matches,
};

/// The bytes of the conversation's text buffer (+0x000).
pub const OUTPUT_BYTES: usize = 0x100;
/// The bytes of the extra box's text buffer (+0x130).
pub const EXTRA_TEXT_BYTES: usize = 0x28;
/// The bytes of the stack buffer [`value_line`] collects its numbers in.
pub const VALUE_BUFFER_BYTES: usize = 16;
/// The number of scales the extra box's table holds (`D_80802EA0_gcdialogexec`, 4 floats).
pub const EXTRA_SCALES: usize = 4;

/// The substitution mark of a line (`~`).
const MARK: u8 = 0x7E;
/// The substitution mark of a line in the alternate text set.
const ALTERNATE_MARK: u8 = 0xAE;
/// The control codes [`substitute`] puts around a replacement.
const CODE_START: [u8; 2] = [0xFD, 0x68];
const CODE_END: [u8; 2] = [0xFD, 0x6C];

/// T1 \[fixed; O2 newtype: the code comes from the dialog asset, and the interpreter has no reaction to
/// most negative codes\]. A line's code: a speaker (0 and up: the portrait is the code + 12) or a command.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LineCode(pub i16);

impl LineCode {
    /// The owner is asked (phase 2) or the side waits (`step_script`).
    pub const SKIP: LineCode = LineCode(-1);
    /// The extra box's string number follows (`extra_string`); phase 11 shows it.
    pub const PAUSE: LineCode = LineCode(-2);
    /// The side's box slides in on the other side's turn.
    pub const SWAP: LineCode = LineCode(-4);
    /// The side's box closes.
    pub const CLOSE_SIDE: LineCode = LineCode(-5);
    /// The side's box is handed over to the next dialog.
    pub const HAND_OVER: LineCode = LineCode(-6);
    /// The side's speaker changes.
    pub const CHANGE_SPEAKER: LineCode = LineCode(-7);
    /// An event for the owner's hook and the kit (its value is the first byte of the text).
    pub const EVENT: LineCode = LineCode(-8);
    /// A camera shot (its number is the first byte of the text).
    pub const CAMERA: LineCode = LineCode(-9);
    /// The next lines are the answers of a choice.
    pub const CHOICE: LineCode = LineCode(-10);
    /// The next line's marks are numbers from the owner.
    pub const VALUE: LineCode = LineCode(-11);

    /// The speaker of a line with a code of 0 and up: the portrait is the code plus 12 (16 bits,
    /// wrapping).
    #[must_use]
    pub fn portrait(self) -> Portrait {
        Portrait(self.0.wrapping_add(12))
    }

    /// The command a code is, `None` for a code without a case (a speaker, or a negative code no reader
    /// reacts to).
    #[must_use]
    pub fn command(self) -> Option<ScriptCommand> {
        match self {
            LineCode::SKIP => Some(ScriptCommand::Skip),
            LineCode::PAUSE => Some(ScriptCommand::Pause),
            LineCode::SWAP => Some(ScriptCommand::Swap),
            LineCode::CLOSE_SIDE => Some(ScriptCommand::CloseSide),
            LineCode::HAND_OVER => Some(ScriptCommand::HandOver),
            LineCode::CHANGE_SPEAKER => Some(ScriptCommand::ChangeSpeaker),
            LineCode::EVENT => Some(ScriptCommand::Event),
            LineCode::CAMERA => Some(ScriptCommand::Camera),
            LineCode::CHOICE => Some(ScriptCommand::Choice),
            LineCode::VALUE => Some(ScriptCommand::Value),
            _ => None,
        }
    }
}

/// The commands the interpreter knows, derived from a [`LineCode`] where it decodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScriptCommand {
    /// [`LineCode::SKIP`].
    Skip,
    /// [`LineCode::PAUSE`].
    Pause,
    /// [`LineCode::SWAP`].
    Swap,
    /// [`LineCode::CLOSE_SIDE`].
    CloseSide,
    /// [`LineCode::HAND_OVER`].
    HandOver,
    /// [`LineCode::CHANGE_SPEAKER`].
    ChangeSpeaker,
    /// [`LineCode::EVENT`].
    Event,
    /// [`LineCode::CAMERA`].
    Camera,
    /// [`LineCode::CHOICE`].
    Choice,
    /// [`LineCode::VALUE`].
    Value,
}

/// T2 \[fixed; O14: the table's pointer as a [`TextRef`]\]. One line of a side's table (8 bytes in the
/// original: the code and the pointer to the line's text or the command's argument bytes).
#[derive(Clone, Debug, PartialEq)]
pub struct ScriptLine {
    /// The line's code.
    pub code: LineCode,
    /// The text, or for a command the bytes it takes (the first is its value).
    pub text: TextRef,
}

/// T5 \[fixed; O3: one byte, named views\]. +0x11C, +0x11D: a side's flags. Bits 7..6 are the side's box
/// *kept* for the next dialog (written 0 and 1, tested against 0 and 2: kept raw); bits 5..4 are *busy* (a
/// swap or close of the side is under way: written 0 and 1, tested against 0).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SideFlags(pub u8);

impl SideFlags {
    /// Bits 7..6: the box is kept (0, 1, or 2 and 3 as the asset drew them).
    #[must_use]
    pub fn kept(self) -> u8 {
        self.0 >> 6
    }

    /// Stores bits 7..6 (two bits, as the original's bit field).
    pub fn set_kept(&mut self, value: u8) {
        self.0 = (self.0 & 0x3F) | ((value & 3) << 6);
    }

    /// Bits 5..4: whether a swap or close of the side is under way (either bit).
    #[must_use]
    pub fn busy(self) -> bool {
        self.0 & 0x30 != 0
    }

    /// Stores bits 5..4 as 1 or 0 (the original stores the 2-bit field 1 and 0).
    pub fn set_busy(&mut self, on: bool) {
        self.0 = (self.0 & !0x30) | if on { 0x10 } else { 0 };
    }
}

/// T6 \[fixed; O3\]. +0x15F: four counters of two bits; each wraps (a store keeps the low two bits).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BoxCounters(pub u8);

impl BoxCounters {
    /// Bits 7..6: the boxes that slid in.
    #[must_use]
    pub fn slid_in(self) -> u8 {
        self.0 >> 6
    }
    /// Bits 5..4: the boxes that closed.
    #[must_use]
    pub fn closed(self) -> u8 {
        (self.0 >> 4) & 3
    }
    /// Bits 3..2: the boxes that were reset.
    #[must_use]
    pub fn reset(self) -> u8 {
        (self.0 >> 2) & 3
    }
    /// Bits 1..0: the closes still to come while the conversation advances.
    #[must_use]
    pub fn pending_closes(self) -> u8 {
        self.0 & 3
    }
    /// Stores bits 7..6.
    pub fn set_slid_in(&mut self, value: u8) {
        self.0 = (self.0 & 0x3F) | ((value & 3) << 6);
    }
    /// Stores bits 5..4.
    pub fn set_closed(&mut self, value: u8) {
        self.0 = (self.0 & 0xCF) | ((value & 3) << 4);
    }
    /// Stores bits 3..2.
    pub fn set_reset(&mut self, value: u8) {
        self.0 = (self.0 & 0xF3) | ((value & 3) << 2);
    }
    /// Stores bits 1..0.
    pub fn set_pending_closes(&mut self, value: u8) {
        self.0 = (self.0 & 0xFC) | (value & 3);
    }
}

impl ConversationFlags {
    /// Bit 7 (`idx`): the side whose line the interpreter is on.
    #[must_use]
    pub fn side(self) -> usize {
        usize::from(self.0 & ConversationFlags::SECOND_SIDE != 0)
    }

    /// Stores bit 7.
    pub fn set_side(&mut self, side: usize) {
        self.0 = (self.0 & !ConversationFlags::SECOND_SIDE)
            | if side & 1 != 0 {
                ConversationFlags::SECOND_SIDE
            } else {
                0
            };
    }

    /// Bit 6: the next dialog opens on the boxes kept.
    #[must_use]
    pub fn open_next(self) -> bool {
        self.0 & ConversationFlags::OPEN_NEXT != 0
    }

    /// Stores bit 6.
    pub fn set_open_next(&mut self, on: bool) {
        self.set_bits(ConversationFlags::OPEN_NEXT, on);
    }

    /// Bit 5 (`opening` of the frame's view): a box is to open.
    #[must_use]
    pub fn opening_box(self) -> bool {
        self.0 & ConversationFlags::SLIDING != 0
    }

    /// Stores bit 5.
    pub fn set_opening_box(&mut self, on: bool) {
        self.set_bits(ConversationFlags::SLIDING, on);
    }

    /// Bit 3: the unattended-in-a-special-sequence guard.
    #[must_use]
    pub fn result_line_guard(self) -> bool {
        self.0 & ConversationFlags::RESULT_LINE_GUARD != 0
    }

    /// Bit 2: the interpreter runs the script (phase 6).
    #[must_use]
    pub fn advancing(self) -> bool {
        self.0 & ConversationFlags::ADVANCING != 0
    }

    /// Stores bit 2.
    pub fn set_advancing(&mut self, on: bool) {
        self.set_bits(ConversationFlags::ADVANCING, on);
    }

    /// Bits 1..0: the substitution counter.
    #[must_use]
    pub fn substitutions(self) -> u8 {
        self.0 & ConversationFlags::SUBSTITUTIONS
    }

    /// Stores bits 1..0 (two bits: the counter wraps).
    pub fn set_substitutions(&mut self, value: u8) {
        self.0 = (self.0 & !ConversationFlags::SUBSTITUTIONS)
            | (value & ConversationFlags::SUBSTITUTIONS);
    }

    fn set_bits(&mut self, bits: u8, on: bool) {
        if on {
            self.0 |= bits;
        } else {
            self.0 &= !bits;
        }
    }
}

/// T9 \[fixed; R-field\]. The conversation's bytes only the interpreter touches.
#[derive(Clone, Debug)]
pub struct ConversationScript {
    /// +0x000: the text of the line shown, with its substitutions (a block of its own, so that a zoombox's
    /// [`TextRef`] points into it; 0x100 bytes).
    pub output: AssetData,
    /// +0x100: the dialog asset.
    pub asset: Option<AssetData>,
    /// +0x104, +0x114: the two sides' lines (D-20: the heap tables become vectors; the counts are their
    /// lengths).
    pub lines: [Vec<ScriptLine>; 2],
    /// +0x10C: the text of each side's current line.
    pub texts: [Option<TextRef>; 2],
    /// +0x116: each side's line index.
    pub line_index: [u8; 2],
    /// +0x130: the extra box's text (0x28 bytes).
    pub extra_text: AssetData,
    /// +0x158: the extra box's string, -1 for none (compared as it is: any negative value means none).
    pub extra_string: i8,
    /// +0x15A: the options of the running dialog.
    pub options: StartOptions,
    /// +0x15D: the boxes of the dialog.
    pub box_total: u8,
    /// +0x15F.
    pub counters: BoxCounters,
    /// +0x160: the answer, -1 none, 0 or 1.
    pub answer: i8,
    /// +0x164: the dialog before.
    pub previous: i16,
    /// +0x167: the caller's portrait (the low byte of the start's argument).
    pub caller_portrait: u8,
    /// +0x17C: the player the dialog talks to.
    pub player: PlayerSlot,
}

impl Default for ConversationScript {
    fn default() -> ConversationScript {
        ConversationScript {
            output: AssetData::from_vec(vec![0; OUTPUT_BYTES]),
            asset: None,
            lines: [Vec::new(), Vec::new()],
            texts: [None, None],
            line_index: [0; 2],
            extra_text: AssetData::from_vec(vec![0; EXTRA_TEXT_BYTES]),
            extra_string: 0,
            options: StartOptions(0),
            box_total: 0,
            counters: BoxCounters(0),
            answer: 0,
            previous: 0,
            caller_portrait: 0,
            player: PlayerSlot(0),
        }
    }
}

impl PartialEq for ConversationScript {
    /// The blocks by their bytes (an [`AssetData`] has no equality of its own), the rest field by field.
    fn eq(&self, other: &ConversationScript) -> bool {
        *self.output.bytes() == *other.output.bytes()
            && *self.extra_text.bytes() == *other.extra_text.bytes()
            && self.asset.as_ref().map(|asset| asset.bytes().clone())
                == other.asset.as_ref().map(|asset| asset.bytes().clone())
            && self.lines == other.lines
            && self.texts == other.texts
            && self.line_index == other.line_index
            && self.extra_string == other.extra_string
            && self.options == other.options
            && self.box_total == other.box_total
            && self.counters == other.counters
            && self.answer == other.answer
            && self.previous == other.previous
            && self.caller_portrait == other.caller_portrait
            && self.player == other.player
    }
}

/// What the interpreter asks of the world (D-27): one method per callee of the original outside this
/// TU (the zoombox library's entry points, by the box's place). Every call is a stub of the oracle.
pub trait ExecWorld: DialogState + MarkerQuery {
    // ---- the player and the music
    /// `func_800F54E4`: the main player's slot.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800A9C98`: a special sequence runs.
    fn in_special_sequence(&mut self) -> bool;
    /// `func_800F6438`: whether the slot holds a player in play.
    fn player_present(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F82D4`: sets the player's talking state (mode 0 releases it).
    fn set_player_talking(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800F8300`: sets the player's talking state with a point to face.
    fn set_player_talking_towards(&mut self, player: PlayerSlot, mode: i32, target: &Vec3);
    /// `func_800F5B0C`: the player's top control lock.
    fn player_talk_mode(&mut self, player: PlayerSlot) -> i32;
    /// `func_800FEC60(0)`: the music's duck 0 is added.
    fn add_music_duck(&mut self);
    /// `func_800FECB8(0)`: the music's duck 0 is removed.
    fn remove_music_duck(&mut self);
    // ---- the owner (the kit's talk, 4a)
    /// The owner's marker has bit 0 of its halfword +0x18 (it takes the kit's dialog notices).
    fn owner_takes_notices(&mut self, owner: MarkerId) -> bool;
    /// `_subaddiedialog_entrypoint_12`: the dialog ended with this answer.
    fn notify_dialog_ended(&mut self, owner: MarkerId, dialog: i32, answer: i32);
    /// `_subaddiedialog_entrypoint_13`: an event of the dialog.
    fn notify_dialog_event(&mut self, owner: MarkerId, dialog: i32, value: i32);
    /// `_subaddiedialog_entrypoint_14`: the owner's choice or number for a line.
    fn ask_owner_value(&mut self, owner: MarkerId, dialog: i32, index: i32) -> i32;
    /// `_subaddiedialog_entrypoint_15`: whether the owner wants the dialog to wait at this line (1).
    fn ask_owner_to_wait(&mut self, owner: MarkerId, dialog: i32, index: i32) -> i32;
    // ---- assets, strings, input, sound, camera
    /// `_gldialog_entrypoint_4`: opens the dialog asset; the block the language's lines start at.
    fn open_dialog_asset(&mut self, dialog: i32) -> TextRef;
    /// `_gldialog_entrypoint_5`: releases the dialog asset.
    fn release_dialog_asset(&mut self, dialog: i32);
    /// `_gldbstring_entrypoint_0`, `_1`, `_2`: the extra box's string `string` of the string table
    /// 0x1865, found and released.
    fn extra_box_string(&mut self, string: i32) -> TextRef;
    /// `D_80802EA0_gcdialogexec`: the extra box's scales (4 floats, ROM content: the world holds them).
    fn extra_box_scales(&self) -> [f32; EXTRA_SCALES];
    /// `func_80015ECC` and `func_80015F5C` (menu input) or `func_80015E80` and `func_80015F28`: the two
    /// buttons' states of the frame (1 on the frame a button goes down).
    fn dialog_buttons(&mut self, menu_input: bool) -> [i32; 2];
    /// `func_80015F0C`: whether the advance button is held.
    fn advance_held(&mut self, menu_input: bool) -> bool;
    /// `_gcaudiolist_entrypoint_0`: a sound of the sound list.
    fn play_list_sound(&mut self, sound: i32);
    /// `_gcdialogcamera_entrypoint_10`: the dialog camera's shot `shot` (the conversation's block is the
    /// first argument of the original).
    fn show_camera_shot(&mut self, shot: ShotCode, argument: i32);
    // ---- the conversation's zoomboxes, by place
    /// `_gczoombox_entrypoint_5`: a new zoombox in its closed state.
    fn create_zoombox(
        &mut self,
        y: i32,
        portrait: Portrait,
        voice_mode: VoiceMode,
        right_side: bool,
        listener: Option<ZoomboxListener>,
    ) -> Box<Zoombox>;
    /// `_gczoombox_entrypoint_0`: frees the box of that place (nothing for none) and empties the slot.
    fn free_conversation_zoombox(&mut self, which: ConversationBox);
    /// `_gczoombox_entrypoint_9`, `_10`, `_11`, `_12`, `_18`, `_32`: a request to the box of that place.
    fn request_zoombox(&mut self, which: ConversationBox, request: BoxRequest);
    /// `_gczoombox_entrypoint_39`: whether the box is idle.
    fn zoombox_idle(&mut self, which: ConversationBox) -> bool;
    /// `_gczoombox_entrypoint_33`: closes the box; whether it did.
    fn close_conversation_zoombox(&mut self, which: ConversationBox) -> bool;
    /// `_gczoombox_entrypoint_37`: changes the box's portrait; `false` if it is the same or the box cannot
    /// change now.
    fn set_conversation_zoombox_portrait(
        &mut self,
        which: ConversationBox,
        portrait: Portrait,
    ) -> bool;
    /// `_gczoombox_entrypoint_24`, `_25`: the box's voice falloff or reverb.
    fn set_zoombox_voice(&mut self, which: ConversationBox, effect: VoiceEffect, on: bool);
    /// `_gczoombox_entrypoint_35`: the box's speaker, the owner of the dialog.
    fn set_zoombox_speaker(
        &mut self,
        which: ConversationBox,
        owner: Option<MarkerId>,
        portrait: Portrait,
        owner_id: i32,
    );
    /// `_gczoombox_entrypoint_26`: places the box (x, scale, the open extent, the font).
    fn place_zoombox(
        &mut self,
        which: ConversationBox,
        x: i32,
        scale: f32,
        open_extent: f32,
        medium_font: bool,
    );
    /// `_gczoombox_entrypoint_20`: the box's speeds and input flags.
    fn configure_zoombox(&mut self, which: ConversationBox, settings: BoxSettings);
    /// `_gczoombox_entrypoint_7`: the box's strings (the answers of a choice).
    fn set_zoombox_strings(&mut self, which: ConversationBox, strings: &[TextRef]);
    /// `_gczoombox_entrypoint_8`: the box's one string.
    fn set_zoombox_string(&mut self, which: ConversationBox, text: TextRef);
}

/// The requests of a side or the extra box that take no argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BoxRequest {
    /// `_gczoombox_entrypoint_9`.
    SlideIn,
    /// `_gczoombox_entrypoint_10`.
    SlideOut,
    /// `_gczoombox_entrypoint_11`.
    Open,
    /// `_gczoombox_entrypoint_12`.
    Close,
    /// `_gczoombox_entrypoint_18`.
    WithdrawClose,
    /// `_gczoombox_entrypoint_32`: the box's text is cleared.
    ClearText,
}

/// The two effects of a box's voice the options switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VoiceEffect {
    /// `_gczoombox_entrypoint_24`: the voice falls off with distance.
    Falloff,
    /// `_gczoombox_entrypoint_25`: the voice has reverb.
    Reverb,
}

/// The arguments of `_gczoombox_entrypoint_20`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxSettings {
    /// Seconds a character takes to type.
    pub duration: f32,
    /// Frames the box waits at a full page.
    pub wait_frames: i32,
    /// The scrolling speed.
    pub scroll_speed: i32,
    /// Seconds the box takes to open.
    pub open_duration: f32,
    /// Whether the box takes the player's input.
    pub accepts_input: bool,
    /// Whether the box takes the menu's buttons.
    pub menu_input: bool,
}

/// Whether a text starts with the alternate marker (`_gldialog_entrypoint_1`). The second byte is read only
/// when the first fits, as the original's test does.
#[must_use]
pub fn uses_alternate_marks(text: &TextRef) -> bool {
    let first = text.byte(0);
    first == ALTERNATE_TEXT_MARKER[0] && has_alternate_marker(&[first, text.byte(1)])
}

/// F6 \[preferred name\]. `func_808002E4_gcdialogexec`: the number of substitution marks in a text (the
/// alternate set has its own mark).
#[doc(alias = "func_808002E4_gcdialogexec")]
#[must_use]
pub fn count_marks(text: &TextRef) -> i32 {
    let mark = if uses_alternate_marks(text) {
        ALTERNATE_MARK
    } else {
        MARK
    };
    let mut count = 0;
    let mut index = 0;
    loop {
        let byte = text.byte(index);
        if byte == 0 {
            return count;
        }
        if byte == mark {
            count += 1;
        }
        index += 1;
    }
}

/// F7 \[preferred name\]. `func_80800350_gcdialogexec`: writes `text` into the output block with each mark
/// replaced by the next string of `replacements` (strings after one another, each ended by a zero). With
/// `add_codes` the replacement is put between two control codes, and in the normal set each space of it is
/// followed by the first code again.
///
/// # Panics
///
/// "dialog text beside the output" when the result does not fit the output's 0x100 bytes (the original
/// writes on unchecked; glitch candidate).
#[doc(alias = "func_80800350_gcdialogexec")]
pub fn substitute(
    output: &AssetData,
    text: &TextRef,
    replacements: &TextRef,
    alternate: bool,
    add_codes: bool,
) {
    let mark = if alternate { ALTERNATE_MARK } else { MARK };
    let mut written = 0;
    let mut put = |byte: u8| {
        let mut block = output.bytes_mut();
        assert!(
            written < OUTPUT_BYTES.min(block.len()),
            "dialog text beside the output"
        );
        block[written] = byte;
        written += 1;
    };
    let mut replacement = 0;
    let mut index = 0;
    while text.byte(index) != 0 {
        let byte = text.byte(index);
        if byte == mark {
            if add_codes {
                CODE_START.iter().for_each(|&code| put(code));
            }
            while replacements.byte(replacement) != 0 {
                let part = replacements.byte(replacement);
                put(part);
                if add_codes && !alternate && part == b' ' {
                    CODE_START.iter().for_each(|&code| put(code));
                }
                replacement += 1;
            }
            replacement += 1;
            if add_codes {
                CODE_END.iter().for_each(|&code| put(code));
            }
        } else {
            put(byte);
        }
        index += 1;
    }
    put(0);
}

/// The owner, when it is there and its marker still has the id stored with it (`func_80800000`); `None`
/// for no owner. The hooks are called for no owner as well, so the two cases are told apart by the caller.
fn owner_present<W: ExecWorld>(world: &mut W) -> Option<Option<MarkerId>> {
    let conversation = &world.dialog().conversation;
    let (owner, id) = (conversation.owner, conversation.owner_id);
    match owner {
        None => Some(None),
        Some(owner) => owner_matches(world, owner, id).then_some(Some(owner)),
    }
}

/// Whether the owner takes the kit's notices: it is there and has the bit.
fn owner_for_notices<W: ExecWorld>(world: &mut W) -> Option<MarkerId> {
    let owner = world.dialog().conversation.owner?;
    let id = world.dialog().conversation.owner_id;
    (owner_matches(world, owner, id) && world.owner_takes_notices(owner)).then_some(owner)
}

/// F8 \[preferred name\]. `func_80800478_gcdialogexec`: an event of the script: the page hook is called
/// (for no owner, or an owner that is still there), then the kit tells an owner that takes notices.
#[doc(alias = "func_80800478_gcdialogexec")]
pub fn raise_event<W: ExecWorld>(world: &mut W, value: i32) {
    if let Some(hook) = world.dialog().hooks.on_page
        && let Some(owner) = owner_present(world)
    {
        let current = i32::from(world.dialog().conversation.current);
        hook(world, owner, current, value);
    }
    if let Some(owner) = owner_for_notices(world) {
        let current = i32::from(world.dialog().conversation.current);
        world.notify_dialog_event(owner, current, value);
    }
}

/// F9 \[preferred name\]. `func_8080052C_gcdialogexec`: the extra box with its string (phase 11): the
/// string is copied into the extra text, a silent box is made on the right of the screen, centred by the
/// string's scale, and slides in and opens. Nothing for no string.
///
/// # Panics
///
/// "extra text beside its buffer" when the string does not fit the 0x28 bytes; "extra string beside the
/// scale table" for a string number of 4 and up.
#[doc(alias = "func_8080052C_gcdialogexec")]
pub fn open_extra_box<W: ExecWorld>(world: &mut W) {
    let string = world.dialog().conversation.exec.extra_string;
    if string < 0 {
        return;
    }
    let text = world.extra_box_string(i32::from(string));
    copy_extra_text(&world.dialog().conversation.exec.extra_text, &text);
    let zoombox = world.create_zoombox(
        0x72,
        Portrait(0x44),
        VoiceMode::SILENT,
        false,
        Some(ZoomboxListener::ConversationExtra),
    );
    world.dialog_mut().conversation.extra_zoombox = Some(zoombox);
    let scales = world.extra_box_scales();
    let scale = *scales
        .get(string as usize)
        .unwrap_or_else(|| panic!("extra string beside the scale table"));
    let extra = ConversationBox::Extra;
    world.place_zoombox(
        extra,
        truncate_to_i32((304.0 - scale * 216.0) * 0.5),
        1.0,
        scale,
        false,
    );
    world.configure_zoombox(
        extra,
        BoxSettings {
            duration: 100.0,
            wait_frames: 0,
            scroll_speed: 2,
            open_duration: 0.1,
            accepts_input: false,
            menu_input: false,
        },
    );
    let text = TextRef {
        block: world.dialog().conversation.exec.extra_text.clone(),
        offset: 0,
    };
    world.set_zoombox_string(extra, text);
    world.request_zoombox(extra, BoxRequest::SlideIn);
    world.request_zoombox(extra, BoxRequest::Open);
}

/// Copies a string with its terminator into the extra text (`strcpy`).
fn copy_extra_text(extra_text: &AssetData, text: &TextRef) {
    let mut block = extra_text.bytes_mut();
    let mut index = 0;
    loop {
        let byte = text.byte(index);
        assert!(
            index < EXTRA_TEXT_BYTES.min(block.len()),
            "extra text beside its buffer"
        );
        block[index] = byte;
        index += 1;
        if byte == 0 {
            return;
        }
    }
}

/// The line `index` of a side's table.
///
/// # Panics
///
/// "line beside the side's table" for an index the table does not have.
pub(super) fn line_of(lines: &[ScriptLine], index: usize) -> &ScriptLine {
    lines
        .get(index)
        .unwrap_or_else(|| panic!("line beside the side's table"))
}

/// F10 \[preferred name\]. `func_8080064C_gcdialogexec`: runs one command of the current side. Returns 0
/// where the side has nothing to do now (the other side is current), 1 after a command, or the camera
/// shot plus 1.
///
/// # Panics
///
/// "line beside the side's table" when the index (or a scan) leaves the side's table.
#[doc(alias = "func_8080064C_gcdialogexec")]
pub fn step_script<W: ExecWorld>(world: &mut W) -> i32 {
    let side = world.dialog().conversation.flags.side();
    let place = ConversationBox::Side(side);
    let line = {
        let conversation = &mut world.dialog_mut().conversation;
        let index = usize::from(conversation.exec.line_index[side]);
        let line = line_of(&conversation.exec.lines[side], index).clone();
        conversation.line_codes[side] = line.code;
        conversation.exec.texts[side] = Some(line.text.clone());
        line
    };
    let first_byte = || line.text.byte(0);
    let advance = |world: &mut W| {
        let index = &mut world.dialog_mut().conversation.exec.line_index[side];
        *index = index.wrapping_add(1);
    };
    match line.code.command() {
        Some(ScriptCommand::Event) => {
            raise_event(world, i32::from(first_byte()));
            advance(world);
            return 1;
        }
        Some(ScriptCommand::Camera) => {
            advance(world);
            return i32::from(first_byte()) + 1;
        }
        Some(ScriptCommand::Pause) => {
            world.dialog_mut().conversation.exec.extra_string = first_byte() as i8;
            advance(world);
            return 1;
        }
        Some(ScriptCommand::Skip) => return 1,
        _ => {}
    }
    let (box_missing, busy) = {
        let conversation = &world.dialog().conversation;
        (
            conversation.zoomboxes[side].is_none(),
            conversation.sides[side].busy(),
        )
    };
    if box_missing || world.zoombox_idle(place) || busy {
        toggle_side(world);
        return 0;
    }
    match line.code.command() {
        Some(ScriptCommand::Choice | ScriptCommand::Value) => {
            loop {
                advance(world);
                let conversation = &mut world.dialog_mut().conversation;
                let index = usize::from(conversation.exec.line_index[side]);
                let code = line_of(&conversation.exec.lines[side], index).code;
                conversation.line_codes[side] = code;
                if code != LineCode::CHOICE && code != LineCode::VALUE {
                    break;
                }
            }
            1
        }
        Some(command @ (ScriptCommand::Swap | ScriptCommand::CloseSide)) => {
            let conversation = &mut world.dialog_mut().conversation;
            conversation.sides[side].set_kept(u8::from(command == ScriptCommand::Swap));
            conversation.sides[side].set_busy(true);
            conversation.flags.set_open_next(true);
            toggle_side(world);
            0
        }
        Some(ScriptCommand::ChangeSpeaker) => {
            let conversation = &mut world.dialog_mut().conversation;
            let mut scan = usize::from(conversation.exec.line_index[side]);
            while line_of(&conversation.exec.lines[side], scan).code.0 < -5 {
                scan += 1;
            }
            conversation.sides[side].set_kept(0);
            advance(world);
            toggle_side(world);
            1
        }
        Some(ScriptCommand::HandOver) => {
            world.dialog_mut().conversation.sides[side].set_kept(0);
            advance(world);
            toggle_side(world);
            world.dialog_mut().conversation.flags.set_open_next(true);
            1
        }
        _ => {
            advance(world);
            1
        }
    }
}

/// `idx ^= 1`: the other side is current.
fn toggle_side<W: ExecWorld>(world: &mut W) {
    let flags = &mut world.dialog_mut().conversation.flags;
    flags.set_side(flags.side() ^ 1);
}

/// F16 \[preferred name\]. `func_80801038_gcdialogexec`: opens the dialog asset and cuts its two line
/// tables out of it. A line's code byte is 0x80 less if it has the high bit, a speaker; codes 1 to 0x1F are
/// the commands (negated; 3 takes the next byte plus 0x75); the codes 0x51 and 0x79 become the caller's
/// portrait minus 12 (the player's character).
///
/// # Panics
///
/// "dialog asset read beside its block" when the asset ends inside the tables.
#[doc(alias = "func_80801038_gcdialogexec")]
pub fn parse_script<W: ExecWorld>(world: &mut W, dialog: i32) {
    let data = world.open_dialog_asset(dialog);
    let caller_portrait = world.dialog().conversation.exec.caller_portrait;
    let mut reader = AssetReader { data: &data, at: 0 };
    let mut tables: [Vec<ScriptLine>; 2] = [Vec::new(), Vec::new()];
    for table in &mut tables {
        let count = reader.next();
        for _ in 0..count {
            let raw = reader.next();
            let mut code = if raw > 0 && raw < 0x20 {
                if raw == 3 {
                    i32::from(reader.next()) + 0x75
                } else {
                    -i32::from(raw)
                }
            } else if raw >= 0x80 {
                i32::from(raw) - 0x80
            } else {
                i32::from(raw)
            };
            if code == 0x51 || code == 0x79 {
                code = i32::from(caller_portrait) - 0xC;
            }
            let length = usize::from(reader.next());
            let text = data.advanced(reader.at);
            reader.at += length;
            table.push(ScriptLine {
                code: LineCode(code as i16),
                text,
            });
        }
    }
    let exec = &mut world.dialog_mut().conversation.exec;
    exec.asset = Some(data.block.clone());
    exec.lines = tables;
}

/// A cursor over the dialog asset's bytes.
struct AssetReader<'a> {
    data: &'a TextRef,
    at: usize,
}

impl AssetReader<'_> {
    /// The next byte.
    ///
    /// # Panics
    ///
    /// "dialog asset read beside its block" past the asset.
    fn next(&mut self) -> u8 {
        let byte = self
            .data
            .block
            .bytes()
            .get(self.data.offset + self.at)
            .copied()
            .unwrap_or_else(|| panic!("dialog asset read beside its block"));
        self.at += 1;
        byte
    }
}

/// The hook that answers a line's choice or numbers, with the owner it asks for: the choice hook of a start,
/// or the value hook of a scripted dialog (which has no owner).
fn call_value_hook<W: ExecWorld>(world: &mut W, owner: Option<MarkerId>, index: u8) -> Option<i32> {
    let current = i32::from(world.dialog().conversation.current);
    let (choice, script) = {
        let dialog = world.dialog();
        (dialog.hooks.on_choice, dialog.script_hook)
    };
    let index = i32::from(index);
    match (choice, script) {
        (Some(hook), _) => Some(hook(world, owner, current, index)),
        (None, Some(hook)) => Some(hook(world, 0, current, index)),
        (None, None) => None,
    }
}

/// F24 \[preferred name\]. `func_80801DB4_gcdialogexec`: asks the owner for a choice, and writes the line
/// with the chosen answer's text into the output. The answer is the hook's word, or when it is negative
/// `-1 - word` without control codes; the kit's own answer is asked for after it. Returns the choice, -1
/// when no answer line follows (a line of the code [`LineCode::CHOICE`]).
///
/// # Panics
///
/// "line beside the side's table" and the panics of [`substitute`].
#[doc(alias = "func_80801DB4_gcdialogexec")]
pub fn choice_line<W: ExecWorld>(world: &mut W) -> i32 {
    let mut choice = -1;
    let has_hook = {
        let dialog = world.dialog();
        dialog.hooks.on_choice.is_some() || dialog.script_hook.is_some()
    };
    let side = world.dialog().conversation.flags.side();
    let line_index = world.dialog().conversation.exec.line_index[side];
    if has_hook {
        let mut add_codes = true;
        if let Some(owner) = owner_present(world) {
            choice = call_value_hook(world, owner, line_index).unwrap_or(choice);
        }
        if choice < 0 {
            choice = -1 - choice;
            add_codes = false;
        }
        choice = substitute_answer(world, side, choice, add_codes);
    }
    if let Some(owner) = owner_for_notices(world) {
        let current = i32::from(world.dialog().conversation.current);
        choice = world.ask_owner_value(owner, current, i32::from(line_index));
        let mut add_codes = true;
        if choice < 0 {
            choice = -1 - choice;
            add_codes = false;
        }
        choice = substitute_answer(world, side, choice, add_codes);
    }
    choice
}

/// The second half of [`choice_line`]'s two blocks: when the line `choice + 1` after the current one is an
/// answer line, the current line's text with its marks replaced by the answer's text goes into the output;
/// the choice, or -1 for no such line.
fn substitute_answer<W: ExecWorld>(
    world: &mut W,
    side: usize,
    choice: i32,
    add_codes: bool,
) -> i32 {
    if choice < 0 {
        return -1;
    }
    let conversation = &world.dialog().conversation;
    let index = usize::from(conversation.exec.line_index[side]);
    let lines = &conversation.exec.lines[side];
    let answer = line_of(lines, index + choice as usize + 1);
    if answer.code != LineCode::CHOICE {
        return -1;
    }
    let text = line_of(lines, index).text.clone();
    let replacements = answer.text.clone();
    let output = conversation.exec.output.clone();
    substitute(
        &output,
        &text,
        &replacements,
        uses_alternate_marks(&text),
        add_codes,
    );
    choice
}

/// F25 \[preferred name\]. `func_80802020_gcdialogexec`: asks the owner for a number for each mark of the
/// current line (the hook first, then the kit) and writes the line with the numbers into the output.
/// Always returns 0.
///
/// # Panics
///
/// "dialog value text beside its buffer" when the numbers need more than the 16 bytes of the original's
/// stack buffer (glitch candidate), "line beside the side's table" and the panics of [`substitute`].
#[doc(alias = "func_80802020_gcdialogexec")]
pub fn value_line<W: ExecWorld>(world: &mut W) -> i32 {
    let side = world.dialog().conversation.flags.side();
    let line_index = world.dialog().conversation.exec.line_index[side];
    let text = line_of(
        &world.dialog().conversation.exec.lines[side],
        usize::from(line_index),
    )
    .text
    .clone();
    let mark_count = count_marks(&text);
    let alternate = uses_alternate_marks(&text);
    let mut buffer: Vec<u8> = Vec::new();
    let mut value = -1;
    let has_hook = {
        let dialog = world.dialog();
        dialog.hooks.on_choice.is_some() || dialog.script_hook.is_some()
    };
    if has_hook {
        for _ in 0..mark_count {
            if let Some(owner) = owner_present(world) {
                let counter = world.dialog().conversation.flags.substitutions();
                value = call_value_hook(world, owner, counter).unwrap_or(value);
                bump_substitutions(world);
            }
            push_number(&mut buffer, value, alternate);
        }
    }
    if let Some(owner) = owner_for_notices(world) {
        buffer.clear();
        let current = i32::from(world.dialog().conversation.current);
        for _ in 0..mark_count {
            let counter = world.dialog().conversation.flags.substitutions();
            let number = world.ask_owner_value(owner, current, i32::from(counter));
            bump_substitutions(world);
            push_number(&mut buffer, number, alternate);
        }
    }
    let replacements = TextRef {
        block: AssetData::from_vec(buffer_with_terminators(buffer)),
        offset: 0,
    };
    let output = world.dialog().conversation.exec.output.clone();
    substitute(
        &output,
        &text,
        &replacements,
        uses_alternate_marks(&text),
        false,
    );
    0
}

/// The substitution counter plus one (two bits).
fn bump_substitutions<W: ExecWorld>(world: &mut W) {
    let flags = &mut world.dialog_mut().conversation.flags;
    flags.set_substitutions(flags.substitutions().wrapping_add(1));
}

/// Appends a number and its terminator (`func_800E6DD8` writes both).
///
/// # Panics
///
/// "dialog value text beside its buffer" past the 16 bytes (the terminator that follows the last number
/// counts).
fn push_number(buffer: &mut Vec<u8>, value: i32, alternate: bool) {
    append_int_styled(buffer, value, 0, alternate);
    buffer.push(0);
    assert!(
        buffer.len() < VALUE_BUFFER_BYTES,
        "dialog value text beside its buffer"
    );
}

/// The numbers' bytes as [`substitute`] reads them: each ended by a zero, and a last zero after them.
fn buffer_with_terminators(mut buffer: Vec<u8>) -> Vec<u8> {
    buffer.push(0);
    buffer
}
