//! The stand-in world of the unit tests: every service logs its call (`name(arguments)`) and
//! answers from the tables the test sets (`truths`, `floats`, `states`). Generated from the
//! traits' signatures by the unit's scratch script `gen_wb_tests_world.py` (from the Kazooie
//! family's own stand-in, which answers nothing).

#![allow(clippy::too_many_lines)]

use super::*;
use crate::actors::player::PlayersState;
use crate::actors::player::appearance::face::BlinkSequence;
use crate::actors::player::input::{Intent, MoveCheck};
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::states::kazooie::KazooieMovesWorld;
use crate::actors::player::states::solo_tables::{SoloStateTables, SoloStateTablesWorld};
use crate::actors::player::{AbilityId, Players, ShoesMode};
use bt_assets::anim::AnimationSettings;
use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};
use std::collections::BTreeMap;

/// The player's slot of the tests.
pub(crate) const ME: PlayerSlot = PlayerSlot(0);

/// The logging world.
#[derive(Default)]
pub(crate) struct TestWorld {
    pub players: Players<TestWorld>,
    /// Every call, in order, as `name(arguments)`.
    pub log: Vec<String>,
    /// What the boolean services answer (by name; `name:Button` for the buttons).
    pub truths: BTreeMap<String, bool>,
    /// What the float services answer.
    pub floats: BTreeMap<String, f32>,
    /// What the services that name a state answer.
    pub states: BTreeMap<String, PlayerStateId>,
    /// The sound source the allocation hands out.
    pub source: u8,
    /// The floor's normal.
    pub normal: Vec3,
    /// The height and the floor's height.
    pub height: f32,
    pub floor: f32,
    /// The time the boots last.
    pub time: f32,
}

impl TestWorld {
    pub fn truth(&self, name: &str) -> bool {
        self.truths.get(name).copied().unwrap_or(false)
    }
    pub fn float(&self, name: &str) -> f32 {
        self.floats.get(name).copied().unwrap_or(0.0)
    }
    pub fn state(&self, name: &str) -> PlayerStateId {
        self.states.get(name).copied().unwrap_or(PlayerStateId(0))
    }
    /// The calls whose name starts with `prefix`.
    pub fn calls(&self, prefix: &str) -> Vec<&str> {
        self.log
            .iter()
            .map(String::as_str)
            .filter(|line| line.starts_with(prefix))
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

impl SoloStateTablesWorld for TestWorld {
    fn solo_state_tables(&self) -> &SoloStateTables {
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
        self.log.push("enter_shoes_state".to_string());
    }
    fn leave_shoes_state(&mut self, _player: PlayerSlot) {
        self.log.push("leave_shoes_state".to_string());
    }
    fn set_shoes(&mut self, _player: PlayerSlot, mode: ShoesMode) {
        self.log.push(format!("set_shoes({:?})", mode));
    }
    fn turbo_dust(&mut self, _player: PlayerSlot) {
        self.log.push("turbo_dust".to_string());
    }
    fn left_foot_puff(&mut self, _player: PlayerSlot) {
        self.log.push("left_foot_puff".to_string());
    }
    fn right_foot_puff(&mut self, _player: PlayerSlot) {
        self.log.push("right_foot_puff".to_string());
    }
    fn step_at_frame(&mut self, _player: PlayerSlot, frame: f32, kind: i8) {
        self.log
            .push(format!("step_at_frame({:?}, {:?})", frame, kind));
    }
    fn step_variant_at_frame(&mut self, _player: PlayerSlot, frame: f32, kind: i8) {
        self.log
            .push(format!("step_variant_at_frame({:?}, {:?})", frame, kind));
    }
    fn puff_at(&mut self, _player: PlayerSlot, yaw: f32, speed: f32) {
        self.log.push(format!("puff_at({:?}, {:?})", yaw, speed));
    }
    fn puff_alternating(&mut self, _player: PlayerSlot) {
        self.log.push("puff_alternating".to_string());
    }
    fn play_voice(&mut self, _player: PlayerSlot, sound: i32, pitch: f32) {
        self.log
            .push(format!("play_voice({:?}, {:?})", sound, pitch));
    }
    fn play_voice_with_volume(&mut self, _player: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
        self.log.push(format!(
            "play_voice_with_volume({:?}, {:?}, {:?})",
            sound, pitch, volume
        ));
    }
    fn stop_voice(&mut self, _player: PlayerSlot) {
        self.log.push("stop_voice".to_string());
    }
    fn refresh_footsteps(&mut self, _player: PlayerSlot) {
        self.log.push("refresh_footsteps".to_string());
    }
    fn state_from_flags(&mut self, _player: PlayerSlot, state: PlayerStateId) -> PlayerStateId {
        self.log.push(format!("state_from_flags({:?})", state));
        self.state("state_from_flags")
    }
    fn set_modes(
        &mut self,
        _player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    ) {
        self.log.push(format!(
            "set_modes({:?}, {:?}, {:?}, {:?})",
            animation, yaw, turn, physics
        ));
    }
    fn set_wading_floor(&mut self, _player: PlayerSlot, value: u8) {
        self.log.push(format!("set_wading_floor({:?})", value));
    }
    fn set_state(&mut self, _player: PlayerSlot, state: PlayerStateId) {
        self.log.push(format!("set_state({:?})", state));
    }
    fn drone_state(&mut self, _player: PlayerSlot, _request: DroneRequest<'_>) -> PlayerStateId {
        self.log.push("drone_state".to_string());
        self.state("drone_state")
    }
    fn yaw_to_view(&mut self, _player: PlayerSlot) -> f32 {
        self.log.push("yaw_to_view".to_string());
        self.float("yaw_to_view")
    }
    fn cancel_held_jiggy_dance(&mut self, _player: PlayerSlot) {
        self.log.push("cancel_held_jiggy_dance".to_string());
    }
    fn will_take_fall_damage(&mut self, _player: PlayerSlot) -> bool {
        self.log.push("will_take_fall_damage".to_string());
        self.truth("will_take_fall_damage")
    }
    fn ready_for_duo(&mut self, _player: PlayerSlot) -> bool {
        self.log.push("ready_for_duo".to_string());
        self.truth("ready_for_duo")
    }
    fn take_off_shoes_and_swap(&mut self, _player: PlayerSlot) {
        self.log.push("take_off_shoes_and_swap".to_string());
    }
    fn reset_gravity(&mut self, _player: PlayerSlot) {
        self.log.push("reset_gravity".to_string());
    }
    fn disable_marker_collision(&mut self, _player: PlayerSlot) {
        self.log.push("disable_marker_collision".to_string());
    }
    fn enable_marker_collision(&mut self, _player: PlayerSlot) {
        self.log.push("enable_marker_collision".to_string());
    }
    fn ability_learned(&mut self, ability: AbilityId) -> bool {
        self.log.push(format!("ability_learned({:?})", ability));
        self.truth("ability_learned")
    }
    fn use_ability(&mut self, ability: AbilityId) {
        self.log.push(format!("use_ability({:?})", ability));
    }
    fn move_ready(&mut self, _player: PlayerSlot, which: MoveCheck) -> bool {
        self.log.push(format!("move_ready({:?})", which));
        self.truth("move_ready")
    }
    fn is_dragon_kazooie(&mut self) -> bool {
        self.log.push("is_dragon_kazooie".to_string());
        self.truth("is_dragon_kazooie")
    }
    fn button_held(&mut self, _player: PlayerSlot, button: ControllerButton) -> bool {
        self.log.push(format!("button_held({:?})", button));
        self.truth(&format!("button_held:{button:?}"))
    }
    fn button_pressed(&mut self, _player: PlayerSlot, button: ControllerButton) -> bool {
        self.log.push(format!("button_pressed({:?})", button));
        self.truth(&format!("button_pressed:{button:?}"))
    }
    fn button_released(&mut self, _player: PlayerSlot, button: ControllerButton) -> bool {
        self.log.push(format!("button_released({:?})", button));
        self.truth(&format!("button_released:{button:?}"))
    }
    fn wants(&mut self, _player: PlayerSlot, intent: Intent) -> bool {
        self.log.push(format!("wants({:?})", intent));
        self.truth(&format!("wants:{intent:?}"))
    }
    fn stick_angle_in_view(&mut self, _player: PlayerSlot) -> f32 {
        self.log.push("stick_angle_in_view".to_string());
        self.float("stick_angle_in_view")
    }
    fn drone_enter(&mut self, _player: PlayerSlot) {
        self.log.push("drone_enter".to_string());
    }
    fn drone_update(&mut self, _player: PlayerSlot) {
        self.log.push("drone_update".to_string());
    }
    fn drone_exit(&mut self, _player: PlayerSlot) {
        self.log.push("drone_exit".to_string());
    }
    fn drone_interrupt(&mut self, _player: PlayerSlot) {
        self.log.push("drone_interrupt".to_string());
    }
    fn enter_rest(&mut self, _player: PlayerSlot) {
        self.log.push("enter_rest".to_string());
    }
    fn leave_rest(&mut self, _player: PlayerSlot) {
        self.log.push("leave_rest".to_string());
    }
    fn update_rest(&mut self, _player: PlayerSlot) -> bool {
        self.log.push("update_rest".to_string());
        self.truth("update_rest")
    }
    fn state_after_rest(&mut self, _player: PlayerSlot) -> PlayerStateId {
        self.log.push("state_after_rest".to_string());
        self.state("state_after_rest")
    }
    fn answer_interrupt(&mut self, _player: PlayerSlot) {
        self.log.push("answer_interrupt".to_string());
    }
    fn answer_interrupt_carrying(&mut self, _player: PlayerSlot) {
        self.log.push("answer_interrupt_carrying".to_string());
    }
    fn start_blink_sequence(&mut self, _player: PlayerSlot, sequence: BlinkSequence) {
        self.log
            .push(format!("start_blink_sequence({:?})", sequence));
    }
    fn stop_blink_sequence(&mut self, _player: PlayerSlot) {
        self.log.push("stop_blink_sequence".to_string());
    }
    fn open_eyes(&mut self, _player: PlayerSlot) {
        self.log.push("open_eyes".to_string());
    }
    fn is_stable(&mut self, _player: PlayerSlot) -> bool {
        self.log.push("is_stable".to_string());
        self.truth("is_stable")
    }
    fn in_water(&mut self, _player: PlayerSlot) -> bool {
        self.log.push("in_water".to_string());
        self.truth("in_water")
    }
    fn about_to_land(&mut self, _player: PlayerSlot, max_height: i32) -> bool {
        self.log.push(format!("about_to_land({:?})", max_height));
        self.truth("about_to_land")
    }
    fn is_falling_far(&mut self, _player: PlayerSlot) -> bool {
        self.log.push("is_falling_far".to_string());
        self.truth("is_falling_far")
    }
    fn sliding_on_steep(&mut self, _player: PlayerSlot) -> bool {
        self.log.push("sliding_on_steep".to_string());
        self.truth("sliding_on_steep")
    }
    fn align_to_floor_scaled(&mut self, _player: PlayerSlot, reversed: bool, scale: f32) {
        self.log.push(format!(
            "align_to_floor_scaled({:?}, {:?})",
            reversed, scale
        ));
    }
    fn animation_settings(&mut self) -> AnimationSettings {
        self.log.push("animation_settings".to_string());
        AnimationSettings::default()
    }
    fn frame_delta(&mut self) -> f32 {
        self.log.push("frame_delta".to_string());
        self.float("frame_delta")
    }
}

impl WadingBootsServices for TestWorld {
    fn new_alarm(&mut self, _: PlayerSlot) {
        self.log.push("new_alarm".to_string());
    }
    fn free_alarm(&mut self, _: PlayerSlot) {
        self.log.push("free_alarm".to_string());
    }
    fn alarm_beep(&mut self, _: PlayerSlot, previous: f32, now: f32) {
        self.log.push(format!("alarm_beep({previous:?}, {now:?})"));
    }
    fn boots_time(&mut self, _: PlayerSlot) -> f32 {
        self.log.push("boots_time".to_string());
        self.time
    }
    fn set_music_zone(&mut self, zone: i32) {
        self.log.push(format!("set_music_zone({zone})"));
    }
    fn allocate_source(&mut self) -> SourceId {
        self.log.push("allocate_source".to_string());
        SourceId(self.source)
    }
    fn set_source_sound(&mut self, source: SourceId, sound: i32) {
        self.log
            .push(format!("set_source_sound({}, {sound:#X})", source.0));
    }
    fn set_source_policy(&mut self, source: SourceId, policy: ReleasePolicy) {
        self.log
            .push(format!("set_source_policy({}, {})", source.0, policy.0));
    }
    fn set_source_pitch_sweep(&mut self, source: SourceId, from: f32, to: f32, rate: f32) {
        self.log.push(format!(
            "set_source_pitch_sweep({}, {from:?}, {to:?}, {rate:?})",
            source.0
        ));
    }
    fn play_source(&mut self, source: SourceId) {
        self.log.push(format!("play_source({})", source.0));
    }
    fn finish_source(&mut self, source: SourceId) {
        self.log.push(format!("finish_source({})", source.0));
    }
    fn set_collision_height(&mut self, _: PlayerSlot, sphere: usize, height: f32) {
        self.log
            .push(format!("set_collision_height({sphere}, {height:?})"));
    }
    fn set_expression(&mut self, _: PlayerSlot, expression: i32) {
        self.log.push(format!("set_expression({expression})"));
    }
    fn set_leg_pose(&mut self, _: PlayerSlot, pose: i32) {
        self.log.push(format!("set_leg_pose({pose})"));
    }
    fn set_long_legs(&mut self, _: PlayerSlot, value: i32) {
        self.log.push(format!("set_long_legs({value})"));
    }
    fn set_model_facing(&mut self, _: PlayerSlot, facing: i32) {
        self.log.push(format!("set_model_facing({facing})"));
    }
    fn align_to_floor(&mut self, _: PlayerSlot, reversed: bool) {
        self.log.push(format!("align_to_floor({reversed})"));
    }
    fn play_squawk(&mut self, _: PlayerSlot) {
        self.log.push("play_squawk".to_string());
    }
    fn play_slide_loop(&mut self, _: PlayerSlot) {
        self.log.push("play_slide_loop".to_string());
    }
    fn slip_requested(&mut self, _: PlayerSlot) -> bool {
        self.log.push("slip_requested".to_string());
        self.truth("slip_requested")
    }
    fn floor_normal(&mut self, _: PlayerSlot) -> Vec3 {
        self.log.push("floor_normal".to_string());
        self.normal
    }
    fn player_height(&mut self, _: PlayerSlot) -> f32 {
        self.log.push("player_height".to_string());
        self.height
    }
    fn floor_height(&mut self, _: PlayerSlot) -> f32 {
        self.log.push("floor_height".to_string());
        self.floor
    }
}
