//! Unit tests of `world::mesh_fx::furnace_fire`: each function against the original's behaviour, with the service calls logged.

use super::*;
use crate::actors::framework::array::Actor;
use crate::actors::framework::array::Actors;
use crate::actors::framework::kind::KindRef;
use crate::actors::framework::world::Framework;
use bt_core::math::float::{FLOAT_TRAP, truncate_to_i32};
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};

/// Installs the synthetic sine table of the tests (not the game's).
fn install_sine_table() {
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

const ACTOR: ActorIndex = ActorIndex(0);

fn tables() -> FurnaceTables {
    let row = |first: i16| FurnaceSettings {
        glow_wave: [first, first + 1, first + 2, first + 3],
        height_wave: [first + 4, first + 5, first + 6, first + 7],
        ripple_wave: [first + 8, first + 9, first + 10, first + 11],
        ripple_amplitude: first + 12,
        texture_shift: first + 13,
        height_amplitude: first + 14,
    };
    FurnaceTables {
        settings: [row(100), row(200), row(300)],
        fire_color: Rgb8 {
            r: 255,
            g: 170,
            b: 0,
        },
    }
}

fn blank_fire() -> FurnaceFire {
    install_sine_table();
    FurnaceFire {
        glow_wave: Wave::new(1.0, 0.0),
        heat: 0.0,
        ripple_wave: Wave::new(1.0, 0.0),
        height_wave: Wave::new(1.0, 0.0),
        texture_shift: 0,
        ripple_amplitude: 0,
        height_amplitude: 0,
        map: 0,
    }
}

/// The world: the answers of the services and a log of the calls.
struct TestWorld {
    framework: Framework,
    fire: FurnaceFire,
    tables: FurnaceTables,
    delta: f32,
    map: u16,
    boss: Option<MarkerId>,
    floor: u32,
    reply: i16,
    stable: bool,
    log: Vec<String>,
}

impl TestWorld {
    fn new() -> Self {
        let actor = Actor {
            marker: Some(MarkerId(7)),
            ..Actor::default()
        };
        let mut world = TestWorld {
            framework: Framework {
                actors: Actors::from_actors(vec![actor]),
                ..Framework::default()
            },
            fire: blank_fire(),
            tables: tables(),
            delta: 0.5,
            map: 0xD1,
            boss: None,
            floor: SurfaceFlags::HOT.0,
            reply: 2,
            stable: true,
            log: Vec::new(),
        };
        world.set_state(FurnaceState::OFF);
        world
    }

    fn set_state(&mut self, state: FurnaceState) {
        self.framework
            .actors
            .get_mut(ACTOR)
            .territory
            .set_kind_state(state.0.0);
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
        unreachable!("the furnace asks no kind")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("the furnace asks no kind")
    }
}

impl FurnaceEnv for TestWorld {
    fn furnace_block(&mut self, _: ActorIndex) -> FurnaceBlock {
        self.log.push("block".into());
        FurnaceBlock(0)
    }
    fn furnace_at(&mut self, _: FurnaceBlock) -> &mut FurnaceFire {
        &mut self.fire
    }
    fn furnace_tables(&self) -> &FurnaceTables {
        &self.tables
    }
    fn frame_delta(&mut self) -> f32 {
        self.delta
    }
    fn current_map(&mut self) -> MapId {
        self.log.push("map".into());
        MapId(self.map)
    }
    fn link_clear(&mut self, _: FurnaceBlock) {
        self.log.push("link_clear".into());
    }
    fn link_track(&mut self, _: FurnaceBlock, marker: MarkerId) {
        self.log.push(format!("link_track {}", marker.0));
    }
    fn link_refresh(&mut self, _: FurnaceBlock) {
        self.log.push("link_refresh".into());
    }
    fn find_actor_near(&mut self, _: ActorIndex, id: i32) -> Option<MarkerId> {
        self.log.push(format!("find {id:#x}"));
        self.boss
    }
    fn start_state(&mut self, actor: ActorIndex, index: AnimationIndex) {
        self.log.push(format!("state {}", index.0));
        self.framework
            .actors
            .get_mut(actor)
            .territory
            .set_kind_state(index.0);
    }
    fn player_position(&mut self) -> Vec3 {
        Vec3::new(1.0, 2.0, 3.0)
    }
    fn loop_sound(&mut self, _: ActorIndex, active: bool) {
        self.log.push(format!("loop {active}"));
    }
    fn main_player(&mut self) -> PlayerSlot {
        PlayerSlot(4)
    }
    fn player_is_stable(&mut self, _: PlayerSlot) -> bool {
        self.log.push("stable".into());
        self.stable
    }
    fn player_is_noticeable(&mut self, _: PlayerSlot) -> bool {
        self.log.push("noticeable".into());
        true
    }
    fn player_has_transformation_in(&mut self, _: PlayerSlot, mask: TransformationMask) -> bool {
        self.log.push(format!("transformation {:#x}", mask.0));
        true
    }
    fn player_floor_flags(&mut self, _: PlayerSlot) -> SurfaceFlags {
        self.log.push("floor".into());
        SurfaceFlags(self.floor)
    }
    fn send_interrupt(&mut self, _: PlayerSlot, interrupt: InterruptId) -> InterruptReply {
        self.log.push(format!("interrupt {:#x}", interrupt.0));
        InterruptReply(self.reply)
    }
    fn spawn_burn_particles(&mut self, position: &Vec3) {
        self.log.push(format!("particles {}", position.x));
    }
    fn play_burn_sound(&mut self, position: &Vec3) {
        self.log.push(format!("sound {}", position.y));
    }
    fn store_progress_flag(&mut self, flag: GameFlag, value: i32) {
        self.log.push(format!("store {:#x} {value}", flag.0));
    }
    fn clear_progress_flag(&mut self, flag: GameFlag) {
        self.log.push(format!("clear {:#x}", flag.0));
    }
    fn enter_water(&mut self, water: i16) {
        self.log.push(format!("enter {water}"));
    }
    fn leave_water(&mut self) {
        self.log.push("leave".into());
    }
    fn map_mesh_groups(&mut self) -> MeshGroupsRef {
        self.log.push("groups".into());
        MeshGroupsRef(9)
    }
    fn run_furnace_kernel(
        &mut self,
        groups: MeshGroupsRef,
        mesh: i16,
        kernel: FurnaceKernel,
        marker: MarkerId,
    ) {
        self.log.push(format!(
            "kernel {} {mesh:#x} {kernel:?} {}",
            groups.0, marker.0
        ));
    }
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex {
        self.log.push(format!("actor_of {}", marker.0));
        ACTOR
    }
}

fn vertex(position: [i16; 3], texture: [i16; 2], color: [u8; 4]) -> N64Vertex {
    N64Vertex {
        position,
        flags: 0,
        texture,
        color,
    }
}

#[test]
fn the_row_is_chosen_by_the_map() {
    assert_eq!(settings_row(0xD1), 0);
    assert_eq!(settings_row(0xE7), 1);
    assert_eq!(settings_row(0xD0), 2);
    assert_eq!(settings_row(-0x2F), 2);
    assert_eq!(settings_row(0), 2);
}

#[test]
fn the_descriptor_names_the_hooks() {
    let info = furnace_fire_entry::<TestWorld>();
    assert_eq!(info.actor_id, FURNACE_FIRE);
    assert_eq!(info.actor_id, ActorId(0x321));
    assert!(std::ptr::fn_addr_eq(
        info.update.unwrap(),
        furnace_update::<TestWorld> as fn(&mut TestWorld, ActorIndex)
    ));
    assert!(std::ptr::fn_addr_eq(
        info.first_update.unwrap(),
        furnace_first_update::<TestWorld> as fn(&mut TestWorld, ActorIndex)
    ));
    assert!(std::ptr::fn_addr_eq(
        info.on_remove.unwrap(),
        furnace_on_remove::<TestWorld> as fn(&mut TestWorld, ActorIndex)
    ));
    assert!(std::ptr::fn_addr_eq(
        info.on_message.unwrap(),
        furnace_on_message::<TestWorld> as fn(&mut TestWorld, ActorIndex, Message, i32) -> i32
    ));
    assert!(info.alternative_update.is_none() && info.draw.is_none() && info.spawn.is_none());
}

#[test]
fn the_first_update_builds_the_block_from_the_maps_row() {
    let mut world = TestWorld::new();
    world.map = 0xE7;
    furnace_first_update(&mut world, ACTOR);
    assert_eq!(
        world.log,
        [
            "block",
            "map",
            "link_clear",
            "block",
            "find 0x118",
            "link_clear",
            "clear 0x66f"
        ]
    );
    let fire = world.fire;
    assert_eq!(fire.map, 0xE7);
    assert_eq!(fire.heat, 0.0);
    assert_eq!(fire.glow_wave, Wave::new(500.0, 200.0));
    assert_eq!(fire.height_wave, Wave::new(200.0, 204.0));
    assert_eq!(fire.ripple_wave, Wave::new(300.0, 208.0));
    assert_eq!(
        (
            fire.ripple_amplitude,
            fire.texture_shift,
            fire.height_amplitude
        ),
        (212, 213, 214)
    );
}

#[test]
fn the_first_update_links_the_boss_when_there_is_one() {
    let mut world = TestWorld::new();
    world.boss = Some(MarkerId(3));
    furnace_first_update(&mut world, ACTOR);
    assert_eq!(
        world.log[2..6],
        ["link_clear", "block", "find 0x118", "link_track 3"]
    );
    assert_eq!(world.fire.map, 0xD1);
    assert_eq!(world.fire.glow_wave, Wave::new(500.0, 100.0));
}

#[test]
fn the_message_refreshes_the_link() {
    let mut world = TestWorld::new();
    assert_eq!(furnace_on_message(&mut world, ACTOR, Message(0x95), 0), 1);
    assert_eq!(world.log, ["block", "link_refresh"]);
    world.log.clear();
    assert_eq!(furnace_on_message(&mut world, ACTOR, Message(0x94), 0), 0);
    assert_eq!(furnace_on_message(&mut world, ACTOR, Message(0x96), 0), 0);
    assert!(world.log.is_empty());
}

#[test]
fn removing_clears_the_flag_and_leaves_the_water() {
    let mut world = TestWorld::new();
    furnace_on_remove(&mut world, ACTOR);
    assert_eq!(world.log, ["clear 0x66f", "leave"]);
}

#[test]
fn heating_aims_the_waves_and_starts() {
    let mut world = TestWorld::new();
    world.fire.map = 0xD1;
    heat_furnace(&mut world, ACTOR, 12.5);
    assert_eq!(world.framework.actors.get(ACTOR).timer, 12.5);
    assert_eq!(world.log, ["block", "state 2", "store 0x66f 1", "enter 3"]);
    let fire = world.fire;
    assert_eq!(
        (fire.glow_wave.target_speed, fire.glow_wave.acceleration),
        (102.0, 103.0)
    );
    assert_eq!(
        (fire.height_wave.target_speed, fire.height_wave.acceleration),
        (106.0, 107.0)
    );
    assert_eq!(
        (fire.ripple_wave.target_speed, fire.ripple_wave.acceleration),
        (110.0, 111.0)
    );
    assert_eq!(
        (
            fire.ripple_amplitude,
            fire.texture_shift,
            fire.height_amplitude
        ),
        (112, 113, 114)
    );
}

#[test]
fn heating_a_hot_or_heating_furnace_only_sets_the_timer() {
    for state in [FurnaceState::HEATING, FurnaceState::HOT] {
        let mut world = TestWorld::new();
        world.set_state(state);
        heat_furnace(&mut world, ACTOR, 3.0);
        assert_eq!(world.framework.actors.get(ACTOR).timer, 3.0);
        assert_eq!(world.log, ["block"]);
    }
    for state in [FurnaceState::OFF, FurnaceState::COOLING] {
        let mut world = TestWorld::new();
        world.set_state(state);
        heat_furnace(&mut world, ACTOR, 3.0);
        assert_eq!(world.log.len(), 4);
    }
}

#[test]
fn cooling_aims_the_waves_and_starts_unless_off_or_cooling() {
    let mut world = TestWorld::new();
    world.set_state(FurnaceState::HOT);
    world.fire.map = 0xE7;
    cool_furnace(&mut world, ACTOR);
    assert_eq!(world.log, ["block", "state 4"]);
    let fire = world.fire;
    assert_eq!(
        (fire.glow_wave.target_speed, fire.glow_wave.acceleration),
        (200.0, 201.0)
    );
    assert_eq!(
        (fire.height_wave.target_speed, fire.height_wave.acceleration),
        (204.0, 205.0)
    );
    assert_eq!(
        (fire.ripple_wave.target_speed, fire.ripple_wave.acceleration),
        (208.0, 209.0)
    );
    assert_eq!(
        (
            fire.ripple_amplitude,
            fire.texture_shift,
            fire.height_amplitude
        ),
        (212, 213, 214)
    );
    for state in [FurnaceState::OFF, FurnaceState::COOLING] {
        let mut world = TestWorld::new();
        world.set_state(state);
        cool_furnace(&mut world, ACTOR);
        assert_eq!(world.log, ["block"]);
    }
}

#[test]
fn the_update_heats_up_and_turns_hot_at_the_maximum() {
    let mut world = TestWorld::new();
    world.set_state(FurnaceState::HEATING);
    world.fire.heat = 0.5;
    furnace_update(&mut world, ACTOR);
    assert_eq!(world.fire.heat, 1.0);
    assert!(!world.log.iter().any(|call| call.starts_with("state")));
    furnace_update(&mut world, ACTOR);
    assert_eq!(world.fire.heat, 1.5);
    assert_eq!(world.framework.actors.get(ACTOR).territory.kind_state(), 3);
    world.fire.heat = 1.4;
    world.set_state(FurnaceState::HEATING);
    world.delta = 1.0;
    furnace_update(&mut world, ACTOR);
    assert_eq!(world.fire.heat, 1.5);
}

#[test]
fn the_update_runs_the_waves_and_four_kernels() {
    let mut world = TestWorld::new();
    furnace_update(&mut world, ACTOR);
    let kernels: Vec<&String> = world
        .log
        .iter()
        .filter(|call| call.starts_with("kernel"))
        .collect();
    assert_eq!(
        kernels,
        [
            "kernel 9 0x3c Glow 7",
            "kernel 9 0x3d GlowAndRipple 7",
            "kernel 9 0x3e Ripple 7",
            "kernel 9 0x3f GlowRippleAndHeight 7"
        ]
    );
    assert_eq!(world.log.iter().filter(|call| *call == "groups").count(), 4);
    assert_eq!(world.log.iter().filter(|call| *call == "block").count(), 4);
}

#[test]
fn the_loop_sound_runs_when_active_or_still_playing() {
    let mut world = TestWorld::new();
    furnace_update(&mut world, ACTOR);
    assert!(!world.log.iter().any(|call| call.starts_with("loop")));
    world.framework.actors.get_mut(ACTOR).loop_sound = Some(bt_audio::sfx::SourceId(2));
    world.log.clear();
    furnace_update(&mut world, ACTOR);
    assert!(world.log.contains(&"loop false".to_string()));
    world.set_state(FurnaceState::COOLING);
    world.framework.actors.get_mut(ACTOR).loop_sound = None;
    world.log.clear();
    furnace_update(&mut world, ACTOR);
    assert!(world.log.contains(&"loop true".to_string()));
}

#[test]
fn the_hot_furnace_burns_the_player_on_the_hot_floor() {
    let mut world = TestWorld::new();
    world.set_state(FurnaceState::HOT);
    world.framework.actors.get_mut(ACTOR).timer = 5.0;
    furnace_update(&mut world, ACTOR);
    let burn: Vec<&String> = world
        .log
        .iter()
        .filter(|call| !call.starts_with("kernel") && *call != "groups" && *call != "block")
        .collect();
    assert_eq!(
        burn,
        [
            "loop true",
            "stable",
            "noticeable",
            "transformation 0x601",
            "floor",
            "interrupt 0x51",
            "particles 1",
            "sound 2"
        ]
    );
    assert_eq!(world.framework.actors.get(ACTOR).timer, 4.5);
}

#[test]
fn each_test_of_the_burn_stops_the_ones_after_it() {
    for stop in 0..5 {
        let mut world = TestWorld::new();
        world.set_state(FurnaceState::HOT);
        match stop {
            0 => world.stable = false,
            3 => world.floor = SurfaceFlags::HOT.0 - 1,
            4 => world.reply = 1,
            _ => {}
        }
        furnace_update(&mut world, ACTOR);
        let burned = world.log.iter().any(|call| call.starts_with("particles"));
        assert_eq!(burned, stop == 1 || stop == 2, "stop {stop}");
        if stop == 0 {
            assert!(!world.log.contains(&"noticeable".to_string()));
        }
        if stop == 3 {
            assert!(!world.log.contains(&"interrupt 0x51".to_string()));
        }
    }
}

#[test]
fn the_hot_furnace_cools_when_the_timer_runs_out() {
    let mut world = TestWorld::new();
    world.set_state(FurnaceState::HOT);
    world.framework.actors.get_mut(ACTOR).timer = 0.25;
    furnace_update(&mut world, ACTOR);
    assert_eq!(world.framework.actors.get(ACTOR).timer, 0.0);
    assert_eq!(world.framework.actors.get(ACTOR).territory.kind_state(), 4);
    world.set_state(FurnaceState::HOT);
    world.framework.actors.get_mut(ACTOR).timer = 0.0;
    world.log.clear();
    furnace_update(&mut world, ACTOR);
    assert_eq!(world.framework.actors.get(ACTOR).territory.kind_state(), 3);
}

#[test]
fn the_cooling_furnace_turns_off_when_the_heat_runs_out() {
    let mut world = TestWorld::new();
    world.set_state(FurnaceState::COOLING);
    world.fire.heat = 0.75;
    furnace_update(&mut world, ACTOR);
    assert_eq!(world.fire.heat, 0.25);
    assert_eq!(world.framework.actors.get(ACTOR).territory.kind_state(), 4);
    furnace_update(&mut world, ACTOR);
    assert_eq!(world.fire.heat, 0.0);
    assert_eq!(world.framework.actors.get(ACTOR).territory.kind_state(), 1);
    let tail: Vec<&String> = world
        .log
        .iter()
        .filter(|call| call.starts_with("store") || *call == "leave" || call.starts_with("state"))
        .collect();
    assert_eq!(tail, ["state 1", "store 0x66f 0", "leave"]);
}

#[test]
fn another_state_does_nothing_but_the_waves() {
    let mut world = TestWorld::new();
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(9);
    world.fire.heat = 0.5;
    furnace_update(&mut world, ACTOR);
    assert_eq!(world.fire.heat, 0.5);
    assert!(world.log.contains(&"loop true".to_string()));
    assert!(
        !world
            .log
            .iter()
            .any(|call| call.starts_with("state") || call == "stable")
    );
}

#[test]
fn a_wave_advances_by_the_frame_time() {
    for which in [FurnaceWave::Glow, FurnaceWave::Ripple, FurnaceWave::Height] {
        let mut world = TestWorld::new();
        for wave in [
            &mut world.fire.glow_wave,
            &mut world.fire.ripple_wave,
            &mut world.fire.height_wave,
        ] {
            *wave = Wave::new(10.0, 2.0);
        }
        advance_wave(&mut world, ACTOR, which);
        let fire = world.fire;
        let moved = [
            fire.glow_wave.phase,
            fire.ripple_wave.phase,
            fire.height_wave.phase,
        ];
        let expect = |this: FurnaceWave| if this == which { 1.0 } else { 0.0 };
        assert_eq!(
            moved,
            [
                expect(FurnaceWave::Glow),
                expect(FurnaceWave::Ripple),
                expect(FurnaceWave::Height)
            ]
        );
        assert_eq!(world.log, ["block"]);
    }
}

fn run(kernel: FurnaceKernel, fire: FurnaceFire, src: &[N64Vertex]) -> Vec<N64Vertex> {
    let mut world = TestWorld::new();
    world.fire = fire;
    let mut dst = src.to_vec();
    for vertex in &mut dst {
        vertex.color = [1, 2, 3, 4];
        vertex.texture = [-1, -2];
        vertex.position[1] = 0;
    }
    furnace_run(&mut world, kernel, MarkerId(7), src, &mut dst);
    assert_eq!(world.log, ["actor_of 7", "block"]);
    dst
}

#[test]
fn the_glow_blends_towards_the_fire_colour_and_scales() {
    let mut fire = blank_fire();
    fire.heat = 1.5;
    fire.glow_wave = Wave::new(100.0, 0.0);
    let src = [vertex([0, 0, 0], [10, 20], [10, 20, 30, 99])];
    let out = run(FurnaceKernel::Glow, fire, &src);
    // At the origin the pulse is the low end of the sine's range; the colour is a blend of 1.0 of the way (heat 1.5 x 2/3 = 1).
    let pulse = fire.glow_wave.sample_at(0.0, 0.6, 1.0);
    let channel = |value: f32| {
        let whole = truncate_to_i32(value * pulse);
        whole as u8
    };
    assert_eq!(out[0].color, [channel(255.0), channel(170.0), 0, 4]);
    assert_eq!(out[0].texture, [-1, -2]);
    assert_eq!(out[0].position, [0, 0, 0]);
}

#[test]
fn the_ripple_moves_both_texture_coordinates() {
    let mut fire = blank_fire();
    fire.ripple_wave = Wave::new(10.0, 0.0);
    fire.ripple_amplitude = 4;
    fire.texture_shift = 2;
    let src = [vertex([3, 0, 4], [100, 200], [0; 4])];
    let out = run(FurnaceKernel::Ripple, fire, &src);
    // The distance is 5: cos(2 pi / 10 x 5) = -1, times 4 times 2 pi / 10, spread along (3, 4) / 5.
    let ripple = -4.0 * fire.ripple_wave.radians_per_unit;
    let scale = ripple / 5.0;
    let u = truncate_to_i32(100.0 + 2.0 * (3.0 * scale));
    let v = truncate_to_i32(200.0 + 2.0 * (4.0 * scale));
    assert_eq!(out[0].texture[0], u as i16);
    assert_eq!(out[0].texture[1], v as i16);
    assert_eq!(out[0].color, [1, 2, 3, 4]);
}

#[test]
fn the_ripple_at_the_origin_does_not_divide() {
    let mut fire = blank_fire();
    fire.ripple_wave = Wave::new(10.0, 0.0);
    fire.ripple_amplitude = 4;
    fire.texture_shift = 2;
    let src = [vertex([0, 7, 0], [100, 200], [0; 4])];
    let out = run(FurnaceKernel::Ripple, fire, &src);
    assert_eq!(out[0].texture, [100, 200]);
}

#[test]
fn the_height_adds_the_waves_height() {
    let mut fire = blank_fire();
    fire.height_wave = Wave::new(100.0, 0.0);
    fire.height_amplitude = 50;
    let src = [vertex([0, 1000, 0], [0, 0], [0; 4])];
    let mut dst = src;
    let mut world = TestWorld::new();
    world.fire = fire;
    furnace_run(
        &mut world,
        FurnaceKernel::GlowRippleAndHeight,
        MarkerId(7),
        &src,
        &mut dst,
    );
    let whole = truncate_to_i32(fire.height_wave.sample_at(1000.0, 0.0, 50.0));
    let height = whole as i16;
    assert_eq!(dst[0].position[1], 1000 + height);
    // the other two kernels leave the height alone
    for kernel in [
        FurnaceKernel::Glow,
        FurnaceKernel::GlowAndRipple,
        FurnaceKernel::Ripple,
    ] {
        assert_eq!(run(kernel, fire, &src)[0].position[1], 0);
    }
}

#[test]
fn the_height_wraps_in_sixteen_bits() {
    let mut fire = blank_fire();
    fire.height_wave = Wave::new(100.0, 0.0);
    fire.height_amplitude = 100;
    let src = [vertex([0, i16::MAX, 0], [0, 0], [0; 4])];
    let mut dst = src;
    let mut world = TestWorld::new();
    world.fire = fire;
    furnace_run(
        &mut world,
        FurnaceKernel::GlowRippleAndHeight,
        MarkerId(7),
        &src,
        &mut dst,
    );
    let whole = truncate_to_i32(fire.height_wave.sample_at(f32::from(i16::MAX), 0.0, 100.0));
    let height = whole as i16;
    assert_eq!(dst[0].position[1], i16::MAX.wrapping_add(height));
    assert!(height > 0);
}

#[test]
fn the_kernels_choose_their_vertex_functions() {
    let mut fire = blank_fire();
    fire.heat = 1.5;
    fire.glow_wave = Wave::new(100.0, 0.0);
    fire.ripple_wave = Wave::new(10.0, 0.0);
    fire.ripple_amplitude = 4;
    fire.texture_shift = 2;
    fire.height_wave = Wave::new(100.0, 0.0);
    fire.height_amplitude = 50;
    let src = [vertex([3, 0, 4], [100, 200], [10, 20, 30, 0])];
    for (kernel, glow, ripple, height) in [
        (FurnaceKernel::Glow, true, false, false),
        (FurnaceKernel::GlowAndRipple, true, true, false),
        (FurnaceKernel::Ripple, false, true, false),
        (FurnaceKernel::GlowRippleAndHeight, true, true, true),
    ] {
        let mut dst = src;
        dst[0].color = [1, 2, 3, 4];
        dst[0].texture = [0, 0];
        let mut world = TestWorld::new();
        world.fire = fire;
        furnace_run(&mut world, kernel, MarkerId(7), &src, &mut dst);
        assert_eq!(dst[0].color != [1, 2, 3, 4], glow, "{kernel:?} glow");
        assert_eq!(dst[0].texture != [0, 0], ripple, "{kernel:?} ripple");
        assert_eq!(
            dst[0].position[1] != 0,
            height || dst[0].position[1] != src[0].position[1],
            "{kernel:?} height"
        );
    }
}

#[test]
fn a_ripple_that_does_not_fit_stops_after_the_first_coordinate() {
    let mut fire = blank_fire();
    fire.ripple_wave = Wave::new(10.0, 0.0);
    fire.ripple_amplitude = 1;
    fire.texture_shift = i16::MAX;
    fire.ripple_wave.radians_per_unit = 1.0e30;
    let src = [vertex([3, 0, 0], [100, 200], [0; 4])];
    let mut dst = src;
    let mut world = TestWorld::new();
    world.fire = fire;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        furnace_run(
            &mut world,
            FurnaceKernel::Ripple,
            MarkerId(7),
            &src,
            &mut dst,
        );
    }));
    let message = *result
        .expect_err("the conversion stops")
        .downcast::<String>()
        .unwrap();
    assert!(message.starts_with(FLOAT_TRAP), "{message}");
}

#[test]
#[should_panic(expected = "a run of two lengths")]
fn runs_of_two_lengths_are_refused() {
    let mut world = TestWorld::new();
    let src = [vertex([0; 3], [0; 2], [0; 4])];
    furnace_run(&mut world, FurnaceKernel::Glow, MarkerId(7), &src, &mut []);
}

#[test]
fn the_idle_function_does_nothing() {
    furnace_idle(ACTOR);
}
