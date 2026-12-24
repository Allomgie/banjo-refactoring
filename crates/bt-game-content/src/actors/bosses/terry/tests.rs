//! Tests of what the oracle's cases do not reach: the descriptor's hooks, the change from one state to another (the oracle's stub
//! of the animation leaves the state as it is), the cut to the beaten Terry, flags beside those of the eggs, a volley without
//! shots, a camera mode nobody sets, the last bits of a yaw, a camera almost at Terry's own yaw, and a body
//! that was not drawn.

use super::*;
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
use bt_game_core::actors::framework::kind::KindRef;
use bt_game_core::actors::framework::{Actor, Actors, Framework};
use bt_game_core::actors::player::InterruptReply;

/// What the world was asked for, as far as a test looks at it.
#[derive(Debug, PartialEq)]
enum Call {
    Animation(AnimationIndex),
    Cut(AnimationIndex),
    Draw(ActorIndex),
    FollowPath(ActorIndex),
}

/// A world with one Terry, whose animations set the state as the framework's do.
struct World {
    framework: Framework,
    content: crate::state::Content,
    calls: Vec<Call>,
    /// The point of the drawn body, if it was drawn.
    body: Option<Vec3>,
    /// The answer of the progress flags read as a number.
    counter: i32,
}

const ACTOR: ActorIndex = ActorIndex(0);

impl World {
    fn in_state(state: AnimationIndex) -> World {
        // A table of zeros: the directions are not what these tests check.
        SineTable::from_words(&[0u32; SINE_TABLE_LEN])
            .expect("a table of the right length")
            .install();
        let mut framework = Framework::default();
        let mut actor = Actor {
            marker: Some(MarkerId(3)),
            // On an axis, where no yaw needs the arcsine table.
            position: Vec3::new(0.0, 2.0, 3.0),
            ..Actor::default()
        };
        actor.territory.set_kind_state(state.0);
        actor.local_data[0] = terry_block();
        framework.actors = Actors::from_actors(vec![actor]);
        World {
            framework,
            content: crate::state::Content::default(),
            calls: Vec::new(),
            body: None,
            counter: 0,
        }
    }

    fn enter(&mut self, index: AnimationIndex) {
        let this = self.framework.actors.get_mut(ACTOR);
        this.territory.set_kind_state(index.0);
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
        unreachable!("the tests look up no kind")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("the tests look up no kind")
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

/// The services a test only needs an answer of, or none.
macro_rules! answers {
    ($(fn $name:ident($($ty:ty),*) $(-> $ret:ty = $value:expr)?;)*) => {
        $(
            fn $name(&mut self, $(_: $ty),*) $(-> $ret)? {
                $($value)?
            }
        )*
    };
}

impl TerryServices for World {
    answers! {
        fn progress_flag(GameFlag) -> bool = false;
        fn set_progress_flag(GameFlag);
        fn clear_progress_flag(GameFlag);
        fn current_map() -> MapId = NEST;
        fn frame_delta() -> f32 = 0.0;
        fn step_timer(&mut f32) -> bool = false;
        fn step_timer_or_expire(&mut f32) -> bool = false;
        fn chance(f32) -> bool = true;
        fn next_int_in(i32, i32) -> i32 = 0;
        fn next_float_in(f32, f32) -> f32 = 1.0;
        fn ending_cutscene_runs() -> bool = false;
        fn start_cutscene(MapId, i32);
        fn end_cutscene();
        fn transition_covers_screen() -> bool = false;
        fn start_listed_transition(i32);
        fn start_letterbox_opening(i32, i32);
        fn start_letterbox_closing(i32, i32);
        fn in_replay_mode() -> bool = false;
        fn unlock_frontend_entry(i32);
        fn leave_replay_entry();
        fn restart_replay_entry();
        fn show_map_intro_text(bool) -> bool = false;
        fn show_intro_text(u16, i16, u8, IntroPlacement);
        fn show_counter(HudItem, u32, u32);
        fn spawn_collectible(CollectibleRef, Option<&Vec3>, u32, Option<MarkerId>);
        fn start_dialog(Option<MarkerId>, u32, u32, &Vec3, i16) -> u32 = 0;
        fn approach(ActorIndex, &Vec3, &ApproachDialog) -> Option<u32> = None;
        fn current_dialog() -> i16 = 0;
        fn end_dialog_if(i32) -> bool = false;
        fn player_camera(PlayerSlot) -> Option<CameraRef> = Some(CameraRef(0));
        fn camera_pose(CameraRef) -> (Vec3, Vec3) = (Vec3::ZERO, Vec3::ZERO);
        fn set_camera_pose(CameraRef, &Vec3, &Vec3);
        fn set_controller_mode(CameraRef, ControllerMode);
        fn main_enter_pod_with_node_camera(Option<MarkerId>, Option<MarkerId>, i32, PodFlags) -> bool =
            true;
        fn main_release_pod(bool) -> i32 = 0;
        fn start_shake(ShakeAxis, f32, f32) -> ShakeRef = ShakeRef(0);
        fn start_rumble(usize, f32, f32);
        fn main_player() -> PlayerSlot = PlayerSlot(0);
        fn main_player_position() -> Vec3 = Vec3::ZERO;
        fn predicted_position(PlayerSlot, f32) -> Vec3 = Vec3::ZERO;
        fn is_present(PlayerSlot) -> i32 = 1;
        fn has_transformation_in(PlayerSlot, TransformationMask) -> bool = true;
        fn send_interrupt(PlayerSlot, InterruptId) -> InterruptReply = InterruptReply::ACCEPTED;
        fn push_out_of_sphere(PlayerSlot, &Vec3, f32, f32) -> bool = false;
        fn keep_players_within(&Vec3, f32);
        fn set_main_player_control_lock(ControlLock);
        fn main_player_move_to(&Vec3);
        fn main_player_set_rotation(&Vec3);
        fn segment_hit(&Vec3, &mut Vec3, &mut Vec3, SurfaceFlags) -> Option<TriangleHit> = None;
        fn props_with_id(i32, usize) -> Vec<NodePropRef> = Vec::new();
        fn start_animation(ActorIndex, AnimationIndex);
        fn is_stopped(ActorIndex) -> bool = true;
        fn has_passed(ActorIndex, f32) -> bool = false;
        fn animation_id(ActorIndex) -> i32 = 0;
        fn bone_position(ActorIndex, i32) -> Option<Vec3> = None;
        fn model_point(ActorIndex, i32) -> Vec3 = Vec3::ZERO;
        fn turn_yaw(ActorIndex, f32, f32, f32);
        fn defer_message(ActorIndex, u32);
        fn play_one_shot_at(ActorIndex, Option<&Vec3>, SoundDesc, f32) -> bool = false;
        fn play_one_shot_at_any(ActorIndex, Option<&Vec3>, SoundDesc, &[f32]) -> bool = false;
        fn set_theme_phase(u32);
    }

    fn progress_counter(&mut self, _: GameFlag, _: i32) -> i32 {
        self.counter
    }
    fn play_animation(&mut self, _: ActorIndex, index: AnimationIndex) {
        self.enter(index);
        self.calls.push(Call::Animation(index));
    }
    fn play_animation_without_transition(&mut self, _: ActorIndex, index: AnimationIndex) {
        self.enter(index);
        self.calls.push(Call::Cut(index));
    }
    fn drawn_point(&mut self, _: MarkerId, _: i32) -> Option<Vec3> {
        self.body
    }
    fn follow_path(&mut self, actor: ActorIndex) {
        self.calls.push(Call::FollowPath(actor));
    }
    fn set_standard_draw(&mut self, actor: ActorIndex, _: &mut DisplayList) {
        self.calls.push(Call::Draw(actor));
    }
}

#[test]
fn the_kind_is_registered_with_its_descriptor() {
    let kinds = terry_kinds::<World>();
    let [(id, entry)] = kinds.as_slice() else {
        panic!("the module registers one kind");
    };
    assert_eq!(*id, ActorId(0x36F));
    assert_eq!((entry.data.overlay.0, entry.data.offset), (270, 0x2B40));
    assert_eq!((entry.info)().actor_id, *id);
}

#[test]
fn the_descriptor_holds_the_hooks_of_the_module() {
    let info = terry_info::<World>();
    let address = |hook: Option<fn(&mut World, ActorIndex)>| hook.map(|hook| hook as usize);
    let own = |hook: fn(&mut World, ActorIndex)| Some(hook as usize);
    assert_eq!(address(info.update), own(update::<World>));
    assert_eq!(address(info.first_update), own(first_update::<World>));
    let on_message: fn(&mut World, ActorIndex, Message, i32) -> i32 = on_message::<World>;
    assert_eq!(
        info.on_message.map(|hook| hook as usize),
        Some(on_message as usize)
    );
    assert_eq!(info.handlers, Some(HandlersRef::DAMAGEABLE));

    let [Some(block), None] = info.data_blocks else {
        panic!("Terry has one block");
    };
    assert_eq!(*block().expect::<Terry>(), Terry::default());

    let mut world = World::in_state(CUTSCENE);
    info.alternative_update.unwrap()(&mut world, ACTOR);
    info.draw.unwrap()(&mut world, ACTOR, &mut DisplayList::default());
    assert_eq!(world.calls, [Call::FollowPath(ACTOR), Call::Draw(ACTOR)]);
}

#[test]
fn the_beaten_terry_appears_behind_the_dark_screen_without_a_transition() {
    let mut world = World::in_state(FADE_OUT);
    update(&mut world, ACTOR);
    assert_eq!(world.calls, [Call::Cut(BEATEN_TALK)]);
}

#[test]
fn the_volley_at_the_nest_is_a_scene_that_starts_with_its_state() {
    // The camera looks at the state that has just begun, not at the one before.
    let mut world = World::in_state(CIRCLE);
    set_state(&mut world, ACTOR, AIM);
    assert!(!terry(&world, ACTOR).camera.in_cutscene);

    let mut world = World::in_state(STRUCK);
    set_state(&mut world, ACTOR, SPIT_AT_ROUTE);
    assert!(terry(&world, ACTOR).camera.in_cutscene);
}

#[test]
fn only_the_flags_of_the_four_eggs_are_counted() {
    let mut world = World::in_state(CIRCLE);
    world.counter = 0b1_0110;
    assert_eq!(eggs_returned(&mut world), 2);
    world.counter = -1;
    assert_eq!(eggs_returned(&mut world), EGGS);
}

#[test]
fn the_flight_starts_behind_terry_to_the_last_bit() {
    // Half a turn back is the same angle, but above 180 degrees its last bits differ.
    let yaw = 200.3_f32;
    let behind = normalize_degrees(yaw + 180.0);
    assert_ne!(behind, normalize_degrees(yaw - 180.0));

    let mut world = World::in_state(CIRCLE);
    world.framework.actors.get_mut(ACTOR).rotation.y = yaw;
    start_orbit(&mut world, ACTOR);
    let terry = terry(&world, ACTOR);
    assert_eq!((terry.start_yaw, terry.orbit.yaw), (behind, behind));
}

#[test]
fn a_volley_without_shots_draws_no_place() {
    let mut world = World::in_state(CIRCLE);
    let terry_before = terry_mut(&mut world, ACTOR);
    // Every place is out of the player's reach, so a draw would end at once.
    terry_before.route = [Vec3::new(1000.0, 0.0, 0.0); ROUTE_ROOM];
    terry_before.order = [7; VOLLEY_ROOM];
    terry_before.route_shots = 0;
    shuffle_route(&mut world, ACTOR);
    assert_eq!(terry(&world, ACTOR).order, [7; VOLLEY_ROOM]);
}

#[test]
fn the_smallest_turn_decides_the_side_the_camera_looks_from() {
    let mut world = World::in_state(CIRCLE);
    let this = world.framework.actors.get_mut(ACTOR);
    // Above the nest's middle Terry's own yaw counts: half a degree beside the camera's.
    this.position = Vec3::new(0.0, 2.0, 0.0);
    this.rotation.y = -0.5;
    look_from_side(&mut world, ACTOR, &Vec3::new(0.0, 0.0, 100.0));
    assert_eq!(terry(&world, ACTOR).camera.side_yaw, -100.0);
}

#[test]
fn an_unknown_camera_mode_begins_with_a_way_to_it() {
    let mut world = World::in_state(CIRCLE);
    let mode = CameraMode(4);
    set_camera_mode(&mut world, ACTOR, mode, false);
    let camera = terry(&world, ACTOR).camera;
    assert_eq!((camera.mode, camera.blending), (mode, true));
    assert_eq!((camera.blend_timer, camera.blend_duration), (1.0, 1.0));
}

#[test]
fn the_flight_begins_where_the_body_was_drawn_last() {
    let mut world = World::in_state(TALK);
    let body = Vec3::new(4.0, 5.0, 6.0);
    world.body = Some(body);
    update(&mut world, ACTOR);
    assert_eq!(terry(&world, ACTOR).start, body);

    world.body = None;
    update(&mut world, ACTOR);
    assert_eq!(terry(&world, ACTOR).start, body);
}
