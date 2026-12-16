//! Unit tests of the egg effects: a test world that logs every service call (the order of calls is behaviour).

use super::{
    CLOCKWORK_SLOT, CLOCKWORK_SPRITE, EggBurstRow, EggScript, EggServices, FLAME_SLOT, GOLDEN_SLOT,
    GOLDEN_SPRITE, TRAIL_SLOT_11, TRAIL_SLOT_12, TRAIL_SPRITE_11, TRAIL_SPRITE_12, burst_row,
    spawn_clockwork_egg_trail, spawn_egg_burst, spawn_egg_smoke, spawn_egg_trail_slot11,
    spawn_egg_trail_slot12, spawn_fire_egg_flame, spawn_golden_egg_trail,
    spawn_moving_egg_trail_slot11, spawn_moving_egg_trail_slot12,
};
use crate::actors::framework::world::{EmitterSetting, ParticleScriptRef, ParticleWorld};
use crate::subsystems::effects::smoke_puff::SMOKE_PUFF_SLOT;
use crate::subsystems::effects::water::{BounceHook, WaterScript, WaterServices};
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

type TrailFn = fn(&mut TestWorld, &Vec3, f32) -> EmitterId;
type MovingTrailFn = fn(&mut TestWorld, &Vec3, &Vec3, f32);

#[derive(Default)]
struct TestWorld {
    log: Vec<String>,
    rows: Vec<EggBurstRow>,
}

const EMITTER: u32 = 0x1000;
const POSITION: Vec3 = Vec3 {
    x: 10.0,
    y: 20.0,
    z: 30.0,
};

fn row(kind: i16, sprite: i16, slot: i16) -> EggBurstRow {
    EggBurstRow { kind, sprite, slot }
}

fn script_id(script: EggScript) -> u16 {
    script as u16 + 0x400
}

impl TestWorld {
    fn with_rows(rows: &[EggBurstRow]) -> TestWorld {
        TestWorld {
            rows: rows.to_vec(),
            ..TestWorld::default()
        }
    }
}

impl ParticleWorld for TestWorld {
    fn slot_emitter(&mut self, slot: u32) -> EmitterId {
        self.log.push(format!("slot {slot:#x}"));
        EmitterId(EMITTER.wrapping_add(slot))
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
            "run {} {at:?} {to:?} {scale:?} script {:#x}",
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
    fn configure_emitter(&mut self, emitter: EmitterId, setting: EmitterSetting) {
        self.log
            .push(format!("configure {} {setting:?}", emitter.0));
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

impl EggServices for TestWorld {
    fn burst_row(&mut self, index: usize) -> EggBurstRow {
        self.log.push(format!("row {index}"));
        self.rows[index]
    }
    fn set_emitter_asset_type_from(&mut self, emitter: EmitterId, sprite: u16) {
        self.log.push(format!("type {} {sprite:#x}", emitter.0));
    }
    fn egg_script(&mut self, script: EggScript) -> ParticleScriptRef {
        ParticleScriptRef(script_id(script))
    }
}

impl WaterServices for TestWorld {
    fn set_emitter_max_y(&mut self, _: EmitterId, _: i16) {
        unreachable!()
    }
    fn set_emitter_min_y(&mut self, _: EmitterId, _: i16) {
        unreachable!()
    }
    fn set_emitter_box_range(&mut self, _: EmitterId, _: [i16; 3], _: [i16; 3]) {
        unreachable!()
    }
    fn set_bounce_hook(&mut self, _: EmitterId, _: BounceHook<Self>) {
        unreachable!()
    }
    fn set_emitter_water_source(&mut self, _: EmitterId, _: i32, _: i16) {
        unreachable!()
    }
    fn set_emitter_origin_height(&mut self, _: EmitterId, _: i16) {
        unreachable!()
    }
    fn snap_to_map(&mut self, _: &mut Vec3, _: f32) -> u32 {
        unreachable!()
    }
    fn surface_below(&mut self, _: &Vec3, _: u32, _: &mut i32, _: &mut f32) -> bool {
        unreachable!()
    }
    fn surface_at(&mut self, _: &Vec3, _: &mut i32, _: &mut f32) {
        unreachable!()
    }
    fn spawn_ripple(&mut self, _: i32, _: &Vec3) {
        unreachable!()
    }
    fn camera_position(&mut self) -> Vec3 {
        unreachable!()
    }
    fn water_script(&mut self, script: WaterScript) -> ParticleScriptRef {
        ParticleScriptRef(script as u16 + 0x500)
    }
}

const RUN_AT: &str = "Some((10.0, 20.0, 30.0))";

#[test]
fn the_burst_row_is_found_by_kind() {
    let mut world = TestWorld::with_rows(&[row(1, 0x611, 5), row(3, 0x71E, 0x28), row(0, 0, 0)]);
    assert_eq!(burst_row(&mut world, 3), row(3, 0x71E, 0x28));
    assert_eq!(world.log, vec!["row 0", "row 1"]);
}

#[test]
fn a_kind_the_table_lacks_falls_back_to_kind_1() {
    let mut world = TestWorld::with_rows(&[row(2, 0x71B, 0x26), row(1, 0x611, 5), row(0, 0, 0)]);
    assert_eq!(burst_row(&mut world, 9), row(1, 0x611, 5));
    assert_eq!(world.log, vec!["row 0", "row 1", "row 2", "row 0", "row 1"]);
}

#[test]
#[should_panic(expected = "egg burst table lacks kind 1")]
fn a_table_without_kind_1_panics() {
    burst_row(&mut TestWorld::with_rows(&[row(2, 1, 1), row(0, 0, 0)]), 9);
}

#[test]
fn a_negative_kind_is_compared_as_it_comes() {
    let mut world = TestWorld::with_rows(&[row(-3, 7, 8), row(1, 0x611, 5), row(0, 0, 0)]);
    assert_eq!(burst_row(&mut world, -3), row(-3, 7, 8));
}

#[test]
fn a_burst_runs_in_the_order_of_the_original() {
    let mut world = TestWorld::with_rows(&[row(1, 0x611, 5), row(0, 0, 0)]);
    spawn_egg_burst(&mut world, 1, &POSITION, 2.5);
    let slot = EMITTER + 5;
    assert_eq!(
        world.log,
        vec![
            "row 0".to_string(),
            "slot 0x5".to_string(),
            format!("type {slot} 0x611"),
            format!(
                "run {slot} {RUN_AT} {RUN_AT} 2.5 script {:#x}",
                script_id(EggScript::Burst)
            ),
            format!(
                "configure {} Origin(Vec3 {{ x: 10.0, y: 20.0, z: 30.0 }})",
                slot + 0x100
            ),
            format!("spawn {} 5", slot + 0x100),
        ]
    );
}

#[test]
fn a_negative_slot_is_sign_extended_to_the_service() {
    let mut world = TestWorld::with_rows(&[row(1, 0x611, -1), row(0, 0, 0)]);
    spawn_egg_burst(&mut world, 1, &POSITION, 1.0);
    assert_eq!(world.log[1], "slot 0xffffffff");
}

#[test]
fn the_trails_return_the_slots_emitter_and_draw_their_sprites() {
    let cases: [(TrailFn, u32, u16); 3] = [
        (spawn_egg_trail_slot12, TRAIL_SLOT_12, TRAIL_SPRITE_12),
        (spawn_egg_trail_slot11, TRAIL_SLOT_11, TRAIL_SPRITE_11),
        (spawn_clockwork_egg_trail, CLOCKWORK_SLOT, CLOCKWORK_SPRITE),
    ];
    for (trail, slot, sprite) in cases {
        let mut world = TestWorld::default();
        let emitter = trail(&mut world, &POSITION, 1.5);
        assert_eq!(emitter, EmitterId(EMITTER + slot));
        assert_eq!(
            world.log,
            vec![
                format!("slot {slot:#x}"),
                format!("asset {} {sprite:#x}", EMITTER + slot),
                format!(
                    "run {} {RUN_AT} None 1.5 script {:#x}",
                    EMITTER + slot,
                    script_id(EggScript::Trail)
                ),
            ]
        );
    }
    assert_eq!(
        (TRAIL_SLOT_12, TRAIL_SLOT_11, CLOCKWORK_SLOT),
        (0xC, 0xB, 0x21)
    );
    assert_eq!(
        (TRAIL_SPRITE_12, TRAIL_SPRITE_11, CLOCKWORK_SPRITE),
        (0x9E5, 0x9E0, 0x9E4)
    );
}

#[test]
fn the_fire_eggs_flame_runs_the_flame_script() {
    let mut world = TestWorld::default();
    let emitter = spawn_fire_egg_flame(&mut world, &POSITION, 0.5);
    assert_eq!(emitter, EmitterId(EMITTER + FLAME_SLOT));
    assert_eq!(
        world.log,
        vec![
            "slot 0x13".to_string(),
            format!(
                "run {} {RUN_AT} None 0.5 script {:#x}",
                EMITTER + FLAME_SLOT,
                script_id(EggScript::Flame)
            ),
        ]
    );
}

#[test]
fn the_smoke_without_a_velocity_runs_the_puff_and_the_script() {
    let mut world = TestWorld::default();
    let emitter = spawn_egg_smoke(&mut world, &POSITION, None, 3.0);
    let puff = EMITTER + SMOKE_PUFF_SLOT;
    assert_eq!(emitter, EmitterId(puff + 0x100));
    assert_eq!(world.log.len(), 3);
    assert_eq!(world.log[0], format!("slot {SMOKE_PUFF_SLOT:#x}"));
    assert_eq!(
        world.log[2],
        format!(
            "run {} {RUN_AT} {RUN_AT} 3.0 script {:#x}",
            puff + 0x100,
            script_id(EggScript::Smoke)
        )
    );
}

#[test]
fn the_smoke_takes_on_part_of_the_velocity() {
    let mut world = TestWorld::default();
    let velocity = Vec3 {
        x: 100.0,
        y: -40.0,
        z: 20.0,
    };
    let emitter = spawn_egg_smoke(&mut world, &POSITION, Some(&velocity), 1.0);
    let puff = EMITTER + SMOKE_PUFF_SLOT + 0x100;
    assert_eq!(emitter, EmitterId(puff));
    // 0.15 of the velocity: (15, -6, 3); the box from y + 60 to y + 100.
    assert_eq!(
        world.log[2],
        format!("configure {puff} VelocityBox([15, 54, 3], [15, 94, 3])")
    );
    assert_eq!(world.log.len(), 4);
}

#[test]
fn the_smoke_narrows_each_component_to_a_short() {
    let mut world = TestWorld::default();
    let velocity = Vec3 {
        x: 3.0e5,
        y: 0.0,
        z: -3.0e5,
    };
    spawn_egg_smoke(&mut world, &POSITION, Some(&velocity), 1.0);
    let puff = EMITTER + SMOKE_PUFF_SLOT + 0x100;
    // 45000 as i16 = -20536; -45000 as i16 = 20536.
    assert_eq!(
        world.log[2],
        format!("configure {puff} VelocityBox([-20536, 60, 20536], [-20536, 100, 20536])")
    );
}

#[test]
#[should_panic(expected = "floating-point")]
fn a_smoke_velocity_too_large_for_an_integer_stops() {
    let velocity = Vec3 {
        x: 1.0e11,
        y: 0.0,
        z: 0.0,
    };
    spawn_egg_smoke(&mut TestWorld::default(), &POSITION, Some(&velocity), 1.0);
}

#[test]
fn the_golden_trail_sets_velocity_sprite_and_script() {
    let mut world = TestWorld::default();
    let velocity = Vec3 {
        x: 1.9,
        y: -2.9,
        z: 32768.0,
    };
    let emitter = spawn_golden_egg_trail(&mut world, &POSITION, 2.0, &velocity);
    let slot = EMITTER + GOLDEN_SLOT;
    assert_eq!(emitter, EmitterId(slot));
    assert_eq!(
        world.log,
        vec![
            "slot 0x17".to_string(),
            format!("configure {slot} VelocityBox([1, -2, -32768], [1, -2, -32768])"),
            format!("asset {slot} {GOLDEN_SPRITE:#x}"),
            format!(
                "run {slot} {RUN_AT} None 2.0 script {:#x}",
                script_id(EggScript::GoldenTrail)
            ),
        ]
    );
    assert_eq!((GOLDEN_SLOT, GOLDEN_SPRITE), (0x17, 0x9E2));
}

#[test]
fn the_moving_trails_set_velocity_sprite_and_script_on_their_slots() {
    let velocity = Vec3 {
        x: -1.0,
        y: 2.0,
        z: 70000.0,
    };
    let trails: [(MovingTrailFn, u32, u16); 2] = [
        (
            spawn_moving_egg_trail_slot11,
            TRAIL_SLOT_11,
            TRAIL_SPRITE_11,
        ),
        (
            spawn_moving_egg_trail_slot12,
            TRAIL_SLOT_12,
            TRAIL_SPRITE_12,
        ),
    ];
    for (trail, slot, sprite) in trails {
        let mut world = TestWorld::default();
        trail(&mut world, &POSITION, &velocity, 4.0);
        let emitter = EMITTER + slot;
        assert_eq!(
            world.log,
            vec![
                format!("slot {slot:#x}"),
                format!("configure {emitter} VelocityBox([-1, 2, 4464], [-1, 2, 4464])"),
                format!("asset {emitter} {sprite:#x}"),
                format!(
                    "run {emitter} {RUN_AT} None 4.0 script {:#x}",
                    script_id(EggScript::MovingTrail)
                ),
            ]
        );
    }
}
