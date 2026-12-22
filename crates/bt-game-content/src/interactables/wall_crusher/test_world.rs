//! A world that records the calls, for the unit tests of the switch sets' branches the oracle's cases cannot reach (rule 20: the
//! spawns and the searches of the flight pad, the shock pad switches and the wall crushers, and the boundaries of the crushers'
//! corridor). It is a world of a few actors: the tests add them and read what the hooks asked of the game.

use crate::interactables::switch::SwitchServices;
use crate::interactables::{flight_pad_switch, shock_pad_switch, wall_crusher};
use crate::state::{Content, ContentWorld};
use bt_core::math::vec3::{IntVec3, Vec3};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::handlers::HitMatch;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo, KindRef, SpawnArgument};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::marker::FoundProp;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::framework::{Actors, Framework};
use bt_game_core::actors::player::{
    AttackKind, InterruptId, PlayerSlot, TransformationId, TransformationMask,
};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::collision::CollisionQuerier;
use bt_game_core::subsystems::effects::appear_fx::{AppearFlags, AppearKind};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_render::gfx::display_list::DisplayList;

/// What a hook asked of the game.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Call {
    KindOf(ActorId),
    Spawned(ActorId, IntVec3),
    CutsceneRuns(i32),
    AppearEffect(ActorIndex, AppearFlags, AppearKind, f32),
    DeferMessage(ActorIndex, u32),
    Pod(Option<MarkerId>, Option<MarkerId>, i32, PodFlags),
    SendToId(ActorId, Message, i32),
    SetInputFrozen(PlayerSlot, bool),
    StartRumble(usize, f32, f32),
    PlayOneShot(ActorIndex),
}

/// The world of the tests.
pub(crate) struct TestWorld {
    pub framework: Framework,
    pub content: Content,
    pub calls: Vec<Call>,
    info: ActorInfo<TestWorld>,
    /// What the questions answer.
    pub cutscene_runs: bool,
    pub noticeable: bool,
    pub player_position: Vec3,
    pub camera_position: Vec3,
    pub main: PlayerSlot,
}

fn spawn_hook(
    world: &mut TestWorld,
    position: &IntVec3,
    _: i32,
    kind: KindRef,
    _: SpawnArgument,
) -> Option<ActorIndex> {
    let actor = world.add_actor(ActorId(kind.0), Vec3::default());
    world.calls.push(Call::Spawned(ActorId(kind.0), *position));
    Some(actor)
}

impl TestWorld {
    pub fn new() -> TestWorld {
        TestWorld {
            framework: Framework {
                actors: Actors::from_actors(Vec::new()),
                ..Framework::default()
            },
            content: Content::default(),
            calls: Vec::new(),
            info: ActorInfo {
                spawn: Some(spawn_hook),
                ..ActorInfo::default()
            },
            cutscene_runs: false,
            noticeable: true,
            player_position: Vec3::default(),
            camera_position: Vec3::default(),
            main: PlayerSlot(0),
        }
    }

    /// Adds an actor of an id with its own marker.
    pub fn add_actor(&mut self, id: ActorId, position: Vec3) -> ActorIndex {
        let index = self.framework.actors.push();
        let marker = MarkerId(index.0 as u8);
        let actor = self.framework.actors.get_mut(index);
        *actor = Actor {
            marker: Some(marker),
            position,
            ..Actor::default()
        };
        actor.ids.set_actor_id(id);
        self.framework
            .markers
            .get_mut(marker)
            .set_actor_index(index);
        index
    }

    /// The calls so far, taken.
    pub fn take_calls(&mut self) -> Vec<Call> {
        std::mem::take(&mut self.calls)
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
        self.calls.push(Call::KindOf(id));
        Some(KindRef(id.0))
    }
}

impl ContentWorld for TestWorld {
    fn content(&self) -> &Content {
        &self.content
    }
    fn content_mut(&mut self) -> &mut Content {
        &mut self.content
    }
}

impl SwitchServices for TestWorld {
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
    fn play_animation(&mut self, _: ActorIndex, _: AnimationIndex) {
        unreachable!()
    }
    fn pose_vertices_now(&mut self, _: ActorIndex) {
        unreachable!()
    }
    fn align_to_floor(&mut self, _: ActorIndex) -> bool {
        unreachable!()
    }
    fn progress_flag(&mut self, _: GameFlag) -> bool {
        unreachable!()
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
    fn set_input_frozen_of(&mut self, player: PlayerSlot, frozen: bool) {
        self.calls.push(Call::SetInputFrozen(player, frozen));
    }
    fn floor_flags_of(&mut self, _: PlayerSlot) -> u32 {
        unreachable!()
    }
    fn has_transformation_in(&mut self, _: PlayerSlot, _: TransformationMask) -> bool {
        unreachable!()
    }
    fn main_player(&mut self) -> PlayerSlot {
        self.main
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
    fn apply_hit(&mut self, _: MarkerId, _: Option<MarkerId>, _: HitMatch) {
        unreachable!()
    }
}

impl flight_pad_switch::FlightPadServices for TestWorld {
    fn start_cutscene(&mut self, _: MapId, _: i32) {
        unreachable!()
    }
    fn cutscene_runs(&mut self, cutscene: i32) -> bool {
        self.calls.push(Call::CutsceneRuns(cutscene));
        self.cutscene_runs
    }
    fn defer_message(&mut self, actor: ActorIndex, argument: u32) {
        self.calls.push(Call::DeferMessage(actor, argument));
    }
    fn appear_effect(
        &mut self,
        target: ActorIndex,
        flags: AppearFlags,
        kind: AppearKind,
        size_scale: f32,
    ) {
        self.calls
            .push(Call::AppearEffect(target, flags, kind, size_scale));
    }
}

impl shock_pad_switch::ShockPadSwitchServices for TestWorld {
    fn props_of_id_and_selector(&mut self, _: i32, _: i32) -> Vec<FoundProp> {
        unreachable!()
    }
    fn defer_message(&mut self, actor: ActorIndex, argument: u32) {
        self.calls.push(Call::DeferMessage(actor, argument));
    }
    fn appear_effect(
        &mut self,
        target: ActorIndex,
        flags: AppearFlags,
        kind: AppearKind,
        size_scale: f32,
    ) {
        self.calls
            .push(Call::AppearEffect(target, flags, kind, size_scale));
    }
}

impl wall_crusher::WallCrusherServices for TestWorld {
    fn start_animation(&mut self, _: ActorIndex, _: AnimationIndex) {
        unreachable!()
    }
    fn scaled_model_bounds(&mut self, _: ActorIndex) -> Option<(Vec3, Vec3)> {
        unreachable!()
    }
    fn is_noticeable(&mut self, _: PlayerSlot) -> bool {
        self.noticeable
    }
    fn player_position(&mut self, _: PlayerSlot) -> Vec3 {
        self.player_position
    }
    fn health(&mut self, _: PlayerSlot) -> i32 {
        unreachable!()
    }
    fn push_out_of_box(&mut self, _: PlayerSlot, _: &Vec3, _: &Vec3) {
        unreachable!()
    }
    fn fetch_data_block(&mut self, _: ActorIndex, _: usize) {}
    fn move_player_to(&mut self, _: PlayerSlot, _: &Vec3) {
        unreachable!()
    }
    fn send_interrupt(&mut self, _: PlayerSlot, _: InterruptId) {
        unreachable!()
    }
    fn start_shake_at(&mut self, _: ShakeAxis, _: f32, _: f32, _: &Vec3) -> ShakeRef {
        ShakeRef::default()
    }
    fn set_shake_range(&mut self, _: ShakeRef, _: f32, _: f32) {}
    fn player_or_camera_position_in_play(&mut self) -> Vec3 {
        self.camera_position
    }
    fn start_rumble(&mut self, channel: usize, intensity: f32, duration: f32) {
        self.calls
            .push(Call::StartRumble(channel, intensity, duration));
    }
    fn play_one_shot(&mut self, actor: ActorIndex, _: Option<&Vec3>, _: SoundDesc) {
        self.calls.push(Call::PlayOneShot(actor));
    }
    fn view_position(&mut self) -> Vec3 {
        unreachable!()
    }
    fn standard_draw(&mut self, _: ActorIndex, _: &mut DisplayList) {
        unreachable!()
    }
}
