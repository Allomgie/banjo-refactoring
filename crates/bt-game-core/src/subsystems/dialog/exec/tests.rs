//! Unit tests of the conversation's interpreter (wave 4d l3/exec): the edges of the original's buffers and
//! tables, which the oracle leaves undefined (the original writes or reads beside them), and the decisions
//! between two calls of one stub (the oracle's stub answers every call alike).

use crate::subsystems::dialog::ConversationFlags;
use bt_assets::cache::AssetData;

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::PlayerSlot;
use crate::subsystems::dialog::zoombox::record::TextRef;
use crate::subsystems::dialog::zoombox::{VoiceMode, ZoomboxListener};
use crate::subsystems::dialog::{
    ConversationBox, Dialog, DialogHooks, DialogState, MarkerQuery, Portrait, ShotCode,
    StartOptions, StartRequest, Zoombox,
};
use bt_core::math::vec3::Vec3;

use super::frame::update_conversation_script;
use super::phases::{ConversationPhase, enter_phase};
use super::script::{
    BoxRequest, BoxSettings, EXTRA_SCALES, ExecWorld, LineCode, ScriptLine, VoiceEffect,
    open_extra_box, substitute, value_line,
};
use super::start::{begin, start_or_queue};

/// A world that logs its calls and answers from lists, in the order of the calls.
#[derive(Default)]
struct TestWorld {
    dialog: Dialog<TestWorld>,
    /// The id of marker `n`.
    ids: [i32; 4],
    takes_notices: bool,
    /// The answers of the owner's numbers.
    owner_values: Vec<i32>,
    /// The answers of `close_conversation_zoombox`.
    closes: Vec<bool>,
    /// The answers of `player_talk_mode`.
    talk_modes: Vec<i32>,
    idle: bool,
    extra_string: Vec<u8>,
    log: Vec<String>,
    /// The advancing flag at each `close_conversation_zoombox`.
    advancing_seen: Vec<bool>,
    /// The bytes `open_dialog_asset` gives (two zero counts when empty).
    asset: Vec<u8>,
    /// The number of strings of each `set_zoombox_strings`.
    strings: Vec<usize>,
    /// The answers of the script hook.
    hook_answers: Vec<i32>,
}

impl TestWorld {
    fn log(&mut self, entry: impl Into<String>) {
        self.log.push(entry.into());
    }
}

impl DialogState for TestWorld {
    fn dialog(&self) -> &Dialog<Self> {
        &self.dialog
    }
    fn dialog_mut(&mut self) -> &mut Dialog<Self> {
        &mut self.dialog
    }
}

impl MarkerQuery for TestWorld {
    fn marker_id(&self, marker: MarkerId) -> i32 {
        self.ids[usize::from(marker.0)]
    }
}

impl ExecWorld for TestWorld {
    fn main_player(&mut self) -> PlayerSlot {
        PlayerSlot(0)
    }
    fn in_special_sequence(&mut self) -> bool {
        false
    }
    fn player_present(&mut self, _: PlayerSlot) -> bool {
        true
    }
    fn set_player_talking(&mut self, _: PlayerSlot, mode: i32) {
        self.log(format!("talking {mode}"));
    }
    fn set_player_talking_towards(&mut self, _: PlayerSlot, mode: i32, _: &Vec3) {
        self.log(format!("talking towards {mode}"));
    }
    fn player_talk_mode(&mut self, _: PlayerSlot) -> i32 {
        self.talk_modes.remove(0)
    }
    fn add_music_duck(&mut self) {
        self.log("duck");
    }
    fn remove_music_duck(&mut self) {
        self.log("unduck");
    }
    fn owner_takes_notices(&mut self, _: MarkerId) -> bool {
        self.takes_notices
    }
    fn notify_dialog_ended(&mut self, _: MarkerId, dialog: i32, answer: i32) {
        self.log(format!("ended {dialog} {answer}"));
    }
    fn notify_dialog_event(&mut self, _: MarkerId, dialog: i32, value: i32) {
        self.log(format!("event {dialog} {value}"));
    }
    fn ask_owner_value(&mut self, _: MarkerId, _: i32, index: i32) -> i32 {
        self.log(format!("value {index}"));
        self.owner_values.remove(0)
    }
    fn ask_owner_to_wait(&mut self, _: MarkerId, _: i32, _: i32) -> i32 {
        0
    }
    fn open_dialog_asset(&mut self, _: i32) -> TextRef {
        if self.asset.is_empty() {
            text(&[0, 0])
        } else {
            text(&self.asset.clone())
        }
    }
    fn release_dialog_asset(&mut self, _: i32) {}
    fn extra_box_string(&mut self, _: i32) -> TextRef {
        text(&self.extra_string.clone())
    }
    fn extra_box_scales(&self) -> [f32; EXTRA_SCALES] {
        [1.0, 0.5, 0.25, 0.125]
    }
    fn dialog_buttons(&mut self, _: bool) -> [i32; 2] {
        [0, 0]
    }
    fn advance_held(&mut self, _: bool) -> bool {
        false
    }
    fn play_list_sound(&mut self, _: i32) {}
    fn show_camera_shot(&mut self, _: ShotCode, _: i32) {}
    fn create_zoombox(
        &mut self,
        _: i32,
        _: Portrait,
        _: VoiceMode,
        _: bool,
        _: Option<ZoomboxListener>,
    ) -> Box<Zoombox> {
        self.log("create");
        Box::new(Zoombox::default())
    }
    fn free_conversation_zoombox(&mut self, which: ConversationBox) {
        self.log(format!("free {which:?}"));
    }
    fn request_zoombox(&mut self, which: ConversationBox, request: BoxRequest) {
        self.log(format!("{request:?} {which:?}"));
    }
    fn zoombox_idle(&mut self, _: ConversationBox) -> bool {
        self.idle
    }
    fn close_conversation_zoombox(&mut self, which: ConversationBox) -> bool {
        self.log(format!("close {which:?}"));
        self.advancing_seen
            .push(self.dialog.conversation.flags.advancing());
        self.closes.remove(0)
    }
    fn set_conversation_zoombox_portrait(
        &mut self,
        _: ConversationBox,
        portrait: Portrait,
    ) -> bool {
        self.log(format!("portrait {}", portrait.0));
        false
    }
    fn set_zoombox_voice(&mut self, _: ConversationBox, _: VoiceEffect, _: bool) {}
    fn set_zoombox_speaker(
        &mut self,
        _: ConversationBox,
        _: Option<MarkerId>,
        _: Portrait,
        _: i32,
    ) {
    }
    fn place_zoombox(&mut self, _: ConversationBox, _: i32, _: f32, _: f32, _: bool) {}
    fn configure_zoombox(&mut self, _: ConversationBox, _: BoxSettings) {}
    fn set_zoombox_strings(&mut self, _: ConversationBox, strings: &[TextRef]) {
        self.strings.push(strings.len());
    }
    fn set_zoombox_string(&mut self, _: ConversationBox, _: TextRef) {}
}

fn text(bytes: &[u8]) -> TextRef {
    TextRef {
        block: AssetData::from_vec(bytes.to_vec()),
        offset: 0,
    }
}

/// `count` letters and the terminator.
fn letters(count: usize) -> TextRef {
    let mut bytes = vec![b'a'; count];
    bytes.push(0);
    text(&bytes)
}

fn output() -> AssetData {
    AssetData::from_vec(vec![0; 0x100])
}

fn line(code: i16, bytes: &[u8]) -> ScriptLine {
    ScriptLine {
        code: LineCode(code),
        text: text(bytes),
    }
}

fn request(options: u16) -> StartRequest<TestWorld> {
    StartRequest {
        dialog: 0x129E,
        options: StartOptions(options),
        camera_target: None,
        owner: None,
        hooks: DialogHooks::default(),
        portrait: 0,
    }
}

fn panics<R>(run: impl FnOnce() -> R + std::panic::UnwindSafe) -> String {
    let payload = std::panic::catch_unwind(run)
        .err()
        .expect("the call panics");
    match payload.downcast::<String>() {
        Ok(message) => *message,
        Err(payload) => (*payload.downcast::<&str>().expect("a message")).to_string(),
    }
}

// ------------------------------------------------------------------ the buffers

#[test]
fn the_output_holds_a_text_of_255_letters_and_not_256() {
    let replacements = text(&[0, 0]);
    let output = output();
    substitute(&output, &letters(255), &replacements, false, false);
    assert_eq!(output.bytes()[254], b'a');
    assert_eq!(output.bytes()[255], 0, "the terminator is the 256th byte");
    let message =
        panics(|| substitute(&self::output(), &letters(256), &text(&[0, 0]), false, false));
    assert_eq!(message, "dialog text beside the output");
}

#[test]
fn the_extra_text_holds_39_letters_and_not_40() {
    let mut world = TestWorld::default();
    world.dialog.conversation.exec.extra_string = 0;
    world.extra_string = vec![b'b'; 39];
    world.extra_string.push(0);
    open_extra_box(&mut world);
    assert_eq!(world.dialog.conversation.exec.extra_text.bytes()[38], b'b');
    assert_eq!(world.dialog.conversation.exec.extra_text.bytes()[39], 0);
    let message = panics(|| {
        let mut world = TestWorld::default();
        world.dialog.conversation.exec.extra_string = 0;
        world.extra_string = vec![b'b'; 40];
        world.extra_string.push(0);
        open_extra_box(&mut world);
    });
    assert_eq!(message, "extra text beside its buffer");
}

#[test]
fn the_extra_box_has_four_scales() {
    let mut world = TestWorld::default();
    world.dialog.conversation.exec.extra_string = 3;
    world.extra_string = vec![0];
    open_extra_box(&mut world);
    let message = panics(|| {
        let mut world = TestWorld::default();
        world.dialog.conversation.exec.extra_string = 4;
        world.extra_string = vec![0];
        open_extra_box(&mut world);
    });
    assert_eq!(message, "extra string beside the scale table");
}

/// A world with a one-line side 0 with `marks` marks, an owner that takes notices and answers `values`.
fn value_world(marks: usize, values: &[i32]) -> TestWorld {
    let mut world = TestWorld {
        takes_notices: true,
        owner_values: values.to_vec(),
        ids: [7, 0, 0, 0],
        ..TestWorld::default()
    };
    let mut bytes = vec![0x7E; marks];
    bytes.push(0);
    let conversation = &mut world.dialog.conversation;
    conversation.exec.lines[0] = vec![ScriptLine {
        code: LineCode(0),
        text: text(&bytes),
    }];
    conversation.owner = Some(MarkerId(0));
    conversation.owner_id = 7;
    world
}

#[test]
fn the_numbers_of_a_line_fill_16_bytes_at_most() {
    // 1234567 and 123456: 8 and 7 bytes with their terminators, 15 in all.
    let mut world = value_world(2, &[1_234_567, 123_456]);
    assert_eq!(value_line(&mut world), 0);
    let shown = world.dialog.conversation.exec.output.bytes().clone();
    assert_eq!(&shown[..14], b"1234567123456\0");
    // 1234567 twice: 16 bytes.
    let message = panics(|| {
        let mut world = value_world(2, &[1_234_567, 1_234_567]);
        value_line(&mut world);
    });
    assert_eq!(message, "dialog value text beside its buffer");
}

#[test]
fn the_owner_is_asked_with_the_counter_that_counts_the_marks() {
    let mut world = value_world(3, &[1, 2, 3]);
    value_line(&mut world);
    assert_eq!(world.log, ["value 0", "value 1", "value 2"]);
    assert_eq!(world.dialog.conversation.flags.substitutions(), 3);
}

// ------------------------------------------------------------------ the queue

fn running_world(cursor: u8) -> TestWorld {
    let mut world = TestWorld::default();
    world.dialog.conversation.phase = ConversationPhase::WAITING;
    world.dialog.conversation.queue.0 = cursor;
    world
}

#[test]
fn a_queued_dialog_goes_to_the_slot_after_the_waiting_ones_and_wraps_at_four() {
    // Next 3, one waiting: slot 4 wraps to 0.
    let mut world = running_world(0x13);
    assert_eq!(start_or_queue(&mut world, request(StartOptions::QUEUE)), 1);
    assert_eq!(world.dialog.queue[0].dialog, 0x129E);
    assert_eq!(world.dialog.conversation.queue.waiting(), 2);
    // Next 3, four waiting: slot 7 wraps to 3.
    let mut world = running_world(0x43);
    start_or_queue(&mut world, request(StartOptions::QUEUE));
    assert_eq!(world.dialog.queue[3].dialog, 0x129E);
    // Next 0, three waiting: slot 3 without a wrap.
    let mut world = running_world(0x30);
    start_or_queue(&mut world, request(StartOptions::QUEUE));
    assert_eq!(world.dialog.queue[3].dialog, 0x129E);
}

#[test]
fn a_fifth_waiting_dialog_is_beside_the_queue() {
    // Next 3, five waiting: slot 8 wraps to 4, the original writes beside the four entries.
    let message = panics(|| {
        let mut world = running_world(0x53);
        start_or_queue(&mut world, request(StartOptions::QUEUE));
    });
    assert_eq!(message, "queued dialog beside the queue");
}

#[test]
fn a_dialog_without_the_queue_options_is_refused_while_one_runs() {
    let mut world = running_world(0);
    assert_eq!(start_or_queue(&mut world, request(0)), 0);
    assert_eq!(world.dialog.conversation.queue.waiting(), 0);
}

#[test]
fn the_player_of_a_queued_talk_is_set_to_the_second_answer() {
    let mut world = running_world(0);
    world.talk_modes = vec![5, 7];
    start_or_queue(
        &mut world,
        request(StartOptions::QUEUE | StartOptions::PLAYER_TALKS),
    );
    assert_eq!(world.log, ["talking 7"]);
    // No mode: the player is set to 2.
    let mut world = running_world(0);
    world.talk_modes = vec![0];
    start_or_queue(
        &mut world,
        request(StartOptions::QUEUE | StartOptions::PLAYER_TALKS),
    );
    assert_eq!(world.log, ["talking 2"]);
}

// ------------------------------------------------------------------ the boxes

#[test]
fn the_boxes_that_close_are_counted_one_by_one() {
    for (answers, closes) in [
        ([true, false], 1),
        ([false, true], 1),
        ([true, true], 2),
        ([false, false], 0),
    ] {
        let mut world = TestWorld {
            closes: answers.to_vec(),
            idle: true,
            ..TestWorld::default()
        };
        let conversation = &mut world.dialog.conversation;
        for side in 0..2 {
            conversation.zoomboxes[side] = Some(Box::new(Zoombox::default()));
            conversation.exec.lines[side] = vec![line(0, b"a\0")];
        }
        enter_phase(&mut world, ConversationPhase::ADVANCING);
        assert_eq!(
            world.dialog.conversation.exec.counters.pending_closes(),
            closes
        );
        assert_eq!(world.log, ["close Side(0)", "close Side(1)"]);
        // The script runs advancing: the flag is up while the boxes are asked and down after.
        assert_eq!(world.advancing_seen, [true, true]);
        assert!(!world.dialog.conversation.flags.advancing());
        assert_eq!(
            world.dialog.conversation.phase,
            ConversationPhase::ADVANCING
        );
    }
}

// ------------------------------------------------------------------ the frame

fn frame_world(code: i16) -> TestWorld {
    let mut world = TestWorld::default();
    let conversation = &mut world.dialog.conversation;
    conversation.phase = ConversationPhase::NEXT_LINE;
    conversation.zoomboxes[0] = Some(Box::new(Zoombox::default()));
    conversation.exec.lines[0] = vec![line(code, b"\x01a\0"), line(0, b"b\0")];
    world
}

#[test]
fn a_skip_command_asks_the_owner_and_has_none_to_ask() {
    let message = panics(|| {
        let mut world = frame_world(LineCode::SKIP.0);
        update_conversation_script(&mut world);
    });
    assert_eq!(message, "dialog skip command without an owner");
}

#[test]
fn a_line_to_show_asks_the_owner_whether_it_is_there() {
    let message = panics(|| {
        let mut world = frame_world(0);
        update_conversation_script(&mut world);
    });
    assert_eq!(message, "dialog line without an owner");
}

#[test]
fn a_line_beside_the_table_is_refused() {
    let message = panics(|| {
        let mut world = frame_world(0);
        world.dialog.conversation.exec.line_index[0] = 2;
        update_conversation_script(&mut world);
    });
    assert_eq!(message, "line beside the side's table");
}

#[test]
fn flags_set_and_read_their_own_bit() {
    type Flag = (
        fn(ConversationFlags) -> bool,
        fn(&mut ConversationFlags, bool),
        u8,
    );
    let flags: [Flag; 2] = [
        (
            ConversationFlags::opening_box,
            ConversationFlags::set_opening_box,
            ConversationFlags::SLIDING,
        ),
        (
            ConversationFlags::advancing,
            ConversationFlags::set_advancing,
            ConversationFlags::ADVANCING,
        ),
    ];
    for (read, set, bit) in flags {
        let mut value = ConversationFlags(0);
        assert!(!read(value));
        set(&mut value, true);
        assert!(read(value) && value.0 == bit);
        set(&mut value, false);
        assert!(!read(value) && value.0 == 0);
        assert!(!read(ConversationFlags(!bit)));
        assert!(read(ConversationFlags(bit)));
    }
}

#[test]
fn a_new_script_state_is_zero_and_compares_field_by_field() {
    use super::script::ConversationScript;
    let zero = ConversationScript::default();
    assert!(zero.output.bytes().len() == 0x100 && zero.output.bytes().iter().all(|&b| b == 0));
    assert!(
        zero.extra_text.bytes().len() == 0x28 && zero.extra_text.bytes().iter().all(|&b| b == 0)
    );
    assert!(zero.asset.is_none() && zero.lines[0].is_empty() && zero.lines[1].is_empty());
    assert!(zero.texts[0].is_none() && zero.texts[1].is_none() && zero.line_index == [0, 0]);
    assert!(zero.extra_string == 0 && zero.options == StartOptions(0) && zero.box_total == 0);
    assert!(zero.counters.0 == 0 && zero.answer == 0 && zero.previous == 0);
    assert!(zero.caller_portrait == 0 && zero.player == PlayerSlot(0));
    assert!(zero == ConversationScript::default());
    let changes: [fn(&mut ConversationScript); 14] = [
        |x| x.output.bytes_mut()[3] = 1,
        |x| x.extra_text.bytes_mut()[3] = 1,
        |x| x.asset = Some(AssetData::from_vec(vec![1])),
        |x| x.lines[1].push(line(1, &[0])),
        |x| x.texts[1] = Some(text(&[1, 0])),
        |x| x.line_index[1] = 1,
        |x| x.extra_string = 1,
        |x| x.options = StartOptions(1),
        |x| x.box_total = 1,
        |x| x.counters.0 = 1,
        |x| x.answer = 1,
        |x| x.previous = 1,
        |x| x.caller_portrait = 1,
        |x| x.player = PlayerSlot(1),
    ];
    for change in changes {
        let mut other = ConversationScript::default();
        change(&mut other);
        assert!(zero != other);
        assert!(other != zero);
    }
}

#[test]
fn a_queued_dialog_starts_empty() {
    use super::start::QueuedDialog;
    let queued = QueuedDialog::<TestWorld>::default();
    assert!(queued.dialog == 0 && queued.options == StartOptions(0) && queued.portrait == 0);
    assert!(queued.owner.is_none() && queued.owner_id == 0 && queued.player == PlayerSlot(0));
    assert!(queued.script_hook.is_none());
}

// ------------------------------------------------------------------ more edges

#[test]
fn a_short_block_bounds_the_text_by_its_own_length() {
    let message = panics(|| {
        substitute(
            &AssetData::from_vec(vec![0; 4]),
            &text(b"abcdef\0"),
            &text(&[0, 0]),
            false,
            false,
        )
    });
    assert_eq!(message, "dialog text beside the output");
    let message = panics(|| {
        let mut world = TestWorld::default();
        world.dialog.conversation.exec.extra_string = 0;
        world.dialog.conversation.exec.extra_text = AssetData::from_vec(vec![0; 4]);
        world.extra_string = b"abcdef\0".to_vec();
        open_extra_box(&mut world);
    });
    assert_eq!(message, "extra text beside its buffer");
}

fn script_hook(world: &mut TestWorld, owner: i32, dialog: i32, index: i32) -> i32 {
    world.log(format!("script {owner} {dialog} {index}"));
    world.hook_answers.remove(0)
}

/// A world whose side 0 has the line "a~b" and the answers "XY" and "Z", asked through the script hook.
fn choice_world(answers: &[i32]) -> TestWorld {
    let mut world = TestWorld {
        hook_answers: answers.to_vec(),
        ..TestWorld::default()
    };
    let conversation = &mut world.dialog.conversation;
    conversation.exec.lines[0] = vec![
        line(0, b"a\x7Eb\0"),
        line(LineCode::CHOICE.0, b"XY\0"),
        line(LineCode::CHOICE.0, b"Z\0"),
        line(0, b"c\0"),
    ];
    conversation.current = 5;
    world.dialog.script_hook = Some(script_hook);
    world
}

fn output_of(world: &TestWorld) -> Vec<u8> {
    let bytes = world.dialog.conversation.exec.output.bytes().clone();
    bytes[..bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len())].to_vec()
}

#[test]
fn the_script_hook_answers_a_choice_and_gets_no_owner() {
    use super::script::choice_line;
    // Answer 0: the first answer, with the control codes.
    let mut world = choice_world(&[0]);
    assert_eq!(choice_line(&mut world), 0);
    assert_eq!(world.log, ["script 0 5 0"]);
    assert_eq!(output_of(&world), b"a\xFD\x68XY\xFD\x6Cb");
    // Answer -1 is answer 0 without the codes; -2 is answer 1.
    let mut world = choice_world(&[-1]);
    assert_eq!(choice_line(&mut world), 0);
    assert_eq!(output_of(&world), b"aXYb");
    let mut world = choice_world(&[-2]);
    assert_eq!(choice_line(&mut world), 1);
    assert_eq!(output_of(&world), b"aZb");
    // Answer 1 with the codes; an answer without a line is -1.
    let mut world = choice_world(&[1]);
    assert_eq!(choice_line(&mut world), 1);
    assert_eq!(output_of(&world), b"a\xFD\x68Z\xFD\x6Cb");
    let mut world = choice_world(&[2]);
    assert_eq!(choice_line(&mut world), -1);
}

#[test]
fn the_owner_answers_a_choice_with_the_same_signs() {
    use super::script::choice_line;
    for (answer, shown, codes) in [(0, 0, true), (-1, 0, false), (1, 1, true), (-2, 1, false)] {
        let mut world = choice_world(&[]);
        world.dialog.script_hook = None;
        world.takes_notices = true;
        world.ids = [7, 0, 0, 0];
        world.owner_values = vec![answer];
        world.dialog.conversation.owner = Some(MarkerId(0));
        world.dialog.conversation.owner_id = 7;
        assert_eq!(choice_line(&mut world), shown);
        let expected: &[u8] = match (shown, codes) {
            (0, true) => b"a\xFD\x68XY\xFD\x6Cb",
            (0, false) => b"aXYb",
            (_, true) => b"a\xFD\x68Z\xFD\x6Cb",
            (_, false) => b"aZb",
        };
        assert_eq!(output_of(&world), expected);
    }
}

#[test]
fn a_side_of_commands_only_is_beside_its_table() {
    // Side 0 holds two commands below -5: the scan for the first line to show reads the line after them.
    let message = panics(|| {
        let mut world = TestWorld {
            asset: vec![2, 6, 0, 7, 0, 1, 0x80, 0],
            ..TestWorld::default()
        };
        begin(&mut world, &request(0), None);
    });
    assert_eq!(message, "line beside the side's table");
}

#[test]
fn a_page_shows_at_most_eight_lines_of_one_speaker() {
    let mut world = TestWorld {
        ids: [7, 0, 0, 0],
        ..TestWorld::default()
    };
    let conversation = &mut world.dialog.conversation;
    conversation.phase = ConversationPhase::NEXT_LINE;
    conversation.zoomboxes[0] = Some(Box::new(Zoombox::default()));
    conversation.exec.lines[0] = (0..11).map(|_| line(0, b"a\0")).collect();
    conversation.owner = Some(MarkerId(0));
    conversation.owner_id = 7;
    update_conversation_script(&mut world);
    assert_eq!(world.strings, [8]);
    // From the third line of twelve: ten lines, eight shown.
    let mut world = TestWorld {
        ids: [7, 0, 0, 0],
        ..TestWorld::default()
    };
    let conversation = &mut world.dialog.conversation;
    conversation.phase = ConversationPhase::NEXT_LINE;
    conversation.zoomboxes[0] = Some(Box::new(Zoombox::default()));
    conversation.exec.lines[0] = (0..12).map(|_| line(0, b"a\0")).collect();
    conversation.exec.line_index[0] = 2;
    conversation.owner = Some(MarkerId(0));
    conversation.owner_id = 7;
    update_conversation_script(&mut world);
    assert_eq!(world.strings, [8]);
}

#[test]
fn a_page_stops_before_a_value_line() {
    let mut world = TestWorld {
        ids: [7, 0, 0, 0],
        ..TestWorld::default()
    };
    let conversation = &mut world.dialog.conversation;
    conversation.phase = ConversationPhase::NEXT_LINE;
    conversation.zoomboxes[0] = Some(Box::new(Zoombox::default()));
    conversation.exec.lines[0] = vec![
        line(0, b"a\0"),
        line(0, b"b\0"),
        line(LineCode::VALUE.0, b"\0"),
    ];
    conversation.owner = Some(MarkerId(0));
    conversation.owner_id = 7;
    update_conversation_script(&mut world);
    assert_eq!(world.strings, [1]);
}

#[test]
fn the_boxes_end_the_script_phase_by_the_kept_sides() {
    use super::phases::side_box_status;
    use crate::subsystems::dialog::ZoomboxStatus;
    for (kept, expected) in [
        (0, ConversationPhase::CLOSING),
        (1, ConversationPhase::FREEING),
    ] {
        let mut world = TestWorld::default();
        let conversation = &mut world.dialog.conversation;
        conversation.phase = ConversationPhase::ADVANCING;
        conversation.exec.counters.set_pending_closes(1);
        conversation.sides[1].set_kept(kept);
        side_box_status(&mut world, Portrait(0), ZoomboxStatus::CLOSED);
        assert_eq!(world.dialog.conversation.exec.counters.pending_closes(), 0);
        assert_eq!(world.dialog.conversation.phase, expected, "kept {kept}");
    }
    // Two closes pending: the phase stays.
    let mut world = TestWorld::default();
    world.dialog.conversation.phase = ConversationPhase::ADVANCING;
    world
        .dialog
        .conversation
        .exec
        .counters
        .set_pending_closes(2);
    side_box_status(&mut world, Portrait(0), ZoomboxStatus::CLOSED);
    assert_eq!(
        world.dialog.conversation.phase,
        ConversationPhase::ADVANCING
    );
}

#[test]
fn the_reset_and_closed_boxes_free_the_conversation_together() {
    use super::phases::side_box_status;
    use crate::subsystems::dialog::ZoomboxStatus;
    // Outside the script phase a closed box counts only while a side's box is kept.
    let mut world = TestWorld::default();
    let conversation = &mut world.dialog.conversation;
    conversation.phase = ConversationPhase::WAITING;
    conversation.sides[0].set_kept(1);
    conversation.exec.box_total = 2;
    conversation.exec.counters.set_reset(1);
    side_box_status(&mut world, Portrait(0), ZoomboxStatus::CLOSED);
    assert_eq!(world.dialog.conversation.exec.counters.closed(), 1);
    assert_eq!(world.dialog.conversation.phase, ConversationPhase::FREEING);
    // A reset box that is the last one ends the conversation; with the closed ones it frees them.
    let mut world = TestWorld::default();
    let conversation = &mut world.dialog.conversation;
    conversation.phase = ConversationPhase::WAITING;
    conversation.exec.box_total = 3;
    conversation.exec.counters.set_closed(1);
    conversation.exec.counters.set_reset(1);
    side_box_status(&mut world, Portrait(0), ZoomboxStatus::RESET);
    assert_eq!(world.dialog.conversation.phase, ConversationPhase::FREEING);
}

#[test]
fn a_page_done_in_the_extra_box_phase_shows_the_extra_box() {
    use super::phases::extra_box_status;
    use crate::subsystems::dialog::ZoomboxStatus;
    let mut world = TestWorld::default();
    world.dialog.conversation.phase = ConversationPhase::EXTRA_BOX;
    extra_box_status(&mut world, Portrait(0), ZoomboxStatus::PAGE_DONE);
    assert_eq!(
        world.dialog.conversation.phase,
        ConversationPhase::EXTRA_SHOWN
    );
}

#[test]
fn a_queued_talk_looks_towards_the_camera_target() {
    let mut world = running_world(0);
    world.talk_modes = vec![0];
    let mut asked = request(StartOptions::QUEUE | StartOptions::PLAYER_TALKS);
    asked.camera_target = Some(Vec3::default());
    start_or_queue(&mut world, asked);
    assert_eq!(world.log, ["talking towards 2"]);
}

fn player_calls(world: &TestWorld) -> Vec<&str> {
    world
        .log
        .iter()
        .map(String::as_str)
        .filter(|entry| entry.starts_with("talking") || *entry == "duck")
        .collect()
}

#[test]
fn a_queued_talk_sets_the_player_when_it_starts() {
    use super::start::{QueuedDialog, start_next_queued};
    for (second_code, target, expected) in [
        (1_u8, Vec3::default(), ["duck", "talking 0", "talking 1"]),
        (0x80, Vec3::default(), ["duck", "talking 0", "talking 3"]),
    ] {
        let mut world = TestWorld {
            asset: vec![1, 0x80, 0, 1, second_code, 0],
            ..TestWorld::default()
        };
        world.dialog.queue[0] = QueuedDialog {
            options: StartOptions(StartOptions::PLAYER_TALKS),
            camera_target: target,
            ..QueuedDialog::default()
        };
        world.dialog.conversation.queue.0 = 0x10;
        start_next_queued(&mut world);
        assert_eq!(player_calls(&world), expected);
    }
    let mut world = TestWorld {
        asset: vec![1, 0x80, 0, 1, 1, 0],
        ..TestWorld::default()
    };
    world.dialog.queue[0] = QueuedDialog {
        options: StartOptions(StartOptions::PLAYER_TALKS),
        camera_target: Vec3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        ..QueuedDialog::default()
    };
    world.dialog.conversation.queue.0 = 0x10;
    start_next_queued(&mut world);
    assert_eq!(
        player_calls(&world),
        ["duck", "talking 0", "talking towards 1"]
    );
}

/// A world on side 0 in the frame of the next line, with `lines`.
fn speaker_world(lines: Vec<ScriptLine>) -> TestWorld {
    let mut world = TestWorld::default();
    let conversation = &mut world.dialog.conversation;
    conversation.phase = ConversationPhase::NEXT_LINE;
    conversation.zoomboxes[0] = Some(Box::new(Zoombox::default()));
    conversation.exec.lines[0] = lines;
    world
}

fn portraits(world: &TestWorld) -> Vec<&str> {
    world
        .log
        .iter()
        .map(String::as_str)
        .filter(|entry| entry.starts_with("portrait"))
        .collect()
}

#[test]
fn a_change_of_speaker_looks_for_the_next_speaker_up_to_a_close_command() {
    let cs = LineCode::CHANGE_SPEAKER.0;
    // A close-side command (-5) ends the look: no portrait.
    let mut world = speaker_world(vec![line(cs, b"\0"), line(-5, b"\0"), line(0x10, b"a\0")]);
    update_conversation_script(&mut world);
    assert!(portraits(&world).is_empty());
    // A speaker with code 0 sets its portrait (12 and up: the code plus 12).
    let mut world = speaker_world(vec![line(cs, b"\0"), line(0, b"a\0")]);
    update_conversation_script(&mut world);
    assert_eq!(portraits(&world), ["portrait 12"]);
    // A command of -6 and below is passed over.
    let mut world = speaker_world(vec![line(cs, b"\0"), line(-6, b"\0"), line(2, b"a\0")]);
    update_conversation_script(&mut world);
    assert_eq!(portraits(&world), ["portrait 14"]);
    // No line at -5 and up: the look runs beside the table.
    let message = panics(|| {
        let mut world = speaker_world(vec![line(cs, b"\0"), line(-6, b"\0")]);
        update_conversation_script(&mut world);
    });
    assert_eq!(message, "line beside the side's table");
}

#[test]
fn a_change_of_speaker_closes_the_box_that_said_something_or_was_kept() {
    let cs = LineCode::CHANGE_SPEAKER.0;
    for (index, kept, closes) in [
        (0, 0, false),
        (0, 1, false),
        (0, 2, true),
        (0, 3, false),
        (1, 0, true),
    ] {
        let mut lines: Vec<ScriptLine> = (0..index).map(|_| line(0, b"a\0")).collect();
        lines.push(line(cs, b"\0"));
        lines.push(line(0, b"b\0"));
        let mut world = speaker_world(lines);
        world.dialog.conversation.exec.line_index[0] = index;
        world.dialog.conversation.sides[0].set_kept(kept);
        update_conversation_script(&mut world);
        let closed = world.log.iter().any(|entry| entry == "Close Side(0)");
        assert_eq!(closed, closes, "index {index} kept {kept}");
    }
}

#[test]
fn a_step_over_a_change_of_speaker_runs_beside_a_table_of_commands() {
    use super::script::step_script;
    let cs = LineCode::CHANGE_SPEAKER.0;
    let mut world = speaker_world(vec![line(cs, b"\0"), line(-5, b"\0")]);
    assert_eq!(step_script(&mut world), 1);
    for extra in [false, true] {
        let message = panics(|| {
            let mut lines = vec![line(cs, b"\0"), line(-6, b"\0")];
            if extra {
                lines.push(line(-7, b"\0"));
            }
            let mut world = speaker_world(lines);
            step_script(&mut world);
        });
        assert_eq!(message, "line beside the side's table");
    }
}

// ------------------------------------------------------------------ the review's gaps

#[test]
fn the_choice_and_value_lines_are_their_own_commands() {
    use super::script::ScriptCommand;
    assert_eq!(LineCode::CHOICE.command(), Some(ScriptCommand::Choice));
    assert_eq!(LineCode::VALUE.command(), Some(ScriptCommand::Value));
}

#[test]
fn a_hand_over_clears_the_kept_bits_of_its_side() {
    for kept in [1, 2, 3] {
        let mut world = speaker_world(vec![line(LineCode::HAND_OVER.0, b"\0"), line(0, b"b\0")]);
        world.dialog.conversation.sides[0].set_kept(kept);
        update_conversation_script(&mut world);
        assert_eq!(world.dialog.conversation.sides[0].kept(), 0, "kept {kept}");
    }
}

#[test]
fn a_change_of_speaker_clears_the_kept_bits_of_its_side() {
    for kept in [1, 2, 3] {
        let mut world = speaker_world(vec![
            line(LineCode::CHANGE_SPEAKER.0, b"\0"),
            line(0, b"b\0"),
        ]);
        world.dialog.conversation.sides[0].set_kept(kept);
        update_conversation_script(&mut world);
        assert_eq!(world.dialog.conversation.sides[0].kept(), 0, "kept {kept}");
    }
}

#[test]
fn a_reset_extra_box_goes_on_or_frees_by_the_kept_bits_of_the_current_side() {
    use super::phases::extra_box_status;
    use crate::subsystems::dialog::ZoomboxStatus;
    for (kept, expected) in [
        (0, ConversationPhase::NEXT_LINE),
        (1, ConversationPhase::FREEING),
        (2, ConversationPhase::FREEING),
        (3, ConversationPhase::FREEING),
    ] {
        let mut world = TestWorld::default();
        world.dialog.conversation.phase = ConversationPhase::CHOOSING;
        world.dialog.conversation.sides[0].set_kept(kept);
        extra_box_status(&mut world, Portrait(0), ZoomboxStatus::RESET);
        assert_eq!(world.dialog.conversation.phase, expected, "kept {kept}");
    }
}

fn page_hook(world: &mut TestWorld, owner: Option<MarkerId>, dialog: i32, value: i32) {
    world.log(format!("page {} {dialog} {value}", owner.is_some()));
}

#[test]
fn an_event_calls_the_page_hook_for_no_owner_or_an_owner_that_is_there() {
    use super::script::raise_event;
    // No owner: the hook is called with none.
    let mut world = TestWorld::default();
    world.dialog.hooks.on_page = Some(page_hook);
    world.dialog.conversation.current = 4;
    raise_event(&mut world, 9);
    assert_eq!(world.log, ["page false 4 9"]);
    // An owner whose marker still has the stored id: called with it.
    let mut world = TestWorld {
        ids: [7, 0, 0, 0],
        ..TestWorld::default()
    };
    world.dialog.hooks.on_page = Some(page_hook);
    world.dialog.conversation.owner = Some(MarkerId(0));
    world.dialog.conversation.owner_id = 7;
    raise_event(&mut world, 1);
    assert_eq!(world.log, ["page true 0 1"]);
    // An owner whose marker has another id: not called.
    let mut world = TestWorld {
        ids: [8, 0, 0, 0],
        ..TestWorld::default()
    };
    world.dialog.hooks.on_page = Some(page_hook);
    world.dialog.conversation.owner = Some(MarkerId(0));
    world.dialog.conversation.owner_id = 7;
    raise_event(&mut world, 1);
    assert!(world.log.is_empty());
}
