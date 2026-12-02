//! `subsystems::dialog::zoombox::record`: the zoombox's record (T1 to T9) and what touches only the
//! record (`overlays/gc/zoombox.c`, wave 4d unit `l3/zoombox`, plan `plans/4d/l3/zoombox.md` §4, §5).
//!
//! The original's heap block of 0x1F8 bytes becomes [`Zoombox`], held as `Option<Box<Zoombox>>` by its
//! holders (D-20). What the original reads through a `char *` is a [`TextRef`] (the block and the offset), read
//! live. Every original global of the TU is a field of the record or of the world (`frame`), none is state
//! of this module.
//!
//! \[A\] The original leaves the bytes of its heap block that the constructor does not write (the scroll step,
//! the portrait's frame count, the last voice); the port starts them at zero. The oracle writes no such byte
//! into its blocks, so it cannot see a difference.
//!
//! # Panics (glitch candidates)
//!
//! G1 more than eight strings (the original writes beside the array of its pointers): "zoombox: {n} strings,
//! a box holds 8"; G2 a text read beside its block: "zoombox: text read beside its block"; G3 a mouth frame
//! beyond the box's 64 (see `frame`).

use bt_assets::cache::AssetData;
use bt_audio::sfx::SourceId;
use bt_core::math::color::Rgb8;
use bt_core::math::vec3::ShortVec3;

use super::{VoiceMode, ZoomboxListener};
use crate::actors::framework::markers::MarkerId;
use crate::subsystems::dialog::{Portrait, ZoomboxStatus};

/// The bytes of one text line of the box (+0x000, +0x030, +0x060, +0x090, +0x0C0: `[u8; 0x30]` each).
pub const LINE_BYTES: usize = 0x30;
/// One text line: the bytes as the original keeps them (zero-terminated).
pub type TextLine = [u8; LINE_BYTES];
/// The strings a box can be given at once (`gczoombox_entrypoint_7`).
pub const MAX_STRINGS: usize = 8;
/// The voice slots of a portrait (+0x144, +0x14C, +0x160).
pub const VOICE_SLOTS: usize = 5;
/// The mouth frames of a segment (+0x0F0).
pub const MOUTH_FRAMES: usize = 0x40;

/// T7. A text as a zoombox takes it: the block it lies in and the offset of its first byte (the original's
/// `char *` into a loaded text asset or into a holder's text buffer) \[O14\]. Reads are live: the zoombox
/// reads the block each frame, as the original reads the memory.
#[derive(Clone, Debug)]
pub struct TextRef {
    /// The text asset (the same block is the same asset, [`AssetData::ptr_eq`]).
    pub block: AssetData,
    /// The offset of the first byte in the block.
    pub offset: usize,
}

impl PartialEq for TextRef {
    /// The same block at the same offset: the original's pointer comparison.
    fn eq(&self, other: &Self) -> bool {
        self.block.ptr_eq(&other.block) && self.offset == other.offset
    }
}

impl TextRef {
    /// The byte `index` bytes into the text.
    ///
    /// # Panics
    ///
    /// "zoombox: text read beside its block" when the byte is not inside the block (G2).
    pub fn byte(&self, index: usize) -> u8 {
        self.block
            .bytes()
            .get(self.offset + index)
            .copied()
            .unwrap_or_else(|| panic!("zoombox: text read beside its block"))
    }

    /// `gczoombox_entrypoint_1`: the length of the text up to its terminating zero (`func_800E7188`,
    /// replaced by the standard library). The original declares no argument and no `return`: a K&R
    /// pass-through, the value is the callee's.
    ///
    /// # Panics
    ///
    /// "zoombox: text read beside its block" for a text without a terminator.
    #[must_use]
    #[doc(alias = "gczoombox_entrypoint_1")]
    pub fn length(&self) -> i32 {
        let mut length = 0;
        while self.byte(length as usize) != 0 {
            length += 1;
        }
        length
    }

    /// The text `count` bytes further on (the original's pointer addition).
    #[must_use]
    pub fn advanced(&self, count: usize) -> TextRef {
        TextRef {
            block: self.block.clone(),
            offset: self.offset + count,
        }
    }

    /// The bytes from `start` up to `end` (exclusive), as `func_8080014C_gczoombox` reads them.
    pub fn slice(&self, start: usize, end: usize) -> Vec<u8> {
        (start..end).map(|index| self.byte(index)).collect()
    }
}

/// T2 \[fixed, O2: the TU's writers store only these\]. +0x171: what the box does this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ZoomboxState {
    /// 0: nothing; the box is not shown.
    #[default]
    Idle = 0,
    /// 1: the next segment of the current string is cut.
    NextSegment = 1,
    /// 2: characters are typed.
    Typing = 2,
    /// 3: the page is full and the box waits.
    Waiting = 3,
    /// 4: the page is full and scrolls.
    Scrolling = 4,
    /// 5: the box opens.
    Opening = 5,
    /// 6: the box is closed (opened and closed again, or just closed).
    Closing = 6,
    /// 7: the box resets after sliding out.
    Resetting = 7,
    /// 8: the box slides in.
    SlidingIn = 8,
    /// 9: the box slides out.
    SlidingOut = 9,
    /// 10: the page is done (all strings typed).
    PageDone = 10,
    /// 11: the box was created and has not been shown.
    Created = 11,
}

impl ZoomboxStatus {
    /// 0: nothing to report.
    pub const NONE: ZoomboxStatus = ZoomboxStatus(0);
    /// 1: the box has slid in.
    pub const SLID_IN: ZoomboxStatus = ZoomboxStatus(1);
    /// 2: the box has opened.
    pub const OPENED: ZoomboxStatus = ZoomboxStatus(2);
    /// 3: the page is done.
    pub const PAGE_DONE: ZoomboxStatus = ZoomboxStatus(3);
    /// 4: the box has closed.
    pub const CLOSED: ZoomboxStatus = ZoomboxStatus(4);
    /// 5: the box has slid out.
    pub const SLID_OUT: ZoomboxStatus = ZoomboxStatus(5);
    /// 6: the box has reset.
    pub const RESET: ZoomboxStatus = ZoomboxStatus(6);
}

/// T4 \[fixed; R-bit\]. +0x177: the holder's requests, which the box carries out when its state allows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ZoomboxRequests(pub u8);

impl ZoomboxRequests {
    /// Slide in.
    pub const SLIDE_IN: u8 = 0x01;
    /// Open.
    pub const OPEN: u8 = 0x02;
    /// Strings are set (`gczoombox_entrypoint_7` refuses new ones).
    pub const STRINGS_SET: u8 = 0x04;
    /// Close.
    pub const CLOSE: u8 = 0x08;
    /// Slide out.
    pub const SLIDE_OUT: u8 = 0x10;
    /// Reset after sliding out (set by the constructor).
    pub const RESET: u8 = 0x20;

    /// Whether any of `bits` is set.
    #[must_use]
    pub fn contains(self, bits: u8) -> bool {
        self.0 & bits != 0
    }
}

/// T5 \[fixed; R-bit; O3: one word, named bits\]. +0x1E4, big-endian: bit 31 is the top bit of the byte
/// +0x1E4. Bit 9 has no reader and no name (bits 21 and 22, which the plan calls unread, are the mouth's flap:
/// `func_8080156C` reads and writes them); the constructor's stores keep it as the original writes it (O10).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ZoomboxFlags(pub u32);

impl ZoomboxFlags {
    /// The last string's last segment is on the page.
    pub const AT_END: u32 = 1 << 31;
    /// The first line holds text.
    pub const FIRST_LINE_SHOWN: u32 = 1 << 30;
    /// The second line holds text.
    pub const SECOND_LINE_SHOWN: u32 = 1 << 29;
    /// The box is shown.
    pub const VISIBLE: u32 = 1 << 28;
    /// The first line is full.
    pub const FIRST_LINE_FULL: u32 = 1 << 27;
    /// The second line is being typed.
    pub const TYPING_SECOND_LINE: u32 = 1 << 26;
    /// The segment is the last one of the last string.
    pub const LAST_STRING: u32 = 1 << 25;
    /// The box sits on the right side of the screen.
    pub const RIGHT_SIDE: u32 = 1 << 24;
    /// The mouth moves.
    pub const TALKING: u32 = 1 << 23;
    /// The mouth flaps by itself (a quiet portrait now and then).
    pub const MOUTH_FLAPPING: u32 = 1 << 22;
    /// The flap goes back.
    pub const MOUTH_BACK: u32 = 1 << 21;
    /// The strings are cleared on reset.
    pub const STRINGS_ON_RESET: u32 = 1 << 20;
    /// The segment is typed in the large font.
    pub const LARGE_FONT: u32 = 1 << 19;
    /// The box is lit.
    pub const LIT: u32 = 1 << 18;
    /// The page scrolls.
    pub const SCROLLING: u32 = 1 << 17;
    /// The box animates (opens or closes).
    pub const ANIMATING: u32 = 1 << 16;
    /// The box uses the medium font.
    pub const MEDIUM_FONT: u32 = 1 << 15;
    /// The portraits crossfade.
    pub const CROSSFADE: u32 = 1 << 14;
    /// Two portraits are drawn.
    pub const TWO_PORTRAITS: u32 = 1 << 13;
    /// The box takes the buttons.
    pub const ACCEPTS_INPUT: u32 = 1 << 12;
    /// The box makes its sounds.
    pub const SOUNDS: u32 = 1 << 11;
    /// The box reads the menu's buttons.
    pub const MENU_INPUT: u32 = 1 << 10;
    /// The voices fall off with the distance.
    pub const VOICE_FALLOFF: u32 = 1 << 8;
    /// The arrow's blink phase rises (else falls).
    pub const BLINK_RISING: u32 = 1 << 7;
    /// The box is dim and bright.
    pub const BRIGHT_DIM: u32 = 1 << 6;
    /// The box is translucent.
    pub const TRANSLUCENT: u32 = 1 << 5;
    /// The next characters are typed at once.
    pub const QUICK: u32 = 1 << 4;
    /// The lines carry the highlight code.
    pub const HIGHLIGHTED: u32 = 1 << 3;
    /// The box opens (else closes).
    pub const OPENING: u32 = 1 << 2;
    /// The box runs on the intro's clock.
    pub const INTRO_TIME: u32 = 1 << 1;
    /// The voices have a reverb.
    pub const VOICE_REVERB: u32 = 1 << 0;

    /// Whether any of `bits` is set.
    #[must_use]
    pub fn contains(self, bits: u32) -> bool {
        self.0 & bits != 0
    }

    /// Sets or clears `bits`.
    pub fn set(&mut self, bits: u32, on: bool) {
        if on {
            self.0 |= bits;
        } else {
            self.0 &= !bits;
        }
    }
}

/// T8 \[fixed\]. One voice slot of the portrait (+0x144 + i, +0x14C + 4i, +0x160 + 2i): one struct per
/// element of three arrays of the record.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VoiceSlot {
    /// The sound source of the slot (with `pitch` of slot 0 at -1.0 the byte of slot 0 is the jingle's
    /// music track: [`Zoombox::jingle_track`]).
    pub source: SourceId,
    /// The slot's pitch.
    pub pitch: f32,
    /// The slot's volume.
    pub volume: i16,
}

/// T1 \[fixed 4d T17\]. A dialog box with a portrait (0x1F8 bytes of `gczoombox_entrypoint_5`). +0x179 and
/// +0x1CE are written and never read: no field (O10, the adapter writes 0).
#[derive(Clone, Debug, PartialEq)]
pub struct Zoombox {
    /// +0x000, +0x030: the two lines as shown.
    pub lines: [TextLine; 2],
    /// +0x060, +0x090: the two lines with their icons expanded, as drawn (O6 exception D7: passed to the
    /// printer by reference).
    pub draw_lines: [TextLine; 2],
    /// +0x0C0: the segment of the current string being typed.
    pub segment: TextLine,
    /// +0x0F0: the mouth frame of each typed character.
    pub mouth_frames: [u8; MOUTH_FRAMES],
    /// +0x130 \[O4: one test\]: the marker of the speaker.
    pub speaker: Option<MarkerId>,
    /// +0x134: the speaker's position when it was set.
    pub speaker_position: ShortVec3,
    /// +0x13A: the speaker's portrait.
    pub speaker_portrait: Portrait,
    /// +0x13C: the speaker marker's id when it was set, -1 for none (compared as it is,
    /// `func_808006B4`).
    pub speaker_id: i32,
    /// +0x140: the portrait's asset (0: none).
    pub portrait_asset: u16,
    /// +0x142: the previous portrait's asset (0: none).
    pub previous_portrait_asset: u16,
    /// +0x144, +0x14C, +0x160.
    pub voices: [VoiceSlot; VOICE_SLOTS],
    /// +0x16A: the sound set of the open, close and slide sounds (`gczoombox_entrypoint_30`).
    pub sound_set: i16,
    /// +0x16C \[R-4.3\].
    pub listener: Option<ZoomboxListener>,
    /// +0x170.
    pub status: ZoomboxStatus,
    /// +0x171.
    pub state: ZoomboxState,
    /// +0x172.
    pub portrait: Portrait,
    /// +0x174: strings given.
    pub string_count: u8,
    /// +0x175: the string shown.
    pub string_index: u8,
    /// +0x176 (the constructor's third argument; 2: no voice).
    pub voice_mode: VoiceMode,
    /// +0x177.
    pub requests: ZoomboxRequests,
    /// +0x178: voice sources made.
    pub voice_count: u8,
    /// +0x17C \[O4 per slot\].
    pub strings: [Option<TextRef>; MAX_STRINGS],
    /// +0x19C: where the segment ends in its string.
    pub break_index: u8,
    /// +0x19D \[O1: 0/1, tested\]: the string goes on after the segment.
    pub string_continues: bool,
    /// +0x19E: the characters typed of the segment.
    pub typed: u8,
    /// +0x1A0 \[O4\]: where the next segment starts.
    pub cursor: Option<TextRef>,
    /// +0x1A4, +0x1A8: the two lines' heights on screen.
    pub line_tops: [f32; 2],
    /// +0x1AC: the box's own alpha (dim and bright).
    pub box_alpha: i16,
    /// +0x1AE: the position.
    pub x: i16,
    /// +0x1B0: the vertical centre.
    pub y: i16,
    /// +0x1B2: the resting x.
    pub rest_x: i16,
    /// +0x1B4: the text colour (`gczoombox_entrypoint_27` stores the low bytes).
    pub color: Rgb8,
    /// +0x1B7, +0x1B8: the portrait's offsets.
    pub portrait_offset: [i8; 2],
    /// +0x1B9, +0x1BA: the previous portrait's offsets.
    pub previous_portrait_offset: [i8; 2],
    /// +0x1BC: the holder's alpha.
    pub alpha: i16,
    /// +0x1C0: the crossfade between two portraits.
    pub crossfade: f32,
    /// +0x1C4: the wait at a full page.
    pub wait: f32,
    /// +0x1C8: the scroll step.
    pub scroll_step: f32,
    /// +0x1CC (`configure`).
    pub wait_frames: u8,
    /// +0x1CD (`configure`).
    pub scroll_speed: u8,
    /// +0x1CF.
    pub mouth_frame: i8,
    /// +0x1D0.
    pub mouth_index: u8,
    /// +0x1D1.
    pub portrait_frames: u8,
    /// +0x1D2.
    pub mouth_length: u8,
    /// +0x1D3.
    pub last_voice: u8,
    /// +0x1D4.
    pub typing_time: f32,
    /// +0x1D8.
    pub seconds_per_char: f32,
    /// +0x1DC.
    pub scale: f32,
    /// +0x1E0.
    pub slide: f32,
    /// +0x1E4.
    pub flags: ZoomboxFlags,
    /// +0x1E8: the arrow's blink phase.
    pub blink: f32,
    /// +0x1EC: the open animation's progress.
    pub open: f32,
    /// +0x1F0: the open animation's duration.
    pub open_duration: f32,
    /// +0x1F4: the open animation's full extent.
    pub open_extent: f32,
}

impl Default for Zoombox {
    /// A zeroed record, as a block that was never written (\[A\]).
    fn default() -> Zoombox {
        Zoombox {
            lines: [[0; LINE_BYTES]; 2],
            draw_lines: [[0; LINE_BYTES]; 2],
            segment: [0; LINE_BYTES],
            mouth_frames: [0; MOUTH_FRAMES],
            speaker: None,
            speaker_position: ShortVec3::default(),
            speaker_portrait: Portrait::default(),
            speaker_id: 0,
            portrait_asset: 0,
            previous_portrait_asset: 0,
            voices: [VoiceSlot::default(); VOICE_SLOTS],
            sound_set: 0,
            listener: None,
            status: ZoomboxStatus::NONE,
            state: ZoomboxState::Idle,
            portrait: Portrait::default(),
            string_count: 0,
            string_index: 0,
            voice_mode: VoiceMode::default(),
            requests: ZoomboxRequests::default(),
            voice_count: 0,
            strings: std::array::from_fn(|_| None),
            break_index: 0,
            string_continues: false,
            typed: 0,
            cursor: None,
            line_tops: [0.0; 2],
            box_alpha: 0,
            x: 0,
            y: 0,
            rest_x: 0,
            color: Rgb8::default(),
            portrait_offset: [0; 2],
            previous_portrait_offset: [0; 2],
            alpha: 0,
            crossfade: 0.0,
            wait: 0.0,
            scroll_step: 0.0,
            wait_frames: 0,
            scroll_speed: 0,
            mouth_frame: 0,
            mouth_index: 0,
            portrait_frames: 0,
            mouth_length: 0,
            last_voice: 0,
            typing_time: 0.0,
            seconds_per_char: 0.0,
            scale: 0.0,
            slide: 0.0,
            flags: ZoomboxFlags::default(),
            blink: 0.0,
            open: 0.0,
            open_duration: 0.0,
            open_extent: 0.0,
        }
    }
}

/// `func_8080014C_gczoombox`: copies the bytes `start` to `end` (exclusive) of `source` to the start of
/// `destination`.
#[doc(alias = "func_8080014C_gczoombox")]
pub(super) fn copy_text(source: &[u8], destination: &mut [u8], start: usize, end: usize) {
    let length = end - start;
    assert!(
        length <= destination.len(),
        "zoombox: copied text beside the box's {}",
        destination.len()
    );
    destination[..length].copy_from_slice(&source[start..end]);
}

/// `func_808001D4_gczoombox`: zeroes `size` bytes of a line.
#[doc(alias = "func_808001D4_gczoombox")]
pub(super) fn clear_text(line: &mut [u8], size: usize) {
    for byte in &mut line[..size] {
        *byte = 0;
    }
}

/// `func_808005F0_gczoombox`: whether the typing pauses after the character: punctuation in the normal font
/// (`large_font` clear), four codes in the large one.
#[doc(alias = "func_808005F0_gczoombox")]
pub(super) fn pauses_after(byte: u8, large_font: bool) -> bool {
    if large_font {
        matches!(byte, 0x01 | b'4' | b'@' | b'B')
    } else {
        matches!(byte, b'.' | b'!' | b',' | b'-' | b'?')
    }
}

/// `func_80800E24_gczoombox`: whether the character is an icon code (0x7F to 0x87).
#[doc(alias = "func_80800E24_gczoombox")]
pub(super) fn is_icon_code(byte: u8) -> bool {
    (0x7F..0x88).contains(&byte)
}

impl Zoombox {
    /// `gczoombox_entrypoint_3`: the status.
    #[must_use]
    #[doc(alias = "gczoombox_entrypoint_3")]
    pub fn status(&self) -> ZoomboxStatus {
        self.status
    }

    /// `gczoombox_entrypoint_6`: the voice sources made. No caller in the game (decomp dd255b2).
    #[must_use]
    #[doc(alias = "gczoombox_entrypoint_6")]
    pub fn voice_count(&self) -> u8 {
        self.voice_count
    }

    /// `gczoombox_entrypoint_7`: the strings to show; `false` (and nothing changed) while strings are set or
    /// with none.
    ///
    /// # Panics
    ///
    /// "zoombox: N strings, a box holds 8" for more than eight (G1: the original writes beside its array).
    #[doc(alias = "gczoombox_entrypoint_7")]
    pub fn set_strings(&mut self, strings: &[TextRef]) -> bool {
        if self.requests.contains(ZoomboxRequests::STRINGS_SET) || strings.is_empty() {
            return false;
        }
        assert!(
            strings.len() <= MAX_STRINGS,
            "zoombox: {} strings, a box holds 8",
            strings.len()
        );
        self.string_index = 0;
        self.string_count = strings.len() as u8;
        for (slot, text) in self.strings.iter_mut().enumerate() {
            *text = strings.get(slot).cloned();
        }
        self.requests.0 |= ZoomboxRequests::STRINGS_SET;
        true
    }

    /// `gczoombox_entrypoint_8`: one string to show (the one-string form of 4d); `false` while strings are
    /// set or for none.
    #[doc(alias = "gczoombox_entrypoint_8")]
    pub fn set_string(&mut self, text: Option<TextRef>) -> bool {
        match text {
            Some(text) if !self.requests.contains(ZoomboxRequests::STRINGS_SET) => {
                self.set_strings(&[text])
            }
            _ => false,
        }
    }

    /// `gczoombox_entrypoint_9`: requests the slide in.
    #[doc(alias = "gczoombox_entrypoint_9")]
    pub fn request_slide_in(&mut self) {
        self.requests.0 |= ZoomboxRequests::SLIDE_IN;
    }

    /// `gczoombox_entrypoint_10`: requests the slide out.
    #[doc(alias = "gczoombox_entrypoint_10")]
    pub fn request_slide_out(&mut self) {
        self.requests.0 |= ZoomboxRequests::SLIDE_OUT;
    }

    /// `gczoombox_entrypoint_11`: requests the open.
    #[doc(alias = "gczoombox_entrypoint_11")]
    pub fn request_open(&mut self) {
        self.requests.0 |= ZoomboxRequests::OPEN;
    }

    /// `gczoombox_entrypoint_12`: requests the close.
    #[doc(alias = "gczoombox_entrypoint_12")]
    pub fn request_close(&mut self) {
        self.requests.0 |= ZoomboxRequests::CLOSE;
    }

    /// `gczoombox_entrypoint_13`: requests the reset.
    #[doc(alias = "gczoombox_entrypoint_13")]
    pub fn request_reset(&mut self) {
        self.requests.0 |= ZoomboxRequests::RESET;
    }

    /// `gczoombox_entrypoint_14`: forgets the strings (the "strings set" request too).
    #[doc(alias = "gczoombox_entrypoint_14")]
    pub fn clear_strings(&mut self) {
        self.strings = std::array::from_fn(|_| None);
        self.string_count = 0;
        self.string_index = 0;
        self.requests.0 &= !ZoomboxRequests::STRINGS_SET;
    }

    /// `gczoombox_entrypoint_15`: withdraws the slide-in request.
    #[doc(alias = "gczoombox_entrypoint_15")]
    pub fn withdraw_slide_in(&mut self) {
        self.requests.0 &= !ZoomboxRequests::SLIDE_IN;
    }

    /// `gczoombox_entrypoint_16`: withdraws the slide-out request.
    #[doc(alias = "gczoombox_entrypoint_16")]
    pub fn withdraw_slide_out(&mut self) {
        self.requests.0 &= !ZoomboxRequests::SLIDE_OUT;
    }

    /// `gczoombox_entrypoint_17`: withdraws the open request.
    #[doc(alias = "gczoombox_entrypoint_17")]
    pub fn withdraw_open(&mut self) {
        self.requests.0 &= !ZoomboxRequests::OPEN;
    }

    /// `gczoombox_entrypoint_18`: withdraws the close request.
    #[doc(alias = "gczoombox_entrypoint_18")]
    pub fn withdraw_close(&mut self) {
        self.requests.0 &= !ZoomboxRequests::CLOSE;
    }

    /// `gczoombox_entrypoint_19`: withdraws the reset request.
    #[doc(alias = "gczoombox_entrypoint_19")]
    pub fn withdraw_reset(&mut self) {
        self.requests.0 &= !ZoomboxRequests::RESET;
    }

    /// `gczoombox_entrypoint_31`: withdraws every request.
    #[doc(alias = "gczoombox_entrypoint_31")]
    pub fn withdraw_requests(&mut self) {
        self.requests = ZoomboxRequests(0);
    }

    /// `gczoombox_entrypoint_20`: the waiting and scrolling speeds, the typing speed (`duration` seconds a
    /// character: its inverse is stored, 0.0 gives infinity), the open duration and the two input flags.
    /// `wait_frames` and `scroll_speed` are stored as bytes.
    #[doc(alias = "gczoombox_entrypoint_20")]
    pub fn configure(
        &mut self,
        duration: f32,
        wait_frames: i32,
        scroll_speed: i32,
        open_duration: f32,
        accepts_input: bool,
        menu_input: bool,
    ) {
        self.wait_frames = wait_frames as u8;
        self.scroll_speed = scroll_speed as u8;
        self.seconds_per_char = 1.0 / duration;
        self.set_open_duration(open_duration);
        self.flags.set(ZoomboxFlags::ACCEPTS_INPUT, accepts_input);
        self.flags.set(ZoomboxFlags::MENU_INPUT, menu_input);
    }

    /// `gczoombox_entrypoint_21`: lights or darkens the box.
    #[doc(alias = "gczoombox_entrypoint_21")]
    pub fn set_lit(&mut self, on: bool) {
        self.flags.set(ZoomboxFlags::LIT, on);
    }

    /// `gczoombox_entrypoint_22`: whether the box is lit. No caller in the game (decomp dd255b2).
    #[must_use]
    #[doc(alias = "gczoombox_entrypoint_22")]
    pub fn is_lit(&self) -> bool {
        self.flags.contains(ZoomboxFlags::LIT)
    }

    /// `gczoombox_entrypoint_23`: whether the box makes its sounds.
    #[doc(alias = "gczoombox_entrypoint_23")]
    pub fn set_sounds(&mut self, on: bool) {
        self.flags.set(ZoomboxFlags::SOUNDS, on);
    }

    /// `gczoombox_entrypoint_43`: dim and bright. No caller in the game (decomp dd255b2).
    #[doc(alias = "gczoombox_entrypoint_43")]
    pub fn set_bright_dim(&mut self, on: bool) {
        self.flags.set(ZoomboxFlags::BRIGHT_DIM, on);
    }

    /// `gczoombox_entrypoint_44`: translucent.
    #[doc(alias = "gczoombox_entrypoint_44")]
    pub fn set_translucent(&mut self, on: bool) {
        self.flags.set(ZoomboxFlags::TRANSLUCENT, on);
    }

    /// `gczoombox_entrypoint_45`: quick typing. No caller in the game (decomp dd255b2).
    #[doc(alias = "gczoombox_entrypoint_45")]
    pub fn set_quick(&mut self, on: bool) {
        self.flags.set(ZoomboxFlags::QUICK, on);
    }

    /// `gczoombox_entrypoint_26`: the position (mirrored on the right side), the scale, the open extent and
    /// the font. The three positions are stored as `i16`.
    #[doc(alias = "gczoombox_entrypoint_26")]
    pub fn place(&mut self, x: i32, scale: f32, open_extent: f32, medium_font: bool) {
        if self.flags.contains(ZoomboxFlags::RIGHT_SIDE) {
            self.rest_x = (0x130 - x) as i16;
            self.x = (0x1BC - x) as i16;
        } else {
            self.rest_x = x as i16;
            self.x = (x - 0x8C) as i16;
        }
        self.scale = scale;
        self.open_extent = open_extent;
        self.flags.set(ZoomboxFlags::MEDIUM_FONT, medium_font);
    }

    /// `gczoombox_entrypoint_27`: the text colour (the low byte of each).
    #[doc(alias = "gczoombox_entrypoint_27")]
    pub fn set_color(&mut self, rgb: [i16; 3]) {
        self.color = Rgb8::new(rgb[0] as u8, rgb[1] as u8, rgb[2] as u8);
    }

    /// `gczoombox_entrypoint_28`: the holder's alpha.
    #[doc(alias = "gczoombox_entrypoint_28")]
    pub fn set_alpha(&mut self, alpha: i16) {
        self.alpha = alpha;
    }

    /// `gczoombox_entrypoint_29`: the holder's alpha (0xFF for no box is the holder's).
    #[must_use]
    #[doc(alias = "gczoombox_entrypoint_29")]
    pub fn alpha(&self) -> i16 {
        self.alpha
    }

    /// `gczoombox_entrypoint_30`: the sound set. No caller outside the TU (the constructor).
    #[doc(alias = "gczoombox_entrypoint_30")]
    pub fn set_sound_set(&mut self, set: i16) {
        self.sound_set = set;
    }

    /// `gczoombox_entrypoint_41`: the typing speed as `configure` sets it.
    #[doc(alias = "gczoombox_entrypoint_41")]
    pub fn set_duration(&mut self, duration: f32) {
        self.seconds_per_char = 1.0 / duration;
    }

    /// `gczoombox_entrypoint_42` (a thin wrapper) and `func_80800358`: the open animation's duration.
    #[doc(alias = "gczoombox_entrypoint_42", alias = "func_80800358_gczoombox")]
    pub fn set_open_duration(&mut self, duration: f32) {
        self.open_duration = duration;
    }

    /// `gczoombox_entrypoint_38`: the vertical centre, and the line heights from it.
    #[doc(alias = "gczoombox_entrypoint_38")]
    pub fn set_y(&mut self, y: i32) {
        self.y = y as i16;
        self.place_lines();
    }

    /// `func_80800294_gczoombox`: the first line at the centre when only it is shown and the second is not
    /// being typed, else both lines around the centre.
    #[doc(alias = "func_80800294_gczoombox")]
    pub(super) fn place_lines(&mut self) {
        if self.flags.contains(ZoomboxFlags::AT_END)
            && !self.flags.contains(ZoomboxFlags::TYPING_SECOND_LINE)
        {
            self.line_tops[0] = f32::from(self.y);
        } else {
            self.line_bounds();
        }
    }

    /// `func_80800228_gczoombox`: the two lines' heights around the centre (15 in the large font, else 12).
    #[doc(alias = "func_80800228_gczoombox")]
    pub(super) fn line_bounds(&mut self) {
        let height: i32 = if self.flags.contains(ZoomboxFlags::LARGE_FONT) {
            15
        } else {
            12
        };
        self.line_tops[0] = (i32::from(self.y) - height / 2) as f32;
        self.line_tops[1] = height as f32 + self.line_tops[0];
    }

    /// The segment's byte `index`.
    ///
    /// # Panics
    ///
    /// "zoombox: segment byte N beside the box's 48" (the original reads the mouth frames behind the segment).
    pub(super) fn segment_byte(&self, index: usize) -> u8 {
        *self
            .segment
            .get(index)
            .unwrap_or_else(|| panic!("zoombox: segment byte {index} beside the box's 48"))
    }

    /// `gczoombox_entrypoint_39`: whether the box is idle.
    #[must_use]
    #[doc(alias = "gczoombox_entrypoint_39")]
    pub fn is_idle(&self) -> bool {
        self.state == ZoomboxState::Idle
    }

    /// The jingle's music track while slot 0's pitch is -1.0: the byte of slot 0 is then a track, not a
    /// source (O3).
    #[must_use]
    pub fn jingle_track(&self) -> Option<i32> {
        (self.voices[0].pitch == -1.0).then_some(i32::from(self.voices[0].source.0))
    }

    /// `gczoombox_entrypoint_40`: puts the highlight code before the shown lines or takes it away.
    #[doc(alias = "gczoombox_entrypoint_40")]
    pub fn set_highlighted(&mut self, on: bool) {
        if self.flags.contains(ZoomboxFlags::FIRST_LINE_SHOWN) {
            let highlighted = self.flags.contains(ZoomboxFlags::HIGHLIGHTED);
            if on && !highlighted {
                Self::mark_line(&mut self.lines[0]);
                self.flags.set(ZoomboxFlags::HIGHLIGHTED, true);
            } else if !on && highlighted {
                if self.lines[0][0] == 0xFD {
                    self.lines[0][1] = 0x6C;
                }
                self.flags.set(ZoomboxFlags::HIGHLIGHTED, false);
            }
        }
        if self.flags.contains(ZoomboxFlags::SECOND_LINE_SHOWN) {
            if on {
                Self::mark_line(&mut self.lines[1]);
                self.flags.set(ZoomboxFlags::HIGHLIGHTED, true);
            } else {
                if self.lines[1][0] == 0xFD {
                    self.lines[1][1] = 0x6C;
                }
                self.flags.set(ZoomboxFlags::HIGHLIGHTED, false);
            }
        }
    }

    /// The highlight code on: 0xFD 0x68 in front of the line (the line moves two bytes on unless it has it).
    fn mark_line(line: &mut TextLine) {
        if line[0] == 0xFD {
            line[1] = 0x68;
        } else {
            let copy = *line;
            line[0] = 0xFD;
            line[1] = 0x68;
            copy_text(&copy, &mut line[2..], 0, 0x2E);
        }
    }

    /// `func_808002E4_gczoombox`: a page is full: the box waits (with the wait of `wait_frames` 60ths of
    /// a second) when the second line is being typed or the string is at its end, else it scrolls; the typed
    /// count catches up with the break and the mouth stops.
    #[doc(alias = "func_808002E4_gczoombox")]
    pub(super) fn finish_line(&mut self) {
        if self.flags.contains(ZoomboxFlags::TYPING_SECOND_LINE)
            || self.flags.contains(ZoomboxFlags::AT_END)
        {
            self.state = ZoomboxState::Waiting;
            self.wait = f32::from(self.wait_frames) / 60.0;
        } else {
            self.state = ZoomboxState::Scrolling;
        }
        self.typed = self.break_index;
        self.flags.set(ZoomboxFlags::TALKING, false);
    }

    /// `func_80801B30_gczoombox`: starts the slide in.
    #[doc(alias = "func_80801B30_gczoombox")]
    pub(super) fn start_slide_in(&mut self) {
        self.state = ZoomboxState::SlidingIn;
        self.withdraw_slide_in();
        self.slide = 0.0;
        self.x = if self.flags.contains(ZoomboxFlags::RIGHT_SIDE) {
            self.rest_x.wrapping_add(0x8C)
        } else {
            self.rest_x.wrapping_sub(0x8C)
        };
    }

    /// `func_80801B90_gczoombox`: starts the slide out.
    #[doc(alias = "func_80801B90_gczoombox")]
    pub(super) fn start_slide_out(&mut self) {
        self.state = ZoomboxState::SlidingOut;
        self.withdraw_slide_out();
        self.slide = 0.0;
    }

    /// `func_80800470_gczoombox`: starts the open animation.
    #[doc(alias = "func_80800470_gczoombox")]
    pub(super) fn start_opening(&mut self) {
        self.state = ZoomboxState::Opening;
        self.flags.set(ZoomboxFlags::OPENING, true);
        self.flags.set(ZoomboxFlags::ANIMATING, true);
        if self.flags.contains(ZoomboxFlags::QUICK) {
            self.set_open_duration(0.2);
        }
        self.status = ZoomboxStatus::NONE;
        self.withdraw_open();
    }

    /// `func_808003D8_gczoombox`: whether the open progress went across `mark` this frame, from `progress`
    /// to the current value (opening: upwards, else downwards).
    #[doc(alias = "func_808003D8_gczoombox")]
    pub(super) fn crossed(&self, progress: f32, mark: f32) -> bool {
        if self.flags.contains(ZoomboxFlags::OPENING) {
            progress <= mark && mark < self.open
        } else {
            mark <= progress && self.open < mark
        }
    }

    /// `gczoombox_entrypoint_32`: the text and the strings cleared; a showing box goes back to `PageDone`
    /// with its status stored (without the listener). `false` for a box that is idle, created or sliding
    /// out.
    #[doc(alias = "gczoombox_entrypoint_32")]
    pub fn clear(&mut self) -> bool {
        if matches!(
            self.state,
            ZoomboxState::Idle | ZoomboxState::Created | ZoomboxState::SlidingOut
        ) {
            return false;
        }
        clear_text(&mut self.segment, LINE_BYTES);
        clear_text(&mut self.lines[0], LINE_BYTES);
        clear_text(&mut self.lines[1], LINE_BYTES);
        for bit in [
            ZoomboxFlags::FIRST_LINE_SHOWN,
            ZoomboxFlags::SECOND_LINE_SHOWN,
            ZoomboxFlags::FIRST_LINE_FULL,
            ZoomboxFlags::TYPING_SECOND_LINE,
            ZoomboxFlags::AT_END,
            ZoomboxFlags::TALKING,
        ] {
            self.flags.set(bit, false);
        }
        self.string_continues = false;
        self.cursor = None;
        if matches!(
            self.state,
            ZoomboxState::PageDone
                | ZoomboxState::NextSegment
                | ZoomboxState::Typing
                | ZoomboxState::Waiting
                | ZoomboxState::Scrolling
        ) {
            self.state = ZoomboxState::PageDone;
            self.status = ZoomboxStatus::PAGE_DONE;
        }
        self.clear_strings();
        true
    }
}
