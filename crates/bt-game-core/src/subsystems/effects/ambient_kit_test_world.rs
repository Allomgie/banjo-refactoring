//! A world for the unit tests of the ambient kinds: one actor, the point blocks in plain fields, the
//! services logged by name (the order of calls is behaviour) and answered from scripts.

use super::ambient_kit::{
    AmbientBlocks, AmbientCue, AmbientRandom, AmbientScript, AmbientServices, DripPoint,
    HeightProbe, LandingHook,
};
use crate::actors::framework::array::{Actor, ActorIndex, Actors};
use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use crate::actors::framework::world::{ActorWorld, Framework};
use crate::world::spatial::ZoneVolume;
use bt_audio::sfx::SourceId;
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;
use std::collections::VecDeque;

/// The actor of the tests.
pub const ACTOR: ActorIndex = ActorIndex(0);

/// Installs a sine table that the tests compute.
pub fn install_sine_table() {
    let words: Vec<u32> = (0..SINE_TABLE_LEN)
        .map(|k| {
            let exact = match k {
                0 | 1024 => Some(0.0),
                512 => Some(1.0),
                1536 => Some(-1.0),
                _ => None,
            };
            exact
                .unwrap_or_else(|| (k as f32 * std::f32::consts::TAU / SINE_TABLE_LEN as f32).sin())
                .to_bits()
        })
        .collect();
    SineTable::from_words(&words).expect("2048 words").install();
}

/// The world of the tests.
#[derive(Default)]
pub struct TestWorld {
    pub framework: Framework,
    pub floor_points: Vec<Vec3>,
    pub drip_points: Vec<DripPoint>,
    /// The calls, by name and arguments.
    pub log: Vec<String>,
    pub delta: f32,
    /// The answers of the random draws.
    pub floats: VecDeque<f32>,
    pub ints: VecDeque<i32>,
    pub units: VecDeque<f32>,
    pub chances: VecDeque<bool>,
    /// The answers of the probes.
    pub floor: Option<f32>,
    pub water: Option<f32>,
    pub ray: Option<Vec3>,
    pub visible: bool,
    pub camera: Vec3,
    pub volumes: Vec<ZoneVolume>,
    pub point: Vec3,
    pub map: i32,
    pub flag: bool,
    pub rain: i32,
    pub raining: bool,
    /// The landing hooks set, in order.
    pub hooks: Vec<LandingHook<TestWorld>>,
}

impl TestWorld {
    /// A world with one actor.
    pub fn new() -> TestWorld {
        install_sine_table();
        TestWorld {
            framework: Framework {
                actors: Actors::from_actors(vec![Actor::default()]),
                ..Framework::default()
            },
            delta: 0.5,
            ..TestWorld::default()
        }
    }

    /// The actor.
    pub fn actor(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(ACTOR)
    }

    /// The logged calls.
    pub fn calls(&self) -> Vec<&str> {
        self.log.iter().map(String::as_str).collect()
    }
}

impl ActorWorld for TestWorld {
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

impl AmbientBlocks for TestWorld {
    fn floor_point(&mut self, _: ActorIndex, index: usize) -> Option<Vec3> {
        self.floor_points.get(index).copied()
    }

    fn set_floor_point(&mut self, _: ActorIndex, index: usize, point: &Vec3) {
        self.log.push(format!("set_floor_point {index}"));
        if self.floor_points.len() <= index {
            self.floor_points.resize(index + 1, Vec3::ZERO);
        }
        self.floor_points[index] = *point;
    }

    fn drip_point(&mut self, _: ActorIndex, index: usize) -> Option<DripPoint> {
        self.drip_points.get(index).copied()
    }

    fn set_drip_point(&mut self, _: ActorIndex, index: usize, point: &DripPoint) {
        self.drip_points[index] = *point;
    }

    fn resize_drip_points(&mut self, _: ActorIndex, count: usize) {
        self.log.push(format!("resize {count}"));
        self.drip_points.resize(count, DripPoint::default());
    }
}

impl AmbientRandom for TestWorld {
    fn frame_delta(&mut self) -> f32 {
        self.delta
    }

    fn random_float(&mut self, low: f32, high: f32) -> f32 {
        self.log.push(format!("random_float {low} {high}"));
        self.floats.pop_front().expect("a scripted float")
    }

    fn random_int(&mut self, low: i32, high: i32) -> i32 {
        self.log.push(format!("random_int {low} {high}"));
        self.ints.pop_front().expect("a scripted int")
    }

    fn random_unit(&mut self) -> f32 {
        self.log.push("random_unit".to_string());
        self.units.pop_front().expect("a scripted unit draw")
    }

    fn chance(&mut self, probability: f32) -> bool {
        self.log.push(format!("chance {probability}"));
        self.chances.pop_front().expect("a scripted chance")
    }
}

impl AmbientServices for TestWorld {
    fn add_emitter(&mut self, capacity: i32) -> EmitterId {
        self.log.push(format!("add_emitter {capacity}"));
        EmitterId(7)
    }

    fn slot_emitter(&mut self, slot: i32) -> EmitterId {
        self.log.push(format!("slot_emitter {slot}"));
        EmitterId(8)
    }

    fn run_script(
        &mut self,
        emitter: Option<EmitterId>,
        position: &Vec3,
        target: Option<&Vec3>,
        scale: f32,
        script: AmbientScript,
    ) {
        self.log.push(format!(
            "run_script {:?} {:?} {:?} {:?} {scale} {script:?}",
            emitter.map(|e| e.0),
            position,
            target,
            ()
        ));
    }

    fn spawn_particles(&mut self, emitter: EmitterId, count: i32) {
        self.log
            .push(format!("spawn_particles {} {count}", emitter.0));
    }

    fn set_emitter_max_y(&mut self, emitter: EmitterId, max_y: i16) {
        self.log.push(format!("max_y {} {max_y}", emitter.0));
    }

    fn set_emitter_min_y(&mut self, emitter: EmitterId, min_y: i16) {
        self.log.push(format!("min_y {} {min_y}", emitter.0));
    }

    fn set_emitter_box_range(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]) {
        self.log.push(format!("box {} {min:?} {max:?}", emitter.0));
    }

    fn set_landing_hook(&mut self, emitter: EmitterId, hook: LandingHook<Self>) {
        self.log.push(format!("hook {}", emitter.0));
        self.hooks.push(hook);
    }

    fn update_loop_sound_in_range(
        &mut self,
        _: ActorIndex,
        position: &Vec3,
        enable: bool,
        range: i32,
        sound: AmbientCue,
    ) {
        self.log
            .push(format!("loop {position:?} {enable} {range} {sound:?}"));
    }

    fn set_source_volume(&mut self, source: SourceId, volume: i32) {
        self.log.push(format!("volume {} {volume}", source.0));
    }

    fn play_one_shot(&mut self, _: ActorIndex, position: &Vec3, sound: AmbientCue) {
        self.log.push(format!("one_shot {position:?} {sound:?}"));
    }

    fn play_packed_sound(&mut self, packed: u32, position: &Vec3, volume_word: u32) {
        self.log
            .push(format!("packed {packed:#x} {position:?} {volume_word:#x}"));
    }

    fn spawn_ripple(&mut self, size: i32, position: &Vec3) {
        self.log.push(format!("ripple {size} {position:?}"));
    }

    fn floor_below(&mut self, position: &Vec3, up: f32, down: f32) -> HeightProbe {
        self.log.push(format!("floor {position:?} {up} {down}"));
        self.floor
            .map_or(HeightProbe::default(), |height| HeightProbe {
                found: true,
                height,
            })
    }

    fn water_surface(&mut self, position: &Vec3, up: f32, down: f32) -> HeightProbe {
        self.log.push(format!("water {position:?} {up} {down}"));
        self.water
            .map_or(HeightProbe::default(), |height| HeightProbe {
                found: true,
                height,
            })
    }

    fn ray_cast(&mut self, from: &Vec3, to: &Vec3, filter: u32) -> Option<Vec3> {
        self.log.push(format!("ray {from:?} {to:?} {filter:#x}"));
        self.ray
    }

    fn sphere_visible(&mut self, position: &Vec3, radius: f32) -> bool {
        self.log.push(format!("visible {position:?} {radius}"));
        self.visible
    }

    fn camera_position(&mut self) -> Vec3 {
        self.camera
    }

    fn territory_volume_count(&mut self, group: i32) -> u32 {
        self.log.push(format!("volume_count {group}"));
        self.volumes.len() as u32
    }

    fn territory_volume(&mut self, group: i32, volume: i32) -> ZoneVolume {
        self.log.push(format!("volume {group} {volume}"));
        self.volumes[volume as usize]
    }

    fn random_territory_point(&mut self, group: i32) -> Vec3 {
        self.log.push(format!("territory_point {group}"));
        self.point
    }

    fn current_map(&mut self) -> i32 {
        self.map
    }

    fn game_flag(&mut self, flag: i32) -> bool {
        self.log.push(format!("flag {flag:#x}"));
        self.flag
    }

    fn start_state(&mut self, _: ActorIndex, state: i32) {
        self.log.push(format!("start_state {state}"));
    }

    fn remove_actor_of_marker(&mut self, _: ActorIndex) {
        self.log.push("remove_actor".to_string());
    }

    fn rain_weather(&mut self) -> i32 {
        self.rain
    }

    fn is_raining(&mut self, _: i32) -> bool {
        self.raining
    }
}
