//! Tests of the switch library's pieces the oracle's cases reach rarely or not at all: the words of the part, the linked members'
//! first update and message hook, in a world that records the calls.

use super::*;
use bt_game_core::actors::framework::kind::{ActorInfo, KindRef};
use bt_game_core::actors::framework::{Actor, Actors, Framework};
use bt_game_core::actors::player::AttackKind;

#[derive(Debug, PartialEq)]
enum Call {
    Flag(GameFlag),
    Animation(AnimationIndex),
    Align,
    SendToId(ActorId, Message, i32),
    Pod(Option<MarkerId>, Option<MarkerId>, i32, PodFlags),
    Hit(MarkerId, Option<MarkerId>, HitMatch),
}

struct World {
    framework: Framework,
    calls: Vec<Call>,
    flag_set: bool,
}

impl World {
    fn new() -> World {
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![Actor {
                    marker: Some(MarkerId(7)),
                    ..Actor::default()
                }]),
                ..Framework::default()
            },
            calls: Vec::new(),
            flag_set: false,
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
        unreachable!("the tests send no message to an actor")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("the tests ask no kind")
    }
}

impl SwitchServices for World {
    fn step_timer(&mut self, _: &mut f32) -> bool {
        unreachable!()
    }
    fn step_timer_or_expire(&mut self, _: &mut f32) -> bool {
        unreachable!()
    }
    fn send_to_actor_id(&mut self, id: ActorId, message: Message, argument: i32) -> i32 {
        self.calls.push(Call::SendToId(id, message, argument));
        0
    }
    fn is_stopped(&mut self, _: ActorIndex) -> bool {
        unreachable!()
    }
    fn play_animation(&mut self, _: ActorIndex, index: AnimationIndex) {
        self.calls.push(Call::Animation(index));
    }
    fn pose_vertices_now(&mut self, _: ActorIndex) {
        unreachable!()
    }
    fn align_to_floor(&mut self, _: ActorIndex) -> bool {
        self.calls.push(Call::Align);
        true
    }
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        self.calls.push(Call::Flag(flag));
        self.flag_set
    }
    fn set_progress_flag(&mut self, _: GameFlag) {
        unreachable!()
    }
    fn clear_progress_flag(&mut self, _: GameFlag) {
        unreachable!()
    }
    fn play_sound_list(&mut self, _: i32) {
        unreachable!()
    }
    fn slot_of_transformation(&mut self, _: TransformationId) -> PlayerSlot {
        unreachable!()
    }
    fn nearest_player(&mut self, _: &Vec3) -> (PlayerSlot, Vec3) {
        unreachable!()
    }
    fn transformation_of(&mut self, _: PlayerSlot) -> TransformationId {
        unreachable!()
    }
    fn set_input_frozen_of(&mut self, _: PlayerSlot, _: bool) {
        unreachable!()
    }
    fn floor_flags_of(&mut self, _: PlayerSlot) -> u32 {
        unreachable!()
    }
    fn has_transformation_in(&mut self, _: PlayerSlot, _: TransformationMask) -> bool {
        unreachable!()
    }
    fn main_player(&mut self) -> PlayerSlot {
        unreachable!()
    }
    fn is_present(&mut self, _: PlayerSlot) -> bool {
        unreachable!()
    }
    fn is_stable(&mut self, _: PlayerSlot) -> bool {
        unreachable!()
    }
    fn standing_on(&mut self, _: PlayerSlot) -> Option<MarkerId> {
        unreachable!()
    }
    fn call_to_actor(&mut self, _: PlayerSlot, _: Option<MarkerId>, _: &Vec3) -> bool {
        unreachable!()
    }
    fn querier(&mut self) -> CollisionQuerier {
        CollisionQuerier::default()
    }
    fn run_first_update(&mut self, _: ActorIndex) {
        unreachable!()
    }
    fn enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool {
        self.calls.push(Call::Pod(track, target, node, flags));
        true
    }
    fn actor_of_marker(&mut self, _: MarkerId) -> ActorIndex {
        unreachable!()
    }
    fn main_player_attack_on(&mut self, _: Option<MarkerId>) -> AttackKind {
        unreachable!()
    }
    fn main_player_touch_attack(&mut self) -> AttackKind {
        unreachable!()
    }
    fn has_passed(&mut self, _: ActorIndex, _: f32) -> bool {
        unreachable!()
    }
    fn set_animation_timer(&mut self, _: ActorIndex, _: f32) {
        unreachable!()
    }
    fn is_busy(&mut self, _: PlayerSlot) -> bool {
        unreachable!()
    }
    fn frame_delta(&mut self) -> f32 {
        unreachable!()
    }
    fn apply_hit(&mut self, victim: MarkerId, attacker: Option<MarkerId>, hit: HitMatch) {
        self.calls.push(Call::Hit(victim, attacker, hit));
    }
}

const ACTOR: ActorIndex = ActorIndex(0);
const TARGET: ActorId = ActorId(0x123);

fn link() -> LinkedSwitch {
    LinkedSwitch {
        flag: GameFlag(0x40),
        pressers: Some(TransformationMask(0x201)),
        deactivates_when_pressed: true,
        target: TARGET,
        on_pressed: Message(0x11),
        on_released: Some(Message(0x12)),
        shot: Some(NodeShot {
            node: 5,
            flags: PodFlags(0x10),
        }),
        library_on_press: true,
    }
}

fn part(world: &World) -> Switch {
    world
        .framework
        .actors
        .get(ACTOR)
        .local
        .expect::<Switch>()
        .clone()
}

#[test]
fn the_pressers_and_the_reset_flag_are_two_views_of_one_word() {
    let mut switch = Switch::default();
    assert_eq!(switch.reset_flag(), Some(GameFlag(0)));
    switch.set_pressers(TransformationMask(0x601));
    assert_eq!(switch.pressers(), TransformationMask(0x601));
    assert_eq!(switch.reset_flag(), Some(GameFlag(0x601)));
    switch.set_reset_flag(None);
    assert_eq!(switch.pressers(), ANY_PRESSER);
    switch.set_reset_flag(Some(GameFlag(0x9D4)));
    assert_eq!(switch.pressers(), TransformationMask(0x9D4));
}

#[test]
fn a_linked_first_update_binds_names_the_pressers_and_deactivates_in_that_order() {
    let mut world = World::new();
    bind_linked::<_, Switch>(&mut world, ACTOR, &link());
    assert_eq!(
        world.calls,
        [Call::Flag(GameFlag(0x40)), Call::Animation(UP), Call::Align]
    );
    let switch = part(&world);
    assert_eq!(switch.flag, GameFlag(0x40));
    assert_eq!(switch.pressers(), TransformationMask(0x201));
    assert!(switch.deactivates_when_pressed);
}

#[test]
fn a_linked_first_update_without_pressers_or_deactivation_leaves_the_defaults() {
    let mut world = World::new();
    let link = LinkedSwitch {
        pressers: None,
        deactivates_when_pressed: false,
        ..link()
    };
    bind_linked::<_, Switch>(&mut world, ACTOR, &link);
    let switch = part(&world);
    assert_eq!(switch.pressers(), ANY_PRESSER);
    assert!(!switch.deactivates_when_pressed);
}

#[test]
fn a_press_tells_the_target_starts_the_shot_and_gives_the_library_reply() {
    let mut world = World::new();
    let reply =
        on_message_linked::<_, Switch>(&mut world, ACTOR, messages::SWITCH_PRESSED, 9, &link());
    // The library does not answer message 7.
    assert_eq!(reply, 0);
    assert_eq!(
        world.calls,
        [
            Call::SendToId(TARGET, Message(0x11), 0),
            Call::Pod(Some(MarkerId(7)), None, 5, PodFlags(0x10)),
        ]
    );
}

#[test]
fn a_press_without_a_shot_starts_none() {
    let mut world = World::new();
    let link = LinkedSwitch {
        shot: None,
        ..link()
    };
    on_message_linked::<_, Switch>(&mut world, ACTOR, messages::SWITCH_PRESSED, 0, &link);
    assert_eq!(world.calls, [Call::SendToId(TARGET, Message(0x11), 0)]);
}

#[test]
fn a_member_that_does_not_use_the_library_for_the_press_replies_one() {
    let mut world = World::new();
    let link = LinkedSwitch {
        library_on_press: false,
        ..link()
    };
    let reply =
        on_message_linked::<_, Switch>(&mut world, ACTOR, messages::SWITCH_PRESSED, 0, &link);
    assert_eq!(reply, 1);
    // The other messages still go to the library.
    let reply = on_message_linked::<_, Switch>(&mut world, ACTOR, Message(0x77), 0, &link);
    assert_eq!(reply, 0);
}

#[test]
fn a_release_tells_the_target_only_when_the_link_says_so() {
    let mut world = World::new();
    let reply =
        on_message_linked::<_, Switch>(&mut world, ACTOR, messages::SWITCH_RELEASED, 0, &link());
    assert_eq!(reply, 0);
    assert_eq!(world.calls, [Call::SendToId(TARGET, Message(0x12), 0)]);
    let mut world = World::new();
    let link = LinkedSwitch {
        on_released: None,
        ..link()
    };
    on_message_linked::<_, Switch>(&mut world, ACTOR, messages::SWITCH_RELEASED, 0, &link);
    assert_eq!(world.calls, []);
}

#[test]
fn bind_flag_reports_the_flag_and_starts_the_switch_where_it_belongs() {
    let mut world = World::new();
    assert!(!bind_flag::<_, Switch>(&mut world, ACTOR, GameFlag(5)));
    assert_eq!(world.calls[1], Call::Animation(UP));
    assert_eq!(world.framework.actors.get(ACTOR).target_yaw, HOLD_TIME);
    let mut world = World::new();
    world.flag_set = true;
    assert!(bind_flag::<_, Switch>(&mut world, ACTOR, GameFlag(5)));
    assert_eq!(world.calls[1], Call::Animation(DOWN));
    assert_eq!(world.framework.actors.get(ACTOR).target_yaw, 0.0);
}

#[test]
fn the_tables_hold_the_hooks_of_the_originals_slots() {
    // D_80800DB0: touch, no strike, shot, hit, no asks; D_80800DC4 and D_80800DD8: the touch only.
    let toggle = toggle_handlers::<World>();
    assert!(
        toggle.contact[0].is_some() && toggle.contact[1].is_none() && toggle.contact[2].is_some()
    );
    assert!(toggle.hit.is_some() && toggle.accepts_hit.is_none());
    for table in [
        pound_handlers::<World, Switch>(),
        press_handlers::<World, Switch>(),
    ] {
        assert!(
            table.contact[0].is_some() && table.contact[1].is_none() && table.contact[2].is_none()
        );
        assert!(table.hit.is_none() && table.accepts_hit.is_none());
    }
    assert_ne!(
        pound_handlers::<World, Switch>().contact[0].map(|hook| hook as usize),
        press_handlers::<World, Switch>().contact[0].map(|hook| hook as usize)
    );
}

#[test]
fn the_places_of_the_tables_are_distinct_and_after_the_combat_ones() {
    use crate::handlers::{SWITCH_POUND, SWITCH_PRESS, SWITCH_TOGGLE};
    use bt_game_core::actors::framework::markers::HandlersRef;
    let places = [SWITCH_TOGGLE, SWITCH_POUND, SWITCH_PRESS];
    for (index, place) in places.iter().enumerate() {
        assert!(place.0 > HandlersRef::CONTACT_ONLY.0);
        assert!(!places[..index].contains(place));
    }
}

#[test]
fn the_toggle_table_hands_a_hit_to_the_combat_service() {
    // The hit slot is `func_80108F08`: the oracle's cases never call it, so this pins the hand-over.
    let mut world = World::new();
    let hit = toggle_handlers::<World>()
        .hit
        .expect("the table has a hit hook");
    hit(&mut world, MarkerId(1), Some(MarkerId(2)), HitMatch(5));
    assert_eq!(
        world.calls,
        [Call::Hit(MarkerId(1), Some(MarkerId(2)), HitMatch(5))]
    );
}
