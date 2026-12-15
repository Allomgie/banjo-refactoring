//! The unit tests' stand-in world of the dive: a roster with one player, a log of every service
//! call and scripted answers. Generated from the traits' signatures by the worker's
//! `scripts/gen_test_world.py`; the services the dive never calls stop the test.

#![allow(
    unused_imports,
    unused_variables,
    clippy::too_many_lines,
    clippy::needless_pass_by_value
)]

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ParticleScriptRef;
use crate::actors::player::appearance::face::BlinkSequence;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::input::{Intent, MoveCheck, RumbleRequest};
use crate::actors::player::movement::swim::SwimStroke;
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::states::banjo::swim::BanjoSwimServices;
use crate::actors::player::states::kazooie::die::{KazooieMovesBounds, KazooieMovesServices};
use crate::actors::player::states::kazooie::{
    KazooieMovesWorld, KazooieServices, KazooieTables, KazooieTablesWorld,
};
use crate::actors::player::{
    AbilityId, ControlLock, DuoState, FirstPersonMode, PartyMode, Player, PlayerAnimUpdateMode,
    PlayerIntentId, PlayerPhysicsMode, PlayerSlot, PlayerStateId, Players, PlayersState, ShoesMode,
    StateTraits, TurnMode, YawUpdateMode,
};
use crate::subsystems::camera::CameraRef;
use bt_assets::anim::AnimationSettings;
use bt_audio::sfx::{ListenerMode, ReleasePolicy, SourceId};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::AnimationController;
use bt_render::animation::pose_cache::PoseCache;
use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};
use bt_render::particles::manager::EmitterId;
use std::collections::BTreeMap;

/// The only player of the world.
pub(super) const SLOT: PlayerSlot = PlayerSlot(0);

/// The world.
#[derive(Default)]
pub(super) struct BanjoSwimWorld {
    pub(super) players: Players<BanjoSwimWorld>,
    /// Every service call, in order, with its arguments.
    pub(super) log: Vec<String>,
    /// The buttons that answer yes: `(query, button)`.
    pub(super) buttons: Vec<(&'static str, ControllerButton)>,
    pub(super) ints: BTreeMap<&'static str, i64>,
    pub(super) floats: BTreeMap<&'static str, f32>,
}

impl BanjoSwimWorld {
    /// A world whose player has a controller.
    pub(super) fn new() -> Self {
        let mut world = BanjoSwimWorld::default();
        let mut player = Player::new(SLOT);
        player.animation.controller = Some(AnimationController::new(
            &mut PoseCache::new(),
            &AnimationSettings::new(0),
        ));
        world.players.slots[SLOT.index()] = Some(Box::new(player));
        world
    }

    pub(super) fn set(&mut self, key: &'static str, value: i64) {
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
    pub(super) fn calls(&self, name: &str) -> Vec<&str> {
        self.log
            .iter()
            .filter(|line| line.starts_with(name))
            .map(String::as_str)
            .collect()
    }

    /// The player.
    pub(super) fn me(&mut self) -> &mut Player<BanjoSwimWorld> {
        self.player_mut(SLOT)
    }
}

impl PoseBuffers for BanjoSwimWorld {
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

impl AnimationEvaluator for BanjoSwimWorld {
    type Asset = ();
    fn animation_asset(&mut self, _: i16) -> Self::Asset {
        unreachable!()
    }
    fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
        unreachable!()
    }
}

impl PlayersState for BanjoSwimWorld {
    fn players(&self) -> &Players<Self> {
        &self.players
    }
    fn players_mut(&mut self) -> &mut Players<Self> {
        &mut self.players
    }
}

impl crate::actors::player::states::kazooie::KazooieTablesWorld for BanjoSwimWorld {
    fn kazooie_tables(&self) -> &KazooieTables {
        unreachable!()
    }
}

impl crate::actors::player::states::kazooie::KazooieMovesWorld for BanjoSwimWorld {
    fn claw_clamber_interrupt(&mut self, _player: PlayerSlot) {
        self.log("claw_clamber_interrupt".to_string());
    }

    fn shock_sparks(&mut self, _player: PlayerSlot) {
        self.log("shock_sparks".to_string());
    }
}

impl crate::actors::player::states::kazooie::KazooieServices for BanjoSwimWorld {
    fn enter_shoes_state(&mut self, _player: PlayerSlot) {
        self.log("enter_shoes_state".to_string());
    }

    fn leave_shoes_state(&mut self, _player: PlayerSlot) {
        self.log("leave_shoes_state".to_string());
    }

    fn set_shoes(&mut self, _player: PlayerSlot, mode: ShoesMode) {
        self.log(format!("set_shoes{:?}", (mode,)));
    }

    fn turbo_dust(&mut self, _player: PlayerSlot) {
        self.log("turbo_dust".to_string());
    }

    fn left_foot_puff(&mut self, _player: PlayerSlot) {
        self.log("left_foot_puff".to_string());
    }

    fn right_foot_puff(&mut self, _player: PlayerSlot) {
        self.log("right_foot_puff".to_string());
    }

    fn step_at_frame(&mut self, _player: PlayerSlot, frame: f32, kind: i8) {
        self.log(format!("step_at_frame{:?}", (frame, kind,)));
    }

    fn step_variant_at_frame(&mut self, _player: PlayerSlot, frame: f32, kind: i8) {
        self.log(format!("step_variant_at_frame{:?}", (frame, kind,)));
    }

    fn puff_at(&mut self, _player: PlayerSlot, yaw: f32, speed: f32) {
        self.log(format!("puff_at{:?}", (yaw, speed,)));
    }

    fn puff_alternating(&mut self, _player: PlayerSlot) {
        self.log("puff_alternating".to_string());
    }

    fn play_voice(&mut self, _player: PlayerSlot, sound: i32, pitch: f32) {
        self.log(format!("play_voice{:?}", (sound, pitch,)));
    }

    fn play_voice_with_volume(&mut self, _player: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
        self.log(format!(
            "play_voice_with_volume{:?}",
            (sound, pitch, volume,)
        ));
    }

    fn stop_voice(&mut self, _player: PlayerSlot) {
        self.log("stop_voice".to_string());
    }

    fn refresh_footsteps(&mut self, _player: PlayerSlot) {
        self.log("refresh_footsteps".to_string());
    }

    fn state_from_flags(&mut self, _player: PlayerSlot, state: PlayerStateId) -> PlayerStateId {
        self.log(format!("state_from_flags{:?}", (state,)));
        PlayerStateId(self.int("state_from_flags") as i32)
    }

    fn set_modes(
        &mut self,
        _player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    ) {
        self.log(format!("set_modes{:?}", (animation, yaw, turn, physics,)));
    }

    fn set_wading_floor(&mut self, _player: PlayerSlot, value: u8) {
        self.log(format!("set_wading_floor{:?}", (value,)));
    }

    fn set_state(&mut self, _player: PlayerSlot, state: PlayerStateId) {
        self.log(format!("set_state{:?}", (state,)));
    }

    fn drone_state(&mut self, _player: PlayerSlot, _request: DroneRequest<'_>) -> PlayerStateId {
        self.log("drone_state".to_string());
        PlayerStateId(self.int("drone_state") as i32)
    }

    fn yaw_to_view(&mut self, _player: PlayerSlot) -> f32 {
        self.log("yaw_to_view".to_string());
        self.float("yaw_to_view")
    }

    fn cancel_held_jiggy_dance(&mut self, _player: PlayerSlot) {
        self.log("cancel_held_jiggy_dance".to_string());
    }

    fn will_take_fall_damage(&mut self, _player: PlayerSlot) -> bool {
        self.log("will_take_fall_damage".to_string());
        self.flag("will_take_fall_damage")
    }

    fn ready_for_duo(&mut self, _player: PlayerSlot) -> bool {
        self.log("ready_for_duo".to_string());
        self.flag("ready_for_duo")
    }

    fn take_off_shoes_and_swap(&mut self, _player: PlayerSlot) {
        self.log("take_off_shoes_and_swap".to_string());
    }

    fn reset_gravity(&mut self, _player: PlayerSlot) {
        self.log("reset_gravity".to_string());
    }

    fn disable_marker_collision(&mut self, _player: PlayerSlot) {
        self.log("disable_marker_collision".to_string());
    }

    fn enable_marker_collision(&mut self, _player: PlayerSlot) {
        self.log("enable_marker_collision".to_string());
    }

    fn ability_learned(&mut self, ability: AbilityId) -> bool {
        self.log(format!("ability_learned{:?}", (ability,)));
        self.flag("ability_learned")
    }

    fn use_ability(&mut self, ability: AbilityId) {
        self.log(format!("use_ability{:?}", (ability,)));
    }

    fn move_ready(&mut self, _player: PlayerSlot, which: MoveCheck) -> bool {
        self.log(format!("move_ready{:?}", (which,)));
        self.flag("move_ready")
    }

    fn is_dragon_kazooie(&mut self) -> bool {
        self.log("is_dragon_kazooie".to_string());
        self.flag("is_dragon_kazooie")
    }

    fn button_held(&mut self, _player: PlayerSlot, button: ControllerButton) -> bool {
        self.log(format!("button_held{:?}", (button,)));
        self.buttons.contains(&("button_held", button))
    }

    fn button_pressed(&mut self, _player: PlayerSlot, button: ControllerButton) -> bool {
        self.log(format!("button_pressed{:?}", (button,)));
        self.buttons.contains(&("button_pressed", button))
    }

    fn button_released(&mut self, _player: PlayerSlot, button: ControllerButton) -> bool {
        self.log(format!("button_released{:?}", (button,)));
        self.buttons.contains(&("button_released", button))
    }

    fn wants(&mut self, _player: PlayerSlot, intent: Intent) -> bool {
        self.log(format!("wants{:?}", (intent,)));
        self.flag("wants")
    }

    fn stick_angle_in_view(&mut self, _player: PlayerSlot) -> f32 {
        self.log("stick_angle_in_view".to_string());
        self.float("stick_angle_in_view")
    }

    fn drone_enter(&mut self, _player: PlayerSlot) {
        self.log("drone_enter".to_string());
    }

    fn drone_update(&mut self, _player: PlayerSlot) {
        self.log("drone_update".to_string());
    }

    fn drone_exit(&mut self, _player: PlayerSlot) {
        self.log("drone_exit".to_string());
    }

    fn drone_interrupt(&mut self, _player: PlayerSlot) {
        self.log("drone_interrupt".to_string());
    }

    fn enter_rest(&mut self, _player: PlayerSlot) {
        self.log("enter_rest".to_string());
    }

    fn leave_rest(&mut self, _player: PlayerSlot) {
        self.log("leave_rest".to_string());
    }

    fn update_rest(&mut self, _player: PlayerSlot) -> bool {
        self.log("update_rest".to_string());
        self.flag("update_rest")
    }

    fn state_after_rest(&mut self, _player: PlayerSlot) -> PlayerStateId {
        self.log("state_after_rest".to_string());
        PlayerStateId(self.int("state_after_rest") as i32)
    }

    fn answer_interrupt(&mut self, _player: PlayerSlot) {
        self.log("answer_interrupt".to_string());
    }

    fn answer_interrupt_carrying(&mut self, _player: PlayerSlot) {
        self.log("answer_interrupt_carrying".to_string());
    }

    fn start_blink_sequence(&mut self, _player: PlayerSlot, _sequence: BlinkSequence) {
        self.log("start_blink_sequence".to_string());
    }

    fn stop_blink_sequence(&mut self, _player: PlayerSlot) {
        self.log("stop_blink_sequence".to_string());
    }

    fn open_eyes(&mut self, _player: PlayerSlot) {
        self.log("open_eyes".to_string());
    }

    fn is_stable(&mut self, _player: PlayerSlot) -> bool {
        self.log("is_stable".to_string());
        self.flag("is_stable")
    }

    fn in_water(&mut self, _player: PlayerSlot) -> bool {
        self.log("in_water".to_string());
        self.flag("in_water")
    }

    fn about_to_land(&mut self, _player: PlayerSlot, max_height: i32) -> bool {
        self.log(format!("about_to_land{:?}", (max_height,)));
        self.ints
            .get("about_to_land")
            .is_some_and(|limit| i64::from(max_height) >= *limit)
    }

    fn is_falling_far(&mut self, _player: PlayerSlot) -> bool {
        self.log("is_falling_far".to_string());
        self.flag("is_falling_far")
    }

    fn sliding_on_steep(&mut self, _player: PlayerSlot) -> bool {
        self.log("sliding_on_steep".to_string());
        self.flag("sliding_on_steep")
    }

    fn align_to_floor_scaled(&mut self, _player: PlayerSlot, reversed: bool, scale: f32) {
        self.log(format!("align_to_floor_scaled{:?}", (reversed, scale,)));
    }

    fn animation_settings(&mut self) -> AnimationSettings {
        self.log("animation_settings".to_string());
        AnimationSettings::new(0)
    }

    fn frame_delta(&mut self) -> f32 {
        self.log("frame_delta".to_string());
        self.float("frame_delta")
    }
}

impl crate::actors::player::states::kazooie::die::KazooieMovesServices for BanjoSwimWorld {
    fn puff_low(&mut self, _player: PlayerSlot, yaw: f32, speed: f32) {
        self.log(format!("puff_low{:?}", (yaw, speed,)));
    }

    fn puff_cycle(&mut self, _player: PlayerSlot) {
        self.log("puff_cycle".to_string());
    }

    fn trigger_death(&mut self, _player: PlayerSlot) {
        self.log("trigger_death".to_string());
    }

    fn announce_death(&mut self, _player: PlayerSlot) {
        self.log("announce_death".to_string());
    }

    fn answer_death_interrupt(&mut self, _player: PlayerSlot) {
        self.log("answer_death_interrupt".to_string());
    }

    fn answer_interrupt_later(&mut self, _player: PlayerSlot) {
        self.log("answer_interrupt_later".to_string());
    }

    fn set_death_terminal_velocity(&mut self, _player: PlayerSlot) {
        self.log("set_death_terminal_velocity".to_string());
    }

    fn play_random_cry(&mut self, _player: PlayerSlot, pitch: f32) {
        self.log(format!("play_random_cry{:?}", (pitch,)));
    }

    fn play_death_cry_low(&mut self, _player: PlayerSlot) {
        self.log("play_death_cry_low".to_string());
    }

    fn play_step_sound(&mut self, _player: PlayerSlot) {
        self.log("play_step_sound".to_string());
    }

    fn rumble(&mut self, _player: PlayerSlot, _request: RumbleRequest) {
        self.log("rumble".to_string());
    }

    fn set_state_camera(&mut self, _player: PlayerSlot, mode: i32) {
        self.log(format!("set_state_camera{:?}", (mode,)));
    }

    fn clear_forced_camera(&mut self, _player: PlayerSlot) {
        self.log("clear_forced_camera".to_string());
    }

    fn dynamic_camera_of(&mut self, _player: PlayerSlot) -> Option<CameraRef> {
        unreachable!()
    }

    fn set_death_camera_height(&mut self, _camera: Option<CameraRef>, height: f32) {
        self.log(format!("set_death_camera_height{:?}", (height,)));
    }

    fn play_death_music(&mut self, _player: PlayerSlot) {
        self.log("play_death_music".to_string());
    }

    fn close_eyes(&mut self, _player: PlayerSlot) {
        self.log("close_eyes".to_string());
    }

    fn align_to_floor(&mut self, _player: PlayerSlot, reversed: bool) {
        self.log(format!("align_to_floor{:?}", (reversed,)));
    }

    fn reset_terminal_velocity(&mut self, _player: PlayerSlot) {
        self.log("reset_terminal_velocity".to_string());
    }

    fn play_effect_with_volume(
        &mut self,
        _player: PlayerSlot,
        sound: i32,
        pitch: f32,
        volume: i32,
    ) {
        self.log(format!(
            "play_effect_with_volume{:?}",
            (sound, pitch, volume,)
        ));
    }

    fn play_voice_random(
        &mut self,
        _player: PlayerSlot,
        sound: i32,
        pitch: (f32, f32),
        volume: (i32, i32),
    ) {
        self.log(format!("play_voice_random{:?}", (sound, pitch, volume,)));
    }

    fn send_to_marker(&mut self, _marker: MarkerId, _message: Message, argument: i32) -> i32 {
        self.log(format!("send_to_marker{:?}", (argument,)));
        self.int("send_to_marker") as i32
    }

    fn start_track(&mut self, track: i32) {
        self.log(format!("start_track{:?}", (track,)));
    }

    fn locked_player_state(&mut self, _player: PlayerSlot) -> PlayerStateId {
        self.log("locked_player_state".to_string());
        PlayerStateId(self.int("locked_player_state") as i32)
    }

    fn play_sound_plain(&mut self, _player: PlayerSlot, sound: i32, pitch: f32) {
        self.log(format!("play_sound_plain{:?}", (sound, pitch,)));
    }

    fn play_effect(&mut self, _player: PlayerSlot, sound: i32, pitch: f32) {
        self.log(format!("play_effect{:?}", (sound, pitch,)));
    }

    fn model_point(&mut self, _player: PlayerSlot) -> Vec3 {
        self.log("model_point".to_string());
        self.vector("model_point")
    }

    fn spawn_shock_sparks(&mut self, point: &Vec3) {
        self.log(format!("spawn_shock_sparks{:?}", (point,)));
    }

    fn frame_number(&mut self) -> i32 {
        self.log("frame_number".to_string());
        self.int("frame_number") as i32
    }

    fn allocate_source(&mut self) -> SourceId {
        unreachable!()
    }

    fn set_listener_mode(&mut self, _source: SourceId, _mode: ListenerMode) {
        self.log("set_listener_mode".to_string());
    }

    fn reinitialize_source(&mut self, _source: SourceId) {
        self.log("reinitialize_source".to_string());
    }

    fn set_release_policy(&mut self, _source: SourceId, _policy: ReleasePolicy) {
        self.log("set_release_policy".to_string());
    }

    fn set_source_sound(&mut self, _source: SourceId, sound: i32) {
        self.log(format!("set_source_sound{:?}", (sound,)));
    }

    fn set_pitch_sweep(&mut self, _source: SourceId, pitch: f32, limit: f32, speed: f32) {
        self.log(format!("set_pitch_sweep{:?}", (pitch, limit, speed,)));
    }

    fn play_source(&mut self, _source: SourceId) {
        self.log("play_source".to_string());
    }

    fn finish_source(&mut self, _source: SourceId) {
        self.log("finish_source".to_string());
    }

    fn start_knockback(&mut self, _player: PlayerSlot, mode: i32) {
        self.log(format!("start_knockback{:?}", (mode,)));
    }

    fn end_knockback(&mut self, _player: PlayerSlot) {
        self.log("end_knockback".to_string());
    }

    fn play_knockback_animation_with(
        &mut self,
        _player: PlayerSlot,
        animation: i32,
        range_end: f32,
        duration: f32,
        landing_duration: f32,
    ) {
        self.log(format!(
            "play_knockback_animation_with{:?}",
            (animation, range_end, duration, landing_duration,)
        ));
    }

    fn knocked_into_air(&mut self, _player: PlayerSlot) -> bool {
        self.log("knocked_into_air".to_string());
        self.flag("knocked_into_air")
    }

    fn knockback_done(&mut self, _player: PlayerSlot) -> bool {
        self.log("knockback_done".to_string());
        self.flag("knockback_done")
    }

    fn spring_puff_small(&mut self, _player: PlayerSlot) {
        self.log("spring_puff_small".to_string());
    }

    fn spring_puff_large(&mut self, _player: PlayerSlot) {
        self.log("spring_puff_large".to_string());
    }

    fn near_path_start(&mut self, _player: PlayerSlot, radius: f32) -> bool {
        self.log(format!("near_path_start{:?}", (radius,)));
        self.flag("near_path_start")
    }

    fn enter_wall_walk(&mut self, _player: PlayerSlot) {
        self.log("enter_wall_walk".to_string());
    }

    fn leave_wall_walk(&mut self, _player: PlayerSlot) {
        self.log("leave_wall_walk".to_string());
    }

    fn update_wall_walk(&mut self, _player: PlayerSlot) {
        self.log("update_wall_walk".to_string());
    }

    fn attach_to_clamber(&mut self, _player: PlayerSlot, from: &Vec3) -> bool {
        self.log(format!("attach_to_clamber{:?}", (from,)));
        self.flag("attach_to_clamber")
    }

    fn clamber_exit_point(&mut self, _player: PlayerSlot) -> Vec3 {
        self.log("clamber_exit_point".to_string());
        self.vector("clamber_exit_point")
    }

    fn state_has(
        &mut self,
        _player: PlayerSlot,
        state: PlayerStateId,
        _traits: StateTraits,
    ) -> bool {
        self.log(format!("state_has{:?}", (state,)));
        self.flag("state_has")
    }

    fn force_camera(&mut self, _player: PlayerSlot, mode: u8) {
        self.log(format!("force_camera{:?}", (mode,)));
    }

    fn slot_emitter(&mut self, slot: i32) -> EmitterId {
        unreachable!()
    }

    fn set_initial_rotation(&mut self, emitter: EmitterId, _x: i16, _y: i16, _z: i16) {
        self.log(format!("set_initial_rotation{:?}", (emitter,)));
    }

    fn set_emitter_asset(&mut self, emitter: EmitterId, asset: u16) {
        self.log(format!("set_emitter_asset{:?}", (emitter, asset,)));
    }

    fn run_wing_trail_script(&mut self, emitter: EmitterId, point: &Vec3) {
        self.log(format!("run_wing_trail_script{:?}", (emitter, point,)));
    }

    fn bone_position(&mut self, _player: PlayerSlot, bone: i32) -> Vec3 {
        self.log(format!("bone_position{:?}", (bone,)));
        self.vector("bone_position")
    }

    fn wing_whack_speed(&mut self, time: f32) -> f32 {
        self.log(format!("wing_whack_speed{:?}", (time,)));
        self.float("wing_whack_speed")
    }
}

impl crate::actors::player::states::swim_underwater::DiveServices for BanjoSwimWorld {
    fn swim_air(&mut self, _player: PlayerSlot, change: i32) {
        self.log(format!("swim_air{:?}", (change,)));
    }

    fn set_collision_mode(&mut self, _player: PlayerSlot, mode: CollisionMode) {
        self.log(format!("set_collision_mode{:?}", (mode,)));
    }

    fn reset_fall_limits(&mut self, _player: PlayerSlot) {
        self.log("reset_fall_limits".to_string());
    }

    fn party_mode(&mut self) -> PartyMode {
        self.log("party_mode".to_string());
        PartyMode(self.int("party_mode") as u8)
    }

    fn pair_apart(&mut self) -> bool {
        self.log("pair_apart".to_string());
        self.flag("pair_apart")
    }

    fn party_byte_death(&mut self) -> bool {
        self.log("party_byte_death".to_string());
        self.flag("party_byte_death")
    }

    fn launch_torpedo_partner(&mut self, _player: PlayerSlot) {
        self.log("launch_torpedo_partner".to_string());
    }

    fn set_duo_state(&mut self, _player: PlayerSlot, state: DuoState) {
        self.log(format!("set_duo_state{:?}", (state,)));
    }

    fn request_regroup(&mut self, _player: PlayerSlot) {
        self.log("request_regroup".to_string());
    }

    fn start_spin_out(
        &mut self,
        _player: PlayerSlot,
        animation: i32,
        duration: f32,
        turns: i32,
        first_person: i32,
    ) {
        self.log(format!(
            "start_spin_out{:?}",
            (animation, duration, turns, first_person,)
        ));
    }

    fn spin_out_step(&mut self, _player: PlayerSlot) -> i32 {
        self.log("spin_out_step".to_string());
        self.int("spin_out_step") as i32
    }

    fn end_spin_out(&mut self, _player: PlayerSlot) {
        self.log("end_spin_out".to_string());
    }

    fn play_knockback_animation(&mut self, _player: PlayerSlot, animation: i32, range_end: f32) {
        self.log(format!(
            "play_knockback_animation{:?}",
            (animation, range_end,)
        ));
    }

    fn bubble_trail_default(&mut self, _player: PlayerSlot, speed: f32, wide: bool) {
        self.log(format!("bubble_trail_default{:?}", (speed, wide,)));
    }

    fn play_step_cycle(&mut self, _player: PlayerSlot, pitch: f32) {
        self.log(format!("play_step_cycle{:?}", (pitch,)));
    }

    fn play_squawk(&mut self, _player: PlayerSlot) {
        self.log("play_squawk".to_string());
    }

    fn play_voice_random_pitch(
        &mut self,
        _player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
    ) {
        self.log(format!(
            "play_voice_random_pitch{:?}",
            (sound, pitch_min, pitch_max,)
        ));
    }

    fn air_bubbles_at(&mut self, _player: PlayerSlot, point: &Vec3, half_size: f32) -> EmitterId {
        self.log(format!("air_bubbles_at{:?}", (point, half_size,)));
        EmitterId(self.int("air_bubbles_at") as u32)
    }

    fn set_bubble_velocity_box(&mut self, emitter: EmitterId, low: [i32; 3], high: [i32; 3]) {
        self.log(format!(
            "set_bubble_velocity_box{:?}",
            (emitter, low, high,)
        ));
    }

    fn spawn_bubbles(&mut self, emitter: EmitterId, count: i32) {
        self.log(format!("spawn_bubbles{:?}", (emitter, count,)));
    }

    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        from: &Vec3,
        to: &Vec3,
        scale: f32,
        script: ParticleScriptRef,
    ) {
        self.log(format!(
            "run_particle_script{:?}",
            (emitter, from, to, scale, script,)
        ));
    }

    fn splash(&mut self, _player: PlayerSlot) {
        self.log("splash".to_string());
    }

    fn select_hit_reaction(&mut self, _player: PlayerSlot, kind: i32) {
        self.log(format!("select_hit_reaction{:?}", (kind,)));
    }

    fn hit_reaction_speed(&mut self, _player: PlayerSlot) -> f32 {
        self.log("hit_reaction_speed".to_string());
        self.float("hit_reaction_speed")
    }

    fn set_expression(&mut self, _player: PlayerSlot, expression: i32) {
        self.log(format!("set_expression{:?}", (expression,)));
    }

    fn set_transformation(&mut self, _player: PlayerSlot, id: i32) {
        self.log(format!("set_transformation{:?}", (id,)));
    }

    fn make_invulnerable_briefly(&mut self, _player: PlayerSlot) {
        self.log("make_invulnerable_briefly".to_string());
    }

    fn face_control_lock_target(&mut self, _player: PlayerSlot) {
        self.log("face_control_lock_target".to_string());
    }

    fn height_above_water(&mut self, _player: PlayerSlot) -> f32 {
        self.log("height_above_water".to_string());
        self.float("height_above_water")
    }

    fn set_physics_type(&mut self, _player: PlayerSlot, mode: PlayerPhysicsMode) {
        self.log(format!("set_physics_type{:?}", (mode,)));
    }

    fn enter_swim(&mut self, _player: PlayerSlot) {
        self.log("enter_swim".to_string());
    }

    fn leave_swim(&mut self, _player: PlayerSlot) {
        self.log("leave_swim".to_string());
    }

    fn swim_first_person(&mut self, _player: PlayerSlot, on: bool) {
        self.log(format!("swim_first_person{:?}", (on,)));
    }

    fn swim_first_person_with(&mut self, _player: PlayerSlot, on: bool, keep_banjo: i32) {
        self.log(format!("swim_first_person_with{:?}", (on, keep_banjo,)));
    }

    fn set_swim_decay(&mut self, _player: PlayerSlot, decay: f32) {
        self.log(format!("set_swim_decay{:?}", (decay,)));
    }

    fn set_swim_speed(&mut self, _player: PlayerSlot, speed: f32) {
        self.log(format!("set_swim_speed{:?}", (speed,)));
    }

    fn raise_swim_speed(&mut self, _player: PlayerSlot, speed: f32) {
        self.log(format!("raise_swim_speed{:?}", (speed,)));
    }

    fn steer_swim(&mut self, _player: PlayerSlot) {
        self.log("steer_swim".to_string());
    }

    fn pitch_swim(&mut self, _player: PlayerSlot) {
        self.log("pitch_swim".to_string());
    }

    fn push_swim(&mut self, _player: PlayerSlot) {
        self.log("push_swim".to_string());
    }

    fn near_surface(&mut self, _player: PlayerSlot) -> bool {
        self.log("near_surface".to_string());
        self.flag("near_surface")
    }

    fn swimming_high(&mut self, _player: PlayerSlot) -> bool {
        self.log("swimming_high".to_string());
        self.flag("swimming_high")
    }

    fn swim_stroke(&mut self, _player: PlayerSlot) -> SwimStroke {
        self.log("swim_stroke".to_string());
        match self.int("swim_stroke") {
            1 => SwimStroke::Glide,
            2 => SwimStroke::Paddle,
            3 => SwimStroke::Fast,
            _ => SwimStroke::None,
        }
    }

    fn set_model_height(&mut self, _player: PlayerSlot, height: f32) {
        self.log(format!("set_model_height{:?}", (height,)));
    }

    fn set_breath_mode(&mut self, _player: PlayerSlot, mode: i32) {
        self.log(format!("set_breath_mode{:?}", (mode,)));
    }

    fn set_breath_sounds(&mut self, _player: PlayerSlot, sounds_on: i32) {
        self.log(format!("set_breath_sounds{:?}", (sounds_on,)));
    }

    fn search_collision_again(&mut self, _player: PlayerSlot) {
        self.log("search_collision_again".to_string());
    }

    fn control_lock_top(&mut self, _player: PlayerSlot) -> ControlLock {
        self.log("control_lock_top".to_string());
        ControlLock(self.int("control_lock_top") as _)
    }

    fn looks_on_land(&mut self, _player: PlayerSlot) -> bool {
        self.log("looks_on_land".to_string());
        self.flag("looks_on_land")
    }

    fn wants_talon_torpedo(&mut self, _player: PlayerSlot) -> bool {
        self.log("wants_talon_torpedo".to_string());
        self.flag("wants_talon_torpedo")
    }

    fn frame_masked(&mut self, mask: i32) -> i32 {
        self.log(format!("frame_masked{:?}", (mask,)));
        self.int("frame_masked") as i32
    }
}

impl BanjoSwimServices for BanjoSwimWorld {
    fn swim_apart_and_backpack_free(&mut self, _player: PlayerSlot) -> bool {
        self.log("apart_and_backpack_free".to_string());
        self.flag("backpack_free")
    }

    fn swim_set_backpack_pose(&mut self, _player: PlayerSlot, pose: u32) {
        self.log(format!("set_backpack_pose{:?}", (pose,)));
    }
}
