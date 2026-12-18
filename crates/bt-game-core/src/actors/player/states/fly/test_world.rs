//! A stand-in world for the unit tests of the Banjo-Kazooie flight states (the hook rows, the session, the
//! phases): its services are never called, the tests only
//! compare function pointers. Generated from the traits' signatures by the worker's
//! `scripts/gen_test_world.py`.

#![allow(unused_imports, dead_code, clippy::too_many_lines)]

use crate::actors::framework::world::EngineWorld;
use crate::actors::framework::world::ParticleScriptRef;
use crate::actors::player::FirstPersonMode;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::input::Intent;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::movement::flight::SfxHandle;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::states::feathery_flap::FlightCalls;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, Players,
    PlayersState, TurnMode, YawUpdateMode,
};
use crate::subsystems::camera::shakes::ShakeAxis;
use crate::world::manager::MapId;
use bt_assets::anim::AnimationSettings;
use bt_audio::sfx::{ListenerMode, ReleasePolicy, SourceId};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::{
    AnimationEvaluator, ControllerTiming, PoseBuffers, PoseHandle, PosedModelDrawing,
};
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

/// A world whose services stop the test when called, unless the test turns `recording` on: then each
/// service logs its name with what the test's `probe` reads of the world at that moment (the order of a
/// service call and a write of the player's block is seen only so), and answers the default.
pub(crate) struct TestWorld {
    pub(crate) players: Players<TestWorld>,
    pub(crate) data: crate::actors::player::movement::MovementData,
    pub(crate) settings: bt_assets::anim::AnimationSettings,
    pub(crate) frame: bt_core::time::FrameTime,
    pub(crate) recording: bool,
    /// What the services that answer a bool / an i32 answer while recording.
    pub(crate) answer_bool: bool,
    pub(crate) integer: i32,
    /// What the services that answer a vector answer.
    pub(crate) vector: Vec3,
    /// What the services that answer a float answer (the frame's delta).
    pub(crate) delta: f32,
    /// The state the last `set_state` was given.
    pub(crate) last_state: Option<PlayerStateId>,
    pub(crate) probe: fn(&TestWorld) -> u64,
    pub(crate) log: Vec<(&'static str, u64)>,
}

impl Default for TestWorld {
    fn default() -> Self {
        Self {
            players: Players::default(),
            data: Default::default(),
            settings: Default::default(),
            frame: Default::default(),
            recording: false,
            answer_bool: false,
            integer: 0,
            vector: Vec3::ZERO,
            delta: 0.0,
            last_state: None,
            probe: |_| 0,
            log: Vec::new(),
        }
    }
}

impl TestWorld {
    /// A recording world with one player (slot 0, with a primary controller) and the probe.
    pub(crate) fn watching(probe: fn(&TestWorld) -> u64) -> TestWorld {
        let mut world = TestWorld::default();
        let mut player = crate::actors::player::Player::new(PlayerSlot(0));
        let mut cache = bt_render::animation::pose_cache::PoseCache::new();
        player.animation.controller = Some(
            bt_render::animation::controller::AnimationController::new(&mut cache, &world.settings),
        );
        world.players.slots[0] = Some(Box::new(player));
        world.players.state_table = (0..0x100)
            .map(|id| crate::actors::player::StateRow {
                id,
                class: crate::actors::player::StateClass(0),
                traits: crate::actors::player::StateTraits(0),
            })
            .collect();
        // the sine table of the unit tests of the player's states (`f32::sin`, not the game's table)
        let words: Vec<u32> = (0..bt_core::math::trig::SINE_TABLE_LEN)
            .map(|k| match k {
                0 | 1024 => 0.0_f32.to_bits(),
                512 => 1.0_f32.to_bits(),
                1536 => (-1.0_f32).to_bits(),
                _ => (k as f32 * std::f32::consts::TAU
                    / bt_core::math::trig::SINE_TABLE_LEN as f32)
                    .sin()
                    .to_bits(),
            })
            .collect();
        bt_core::math::trig::SineTable::from_words(&words)
            .expect("2048 words")
            .install();
        world.recording = true;
        world.probe = probe;
        world
    }

    /// The player of slot 0.
    pub(crate) fn me(&mut self) -> &mut crate::actors::player::Player<TestWorld> {
        self.players.slots[0].as_deref_mut().expect("the player")
    }

    /// What the probe read when the service `name` was first called.
    pub(crate) fn seen(&self, name: &str) -> u64 {
        self.log
            .iter()
            .find(|(called, _)| *called == name)
            .unwrap_or_else(|| panic!("{name} was not called"))
            .1
    }

    /// What the probe read when the service `name` was last called.
    pub(crate) fn seen_last(&self, name: &str) -> u64 {
        self.log
            .iter()
            .rev()
            .find(|(called, _)| *called == name)
            .unwrap_or_else(|| panic!("{name} was not called"))
            .1
    }

    fn visit(&mut self, name: &'static str) {
        if !self.recording {
            unreachable!();
        }
        let seen = (self.probe)(self);
        self.log.push((name, seen));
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

impl crate::actors::player::states::beak_barge::AttackServices for TestWorld {
    fn button_held(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        self.visit("button_held");
        self.answer_bool
    }
    fn ability_learned(&mut self, _ability: AbilityId) -> bool {
        self.visit("ability_learned");
        self.answer_bool
    }
    fn apply_walk_speed(&mut self, _player: PlayerSlot) {
        self.visit("apply_walk_speed");
    }
    fn reset_gravity(&mut self, _player: PlayerSlot) {
        self.visit("reset_gravity");
    }
    fn reset_terminal_velocity(&mut self, _player: PlayerSlot) {
        self.visit("reset_terminal_velocity");
    }
    fn impact_shake_quiet(&mut self, _player: PlayerSlot, _strength: i32, _duration: i32) {
        self.visit("impact_shake_quiet");
    }
    fn step(&mut self, _player: PlayerSlot, _kind: i8) {
        self.visit("step");
    }
    fn landing_rings(&mut self, _player: PlayerSlot, _height: f32) {
        self.visit("landing_rings");
    }
    fn about_to_land(&mut self, _player: PlayerSlot, _max_height: i32) -> bool {
        self.visit("about_to_land");
        self.answer_bool
    }
    fn play_voice(&mut self, _player: PlayerSlot, _sound: i32, _pitch: f32) {
        self.visit("play_voice");
    }
    fn rumble(&mut self, _player: PlayerSlot, _request: RumbleRequest) {
        self.visit("rumble");
    }
    fn fall_damage(&mut self, _player: PlayerSlot) -> (i32, i32) {
        self.visit("fall_damage");
        Default::default()
    }
    fn button_pressed(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        self.visit("button_pressed");
        self.answer_bool
    }
    fn jump_state(&mut self, _player: PlayerSlot) -> PlayerStateId {
        self.visit("jump_state");
        Default::default()
    }
    fn refresh_footsteps(&mut self, _player: PlayerSlot) {
        self.visit("refresh_footsteps");
    }
    fn set_expression(&mut self, _player: PlayerSlot, _expression: i32) {
        self.visit("set_expression");
    }
    fn set_dust_mode(&mut self, _player: PlayerSlot, _mode: i32) {
        self.visit("set_dust_mode");
    }
    fn save_hit_spheres(&mut self, _player: PlayerSlot) {
        self.visit("save_hit_spheres");
    }
    fn restore_hit_spheres(&mut self, _player: PlayerSlot) {
        self.visit("restore_hit_spheres");
    }
    fn set_hit_radius(&mut self, _player: PlayerSlot, _sphere: i32, _radius: f32) {
        self.visit("set_hit_radius");
    }
    fn set_hit_bone(&mut self, _player: PlayerSlot, _sphere: i32, _bone: i32) {
        self.visit("set_hit_bone");
    }
    fn set_hit_height(&mut self, _player: PlayerSlot, _sphere: i32, _height: f32) {
        self.visit("set_hit_height");
    }
    fn set_hit_orbit(
        &mut self,
        _player: PlayerSlot,
        _sphere: i32,
        _pitch: f32,
        _angle: f32,
        _radius: f32,
    ) {
        self.visit("set_hit_orbit");
    }
    fn clear_hit_anchor(&mut self, _player: PlayerSlot, _sphere: i32) {
        self.visit("clear_hit_anchor");
    }
    fn previous_state(&mut self, _player: PlayerSlot) -> PlayerStateId {
        self.visit("previous_state");
        Default::default()
    }
    fn fall_mode(&mut self, _player: PlayerSlot) -> i32 {
        self.visit("fall_mode");
        self.integer
    }
    fn set_fall_mode(&mut self, _player: PlayerSlot, _mode: i32) {
        self.visit("set_fall_mode");
    }
    fn displacement(&mut self, _player: PlayerSlot) -> Vec3 {
        self.visit("displacement");
        self.vector
    }
    fn invulnerability_state(&mut self, _player: PlayerSlot) -> u8 {
        self.visit("invulnerability_state");
        Default::default()
    }
    fn make_invulnerable(&mut self, _player: PlayerSlot, _time: f32) {
        self.visit("make_invulnerable");
    }
    fn position(&mut self, _player: PlayerSlot) -> Vec3 {
        self.visit("position");
        self.vector
    }
    fn button_released(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        self.visit("button_released");
        self.answer_bool
    }
    fn frame_delta(&mut self) -> f32 {
        self.visit("frame_delta");
        self.delta
    }
    fn animation_settings(&mut self) -> AnimationSettings {
        self.visit("animation_settings");
        Default::default()
    }
    fn set_modes(
        &mut self,
        _player: PlayerSlot,
        _animation: PlayerAnimUpdateMode,
        _yaw: YawUpdateMode,
        _turn: TurnMode,
        _physics: PlayerPhysicsMode,
    ) {
        self.visit("set_modes");
    }
    fn set_state(&mut self, _player: PlayerSlot, _state: PlayerStateId) {
        self.visit("set_state");
        self.last_state = Some(_state);
    }
    fn is_stable(&mut self, _player: PlayerSlot) -> bool {
        self.visit("is_stable");
        self.answer_bool
    }
    fn in_water(&mut self, _player: PlayerSlot) -> bool {
        self.visit("in_water");
        self.answer_bool
    }
    fn use_ability(&mut self, _ability: AbilityId) {
        self.visit("use_ability");
    }
    fn play_squawk(&mut self, _player: PlayerSlot) {
        self.visit("play_squawk");
    }
    fn play_voice_with_volume(
        &mut self,
        _player: PlayerSlot,
        _sound: i32,
        _pitch: f32,
        _volume: i32,
    ) {
        self.visit("play_voice_with_volume");
    }
    fn play_effect_with_volume(
        &mut self,
        _player: PlayerSlot,
        _sound: i32,
        _pitch: f32,
        _volume: i32,
    ) {
        self.visit("play_effect_with_volume");
    }
    fn area_hit_at_player(&mut self, _player: PlayerSlot, _radius: f32) {
        self.visit("area_hit_at_player");
    }
}

impl crate::actors::player::states::answers::StateAnswers for TestWorld {
    fn answer_interrupt(&mut self, _player: PlayerSlot) {
        self.visit("answer_interrupt");
    }
    fn answer_interrupt_later(&mut self, _player: PlayerSlot) {
        unreachable!("the flight states do not defer an interrupt through this world's answers")
    }
    fn answer_interrupt_carrying(&mut self, _player: PlayerSlot) {
        unreachable!("the flight states do not carry through this world's answers")
    }
    fn drone_state(
        &mut self,
        _player: PlayerSlot,
        _request: crate::actors::player::state_machine::DroneRequest<'_>,
    ) -> PlayerStateId {
        unreachable!("the flight states ask no drone state")
    }
    fn state_from_flags(&mut self, _player: PlayerSlot, _state: PlayerStateId) -> PlayerStateId {
        unreachable!("the flight states ask no state from the flags")
    }
    fn attack_state(
        &mut self,
        _player: PlayerSlot,
        _state: PlayerStateId,
        _in_air: bool,
    ) -> PlayerStateId {
        unreachable!("the flight states ask no attack state")
    }
}

impl crate::actors::player::states::feathery_flap::FlightServices for TestWorld {
    fn reset_fall_height(&mut self, _player: PlayerSlot) {
        self.visit("reset_fall_height");
    }
    fn set_expression_after(&mut self, _player: PlayerSlot, _expression: i32, _delay: f32) {
        self.visit("set_expression_after");
    }
    fn set_expression_soon(&mut self, _player: PlayerSlot, _expression: i32) {
        self.visit("set_expression_soon");
    }
    fn set_leg_pose(&mut self, _player: PlayerSlot, _pose: i32) {
        self.visit("set_leg_pose");
    }

    fn play_sound_plain(&mut self, _player: PlayerSlot, _sound: i32, _pitch: f32) {
        self.visit("play_sound_plain");
    }
    fn play_effect(&mut self, _player: PlayerSlot, _sound: i32, _pitch: f32) {
        self.visit("play_effect");
    }
    fn next_float_in(&mut self, _low: f32, _high: f32) -> f32 {
        self.visit("next_float_in");
        self.delta
    }
    fn state_from_buttons(&mut self, _player: PlayerSlot, _state: PlayerStateId) -> PlayerStateId {
        self.visit("state_from_buttons");
        Default::default()
    }
    fn pivot_height(&mut self, _player: PlayerSlot) -> f32 {
        self.visit("pivot_height");
        self.delta
    }
    fn set_pivot_height(&mut self, _player: PlayerSlot, _height: f32) {
        self.visit("set_pivot_height");
    }
    fn add_y(&mut self, _player: PlayerSlot, _dy: f32) {
        self.visit("add_y");
    }

    fn frame_number(&mut self) -> i32 {
        self.visit("frame_number");
        self.integer
    }
    fn allocate_source(&mut self) -> SourceId {
        self.visit("allocate_source");
        Default::default()
    }
    fn set_listener_mode(&mut self, _source: SourceId, _mode: ListenerMode) {
        self.visit("set_listener_mode");
    }
    fn reinitialize_source(&mut self, _source: SourceId) {
        self.visit("reinitialize_source");
    }
    fn set_release_policy(&mut self, _source: SourceId, _policy: ReleasePolicy) {
        self.visit("set_release_policy");
    }
    fn set_source_sound(&mut self, _source: SourceId, _sound: i32) {
        self.visit("set_source_sound");
    }
    fn set_pitch_sweep(&mut self, _source: SourceId, _pitch: f32, _limit: f32, _speed: f32) {
        self.visit("set_pitch_sweep");
    }
    fn play_source(&mut self, _source: SourceId) {
        self.visit("play_source");
    }
    fn finish_source(&mut self, _source: SourceId) {
        self.visit("finish_source");
    }
}
impl FlightCalls for TestWorld {
    fn stick_angle_in_view(&mut self, _player: PlayerSlot) -> f32 {
        self.visit("stick_angle_in_view");
        self.delta
    }
    fn will_take_fall_damage(&mut self, _player: PlayerSlot) -> bool {
        self.visit("will_take_fall_damage");
        self.answer_bool
    }
    fn wants(&mut self, _player: PlayerSlot, _intent: Intent) -> bool {
        self.visit("wants");
        self.answer_bool
    }
    fn can_grip_grab(&mut self, _player: PlayerSlot) -> bool {
        self.visit("can_grip_grab");
        self.answer_bool
    }
    fn play_sound(&mut self, _player: PlayerSlot, _sound: i32, _pitch: f32, _volume: i32) {
        self.visit("play_sound");
    }
    fn spawn_player_sparkle(&mut self, _player: PlayerSlot) {
        self.visit("spawn_player_sparkle");
    }
}

impl crate::actors::player::movement::flight::FlightWorld for TestWorld {
    fn shot_direction(&mut self, _player: PlayerSlot) -> Vec3 {
        self.visit("shot_direction");
        self.vector
    }
    fn view_direction(&mut self, _player: PlayerSlot) -> Vec3 {
        self.visit("view_direction");
        self.vector
    }
    fn view_angles(&mut self, _player: PlayerSlot) -> Vec3 {
        self.visit("view_angles");
        self.vector
    }
    fn camera_rotation(&mut self, _player: PlayerSlot) -> Vec3 {
        self.visit("camera_rotation");
        self.vector
    }
    fn player_count(&mut self) -> i32 {
        self.visit("player_count");
        self.integer
    }
    fn current_map(&mut self) -> MapId {
        self.visit("current_map");
        Default::default()
    }
    fn spend_item(
        &mut self,
        _state: &mut i32,
        _failure: i32,
        _success: i32,
        _item: i32,
        _amount: i32,
    ) {
        self.visit("spend_item");
    }
    fn allocate_sound(&mut self) -> Option<SfxHandle> {
        self.visit("allocate_sound");
        Default::default()
    }
    fn finish_sound(&mut self, _sound: SfxHandle) {
        self.visit("finish_sound");
    }
    fn set_sound_listener_mode(&mut self, _sound: Option<SfxHandle>, _mode: ListenerMode) {
        self.visit("set_sound_listener_mode");
    }
    fn set_sound_pitch(&mut self, _sound: SfxHandle, _pitch: f32) {
        self.visit("set_sound_pitch");
    }
    fn set_sound_volume(&mut self, _sound: SfxHandle, _volume: u32) {
        self.visit("set_sound_volume");
    }
    fn sound_is_playing(&mut self, _sound: SfxHandle) -> bool {
        self.visit("sound_is_playing");
        self.answer_bool
    }
    fn set_sound_effect(&mut self, _sound: SfxHandle, _effect: i32) {
        self.visit("set_sound_effect");
    }
    fn set_sound_release_policy(&mut self, _sound: SfxHandle, _policy: i32) {
        self.visit("set_sound_release_policy");
    }
    fn play_sound(&mut self, _sound: SfxHandle) {
        self.visit("play_sound");
    }
    fn shake_camera_at(&mut self, _axis: ShakeAxis, _amplitude: f32, _decay: f32, _at: &Vec3) {
        self.visit("shake_camera_at");
    }
    fn play_animation_once(&mut self, _player: PlayerSlot, _animation: i32, _duration: f32) {
        self.visit("play_animation_once");
    }
    fn animation_stopped(&mut self, _player: PlayerSlot) -> bool {
        self.visit("animation_stopped");
        self.answer_bool
    }
    fn play_step_sound(&mut self, _player: PlayerSlot, _second_list: bool) {
        self.visit("play_step_sound");
    }
    fn rumble(&mut self, _player: PlayerSlot, _request: RumbleRequest) {
        self.visit("rumble");
    }
    fn set_modes(
        &mut self,
        _player: PlayerSlot,
        _animation: PlayerAnimUpdateMode,
        _yaw: YawUpdateMode,
        _turn: TurnMode,
        _physics: PlayerPhysicsMode,
    ) {
        self.visit("set_modes");
    }
    fn force_camera(&mut self, _player: PlayerSlot, _camera: u8) {
        self.visit("force_camera");
    }
    fn clear_forced_camera(&mut self, _player: PlayerSlot) {
        self.visit("clear_forced_camera");
    }
    fn set_flying_camera(&mut self, _player: PlayerSlot, _distance: f32, _limit: f32, _speed: f32) {
        self.visit("set_flying_camera");
    }
    fn disable_marker_collision(&mut self, _player: PlayerSlot) {
        self.visit("disable_marker_collision");
    }
    fn enable_marker_collision(&mut self, _player: PlayerSlot) {
        self.visit("enable_marker_collision");
    }
    fn set_state(&mut self, _player: PlayerSlot, _state: PlayerStateId) {
        self.visit("set_state");
        self.last_state = Some(_state);
    }
    fn ability_learned(&mut self, _ability: i32) -> bool {
        self.visit("ability_learned");
        self.answer_bool
    }
    fn set_first_person(&mut self, _player: PlayerSlot, _mode: FirstPersonMode) {
        self.visit("set_first_person");
    }
}

impl crate::actors::player::states::fly::FlightStateServices for TestWorld {
    fn set_offset_height(&mut self, _player: PlayerSlot, _height: f32) {
        self.visit("set_offset_height");
    }
    fn set_collision_size(&mut self, _player: PlayerSlot, _lift: f32, _radius: f32) {
        self.visit("set_collision_size");
    }
    fn reset_collision_size(&mut self, _player: PlayerSlot) {
        self.visit("reset_collision_size");
    }
    fn set_collision_mode(&mut self, _player: PlayerSlot, _mode: CollisionMode) {
        self.visit("set_collision_mode");
    }
    fn level_out(&mut self, _player: PlayerSlot) {
        self.visit("level_out");
    }
    fn align_to_floor(&mut self, _player: PlayerSlot, _reversed: bool) {
        self.visit("align_to_floor");
    }
    fn set_hit_origin(&mut self, _player: PlayerSlot, _origin: &Vec3) {
        self.visit("set_hit_origin");
    }
    fn burst_from_script(&mut self, _at: &Vec3, _script: ParticleScriptRef) {
        self.visit("burst_from_script");
    }
    fn use_feather(&mut self, _player: PlayerSlot) {
        self.visit("use_feather");
    }
    fn is_aiming_eggs(&mut self, _player: PlayerSlot) -> bool {
        self.visit("is_aiming_eggs");
        self.answer_bool
    }
    fn first_person_off(&mut self, _player: PlayerSlot) {
        self.visit("first_person_off");
    }
    fn can_beak_bomb(&mut self, _player: PlayerSlot) -> bool {
        self.visit("can_beak_bomb");
        self.answer_bool
    }
    fn set_dive_camera(&mut self, _player: PlayerSlot, _direction: &Vec3) {
        self.visit("set_dive_camera");
    }
    fn set_flying_camera_flag(&mut self, _player: PlayerSlot, _flag: i32) {
        self.visit("set_flying_camera_flag");
    }
    fn set_death_camera(&mut self, _player: PlayerSlot, _height: f32) {
        self.visit("set_death_camera");
    }
    fn set_state_camera(&mut self, _player: PlayerSlot, _mode: i32) {
        self.visit("set_state_camera");
    }
    fn play_effect_random(
        &mut self,
        _player: PlayerSlot,
        _sound: i32,
        _pitch_min: f32,
        _pitch_max: f32,
        _volume_min: i32,
        _volume_max: i32,
    ) {
        self.visit("play_effect_random");
    }
    fn play_voice_random(
        &mut self,
        _player: PlayerSlot,
        _sound: i32,
        _pitch_min: f32,
        _pitch_max: f32,
        _volume_min: i32,
        _volume_max: i32,
    ) {
        self.visit("play_voice_random");
    }
    fn play_random_cry(&mut self, _player: PlayerSlot, _pitch: f32) {
        self.visit("play_random_cry");
    }
    fn place_effect_source(&mut self, _player: PlayerSlot) {
        self.visit("place_effect_source");
    }
    fn stop_voice(&mut self, _player: PlayerSlot) {
        self.visit("stop_voice");
    }
    fn stop_effect_source(&mut self, _player: PlayerSlot) {
        self.visit("stop_effect_source");
    }
    fn puff_low(&mut self, _player: PlayerSlot, _yaw: f32, _speed: f32) {
        self.visit("puff_low");
    }
    fn puff_cycle(&mut self, _player: PlayerSlot) {
        self.visit("puff_cycle");
    }
    fn change_health(&mut self, _player: PlayerSlot, _delta: i32) {
        self.visit("change_health");
    }
    fn health(&mut self, _player: PlayerSlot) -> i32 {
        self.visit("health");
        self.integer
    }
    fn announce_death(&mut self, _player: PlayerSlot) {
        self.visit("announce_death");
    }
    fn trigger_death(&mut self, _player: PlayerSlot) {
        self.visit("trigger_death");
    }
    fn play_death_music(&mut self, _player: PlayerSlot) {
        self.visit("play_death_music");
    }
    fn member_died(&mut self) -> i32 {
        self.visit("member_died");
        self.integer
    }
    fn floor_normal(&mut self, _player: PlayerSlot) -> Vec3 {
        self.visit("floor_normal");
        self.vector
    }
    fn contact_normal(&mut self, _player: PlayerSlot) -> Vec3 {
        self.visit("contact_normal");
        self.vector
    }
    fn contact_flags(&mut self, _player: PlayerSlot) -> u32 {
        self.visit("contact_flags");
        Default::default()
    }
    fn face_control_lock_target(&mut self, _player: PlayerSlot) {
        self.visit("face_control_lock_target");
    }
    fn control_lock_active(&mut self, _player: PlayerSlot) -> bool {
        self.visit("control_lock_active");
        self.answer_bool
    }
    fn cancel_held_jiggy_dance(&mut self, _player: PlayerSlot) {
        self.visit("cancel_held_jiggy_dance");
    }
    fn drone_enter(&mut self, _player: PlayerSlot) {
        self.visit("drone_enter");
    }
    fn drone_update(&mut self, _player: PlayerSlot) {
        self.visit("drone_update");
    }
    fn drone_exit(&mut self, _player: PlayerSlot) {
        self.visit("drone_exit");
    }
    fn drone_interrupt(&mut self, _player: PlayerSlot) {
        self.visit("drone_interrupt");
    }
    fn drone_mode(&mut self, _player: PlayerSlot) -> i32 {
        self.visit("drone_mode");
        self.integer
    }
    fn answer_interrupt_later(&mut self, _player: PlayerSlot) {
        self.visit("answer_interrupt_later");
    }
}

impl crate::actors::player::movement::MovementDataAccess for TestWorld {
    fn movement_data(&self) -> &crate::actors::player::movement::MovementData {
        &self.data
    }
}

/// The state hook of the stand-in world.
pub(crate) type Hook = crate::actors::player::StateHook<TestWorld>;

/// Whether the getter hands out `exit`, `enter`, `update` and `interrupt` for its four scripts, in
/// that order (a table with two hooks swapped fails).
pub(crate) fn names_the_four(
    getter: fn(crate::actors::player::StateScript) -> Hook,
    exit: Hook,
    enter: Hook,
    update: Hook,
    interrupt: Hook,
) {
    use crate::actors::player::StateScript;
    for (script, expected) in [
        (StateScript::Exit, exit),
        (StateScript::Enter, enter),
        (StateScript::Update, update),
        (StateScript::Interrupt, interrupt),
    ] {
        let got = getter(script);
        assert!(std::ptr::fn_addr_eq(got, expected), "{script:?}");
    }
}
