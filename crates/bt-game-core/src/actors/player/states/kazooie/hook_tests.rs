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
use super::ids::{IN_WATER, KAZOOIE_IDLE, KAZOOIE_JUMP};
use super::leg_spring::*;
use super::ow::*;
use super::shock_jump::*;
use super::springy_step_shoes::*;
use super::swim::{self as swim_states, KazooieSwimServices};
use super::talon_torpedo::*;
use super::wing_whack::*;
use super::*;
use crate::actors::framework::world::BoneOverridesRef;
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::abilities::talon_torpedo::TorpedoWorld;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::answers::HitOrigin;
use crate::actors::player::states::solo_tables::{SoloStateTables, SoloStateTablesWorld};
use crate::actors::player::{DuoState, FirstPersonMode, PartyMode};
use crate::actors::player::{InterruptId, InterruptReply, PlayersState as _};
use crate::actors::player::{Player, Players, PlayersState};
use bt_core::math::rng::Rng;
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
    log: Vec<String>,
    rng: Rng,
    banjo: Option<PlayerSlot>,
    banjo_at: Vec3,
    own_state: PlayerStateId,
    stable: bool,
    water: bool,
    time_left: f32,
    delta: f32,
    b_pressed: bool,
    masked: i32,
    clamped: bool,
    looks_on_land: bool,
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

impl SoloStateTablesWorld for TestWorld {
    fn solo_state_tables(&self) -> &SoloStateTables {
        static TABLES: std::sync::OnceLock<SoloStateTables> = std::sync::OnceLock::new();
        TABLES.get_or_init(SoloStateTables::default)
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
    fn set_state(&mut self, _player: PlayerSlot, state: PlayerStateId) {
        self.log.push(format!("set_state {}", state.0));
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
        self.b_pressed
    }
    fn button_released(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        unreachable!()
    }
    fn wants(&mut self, _player: PlayerSlot, _intent: Intent) -> bool {
        false
    }
    fn stick_angle_in_view(&mut self, _player: PlayerSlot) -> f32 {
        unreachable!()
    }
    fn drone_enter(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn drone_update(&mut self, _player: PlayerSlot) {
        self.log.push("drone_update".into());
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
        self.log.push("answer".into());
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
        self.stable
    }
    fn in_water(&mut self, _player: PlayerSlot) -> bool {
        self.water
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
    fn spawn_shock_sparks(&mut self, _point: &Vec3, _script: &[i32]) {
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
    fn run_wing_trail_script(&mut self, _emitter: EmitterId, _point: &Vec3, _script: &[i32]) {
        unreachable!()
    }
    fn bone_position(&mut self, _player: PlayerSlot, _bone: i32) -> Vec3 {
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

// ---- talon torpedo (s4/talon_torpedo) ----

impl TalonTorpedoServices for TestWorld {
    fn rng_mut(&mut self) -> &mut Rng {
        &mut self.rng
    }
    fn slot_of_transformation(&mut self, _transformation: i32) -> Option<PlayerSlot> {
        self.banjo
    }
    fn request_regroup(&mut self) {
        self.log.push("regroup".into())
    }
    fn torpedo_time_left(&mut self, _player: PlayerSlot) -> f32 {
        self.time_left
    }
    fn set_torpedo_mode(&mut self, _player: PlayerSlot, _mode: u8) {
        unreachable!()
    }
    fn set_torpedo_spin_rate(&mut self, _player: PlayerSlot, _spin_rate: f32) {
        unreachable!()
    }
    fn set_torpedo_bend_targets(&mut self, _player: PlayerSlot, _tail: f32, _body: f32) {
        unreachable!()
    }
    fn enter_talon_torpedo(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn leave_talon_torpedo(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn update_talon_torpedo(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn set_torpedo_pose(&mut self, _player: PlayerSlot, _pose: i32) {
        unreachable!()
    }
    fn set_root_bone(&mut self, _player: PlayerSlot, _bone: i32) {
        unreachable!()
    }
    fn set_collision_size(&mut self, _player: PlayerSlot, _lift: f32, _radius: f32) {
        unreachable!()
    }
    fn reset_collision_size(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn has_contact(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn set_breath_mode(&mut self, _player: PlayerSlot, _mode: i32) {
        unreachable!()
    }
    fn set_egg_option(&mut self, _player: PlayerSlot, _option: EggOptions, _on: bool) {
        unreachable!()
    }
    fn set_first_person_options(&mut self, _player: PlayerSlot, _mask: u32, _on: bool) {
        unreachable!()
    }
    fn set_first_person_follows_body(&mut self, _player: PlayerSlot, _follows: u8) {
        unreachable!()
    }
    fn set_first_person_eggs_blocked(&mut self, _player: PlayerSlot, _blocked: u8) {
        unreachable!()
    }
    fn set_push_switches(&mut self, _player: PlayerSlot, _pushable: u8, _pushes_others: u8) {
        unreachable!()
    }
    fn make_invulnerable_briefly(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn player_position(&mut self, _player: PlayerSlot) -> Vec3 {
        self.banjo_at
    }
    fn get_player(&mut self, _slot: PlayerSlot) -> PlayerSlot {
        _slot
    }
    fn player_state(&mut self, _player: PlayerSlot) -> PlayerStateId {
        self.own_state
    }
    fn mark_leaving(&mut self, _player: PlayerSlot) {
        self.log.push("mark_leaving".into())
    }
    fn set_transformation(&mut self, _player: PlayerSlot, _id: i32) {
        self.log.push(format!("transformation {_id}"))
    }
    fn set_rejoined(&mut self, _player: PlayerSlot, _value: u8) {
        self.log.push(format!("rejoined {_value}"))
    }
    fn set_expression(&mut self, _player: PlayerSlot, _expression: i32) {
        self.log.push(format!("expression {_expression}"))
    }
    fn set_player_state(&mut self, _player: PlayerSlot, _state: PlayerStateId) {
        self.log.push(format!("player_state {:#x}", _state.0))
    }
    fn play_hurt_step_sound(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn send_interrupt(&mut self, _player: PlayerSlot, _interrupt: InterruptId) {
        self.log
            .push(format!("interrupt {} to {}", _interrupt.0, _player.0))
    }
    fn place(&mut self, _player: PlayerSlot, _point: &Vec3) {
        self.log.push("place".into())
    }
    fn set_party_mode(&mut self, _mode: PartyMode) {
        self.log.push(format!("party_mode {}", _mode.0))
    }
    fn set_duo_state(&mut self, _player: PlayerSlot, _state: DuoState) {
        self.log.push(format!("duo_state {}", _state.0))
    }
    fn set_hit_origin(&mut self, _player: PlayerSlot, _origin: HitOrigin) {
        self.log.push(format!("hit_origin {_origin:?}"))
    }
    fn set_collision_mode(&mut self, _player: PlayerSlot, _mode: CollisionMode) {
        unreachable!()
    }
    fn reset_fall_limits(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn set_root_motion_mode(&mut self, _player: PlayerSlot, _mode: i32) {
        unreachable!()
    }
    fn set_first_person(&mut self, _player: PlayerSlot, _mode: FirstPersonMode) {
        unreachable!()
    }
    fn bubble_trail(&mut self, _player: PlayerSlot, _speed: f32, _wide: bool, _point: i32) {
        unreachable!()
    }
    fn play_sound(&mut self, _player: PlayerSlot, _sound: i32, _pitch: f32, _volume: i32) {
        self.log.push(format!("sound {_sound:#x}"))
    }
    fn set_shared_health(&mut self, _shared: i32) {
        self.log.push(format!("shared_health {_shared}"))
    }
    fn reset_health_display(&mut self) {
        self.log.push("health_display".into())
    }
    fn spawn_player_air_bubbles(
        &mut self,
        _player: PlayerSlot,
        _point: &Vec3,
        _half_size: f32,
    ) -> EmitterId {
        self.log.push("bubbles".into());
        EmitterId::default()
    }
    fn run_rejoin_script(
        &mut self,
        _emitter: EmitterId,
        _from: &Vec3,
        _to: &Vec3,
        _script: &[i32],
    ) -> EmitterId {
        self.log.push("rejoin_script".into());
        EmitterId::default()
    }
    fn run_boost_script(
        &mut self,
        _emitter: EmitterId,
        _point: &Vec3,
        _script: &[i32],
    ) -> EmitterId {
        unreachable!()
    }
    fn hit_sphere_position(&mut self, _player: PlayerSlot) -> Vec3 {
        unreachable!()
    }
    fn select_hit_reaction(&mut self, _player: PlayerSlot, _kind: i32) {
        unreachable!()
    }
    fn hit_reaction_speed(&mut self, _player: PlayerSlot) -> f32 {
        unreachable!()
    }
    fn end_spin_out(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn start_spin_out(
        &mut self,
        _player: PlayerSlot,
        _animation: i32,
        _duration: f32,
        _turns: i32,
        _first_person: i32,
    ) {
        unreachable!()
    }
    fn spin_out_step(&mut self, _player: PlayerSlot) -> i32 {
        unreachable!()
    }
}

impl TorpedoWorld for TestWorld {
    fn torpedo_frame_delta(&mut self) -> f32 {
        self.delta
    }
    fn torpedo_finish_source(&mut self, _source: SourceId) {
        unreachable!()
    }
    fn torpedo_start_motor(&mut self, _player: PlayerSlot) -> SourceId {
        unreachable!()
    }
    fn torpedo_locked(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn torpedo_transition_active(&mut self) -> bool {
        unreachable!()
    }
    fn torpedo_input_frozen(&mut self, _player: PlayerSlot) -> bool {
        unreachable!()
    }
    fn torpedo_start_track(&mut self, _track: i32) {
        unreachable!()
    }
    fn torpedo_show_counter(&mut self, _counter: i32) {
        unreachable!()
    }
    fn torpedo_bone_overrides(&mut self, _player: PlayerSlot) -> BoneOverridesRef {
        unreachable!()
    }
    fn torpedo_set_bone_weight(&mut self, _overrides: BoneOverridesRef, _weight: f32) {
        unreachable!()
    }
    fn torpedo_add_bone_rotation(
        &mut self,
        _overrides: BoneOverridesRef,
        _bone: u8,
        _weight: f32,
        _rotation: Vec3,
    ) {
        unreachable!()
    }
    fn torpedo_set_source_position(&mut self, _source: SourceId, _position: &Vec3) {
        unreachable!()
    }
    fn torpedo_set_source_pitch(&mut self, _source: SourceId, _pitch: f32) {
        unreachable!()
    }
    fn torpedo_play_source(&mut self, _source: SourceId) {
        unreachable!()
    }
}

type TorpedoHook = StateHook<TestWorld>;

fn torpedo_table(
    getter: fn(StateScript) -> TorpedoHook,
    exit: TorpedoHook,
    enter: TorpedoHook,
    update: TorpedoHook,
    interrupt: TorpedoHook,
) {
    names_the_four(getter, exit, enter, update, interrupt);
    differ(exit, enter);
    differ(enter, update);
    differ(exit, update);
}

#[test]
fn torpedo_start_table_names_its_four_hooks() {
    torpedo_table(
        talon_torpedo_start_hook::<TestWorld>,
        talon_torpedo_start_exit::<TestWorld>,
        talon_torpedo_start_enter::<TestWorld>,
        talon_torpedo_start_update::<TestWorld>,
        torpedo_interrupt::<TestWorld>,
    );
}

#[test]
fn torpedo_swim_table_names_its_four_hooks() {
    torpedo_table(
        talon_torpedo_hook::<TestWorld>,
        talon_torpedo_exit::<TestWorld>,
        talon_torpedo_enter::<TestWorld>,
        talon_torpedo_update::<TestWorld>,
        torpedo_interrupt::<TestWorld>,
    );
}

#[test]
fn torpedo_rest_table_names_its_four_hooks() {
    torpedo_table(
        talon_torpedo_rest_hook::<TestWorld>,
        talon_torpedo_rest_exit::<TestWorld>,
        talon_torpedo_rest_enter::<TestWorld>,
        talon_torpedo_rest_update::<TestWorld>,
        torpedo_interrupt::<TestWorld>,
    );
}

#[test]
fn torpedo_drone_table_names_its_four_hooks() {
    torpedo_table(
        talon_torpedo_drone_hook::<TestWorld>,
        talon_torpedo_drone_exit::<TestWorld>,
        talon_torpedo_drone_enter::<TestWorld>,
        talon_torpedo_drone_update::<TestWorld>,
        torpedo_interrupt::<TestWorld>,
    );
}

#[test]
fn torpedo_return_table_names_its_four_hooks() {
    torpedo_table(
        talon_torpedo_return_hook::<TestWorld>,
        talon_torpedo_return_exit::<TestWorld>,
        talon_torpedo_return_enter::<TestWorld>,
        talon_torpedo_return_update::<TestWorld>,
        <TestWorld as KazooieMovesServices>::answer_interrupt_later,
    );
}

#[test]
fn torpedo_boost_table_names_its_four_hooks() {
    torpedo_table(
        talon_torpedo_boost_hook::<TestWorld>,
        talon_torpedo_boost_exit::<TestWorld>,
        talon_torpedo_boost_enter::<TestWorld>,
        talon_torpedo_boost_update::<TestWorld>,
        torpedo_boost_interrupt::<TestWorld>,
    );
}

#[test]
fn torpedo_spin_table_names_its_four_hooks() {
    torpedo_table(
        talon_torpedo_spin_hook::<TestWorld>,
        talon_torpedo_spin_exit::<TestWorld>,
        talon_torpedo_spin_enter::<TestWorld>,
        talon_torpedo_spin_update::<TestWorld>,
        torpedo_interrupt::<TestWorld>,
    );
}

#[test]
fn torpedo_hurt_table_names_its_four_hooks() {
    torpedo_table(
        talon_torpedo_hurt_hook::<TestWorld>,
        talon_torpedo_hurt_exit::<TestWorld>,
        talon_torpedo_hurt_enter::<TestWorld>,
        talon_torpedo_hurt_update::<TestWorld>,
        torpedo_interrupt::<TestWorld>,
    );
}

#[test]
fn the_plain_and_the_boost_interrupts_differ() {
    differ(
        torpedo_interrupt::<TestWorld> as TorpedoHook,
        torpedo_boost_interrupt::<TestWorld> as TorpedoHook,
    );
    differ(
        torpedo_interrupt::<TestWorld> as TorpedoHook,
        <TestWorld as KazooieMovesServices>::answer_interrupt_later,
    );
}

fn torpedo_world() -> TestWorld {
    let mut world = TestWorld::default();
    world.players.slots[0] = Some(Box::new(Player::new(PlayerSlot(0))));
    world
}

const ME: PlayerSlot = PlayerSlot(0);

#[test]
fn speed_is_a_percentage_of_1500() {
    let mut world = torpedo_world();
    world.player_mut(ME).physics.velocity = Vec3::new(600.0, 0.0, 450.0);
    assert_eq!(speed_percent(&world, ME), 50.0);
    world.player_mut(ME).physics.velocity = Vec3::new(0.0, 1500.0, 0.0);
    assert_eq!(speed_percent(&world, ME), 100.0);
}

#[test]
fn the_torpedo_ends_when_asked_or_when_its_time_is_out() {
    let mut world = torpedo_world();
    world.time_left = 1.0;
    check_torpedo_end(&mut world, ME);
    assert!(world.log.is_empty());
    assert!(!torpedo_end_requested(&world, ME));
    world.time_left = 0.0;
    check_torpedo_end(&mut world, ME);
    assert_eq!(world.log, ["regroup"]);
    assert!(torpedo_end_requested(&world, ME));
}

#[test]
fn a_press_of_b_ends_the_torpedo() {
    let mut world = torpedo_world();
    world.time_left = 1.0;
    world.b_pressed = true;
    check_torpedo_end(&mut world, ME);
    assert_eq!(world.log, ["regroup"]);
    assert!(torpedo_end_requested(&world, ME));
}

#[test]
fn a_requested_end_asks_the_party_to_regroup_again() {
    let mut world = torpedo_world();
    world.time_left = 1.0;
    set_scratch_word(&mut world, ME, 0, 1);
    check_torpedo_end(&mut world, ME);
    assert_eq!(world.log, ["regroup"]);
}

#[test]
fn the_distance_to_banjo_has_a_hysteresis() {
    let mut world = torpedo_world();
    world.banjo = Some(PlayerSlot(1));
    world.water = true;
    // 130 units: between the limits, so nothing is set.
    world.banjo_at = Vec3::new(130.0, 0.0, 0.0);
    track_banjo(&mut world, ME);
    assert_eq!(scratch_word(&world, ME, 1), 0);
    // 160 units: beyond 150, so the flag is set.
    world.banjo_at = Vec3::new(160.0, 0.0, 0.0);
    track_banjo(&mut world, ME);
    assert_eq!(scratch_word(&world, ME, 1), 1);
    assert!(!torpedo_end_requested(&world, ME));
    // 130 units again: still set, as the clearing limit is 120.
    world.banjo_at = Vec3::new(130.0, 0.0, 0.0);
    track_banjo(&mut world, ME);
    assert_eq!(scratch_word(&world, ME, 1), 1);
    assert!(!torpedo_end_requested(&world, ME));
    // 110 units: within 120, so the flag clears and the end is asked for.
    world.banjo_at = Vec3::new(110.0, 0.0, 0.0);
    track_banjo(&mut world, ME);
    assert_eq!(scratch_word(&world, ME, 1), 0);
    assert!(torpedo_end_requested(&world, ME));
}

#[test]
fn the_limits_of_the_hysteresis_are_exclusive() {
    let mut world = torpedo_world();
    world.banjo = Some(PlayerSlot(1));
    world.water = true;
    world.banjo_at = Vec3::new(150.0, 0.0, 0.0);
    track_banjo(&mut world, ME);
    assert_eq!(scratch_word(&world, ME, 1), 0);
    set_scratch_word(&mut world, ME, 1, 1);
    world.banjo_at = Vec3::new(120.0, 0.0, 0.0);
    track_banjo(&mut world, ME);
    assert_eq!(scratch_word(&world, ME, 1), 1);
}

#[test]
fn the_ground_ends_the_torpedo_even_without_banjo() {
    let mut world = torpedo_world();
    world.stable = true;
    track_banjo(&mut world, ME);
    assert!(torpedo_end_requested(&world, ME));
    let mut wet = torpedo_world();
    wet.stable = true;
    wet.water = true;
    track_banjo(&mut wet, ME);
    assert!(!torpedo_end_requested(&wet, ME));
}

#[test]
fn a_hit_starts_the_spin_unless_it_runs() {
    let mut world = torpedo_world();
    world.own_state = PlayerStateId(0x154);
    torpedo_hit(&mut world, ME, HitOrigin::Marker);
    assert_eq!(world.log, ["hit_origin Marker", "set_state 346"]);
    assert_eq!(world.player(ME).state.reply, InterruptReply(2));
    let mut spinning = torpedo_world();
    spinning.own_state = PlayerStateId(0x15A);
    torpedo_hit(&mut spinning, ME, HitOrigin::Position);
    assert_eq!(spinning.log, ["hit_origin Position"]);
    assert_eq!(spinning.player(ME).state.reply, InterruptReply(0));
}

#[test]
fn each_interrupt_is_answered_as_the_original_does() {
    for (code, reply) in [(0x6F, 1), (0x88, 2)] {
        let mut world = torpedo_world();
        world.player_mut(ME).state.interrupt = code;
        torpedo_interrupt(&mut world, ME);
        assert_eq!(
            world.player(ME).state.reply,
            InterruptReply(reply),
            "{code:#x}"
        );
        assert_eq!(torpedo_end_requested(&world, ME), code == 0x88, "{code:#x}");
    }
    for (code, origin) in [
        (0x21, "Marker"),
        (0x1F, "Position"),
        (0x52, "Position"),
        (0x4E, "Position"),
    ] {
        let mut world = torpedo_world();
        world.own_state = PlayerStateId(0x154);
        world.player_mut(ME).state.interrupt = code;
        torpedo_interrupt(&mut world, ME);
        assert_eq!(world.log[0], format!("hit_origin {origin}"), "{code:#x}");
    }
    let mut other = torpedo_world();
    other.player_mut(ME).state.interrupt = 0x33;
    torpedo_interrupt(&mut other, ME);
    assert_eq!(other.log, ["answer"]);
}

#[test]
fn banjo_calls_the_torpedo_back_when_he_is_there() {
    let mut world = torpedo_world();
    world.banjo = Some(PlayerSlot(3));
    world.player_mut(ME).state.interrupt = 0x50;
    world.player_mut(ME).interrupt.args.position = Vec3::new(1.0, 2.0, 3.0);
    torpedo_interrupt(&mut world, ME);
    assert_eq!(world.log, ["interrupt 113 to 3", "place", "set_state 344"]);
    assert_eq!(world.player(ME).state.reply, InterruptReply(2));
}

#[test]
#[should_panic(expected = "talon torpedo interrupt: no Banjo")]
fn banjo_calling_without_banjo_is_the_original_s_out_of_range_read() {
    let mut world = torpedo_world();
    world.player_mut(ME).state.interrupt = 0x50;
    torpedo_interrupt(&mut world, ME);
}

#[test]
fn the_boost_answers_hits_with_two_and_runs_the_plain_interrupts_otherwise() {
    let mut world = torpedo_world();
    world.player_mut(ME).flags.set(TORPEDO_BOOSTING);
    world.player_mut(ME).state.interrupt = 0x21;
    torpedo_boost_interrupt(&mut world, ME);
    assert!(world.log.is_empty());
    assert_eq!(world.player(ME).state.reply, InterruptReply(2));
    let mut other = torpedo_world();
    other.player_mut(ME).flags.set(TORPEDO_BOOSTING);
    other.player_mut(ME).state.interrupt = 0x6F;
    torpedo_boost_interrupt(&mut other, ME);
    assert_eq!(other.player(ME).state.reply, InterruptReply(1));
}

#[test]
fn the_distance_limit_to_banjo_is_a_hair_above_150() {
    let mut world = torpedo_world();
    world.banjo = Some(PlayerSlot(1));
    world.water = true;
    // 150.002 squared is 22500.6: just beyond the limit of 22500.
    world.banjo_at = Vec3::new(150.002, 0.0, 0.0);
    track_banjo(&mut world, ME);
    assert_eq!(scratch_word(&world, ME, 1), 1);
}

#[test]
fn rejoining_sends_banjo_on_from_his_backpack() {
    let mut world = torpedo_world();
    world.banjo = Some(PlayerSlot(1));
    world.own_state = PlayerStateId(0xED);
    rejoin_banjo(&mut world, ME);
    assert_eq!(world.log.last().unwrap(), "player_state 0x84");
    assert!(
        !world
            .log
            .iter()
            .any(|entry| entry.starts_with("expression"))
    );
    let mut other = torpedo_world();
    other.banjo = Some(PlayerSlot(1));
    other.own_state = PlayerStateId(0x10);
    rejoin_banjo(&mut other, ME);
    assert_eq!(other.log.last().unwrap(), "expression 1");
    assert!(
        !other
            .log
            .iter()
            .any(|entry| entry.starts_with("player_state"))
    );
}

#[test]
fn stick_exactly_centered_pitches_to_zero() {
    let mut world = torpedo_world();
    world.player_mut(ME).stick = Default::default();
    steer_pitch(&mut world, ME);
    assert_eq!(world.player(ME).pitch.ideal(), 0.0);
}

// ---- the water's states (unit s3/kazooie_swim) ----

impl KazooieSwimServices for TestWorld {
    fn swim_rng_mut(&mut self) -> &mut Rng {
        &mut self.rng
    }
    fn swim_masked_frames(&mut self, _mask: i32) -> i32 {
        self.masked
    }
    fn set_collision_mode(&mut self, _: PlayerSlot, mode: i32) {
        self.log.push(format!("collision_mode {mode}"));
    }
    fn reset_fall_limits(&mut self, _: PlayerSlot) {
        self.log.push("reset_fall_limits".into());
    }
    fn swim_reset_gravity(&mut self, _: PlayerSlot) {
        self.log.push("reset_gravity".into());
    }
    fn swim_reset_terminal_velocity(&mut self, _: PlayerSlot) {
        self.log.push("reset_terminal_velocity".into());
    }
    fn swim_set_physics_mode(&mut self, _: PlayerSlot, mode: PlayerPhysicsMode) {
        self.log.push(format!("physics_mode {}", mode.0));
    }
    fn own_position(&mut self, _: PlayerSlot) -> Vec3 {
        self.banjo_at
    }
    fn spawn_player_air_bubbles(&mut self, _: PlayerSlot, at: &Vec3, half_size: f32) -> EmitterId {
        self.log
            .push(format!("bubbles {} {} {} {half_size}", at.x, at.y, at.z));
        EmitterId(7)
    }
    fn set_emitter_velocity_box(&mut self, _: EmitterId, min: [i16; 3], max: [i16; 3]) {
        self.log.push(format!("velocity_box {min:?} {max:?}"));
    }
    fn start_emitter(&mut self, _: EmitterId, count: i32) {
        self.log.push(format!("start_emitter {count}"));
    }
    fn spawn_player_ripple(&mut self, _: PlayerSlot, size: i32) {
        self.log.push(format!("ripple {size}"));
    }
    fn spawn_player_splash(&mut self, _: PlayerSlot, from_feet: i32) {
        self.log.push(format!("splash {from_feet}"));
    }
    fn force_camera(&mut self, _: PlayerSlot, mode: i32) {
        self.log.push(format!("force_camera {mode}"));
    }
    fn clear_forced_camera(&mut self, _: PlayerSlot) {
        self.log.push("clear_camera".into());
    }
    fn model_point(&mut self, _: PlayerSlot, point: i32) -> Vec3 {
        self.log.push(format!("model_point {point}"));
        Vec3::new(point as f32, 0.0, 0.0)
    }
    fn play_voice_random_pitch(&mut self, _: PlayerSlot, sound: i32, min: f32, max: f32) {
        self.log.push(format!("voice {sound} {min} {max}"));
    }
    fn play_voice_random(&mut self, _: PlayerSlot, sound: i32, _: f32, _: f32, _: i32, _: i32) {
        self.log.push(format!("voice_random {sound}"));
    }
    fn swim_set_state(&mut self, _: PlayerSlot, state: PlayerStateId) {
        self.log.push(format!("set_state {}", state.0));
    }
    fn swim_is_stable(&mut self, _: PlayerSlot) -> bool {
        self.stable
    }
    fn swim_in_water(&mut self, _: PlayerSlot) -> bool {
        self.water
    }
    fn swim_cancel_held_jiggy_dance(&mut self, _: PlayerSlot) {
        self.log.push("cancel_dance".into());
    }
    fn is_clamped(&mut self, _: PlayerSlot) -> bool {
        self.clamped
    }
    fn looks_on_land(&mut self, _: PlayerSlot) -> bool {
        self.looks_on_land
    }
    fn swim_set_modes(
        &mut self,
        _: PlayerSlot,
        _: PlayerAnimUpdateMode,
        _: YawUpdateMode,
        _: TurnMode,
        _: PlayerPhysicsMode,
    ) {
        self.log.push("modes".into());
    }
}

/// A world around a player whose animation has a controller (the states ask it where it is).
fn swim_world() -> TestWorld {
    let mut world = torpedo_world();
    let settings = AnimationSettings::default();
    let mut cache = bt_render::animation::pose_cache::PoseCache::default();
    world.player_mut(ME).animation.controller = Some(
        bt_render::animation::controller::AnimationController::new(&mut cache, &settings),
    );
    world
}

fn swim_table(
    getter: fn(StateScript) -> Hook,
    exit: Hook,
    enter: Hook,
    update: Hook,
    interrupt: Hook,
) {
    names_the_four(getter, exit, enter, update, interrupt);
    differ(exit, enter);
    differ(enter, update);
    differ(exit, update);
}

#[test]
fn swim_entry_table_names_its_four_hooks() {
    swim_table(
        swim_states::entry_hook::<TestWorld>,
        swim_states::entry_exit::<TestWorld>,
        swim_states::entry_enter::<TestWorld>,
        swim_states::entry_update::<TestWorld>,
        swim_states::answer_interrupt_hook::<TestWorld>,
    );
}

#[test]
fn swim_paddle_table_names_its_four_hooks() {
    swim_table(
        swim_states::paddle_hook::<TestWorld>,
        swim_states::water_exit::<TestWorld>,
        swim_states::paddle_enter::<TestWorld>,
        swim_states::paddle_update::<TestWorld>,
        swim_states::answer_interrupt_hook::<TestWorld>,
    );
}

#[test]
fn swim_idle_table_names_its_four_hooks() {
    swim_table(
        swim_states::idle_hook::<TestWorld>,
        swim_states::idle_exit::<TestWorld>,
        swim_states::idle_enter::<TestWorld>,
        swim_states::idle_update::<TestWorld>,
        swim_states::answer_interrupt_hook::<TestWorld>,
    );
}

#[test]
fn swim_one_shot_table_names_its_four_hooks() {
    swim_table(
        swim_states::one_shot_hook::<TestWorld>,
        swim_states::water_exit::<TestWorld>,
        swim_states::one_shot_enter::<TestWorld>,
        swim_states::one_shot_update::<TestWorld>,
        swim_states::answer_interrupt_hook::<TestWorld>,
    );
}

#[test]
fn swim_rest_table_names_its_four_hooks() {
    swim_table(
        swim_states::rest_hook::<TestWorld>,
        swim_states::rest_exit::<TestWorld>,
        swim_states::rest_enter::<TestWorld>,
        swim_states::rest_update::<TestWorld>,
        swim_states::answer_interrupt_hook::<TestWorld>,
    );
}

#[test]
fn swim_drone_table_names_its_four_hooks() {
    swim_table(
        swim_states::drone_hook::<TestWorld>,
        swim_states::drone_exit::<TestWorld>,
        swim_states::drone_enter::<TestWorld>,
        swim_states::drone_update::<TestWorld>,
        swim_states::drone_interrupt::<TestWorld>,
    );
}

#[test]
fn the_drone_and_the_others_answer_an_interrupt_differently() {
    differ(
        swim_states::drone_interrupt::<TestWorld>,
        swim_states::answer_interrupt_hook::<TestWorld>,
    );
}

#[test]
fn the_paddle_speed_is_zero_in_the_centre_zone_and_mapped_elsewhere() {
    let mut world = torpedo_world();
    world.player_mut(ME).stick.zones.zone = StickZone::Dead;
    world.player_mut(ME).stick.zones.position = 0.5;
    swim_states::set_paddle_speed(&mut world, ME);
    assert_eq!(world.player(ME).physics.target_speed(), 0.0);
    world.player_mut(ME).stick.zones.zone = StickZone::First;
    swim_states::set_paddle_speed(&mut world, ME);
    assert_eq!(world.player(ME).physics.target_speed(), 190.0);
    world.player_mut(ME).stick.zones.position = 0.0;
    swim_states::set_paddle_speed(&mut world, ME);
    assert_eq!(world.player(ME).physics.target_speed(), 30.0);
    world.player_mut(ME).stick.zones.position = 1.0;
    swim_states::set_paddle_speed(&mut world, ME);
    assert_eq!(world.player(ME).physics.target_speed(), 350.0);
}

#[test]
fn the_paddle_goes_on_by_the_last_condition_that_holds() {
    let paddle = |water: bool, zone: StickZone, b: bool, clamped: bool| {
        let mut world = swim_world();
        world.water = water;
        world.b_pressed = b;
        world.clamped = clamped;
        world.player_mut(ME).stick.zones.zone = zone;
        swim_states::paddle_update(&mut world, ME);
        world.log.last().cloned().unwrap()
    };
    let idle = swim_states::swim_ids::KAZOOIE_SWIM_ONE_SHOT.0;
    assert_eq!(paddle(true, StickZone::First, false, false), "set_state 0");
    assert_eq!(
        paddle(true, StickZone::Dead, false, false),
        format!("set_state {}", IN_WATER.0)
    );
    assert_eq!(
        paddle(false, StickZone::First, false, false),
        format!("set_state {}", KAZOOIE_IDLE.0)
    );
    assert_eq!(
        paddle(true, StickZone::First, true, false),
        format!("set_state {idle}")
    );
    assert_eq!(
        paddle(true, StickZone::First, true, true),
        format!("set_state {}", KAZOOIE_JUMP.0)
    );
    assert_eq!(paddle(true, StickZone::First, false, true), "set_state 0");
}

#[test]
fn the_idle_ripples_only_on_a_masked_frame() {
    let mut world = swim_world();
    world.water = true;
    world.masked = 3;
    swim_states::idle_update(&mut world, ME);
    assert!(!world.log.iter().any(|entry| entry.starts_with("ripple")));
    world.masked = 0;
    let mut ripples = 0;
    for _ in 0..40 {
        world.log.clear();
        swim_states::idle_update(&mut world, ME);
        ripples += world.log.iter().filter(|e| *e == "ripple 1").count();
    }
    assert!(ripples > 0 && ripples < 40);
}

#[test]
fn the_idle_moves_on_to_the_paddle_when_the_stick_leaves_the_centre() {
    let mut world = swim_world();
    world.water = true;
    world.masked = 1;
    world.player_mut(ME).stick.zones.zone = StickZone::First;
    swim_states::idle_update(&mut world, ME);
    assert_eq!(
        world.log.last().unwrap(),
        &format!("set_state {}", swim_states::swim_ids::KAZOOIE_SWIM_PADDLE.0)
    );
    world.player_mut(ME).stick.zones.zone = StickZone::Second;
    swim_states::idle_update(&mut world, ME);
    assert_eq!(world.log.last().unwrap(), "set_state 0");
}

#[test]
fn the_drone_looks_on_to_the_land_idle_only_on_land() {
    let mut world = swim_world();
    swim_states::drone_update(&mut world, ME);
    assert_eq!(world.log.last().unwrap(), "set_state 0");
    world.looks_on_land = true;
    swim_states::drone_update(&mut world, ME);
    assert_eq!(
        world.log.last().unwrap(),
        &format!("set_state {}", KAZOOIE_IDLE.0)
    );
}

#[test]
fn the_entry_raises_the_sink_speed_towards_zero_while_below_it() {
    let step = |sink: f32| {
        let mut world = swim_world();
        world.water = true;
        world.player_mut(ME).scratch.floats[0] = sink;
        world.player_mut(ME).physics.set_vertical_velocity(-1.0);
        swim_states::entry_update(&mut world, ME);
        (
            world.player(ME).scratch.floats[0],
            world.player(ME).physics.vertical_velocity(),
        )
    };
    assert_eq!(step(-100.0), (-50.0, -50.0));
    assert_eq!(step(-1000.0), (-900.0, -900.0));
    assert_eq!(step(-500.0), (-450.0, -450.0));
    assert_eq!(step(0.0), (0.0, -1.0));
    assert_eq!(step(30.0), (30.0, -1.0));
}

#[test]
fn the_entry_ends_when_stable_when_settled_or_out_of_the_water() {
    let entry = |stable: bool, water: bool, velocity: f32| {
        let mut world = torpedo_world();
        world.stable = stable;
        world.water = water;
        world.player_mut(ME).scratch.floats[0] = 0.0;
        world.player_mut(ME).physics.set_vertical_velocity(velocity);
        swim_states::entry_update(&mut world, ME);
        world.log.last().cloned().unwrap()
    };
    let settled = format!("set_state {}", IN_WATER.0);
    let land = format!("set_state {}", KAZOOIE_IDLE.0);
    assert_eq!(entry(false, true, -1.0), "set_state 0");
    assert_eq!(entry(true, true, -1.0), settled);
    assert_eq!(entry(false, false, -1.0), land);
    assert_eq!(entry(false, true, 0.0), settled);
    assert_eq!(entry(false, false, 0.0), settled);
    assert_eq!(entry(true, false, -1.0), land);
}

#[test]
fn the_entry_bubbles_start_sixty_above_the_player() {
    let mut world = torpedo_world();
    world.banjo_at = Vec3::new(1.0, 2.0, 3.0);
    world.water = true;
    swim_states::entry_update(&mut world, ME);
    assert_eq!(world.log[0], "bubbles 1 62 3 20");
    assert_eq!(world.log[1], "velocity_box [-30, -30, -30] [30, 30, 30]");
    assert_eq!(world.log[2], "start_emitter 1");
}

#[test]
fn the_paddle_bubble_flies_up_from_the_point() {
    let mut world = torpedo_world();
    swim_states::spawn_paddle_bubble(&mut world, ME, &Vec3::new(4.0, 5.0, 6.0));
    assert_eq!(world.log[0], "bubbles 4 5 6 40");
    assert_eq!(world.log[1], "velocity_box [0, 100, 0] [0, 100, 0]");
    assert_eq!(world.log[2], "start_emitter 1");
}

impl super::rest_stubs::UnreachableRestWorld for TestWorld {}
