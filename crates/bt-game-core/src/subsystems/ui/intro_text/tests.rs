//! Unit tests of the intro text: the line cutting, the layouts, the state machine, the draw, the spawn and the
//! lookups, over a logging world with made-up tables.

use super::*;
use crate::actors::framework::array::Actors;
use crate::actors::framework::kind::KindRef;
use crate::actors::framework::world::Framework;
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable, TWO_PI};

const ACTOR: ActorIndex = ActorIndex(0);

/// Installs a computed sine table (the easing reads it); the same table every time.
fn install_sine_table() {
    let words: Vec<u32> = (0..SINE_TABLE_LEN)
        .map(|k| {
            match k {
                0 | 1024 => Some(0.0),
                512 => Some(1.0),
                1536 => Some(-1.0),
                _ => None,
            }
            .unwrap_or_else(|| (k as f32 * TWO_PI / SINE_TABLE_LEN as f32).sin())
            .to_bits()
        })
        .collect();
    SineTable::from_words(&words).expect("2048 words").install();
}

struct World {
    framework: Framework,
    time: FrameTime,
    tables: IntroTextTables,
    map: MapId,
    special: bool,
    transition: bool,
    view: bool,
    fade: i32,
    flag_old: bool,
    string: Vec<u8>,
    log: Vec<String>,
}

fn timing(fade_in: f32, hold: f32, fade_out: f32, line_height: i32) -> IntroTiming {
    IntroTiming {
        fade_in,
        hold,
        fade_out,
        line_height,
    }
}

impl World {
    fn new() -> World {
        install_sine_table();
        let framework = Framework {
            actors: Actors::from_actors(vec![Actor::default()]),
            ..Framework::default()
        };
        World {
            framework,
            time: FrameTime::from_parts(0.5, 0),
            tables: IntroTextTables {
                records: vec![
                    IntroTextRecord {
                        map: MapId(7),
                        strings: 11,
                        index: 3,
                    },
                    IntroTextRecord {
                        map: MapId(7),
                        strings: 99,
                        index: 9,
                    },
                    IntroTextRecord {
                        map: MapId(8),
                        strings: 12,
                        index: 4,
                    },
                ],
                excluded: vec![MapId(8)],
                timings: vec![
                    timing(2.0, 3.0, 4.0, 20),
                    timing(1.0, 1.0, 1.0, 10),
                    timing(5.0, 6.0, 7.0, 30),
                ],
            },
            map: MapId(7),
            special: false,
            transition: false,
            view: true,
            fade: 77,
            flag_old: false,
            string: Vec::new(),
            log: Vec::new(),
        }
    }

    fn with_string(text: &[u8]) -> World {
        let mut world = World::new();
        let actor = world.framework.actors.get_mut(ACTOR);
        actor.local_data_or_new(0, text.len() as u32 + 1).unwrap()[..text.len()]
            .copy_from_slice(text);
        actor.local_data_or_new(1, LINES_SIZE).unwrap();
        world
    }

    fn lines(&self) -> IntroTextLines {
        lines_of(self.framework.actors.get(ACTOR))
    }

    fn set_lines(&mut self, lines: &IntroTextLines) {
        store_lines(self.framework.actors.get_mut(ACTOR), lines);
    }

    fn string_of_block(&self) -> Vec<u8> {
        self.framework
            .actors
            .get(ACTOR)
            .local_data(0)
            .unwrap()
            .to_vec()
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
        unreachable!("the tests make no kind")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("the tests make no kind")
    }
}

impl IntroTextData for World {
    fn intro_tables(&self) -> &IntroTextTables {
        &self.tables
    }
}

impl IntroTextServices for World {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn current_map(&mut self) -> MapId {
        self.map
    }
    fn set_flag(&mut self, flag: GameFlag) {
        self.log.push(format!("set({:#x})", flag.0));
    }
    fn clear_flag(&mut self, flag: GameFlag) {
        self.log.push(format!("clear({:#x})", flag.0));
    }
    fn replace_flag(&mut self, flag: GameFlag, value: i32) -> bool {
        self.log.push(format!("replace({:#x}, {value})", flag.0));
        self.flag_old
    }
    fn special_sequence_active(&mut self) -> bool {
        self.special
    }
    fn defer_intro_text(&mut self, words: IntroTextWords) {
        self.log.push(format!("defer({words:?})"));
    }
    fn spawn_at(&mut self, kind: ActorId, position: &Vec3, yaw: i32) -> Option<ActorIndex> {
        self.log.push(format!(
            "spawn({:#x}, {}, {}, {}, {yaw})",
            kind.0, position.x, position.y, position.z
        ));
        let actor = self.framework.actors.get_mut(ACTOR);
        actor.local_data_or_new(1, LINES_SIZE);
        Some(ACTOR)
    }
    fn acquire_strings(&mut self, strings: i32) -> IntroStrings {
        self.log.push(format!("acquire({strings})"));
        IntroStrings(5)
    }
    fn string_at(&mut self, table: IntroStrings, index: i32) -> Vec<u8> {
        self.log.push(format!("string({}, {index})", table.0));
        self.string.clone()
    }
    fn release_strings(&mut self, strings: i32) {
        self.log.push(format!("release({strings})"));
    }
    fn resize_text_block(&mut self, actor: ActorIndex, size: u32) {
        self.log.push(format!("resize({size})"));
        self.framework
            .actors
            .get_mut(actor)
            .resize_local_data(0, size);
    }
    fn remove_actor(&mut self, actor: ActorIndex) {
        self.log.push("remove".into());
        self.framework
            .actors
            .get_mut(actor)
            .lifecycle
            .set_pending_delete(true);
    }
    fn start_state(&mut self, actor: ActorIndex, state: i32) {
        self.log.push(format!("state({state})"));
        self.framework
            .actors
            .get_mut(actor)
            .territory
            .set_kind_state(state as u32);
    }
    fn transition_running(&mut self) -> bool {
        self.transition
    }
    fn set_fade(&mut self, _: ActorIndex, alpha: i32) {
        self.log.push(format!("fade({alpha})"));
    }
    fn fade_alpha(&mut self, _: ActorIndex) -> i32 {
        self.fade
    }
    fn game_view_shown(&mut self) -> bool {
        self.view
    }
    fn kern_begin(&mut self) {
        self.log.push("begin".into());
    }
    fn set_text_alpha(&mut self, alpha: i32) {
        self.log.push(format!("alpha({alpha})"));
    }
    fn set_text_font(&mut self, font: i32) {
        self.log.push(format!("font({font:#x})"));
    }
    fn kern_scale(&mut self, scale: f32) {
        self.log.push(format!("scale({scale})"));
    }
    fn kern_line(&mut self, _: &mut DisplayList, y: i32, text_offset: usize) {
        self.log.push(format!("line({y}, {text_offset})"));
    }
}

fn state_of(world: &World) -> i32 {
    world.framework.actors.get(ACTOR).territory.kind_state() as i32
}

#[test]
fn the_descriptor_holds_the_id_the_hooks_and_the_block_size() {
    let info = kind::<World>();
    assert_eq!(info.actor_id, ActorId(0x3B0));
    assert_eq!(info.local_data_sizes, [0, 0x40]);
    assert!(std::ptr::fn_addr_eq(
        info.update.unwrap(),
        update::<World> as ActorHook<World>
    ));
    assert!(std::ptr::fn_addr_eq(
        info.on_remove.unwrap(),
        on_remove::<World> as ActorHook<World>
    ));
    assert!(std::ptr::fn_addr_eq(
        info.first_update.unwrap(),
        first_update::<World> as ActorHook<World>
    ));
    assert!(std::ptr::fn_addr_eq(
        info.draw.unwrap(),
        draw::<World> as DrawHook<World>
    ));
}

#[test]
fn the_first_update_cuts_lines_and_removes_hashes() {
    let mut world = World::with_string(b"ab\n#cd\nef");
    first_update(&mut world, ACTOR);
    assert_eq!(&world.string_of_block()[..8], b"ab\0cd\0ef");
    let lines = world.lines();
    assert_eq!(lines.count, 3);
    let starts: Vec<i16> = lines.lines[..3].iter().map(|l| l.start).collect();
    assert_eq!(starts, [0, 3, 6]);
    let fonts: Vec<IntroFont> = lines.lines[..3].iter().map(|l| l.font).collect();
    assert_eq!(fonts, [TITLE_FONT, SMALL_FONT, TITLE_FONT]);
    assert_eq!(world.log, ["set(0x6ad)"]);
}

#[test]
fn a_hash_on_the_first_line_marks_it_small() {
    let mut world = World::with_string(b"#x");
    first_update(&mut world, ACTOR);
    assert_eq!(world.lines().count, 1);
    assert_eq!(world.lines().lines[0].font, SMALL_FONT);
    assert_eq!(&world.string_of_block()[..2], b"x\0");
}

#[test]
fn the_cutting_stops_at_nine_lines() {
    let mut world = World::with_string(b"1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11");
    first_update(&mut world, ACTOR);
    assert_eq!(world.lines().count, 9);
}

#[test]
fn removal_clears_the_flag() {
    let mut world = World::new();
    on_remove(&mut world, ACTOR);
    assert_eq!(world.log, ["clear(0x6ad)"]);
}

#[test]
fn the_first_line_of_each_placement() {
    assert_eq!(
        first_line_y(IntroPlacement::LowCentre, 2, 20),
        (228 - 40) / 2 + 50
    );
    assert_eq!(
        first_line_y(IntroPlacement::UpperHalf, 2, 20),
        (114 - 40) / 2
    );
    assert_eq!(first_line_y(IntroPlacement::Centre, 2, 20), (228 - 40) / 2);
    // Odd rows shift right toward minus infinity.
    assert_eq!(
        first_line_y(IntroPlacement::UpperHalf, 7, 20),
        (114 - 140) >> 1
    );
}

#[test]
fn the_layout_state_places_the_lines_and_waits_for_the_transition() {
    let mut world = World::with_string(b"a");
    let mut lines = IntroTextLines {
        count: 3,
        placement: 2,
        timing: 0,
        ..Default::default()
    };
    lines.lines[0].start = 0;
    world.set_lines(&lines);
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(1);
    update(&mut world, ACTOR);
    let ys: Vec<i16> = world.lines().lines[..3].iter().map(|l| l.y).collect();
    assert_eq!(ys, [84, 104, 124]);
    assert_eq!(state_of(&world), 2);
    assert_eq!(world.log, ["state(2)", "fade(0)", "set(0x6ad)"]);
}

#[test]
fn a_placement_beyond_the_styles_panics() {
    let mut world = World::with_string(b"a");
    world.set_lines(&IntroTextLines {
        count: 1,
        placement: 3,
        ..Default::default()
    });
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(1);
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| update(&mut world, ACTOR)));
    assert!(result.is_err());
}

#[test]
fn a_timing_beyond_the_rows_panics() {
    let mut world = World::with_string(b"a");
    world.set_lines(&IntroTextLines {
        timing: 3,
        ..Default::default()
    });
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| update(&mut world, ACTOR)));
    assert!(result.is_err());
}

#[test]
fn state_two_waits_while_the_transition_runs() {
    let mut world = World::with_string(b"a");
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(2);
    world.transition = true;
    update(&mut world, ACTOR);
    assert_eq!(world.log, ["set(0x6ad)"]);
    world.transition = false;
    world.log.clear();
    update(&mut world, ACTOR);
    assert_eq!(world.log, ["set(0x6ad)", "state(3)"]);
    assert_eq!(world.framework.actors.get(ACTOR).timer, 2.0);
}

#[test]
fn the_fade_in_eases_the_alpha_and_enters_the_hold_when_done() {
    let mut world = World::with_string(b"a");
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(3);
    world.framework.actors.get_mut(ACTOR).timer = 1.5;
    update(&mut world, ACTOR);
    // The timer counted down by the frame's step before the easing.
    let timer = world.framework.actors.get(ACTOR).timer;
    assert_eq!(timer, 1.0);
    let expected = truncate_to_i32(remap_cosine_eased(1.0, 0.0, 2.0, 255.0, 0.0));
    assert_eq!(
        world.log,
        ["set(0x6ad)".to_string(), format!("fade({expected})")]
    );
    world.log.clear();
    world.framework.actors.get_mut(ACTOR).timer = 0.25;
    update(&mut world, ACTOR);
    assert_eq!(state_of(&world), 4);
    assert_eq!(world.framework.actors.get(ACTOR).timer, 3.0);
}

#[test]
fn the_hold_ends_in_the_fade_out_which_clears_the_flag() {
    let mut world = World::with_string(b"a");
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(4);
    world.framework.actors.get_mut(ACTOR).timer = 1.0;
    update(&mut world, ACTOR);
    assert_eq!(world.log, ["set(0x6ad)"]);
    world.log.clear();
    world.framework.actors.get_mut(ACTOR).timer = 0.25;
    update(&mut world, ACTOR);
    assert_eq!(world.log, ["set(0x6ad)", "state(5)", "clear(0x6ad)"]);
    assert_eq!(world.framework.actors.get(ACTOR).timer, 4.0);
}

#[test]
fn the_fade_out_removes_the_card_when_done() {
    let mut world = World::with_string(b"a");
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(5);
    world.framework.actors.get_mut(ACTOR).timer = 2.0;
    update(&mut world, ACTOR);
    assert!(!world.framework.actors.get(ACTOR).lifecycle.pending_delete());
    assert!(world.log.iter().all(|entry| entry.starts_with("fade")));
    world.framework.actors.get_mut(ACTOR).timer = 0.25;
    update(&mut world, ACTOR);
    assert!(world.framework.actors.get(ACTOR).lifecycle.pending_delete());
}

#[test]
fn the_draw_shows_every_line_from_the_fade_in_on() {
    let mut world = World::with_string(b"x");
    let mut lines = IntroTextLines {
        count: 2,
        ..Default::default()
    };
    lines.lines[0] = IntroLine {
        y: 30,
        start: 0,
        font: TITLE_FONT,
    };
    lines.lines[1] = IntroLine {
        y: 50,
        start: 1,
        font: SMALL_FONT,
    };
    world.set_lines(&lines);
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(3);
    draw(&mut world, ACTOR, &mut DisplayList::default());
    assert_eq!(
        world.log,
        [
            "begin",
            "alpha(77)",
            "font(0xc26)",
            "scale(1)",
            "line(30, 0)",
            "font(0xc25)",
            "scale(0.75)",
            "line(50, 1)"
        ]
    );
}

#[test]
fn the_draw_does_nothing_before_the_fade_in_or_outside_the_game_view() {
    let mut world = World::with_string(b"x");
    world.set_lines(&IntroTextLines {
        count: 1,
        ..Default::default()
    });
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(2);
    draw(&mut world, ACTOR, &mut DisplayList::default());
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(3);
    world.view = false;
    draw(&mut world, ACTOR, &mut DisplayList::default());
    assert!(world.log.is_empty());
}

#[test]
fn the_show_function_queues_the_four_words_unless_a_sequence_runs() {
    let mut world = World::new();
    show_intro_text(&mut world, 5, -2, 1, IntroPlacement::Centre);
    assert_eq!(
        world.log,
        [format!(
            "defer({:?})",
            IntroTextWords {
                strings: 5,
                index: -2i16 as u32,
                placement: 2,
                timing: 1
            }
        )]
    );
    world.log.clear();
    world.special = true;
    show_intro_text(&mut world, 5, 2, 1, IntroPlacement::Centre);
    assert!(world.log.is_empty());
}

#[test]
fn the_map_card_takes_the_first_record_and_obeys_the_exclusion() {
    let mut world = World::new();
    assert!(show_map_intro_text(&mut world, false));
    assert_eq!(
        world.log,
        [format!(
            "defer({:?})",
            IntroTextWords {
                strings: 11,
                index: 3,
                placement: 0,
                timing: 0
            }
        )]
    );
    world.log.clear();
    world.map = MapId(8);
    assert!(!show_map_intro_text(&mut world, false));
    assert!(show_map_intro_text(&mut world, true));
    world.map = MapId(1);
    assert!(!show_map_intro_text(&mut world, true));
}

#[test]
fn the_lookup_takes_a_given_map_or_the_current_one() {
    let mut world = World::new();
    let (record, allowed) = intro_text_for_map(&mut world, None).unwrap();
    assert_eq!((record.strings, allowed), (11, true));
    let (record, allowed) = intro_text_for_map(&mut world, Some(MapId(8))).unwrap();
    assert_eq!((record.strings, allowed), (12, false));
    assert!(intro_text_for_map(&mut world, Some(MapId(2))).is_none());
}

#[test]
fn the_spawn_copies_the_string_and_stores_the_style() {
    let mut world = World::new();
    world.string = b"hello".to_vec();
    spawn_intro_text(
        &mut world,
        IntroTextWords {
            strings: 4,
            index: 2,
            placement: 1,
            timing: 2,
        },
    );
    assert_eq!(
        world.log,
        [
            "spawn(0x3b0, 0, 0, 0, 0)",
            "acquire(4)",
            "string(5, 2)",
            "resize(6)",
            "release(4)"
        ]
    );
    assert_eq!(&world.string_of_block()[..6], b"hello\0");
    assert_eq!((world.lines().placement, world.lines().timing), (1, 2));
}

#[test]
fn the_flag_functions_set_and_replace() {
    let mut world = World::new();
    disable_intro_texts(&mut world);
    world.flag_old = true;
    assert!(intro_texts_disabled(&mut world));
    assert_eq!(world.log, ["set(0x6cb)", "replace(0x6cb, 0)"]);
}

#[test]
fn the_placement_bytes_round_trip_and_a_fourth_panics() {
    for raw in 0..3 {
        assert_eq!(IntroPlacement::from_raw(raw).raw(), raw);
    }
    assert!(std::panic::catch_unwind(|| IntroPlacement::from_raw(3)).is_err());
}

#[test]
fn block_one_round_trips() {
    let mut lines = IntroTextLines {
        count: 4,
        placement: 1,
        timing: 2,
        ..Default::default()
    };
    lines.lines[9] = IntroLine {
        y: -3,
        start: 17,
        font: SMALL_FONT,
    };
    let mut bytes = [0u8; 0x40];
    lines.write_to(&mut bytes);
    assert_eq!(IntroTextLines::from_bytes(&bytes), lines);
}

#[test]
fn a_negative_line_count_lays_out_and_draws_no_line() {
    let mut world = World::with_string(b"x");
    world.set_lines(&IntroTextLines {
        count: -1,
        ..Default::default()
    });
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(1);
    update(&mut world, ACTOR);
    assert!(world.lines().lines.iter().all(|line| line.y == 0));
    world.log.clear();
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(3);
    draw(&mut world, ACTOR, &mut DisplayList::default());
    assert_eq!(world.log, ["begin", "alpha(77)"]);
}
