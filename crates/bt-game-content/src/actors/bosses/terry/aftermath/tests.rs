//! Tests of what the oracle's cases do not reach: the descriptor's hooks and a spawn that gives nothing.

use super::*;
use bt_game_core::actors::framework::kind::KindRef;
use bt_game_core::actors::framework::{Actor, Actors, Framework};

const ACTOR: ActorIndex = ActorIndex(0);

/// A world with the scene's actor, whose kinds spawn nothing.
#[derive(Default)]
struct World {
    framework: Framework,
    content: crate::state::Content,
    info: ActorInfo<World>,
    /// The actors that were moved along their paths.
    on_path: Vec<ActorIndex>,
}

impl ActorWorld for World {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        &self.info
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        None
    }
}

impl ContentWorld for World {
    fn content(&self) -> &crate::state::Content {
        &self.content
    }
    fn content_mut(&mut self) -> &mut crate::state::Content {
        &mut self.content
    }
}

impl AftermathServices for World {
    fn progress_flag(&mut self, _: GameFlag) -> bool {
        unreachable!()
    }
    fn current_map(&mut self) -> MapId {
        unreachable!()
    }
    fn step_timer(&mut self, _: &mut f32) -> bool {
        unreachable!()
    }
    fn cutscene_runs(&mut self, _: i32) -> bool {
        unreachable!()
    }
    fn start_cutscene_keeping_music(&mut self, _: MapId, _: Option<MapId>, _: Option<i32>) {
        unreachable!()
    }
    fn end_cutscene(&mut self) {
        unreachable!()
    }
    fn main_enter_pod_with_node_camera(
        &mut self,
        _: Option<MarkerId>,
        _: Option<MarkerId>,
        _: i32,
        _: PodFlags,
    ) -> bool {
        unreachable!()
    }
    fn main_release_pod(&mut self, _: bool) -> i32 {
        unreachable!()
    }
    fn start_dialog(
        &mut self,
        _: Option<MarkerId>,
        _: u32,
        _: u32,
        _: Option<&Vec3>,
        _: i16,
    ) -> u32 {
        unreachable!()
    }
    fn defer_message(&mut self, _: ActorIndex, _: u32) {
        unreachable!()
    }
    fn appear_effect(&mut self, _: ActorIndex, _: AppearFlags, _: AppearKind, _: f32) {
        unreachable!()
    }
    fn follow_path(&mut self, actor: ActorIndex) {
        self.on_path.push(actor);
    }
}

#[test]
fn the_kind_is_registered_with_its_descriptor() {
    let kinds = aftermath_kinds::<World>();
    let [(id, entry)] = kinds.as_slice() else {
        panic!("the module registers one kind");
    };
    assert_eq!(*id, ActorId(0x3D8));
    assert_eq!((entry.data.overlay.0, entry.data.offset), (270, 0x2B88));
    assert_eq!((entry.info)().actor_id, *id);
}

#[test]
fn the_descriptor_holds_the_hooks_of_the_module() {
    let info = aftermath_info::<World>();
    let address = |hook: Option<fn(&mut World, ActorIndex)>| hook.map(|hook| hook as usize);
    let own = |hook: fn(&mut World, ActorIndex)| Some(hook as usize);
    assert_eq!(address(info.update), own(update::<World>));
    assert_eq!(address(info.first_update), own(first_update::<World>));
    let on_message: fn(&mut World, ActorIndex, Message, i32) -> i32 = on_message::<World>;
    assert_eq!(
        info.on_message.map(|hook| hook as usize),
        Some(on_message as usize)
    );

    let mut world = World::default();
    info.alternative_update.unwrap()(&mut world, ACTOR);
    assert_eq!(world.on_path, [ACTOR]);
}

#[test]
#[should_panic(expected = "terry aftermath: reward spawn failed")]
fn a_flight_pad_that_is_not_spawned_stops_the_port() {
    let mut world = World::default();
    world.framework.actors = Actors::from_actors(vec![Actor::default()]);
    spawn_reward(&mut world, ACTOR, 0);
}
