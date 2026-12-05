//! `subsystems::dialog::exec::frame`: the conversation's frame (`overlays/gc/dialog/exec.c`, plan
//! `plans/4d/l3/exec.md` F26, F27).
//!
//! [`update_conversation_script`] (`gcdialogexec_entrypoint_10`, 200 lines in the original) reads the two
//! buttons and does the work of the phase the conversation is in; each phase is a helper:
//!
//! | Phase | Helper |
//! |---|---|
//! | 1 | `starting_frame` |
//! | 2 | `next_line_frame` (and `show_line` for a line to show) |
//! | 3 | `waiting_frame` |
//! | 4 | `extra_frame` |
//! | 7 | the end: phase 0 |
//!
//! # Equivalence decisions
//!
//! * The side the phase works on is `flags.side()` (the original's `selected`), re-read after each call
//!   that can change it.
//! * The line of a command (`code`) is read through the side's table with its index; an index beside the
//!   table panics ("line beside the side's table").
//!
//! # Panics (glitch candidates, DEVIATIONS)
//!
//! * "dialog skip command without an owner": the command -1 asks the owner whether to wait, and the dialog
//!   has none (the original sends a message to a null marker).
//! * "dialog line without an owner": a line to show asks the owner's marker whether it is still there, with
//!   no test for NULL (the original reads the address 0x12 for a dialog without an owner).

use crate::subsystems::dialog::zoombox::record::TextRef;
use crate::subsystems::dialog::{ConversationBox, Portrait, ShotCode, StartOptions};

use super::phases::{ConversationPhase, enter_phase};
use super::script::{
    BoxRequest, ExecWorld, LineCode, ScriptCommand, choice_line, raise_event, value_line,
};

/// The most answers a choice shows.
const MAX_ANSWERS: usize = 8;

/// The side's current line: its code and text, from the table at the side's index.
///
/// # Panics
///
/// "line beside the side's table".
fn current_line<W: ExecWorld>(world: &mut W, side: usize, offset: usize) -> (LineCode, TextRef) {
    let exec = &world.dialog().conversation.exec;
    let index = usize::from(exec.line_index[side]) + offset;
    let line = exec.lines[side]
        .get(index)
        .unwrap_or_else(|| panic!("line beside the side's table"));
    (line.code, line.text.clone())
}

/// The side's line index moved on by one (8 bits, wrapping).
fn advance_index<W: ExecWorld>(world: &mut W, side: usize) {
    let index = &mut world.dialog_mut().conversation.exec.line_index[side];
    *index = index.wrapping_add(1);
}

/// F26 \[fixed\]. `gcdialogexec_entrypoint_10`: the conversation's frame: the buttons are read (the menu's
/// or the player's, by the option), then the work of the phase.
#[doc(alias = "gcdialogexec_entrypoint_10")]
#[doc(alias = "_gcdialogexec_entrypoint_10")]
pub fn update_conversation_script<W: ExecWorld>(world: &mut W) {
    let options = world.dialog().conversation.exec.options.0;
    let buttons = world.dialog_buttons(options & StartOptions::MENU_INPUT != 0);
    match world.dialog().conversation.phase {
        ConversationPhase::STARTING => starting_frame(world),
        ConversationPhase::NEXT_LINE => next_line_frame(world),
        ConversationPhase::WAITING => waiting_frame(world, buttons),
        ConversationPhase::EXTRA_SHOWN => extra_frame(world, buttons),
        ConversationPhase::ENDING => enter_phase(world, ConversationPhase::IDLE),
        _ => {}
    }
}

/// F27 \[preferred\]. Phase 1: with no box at all the dialog ends (phase 7); when all the boxes have slid
/// in (the count of the boxes slid in is the box total) the counter is cleared and the first line is
/// fetched (phase 2).
fn starting_frame<W: ExecWorld>(world: &mut W) {
    let empty = world
        .dialog()
        .conversation
        .zoomboxes
        .iter()
        .filter(|zoombox| zoombox.is_none())
        .count();
    if empty == 2 {
        enter_phase(world, ConversationPhase::ENDING);
    } else {
        let exec = &world.dialog().conversation.exec;
        if exec.counters.slid_in() == exec.box_total {
            world.dialog_mut().conversation.exec.counters.set_slid_in(0);
            enter_phase(world, ConversationPhase::NEXT_LINE);
        }
    }
}

/// F27 \[preferred\]. Phase 2: the current side's line is read; an event, a camera shot, an extra string
/// or the owner's wait is a command done at once; else the side's box must be ready (otherwise the other
/// side is current) and the line is shown by [`show_line`] or the command's work is done.
fn next_line_frame<W: ExecWorld>(world: &mut W) {
    let side = world.dialog().conversation.flags.side();
    let (code, text) = current_line(world, side, 0);
    {
        let conversation = &mut world.dialog_mut().conversation;
        conversation.line_codes[side] = code;
        conversation.exec.texts[side] = Some(text.clone());
    }
    match code.command() {
        Some(ScriptCommand::Event) => {
            raise_event(world, i32::from(text.byte(0)));
            advance_index(world, side);
            return;
        }
        Some(ScriptCommand::Camera) => {
            if world.dialog().conversation.exec.options.0 & StartOptions::NO_CAMERA == 0 {
                world.show_camera_shot(ShotCode(i32::from(text.byte(0))), 0);
            }
            advance_index(world, side);
            return;
        }
        Some(ScriptCommand::Pause) => {
            world.dialog_mut().conversation.exec.extra_string = text.byte(0) as i8;
            advance_index(world, side);
            enter_phase(world, ConversationPhase::EXTRA_BOX);
            return;
        }
        Some(ScriptCommand::Skip) => {
            let (owner, dialog) = {
                let conversation = &world.dialog().conversation;
                (
                    conversation
                        .owner
                        .unwrap_or_else(|| panic!("dialog skip command without an owner")),
                    i32::from(conversation.current),
                )
            };
            let index = i32::from(world.dialog().conversation.exec.line_index[side]);
            if world.ask_owner_to_wait(owner, dialog, index) == 1 {
                enter_phase(world, ConversationPhase::OWNER_WAITING);
            }
            advance_index(world, side);
            return;
        }
        _ => {}
    }
    let place = ConversationBox::Side(side);
    if world.dialog().conversation.zoomboxes[side].is_none()
        || world.zoombox_idle(place)
        || world.dialog().conversation.sides[side].busy()
    {
        toggle_side(world);
        return;
    }
    match code.command() {
        Some(ScriptCommand::Choice | ScriptCommand::Value) => loop {
            advance_index(world, side);
            let (code, _) = current_line(world, side, 0);
            world.dialog_mut().conversation.line_codes[side] = code;
            if code != LineCode::CHOICE && code != LineCode::VALUE {
                break;
            }
        },
        Some(ScriptCommand::Swap) => {
            if world.dialog().conversation.exec.line_index[side] == 0 {
                let counters = &mut world.dialog_mut().conversation.exec.counters;
                counters.set_closed(counters.closed().wrapping_add(1));
            }
            world.request_zoombox(place, BoxRequest::Close);
            let conversation = &mut world.dialog_mut().conversation;
            conversation.sides[side].set_kept(1);
            conversation.sides[side].set_busy(true);
            toggle_side(world);
            world.dialog_mut().conversation.flags.set_open_next(true);
        }
        Some(ScriptCommand::CloseSide) => {
            world.request_zoombox(place, BoxRequest::Close);
            world.request_zoombox(place, BoxRequest::SlideOut);
            let conversation = &mut world.dialog_mut().conversation;
            conversation.sides[side].set_kept(0);
            conversation.sides[side].set_busy(true);
            toggle_side(world);
            world.dialog_mut().conversation.flags.set_open_next(true);
        }
        Some(ScriptCommand::ChangeSpeaker) => change_speaker(world, side),
        Some(ScriptCommand::HandOver) => {
            world.request_zoombox(place, BoxRequest::Close);
            world.dialog_mut().conversation.sides[side].set_kept(0);
            advance_index(world, side);
            toggle_side(world);
            world.dialog_mut().conversation.flags.set_open_next(true);
        }
        _ => show_line(world, side, code),
    }
}

/// `idx ^= 1`: the other side is current.
fn toggle_side<W: ExecWorld>(world: &mut W) {
    let flags = &mut world.dialog_mut().conversation.flags;
    flags.set_side(flags.side() ^ 1);
}

/// The command [`LineCode::CHANGE_SPEAKER`]: the next speaker's portrait is set (the first line from here
/// with a code of -5 and up, if it is a speaker), the box closes if the side already said something (or was
/// kept from the dialog before), and the other side is current.
fn change_speaker<W: ExecWorld>(world: &mut W, side: usize) {
    let place = ConversationBox::Side(side);
    let mut scan = 0;
    let speaker = loop {
        let (code, _) = current_line(world, side, scan);
        if code.0 >= -5 {
            break code;
        }
        scan += 1;
    };
    if speaker.0 >= 0 {
        world.set_conversation_zoombox_portrait(place, speaker.portrait());
    }
    let index = world.dialog().conversation.exec.line_index[side];
    let kept = world.dialog().conversation.sides[side].kept();
    if index != 0 {
        world.request_zoombox(place, BoxRequest::Close);
    }
    if index == 0 && kept == 2 {
        world.request_zoombox(place, BoxRequest::Close);
    }
    world.dialog_mut().conversation.sides[side].set_kept(0);
    advance_index(world, side);
    toggle_side(world);
    world.dialog_mut().conversation.flags.set_open_next(true);
}

/// F27 \[preferred\]. A line to show: the choice or the numbers the next line asks for are put into the
/// output (and the answer chosen so far is the result), the line's speaker is set and its portrait
/// changed, the box opens if it was to, and the box gets the line's text, or the answers of a choice
/// (at most eight); phase 3 waits for the player. An empty line is skipped.
///
/// # Panics
///
/// "dialog line without an owner": the original asks the owner's marker whether it is still there without
/// a test for NULL, and reads the address 0x12 for a conversation without an owner.
fn show_line<W: ExecWorld>(world: &mut W, side: usize, code: LineCode) {
    let place = ConversationBox::Side(side);
    let mut result = -1;
    let (next_code, _) = current_line(world, side, 1);
    if next_code == LineCode::CHOICE {
        result = choice_line(world);
    } else if next_code == LineCode::VALUE {
        result = value_line(world);
    }
    let (_, text) = current_line(world, side, 0);
    if text.length() == 0 {
        advance_index(world, side);
        return;
    }
    let (owner, owner_id, portrait) = {
        let conversation = &world.dialog().conversation;
        (
            conversation.owner,
            conversation.owner_id,
            Portrait(i16::from(conversation.exec.caller_portrait)),
        )
    };
    let Some(owner_marker) = owner else {
        panic!("dialog line without an owner");
    };
    if crate::subsystems::dialog::owner_matches(world, owner_marker, owner_id) {
        world.set_zoombox_speaker(place, owner, portrait, owner_id);
    }
    if result == -1 {
        if world.set_conversation_zoombox_portrait(place, code.portrait()) {
            world.request_zoombox(place, BoxRequest::Close);
            world.dialog_mut().conversation.flags.set_open_next(true);
        } else {
            world.request_zoombox(place, BoxRequest::WithdrawClose);
        }
    }
    if world.dialog().conversation.flags.open_next() {
        world.request_zoombox(place, BoxRequest::Open);
        world.dialog_mut().conversation.flags.set_open_next(false);
    }
    if result == -1 {
        let first = usize::from(world.dialog().conversation.exec.line_index[side]);
        let mut answers: Vec<TextRef> = Vec::new();
        let mut at = first;
        loop {
            let (line_code, line_text) = current_line(world, side, at - first);
            if line_code != code || at - first >= MAX_ANSWERS {
                break;
            }
            let (after, _) = current_line(world, side, at - first + 1);
            if after == LineCode::VALUE || after == LineCode::CHOICE {
                break;
            }
            answers.push(line_text);
            at += 1;
        }
        world.request_zoombox(place, BoxRequest::ClearText);
        world.set_zoombox_strings(place, &answers);
        world.dialog_mut().conversation.exec.line_index[side] = at as u8;
    } else {
        world.request_zoombox(place, BoxRequest::ClearText);
        let output = TextRef {
            block: world.dialog().conversation.exec.output.clone(),
            offset: 0,
        };
        world.set_zoombox_string(place, output);
        advance_index(world, side);
    }
    enter_phase(world, ConversationPhase::WAITING);
}

/// F27 \[preferred\]. Phase 3: the player goes on (phase 6) with the skip button when the options allow
/// it, or with the advance button unless the options forbid the advance.
fn waiting_frame<W: ExecWorld>(world: &mut W, buttons: [i32; 2]) {
    let options = world.dialog().conversation.exec.options.0;
    if options & StartOptions::SKIP_WITH_B != 0 && buttons[1] == 1 {
        enter_phase(world, ConversationPhase::ADVANCING);
        return;
    }
    if options & StartOptions::NO_ADVANCE != 0 {
        return;
    }
    if !world.advance_held(options & StartOptions::MENU_INPUT != 0) {
        return;
    }
    enter_phase(world, ConversationPhase::ADVANCING);
}

/// F27 \[preferred\]. Phase 4: the first button answers yes (1), the second no (0), each with its sound;
/// with an answer the extra box closes (phase 10).
fn extra_frame<W: ExecWorld>(world: &mut W, buttons: [i32; 2]) {
    if buttons[0] == 1 {
        world.dialog_mut().conversation.exec.answer = 1;
        world.play_list_sound(6);
    } else if buttons[1] == 1 {
        world.dialog_mut().conversation.exec.answer = 0;
        world.play_list_sound(7);
    }
    if world.dialog().conversation.exec.answer != -1 {
        enter_phase(world, ConversationPhase::CHOOSING);
    }
}
