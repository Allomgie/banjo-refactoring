//! Unit tests of the credits and Chompa's lunch: a world that logs its services by name and answers them from fields.

use super::chompas_lunch::{
    BiteSound, LunchData, LunchServices, LunchVariantRow, apply_variant, chompas_lunch_entry,
    lunch_first_update, lunch_on_message, lunch_update, play_bite_sounds, play_chew_sound,
};
use super::*;
use crate::actors::framework::array::{Actor, Actors};
use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, Framework};
use crate::subsystems::cutscene::{CutsceneState, Cutscenes};
use bt_audio::sfx::SourceId;
use bt_core::math::vec3::Vec3;
use std::collections::VecDeque;
use std::ptr::fn_addr_eq;

const ACTOR: ActorIndex = ActorIndex(0);

/// One world for both units.
struct World {
    framework: Framework,
    cutscenes: Cutscenes,
    text: CreditsText,
    log: Vec<String>,
    map: u16,
    delta: f32,
    pad: [i32; 6],
    node_kind: i32,
    /// The lines the text bank answers: `None` is a missing string.
    lines: VecDeque<Option<Vec<u8>>>,
    flag_was_set: bool,
    transition: bool,
    replay: bool,
    ending: bool,
    ints: VecDeque<i32>,
    stopped: bool,
    passed: [bool; 4],
    source: u8,
    variant_rows: [[i16; 6]; 3],
    title: i8,
    parade: ParadeText,
}

impl World {
    fn new() -> World {
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![Actor::default()]),
                ..Framework::default()
            },
            cutscenes: Cutscenes::default(),
            text: CreditsText::default(),
            log: Vec::new(),
            map: 0x100,
            delta: 0.25,
            pad: [0; 6],
            node_kind: 0,
            lines: VecDeque::new(),
            flag_was_set: false,
            transition: false,
            replay: false,
            ending: true,
            ints: VecDeque::new(),
            stopped: false,
            passed: [false; 4],
            source: 7,
            variant_rows: [
                [1, 2, 3, 4, 5, 6],
                [7, 8, 9, 10, 11, 12],
                [13, 14, 15, 16, 17, 18],
            ],
            title: 3,
            parade: ParadeText {
                title: -1,
                name_bank: 1,
                name_entry: 2,
            },
        }
    }

    fn note(&mut self, entry: impl Into<String>) {
        self.log.push(entry.into());
    }

    fn actor(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(ACTOR)
    }

    fn set_phase(&mut self, phase: CreditsPhase) {
        self.actor().territory.set_kind_state(u32::from(phase.0));
    }
}

impl CutsceneState for World {
    fn cutscenes(&self) -> &Cutscenes {
        &self.cutscenes
    }
    fn cutscenes_mut(&mut self) -> &mut Cutscenes {
        &mut self.cutscenes
    }
}

impl ActorWorld for World {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        unreachable!("no kinds")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("no kinds")
    }
}

impl CreditsBlocks for World {
    fn credits_text(&mut self, _: ActorIndex) -> &mut CreditsText {
        &mut self.text
    }
}

impl CreditsData for World {
    fn shot_map_entry(&mut self, parade: bool, shot: i32) -> i16 {
        (if parade { 0x200 } else { 0x100 } + shot) as i16
    }
    fn shot_camera_node_entry(&mut self, parade: bool, shot: i32) -> i16 {
        (if parade { 0x40 } else { 0x20 } + shot) as i16
    }
    fn credits_title(&mut self, _: u8) -> i8 {
        self.title
    }
    fn parade_text(&mut self, _: u8) -> ParadeText {
        self.parade
    }
    fn logo_camera_rows(&mut self, _: bool) -> ([f32; 3], [f32; 3]) {
        ([1.0; 3], [2.0; 3])
    }
    fn logo_position(&mut self) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }
    fn fill_colour(&mut self) -> [i32; 3] {
        [0, 0, 0]
    }
}

impl CreditsServices for World {
    fn frame_delta(&mut self) -> f32 {
        self.delta
    }
    fn current_map(&mut self) -> MapId {
        MapId(self.map)
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.note(format!("set_progress_flag {:#x}", flag.0));
    }
    fn end_cutscene(&mut self) {
        self.note("end_cutscene");
    }
    fn reset_cutscene_director(&mut self) {
        self.note("reset_cutscene_director");
    }
    fn set_cutscene_map(&mut self, map: MapId) {
        self.note(format!("set_cutscene_map {:#x}", map.0));
    }
    fn set_cutscene_id(&mut self, cutscene: i32) {
        self.note(format!("set_cutscene_id {cutscene:#x}"));
    }
    fn request_cutscene_map(&mut self) {
        self.note("request_cutscene_map");
    }
    fn start_cutscene_keeping_music(&mut self, map: MapId) {
        self.note(format!("start_cutscene_keeping_music {:#x}", map.0));
    }
    fn start_phase(&mut self, _: ActorIndex, phase: i32) {
        self.note(format!("start_phase {phase}"));
        self.actor().territory.set_kind_state(phase as u32);
    }
    fn replace_progress_flag(&mut self, flag: GameFlag, value: i32) -> bool {
        self.note(format!("replace_progress_flag {:#x} {value}", flag.0));
        self.flag_was_set
    }
    fn unlock_in_frontend(&mut self, value: i32) {
        self.note(format!("unlock_in_frontend {value:#x}"));
    }
    fn return_to_frontend(&mut self) {
        self.note("return_to_frontend");
    }
    fn credits_replay(&mut self) -> bool {
        self.replay
    }
    fn warp_to(&mut self, map: MapId, exit: i32) {
        self.note(format!("warp_to {:#x} {exit}", map.0));
    }
    fn transition_active(&mut self) -> bool {
        self.transition
    }
    fn pad_words(&mut self) -> [i32; 6] {
        self.pad
    }
    fn camera_node_kind(&mut self, _: i32) -> i32 {
        self.node_kind
    }
    fn release_pod(&mut self) {
        self.note("release_pod");
    }
    fn enter_pod_with_fixed_camera(&mut self, _: ActorIndex, node: i32, flags: i32) {
        self.note(format!("enter_pod_with_fixed_camera {node} {flags:#x}"));
    }
    fn enter_pod_with_node_camera(&mut self, _: ActorIndex, node: i32, flags: i32) {
        self.note(format!("enter_pod_with_node_camera {node} {flags:#x}"));
    }
    fn open_text_bank(&mut self, kind: i32, id: i32) -> i32 {
        self.note(format!("open_text_bank {kind} {id:#x}"));
        id
    }
    fn text_line(&mut self, bank: i32, index: i32) -> Option<Vec<u8>> {
        self.note(format!("text_line {bank:#x} {index}"));
        self.lines.pop_front().unwrap_or(Some(b"x".to_vec()))
    }
    fn close_text_bank(&mut self, id: i32) {
        self.note(format!("close_text_bank {id:#x}"));
    }
    fn widescreen_enabled(&mut self) -> bool {
        false
    }
    fn save_camera(&mut self) {
        self.note("save_camera");
    }
    fn set_camera_clip(&mut self, _: f32, _: f32) {
        self.note("set_camera_clip");
    }
    fn set_camera_pose(&mut self, _: [f32; 3], _: [f32; 3]) {
        self.note("set_camera_pose");
    }
    fn rebuild_camera(&mut self) {
        self.note("rebuild_camera");
    }
    fn load_camera_perspective(&mut self, _: &mut DisplayList) {
        self.note("load_camera_perspective");
    }
    fn clear_depth_image(&mut self, _: &mut DisplayList) {
        self.note("clear_depth_image");
    }
    fn set_colour_image(&mut self, _: &mut DisplayList) {
        self.note("set_colour_image");
    }
    fn set_light_mode(&mut self, mode: i32) {
        self.note(format!("set_light_mode {mode}"));
    }
    fn load_model(&mut self, asset: i32) -> u32 {
        self.note(format!("load_model {asset:#x}"));
        1
    }
    fn draw_model(&mut self, _: &mut DisplayList, _: &Vec3, rotation: &Vec3, scale: f32, _: u32) {
        self.note(format!("draw_model {scale} {}", rotation.z));
    }
    fn set_standard_draw(&mut self, _: ActorIndex, _: &mut DisplayList) {
        self.note("set_standard_draw");
    }
    fn restore_camera(&mut self) {
        self.note("restore_camera");
    }
    fn tint_screen(&mut self, _: &mut DisplayList, alpha: i32, _: [i32; 3]) {
        self.note(format!("tint_screen {alpha}"));
    }
    fn reset_text(&mut self) {
        self.note("reset_text");
    }
    fn begin_text(&mut self, _: &mut DisplayList) {
        self.note("begin_text");
    }
    fn set_text_proportional(&mut self, value: i32) {
        self.note(format!("set_text_proportional {value}"));
    }
    fn set_text_alpha(&mut self, alpha: i32) {
        self.note(format!("set_text_alpha {alpha}"));
    }
    fn set_text_colour(&mut self, red: i32, green: i32, blue: i32) {
        self.note(format!("set_text_colour {red} {green} {blue}"));
    }
    fn set_text_scale(&mut self, scale: f32) {
        self.note(format!("set_text_scale {scale}"));
    }
    fn emit_text_colour(&mut self, _: &mut DisplayList) {
        self.note("emit_text_colour");
    }
    fn text_width(&mut self, text: &[u8]) -> i32 {
        text.len() as i32 * 8
    }
    fn draw_text(&mut self, _: &mut DisplayList, x: i32, y: i32, text: &[u8]) {
        self.note(format!(
            "draw_text {x} {y} {}",
            String::from_utf8_lossy(text)
        ));
    }
    fn end_text(&mut self, _: &mut DisplayList) {
        self.note("end_text");
    }
}

impl LunchData for World {
    fn variant_row(&mut self, variant: usize) -> LunchVariantRow {
        LunchVariantRow(self.variant_rows[variant])
    }
    fn bite_sound(&mut self, index: usize) -> BiteSound {
        BiteSound {
            frame: index as f32,
            pitch: 1.0,
            sound: 0x100 + index as i16,
            volume: 0x40,
        }
    }
    fn bite_quick_rows(&mut self) -> ([i32; 3], [i32; 4]) {
        ([1, 2, 3], [4, 5, 6, 7])
    }
    fn chew_quick_row(&mut self) -> [i32; 7] {
        [1, 2, 3, 4, 5, 6, 7]
    }
}

impl LunchServices for World {
    fn frame_delta(&mut self) -> f32 {
        self.delta
    }
    fn ending_cutscene_runs(&mut self) -> bool {
        self.ending
    }
    fn next_int_in(&mut self, lo: i32, hi: i32) -> i32 {
        self.note(format!("next_int_in {lo} {hi}"));
        self.ints.pop_front().unwrap_or(0)
    }
    fn next_float_in(&mut self, lo: f32, hi: f32) -> f32 {
        self.note(format!("next_float_in {lo} {hi}"));
        0.5
    }
    fn remove_actor(&mut self, _: ActorIndex) {
        self.note("remove_actor");
    }
    fn start_phase(&mut self, _: ActorIndex, phase: i32) {
        self.note(format!("start_phase {phase}"));
        self.actor().territory.set_kind_state(phase as u32);
    }
    fn animation_stopped(&mut self, _: ActorIndex) -> bool {
        self.stopped
    }
    fn animation_passed(&mut self, _: ActorIndex, time: f32) -> bool {
        self.passed.get(time as usize).copied().unwrap_or(false)
    }
    fn play_footsteps(&mut self, _: ActorIndex) {
        self.note("play_footsteps");
    }
    fn draw_actor_model(&mut self, _: ActorIndex) {
        self.note("draw_actor_model");
    }
    fn set_part_selector(&mut self, selector: i32, value: i32) {
        self.note(format!("set_part_selector {selector} {value}"));
    }
    fn start_bite_source(&mut self, _: &Vec3) -> SourceId {
        self.note("start_bite_source");
        SourceId(self.source)
    }
    fn set_source_sound(&mut self, source: SourceId, sound: i32) {
        self.note(format!("set_source_sound {} {sound:#x}", source.0));
    }
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32) {
        self.note(format!("set_source_pitch {} {pitch}", source.0));
    }
    fn set_source_volume(&mut self, source: SourceId, volume: i32) {
        self.note(format!("set_source_volume {} {volume:#x}", source.0));
    }
    fn play_source(&mut self, source: SourceId) {
        self.note(format!("play_source {}", source.0));
    }
    fn play_quick_sound_4(&mut self, _: ActorIndex, _: &Vec3, _: &[i32; 3], _: &[i32; 4]) {
        self.note("play_quick_sound_4");
    }
    fn play_quick_sound_3(&mut self, _: ActorIndex, _: &Vec3, _: &[i32; 7], delay: f32) {
        self.note(format!("play_quick_sound_3 {delay}"));
    }
}

fn calls(world: &World, prefix: &str) -> usize {
    world
        .log
        .iter()
        .filter(|entry| entry.starts_with(prefix))
        .count()
}

fn line(world: &mut World, index: usize) -> String {
    String::from_utf8_lossy(world.text.line(index)).into_owned()
}

#[test]
fn the_credits_descriptor_has_its_four_hooks() {
    let info = credits_entry::<World>();
    assert!(fn_addr_eq(
        info.update.expect("update"),
        credits_update::<World> as fn(&mut World, _)
    ));
    assert!(fn_addr_eq(
        info.draw.expect("draw"),
        credits_draw::<World> as fn(&mut World, _, &mut DisplayList)
    ));
    assert!(fn_addr_eq(
        info.on_remove.expect("on_remove"),
        credits_on_remove::<World> as fn(&mut World, _)
    ));
    assert!(fn_addr_eq(
        info.first_update.expect("first_update"),
        credits_first_update::<World> as fn(&mut World, _)
    ));
    assert!(info.on_message.is_none());
}

#[test]
fn the_lunch_descriptor_has_its_three_hooks() {
    let info = chompas_lunch_entry::<World>();
    assert!(fn_addr_eq(
        info.update.expect("update"),
        lunch_update::<World> as fn(&mut World, _)
    ));
    assert!(fn_addr_eq(
        info.first_update.expect("first_update"),
        lunch_first_update::<World> as fn(&mut World, _)
    ));
    assert!(info.on_message.is_some());
    assert!(info.draw.is_none() && info.on_remove.is_none());
}

#[test]
fn the_shot_lists_end_at_the_bands() {
    let mut world = World::new();
    for (mode, last) in [(CreditsMode::CREDITS, 0x16), (CreditsMode::PARADE, 0x51)] {
        world.cutscenes.credits.mode = mode;
        world.cutscenes.credits.shot = last - 1;
        assert!(!last_shot_done(&mut world));
        world.cutscenes.credits.shot = last;
        assert!(last_shot_done(&mut world));
    }
}

#[test]
fn the_shot_tables_follow_the_list() {
    let mut world = World::new();
    world.cutscenes.credits.mode = CreditsMode::CREDITS;
    assert_eq!(shot_map(&mut world, 3), MapId(0x103));
    assert_eq!(shot_camera_node(&mut world, 3), 0x23);
    world.cutscenes.credits.mode = CreditsMode::PARADE;
    assert_eq!(shot_map(&mut world, 3), MapId(0x203));
    assert_eq!(parade_camera_node(&mut world), 0x40);
    world.cutscenes.credits.mode = CreditsMode::CREDITS;
    assert_eq!(parade_camera_node(&mut world), -1);
}

#[test]
fn the_lists_follow_each_other_by_the_start() {
    for (start, lists) in [
        (CreditsStart::CREDITS_ONLY, vec![CreditsMode::CREDITS]),
        (CreditsStart::PARADE_ONLY, vec![CreditsMode::PARADE]),
        (
            CreditsStart::BOTH,
            vec![CreditsMode::CREDITS, CreditsMode::PARADE],
        ),
    ] {
        let mut world = World::new();
        world.cutscenes.credits.start = start;
        for list in lists {
            next_credits_mode(&mut world);
            assert_eq!(world.cutscenes.credits.mode, list);
            assert_eq!(world.cutscenes.credits.shot, 0);
        }
        assert_eq!(calls(&world, "end_cutscene"), 0);
        next_credits_mode(&mut world);
        assert_eq!(calls(&world, "end_cutscene"), 1);
        assert_eq!(
            calls(&world, "unlock_in_frontend 0x85"),
            if start == CreditsStart::PARADE_ONLY {
                2
            } else {
                0
            }
        );
    }
}

#[test]
fn the_start_runs_the_directors_calls_in_order() {
    let mut world = World::new();
    start_credits(&mut world, 0x102);
    assert_eq!(world.cutscenes.credits.start, CreditsStart::BOTH);
    assert_eq!(world.cutscenes.credits.mode, CreditsMode::CREDITS);
    assert_eq!(
        world.log,
        [
            "set_progress_flag 0x650",
            "reset_cutscene_director",
            "set_cutscene_map 0xff",
            "set_cutscene_id 0x8c",
            "request_cutscene_map"
        ]
    );
}

#[test]
fn the_first_shot_shows_the_logo_and_the_others_fade_in() {
    let mut world = World::new();
    world.cutscenes.credits.mode = CreditsMode::CREDITS;
    world.node_kind = 2;
    begin_shot(&mut world, ACTOR);
    assert_eq!(world.actor().territory.kind_state(), 2);
    assert!(
        world.actor().lifecycle.0 & (1 << 19) != 0,
        "the fill is off"
    );
    assert_eq!(CreditsLocal::of(world.actor()).hold_timer, 1.0);
    assert_eq!(calls(&world, "enter_pod_with_fixed_camera 32 0x814"), 1);
    world.log.clear();
    world.cutscenes.credits.shot = 1;
    world.node_kind = 5;
    world.lines = VecDeque::from([
        Some(b"A".to_vec()),
        Some(b"B".to_vec()),
        Some(b"C".to_vec()),
    ]);
    begin_shot(&mut world, ACTOR);
    assert_eq!(world.actor().territory.kind_state(), 3);
    assert_eq!(world.actor().timer, 0.75);
    assert_eq!(calls(&world, "enter_pod_with_node_camera 33 0x834"), 1);
}

#[test]
fn a_node_of_another_kind_enters_no_pod() {
    let mut world = World::new();
    world.node_kind = 3;
    start_shot_camera(&mut world, ACTOR, 4);
    assert_eq!(calls(&world, "enter_pod"), 0);
    for kind in [5, 6, 8] {
        world.node_kind = kind;
        start_shot_camera(&mut world, ACTOR, 4);
    }
    assert_eq!(calls(&world, "enter_pod_with_node_camera"), 3);
}

#[test]
fn the_credits_text_loads_titles_then_three_roles() {
    let mut world = World::new();
    world.cutscenes.credits.mode = CreditsMode::CREDITS;
    world.cutscenes.credits.shot = 4;
    world.lines = (b'a'..=b'e').map(|byte| Some(vec![byte])).collect();
    load_shot_text(&mut world, ACTOR);
    assert_eq!(
        world.log,
        [
            "open_text_bank 0 0x1b6b",
            "text_line 0x1b6b 0",
            "text_line 0x1b6b 1",
            "close_text_bank 0x1b6b",
            "open_text_bank 0 0x1b73",
            "text_line 0x1b73 0",
            "text_line 0x1b73 1",
            "text_line 0x1b73 2",
            "close_text_bank 0x1b73",
        ]
    );
    let all: Vec<String> = (0..5).map(|k| line(&mut world, k)).collect();
    assert_eq!(all, ["a", "b", "c", "d", "e"]);
}

#[test]
fn a_negative_title_gives_two_empty_lines_and_a_missing_role_line_an_empty_one() {
    let mut world = World::new();
    world.cutscenes.credits.mode = CreditsMode::CREDITS;
    world.title = -1;
    world.text.copy_into(0, b"old");
    world.text.copy_into(3, b"old");
    world.lines = VecDeque::from([Some(b"r".to_vec()), None, Some(b"t".to_vec())]);
    load_shot_text(&mut world, ACTOR);
    let all: Vec<String> = (0..5).map(|k| line(&mut world, k)).collect();
    assert_eq!(all, ["", "", "r", "", "t"]);
}

#[test]
fn the_parade_text_takes_its_name_from_the_names_bank() {
    let mut world = World::new();
    world.cutscenes.credits.mode = CreditsMode::PARADE;
    world.parade = ParadeText {
        title: 1,
        name_bank: 2,
        name_entry: 5,
    };
    world.lines = VecDeque::from([
        Some(b"T0".to_vec()),
        Some(b"T1".to_vec()),
        Some(b"Name".to_vec()),
    ]);
    load_shot_text(&mut world, ACTOR);
    assert_eq!(calls(&world, "open_text_bank 0 0x1b87"), 1);
    assert_eq!(calls(&world, "text_line 0x1b8a 5"), 1);
    let all: Vec<String> = (0..3).map(|k| line(&mut world, k)).collect();
    assert_eq!(all, ["T0", "T1", "Name"]);
}

#[test]
#[should_panic(expected = "credits parade name missing from its text bank")]
fn a_parade_name_the_bank_does_not_have_is_the_originals_crash() {
    let mut world = World::new();
    world.cutscenes.credits.mode = CreditsMode::PARADE;
    world.lines = VecDeque::from([None]);
    load_shot_text(&mut world, ACTOR);
}

#[test]
#[should_panic(expected = "credits text line overflow")]
fn a_string_of_the_whole_line_overflows_it() {
    let mut world = World::new();
    world.cutscenes.credits.mode = CreditsMode::CREDITS;
    world.lines = VecDeque::from([Some(vec![b'x'; LINE_SIZE])]);
    load_shot_text(&mut world, ACTOR);
}

#[test]
fn a_string_of_the_longest_length_fits() {
    let mut text = CreditsText::default();
    text.copy_into(1, &[b'y'; LINE_SIZE - 1]);
    assert_eq!(text.length(1), LINE_SIZE - 1);
    assert_eq!(text.line(0), b"");
}

#[test]
fn the_fade_in_counts_down_and_sets_the_alpha() {
    let mut world = World::new();
    world.set_phase(CreditsPhase::FADE_IN);
    world.actor().timer = 0.75;
    credits_update(&mut world, ACTOR);
    assert_eq!(world.actor().timer, 0.5);
    assert_eq!(world.actor().ids.kind_value(), 85);
    world.actor().timer = 0.0;
    credits_update(&mut world, ACTOR);
    assert_eq!(world.actor().territory.kind_state(), 4);
    assert_eq!(world.actor().ids.kind_value(), 0xFF);
    assert_eq!(world.actor().timer, 7.0);
}

#[test]
fn the_long_shot_map_shows_longer() {
    let mut world = World::new();
    world.map = 0x116;
    set_credits_phase(&mut world, ACTOR, CreditsPhase::SHOW);
    assert_eq!(world.actor().timer, 10.0);
    assert!(world.actor().lifecycle.0 & (1 << 19) == 0);
}

#[test]
fn the_show_runs_out_into_the_fade_out_and_the_next_shot() {
    let mut world = World::new();
    world.cutscenes.credits.mode = CreditsMode::CREDITS;
    world.set_phase(CreditsPhase::SHOW);
    world.actor().timer = 0.1;
    credits_update(&mut world, ACTOR);
    assert_eq!(world.actor().timer, -0.15);
    credits_update(&mut world, ACTOR);
    assert_eq!(world.actor().territory.kind_state(), 5);
    assert_eq!(world.actor().timer, 0.75);
    world.actor().timer = 0.0;
    world.map = 0x100;
    credits_update(&mut world, ACTOR);
    assert_eq!(world.cutscenes.credits.shot, 1, "the next shot began");
    assert_eq!(world.actor().ids.kind_value(), 0);
    assert_eq!(calls(&world, "release_pod"), 1);
}

#[test]
fn the_next_shot_in_another_map_starts_a_cutscene_that_keeps_the_music() {
    let mut world = World::new();
    world.cutscenes.credits.mode = CreditsMode::CREDITS;
    world.map = 0x99;
    next_shot(&mut world, ACTOR);
    assert_eq!(world.cutscenes.credits.shot, 1);
    assert_eq!(world.log, ["start_cutscene_keeping_music 0x100"]);
}

#[test]
fn the_last_shot_goes_on_to_the_next_list() {
    let mut world = World::new();
    world.cutscenes.credits.mode = CreditsMode::CREDITS;
    world.cutscenes.credits.shot = 0x16;
    world.cutscenes.credits.start = CreditsStart::BOTH;
    next_shot(&mut world, ACTOR);
    assert_eq!(world.cutscenes.credits.mode, CreditsMode::PARADE);
    assert_eq!(world.cutscenes.credits.shot, 0);
}

#[test]
fn the_pad_skips_only_in_the_text_phases() {
    for (phase, skips) in [
        (2, false),
        (3, true),
        (4, true),
        (5, true),
        (6, false),
        (7, false),
    ] {
        let mut world = World::new();
        world.set_phase(CreditsPhase(phase));
        world.pad[1] = 1;
        credits_update(&mut world, ACTOR);
        assert_eq!(
            calls(&world, "end_cutscene"),
            usize::from(skips),
            "phase {phase}"
        );
    }
}

#[test]
fn the_logo_holds_a_second_then_fades_in_the_text() {
    let mut world = World::new();
    world.cutscenes.credits.mode = CreditsMode::CREDITS;
    set_credits_phase(&mut world, ACTOR, CreditsPhase::LOGO);
    for _ in 0..4 {
        credits_update(&mut world, ACTOR);
    }
    assert_eq!(world.actor().territory.kind_state(), 2);
    credits_update(&mut world, ACTOR);
    assert_eq!(world.actor().territory.kind_state(), 3);
}

#[test]
fn the_first_update_in_an_end_map_waits_or_chains_by_the_flag() {
    for (was_set, phase) in [(true, 6), (false, 7)] {
        let mut world = World::new();
        world.map = 0x19C;
        world.flag_was_set = was_set;
        world.actor().presentation.0 = 0xFFFF_FFFF;
        credits_first_update(&mut world, ACTOR);
        assert_eq!(world.actor().territory.kind_state(), phase);
        assert_eq!(
            world.actor().presentation.0,
            0xFFFF_3FFF,
            "bits 15 and 14 are cleared"
        );
        assert_eq!(calls(&world, "replace_progress_flag 0x650 0"), 1);
    }
}

#[test]
fn the_chain_starts_the_next_run_or_exits() {
    let mut world = World::new();
    world.set_phase(CreditsPhase::CHAIN);
    world.map = 0x19D;
    world.transition = true;
    credits_update(&mut world, ACTOR);
    assert!(world.log.is_empty(), "a running transition waits");
    world.transition = false;
    credits_update(&mut world, ACTOR);
    assert_eq!(world.cutscenes.credits.start, CreditsStart::PARADE_ONLY);
    world.log.clear();
    world.flag_was_set = true;
    world.map = 0x19C;
    credits_update(&mut world, ACTOR);
    assert_eq!(calls(&world, "warp_to 0x194 0"), 1);
    world.map = 0x55;
    world.log.clear();
    credits_update(&mut world, ACTOR);
    assert!(world.log.is_empty(), "other maps do nothing");
}

#[test]
fn the_exit_returns_to_the_front_end_on_a_replay() {
    let mut world = World::new();
    world.map = 0x19C;
    world.replay = true;
    exit_credits(&mut world);
    assert_eq!(world.log, ["return_to_frontend"]);
    world.map = 0x100;
    world.log.clear();
    exit_credits(&mut world);
    assert!(world.log.is_empty());
}

#[test]
fn the_logo_turns_with_the_hold() {
    let mut world = World::new();
    world.set_phase(CreditsPhase::LOGO);
    CreditsLocal { hold_timer: 0.25 }.store(world.actor());
    let mut list = DisplayList::default();
    draw_logo(&mut world, ACTOR, &mut list);
    assert_eq!(world.cutscenes.credits_logo.0.z, 0.25 * 360.0);
    assert_eq!(calls(&world, "draw_model 0.25"), 1);
    world.log.clear();
    world.set_phase(CreditsPhase::SHOW);
    draw_logo(&mut world, ACTOR, &mut list);
    assert_eq!(calls(&world, "draw_model"), 0, "no logo in the text phases");
    assert_eq!(
        world.log.last().map(String::as_str),
        Some("load_camera_perspective")
    );
}

#[test]
fn the_text_is_centred_with_a_shadow() {
    let mut world = World::new();
    let mut list = DisplayList::default();
    draw_centred_text(&mut world, &mut list, 100, b"abcd", 200);
    let drawn: Vec<&String> = world
        .log
        .iter()
        .filter(|e| e.starts_with("draw_text"))
        .collect();
    assert_eq!(drawn.len(), 2);
    assert_eq!(
        drawn[0], "draw_text 137 101 abcd",
        "the shadow is one pixel right and below"
    );
    assert_eq!(drawn[1], "draw_text 136 101 abcd");
}

#[test]
fn the_fill_follows_the_inverse_alpha() {
    let mut world = World::new();
    let mut list = DisplayList::default();
    world.set_phase(CreditsPhase::SHOW);
    world.actor().ids.set_kind_value(0x30);
    credits_draw(&mut world, ACTOR, &mut list);
    let tint: Vec<&String> = world
        .log
        .iter()
        .filter(|e| e.starts_with("tint_screen"))
        .collect();
    assert_eq!(tint.len(), 1);
}

// ----------------------------------------------------------------------------------------------- the lunch

#[test]
fn the_lunch_is_removed_unless_the_ending_runs() {
    let mut world = World::new();
    world.ints = VecDeque::from([2]);
    lunch_first_update(&mut world, ACTOR);
    assert_eq!(calls(&world, "remove_actor"), 0);
    assert_eq!(world.actor().timer, 8.0);
    assert_eq!(world.actor().ids.kind_value(), 2);
    world.ending = false;
    lunch_first_update(&mut world, ACTOR);
    assert_eq!(calls(&world, "remove_actor"), 1);
}

#[test]
fn the_bites_end_with_the_timer_and_the_chewing_with_the_animation() {
    let mut world = World::new();
    world.set_phase(CreditsPhase(1));
    world.actor().timer = 0.3;
    lunch_update(&mut world, ACTOR);
    assert_eq!(calls(&world, "start_phase"), 0);
    lunch_update(&mut world, ACTOR);
    assert_eq!(world.actor().territory.kind_state(), 2);
    world.log.clear();
    lunch_update(&mut world, ACTOR);
    assert_eq!(calls(&world, "play_quick_sound_3 0"), 1);
    world.stopped = true;
    lunch_update(&mut world, ACTOR);
    assert_eq!(world.actor().territory.kind_state(), 3);
    world.log.clear();
    lunch_update(&mut world, ACTOR);
    assert_eq!(world.log, ["play_footsteps"]);
}

#[test]
fn the_first_passed_bite_frame_plays_its_sound() {
    let mut world = World::new();
    world.passed = [false, true, true, false];
    world.actor().ids.set_kind_value(1);
    play_bite_sounds(&mut world, ACTOR);
    assert_eq!(world.actor().loop_sound, Some(SourceId(7)));
    let sounds: Vec<&str> = world
        .log
        .iter()
        .map(String::as_str)
        .filter(|e| !e.starts_with("next_float_in"))
        .collect();
    assert_eq!(
        sounds,
        [
            "start_bite_source",
            "set_source_sound 7 0x101",
            "set_source_pitch 7 1.5",
            "set_source_volume 7 0x40",
            "play_source 7"
        ]
    );
}

#[test]
fn the_first_variant_adds_the_quick_bite_sound_and_a_made_source_is_kept() {
    let mut world = World::new();
    world.actor().loop_sound = Some(SourceId(3));
    play_bite_sounds(&mut world, ACTOR);
    assert_eq!(world.log, ["play_quick_sound_4"]);
}

#[test]
fn a_source_of_number_none_stays_none() {
    let mut world = World::new();
    world.source = SourceId::NONE.0;
    world.actor().ids.set_kind_value(2);
    play_bite_sounds(&mut world, ACTOR);
    assert_eq!(world.actor().loop_sound, None);
}

#[test]
fn the_variant_sets_the_part_selectors() {
    let mut world = World::new();
    world.actor().ids.set_kind_value(1);
    apply_variant(&mut world, ACTOR);
    assert_eq!(world.log[0], "draw_actor_model");
    assert_eq!(world.log.len(), 6);
    assert!(world.log[1..4].iter().any(|e| e.ends_with(" 7")) && world.log[5].ends_with(" 10"));
}

#[test]
fn the_messages_of_the_lunch() {
    let mut world = World::new();
    assert!(lunch_on_message(&mut world, ACTOR, Message(0x1F), 0));
    assert_eq!(calls(&world, "draw_actor_model"), 1);
    assert!(lunch_on_message(&mut world, ACTOR, Message(0xBC), 0));
    assert_eq!(calls(&world, "remove_actor"), 1);
    assert!(!lunch_on_message(&mut world, ACTOR, Message(0x20), 0));
}

#[test]
fn the_chew_sound_has_no_delay() {
    let mut world = World::new();
    play_chew_sound(&mut world, ACTOR);
    assert_eq!(world.log, ["play_quick_sound_3 0"]);
}

#[test]
fn the_lunch_descriptors_message_hook_answers_one_for_a_handled_message() {
    let info = chompas_lunch_entry::<World>();
    let hook = info.on_message.expect("on_message");
    let mut world = World::new();
    assert_eq!(hook(&mut world, ACTOR, Message(0x1F), 0), 1);
    assert_eq!(hook(&mut world, ACTOR, Message(0xBC), 0), 1);
    assert_eq!(hook(&mut world, ACTOR, Message(0x20), 0), 0);
}
