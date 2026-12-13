//! Unit tests of the intro ticker: a world that logs its services by name and answers them from fields. The tables
//! are made up for the tests (none of the ROM's rows).

use super::*;
use crate::actors::framework::array::Actors;
use crate::actors::framework::kind::{ActorId, KindRef};
use crate::actors::framework::world::Framework;
use std::ptr::fn_addr_eq;

const ACTOR: ActorIndex = ActorIndex(0);

struct World {
    framework: Framework,
    log: Vec<String>,
    map: u16,
    music: Vec<TickerMusicRow>,
    chain: Vec<ChainRow>,
    reset_map: i32,
    front_end: i32,
    playing: bool,
    cutscene_id: i32,
    replay: bool,
    cutscene: bool,
    warping: bool,
    gate: bool,
    attract_flag: bool,
    controller_error: bool,
    start_hold: i32,
    skip_hold: i32,
}

impl World {
    fn new() -> World {
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![Actor::default()]),
                ..Framework::default()
            },
            log: Vec::new(),
            map: 0x300,
            music: vec![
                TickerMusicRow {
                    map: 0x300,
                    music: 4,
                    effect: 6,
                },
                TickerMusicRow {
                    map: 0x301,
                    music: -1,
                    effect: -1,
                },
                TickerMusicRow {
                    map: 0x300,
                    music: -1,
                    effect: 9,
                },
            ],
            chain: vec![
                ChainRow {
                    map: 0x300,
                    next_map: 0x301,
                },
                ChainRow {
                    map: 0x301,
                    next_map: 0x302,
                },
                ChainRow {
                    map: 0x302,
                    next_map: -2,
                },
                ChainRow {
                    map: 0x303,
                    next_map: -1,
                },
            ],
            reset_map: 0x300,
            front_end: 0,
            playing: true,
            cutscene_id: 0,
            replay: false,
            cutscene: false,
            warping: false,
            gate: false,
            attract_flag: false,
            controller_error: false,
            start_hold: 0,
            skip_hold: 0,
        }
    }

    fn note(&mut self, entry: impl Into<String>) {
        self.log.push(entry.into());
    }

    fn actor(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(ACTOR)
    }

    fn group(&mut self, group: TickerGroup) {
        set_group(self.actor(), group);
    }

    fn take_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.log)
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

impl TickerData for World {
    fn music_row(&mut self, row: usize) -> TickerMusicRow {
        self.music.get(row).copied().unwrap_or(TickerMusicRow {
            map: -5,
            music: -1,
            effect: -1,
        })
    }
    fn front_end_value(&mut self, _: TickerGroup) -> i32 {
        self.front_end
    }
    fn clock_reset_map(&mut self, _: usize) -> i32 {
        self.reset_map
    }
    fn chain_row(&mut self, row: usize) -> ChainRow {
        self.chain.get(row).copied().unwrap_or(ChainRow {
            map: -5,
            next_map: 0,
        })
    }
}

impl TickerServices for World {
    fn current_map(&mut self) -> MapId {
        MapId(self.map)
    }
    fn frame_delta(&mut self) -> f32 {
        self.note("delta");
        0.5
    }
    fn unclamped_frame_delta(&mut self) -> f32 {
        self.note("unclamped");
        0.75
    }
    fn set_intro_time(&mut self, time: f32) {
        self.note(format!("intro time {time}"));
    }
    fn advance_intro_clock(&mut self, delta: f32) {
        self.note(format!("intro advance {delta}"));
    }
    fn track_playing(&mut self, track: i32) -> bool {
        self.note(format!("playing? {track}"));
        self.playing
    }
    fn fade_track(&mut self, track: i32, volume: i32, step: i32) {
        self.note(format!("fade {track} {volume} {step:#x}"));
    }
    fn stop_track_at_zero(&mut self, track: i32) {
        self.note(format!("stop {track}"));
    }
    fn start_track_if_free(&mut self, track: i32) {
        self.note(format!("start {track}"));
    }
    fn unlock_in_frontend(&mut self, value: i32) {
        self.note(format!("unlock {value}"));
    }
    fn return_to_frontend(&mut self) {
        self.note("frontend");
    }
    fn finish_ending(&mut self) {
        self.note("ending");
    }
    fn controller_error(&mut self) -> bool {
        self.controller_error
    }
    fn start_attract(&mut self, mode: i32) {
        self.note(format!("attract {mode}"));
    }
    fn leave_attract(&mut self, mode: i32) {
        self.note(format!("leave attract {mode}"));
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.note(format!("set {:#x}", flag.0));
    }
    fn clear_progress_flag(&mut self, flag: GameFlag) {
        self.note(format!("clear {:#x}", flag.0));
    }
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        self.note(format!("flag? {:#x}", flag.0));
        self.attract_flag
    }
    fn replace_progress_flag(&mut self, flag: GameFlag, value: i32) -> bool {
        self.note(format!("replace {:#x} {value}", flag.0));
        self.gate
    }
    fn cutscene_id(&mut self) -> i32 {
        self.cutscene_id
    }
    fn in_cutscene(&mut self) -> bool {
        self.cutscene
    }
    fn suppress_theme_hold(&mut self, suppress: bool) {
        self.note(format!("suppress {suppress}"));
    }
    fn end_cutscene(&mut self) {
        self.note("end cutscene");
    }
    fn set_cutscene_transition(&mut self, transition: i32) {
        self.note(format!("transition {transition}"));
    }
    fn start_cutscene_keeping_music(&mut self, map: MapId) {
        self.note(format!("cutscene {:#x}", map.0));
    }
    fn in_replay_mode(&mut self) -> bool {
        self.replay
    }
    fn set_update_enabled(&mut self, enabled: i32) {
        self.note(format!("update {enabled}"));
    }
    fn warp_pending(&mut self) -> bool {
        self.warping
    }
    fn request_warp(&mut self, map: MapId, entrance: i32, transition: i32) {
        self.note(format!("warp {:#x} {entrance} {transition}", map.0));
    }
    fn start_hold_frames_when_ready(&mut self, pad: usize) -> i32 {
        self.note(format!("start hold {pad}"));
        self.start_hold
    }
    fn hold_frames(&mut self, pad: usize, button: i32) -> i32 {
        self.note(format!("hold {pad} {button}"));
        self.skip_hold
    }
}

/// Runs the update and returns its log without the clocks' calls at its end, which it checks.
fn run_update(world: &mut World) -> Vec<String> {
    ticker_update(world, ACTOR);
    let mut log = world.take_log();
    let tail = log.split_off(log.len() - 4);
    assert_eq!(
        tail,
        ["unclamped", "intro advance 0.75", "unclamped", "delta"]
    );
    log
}

#[test]
fn the_groups_of_the_maps() {
    for (map, group) in [
        (0x167, TickerGroup::PLAIN),
        (0x10, TickerGroup::PLAIN),
        (0xA0, TickerGroup::PLAIN),
        (0xA1, TickerGroup::INTRO),
        (0xAC, TickerGroup::INTRO),
        (0xAD, TickerGroup::PLAIN),
        (0x17E, TickerGroup::STORY_A),
        (0x18C, TickerGroup::STORY_A),
        (0x190, TickerGroup::STORY_A),
        (0x191, TickerGroup::ENDING),
        (0x192, TickerGroup::STORY_B),
        (0x195, TickerGroup::STORY_B),
        (0x196, TickerGroup::ENDING),
        (0x197, TickerGroup::STORY_B),
        (0x199, TickerGroup::STORY_B),
        (0x19A, TickerGroup::PLAIN),
        (0x18B, TickerGroup::ATTRACT),
    ] {
        assert_eq!(group_of_map(map), group, "map {map:#x}");
    }
}

#[test]
fn the_group_is_stored_in_presentation_bits_23_to_20_and_nothing_else() {
    let mut world = World::new();
    world.actor().presentation.0 = 0xFFFF_FFFF;
    assert!(set_ticker_group(&mut world, ACTOR, 0x18C));
    assert_eq!(world.actor().presentation.0, 0xFF3F_FFFF);
    assert!(world.log.is_empty());
    world.front_end = 0x81;
    set_ticker_group(&mut world, ACTOR, 0xA1);
    assert_eq!(group_of(world.actor()), TickerGroup::INTRO);
    assert_eq!(world.log, ["unlock 129"]);
}

#[test]
fn the_start_flags_by_group_in_the_maps_that_begin_a_story() {
    let mut world = World::new();
    world.group(TickerGroup::INTRO);
    set_start_flags(&mut world, ACTOR, 0x300);
    assert!(world.log.is_empty());
    set_start_flags(&mut world, ACTOR, 0xA1);
    assert_eq!(world.take_log(), ["set 0x578"]);
    world.group(TickerGroup::STORY_A);
    set_start_flags(&mut world, ACTOR, 0x18E);
    assert_eq!(world.take_log(), ["clear 0x360", "clear 0x3b"]);
    world.group(TickerGroup::STORY_B);
    set_start_flags(&mut world, ACTOR, 0x194);
    assert_eq!(world.take_log(), ["set 0x360", "clear 0x3b", "clear 0x578"]);
    world.group(TickerGroup::ATTRACT);
    set_start_flags(&mut world, ACTOR, 0x18B);
    assert!(world.log.is_empty());
    world.controller_error = true;
    set_start_flags(&mut world, ACTOR, 0x18B);
    assert_eq!(world.take_log(), ["attract 3"]);
    world.group(TickerGroup::ENDING);
    set_start_flags(&mut world, ACTOR, 0x196);
    assert!(world.log.is_empty());
}

#[test]
fn the_end_flags_by_group() {
    let mut world = World::new();
    world.group(TickerGroup::INTRO);
    set_end_flags(&mut world, ACTOR);
    assert_eq!(world.take_log(), ["clear 0x578"]);
    world.group(TickerGroup::STORY_A);
    set_end_flags(&mut world, ACTOR);
    assert_eq!(world.take_log(), ["set 0x360", "clear 0x3b"]);
    world.group(TickerGroup::STORY_B);
    set_end_flags(&mut world, ACTOR);
    assert_eq!(
        world.take_log(),
        ["clear 0x360", "set 0x3b", "clear 0x1a5", "set 0x578"]
    );
    for group in [
        TickerGroup::PLAIN,
        TickerGroup::ATTRACT,
        TickerGroup::ENDING,
    ] {
        world.group(group);
        set_end_flags(&mut world, ACTOR);
        assert!(world.log.is_empty());
    }
}

#[test]
fn the_music_starts_a_playing_track_and_an_effect_of_every_row_of_the_map() {
    let mut world = World::new();
    start_ticker_music(&mut world, ACTOR);
    assert_eq!(
        world.take_log(),
        [
            "playing? 4",
            "fade 4 0 0x2ee0",
            "stop 4",
            "start 6",
            "start 9"
        ]
    );
    world.playing = false;
    start_ticker_music(&mut world, ACTOR);
    assert_eq!(world.take_log(), ["playing? 4", "start 6", "start 9"]);
}

#[test]
fn the_first_update_resets_the_clock_marks_the_cutscene_and_zeroes_the_clocks() {
    let mut world = World::new();
    world.cutscene_id = 0x68;
    set_local_float(world.actor(), LOCAL_UNCLAMPED, 3.0);
    set_local_float(world.actor(), LOCAL_CLOCK, 4.0);
    ticker_first_update(&mut world, ACTOR);
    assert_eq!(
        world.take_log(),
        [
            "intro time 0",
            "playing? 4",
            "fade 4 0 0x2ee0",
            "stop 4",
            "start 6",
            "start 9"
        ]
    );
    assert_eq!(
        world.actor().lifecycle.0 & CHAINED_CUTSCENE,
        CHAINED_CUTSCENE
    );
    assert_eq!(ticker_local(world.actor()), TickerLocal::default());
    assert_eq!(group_of(world.actor()), TickerGroup::PLAIN);

    let mut world = World::new();
    world.map = 0x301;
    world.reset_map = 0x300;
    ticker_first_update(&mut world, ACTOR);
    assert!(world.log.is_empty());
    assert_eq!(world.actor().lifecycle.0 & CHAINED_CUTSCENE, 0);
}

#[test]
fn the_end_of_the_chain_by_replay_cutscene_and_group() {
    let mut world = World::new();
    world.replay = true;
    world.cutscene = true;
    finish_chain(&mut world, ACTOR);
    assert_eq!(world.take_log(), ["frontend", "update 1"]);
    world.replay = false;
    finish_chain(&mut world, ACTOR);
    assert_eq!(world.take_log(), ["suppress true", "end cutscene"]);
    world.cutscene = false;
    for (group, expected) in [
        (TickerGroup::PLAIN, vec![]),
        (TickerGroup::ATTRACT, vec!["leave attract 0"]),
        (TickerGroup::INTRO, vec!["clear 0x578", "warp 0xaf 4 1"]),
        (TickerGroup::STORY_A, vec!["set 0x360", "clear 0x3b"]),
        (
            TickerGroup::STORY_B,
            vec![
                "clear 0x360",
                "set 0x3b",
                "clear 0x1a5",
                "set 0x578",
                "warp 0x160 4 1",
            ],
        ),
        (TickerGroup::ENDING, vec!["ending"]),
    ] {
        world.group(group);
        finish_chain(&mut world, ACTOR);
        assert_eq!(world.take_log(), expected, "group {group:?}");
    }
}

#[test]
fn the_step_to_the_next_map_warps_or_starts_a_cutscene_unless_a_warp_is_pending() {
    let mut world = World::new();
    go_to_next(&mut world, ACTOR, 0x301);
    assert_eq!(world.take_log(), ["warp 0x301 0 1"]);
    world.actor().lifecycle.0 |= CHAINED_CUTSCENE;
    go_to_next(&mut world, ACTOR, 0x301);
    assert_eq!(world.take_log(), ["transition 1", "cutscene 0x301"]);
    world.warping = true;
    go_to_next(&mut world, ACTOR, 0x301);
    go_to_next(&mut world, ACTOR, -1);
    assert!(world.log.is_empty());
    world.warping = false;
    go_to_next(&mut world, ACTOR, -1);
    assert_eq!(world.take_log(), Vec::<String>::new());
    world.group(TickerGroup::ENDING);
    go_to_next(&mut world, ACTOR, -3);
    assert_eq!(world.take_log(), ["ending"]);
}

#[test]
fn the_skip_goes_to_the_first_end_of_the_chain_at_or_after_the_first_row_of_the_map() {
    let mut world = World::new();
    world.group(TickerGroup::ENDING);
    skip_chain(&mut world, ACTOR, 0x301);
    assert_eq!(world.take_log(), ["ending"]);
    skip_chain(&mut world, ACTOR, 0x999);
    assert!(world.log.is_empty());
    // A negative next before the map's row is not found.
    world.chain = vec![
        ChainRow {
            map: 1,
            next_map: -1,
        },
        ChainRow {
            map: 2,
            next_map: 3,
        },
    ];
    skip_chain(&mut world, ACTOR, 2);
    assert!(world.log.is_empty());
    world.chain = vec![
        ChainRow {
            map: 2,
            next_map: 3,
        },
        ChainRow {
            map: 2,
            next_map: 4,
        },
        ChainRow {
            map: 5,
            next_map: -4,
        },
    ];
    world.actor().lifecycle.0 |= CHAINED_CUTSCENE;
    skip_chain(&mut world, ACTOR, 2);
    assert_eq!(world.take_log(), ["ending"]);
}

#[test]
fn the_update_walks_every_row_of_the_map_when_the_gate_flag_was_set() {
    let mut world = World::new();
    world.chain = vec![
        ChainRow {
            map: 0x300,
            next_map: 0x301,
        },
        ChainRow {
            map: 0x301,
            next_map: 0x302,
        },
        ChainRow {
            map: 0x300,
            next_map: 0x303,
        },
    ];
    world.gate = true;
    assert_eq!(
        run_update(&mut world),
        [
            "replace 0x0 0",
            "warp 0x301 0 1",
            "warp 0x303 0 1",
            "hold 0 1"
        ]
    );
    world.gate = false;
    assert_eq!(run_update(&mut world), ["replace 0x0 0", "hold 0 1"]);
}

#[test]
fn the_update_skips_on_the_hold_and_the_attract_group_returns_to_the_front_end() {
    let mut world = World::new();
    world.skip_hold = 1;
    assert_eq!(run_update(&mut world), ["replace 0x0 0", "hold 0 1"]);
    world.chain = vec![ChainRow {
        map: 0x300,
        next_map: -1,
    }];
    world.group(TickerGroup::STORY_A);
    world.actor().lifecycle.0 = 0;
    assert_eq!(
        run_update(&mut world),
        ["replace 0x0 0", "hold 0 1", "set 0x360", "clear 0x3b"]
    );
    world.group(TickerGroup::ATTRACT);
    assert_eq!(run_update(&mut world), ["replace 0x0 0", "flag? 0xd56"]);
    world.attract_flag = true;
    world.warping = true;
    assert_eq!(run_update(&mut world), ["replace 0x0 0", "flag? 0xd56"]);
    world.warping = false;
    assert_eq!(
        run_update(&mut world),
        ["replace 0x0 0", "flag? 0xd56", "start hold 0"]
    );
    world.start_hold = 1;
    assert_eq!(
        run_update(&mut world),
        ["replace 0x0 0", "flag? 0xd56", "start hold 0", "frontend"]
    );
}

#[test]
fn the_update_advances_the_intro_clock_and_both_local_clocks() {
    let mut world = World::new();
    set_local_float(world.actor(), LOCAL_UNCLAMPED, 10.0);
    set_local_float(world.actor(), LOCAL_CLOCK, 20.0);
    ticker_update(&mut world, ACTOR);
    assert_eq!(
        world.take_log(),
        [
            "replace 0x0 0",
            "hold 0 1",
            "unclamped",
            "intro advance 0.75",
            "unclamped",
            "delta"
        ]
    );
    assert_eq!(
        ticker_local(world.actor()),
        TickerLocal {
            elapsed_unclamped: 10.75,
            elapsed: 20.5
        }
    );
}

#[test]
fn the_ticker_descriptor_has_its_three_hooks() {
    let info = intro_ticker_entry::<World>();
    assert!(fn_addr_eq(
        info.update.expect("update"),
        ticker_update::<World> as fn(&mut World, _)
    ));
    assert!(fn_addr_eq(
        info.on_remove.expect("on_remove"),
        ticker_on_remove::<World> as fn(&mut World, _)
    ));
    assert!(fn_addr_eq(
        info.first_update.expect("first_update"),
        ticker_first_update::<World> as fn(&mut World, _)
    ));
}
