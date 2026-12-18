//! The unit tests' stand-in world of the water's surface: a roster with one player, a log of every
//! service call and scripted answers; the services the four states never call stop the test.

#![allow(
    unused_imports,
    unused_variables,
    dead_code,
    clippy::too_many_lines,
    clippy::needless_pass_by_value
)]

use super::{BreathWaterServices, SwimSurfaceServices, SwimTablesWorld, TreadAnimations};
use crate::actors::player::appearance::face::BlinkSequence;
use crate::actors::player::input::{Intent, MoveCheck};
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::states::kazooie::swim::KazooieSwimServices;
use crate::actors::player::states::kazooie::{KazooieMovesWorld, KazooieServices};
use crate::actors::player::states::solo_tables::{SoloStateTables, SoloStateTablesWorld};
use crate::actors::player::{
    AbilityId, Player, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, Players,
    PlayersState, ShoesMode, TurnMode, YawUpdateMode,
};
use bt_assets::anim::AnimationSettings;
use bt_core::math::rng::Rng;
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::AnimationController;
use bt_render::animation::pose_cache::PoseCache;
use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};
use bt_render::particles::manager::EmitterId;

/// The only player of the world.
pub(super) const SLOT: PlayerSlot = PlayerSlot(0);

/// The world.
#[derive(Default)]
pub(super) struct SwimWorld {
    pub(super) players: Players<SwimWorld>,
    /// Every service call, in order, with its arguments.
    pub(super) log: Vec<String>,
    pub(super) rng: Rng,
    /// The answers of the services.
    pub(super) water: bool,
    pub(super) clamped: bool,
    pub(super) a_pressed: bool,
    pub(super) looks_on_land: bool,
    pub(super) first_person: bool,
    pub(super) wants_dive: bool,
    pub(super) apart: bool,
    pub(super) backpack_free: bool,
    pub(super) water_found: bool,
    pub(super) has_contact: bool,
    pub(super) can_dive: bool,
    pub(super) rest_done: bool,
    pub(super) masked: i32,
    pub(super) air: f32,
    pub(super) normal: Vec3,
    pub(super) water_height: f32,
    pub(super) height: f32,
    pub(super) table: [i16; 10],
    pub(super) drone_look: PlayerStateId,
    pub(super) after_rest: PlayerStateId,
}

impl SwimWorld {
    /// A world whose player has a controller.
    pub(super) fn new() -> Self {
        let mut world = SwimWorld::default();
        let mut player = Player::new(SLOT);
        player.animation.controller = Some(AnimationController::new(
            &mut PoseCache::new(),
            &AnimationSettings::new(0),
        ));
        world.players.slots[SLOT.index()] = Some(Box::new(player));
        world
    }

    /// The player.
    pub(super) fn me(&mut self) -> &mut Player<SwimWorld> {
        self.player_mut(SLOT)
    }

    /// The logged calls whose text starts with `name`.
    pub(super) fn calls(&self, name: &str) -> Vec<&str> {
        self.log
            .iter()
            .filter(|line| line.starts_with(name))
            .map(String::as_str)
            .collect()
    }

    fn note(&mut self, text: String) {
        self.log.push(text);
    }
}

impl PoseBuffers for SwimWorld {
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

impl AnimationEvaluator for SwimWorld {
    type Asset = ();
    fn animation_asset(&mut self, _: i16) -> Self::Asset {
        unreachable!()
    }
    fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
        unreachable!()
    }
}

impl PlayersState for SwimWorld {
    fn players(&self) -> &Players<Self> {
        &self.players
    }
    fn players_mut(&mut self) -> &mut Players<Self> {
        &mut self.players
    }
}

impl SoloStateTablesWorld for SwimWorld {
    fn solo_state_tables(&self) -> &SoloStateTables {
        unreachable!()
    }
}

impl KazooieMovesWorld for SwimWorld {
    fn claw_clamber_interrupt(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn shock_sparks(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
}

impl KazooieServices for SwimWorld {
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
        self.log
            .push(format!("voice_volume {_sound} {_pitch} {_volume}"));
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
        self.log.push(format!(
            "set_modes {} {} {} {}",
            _animation.0, _yaw.0, _turn.0, _physics.0
        ));
    }
    fn set_wading_floor(&mut self, _player: PlayerSlot, _value: u8) {
        unreachable!()
    }
    fn set_state(&mut self, _player: PlayerSlot, state: PlayerStateId) {
        self.log.push(format!("set_state {}", state.0));
    }
    fn drone_state(&mut self, _player: PlayerSlot, _request: DroneRequest<'_>) -> PlayerStateId {
        self.log.push("drone_look".into());
        self.drone_look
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
        self.a_pressed
    }
    fn button_released(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        unreachable!()
    }
    fn wants(&mut self, _player: PlayerSlot, _intent: Intent) -> bool {
        self.first_person
    }
    fn stick_angle_in_view(&mut self, _player: PlayerSlot) -> f32 {
        unreachable!()
    }
    fn drone_enter(&mut self, _player: PlayerSlot) {
        self.log.push("drone_enter".into());
    }
    fn drone_update(&mut self, _player: PlayerSlot) {
        self.log.push("drone_update".into());
    }
    fn drone_exit(&mut self, _player: PlayerSlot) {
        self.log.push("drone_exit".into());
    }
    fn drone_interrupt(&mut self, _player: PlayerSlot) {
        self.log.push("drone_interrupt".into());
    }
    fn enter_rest(&mut self, _player: PlayerSlot) {
        self.log.push("enter_rest".into());
    }
    fn leave_rest(&mut self, _player: PlayerSlot) {
        self.log.push("leave_rest".into());
    }
    fn update_rest(&mut self, _player: PlayerSlot) -> bool {
        self.log.push("update_rest".into());
        self.rest_done
    }
    fn state_after_rest(&mut self, _player: PlayerSlot) -> PlayerStateId {
        self.after_rest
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
        true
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
        AnimationSettings::new(0)
    }
    fn frame_delta(&mut self) -> f32 {
        unreachable!()
    }
}

impl KazooieSwimServices for SwimWorld {
    fn swim_rng_mut(&mut self) -> &mut Rng {
        &mut self.rng
    }
    fn swim_masked_frames(&mut self, mask: i32) -> i32 {
        self.note(format!("masked {mask}"));
        self.masked
    }
    fn set_collision_mode(&mut self, _: PlayerSlot, mode: i32) {
        self.note(format!("collision_mode {mode}"));
    }
    fn reset_fall_limits(&mut self, _: PlayerSlot) {
        self.note("reset_fall_limits".into());
    }
    fn swim_reset_gravity(&mut self, _: PlayerSlot) {
        self.note("reset_gravity".into());
    }
    fn swim_reset_terminal_velocity(&mut self, _: PlayerSlot) {
        self.note("reset_terminal_velocity".into());
    }
    fn swim_set_physics_mode(&mut self, _: PlayerSlot, mode: PlayerPhysicsMode) {
        self.note(format!("physics_mode {}", mode.0));
    }
    fn own_position(&mut self, _: PlayerSlot) -> Vec3 {
        unreachable!()
    }
    fn spawn_player_air_bubbles(&mut self, _: PlayerSlot, at: &Vec3, half_size: f32) -> EmitterId {
        self.note(format!("bubbles {} {} {} {half_size}", at.x, at.y, at.z));
        EmitterId(7)
    }
    fn set_emitter_velocity_box(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]) {
        self.note(format!("velocity_box {} {min:?} {max:?}", emitter.0));
    }
    fn start_emitter(&mut self, emitter: EmitterId, count: i32) {
        self.note(format!("start_emitter {} {count}", emitter.0));
    }
    fn spawn_player_ripple(&mut self, _: PlayerSlot, size: i32) {
        self.note(format!("ripple {size}"));
    }
    fn spawn_player_splash(&mut self, _: PlayerSlot, from_feet: i32) {
        self.note(format!("splash {from_feet}"));
    }
    fn force_camera(&mut self, _: PlayerSlot, mode: i32) {
        self.note(format!("force_camera {mode}"));
    }
    fn clear_forced_camera(&mut self, _: PlayerSlot) {
        self.note("clear_camera".into());
    }
    fn model_point(&mut self, _: PlayerSlot, point: i32) -> Vec3 {
        self.note(format!("model_point {point}"));
        Vec3::new(point as f32, 0.0, 0.0)
    }
    fn play_voice_random_pitch(&mut self, _: PlayerSlot, sound: i32, min: f32, max: f32) {
        self.note(format!("voice_pitch {sound} {min} {max}"));
    }
    fn play_voice_random(&mut self, _: PlayerSlot, sound: i32, _: f32, _: f32, _: i32, _: i32) {
        self.note(format!("voice_random {sound}"));
    }
    fn swim_set_state(&mut self, _: PlayerSlot, _: PlayerStateId) {
        unreachable!()
    }
    fn swim_is_stable(&mut self, _: PlayerSlot) -> bool {
        unreachable!()
    }
    fn swim_in_water(&mut self, _: PlayerSlot) -> bool {
        unreachable!()
    }
    fn swim_cancel_held_jiggy_dance(&mut self, _: PlayerSlot) {
        unreachable!()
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
        unreachable!()
    }
}

impl BreathWaterServices for SwimWorld {
    fn surface_water_found(&mut self, _: PlayerSlot) -> bool {
        self.water_found
    }
}

impl SwimSurfaceServices for SwimWorld {
    fn surface_pair_apart(&mut self, _: PlayerSlot) -> bool {
        self.apart
    }
    fn surface_apart_and_backpack_free(&mut self, _: PlayerSlot) -> bool {
        self.apart && self.backpack_free
    }
    fn surface_set_backpack_pose(&mut self, _: PlayerSlot, pose: u32) {
        self.note(format!("backpack {pose}"));
    }
    fn surface_air_fraction(&mut self) -> f32 {
        self.air
    }
    fn surface_can_dive(&mut self, _: PlayerSlot) -> bool {
        self.can_dive
    }
    fn wants_dive(&mut self, _: PlayerSlot) -> bool {
        self.wants_dive
    }
    fn surface_has_contact(&mut self, _: PlayerSlot) -> bool {
        self.has_contact
    }
    fn surface_contact_normal(&mut self, _: PlayerSlot) -> Vec3 {
        self.normal
    }
    fn surface_water_height(&mut self, _: PlayerSlot) -> f32 {
        self.water_height
    }
    fn surface_position_height(&mut self, _: PlayerSlot) -> f32 {
        self.height
    }
    fn surface_set_dive_cooldown(&mut self, _: PlayerSlot, seconds: f32) {
        self.note(format!("dive_cooldown {seconds}"));
    }
}

impl SwimTablesWorld for SwimWorld {
    fn tread_animations(&self) -> TreadAnimations {
        TreadAnimations(self.table)
    }
}

impl crate::actors::player::states::kazooie::rest_stubs::UnreachableRestWorld for SwimWorld {}
