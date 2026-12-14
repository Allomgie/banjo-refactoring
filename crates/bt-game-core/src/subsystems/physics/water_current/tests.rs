//! Unit tests of the water currents: the descriptors' hooks, the order of the calls, the decisions between two
//! calls of one service (the layers' models, the three vertices) and the panics the oracle's stubs cannot tell
//! apart.

use super::{
    CurrentEnv, FLOW_CURRENT, FlowTriangle, WAVE_CURRENT, current_kinds, depth_fade, feels_current,
    flow_direction, flow_entry, flow_info, flow_update, radial_push, read_flow_triangle,
    slope_normal, wave_entry, wave_info, wave_update,
};
use crate::actors::framework::array::{Actor, ActorIndex, Actors};
use crate::actors::framework::flags::BehaviourFlags;
use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use crate::actors::framework::world::{ActorWorld, AssetRef, Framework};
use crate::actors::player::{MediumClass, PlayerSlot};
use crate::world::scene::MapLayer;
use crate::world::spatial::{CollisionTriangle, SurfaceFlags};
use bt_assets::model::N64Vertex;
use bt_core::math::trig::{
    ARCSINE_INDEX_WORDS, ArcsineIndex, SINE_TABLE_LEN, SineTable, normalize_radians,
    sin_cos_radians,
};
use bt_core::math::vec3::{Vec3, length};
use std::ptr::fn_addr_eq;

/// The actor of the tests.
const ACTOR: ActorIndex = ActorIndex(0);
/// The player's slot.
const PLAYER: PlayerSlot = PlayerSlot(3);
/// The model of the translucent layer.
const TRANSLUCENT: AssetRef = AssetRef(0x11);
/// The model of the opaque layer.
const OPAQUE: AssetRef = AssetRef(0x22);

/// Installs the sine table and the arcsine index the unit tests of the crate share (computed, not the game's).
fn install_tables() {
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
    let mut index = vec![0u32; ARCSINE_INDEX_WORDS];
    let put_byte = |words: &mut [u32], offset: usize, value: u8| {
        let shift = 24 - 8 * (offset % 4);
        words[offset / 4] = (words[offset / 4] & !(0xFF << shift)) | (u32::from(value) << shift);
    };
    for bucket in 63..65 {
        put_byte(&mut index, bucket, 0xFF);
    }
    index[0x84 / 4 + 2] = 9;
    for entry in 0..=513usize {
        let argument = entry as f32 / 512.0;
        let cell = (0..512usize)
            .rev()
            .find(|&c| f32::from_bits(words[c]) <= argument)
            .unwrap_or(0)
            .min(511);
        let offset = 0xF4 + 2 * entry;
        let shift = 16 - 16 * ((offset / 2) % 2);
        index[offset / 4] = (index[offset / 4] & !(0xFFFF << shift)) | ((cell as u32) << shift);
    }
    ArcsineIndex::from_words(&index)
        .expect("a synthetic index")
        .install();
}

/// The world of the tests: one actor, the services logged by name and answered from plain fields.
struct TestWorld {
    framework: Framework,
    log: Vec<String>,
    can_use: bool,
    medium: MediumClass,
    surface: f32,
    height: f32,
    triangle: CollisionTriangle,
    translucent: Option<AssetRef>,
    opaque: Option<AssetRef>,
    vertices: Vec<N64Vertex>,
    position: Vec3,
    moved_to: Vec<Vec3>,
    delta: f32,
}

impl TestWorld {
    /// A world with a flat, upward-facing triangle whose U grows along x, the player in the air.
    fn new(yaw: f32, strength: u32, id: u32) -> Self {
        let actor = Actor {
            rotation: Vec3::new(0.0, yaw, 0.0),
            behaviour: BehaviourFlags(strength << 7),
            ..Actor::default()
        };
        let vertex = |x: i16, z: i16, u: i16| N64Vertex {
            position: [x, 0, z],
            flags: 0,
            texture: [u, 0],
            color: [0; 4],
        };
        TestWorld {
            framework: Framework {
                actors: Actors::from_actors(vec![actor]),
                ..Framework::default()
            },
            log: Vec::new(),
            can_use: true,
            medium: MediumClass::AIR,
            surface: 0.0,
            height: 0.0,
            triangle: CollisionTriangle {
                vertices: [0, 1, 2],
                unknown_06: 0,
                flags: SurfaceFlags(id << 27),
            },
            translucent: Some(TRANSLUCENT),
            opaque: Some(OPAQUE),
            // The normal points up; the line of constant U (U 0) runs along z, U grows along x.
            vertices: vec![vertex(0, 0, 0), vertex(0, 10, 0), vertex(10, 0, 10)],
            position: Vec3::new(1.0, 2.0, 3.0),
            moved_to: Vec::new(),
            delta: 0.5,
        }
    }

    fn actor(&self) -> &Actor {
        self.framework.actors.get(ACTOR)
    }

    /// The calls whose name is `name` (before a space).
    fn calls(&self, name: &str) -> usize {
        self.log
            .iter()
            .filter(|call| call.split(' ').next() == Some(name))
            .count()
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

    fn kind_of(&mut self, _: crate::actors::framework::kind::ActorId) -> Option<KindRef> {
        unreachable!("the tests make no kind")
    }
}

impl CurrentEnv for TestWorld {
    fn main_player(&mut self) -> PlayerSlot {
        self.log.push("main_player".to_string());
        PLAYER
    }

    fn can_use_current(&mut self, player: PlayerSlot) -> bool {
        self.log.push(format!("can_use_current {}", player.0));
        self.can_use
    }

    fn main_player_medium_class(&mut self) -> MediumClass {
        self.log.push("medium".to_string());
        self.medium
    }

    fn surface_height_of(&mut self, player: PlayerSlot) -> f32 {
        self.log.push(format!("surface {}", player.0));
        self.surface
    }

    fn player_height(&mut self, player: PlayerSlot) -> f32 {
        self.log.push(format!("height {}", player.0));
        self.height
    }

    fn water_triangle_of(&mut self, player: PlayerSlot) -> CollisionTriangle {
        self.log.push(format!("triangle {}", player.0));
        self.triangle
    }

    fn map_layer_model(&mut self, layer: MapLayer) -> Option<AssetRef> {
        self.log.push(format!("layer {layer:?}"));
        match layer {
            MapLayer::Translucent => self.translucent,
            MapLayer::Opaque => self.opaque,
        }
    }

    fn model_vertices(&mut self, model: AssetRef, indices: [u16; 3]) -> Option<[N64Vertex; 3]> {
        self.log
            .push(format!("vertices {:#x} {indices:?}", model.0));
        let at = |index: u16| self.vertices.get(usize::from(index)).copied();
        Some([at(indices[0])?, at(indices[1])?, at(indices[2])?])
    }

    fn main_player_next_position(&mut self) -> Vec3 {
        self.log.push("next_position".to_string());
        self.position
    }

    fn main_player_move_to(&mut self, position: &Vec3) {
        self.log.push("move_to".to_string());
        self.moved_to.push(*position);
    }

    fn frame_delta(&mut self) -> f32 {
        self.log.push("frame_delta".to_string());
        self.delta
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-3 * (1.0 + b.abs())
}

fn assert_close(got: f32, wanted: f32) {
    assert!(close(got, wanted), "{got} is not {wanted}");
}

#[test]
fn the_kinds_have_the_ids_of_the_original_descriptors() {
    // The ids are the first word of `D_808007D0_chbanjocurrent` and `D_80800818_chbanjocurrent`.
    assert_eq!(FLOW_CURRENT, ActorId(0x1D1));
    assert_eq!(WAVE_CURRENT, ActorId(0x1D6));
}

#[test]
fn the_flow_descriptor_names_its_id_and_hook() {
    for info in [flow_entry::<TestWorld>(), flow_info::<TestWorld>()] {
        assert_eq!(info.actor_id, FLOW_CURRENT);
        assert!(fn_addr_eq(
            info.update.expect("update"),
            flow_update::<TestWorld> as fn(&mut TestWorld, _)
        ));
        assert!(
            info.on_remove.is_none() && info.first_update.is_none() && info.on_message.is_none()
        );
    }
}

#[test]
fn the_wave_descriptor_names_its_id_and_hook() {
    for info in [wave_entry::<TestWorld>(), wave_info::<TestWorld>()] {
        assert_eq!(info.actor_id, WAVE_CURRENT);
        assert!(fn_addr_eq(
            info.update.expect("update"),
            wave_update::<TestWorld> as fn(&mut TestWorld, _)
        ));
        assert!(
            info.on_remove.is_none() && info.first_update.is_none() && info.on_message.is_none()
        );
    }
}

#[test]
fn the_kinds_list_pairs_each_id_with_its_descriptor() {
    let [(first, flow), (second, wave)] = current_kinds::<TestWorld>();
    assert_eq!((first, second), (FLOW_CURRENT, WAVE_CURRENT));
    assert!(fn_addr_eq(
        flow.update.expect("flow"),
        flow_update::<TestWorld> as fn(&mut TestWorld, _)
    ));
    assert!(fn_addr_eq(
        wave.update.expect("wave"),
        wave_update::<TestWorld> as fn(&mut TestWorld, _)
    ));
    assert_eq!((flow.actor_id, wave.actor_id), (FLOW_CURRENT, WAVE_CURRENT));
}

#[test]
fn feeling_a_current_asks_the_main_player_and_returns_the_answer() {
    for answer in [true, false] {
        let mut world = TestWorld::new(0.0, 1, 1);
        world.can_use = answer;
        assert_eq!(feels_current(&mut world), answer);
        assert_eq!(world.log, ["main_player", "can_use_current 3"]);
    }
}

#[test]
fn the_triangle_reads_the_translucent_layer_first() {
    let mut world = TestWorld::new(0.0, 1, 1);
    read_flow_triangle(&mut world, [0, 1, 2]);
    assert_eq!(world.log, ["layer Translucent", "vertices 0x11 [0, 1, 2]"]);
}

#[test]
fn the_triangle_falls_back_to_the_opaque_layer() {
    let mut world = TestWorld::new(0.0, 1, 1);
    world.translucent = None;
    read_flow_triangle(&mut world, [2, 1, 0]);
    assert_eq!(
        world.log,
        [
            "layer Translucent",
            "layer Opaque",
            "vertices 0x22 [2, 1, 0]"
        ]
    );
}

#[test]
#[should_panic(expected = "water current: the map has no model")]
fn a_map_without_a_model_panics() {
    let mut world = TestWorld::new(0.0, 1, 1);
    world.translucent = None;
    world.opaque = None;
    read_flow_triangle(&mut world, [0, 1, 2]);
}

#[test]
#[should_panic(expected = "water current: a vertex past the map model's list")]
fn a_vertex_past_the_list_panics() {
    let mut world = TestWorld::new(0.0, 1, 1);
    read_flow_triangle(&mut world, [0, 1, 3]);
}

#[test]
fn the_triangle_converts_the_vertices_and_their_texture_coordinates() {
    let mut world = TestWorld::new(0.0, 1, 1);
    world.vertices[1] = N64Vertex {
        position: [-7, 8, 9],
        flags: 0,
        texture: [5, -6],
        color: [0; 4],
    };
    let triangle = read_flow_triangle(&mut world, [1, 0, 2]);
    assert_eq!(triangle.positions[0], Vec3::new(-7.0, 8.0, 9.0));
    assert_eq!(triangle.positions[1], Vec3::new(0.0, 0.0, 0.0));
    assert_eq!(triangle.positions[2], Vec3::new(10.0, 0.0, 0.0));
    assert_eq!(triangle.uvs, [[5.0, -6.0], [0.0, 0.0], [10.0, 0.0]]);
}

/// The order by U of three vertices with the given U values.
fn order_of(us: [i16; 3]) -> [usize; 3] {
    let mut world = TestWorld::new(0.0, 1, 1);
    for (vertex, u) in world.vertices.iter_mut().zip(us) {
        vertex.texture[0] = u;
    }
    read_flow_triangle(&mut world, [0, 1, 2]).order
}

#[test]
fn the_order_is_left_rotated_while_the_third_u_does_not_pass_the_second() {
    assert_eq!(order_of([0, 1, 2]), [0, 1, 2]);
    assert_eq!(order_of([1, 0, 2]), [0, 1, 2]);
    assert_eq!(order_of([2, 1, 0]), [1, 2, 0]);
    assert_eq!(order_of([0, 2, 1]), [2, 0, 1]);
    assert_eq!(order_of([2, 0, 1]), [0, 1, 2]);
}

#[test]
fn equal_third_and_second_u_rotate() {
    // `<=`: a tie counts as passed, twice (the second test looks at the rotated order).
    assert_eq!(order_of([0, 1, 1]), [2, 0, 1]);
    assert_eq!(order_of([5, 5, 5]), [2, 0, 1]);
}

#[test]
fn the_flow_follows_u_and_is_steepened_by_the_slope() {
    install_tables();
    let mut world = TestWorld::new(0.0, 1, 1);
    // U is 0 along the edge of vertices 0 and 1 (the z axis) and 10 at vertex 2: the direction is the line
    // of constant U from the vertex by U to the edge point of the same U, along +z; the triangle faces up,
    // so there is no steepening.
    let flat = read_flow_triangle(&mut world, [0, 1, 2]);
    let direction = flow_direction(&flat);
    assert_close(direction.x, 0.0);
    assert_close(direction.y, 0.0);
    assert_close(direction.z, 1.0);
}

fn triangle_of(positions: [Vec3; 3], us: [f32; 3], order: [usize; 3]) -> FlowTriangle {
    FlowTriangle {
        positions,
        uvs: us.map(|u| [u, 0.0]),
        order,
    }
}

#[test]
fn a_triangle_facing_down_flows_ten_times_faster() {
    install_tables();
    let (a, b, c) = (
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(10.0, 0.0, 0.0),
        Vec3::new(10.0, 0.0, 10.0),
    );
    // The normal of (b - a) x (c - a) points down: the angle is 180 degrees, one plus 180 / 20.
    let down = flow_direction(&triangle_of([a, b, c], [0.0, 0.0, 10.0], [0, 1, 2]));
    assert_close(down.x, 10.0);
    assert_close(down.y, 0.0);
    assert_close(down.z, 0.0);
    // The mirrored triangle faces up: no steepening.
    let up = flow_direction(&triangle_of([a, c, b], [0.0, 10.0, 0.0], [0, 2, 1]));
    assert_close(length(&up), 1.0);
}

#[test]
fn no_change_of_u_gives_no_flow() {
    install_tables();
    let (a, b, c) = (
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(10.0, 0.0, 0.0),
        Vec3::new(10.0, 0.0, 10.0),
    );
    let still = flow_direction(&triangle_of([a, b, c], [3.0, 3.0, 3.0], [0, 1, 2]));
    assert_eq!(still, Vec3::new(0.0, 0.0, 0.0));
}

#[test]
fn the_flow_point_interpolates_along_the_edge_by_u() {
    install_tables();
    // U 0, 10, 20: the point on the edge of the second and third vertex that has the first vertex's U lies at
    // t = -1.
    let (a, b, c) = (
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::new(10.0, 0.0, 0.0),
        Vec3::new(20.0, 0.0, 0.0),
    );
    let direction = flow_direction(&triangle_of([a, b, c], [0.0, 10.0, 20.0], [0, 1, 2]));
    // edge = c - b = (10, 0, 0), du = 10, t = (0 - 10) / 10 = -1, point = b - edge = (0, 0, 0); the direction
    // runs from a to the point: (0, 0, -5), normalised to (0, 0, -1); the triangle faces down: times 10.
    assert_close(direction.x, 0.0);
    assert_close(direction.y, 0.0);
    assert_close(direction.z, -10.0);
}

/// Runs the flow update with the actor of the world.
fn flow(world: &mut TestWorld) {
    flow_update(world, ACTOR);
}

#[test]
fn the_flow_update_moves_the_player_along_the_flow() {
    install_tables();
    let mut world = TestWorld::new(1.0, 4, 1);
    flow(&mut world);
    assert_eq!(
        world.log,
        [
            "main_player",
            "can_use_current 3",
            "main_player",
            "medium",
            "triangle 3",
            "layer Translucent",
            "vertices 0x11 [0, 1, 2]",
            "next_position",
            "frame_delta",
            "move_to"
        ]
    );
    // delta 0.5 times strength 4 times fade 1, along +z (up-facing triangle: no steepening).
    let [moved] = world.moved_to[..] else {
        panic!("one move")
    };
    assert_close(moved.x, 1.0);
    assert_close(moved.y, 2.0);
    assert_close(moved.z, 3.0 + 2.0);
}

#[test]
fn the_flow_with_a_yaw_of_zero_computes_the_move_and_never_applies_it() {
    install_tables();
    let mut world = TestWorld::new(0.0, 4, 9);
    flow(&mut world);
    assert_eq!(world.calls("next_position"), 1);
    assert_eq!(world.calls("frame_delta"), 1);
    assert_eq!(world.calls("move_to"), 0);
}

#[test]
fn the_flow_stops_where_the_original_does() {
    install_tables();
    // The player cannot feel a current.
    let mut world = TestWorld::new(1.0, 4, 1);
    world.can_use = false;
    flow(&mut world);
    assert_eq!(world.log, ["main_player", "can_use_current 3"]);
    // On the ground.
    let mut world = TestWorld::new(1.0, 4, 1);
    world.medium = MediumClass::GROUND;
    flow(&mut world);
    assert_eq!(world.calls("triangle"), 0);
    // A triangle without a current id (the flags' other bits do not count).
    let mut world = TestWorld::new(1.0, 4, 0);
    world.triangle.flags = SurfaceFlags(0x87FF_FFFF);
    flow(&mut world);
    assert_eq!(world.calls("layer"), 0);
    // A yaw that names another id.
    let mut world = TestWorld::new(2.0, 4, 1);
    flow(&mut world);
    assert_eq!(world.calls("layer"), 0);
    assert_eq!(world.calls("move_to"), 0);
}

#[test]
fn the_current_id_is_bits_30_to_27_of_the_flags() {
    install_tables();
    for id in 1..16u32 {
        let mut world = TestWorld::new(id as f32, 4, id);
        world.triangle.flags = SurfaceFlags((id << 27) | 0x8000_0000 | 0x07FF_FFFF);
        flow(&mut world);
        assert_eq!(world.calls("move_to"), 1, "id {id}");
    }
    let mut world = TestWorld::new(1.5, 4, 1);
    flow(&mut world);
    assert_eq!(
        world.calls("move_to"),
        0,
        "a yaw that is no whole id matches nothing"
    );
}

#[test]
fn the_flow_fades_with_the_depth_under_water() {
    install_tables();
    let mut world = TestWorld::new(1.0, 4, 1);
    world.medium = MediumClass::UNDERWATER;
    world.surface = 600.0;
    world.height = 100.0;
    flow(&mut world);
    // depth 500: fade 1 - 500 * 0.001 = 0.5.
    assert_eq!(
        &world.log[..5],
        [
            "main_player",
            "can_use_current 3",
            "main_player",
            "medium",
            "surface 3"
        ]
    );
    assert_eq!(world.log[5], "height 3");
    assert_close(world.moved_to[0].z, 3.0 + 1.0);
}

#[test]
fn the_flow_stops_at_a_depth_of_a_thousand_and_clamps_a_negative_depth() {
    install_tables();
    let mut at_limit = TestWorld::new(1.0, 4, 1);
    at_limit.medium = MediumClass::UNDERWATER;
    at_limit.surface = 1000.0;
    flow(&mut at_limit);
    assert_eq!(at_limit.calls("triangle"), 0);
    let mut just_inside = TestWorld::new(1.0, 4, 1);
    just_inside.medium = MediumClass::UNDERWATER;
    just_inside.surface = 999.0;
    flow(&mut just_inside);
    assert_eq!(just_inside.calls("move_to"), 1);
    let mut above = TestWorld::new(1.0, 4, 1);
    above.medium = MediumClass::UNDERWATER;
    above.surface = -20.0;
    flow(&mut above);
    assert_close(above.moved_to[0].z, 3.0 + 2.0);
}

#[test]
fn a_medium_that_is_neither_ground_nor_water_does_not_fade() {
    install_tables();
    for medium in [MediumClass::AIR, MediumClass(3)] {
        let mut world = TestWorld::new(1.0, 4, 1);
        world.medium = medium;
        world.surface = 5000.0;
        flow(&mut world);
        assert_eq!(world.calls("surface"), 0);
        assert_close(world.moved_to[0].z, 3.0 + 2.0);
    }
}

#[test]
fn the_radial_push_follows_the_sine_of_the_distance_behind_the_phase() {
    install_tables();
    let (height, push) = radial_push(&Vec3::new(3.0, 0.0, 4.0), 0.0);
    let angle = 5.0 * 0.015707964f32;
    assert_close(height, 20.0 * angle.sin());
    let speed = angle.cos() * 20.0 * 0.015707964;
    assert_close(push[0], 3.0 * speed / 5.0);
    assert_close(push[1], 4.0 * speed / 5.0);
}

#[test]
fn the_phase_moves_the_wave_back() {
    install_tables();
    let (height, _) = radial_push(&Vec3::new(5.0, 0.0, 0.0), 5.0);
    assert_close(height, 0.0);
    let (height, _) = radial_push(&Vec3::new(5.0, 0.0, 0.0), -5.0);
    assert_close(height, 20.0 * (10.0f32 * 0.015707964).sin());
}

#[test]
fn at_the_origin_the_push_is_the_offset_times_the_speed() {
    install_tables();
    let (_, push) = radial_push(&Vec3::new(0.0, 0.0, 0.0), 0.0);
    assert_eq!(push, [0.0, 0.0]);
}

/// Runs the wave update with the actor of the world.
fn wave(world: &mut TestWorld) {
    wave_update(world, ACTOR);
}

#[test]
fn the_wave_advances_its_phase_then_pushes_radially() {
    install_tables();
    let mut world = TestWorld::new(2.0, 3, 2);
    world.position = Vec3::new(30.0, 7.0, 40.0);
    world.framework.actors.get_mut(ACTOR).timer = 1.0;
    wave(&mut world);
    // The phase: 1 + 0.5 * 3 * 4 = 7.
    assert_close(world.actor().timer, 7.0);
    assert_eq!(
        world.log,
        [
            "main_player",
            "can_use_current 3",
            "main_player",
            "frame_delta",
            "medium",
            "triangle 3",
            "next_position",
            "move_to"
        ]
    );
    let (_, push) = radial_push(&Vec3::new(30.0, 7.0, 40.0), 7.0);
    let [moved] = world.moved_to[..] else {
        panic!("one move")
    };
    assert_close(moved.x, 30.0 + push[0] * 8.0);
    assert_close(moved.y, 7.0);
    assert_close(moved.z, 40.0 + push[1] * 8.0);
}

#[test]
fn the_wave_advances_even_where_it_does_not_push() {
    install_tables();
    // On the ground: the phase still runs.
    let mut world = TestWorld::new(2.0, 3, 2);
    world.medium = MediumClass::GROUND;
    wave(&mut world);
    assert_close(world.actor().timer, 6.0);
    assert_eq!(world.calls("triangle"), 0);
    // Where the player cannot feel a current it does not.
    let mut world = TestWorld::new(2.0, 3, 2);
    world.can_use = false;
    wave(&mut world);
    assert_eq!(world.actor().timer, 0.0);
    assert_eq!(world.log, ["main_player", "can_use_current 3"]);
}

#[test]
fn the_wave_needs_an_id_that_equals_the_yaw() {
    install_tables();
    // A yaw of 0 matches nothing (an id of 0 returns before the compare).
    for (yaw, id) in [(0.0, 0), (0.0, 3), (2.0, 3), (3.0, 0), (2.5, 2)] {
        let mut world = TestWorld::new(yaw, 3, id);
        wave(&mut world);
        assert_eq!(world.calls("move_to"), 0, "yaw {yaw} id {id}");
    }
    let mut world = TestWorld::new(3.0, 3, 3);
    wave(&mut world);
    assert_eq!(world.calls("move_to"), 1);
}

#[test]
fn the_wave_fades_to_nothing_at_a_depth_of_two_thousand() {
    install_tables();
    let mut at_limit = TestWorld::new(2.0, 3, 2);
    at_limit.medium = MediumClass::UNDERWATER;
    at_limit.surface = 2000.0;
    wave(&mut at_limit);
    assert_eq!(at_limit.calls("move_to"), 0);
    // depth 1000: fade 1 - 1000 * 0.0005 = 0.5.
    let mut half = TestWorld::new(2.0, 3, 2);
    half.position = Vec3::new(30.0, 0.0, 40.0);
    half.medium = MediumClass::UNDERWATER;
    half.surface = 1000.0;
    wave(&mut half);
    let (_, push) = radial_push(&Vec3::new(30.0, 0.0, 40.0), 6.0);
    assert_close(half.moved_to[0].x, 30.0 + push[0] * 8.0 * 0.5);
    assert_close(half.moved_to[0].z, 40.0 + push[1] * 8.0 * 0.5);
    // A surface below the player clamps the depth at 0: no fade.
    let mut clamped = TestWorld::new(2.0, 3, 2);
    clamped.position = Vec3::new(30.0, 0.0, 40.0);
    clamped.medium = MediumClass::UNDERWATER;
    clamped.surface = -50.0;
    wave(&mut clamped);
    assert_close(clamped.moved_to[0].x, 30.0 + push[0] * 8.0);
}

#[test]
fn large_triangles_keep_the_originals_float_order() {
    // Large coordinates make the f32 rounding depend on which edges and which end of the U edge are used.
    install_tables();
    let positions = [
        Vec3::new(-25706.0, 9688.0, -29138.0),
        Vec3::new(29560.0, 24884.0, 751.0),
        Vec3::new(-13003.0, 6096.0, -14643.0),
    ];
    let mut normal = Vec3::default();
    slope_normal(&positions, &mut normal);
    assert_eq!(normal, Vec3::new(0.49491328, -0.6365672, -0.59147525));
    let triangle = FlowTriangle {
        positions: [
            Vec3::new(-2707.0, -1887.0, 1054.0),
            Vec3::new(-1223.0, -887.0, 2505.0),
            Vec3::new(573.0, 2133.0, -534.0),
        ],
        uvs: [[26.0, 0.0], [32.0, 0.0], [24.0, 0.0]],
        order: [2, 0, 1],
    };
    assert_eq!(
        flow_direction(&triangle),
        Vec3::new(-2.18628, -2.5214424, 0.63962775)
    );
}

#[test]
fn the_fade_is_one_minus_the_depth_times_the_rate_in_f32() {
    // Depths where `depth * rate` and `depth / limit` round differently.
    let mut world = TestWorld::new(1.0, 4, 1);
    world.medium = MediumClass::UNDERWATER;
    world.surface = 846.7389;
    world.height = 0.0;
    assert_eq!(
        depth_fade(&mut world, PlayerSlot(3), 1000.0, 0.001),
        Some(1.0 - 846.7389f32 * 0.001)
    );
    world.surface = 1694.1726;
    assert_eq!(
        depth_fade(&mut world, PlayerSlot(3), 2000.0, 0.0005),
        Some(1.0 - 1694.1726f32 * 0.0005)
    );
}

#[test]
fn the_radial_push_at_the_origin_scales_the_offset_by_the_speed() {
    install_tables();
    // Squares that underflow make the length 0 although the offset is not the zero vector.
    let offset = Vec3::new(1.0e-30, 2.0e-30, 3.0e-30);
    assert_eq!(length(&offset), 0.0);
    let (_, push) = radial_push(&offset, 0.0);
    let speed = sin_cos_radians(normalize_radians(0.0)).cos * 20.0 * 0.015707964;
    assert_eq!(push, [1.0e-30 * speed, 3.0e-30 * speed]);
}
