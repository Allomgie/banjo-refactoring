//! Unit tests of the intro camera: a world that logs its services by name and answers them from fields.

use super::*;
use crate::actors::framework::array::{Actor, Actors};
use crate::actors::framework::kind::{ActorId, KindRef};
use crate::actors::framework::world::Framework;
use std::ptr::fn_addr_eq;

const ACTOR: ActorIndex = ActorIndex(0);

struct World {
    framework: Framework,
    log: Vec<String>,
    map: u16,
    passed_from: f32,
}

impl World {
    fn new() -> World {
        let actor = Actor {
            marker: Some(MarkerId(5)),
            ..Actor::default()
        };
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![actor]),
                ..Framework::default()
            },
            log: Vec::new(),
            map: 0x1A1,
            passed_from: f32::MAX,
        }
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

impl CameraServices for World {
    fn current_map(&mut self) -> MapId {
        MapId(self.map)
    }
    fn enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) {
        self.log
            .push(format!("pod {track:?} {target:?} {node} {:#x}", flags.0));
    }
    fn node_camera_passed(&mut self, time: f32) -> bool {
        self.log.push(format!("passed {time}"));
        time >= self.passed_from
    }
    fn cue_audio(&mut self, marker: MarkerId, cue: i32, target: AudioTarget) {
        self.log
            .push(format!("cue {} {cue:#x} {}", marker.0, target.0));
    }
}

#[test]
fn the_first_update_stores_the_map_and_enters_the_pod_with_the_yaw_as_node() {
    let mut world = World::new();
    world.actors_mut().get_mut(ACTOR).rotation.y = 12.75;
    world.actors_mut().get_mut(ACTOR).ids.0 = 0xFFFF_FE00;
    intro_camera_first_update(&mut world, ACTOR);
    assert_eq!(world.actors().get(ACTOR).ids.0, 0xFFFF_FFA1);
    assert_eq!(world.log, ["pod Some(MarkerId(5)) None 12 0x6822"]);
}

#[test]
fn the_update_checks_every_cue_of_the_map_in_order_and_fires_the_passed_ones() {
    let mut world = World::new();
    world.actors_mut().get_mut(ACTOR).ids.set_kind_value(0xA4);
    world.passed_from = 4200.0;
    intro_camera_update(&mut world, ACTOR);
    assert_eq!(
        world.log,
        [
            "passed 1",
            "passed 4200",
            "cue 5 0x68 -2",
            "passed 4200",
            "cue 5 0x69 -2",
            "passed 4195",
        ]
    );
}

#[test]
fn a_map_without_cues_asks_nothing() {
    let mut world = World::new();
    world.actors_mut().get_mut(ACTOR).ids.set_kind_value(0x199);
    intro_camera_update(&mut world, ACTOR);
    world.actors_mut().get_mut(ACTOR).ids.set_kind_value(0x17E);
    intro_camera_update(&mut world, ACTOR);
    assert!(world.log.is_empty());
}

#[test]
fn the_map_196_has_its_own_cue_and_falls_into_nothing() {
    assert_eq!(
        camera_cues(0x196),
        [CameraCue {
            time: 4800.0,
            cue: 0xAD
        }]
    );
    assert!(camera_cues(0x17E).is_empty());
}

#[test]
fn the_message_hook_answers_zero() {
    let mut world = World::new();
    let reply = intro_camera_on_message(&mut world, ACTOR, Message(0), 7);
    assert_eq!(reply, 0);
    assert!(world.log.is_empty());
}

#[test]
fn the_camera_descriptor_has_its_four_hooks() {
    let info = intro_camera_entry::<World>();
    assert!(fn_addr_eq(
        info.update.expect("update"),
        intro_camera_update::<World> as fn(&mut World, _)
    ));
    assert!(fn_addr_eq(
        info.on_remove.expect("on_remove"),
        intro_camera_on_remove::<World> as fn(&mut World, _)
    ));
    assert!(fn_addr_eq(
        info.first_update.expect("first_update"),
        intro_camera_first_update::<World> as fn(&mut World, _)
    ));
    assert!(fn_addr_eq(
        info.on_message.expect("on_message"),
        intro_camera_on_message::<World> as fn(&mut World, _, Message, i32) -> i32
    ));
}
