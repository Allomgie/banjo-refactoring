//! Unit tests of `world::mesh_fx::gold_hoard`: each function against the original's behaviour, with the service calls logged.

use super::*;
use crate::actors::framework::array::{Actor, Actors};
use crate::actors::framework::kind::KindRef;
use crate::actors::framework::world::Framework;

const ACTOR: ActorIndex = ActorIndex(0);

struct TestWorld {
    framework: Framework,
    hoard: GoldHoard,
    units: Vec<f32>,
    ints: Vec<i32>,
    count: i16,
    log: Vec<String>,
}

impl TestWorld {
    fn new() -> Self {
        let actor = Actor {
            marker: Some(MarkerId(5)),
            ..Actor::default()
        };
        TestWorld {
            framework: Framework {
                actors: Actors::from_actors(vec![actor]),
                ..Framework::default()
            },
            hoard: GoldHoard::default(),
            units: vec![0.5],
            ints: vec![3],
            count: 40,
            log: Vec::new(),
        }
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
        unreachable!("the hoard asks no kind")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("the hoard asks no kind")
    }
}

impl GoldHoardEnv for TestWorld {
    fn gold_hoard_block(&mut self, _: ActorIndex) -> GoldHoardBlock {
        self.log.push("block".into());
        GoldHoardBlock(0)
    }
    fn gold_hoard_at(&mut self, _: GoldHoardBlock) -> &mut GoldHoard {
        &mut self.hoard
    }
    fn map_mesh_groups(&mut self) -> MeshGroupsRef {
        self.log.push("groups".into());
        MeshGroupsRef(8)
    }
    fn mesh_group_vertex_count(&mut self, groups: MeshGroupsRef, mesh: i16) -> i16 {
        self.log.push(format!("count {} {mesh}", groups.0));
        self.count
    }
    fn next_unit(&mut self) -> f32 {
        self.log.push("unit".into());
        self.units.remove(0)
    }
    fn next_int_in(&mut self, low: i32, high: i32) -> i32 {
        self.log.push(format!("int {low} {high}"));
        self.ints.remove(0)
    }
    fn visit_vertices(&mut self, groups: MeshGroupsRef, mesh: i16, marker: MarkerId) {
        self.log
            .push(format!("visit {} {mesh} {}", groups.0, marker.0));
    }
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex {
        self.log.push(format!("actor_of {}", marker.0));
        ACTOR
    }
    fn spawn_sparkle(&mut self, position: &Vec3, kind: i32) {
        self.log.push(format!(
            "sparkle {} {} {} {kind}",
            position.x, position.y, position.z
        ));
    }
}

#[test]
fn the_descriptor_names_the_hooks() {
    let info = gold_hoard_entry::<TestWorld>();
    assert_eq!(info.actor_id, GOLD_HOARD);
    assert_eq!(info.actor_id, ActorId(0x1BD));
    assert!(std::ptr::fn_addr_eq(
        info.update.unwrap(),
        gold_hoard_update::<TestWorld> as fn(&mut TestWorld, ActorIndex)
    ));
    assert!(std::ptr::fn_addr_eq(
        info.first_update.unwrap(),
        gold_hoard_first_update::<TestWorld> as fn(&mut TestWorld, ActorIndex)
    ));
    assert!(info.on_remove.is_none() && info.on_message.is_none() && info.draw.is_none());
}

#[test]
fn the_first_update_sets_up_the_block_and_hides_the_actor() {
    let mut world = TestWorld::new();
    {
        let actor = world.framework.actors.get_mut(ACTOR);
        actor.behaviour.set_placement_value(0x12);
        actor.rotation.y = 180.0;
        actor.lifecycle.set_visible(true);
    }
    gold_hoard_first_update(&mut world, ACTOR);
    assert_eq!(world.log, ["block", "groups", "count 8 18"]);
    assert_eq!(world.hoard.mesh, 18);
    assert_eq!(world.hoard.vertex_count, 40);
    assert_eq!(world.hoard.chance, 0.5);
    assert!(!world.framework.actors.get(ACTOR).lifecycle.visible());
}

#[test]
fn a_walk_starts_when_the_draw_is_below_the_chance() {
    let mut world = TestWorld::new();
    world.hoard = GoldHoard {
        mesh: 12,
        vertex_count: 40,
        counter: 9,
        target: 1,
        chance: 0.75,
    };
    gold_hoard_update(&mut world, ACTOR);
    assert_eq!(
        world.log,
        ["block", "unit", "groups", "int 0 40", "visit 8 12 5"]
    );
    assert_eq!((world.hoard.counter, world.hoard.target), (0, 3));
}

#[test]
fn no_walk_starts_when_the_draw_is_not_below_the_chance() {
    for draw in [0.75, 0.9] {
        let mut world = TestWorld::new();
        world.units = vec![draw];
        world.hoard = GoldHoard {
            mesh: 12,
            vertex_count: 40,
            counter: 9,
            target: 1,
            chance: 0.75,
        };
        gold_hoard_update(&mut world, ACTOR);
        assert_eq!(world.log, ["block", "unit"]);
        assert_eq!((world.hoard.counter, world.hoard.target), (9, 1));
    }
}

#[test]
fn the_sparkle_appears_at_the_target_vertex_along_the_normal() {
    let mut world = TestWorld::new();
    world.hoard = GoldHoard {
        mesh: 12,
        vertex_count: 40,
        counter: 4,
        target: 4,
        chance: 0.0,
    };
    let vertex = ShortVec3 {
        x: 10,
        y: -20,
        z: 30,
    };
    gold_hoard_vertex(&mut world, MarkerId(5), &vertex, [10, -10, 0]);
    assert_eq!(world.hoard.counter, 5);
    assert_eq!(world.log.len(), 3);
    assert_eq!(world.log[..2], ["actor_of 5", "block"]);
    let at = |value: f32, normal: f32| value + normal * 0.393_700_78;
    assert_eq!(
        world.log[2],
        format!(
            "sparkle {} {} {} 9",
            at(10.0, 10.0),
            at(-20.0, -10.0),
            at(30.0, 0.0)
        )
    );
}

#[test]
fn other_vertices_only_count() {
    for (counter, target) in [(3, 4), (5, 4), (-1, 0)] {
        let mut world = TestWorld::new();
        world.hoard = GoldHoard {
            counter,
            target,
            ..GoldHoard::default()
        };
        gold_hoard_vertex(
            &mut world,
            MarkerId(5),
            &ShortVec3 { x: 0, y: 0, z: 0 },
            [0; 3],
        );
        assert_eq!(world.hoard.counter, counter + 1);
        assert_eq!(world.log, ["actor_of 5", "block"]);
    }
}

#[test]
fn the_counter_wraps() {
    let mut world = TestWorld::new();
    world.hoard = GoldHoard {
        counter: i16::MAX,
        target: 0,
        ..GoldHoard::default()
    };
    gold_hoard_vertex(
        &mut world,
        MarkerId(5),
        &ShortVec3 { x: 0, y: 0, z: 0 },
        [0; 3],
    );
    assert_eq!(world.hoard.counter, i16::MIN);
}
