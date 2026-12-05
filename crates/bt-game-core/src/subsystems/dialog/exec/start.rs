//! `subsystems::dialog::exec::start`: starting a dialog and the queue of waiting dialogs
//! (`overlays/gc/dialog/exec.c`, plan `plans/4d/l3/exec.md` T7, T8, F14, F15, F17 to F23).
//!
//! [`start_or_queue`] starts a dialog when none runs, or keeps it in the queue of four ([`QueueCursor`]:
//! the dialogs waiting and the next to start, a nibble each); [`start_next_queued`] starts the next one;
//! [`begin`] is the start itself (the tables, the counters, a box for each side, the first phase).
//!
//! # Provenance
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80801008_gcdialogexec`, `func_80801020_gcdialogexec` | [`box_y`], [`box_on_right`] |
//! | `func_808011A4_gcdialogexec`, `gcdialogexec_entrypoint_4` | [`configure_side_boxes`] |
//! | `func_80801268_gcdialogexec` | [`begin`] |
//! | `gcdialogexec_entrypoint_0` | [`start_or_queue`] |
//! | `gcdialogexec_entrypoint_1` | [`start_next_queued`] |
//! | `gcdialogexec_entrypoint_2` | [`close_conversation`] |
//! | `gcdialogexec_entrypoint_3` | [`start_scripted`] |
//! | `gcdialogexec_entrypoint_8` | [`next_line`] |
//!
//! # Equivalence decisions
//!
//! * The queue's slot is computed as the original: the read nibble plus the count nibble, minus 4 once; it
//!   is not a ring buffer index, so the overflow behaviour is the original's: a count of 4 overwrites the
//!   next entry to start, and a slot beside the four entries panics.
//! * The value hook of a scripted dialog ([`ScriptDialogHook`])
//!   is kept in `Dialog::script_hook`, beside the three hooks of a start (the original has one slot for the
//!   third; the two types differ).
//!
//! # Panics (glitch candidates, DEVIATIONS)
//!
//! * "queued dialog beside the queue": the slot of a new queued dialog, or the next to start, is not one of
//!   the four.
//! * "line beside the side's table": a side's table is empty (or [`begin`] scans past it).

use bt_core::math::vec3::{Vec3, is_zero};

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::PlayerSlot;
use crate::subsystems::dialog::zoombox::{VoiceMode, ZoomboxListener};
use crate::subsystems::dialog::{
    ConversationBox, DialogHooks, Portrait, ScriptDialogHook, StartOptions, StartRequest,
    owner_matches,
};

use super::phases::{ConversationPhase, enter_phase};
use super::script::{BoxRequest, BoxSettings, ExecWorld, VoiceEffect, line_of, parse_script};

/// The dialogs that can wait (+0x184, four entries of 0x2C bytes).
pub const QUEUE_LENGTH: usize = 4;

/// T7 \[fixed; O3: one byte, named views\]. +0x161: the dialogs waiting (the high nibble) and the next to
/// start (the low nibble); each wraps at 16.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct QueueCursor(pub u8);

impl QueueCursor {
    /// The dialogs waiting.
    #[must_use]
    pub fn waiting(self) -> u8 {
        self.0 >> 4
    }

    /// The next to start.
    #[must_use]
    pub fn next(self) -> u8 {
        self.0 & 0xF
    }

    /// Stores the dialogs waiting (four bits).
    pub fn set_waiting(&mut self, value: u8) {
        self.0 = (self.0 & 0x0F) | ((value & 0xF) << 4);
    }

    /// Stores the next to start (four bits).
    pub fn set_next(&mut self, value: u8) {
        self.0 = (self.0 & 0xF0) | (value & 0xF);
    }
}

/// T8 \[fixed\]. A waiting dialog (+0x184 + 0x2C * i): what the start of a dialog was asked for.
pub struct QueuedDialog<W> {
    /// The dialog (16 bits: the queue keeps a halfword).
    pub dialog: i16,
    /// The start options.
    pub options: StartOptions,
    /// Where the camera looks (the zero vector for none).
    pub camera_target: Vec3,
    /// Who asked.
    pub owner: Option<MarkerId>,
    /// The portrait argument.
    pub portrait: i16,
    /// The owner's marker id when it asked (-1 for none).
    pub owner_id: i32,
    /// The close, page and choice hooks.
    pub hooks: DialogHooks<W>,
    /// The value hook of a scripted dialog.
    pub script_hook: Option<ScriptDialogHook<W>>,
    /// The player the dialog talks to.
    pub player: PlayerSlot,
}

impl<W> Clone for QueuedDialog<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for QueuedDialog<W> {}

impl<W> Default for QueuedDialog<W> {
    fn default() -> Self {
        QueuedDialog {
            dialog: 0,
            options: StartOptions(0),
            camera_target: Vec3::default(),
            owner: None,
            portrait: 0,
            owner_id: 0,
            hooks: DialogHooks::default(),
            script_hook: None,
            player: PlayerSlot(0),
        }
    }
}

/// F14 \[preferred name\]. `func_80801008_gcdialogexec`: a side's box height (the first side's 0xC8, the
/// second's 0x1C).
#[doc(alias = "func_80801008_gcdialogexec")]
#[must_use]
pub fn box_y(side: usize) -> i16 {
    if side != 0 { 0x1C } else { 0xC8 }
}

/// F15 \[preferred name\]. `func_80801020_gcdialogexec`: whether a side's box is on the right (the second
/// side's).
#[doc(alias = "func_80801020_gcdialogexec")]
#[must_use]
pub fn box_on_right(side: usize) -> bool {
    side != 0
}

/// F17 \[preferred name\]. `func_808011A4_gcdialogexec` (`gcdialogexec_entrypoint_4`, no caller in the
/// game): the speeds of both side boxes that are there: the waiting frames, the scrolling speed, the
/// seconds a character takes to type, and the two input flags (the opening takes 0.4 seconds).
#[doc(alias = "func_808011A4_gcdialogexec")]
#[doc(alias = "gcdialogexec_entrypoint_4")]
#[doc(alias = "_gcdialogexec_entrypoint_4")]
pub fn configure_side_boxes<W: ExecWorld>(
    world: &mut W,
    wait_frames: i32,
    scroll_speed: i32,
    duration: i32,
    accepts_input: bool,
    menu_input: bool,
) {
    for side in 0..2 {
        if world.dialog().conversation.zoomboxes[side].is_some() {
            world.configure_zoombox(
                ConversationBox::Side(side),
                BoxSettings {
                    duration: duration as f32,
                    wait_frames,
                    scroll_speed,
                    open_duration: 0.4,
                    accepts_input,
                    menu_input,
                },
            );
        }
    }
}

/// F18 \[fixed\]. `func_80801268_gcdialogexec`: starts a dialog now. The caller's portrait, the tables, the
/// counters cleared, the hooks and the owner stored; for each side the line codes and its box (made unless
/// the dialog before kept it, then given the owner as its speaker); the current dialog and the options;
/// the first side; then phase 6 (a special sequence with the guard set: the answer 1) or phase 1, and the
/// boxes' speeds.
///
/// # Panics
///
/// "line beside the side's table" for a side without lines.
#[doc(alias = "func_80801268_gcdialogexec")]
pub fn begin<W: ExecWorld>(
    world: &mut W,
    request: &StartRequest<W>,
    script_hook: Option<ScriptDialogHook<W>>,
) {
    world.dialog_mut().conversation.exec.caller_portrait = request.portrait as u8;
    parse_script(world, request.dialog);
    let owner_id = request.owner.map_or(-1, |owner| {
        let id = world.marker_id(owner);
        if id != 0 { id } else { -1 }
    });
    {
        let dialog = world.dialog_mut();
        dialog.conversation.owner = request.owner;
        dialog.conversation.exec.counters.0 = 0;
        dialog.conversation.exec.box_total = 0;
        dialog.hooks = request.hooks;
        dialog.script_hook = script_hook;
        dialog.conversation.owner_id = owner_id;
        dialog.conversation.flags.set_substitutions(0);
    }
    for side in 0..2 {
        begin_side(world, side, request, owner_id);
    }
    let conversation = &mut world.dialog_mut().conversation;
    conversation.current = request.dialog as i16;
    conversation.exec.options = request.options;
    let first = conversation.line_codes[0].0 < 0;
    conversation.flags.set_side(usize::from(!first));
    conversation.flags.set_open_next(true);
    let scripted =
        world.in_special_sequence() && world.dialog().conversation.flags.result_line_guard();
    world.dialog_mut().conversation.exec.answer = if scripted { 1 } else { -1 };
    let scripted =
        world.in_special_sequence() && world.dialog().conversation.flags.result_line_guard();
    enter_phase(
        world,
        if scripted {
            ConversationPhase::ADVANCING
        } else {
            ConversationPhase::STARTING
        },
    );
    let options = request.options.0;
    configure_side_boxes(
        world,
        5,
        2,
        15,
        options & StartOptions::ANSWERS_INPUT != 0,
        options & StartOptions::MENU_INPUT != 0,
    );
}

/// One side of [`begin`]'s loop.
fn begin_side<W: ExecWorld>(world: &mut W, side: usize, request: &StartRequest<W>, owner_id: i32) {
    let (first_code, first_text, mut scan, count) = {
        let exec = &world.dialog().conversation.exec;
        let first = line_of(&exec.lines[side], 0);
        (first.code, first.text.clone(), 0, exec.lines[side].len())
    };
    while line_of(&world.dialog().conversation.exec.lines[side], scan)
        .code
        .0
        < -5
        && scan < count
    {
        scan += 1;
    }
    let code = line_of(&world.dialog().conversation.exec.lines[side], scan).code;
    {
        let conversation = &mut world.dialog_mut().conversation;
        conversation.line_codes[side] = first_code;
        conversation.exec.texts[side] = Some(first_text);
        conversation.exec.line_index[side] = 0;
        conversation.box_y[side] = box_y(side);
        conversation.sides[side].set_busy(false);
    }
    let kept = world.dialog().conversation.sides[side].kept() != 0;
    let place = ConversationBox::Side(side);
    if code.0 >= 0 {
        if !kept {
            let portrait = code.portrait();
            let right = if portrait != Portrait(0x29) && portrait != Portrait(0x84) {
                box_on_right(side)
            } else {
                !box_on_right(side)
            };
            let zoombox = world.create_zoombox(
                i32::from(box_y(side)),
                portrait,
                VoiceMode(0),
                right,
                Some(ZoomboxListener::ConversationSide),
            );
            world.dialog_mut().conversation.zoomboxes[side] = Some(zoombox);
            if request.options.0 & StartOptions::NO_VOICE_FALLOFF != 0 {
                world.set_zoombox_voice(place, VoiceEffect::Falloff, false);
            }
            if request.options.0 & StartOptions::VOICE_REVERB != 0 {
                world.set_zoombox_voice(place, VoiceEffect::Reverb, true);
            }
        } else {
            let owner = world.dialog().conversation.owner;
            if owner.is_some_and(|owner| owner_matches(world, owner, owner_id)) {
                let portrait =
                    Portrait(i16::from(world.dialog().conversation.exec.caller_portrait));
                world.set_zoombox_speaker(place, owner, portrait, owner_id);
            }
            let counters = &mut world.dialog_mut().conversation.exec.counters;
            counters.set_slid_in(counters.slid_in().wrapping_add(1));
        }
        world.dialog_mut().conversation.exec.box_total =
            world.dialog().conversation.exec.box_total.wrapping_add(1);
    } else if code.0 < -4 {
        if kept {
            world.request_zoombox(place, BoxRequest::SlideOut);
            world.dialog_mut().conversation.exec.box_total =
                world.dialog().conversation.exec.box_total.wrapping_add(1);
        } else {
            world.dialog_mut().conversation.zoomboxes[side] = None;
        }
        world.dialog_mut().conversation.sides[side].set_kept(0);
    } else if kept {
        let exec = &mut world.dialog_mut().conversation.exec;
        exec.box_total = exec.box_total.wrapping_add(1);
        exec.counters
            .set_slid_in(exec.counters.slid_in().wrapping_add(1));
    }
}

/// The slot of a queued dialog: the next to start plus the dialogs waiting, minus 4 once.
///
/// # Panics
///
/// "queued dialog beside the queue" for a slot of 4 and up (the original writes beside the four entries).
fn queue_slot(index: u8) -> usize {
    let slot = usize::from(index);
    assert!(slot < QUEUE_LENGTH, "queued dialog beside the queue");
    slot
}

/// F19 \[fixed\]. `gcdialogexec_entrypoint_0`: starts a dialog now (when none runs: the main player is the
/// talker, the player is turned towards the camera target (by the second side's first code) if the options say so, the music ducked; 1),
/// or keeps it in the queue (the option "queue" or "replace"; 1), or refuses (0). The option "replace"
/// first closes the running dialog, or empties the queue where the running dialog has the option "no
/// advance".
///
/// # Panics
///
/// "queued dialog beside the queue" where the slot is not one of the four.
#[doc(alias = "gcdialogexec_entrypoint_0")]
#[doc(alias = "_gcdialogexec_entrypoint_0")]
pub fn start_or_queue<W: ExecWorld>(world: &mut W, request: StartRequest<W>) -> u32 {
    start_with_script_hook(world, request, None)
}

/// [`start_or_queue`] with the value hook of a scripted dialog.
fn start_with_script_hook<W: ExecWorld>(
    world: &mut W,
    request: StartRequest<W>,
    script_hook: Option<ScriptDialogHook<W>>,
) -> u32 {
    let options = request.options.0;
    if !world.dialog().conversation.active() {
        let player = world.main_player();
        world.dialog_mut().conversation.exec.player = player;
        begin(world, &request, script_hook);
        if options & StartOptions::PLAYER_TALKS != 0 && talk_applies(world) {
            let mode = if world.dialog().conversation.line_codes[1].0 < 0 {
                1
            } else {
                3
            };
            match request.camera_target {
                Some(target) => world.set_player_talking_towards(player, mode, &target),
                None => world.set_player_talking(player, mode),
            }
        }
        world.add_music_duck();
        return 1;
    }
    if options & StartOptions::REPLACE != 0 {
        if world.dialog().conversation.exec.options.0 & StartOptions::NO_ADVANCE == 0 {
            close_conversation(world);
        } else {
            world.dialog_mut().conversation.queue.0 = 0;
        }
    }
    if options & (StartOptions::QUEUE | StartOptions::REPLACE) == 0 {
        return 0;
    }
    let cursor = world.dialog().conversation.queue;
    let mut slot = cursor.next() + cursor.waiting();
    if usize::from(slot) >= QUEUE_LENGTH {
        slot -= 4;
    }
    let slot = queue_slot(slot);
    let owner_id = request.owner.map_or(-1, |owner| {
        let id = world.marker_id(owner);
        if id != 0 { id } else { -1 }
    });
    let player = world.main_player();
    world.dialog_mut().queue[slot] = QueuedDialog {
        dialog: request.dialog as i16,
        options: StartOptions(options),
        camera_target: request.camera_target.unwrap_or_default(),
        owner: request.owner,
        portrait: request.portrait,
        owner_id,
        hooks: request.hooks,
        script_hook,
        player,
    };
    let queue = &mut world.dialog_mut().conversation.queue;
    queue.set_waiting(queue.waiting().wrapping_add(1));
    if options & StartOptions::PLAYER_TALKS != 0 && talk_applies(world) {
        let mode = world.player_talk_mode(player);
        if mode == 0 {
            match request.camera_target {
                Some(target) => world.set_player_talking_towards(player, 2, &target),
                None => world.set_player_talking(player, 2),
            }
        } else {
            let mode = world.player_talk_mode(player);
            world.set_player_talking(player, mode);
        }
    }
    1
}

/// Whether the player's talk is set at all: not while a special sequence runs with the guard set.
fn talk_applies<W: ExecWorld>(world: &mut W) -> bool {
    !world.in_special_sequence() || !world.dialog().conversation.flags.result_line_guard()
}

/// F20 \[fixed\]. `gcdialogexec_entrypoint_1`: starts the next waiting dialog: the entry the read nibble
/// names is begun, its owner id and player restored as queued, the music ducked and, if the dialog makes
/// the player talk, the player released and turned (towards the camera target, unless it is the zero
/// vector); then the read nibble moves on (past 4 it wraps by 4) and one less waits.
///
/// # Panics
///
/// "queued dialog beside the queue" where the read nibble is not one of the four.
#[doc(alias = "gcdialogexec_entrypoint_1")]
#[doc(alias = "_gcdialogexec_entrypoint_1")]
pub fn start_next_queued<W: ExecWorld>(world: &mut W) {
    let index = queue_slot(world.dialog().conversation.queue.next());
    let entry = world.dialog().queue[index];
    let request = StartRequest {
        dialog: i32::from(entry.dialog),
        options: entry.options,
        camera_target: None,
        owner: entry.owner,
        hooks: entry.hooks,
        portrait: entry.portrait,
    };
    begin(world, &request, entry.script_hook);
    let conversation = &mut world.dialog_mut().conversation;
    conversation.owner_id = entry.owner_id;
    conversation.exec.player = entry.player;
    world.add_music_duck();
    if entry.options.0 & StartOptions::PLAYER_TALKS != 0 && talk_applies(world) {
        if world.player_present(entry.player) {
            world.set_player_talking(entry.player, 0);
        }
        let mode = if world.dialog().conversation.line_codes[1].0 < 0 {
            1
        } else {
            3
        };
        if is_zero(&entry.camera_target) {
            if world.player_present(entry.player) {
                world.set_player_talking(entry.player, mode);
            }
        } else if world.player_present(entry.player) {
            world.set_player_talking_towards(entry.player, mode, &entry.camera_target);
        }
    }
    let queue = &mut world.dialog_mut().conversation.queue;
    let mut next = queue.next().wrapping_add(1) & 0xF;
    if next >= 4 {
        next -= 4;
    }
    queue.set_next(next);
    queue.set_waiting(queue.waiting().wrapping_sub(1));
}

/// F21 \[fixed\]. `gcdialogexec_entrypoint_2`: closes the conversation: both sides' kept flags are
/// cleared; while a dialog runs it ends now (phase 6); else the boxes are closed (and counted) and phase 6
/// is entered directly if any did; and the queue is emptied.
#[doc(alias = "gcdialogexec_entrypoint_2")]
#[doc(alias = "_gcdialogexec_entrypoint_2")]
pub fn close_conversation<W: ExecWorld>(world: &mut W) {
    for side in &mut world.dialog_mut().conversation.sides {
        side.set_kept(0);
    }
    if world.dialog().conversation.active() {
        enter_phase(world, ConversationPhase::ADVANCING);
    } else if world.dialog().conversation.phase != ConversationPhase::ADVANCING {
        world
            .dialog_mut()
            .conversation
            .exec
            .counters
            .set_pending_closes(0);
        for side in 0..2 {
            world.dialog_mut().conversation.sides[side].set_kept(0);
            if world.dialog().conversation.zoomboxes[side].is_some() {
                let closed =
                    u8::from(world.close_conversation_zoombox(ConversationBox::Side(side)));
                let counters = &mut world.dialog_mut().conversation.exec.counters;
                counters.set_pending_closes(counters.pending_closes().wrapping_add(closed));
            }
        }
        let conversation = &mut world.dialog_mut().conversation;
        if conversation.exec.counters.pending_closes() != 0 {
            conversation.phase = ConversationPhase::ADVANCING;
        }
    }
    world.dialog_mut().conversation.queue = QueueCursor(0);
}

/// F22 \[fixed\]. `gcdialogexec_entrypoint_3`: a scripted dialog: the dialog `text + 0xE06` is started
/// (options 0x44: no advance and "queue") without owner, hooks or camera target but the value hook, and the
/// boxes' speeds set whether it started or not. Always 1.
#[doc(alias = "gcdialogexec_entrypoint_3")]
#[doc(alias = "_gcdialogexec_entrypoint_3")]
pub fn start_scripted<W: ExecWorld>(
    world: &mut W,
    text: i32,
    first: i32,
    second: i32,
    third: i32,
    value_hook: Option<ScriptDialogHook<W>>,
) -> u32 {
    let request = StartRequest {
        dialog: text.wrapping_add(0xE06),
        options: StartOptions(StartOptions::NO_ADVANCE | StartOptions::QUEUE),
        camera_target: None,
        owner: None,
        hooks: DialogHooks::default(),
        portrait: 0,
    };
    start_with_script_hook(world, request, value_hook);
    configure_side_boxes(world, second, third, first, false, false);
    1
}

/// F23 \[fixed\]. `gcdialogexec_entrypoint_8`: the next line (phase 2).
#[doc(alias = "gcdialogexec_entrypoint_8")]
#[doc(alias = "_gcdialogexec_entrypoint_8")]
pub fn next_line<W: ExecWorld>(world: &mut W) {
    enter_phase(world, ConversationPhase::NEXT_LINE);
}
