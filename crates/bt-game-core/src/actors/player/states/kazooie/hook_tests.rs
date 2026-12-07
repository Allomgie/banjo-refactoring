//! Unit tests of the state tables of the unit's eight modules: every getter hands out the four hooks
//! the original's table names, in the order exit, enter, update, interrupt. The world is a stand-in
//! whose services are never called (the tests only compare function pointers). Generated from the
//! traits' signatures by the worker's `scripts/gen_hook_tests.py`.

#![allow(unused_imports, clippy::too_many_lines)]

use super::claw_clamber_boots::*;
use super::die::{
    KazooieMovesBounds, KazooieMovesServices, kazooie_die_enter, kazooie_die_exit,
    kazooie_die_hook, kazooie_die_update,
};
use super::hatch::*;
use super::leg_spring::*;
use super::ow::*;
use super::shock_jump::*;
use super::springy_step_shoes::*;
use super::wing_whack::*;
use super::*;
use crate::actors::player::{Player, Players, PlayersState};
use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    StateTraits, StepTimerId, TurnMode, YawUpdateMode,
};
use crate::subsystems::camera::CameraRef;
use bt_audio::sfx::{ListenerMode, ReleasePolicy, SourceId};
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::scalar::max_f32;
use bt_core::math::vec3::Vec3;
use bt_render::animation::controller::PlaybackType;
use bt_render::particles::manager::EmitterId;

/// A world whose services are never called (it is only a type to name the getters with).
#[allow(dead_code)]
#[derive(Default)]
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

impl PlayersState for TestWorld {
    fn players(&self) -> &Players<Self> {
        &self.players
    }
    fn players_mut(&mut self) -> &mut Players<Self> {
        &mut self.players
    }
}

impl KazooieTablesWorld for TestWorld {
    fn kazooie_tables(&self) -> &KazooieTables {
        unreachable!()
    }
}

impl KazooieMovesWorld for TestWorld {
    fn claw_clamber_interrupt(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn shock_sparks(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
}

impl KazooieServices for TestWorld {
    fn enter_shoes_state(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn leave_shoes_state(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn set_shoes(&mut self, _player: PlayerSlot, _mode: ShoesMode) {
        unreachable!()
    }
    fn turbo_dust(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn left_foot_puff(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn right_foot_puff(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn step_at_frame(&mut self, _player: PlayerSlot, _frame: f32, _kind: i8) {
        unreachable!()
    }
    fn step_variant_at_frame(&mut self, _player: PlayerSlot, _frame: f32, _kind: i8) {
        unreachable!()
    }
    fn puff_at(&mut self, _player: PlayerSlot, _yaw: f32, _speed: f32) {
        unreachable!()
    }
    fn puff_alternating(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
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
    fn stop_voice(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn refresh_footsteps(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn state_from_flags(&mut self, _player: PlayerSlot, _state: PlayerStateId) -> PlayerStateId {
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
    fn set_wading_floor(&mut self, _player: PlayerSlot, _value: u8) {
        unreachable!()
    }
    fn set_state(&mut self, _player: PlayerSlot, _state: PlayerStateId) {
        unreachable!()
    }
    fn drone_state(&mut self, _player: PlayerSlot, _request: DroneRequest<'_>) -> PlayerStateId {
        unreachable!()
    }
    fn yaw_to_view(&mut self, _player: PlayerSlot) -> f32 {
        unreachable!()
    }
    fn cancel_held_jiggy_dance(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn will_take_fall_damage(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn ready_for_duo(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn take_off_shoes_and_swap(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn reset_gravity(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn disable_marker_collision(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn enable_marker_collision(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn ability_learned(&mut self, _ability: AbilityId) -> bool {
        unreachable!()
    }
    fn use_ability(&mut self, _ability: AbilityId) {
        unreachable!()
    }
    fn move_ready(&mut self, _player: PlayerSlot, _which: MoveCheck) -> bool {
        unreachable!()
    }
    fn is_dragon_kazooie(&mut self) -> bool {
        unreachable!()
    }
    fn button_held(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        unreachable!()
    }
    fn button_pressed(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        unreachable!()
    }
    fn button_released(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        unreachable!()
    }
    fn wants(&mut self, _player: PlayerSlot, _intent: Intent) -> bool {
        unreachable!()
    }
    fn stick_angle_in_view(&mut self, _player: PlayerSlot) -> f32 {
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
    fn enter_rest(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn leave_rest(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn update_rest(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn state_after_rest(&mut self, _player: PlayerSlot) -> PlayerStateId {
        unreachable!()
    }
    fn answer_interrupt(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn answer_interrupt_carrying(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn start_blink_sequence(&mut self, _player: PlayerSlot, _sequence: BlinkSequence) {
        unreachable!()
    }
    fn stop_blink_sequence(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn open_eyes(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn is_stable(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn in_water(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn about_to_land(&mut self, _player: PlayerSlot, _max_height: i32) -> bool {
        unreachable!()
    }
    fn is_falling_far(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn sliding_on_steep(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn align_to_floor_scaled(&mut self, _player: PlayerSlot, _reversed: bool, _scale: f32) {
        unreachable!()
    }
    fn animation_settings(&mut self) -> AnimationSettings {
        unreachable!()
    }
    fn frame_delta(&mut self) -> f32 {
        unreachable!()
    }
}

impl KazooieMovesServices for TestWorld {
    fn puff_low(&mut self, _player: PlayerSlot, _yaw: f32, _speed: f32) {
        unreachable!()
    }
    fn puff_cycle(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn trigger_death(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn announce_death(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn answer_death_interrupt(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn answer_interrupt_later(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn set_death_terminal_velocity(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn play_random_cry(&mut self, _player: PlayerSlot, _pitch: f32) {
        unreachable!()
    }
    fn play_death_cry_low(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn play_step_sound(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn rumble(&mut self, _player: PlayerSlot, _request: RumbleRequest) {
        unreachable!()
    }
    fn set_state_camera(&mut self, _player: PlayerSlot, _mode: i32) {
        unreachable!()
    }
    fn clear_forced_camera(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn dynamic_camera_of(&mut self, _player: PlayerSlot) -> Option<CameraRef> {
        unreachable!()
    }
    fn set_death_camera_height(&mut self, _camera: Option<CameraRef>, _height: f32) {
        unreachable!()
    }
    fn play_death_music(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn close_eyes(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn align_to_floor(&mut self, _player: PlayerSlot, _reversed: bool) {
        unreachable!()
    }
    fn reset_terminal_velocity(&mut self, _player: PlayerSlot) {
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
    fn play_voice_random(
        &mut self,
        _player: PlayerSlot,
        _sound: i32,
        _pitch: (f32, f32),
        _volume: (i32, i32),
    ) {
        unreachable!()
    }
    fn send_to_marker(&mut self, _marker: MarkerId, _message: Message, _argument: i32) -> i32 {
        unreachable!()
    }
    fn start_track(&mut self, _track: i32) {
        unreachable!()
    }
    fn locked_player_state(&mut self, _player: PlayerSlot) -> PlayerStateId {
        unreachable!()
    }
    fn play_sound_plain(&mut self, _player: PlayerSlot, _sound: i32, _pitch: f32) {
        unreachable!()
    }
    fn play_effect(&mut self, _player: PlayerSlot, _sound: i32, _pitch: f32) {
        unreachable!()
    }
    fn model_point(&mut self, _player: PlayerSlot) -> Vec3 {
        unreachable!()
    }
    fn spawn_shock_sparks(&mut self, _point: &Vec3) {
        unreachable!()
    }
    fn frame_number(&mut self) -> i32 {
        unreachable!()
    }
    fn allocate_source(&mut self) -> SourceId {
        unreachable!()
    }
    fn set_listener_mode(&mut self, _source: SourceId, _mode: ListenerMode) {
        unreachable!()
    }
    fn reinitialize_source(&mut self, _source: SourceId) {
        unreachable!()
    }
    fn set_release_policy(&mut self, _source: SourceId, _policy: ReleasePolicy) {
        unreachable!()
    }
    fn set_source_sound(&mut self, _source: SourceId, _sound: i32) {
        unreachable!()
    }
    fn set_pitch_sweep(&mut self, _source: SourceId, _pitch: f32, _limit: f32, _speed: f32) {
        unreachable!()
    }
    fn play_source(&mut self, _source: SourceId) {
        unreachable!()
    }
    fn finish_source(&mut self, _source: SourceId) {
        unreachable!()
    }
    fn start_knockback(&mut self, _player: PlayerSlot, _mode: i32) {
        unreachable!()
    }
    fn end_knockback(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn play_knockback_animation_with(
        &mut self,
        _player: PlayerSlot,
        _animation: i32,
        _range_end: f32,
        _duration: f32,
        _landing_duration: f32,
    ) {
        unreachable!()
    }
    fn knocked_into_air(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn knockback_done(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn spring_puff_small(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn spring_puff_large(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn near_path_start(&mut self, _player: PlayerSlot, _radius: f32) -> bool {
        unreachable!()
    }
    fn enter_wall_walk(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn leave_wall_walk(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn update_wall_walk(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn attach_to_clamber(&mut self, _player: PlayerSlot, _from: &Vec3) -> bool {
        unreachable!()
    }
    fn clamber_exit_point(&mut self, _player: PlayerSlot) -> Vec3 {
        unreachable!()
    }
    fn state_has(
        &mut self,
        _player: PlayerSlot,
        _state: PlayerStateId,
        _traits: StateTraits,
    ) -> bool {
        unreachable!()
    }
    fn force_camera(&mut self, _player: PlayerSlot, _mode: u8) {
        unreachable!()
    }
    fn slot_emitter(&mut self, _slot: i32) -> EmitterId {
        unreachable!()
    }
    fn set_initial_rotation(&mut self, _emitter: EmitterId, _x: i16, _y: i16, _z: i16) {
        unreachable!()
    }
    fn set_emitter_asset(&mut self, _emitter: EmitterId, _asset: u16) {
        unreachable!()
    }
    fn run_wing_trail_script(&mut self, _emitter: EmitterId, _point: &Vec3) {
        unreachable!()
    }
    fn bone_position(&mut self, _player: PlayerSlot, _bone: i32) -> Vec3 {
        unreachable!()
    }
    fn wing_whack_speed(&mut self, _time: f32) -> f32 {
        unreachable!()
    }
}

type Hook = StateHook<TestWorld>;

/// Whether the getter hands out `exit`, `enter`, `update` and `interrupt` for its four scripts.
fn names_the_four(
    getter: fn(StateScript) -> Hook,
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
        assert!(std::ptr::fn_addr_eq(getter(script), expected));
    }
}

/// Whether the two hooks are different functions (a swapped table would fail the checks above).
fn differ(a: Hook, b: Hook) {
    assert!(!std::ptr::fn_addr_eq(a, b));
}

#[test]
fn die_table_names_its_four_hooks() {
    names_the_four(
        kazooie_die_hook::<TestWorld>,
        kazooie_die_exit::<TestWorld> as Hook,
        kazooie_die_enter::<TestWorld> as Hook,
        kazooie_die_update::<TestWorld> as Hook,
        <TestWorld as KazooieMovesServices>::answer_death_interrupt as Hook,
    );
    differ(
        kazooie_die_exit::<TestWorld> as Hook,
        kazooie_die_enter::<TestWorld> as Hook,
    );
    differ(
        kazooie_die_enter::<TestWorld> as Hook,
        kazooie_die_update::<TestWorld> as Hook,
    );
}

#[test]
fn leg_spring_table_names_its_four_hooks() {
    names_the_four(
        kazooie_leg_spring_hook::<TestWorld>,
        kazooie_leg_spring_exit::<TestWorld> as Hook,
        kazooie_leg_spring_enter::<TestWorld> as Hook,
        kazooie_leg_spring_update::<TestWorld> as Hook,
        kazooie_interrupt::<TestWorld> as Hook,
    );
    differ(
        kazooie_leg_spring_exit::<TestWorld> as Hook,
        kazooie_leg_spring_enter::<TestWorld> as Hook,
    );
    differ(
        kazooie_leg_spring_enter::<TestWorld> as Hook,
        kazooie_leg_spring_update::<TestWorld> as Hook,
    );
}

#[test]
fn hatch_table_names_its_four_hooks() {
    names_the_four(
        kazooie_hatch_hook::<TestWorld>,
        kazooie_hatch_exit::<TestWorld> as Hook,
        kazooie_hatch_enter::<TestWorld> as Hook,
        kazooie_hatch_update::<TestWorld> as Hook,
        kazooie_hatch_interrupt::<TestWorld> as Hook,
    );
    differ(
        kazooie_hatch_exit::<TestWorld> as Hook,
        kazooie_hatch_enter::<TestWorld> as Hook,
    );
    differ(
        kazooie_hatch_enter::<TestWorld> as Hook,
        kazooie_hatch_update::<TestWorld> as Hook,
    );
}

#[test]
fn shock_bounce_table_names_its_four_hooks() {
    names_the_four(
        kazooie_shock_bounce_hook::<TestWorld>,
        kazooie_shock_bounce_exit::<TestWorld> as Hook,
        kazooie_shock_bounce_enter::<TestWorld> as Hook,
        kazooie_shock_bounce_update::<TestWorld> as Hook,
        kazooie_interrupt::<TestWorld> as Hook,
    );
    differ(
        kazooie_shock_bounce_exit::<TestWorld> as Hook,
        kazooie_shock_bounce_enter::<TestWorld> as Hook,
    );
    differ(
        kazooie_shock_bounce_enter::<TestWorld> as Hook,
        kazooie_shock_bounce_update::<TestWorld> as Hook,
    );
}

#[test]
fn shock_jump_table_names_its_four_hooks() {
    names_the_four(
        kazooie_shock_jump_hook::<TestWorld>,
        kazooie_shock_jump_exit::<TestWorld> as Hook,
        kazooie_shock_jump_enter::<TestWorld> as Hook,
        kazooie_shock_jump_update::<TestWorld> as Hook,
        kazooie_interrupt::<TestWorld> as Hook,
    );
    differ(
        kazooie_shock_jump_exit::<TestWorld> as Hook,
        kazooie_shock_jump_enter::<TestWorld> as Hook,
    );
    differ(
        kazooie_shock_jump_enter::<TestWorld> as Hook,
        kazooie_shock_jump_update::<TestWorld> as Hook,
    );
}

#[test]
fn ow_table_names_its_four_hooks() {
    names_the_four(
        kazooie_ow_hook::<TestWorld>,
        kazooie_ow_exit::<TestWorld> as Hook,
        kazooie_ow_enter::<TestWorld> as Hook,
        kazooie_ow_update::<TestWorld> as Hook,
        <TestWorld as KazooieMovesServices>::answer_interrupt_later as Hook,
    );
    differ(
        kazooie_ow_exit::<TestWorld> as Hook,
        kazooie_ow_enter::<TestWorld> as Hook,
    );
    differ(
        kazooie_ow_enter::<TestWorld> as Hook,
        kazooie_ow_update::<TestWorld> as Hook,
    );
}

#[test]
fn ow_heavy_table_names_its_four_hooks() {
    names_the_four(
        kazooie_ow_heavy_hook::<TestWorld>,
        kazooie_ow_exit::<TestWorld> as Hook,
        kazooie_ow_heavy_enter::<TestWorld> as Hook,
        kazooie_ow_update::<TestWorld> as Hook,
        <TestWorld as KazooieMovesServices>::answer_interrupt_later as Hook,
    );
    differ(
        kazooie_ow_exit::<TestWorld> as Hook,
        kazooie_ow_heavy_enter::<TestWorld> as Hook,
    );
    differ(
        kazooie_ow_heavy_enter::<TestWorld> as Hook,
        kazooie_ow_update::<TestWorld> as Hook,
    );
}

#[test]
fn springy_jump_table_names_its_four_hooks() {
    names_the_four(
        kazooie_springy_jump_hook::<TestWorld>,
        kazooie_springy_jump_exit::<TestWorld> as Hook,
        kazooie_springy_jump_enter::<TestWorld> as Hook,
        kazooie_springy_jump_update::<TestWorld> as Hook,
        kazooie_interrupt::<TestWorld> as Hook,
    );
    differ(
        kazooie_springy_jump_exit::<TestWorld> as Hook,
        kazooie_springy_jump_enter::<TestWorld> as Hook,
    );
    differ(
        kazooie_springy_jump_enter::<TestWorld> as Hook,
        kazooie_springy_jump_update::<TestWorld> as Hook,
    );
}

#[test]
fn clamber_walk_table_names_its_four_hooks() {
    names_the_four(
        kazooie_clamber_walk_hook::<TestWorld>,
        kazooie_clamber_exit::<TestWorld> as Hook,
        kazooie_clamber_walk_enter::<TestWorld> as Hook,
        kazooie_clamber_walk_update::<TestWorld> as Hook,
        claw_clamber_interrupt::<TestWorld> as Hook,
    );
    differ(
        kazooie_clamber_exit::<TestWorld> as Hook,
        kazooie_clamber_walk_enter::<TestWorld> as Hook,
    );
    differ(
        kazooie_clamber_walk_enter::<TestWorld> as Hook,
        kazooie_clamber_walk_update::<TestWorld> as Hook,
    );
}

#[test]
fn clamber_idle_table_names_its_four_hooks() {
    names_the_four(
        kazooie_clamber_idle_hook::<TestWorld>,
        kazooie_clamber_exit::<TestWorld> as Hook,
        kazooie_clamber_idle_enter::<TestWorld> as Hook,
        kazooie_clamber_idle_update::<TestWorld> as Hook,
        claw_clamber_interrupt::<TestWorld> as Hook,
    );
    differ(
        kazooie_clamber_exit::<TestWorld> as Hook,
        kazooie_clamber_idle_enter::<TestWorld> as Hook,
    );
    differ(
        kazooie_clamber_idle_enter::<TestWorld> as Hook,
        kazooie_clamber_idle_update::<TestWorld> as Hook,
    );
}

#[test]
fn air_wing_whack_table_names_its_four_hooks() {
    names_the_four(
        kazooie_air_wing_whack_hook::<TestWorld>,
        kazooie_air_wing_whack_exit::<TestWorld> as Hook,
        kazooie_air_wing_whack_enter::<TestWorld> as Hook,
        kazooie_air_wing_whack_update::<TestWorld> as Hook,
        kazooie_interrupt::<TestWorld> as Hook,
    );
    differ(
        kazooie_air_wing_whack_exit::<TestWorld> as Hook,
        kazooie_air_wing_whack_enter::<TestWorld> as Hook,
    );
    differ(
        kazooie_air_wing_whack_enter::<TestWorld> as Hook,
        kazooie_air_wing_whack_update::<TestWorld> as Hook,
    );
}

#[test]
fn wing_whack_table_names_its_four_hooks() {
    names_the_four(
        kazooie_wing_whack_hook::<TestWorld>,
        kazooie_wing_whack_exit::<TestWorld> as Hook,
        kazooie_wing_whack_enter::<TestWorld> as Hook,
        kazooie_wing_whack_update::<TestWorld> as Hook,
        kazooie_interrupt::<TestWorld> as Hook,
    );
    differ(
        kazooie_wing_whack_exit::<TestWorld> as Hook,
        kazooie_wing_whack_enter::<TestWorld> as Hook,
    );
    differ(
        kazooie_wing_whack_enter::<TestWorld> as Hook,
        kazooie_wing_whack_update::<TestWorld> as Hook,
    );
}
