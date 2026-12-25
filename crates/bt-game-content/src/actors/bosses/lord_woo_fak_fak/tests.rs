//! Tests of what the oracle's cases do not reach: the registration and the descriptor's hooks, what a move does within a frame (the
//! oracle's stub of the move leaves the actor as it is), the way of the player's arrival back to him, what he does without a pose, an
//! odd handle of his lure's light, and the guards that stop the port where the original would write through NULL.

use super::*;
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
use bt_core::math::vec3::IntVec3;
use bt_game_core::actors::framework::kind::{KindRef, SpawnArgument};
use bt_game_core::actors::framework::markers::Markers;
use bt_game_core::actors::framework::{Actor, Actors, Framework};
use std::collections::VecDeque;

/// What the world was asked for, as far as a test looks at it.
#[derive(Debug, PartialEq)]
enum Call {
    Animation(ActorIndex, AnimationIndex),
    FollowPath(ActorIndex),
    Light(i32),
    Message(ActorIndex, Message, i32),
    Says(u32),
    Spawn(IntVec3),
    Emitter,
}

/// A world with Lord Woo Fak Fak and another actor.
struct World {
    framework: Framework,
    content: crate::state::Content,
    calls: Vec<Call>,
    /// Where the points of his model are, if he has a pose.
    point: Option<Vec3>,
    /// Where a move brings him.
    moves_to: Vec3,
    /// The actors the next spawns make; without one a spawn makes none.
    spawned: VecDeque<ActorIndex>,
    /// The next random numbers; without one the answer is 0.
    floats: VecDeque<f32>,
    /// What a player's drone does on arrival.
    on_arrival: Option<(ArrivalHook<World>, i32)>,
    kind: ActorInfo<World>,
}

const ACTOR: ActorIndex = ActorIndex(1);
const MARKER: MarkerId = MarkerId(3);
const OTHER: ActorIndex = ActorIndex(2);
const OTHER_MARKER: MarkerId = MarkerId(5);

/// The kind of every actor: it takes messages, and a spawn makes the next of the test's actors.
fn recording_kind() -> ActorInfo<World> {
    ActorInfo {
        on_message: Some(|world, actor, message, argument| {
            world.calls.push(Call::Message(actor, message, argument));
            0
        }),
        spawn: Some(spawn_next),
        ..ActorInfo::default()
    }
}

fn spawn_next(
    world: &mut World,
    position: &IntVec3,
    _: i32,
    _: KindRef,
    _: SpawnArgument,
) -> Option<ActorIndex> {
    world.calls.push(Call::Spawn(*position));
    world.spawned.pop_front()
}

impl World {
    fn in_state(state: AnimationIndex) -> World {
        let actor = |marker| {
            let mut actor = Actor {
                marker: Some(marker),
                kind: Some(KindRef(0)),
                ..Actor::default()
            };
            actor.behaviour.set_accepts_messages(true);
            actor
        };
        let mut own = actor(MARKER);
        own.territory.set_kind_state(state.0);
        own.local_data[0] = woo_fak_fak_block();
        own.local.set(Motion::default());
        let mut markers = Markers::default();
        markers.get_mut(MARKER).set_actor_index(ACTOR);
        markers.get_mut(OTHER_MARKER).set_actor_index(OTHER);
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![Actor::default(), own, actor(OTHER_MARKER)]),
                markers,
                ..Framework::default()
            },
            content: crate::state::Content::default(),
            calls: Vec::new(),
            point: Some(Vec3::ZERO),
            moves_to: Vec3::ZERO,
            spawned: VecDeque::new(),
            floats: VecDeque::new(),
            on_arrival: None,
            kind: recording_kind(),
        }
    }
}

/// Installs a zero sine table: the directions are not what the unit tests check.
fn install_sine_table() {
    SineTable::from_words(&[0u32; SINE_TABLE_LEN])
        .expect("a table of the right length")
        .install();
}

impl ActorWorld for World {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        &self.kind
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        Some(KindRef(0))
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

impl BossShotServices for World {
    answers! {
        fn main_enter_pod_with_node_camera(Option<MarkerId>, Option<MarkerId>, i32, PodFlags) -> bool = true;
        fn main_release_pod(bool) -> i32 = 0;
    }
}

impl LordWooFakFakServices for World {
    answers! {
        fn progress_flag(GameFlag) -> bool = false;
        fn set_progress_flag(GameFlag);
        fn frame_delta() -> f32 = 0.0;
        fn step_timer(&mut f32) -> bool = false;
        fn step_timer_or_expire(&mut f32) -> bool = false;
        fn frame_masked(i32) -> i32 = 0;
        fn chance(f32) -> bool = false;
        fn ending_cutscene_runs() -> bool = false;
        fn in_replay_mode() -> bool = false;
        fn unlock_frontend_entry(i32);
        fn leave_replay_entry();
        fn restart_replay_entry();
        fn show_map_intro_text(bool) -> bool = false;
        fn show_intro_text(u16, i16, u8, IntroPlacement);
        fn show_counter(HudItem, u32, u32);
        fn set_counter_now(HudItem, i32);
        fn spawn_collectible_now(CollectibleRef, Option<&Vec3>, u32, Option<MarkerId>) -> Option<MarkerId> = None;
        fn main_player() -> PlayerSlot = PlayerSlot(2);
        fn first_player_outside_transformations(u32) -> Option<PlayerSlot> = None;
        fn is_present(PlayerSlot) -> i32 = 0;
        fn player_or_camera_position_in_play() -> Vec3 = Vec3::ZERO;
        fn force_state(PlayerSlot, i32);
        fn place(PlayerSlot, &Vec3);
        fn set_control_lock(PlayerSlot, ControlLock);
        fn reset_drone_walk(PlayerSlot);
        fn walk_to(PlayerSlot, &Vec3, WalkPace);
        fn place_player_camera_behind(PlayerSlot);
        fn props_of_id_and_selector(i32, i32) -> Vec<FoundProp> = Vec::new();
        fn leave_cube_grid(ActorIndex);
        fn has_passed(ActorIndex, f32) -> bool = false;
        fn animation_timer(ActorIndex) -> f32 = 0.0;
        fn timer_within(ActorIndex, f32, f32) -> bool = false;
        fn animation_id(ActorIndex) -> i32 = 0;
        fn play_one_shot(ActorIndex, Option<&Vec3>, SoundDesc);
        fn play_one_shot_at(ActorIndex, Option<&Vec3>, SoundDesc, f32) -> bool = false;
        fn set_theme_phase(u32);
        fn run_particle_script(EmitterId, Option<&Vec3>, Option<&Vec3>, f32, ParticleScriptRef) -> EmitterId = EmitterId(1);
        fn set_max_y(EmitterId, i16);
        fn set_start_size_range(EmitterId, f32, f32);
        fn set_end_size_range(EmitterId, f32, f32);
        fn set_velocity_cone(EmitterId, VelocityCone);
        fn spawn_particles(EmitterId, i32);
        fn model_centre(ActorIndex) -> Vec3 = Vec3::ZERO;
        fn standard_pre_draw(ActorIndex);
        fn set_standard_draw(ActorIndex, &mut DisplayList);
        fn draw_with_message_setup(ActorIndex, &mut DisplayList);
        fn set_packed_vertices_of(Option<InstanceId>);
        fn set_part_selector(i32, i32);
    }

    fn set_render_callbacks(&mut self, _: i32, light: i32, _: i32, _: i32) {
        self.calls.push(Call::Light(light));
    }
    fn next_float_in(&mut self, _: f32, _: f32) -> f32 {
        self.floats.pop_front().unwrap_or_default()
    }
    fn next_int_in(&mut self, low: i32, _: i32) -> i32 {
        low
    }
    fn start_dialog(&mut self, _: Option<MarkerId>, dialog: u32, _: u32, _: &Vec3, _: i16) -> u32 {
        self.calls.push(Call::Says(dialog));
        0
    }
    fn player_position_of(&mut self, _: PlayerSlot) -> Vec3 {
        Vec3::new(0.0, 0.0, 500.0)
    }
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        let this = self.framework.actors.get_mut(actor);
        this.territory.set_kind_state(index.0);
        self.calls.push(Call::Animation(actor, index));
    }
    fn is_stopped(&mut self, _: ActorIndex) -> bool {
        true
    }
    fn move_actor(&mut self, actor: ActorIndex, motion: &mut Motion, _: MoveSteps) -> MoveResult {
        motion.vertical = 7.0;
        self.framework.actors.get_mut(actor).position = self.moves_to;
        MoveResult::NONE
    }
    fn follow_path(&mut self, actor: ActorIndex) {
        self.calls.push(Call::FollowPath(actor));
    }
    fn defer_message(&mut self, _: ActorIndex, _: u32) {}
    fn drawn_point(&mut self, _: MarkerId, _: i32) -> Option<Vec3> {
        self.point
    }
    fn add_emitter(&mut self, _: i32) -> EmitterId {
        self.calls.push(Call::Emitter);
        EmitterId(1)
    }
    fn set_drone_on_arrival(
        &mut self,
        _: PlayerSlot,
        hook: Option<ArrivalHook<Self>>,
        argument: i32,
    ) {
        self.on_arrival = hook.map(|hook| (hook, argument));
    }
}

#[test]
fn the_kind_is_registered_with_its_descriptor() {
    let kinds = lord_woo_fak_fak_kinds::<World>();
    let [(id, entry)] = kinds.as_slice() else {
        panic!("the module registers one kind");
    };
    assert_eq!(*id, ActorId(0x45D));
    assert_eq!((entry.data.overlay.0, entry.data.offset), (339, 0x2EB4));
    assert_eq!((entry.info)().actor_id, *id);
}

#[test]
fn the_descriptor_holds_the_hooks_of_the_module() {
    let info = lord_woo_fak_fak_info::<World>();
    let address = |hook: Option<fn(&mut World, ActorIndex)>| hook.map(|hook| hook as usize);
    let own = |hook: fn(&mut World, ActorIndex)| Some(hook as usize);
    assert_eq!(address(info.update), own(update::<World>));
    assert_eq!(address(info.first_update), own(first_update::<World>));
    assert_eq!(address(info.on_remove), None);
    let drawn: fn(&mut World, ActorIndex, &mut DisplayList) = draw::<World>;
    assert_eq!(info.draw.map(|hook| hook as usize), Some(drawn as usize));
    let answers: fn(&mut World, ActorIndex, Message, i32) -> i32 = on_message::<World>;
    assert_eq!(
        info.on_message.map(|hook| hook as usize),
        Some(answers as usize)
    );
    assert_eq!(info.handlers, Some(HandlersRef::DAMAGEABLE));

    let [Some(block), None] = info.data_blocks else {
        panic!("he has one block");
    };
    assert_eq!(*block().expect::<WooFakFak>(), WooFakFak::default());

    let mut world = World::in_state(states::WAITING);
    info.alternative_update.unwrap()(&mut world, ACTOR);
    assert_eq!(world.calls, [Call::FollowPath(ACTOR)]);
}

#[test]
fn a_new_block_is_empty() {
    let block = WooFakFak::default();
    assert_eq!(block.parts, [false; PARTS]);
    assert_eq!(block.boils, [BoilState::EXPOSED; BOILS]);
    assert_eq!(block.burst_timers, [0.0; BOILS]);
    assert_eq!(block.target_speed, 0.0);
    for place in block.waypoints {
        assert_eq!((place.selector, place.yaw, place.scale), (0, 0.0, 0.0));
    }
    assert_eq!((block.goal, block.flares_left, block.eye_hits), (0, 0, 0));
    assert_eq!(block.phase, WooFakFakPhase::BOILS);
    assert!(block.lure.is_none() && block.mouth_actor.is_none());
    assert_eq!(block.target_player, PlayerSlot(0));
    let flags = [
        block.music_pending,
        block.shot.0,
        block.noticed,
        block.intro_ended,
        block.intro_begun,
        block.hurried,
    ];
    assert_eq!(flags, [false; 6]);
}

#[test]
fn the_players_arrival_comes_back_to_him() {
    let mut world = World::in_state(states::WAITING_FOR_PLAYER);
    walk_player_in(&mut world, ACTOR, PlayerSlot(2));
    let (hook, argument) = world.on_arrival.take().expect("the walk has an arrival");
    hook(&mut world, argument, PlayerSlot(2));
    assert_eq!(
        world.calls,
        [Call::Message(ACTOR, Message::PLAYER_NOTICE, 2)]
    );
}

#[test]
fn he_has_reached_a_waypoint_where_the_move_brings_him() {
    let mut world = World::in_state(states::SWIMMING);
    world.moves_to = Vec3::new(5000.0, 0.0, 0.0);
    boss_mut(&mut world, ACTOR).waypoints[1].position = Vec3::new(5300.0, 0.0, 0.0);
    // The waypoint he is at before the move does not count.
    assert!(!swim(&mut world, ACTOR));
    boss_mut(&mut world, ACTOR).goal = 1;
    assert!(swim(&mut world, ACTOR));
    assert_eq!(local::<_, Motion>(&world, ACTOR).vertical, 7.0);
}

#[test]
fn he_turns_once_he_has_swum_to_his_waypoint() {
    let mut world = World::in_state(states::SWIMMING);
    update(&mut world, ACTOR);
    assert_eq!(world.calls, [Call::Animation(ACTOR, states::TURNING)]);
    assert_eq!(boss(&world, ACTOR).goal, 1);
}

#[test]
fn the_light_is_lit_when_he_wakes() {
    let mut world = World::in_state(states::WAITING_FOR_PLAYER);
    boss_mut(&mut world, ACTOR).lure = Some(OTHER_MARKER);
    set_state(&mut world, ACTOR, states::WAKING);
    assert_eq!(
        world.calls,
        [
            Call::Animation(ACTOR, states::WAKING),
            Call::Animation(OTHER, lure_states::LIT),
        ]
    );
}

#[test]
fn he_is_drawn_with_the_whole_handle_of_a_visible_lures_light() {
    let mut world = World::in_state(states::SWIMMING);
    boss_mut(&mut world, ACTOR).lure = Some(OTHER_MARKER);
    let lure = world.framework.actors.get_mut(OTHER);
    lure.target_yaw = f32::from_bits(0xF_4321);
    lure.lifecycle.set_visible(true);
    pre_draw(&mut world, ACTOR);
    world
        .framework
        .actors
        .get_mut(OTHER)
        .lifecycle
        .set_visible(false);
    pre_draw(&mut world, ACTOR);
    assert_eq!(world.calls, [Call::Light(0x3_4321), Call::Light(0x3_0000)]);
}

#[test]
fn without_a_pose_he_blows_no_bubbles() {
    install_sine_table();
    let mut world = World::in_state(states::BLOWING);
    world.point = None;
    blow_bubbles(&mut world, ACTOR);
    assert_eq!(world.calls, []);

    world.point = Some(Vec3::new(40.0, 0.0, 0.0));
    blow_bubbles(&mut world, ACTOR);
    let mouth = || Call::Spawn(IntVec3 { x: 40, y: 0, z: 0 });
    assert_eq!(world.calls, [mouth(), mouth(), mouth()]);
}

#[test]
fn each_bubble_has_its_own_way() {
    install_sine_table();
    let mut world = World::in_state(states::BLOWING);
    let mouth = Vec3::new(40.0, 50.0, 60.0);
    world.point = Some(mouth);
    // Where the three are spawned, seen from his mouth; then the speed and the scale of each.
    let bubbles = [
        (Vec3::new(3.0, 0.0, 0.0), 1100.0, 0.75),
        (Vec3::new(0.0, -5.0, 0.0), 1200.0, 1.25),
        (Vec3::new(0.0, 0.0, 7.0), 1300.0, 1.5),
    ];
    let mut actors = vec![Actor::default(), world.framework.actors.get(ACTOR).clone()];
    for (i, (offset, speed, scale)) in (2..).zip(bubbles) {
        let mut bubble = Actor {
            position: Vec3::new(mouth.x + offset.x, mouth.y + offset.y, mouth.z + offset.z),
            ..Actor::default()
        };
        bubble.local.set(Motion::default());
        actors.push(bubble);
        world.spawned.push_back(ActorIndex(i));
        // The aim and the distance are drawn first.
        world.floats.extend([0.0, 0.0, 0.0, speed, scale]);
    }
    world.framework.actors = Actors::from_actors(actors);

    blow_bubbles(&mut world, ACTOR);
    let ways = [
        Vec3::new(1100.0, 0.0, 0.0),
        Vec3::new(0.0, -1200.0, 0.0),
        Vec3::new(0.0, 0.0, 1300.0),
    ];
    for ((i, way), (_, _, scale)) in (2..).zip(ways).zip(bubbles) {
        let velocity = local::<_, Motion>(&world, ActorIndex(i)).velocity;
        let error = distance_squared(&velocity, &way);
        assert!(error < 0.01, "bubble {i}: {velocity:?}");
        let bubble = world.framework.actors.get(ActorIndex(i));
        assert_eq!((bubble.partner, bubble.scale), (Some(MARKER), scale));
    }
    assert!(world.floats.is_empty() && world.spawned.is_empty());
}

#[test]
fn without_a_pose_no_particle_rises() {
    let mut world = World::in_state(states::WAITING);
    let this = world.framework.actors.get_mut(ACTOR);
    this.activity.set_drawn_this_frame(true);
    world.point = None;
    idle_particle(&mut world, ACTOR);
    assert_eq!(world.calls, []);

    world.point = Some(Vec3::ZERO);
    idle_particle(&mut world, ACTOR);
    assert_eq!(world.calls, [Call::Emitter]);
}

#[test]
#[should_panic(expected = "lord woo fak fak: no lure to light")]
fn he_does_not_wake_without_a_lure() {
    let mut world = World::in_state(states::WAITING_FOR_PLAYER);
    set_state(&mut world, ACTOR, states::WAKING);
}

#[test]
#[should_panic(expected = "lord woo fak fak: mouth actor spawn failed")]
fn a_mouth_actor_that_is_not_there_does_not_hang() {
    spawn_mouth_actor(&mut World::in_state(states::WAITING), ACTOR);
}

#[test]
#[should_panic(expected = "lord woo fak fak: lure spawn failed")]
fn a_lure_that_is_not_there_does_not_hang() {
    spawn_lure(&mut World::in_state(states::WAITING), ACTOR);
}

#[test]
#[should_panic(expected = "lord woo fak fak: flare spawn failed")]
fn a_flare_that_is_not_there_does_not_fly() {
    spit_flare(&mut World::in_state(states::SPITTING), ACTOR);
}

#[test]
#[should_panic(expected = "lord woo fak fak: no jiggy at the lure")]
fn the_jiggy_does_not_appear_without_the_one_at_the_lure() {
    let mut world = World::in_state(states::FLOATING);
    boss_mut(&mut world, ACTOR).lure = Some(OTHER_MARKER);
    spawn_jiggy(&mut world, ACTOR);
}

#[test]
#[should_panic(expected = "lord woo fak fak: no lure")]
fn the_jiggy_does_not_appear_without_the_lure() {
    let mut world = World::in_state(states::FLOATING);
    boss_mut(&mut world, ACTOR).mouth_actor = Some(OTHER_MARKER);
    spawn_jiggy(&mut world, ACTOR);
}
