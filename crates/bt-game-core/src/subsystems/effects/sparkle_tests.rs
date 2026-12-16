//! Unit tests of the sparkle presets and the generic presets: a test world that logs every service call (the order of calls is
//! behaviour).

use super::{
    AMBIENT_SPRITE_COUNT, GOLD_SLOT_CAPACITY, SparkleKind, SparkleScript, SparkleServices,
    SparkleState, ambient_sparkle_entry, follow_path, release_gold_sparkle_slot,
    reserve_gold_sparkle_slot, spawn_gold_twinkle, spawn_slow_twinkle, spawn_sparkle,
    spawn_sparkle_at_short, spawn_twinkle, update_ambient_sparkle,
};
use crate::actors::framework::array::{Actor, ActorIndex, Actors};
use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use crate::actors::framework::snapshot::PathFollowerState;
use crate::actors::framework::world::{
    ActorWorld, EmitterSetting, Framework, ParticleScriptRef, ParticleWorld, PathWorld,
};
use crate::subsystems::effects::ambient_kit_test_world::install_sine_table;
use crate::subsystems::effects::generic_presets::{
    GenericPresets, GenericScript, explosion_script, jiggy_script, pillar_debris_script,
    unused_preset_script,
};
use crate::subsystems::effects::{Effects, EffectsState};
use crate::subsystems::paths::PathId;
use crate::subsystems::paths::timed_spline::TimedSpline;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::vec3::{IntVec3, ShortVec3, Vec3};
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;
use bt_render::particles::shared_emitters::SlotId;
use std::collections::VecDeque;

/// A world with scripted answers and a log.
#[derive(Default)]
struct TestWorld {
    log: Vec<String>,
    effects: Effects,
    framework: Framework,
    /// What `reserve_shared_slot` answers.
    reserved: SlotId,
    /// The presets of the table: `None` for an entry without a script.
    presets: Vec<Option<u16>>,
    ints: VecDeque<i32>,
    floats: VecDeque<f32>,
    camera: Vec3,
}

const EMITTER: u32 = 0x1000;
const ACTOR: ActorIndex = ActorIndex(0);

fn script_id(script: SparkleScript) -> u16 {
    script as u16 + 0x100
}

const POSITION: Vec3 = Vec3 {
    x: 10.0,
    y: 20.0,
    z: 30.0,
};

impl TestWorld {
    fn new() -> TestWorld {
        install_sine_table();
        TestWorld {
            framework: Framework {
                actors: Actors::from_actors(vec![Actor::default()]),
                ..Framework::default()
            },
            presets: (0..21).map(|k| Some(0x200 + k)).collect(),
            ..TestWorld::default()
        }
    }
}

impl EffectsState for TestWorld {
    fn effects(&self) -> &Effects {
        &self.effects
    }
    fn effects_mut(&mut self) -> &mut Effects {
        &mut self.effects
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
        unreachable!()
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!()
    }
}

impl PathWorld for TestWorld {
    fn init_path_followers(&mut self) {
        unreachable!()
    }
    fn free_path_followers(&mut self) {
        unreachable!()
    }
    fn path_focus(&mut self, _: ActorIndex) -> u32 {
        unreachable!()
    }
    fn release_path_focus(&mut self, _: u32) {
        unreachable!()
    }
    fn release_path_follower(&mut self, _: ActorIndex) {
        unreachable!()
    }
    fn find_path_through(&mut self, _: &IntVec3, _: &IntVec3) -> PathId {
        unreachable!()
    }
    fn find_path_at(&mut self, _: &IntVec3) -> PathId {
        unreachable!()
    }
    fn acquire_path_follower(&mut self, _: ActorIndex) {
        unreachable!()
    }
    fn set_follower_path(&mut self, _: ActorIndex, _: PathId, _: f32) {
        unreachable!()
    }
    fn path_parameter(&mut self, _: PathId, _: &Vec3) -> f32 {
        unreachable!()
    }
    fn path_follower_state(&mut self, _: ActorIndex) -> PathFollowerState {
        unreachable!()
    }
    fn restore_path_follower(&mut self, _: &mut Actor, _: &PathFollowerState) {
        unreachable!()
    }
    fn follow_path(&mut self, actor: ActorIndex) {
        self.log.push(format!("follow {}", actor.0));
    }
    fn advance_path_clock(&mut self) {
        unreachable!()
    }
    fn path_position(&mut self, _: PathId, _: f32) -> Vec3 {
        unreachable!()
    }
    fn path_tangent(&mut self, _: PathId, _: f32) -> Vec3 {
        unreachable!()
    }
    fn path_arc_length(&mut self, _: PathId, _: f32, _: f32, _: i32) -> f32 {
        unreachable!()
    }
    fn advance_path_parameter(&mut self, _: PathId, _: f32, _: f32) -> f32 {
        unreachable!()
    }
    fn visible_path_parameter(&mut self, _: PathId, _: f32, _: &Vec3, _: SurfaceFlags) -> f32 {
        unreachable!()
    }
    fn find_path_at_point(&mut self, _: &Vec3) -> PathId {
        unreachable!()
    }
    fn advance_timed_spline(&mut self, _: &mut TimedSpline, _: f32, _: f32) {
        unreachable!()
    }
    fn new_timed_spline(&mut self, _: i32, _: i32, _: i32) -> TimedSpline {
        unreachable!()
    }
}

impl ParticleWorld for TestWorld {
    fn slot_emitter(&mut self, _: u32) -> EmitterId {
        unreachable!()
    }
    fn set_emitter_asset(&mut self, emitter: EmitterId, asset: u16) {
        self.log.push(format!("asset {} {asset:#x}", emitter.0));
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
        let to = point.map(|p| (p.x, p.y, p.z));
        self.log.push(format!(
            "run {} {at:?} {to:?} {scale} script {:#x}",
            emitter.0, script.0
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
    fn add_emitter(&mut self, capacity: i32) -> EmitterId {
        self.log.push(format!("add {capacity}"));
        EmitterId(EMITTER)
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

impl SparkleServices for TestWorld {
    fn reserve_shared_slot(&mut self, capacity: i32) -> SlotId {
        self.log.push(format!("reserve {capacity}"));
        self.reserved
    }
    fn release_shared_slot(&mut self, slot: SlotId) {
        self.log.push(format!("release {slot:?}"));
    }
    fn shared_slot_emitter(&mut self, slot: SlotId) -> EmitterId {
        self.log.push(format!("shared {slot:?}"));
        EmitterId(EMITTER + 1)
    }
    fn sparkle_preset(&mut self, kind: usize) -> Option<ParticleScriptRef> {
        self.log.push(format!("preset {kind}"));
        self.presets[kind].map(ParticleScriptRef)
    }
    fn sparkle_script(&mut self, script: SparkleScript) -> ParticleScriptRef {
        ParticleScriptRef(script_id(script))
    }
    fn ambient_sparkle_sprite(&mut self, index: usize) -> u16 {
        self.log.push(format!("sprite row {index}"));
        0x900 + index as u16
    }
    fn random_int(&mut self, low: i32, high: i32) -> i32 {
        self.log.push(format!("int {low} {high}"));
        self.ints.pop_front().expect("an int")
    }
    fn random_float(&mut self, low: f32, high: f32) -> f32 {
        self.log.push(format!("float {low:?} {high:?}"));
        self.floats.pop_front().expect("a float")
    }
    fn camera_position(&mut self) -> Vec3 {
        self.log.push("camera".to_string());
        self.camera
    }
}

impl GenericPresets for TestWorld {
    fn generic_script(&mut self, script: GenericScript) -> ParticleScriptRef {
        ParticleScriptRef(script as u16 + 0x300)
    }
}

#[test]
fn a_sparkle_runs_the_gold_script_then_the_kinds_on_the_same_emitter() {
    let mut world = TestWorld::new();
    world.effects.sparkle.gold_slot = SlotId::from_number(7);
    spawn_sparkle(&mut world, &POSITION, SparkleKind(3));
    let gold = script_id(SparkleScript::GoldSparkle);
    assert_eq!(
        world.log,
        vec![
            "shared SlotId(7)".to_string(),
            format!(
                "run {} Some((10.0, 20.0, 30.0)) None 1 script {gold:#x}",
                EMITTER + 1
            ),
            "preset 3".to_string(),
            format!(
                "run {} Some((10.0, 20.0, 30.0)) None 1 script {:#x}",
                EMITTER + 1 + 0x100,
                0x203
            ),
        ]
    );
}

#[test]
fn a_kind_without_a_script_keeps_the_gold_sparkle() {
    let mut world = TestWorld::new();
    world.presets[20] = None;
    spawn_sparkle(&mut world, &POSITION, SparkleKind(20));
    assert_eq!(world.log.len(), 3);
    assert_eq!(world.log[2], "preset 20");
}

#[test]
fn the_table_has_21_kinds_and_the_first_and_last_are_fine() {
    let mut world = TestWorld::new();
    spawn_sparkle(&mut world, &POSITION, SparkleKind(0));
    assert_eq!(world.log[2], "preset 0");
    spawn_sparkle(&mut world, &POSITION, SparkleKind(SparkleKind::COUNT - 1));
    assert!(world.log.last().unwrap().contains("0x214"));
}

#[test]
#[should_panic(expected = "sparkle kind outside the table")]
fn a_kind_past_the_table_panics() {
    spawn_sparkle(&mut TestWorld::new(), &POSITION, SparkleKind(21));
}

#[test]
#[should_panic(expected = "sparkle kind outside the table")]
fn a_negative_kind_panics() {
    spawn_sparkle(&mut TestWorld::new(), &POSITION, SparkleKind(-1));
}

#[test]
fn the_gold_sparkle_has_run_before_the_panic() {
    let mut world = TestWorld::new();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        spawn_sparkle(&mut world, &POSITION, SparkleKind(21));
    }));
    assert!(result.is_err());
    assert_eq!(world.log.len(), 2);
}

#[test]
fn a_sparkle_at_shorts_is_converted_to_floats() {
    let mut world = TestWorld::new();
    spawn_sparkle_at_short(
        &mut world,
        &ShortVec3 {
            x: 10,
            y: -20,
            z: 30,
        },
        SparkleKind(1),
    );
    assert_eq!(
        world.log[1],
        format!(
            "run {} Some((10.0, -20.0, 30.0)) None 1 script {:#x}",
            EMITTER + 1,
            script_id(SparkleScript::GoldSparkle)
        )
    );
    assert_eq!(world.log[2], "preset 1");
}

#[test]
fn releasing_gives_the_cache_the_gold_slot() {
    let mut world = TestWorld::new();
    release_gold_sparkle_slot(&mut world);
    assert_eq!(world.log, vec!["release SlotId(0)"]);
    world.effects.sparkle.gold_slot = SlotId::from_number(9);
    world.log.clear();
    release_gold_sparkle_slot(&mut world);
    assert_eq!(world.log, vec!["release SlotId(9)"]);
}

#[test]
fn reserving_keeps_the_caches_answer_also_none() {
    let mut world = TestWorld::new();
    world.reserved = SlotId::from_number(5);
    reserve_gold_sparkle_slot(&mut world);
    assert_eq!(world.log, vec![format!("reserve {GOLD_SLOT_CAPACITY}")]);
    assert_eq!(
        world.effects.sparkle,
        SparkleState {
            gold_slot: SlotId::from_number(5)
        }
    );
    world.reserved = SlotId::NONE;
    reserve_gold_sparkle_slot(&mut world);
    assert_eq!(world.effects.sparkle.gold_slot, SlotId::NONE);
    assert_eq!(GOLD_SLOT_CAPACITY, 0x14);
}

#[test]
fn a_twinkle_adds_runs_draws_and_spawns_one_particle() {
    let mut world = TestWorld::new();
    spawn_twinkle(&mut world, &POSITION, 0x1_09E5);
    assert_eq!(
        world.log,
        vec![
            "add 1".to_string(),
            format!(
                "run {EMITTER} Some((10.0, 20.0, 30.0)) None 1 script {:#x}",
                script_id(SparkleScript::Twinkle)
            ),
            format!("asset {EMITTER} 0x9e5"),
            format!("spawn {EMITTER} 1"),
        ]
    );
}

#[test]
fn the_sprite_of_a_twinkle_keeps_its_low_16_bits() {
    let mut world = TestWorld::new();
    spawn_slow_twinkle(&mut world, &POSITION, -1);
    assert_eq!(world.log[2], format!("asset {EMITTER} 0xffff"));
    assert!(world.log[1].ends_with(&format!("{:#x}", script_id(SparkleScript::SlowTwinkle))));
}

#[test]
fn the_gold_twinkle_is_a_twinkle_of_the_gold_sprite() {
    let mut world = TestWorld::new();
    spawn_gold_twinkle(&mut world, &POSITION);
    assert_eq!(world.log[2], format!("asset {EMITTER} 0x9e2"));
    assert!(world.log[1].ends_with(&format!("{:#x}", script_id(SparkleScript::Twinkle))));
}

#[test]
fn the_ambient_sparkle_appears_on_the_cameras_side_and_falls() {
    let mut world = TestWorld::new();
    world.framework.actors.get_mut(ACTOR).position = POSITION;
    world.camera = Vec3 {
        x: 10.0,
        y: 20.0,
        z: 130.0,
    };
    world.ints.push_back(2);
    world.floats.push_back(0.0);
    world.floats.push_back(7.0);
    update_ambient_sparkle(&mut world, ACTOR);
    assert_eq!(
        world.log,
        vec![
            format!("int 0 {AMBIENT_SPRITE_COUNT}"),
            "add 1".to_string(),
            "sprite row 2".to_string(),
            format!("asset {EMITTER} 0x902"),
            "camera".to_string(),
            "float -90.0 90.0".to_string(),
            "float 0.0 120.0".to_string(),
            format!(
                "run {EMITTER} Some((10.0, 27.0, 70.0)) Some((10.0, -180.0, 30.0)) 1 script {:#x}",
                script_id(SparkleScript::AmbientSparkle)
            ),
        ]
    );
}

#[test]
fn the_ambient_sparkle_turns_the_cameras_direction_by_the_draw() {
    let mut world = TestWorld::new();
    world.camera = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 100.0,
    };
    world.ints.push_back(0);
    world.floats.push_back(90.0);
    world.floats.push_back(0.0);
    update_ambient_sparkle(&mut world, ACTOR);
    let run = world.log.last().unwrap();
    assert!(run.contains("Some((40.0, 0.0, "), "{run}");
}

#[test]
fn the_descriptor_has_the_update_and_the_alternative_update() {
    let info = ambient_sparkle_entry::<TestWorld>();
    assert!(std::ptr::fn_addr_eq(
        info.update.expect("an update"),
        update_ambient_sparkle::<TestWorld> as fn(&mut TestWorld, ActorIndex)
    ));
    assert!(std::ptr::fn_addr_eq(
        info.alternative_update.expect("an alternative update"),
        follow_path::<TestWorld> as fn(&mut TestWorld, ActorIndex)
    ));
    assert!(!std::ptr::fn_addr_eq(
        info.update.expect("an update"),
        follow_path::<TestWorld> as fn(&mut TestWorld, ActorIndex)
    ));
    assert!(info.draw.is_none() && info.on_remove.is_none() && info.first_update.is_none());
}

#[test]
fn the_alternative_update_follows_the_path() {
    let mut world = TestWorld::new();
    follow_path(&mut world, ActorIndex(3));
    assert_eq!(world.log, vec!["follow 3"]);
}

#[test]
fn the_generic_getters_name_their_scripts() {
    let mut world = TestWorld::new();
    assert_eq!(pillar_debris_script(&mut world), ParticleScriptRef(0x300));
    assert_eq!(jiggy_script(&mut world), ParticleScriptRef(0x301));
    assert_eq!(explosion_script(&mut world), ParticleScriptRef(0x302));
    assert_eq!(unused_preset_script(&mut world), ParticleScriptRef(0x303));
}
