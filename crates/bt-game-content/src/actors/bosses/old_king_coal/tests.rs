//! Tests of what the oracle's cases do not reach: the registration and the descriptors' hooks, the change from one state to another
//! within a frame (the oracle's stub of the animation leaves the state as it is), the calls that come back to him later (the player's
//! arrival, the prize), and the guards that stop the port where the original would write through NULL.

use super::*;
use crate::actor_ids::OLD_KING_COAL_HEAD;
use bt_core::math::vec3::IntVec3;
use bt_game_core::actors::framework::kind::{KindRef, SpawnArgument};
use bt_game_core::actors::framework::markers::Markers;
use bt_game_core::actors::framework::props::PropRange;
use bt_game_core::actors::framework::{Actor, Actors, Framework};

/// What the world was asked for, as far as a test looks at it.
#[derive(Debug, PartialEq)]
enum Call {
    Animation(ActorIndex, AnimationIndex),
    HasPassed(f32),
    FollowPath(ActorIndex),
    Message(ActorIndex, Message, i32),
    Bounce(ActorId, Vec3, f32),
    Dialog(u32),
}

/// A world with Old King Coal and a piece, whose animations set the state as the framework's do.
struct World {
    framework: Framework,
    content: crate::state::Content,
    calls: Vec<Call>,
    /// Whether the animation has ended.
    is_stopped: bool,
    /// Whether the countdown has run out.
    is_expired: bool,
    /// The kind's spawn hands out the piece.
    can_spawn: bool,
    /// His model is loaded and has vertices.
    has_model: bool,
    /// What a player's drone does on arrival.
    on_arrival: Option<(ArrivalHook<World>, i32)>,
    /// What runs after the actors.
    deferred: Option<(DeferredHook<World>, Vec<u32>)>,
    kind: ActorInfo<World>,
}

const BOSS: ActorIndex = ActorIndex(1);
const PIECE: ActorIndex = ActorIndex(2);
const MARKER: MarkerId = MarkerId(3);
const PIECE_MARKER: MarkerId = MarkerId(4);

/// The kind of every actor: it takes messages, and its spawn hands out the piece.
fn recording_kind() -> ActorInfo<World> {
    ActorInfo {
        on_message: Some(|world, actor, message, argument| {
            world.calls.push(Call::Message(actor, message, argument));
            0
        }),
        spawn: Some(spawn_piece),
        ..ActorInfo::default()
    }
}

fn spawn_piece(
    world: &mut World,
    _: &IntVec3,
    _: i32,
    _: KindRef,
    _: SpawnArgument,
) -> Option<ActorIndex> {
    world.can_spawn.then_some(PIECE)
}

impl World {
    /// He has all his pieces and full health.
    fn in_state(state: AnimationIndex) -> World {
        let actor_with = |marker| {
            let mut actor = Actor {
                marker: Some(marker),
                kind: Some(KindRef(0)),
                ..Actor::default()
            };
            actor.behaviour.set_accepts_messages(true);
            actor
        };
        let mut boss = actor_with(MARKER);
        boss.territory.set_kind_state(state.0);
        boss.health[2] = FULL_HEALTH;
        boss.local_data[0] = old_king_coal_block();
        boss.local.set(OldKingCoalLocal {
            home_yaw: 0.0,
            last_health: i32::from(FULL_HEALTH),
        });
        let mut piece = actor_with(PIECE_MARKER);
        piece.partner = Some(MARKER);
        let mut markers = Markers::default();
        for (marker, actor) in [(MARKER, BOSS), (PIECE_MARKER, PIECE)] {
            markers.get_mut(marker).set_actor_index(actor);
        }
        for piece in Piece::ALL {
            piece.set_on(&mut markers.get_mut(MARKER).packed, true);
        }
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![Actor::default(), boss, piece]),
                markers,
                ..Framework::default()
            },
            content: crate::state::Content::default(),
            calls: Vec::new(),
            is_stopped: false,
            is_expired: false,
            can_spawn: false,
            has_model: false,
            on_arrival: None,
            deferred: None,
            kind: recording_kind(),
        }
    }

    fn pieces_on(&self) -> [bool; 3] {
        Piece::ALL.map(|piece| has(self, BOSS, piece))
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

impl OldKingCoalServices for World {
    answers! {
        fn progress_flag(GameFlag) -> bool = false;
        fn set_progress_flag(GameFlag);
        fn clear_progress_flag(GameFlag);
        fn step_timer(&mut f32) -> bool = false;
        fn next_float_in(f32, f32) -> f32 = 0.0;
        fn chance(f32) -> bool = false;
        fn request_rumble(usize, f32, f32, f32);
        fn request_constant(usize, f32, f32);
        fn ending_cutscene_runs() -> bool = false;
        fn in_replay_mode() -> bool = false;
        fn unlock_frontend_entry(i32);
        fn leave_replay_entry();
        fn restart_replay_entry();
        fn show_map_intro_text(bool) -> bool = false;
        fn show_intro_text(u16, i16, u8, IntroPlacement);
        fn show_counter(HudItem, u32, u32);
        fn spawn_collectible(CollectibleRef, Option<&Vec3>, u32, Option<MarkerId>);
        fn start_timer(TimerSlot, f32, i16);
        fn enable_timer(TimerSlot, bool);
        fn timer_running(TimerSlot) -> bool = false;
        fn dialog_active() -> bool = false;
        fn main_player() -> PlayerSlot = PlayerSlot(2);
        fn force_state(PlayerSlot, i32);
        fn place(PlayerSlot, &Vec3);
        fn set_control_lock(PlayerSlot, ControlLock);
        fn set_control_lock_at(PlayerSlot, ControlLock, Option<&Vec3>);
        fn reset_drone_walk(PlayerSlot);
        fn set_drone_byte_04(PlayerSlot, u8);
        fn walk_to(PlayerSlot, &Vec3, WalkPace);
        fn push_out_of_cylinder(PlayerSlot, &Vec3, f32, f32, f32) -> bool = false;
        fn querier() -> CollisionQuerier = CollisionQuerier::default();
        fn reset_main_camera();
        fn force_camera(PlayerSlot, u8);
        fn clear_forced_camera(PlayerSlot);
        fn player_dynamic_mode(PlayerSlot) -> DynamicMode = FOLLOW_MODE;
        fn set_player_camera_target(PlayerSlot, &Vec3, f32) -> bool = false;
        fn set_player_sway_reference(PlayerSlot, &Vec3);
        fn start_shake_at(ShakeAxis, f32, f32, &Vec3);
        fn main_enter_pod(Option<MarkerId>, PodOwner, PodFlags) -> bool = true;
        fn main_leave_pod(bool) -> i32 = 0;
        fn main_start_node_camera(Option<MarkerId>, i32, PodFlags) -> i32 = 0;
        fn main_set_dialog_shot(i32, i32);
        fn main_set_pod_camera_kind(PodCameraKind);
        fn dialog_camera_takes(Shot) -> bool = false;
        fn set_shot_scaled(&[f32; 4], f32);
        fn set_shot_position(&Vec3);
        fn set_shot_direction(&Vec3);
        fn place_at_player();
        fn defer_message(ActorIndex, u32);
        fn cool_furnace(ActorIndex);
        fn heat_furnace(ActorIndex, f32);
        fn explode_model(Option<ActorIndex>, i32, &Vec3, f32, f32, ExploderOptions);
        fn set_exploder_radius(ActorIndex, i32);
        fn animation_timer(ActorIndex) -> f32 = 0.0;
        fn set_duration(ActorIndex, f32);
        fn entry_duration(ActorIndex, AnimationIndex) -> f32 = 1.0;
        fn set_path_speed(ActorIndex, f32);
        fn path_speed(ActorIndex) -> f32 = 1.0;
        fn set_snap_to_floor(ActorIndex);
        fn shake(ActorIndex, i32);
        fn acquire_expression(ActorIndex, usize, i16);
        fn release_expression(ActorIndex, usize);
        fn ignore_dialog_once(ActorIndex);
        fn update_expression(ActorIndex, Option<&Vec3>);
        fn play_one_shot(ActorIndex, Option<&Vec3>, SoundDesc);
        fn play_one_shot_at(ActorIndex, Option<&Vec3>, SoundDesc, f32) -> bool = false;
        fn play_one_shot_at_any(ActorIndex, Option<&Vec3>, SoundDesc, &[f32]) -> bool = false;
        fn update_loop_sound(ActorIndex, &Vec3, bool, SoundDesc) -> bool = false;
        fn play_sound_script(Option<&Vec3>, Option<SoundScriptRef>);
        fn set_theme_phase(u32);
        fn add_emitter(i32) -> EmitterId = EmitterId(1);
        fn run_particle_script(EmitterId, Option<&Vec3>, Option<&Vec3>, f32, ParticleScriptRef) -> EmitterId = EmitterId(1);
        fn create_from_script(&Vec3, Option<&Vec3>, f32, i32, ParticleScriptRef);
        fn spawn_particles(EmitterId, i32);
        fn drawn_point_or_position(MarkerId, i32) -> (Vec3, bool) = (Vec3::ZERO, false);
        fn model_section(AssetRef, Section) -> Option<ModelSectionRef> = None;
        fn model_vertices(AssetRef) -> VertexBufferRef = VertexBufferRef(1);
        fn vertices_for(ActorIndex, Option<AssetRef>) -> Option<VertexBufferRef> = None;
        fn bone_matrix_count(Option<BoneMatricesId>) -> i32 = 1;
        fn apply_morph_weights(Option<ModelSectionRef>, VertexBufferRef, VertexBufferRef, u8, &[f32]);
        fn transform_morphed_vertices(Option<ModelSectionRef>, VertexBufferRef, VertexBufferRef, u8, Option<BoneMatricesId>);
        fn standard_pre_draw(ActorIndex);
        fn set_env_colour(u8, u8, u8, i32);
        fn set_part_selector(i32, i32);
    }

    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        let this = self.framework.actors.get_mut(actor);
        this.territory.set_kind_state(index.0);
        self.calls.push(Call::Animation(actor, index));
    }
    fn has_passed(&mut self, _: ActorIndex, time: f32) -> bool {
        self.calls.push(Call::HasPassed(time));
        false
    }
    fn is_stopped(&mut self, _: ActorIndex) -> bool {
        self.is_stopped
    }
    fn model_of(&mut self, _: MarkerId) -> Option<AssetRef> {
        self.has_model.then_some(AssetRef(1))
    }
    fn vertices_with(&mut self, _: ActorIndex, _: Option<AssetRef>) -> Option<VertexBufferRef> {
        self.has_model.then_some(VertexBufferRef(2))
    }
    fn timer_expired(&mut self, _: TimerSlot) -> bool {
        self.is_expired
    }
    fn follow_path(&mut self, actor: ActorIndex) {
        self.calls.push(Call::FollowPath(actor));
    }
    fn start_dialog(&mut self, _: Option<MarkerId>, dialog: u32, _: u32, _: &Vec3, _: i16) -> u32 {
        self.calls.push(Call::Dialog(dialog));
        0
    }
    /// One prop that is none of the arena's points.
    fn props_with_id(&mut self, _: i32, _: i32) -> Vec<NodePropRef> {
        let props = &mut self.framework.props;
        props.init();
        let mut range = PropRange::default();
        props.push_node(&mut range);
        props.nodes_in_range(range).collect()
    }
    fn set_drone_on_arrival(
        &mut self,
        _: PlayerSlot,
        hook: Option<ArrivalHook<Self>>,
        argument: i32,
    ) {
        self.on_arrival = hook.map(|hook| (hook, argument));
    }
    fn defer_call(&mut self, hook: DeferredHook<Self>, words: &[u32]) {
        self.deferred = Some((hook, words.to_vec()));
    }
    fn spawn_bouncing(&mut self, spawn: &SpawnAt, angle: f32) {
        let call = Call::Bounce(spawn.actor_id, spawn.position, angle);
        self.calls.push(call);
    }
}

type Hook = fn(&mut World, ActorIndex);

fn address(hook: Option<Hook>) -> Option<usize> {
    hook.map(|hook| hook as usize)
}

#[test]
fn the_kinds_are_registered_with_their_descriptors() {
    let kinds = old_king_coal_kinds::<World>();
    let places = kinds.iter().map(|(id, entry)| {
        assert_eq!((entry.info)().actor_id, *id);
        (id.0, entry.data.overlay.0, entry.data.offset)
    });
    let places: Vec<_> = places.collect();
    assert_eq!(
        places,
        [
            (0x118, 238, 0x2C0C),
            (0x223, 238, 0x2C54),
            (0x224, 238, 0x2C9C),
            (0x225, 238, 0x2CE4),
        ]
    );
}

#[test]
fn the_boss_descriptor_holds_the_hooks_of_the_module() {
    let info = old_king_coal_info::<World>();
    let own = |hook: Hook| Some(hook as usize);
    assert_eq!(address(info.alternative_update), own(update::<World>));
    assert_eq!(address(info.first_update), own(first_update::<World>));
    assert_eq!(address(info.on_remove), own(on_remove::<World>));
    let answers: fn(&mut World, ActorIndex, Message, i32) -> i32 = on_message::<World>;
    assert_eq!(
        info.on_message.map(|hook| hook as usize),
        Some(answers as usize)
    );
    assert_eq!(info.handlers, Some(HandlersRef::DAMAGEABLE));
    let [Some(block), None] = info.data_blocks else {
        panic!("he has one block");
    };
    assert_eq!(*block().expect::<OldKingCoal>(), OldKingCoal::default());
}

#[test]
fn the_pieces_fly_along_their_paths() {
    let infos = [
        pieces::left_arm_info::<World>(),
        pieces::right_arm_info::<World>(),
        pieces::head_info::<World>(),
    ];
    let own = |hook: Hook| Some(hook as usize);
    for info in infos {
        assert_eq!(address(info.update), own(pieces::update::<World>));
        assert_eq!(
            address(info.first_update),
            own(pieces::first_update::<World>)
        );
        let mut world = World::in_state(states::WALKING);
        info.alternative_update.unwrap()(&mut world, PIECE);
        assert_eq!(world.calls, [Call::FollowPath(PIECE)]);
    }
}

#[test]
fn he_throws_in_the_frame_his_health_falls_below_a_mark() {
    let mut world = World::in_state(states::WALKING);
    set_health(&mut world, BOSS, 40);
    update(&mut world, BOSS);
    // The step after the check is already that of the new state.
    assert_eq!(
        world.calls,
        [
            Call::Animation(BOSS, states::THROWING_LEFT_ARM),
            Call::Dialog(texts::LEFT_ARM),
            Call::HasPassed(0.5),
        ]
    );
}

#[test]
fn he_stokes_in_the_frame_the_countdown_runs_out() {
    let mut world = World::in_state(states::WALKING);
    world.is_expired = true;
    boss_mut(&mut world, BOSS).countdown = Countdown::RUNNING;
    update(&mut world, BOSS);
    assert_eq!(
        world.calls,
        [
            Call::Animation(BOSS, states::STOKING),
            Call::Dialog(texts::OVERHEATED),
            Call::HasPassed(0.8),
        ]
    );
    assert_eq!(boss_of(&world, BOSS).countdown, Countdown::EXPIRED);
}

#[test]
fn the_players_arrival_comes_back_to_him() {
    let mut world = World::in_state(states::IDLE);
    start_arrival(&mut world, BOSS, PlayerSlot(2));
    world.calls.clear();
    let (hook, argument) = world.on_arrival.take().expect("the walk has an arrival");
    hook(&mut world, argument, PlayerSlot(2));
    assert_eq!(
        world.calls,
        [Call::Message(BOSS, Message::PLAYER_NOTICE, 2)]
    );
}

#[test]
fn the_prize_bounces_out_above_him() {
    let mut world = World::in_state(states::BEATEN);
    let this = world.framework.actors.get_mut(BOSS);
    this.position = Vec3::new(1.0, 2.0, 3.0);
    this.rotation.y = 45.0;
    explode(&mut world, BOSS);
    world.calls.clear();
    let (hook, words) = world.deferred.take().expect("the prize comes later");
    hook(&mut world, &words);
    assert_eq!(
        world.calls,
        [Call::Bounce(PRIZE, Vec3::new(1.0, 202.0, 3.0), 45.0)]
    );
}

#[test]
fn a_piece_takes_itself_off_him_once() {
    let mut world = World::in_state(states::WALKING);
    for (piece, left, lost) in [
        (Piece::LeftArm, [false, true, true], 0b001),
        (Piece::RightArm, [false, false, true], 0b011),
        (Piece::Head, [false, false, false], 0b111),
    ] {
        let this = world.framework.actors.get_mut(PIECE);
        this.ids.set_actor_id(piece.actor_id());
        this.lifecycle.set_kind_latch(false);
        pieces::update(&mut world, PIECE);
        assert_eq!(world.pieces_on(), left);
        assert_eq!(world.framework.markers.get(MARKER).hit_test_parts(), lost);
    }
    // From its second frame on it only flies.
    let marker = world.framework.markers.get_mut(MARKER);
    Piece::Head.set_on(&mut marker.packed, true);
    pieces::update(&mut world, PIECE);
    assert_eq!(world.pieces_on(), [false, false, true]);
}

#[test]
fn a_thrown_piece_knows_who_threw_it() {
    let mut world = World::in_state(states::THROWING_HEAD);
    world.can_spawn = true;
    world.framework.actors.get_mut(PIECE).partner = None;
    throw_piece(&mut world, BOSS, OLD_KING_COAL_HEAD);
    let piece = world.framework.actors.get(PIECE);
    assert_eq!(piece.partner, Some(MARKER));
}

#[test]
#[should_panic(expected = "old king coal: piece spawn failed")]
fn a_piece_that_is_not_there_is_not_thrown() {
    let mut world = World::in_state(states::THROWING_HEAD);
    throw_piece(&mut world, BOSS, OLD_KING_COAL_HEAD);
}

#[test]
#[should_panic(expected = "a piece knows who threw it")]
fn a_piece_that_nobody_threw_does_not_fly() {
    let mut world = World::in_state(states::WALKING);
    world.framework.actors.get_mut(PIECE).partner = None;
    pieces::update(&mut world, PIECE);
}

#[test]
#[should_panic(expected = "a point of the arena has its prop")]
fn a_point_of_the_arena_without_its_prop_has_no_place() {
    set_up(&mut World::in_state(states::IDLE), BOSS);
}

#[test]
#[should_panic(expected = "a hit on old king coal has an attacker")]
fn a_hit_without_an_attacker_has_no_sparks() {
    let mut world = World::in_state(states::WALKING);
    on_message(&mut world, BOSS, Message::STRUCK, 0);
}

#[test]
#[should_panic(expected = "the debris has answered with its marker")]
fn an_explosion_without_debris_has_no_shot() {
    on_exploded(&mut World::in_state(states::GONE), BOSS);
}

/// In play the two weights are always equal, and so they are in the oracle's cases.
#[test]
fn both_morphs_fade_from_the_first() {
    let mut world = World::in_state(states::WALKING);
    let this = world.framework.actors.get_mut(BOSS);
    this.lifecycle.set_visible(true);
    world.has_model = true;
    boss_mut(&mut world, BOSS).morph = [1.0, 0.5];
    update_morph(&mut world, BOSS);
    assert_eq!(boss_of(&world, BOSS).morph, [1.0 - 0.2; 2]);
}

#[test]
#[should_panic(expected = "old king coal is drawn with his model")]
fn the_morph_needs_his_model() {
    let mut world = World::in_state(states::WALKING);
    let this = world.framework.actors.get_mut(BOSS);
    this.lifecycle.set_visible(true);
    update_morph(&mut world, BOSS);
}

#[test]
#[should_panic(expected = "old king coal's model has vertices")]
fn the_drawing_needs_his_vertices() {
    let mut world = World::in_state(states::WALKING);
    pre_draw(&mut world, BOSS, AssetRef(1));
}
