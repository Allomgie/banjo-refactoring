//! Unit tests of the state tables of the unit's three modules: every getter hands out the four hooks
//! the original's table names, in the order exit, enter, update, interrupt. The world is a stand-in
//! whose services are never called (the tests only compare function pointers). Generated from the
//! traits' signatures by the worker's `scripts/gen_hook_tests.py`.

#![allow(unused_imports, clippy::too_many_lines)]

use super::*;
use crate::actors::framework::deferred::DeferredHook;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{
    BoneOverridesRef, EmitterSetting, EngineWorld, ParticleScriptRef, SoundScriptRef,
};
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::movement::flight::{FlightWorld, SfxHandle};
use crate::actors::player::movement::{MovementData, MovementDataAccess};
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    AnchorId, FirstPersonMode, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    Players, PlayersState, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::bee::{BuzzServices, StingServices};
use crate::actors::transformations::detonator::states::{
    DetonatorEffects, DetonatorStates, DetonatorWorld, answer_interrupt_later_hook,
    drone_interrupt_hook,
};
use crate::subsystems::camera::shakes::ShakeAxis;
use crate::world::manager::{MapId, MapOptions};
use bt_audio::sfx::{ListenerMode, SourceId};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::{
    AnimationEvaluator, ControllerTiming, PoseBuffers, PoseHandle, PosedModelDrawing,
};
use bt_render::particles::manager::EmitterId;

/// A world whose services are never called (it is only a type to name the getters with).
#[allow(dead_code)]
struct TestWorld {
    players: Players<TestWorld>,
    /// The players whose interrupt the default answer was asked for.
    answered: Vec<PlayerSlot>,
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
        unreachable!()
    }
    fn intro_sync_delta(&mut self) -> f32 {
        unreachable!()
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
        unreachable!()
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
        unreachable!()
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

impl PlayersState for TestWorld {
    fn players(&self) -> &Players<Self> {
        &self.players
    }
    fn players_mut(&mut self) -> &mut Players<Self> {
        &mut self.players
    }
}

impl DetonatorStates for TestWorld {
    fn button_pressed(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        unreachable!()
    }
    fn button_released(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        unreachable!()
    }
    fn set_state(&mut self, _player: PlayerSlot, _state: PlayerStateId) {
        unreachable!()
    }
    fn set_modes(
        &mut self,
        _player: PlayerSlot,
        _animation: PlayerAnimUpdateMode,
        _yaw: YawUpdateMode,
        _turn: TurnMode,
        _physics: PlayerPhysicsMode,
    ) {
        unreachable!()
    }
    fn align_to_floor(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn about_to_land(&mut self, _player: PlayerSlot, _max_height: i32) -> bool {
        unreachable!()
    }
    fn first_person_requested(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn request_drone(&mut self, _player: PlayerSlot, _request: DroneRequest<'_>) -> PlayerStateId {
        unreachable!()
    }
    fn answer_interrupt(&mut self, player: PlayerSlot) {
        self.answered.push(player);
    }
    fn answer_interrupt_later(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn drone_enter(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn drone_update(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn drone_exit(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn drone_interrupt(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn leave_rest(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn enter_rest(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn update_rest(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn state_after_rest(&mut self, _player: PlayerSlot) -> PlayerStateId {
        unreachable!()
    }
    fn start_death_in_place(&mut self, _player: PlayerSlot, _camera_height: f32) {
        unreachable!()
    }
    fn update_death_in_place(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn leave_death_in_place(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn answer_death_interrupt(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
}

impl DetonatorEffects for TestWorld {
    fn play_sound(&mut self, _player: PlayerSlot, _sound: i32, _pitch: f32, _volume: i32) {
        unreachable!()
    }
    fn play_effect_with_volume(
        &mut self,
        _player: PlayerSlot,
        _sound: i32,
        _pitch: f32,
        _volume: i32,
    ) {
        unreachable!()
    }
    fn play_hop_cycle(&mut self, _player: PlayerSlot, _pitch_min: f32, _pitch_max: f32) {
        unreachable!()
    }
    fn random_in(&mut self, _min: f32, _max: f32) -> f32 {
        unreachable!()
    }
    fn open_eyes(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn close_eyes(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn play_step_sound(&mut self, _player: PlayerSlot, _second_list: bool) {
        unreachable!()
    }
    fn start_source(
        &mut self,
        _player: PlayerSlot,
        _source: Option<SourceId>,
        _script: SoundScriptRef,
    ) -> SourceId {
        unreachable!()
    }
    fn finish_source(&mut self, _source: SourceId) {
        unreachable!()
    }
    fn impact_shake(&mut self, _player: PlayerSlot, _strength: i32, _duration: i32) {
        unreachable!()
    }
    fn settle_steps(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn step(&mut self, _player: PlayerSlot, _kind: i8) {
        unreachable!()
    }
    fn step_variant(&mut self, _player: PlayerSlot, _kind: i8) {
        unreachable!()
    }
    fn start_idle_blink(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn stop_blink(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn start_track(&mut self, _track: i32) {
        unreachable!()
    }
    fn move_towards_view(&mut self, _player: PlayerSlot, _position: &mut Vec3, _distance: f32) {
        unreachable!()
    }
    fn slot_emitter(&mut self, _slot: u32) -> EmitterId {
        unreachable!()
    }
    fn run_particle_script(
        &mut self,
        _emitter: EmitterId,
        _position: &Vec3,
        _scale: f32,
        _script: ParticleScriptRef,
    ) {
        unreachable!()
    }
    fn configure_emitter(&mut self, _emitter: EmitterId, _setting: EmitterSetting) {
        unreachable!()
    }
    fn spawn_particles(&mut self, _emitter: EmitterId, _count: i32) {
        unreachable!()
    }
    fn create_from_script(
        &mut self,
        _position: &Vec3,
        _scale: f32,
        _count: i32,
        _script: ParticleScriptRef,
    ) {
        unreachable!()
    }
}

impl DetonatorWorld for TestWorld {
    fn start_knockback(&mut self, _player: PlayerSlot, _mode: i32) {
        unreachable!()
    }
    fn end_knockback(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn knocked_into_air(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn knockback_done(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn play_knockback_animation(&mut self, _player: PlayerSlot, _animation: i32, _range_end: f32) {
        unreachable!()
    }
    fn reset_gravity(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn reset_fall_limits(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn reset_goto(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn set_goto_destination(&mut self, _player: PlayerSlot, _destination: &Vec3) {
        unreachable!()
    }
    fn set_goto_duration(&mut self, _player: PlayerSlot, _duration: f32) {
        unreachable!()
    }
    fn start_goto(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn goto_arrived(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn health(&mut self, _player: PlayerSlot) -> i32 {
        unreachable!()
    }
    fn change_health(&mut self, _player: PlayerSlot, _delta: i32) {
        unreachable!()
    }
    fn stick_angle_in_view(&mut self, _player: PlayerSlot) -> f32 {
        unreachable!()
    }
    fn send_to_marker(&mut self, _marker: MarkerId, _message: Message, _argument: i32) -> i32 {
        unreachable!()
    }
    fn reply_vector(&mut self) -> Vec3 {
        unreachable!()
    }
    fn marker_position(&mut self, _marker: MarkerId) -> Vec3 {
        unreachable!()
    }
}

impl FlightWorld for TestWorld {
    fn shot_direction(&mut self, _player: PlayerSlot) -> Vec3 {
        unreachable!()
    }
    fn view_direction(&mut self, _player: PlayerSlot) -> Vec3 {
        unreachable!()
    }
    fn view_angles(&mut self, _player: PlayerSlot) -> Vec3 {
        unreachable!()
    }
    fn camera_rotation(&mut self, _player: PlayerSlot) -> Vec3 {
        unreachable!()
    }
    fn player_count(&mut self) -> i32 {
        unreachable!()
    }
    fn current_map(&mut self) -> MapId {
        unreachable!()
    }
    fn spend_item(
        &mut self,
        _state: &mut i32,
        _failure: i32,
        _success: i32,
        _item: i32,
        _amount: i32,
    ) {
        unreachable!()
    }
    fn allocate_sound(&mut self) -> Option<SfxHandle> {
        unreachable!()
    }
    fn finish_sound(&mut self, _sound: SfxHandle) {
        unreachable!()
    }
    fn set_sound_listener_mode(&mut self, _sound: Option<SfxHandle>, _mode: ListenerMode) {
        unreachable!()
    }
    fn set_sound_pitch(&mut self, _sound: SfxHandle, _pitch: f32) {
        unreachable!()
    }
    fn set_sound_volume(&mut self, _sound: SfxHandle, _volume: u32) {
        unreachable!()
    }
    fn sound_is_playing(&mut self, _sound: SfxHandle) -> bool {
        unreachable!()
    }
    fn set_sound_effect(&mut self, _sound: SfxHandle, _effect: i32) {
        unreachable!()
    }
    fn set_sound_release_policy(&mut self, _sound: SfxHandle, _policy: i32) {
        unreachable!()
    }
    fn play_sound(&mut self, _sound: SfxHandle) {
        unreachable!()
    }
    fn shake_camera_at(&mut self, _axis: ShakeAxis, _amplitude: f32, _decay: f32, _at: &Vec3) {
        unreachable!()
    }
    fn play_animation_once(&mut self, _player: PlayerSlot, _animation: i32, _duration: f32) {
        unreachable!()
    }
    fn animation_stopped(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn play_step_sound(&mut self, _player: PlayerSlot, _second_list: bool) {
        unreachable!()
    }
    fn rumble(&mut self, _player: PlayerSlot, _request: RumbleRequest) {
        unreachable!()
    }
    fn set_modes(
        &mut self,
        _player: PlayerSlot,
        _animation: PlayerAnimUpdateMode,
        _yaw: YawUpdateMode,
        _turn: TurnMode,
        _physics: PlayerPhysicsMode,
    ) {
        unreachable!()
    }
    fn force_camera(&mut self, _player: PlayerSlot, _camera: u8) {
        unreachable!()
    }
    fn clear_forced_camera(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn set_flying_camera(&mut self, _player: PlayerSlot, _distance: f32, _limit: f32, _speed: f32) {
        unreachable!()
    }
    fn disable_marker_collision(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn enable_marker_collision(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn set_state(&mut self, _player: PlayerSlot, _state: PlayerStateId) {
        unreachable!()
    }
    fn ability_learned(&mut self, _ability: i32) -> bool {
        unreachable!()
    }
    fn set_first_person(&mut self, _player: PlayerSlot, _mode: FirstPersonMode) {
        unreachable!()
    }
}

impl StingServices for TestWorld {
    fn defer_call(&mut self, _hook: DeferredHook<Self>, _player: PlayerSlot) {
        unreachable!()
    }
    fn player_position(&mut self, _player: PlayerSlot) -> Vec3 {
        unreachable!()
    }
    fn play_sting_sound(&mut self, _position: &Vec3) {
        unreachable!()
    }
    fn muzzle_bone(&mut self, _player: PlayerSlot, _bone: i32) -> Vec3 {
        unreachable!()
    }
    fn model_shown_in_own_view(&mut self, _player: PlayerSlot) -> i32 {
        unreachable!()
    }
    fn is_stable(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn pitch_of(&mut self, _player: PlayerSlot) -> f32 {
        unreachable!()
    }
    fn yaw_of(&mut self, _player: PlayerSlot) -> f32 {
        unreachable!()
    }
    fn anchor_position(&mut self, _player: PlayerSlot, _anchor: AnchorId) -> Vec3 {
        unreachable!()
    }
    fn shot_ray(&mut self, _player: PlayerSlot) -> (Vec3, Vec3) {
        unreachable!()
    }
    fn pulse_egg_cursor(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn create_puff(&mut self, _position: &Vec3, _script: ParticleScriptRef) {
        unreachable!()
    }
    fn launch_stinger(
        &mut self,
        _muzzle: &Vec3,
        _origin: &Vec3,
        _direction: &Vec3,
        _range: f32,
        _slot: PlayerSlot,
    ) {
        unreachable!()
    }
}

impl BuzzServices for TestWorld {
    fn allocate_source(&mut self) -> SourceId {
        unreachable!()
    }
    fn set_source_sound(&mut self, _source: SourceId, _sound: i32) {
        unreachable!()
    }
    fn set_source_release_policy(&mut self, _source: SourceId, _policy: i32) {
        unreachable!()
    }
    fn set_source_pitch(&mut self, _source: SourceId, _pitch: f32) {
        unreachable!()
    }
    fn set_source_volume(&mut self, _source: SourceId, _volume: u32) {
        unreachable!()
    }
    fn play_source(&mut self, _source: SourceId) {
        unreachable!()
    }
    fn finish_source(&mut self, _source: SourceId) {
        unreachable!()
    }
    fn frame_delta(&mut self) -> f32 {
        unreachable!()
    }
}

impl MovementDataAccess for TestWorld {
    fn movement_data(&self) -> &MovementData {
        unreachable!()
    }
}

impl BeeServices for TestWorld {
    fn play_voice(&mut self, _player: PlayerSlot, _sound: i32, _pitch: f32) {
        unreachable!()
    }
    fn play_voice_with_volume(
        &mut self,
        _player: PlayerSlot,
        _sound: i32,
        _pitch: f32,
        _volume: i32,
    ) {
        unreachable!()
    }
    fn step_at_frame(&mut self, _player: PlayerSlot, _frame: f32, _kind: i8) {
        unreachable!()
    }
    fn state_from_flags(&mut self, _player: PlayerSlot, _state: PlayerStateId) -> PlayerStateId {
        unreachable!()
    }
    fn play_random_cry(&mut self, _player: PlayerSlot, _pitch: f32) {
        unreachable!()
    }
    fn play_death_music(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn map_has(&mut self, _options: MapOptions) -> bool {
        unreachable!()
    }
    fn announce_death(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn start_death_camera(&mut self, _player: PlayerSlot, _distance: f32) {
        unreachable!()
    }
    fn finish_death(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn send_to_actor_id(&mut self, _actor_id: i32, _message: i32, _argument: i32) {
        unreachable!()
    }
    fn set_first_person_ride(&mut self, _player: PlayerSlot, _on: bool) {
        unreachable!()
    }
    fn button_held(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        unreachable!()
    }
    fn drone_mode(&mut self, _player: PlayerSlot) -> DroneMode {
        unreachable!()
    }
    fn set_first_person_eggs_blocked(&mut self, _player: PlayerSlot, _blocked: u8) {
        unreachable!()
    }
    fn boost_animation_duration(&mut self, _level: i32) -> f32 {
        unreachable!()
    }
    fn boost_pitch_bonus(&mut self, _level: i32) -> f32 {
        unreachable!()
    }
}

type Hook = StateHook<TestWorld>;

/// Whether the getter hands out `exit`, `enter`, `update` and `interrupt` for its four scripts.
fn names_the_four(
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
        let hook = getter(script).expect("the getter names a hook for every script");
        assert!(std::ptr::fn_addr_eq(hook, expected));
    }
}

/// Whether the two hooks are different functions (a swapped table would fail the checks above).
fn differ(a: Hook, b: Hook) {
    assert!(!std::ptr::fn_addr_eq(a, b));
}

#[test]
fn idle_table_names_its_four_hooks() {
    names_the_four(
        ground::idle_hook::<TestWorld>,
        ground::idle_exit::<TestWorld> as Hook,
        ground::idle_enter::<TestWorld> as Hook,
        ground::idle_update::<TestWorld> as Hook,
        answer_hook::<TestWorld> as Hook,
    );
    differ(
        ground::idle_exit::<TestWorld> as Hook,
        ground::idle_enter::<TestWorld> as Hook,
    );
    differ(
        ground::idle_enter::<TestWorld> as Hook,
        ground::idle_update::<TestWorld> as Hook,
    );
}

#[test]
fn walk_table_names_its_four_hooks() {
    names_the_four(
        ground::walk_hook::<TestWorld>,
        ground::walk_exit::<TestWorld> as Hook,
        ground::walk_enter::<TestWorld> as Hook,
        ground::walk_update::<TestWorld> as Hook,
        answer_hook::<TestWorld> as Hook,
    );
    differ(
        ground::walk_exit::<TestWorld> as Hook,
        ground::walk_enter::<TestWorld> as Hook,
    );
    differ(
        ground::walk_enter::<TestWorld> as Hook,
        ground::walk_update::<TestWorld> as Hook,
    );
}

#[test]
fn jump_table_names_its_four_hooks() {
    names_the_four(
        ground::jump_hook::<TestWorld>,
        ground::jump_exit::<TestWorld> as Hook,
        ground::jump_enter::<TestWorld> as Hook,
        ground::jump_update::<TestWorld> as Hook,
        answer_hook::<TestWorld> as Hook,
    );
    differ(
        ground::jump_exit::<TestWorld> as Hook,
        ground::jump_enter::<TestWorld> as Hook,
    );
    differ(
        ground::jump_enter::<TestWorld> as Hook,
        ground::jump_update::<TestWorld> as Hook,
    );
}

#[test]
fn fall_table_names_its_four_hooks() {
    names_the_four(
        ground::fall_hook::<TestWorld>,
        ground::fall_exit::<TestWorld> as Hook,
        ground::fall_enter::<TestWorld> as Hook,
        ground::fall_update::<TestWorld> as Hook,
        answer_hook::<TestWorld> as Hook,
    );
    differ(
        ground::fall_exit::<TestWorld> as Hook,
        ground::fall_enter::<TestWorld> as Hook,
    );
    differ(
        ground::fall_enter::<TestWorld> as Hook,
        ground::fall_update::<TestWorld> as Hook,
    );
}

#[test]
fn ow_table_names_its_four_hooks() {
    names_the_four(
        ground::ow_hook::<TestWorld>,
        ground::ow_exit::<TestWorld> as Hook,
        ground::ow_enter::<TestWorld> as Hook,
        ground::ow_update::<TestWorld> as Hook,
        answer_interrupt_later_hook::<TestWorld> as Hook,
    );
    differ(
        ground::ow_exit::<TestWorld> as Hook,
        ground::ow_enter::<TestWorld> as Hook,
    );
    differ(
        ground::ow_enter::<TestWorld> as Hook,
        ground::ow_update::<TestWorld> as Hook,
    );
}

#[test]
fn bump_table_names_its_four_hooks() {
    names_the_four(
        ground::bump_hook::<TestWorld>,
        ground::ow_exit::<TestWorld> as Hook,
        ground::bump_enter::<TestWorld> as Hook,
        ground::ow_update::<TestWorld> as Hook,
        answer_interrupt_later_hook::<TestWorld> as Hook,
    );
    differ(
        ground::ow_exit::<TestWorld> as Hook,
        ground::bump_enter::<TestWorld> as Hook,
    );
    differ(
        ground::bump_enter::<TestWorld> as Hook,
        ground::ow_update::<TestWorld> as Hook,
    );
}

#[test]
fn die_table_names_its_four_hooks() {
    names_the_four(
        ground::die_hook::<TestWorld>,
        ground::die_exit::<TestWorld> as Hook,
        ground::die_enter::<TestWorld> as Hook,
        ground::die_update::<TestWorld> as Hook,
        ground::die_interrupt::<TestWorld> as Hook,
    );
    differ(
        ground::die_exit::<TestWorld> as Hook,
        ground::die_enter::<TestWorld> as Hook,
    );
    differ(
        ground::die_enter::<TestWorld> as Hook,
        ground::die_update::<TestWorld> as Hook,
    );
}

#[test]
fn rest_table_names_its_four_hooks() {
    names_the_four(
        ground::rest_hook::<TestWorld>,
        ground::rest_exit::<TestWorld> as Hook,
        ground::rest_enter::<TestWorld> as Hook,
        ground::rest_update::<TestWorld> as Hook,
        answer_hook::<TestWorld> as Hook,
    );
    differ(
        ground::rest_exit::<TestWorld> as Hook,
        ground::rest_enter::<TestWorld> as Hook,
    );
    differ(
        ground::rest_enter::<TestWorld> as Hook,
        ground::rest_update::<TestWorld> as Hook,
    );
}

#[test]
fn bee_drone_table_names_its_four_hooks() {
    names_the_four(
        ground::bee_drone_hook::<TestWorld>,
        ground::bee_drone_exit::<TestWorld> as Hook,
        ground::bee_drone_enter::<TestWorld> as Hook,
        ground::bee_drone_update::<TestWorld> as Hook,
        drone_interrupt_hook::<TestWorld> as Hook,
    );
    differ(
        ground::bee_drone_exit::<TestWorld> as Hook,
        ground::bee_drone_enter::<TestWorld> as Hook,
    );
    differ(
        ground::bee_drone_enter::<TestWorld> as Hook,
        ground::bee_drone_update::<TestWorld> as Hook,
    );
}

#[test]
fn take_off_table_names_its_four_hooks() {
    names_the_four(
        fly::take_off_hook::<TestWorld>,
        fly::take_off_exit::<TestWorld> as Hook,
        fly::take_off_enter::<TestWorld> as Hook,
        fly::take_off_update::<TestWorld> as Hook,
        answer_hook::<TestWorld> as Hook,
    );
    differ(
        fly::take_off_exit::<TestWorld> as Hook,
        fly::take_off_enter::<TestWorld> as Hook,
    );
    differ(
        fly::take_off_enter::<TestWorld> as Hook,
        fly::take_off_update::<TestWorld> as Hook,
    );
}

#[test]
fn fly_table_names_its_four_hooks() {
    names_the_four(
        fly::fly_hook::<TestWorld>,
        fly::fly_exit::<TestWorld> as Hook,
        fly::fly_enter::<TestWorld> as Hook,
        fly::fly_update::<TestWorld> as Hook,
        fly::fly_interrupt::<TestWorld> as Hook,
    );
    differ(
        fly::fly_exit::<TestWorld> as Hook,
        fly::fly_enter::<TestWorld> as Hook,
    );
    differ(
        fly::fly_enter::<TestWorld> as Hook,
        fly::fly_update::<TestWorld> as Hook,
    );
}

#[test]
fn fly_rest_table_names_its_four_hooks() {
    names_the_four(
        fly::fly_rest_hook::<TestWorld>,
        fly::fly_rest_exit::<TestWorld> as Hook,
        fly::fly_rest_enter::<TestWorld> as Hook,
        fly::fly_rest_update::<TestWorld> as Hook,
        answer_hook::<TestWorld> as Hook,
    );
    differ(
        fly::fly_rest_exit::<TestWorld> as Hook,
        fly::fly_rest_enter::<TestWorld> as Hook,
    );
    differ(
        fly::fly_rest_enter::<TestWorld> as Hook,
        fly::fly_rest_update::<TestWorld> as Hook,
    );
}

#[test]
fn fly_ow_table_names_its_four_hooks() {
    names_the_four(
        fly::fly_ow_hook::<TestWorld>,
        fly::fly_ow_exit::<TestWorld> as Hook,
        fly::fly_ow_enter::<TestWorld> as Hook,
        fly::fly_ow_update::<TestWorld> as Hook,
        answer_interrupt_later_hook::<TestWorld> as Hook,
    );
    differ(
        fly::fly_ow_exit::<TestWorld> as Hook,
        fly::fly_ow_enter::<TestWorld> as Hook,
    );
    differ(
        fly::fly_ow_enter::<TestWorld> as Hook,
        fly::fly_ow_update::<TestWorld> as Hook,
    );
}

#[test]
fn fly_bonk_table_names_its_four_hooks() {
    names_the_four(
        fly::fly_bonk_hook::<TestWorld>,
        fly::fly_bonk_exit::<TestWorld> as Hook,
        fly::fly_bonk_enter::<TestWorld> as Hook,
        fly::fly_bonk_update::<TestWorld> as Hook,
        answer_interrupt_later_hook::<TestWorld> as Hook,
    );
    differ(
        fly::fly_bonk_exit::<TestWorld> as Hook,
        fly::fly_bonk_enter::<TestWorld> as Hook,
    );
    differ(
        fly::fly_bonk_enter::<TestWorld> as Hook,
        fly::fly_bonk_update::<TestWorld> as Hook,
    );
}

#[test]
fn the_answer_hook_asks_for_the_default_answer_of_its_player() {
    let mut world = TestWorld {
        players: Players::new(),
        answered: Vec::new(),
    };
    answer_hook(&mut world, PlayerSlot(3));
    assert_eq!(world.answered, [PlayerSlot(3)]);
}

impl crate::actors::player::states::kazooie::rest_stubs::UnreachableRestWorld for TestWorld {}
