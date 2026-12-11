//! Unit tests of the Stony's state tables: every getter hands out the four hooks the original's
//! table names, in the order exit, enter, update, interrupt. The world is a stand-in whose services
//! are never called (the tests only compare function pointers). Generated from the traits'
//! signatures by the worker's `scripts/gen_hook_tests.py` (as the submarine's).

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
use crate::subsystems::progress::GameFlag;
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
    /// How often the family's interrupt answer was asked for.
    answered: u32,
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
        self.answered += 1;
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
impl StonyServices for TestWorld {
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        unreachable!()
    }
    fn send_attach_event(&mut self, player: PlayerSlot, event: i32, a: i32, b: i32) {
        unreachable!()
    }
    fn skip_in_map_b8(&mut self, player: PlayerSlot, on: bool) {
        unreachable!()
    }
    fn button_just_released(&mut self, player: PlayerSlot, button: ControllerButton) -> bool {
        unreachable!()
    }
    fn button_state_frames(
        &mut self,
        player: PlayerSlot,
        button: ControllerButton,
        states_ago: i32,
    ) -> i32 {
        unreachable!()
    }
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
        unreachable!()
    }
    fn play_random_cry(&mut self, player: PlayerSlot, pitch: f32) {
        unreachable!()
    }
    fn refresh_footsteps(&mut self, player: PlayerSlot) {
        unreachable!()
    }
    fn step_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8) {
        unreachable!()
    }
    fn start_death(&mut self, player: PlayerSlot, speed: f32, height: f32, drop: f32) {
        unreachable!()
    }
    fn update_death(&mut self, player: PlayerSlot) {
        unreachable!()
    }
    fn leave_death(&mut self, player: PlayerSlot) {
        unreachable!()
    }
    fn start_spin_out(
        &mut self,
        player: PlayerSlot,
        animation: i32,
        duration: f32,
        mode: i32,
        option: i32,
    ) {
        unreachable!()
    }
    fn end_spin_out(&mut self, player: PlayerSlot) {
        unreachable!()
    }
    fn spin_out_step(&mut self, player: PlayerSlot) -> i32 {
        unreachable!()
    }
    fn set_dust_mode(&mut self, player: PlayerSlot, mode: i32) {
        unreachable!()
    }
    fn state_from_flags(&mut self, player: PlayerSlot, next: PlayerStateId) -> PlayerStateId {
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
    dash_table_names_its_four_hooks,
    dash_hook,
    dash_exit,
    dash_enter,
    dash_update,
    answer_interrupt_hook::<TestWorld>
);
table_test!(
    death_table_names_its_four_hooks,
    death_hook,
    death_exit,
    death_enter,
    death_update,
    death_interrupt_hook::<TestWorld>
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
    fall_table_names_its_four_hooks,
    fall_hook,
    fall_exit,
    fall_enter,
    fall_update,
    answer_interrupt_hook::<TestWorld>
);
table_test!(
    jump_table_names_its_four_hooks,
    jump_hook,
    jump_exit,
    jump_enter,
    jump_update,
    answer_interrupt_hook::<TestWorld>
);
table_test!(
    walk_table_names_its_four_hooks,
    walk_hook,
    walk_exit,
    walk_enter,
    walk_update,
    answer_interrupt_hook::<TestWorld>
);
table_test!(
    spin_out_table_names_its_four_hooks,
    spin_out_hook,
    spin_out_exit,
    spin_out_enter,
    spin_out_update,
    answer_interrupt_later_hook::<TestWorld>
);
table_test!(
    knockback_table_names_its_four_hooks,
    knockback_hook,
    knockback_exit,
    knockback_enter,
    knockback_update,
    answer_interrupt_hook::<TestWorld>
);
table_test!(
    rest_table_names_its_four_hooks,
    rest_hook,
    rest_exit,
    rest_enter,
    rest_update,
    answer_interrupt_hook::<TestWorld>
);
table_test!(
    kicked_table_names_its_four_hooks,
    kicked_hook,
    kicked_exit,
    kicked_enter,
    kicked_update,
    answer_interrupt_hook::<TestWorld>
);
table_test!(
    idle_table_names_its_four_hooks,
    idle_hook,
    idle_exit,
    idle_enter,
    idle_update,
    answer_interrupt_hook::<TestWorld>
);

#[test]
fn the_family_interrupt_asks_the_shared_answer_once() {
    let mut world = TestWorld {
        players: Players::new(),
        answered: 0,
    };
    answer_interrupt_hook(&mut world, PlayerSlot(0));
    assert_eq!(world.answered, 1);
}
