//! Unit tests of Mingy Jongo: what the oracle's cases cannot reach (rule 20: the spawns of
//! `AFTER_LOOP`, the spawn points of the props, the endless spawn-point draw) and the branches the
//! mutants found. The world records each service call as a line and answers from queues.

use super::shared::{MingyPartsServices, SharedPose, boss_of};
use super::*;
use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_u32;
use bt_core::math::quaternion::Quat;
use bt_core::math::vec3::{IntVec3, ShortVec3};
use bt_game_core::actors::framework::array::{Actor, Actors};
use bt_game_core::actors::framework::kind::{ActorId, KindRef, SpawnArgument};
use bt_game_core::actors::framework::markers::is_collidable;
use bt_game_core::actors::framework::props::storage::PropRange;
use bt_game_core::actors::framework::world::AssetRef;
use bt_game_core::actors::framework::world::Framework;
use bt_game_core::actors::framework::world::SoundScriptRef;
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_render::lighting::light_list::LightId;
use std::collections::{BTreeMap, VecDeque};

/// The world of the tests, also of those of the kinds he spawns.
pub(super) struct TestWorld {
    pub(super) framework: Framework,
    pub(super) content: crate::state::Content,
    info: ActorInfo<TestWorld>,
    /// Every service call, as `name args`.
    calls: Vec<String>,
    /// The answers of the questions, by the service's name (0 when the queue is empty).
    answers: BTreeMap<&'static str, VecDeque<f32>>,
    /// The props the search finds, and the drawn points.
    props: Vec<NodePropRef>,
    drawn: Option<Vec3>,
}

pub(super) const MAIN: ActorIndex = ActorIndex(0);

fn spawn_hook(
    world: &mut TestWorld,
    position: &IntVec3,
    yaw: i32,
    kind: KindRef,
    _: SpawnArgument,
) -> Option<ActorIndex> {
    world
        .calls
        .push(format!("spawn {:#x} {position:?} {yaw}", kind.0));
    let index = world.framework.actors.push();
    world
        .framework
        .actors
        .get_mut(index)
        .ids
        .set_actor_id(ActorId(kind.0));
    Some(index)
}

impl TestWorld {
    pub(super) fn new() -> TestWorld {
        let mut world = TestWorld {
            framework: Framework {
                actors: Actors::from_actors(Vec::new()),
                ..Framework::default()
            },
            content: crate::state::Content::default(),
            info: ActorInfo {
                spawn: Some(spawn_hook),
                ..ActorInfo::default()
            },
            calls: Vec::new(),
            answers: BTreeMap::new(),
            props: Vec::new(),
            drawn: Some(Vec3::new(1.0, 2.0, 3.0)),
        };
        world.content.bosses.mingy_jongo = data();
        let index = world.framework.actors.push();
        let marker = MarkerId(0);
        *world.framework.actors.get_mut(index) = Actor {
            marker: Some(marker),
            ..Actor::default()
        };
        world
            .framework
            .markers
            .get_mut(marker)
            .set_actor_index(index);
        let actor = world.framework.actors.get_mut(index);
        actor.local.set(MingyLocal::default());
        actor.local_data[0].set(MingyJongo::default());
        world
    }

    pub(super) fn answer(&mut self, name: &'static str, values: &[f32]) {
        self.answers.entry(name).or_default().extend(values);
    }

    fn next(&mut self, name: &'static str) -> f32 {
        self.answers
            .get_mut(name)
            .and_then(VecDeque::pop_front)
            .unwrap_or(0.0)
    }

    fn yes(&mut self, name: &'static str) -> bool {
        self.next(name) != 0.0
    }

    fn log(&mut self, line: String) {
        self.calls.push(line);
    }

    pub(super) fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.calls)
    }

    fn block(&self) -> &MingyJongo {
        mingy(self, MAIN)
    }

    pub(super) fn block_mut(&mut self) -> &mut MingyJongo {
        mingy_mut(self, MAIN)
    }

    pub(super) fn actor(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(MAIN)
    }
}

/// Test values (not the ROM's): the tables only need to be told apart.
fn data() -> MingyData {
    let sound = SoundScriptRef;
    MingyData {
        arena_centre: Vec3::new(10.0, 20.0, 30.0),
        home: Vec3::new(1.0, 1.0, 1.0),
        walk_target: Vec3::new(2.0, 2.0, 2.0),
        arena_prop_point: Vec3::new(3.0, 4.0, 5.0),
        sounds: MingySounds {
            vanish: sound(1),
            cast: sound(2),
            beaten: sound(3),
            jump: [sound(4), sound(5)],
            ..MingySounds::default()
        },
        exploder_bones: std::array::from_fn(|i| vec![i as i16]),
        ..MingyData::default()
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
        &self.info
    }
    fn kind_of(&mut self, id: ActorId) -> Option<KindRef> {
        Some(KindRef(id.0))
    }
}

impl ContentWorld for TestWorld {
    fn content(&self) -> &crate::state::Content {
        &self.content
    }
    fn content_mut(&mut self) -> &mut crate::state::Content {
        &mut self.content
    }
}

/// A service that is logged and answers nothing.
macro_rules! logged {
    ($(fn $name:ident(&mut self $(, $arg:ident: $ty:ty)*);)*) => {
        $(
            #[allow(unused_variables, unused_mut)]
            fn $name(&mut self $(, $arg: $ty)*) {
                let mut line = String::from(stringify!($name));
                $( line += &format!(" {:?}", $arg); )*
                self.log(line);
            }
        )*
    };
}

/// A question that is logged and answers from its queue.
macro_rules! asked {
    ($(fn $name:ident(&mut self $(, $arg:ident: $ty:ty)*) -> $ret:ty;)*) => {
        $(
            #[allow(unused_variables, unused_mut)]
            fn $name(&mut self $(, $arg: $ty)*) -> $ret {
                let mut line = String::from(stringify!($name));
                $( line += &format!(" {:?}", $arg); )*
                self.log(line);
                Answer::from(self.next(stringify!($name)))
            }
        )*
    };
}

/// The conversion of a queued answer.
trait Answer {
    fn from(value: f32) -> Self;
}

impl Answer for bool {
    fn from(value: f32) -> Self {
        value != 0.0
    }
}
impl Answer for f32 {
    fn from(value: f32) -> Self {
        value
    }
}
impl Answer for i32 {
    fn from(value: f32) -> Self {
        value as i32
    }
}
impl Answer for u16 {
    fn from(value: f32) -> Self {
        value as u16
    }
}
impl Answer for PlayerSlot {
    fn from(value: f32) -> Self {
        PlayerSlot(value as i32)
    }
}
impl Answer for EmitterId {
    fn from(value: f32) -> Self {
        EmitterId(value as u32)
    }
}
impl Answer for Option<usize> {
    fn from(value: f32) -> Self {
        (value != 0.0).then_some(0)
    }
}
impl Answer for Option<TriangleHit> {
    fn from(value: f32) -> Self {
        (value != 0.0).then(TriangleHit::default)
    }
}

impl MingyServices for TestWorld {
    fn fetch_data_block(&mut self, _: ActorIndex, _: usize) {}

    fn has_expression_block(&mut self, _: ActorIndex) -> bool {
        self.yes("has_expression_block")
    }

    fn frame_delta(&mut self) -> f32 {
        self.next("frame_delta")
    }

    fn start_dialog_without_choice(
        &mut self,
        dialog: i32,
        options: u32,
        _: Option<&Vec3>,
        owner: Option<MarkerId>,
        _: Option<DialogHook<Self>>,
        _: Option<DialogHook<Self>>,
        argument: i16,
    ) -> i32 {
        self.log(format!(
            "dialog {dialog:#x} {options:#x} {owner:?} {argument:#x}"
        ));
        0
    }

    /// The animation is the state: the original's callee stores it.
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        self.log(format!("play_animation {actor:?} {index:?}"));
        let this = self.framework.actors.get_mut(actor);
        this.territory.set_kind_state(index.0);
    }

    fn main_player_set_drone_on_arrival(&mut self, hook: Option<ArrivalHook<Self>>, argument: i32) {
        self.log(format!("drone_on_arrival {} {argument}", hook.is_some()));
    }

    fn drawn_point(&mut self, _: ActorIndex, point: i32) -> Option<Vec3> {
        self.log(format!("drawn_point {point}"));
        self.drawn
    }

    fn props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef> {
        self.log(format!("props_with_id {id:#x} {limit}"));
        self.props.clone()
    }

    fn exploder_of_message(&mut self) -> ActorIndex {
        ActorIndex(1)
    }

    fn map_segment_hit(
        &mut self,
        _: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        _: SurfaceFlags,
    ) -> Option<TriangleHit> {
        to.y = -7.0;
        *normal = Vec3::new(0.0, 1.0, 0.0);
        Answer::from(self.next("map_segment_hit"))
    }

    asked! {
        fn frame_masked(&mut self, mask: i32) -> i32;
        fn next_unit(&mut self) -> f32;
        fn next_int_in(&mut self, low: i32, high: i32) -> i32;
        fn next_float_in(&mut self, low: f32, high: f32) -> f32;
        fn chance(&mut self, probability: f32) -> bool;
        fn progress_flag(&mut self, flag: GameFlag) -> bool;
        fn replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool;
        fn is_spawned(&mut self, item: CollectibleRef) -> bool;
        fn in_replay_mode(&mut self) -> bool;
        fn ending_cutscene_runs(&mut self) -> bool;
        fn show_map_intro_text(&mut self, even_excluded: bool) -> bool;
        fn main_player(&mut self) -> PlayerSlot;
        fn in_class_2(&mut self, player: PlayerSlot) -> bool;
        fn set_player_camera_target(&mut self, player: PlayerSlot, target: &Vec3, blend: f32) -> bool;
        fn main_enter_pod(&mut self, target: Option<MarkerId>, owner: PodOwner, flags: PodFlags) -> bool;
        fn main_leave_pod(&mut self, keep_view: bool) -> i32;
        fn main_start_node_camera(&mut self, track: Option<MarkerId>, node: i32, flags: PodFlags) -> i32;
        fn dialog_camera_takes(&mut self, shot: Shot) -> bool;
        fn main_player_can_talk_on_button(&mut self, transformations: TransformationMask, classes: u32) -> bool;
        fn main_player_push_out_of_cylinder(&mut self, centre: &Vec3, top: f32, bottom: f32, radius: f32) -> bool;
        fn main_player_has_transformation_in(&mut self, transformations: TransformationMask) -> bool;
        fn main_player_stable(&mut self) -> bool;
        fn can_talk_face_to_face(&mut self, point: &Vec3, yaw: i32, range: i32, angle: i32, classes: TalkClasses) -> bool;
        fn play_one_shot_at(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, time: f32) -> bool;
        fn play_one_shot_at_any(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, times: &[f32]) -> bool;
        fn update_loop_sound(&mut self, actor: ActorIndex, position: &Vec3, enable: bool, sound: SoundDesc) -> bool;
        fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
        fn is_stopped(&mut self, actor: ActorIndex) -> bool;
        fn first_passed(&mut self, actor: ActorIndex, times: &[f32]) -> Option<usize>;
        fn animation_timer(&mut self, actor: ActorIndex) -> f32;
        fn animation_id(&mut self, actor: ActorIndex) -> i32;
        fn set_model_keeping_animation(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;
        fn add_emitter(&mut self, capacity: i32) -> EmitterId;
        fn run_particle_script(&mut self, emitter: EmitterId, position: Option<&Vec3>, point: Option<&Vec3>, scale: f32, script: ParticleScriptRef) -> EmitterId;
    }

    logged! {
        fn set_progress_flag(&mut self, flag: GameFlag);
        fn clear_progress_flag(&mut self, flag: GameFlag);
        fn spawn_collectible(&mut self, item: CollectibleRef, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>);
        fn unlock_frontend_entry(&mut self, entry: i32);
        fn leave_replay_entry(&mut self);
        fn restart_replay_entry(&mut self);
        fn show_intro_text(&mut self, strings: u16, index: i16, timing: u8, placement: IntroPlacement);
        fn show_counter(&mut self, item: HudItem, value: u32, extra: u32);
        fn set_theme_phase(&mut self, phase: u32);
        fn force_camera(&mut self, player: PlayerSlot, mode: u8);
        fn clear_forced_camera(&mut self, player: PlayerSlot);
        fn reset_main_camera(&mut self);
        fn main_set_dialog_shot(&mut self, shot: i32, variant: i32);
        fn main_set_pod_camera_kind(&mut self, kind: PodCameraKind);
        fn set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32);
        fn set_shot_position(&mut self, position: &Vec3);
        fn aim_at(&mut self, actor: MarkerId);
        fn place_at_player(&mut self);
        fn main_player_reset_drone_walk(&mut self);
        fn main_player_set_drone_byte_04(&mut self, value: u8);
        fn main_player_set_drone_byte_05(&mut self, value: u8);
        fn main_player_walk_to(&mut self, target: &Vec3, pace: WalkPace);
        fn set_main_player_control_lock(&mut self, lock: ControlLock);
        fn main_player_set_control_lock_at(&mut self, lock: ControlLock, target: Option<&Vec3>);
        fn push_control_mask(&mut self, player: PlayerSlot, mask: ControlMask);
        fn pop_control_mask(&mut self, player: PlayerSlot);
        fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc);
        fn play_packed_positional_sound(&mut self, packed_sound: i32, position: &Vec3, packed_distances: i32);
        fn play_positional_sound_later(&mut self, delay: f32, sound: DelayedSound);
        fn set_animation_timer(&mut self, actor: ActorIndex, time: f32);
        fn set_duration(&mut self, actor: ActorIndex, duration: f32);
        fn acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16);
        fn set_expression_presets(&mut self, actor: ActorIndex, id: i16);
        fn set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32);
        fn update_expression(&mut self, actor: ActorIndex, target: Option<&Vec3>);
        fn release_expression(&mut self, actor: ActorIndex, slot: usize);
        fn draw_with_message_setup(&mut self, actor: ActorIndex, list: &mut DisplayList);
        fn follow_path(&mut self, actor: ActorIndex);
        fn standard_pre_draw(&mut self, actor: ActorIndex);
        fn clear_part_selectors(&mut self);
        fn set_part_selector(&mut self, index: i32, value: i32);
        fn create_from_script(&mut self, position: &Vec3, point: Option<&Vec3>, scale: f32, count: i32, script: ParticleScriptRef);
        fn set_velocity_cone(&mut self, emitter: EmitterId, cone: VelocityCone);
        fn set_initial_rotation(&mut self, emitter: EmitterId, x: i16, y: i16, z: i16);
        fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
        fn defer_message(&mut self, actor: ActorIndex, argument: u32);
        fn explode(&mut self, source: ActorIndex, position: Option<&Vec3>, options: ExploderOptions);
        fn set_exploder_speed(&mut self, exploder: ActorIndex, min: f32, max: f32);
        fn set_exploder_section(&mut self, exploder: ActorIndex, index: i32, shown: i32);
        fn keep_exploder_bones(&mut self, exploder: ActorIndex, bones: &[i16]);
        fn set_exploder_radius(&mut self, exploder: ActorIndex, radius: i32);
        fn set_exploder_impact_sound(&mut self, exploder: ActorIndex, sound: i32);
        fn set_exploder_max_bounces(&mut self, exploder: ActorIndex, bounces: i32);
        fn set_exploder_dust(&mut self, exploder: ActorIndex, kind: DustKind, scale: f32);
        fn set_exploder_model(&mut self, exploder: ActorIndex, model: i32);
    }
}

// ------------------------------------------------------------------ the kinds he spawns

/// The place of a part in the world of [`part_world`].
pub(super) const PART: ActorIndex = ActorIndex(1);

/// The boss and a part of his: its partner is his marker, its local block `state`.
pub(super) fn part_world<T: KindState>(state: T) -> TestWorld {
    let mut world = TestWorld::new();
    let part = world.framework.actors.push();
    assert_eq!(part, PART);
    let marker = MarkerId(1);
    let slot = world.framework.markers.get_mut(marker);
    slot.set_actor_index(part);
    *world.framework.actors.get_mut(part) = Actor {
        marker: Some(marker),
        partner: Some(MarkerId(0)),
        ..Actor::default()
    };
    world.framework.actors.get_mut(part).local.set(state);
    world
}

#[test]
fn a_part_finds_its_boss_through_his_marker() {
    let world = part_world(Motion::default());
    assert_eq!(boss_of(&world, PART), MAIN);
}

#[test]
#[should_panic(expected = "a part of mingy jongo has its boss")]
fn a_part_without_a_boss_panics() {
    let mut world = part_world(Motion::default());
    world.framework.actors.get_mut(PART).partner = None;
    boss_of(&world, PART);
}

impl Answer for Option<AssetRef> {
    fn from(value: f32) -> Self {
        (value != 0.0).then_some(AssetRef(truncate_to_u32(value)))
    }
}
impl Answer for LightId {
    fn from(value: f32) -> Self {
        LightId(value as i32)
    }
}
impl Answer for SharedPose {
    fn from(value: f32) -> Self {
        SharedPose(value as i32)
    }
}

impl MingyPartsServices for TestWorld {
    fn move_actor(&mut self, _: ActorIndex, motion: &mut Motion, steps: MoveSteps) -> MoveResult {
        self.log(format!("move_actor {:#x} {:?}", steps.0, motion.velocity));
        MoveResult(self.next("move_actor") as u32)
    }

    fn step_timer(&mut self, timer: &mut f32) -> bool {
        let delta = self.next("frame_delta");
        bt_core::time::FrameTime::from_parts(delta, 0).step_timer(timer)
    }

    fn set_standard_draw(&mut self, actor: ActorIndex, _: &mut DisplayList) {
        self.log(format!("set_standard_draw {actor:?}"));
    }

    fn draw_model(
        &mut self,
        _: &mut DisplayList,
        position: Option<&Vec3>,
        rotation: Option<&Vec3>,
        scale: f32,
        _: Option<[f32; 2]>,
        model: Option<AssetRef>,
    ) -> bool {
        self.log(format!(
            "draw_model {position:?} {rotation:?} {scale} {model:?}"
        ));
        true
    }

    asked! {
        fn fade_out_light(&mut self, light: LightId, duration: f32, flags: i32) -> i32;
        fn model_of(&mut self, marker: MarkerId) -> Option<AssetRef>;
        fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;
        fn identity_pose(&mut self) -> SharedPose;
    }

    logged! {
        fn set_draw_distance_of(&mut self, actor: ActorIndex);
        fn set_pre_draw_by_message(&mut self, actor: ActorIndex);
        fn set_render_mode(&mut self, mode: u32);
        fn set_env_alpha(&mut self, alpha: i32);
        fn set_bone_matrix_variant(&mut self, pose: SharedPose);
        fn set_pose_rotation(&mut self, pose: SharedPose, bone: usize, rotation: &Quat);
    }
}

impl LightServices for TestWorld {
    asked! {
        fn allocate_light(&mut self) -> LightId;
    }

    logged! {
        fn set_light_position(&mut self, light: LightId, position: &Vec3);
        fn set_light_radii(&mut self, light: LightId, radii: [f32; 2]);
        fn set_light_radii_pair(&mut self, light: LightId, inner: f32, outer: f32);
        fn set_light_colour(&mut self, light: LightId, colour: &IntRgb);
        fn set_light_channels(&mut self, light: LightId, red: i32, green: i32, blue: i32);
        fn set_light_flags(&mut self, light: LightId, flags: i32);
        fn set_light_lit(&mut self, light: LightId, lit: i32);
        fn free_light(&mut self, light: LightId);
    }

    fn light_position(&mut self, _: LightId) -> Vec3 {
        unreachable!("no part asks where a light is")
    }
    fn light_flags(&mut self, _: LightId) -> i32 {
        unreachable!("no part asks for a light's flags")
    }
    fn light_colour(&mut self, _: LightId) -> IntRgb {
        unreachable!("no part asks for a light's colour")
    }
    fn nearest_light(&mut self, _: &Vec3) -> Option<LightId> {
        unreachable!("no part asks for a map light")
    }
    fn light_radii(&mut self, _: LightId) -> [f32; 2] {
        unreachable!("no part asks for a light's radii")
    }
}

// ------------------------------------------------------------------ the spawns (rule 20)

#[test]
fn the_flash_spawns_at_him_while_drawn_with_him_as_partner() {
    let mut world = TestWorld::new();
    world.actor().position = Vec3::new(100.0, 200.0, 300.0);
    world.actor().activity.set_drawn_this_frame(true);
    assert_eq!(on_message(&mut world, MAIN, Message::AFTER_LOOP, 2), 1);
    let calls = world.take();
    assert_eq!(
        calls,
        vec![format!(
            "spawn {:#x} {:?} 0",
            MINGY_JONGO_FLASH.0,
            IntVec3 {
                x: 100,
                y: 200,
                z: 300
            }
        )]
    );
    assert_eq!(
        world.framework.actors.get(ActorIndex(1)).partner,
        Some(MarkerId(0))
    );
}

#[test]
fn the_flash_is_not_spawned_while_he_is_not_drawn() {
    let mut world = TestWorld::new();
    assert_eq!(on_message(&mut world, MAIN, Message::AFTER_LOOP, 2), 1);
    assert!(world.take().is_empty());
}

#[test]
fn the_spell_starts_at_the_hand_while_drawn_else_above_him() {
    let mut world = TestWorld::new();
    world.actor().position = Vec3::new(1.0, 2.0, 3.0);
    world.block_mut().hand = Vec3::new(7.0, 8.0, 9.0);
    world.actor().activity.set_drawn_this_frame(true);
    on_message(&mut world, MAIN, Message::AFTER_LOOP, 1);
    world.actor().activity.set_drawn_this_frame(false);
    on_message(&mut world, MAIN, Message::AFTER_LOOP, 1);
    let spell = MINGY_JONGO_SPELL.0;
    assert_eq!(
        world.take(),
        vec![
            format!("spawn {spell:#x} {:?} 0", IntVec3 { x: 7, y: 8, z: 9 }),
            format!("spawn {spell:#x} {:?} 0", IntVec3 { x: 1, y: 102, z: 3 }),
        ]
    );
    assert_eq!(
        world.framework.actors.get(ActorIndex(2)).partner,
        Some(MarkerId(0))
    );
}

#[test]
fn the_arena_prop_spawns_at_its_point_and_other_arguments_spawn_nothing() {
    let mut world = TestWorld::new();
    on_message(&mut world, MAIN, Message::AFTER_LOOP, 0);
    on_message(&mut world, MAIN, Message::AFTER_LOOP, 3);
    on_message(&mut world, MAIN, Message::AFTER_LOOP, -1);
    assert_eq!(
        world.take(),
        vec![format!(
            "spawn {:#x} {:?} 0",
            MINGY_JONGO_ARENA_PROP.0,
            IntVec3 { x: 3, y: 4, z: 5 }
        )]
    );
}

// ------------------------------------------------------------------ the spawn points

#[test]
#[should_panic(expected = "no spawn point qualifies")]
fn no_spawn_point_that_qualifies_panics_where_the_original_draws_for_ever() {
    let mut world = TestWorld::new();
    world.block_mut().spawn_count = 3;
    world.block_mut().spawn_points[1] = Vec3::new(100.0, 0.0, 0.0);
    move_to_spawn_point(&mut world, MAIN);
}

#[test]
#[should_panic(expected = "no spawn point qualifies")]
fn a_point_past_the_count_does_not_qualify() {
    let mut world = TestWorld::new();
    world.block_mut().spawn_count = 1;
    world.block_mut().spawn_points[1] = Vec3::new(900.0, 0.0, 0.0);
    world.answer("next_int_in", &[1.0]);
    move_to_spawn_point(&mut world, MAIN);
}

#[test]
fn the_draw_skips_his_own_place_and_points_near_the_target() {
    let mut world = TestWorld::new();
    world.actor().position = Vec3::new(500.0, 0.0, 0.0);
    world.block_mut().spawn_count = 3;
    world.block_mut().spawn_points[0] = Vec3::new(500.0, 0.0, 0.0);
    world.block_mut().spawn_points[1] = Vec3::new(249.0, 0.0, 0.0);
    world.block_mut().spawn_points[2] = Vec3::new(250.0, 0.0, 0.0);
    world.answer("next_int_in", &[0.0, 1.0, 2.0]);
    move_to_spawn_point(&mut world, MAIN);
    assert_eq!(world.actor().position, Vec3::new(250.0, 0.0, 0.0));
    assert_eq!(world.take().len(), 3);
}

#[test]
fn with_no_point_found_the_draw_takes_point_zero() {
    let mut world = TestWorld::new();
    world.actor().position = Vec3::new(1.0, 0.0, 0.0);
    world.block_mut().spawn_points[0] = Vec3::new(900.0, 0.0, 0.0);
    move_to_spawn_point(&mut world, MAIN);
    assert_eq!(world.actor().position, Vec3::new(900.0, 0.0, 0.0));
    assert_eq!(world.take(), vec!["next_int_in 0 0".to_string()]);
}

// ------------------------------------------------------------------ the first update

#[test]
fn the_first_update_takes_the_places_of_the_props_it_finds() {
    let mut world = TestWorld::new();
    world.framework.props.init();
    let mut range = PropRange::default();
    for x in [100, -200] {
        let node = world.framework.props.push_node(&mut range);
        world.framework.props.update_node(node, |prop| {
            prop.position = ShortVec3 { x, y: 5, z: -x };
        });
        world.props.push(node);
    }
    first_update(&mut world, MAIN);
    let block = world.block();
    assert_eq!(block.spawn_count, 2);
    assert_eq!(
        block.spawn_points[..3],
        [
            Vec3::new(100.0, 5.0, -100.0),
            Vec3::new(-200.0, 5.0, 200.0),
            Vec3::default()
        ]
    );
    assert!(world.take().contains(&"props_with_id 0x226 10".to_string()));
}

// ------------------------------------------------------------------ the states

#[test]
fn he_is_solid_and_visible_again_once_he_leaves_the_hidden_state() {
    let mut world = TestWorld::new();
    enter_state(&mut world, MAIN, state::HIDDEN);
    assert!(!world.actor().lifecycle.visible());
    assert!(!is_collidable(&world.framework, MAIN));
    enter_state(&mut world, MAIN, state::IDLE);
    assert!(world.actor().lifecycle.visible());
    assert!(is_collidable(&world.framework, MAIN));
}

#[test]
fn his_data_block_is_made_with_its_type() {
    let make = info::<TestWorld>().data_blocks[0].expect("block 0");
    assert_eq!(make().get::<MingyJongo>(), Some(&MingyJongo::default()));
}

// ------------------------------------------------------------------ the hooks

fn notice_hook(world: &mut TestWorld, actor: ActorIndex, message: Message, argument: i32) -> i32 {
    world.log(format!("message {actor:?} {:#x} {argument}", message.0));
    1
}

#[test]
fn the_drones_arrival_tells_him_which_player_came() {
    let mut world = TestWorld::new();
    world.info.on_message = Some(notice_hook);
    world.actor().behaviour.set_accepts_messages(true);
    world.actor().kind = Some(KindRef(0x37C));
    let marker = marker_word(MarkerId(0)).cast_signed();
    player_arrived(&mut world, marker, PlayerSlot(5));
    assert_eq!(world.take(), vec![format!("message {MAIN:?} 0x32 5")]);
}

#[test]
fn his_second_update_follows_the_path() {
    let mut world = TestWorld::new();
    let follow = info::<TestWorld>().alternative_update.expect("the hook");
    follow(&mut world, MAIN);
    assert_eq!(world.take().len(), 1);
}

#[test]
fn his_draw_sets_itself_up_by_message() {
    let mut world = TestWorld::new();
    let draw = info::<TestWorld>().draw.expect("the hook");
    draw(&mut world, MAIN, &mut DisplayList::default());
    assert_eq!(world.take().len(), 1);
}

#[test]
fn without_a_marker_the_arrival_hook_gets_zero() {
    let mut world = TestWorld::new();
    world.actor().marker = None;
    walk_player_in(&mut world, MAIN);
    let calls = world.take();
    assert!(calls.contains(&"drone_on_arrival true 0".to_string()));
}

#[test]
fn the_rest_after_a_cast_turns_the_step_sounds_off() {
    let mut world = TestWorld::new();
    enter_state(&mut world, MAIN, state::CASTING);
    set_steps_sound(&mut world, MAIN, true);
    enter_state(&mut world, MAIN, state::RESTING);
    assert!(!steps_sound(&world, MAIN));
}

#[test]
fn the_peel_does_not_turn_back_at_its_first_frame() {
    let mut world = TestWorld::new();
    set_counter(&mut world, MAIN, 100);
    set_peel_frame(&mut world, MAIN, 0);
    set_peel_direction(&mut world, MAIN, 3);
    world.answer("chance", &[0.0, 1.0]);
    peel(&mut world, MAIN);
    assert_eq!(world.actor().presentation.blink_state(), 3);
}

#[test]
fn the_explosion_ends_when_its_timer_reaches_zero() {
    let mut world = TestWorld::new();
    let sound = data().sounds.explosion_loop;
    set_timer(&mut world, MAIN, 0.5);
    world.answer("frame_delta", &[0.5]);
    world.answer("is_stopped", &[1.0]);
    explode_away(&mut world, MAIN, sound);
    assert_eq!(world.block().scene, Scene::DEFEATED);
}
