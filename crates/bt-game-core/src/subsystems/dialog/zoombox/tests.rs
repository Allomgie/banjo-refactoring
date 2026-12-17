//! Unit tests of the zoombox that the oracle cannot reach: the conversation's form of the frame (F28: the
//! listener writes into the box and frees it), the mouth sequence's glitch panic, and the free of a box.

use bt_audio::sfx::{ListenerMode, ReleasePolicy, SourceId};
use bt_core::math::vec3::ShortVec3;
use bt_render::gfx::display_list::DisplayList;

use super::draw::{ZoomboxDrawWorld, expand_icons};
use super::frame::{
    TYPED_OVERFLOW, ZoomboxButtons, ZoomboxListenerWorld, ZoomboxWorld, animate_mouth,
    close_zoombox, new_zoombox, plan_mouth, segment_break, type_characters,
    update_conversation_zoombox,
};
use super::record::{TextLine, TextRef, copy_text, pauses_after};
use super::record::{Zoombox, ZoomboxFlags, ZoomboxRequests, ZoomboxState};
use super::tables::ZoomboxTables;
use super::{VoiceMode, ZoomboxListener};
use crate::actors::framework::markers::MarkerId;
use crate::subsystems::dialog::zoombox_data::{PortraitEntry, PortraitTable, ZoomboxDataWorld};
use crate::subsystems::dialog::{
    ConversationBox, Dialog, DialogState, MarkerQuery, Portrait, ZoomboxStatus,
};

/// What the listener does when it is told.
#[derive(Clone, Copy, PartialEq)]
enum Reaction {
    Nothing,
    FreeTheBox,
    RequestClose,
}

struct World {
    dialog: Dialog<World>,
    table: PortraitTable,
    tables: ZoomboxTables,
    reaction: Reaction,
    told: Vec<(Portrait, ZoomboxStatus)>,
    unit: f32,
    units: std::collections::VecDeque<f32>,
    played: u32,
    glyph: i32,
    buttons: ZoomboxButtons,
    playing: bool,
    started: Vec<i32>,
    stopped: Vec<i32>,
}

impl World {
    fn new() -> World {
        World {
            dialog: Dialog::default(),
            table: PortraitTable {
                rows: vec![PortraitEntry::default(); 4],
            },
            tables: ZoomboxTables::default(),
            reaction: Reaction::Nothing,
            told: Vec::new(),
            unit: 0.5,
            units: std::collections::VecDeque::new(),
            played: 0,
            glyph: 8,
            buttons: ZoomboxButtons::default(),
            playing: false,
            started: Vec::new(),
            stopped: Vec::new(),
        }
    }
}

impl DialogState for World {
    fn dialog(&self) -> &Dialog<World> {
        &self.dialog
    }
    fn dialog_mut(&mut self) -> &mut Dialog<World> {
        &mut self.dialog
    }
}

impl MarkerQuery for World {
    fn marker_id(&self, _marker: MarkerId) -> i32 {
        0
    }
}

impl ZoomboxListenerWorld for World {
    fn conversation_box_status(&mut self, portrait: Portrait, status: ZoomboxStatus) {
        self.told.push((portrait, status));
        match self.reaction {
            Reaction::Nothing => {}
            Reaction::FreeTheBox => self.dialog.conversation.zoomboxes[0] = None,
            Reaction::RequestClose => {
                let slot = self.dialog.conversation.zoomboxes[0]
                    .as_mut()
                    .expect("the box is back in its slot while the listener runs");
                slot.request_close();
            }
        }
    }
    fn extra_box_status(&mut self, _portrait: Portrait, _status: ZoomboxStatus) {
        unreachable!("the tests use the side box")
    }
}

impl ZoomboxDataWorld for World {
    fn portrait_table(&self) -> &PortraitTable {
        &self.table
    }
    fn asset_type(&mut self, _asset: u16) -> u32 {
        0
    }
    fn is_track_playing(&mut self, _track: i32) -> bool {
        self.playing
    }
    fn start_track_if_free(&mut self, track: i32) {
        self.started.push(track);
    }
    fn random_secondary_int(&mut self, low: i32, _high: i32) -> i32 {
        low
    }
    fn random_secondary_float(&mut self, low: f32, _high: f32) -> f32 {
        low
    }
    fn allocate_source(&mut self) -> SourceId {
        SourceId(0)
    }
    fn set_source_sound(&mut self, _source: SourceId, _sound: i32) {}
    fn set_source_volume(&mut self, _source: SourceId, _volume: u32) {}
    fn set_source_pitch(&mut self, _source: SourceId, _pitch: f32) {}
    fn set_source_release_policy(&mut self, _source: SourceId, _policy: ReleasePolicy) {}
    fn set_listener_mode(&mut self, _source: SourceId, _mode: ListenerMode) {}
    fn set_source_ducked(&mut self, _source: SourceId, _ducked: bool) {}
    fn is_sustained_sound(&mut self, _sound: i32) -> bool {
        false
    }
    fn start_source_envelope(&mut self, _source: SourceId, _a: f32, _h: f32, _d: f32) {}
    fn play_source(&mut self, _source: SourceId) {
        self.played += 1;
    }
}

impl ZoomboxWorld for World {
    fn zoombox_buttons(&mut self, _menu_input: bool) -> ZoomboxButtons {
        self.buttons
    }
    fn frame_delta(&mut self) -> f32 {
        0.5
    }
    fn unclamped_frame_delta(&mut self) -> f32 {
        0.5
    }
    fn intro_frame_delta(&mut self) -> f32 {
        0.5
    }
    fn frame_count(&mut self) -> i32 {
        0
    }
    fn sound_channel_ready(&mut self, _channel: i32) -> bool {
        false
    }
    fn play_box_sound(&mut self, _kind: i32, _set: i16) {}
    fn random_unit(&mut self) -> f32 {
        self.units.pop_front().unwrap_or(self.unit)
    }
    fn animation_mode_flag(&mut self) -> bool {
        false
    }
    fn marker_position(&mut self, _marker: MarkerId) -> ShortVec3 {
        ShortVec3::default()
    }
    fn speaker_expression_offset(&mut self, _portrait: Portrait) -> f32 {
        0.0
    }
    fn broadcast_message(&mut self, _message: i32, _argument: i32) {}
    fn glyph_width(&mut self, _font: i32, _ch: i32) -> i32 {
        self.glyph
    }
    fn game_mode(&mut self) -> i32 {
        0
    }
    fn frame_sub_mode(&mut self) -> i32 {
        0
    }
    fn progress_flag(&mut self, _flag: i32) -> bool {
        false
    }
    fn portrait_frame_count(&mut self, _asset: u16) -> u8 {
        14
    }
    fn new_voice_source(&mut self, _sound: i32, _priority: i32) -> SourceId {
        SourceId(1)
    }
    fn set_source_reverb(&mut self, _source: SourceId, _reverb: i32) {}
    fn release_source(&mut self, _source: SourceId) {}
    fn is_source_playing(&mut self, _source: SourceId) -> bool {
        false
    }
    fn stop_source(&mut self, _source: SourceId) {}
    fn set_source_falloff(&mut self, _source: SourceId, _falloff: i32) {}
    fn set_source_effect(&mut self, _source: SourceId, _effect: i32) {}
    fn stop_track(&mut self, track: i32) {
        self.stopped.push(track);
    }
    fn zoombox_tables(&self) -> &ZoomboxTables {
        &self.tables
    }
}

/// A box that is opening and about to finish, whose listener is the conversation's.
/// The draw world of the tests of the line expansion: the printer and the icons are not reached.
impl ZoomboxDrawWorld for World {
    fn reset_dialog_picture_placement(&mut self) {}
    fn set_dialog_picture_origin(&mut self, _x: i32, _y: i32) {}
    fn set_dialog_picture_scale(&mut self, _scale: f32) {}
    fn draw_dialog_model(&mut self, _gfx: &mut DisplayList, _w: f32, _mirror: i32, _alpha: i32) {}
    fn draw_dialog_sprite(
        &mut self,
        _gfx: &mut DisplayList,
        _portrait: i32,
        _frame: i32,
        _dx: f32,
        _dy: f32,
        _alpha: i32,
        _mirror: i32,
    ) {
    }
    fn printer_reset(&mut self) {}
    fn printer_color(&mut self, _r: i32, _g: i32, _b: i32) {}
    fn printer_alpha(&mut self, _alpha: i32) {}
    fn printer_font(&mut self, _font: i32) {}
    fn printer_clip(&mut self, _clip: i32) {}
    fn print_line(&mut self, _x: i32, _y: i32, _slot: usize, _line: &TextLine) {}
    fn append_icon(&mut self, _line: &mut TextLine, _sprite: i16, _size: i32) {}
}

fn opening_box(world: &mut World) -> Box<Zoombox> {
    let mut zoombox = new_zoombox(
        world,
        0x72,
        Portrait(1),
        VoiceMode::SILENT,
        false,
        Some(ZoomboxListener::ConversationSide),
    );
    zoombox.state = ZoomboxState::Opening;
    zoombox.status = ZoomboxStatus::NONE;
    zoombox.flags.set(ZoomboxFlags::ANIMATING, true);
    zoombox.flags.set(ZoomboxFlags::OPENING, true);
    zoombox.flags.set(ZoomboxFlags::SOUNDS, false);
    zoombox.open = 0.99;
    zoombox.open_duration = 1.0;
    zoombox.open_extent = 1.0;
    zoombox.requests = ZoomboxRequests::default();
    zoombox
}

#[test]
fn the_listener_is_told_once_and_the_box_goes_on_in_its_slot() {
    let mut world = World::new();
    let zoombox = opening_box(&mut world);
    world.dialog.conversation.zoomboxes[0] = Some(zoombox);
    update_conversation_zoombox(&mut world, ConversationBox::Side(0));
    assert_eq!(world.told, vec![(Portrait(1), ZoomboxStatus::OPENED)]);
    let zoombox = world.dialog.conversation.zoomboxes[0]
        .as_ref()
        .expect("the box is back");
    assert_eq!(zoombox.status, ZoomboxStatus::OPENED);
    assert_eq!(zoombox.state, ZoomboxState::Opening);
}

#[test]
fn a_request_the_listener_writes_is_followed_in_the_same_frame() {
    let mut world = World::new();
    world.reaction = Reaction::RequestClose;
    let zoombox = opening_box(&mut world);
    world.dialog.conversation.zoomboxes[0] = Some(zoombox);
    update_conversation_zoombox(&mut world, ConversationBox::Side(0));
    let zoombox = world.dialog.conversation.zoomboxes[0]
        .as_ref()
        .expect("the box is back");
    assert_eq!(
        zoombox.state,
        ZoomboxState::Closing,
        "the close request of the listener ran"
    );
}

#[test]
fn a_box_the_listener_frees_is_not_stepped_any_more() {
    let mut world = World::new();
    world.reaction = Reaction::FreeTheBox;
    let zoombox = opening_box(&mut world);
    world.dialog.conversation.zoomboxes[0] = Some(zoombox);
    update_conversation_zoombox(&mut world, ConversationBox::Side(0));
    assert!(world.dialog.conversation.zoomboxes[0].is_none());
    assert_eq!(world.told.len(), 1);
}

#[test]
fn a_slot_without_a_box_is_left_alone() {
    let mut world = World::new();
    update_conversation_zoombox(&mut world, ConversationBox::Extra);
    assert!(world.told.is_empty());
    assert!(world.dialog.conversation.extra_zoombox.is_none());
}

#[test]
#[should_panic(expected = "mouth frame beside the box's 64")]
fn a_segment_of_thirty_two_open_marks_runs_out_of_mouth_frames() {
    let mut world = World::new();
    world.unit = 0.0;
    let mut zoombox = opening_box(&mut world);
    zoombox.state = ZoomboxState::NextSegment;
    zoombox.requests = ZoomboxRequests(ZoomboxRequests::STRINGS_SET);
    zoombox.string_count = 1;
    zoombox.string_index = 0;
    let text =
        bt_assets::cache::AssetData::from_vec(b"abcdefghijklmnopqrstuvwxyz abcdefgh\0".to_vec());
    zoombox.strings[0] = Some(super::record::TextRef {
        block: text,
        offset: 0,
    });
    world.dialog.conversation.zoomboxes[0] = Some(zoombox);
    update_conversation_zoombox(&mut world, ConversationBox::Side(0));
}

#[test]
#[should_panic(expected = "zoombox: segment byte 48 beside the box's 48")]
fn a_segment_of_forty_eight_bytes_has_no_room_for_its_terminator() {
    let mut world = World::new();
    let mut zoombox = opening_box(&mut world);
    zoombox.state = ZoomboxState::NextSegment;
    zoombox.requests = ZoomboxRequests(ZoomboxRequests::STRINGS_SET);
    zoombox.string_count = 1;
    zoombox.string_index = 0;
    let mut bytes = vec![b'a'; 48];
    bytes.push(0);
    zoombox.strings[0] = Some(super::record::TextRef {
        block: bt_assets::cache::AssetData::from_vec(bytes),
        offset: 0,
    });
    world.dialog.conversation.zoomboxes[0] = Some(zoombox);
    update_conversation_zoombox(&mut world, ConversationBox::Side(0));
}

fn text(bytes: &[u8]) -> TextRef {
    let mut block = bytes.to_vec();
    block.push(0);
    TextRef {
        block: bt_assets::cache::AssetData::from_vec(block),
        offset: 0,
    }
}

/// A box with the scale 1.0 (the text's width 192 at the glyph width of the world).
fn scaled_box(world: &mut World) -> Box<Zoombox> {
    opening_box(world)
}

#[test]
fn a_text_that_fits_is_cut_at_its_end() {
    let mut world = World::new();
    world.glyph = 6;
    let zoombox = scaled_box(&mut world);
    let text = text(b"hello world");
    assert_eq!(segment_break(&mut world, &zoombox, &text), 11);
}

#[test]
fn a_text_past_the_width_is_cut_at_the_last_space() {
    let mut world = World::new();
    world.glyph = 6;
    let zoombox = scaled_box(&mut world);
    let mut bytes = vec![b'x'; 20];
    bytes.push(b' ');
    bytes.extend([b'y'; 20]);
    assert_eq!(segment_break(&mut world, &zoombox, &text(&bytes)), 20);
}

#[test]
fn a_text_exactly_six_past_the_width_is_cut_back_to_a_space() {
    // The box's width is 192; 33 glyphs of 6 are 198: six past it, which cuts back.
    let mut world = World::new();
    world.glyph = 6;
    let zoombox = scaled_box(&mut world);
    let mut bytes = b"ab ".to_vec();
    bytes.extend([b'c'; 30]);
    assert_eq!(segment_break(&mut world, &zoombox, &text(&bytes)), 2);
}

#[test]
fn the_cut_back_stops_at_a_space_that_is_an_escape_argument() {
    // After the escape byte 0xFD its argument byte (here a space) is skipped by the scan, but the cut back reads
    // it: the break at the space after it steps back by one and finds the argument itself.
    let mut world = World::new();
    world.glyph = 6;
    let zoombox = scaled_box(&mut world);
    let mut bytes = b"ab ".to_vec();
    bytes.extend([b'c'; 40]);
    bytes.extend([0xFD, b' ', b' ', b'd']);
    assert_eq!(segment_break(&mut world, &zoombox, &text(&bytes)), 44);
}

#[test]
fn a_text_five_past_the_width_is_not_cut_back() {
    let mut world = World::new();
    world.glyph = 5;
    let zoombox = scaled_box(&mut world);
    // 39 glyphs of 5 are 195: three past the width, which stays.
    let mut bytes = b"ab ".to_vec();
    bytes.extend([b'c'; 36]);
    assert_eq!(segment_break(&mut world, &zoombox, &text(&bytes)), 39);
}

#[test]
fn the_punctuation_pauses_the_normal_font_and_four_codes_the_large() {
    for byte in [b'.', b'!', b',', b'-', b'?'] {
        assert!(pauses_after(byte, false), "{}", byte as char);
        assert!(!pauses_after(byte, true));
    }
    for byte in [0x01, b'4', b'@', b'B'] {
        assert!(pauses_after(byte, true), "{byte:#x}");
        assert!(!pauses_after(byte, false));
    }
    assert!(!pauses_after(b'a', false));
    assert!(!pauses_after(b'5', true));
    assert!(!pauses_after(b'A', true));
}

#[test]
fn text_is_copied_from_its_start_and_to_the_full_line() {
    let source: Vec<u8> = (1..=60).collect();
    let mut line = [0_u8; 48];
    copy_text(&source, &mut line, 0, 48);
    assert_eq!(&line[..], &source[..48]);
    let mut line = [9_u8; 48];
    copy_text(&source, &mut line, 5, 8);
    assert_eq!(&line[..4], &[6, 7, 8, 9]);
}

#[test]
fn a_text_reference_is_the_block_and_the_offset() {
    let a = text(b"abc");
    let b = text(b"abc");
    assert_eq!(a, a.clone());
    assert_ne!(a, b, "another block of the same bytes");
    assert_ne!(a, a.advanced(1), "the same block at another offset");
}

#[test]
fn the_open_animation_crosses_a_mark_going_up_and_the_close_going_down() {
    let mut zoombox = Zoombox::default();
    zoombox.flags.set(ZoomboxFlags::OPENING, true);
    zoombox.open = 0.5;
    assert!(zoombox.crossed(0.2, 0.4));
    assert!(zoombox.crossed(0.4, 0.4), "from the mark itself");
    assert!(
        !zoombox.crossed(0.5, 0.5),
        "the mark is reached, not passed"
    );
    assert!(!zoombox.crossed(0.6, 0.4));
    zoombox.flags.set(ZoomboxFlags::OPENING, false);
    zoombox.open = 0.3;
    assert!(zoombox.crossed(0.5, 0.4));
    assert!(zoombox.crossed(0.4, 0.4), "from the mark itself");
    assert!(
        !zoombox.crossed(0.5, 0.3),
        "the mark is reached, not passed"
    );
    assert!(!zoombox.crossed(0.3, 0.4));
}

#[test]
fn slot_zero_is_a_jingle_at_the_pitch_minus_one_only() {
    let mut zoombox = Zoombox::default();
    zoombox.voices[0].source = SourceId(7);
    zoombox.voices[0].pitch = -1.0;
    assert_eq!(zoombox.jingle_track(), Some(7));
    zoombox.voices[0].pitch = 2.0;
    assert_eq!(zoombox.jingle_track(), None);
    zoombox.voices[0].pitch = 0.0;
    assert_eq!(zoombox.jingle_track(), None);
}

#[test]
fn closing_a_box_stops_the_jingle_but_not_other_voices_tracks() {
    for (pitch, stopped) in [(-1.0, vec![7]), (1.0, vec![])] {
        let mut world = World::new();
        world.playing = true;
        let mut zoombox = opening_box(&mut world);
        zoombox.state = ZoomboxState::Typing;
        zoombox.voices[0].source = SourceId(7);
        zoombox.voices[0].pitch = pitch;
        assert!(close_zoombox(&mut world, &mut zoombox));
        assert_eq!(world.stopped, stopped, "pitch {pitch}");
    }
}

#[test]
fn a_jingle_blips_the_track_with_the_button_and_a_voice_steps_its_mouth() {
    for (pitch, started, mouth) in [(-1.0, vec![7], 0), (1.0, vec![], 1)] {
        let mut world = World::new();
        world.buttons.face[0] = 1;
        let mut zoombox = opening_box(&mut world);
        zoombox.portrait_asset = 1;
        zoombox.portrait_frames = 14;
        zoombox.voice_count = 1;
        zoombox.flags.set(ZoomboxFlags::SOUNDS, true);
        zoombox.flags.set(ZoomboxFlags::ACCEPTS_INPUT, true);
        zoombox.voices[0].source = SourceId(7);
        zoombox.voices[0].pitch = pitch;
        animate_mouth(&mut world, &mut zoombox, true);
        assert_eq!(world.started, started, "pitch {pitch}");
        assert_eq!(zoombox.mouth_frame, mouth, "pitch {pitch}");
    }
}

fn typing_box(world: &mut World, highlighted: bool, break_index: u8) -> Box<Zoombox> {
    let mut zoombox = opening_box(world);
    zoombox.state = ZoomboxState::Typing;
    zoombox.segment = [b'a'; 48];
    zoombox.segment[47] = 0;
    zoombox.break_index = break_index;
    zoombox.typed = 0;
    zoombox.seconds_per_char = 0.01;
    zoombox.typing_time = 0.0;
    zoombox.flags.set(ZoomboxFlags::HIGHLIGHTED, highlighted);
    zoombox.flags.set(ZoomboxFlags::LARGE_FONT, false);
    zoombox.flags.set(ZoomboxFlags::QUICK, false);
    zoombox.flags.set(ZoomboxFlags::TYPING_SECOND_LINE, false);
    zoombox
}

#[test]
fn a_highlighted_line_of_forty_five_characters_still_fits() {
    let mut world = World::new();
    let mut zoombox = typing_box(&mut world, true, 44);
    type_characters(&mut zoombox, &ZoomboxButtons::default(), 1.0);
    assert_eq!(&zoombox.lines[0][..2], &[0xFD, 0x68]);
    assert_eq!(&zoombox.lines[0][2..47], &[b'a'; 45][..]);
    assert_eq!(zoombox.lines[0][47], 0);
}

#[test]
#[should_panic(expected = "zoombox: typed text beside")]
fn a_highlighted_line_of_forty_six_characters_runs_past_the_line() {
    let mut world = World::new();
    let mut zoombox = typing_box(&mut world, true, 45);
    type_characters(&mut zoombox, &ZoomboxButtons::default(), 1.0);
}

#[test]
fn the_panic_message_of_the_typed_text_is_the_constant() {
    assert!(TYPED_OVERFLOW.starts_with("zoombox: typed text beside"));
}

fn planned(units: &[f32], count: u8) -> (Vec<u8>, u8) {
    let mut world = World::new();
    world.units = units.iter().copied().collect();
    let mut zoombox = opening_box(&mut world);
    zoombox.portrait_frames = 14;
    plan_mouth(&mut world, &mut zoombox, count);
    let length = zoombox.mouth_length;
    (zoombox.mouth_frames[..usize::from(length)].to_vec(), length)
}

#[test]
fn a_draw_of_exactly_one_half_adds_no_open_mark() {
    // 14 frames: a lone open mark is the frame 14 - 6 = 8, then the closed frame after each mark.
    assert_eq!(planned(&[0.5, 0.5], 3), (vec![8, 0, 0], 3));
}

#[test]
fn a_draw_of_exactly_four_fifths_adds_a_closed_mark() {
    assert_eq!(planned(&[0.0, 0.8], 2), (vec![8, 0, 0, 0], 4));
}

#[test]
fn a_draw_of_exactly_three_tenths_picks_the_frame_two_after_three_open_marks() {
    let (frames, _) = planned(&[0.0, 0.0, 0.0, 0.0, 0.3], 3);
    assert_eq!(frames[0], 2);
    let (frames, _) = planned(&[0.0, 0.0, 0.0, 0.0, 0.29], 3);
    assert_eq!(frames[0], 1);
}

#[test]
fn a_draw_of_exactly_one_half_picks_the_middle_frame_after_two_open_marks() {
    // (14 - 4) / 2 = 5 for the draw at one half, 2 below it.
    assert_eq!(planned(&[0.0, 0.0, 0.5], 2).0[0], 5);
    assert_eq!(planned(&[0.0, 0.0, 0.49], 2).0[0], 2);
}

fn talking_box(world: &mut World) -> Box<Zoombox> {
    let mut zoombox = opening_box(world);
    zoombox.portrait_asset = 1;
    zoombox.portrait_frames = 14;
    zoombox.flags.set(ZoomboxFlags::ACCEPTS_INPUT, false);
    zoombox.flags.set(ZoomboxFlags::MOUTH_FLAPPING, false);
    zoombox.flags.set(ZoomboxFlags::MOUTH_BACK, false);
    zoombox.flags.set(ZoomboxFlags::TALKING, true);
    zoombox.voices[0].pitch = 1.0;
    zoombox.voices[0].source = SourceId(3);
    zoombox.voices[0].volume = 100;
    zoombox.mouth_frame = 0;
    zoombox.mouth_index = 0;
    zoombox.mouth_length = 1;
    zoombox
}

#[test]
fn the_mouth_blips_only_when_it_is_closed_and_the_next_frame_is_open() {
    for (target, played) in [(0, 0), (1, 1)] {
        let mut world = World::new();
        let mut zoombox = talking_box(&mut world);
        zoombox.voice_count = 1;
        zoombox.flags.set(ZoomboxFlags::SOUNDS, true);
        zoombox.mouth_frames[0] = target;
        animate_mouth(&mut world, &mut zoombox, true);
        assert_eq!(world.played, played, "target {target}");
    }
}

#[test]
fn the_end_of_the_sequence_stops_the_talk_and_flaps_below_two_fifths() {
    for (unit, flapping) in [(0.4, false), (0.39, true)] {
        let mut world = World::new();
        world.unit = unit;
        let mut zoombox = talking_box(&mut world);
        zoombox.mouth_frames[0] = 0;
        animate_mouth(&mut world, &mut zoombox, true);
        assert!(
            !zoombox.flags.contains(ZoomboxFlags::TALKING),
            "unit {unit}"
        );
        assert_eq!(zoombox.mouth_index, 0);
        assert_eq!(
            zoombox.flags.contains(ZoomboxFlags::MOUTH_FLAPPING),
            flapping,
            "unit {unit}"
        );
    }
}

#[test]
fn a_quiet_mouth_starts_to_flap_below_one_hundredth() {
    for (unit, flapping) in [(0.01, false), (0.009, true)] {
        let mut world = World::new();
        world.unit = unit;
        let mut zoombox = talking_box(&mut world);
        animate_mouth(&mut world, &mut zoombox, false);
        assert_eq!(
            zoombox.flags.contains(ZoomboxFlags::MOUTH_FLAPPING),
            flapping,
            "unit {unit}"
        );
    }
}

#[test]
fn a_flap_back_ends_at_four_frames_below_the_count() {
    let mut world = World::new();
    let mut zoombox = talking_box(&mut world);
    zoombox.flags.set(ZoomboxFlags::MOUTH_FLAPPING, true);
    zoombox.flags.set(ZoomboxFlags::MOUTH_BACK, true);
    zoombox.mouth_frame = 11; // 14 - 4 = 10 after the step back
    animate_mouth(&mut world, &mut zoombox, false);
    assert_eq!(zoombox.mouth_frame, 0);
    assert!(!zoombox.flags.contains(ZoomboxFlags::MOUTH_FLAPPING));
    assert!(!zoombox.flags.contains(ZoomboxFlags::MOUTH_BACK));
}

#[test]
fn a_character_is_typed_only_when_the_time_has_passed_its_duration() {
    // 0.25 + 0.25 is exactly the 0.5 a character takes: not yet passed.
    let mut world = World::new();
    let mut zoombox = typing_box(&mut world, false, 10);
    zoombox.seconds_per_char = 0.5;
    zoombox.typing_time = 0.25;
    type_characters(&mut zoombox, &ZoomboxButtons::default(), 0.25);
    assert_eq!(zoombox.typed, 0);
    type_characters(&mut zoombox, &ZoomboxButtons::default(), 0.5);
    assert_eq!(zoombox.typed, 1);
}

#[test]
fn a_text_without_a_space_that_is_too_wide_is_cut_at_its_end() {
    let mut world = World::new();
    world.glyph = 6;
    let zoombox = scaled_box(&mut world);
    assert_eq!(segment_break(&mut world, &zoombox, &text(&[b'c'; 40])), 40);
}

#[test]
fn a_closing_box_whose_open_value_reaches_zero_is_closed() {
    let mut world = World::new();
    let mut zoombox = opening_box(&mut world);
    zoombox.state = ZoomboxState::Closing;
    zoombox.flags.set(ZoomboxFlags::OPENING, false);
    zoombox.open = 0.5;
    zoombox.open_duration = 1.0;
    world.dialog.conversation.zoomboxes[0] = Some(zoombox);
    update_conversation_zoombox(&mut world, ConversationBox::Side(0));
    assert_eq!(world.told, vec![(Portrait(1), ZoomboxStatus::CLOSED)]);
}

#[test]
#[should_panic(expected = "zoombox: line without terminator")]
fn a_line_of_forty_eight_characters_has_no_terminator_to_expand() {
    let mut world = World::new();
    let mut zoombox = opening_box(&mut world);
    zoombox.lines[0] = [b'a'; 48];
    expand_icons(&mut world, &mut zoombox, 0);
}

#[test]
fn a_line_of_forty_seven_characters_is_expanded_whole() {
    let mut world = World::new();
    let mut zoombox = opening_box(&mut world);
    zoombox.lines[0] = [b'a'; 48];
    zoombox.lines[0][47] = 0;
    expand_icons(&mut world, &mut zoombox, 0);
    assert_eq!(&zoombox.draw_lines[0][..47], &[b'a'; 47][..]);
    assert_eq!(zoombox.draw_lines[0][47], 0);
}
