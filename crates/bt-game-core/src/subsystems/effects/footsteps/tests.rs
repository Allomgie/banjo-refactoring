//! Unit tests of `footsteps`: a test world that logs every service call, with small synthetic tables (not the game's).

use super::*;
use bt_core::math::float::FLOAT_TRAP;

/// A world with synthetic tables, a scripted random stream and a log.
struct TestWorld {
    log: Vec<String>,
    next_source: u8,
    surface_answer: i32,
    draws: Vec<f32>,
    paired: Vec<PairedStepRow>,
    single: Vec<SingleStepRow>,
    hooks_run: Vec<String>,
}

impl TestWorld {
    fn new() -> Self {
        let paired = vec![
            PairedStepRow {
                surface: 3,
                sounds: [100, 101],
                pitches: [1.5, 2.5],
                pitch_range: 0.5,
                volume: 1000,
            },
            PairedStepRow {
                surface: 7,
                sounds: [200, 201],
                pitches: [3.0, 4.0],
                pitch_range: 0.0,
                volume: 20,
            },
            PairedStepRow::default(),
            PairedStepRow {
                surface: 9,
                ..PairedStepRow::default()
            },
        ];
        let single = vec![
            SingleStepRow {
                surface: 3,
                sound: 300,
                pitch: 1.25,
                pitch_range: 0.5,
                volume: 2000,
            },
            SingleStepRow {
                surface: 5,
                sound: 301,
                pitch: 2.0,
                pitch_range: 0.25,
                volume: 40,
            },
            SingleStepRow::default(),
            SingleStepRow {
                surface: 9,
                ..SingleStepRow::default()
            },
        ];
        TestWorld {
            log: Vec::new(),
            next_source: 10,
            surface_answer: 6,
            draws: Vec::new(),
            paired,
            single,
            hooks_run: Vec::new(),
        }
    }
}

impl StepServices for TestWorld {
    fn allocate_source(&mut self) -> SourceId {
        self.next_source += 1;
        self.log.push(format!("allocate {}", self.next_source));
        SourceId(self.next_source)
    }
    fn set_source_release_policy(&mut self, source: SourceId, policy: i32) {
        self.log.push(format!("policy {} {policy}", source.0));
    }
    fn set_listener_mode(&mut self, source: SourceId, mode: ListenerMode) {
        self.log.push(format!("listener {} {}", source.0, mode.0));
    }
    fn finish_source(&mut self, source: SourceId) {
        self.log.push(format!("finish {}", source.0));
    }
    fn set_source_position(&mut self, source: SourceId, position: &Vec3) {
        self.log.push(format!(
            "position {} {} {} {}",
            source.0, position.x, position.y, position.z
        ));
    }
    fn set_source_sound(&mut self, source: SourceId, sound: i32) {
        self.log.push(format!("sound {} {sound}", source.0));
    }
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32) {
        self.log.push(format!("pitch {} {pitch}", source.0));
    }
    fn set_source_volume(&mut self, source: SourceId, volume: u32) {
        self.log.push(format!("volume {} {volume}", source.0));
    }
    fn set_source_range(&mut self, source: SourceId, near: f32, far: f32) {
        self.log.push(format!("range {} {near} {far}", source.0));
    }
    fn play_source(&mut self, source: SourceId) {
        self.log.push(format!("play {}", source.0));
    }
    fn surface_of_flags(&mut self, flags: i32) -> i32 {
        self.log.push(format!("surface_of_flags {flags}"));
        self.surface_answer
    }
    fn next_float_in(&mut self, low: f32, high: f32) -> f32 {
        self.log.push(format!("draw {low} {high}"));
        if self.draws.is_empty() {
            (low + high) * 0.5
        } else {
            self.draws.remove(0)
        }
    }
    fn paired_step_rows(&self) -> &[PairedStepRow] {
        &self.paired
    }
    fn single_step_rows(&self) -> &[SingleStepRow] {
        &self.single
    }
}

fn hook_first(world: &mut TestWorld, sounds: &mut StepSounds<TestWorld>, s: StepSurface, a: i32) {
    world
        .hooks_run
        .push(format!("first {} {a} foot {}", s.0, sounds.foot));
}

fn hook_second(world: &mut TestWorld, sounds: &mut StepSounds<TestWorld>, s: StepSurface, a: i32) {
    world
        .hooks_run
        .push(format!("second {} {a} foot {}", s.0, sounds.foot));
}

fn record() -> StepSounds<TestWorld> {
    StepSounds {
        ground: 0x21,
        position: Vec3::new(1.0, 2.0, 3.0),
        water_level: 0.0,
        on_step: None,
        on_step_argument: 0,
        on_splash: None,
        on_splash_argument: 0,
        sources: [SourceId(1), SourceId(2)],
        foot: 0,
        enabled: 1,
    }
}

#[test]
fn the_surface_is_water_in_the_band_above_the_feet() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    sounds.position.y = 100.0;
    for (level, water) in [
        (100.0, false),
        (100.5, true),
        (159.5, true),
        (160.0, false),
        (170.0, false),
        (90.0, false),
    ] {
        sounds.water_level = level;
        let surface = sounds.surface(&mut world);
        assert_eq!(surface == StepSurface::WATER, water, "level {level}");
    }
}

#[test]
fn the_surface_without_water_is_none_without_ground_else_the_services_answer() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    sounds.ground = 0;
    assert_eq!(sounds.surface(&mut world), StepSurface::NONE);
    assert!(world.log.is_empty());
    sounds.ground = 0x1234;
    assert_eq!(sounds.surface(&mut world), StepSurface(6));
    assert_eq!(world.log, ["surface_of_flags 4660"]);
    // The water wins over the ground and asks nothing.
    world.log.clear();
    sounds.water_level = 30.0;
    assert_eq!(sounds.surface(&mut world), StepSurface::WATER);
    assert!(world.log.is_empty());
}

#[test]
fn the_setters_store_their_arguments() {
    let mut sounds = record();
    sounds.set_foot(0x1FF);
    assert_eq!(sounds.foot, 0xFF);
    sounds.set_enabled(-1);
    assert_eq!(sounds.enabled, 0xFF);
    sounds.set_enabled(0x100);
    assert_eq!(sounds.enabled, 0);
    sounds.set_ground(7, 2.5);
    assert_eq!((sounds.ground, sounds.water_level), (7, 2.5));
    sounds.set_position(&Vec3::new(4.0, 5.0, 6.0));
    assert_eq!(sounds.position, Vec3::new(4.0, 5.0, 6.0));
    sounds.set_on_step(None, 11);
    sounds.set_on_splash(Some(hook_second), 12);
    assert_eq!(
        (sounds.on_step_argument, sounds.on_splash_argument),
        (11, 12)
    );
    assert!(sounds.on_step.is_none() && sounds.on_splash.is_some());
    assert!(std::ptr::fn_addr_eq(
        sounds.on_splash.expect("set"),
        hook_second as StepHook<TestWorld>
    ));
    sounds.set_on_step(Some(hook_first), 13);
    assert!(std::ptr::fn_addr_eq(
        sounds.on_step.expect("set"),
        hook_first as StepHook<TestWorld>
    ));
    assert_eq!(sounds.on_step_argument, 13);
}

#[test]
fn a_single_play_draws_first_then_uses_the_foots_source_and_turns_the_foot() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    // Foot 0 (not the first foot): the second source.
    play_single(&mut world, &mut sounds, 55, 2.0, 0.5, 77);
    assert_eq!(
        world.log,
        [
            "draw 1.75 2.25",
            "position 2 1 2 3",
            "sound 2 55",
            "pitch 2 2",
            "volume 2 77",
            "play 2"
        ]
    );
    assert_eq!(sounds.foot, 1);
    world.log.clear();
    play_single(&mut world, &mut sounds, 56, 2.0, 0.5, -1);
    assert_eq!(world.log[1], "position 1 1 2 3");
    assert_eq!(world.log[4], "volume 1 4294967295");
    assert_eq!(sounds.foot, 0);
}

#[test]
fn a_raw_foot_is_the_first_foot_and_keeps_its_other_bits() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    sounds.foot = 2;
    play_single(&mut world, &mut sounds, 1, 1.0, 0.0, 1);
    assert!(world.log[1].starts_with("position 1 "));
    assert_eq!(sounds.foot, 3);
}

#[test]
fn a_paired_play_takes_the_foots_sound_and_pitch() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    let row = world.paired[0];
    world.draws = vec![1.75, 2.75];
    play_paired(&mut world, &mut sounds, &row, 0.25, 500);
    // Foot 0: the second sound and pitch, the second source.
    assert_eq!(
        world.log,
        [
            "draw 2.5 3",
            "position 2 1 2 3",
            "sound 2 101",
            "pitch 2 1.75",
            "volume 2 500",
            "play 2"
        ]
    );
    world.log.clear();
    play_paired(&mut world, &mut sounds, &row, 0.25, 500);
    assert_eq!(
        world.log,
        [
            "draw 1.5 2",
            "position 1 1 2 3",
            "sound 1 100",
            "pitch 1 2.75",
            "volume 1 500",
            "play 1"
        ]
    );
    assert_eq!(sounds.foot, 0);
}

#[test]
fn the_paired_table_search_finds_the_first_and_the_last_row_and_stops_at_the_end_row() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    assert!(play_paired_on(
        &mut world,
        &mut sounds,
        0.0,
        1.0,
        StepSurface(3)
    ));
    assert!(world.log.contains(&"volume 2 1000".to_string()));
    world.log.clear();
    assert!(play_paired_on(
        &mut world,
        &mut sounds,
        0.0,
        1.0,
        StepSurface(7)
    ));
    assert!(world.log.contains(&"volume 1 20".to_string()));
    world.log.clear();
    // A surface after the end row, one the table lacks and surface 0 have no row.
    for surface in [9, 4, 0, -3] {
        assert!(!play_paired_on(
            &mut world,
            &mut sounds,
            0.0,
            1.0,
            StepSurface(surface)
        ));
    }
    assert!(world.log.is_empty());
}

#[test]
fn the_single_table_search_finds_rows_and_stops_at_the_end_row() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    assert!(play_single_on(
        &mut world,
        &mut sounds,
        0.0,
        1.0,
        StepSurface(5)
    ));
    assert!(world.log.contains(&"sound 2 301".to_string()));
    world.log.clear();
    assert!(play_single_on(
        &mut world,
        &mut sounds,
        0.5,
        0.5,
        StepSurface(3)
    ));
    assert_eq!(world.log[0], "draw 1.5 2");
    assert!(world.log.contains(&"volume 1 1000".to_string()));
    world.log.clear();
    for surface in [9, 4, 0] {
        assert!(!play_single_on(
            &mut world,
            &mut sounds,
            0.0,
            1.0,
            StepSurface(surface)
        ));
    }
    assert!(world.log.is_empty());
}

#[test]
fn the_volume_is_the_rows_times_the_scale_truncated() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    assert!(play_paired_on(
        &mut world,
        &mut sounds,
        0.0,
        0.0015,
        StepSurface(3)
    ));
    assert!(world.log.contains(&"volume 2 1".to_string()));
    world.log.clear();
    assert!(play_paired_on(
        &mut world,
        &mut sounds,
        0.0,
        -2.5,
        StepSurface(7)
    ));
    assert!(world.log.contains(&"volume 1 4294967246".to_string()));
}

#[test]
fn a_volume_that_does_not_fit_stops_before_any_call() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        play_paired_on(&mut world, &mut sounds, 0.0, 1.0e30, StepSurface(3));
    }));
    let message = *result
        .expect_err("traps")
        .downcast::<String>()
        .expect("string");
    assert!(message.starts_with(FLOAT_TRAP));
    assert!(world.log.is_empty());
    assert_eq!(sounds.foot, 0);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        play_single_on(&mut world, &mut sounds, 0.0, f32::NAN, StepSurface(3));
    }));
    assert!(result.is_err());
    assert!(world.log.is_empty());
}

#[test]
fn the_first_step_plays_the_paired_row_then_calls_the_first_hook() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    sounds.on_step = Some(hook_first);
    sounds.on_step_argument = 42;
    sounds.on_splash = Some(hook_second);
    world.surface_answer = 3;
    step_first(&mut world, &mut sounds, 0.0, 1.0, true);
    assert_eq!(world.log[0], "surface_of_flags 33");
    assert!(world.log.contains(&"play 2".to_string()));
    // The hook runs after the sound: the foot has turned already.
    assert_eq!(world.hooks_run, ["first 3 42 foot 1"]);
}

#[test]
fn a_plain_first_step_runs_the_hook_only_and_without_hook_nothing() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    sounds.on_step = Some(hook_first);
    world.surface_answer = 3;
    step_first(&mut world, &mut sounds, 0.0, 1.0, false);
    assert_eq!(world.log, ["surface_of_flags 33"]);
    assert_eq!(world.hooks_run, ["first 3 0 foot 0"]);
    sounds.on_step = None;
    world.hooks_run.clear();
    step_first(&mut world, &mut sounds, 0.0, 1.0, false);
    assert!(world.hooks_run.is_empty());
}

#[test]
fn the_second_step_plays_the_single_row_then_calls_the_second_hook() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    sounds.on_step = Some(hook_first);
    sounds.on_splash = Some(hook_second);
    sounds.on_splash_argument = 9;
    world.surface_answer = 5;
    step_second(&mut world, &mut sounds, 0.0, 1.0, true);
    assert!(world.log.contains(&"sound 2 301".to_string()));
    assert_eq!(world.hooks_run, ["second 5 9 foot 1"]);
    world.log.clear();
    world.hooks_run.clear();
    step_second(&mut world, &mut sounds, 0.0, 1.0, false);
    assert_eq!(world.log, ["surface_of_flags 33"]);
    assert_eq!(world.hooks_run, ["second 5 9 foot 1"]);
}

#[test]
fn a_step_with_no_row_still_runs_the_hook_with_the_surface() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    sounds.on_step = Some(hook_first);
    sounds.on_splash = Some(hook_second);
    world.surface_answer = 99;
    step_first(&mut world, &mut sounds, 0.0, 1.0, true);
    step_second(&mut world, &mut sounds, 0.0, 1.0, true);
    assert_eq!(world.hooks_run, ["first 99 0 foot 0", "second 99 0 foot 0"]);
    assert_eq!(world.log, ["surface_of_flags 33", "surface_of_flags 33"]);
}

#[test]
fn a_new_record_takes_two_sources_and_starts_cleared() {
    let mut world = TestWorld::new();
    let sounds = new_step_sounds(&mut world);
    assert_eq!(
        world.log,
        [
            "allocate 11",
            "policy 11 3",
            "listener 11 0",
            "allocate 12",
            "policy 12 3",
            "listener 12 0"
        ]
    );
    assert_eq!(sounds.sources, [SourceId(11), SourceId(12)]);
    assert_eq!((sounds.foot, sounds.enabled), (0, 1));
    assert_eq!((sounds.ground, sounds.water_level), (0, 0.0));
    assert_eq!(sounds.position, Vec3::ZERO);
    assert!(sounds.on_step.is_none() && sounds.on_splash.is_none());
    assert_eq!((sounds.on_step_argument, sounds.on_splash_argument), (0, 0));
}

#[test]
fn freeing_a_record_finishes_its_sources_in_order() {
    let mut world = TestWorld::new();
    free_step_sounds(&mut world, Box::new(record()));
    assert_eq!(world.log, ["finish 1", "finish 2"]);
}

#[test]
fn the_entries_play_when_the_switch_is_on() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    world.surface_answer = 3;
    sounds.on_step = Some(hook_first);
    sounds.on_splash = Some(hook_second);
    sounds.enabled = 0;
    play_step(&mut world, &mut sounds, 0.0, 1.0);
    play_step_variant(&mut world, &mut sounds, 0.0, 1.0);
    assert!(!world.log.iter().any(|l| l.starts_with("play")));
    assert_eq!(world.hooks_run, ["second 3 0 foot 0", "first 3 0 foot 0"]);
    sounds.enabled = 2;
    world.hooks_run.clear();
    play_step(&mut world, &mut sounds, 0.0, 1.0);
    assert!(world.log.contains(&"sound 2 300".to_string()));
    world.log.clear();
    play_step_variant(&mut world, &mut sounds, 0.0, 1.0);
    assert!(world.log.contains(&"sound 1 100".to_string()));
    assert_eq!(world.hooks_run.len(), 2);
}

#[test]
fn the_plain_entries_run_one_hook_and_play_nothing() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    world.surface_answer = 3;
    sounds.on_step = Some(hook_first);
    sounds.on_splash = Some(hook_second);
    play_plain_step(&mut world, &mut sounds);
    assert_eq!(world.hooks_run, ["second 3 0 foot 0"]);
    play_plain_step_variant(&mut world, &mut sounds);
    assert_eq!(world.hooks_run, ["second 3 0 foot 0", "first 3 0 foot 0"]);
    assert!(!world.log.iter().any(|l| l.starts_with("play")));
}

#[test]
fn a_step_on_a_surface_plays_without_the_switch_for_the_single_table_and_with_it_for_the_paired() {
    let mut world = TestWorld::new();
    let mut sounds = record();
    sounds.enabled = 0;
    play_step_on(&mut world, &mut sounds, StepSurface(5));
    assert!(world.log.contains(&"sound 2 301".to_string()));
    world.log.clear();
    play_step_on_if_enabled(&mut world, &mut sounds, StepSurface(3));
    assert!(world.log.is_empty());
    sounds.enabled = 1;
    play_step_on_if_enabled(&mut world, &mut sounds, StepSurface(3));
    assert!(world.log.contains(&"volume 1 1000".to_string()));
}

#[test]
fn the_sound_for_a_surface_picks_by_variant_and_jitters_the_pitch() {
    let mut world = TestWorld::new();
    world.draws = vec![0.03, -0.02];
    let first = step_sound_for(&mut world, StepSurface(3), true).expect("row");
    assert_eq!((first.sound, first.volume), (100, 1000));
    assert_eq!(first.pitch, 1.5 + 0.03);
    let second = step_sound_for(&mut world, StepSurface(3), false).expect("row");
    assert_eq!((second.sound, second.volume), (101, 1000));
    assert_eq!(second.pitch, 2.5 + -0.02);
    assert_eq!(world.log, ["draw -0.05 0.05", "draw -0.05 0.05"]);
    world.log.clear();
    assert_eq!(step_sound_for(&mut world, StepSurface(4), true), None);
    assert_eq!(step_sound_for(&mut world, StepSurface(9), true), None);
    assert!(world.log.is_empty());
}

#[test]
fn a_one_shot_sound_draws_twice_and_sets_the_range() {
    let mut world = TestWorld::new();
    world.draws = vec![0.01, 0.02];
    play_surface_sound_once(
        &mut world,
        StepSurface(7),
        false,
        &Vec3::new(8.0, 9.0, 10.0),
        -5,
        700,
    );
    let pitch = format!("pitch 11 {}", 0.02_f32 + (4.0_f32 + 0.01));
    assert_eq!(
        world.log,
        [
            "draw -0.05 0.05",
            "allocate 11",
            "policy 11 1",
            "position 11 8 9 10",
            "sound 11 201",
            "draw -0.05 0.05",
            pitch.as_str(),
            "volume 11 20",
            "range 11 -5 700",
            "play 11"
        ]
    );
    world.log.clear();
    play_surface_sound_once(&mut world, StepSurface(2), true, &Vec3::ZERO, 0, 1);
    assert!(world.log.is_empty());
}

#[test]
fn the_default_record_is_empty() {
    let sounds = StepSounds::<TestWorld>::default();
    assert_eq!((sounds.ground, sounds.water_level), (0, 0.0));
    assert_eq!(sounds.position, Vec3::ZERO);
    assert!(sounds.on_step.is_none() && sounds.on_splash.is_none());
    assert_eq!((sounds.on_step_argument, sounds.on_splash_argument), (0, 0));
    assert_eq!(sounds.sources, [SourceId::NONE; 2]);
    assert_eq!((sounds.foot, sounds.enabled), (0, 0));
}
