//! `subsystems::dialog::exec::phases`: the conversation's phases and the end of a dialog
//! (`overlays/gc/dialog/exec.c`, plan `plans/4d/l3/exec.md` T3, F2 to F5, F11 to F13).
//!
//! The conversation moves through its phases ([`ConversationPhase`]) as the boxes report their status
//! ([`side_box_status`], [`extra_box_status`]) and as the frame's step asks ([`enter_phase`], which also does
//! the phase's work). A dialog ends in [`end_conversation`], which tells the owner and the player and resets
//! the conversation ([`reset_conversation`]).
//!
//! # Provenance
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8080002C_gcdialogexec` | [`free_side_boxes`] |
//! | `func_808000A0_gcdialogexec` | [`drop_script`] |
//! | `func_80800164_gcdialogexec`, `gcdialogexec_entrypoint_7` | [`reset_conversation`] |
//! | `func_808001DC_gcdialogexec` | [`end_conversation`] |
//! | `func_80800A50_gcdialogexec`, `gcdialogexec_entrypoint_6` | [`enter_phase`] |
//! | `func_80800D30_gcdialogexec`, `gcdialogexec_entrypoint_5` | [`side_box_status`] |
//! | `func_80800F60_gcdialogexec`, `gcdialogexec_entrypoint_9` | [`extra_box_status`] |
//!
//! # Equivalence decisions
//!
//! * The phase is a newtype ([`ConversationPhase`]): the root hands in the literals 6 and 0, and phase 9
//!   (the owner asked the dialog to wait) is stored and has no case.
//! * The status of a box arrives as a [`ZoomboxStatus`]; the original's second register carries it
//!   undeclared (D).
//! * The counters are two bits wide and wrap ([`BoxCounters`](super::script::BoxCounters)).

use crate::subsystems::dialog::{ConversationBox, Portrait, ShotCode, StartOptions, ZoomboxStatus};

use super::script::{BoxRequest, ExecWorld, open_extra_box, step_script};

/// T3 \[fixed; O2 newtype: phase 6 also arrives from the root as a literal, no reader reacts to a value
/// outside the listed\]. +0x15C: where the conversation is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ConversationPhase(pub u8);

impl ConversationPhase {
    /// No conversation.
    pub const IDLE: ConversationPhase = ConversationPhase(0);
    /// The boxes slide in; the first line follows when all are in.
    pub const STARTING: ConversationPhase = ConversationPhase(1);
    /// The next line of the current side is fetched.
    pub const NEXT_LINE: ConversationPhase = ConversationPhase(2);
    /// A line is shown; the conversation waits for the player to go on.
    pub const WAITING: ConversationPhase = ConversationPhase(3);
    /// The extra box has shown its string; the conversation waits for the answer button.
    pub const EXTRA_SHOWN: ConversationPhase = ConversationPhase(4);
    /// The boxes close and slide out.
    pub const CLOSING: ConversationPhase = ConversationPhase(5);
    /// The script runs on to the next line (the commands between the lines).
    pub const ADVANCING: ConversationPhase = ConversationPhase(6);
    /// The conversation ends now.
    pub const ENDING: ConversationPhase = ConversationPhase(7);
    /// The boxes not kept are freed, then the conversation ends.
    pub const FREEING: ConversationPhase = ConversationPhase(8);
    /// The owner asked the dialog to wait (stored, no case).
    pub const OWNER_WAITING: ConversationPhase = ConversationPhase(9);
    /// The answer is chosen; the extra box closes.
    pub const CHOOSING: ConversationPhase = ConversationPhase(10);
    /// The extra box opens.
    pub const EXTRA_BOX: ConversationPhase = ConversationPhase(11);
}

/// F2 \[preferred name\]. `func_8080002C_gcdialogexec`: frees both side boxes and the extra box (a side
/// box's free is asked for even where there is none; the extra box is freed only where it is).
#[doc(alias = "func_8080002C_gcdialogexec")]
pub fn free_side_boxes<W: ExecWorld>(world: &mut W) {
    for side in 0..2 {
        world.free_conversation_zoombox(ConversationBox::Side(side));
    }
    if world.dialog().conversation.extra_zoombox.is_some() {
        world.free_conversation_zoombox(ConversationBox::Extra);
    }
}

/// F3 \[preferred name\]. `func_808000A0_gcdialogexec`: drops the line tables and releases the dialog
/// asset (the dialog's id, while one is set).
#[doc(alias = "func_808000A0_gcdialogexec")]
pub fn drop_script<W: ExecWorld>(world: &mut W) {
    let exec = &mut world.dialog_mut().conversation.exec;
    for lines in &mut exec.lines {
        lines.clear();
    }
    let current = world.dialog().conversation.current;
    if current != -1 {
        world.release_dialog_asset(i32::from(current));
    }
    world.dialog_mut().conversation.exec.asset = None;
}

/// F4 \[preferred name\]. `func_80800164_gcdialogexec` (`gcdialogexec_entrypoint_7`): the conversation as
/// it is between dialogs: the tables dropped, the boxes freed unless a side's is kept for the next dialog,
/// and the options, the box total, the caller and the three hooks cleared (the current dialog -1).
#[doc(alias = "func_80800164_gcdialogexec")]
#[doc(alias = "gcdialogexec_entrypoint_7")]
#[doc(alias = "_gcdialogexec_entrypoint_7")]
pub fn reset_conversation<W: ExecWorld>(world: &mut W) {
    drop_script(world);
    let kept = world
        .dialog()
        .conversation
        .sides
        .iter()
        .any(|side| side.kept() != 0);
    if !kept {
        free_side_boxes(world);
    }
    let dialog = world.dialog_mut();
    let conversation = &mut dialog.conversation;
    conversation.current = -1;
    conversation.exec.options = StartOptions(0);
    conversation.exec.box_total = 0;
    conversation.exec.caller_portrait = 0;
    conversation.owner = None;
    dialog.hooks = Default::default();
    dialog.script_hook = None;
}

/// F5 \[preferred name\]. `func_808001DC_gcdialogexec`: the end: the dialog stored as the one before, the
/// close hook (for no owner, or an owner that is still there), the kit's notice to an owner that takes
/// them, the player released if the dialog made him talk, the music's duck removed, and the reset.
#[doc(alias = "func_808001DC_gcdialogexec")]
pub fn end_conversation<W: ExecWorld>(world: &mut W) {
    let current = world.dialog().conversation.current;
    world.dialog_mut().conversation.exec.previous = current;
    let answer = i32::from(world.dialog().conversation.exec.answer);
    let current = i32::from(current);
    if let Some(hook) = world.dialog().hooks.on_close {
        let (owner, id) = {
            let conversation = &world.dialog().conversation;
            (conversation.owner, conversation.owner_id)
        };
        match owner {
            None => hook(world, None, current, answer),
            Some(marker) => {
                if crate::subsystems::dialog::owner_matches(world, marker, id) {
                    hook(world, Some(marker), current, answer);
                }
            }
        }
    }
    let (owner, id) = {
        let conversation = &world.dialog().conversation;
        (conversation.owner, conversation.owner_id)
    };
    if let Some(marker) = owner
        && crate::subsystems::dialog::owner_matches(world, marker, id)
        && world.owner_takes_notices(marker)
    {
        world.notify_dialog_ended(marker, current, answer);
    }
    let (options, guard, player) = {
        let conversation = &world.dialog().conversation;
        (
            conversation.exec.options,
            conversation.flags.result_line_guard(),
            conversation.exec.player,
        )
    };
    if options.0 & StartOptions::PLAYER_TALKS != 0
        && (!world.in_special_sequence() || !guard)
        && world.player_present(player)
    {
        world.set_player_talking(player, 0);
    }
    world.remove_music_duck();
    reset_conversation(world);
}

/// F11 \[fixed\]. `func_80800A50_gcdialogexec` (`gcdialogexec_entrypoint_6`): enters a phase: the phase's
/// work, then the store (a second entry into 6 is nothing).
///
/// | Phase | Work |
/// |---|---|
/// | 1 | the boxes not kept slide in, the kept flags are cleared, no extra string |
/// | 5 | the boxes not kept, and the extra box, close and slide out |
/// | 6 | the script runs to the next line (twice, one pass for each side), the camera's shot, the boxes close that are not kept |
/// | 7 | the conversation ends; the phase becomes 0 |
/// | 8 | the boxes not kept are freed; the conversation ends |
/// | 10 | the extra box closes and slides out |
/// | 11 | the extra box opens |
#[doc(alias = "func_80800A50_gcdialogexec")]
#[doc(alias = "gcdialogexec_entrypoint_6")]
#[doc(alias = "_gcdialogexec_entrypoint_6")]
pub fn enter_phase<W: ExecWorld>(world: &mut W, phase: ConversationPhase) {
    if world.dialog().conversation.phase == ConversationPhase::ADVANCING
        && phase == ConversationPhase::ADVANCING
    {
        return;
    }
    let mut next = phase;
    match phase {
        ConversationPhase::STARTING => {
            for side in 0..2 {
                if world.dialog().conversation.zoomboxes[side].is_some() {
                    let kept = world.dialog().conversation.sides[side].kept();
                    if kept == 0 {
                        world.request_zoombox(ConversationBox::Side(side), BoxRequest::SlideIn);
                    }
                    world.dialog_mut().conversation.sides[side].set_kept(0);
                }
            }
            world.dialog_mut().conversation.exec.extra_string = -1;
        }
        ConversationPhase::CLOSING => {
            for side in 0..2 {
                let conversation = &world.dialog().conversation;
                if conversation.zoomboxes[side].is_some() && conversation.sides[side].kept() == 0 {
                    close_and_slide_out(world, ConversationBox::Side(side));
                }
            }
            if world.dialog().conversation.extra_zoombox.is_some() {
                close_and_slide_out(world, ConversationBox::Extra);
            }
        }
        ConversationPhase::ADVANCING => advance_script(world),
        ConversationPhase::ENDING => {
            end_conversation(world);
            next = ConversationPhase::IDLE;
        }
        ConversationPhase::FREEING => {
            for side in 0..2 {
                if world.dialog().conversation.sides[side].kept() == 0 {
                    world.free_conversation_zoombox(ConversationBox::Side(side));
                }
            }
            end_conversation(world);
        }
        ConversationPhase::CHOOSING => {
            if world.dialog().conversation.extra_zoombox.is_some() {
                close_and_slide_out(world, ConversationBox::Extra);
            }
        }
        ConversationPhase::EXTRA_BOX => open_extra_box(world),
        _ => {}
    }
    world.dialog_mut().conversation.phase = next;
}

/// A box is asked to close and then to slide out.
fn close_and_slide_out<W: ExecWorld>(world: &mut W, which: ConversationBox) {
    world.request_zoombox(which, BoxRequest::Close);
    world.request_zoombox(which, BoxRequest::SlideOut);
}

/// Phase 6's work: [`step_script`] until both sides have nothing more to do now (two passes), the camera's
/// shot the script asked for, and the count of the boxes that close.
fn advance_script<W: ExecWorld>(world: &mut W) {
    world.dialog_mut().conversation.flags.set_advancing(true);
    let mut shot = -1;
    for _ in 0..2 {
        loop {
            let result = step_script(world);
            if result == 0 {
                break;
            }
            if result >= 2 {
                shot = result - 1;
            }
        }
    }
    if shot != -1 && world.dialog().conversation.exec.options.0 & StartOptions::NO_CAMERA == 0 {
        world.show_camera_shot(ShotCode(shot), 0);
    }
    world
        .dialog_mut()
        .conversation
        .exec
        .counters
        .set_pending_closes(0);
    for side in 0..2 {
        world.dialog_mut().conversation.sides[side].set_kept(0);
        if world.dialog().conversation.zoomboxes[side].is_some() {
            let closed = u8::from(world.close_conversation_zoombox(ConversationBox::Side(side)));
            let counters = &mut world.dialog_mut().conversation.exec.counters;
            counters.set_pending_closes(counters.pending_closes().wrapping_add(closed));
        }
    }
    world.dialog_mut().conversation.flags.set_advancing(false);
}

/// F12 \[fixed\]. `func_80800D30_gcdialogexec` (`gcdialogexec_entrypoint_5`): a side box changed its
/// status. A box slid in is counted; a page done asks for the next line; a box closed is counted (while
/// the script advances the count is of the closes still to come) and the conversation moves on when all
/// are in; a box reset is counted and the conversation ends when all are.
#[doc(alias = "func_80800D30_gcdialogexec")]
#[doc(alias = "gcdialogexec_entrypoint_5")]
#[doc(alias = "_gcdialogexec_entrypoint_5")]
pub fn side_box_status<W: ExecWorld>(world: &mut W, _portrait: Portrait, status: ZoomboxStatus) {
    match status {
        ZoomboxStatus::SLID_IN => {
            let counters = &mut world.dialog_mut().conversation.exec.counters;
            counters.set_slid_in(counters.slid_in().wrapping_add(1));
        }
        ZoomboxStatus::PAGE_DONE => enter_phase(world, ConversationPhase::NEXT_LINE),
        ZoomboxStatus::CLOSED => box_closed(world),
        ZoomboxStatus::RESET => box_reset(world),
        _ => {}
    }
}

/// The sides with a box kept for the next dialog.
fn kept_sides<W: ExecWorld>(world: &mut W) -> u8 {
    world
        .dialog()
        .conversation
        .sides
        .iter()
        .map(|side| u8::from(side.kept() != 0))
        .sum()
}

fn box_closed<W: ExecWorld>(world: &mut W) {
    if world.dialog().conversation.phase == ConversationPhase::ADVANCING {
        let counters = &mut world.dialog_mut().conversation.exec.counters;
        counters.set_pending_closes(counters.pending_closes().wrapping_sub(1));
        if counters.pending_closes() == 0 {
            let phase = if kept_sides(world) != 0 {
                ConversationPhase::FREEING
            } else {
                ConversationPhase::CLOSING
            };
            enter_phase(world, phase);
        }
    } else {
        let kept = kept_sides(world);
        let exec = &world.dialog().conversation.exec;
        if exec.counters.closed() < kept {
            let counters = &mut world.dialog_mut().conversation.exec.counters;
            counters.set_closed(counters.closed().wrapping_add(1));
            let exec = &world.dialog().conversation.exec;
            if i32::from(exec.counters.closed()) + i32::from(exec.counters.reset())
                == i32::from(exec.box_total)
            {
                enter_phase(world, ConversationPhase::FREEING);
            }
        }
    }
}

fn box_reset<W: ExecWorld>(world: &mut W) {
    let counters = &mut world.dialog_mut().conversation.exec.counters;
    counters.set_reset(counters.reset().wrapping_add(1));
    let exec = &world.dialog().conversation.exec;
    if i32::from(exec.counters.reset()) == i32::from(exec.box_total) {
        enter_phase(world, ConversationPhase::ENDING);
    }
    let exec = &world.dialog().conversation.exec;
    if i32::from(exec.counters.closed()) + i32::from(exec.counters.reset())
        == i32::from(exec.box_total)
    {
        enter_phase(world, ConversationPhase::FREEING);
    }
}

/// F13 \[fixed\]. `func_80800F60_gcdialogexec` (`gcdialogexec_entrypoint_9`): the extra box changed its
/// status. A page done while the extra box shows asks for the answer's phase (4); a box reset while the
/// answer is chosen (10) goes on to the next line (2), or frees the boxes (8) when the current side's box
/// is kept.
#[doc(alias = "func_80800F60_gcdialogexec")]
#[doc(alias = "gcdialogexec_entrypoint_9")]
#[doc(alias = "_gcdialogexec_entrypoint_9")]
pub fn extra_box_status<W: ExecWorld>(world: &mut W, _portrait: Portrait, status: ZoomboxStatus) {
    match status {
        ZoomboxStatus::PAGE_DONE
            if world.dialog().conversation.phase == ConversationPhase::EXTRA_BOX =>
        {
            enter_phase(world, ConversationPhase::EXTRA_SHOWN);
        }
        ZoomboxStatus::RESET
            if world.dialog().conversation.phase == ConversationPhase::CHOOSING =>
        {
            let conversation = &world.dialog().conversation;
            let phase = if conversation.sides[conversation.flags.side()].kept() != 0 {
                ConversationPhase::FREEING
            } else {
                ConversationPhase::NEXT_LINE
            };
            enter_phase(world, phase);
        }
        _ => {}
    }
}
