//! The unit tests' stand-in world of the scenes unit (the rides, the talk, the silo wait, the dances, the
//! time-outs and the split-up): a roster with one player, a log of every service call and scripted
//! answers. Generated from the traits' signatures by the worker's `scripts/gen_test_world.py`; the services a
//! test does not script answer 0 (or nothing).

#![allow(
    unused_imports,
    unused_variables,
    dead_code,
    clippy::too_many_lines,
    clippy::needless_pass_by_value
)]

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::EngineWorld;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::movement::{MovementData, MovementDataAccess};
use crate::actors::player::states::ride::{RideAnimation, RideTablesWorld};
use crate::actors::player::{
    ControlLock, DuoState, FirstPersonMode, Player, PlayerAnimUpdateMode, PlayerPhysicsMode,
    PlayerSlot, PlayerStateId, Players, PlayersState, StateScript, TransformationId, TurnMode,
    YawUpdateMode,
};
use crate::subsystems::camera::CameraRef;
use bt_core::math::vec3::Vec3;
use bt_render::animation::{
    AnimationEvaluator, ControllerTiming, PoseBuffers, PoseHandle, PosedModelDrawing,
};
use std::collections::BTreeMap;

/// The only player of the world.
pub(crate) const SLOT: PlayerSlot = PlayerSlot(0);

/// What a hook is: the original's `void f(player)`.
pub(crate) type Hook = fn(&mut TestWorld, PlayerSlot);

/// The world.
pub(crate) struct TestWorld {
    pub(crate) players: Players<TestWorld>,
    pub(crate) settings: bt_assets::anim::AnimationSettings,
    pub(crate) frame: bt_core::time::FrameTime,
    pub(crate) movement: MovementData,
    pub(crate) table: [RideAnimation; 8],
    /// The frame's time `frame_delta` answers.
    pub(crate) delta: f32,
    /// Every service call, in order, with its arguments.
    pub(crate) log: Vec<String>,
    pub(crate) ints: BTreeMap<&'static str, i64>,
    pub(crate) floats: BTreeMap<&'static str, f32>,
}

impl TestWorld {
    /// A world whose player (slot 0) has a controller.
    pub(crate) fn new() -> Self {
        let settings = bt_assets::anim::AnimationSettings::default();
        let mut world = TestWorld {
            players: Players::default(),
            settings,
            frame: Default::default(),
            movement: MovementData::default(),
            table: [RideAnimation::default(); 8],
            delta: 1.0 / 30.0,
            log: Vec::new(),
            ints: BTreeMap::new(),
            floats: BTreeMap::new(),
        };
        let mut player = Player::new(SLOT);
        let mut cache = bt_render::animation::pose_cache::PoseCache::new();
        player.animation.controller = Some(
            bt_render::animation::controller::AnimationController::new(&mut cache, &world.settings),
        );
        world.players.slots[0] = Some(Box::new(player));
        world
    }

    /// The player of slot 0.
    pub(crate) fn me(&mut self) -> &mut Player<TestWorld> {
        self.players.slots[0].as_deref_mut().expect("the player")
    }

    pub(crate) fn set(&mut self, key: &'static str, value: i64) {
        self.ints.insert(key, value);
    }

    fn int(&self, key: &'static str) -> i64 {
        self.ints.get(key).copied().unwrap_or(0)
    }

    fn flag(&self, key: &'static str) -> bool {
        self.int(key) != 0
    }

    fn float(&self, key: &'static str) -> f32 {
        self.floats.get(key).copied().unwrap_or(0.0)
    }

    fn vector(&self, _key: &'static str) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }

    fn log(&mut self, text: String) {
        self.log.push(text);
    }

    /// The logged calls whose text starts with `name`.
    pub(crate) fn calls(&self, name: &str) -> Vec<&str> {
        self.log
            .iter()
            .filter(|line| line.starts_with(name))
            .map(String::as_str)
            .collect()
    }
}

impl PoseBuffers for TestWorld {
    type Buffer = ();
    fn allocate_pose(&mut self) -> PoseHandle {
        unreachable!()
    }
    fn release_pose(&mut self, _: PoseHandle) {
        unreachable!()
    }
    fn pose_buffer(&mut self, _: PoseHandle) -> Self::Buffer {
        unreachable!()
    }
    fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
        unreachable!()
    }
    fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
        unreachable!()
    }
}

impl AnimationEvaluator for TestWorld {
    type Asset = ();
    fn animation_asset(&mut self, _: i16) -> Self::Asset {
        unreachable!()
    }
    fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
        unreachable!()
    }
}

impl PlayersState for TestWorld {
    fn players(&self) -> &Players<Self> {
        &self.players
    }
    fn players_mut(&mut self) -> &mut Players<Self> {
        &mut self.players
    }
}

impl PosedModelDrawing for TestWorld {
    type Skeleton = ();
    fn build_bone_matrices_with_overrides(&mut self, _: i16, _: (), _: ()) {
        unreachable!()
    }
    fn build_bone_matrices(&mut self, _: i16, _: (), _: ()) {
        unreachable!()
    }
}

impl ControllerTiming for TestWorld {
    fn frame_delta(&mut self) -> f32 {
        self.delta
    }
    fn intro_sync_delta(&mut self) -> f32 {
        unreachable!()
    }
}

impl MovementDataAccess for TestWorld {
    fn movement_data(&self) -> &MovementData {
        &self.movement
    }
}

impl RideTablesWorld for TestWorld {
    fn ride_animations(&self) -> &[RideAnimation; 8] {
        &self.table
    }
}

impl EngineWorld for TestWorld {
    fn timed_calls_mut(&mut self) -> &mut bt_core::time::TimedQueue<Self> {
        unreachable!()
    }
    fn actor_lighting(&self) -> &bt_render::model::actor_lighting::ActorLighting {
        unreachable!()
    }
    fn actor_lighting_mut(&mut self) -> &mut bt_render::model::actor_lighting::ActorLighting {
        unreachable!()
    }
    fn rng_mut(&mut self) -> &mut bt_core::math::rng::Rng {
        unreachable!()
    }
    fn frame_time(&self) -> &bt_core::time::FrameTime {
        &self.frame
    }
    fn frame_counter(&self) -> &bt_core::time::FrameCounter {
        unreachable!()
    }
    fn matrix_stack_mut(&mut self) -> &mut bt_core::math::matrix_stack::MatrixStack {
        unreachable!()
    }
    fn pose_cache_mut(&mut self) -> &mut bt_render::animation::pose_cache::PoseCache {
        unreachable!()
    }
    fn animation_settings(&self) -> &bt_assets::anim::AnimationSettings {
        &self.settings
    }
    fn model_points(
        &self,
        _: bt_render::model::settings::ModelPointsHandle,
    ) -> &bt_render::model::points::ModelPoints {
        unreachable!()
    }
    fn add_model_points(
        &mut self,
        _: bt_render::model::points::ModelPoints,
    ) -> bt_render::model::settings::ModelPointsHandle {
        unreachable!()
    }
    fn remove_model_points(
        &mut self,
        _: bt_render::model::settings::ModelPointsHandle,
    ) -> bt_render::model::points::ModelPoints {
        unreachable!()
    }
    fn input(&self) -> &bt_input::controller::InputState {
        unreachable!()
    }
    fn rumble_mut(&mut self) -> &mut bt_input::controller::Rumble {
        unreachable!()
    }
    fn frame_throttle_mut(&mut self) -> &mut bt_core::time::FrameThrottle {
        unreachable!()
    }
    fn frame_pacing_mut(&mut self) -> &mut bt_core::time::FramePacing {
        unreachable!()
    }
    fn age_pose_buffers(&mut self) {
        unreachable!()
    }
    fn release_pose_buffers(&mut self) {
        unreachable!()
    }
}

/// Whether the getter hands out `exit`, `enter`, `update` and `interrupt` for its four scripts, in that
/// order (a table with two hooks swapped fails).
pub(crate) fn names_the_four(
    getter: fn(StateScript) -> Option<Hook>,
    exit: Hook,
    enter: Hook,
    update: Hook,
    interrupt: Hook,
) {
    for (script, expected) in [
        (StateScript::Exit, exit),
        (StateScript::Enter, enter),
        (StateScript::Update, update),
        (StateScript::Interrupt, interrupt),
    ] {
        let got = getter(script).expect("the getter names a hook for each script");
        assert!(std::ptr::fn_addr_eq(got, expected), "{script:?}");
    }
}

// A11: StateAnswers impl
impl crate::actors::player::states::answers::StateAnswers for TestWorld {
    fn answer_interrupt(&mut self, _: PlayerSlot) {
        unreachable!("StateAnswers")
    }
    fn answer_interrupt_later(&mut self, player: PlayerSlot) {
        self.log(format!("answer_interrupt_later{:?}", (player,)));
    }
    fn answer_interrupt_carrying(&mut self, _: PlayerSlot) {
        unreachable!("StateAnswers")
    }
    fn drone_state(
        &mut self,
        _: PlayerSlot,
        _: crate::actors::player::state_machine::DroneRequest<'_>,
    ) -> PlayerStateId {
        unreachable!("StateAnswers")
    }
    fn state_from_flags(&mut self, _: PlayerSlot, _: PlayerStateId) -> PlayerStateId {
        unreachable!("StateAnswers")
    }
    fn attack_state(&mut self, _: PlayerSlot, _: PlayerStateId, _: bool) -> PlayerStateId {
        unreachable!("StateAnswers")
    }
}

impl crate::actors::player::states::silo_wait::SiloWaitServices for TestWorld {
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    ) {
        self.log(format!(
            "set_modes{:?}",
            (player, animation, yaw, turn, physics,)
        ));
    }

    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId) {
        self.log(format!("set_state{:?}", (player, state,)));
    }
}

impl crate::actors::player::states::talk::TalkServices for TestWorld {
    fn apply_look_animation(&mut self, player: PlayerSlot) {
        self.log(format!("apply_look_animation{:?}", (player,)));
    }

    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId) {
        self.log(format!("set_state{:?}", (player, state,)));
    }

    fn answer_interrupt(&mut self, player: PlayerSlot) {
        self.log(format!("answer_interrupt{:?}", (player,)));
    }
}

impl crate::actors::player::states::timeout::TimeoutServices for TestWorld {
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    ) {
        self.log(format!(
            "set_modes{:?}",
            (player, animation, yaw, turn, physics,)
        ));
    }

    fn force_camera(&mut self, player: PlayerSlot, mode: u8) {
        self.log(format!("force_camera{:?}", (player, mode,)));
    }

    fn clear_forced_camera(&mut self, player: PlayerSlot) {
        self.log(format!("clear_forced_camera{:?}", (player,)));
    }

    fn yaw_to_view(&mut self, player: PlayerSlot) -> f32 {
        self.log(format!("yaw_to_view{:?}", (player,)));
        self.float("yaw_to_view")
    }

    fn dynamic_camera_of(&mut self, player: PlayerSlot) -> Option<CameraRef> {
        self.log(format!("dynamic_camera_of{:?}", (player,)));
        None
    }

    fn set_death_camera_height(&mut self, camera: Option<CameraRef>, height: f32) {
        self.log(format!("set_death_camera_height{:?}", (camera, height,)));
    }

    fn start_track_if_free(&mut self, track: i32) {
        self.log(format!("start_track_if_free{:?}", (track,)));
    }

    fn stop_all_tracks(&mut self) {
        self.log("stop_all_tracks".to_string());
    }

    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
        self.log(format!(
            "play_voice_with_volume{:?}",
            (player, sound, pitch, volume,)
        ));
    }

    fn disable_marker_collision(&mut self, player: PlayerSlot) {
        self.log(format!("disable_marker_collision{:?}", (player,)));
    }

    fn return_to_map(&mut self, player: PlayerSlot) {
        self.log(format!("return_to_map{:?}", (player,)));
    }

    fn apply_look_animation(&mut self, player: PlayerSlot) {
        self.log(format!("apply_look_animation{:?}", (player,)));
    }
}

impl crate::actors::player::states::jiggy_dance::JiggyDanceServices for TestWorld {
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    ) {
        self.log(format!(
            "set_modes{:?}",
            (player, animation, yaw, turn, physics,)
        ));
    }

    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId) {
        self.log(format!("set_state{:?}", (player, state,)));
    }

    fn answer_interrupt(&mut self, player: PlayerSlot) {
        self.log(format!("answer_interrupt{:?}", (player,)));
    }

    fn answer_interrupt_later(&mut self, player: PlayerSlot) {
        self.log(format!("answer_interrupt_later{:?}", (player,)));
    }

    fn yaw_to_view(&mut self, player: PlayerSlot) -> f32 {
        self.log(format!("yaw_to_view{:?}", (player,)));
        self.float("yaw_to_view")
    }

    fn current_world(&mut self) -> i32 {
        self.log("current_world".to_string());
        self.int("current_world") as i32
    }

    fn collected_in_world(&mut self, category: i32, world: i32) -> i32 {
        self.log(format!("collected_in_world{:?}", (category, world,)));
        self.int("collected_in_world") as i32
    }

    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex {
        self.log(format!("actor_of_marker{:?}", (marker,)));
        ActorIndex(self.int("actor_of_marker") as usize)
    }

    fn signal_jiggy_dance(&mut self, jiggy: ActorIndex, signal: i32) {
        self.log(format!("signal_jiggy_dance{:?}", (jiggy, signal,)));
    }

    fn start_track(&mut self, track: i32) {
        self.log(format!("start_track{:?}", (track,)));
    }

    fn set_state_camera(&mut self, player: PlayerSlot, mode: i32) {
        self.log(format!("set_state_camera{:?}", (player, mode,)));
    }

    fn clear_forced_camera(&mut self, player: PlayerSlot) {
        self.log(format!("clear_forced_camera{:?}", (player,)));
    }

    fn player_pane(&mut self, player: PlayerSlot) -> i32 {
        self.log(format!("player_pane{:?}", (player,)));
        self.int("player_pane") as i32
    }

    fn start_letterbox_opening(&mut self, pane: i32, step: i32) {
        self.log(format!("start_letterbox_opening{:?}", (pane, step,)));
    }

    fn start_letterbox_closing(&mut self, pane: i32, step: i32) {
        self.log(format!("start_letterbox_closing{:?}", (pane, step,)));
    }

    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32) {
        self.log(format!("play_voice{:?}", (player, sound, pitch,)));
    }

    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
        self.log(format!(
            "play_voice_with_volume{:?}",
            (player, sound, pitch, volume,)
        ));
    }

    fn play_squawk(&mut self, player: PlayerSlot) {
        self.log(format!("play_squawk{:?}", (player,)));
    }

    fn disable_marker_collision(&mut self, player: PlayerSlot) {
        self.log(format!("disable_marker_collision{:?}", (player,)));
    }

    fn enable_marker_collision(&mut self, player: PlayerSlot) {
        self.log(format!("enable_marker_collision{:?}", (player,)));
    }
}

impl crate::actors::player::states::ride::RideServices for TestWorld {
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    ) {
        self.log(format!(
            "set_modes{:?}",
            (player, animation, yaw, turn, physics,)
        ));
    }

    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId) {
        self.log(format!("set_state{:?}", (player, state,)));
    }

    fn answer_interrupt(&mut self, player: PlayerSlot) {
        self.log(format!("answer_interrupt{:?}", (player,)));
    }

    fn find_vehicle(&mut self, actor_id: i32) -> Option<MarkerId> {
        self.log(format!("find_vehicle{:?}", (actor_id,)));
        (self.int("find_vehicle") != 0).then(|| MarkerId((self.int("find_vehicle") - 1) as u8))
    }

    fn set_collision_mode(&mut self, player: PlayerSlot, mode: CollisionMode) {
        self.log(format!("set_collision_mode{:?}", (player, mode,)));
    }

    fn set_first_person(&mut self, player: PlayerSlot, mode: FirstPersonMode) {
        self.log(format!("set_first_person{:?}", (player, mode,)));
    }

    fn set_first_person_follows_body(&mut self, player: PlayerSlot, follows: u8) {
        self.log(format!(
            "set_first_person_follows_body{:?}",
            (player, follows,)
        ));
    }

    fn set_first_person_options(&mut self, player: PlayerSlot, mask: u32, on: bool) {
        self.log(format!("set_first_person_options{:?}", (player, mask, on,)));
    }

    fn set_shown_in_own_view(&mut self, slot: PlayerSlot, shown: i32) {
        self.log(format!("set_shown_in_own_view{:?}", (slot, shown,)));
    }

    fn play_step_cycle(&mut self, player: PlayerSlot, pitch: f32) {
        self.log(format!("play_step_cycle{:?}", (player, pitch,)));
    }

    fn hand_cart_pump_time(&mut self, vehicle: MarkerId) -> f32 {
        self.log(format!("hand_cart_pump_time{:?}", (vehicle,)));
        self.float("hand_cart_pump_time")
    }

    fn steer_flying_saucer(&mut self, vehicle: MarkerId, animation_time: f32) {
        self.log(format!(
            "steer_flying_saucer{:?}",
            (vehicle, animation_time,)
        ));
    }
}

impl crate::actors::player::states::split_up::SplitUpServices for TestWorld {
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    ) {
        self.log(format!(
            "set_modes{:?}",
            (player, animation, yaw, turn, physics,)
        ));
    }

    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId) {
        self.log(format!("set_state{:?}", (player, state,)));
    }

    fn answer_interrupt(&mut self, player: PlayerSlot) {
        self.log(format!("answer_interrupt{:?}", (player,)));
    }

    fn answer_interrupt_later(&mut self, player: PlayerSlot) {
        self.log(format!("answer_interrupt_later{:?}", (player,)));
    }

    fn set_transformation(&mut self, player: PlayerSlot, transformation: TransformationId) {
        self.log(format!("set_transformation{:?}", (player, transformation,)));
    }

    fn reload_model(&mut self, player: PlayerSlot) {
        self.log(format!("reload_model{:?}", (player,)));
    }

    fn main_player(&mut self) -> PlayerSlot {
        self.log("main_player".to_string());
        PlayerSlot(self.int("main_player") as i32)
    }

    fn set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock) {
        self.log(format!("set_control_lock{:?}", (player, lock,)));
    }

    fn set_duo_state(&mut self, player: PlayerSlot, state: DuoState) {
        self.log(format!("set_duo_state{:?}", (player, state,)));
    }

    fn split_up(&mut self, player: PlayerSlot) {
        self.log(format!("split_up{:?}", (player,)));
    }

    fn park_member(&mut self, player: PlayerSlot) {
        self.log(format!("park_member{:?}", (player,)));
    }

    fn leave_at(&mut self, who: TransformationId, point: &Vec3) {
        self.log(format!("leave_at{:?}", (who, point,)));
    }

    fn find_split_pad(&mut self, actor_id: i32, centre: &Vec3, radius: f32) -> Option<Vec3> {
        self.log(format!("find_split_pad{:?}", (actor_id, centre, radius,)));
        (self.int("find_split_pad") != 0).then(|| self.vector("find_split_pad"))
    }

    fn show_first_time_text(&mut self, text: i32, transformation: i32) {
        self.log(format!("show_first_time_text{:?}", (text, transformation,)));
    }

    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
        self.log(format!(
            "play_voice_with_volume{:?}",
            (player, sound, pitch, volume,)
        ));
    }

    fn set_backpack_pose(&mut self, player: PlayerSlot, mode: u32) {
        self.log(format!("set_backpack_pose{:?}", (player, mode,)));
    }
}
