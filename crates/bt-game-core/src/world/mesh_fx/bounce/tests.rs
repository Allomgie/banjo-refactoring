//! Unit tests of `world::mesh_fx::bounce`: each function against the original's behaviour, with the service calls logged.

use super::{
    BounceEffect, BounceKernel, BounceMode, BounceSettings, BounceTable, MeshBounce, MeshBounceEnv,
    actor_mode, begin_bounce_frame, bounce_run, end_bounce_frame, init_bounce, launch_factor,
    on_bouncy_floor, release_bounce, update_bounce,
};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::MeshGroupsRef;
use crate::actors::player::{PlayerSlot, TransformationId};
use crate::world::manager::MapId;

use crate::world::mesh_fx::{MeshEffectHost, MeshFx, MeshFxState};
use crate::world::spatial::SurfaceFlags;
use bt_assets::model::N64Vertex;
use bt_core::math::vec3::Vec3;

fn vertex(x: i16, y: i16, z: i16) -> N64Vertex {
    N64Vertex {
        position: [x, y, z],
        flags: 0,
        texture: [0, 0],
        color: [0; 4],
    }
}

fn row(mesh_id: i32, base: f32) -> BounceSettings {
    BounceSettings {
        mesh_id,
        strength: base,
        inner_radius: base + 1.0,
        outer_radius: base + 3.0,
        spring: base + 4.0,
        damping: base + 5.0,
        launch_threshold: base + 6.0,
        launch_scale: base + 7.0,
    }
}

/// The world: the services' answers and a log of the calls.
struct TestWorld {
    fx: MeshFx,
    log: Vec<String>,
    transformation: TransformationId,
    stable: bool,
    floor: SurfaceFlags,
    position: Vec3,
    velocity: Vec3,
    delta: f32,
    map: MapId,
    making_for: Option<MarkerId>,
    scale: f32,
    actor_position: Vec3,
    actor_id: i32,
    vertex_count: i16,
    table: BounceTable,
    kernel_calls: Vec<(MeshGroupsRef, i16, BounceKernel)>,
}

impl TestWorld {
    fn new() -> Self {
        TestWorld {
            fx: MeshFx::default(),
            log: Vec::new(),
            transformation: TransformationId::NONE,
            stable: false,
            floor: SurfaceFlags(0),
            position: Vec3::default(),
            velocity: Vec3::default(),
            delta: 0.5,
            map: MapId(0),
            making_for: None,
            scale: 1.0,
            actor_position: Vec3::default(),
            actor_id: 0,
            vertex_count: 0,
            table: BounceTable {
                rows: vec![row(1700, 10.0), row(1701, 20.0), row(-1, 30.0)],
            },
            kernel_calls: Vec::new(),
        }
    }
}

impl MeshFxState for TestWorld {
    fn mesh_fx(&self) -> &MeshFx {
        &self.fx
    }
    fn mesh_fx_mut(&mut self) -> &mut MeshFx {
        &mut self.fx
    }
}

impl MeshBounceEnv for TestWorld {
    fn main_player_transformation(&mut self) -> TransformationId {
        self.log.push("transformation".into());
        self.transformation
    }
    fn main_player(&mut self) -> PlayerSlot {
        self.log.push("main_player".into());
        PlayerSlot(5)
    }
    fn player_position(&mut self, player: PlayerSlot) -> Vec3 {
        self.log.push(format!("position {}", player.0));
        self.position
    }
    fn player_velocity(&mut self, player: PlayerSlot) -> Vec3 {
        self.log.push(format!("velocity {}", player.0));
        self.velocity
    }
    fn set_player_vertical_velocity(&mut self, player: PlayerSlot, velocity: f32) {
        self.log
            .push(format!("set_velocity {} {velocity}", player.0));
    }
    fn player_is_stable(&mut self, player: PlayerSlot) -> bool {
        self.log.push(format!("stable {}", player.0));
        self.stable
    }
    fn player_floor_flags(&mut self, player: PlayerSlot) -> SurfaceFlags {
        self.log.push(format!("floor {}", player.0));
        self.floor
    }
    fn frame_time(&self) -> f32 {
        self.delta
    }
    fn current_map(&mut self) -> MapId {
        self.log.push("map".into());
        self.map
    }
    fn mesh_fx_making_for(&mut self) -> Option<MarkerId> {
        self.log.push("making_for".into());
        self.making_for
    }
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex {
        self.log.push(format!("actor_of {}", marker.0));
        ActorIndex(usize::from(marker.0) + 1)
    }
    fn actor_scale(&self, actor: ActorIndex) -> f32 {
        assert_eq!(actor, ActorIndex(8));
        self.scale
    }
    fn actor_position(&self, actor: ActorIndex) -> Vec3 {
        assert_eq!(actor, ActorIndex(8));
        self.actor_position
    }
    fn actor_id(&self, actor: ActorIndex) -> i32 {
        assert_eq!(actor, ActorIndex(8));
        self.actor_id
    }
    fn mesh_group_vertex_count(&mut self, groups: MeshGroupsRef, mesh: i16) -> i16 {
        self.log.push(format!("count {} {mesh}", groups.0));
        self.vertex_count
    }
    fn run_bounce_kernel(
        &mut self,
        groups: MeshGroupsRef,
        mesh: i16,
        kernel: BounceKernel,
        _effect: &mut BounceEffect,
    ) {
        self.log.push("kernel".into());
        self.kernel_calls.push((groups, mesh, kernel));
    }
    fn bounce_table(&self) -> &BounceTable {
        &self.table
    }
}

// ---------------------------------------------------------------- F1: the table

#[test]
fn the_table_finds_the_row_of_a_mesh_id_else_the_end_row() {
    let world = TestWorld::new();
    assert_eq!(world.table.find(1700), &row(1700, 10.0));
    assert_eq!(world.table.find(1701), &row(1701, 20.0));
    assert_eq!(world.table.find(1702), &row(-1, 30.0));
    assert_eq!(world.table.find(-1), &row(-1, 30.0));
    assert_eq!(world.table.find(i32::MIN), &row(-1, 30.0));
}

#[test]
fn the_end_row_stops_the_search_before_later_rows() {
    let table = BounceTable {
        rows: vec![row(-1, 1.0), row(7, 2.0)],
    };
    assert_eq!(table.find(7), &row(-1, 1.0));
}

#[test]
#[should_panic(expected = "bounce: the settings table has no end row")]
fn a_table_without_an_end_row_panics() {
    let table = BounceTable {
        rows: vec![row(1, 1.0)],
    };
    table.find(2);
}

// ---------------------------------------------------------------- F2: the factor

#[test]
fn the_launch_factor_follows_the_transformation() {
    let mut world = TestWorld::new();
    for (id, factor) in [
        (TransformationId::CLOCKWORK_KAZOOIE, 0.1f32),
        (TransformationId::BANJO, 0.7),
        (TransformationId::KAZOOIE, 0.4),
        (TransformationId::NONE, 1.0),
        (TransformationId::BANJO_KAZOOIE, 1.0),
        (TransformationId::TREX_LARGE, 1.0),
    ] {
        world.transformation = id;
        assert_eq!(launch_factor(&mut world), factor);
    }
}

// ---------------------------------------------------------------- F4, F8, F9: the floor and the frame

#[test]
fn an_unstable_player_is_not_on_a_bouncy_floor_and_the_flags_are_not_asked() {
    let mut world = TestWorld::new();
    world.floor = SurfaceFlags::BOUNCY;
    assert!(!on_bouncy_floor(&mut world));
    assert_eq!(world.log, ["main_player", "stable 5"]);
}

#[test]
fn a_stable_player_is_on_a_bouncy_floor_when_the_flag_is_set() {
    let mut world = TestWorld::new();
    world.stable = true;
    world.floor = SurfaceFlags::BOUNCY;
    assert!(on_bouncy_floor(&mut world));
    assert_eq!(world.log, ["main_player", "stable 5", "floor 5"]);
    world.floor = SurfaceFlags(!SurfaceFlags::BOUNCY.0);
    assert!(!on_bouncy_floor(&mut world));
    world.floor = SurfaceFlags(0x8000 | 0x1);
    assert!(on_bouncy_floor(&mut world));
}

#[test]
fn the_frame_begins_with_the_contact_state() {
    let mut world = TestWorld::new();
    world.stable = true;
    world.floor = SurfaceFlags::BOUNCY;
    world.fx.bounce.launched = true;
    begin_bounce_frame(&mut world);
    assert_eq!(
        world.fx.bounce,
        MeshBounce {
            landed: true,
            on_bouncy_floor: true,
            launched: false
        }
    );
    begin_bounce_frame(&mut world);
    assert_eq!(
        world.fx.bounce,
        MeshBounce {
            landed: false,
            on_bouncy_floor: true,
            launched: false
        }
    );
    world.floor = SurfaceFlags(0);
    begin_bounce_frame(&mut world);
    assert_eq!(world.fx.bounce, MeshBounce::default());
}

#[test]
fn the_player_leaving_the_floor_does_not_land_and_a_new_contact_does() {
    let mut world = TestWorld::new();
    world.fx.bounce.on_bouncy_floor = true;
    begin_bounce_frame(&mut world);
    assert!(!world.fx.bounce.landed && !world.fx.bounce.on_bouncy_floor);
    world.stable = true;
    world.floor = SurfaceFlags::BOUNCY;
    begin_bounce_frame(&mut world);
    assert!(world.fx.bounce.landed && world.fx.bounce.on_bouncy_floor);
}

#[test]
fn the_frame_ends_holding_the_player_down_unless_it_was_launched() {
    let mut world = TestWorld::new();
    end_bounce_frame(&mut world);
    assert!(world.log.is_empty());
    world.fx.bounce.on_bouncy_floor = true;
    end_bounce_frame(&mut world);
    assert_eq!(world.log, ["main_player", "set_velocity 5 -1"]);
    world.log.clear();
    world.fx.bounce.launched = true;
    end_bounce_frame(&mut world);
    assert!(world.log.is_empty());
    world.fx.bounce = MeshBounce {
        landed: true,
        on_bouncy_floor: false,
        launched: false,
    };
    end_bounce_frame(&mut world);
    assert!(world.log.is_empty());
}

// ---------------------------------------------------------------- F5: the release

#[test]
fn the_release_frees_the_velocities_and_counts_one_less_wrapping() {
    let mut world = TestWorld::new();
    world.fx.bounce_count = 3;
    let mut effect = BounceEffect {
        velocities: vec![1.0, 2.0],
        ..BounceEffect::default()
    };
    release_bounce(&mut world, &mut effect);
    assert!(effect.velocities.is_empty());
    assert_eq!(world.fx.bounce_count, 2);
    world.fx.bounce_count = 0;
    release_bounce(&mut world, &mut effect);
    assert_eq!(world.fx.bounce_count, 255);
}

// ---------------------------------------------------------------- F6: the init

#[test]
fn the_actor_ids_choose_the_mode() {
    assert_eq!(actor_mode(0x34C), BounceMode::FromOtherListClamped);
    for id in [0x47E, 0x4C4, 0x4C5, 0x4C6, 0x4C7, 0x50B, 0x50C, 0x531] {
        assert_eq!(actor_mode(id), BounceMode::FromOtherList, "{id:#x}");
    }
    for id in [
        0, 0x34B, 0x34D, 0x47D, 0x47F, 0x4C3, 0x4C8, 0x50A, 0x50D, 0x530, 0x532,
    ] {
        assert_eq!(actor_mode(id), BounceMode::ActorInPlace, "{id:#x}");
    }
}

#[test]
fn a_map_floor_off_the_five_maps_is_in_place_and_unscaled() {
    let mut world = TestWorld::new();
    world.vertex_count = 3;
    world.map = MapId(0x100);
    let mut effect = BounceEffect {
        origin: Vec3::new(1.0, 2.0, 3.0),
        frame_time: 9.0,
        player: Vec3::new(4.0, 5.0, 6.0),
        ..BounceEffect::default()
    };
    init_bounce(
        &mut world,
        &mut effect,
        1701,
        MeshGroupsRef(77),
        4,
        MeshEffectHost::MAP_MODEL,
    );
    assert_eq!(world.log, ["count 77 4", "map"]);
    assert_eq!(effect.mode, BounceMode::MapInPlace);
    assert_eq!(effect.velocities, [0.0, 0.0, 0.0]);
    assert_eq!(effect.cursor, 3);
    assert_eq!(effect.sag, 0.0);
    assert_eq!(effect.strength, -20.0 / -2700.0);
    assert_eq!(effect.inner_radius, 21.0);
    assert_eq!(effect.outer_radius, 23.0);
    assert_eq!(effect.spring, 24.0);
    assert_eq!(effect.damping, 25.0);
    assert_eq!(effect.launch_threshold, 26.0);
    assert_eq!(effect.launch_scale, 27.0);
    assert_eq!(effect.inverse_scale, 0.0);
    assert_eq!(effect.falloff, 1.0 / (23.0 - 21.0));
    assert_eq!(effect.origin, Vec3::default());
    // Not written by the init.
    assert_eq!(effect.frame_time, 9.0);
    assert_eq!(effect.player, Vec3::new(4.0, 5.0, 6.0));
    assert_eq!(world.fx.bounce_count, 1);
}

#[test]
fn the_five_bouncy_maps_move_from_the_other_list_with_scale_one() {
    for map in [0xE2, 0xE4, 0xE5, 0xF8, 0x138] {
        let mut world = TestWorld::new();
        world.map = MapId(map);
        let mut effect = BounceEffect::default();
        init_bounce(
            &mut world,
            &mut effect,
            1700,
            MeshGroupsRef(1),
            0,
            MeshEffectHost::SKY,
        );
        assert_eq!(effect.mode, BounceMode::FromOtherList, "{map:#x}");
        assert_eq!(effect.inverse_scale, 1.0);
        assert_eq!(effect.launch_scale, 17.0);
        assert_eq!(effect.strength, -10.0 / -2700.0);
    }
    for map in [0xE1, 0xE3, 0xE6, 0xF7, 0xF9, 0x137, 0x139, 0] {
        let mut world = TestWorld::new();
        world.map = MapId(map);
        let mut effect = BounceEffect::default();
        init_bounce(
            &mut world,
            &mut effect,
            1700,
            MeshGroupsRef(1),
            0,
            MeshEffectHost::MAP_SECTION,
        );
        assert_eq!(effect.mode, BounceMode::MapInPlace, "{map:#x}");
        assert_eq!(effect.inverse_scale, 0.0);
    }
}

#[test]
fn an_actors_effect_takes_the_scale_the_position_and_the_mode_of_the_actor() {
    let mut world = TestWorld::new();
    world.making_for = Some(MarkerId(7));
    world.scale = 4.0;
    world.actor_position = Vec3::new(10.0, 20.0, 30.0);
    world.actor_id = 0x34C;
    world.vertex_count = 2;
    let mut effect = BounceEffect::default();
    init_bounce(
        &mut world,
        &mut effect,
        1700,
        MeshGroupsRef(5),
        6,
        MeshEffectHost::ACTOR,
    );
    assert_eq!(world.log, ["count 5 6", "making_for", "actor_of 7"]);
    assert_eq!(effect.mode, BounceMode::FromOtherListClamped);
    assert_eq!(effect.inverse_scale, 0.25);
    assert_eq!(effect.origin, Vec3::new(10.0, 20.0, 30.0));
    assert_eq!(effect.strength, (-10.0f32 / -2700.0) * 0.25);
    assert_eq!(effect.inner_radius, 11.0 * 0.25);
    assert_eq!(effect.outer_radius, 13.0 * 0.25);
    assert_eq!(effect.spring, 14.0 * 0.25);
    assert_eq!(effect.damping, 15.0 * 0.25);
    assert_eq!(effect.launch_threshold, 16.0 * 0.25);
    assert_eq!(effect.launch_scale, 17.0 / 0.25);
    // The falling-off band is the row's, unscaled.
    assert_eq!(effect.falloff, 1.0 / (13.0 - 11.0));
    assert_eq!(world.fx.bounce_count, 1);
    world.actor_id = 0x531;
    init_bounce(
        &mut world,
        &mut effect,
        1700,
        MeshGroupsRef(5),
        6,
        MeshEffectHost::ACTOR,
    );
    assert_eq!(effect.mode, BounceMode::FromOtherList);
    world.actor_id = 7;
    init_bounce(
        &mut world,
        &mut effect,
        1700,
        MeshGroupsRef(5),
        6,
        MeshEffectHost::ACTOR,
    );
    assert_eq!(effect.mode, BounceMode::ActorInPlace);
    assert_eq!(world.fx.bounce_count, 3);
}

#[test]
fn only_the_host_four_is_an_actor() {
    for host in [0, 1, 2, 3, 5, -1] {
        let mut world = TestWorld::new();
        world.map = MapId(0xE2);
        let mut effect = BounceEffect::default();
        init_bounce(
            &mut world,
            &mut effect,
            1700,
            MeshGroupsRef(1),
            0,
            MeshEffectHost(host),
        );
        assert_eq!(world.log, ["count 1 0", "map"], "host {host}");
    }
}

#[test]
fn the_init_counts_one_more_wrapping() {
    let mut world = TestWorld::new();
    world.fx.bounce_count = 255;
    let mut effect = BounceEffect::default();
    init_bounce(
        &mut world,
        &mut effect,
        1700,
        MeshGroupsRef(1),
        0,
        MeshEffectHost::MAP_MODEL,
    );
    assert_eq!(world.fx.bounce_count, 0);
}

#[test]
#[should_panic(expected = "bounce: a negative vertex count")]
fn a_negative_vertex_count_panics() {
    let mut world = TestWorld::new();
    world.vertex_count = -1;
    init_bounce(
        &mut world,
        &mut BounceEffect::default(),
        1700,
        MeshGroupsRef(1),
        0,
        MeshEffectHost::MAP_MODEL,
    );
}

#[test]
#[should_panic(expected = "bounce: actor effect without an actor")]
fn an_actor_effect_without_an_actor_in_the_making_panics() {
    let mut world = TestWorld::new();
    init_bounce(
        &mut world,
        &mut BounceEffect::default(),
        1700,
        MeshGroupsRef(1),
        0,
        MeshEffectHost::ACTOR,
    );
}

// ---------------------------------------------------------------- F7: the frame

fn updated(world: &mut TestWorld, mode: BounceMode, inverse_scale: f32) -> BounceEffect {
    let mut effect = BounceEffect {
        mode,
        strength: 0.5,
        origin: Vec3::new(1.0, 2.0, 3.0),
        inverse_scale,
        cursor: 9,
        ..BounceEffect::default()
    };
    update_bounce(world, &mut effect, MeshGroupsRef(8), 3);
    effect
}

#[test]
fn the_update_refreshes_the_player_the_sag_and_the_cursor() {
    let mut world = TestWorld::new();
    world.position = Vec3::new(11.0, 22.0, 33.0);
    world.transformation = TransformationId::BANJO;
    world.delta = 0.25;
    let effect = updated(&mut world, BounceMode::MapInPlace, 0.0);
    assert_eq!(effect.frame_time, 0.25);
    assert_eq!(effect.player, Vec3::new(10.0, 20.0, 30.0));
    assert_eq!(effect.sag, -0.5f32 * 0.7 * -2700.0);
    assert_eq!(effect.cursor, 0);
    assert_eq!(
        world.log,
        ["main_player", "position 5", "transformation", "kernel"]
    );
}

#[test]
fn the_players_position_is_scaled_for_an_actor() {
    let mut world = TestWorld::new();
    world.position = Vec3::new(11.0, 22.0, 33.0);
    let effect = updated(&mut world, BounceMode::ActorInPlace, 0.5);
    assert_eq!(effect.player, Vec3::new(5.0, 10.0, 15.0));
}

#[test]
fn a_landing_adds_the_players_vertical_speed_over_the_frame_time() {
    let mut world = TestWorld::new();
    world.fx.bounce.landed = true;
    world.velocity = Vec3::new(100.0, -8.0, 100.0);
    world.transformation = TransformationId::KAZOOIE;
    world.delta = 0.25;
    let effect = updated(&mut world, BounceMode::MapInPlace, 0.0);
    let factor = 0.4f32;
    let weight = -0.5f32 * factor * -2700.0;
    assert_eq!(effect.sag, weight - 0.5f32 * factor * -8.0 / 0.25);
    assert_eq!(
        world.log,
        [
            "main_player",
            "position 5",
            "transformation",
            "main_player",
            "velocity 5",
            "transformation",
            "kernel"
        ]
    );
}

#[test]
#[should_panic(expected = "floating-point exception")]
fn a_landing_at_a_zero_frame_time_with_no_vertical_speed_stops_like_the_console() {
    let mut world = TestWorld::new();
    world.fx.bounce.landed = true;
    world.delta = 0.0;
    updated(&mut world, BounceMode::MapInPlace, 0.0);
}

#[test]
#[should_panic(expected = "floating-point exception")]
fn an_actor_of_scale_zero_with_a_zero_row_value_stops_like_the_console() {
    let mut world = TestWorld::new();
    world.making_for = Some(MarkerId(7));
    world.scale = 0.0;
    world.table = BounceTable {
        rows: vec![BounceSettings {
            spring: 0.0,
            ..row(-1, 1.0)
        }],
    };
    init_bounce(
        &mut world,
        &mut BounceEffect::default(),
        1700,
        MeshGroupsRef(5),
        6,
        MeshEffectHost::ACTOR,
    );
}

#[test]
fn the_product_stops_only_for_a_zero_times_an_infinity() {
    use super::times;
    assert_eq!(times(2.0, f32::INFINITY), f32::INFINITY);
    assert_eq!(times(f32::NEG_INFINITY, 2.0), f32::NEG_INFINITY);
    assert_eq!(times(0.0, 2.0), 0.0);
    assert_eq!(times(2.0, 0.0), 0.0);
    assert_eq!(times(f32::INFINITY, f32::INFINITY), f32::INFINITY);
    assert_eq!(times(0.0, 0.0), 0.0);
    for (a, b) in [
        (0.0, f32::INFINITY),
        (-0.0, f32::NEG_INFINITY),
        (f32::INFINITY, 0.0),
        (f32::NEG_INFINITY, -0.0),
    ] {
        let stop = std::panic::catch_unwind(|| times(a, b)).unwrap_err();
        let message = stop.downcast_ref::<String>().expect("a formatted message");
        assert!(
            message.starts_with("floating-point exception:"),
            "{message}"
        );
    }
}

#[test]
fn a_stop_in_the_scaling_leaves_the_values_stored_by_then() {
    // The stop at the damping's product (the row's zero damping times the infinite inverse scale): the strength and the inner
    // radius are scaled, the others are as the row gave them (the original's order of products and stores).
    let mut world = TestWorld::new();
    world.making_for = Some(MarkerId(7));
    world.scale = 0.0;
    let given = BounceSettings {
        damping: 0.0,
        ..row(-1, 1.0)
    };
    world.table = BounceTable { rows: vec![given] };
    let mut effect = BounceEffect::default();
    let stop = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        init_bounce(
            &mut world,
            &mut effect,
            1700,
            MeshGroupsRef(5),
            6,
            MeshEffectHost::ACTOR,
        );
    }));
    assert!(stop.is_err());
    assert_eq!(effect.inverse_scale, f32::INFINITY);
    assert_eq!(effect.strength, f32::INFINITY);
    assert_eq!(effect.inner_radius, f32::INFINITY);
    assert_eq!(effect.outer_radius, given.outer_radius);
    assert_eq!(effect.spring, given.spring);
    assert_eq!(effect.damping, 0.0);
    assert_eq!(effect.launch_threshold, given.launch_threshold);
    assert_eq!(effect.launch_scale, given.launch_scale);
}

#[test]
#[should_panic(expected = "floating-point exception")]
fn a_launch_at_speed_zero_over_scale_zero_stops_like_the_console() {
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::ActorInPlace, vec![0.0]);
    effect.sag = 0.0;
    effect.spring = 0.0;
    effect.inverse_scale = 0.0;
    bounce_run(
        &mut world,
        BounceKernel::ActorInPlace,
        &mut effect,
        &[vertex(0, 0, 0)],
        None,
        &mut [vertex(0, 0, 0)],
    );
}

#[test]
fn the_mode_chooses_the_kernel_and_the_run_gets_the_group_and_the_mesh() {
    for (mode, kernel) in [
        (BounceMode::MapInPlace, BounceKernel::MapInPlace),
        (BounceMode::ActorInPlace, BounceKernel::ActorInPlace),
        (
            BounceMode::FromOtherListClamped,
            BounceKernel::FromOtherList,
        ),
        (BounceMode::FromOtherList, BounceKernel::FromOtherList),
    ] {
        let mut world = TestWorld::new();
        updated(&mut world, mode, 1.0);
        assert_eq!(world.kernel_calls, [(MeshGroupsRef(8), 3, kernel)]);
    }
}

// ---------------------------------------------------------------- F3: the kernels

/// The effect of the kernel tests: the player at the origin, a full sag of 10 inside 5, falling off to 10, a spring of 2.
fn kernel_effect(mode: BounceMode, velocities: Vec<f32>) -> BounceEffect {
    BounceEffect {
        mode,
        player: Vec3::default(),
        frame_time: 0.5,
        sag: 10.0,
        velocities,
        cursor: 0,
        inner_radius: 5.0,
        outer_radius: 10.0,
        falloff: 0.2,
        spring: 2.0,
        damping: 0.5,
        launch_threshold: 3.0,
        launch_scale: 4.0,
        inverse_scale: 0.5,
        ..BounceEffect::default()
    }
}

fn floor_world() -> TestWorld {
    let mut world = TestWorld::new();
    world.fx.bounce.on_bouncy_floor = true;
    world
}

#[test]
fn a_vertex_in_the_falling_off_band_sags_less() {
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![1.0]);
    let rest = [vertex(3, 10, 4)];
    let mut dst = [vertex(3, 0, 4)];
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &rest,
        None,
        &mut dst,
    );
    // dist 5 is the inner radius: not inside it; the band's start: sag 10 * (1 - 0 * 0.2).
    // acc = -10 + (10 * 2 - 1 * 0.5) = 9.5, the velocity 1 + 9.5 * 0.5 = 5.75, the height 0 + 5.75 * 0.5 = 2.875.
    assert_eq!(effect.velocities, [5.75]);
    assert_eq!(dst[0].position, [3, 2, 4]);
    assert_eq!(effect.cursor, 1);
    assert!(world.log.is_empty());
    assert!(!world.fx.bounce.launched);
}

#[test]
fn a_vertex_in_the_band_sags_by_the_distance() {
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![0.0]);
    let rest = [vertex(6, 0, 8)];
    let mut dst = [vertex(6, 0, 8)];
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &rest,
        None,
        &mut dst,
    );
    // dist 10 is the outer radius: outside. No sag, nothing else: the vertex stays.
    assert_eq!(effect.velocities, [0.0]);
    assert_eq!(dst[0].position, [6, 0, 8]);
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![0.0]);
    let rest = [vertex(0, 0, 8)];
    let mut dst = [vertex(0, 0, 8)];
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &rest,
        None,
        &mut dst,
    );
    // dist 8: sag 10 * (1 - 3 * 0.2) is a hair under 4 in f32, the velocity a hair over -2, the height -0.99999994: truncated to 0.
    let acc = -(10.0f32 * (1.0 - (8.0f32 - 5.0) * 0.2));
    assert_eq!(effect.velocities, [acc * 0.5]);
    assert_eq!(dst[0].position, [0, 0, 8]);
}

#[test]
fn off_the_floor_nothing_sags_and_nothing_launches() {
    let mut world = TestWorld::new();
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![3.0]);
    let rest = [vertex(0, 10, 0)];
    let mut dst = [vertex(0, 0, 0)];
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &rest,
        None,
        &mut dst,
    );
    // acc = 10 * 2 - 3 * 0.5 = 18.5, the velocity 3 + 9.25 = 12.25, the height 6.125.
    assert_eq!(effect.velocities, [12.25]);
    assert_eq!(dst[0].position, [0, 6, 0]);
    assert!(world.log.is_empty() && !world.fx.bounce.launched);
}

#[test]
fn the_maps_kernel_launches_with_the_velocity_once_and_never_clamps_the_floor() {
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![0.0, 0.0]);
    effect.sag = 0.0;
    let rest = [vertex(0, -40, 0), vertex(1, 4, 1)];
    let mut dst = [vertex(0, 0, 0), vertex(1, 0, 1)];
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &rest,
        None,
        &mut dst,
    );
    // The first vertex: acc = -80, the velocity -40, the height -20 (not clamped): the launch of -40.
    assert_eq!(effect.velocities[0], -40.0);
    assert_eq!(dst[0].position[1], -20);
    assert_eq!(world.log, ["main_player", "set_velocity 5 -40"]);
    // The second vertex would launch too, but the flag is set.
    assert!(world.fx.bounce.launched);
    assert_eq!(effect.velocities[1], 4.0);
    assert_eq!(effect.cursor, 2);
}

#[test]
fn the_launch_is_limited_to_two_thousand() {
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![9000.0]);
    effect.sag = 0.0;
    effect.spring = 0.0;
    effect.damping = 0.0;
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &[vertex(0, 0, 0)],
        None,
        &mut [vertex(0, 0, 0)],
    );
    assert_eq!(world.log, ["main_player", "set_velocity 5 2000"]);
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![2000.0]);
    effect.sag = 0.0;
    effect.spring = 0.0;
    effect.damping = 0.0;
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &[vertex(0, 0, 0)],
        None,
        &mut [vertex(0, 0, 0)],
    );
    assert_eq!(world.log, ["main_player", "set_velocity 5 2000"]);
}

#[test]
fn a_launched_flag_blocks_the_launch_and_a_vertex_outside_the_inner_radius_does_not_launch() {
    let mut world = floor_world();
    world.fx.bounce.launched = true;
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![5.0]);
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &[vertex(0, 0, 0)],
        None,
        &mut [vertex(0, 0, 0)],
    );
    assert!(world.log.is_empty());
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![5.0]);
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &[vertex(5, 0, 0)],
        None,
        &mut [vertex(5, 0, 0)],
    );
    assert!(world.log.is_empty() && !world.fx.bounce.launched);
}

#[test]
fn the_actors_kernel_divides_by_the_scale_and_keeps_the_height_above_zero() {
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::ActorInPlace, vec![0.0]);
    effect.sag = 0.0;
    bounce_run(
        &mut world,
        BounceKernel::ActorInPlace,
        &mut effect,
        &[vertex(0, -40, 0)],
        None,
        &mut [vertex(0, 0, 0)],
    );
    // The velocity -40, the launch -40 / 0.5 = -80, the height -20 clamped to 0 after the launch.
    assert_eq!(world.log, ["main_player", "set_velocity 5 -80"]);
    let mut dst = [vertex(0, 0, 0)];
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::ActorInPlace, vec![0.0]);
    effect.sag = 0.0;
    bounce_run(
        &mut world,
        BounceKernel::ActorInPlace,
        &mut effect,
        &[vertex(0, -40, 0)],
        None,
        &mut dst,
    );
    assert_eq!(dst[0].position, [0, 0, 0]);
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::ActorInPlace, vec![0.0]);
    effect.sag = 0.0;
    bounce_run(
        &mut world,
        BounceKernel::ActorInPlace,
        &mut effect,
        &[vertex(0, 3000, 0)],
        None,
        &mut dst,
    );
    // The velocity 6000 gives 12000, limited to 2000.
    assert_eq!(world.log, ["main_player", "set_velocity 5 2000"]);
}

#[test]
fn the_other_lists_kernel_reads_the_source_and_writes_the_destination() {
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::FromOtherList, vec![1.0]);
    effect.sag = 0.0;
    let rest = [vertex(0, 10, 0)];
    let src = [vertex(0, 4, 0)];
    let mut dst = [vertex(77, 99, 77)];
    bounce_run(
        &mut world,
        BounceKernel::FromOtherList,
        &mut effect,
        &rest,
        Some(&src),
        &mut dst,
    );
    // acc = (10 - 4) * 2 - 0.5 = 11.5, the velocity 1 + 5.75 = 6.75, the height 6.75 * 0.5 + 4 = 7.375: 7.
    assert_eq!(effect.velocities, [6.75]);
    assert_eq!(dst[0].position, [77, 7, 77]);
}

#[test]
fn the_other_lists_launch_depends_on_the_velocity() {
    // inverse_scale 0.5: the slow limit is 10 * 0.5 = 5, the threshold 3, the factor 4.
    for velocity in [-6.0f32, 4.0, 6.0, 5.0, 0.0, 2.0] {
        let mut world = floor_world();
        let mut effect = kernel_effect(BounceMode::FromOtherList, vec![0.0]);
        effect.sag = 0.0;
        effect.spring = 2.0;
        effect.damping = 0.0;
        // The rest height is `velocity` above the source: the spring 2 and the time 0.5 make that the velocity.
        let lift = velocity as i16;
        bounce_run(
            &mut world,
            BounceKernel::FromOtherList,
            &mut effect,
            &[vertex(0, lift, 0)],
            Some(&[vertex(0, 0, 0)]),
            &mut [vertex(0, 0, 0)],
        );
        assert_eq!(effect.velocities[0], velocity * 2.0 * 0.5, "{velocity}");
        let launched = effect.velocities[0];
        let expected = if launched < 0.0 {
            launched / 0.5
        } else if launched < 5.0 {
            -1.0
        } else if 3.0 < launched {
            launched * 4.0
        } else {
            launched / 0.5
        };
        assert_eq!(world.log.len(), 2, "{velocity}");
        assert_eq!(
            world.log[1],
            format!("set_velocity 5 {expected}"),
            "{velocity}"
        );
    }
}

#[test]
fn only_the_clamped_mode_keeps_the_other_lists_height_above_zero() {
    for (mode, height) in [
        (BounceMode::FromOtherList, -20),
        (BounceMode::FromOtherListClamped, 0),
    ] {
        let mut world = floor_world();
        let mut effect = kernel_effect(mode, vec![0.0]);
        effect.sag = 0.0;
        let mut dst = [vertex(0, 99, 0)];
        bounce_run(
            &mut world,
            BounceKernel::FromOtherList,
            &mut effect,
            &[vertex(0, -40, 0)],
            Some(&[vertex(0, 0, 0)]),
            &mut dst,
        );
        assert_eq!(dst[0].position[1], height, "{mode:?}");
    }
}

#[test]
fn the_other_lists_mode_is_read_before_the_run() {
    // The clamp is the mode at the start of the run (the effect is not changed by a run).
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::FromOtherListClamped, vec![0.0, 0.0]);
    effect.sag = 0.0;
    let mut dst = [vertex(0, 0, 0), vertex(30, 0, 0)];
    bounce_run(
        &mut world,
        BounceKernel::FromOtherList,
        &mut effect,
        &[vertex(0, -40, 0), vertex(30, -40, 0)],
        Some(&[vertex(0, 0, 0), vertex(30, 0, 0)]),
        &mut dst,
    );
    assert_eq!(dst[0].position[1], 0);
    assert_eq!(dst[1].position[1], 0);
}

#[test]
fn the_cursor_walks_on_across_runs() {
    let mut world = floor_world();
    world.fx.bounce.on_bouncy_floor = false;
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![0.0, 0.0, 0.0]);
    effect.sag = 0.0;
    let rest = [vertex(0, 2, 0), vertex(0, 4, 0)];
    let mut first = [vertex(0, 0, 0)];
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &rest[..1],
        None,
        &mut first,
    );
    let mut second = [vertex(0, 0, 0), vertex(0, 0, 0)];
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &rest,
        None,
        &mut second,
    );
    assert_eq!(effect.cursor, 3);
    assert_eq!(effect.velocities, [2.0, 2.0, 4.0]);
}

#[test]
fn an_empty_run_does_nothing() {
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![]);
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &[],
        None,
        &mut [],
    );
    assert_eq!(effect.cursor, 0);
}

#[test]
#[should_panic(expected = "bounce: a vertex past the velocity block")]
fn a_vertex_past_the_velocity_block_panics() {
    let mut world = floor_world();
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![0.0]);
    let rest = [vertex(0, 0, 0), vertex(0, 0, 0)];
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &rest,
        None,
        &mut [vertex(0, 0, 0), vertex(0, 0, 0)],
    );
}

#[test]
fn the_height_is_truncated_towards_zero_through_32_bits_and_kept_in_16() {
    let mut world = TestWorld::new();
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![0.0]);
    effect.spring = 0.0;
    effect.damping = 0.0;
    effect.velocities = vec![-3.0];
    // The height 7 + (-3 * 0.5) = 5.5 -> 5; and 7 + (-3.0 * 1.0 ...) checks the sign below.
    let mut dst = [vertex(0, 7, 0)];
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &[vertex(0, 7, 0)],
        None,
        &mut dst,
    );
    assert_eq!(dst[0].position[1], 5);
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![-3.0]);
    effect.spring = 0.0;
    effect.damping = 0.0;
    let mut dst = [vertex(0, -7, 0)];
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &[vertex(0, -7, 0)],
        None,
        &mut dst,
    );
    assert_eq!(dst[0].position[1], -8);
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![0.0]);
    effect.spring = 0.0;
    effect.damping = 0.0;
    effect.velocities = vec![131_072.0];
    let mut dst = [vertex(0, 100, 0)];
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &[vertex(0, 100, 0)],
        None,
        &mut dst,
    );
    // 100 + 131072 * 0.5 = 65636: the low 16 bits (65636 - 65536 = 100).
    assert_eq!(dst[0].position[1], 100);
}

#[test]
fn the_spring_difference_is_taken_in_32_bits() {
    let mut world = TestWorld::new();
    let mut effect = kernel_effect(BounceMode::MapInPlace, vec![0.0]);
    effect.damping = 0.0;
    effect.frame_time = 1.0;
    effect.spring = 1.0;
    let mut dst = [vertex(0, -30000, 0)];
    bounce_run(
        &mut world,
        BounceKernel::MapInPlace,
        &mut effect,
        &[vertex(0, 30000, 0)],
        None,
        &mut dst,
    );
    assert_eq!(effect.velocities, [60000.0]);
}
