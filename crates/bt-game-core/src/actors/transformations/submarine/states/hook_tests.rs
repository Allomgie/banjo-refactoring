//! Unit tests of the submarine's state tables: every getter hands out the four hooks the original's
//! table names, in the order exit, enter, update, interrupt. The world is a stand-in whose services
//! are never called (the tests only compare function pointers). Generated from the traits'
//! signatures by the worker's `scripts/gen_hook_tests.py` (as the bee's).

#![allow(unused_imports, clippy::too_many_lines)]

use super::*;
use crate::actors::framework::deferred::DeferredHook;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{
    BoneOverridesRef, EmitterSetting, EngineWorld, ParticleScriptRef, SoundScriptRef,
};
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    AnchorId, FirstPersonMode, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    Players, PlayersState, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::detonator::states::{
    DetonatorEffects, DetonatorStates, DetonatorWorld, answer_interrupt_later_hook,
    drone_interrupt_hook,
};
use crate::actors::transformations::submarine::component::{SubmarineServices, TorpedoOwnerHook};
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
    fn answer_interrupt(&mut self, _player: PlayerSlot) {
        unreachable!()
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

#[allow(unused_variables)]
impl SubmarineServices for TestWorld {
    fn frame_delta(&mut self) -> f32 {
        unreachable!()
    }
    fn player_position(&mut self, player: PlayerSlot) -> Vec3 {
        unreachable!()
    }
    fn muzzle_bone(&mut self, player: PlayerSlot, bone: i32) -> Vec3 {
        unreachable!()
    }
    fn model_shown_in_own_view(&mut self, player: PlayerSlot) -> i32 {
        unreachable!()
    }
    fn anchor_position(&mut self, player: PlayerSlot, anchor: AnchorId) -> Vec3 {
        unreachable!()
    }
    fn pitch_of(&mut self, player: PlayerSlot) -> f32 {
        unreachable!()
    }
    fn yaw_of(&mut self, player: PlayerSlot) -> f32 {
        unreachable!()
    }
    fn shot_ray(&mut self, player: PlayerSlot) -> (Vec3, Vec3) {
        unreachable!()
    }
    fn pulse_egg_cursor(&mut self, player: PlayerSlot) {
        unreachable!()
    }
    fn water_height(&mut self, player: PlayerSlot) -> f32 {
        unreachable!()
    }
    fn spawn_torpedo(
        &mut self,
        muzzle: &Vec3,
        aim: &Vec3,
        velocity: &Vec3,
        owner: TorpedoOwnerHook<Self>,
        slot: i32,
        water_height: f32,
    ) -> MarkerId {
        unreachable!()
    }
    fn spawn_sonar_ping(&mut self, slot: i32) {
        unreachable!()
    }
    fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32 {
        unreachable!()
    }
    fn marker_position(&mut self, marker: MarkerId) -> Vec3 {
        unreachable!()
    }
    fn play_pooled_sound(&mut self, pool: i32, pan: i32, position: &Vec3, sound: SoundScriptRef) {
        unreachable!()
    }
    fn defer_call(&mut self, hook: DeferredHook<Self>, words: &[u32]) {
        unreachable!()
    }
    fn play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
        unreachable!()
    }
    fn start_source(&mut self, player: PlayerSlot, script: SoundScriptRef) -> SourceId {
        unreachable!()
    }
    fn finish_source(&mut self, source: SourceId) {
        unreachable!()
    }
    fn set_source_position(&mut self, source: SourceId, position: &Vec3) {
        unreachable!()
    }
    fn set_source_positional_flag(&mut self, source: SourceId, positional: i32) {
        unreachable!()
    }
    fn set_source_positional(&mut self, source: SourceId, positional: i32) {
        unreachable!()
    }
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32) {
        unreachable!()
    }
    fn play_source(&mut self, source: SourceId) {
        unreachable!()
    }
    fn bone_overrides(&mut self, player: PlayerSlot) -> Option<BoneOverridesRef> {
        unreachable!()
    }
    fn set_bone_override_weight(&mut self, overrides: BoneOverridesRef, weight: f32) {
        unreachable!()
    }
    fn rotate_bone(&mut self, overrides: BoneOverridesRef, bone: u8, weight: f32, angles: Vec3) {
        unreachable!()
    }
    fn clear_wobble(&mut self, player: PlayerSlot) {
        unreachable!()
    }
    fn stop_wobble(&mut self, player: PlayerSlot) {
        unreachable!()
    }
}

#[allow(unused_variables)]
impl SubmarineStateServices for TestWorld {
    fn debris_part(&mut self, index: usize) -> (i32, i32) {
        unreachable!()
    }
    fn size_factor(&mut self, player: PlayerSlot) -> f32 {
        unreachable!()
    }
    fn resting_state(&mut self, player: PlayerSlot) -> PlayerStateId {
        unreachable!()
    }
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: i32) {
        unreachable!()
    }
    fn skip_water_surfaces(&mut self, player: PlayerSlot, on: bool) {
        unreachable!()
    }
    fn set_offset_height(&mut self, player: PlayerSlot, height: f32) {
        unreachable!()
    }
    fn make_invulnerable(&mut self, player: PlayerSlot, time: f32) {
        unreachable!()
    }
    fn set_model_shown(&mut self, player: PlayerSlot, shown: bool) {
        unreachable!()
    }
    fn set_breath_mode(&mut self, player: PlayerSlot, mode: i32) {
        unreachable!()
    }
    fn set_first_person_ride(&mut self, player: PlayerSlot, on: bool) {
        unreachable!()
    }
    fn first_person_off_if_active(&mut self, player: PlayerSlot) {
        unreachable!()
    }
    fn bubble_trail_default(&mut self, player: PlayerSlot, speed: f32, wide: bool) {
        unreachable!()
    }
    fn button_held(&mut self, player: PlayerSlot, button: ControllerButton) -> bool {
        unreachable!()
    }
    fn map_is_arena(&mut self) -> bool {
        unreachable!()
    }
    fn set_hit_origin_position(&mut self, player: PlayerSlot) {
        unreachable!()
    }
    fn start_spin_out(
        &mut self,
        player: PlayerSlot,
        animation: i32,
        duration: f32,
        turns: i32,
        first_person: i32,
    ) {
        unreachable!()
    }
    fn end_spin_out(&mut self, player: PlayerSlot) {
        unreachable!()
    }
    fn spin_out_step(&mut self, player: PlayerSlot) -> i32 {
        unreachable!()
    }
    fn new_emitter(&mut self, kind: i32) -> EmitterId {
        unreachable!()
    }
    fn set_asset_type_from(&mut self, emitter: EmitterId, sprite: i32) {
        unreachable!()
    }
    fn set_initial_rotation(&mut self, emitter: EmitterId, x: i16, y: i16, z: i16) {
        unreachable!()
    }
    fn start_particle_script(
        &mut self,
        emitter: EmitterId,
        position: &Vec3,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId {
        unreachable!()
    }
    fn spawn_air_bubbles(
        &mut self,
        position: &Vec3,
        radius: f32,
        water_height: f32,
        scale: f32,
    ) -> EmitterId {
        unreachable!()
    }
    fn framework_call(&mut self, first: i32, second: i32, slot: i32) {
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

/// Whether the hooks are pairwise different functions (a swapped table would fail the checks above).
fn all_differ(hooks: [Hook; 4]) {
    for (i, a) in hooks.iter().enumerate() {
        for b in &hooks[i + 1..] {
            assert!(!std::ptr::fn_addr_eq(*a, *b));
        }
    }
}

macro_rules! table_test {
    ($name:ident, $getter:ident, $exit:ident, $enter:ident, $update:ident, $interrupt:expr) => {
        #[test]
        fn $name() {
            let exit = $exit::<TestWorld> as Hook;
            let enter = $enter::<TestWorld> as Hook;
            let update = $update::<TestWorld> as Hook;
            let interrupt = $interrupt as Hook;
            names_the_four($getter::<TestWorld>, exit, enter, update, interrupt);
            all_differ([exit, enter, update, interrupt]);
        }
    };
}

table_test!(
    death_table_names_its_four_hooks,
    death_hook,
    death_exit,
    death_enter,
    death_update,
    death_interrupt::<TestWorld>
);
table_test!(
    drone_table_names_its_four_hooks,
    drone_hook,
    drone_exit,
    drone_enter,
    drone_update,
    drone_interrupt_hook::<TestWorld>
);
table_test!(
    cruise_table_names_its_four_hooks,
    cruise_hook,
    stop_blinking_exit,
    cruise_enter,
    cruise_update,
    submarine_interrupt::<TestWorld>
);
table_test!(
    spin_out_table_names_its_four_hooks,
    spin_out_hook,
    spin_exit,
    spin_enter,
    spin_update,
    submarine_interrupt::<TestWorld>
);
table_test!(
    knocked_table_names_its_four_hooks,
    knocked_hook,
    spin_exit,
    spin_enter,
    spin_update,
    submarine_interrupt::<TestWorld>
);
table_test!(
    knockback_table_names_its_four_hooks,
    knockback_hook,
    knockback_exit,
    knockback_enter,
    knockback_update,
    submarine_interrupt::<TestWorld>
);
table_test!(
    rest_table_names_its_four_hooks,
    rest_hook,
    rest_exit,
    rest_enter,
    rest_update,
    submarine_interrupt::<TestWorld>
);
table_test!(
    idle_table_names_its_four_hooks,
    idle_hook,
    stop_blinking_exit,
    idle_enter,
    idle_update,
    submarine_interrupt::<TestWorld>
);
