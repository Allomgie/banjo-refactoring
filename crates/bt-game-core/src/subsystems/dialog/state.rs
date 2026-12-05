//! `subsystems::dialog::state` (TU `gc/dialog/Dll.c`): the conversation's start values
//! (`gcdialogDll_entrypoint_0`, plan `plans/4d/l3/exec.md` F28).
//!
//! The function is ported from the assembly (the plan's decision; the C was a reading aid): the stores of
//! the assembly are the field writes of [`init_conversation`], in the assembly's order where the order shows.
//!
//! # Equivalence decisions
//!
//! * The word at +0x15C is written by read-modify-write steps in the assembly; the result is: the phase,
//!   the box total, the options and the counters cleared, the answer -1, the queue's cursor cleared, and in
//!   the flags byte (+0x15E) bits 5 and 7 cleared and bits 6 and 3 set (bits 4, 2, 1 and 0 as they were).
//! * The four queue entries get the dialog -1, the options, the owner, the portrait, the owner id, the three
//!   hooks and the camera target cleared (the zero vector); their player is not touched.
//! * Not touched: the output and extra text, the boxes' heights, the extra box, the owner's id, the player
//!   and the caller's portrait.

use bt_core::math::vec3::Vec3;

use crate::subsystems::dialog::exec::phases::ConversationPhase;
use crate::subsystems::dialog::exec::script::{BoxCounters, LineCode};
use crate::subsystems::dialog::exec::start::QueueCursor;
use crate::subsystems::dialog::{ConversationFlags, DialogHooks, DialogState, StartOptions};

/// The slide step the boxes rest at (the first of the table: `D_8011A7C0`'s twelfth step).
const RESTING_SLIDE_STEP: i8 = 12;

/// F28 \[fixed; root's `init_dialog_state`\]. `gcdialogDll_entrypoint_0`: the conversation as at start: no
/// asset, no lines, no boxes and no texts on both sides (their codes -1, their kept and busy flags
/// cleared), the four queue entries emptied, phase 0, no options, no dialog (-1), no owner and hooks, the
/// extra string -1, the answer -1, the boxes resting (step 12), dialogs enabled, and the flags set up for
/// the first dialog (the next one opens on the boxes kept; the guard of the special sequences).
#[doc(alias = "gcdialogDll_entrypoint_0")]
#[doc(alias = "_gcdialogDll_entrypoint_0")]
pub fn init_conversation<W: DialogState>(world: &mut W) {
    let dialog = world.dialog_mut();
    let conversation = &mut dialog.conversation;
    conversation.exec.asset = None;
    for side in 0..2 {
        conversation.exec.lines[side].clear();
        conversation.exec.texts[side] = None;
        conversation.exec.line_index[side] = 0;
        conversation.zoomboxes[side] = None;
        conversation.line_codes[side] = LineCode(-1);
        conversation.sides[side].0 &= 0x0F;
    }
    for entry in &mut dialog.queue {
        entry.dialog = -1;
        entry.options = StartOptions(0);
        entry.owner = None;
        entry.portrait = 0;
        entry.owner_id = 0;
        entry.hooks = DialogHooks::default();
        entry.script_hook = None;
        entry.camera_target = Vec3::default();
    }
    let conversation = &mut dialog.conversation;
    conversation.phase = ConversationPhase::IDLE;
    conversation.flags.0 &= !(ConversationFlags::SLIDING | ConversationFlags::SECOND_SIDE);
    conversation.exec.options = StartOptions(0);
    conversation.exec.counters = BoxCounters(0);
    conversation.exec.box_total = 0;
    conversation.exec.answer = -1;
    conversation.queue = QueueCursor(0);
    conversation.flags.0 |= ConversationFlags::OPEN_NEXT;
    conversation.current = -1;
    conversation.exec.previous = -1;
    conversation.owner = None;
    dialog.hooks = DialogHooks::default();
    dialog.script_hook = None;
    let conversation = &mut dialog.conversation;
    conversation.slide_step = RESTING_SLIDE_STEP;
    conversation.exec.extra_string = -1;
    conversation.flags.0 |= ConversationFlags::RESULT_LINE_GUARD;
    conversation.enabled = 1;
}
