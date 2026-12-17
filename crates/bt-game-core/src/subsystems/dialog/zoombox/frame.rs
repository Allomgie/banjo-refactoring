//! `subsystems::dialog::zoombox::frame`: the zoombox's life: the constructor and the free, the frame's update
//! (one step for each state, then the requests that follow a status change), the close and dismiss, and the
//! text and mouth helpers (`overlays/gc/zoombox.c`, plan `plans/4d/l3/zoombox.md` F23 to F28, F34 to F36, F41).
//!
//! The original's `gczoombox_entrypoint_4` (298 lines) is cut into [`advance_zoombox`] (the frame's set-up and
//! the state's step, ending where a state reports a status), the listener's call and [`follow_requests`] (what
//! the same state does after the report, every frame, whether the status changed or not): the conversation's
//! boxes need the cut ([`update_conversation_zoombox`], the listener writes requests into the box and may free
//! it).
//!
//! # Panics (glitch candidates)
//!
//! A typed segment that reaches beside its line's 48 bytes ([`TYPED_OVERFLOW`]; the original writes into the
//! next line); G3 the 65th mouth frame of a segment: "mouth frame beside the box's 64" (the original writes the top byte of
//! the speaker's marker pointer and then crashes on it); a string that is not there: "zoombox: no string
//! {index}" (the original reads through NULL); a segment byte beside the box's 48: see `Zoombox::segment_byte`.
//!
//! # Equivalence decisions
//!
//! \[Q-4dL3-12\] The mouth sequence's scratch is 32 bytes in the overlay's bss and its terminator can land at
//! index 32; the port's local has 33 bytes and does not reproduce the byte past the overlay (DEVIATIONS).
//! \[Q-4dL3-13\] When the listener frees the conversation's box, the original goes on writing the rest of the
//! frame into the freed block; the port skips it. A box that the slot holds after the listener is stepped
//! as the original steps its block (DEVIATIONS, glitch candidate).

use bt_audio::sfx::SourceId;
use bt_core::math::curve_lookup;
use bt_core::math::float::truncate_to_i32;

use super::record::{
    LINE_BYTES, MOUTH_FRAMES, TextRef, Zoombox, ZoomboxFlags, ZoomboxRequests, ZoomboxState,
    clear_text, copy_text, is_icon_code, pauses_after,
};
use super::tables::ZoomboxTables;
use super::voice::{
    load_portrait, make_voices, release_portrait, release_previous_portrait, stop_voices,
};
use super::{VoiceMode, ZoomboxListener};
use crate::actors::framework::markers::MarkerId;
use crate::subsystems::dialog::zoombox_data::ZoomboxDataWorld;
use crate::subsystems::dialog::{
    ConversationBox, DialogState, DialogWorld, MarkerQuery, Portrait, ZoomboxStatus,
};
use bt_core::math::color::Rgb8;
use bt_core::math::vec3::ShortVec3;

/// The panic of a typed segment that reaches beside its line's 48 bytes (the original writes into the
/// next line).
pub const TYPED_OVERFLOW: &str = "zoombox: typed text beside the line's 48 bytes";

/// The buttons of the frame: the hold frames of the face and C buttons (the first is the confirm button) and
/// of the shoulder buttons (the first is the quick button). The original asks for nine words and reads two.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZoomboxButtons {
    /// `func_80015E80` or `func_80015ECC`: the face and C buttons.
    pub face: [i32; 6],
    /// `func_80015F28` or `func_80015F5C`: the shoulder buttons.
    pub shoulder: [i32; 3],
}

/// What the zoombox needs of the world (D-27: accessors and up-calls, no alias). Implemented by the game's
/// `World`; the oracle's adapter maps each method to the original's callee. The root's line state is the
/// world's [`DialogState`] (`Dialog::reset_line`, `set_speaker`, `start_line`), a marker's id its
/// [`MarkerQuery`], the portrait table and the sound sources its [`ZoomboxDataWorld`].
pub trait ZoomboxWorld: ZoomboxDataWorld + DialogState + MarkerQuery {
    /// `func_80015E80` and `func_80015F28` (`menu_input` false) or `func_80015ECC` and `func_80015F5C`
    /// (true), in that order: the buttons of the frame.
    fn zoombox_buttons(&mut self, menu_input: bool) -> ZoomboxButtons;
    /// `func_800D8FF8`: the frame's time.
    fn frame_delta(&mut self) -> f32;
    /// `func_800D9004`: the frame's time, not clamped (the menus').
    fn unclamped_frame_delta(&mut self) -> f32;
    /// `_glintrosyncDll_entrypoint_5`: the intro's time.
    fn intro_frame_delta(&mut self) -> f32;
    /// `func_8001211C`: the frame count.
    fn frame_count(&mut self) -> i32;
    /// `func_800C710C`: whether the sound channel may fire this frame.
    fn sound_channel_ready(&mut self, channel: i32) -> bool;
    /// `_gcaudiolist_entrypoint_1`: a sound of the box's sound set.
    fn play_box_sound(&mut self, kind: i32, set: i16);
    /// `func_800DC1AC`: a float from 0 up to 1 (the box's own random stream).
    fn random_unit(&mut self) -> f32;
    /// `func_800E6A00`: the flag the constructor keeps as the intro-time bit (the low bit of the word).
    fn animation_mode_flag(&mut self) -> bool;
    /// `func_800EC370`: a marker's position.
    fn marker_position(&mut self, marker: MarkerId) -> ShortVec3;
    /// `_suexpression_entrypoint_0`: the vertical offset of the portrait's expression.
    fn speaker_expression_offset(&mut self, portrait: Portrait) -> f32;
    /// `func_80101238`: a message to every actor.
    fn broadcast_message(&mut self, message: i32, argument: i32);
    /// `func_800D36C4`: a glyph's width in a font.
    fn glyph_width(&mut self, font: i32, ch: i32) -> i32;
    /// `func_800A8184`: the game mode.
    fn game_mode(&mut self) -> i32;
    /// `func_800A819C`: the frame's sub-mode.
    fn frame_sub_mode(&mut self) -> i32;
    /// `func_800DA298`: a progress flag.
    fn progress_flag(&mut self, flag: i32) -> bool;
    /// `func_800AF5A0` of `func_800D674C`: the frame count of a portrait's sprite asset.
    fn portrait_frame_count(&mut self, asset: u16) -> u8;
    /// `func_800C429C`: a new sound source of a sound at a priority.
    fn new_voice_source(&mut self, sound: i32, priority: i32) -> SourceId;
    /// `func_800C32C4`: a source's reverb.
    fn set_source_reverb(&mut self, source: SourceId, reverb: i32);
    /// `func_800C2FDC`: frees a source.
    fn release_source(&mut self, source: SourceId);
    /// `func_800C3D78`: whether a source plays.
    fn is_source_playing(&mut self, source: SourceId) -> bool;
    /// `func_800C3CE8`: stops a source.
    fn stop_source(&mut self, source: SourceId);
    /// `func_800C431C`: a source's falloff.
    fn set_source_falloff(&mut self, source: SourceId, falloff: i32);
    /// `func_800C3528`: a source's effect mix.
    fn set_source_effect(&mut self, source: SourceId, effect: i32);
    /// `func_800FC74C`: stops a music track.
    fn stop_track(&mut self, track: i32);
    /// The zoombox's tables (ROM).
    fn zoombox_tables(&self) -> &ZoomboxTables;
}

/// The status a state reported this frame, and whether it changed (F27): the listener hears of a change; what
/// the state does next ([`follow_requests`]) runs either way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoomboxStatusReport {
    /// The status the state stored.
    pub status: ZoomboxStatus,
    /// Whether it differs from the status before.
    pub changed: bool,
}

/// The bits of the flag word that `gczoombox_entrypoint_5` clears (the others it sets one by one).
const CLEARED_AT_CREATION: u32 = 0xfef3e079;

/// `gczoombox_entrypoint_5`: a new box in the state `Created`: loads the portrait and its voices; the typing
/// and open speeds are the defaults of [`Zoombox::configure`]. The bytes of the original's block that it does
/// not write (the scroll step, the drawn lines) start at zero \[A\].
#[doc(alias = "gczoombox_entrypoint_5")]
pub fn new_zoombox<W: ZoomboxWorld>(
    world: &mut W,
    y: i32,
    portrait: Portrait,
    voice_mode: VoiceMode,
    right_side: bool,
    listener: Option<ZoomboxListener>,
) -> Box<Zoombox> {
    let mut zoombox = Box::new(Zoombox::default());
    zoombox.listener = listener;
    zoombox.state = ZoomboxState::Created;
    zoombox.portrait = portrait;
    zoombox.status = ZoomboxStatus::NONE;
    zoombox.string_count = 0;
    zoombox.string_index = 0;
    zoombox.voice_mode = voice_mode;
    zoombox.requests = ZoomboxRequests(ZoomboxRequests::RESET);
    zoombox.speaker = None;
    zoombox.speaker_portrait = Portrait(0);
    zoombox.speaker_id = -1;
    zoombox.strings = std::array::from_fn(|_| None);
    zoombox.typed = 0;
    zoombox.string_continues = false;
    zoombox.break_index = 0;
    zoombox.flags.set(ZoomboxFlags::LARGE_FONT, false);
    zoombox.cursor = None;
    zoombox.box_alpha = 0xFF;
    zoombox.alpha = 0xFF;
    zoombox.color = Rgb8::new(0xFF, 0xFF, 0xFF);
    zoombox.flags.set(ZoomboxFlags::RIGHT_SIDE, right_side);
    zoombox.flags.set(1 << 9, false);
    zoombox.flags.set(ZoomboxFlags::VOICE_FALLOFF, true);
    zoombox.flags.set(ZoomboxFlags::BLINK_RISING, true);
    zoombox.blink = 0.0;
    if right_side {
        zoombox.rest_x = 0x104;
        zoombox.x = 0x190;
    } else {
        zoombox.rest_x = 0x2C;
        zoombox.x = -0x60;
    }
    zoombox.y = y as i16;
    zoombox.line_tops = [0.0, 0.0];
    zoombox.wait = 0.0;
    zoombox.mouth_frame = 0;
    zoombox.mouth_index = 0;
    zoombox.mouth_length = 0;
    zoombox.slide = 0.0;
    zoombox.typing_time = 0.0;
    zoombox.scale = 1.0;
    let intro_time = world.animation_mode_flag();
    zoombox.flags.set(ZoomboxFlags::INTRO_TIME, intro_time);
    zoombox.flags.0 &= !CLEARED_AT_CREATION;
    zoombox.flags.set(ZoomboxFlags::SOUNDS, true);
    zoombox.flags.set(ZoomboxFlags::LIT, true);
    load_portrait(world, &mut zoombox, portrait);
    zoombox.flags.set(ZoomboxFlags::OPENING, true);
    zoombox.open = 0.0;
    zoombox.open_extent = 1.0;
    zoombox.configure(15.0, 5, 2, 0.4, false, false);
    zoombox.portrait_offset = world.portrait_table().offset(portrait);
    zoombox.previous_portrait_offset = [0, 0];
    zoombox.crossfade = 1.0;
    zoombox.previous_portrait_asset = 0;
    make_voices(world, &mut zoombox, portrait);
    zoombox.set_sound_set(0x4650);
    clear_text(&mut zoombox.lines[0], LINE_BYTES);
    clear_text(&mut zoombox.lines[1], LINE_BYTES);
    clear_text(&mut zoombox.segment, LINE_BYTES);
    clear_text(&mut zoombox.mouth_frames, MOUTH_FRAMES);
    zoombox
}

/// What `gczoombox_entrypoint_0` does to the record before the block is freed: the line state reset, the
/// voices stopped, the portrait released (the original writes these into the block it frees; the oracle
/// compares them).
pub fn release_zoombox<W: ZoomboxWorld>(world: &mut W, zoombox: &mut Zoombox) {
    world.dialog_mut().reset_line();
    stop_voices(world, zoombox);
    release_portrait(zoombox);
}

/// `gczoombox_entrypoint_0`: [`release_zoombox`], then the block is freed; nothing for none.
#[doc(alias = "gczoombox_entrypoint_0")]
pub fn free_zoombox<W: ZoomboxWorld>(world: &mut W, zoombox: Option<Box<Zoombox>>) {
    if let Some(mut zoombox) = zoombox {
        release_zoombox(world, &mut zoombox);
    }
}

/// `func_80801BD0_gczoombox` (F27): stores the status; `true` when it changed.
#[doc(alias = "func_80801BD0_gczoombox")]
fn set_status(zoombox: &mut Zoombox, status: ZoomboxStatus) -> bool {
    if status == zoombox.status {
        return false;
    }
    zoombox.status = status;
    true
}

/// `func_80800364_gczoombox`: one step of the open animation (backwards when closing) by the frame's time over
/// the duration; the progress before the step.
#[doc(alias = "func_80800364_gczoombox")]
fn open_step<W: ZoomboxWorld>(world: &mut W, zoombox: &mut Zoombox) -> f32 {
    let before = zoombox.open;
    let mut delta = if zoombox.flags.contains(ZoomboxFlags::INTRO_TIME) {
        world.intro_frame_delta()
    } else {
        world.frame_delta()
    };
    delta /= zoombox.open_duration;
    if !zoombox.flags.contains(ZoomboxFlags::OPENING) {
        delta = -delta;
    }
    zoombox.open += delta;
    before
}

/// `func_80800964_gczoombox`: the reset after sliding out: the line state, the voices and the portrait are
/// let go, the strings forgotten and the box idle.
#[doc(alias = "func_80800964_gczoombox")]
fn reset_zoombox<W: ZoomboxWorld>(world: &mut W, zoombox: &mut Zoombox) {
    world.dialog_mut().reset_line();
    stop_voices(world, zoombox);
    release_portrait(zoombox);
    zoombox.strings = std::array::from_fn(|_| None);
    zoombox.state = ZoomboxState::Idle;
    zoombox.flags.set(ZoomboxFlags::STRINGS_ON_RESET, false);
    zoombox.string_count = u8::from(zoombox.flags.contains(ZoomboxFlags::STRINGS_ON_RESET));
}

/// `func_808004D0_gczoombox`: the close: the text and the lines' flags cleared, the voices stopped, the
/// status none and the close request withdrawn.
#[doc(alias = "func_808004D0_gczoombox")]
fn begin_closing<W: ZoomboxWorld>(world: &mut W, zoombox: &mut Zoombox) {
    zoombox.state = ZoomboxState::Closing;
    zoombox.flags.set(ZoomboxFlags::OPENING, false);
    zoombox.flags.set(ZoomboxFlags::ANIMATING, true);
    zoombox.flags.set(ZoomboxFlags::TALKING, false);
    clear_text(&mut zoombox.lines[0], LINE_BYTES);
    clear_text(&mut zoombox.lines[1], LINE_BYTES);
    for bit in [
        ZoomboxFlags::FIRST_LINE_SHOWN,
        ZoomboxFlags::SECOND_LINE_SHOWN,
        ZoomboxFlags::FIRST_LINE_FULL,
        ZoomboxFlags::TYPING_SECOND_LINE,
        ZoomboxFlags::AT_END,
    ] {
        zoombox.flags.set(bit, false);
    }
    if zoombox.voices[0].pitch == -1.0 {
        let track = i32::from(zoombox.voices[0].source.0);
        if world.is_track_playing(track) {
            world.stop_track(track);
        }
    } else if zoombox.voice_count != 0 {
        for slot in 0..usize::from(zoombox.voice_count) {
            let source = zoombox.voices[slot].source;
            if world.is_source_playing(source) {
                world.stop_source(source);
            }
        }
    }
    zoombox.status = ZoomboxStatus::NONE;
    zoombox.withdraw_close();
}

/// `gczoombox_entrypoint_33`: closes the box; `false` when it is idle, resetting, sliding out or closed
/// already.
#[doc(alias = "gczoombox_entrypoint_33")]
pub fn close_zoombox<W: ZoomboxWorld>(world: &mut W, zoombox: &mut Zoombox) -> bool {
    let state = zoombox.state;
    if matches!(
        state,
        ZoomboxState::Idle | ZoomboxState::Resetting | ZoomboxState::SlidingOut
    ) {
        return false;
    }
    if state == ZoomboxState::Closing && zoombox.status == ZoomboxStatus::CLOSED {
        return false;
    }
    if state == ZoomboxState::SlidingIn {
        zoombox.flags.set(ZoomboxFlags::ANIMATING, false);
        zoombox.state = ZoomboxState::Closing;
    } else if state != ZoomboxState::Closing {
        begin_closing(world, zoombox);
    }
    zoombox.clear_strings();
    zoombox.withdraw_open();
    true
}

/// `gczoombox_entrypoint_34`: slides out and resets after the close; `false` for a box that is idle,
/// resetting or sliding out.
#[doc(alias = "gczoombox_entrypoint_34")]
pub fn dismiss_zoombox<W: ZoomboxWorld>(world: &mut W, zoombox: &mut Zoombox) -> bool {
    if matches!(
        zoombox.state,
        ZoomboxState::Idle | ZoomboxState::Resetting | ZoomboxState::SlidingOut
    ) {
        return false;
    }
    zoombox.request_slide_out();
    zoombox.request_reset();
    begin_closing(world, zoombox);
    true
}

/// The segment's mouth frame `index`.
///
/// # Panics
///
/// "mouth frame beside the box's 64" for the 65th (G3).
fn set_mouth_frame(zoombox: &mut Zoombox, index: usize, frame: u8) {
    assert!(index < MOUTH_FRAMES, "mouth frame beside the box's 64");
    zoombox.mouth_frames[index] = frame;
}

/// `func_80801C0C_gczoombox`: where the text is cut to fit the box's width: at the last space before the
/// width is passed (a word that does not fit alone is cut where the width was passed); the length of the text
/// when it fits.
///
/// # Panics
///
/// "zoombox: text read beside its block" for a text without a terminator.
#[doc(alias = "func_80801C0C_gczoombox")]
pub(super) fn segment_break<W: ZoomboxWorld>(
    world: &mut W,
    zoombox: &Zoombox,
    text: &TextRef,
) -> i32 {
    let scale = zoombox.scale;
    let max_width = truncate_to_i32(scale * 216.0 - 24.0 * scale);
    let font = if zoombox.flags.contains(ZoomboxFlags::LARGE_FONT) {
        2
    } else if zoombox.flags.contains(ZoomboxFlags::MEDIUM_FONT) {
        1
    } else {
        0
    };
    let (mut cut, mut index, mut width) = (0_i32, 0_i32, 0_i32);
    while text.byte(index as usize) != 0 {
        let byte = text.byte(index as usize);
        if byte == 0xFD {
            index += 1;
        } else {
            let glyph = if is_icon_code(byte) {
                24
            } else {
                world.glyph_width(font, i32::from(byte))
            };
            width += glyph;
            if max_width < width {
                if cut == 0 {
                    cut = index;
                }
                if byte == b' ' {
                    width -= glyph;
                    break;
                }
            }
        }
        index += 1;
    }
    if cut != 0 && ((width - max_width) as f32) >= 6.0 * scale {
        index -= 1;
        while index > 0 && text.byte(index as usize) != b' ' {
            index -= 1;
        }
        if index == 0 {
            index = text.length();
        }
    }
    index
}

/// `func_808006E0_gczoombox`: the random mouth sequence of a segment of `count` characters: a scratch of up to
/// 32 open (1) and closed (0) marks, drawn at random, then the mouth frames of the sequence (a frame from the
/// portrait's frame count for each open mark, a closed frame after each mark).
///
/// # Panics
///
/// "mouth frame beside the box's 64" for the 65th frame (G3).
#[doc(alias = "func_808006E0_gczoombox")]
pub(super) fn plan_mouth<W: ZoomboxWorld>(world: &mut W, zoombox: &mut Zoombox, count: u8) {
    let mut scratch = [0_u8; 0x21];
    let mut length = 0_usize;
    let mut drawn = 0_u8;
    while drawn < count && length < 0x20 {
        if length != 0 {
            if world.random_unit() < 0.5 {
                scratch[length] = u8::from(world.random_unit() < 0.8);
                length += 1;
            }
        } else {
            scratch[length] = 1;
            length += 1;
        }
        drawn += 1;
    }
    scratch[length] = 0;
    length += 1;
    let frames = i32::from(zoombox.portrait_frames);
    let mut index = 0_usize;
    for mark in 0..length {
        if scratch[mark] == 1 {
            let frame = if scratch[mark + 1] == 1 {
                if scratch[mark + 2] == 1 {
                    if world.random_unit() < 0.3 { 1 } else { 2 }
                } else if world.random_unit() < 0.5 {
                    2
                } else {
                    ((frames - 4) / 2) as u8
                }
            } else {
                (frames - 6) as u8
            };
            set_mouth_frame(zoombox, index, frame);
            index += 1;
        }
        set_mouth_frame(zoombox, index, 0);
        index += 1;
    }
    zoombox.mouth_length = index as u8;
    zoombox.mouth_index = 0;
}

/// `func_8080156C_gczoombox`: the mouth of one frame, called by the draw (`input_enabled`: the box takes the
/// buttons now): it follows the sequence while the box talks, flaps now and then while it is quiet, and plays
/// the voice blips on the way.
#[doc(alias = "func_8080156C_gczoombox")]
pub(super) fn animate_mouth<W: ZoomboxWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
    input_enabled: bool,
) {
    let buttons = world.zoombox_buttons(zoombox.flags.contains(ZoomboxFlags::MENU_INPUT));
    if zoombox.portrait_asset == 0 {
        return;
    }
    let accepts = zoombox.flags.contains(ZoomboxFlags::ACCEPTS_INPUT);
    let jingle = zoombox.voices[0].pitch == -1.0;
    let frames = i32::from(zoombox.portrait_frames);
    if input_enabled && accepts && buttons.face[0] != 0 {
        if jingle {
            super::voice::voice_blip(world, zoombox);
        } else {
            zoombox.mouth_frame = zoombox.mouth_frame.wrapping_add(1);
            zoombox.mouth_frame %= 4;
            if zoombox.mouth_frame == 0 {
                super::voice::voice_blip(world, zoombox);
            }
        }
    } else if zoombox.flags.contains(ZoomboxFlags::MOUTH_FLAPPING) {
        if zoombox.flags.contains(ZoomboxFlags::MOUTH_BACK) {
            zoombox.mouth_frame = zoombox.mouth_frame.wrapping_sub(1);
            if i32::from(zoombox.mouth_frame) <= frames - 4 {
                zoombox.mouth_frame = 0;
                zoombox.flags.set(ZoomboxFlags::MOUTH_BACK, false);
                zoombox.flags.set(ZoomboxFlags::MOUTH_FLAPPING, false);
            }
        } else {
            zoombox.mouth_frame = zoombox.mouth_frame.wrapping_add(1);
            if i32::from(zoombox.mouth_frame) >= frames {
                zoombox.flags.set(ZoomboxFlags::MOUTH_BACK, true);
                zoombox.mouth_frame = zoombox.mouth_frame.wrapping_sub(1);
            }
        }
    } else if input_enabled {
        if !accepts || buttons.shoulder[0] == 0 || world.frame_count() & 1 == 0 {
            let target = i32::from(zoombox.mouth_frames[usize::from(zoombox.mouth_index)]);
            if jingle
                || (zoombox.voice_count != 0
                    && zoombox.mouth_frame == 0
                    && i32::from(zoombox.mouth_frame) < target)
            {
                super::voice::voice_blip(world, zoombox);
            }
            zoombox.flags.set(ZoomboxFlags::MOUTH_BACK, false);
            zoombox.flags.set(ZoomboxFlags::MOUTH_FLAPPING, false);
            if i32::from(zoombox.mouth_frame) == target {
                zoombox.mouth_index += 1;
                if zoombox.mouth_index >= zoombox.mouth_length {
                    zoombox.mouth_index = 0;
                    zoombox.flags.set(ZoomboxFlags::TALKING, false);
                    if world.random_unit() < 0.4 {
                        zoombox.flags.set(ZoomboxFlags::MOUTH_FLAPPING, true);
                        zoombox.mouth_frame = (frames - 4) as i8;
                    }
                }
            } else if i32::from(zoombox.mouth_frame) < target {
                zoombox.mouth_frame = zoombox.mouth_frame.wrapping_add(1);
            } else {
                zoombox.mouth_frame = zoombox.mouth_frame.wrapping_sub(1);
            }
        } else {
            return;
        }
    } else if !zoombox.flags.contains(ZoomboxFlags::MOUTH_FLAPPING) {
        if zoombox.mouth_frame > 0 {
            zoombox.mouth_frame = zoombox.mouth_frame.wrapping_sub(1);
        } else if world.random_unit() < 0.01 {
            zoombox.flags.set(ZoomboxFlags::MOUTH_FLAPPING, true);
            zoombox.mouth_frame = (frames - 4) as i8;
        }
    }
    if zoombox.mouth_frame < 0 {
        zoombox.mouth_frame = 0;
    } else if i32::from(zoombox.mouth_frame) >= frames {
        zoombox.mouth_frame = (frames - 1) as i8;
    }
}

/// The string `index` of the box.
///
/// # Panics
///
/// "zoombox: no string {index}" for a slot that holds none (the original reads through NULL).
fn string_at(zoombox: &Zoombox, index: u8) -> TextRef {
    zoombox
        .strings
        .get(usize::from(index))
        .and_then(Clone::clone)
        .unwrap_or_else(|| panic!("zoombox: no string {index}"))
}

/// State 1: cuts the next segment of the string (its first, or the rest of the one cut before), sets the page
/// flags, plans the mouth and starts typing.
///
/// # Panics
///
/// "zoombox: segment byte N beside the box's 48" for a segment of 48 bytes (the original writes the
/// terminator behind the segment).
fn next_segment<W: ZoomboxWorld>(world: &mut W, zoombox: &mut Zoombox) {
    if zoombox.string_continues {
        let cursor = zoombox
            .cursor
            .as_ref()
            .expect("zoombox: a string goes on without a cursor");
        zoombox.cursor = Some(cursor.advanced(usize::from(zoombox.break_index) + 1));
    } else {
        let cursor = string_at(zoombox, zoombox.string_index);
        let head: Vec<u8> = (0..2)
            .map_while(|index| cursor.block.bytes().get(cursor.offset + index).copied())
            .collect();
        zoombox.flags.set(
            ZoomboxFlags::LARGE_FONT,
            bt_assets::text::dialog::has_alternate_marker(&head),
        );
        zoombox.cursor = Some(cursor);
    }
    let cursor = zoombox
        .cursor
        .clone()
        .expect("zoombox: a segment without a cursor");
    zoombox.break_index = segment_break(world, zoombox, &cursor) as u8;
    zoombox.string_continues = cursor.byte(usize::from(zoombox.break_index)) != 0;
    let bytes = cursor.slice(0, usize::from(zoombox.break_index));
    copy_text(&bytes, &mut zoombox.segment, 0, bytes.len());
    let end = usize::from(zoombox.break_index);
    *zoombox
        .segment
        .get_mut(end)
        .unwrap_or_else(|| panic!("zoombox: segment byte {end} beside the box's 48")) = 0;
    if !zoombox.string_continues {
        zoombox.string_index += 1;
    }
    let more = zoombox.string_continues || zoombox.string_index < zoombox.string_count;
    zoombox.flags.set(ZoomboxFlags::LAST_STRING, !more);
    zoombox.flags.set(ZoomboxFlags::AT_END, !more);
    if zoombox.flags.contains(ZoomboxFlags::FIRST_LINE_FULL) {
        zoombox.flags.set(ZoomboxFlags::TYPING_SECOND_LINE, true);
        zoombox.flags.set(ZoomboxFlags::FIRST_LINE_SHOWN, true);
        zoombox.flags.set(ZoomboxFlags::SECOND_LINE_SHOWN, false);
    } else {
        zoombox.flags.set(ZoomboxFlags::TYPING_SECOND_LINE, false);
    }
    plan_mouth(world, zoombox, zoombox.break_index);
    zoombox.state = ZoomboxState::Typing;
    zoombox.typed = 0;
    zoombox.typing_time = 0.0;
    if zoombox.flags.contains(ZoomboxFlags::LARGE_FONT) {
        zoombox.typed += 2;
    }
    zoombox.flags.set(ZoomboxFlags::TALKING, true);
    zoombox.place_lines();
}

/// State 2: types the characters the frame's time allows, into the line being typed.
pub(super) fn type_characters(zoombox: &mut Zoombox, buttons: &ZoomboxButtons, delta: f32) {
    let accepts = zoombox.flags.contains(ZoomboxFlags::ACCEPTS_INPUT);
    let large = zoombox.flags.contains(ZoomboxFlags::LARGE_FONT);
    let mut char_time = zoombox.seconds_per_char;
    if large {
        char_time *= 1.5;
    }
    if zoombox.flags.contains(ZoomboxFlags::QUICK) {
        char_time *= 0.019_989_014;
        zoombox.flags.set(ZoomboxFlags::QUICK, false);
    } else if buttons.face[0] != 0 && accepts {
        char_time *= 0.449_996_95;
    } else if buttons.shoulder[0] != 0 && accepts {
        char_time *= 2.0;
    }
    zoombox.typing_time += delta;
    while char_time < zoombox.typing_time && zoombox.break_index >= zoombox.typed {
        zoombox.typed = zoombox.typed.wrapping_add(1);
        if pauses_after(zoombox.segment_byte(usize::from(zoombox.typed)), large) {
            zoombox.typing_time -= if buttons.face[0] != 0 && accepts {
                0.049_995_422
            } else {
                0.099_990_845
            };
        }
        zoombox.typing_time -= char_time;
    }
    let typed = usize::from(zoombox.typed);
    let line = usize::from(zoombox.flags.contains(ZoomboxFlags::TYPING_SECOND_LINE));
    let segment = zoombox.segment;
    let reach = typed
        + if zoombox.flags.contains(ZoomboxFlags::HIGHLIGHTED) {
            3
        } else {
            0
        };
    assert!(reach <= LINE_BYTES, "{TYPED_OVERFLOW}");
    if zoombox.flags.contains(ZoomboxFlags::HIGHLIGHTED) {
        zoombox.lines[line][0] = 0xFD;
        zoombox.lines[line][1] = 0x68;
        copy_text(&segment, &mut zoombox.lines[line][2..], 0, typed);
        zoombox.lines[line][typed + 2] = 0;
    } else {
        copy_text(&segment, &mut zoombox.lines[line], 0, typed);
    }
    if line == 1 {
        zoombox.flags.set(ZoomboxFlags::SECOND_LINE_SHOWN, true);
    } else {
        zoombox.flags.set(ZoomboxFlags::FIRST_LINE_FULL, true);
        zoombox.flags.set(ZoomboxFlags::FIRST_LINE_SHOWN, true);
    }
    if zoombox.break_index < zoombox.typed {
        zoombox.finish_line();
    }
}

/// State 3: waits at a full page until the confirm button or the wait is over, then scrolls.
fn wait_at_page(zoombox: &mut Zoombox, buttons: &ZoomboxButtons, delta: f32) {
    if (buttons.face[0] != 0 && zoombox.flags.contains(ZoomboxFlags::ACCEPTS_INPUT))
        || zoombox.wait < 0.0
    {
        zoombox.state = ZoomboxState::Scrolling;
        zoombox.scroll_step = 60.0 * delta * f32::from(zoombox.scroll_speed);
    } else {
        zoombox.wait -= delta;
    }
}

/// State 4: scrolls the page (faster with the buttons) until the first line is gone, then cuts the next
/// segment; at the end of the last string the page is done.
fn scroll<W: ZoomboxWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
    buttons: &ZoomboxButtons,
    delta: f32,
) {
    let accepts = zoombox.flags.contains(ZoomboxFlags::ACCEPTS_INPUT);
    if buttons.face[0] != 0 && accepts {
        zoombox.scroll_step = 60.0 * delta * (i32::from(zoombox.scroll_speed) + 2) as f32;
        zoombox.flags.set(ZoomboxFlags::TALKING, false);
    } else if accepts && buttons.shoulder[0] != 0 {
        zoombox.scroll_step = 60.0 * delta * (i32::from(zoombox.scroll_speed) - 1) as f32;
    }
    zoombox.flags.set(ZoomboxFlags::SCROLLING, false);
    if zoombox.flags.contains(ZoomboxFlags::TYPING_SECOND_LINE)
        || zoombox.flags.contains(ZoomboxFlags::AT_END)
    {
        if zoombox.flags.contains(ZoomboxFlags::LAST_STRING) {
            if zoombox.flags.contains(ZoomboxFlags::BRIGHT_DIM)
                && zoombox.state != ZoomboxState::PageDone
                && zoombox.flags.contains(ZoomboxFlags::TYPING_SECOND_LINE)
            {
                world.broadcast_message(0x6D, 0);
            }
            zoombox.clear_strings();
            zoombox.state = ZoomboxState::PageDone;
        }
        if !zoombox.flags.contains(ZoomboxFlags::TALKING)
            && !zoombox.flags.contains(ZoomboxFlags::LAST_STRING)
        {
            zoombox.flags.set(ZoomboxFlags::SCROLLING, true);
            zoombox.line_tops[0] -= zoombox.scroll_step;
            zoombox.line_tops[1] -= zoombox.scroll_step;
        }
        if !zoombox.flags.contains(ZoomboxFlags::LAST_STRING) {
            let height = if zoombox.flags.contains(ZoomboxFlags::LARGE_FONT) {
                15
            } else {
                12
            };
            if (i32::from(zoombox.y) - height * 3 / 2) as f32 >= zoombox.line_tops[0] {
                let second = zoombox.lines[1];
                copy_text(&second, &mut zoombox.lines[0], 0, LINE_BYTES);
                clear_text(&mut zoombox.lines[1], LINE_BYTES);
                zoombox.line_bounds();
                zoombox.flags.set(ZoomboxFlags::FIRST_LINE_SHOWN, true);
                zoombox.flags.set(ZoomboxFlags::SECOND_LINE_SHOWN, false);
                zoombox.state = ZoomboxState::NextSegment;
            }
        }
    } else if !zoombox.flags.contains(ZoomboxFlags::TALKING) {
        zoombox.state = ZoomboxState::NextSegment;
    }
}

/// State 5: the box opens; the report is made when the animation is over.
fn animate_open<W: ZoomboxWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
) -> Option<ZoomboxStatusReport> {
    let mut progress = -1.0;
    if zoombox.flags.contains(ZoomboxFlags::ANIMATING) {
        progress = open_step(world, zoombox);
        if zoombox.flags.contains(ZoomboxFlags::CROSSFADE) {
            zoombox.crossfade = 1.0 - zoombox.open / zoombox.open_extent;
        }
    }
    if zoombox.flags.contains(ZoomboxFlags::SOUNDS)
        && zoombox.flags.contains(ZoomboxFlags::ANIMATING)
        && zoombox.crossed(progress, zoombox.open_extent * 0.1)
        && world.sound_channel_ready(0)
    {
        world.play_box_sound(2, zoombox.sound_set);
    }
    if zoombox.flags.contains(ZoomboxFlags::ANIMATING)
        && zoombox.crossed(progress, zoombox.open_extent)
    {
        zoombox.open = zoombox.open_extent;
        end_animation(zoombox);
    }
    if !zoombox.flags.contains(ZoomboxFlags::ANIMATING) {
        let changed = set_status(zoombox, ZoomboxStatus::OPENED);
        return Some(ZoomboxStatusReport {
            status: ZoomboxStatus::OPENED,
            changed,
        });
    }
    None
}

/// What ends an open or close animation: the previous portrait is let go when it crossfaded, the crossfade
/// and the animation flags are off.
fn end_animation(zoombox: &mut Zoombox) {
    if zoombox.flags.contains(ZoomboxFlags::CROSSFADE) {
        release_previous_portrait(zoombox);
    }
    zoombox.flags.set(ZoomboxFlags::CROSSFADE, false);
    zoombox.flags.set(ZoomboxFlags::TWO_PORTRAITS, false);
    zoombox.flags.set(ZoomboxFlags::ANIMATING, false);
}

/// State 6: the box closes; the report is made when the animation is over.
fn animate_close<W: ZoomboxWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
) -> Option<ZoomboxStatusReport> {
    let mut progress = -1.0;
    if zoombox.flags.contains(ZoomboxFlags::ANIMATING) {
        progress = open_step(world, zoombox);
        if zoombox.flags.contains(ZoomboxFlags::CROSSFADE) {
            zoombox.crossfade = zoombox.open / zoombox.open_extent;
        }
    }
    if zoombox.flags.contains(ZoomboxFlags::SOUNDS)
        && zoombox.flags.contains(ZoomboxFlags::ANIMATING)
        && zoombox.crossed(progress, zoombox.open_extent * 0.9)
        && world.sound_channel_ready(1)
    {
        world.play_box_sound(3, zoombox.sound_set);
    }
    if zoombox.flags.contains(ZoomboxFlags::ANIMATING) && zoombox.open <= 0.0 {
        zoombox.open = 0.0;
        end_animation(zoombox);
    }
    if !zoombox.flags.contains(ZoomboxFlags::ANIMATING) {
        let changed = set_status(zoombox, ZoomboxStatus::CLOSED);
        return Some(ZoomboxStatusReport {
            status: ZoomboxStatus::CLOSED,
            changed,
        });
    }
    None
}

/// The box's position on the slide's curve, in or out.
fn slide_position<W: ZoomboxWorld>(world: &mut W, zoombox: &mut Zoombox, progress: f32) {
    let curve = curve_lookup::evaluate(&world.zoombox_tables().slide_curve, progress);
    let rest = f32::from(zoombox.rest_x);
    let x = if zoombox.flags.contains(ZoomboxFlags::RIGHT_SIDE) {
        curve + rest
    } else {
        rest - curve
    };
    zoombox.x = truncate_to_i32(x) as i16;
}

/// States 8 and 9: the box slides in or out; the report is made at the end of the slide.
fn animate_slide<W: ZoomboxWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
    inward: bool,
    delta: f32,
) -> Option<ZoomboxStatusReport> {
    if inward {
        if zoombox.slide == 0.0 {
            zoombox.flags.set(ZoomboxFlags::VISIBLE, true);
        }
        if zoombox.flags.contains(ZoomboxFlags::SOUNDS)
            && zoombox.slide == 0.0
            && world.sound_channel_ready(2)
        {
            world.play_box_sound(4, zoombox.sound_set);
        }
        slide_position(world, zoombox, zoombox.slide);
    } else {
        if zoombox.flags.contains(ZoomboxFlags::SOUNDS)
            && zoombox.slide == 0.0
            && world.sound_channel_ready(3)
        {
            world.play_box_sound(5, zoombox.sound_set);
        }
        slide_position(world, zoombox, 1.0 - zoombox.slide);
    }
    if zoombox.slide >= 1.0 {
        let status = if inward {
            zoombox.x = zoombox.rest_x;
            ZoomboxStatus::SLID_IN
        } else {
            zoombox.flags.set(ZoomboxFlags::VISIBLE, false);
            ZoomboxStatus::SLID_OUT
        };
        let changed = set_status(zoombox, status);
        return Some(ZoomboxStatusReport { status, changed });
    }
    zoombox.slide += 5.0 * delta;
    None
}

/// The frame up to the status change (F25a): the buttons and the time, then the state's step. `Some` for a
/// state that reported a status this frame (then [`follow_requests`] runs the rest of that state).
#[doc(alias = "gczoombox_entrypoint_4")]
pub fn advance_zoombox<W: ZoomboxWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
) -> Option<ZoomboxStatusReport> {
    let menu_input = zoombox.flags.contains(ZoomboxFlags::MENU_INPUT);
    let buttons = world.zoombox_buttons(menu_input);
    let delta = if menu_input {
        world.unclamped_frame_delta()
    } else if zoombox.flags.contains(ZoomboxFlags::INTRO_TIME) {
        world.intro_frame_delta()
    } else {
        world.frame_delta()
    };
    match zoombox.state {
        ZoomboxState::NextSegment => next_segment(world, zoombox),
        ZoomboxState::Typing => type_characters(zoombox, &buttons, delta),
        ZoomboxState::Waiting => wait_at_page(zoombox, &buttons, delta),
        ZoomboxState::Scrolling => scroll(world, zoombox, &buttons, delta),
        ZoomboxState::PageDone => {
            let changed = set_status(zoombox, ZoomboxStatus::PAGE_DONE);
            return Some(ZoomboxStatusReport {
                status: ZoomboxStatus::PAGE_DONE,
                changed,
            });
        }
        ZoomboxState::Opening => return animate_open(world, zoombox),
        ZoomboxState::Closing => return animate_close(world, zoombox),
        ZoomboxState::Resetting => {
            reset_zoombox(world, zoombox);
            let changed = set_status(zoombox, ZoomboxStatus::RESET);
            return Some(ZoomboxStatusReport {
                status: ZoomboxStatus::RESET,
                changed,
            });
        }
        ZoomboxState::SlidingIn => return animate_slide(world, zoombox, true, delta),
        ZoomboxState::SlidingOut => return animate_slide(world, zoombox, false, delta),
        ZoomboxState::Created => {
            if zoombox.requests.contains(ZoomboxRequests::SLIDE_IN) {
                zoombox.start_slide_in();
            }
        }
        ZoomboxState::Idle => {}
    }
    None
}

/// The rest of the frame (F25b): what the state that reported `status` does with the holder's requests,
/// after the listener heard of the change (the listener may have set the requests).
pub fn follow_requests<W: ZoomboxWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
    status: ZoomboxStatus,
) {
    let requests = zoombox.requests;
    let has = |bit: u8| requests.contains(bit);
    match status {
        ZoomboxStatus::PAGE_DONE => {
            if has(ZoomboxRequests::CLOSE) {
                zoombox.flags.set(ZoomboxFlags::FIRST_LINE_FULL, false);
                begin_closing(world, zoombox);
            } else if has(ZoomboxRequests::STRINGS_SET) {
                zoombox.status = ZoomboxStatus::NONE;
                zoombox.flags.set(ZoomboxFlags::LAST_STRING, false);
                zoombox.state = ZoomboxState::Scrolling;
            }
        }
        ZoomboxStatus::OPENED => {
            if has(ZoomboxRequests::STRINGS_SET) {
                zoombox.state = ZoomboxState::NextSegment;
            } else if has(ZoomboxRequests::CLOSE) {
                begin_closing(world, zoombox);
            }
        }
        ZoomboxStatus::CLOSED => {
            if has(ZoomboxRequests::SLIDE_OUT) {
                zoombox.start_slide_out();
            } else if has(ZoomboxRequests::OPEN) {
                zoombox.start_opening();
            }
        }
        ZoomboxStatus::SLID_IN => {
            if has(ZoomboxRequests::OPEN) {
                zoombox.start_opening();
            } else if has(ZoomboxRequests::SLIDE_OUT) {
                zoombox.start_slide_out();
            }
        }
        ZoomboxStatus::SLID_OUT => {
            if has(ZoomboxRequests::RESET) {
                zoombox.state = ZoomboxState::Resetting;
            } else if has(ZoomboxRequests::SLIDE_IN) {
                zoombox.start_slide_in();
            }
        }
        _ => {}
    }
}

/// What the box's listener needs of the world: the conversation's two status calls (a narrow trait, so
/// the oracle's adapter need not implement all of [`DialogWorld`]; every `DialogWorld` has it).
pub trait ZoomboxListenerWorld {
    /// `func_800C01D8`: a side box changed its status.
    fn conversation_box_status(&mut self, portrait: Portrait, status: ZoomboxStatus);
    /// `func_800C0890`: the extra box changed its status.
    fn extra_box_status(&mut self, portrait: Portrait, status: ZoomboxStatus);
}

impl<W: DialogWorld> ZoomboxListenerWorld for W {
    fn conversation_box_status(&mut self, portrait: Portrait, status: ZoomboxStatus) {
        DialogWorld::conversation_box_status(self, portrait, status);
    }
    fn extra_box_status(&mut self, portrait: Portrait, status: ZoomboxStatus) {
        DialogWorld::extra_box_status(self, portrait, status);
    }
}

/// What the listener of `listener` is told: the box's portrait and, in the second register, the status.
fn call_listener<W: ZoomboxListenerWorld>(
    world: &mut W,
    listener: ZoomboxListener,
    portrait: Portrait,
    status: ZoomboxStatus,
) {
    match listener {
        ZoomboxListener::ConversationSide => world.conversation_box_status(portrait, status),
        ZoomboxListener::ConversationExtra => world.extra_box_status(portrait, status),
    }
}

/// `gczoombox_entrypoint_4`: one frame of a box whose listener does not touch it (every holder but the
/// conversation): [`advance_zoombox`], the listener, [`follow_requests`].
#[doc(alias = "gczoombox_entrypoint_4")]
pub fn update_zoombox<W: ZoomboxWorld + ZoomboxListenerWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
) {
    if let Some(report) = advance_zoombox(world, zoombox) {
        if let Some(listener) = zoombox.listener.filter(|_| report.changed) {
            call_listener(world, listener, zoombox.portrait, report.status);
        }
        follow_requests(world, zoombox, report.status);
    }
}

/// The place of one of the conversation's boxes.
fn conversation_slot<W: ZoomboxWorld>(
    world: &mut W,
    which: ConversationBox,
) -> &mut Option<Box<Zoombox>> {
    let conversation = &mut world.dialog_mut().conversation;
    match which {
        ConversationBox::Side(side) => &mut conversation.zoomboxes[side],
        ConversationBox::Extra => &mut conversation.extra_zoombox,
    }
}

/// The conversation's form of `gczoombox_entrypoint_4` (O8): the box is put back into its place before the
/// listener runs (the listener writes requests into it and may free it) and taken again after; a box that
/// is gone is not stepped any more.
#[doc(alias = "gczoombox_entrypoint_4")]
pub fn update_conversation_zoombox<W: ZoomboxWorld + ZoomboxListenerWorld>(
    world: &mut W,
    which: ConversationBox,
) {
    let Some(mut zoombox) = conversation_slot(world, which).take() else {
        return;
    };
    if let Some(report) = advance_zoombox(world, &mut zoombox) {
        let listener = zoombox.listener.filter(|_| report.changed);
        if let Some(listener) = listener {
            let portrait = zoombox.portrait;
            *conversation_slot(world, which) = Some(zoombox);
            call_listener(world, listener, portrait, report.status);
            match conversation_slot(world, which).take() {
                Some(back) => zoombox = back,
                None => return,
            }
        }
        follow_requests(world, &mut zoombox, report.status);
    }
    *conversation_slot(world, which) = Some(zoombox);
}
