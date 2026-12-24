//! Tests of what the oracle's cases do not reach: the registration and the descriptor's hooks, the change from one state to another
//! within a frame (the oracle's stub of the animation leaves the state as it is), the way of the player's arrival back to him, and the
//! guards that stop the port where the original would write through NULL or past its records.

use super::*;
use bt_core::math::vec3::IntVec3;
use bt_game_core::actors::framework::kind::{KindRef, SpawnArgument};
use bt_game_core::actors::framework::markers::Markers;
use bt_game_core::actors::framework::{Actor, Actors, Framework};

/// What the world was asked for, as far as a test looks at it.
#[derive(Debug, PartialEq)]
enum Call {
    Animation(AnimationIndex),
    HasPassed(f32),
    FollowPath(ActorIndex),
    Message(ActorIndex, Message, i32),
    Later(u32),
}

/// A world with one Mr. Patch, whose animations set the state as the framework's do.
struct World {
    framework: Framework,
    content: crate::state::Content,
    calls: Vec<Call>,
    /// Whether the animation has ended.
    is_stopped: bool,
    /// What every search for node props finds.
    props: Vec<FoundProp>,
    /// What a player's drone does on arrival.
    on_arrival: Option<(ArrivalHook<World>, i32)>,
    kind: ActorInfo<World>,
}

const ACTOR: ActorIndex = ActorIndex(1);
const MARKER: MarkerId = MarkerId(3);

/// The kind of every actor: it takes messages and is never spawned.
fn recording_kind() -> ActorInfo<World> {
    ActorInfo {
        on_message: Some(|world, actor, message, argument| {
            world.calls.push(Call::Message(actor, message, argument));
            0
        }),
        spawn: Some(spawn_nothing),
        ..ActorInfo::default()
    }
}

fn spawn_nothing(
    _: &mut World,
    _: &IntVec3,
    _: i32,
    _: KindRef,
    _: SpawnArgument,
) -> Option<ActorIndex> {
    None
}

impl World {
    fn in_state(state: AnimationIndex) -> World {
        let mut actor = Actor {
            marker: Some(MARKER),
            kind: Some(KindRef(0)),
            ..Actor::default()
        };
        actor.territory.set_kind_state(state.0);
        actor.behaviour.set_accepts_messages(true);
        actor.local_data[0] = mr_patch_block();
        let mut markers = Markers::default();
        markers.get_mut(MARKER).set_actor_index(ACTOR);
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![Actor::default(), actor]),
                markers,
                ..Framework::default()
            },
            content: crate::state::Content::default(),
            calls: Vec::new(),
            is_stopped: false,
            props: Vec::new(),
            on_arrival: None,
            kind: recording_kind(),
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

impl MrPatchServices for World {
    answers! {
        fn progress_flag(GameFlag) -> bool = false;
        fn set_progress_flag(GameFlag);
        fn clear_progress_flag(GameFlag);
        fn frame_delta() -> f32 = 0.0;
        fn step_timer(&mut f32) -> bool = false;
        fn next_float_in(f32, f32) -> f32 = 0.0;
        fn ending_cutscene_runs() -> bool = false;
        fn parade_camera_node() -> i32 = 0;
        fn in_replay_mode() -> bool = false;
        fn unlock_frontend_entry(i32);
        fn leave_replay_entry();
        fn restart_replay_entry();
        fn show_map_intro_text(bool) -> bool = false;
        fn show_intro_text(u16, i16, u8, IntroPlacement);
        fn show_counter(HudItem, u32, u32);
        fn spawn_collectible_now(CollectibleRef, Option<&Vec3>, u32, Option<MarkerId>) -> Option<MarkerId> = None;
        fn start_dialog(Option<MarkerId>, u32, u32, &Vec3, i16) -> u32 = 0;
        fn main_player() -> PlayerSlot = PlayerSlot(2);
        fn has_transformation_in(PlayerSlot, TransformationMask) -> bool = false;
        fn force_state(PlayerSlot, i32);
        fn place(PlayerSlot, &Vec3);
        fn set_control_lock(PlayerSlot, ControlLock);
        fn set_control_lock_at(PlayerSlot, ControlLock, Option<&Vec3>);
        fn reset_drone_walk(PlayerSlot);
        fn set_drone_byte_04(PlayerSlot, u8);
        fn walk_to(PlayerSlot, &Vec3, WalkPace);
        fn place_player_camera_behind(PlayerSlot);
        fn reset_main_camera();
        fn between_props(i32) -> GroundRect = GroundRect::default();
        fn random_point(&GroundRect) -> [i16; 2] = [0, 0];
        fn appear_effect(ActorIndex, AppearFlags, AppearKind, f32);
        fn appear_effect_now(ActorIndex, AppearFlags, AppearKind, f32);
        fn animation_timer(ActorIndex) -> f32 = 0.0;
        fn set_duration(ActorIndex, f32);
        fn set_smooth_transition(ActorIndex, bool);
        fn set_transition_duration(ActorIndex, f32);
        fn evaluate_animation(ActorIndex);
        fn build_bone_matrices(ActorIndex, Option<BoneMatricesId>, Option<ModelSectionRef>);
        fn bone_scale(ActorIndex, usize) -> Vec3 = Vec3::ZERO;
        fn turn_yaw(ActorIndex, f32, f32, f32);
        fn acquire_expression(ActorIndex, usize, i16);
        fn release_expression(ActorIndex, usize);
        fn update_expression(ActorIndex, Option<&Vec3>);
        fn apply_look_at(ActorIndex);
        fn new_one_shot(ActorIndex, Option<&Vec3>) -> Option<SourceId> = None;
        fn play_one_shot(ActorIndex, Option<&Vec3>, SoundDesc);
        fn play_one_shot_at(ActorIndex, Option<&Vec3>, SoundDesc, f32) -> bool = false;
        fn update_source(Option<SourceId>, &Vec3, bool, SoundDesc, bool) -> Option<SourceId> = None;
        fn set_pitch_curve(SourceId, f32, f32, f32, f32);
        fn run_sound_script(Option<SourceId>, Option<&Vec3>, Option<SoundScriptRef>) -> Option<SourceId> = None;
        fn play_sound_script(Option<&Vec3>, Option<SoundScriptRef>);
        fn set_default_pitch(f32);
        fn set_theme_phase(u32);
        fn run_particle_script(EmitterId, Option<&Vec3>, Option<&Vec3>, f32, ParticleScriptRef) -> EmitterId = EmitterId(1);
        fn run_script_then_update(EmitterId, Option<&Vec3>, Option<&Vec3>, f32, Option<ParticleScriptRef>);
        fn set_sphere_radius_range(EmitterId, i16, i16);
        fn set_emitter_asset_type_from(EmitterId, u16);
        fn spawn_particles(EmitterId, i32);
        fn live_particle_count(EmitterId) -> usize = 0;
        fn emitter_is_finished(EmitterId) -> bool = false;
        fn free_emitter(EmitterId);
        fn draw_emitter(EmitterId, &mut DisplayList, Pass);
        fn model_of(MarkerId) -> Option<AssetRef> = None;
        fn cached_asset(u16) -> Option<AssetRef> = None;
        fn model_section(AssetRef, Section) -> Option<ModelSectionRef> = None;
        fn set_model_hold(ActorIndex, bool);
        fn vertices_for(ActorIndex, Option<AssetRef>) -> Option<VertexBufferRef> = None;
        fn bone_position(Option<BoneMatricesId>, Option<ModelSectionRef>, i32) -> Option<Vec3> = None;
        fn hit_sphere_place(Option<AssetRef>, u8, &VolumePose<'_>, Option<BoneMatricesId>) -> Option<(Vec3, f32)> = None;
        fn drawn_point_or_position(MarkerId, i32) -> (Vec3, bool) = (Vec3::ZERO, false);
        fn model_point(ModelPointsHandle, i32) -> Vec3 = Vec3::ZERO;
        fn draw_by_message(ActorIndex, &mut DisplayList) -> Option<AssetRef> = None;
        fn draw_model(&mut DisplayList, Option<&Vec3>, Option<&Vec3>, f32, Option<[f32; 2]>, Option<AssetRef>) -> bool = false;
        fn set_env_alpha(i32);
        fn set_render_callbacks(i32, i32, i32, i32);
        fn set_packed_vertices_of(Option<InstanceId>);
        fn set_bone_matrices(Option<BoneMatricesId>);
        fn set_point_buffer(Option<ModelPointsHandle>);
        fn set_part_selector(i32, i32);
        fn set_vertex_block(Option<VertexBufferRef>);
        fn set_render_mode(u32);
        fn run_draw_mode(ActorIndex);
    }

    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        let this = self.framework.actors.get_mut(actor);
        this.territory.set_kind_state(index.0);
        self.calls.push(Call::Animation(index));
    }
    fn has_passed(&mut self, _: ActorIndex, time: f32) -> bool {
        self.calls.push(Call::HasPassed(time));
        false
    }
    fn is_stopped(&mut self, _: ActorIndex) -> bool {
        self.is_stopped
    }
    /// The move only leaves its mark on the motion.
    fn move_actor_scaled(
        &mut self,
        _: ActorIndex,
        motion: &mut Motion,
        _: MoveSteps,
        _: f32,
    ) -> MoveResult {
        motion.speed += 1000.0;
        MoveResult::NONE
    }
    fn follow_path(&mut self, actor: ActorIndex) {
        self.calls.push(Call::FollowPath(actor));
    }
    fn defer_message(&mut self, _: ActorIndex, argument: u32) {
        self.calls.push(Call::Later(argument));
    }
    fn props_of_id(&mut self, _: i32) -> Vec<FoundProp> {
        self.props.clone()
    }
    fn props_of_id_and_selector(&mut self, _: i32, _: i32) -> Vec<FoundProp> {
        self.props.clone()
    }
    fn bone_matrix_count(&mut self, _: Option<BoneMatricesId>) -> i32 {
        0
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

/// A place with a selector.
fn prop(selector: i32) -> FoundProp {
    FoundProp {
        position: Vec3::new(selector as f32, 0.0, 0.0),
        selector,
        yaw: 0.0,
        scale: 1.0,
    }
}

#[test]
fn the_kind_is_registered_with_its_descriptor() {
    let kinds = mr_patch_kinds::<World>();
    let [(id, entry)] = kinds.as_slice() else {
        panic!("the module registers one kind");
    };
    assert_eq!(*id, ActorId(0x13C));
    assert_eq!((entry.data.overlay.0, entry.data.offset), (213, 0x2E50));
    assert_eq!((entry.info)().actor_id, *id);
}

#[test]
fn the_descriptor_holds_the_hooks_of_the_module() {
    let info = mr_patch_info::<World>();
    let address = |hook: Option<fn(&mut World, ActorIndex)>| hook.map(|hook| hook as usize);
    let own = |hook: fn(&mut World, ActorIndex)| Some(hook as usize);
    assert_eq!(address(info.update), own(update::<World>));
    assert_eq!(address(info.first_update), own(first_update::<World>));
    assert_eq!(address(info.on_remove), own(on_remove::<World>));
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
    assert_eq!(*block().expect::<MrPatch>(), MrPatch::default());

    let mut world = World::in_state(states::RESTING);
    info.alternative_update.unwrap()(&mut world, ACTOR);
    assert_eq!(world.calls, [Call::FollowPath(ACTOR)]);
}

#[test]
fn he_inflates_in_the_frame_the_player_arrives_in() {
    let mut world = World::in_state(states::RESTING);
    world.content.bosses.mr_patch.data.inflating_squeaks = [0.125, 0.375];
    let patch = patch_mut(&mut world, ACTOR);
    patch.phase = IntroPhase::ARRIVED;
    patch.shot_ended = true;
    patch.noticed = true;
    update(&mut world, ACTOR);
    // The step after the scene's is already that of the new state.
    assert_eq!(
        world.calls[..3],
        [
            Call::Animation(states::INFLATING),
            Call::HasPassed(0.125),
            Call::HasPassed(0.375),
        ]
    );
}

#[test]
fn the_deflated_one_is_gone_when_the_jiggy_is_asked_for() {
    let mut world = World::in_state(states::DEFLATING);
    let this = world.framework.actors.get_mut(ACTOR);
    this.lifecycle.set_visible(true);
    world.is_stopped = true;
    update(&mut world, ACTOR);
    let end = [
        Call::Later(later::SPAWN_JIGGY as u32),
        Call::Animation(states::DEFLATED),
    ];
    assert!(world.calls.ends_with(&end));
    let this = world.framework.actors.get(ACTOR);
    assert!(!this.lifecycle.visible() && !this.lifecycle.kind_latch());
}

#[test]
fn the_players_arrival_comes_back_to_him() {
    let mut world = World::in_state(states::RESTING);
    walk_player_to(&mut world, ACTOR, INSIDE, WALK);
    let (hook, argument) = world.on_arrival.take().expect("the walk has an arrival");
    hook(&mut world, argument, PlayerSlot(2));
    assert_eq!(
        world.calls,
        [Call::Message(ACTOR, Message::PLAYER_NOTICE, 2)]
    );
}

#[test]
fn what_a_move_does_to_his_motion_stays() {
    let mut world = World::in_state(states::BOUNCING);
    local_mut::<_, Motion>(&mut world, ACTOR).anchor.x = 9000.0;
    wander(&mut world, ACTOR);
    assert_eq!(local::<_, Motion>(&world, ACTOR).speed, 1000.0);
}

#[test]
fn he_starts_with_the_throws_of_the_first_phase() {
    let mut world = World::in_state(states::RESTING);
    let throws = &mut world.content.bosses.mr_patch.data.throws;
    for (value, throws) in (70..).zip(throws) {
        *throws = value;
    }
    set_up(&mut world, ACTOR);
    assert_eq!(patch_of(&world, ACTOR).throws_left, 70);
}

#[test]
fn the_arena_points_are_in_the_order_of_their_selectors() {
    let mut world = World::in_state(states::RESTING);
    world.props = vec![prop(0x34), prop(0x32), prop(0x33)];
    set_up_points(&mut world, ACTOR);
    let points = patch_of(&world, ACTOR).arena_points.map(|point| point.x);
    assert_eq!(points, [50.0, 51.0, 52.0]);
}

#[test]
#[should_panic(expected = "mr patch: arena prop past the three records")]
fn a_fourth_arena_point_has_no_record() {
    let mut world = World::in_state(states::RESTING);
    world.props = (0x32..0x36).map(prop).collect();
    set_up_points(&mut world, ACTOR);
}

#[test]
fn a_list_holds_twenty_props() {
    let mut world = World::in_state(states::RESTING);
    world.props = vec![prop(1); LISTED_PROPS];
    assert_eq!(listed_props(&mut world, 1).len(), 20);
}

#[test]
#[should_panic(expected = "mr patch: prop list past twenty records")]
fn a_twenty_first_prop_has_no_record() {
    let mut world = World::in_state(states::RESTING);
    world.props = vec![prop(1); 21];
    listed_props(&mut world, 1);
}

#[test]
#[should_panic(expected = "mr patch: balloon spawn failed")]
fn a_balloon_bomb_that_is_not_there_is_not_thrown() {
    throw_balloon(&mut World::in_state(states::THROWING), ACTOR);
}

#[test]
#[should_panic(expected = "mr patch: boxing glove spawn failed")]
fn a_boxing_glove_that_is_not_there_does_not_appear() {
    let mut world = World::in_state(states::HIT);
    patch_mut(&mut world, ACTOR).helper_points = vec![prop(0)];
    call_helpers(&mut world, ACTOR);
}

#[test]
#[should_panic(expected = "mr patch: flight pad spawn failed")]
fn a_flight_pad_that_is_not_there_does_not_appear() {
    let mut world = World::in_state(states::HIT);
    patch_mut(&mut world, ACTOR).prop_points = vec![prop(0)];
    spawn_arena_props(&mut world, ACTOR);
}
