//! A stand-in world for the unit tests of the Golden Goliath's states and statue (the hook rows, the countdown, the
//! session, the interrupts): its services are never called, the tests only
//! compare function pointers. Generated from the traits' signatures by the worker's
//! `scripts/gen_test_world.py`.

#![allow(unused_imports, dead_code, clippy::too_many_lines)]

use crate::actors::framework::Message;
use crate::actors::framework::world::EngineWorld;
use crate::actors::framework::world::SoundScriptRef;
use crate::actors::player::input::Intent;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, Players,
    PlayersState, TurnMode, YawUpdateMode,
};
use crate::subsystems::dialog::DialogId;
use crate::subsystems::progress::GameFlag;
use crate::subsystems::timers::{TimerExpiry, TimerSlot};
use bt_audio::sfx::SourceId;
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
    /// The buttons `button_pressed` answers yes for, the states `set_state` was given, the frame counter.
    pub(crate) pressed: Vec<ControllerButton>,
    pub(crate) states_set: Vec<PlayerStateId>,
    pub(crate) frames: bt_core::time::FrameCounter,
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
            pressed: Vec::new(),
            states_set: Vec::new(),
            frames: Default::default(),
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
        &self.frames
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

impl crate::actors::transformations::trex::states::TrexServices for TestWorld {
    fn button_pressed(&mut self, _player: PlayerSlot, button: ControllerButton) -> bool {
        self.visit("button_pressed");
        self.pressed.contains(&button)
    }
    fn button_released(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        self.visit("button_released");
        self.answer_bool
    }
    fn button_just_released(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        self.visit("button_just_released");
        self.answer_bool
    }
    fn ability_learned(&mut self, _ability: AbilityId) -> bool {
        self.visit("ability_learned");
        self.answer_bool
    }
    fn set_state(&mut self, _player: PlayerSlot, state: PlayerStateId) {
        self.visit("set_state");
        self.states_set.push(state);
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
    fn align_to_floor(&mut self, _player: PlayerSlot) {
        self.visit("align_to_floor");
    }
    fn about_to_land(&mut self, _player: PlayerSlot, _max_height: i32) -> bool {
        self.visit("about_to_land");
        self.answer_bool
    }
    fn first_person_requested(&mut self, _player: PlayerSlot) -> bool {
        self.visit("first_person_requested");
        self.answer_bool
    }
    fn request_drone(&mut self, _player: PlayerSlot, _request: DroneRequest<'_>) -> PlayerStateId {
        self.visit("request_drone");
        Default::default()
    }
    fn answer_interrupt(&mut self, _player: PlayerSlot) {
        self.visit("answer_interrupt");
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
    fn leave_rest(&mut self, _player: PlayerSlot) {
        self.visit("leave_rest");
    }
    fn enter_rest(&mut self, _player: PlayerSlot) {
        self.visit("enter_rest");
    }
    fn update_rest(&mut self, _player: PlayerSlot) -> bool {
        self.visit("update_rest");
        self.answer_bool
    }
    fn state_after_rest(&mut self, _player: PlayerSlot) -> PlayerStateId {
        self.visit("state_after_rest");
        Default::default()
    }
    fn start_death_with_camera(
        &mut self,
        _player: PlayerSlot,
        _speed: f32,
        _height: f32,
        _drop: f32,
        _time: f32,
    ) {
        self.visit("start_death_with_camera");
    }
    fn update_death(&mut self, _player: PlayerSlot) {
        self.visit("update_death");
    }
    fn leave_death(&mut self, _player: PlayerSlot) {
        self.visit("leave_death");
    }
    fn start_knockback(&mut self, _player: PlayerSlot, _mode: i32) {
        self.visit("start_knockback");
    }
    fn end_knockback(&mut self, _player: PlayerSlot) {
        self.visit("end_knockback");
    }
    fn knockback_done(&mut self, _player: PlayerSlot) -> bool {
        self.visit("knockback_done");
        self.answer_bool
    }
    fn play_knockback_animation(&mut self, _player: PlayerSlot, _animation: i32, _range_end: f32) {
        self.visit("play_knockback_animation");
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
    fn play_sound_random_pitch(
        &mut self,
        _player: PlayerSlot,
        _sound: i32,
        _pitch_min: f32,
        _pitch_max: f32,
        _volume: i32,
    ) {
        self.visit("play_sound_random_pitch");
    }
    fn play_random_cry(&mut self, _player: PlayerSlot, _pitch: f32) {
        self.visit("play_random_cry");
    }
    fn play_death_cry_low(&mut self, _player: PlayerSlot) {
        self.visit("play_death_cry_low");
    }
    fn reset_gravity(&mut self, _player: PlayerSlot) {
        self.visit("reset_gravity");
    }
    fn rumble(&mut self, _player: PlayerSlot, _request: RumbleRequest) {
        self.visit("rumble");
    }
    fn puff_low(&mut self, _player: PlayerSlot, _angle: f32, _speed: f32) {
        self.visit("puff_low");
    }
    fn puff_cycle(&mut self, _player: PlayerSlot) {
        self.visit("puff_cycle");
    }
    fn start_source(
        &mut self,
        _player: PlayerSlot,
        _source: Option<SourceId>,
        _script: SoundScriptRef,
    ) -> SourceId {
        self.visit("start_source");
        Default::default()
    }
    fn finish_source(&mut self, _source: SourceId) {
        self.visit("finish_source");
    }
    fn set_source_volume(&mut self, _source: SourceId, _volume: u32) {
        self.visit("set_source_volume");
    }
    fn source_volume(&mut self, _source: SourceId) -> i16 {
        self.visit("source_volume");
        Default::default()
    }
    fn step_at_frame(&mut self, _player: PlayerSlot, _frame: f32, _kind: i8) {
        self.visit("step_at_frame");
    }
    fn refresh_footsteps(&mut self, _player: PlayerSlot) {
        self.visit("refresh_footsteps");
    }
    fn open_eyes(&mut self, _player: PlayerSlot) {
        self.visit("open_eyes");
    }
    fn start_idle_sequence(&mut self, _player: PlayerSlot) {
        self.visit("start_idle_sequence");
    }
    fn stop_sequence(&mut self, _player: PlayerSlot) {
        self.visit("stop_sequence");
    }
    fn in_cutscene(&mut self) -> bool {
        self.visit("in_cutscene");
        self.answer_bool
    }
    fn send_message_around(&mut self, _position: &Vec3, _message: Message, _argument: i32) -> i32 {
        self.visit("send_message_around");
        self.integer
    }
    fn faces_away_from(&mut self, _player: PlayerSlot, _target: &Vec3, _tolerance: f32) -> bool {
        self.visit("faces_away_from");
        self.answer_bool
    }
    fn stick_angle_in_view(&mut self, _player: PlayerSlot) -> f32 {
        self.visit("stick_angle_in_view");
        Default::default()
    }
}

impl crate::actors::transformations::trex::states::InterruptServices for TestWorld {
    fn answer_death_interrupt(&mut self, _player: PlayerSlot) {
        self.visit("answer_death_interrupt");
    }
    fn drone_interrupt(&mut self, _player: PlayerSlot) {
        self.visit("drone_interrupt");
    }
}

impl crate::actors::transformations::golden_goliath::GoliathServices for TestWorld {
    fn set_zoom_scales(&mut self, _player: PlayerSlot, _flat: f32, _height: f32) {
        self.visit("set_zoom_scales");
    }
    fn set_lights_active(&mut self, _player: PlayerSlot, _active: bool) {
        self.visit("set_lights_active");
    }
    fn set_floor_tint_mode(&mut self, _player: PlayerSlot, _mode: i32) {
        self.visit("set_floor_tint_mode");
    }
    fn skip_water_surfaces(&mut self, _player: PlayerSlot, _on: bool) {
        self.visit("skip_water_surfaces");
    }
    fn statue_value(&mut self) -> f32 {
        self.visit("statue_value");
        Default::default()
    }
    fn set_statue_value(&mut self, _value: f32) {
        self.visit("set_statue_value");
    }
    fn settle_steps(&mut self, _player: PlayerSlot) {
        self.visit("settle_steps");
    }
    fn disable_marker_collision(&mut self, _player: PlayerSlot) {
        self.visit("disable_marker_collision");
    }
    fn enable_marker_collision(&mut self, _player: PlayerSlot) {
        self.visit("enable_marker_collision");
    }
    fn return_to_map(&mut self, _player: PlayerSlot) {
        self.visit("return_to_map");
    }
    fn pop_return_point(&mut self) {
        self.visit("pop_return_point");
    }
    fn start_dialog_once(
        &mut self,
        _player: PlayerSlot,
        _dialog: DialogId,
        _options: u32,
        _flag: GameFlag,
    ) -> bool {
        self.visit("start_dialog_once");
        self.answer_bool
    }
    fn play_interface_sound(&mut self, _sound: i32) {
        self.visit("play_interface_sound");
    }
    fn interrupt_word(&mut self, _player: PlayerSlot) -> i32 {
        self.visit("interrupt_word");
        self.integer
    }
    fn drone_is_walking(&mut self, _player: PlayerSlot) -> bool {
        self.visit("drone_is_walking");
        self.answer_bool
    }
    fn play_player_sound(&mut self, _player: PlayerSlot, _sound: i32, _pitch: f32, _volume: i32) {
        self.visit("play_player_sound");
    }
    fn footstep_at_frame(&mut self, _player: PlayerSlot, _frame: f32, _kind: i32) {
        self.visit("footstep_at_frame");
    }
}

impl crate::subsystems::timers::TimerWorld for TestWorld {
    fn update_timers(&mut self) {
        self.visit("update_timers");
    }
    fn hold_timer(&mut self, _timer: TimerSlot) {
        self.visit("hold_timer");
    }
    fn enable_timer(&mut self, _slot: TimerSlot, _enable: bool) {
        self.visit("enable_timer");
    }
    fn start_timer(&mut self, _slot: TimerSlot, _time: f32, _display: i16) {
        self.visit("start_timer");
    }
    fn timer_display(&mut self, _slot: TimerSlot) -> i16 {
        self.visit("timer_display");
        Default::default()
    }
    fn timer_running(&mut self, _slot: TimerSlot) -> bool {
        self.visit("timer_running");
        self.answer_bool
    }
    fn timer_expired(&mut self, _slot: TimerSlot) -> bool {
        self.visit("timer_expired");
        self.answer_bool
    }
    fn run_timer_expiry(&mut self, _expiry: TimerExpiry, _slot: TimerSlot, _argument: i32) {
        self.visit("run_timer_expiry");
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
