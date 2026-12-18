//! A stand-in world for the unit tests of the state tables of the unit (the trot's rest, knocked-back and
//! drone states, the shoes' states and the wonderwing): its services are never called, the tests only
//! compare function pointers. Generated from the traits' signatures by the worker's
//! `scripts/gen_test_world.py`.

#![allow(unused_imports, dead_code, clippy::too_many_lines)]

use crate::actors::framework::world::EngineWorld;
use crate::actors::player::input::Intent;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::states::talon_trot::{
    TalonTrotEffects, TalonTrotShoesServices, TalonTrotSituations, TalonTrotStates,
};
use crate::actors::player::states::wonderwing::WonderwingServices;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, Players, PlayersState,
    ShoesMode, TurnMode, YawUpdateMode,
};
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
    pub(crate) settings: bt_assets::anim::AnimationSettings,
    pub(crate) frame: bt_core::time::FrameTime,
    pub(crate) recording: bool,
    /// What the services that answer a bool / an i32 answer while recording.
    pub(crate) answer_bool: bool,
    pub(crate) integer: i32,
    pub(crate) probe: fn(&TestWorld) -> u64,
    pub(crate) log: Vec<(&'static str, u64)>,
}

impl Default for TestWorld {
    fn default() -> Self {
        Self {
            players: Players::default(),
            settings: Default::default(),
            frame: Default::default(),
            recording: false,
            answer_bool: false,
            integer: 0,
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

impl crate::actors::player::states::talon_trot::TalonTrotStates for TestWorld {
    fn set_physics_mode(&mut self, _player: PlayerSlot, _mode: PlayerPhysicsMode) {
        self.visit("set_physics_mode");
    }
    fn falling_far(&mut self, _player: PlayerSlot) -> bool {
        self.visit("falling_far");
        self.answer_bool
    }
    fn sliding_on_steep(&mut self, _player: PlayerSlot) -> bool {
        self.visit("sliding_on_steep");
        self.answer_bool
    }
    fn will_take_fall_damage(&mut self, _player: PlayerSlot) -> bool {
        self.visit("will_take_fall_damage");
        self.answer_bool
    }
    fn is_locked(&mut self, _player: PlayerSlot) -> bool {
        self.visit("is_locked");
        self.answer_bool
    }
    fn can_take_off(&mut self, _player: PlayerSlot) -> bool {
        self.visit("can_take_off");
        self.answer_bool
    }
    fn on_material_e00(&mut self, _player: PlayerSlot) -> bool {
        self.visit("on_material_e00");
        self.answer_bool
    }
    fn on_surface_kind_18(&mut self, _player: PlayerSlot) -> bool {
        self.visit("on_surface_kind_18");
        self.answer_bool
    }
    fn wants(&mut self, _player: PlayerSlot, _intent: Intent) -> bool {
        self.visit("wants");
        self.answer_bool
    }
    fn request_drone(&mut self, _player: PlayerSlot, _request: DroneRequest<'_>) -> PlayerStateId {
        self.visit("request_drone");
        Default::default()
    }
    fn attach_to_clamber(&mut self, _player: PlayerSlot, _point: &Vec3) -> bool {
        self.visit("attach_to_clamber");
        self.answer_bool
    }
    fn stick_angle_in_view(&mut self, _player: PlayerSlot) -> f32 {
        self.visit("stick_angle_in_view");
        Default::default()
    }
    fn floor_normal(&mut self, _player: PlayerSlot) -> Vec3 {
        self.visit("floor_normal");
        Default::default()
    }
    fn set_wading_floor(&mut self, _player: PlayerSlot, _value: u8) {
        self.visit("set_wading_floor");
    }
}

impl crate::actors::player::states::talon_trot::TalonTrotEffects for TestWorld {
    fn step_variant_at_frame(&mut self, _player: PlayerSlot, _frame: f32, _kind: i8) {
        self.visit("step_variant_at_frame");
    }
    fn puff_alternating(&mut self, _player: PlayerSlot) {
        self.visit("puff_alternating");
    }
    fn turbo_dust(&mut self, _player: PlayerSlot) {
        self.visit("turbo_dust");
    }
    fn left_foot_puff(&mut self, _player: PlayerSlot) {
        self.visit("left_foot_puff");
    }
    fn right_foot_puff(&mut self, _player: PlayerSlot) {
        self.visit("right_foot_puff");
    }
    fn play_slide_loop(&mut self, _player: PlayerSlot) {
        self.visit("play_slide_loop");
    }
    fn set_shoes(&mut self, _player: PlayerSlot, _mode: ShoesMode) {
        self.visit("set_shoes");
    }
    fn enter_shoes_state(&mut self, _player: PlayerSlot) {
        self.visit("enter_shoes_state");
    }
    fn leave_shoes_state(&mut self, _player: PlayerSlot) {
        self.visit("leave_shoes_state");
    }
}

impl crate::actors::player::states::talon_trot::TalonTrotSituations for TestWorld {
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
    fn select_hit_reaction(&mut self, _player: PlayerSlot, _kind: i32) {
        self.visit("select_hit_reaction");
    }
    fn hit_reaction_class(&mut self, _player: PlayerSlot) -> i32 {
        self.visit("hit_reaction_class");
        self.integer
    }
    fn hit_reaction_vertical_speed(&mut self, _player: PlayerSlot) -> f32 {
        self.visit("hit_reaction_vertical_speed");
        Default::default()
    }
    fn hit_reaction_horizontal_speed(&mut self, _player: PlayerSlot) -> f32 {
        self.visit("hit_reaction_horizontal_speed");
        Default::default()
    }
    fn hit_reaction_gravity(&mut self, _player: PlayerSlot) -> f32 {
        self.visit("hit_reaction_gravity");
        Default::default()
    }
    fn hit_origin(&mut self, _player: PlayerSlot) -> Vec3 {
        self.visit("hit_origin");
        Default::default()
    }
    fn play_step_cycle(&mut self, _player: PlayerSlot, _pitch: f32) {
        self.visit("play_step_cycle");
    }
    fn disable_marker_collision(&mut self, _player: PlayerSlot) {
        self.visit("disable_marker_collision");
    }
    fn enable_marker_collision(&mut self, _player: PlayerSlot) {
        self.visit("enable_marker_collision");
    }
    fn close_eyes(&mut self, _player: PlayerSlot) {
        self.visit("close_eyes");
    }
    fn open_eyes(&mut self, _player: PlayerSlot) {
        self.visit("open_eyes");
    }
    fn make_invulnerable_briefly(&mut self, _player: PlayerSlot) {
        self.visit("make_invulnerable_briefly");
    }
}

impl crate::actors::player::states::talon_trot::TalonTrotShoesServices for TestWorld {
    fn spring_puff_large(&mut self, _player: PlayerSlot) {
        self.visit("spring_puff_large");
    }
    fn spring_puff_small(&mut self, _player: PlayerSlot) {
        self.visit("spring_puff_small");
    }
    fn set_alarm_muted(&mut self, _player: PlayerSlot, _muted: bool) {
        self.visit("set_alarm_muted");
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
    fn reset_fall_height(&mut self, _player: PlayerSlot) {
        self.visit("reset_fall_height");
    }
    fn enter_wall_walk(&mut self, _player: PlayerSlot) {
        self.visit("enter_wall_walk");
    }
    fn leave_wall_walk(&mut self, _player: PlayerSlot) {
        self.visit("leave_wall_walk");
    }
    fn update_wall_walk(&mut self, _player: PlayerSlot) {
        self.visit("update_wall_walk");
    }
    fn clamber_exit_point(&mut self, _player: PlayerSlot) -> Vec3 {
        self.visit("clamber_exit_point");
        Default::default()
    }
    fn clamber_kind(&mut self, _player: PlayerSlot) -> u8 {
        self.visit("clamber_kind");
        Default::default()
    }
    fn near_path_start(&mut self, _player: PlayerSlot, _radius: f32) -> bool {
        self.visit("near_path_start");
        self.answer_bool
    }
    fn path_at_end(&mut self, _player: PlayerSlot) -> bool {
        self.visit("path_at_end");
        self.answer_bool
    }
    fn path_side_flag(&mut self, _player: PlayerSlot) -> bool {
        self.visit("path_side_flag");
        self.answer_bool
    }
    fn set_shadow_enabled(&mut self, _player: PlayerSlot, _enabled: i32) {
        self.visit("set_shadow_enabled");
    }
    fn set_lighting_mode(&mut self, _player: PlayerSlot, _mode: i32) {
        self.visit("set_lighting_mode");
    }
    fn force_camera(&mut self, _player: PlayerSlot, _mode: u8) {
        self.visit("force_camera");
    }
    fn clear_forced_camera(&mut self, _player: PlayerSlot) {
        self.visit("clear_forced_camera");
    }
}

impl crate::actors::player::states::wonderwing::WonderwingServices for TestWorld {
    fn map_light_state(&mut self) -> i32 {
        self.visit("map_light_state");
        self.integer
    }
    fn allocate_light(&mut self) -> LightId {
        self.visit("allocate_light");
        LightId(self.integer)
    }
    fn set_light_radii(&mut self, _light: LightId, _inner: f32, _outer: f32) {
        self.visit("set_light_radii");
    }
    fn set_light_flags(&mut self, _light: LightId, _flags: i32) {
        self.visit("set_light_flags");
    }
    fn set_light_color(&mut self, _light: LightId) {
        self.visit("set_light_color");
    }
    fn set_light_position(&mut self, _light: LightId, _position: &Vec3) {
        self.visit("set_light_position");
    }
    fn fade_out_light(&mut self, _light: LightId, _duration: f32, _flags: i32) -> i32 {
        self.visit("fade_out_light");
        self.integer
    }
    fn aim_offset(&mut self, _player: PlayerSlot) -> (Vec3, f32) {
        self.visit("aim_offset");
        Default::default()
    }
    fn drawn_yaw(&mut self, _player: PlayerSlot) -> f32 {
        self.visit("drawn_yaw");
        Default::default()
    }
    fn slot_emitter(&mut self, _slot: i32) -> EmitterId {
        self.visit("slot_emitter");
        Default::default()
    }
    fn run_sparkle_script(&mut self, _emitter: EmitterId, _point: &Vec3) {
        self.visit("run_sparkle_script");
    }
    fn set_velocity_box(&mut self, _emitter: EmitterId, _min: [i16; 3], _max: [i32; 3]) {
        self.visit("set_velocity_box");
    }
    fn spawn_particles(&mut self, _emitter: EmitterId, _count: i32) {
        self.visit("spawn_particles");
    }
    fn start_track(&mut self, _track: i32) {
        self.visit("start_track");
    }
    fn stop_track(&mut self, _track: i32) {
        self.visit("stop_track");
    }
    fn fade_track(&mut self, _track: i32, _volume: i32, _steps: i32) {
        self.visit("fade_track");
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
    fn use_feather(&mut self, _slot: PlayerSlot, _kind: i32) {
        self.visit("use_feather");
    }
    fn play_hop_cycle(&mut self, _player: PlayerSlot, _pitch_min: f32, _pitch_max: f32) {
        self.visit("play_hop_cycle");
    }
    fn can_grip_grab(&mut self, _player: PlayerSlot) -> bool {
        self.visit("can_grip_grab");
        self.answer_bool
    }
}

/// The state hook of the stand-in world.
pub(crate) type Hook = crate::actors::player::StateHook<TestWorld>;

/// Whether the getter hands out `exit`, `enter`, `update` and `interrupt` for its four scripts, in
/// that order (a table with two hooks swapped fails).
pub(crate) fn names_the_four(
    getter: fn(crate::actors::player::StateScript) -> Option<Hook>,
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
        let got = getter(script).expect("the getter names a hook for each script");
        assert!(std::ptr::fn_addr_eq(got, expected), "{script:?}");
    }
}

// ---- the services of the rest helpers' bound (RestBounds), which the trot's states now call directly ----

impl crate::actors::player::states::beak_barge::AttackServices for TestWorld {
    fn button_held(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        self.visit("button_held");
        self.answer_bool
    }
    fn ability_learned(&mut self, _ability: crate::actors::player::AbilityId) -> bool {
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
    fn rumble(
        &mut self,
        _player: PlayerSlot,
        _request: crate::actors::player::input::RumbleRequest,
    ) {
        self.visit("rumble");
    }
    fn fall_damage(&mut self, _player: PlayerSlot) -> (i32, i32) {
        self.visit("fall_damage");
        <(i32, i32)>::default()
    }
    fn button_pressed(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        self.visit("button_pressed");
        self.answer_bool
    }
    fn jump_state(&mut self, _player: PlayerSlot) -> PlayerStateId {
        self.visit("jump_state");
        <PlayerStateId>::default()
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
        <PlayerStateId>::default()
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
        Vec3::ZERO
    }
    fn invulnerability_state(&mut self, _player: PlayerSlot) -> u8 {
        self.visit("invulnerability_state");
        0
    }
    fn make_invulnerable(&mut self, _player: PlayerSlot, _time: f32) {
        self.visit("make_invulnerable");
    }
    fn position(&mut self, _player: PlayerSlot) -> Vec3 {
        self.visit("position");
        Vec3::ZERO
    }
    fn button_released(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        self.visit("button_released");
        self.answer_bool
    }
    fn frame_delta(&mut self) -> f32 {
        self.visit("frame_delta");
        0.0
    }
    fn animation_settings(&mut self) -> bt_assets::anim::AnimationSettings {
        self.visit("animation_settings");
        <bt_assets::anim::AnimationSettings>::default()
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
    }
    fn is_stable(&mut self, _player: PlayerSlot) -> bool {
        self.visit("is_stable");
        self.answer_bool
    }
    fn in_water(&mut self, _player: PlayerSlot) -> bool {
        self.visit("in_water");
        self.answer_bool
    }
    fn use_ability(&mut self, _ability: crate::actors::player::AbilityId) {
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
    fn answer_interrupt(&mut self, _player: PlayerSlot) {
        self.visit("answer_interrupt");
    }
}

impl crate::actors::player::states::walk::WalkServices for TestWorld {
    fn set_footsteps_volume(&mut self, _player: PlayerSlot, _volume: f32) {
        self.visit("set_footsteps_volume");
    }
    fn step_at_frame(&mut self, _player: PlayerSlot, _frame: f32, _kind: i8) {
        self.visit("step_at_frame");
    }
    fn puff_at(&mut self, _player: PlayerSlot, _yaw: f32, _speed: f32) {
        self.visit("puff_at");
    }
    fn align_to_floor_scaled(&mut self, _player: PlayerSlot, _reversed: bool, _scale: f32) {
        self.visit("align_to_floor_scaled");
    }
    fn apart_and_backpack_free(&mut self, _player: PlayerSlot) -> bool {
        self.visit("apart_and_backpack_free");
        self.answer_bool
    }
    fn set_backpack_pose(&mut self, _player: PlayerSlot, _pose: u32) {
        self.visit("set_backpack_pose");
    }
    fn wants_first_person(&mut self, _player: PlayerSlot) -> bool {
        self.visit("wants_first_person");
        self.answer_bool
    }
    fn is_falling_far(&mut self, _player: PlayerSlot) -> bool {
        self.visit("is_falling_far");
        self.answer_bool
    }
    fn on_sticky_material(&mut self, _player: PlayerSlot) -> bool {
        self.visit("on_sticky_material");
        self.answer_bool
    }
    fn slip_requested(&mut self, _player: PlayerSlot) -> bool {
        self.visit("slip_requested");
        self.answer_bool
    }
    fn on_surface_kind(&mut self, _player: PlayerSlot) -> bool {
        self.visit("on_surface_kind");
        self.answer_bool
    }
    fn duo_meeting_and_together(&mut self, _player: PlayerSlot) -> bool {
        self.visit("duo_meeting_and_together");
        self.answer_bool
    }
    fn ready_for_duo(&mut self, _player: PlayerSlot) -> bool {
        self.visit("ready_for_duo");
        self.answer_bool
    }
    fn take_off_shoes_and_swap(&mut self, _player: PlayerSlot) {
        self.visit("take_off_shoes_and_swap");
    }
}

impl crate::actors::player::states::answers::StateAnswers for TestWorld {
    fn answer_interrupt(&mut self, _player: PlayerSlot) {
        self.visit("answer_interrupt");
    }
    fn answer_interrupt_later(&mut self, _player: PlayerSlot) {
        self.visit("answer_interrupt_later");
    }
    fn answer_interrupt_carrying(&mut self, _player: PlayerSlot) {
        self.visit("answer_interrupt_carrying");
    }
    fn drone_state(
        &mut self,
        _player: PlayerSlot,
        _request: crate::actors::player::state_machine::DroneRequest<'_>,
    ) -> PlayerStateId {
        self.visit("drone_state");
        <PlayerStateId>::default()
    }
    fn state_from_flags(&mut self, _player: PlayerSlot, _state: PlayerStateId) -> PlayerStateId {
        self.visit("state_from_flags");
        <PlayerStateId>::default()
    }
    fn attack_state(
        &mut self,
        _player: PlayerSlot,
        _state: PlayerStateId,
        _in_air: bool,
    ) -> PlayerStateId {
        self.visit("attack_state");
        <PlayerStateId>::default()
    }
}

impl crate::actors::player::states::rest::RestServices for TestWorld {
    fn control_lock_top(&mut self, _player: PlayerSlot) -> crate::actors::player::ControlLock {
        self.visit("control_lock_top");
        <crate::actors::player::ControlLock>::default()
    }
    fn lock_target(&mut self, _player: PlayerSlot) -> Option<Vec3> {
        self.visit("lock_target");
        None
    }
    fn dynamic_camera(
        &mut self,
        _player: PlayerSlot,
    ) -> Option<crate::subsystems::camera::CameraRef> {
        self.visit("dynamic_camera");
        None
    }
    fn set_camera_override(&mut self, _camera: crate::subsystems::camera::CameraRef, _value: i32) {
        self.visit("set_camera_override");
    }
    fn enter_first_person(&mut self, _camera: crate::subsystems::camera::CameraRef) {
        self.visit("enter_first_person");
    }
    fn leave_first_person(&mut self, _camera: crate::subsystems::camera::CameraRef) {
        self.visit("leave_first_person");
    }
    fn set_first_person_position(
        &mut self,
        _camera: crate::subsystems::camera::CameraRef,
        _position: &Vec3,
    ) {
        self.visit("set_first_person_position");
    }
    fn set_first_person_angles(
        &mut self,
        _camera: crate::subsystems::camera::CameraRef,
        _angles: &Vec3,
    ) {
        self.visit("set_first_person_angles");
    }
    fn head_anchor(&mut self, _player: PlayerSlot) -> Vec3 {
        self.visit("head_anchor");
        Vec3::ZERO
    }
    fn rest_animation(
        &mut self,
        _player: PlayerSlot,
        _table: crate::actors::player::state_machine::form_data::AnimationTable,
    ) -> crate::actors::player::state_machine::form_data::StateAnimation {
        self.visit("rest_animation");
        <crate::actors::player::state_machine::form_data::StateAnimation>::default()
    }
    fn turns_in_rest(&mut self, _player: PlayerSlot) -> bool {
        self.visit("turns_in_rest");
        self.answer_bool
    }
    fn resting_state(&mut self, _player: PlayerSlot) -> PlayerStateId {
        self.visit("resting_state");
        <PlayerStateId>::default()
    }
    fn first_person_mode(&mut self, _player: PlayerSlot) -> crate::actors::player::FirstPersonMode {
        self.visit("first_person_mode");
        <crate::actors::player::FirstPersonMode>::default()
    }
    fn expression(&mut self, _player: PlayerSlot) -> i32 {
        self.visit("expression");
        self.integer
    }
    fn set_expression_after(&mut self, _player: PlayerSlot, _expression: i32, _delay: f32) {
        self.visit("set_expression_after");
    }
    fn set_pitch_ideal(&mut self, _player: PlayerSlot, _pitch: f32) {
        self.visit("set_pitch_ideal");
    }
    fn set_roll_ideal(&mut self, _player: PlayerSlot, _roll: f32) {
        self.visit("set_roll_ideal");
    }
    fn align_to_floor(&mut self, _player: PlayerSlot, _reversed: bool) {
        self.visit("align_to_floor");
    }
}
