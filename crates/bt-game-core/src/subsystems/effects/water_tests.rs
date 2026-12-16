//! Unit tests of the water presets and the smoke puff: a test world that logs every service call.

use super::air_bubbles::spawn_air_bubbles;
use super::ripple::{
    RIPPLE_SIZE_SCRIPTS, RippleSize, find_water_surface, place_ripple, place_ripple_with_flags,
    ripple_at, set_ripple_height, spawn_ripple, spawn_ripple_with_flags,
};
use super::splash::{spawn_double_splash, spawn_splash};
use super::splash_25d::{flat_splash_emitter, spawn_flat_splash};
use super::{
    AIR_BUBBLE_SLOT, BounceHook, FLAT_SPLASH_SLOT, RIPPLE_SLOT, SPLASH_SLOT, WaterScript,
    WaterServices, ripple_where_landed,
};
use crate::actors::framework::world::{EmitterSetting, ParticleScriptRef, ParticleWorld};
use crate::subsystems::effects::smoke_puff::{SMOKE_PUFF_SLOT, spawn_smoke_puff};
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

/// A world with scripted answers and a log.
#[derive(Default)]
struct TestWorld {
    log: Vec<String>,
    hook: Option<BounceHook<TestWorld>>,
    /// What `snap_to_map` finds, and the position it moves to.
    snap: Option<(u32, Vec3)>,
    /// What `surface_below` finds: the surface and the height.
    below: Option<(i32, f32)>,
    /// What `surface_at` gives: the surface and the height.
    at: (i32, f32),
    camera: Vec3,
}

const EMITTER: u32 = 0x1000;

impl ParticleWorld for TestWorld {
    fn slot_emitter(&mut self, slot: u32) -> EmitterId {
        self.log.push(format!("slot {slot}"));
        EmitterId(EMITTER + slot)
    }
    fn set_emitter_asset(&mut self, _: EmitterId, _: u16) {
        unreachable!()
    }
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId {
        let at = position.map(|p| (p.x, p.y, p.z));
        self.log.push(format!(
            "run {} {at:?} {} {scale} script {}",
            emitter.0,
            point.is_some(),
            script.0
        ));
        EmitterId(emitter.0 + 0x100)
    }
    fn update_weather(&mut self) {
        unreachable!()
    }
    fn update_shared_emitters(&mut self) {
        unreachable!()
    }
    fn update_emitters(&mut self) {
        unreachable!()
    }
    fn add_emitter(&mut self, _: i32) -> EmitterId {
        unreachable!()
    }
    fn debris_emitter(&mut self, _: u8) -> EmitterId {
        unreachable!()
    }
    fn create_from_script(
        &mut self,
        _: &Vec3,
        _: Option<&Vec3>,
        _: f32,
        _: i32,
        _: ParticleScriptRef,
    ) -> EmitterId {
        unreachable!()
    }
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32) {
        self.log.push(format!("spawn {} {count}", emitter.0));
    }
    fn configure_emitter(&mut self, _: EmitterId, _: EmitterSetting) {
        unreachable!()
    }
    fn draw_emitters_second_pass(&mut self, _: &mut DisplayList) {
        unreachable!()
    }
    fn draw_emitters_first_pass(&mut self, _: &mut DisplayList) {
        unreachable!()
    }
    fn draw_weather(&mut self) {
        unreachable!()
    }
}

impl WaterServices for TestWorld {
    fn set_emitter_max_y(&mut self, emitter: EmitterId, max_y: i16) {
        self.log.push(format!("max_y {} {max_y}", emitter.0));
    }
    fn set_emitter_min_y(&mut self, emitter: EmitterId, min_y: i16) {
        self.log.push(format!("min_y {} {min_y}", emitter.0));
    }
    fn set_emitter_box_range(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]) {
        self.log.push(format!("box {} {min:?} {max:?}", emitter.0));
    }
    fn set_bounce_hook(&mut self, emitter: EmitterId, hook: BounceHook<Self>) {
        self.log.push(format!("hook {}", emitter.0));
        self.hook = Some(hook);
    }
    fn set_emitter_water_source(&mut self, emitter: EmitterId, source: i32, offset: i16) {
        self.log
            .push(format!("water {} {source} {offset}", emitter.0));
    }
    fn set_emitter_origin_height(&mut self, emitter: EmitterId, height: i16) {
        self.log.push(format!("origin {} {height}", emitter.0));
    }
    fn snap_to_map(&mut self, position: &mut Vec3, height: f32) -> u32 {
        self.log.push(format!("snap {} {height}", position.y));
        match self.snap {
            Some((found, to)) => {
                *position = to;
                found
            }
            None => 0,
        }
    }
    fn surface_below(
        &mut self,
        position: &Vec3,
        water: u32,
        surface: &mut i32,
        height: &mut f32,
    ) -> bool {
        self.log.push(format!("below {} water {water}", position.y));
        match self.below {
            Some((found, at)) => {
                *surface = found;
                *height = at;
                true
            }
            None => false,
        }
    }
    fn surface_at(&mut self, position: &Vec3, surface: &mut i32, height: &mut f32) {
        self.log.push(format!("at {}", position.y));
        *surface = self.at.0;
        *height = self.at.1;
    }
    fn spawn_ripple(&mut self, size: i32, position: &Vec3) {
        self.log.push(format!(
            "ripple {size} {} {} {}",
            position.x, position.y, position.z
        ));
    }
    fn camera_position(&mut self) -> Vec3 {
        self.log.push("camera".to_string());
        self.camera
    }
    fn water_script(&mut self, script: WaterScript) -> ParticleScriptRef {
        ParticleScriptRef(script as u16)
    }
}

fn script_id(script: WaterScript) -> u16 {
    script as u16
}

const POSITION: Vec3 = Vec3 {
    x: 10.0,
    y: 20.0,
    z: 30.0,
};

#[test]
fn air_bubbles_set_the_emitter_in_the_order_of_the_original() {
    let mut world = TestWorld::default();
    let emitter = spawn_air_bubbles(&mut world, &POSITION, 7.9, 100.9, 2.5);
    let slot = EMITTER + AIR_BUBBLE_SLOT;
    assert_eq!(
        world.log,
        vec![
            format!("slot {AIR_BUBBLE_SLOT}"),
            format!("max_y {slot} 100"),
            format!("box {slot} [-7, 0, -7] [7, 0, 7]"),
            format!("hook {slot}"),
            format!(
                "run {slot} Some((10.0, 20.0, 30.0)) false 2.5 script {}",
                script_id(WaterScript::AirBubbles)
            ),
        ]
    );
    assert_eq!(emitter, EmitterId(slot + 0x100));
}

#[test]
fn air_bubble_lengths_are_cut_to_sixteen_bits() {
    let mut world = TestWorld::default();
    spawn_air_bubbles(&mut world, &POSITION, 32768.0, -32769.9, 1.0);
    let slot = EMITTER + AIR_BUBBLE_SLOT;
    assert!(world.log.contains(&format!("max_y {slot} 32767")));
    assert!(world.log.contains(&format!(
        "box {slot} [-32768, 0, -32768] [-32768, 0, -32768]"
    )));
}

#[test]
#[should_panic(expected = "floating-point exception")]
fn air_bubbles_stop_at_an_unconvertible_ceiling() {
    let mut world = TestWorld::default();
    spawn_air_bubbles(&mut world, &POSITION, 1.0, f32::NAN, 1.0);
}

#[test]
fn the_pop_hook_is_the_one_function_both_presets_set() {
    let mut world = TestWorld::default();
    spawn_air_bubbles(&mut world, &POSITION, 1.0, 1.0, 1.0);
    let hook = world.hook.take().expect("hook set");
    assert!(std::ptr::fn_addr_eq(
        hook,
        ripple_where_landed::<TestWorld> as BounceHook<TestWorld>
    ));
    spawn_splash(&mut world, &POSITION, 1.0);
    let hook = world.hook.take().expect("hook set");
    assert!(std::ptr::fn_addr_eq(
        hook,
        ripple_where_landed::<TestWorld> as BounceHook<TestWorld>
    ));
}

#[test]
fn the_hook_asks_for_a_ripple_of_size_zero_at_the_position() {
    let mut world = TestWorld::default();
    ripple_where_landed(&mut world, &POSITION);
    assert_eq!(world.log, vec!["ripple 0 10 20 30".to_string()]);
}

#[test]
fn a_ripple_without_water_flags_searches_the_map() {
    let mut world = TestWorld {
        snap: Some((9, Vec3::new(1.0, 2.0, 3.0))),
        ..TestWorld::default()
    };
    spawn_ripple(&mut world, RippleSize(2), &POSITION);
    let slot = EMITTER + RIPPLE_SLOT;
    assert_eq!(
        world.log,
        vec![
            "snap 20 50".to_string(),
            "below 2 water 9".to_string(),
            format!("slot {RIPPLE_SLOT}"),
            format!("water {slot} 0 0"),
            format!(
                "run {slot} Some((1.0, 5.0, 3.0)) false 1 script {}",
                script_id(WaterScript::RippleCommon)
            ),
            format!(
                "run {slot} None false 1 script {}",
                script_id(RIPPLE_SIZE_SCRIPTS[2])
            ),
            format!("spawn {} 1", slot),
        ]
    );
}

#[test]
fn a_ripple_finds_nothing_when_the_map_has_nothing() {
    let mut world = TestWorld::default();
    spawn_ripple(&mut world, RippleSize(0), &POSITION);
    assert_eq!(world.log, vec!["snap 20 50".to_string()]);
}

#[test]
fn a_water_flag_skips_the_map_and_lifts_the_position_by_one() {
    let mut world = TestWorld::default();
    spawn_ripple_with_flags(&mut world, RippleSize(4), &POSITION, 0x40);
    let slot = EMITTER + RIPPLE_SLOT;
    assert_eq!(world.log[0], "below 21 water 64");
    assert!(world.log.contains(&format!(
        "run {slot} Some((10.0, 24.0, 30.0)) false 1 script {}",
        script_id(WaterScript::RippleCommon)
    )));
    assert!(world.log.contains(&format!(
        "run {slot} None false 1 script {}",
        script_id(RIPPLE_SIZE_SCRIPTS[4])
    )));
    assert_eq!(world.log.last().unwrap(), &format!("spawn {slot} 1"));
}

#[test]
fn a_found_surface_sets_the_water_source_and_the_height() {
    let mut world = TestWorld {
        below: Some((5, 100.7)),
        ..TestWorld::default()
    };
    let found = ripple_at(&mut world, RippleSize(1), &POSITION, 1);
    let slot = EMITTER + RIPPLE_SLOT;
    assert_eq!(found, Some(EmitterId(slot)));
    assert!(world.log.contains(&format!("water {slot} 5 103")));
    assert!(world.log.contains(&format!(
        "run {slot} Some((10.0, 103.7, 30.0)) false 1 script {}",
        script_id(WaterScript::RippleCommon)
    )));
}

#[test]
fn the_surface_search_gives_the_surface_back() {
    let mut world = TestWorld {
        below: Some((5, 100.0)),
        ..TestWorld::default()
    };
    let mut position = POSITION;
    let mut surface = 77;
    assert!(find_water_surface(
        &mut world,
        &mut position,
        1,
        &mut surface
    ));
    assert_eq!(surface, 5);
    assert_eq!(position.y, 100.0);
    let mut world = TestWorld::default();
    let mut surface = 77;
    assert!(find_water_surface(
        &mut world,
        &mut POSITION.clone(),
        1,
        &mut surface
    ));
    assert_eq!(surface, 0);
}

#[test]
fn a_ripple_that_is_only_placed_spawns_nothing() {
    let mut world = TestWorld {
        snap: Some((1, POSITION)),
        ..TestWorld::default()
    };
    place_ripple(&mut world, RippleSize(3), &POSITION);
    assert!(!world.log.iter().any(|line| line.starts_with("spawn ")));
    let before = world.log.len();
    place_ripple_with_flags(&mut world, RippleSize(3), &POSITION, 2);
    assert!(
        !world.log[before..]
            .iter()
            .any(|line| line.starts_with("spawn "))
    );
    assert!(
        world.log[before..]
            .iter()
            .any(|line| line.starts_with("below 21 water 2"))
    );
}

#[test]
#[should_panic(expected = "ripple size outside the table")]
fn a_size_past_the_table_panics() {
    let mut world = TestWorld {
        snap: Some((1, POSITION)),
        ..TestWorld::default()
    };
    spawn_ripple(&mut world, RippleSize(5), &POSITION);
}

#[test]
#[should_panic(expected = "ripple size outside the table")]
fn a_negative_size_panics() {
    let mut world = TestWorld {
        snap: Some((1, POSITION)),
        ..TestWorld::default()
    };
    spawn_ripple(&mut world, RippleSize(-1), &POSITION);
}

#[test]
fn the_ripple_height_is_set_on_the_ripple_slot() {
    let mut world = TestWorld::default();
    set_ripple_height(&mut world, 40000.5);
    assert_eq!(
        world.log,
        vec![
            format!("slot {RIPPLE_SLOT}"),
            format!("origin {} -25536", EMITTER + RIPPLE_SLOT)
        ]
    );
}

#[test]
fn a_splash_sets_its_box_and_floor() {
    let mut world = TestWorld::default();
    let emitter = spawn_splash(&mut world, &POSITION, 8.9);
    let slot = EMITTER + SPLASH_SLOT;
    assert_eq!(
        world.log,
        vec![
            format!("slot {SPLASH_SLOT}"),
            format!("box {slot} [-8, 0, -8] [8, 0, 8]"),
            format!("min_y {slot} 20"),
            format!("hook {slot}"),
            format!(
                "run {slot} Some((10.0, 20.0, 30.0)) false 1 script {}",
                script_id(WaterScript::Splash)
            ),
        ]
    );
    assert_eq!(emitter, EmitterId(slot + 0x100));
}

#[test]
fn the_double_splash_runs_a_second_burst_on_the_splash_emitter() {
    let mut world = TestWorld::default();
    spawn_double_splash(&mut world, &POSITION);
    let slot = EMITTER + SPLASH_SLOT;
    assert!(
        world
            .log
            .contains(&format!("box {slot} [-20, 0, -20] [20, 0, 20]"))
    );
    assert_eq!(
        world.log.last().unwrap(),
        &format!(
            "run {} None false 1 script {}",
            slot + 0x100,
            script_id(WaterScript::SplashSecondBurst)
        )
    );
}

#[test]
fn the_flat_splash_moves_towards_the_camera() {
    let mut world = TestWorld {
        at: (0, 50.0),
        camera: Vec3::new(10.0, 500.0, 130.0),
        ..TestWorld::default()
    };
    spawn_flat_splash(&mut world, &POSITION);
    let slot = EMITTER + FLAT_SPLASH_SLOT;
    assert_eq!(
        world.log,
        vec![
            "at 20".to_string(),
            "camera".to_string(),
            format!("slot {FLAT_SPLASH_SLOT}"),
            format!(
                "run {slot} Some((10.0, 64.0, 50.0)) false 1 script {}",
                script_id(WaterScript::FlatSplash)
            ),
            format!("spawn {} 1", slot + 0x100),
        ]
    );
}

#[test]
fn the_flat_splash_stays_put_with_the_camera_straight_above_or_at_the_point() {
    for camera in [Vec3::new(10.0, 900.0, 30.0), Vec3::new(10.0, 64.0, 30.0)] {
        let mut world = TestWorld {
            at: (0, 50.0),
            camera,
            ..TestWorld::default()
        };
        flat_splash_emitter(&mut world, &POSITION);
        let slot = EMITTER + FLAT_SPLASH_SLOT;
        assert!(world.log.contains(&format!(
            "run {slot} Some((10.0, 64.0, 30.0)) false 1 script {}",
            script_id(WaterScript::FlatSplash)
        )));
    }
}

#[test]
fn the_flat_splash_sets_the_water_source_for_a_surface() {
    let mut world = TestWorld {
        at: (6, 50.0),
        camera: Vec3::new(10.0, 0.0, 130.0),
        ..TestWorld::default()
    };
    flat_splash_emitter(&mut world, &POSITION);
    let slot = EMITTER + FLAT_SPLASH_SLOT;
    let source = world
        .log
        .iter()
        .position(|line| line == &format!("water {slot} 6 64"))
        .expect("water source set");
    let run = world
        .log
        .iter()
        .position(|line| line.starts_with("run "))
        .unwrap();
    assert!(source < run);
}

#[test]
fn the_smoke_puff_runs_its_script_on_slot_eight() {
    let mut world = TestWorld::default();
    let emitter = spawn_smoke_puff(&mut world, &POSITION);
    let slot = EMITTER + SMOKE_PUFF_SLOT;
    assert_eq!(
        world.log,
        vec![
            format!("slot {SMOKE_PUFF_SLOT}"),
            format!(
                "run {slot} Some((10.0, 20.0, 30.0)) false 1 script {}",
                script_id(WaterScript::SmokePuff)
            ),
        ]
    );
    assert_eq!(emitter, EmitterId(slot + 0x100));
}
