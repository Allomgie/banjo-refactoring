//! Unit tests of the swim states' tables and of the vehicles: every getter hands out the four hooks
//! the original's table names (exit, enter, update, interrupt), instantiated with its vehicle; the
//! vehicles hand over to their own states and ask the detonation only where the original does. The
//! world is a stand-in whose services are never called but the few the tests count (the tests only
//! compare function pointers and the vehicles' answers).

#![allow(unused_imports, clippy::too_many_lines)]

use super::*;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::deferred::{DeferredCalls, DeferredHook};
use crate::actors::framework::kind::{ActorInfo, KindRef};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, DeferredWorld, Framework};
use crate::actors::framework::world::{
    BoneOverridesRef, EmitterSetting, EngineWorld, ParticleScriptRef, SoundScriptRef,
};
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    AnchorId, FirstPersonMode, Player, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, Players, PlayersState, StateClass, StateHook, StateRow, StateScript,
    StateTraits, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::detonator::states::{
    DetonatorEffects, DetonatorStates, DetonatorWorld, answer_interrupt_later_hook,
    drone_interrupt_hook,
};
use crate::actors::transformations::van::coin::CoinServices;
use crate::actors::transformations::van::states::{CoinBoxWorld, VanServices};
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
    framework: Framework,
    queue: DeferredCalls<TestWorld>,
    /// What the detonation button's test answers.
    pressed: bool,
    /// What the health query answers.
    health: i32,
    /// The jingles started.
    tracks: Vec<i32>,
    /// How often the family's interrupt answer was asked for.
    answered: u32,
    /// How often the drone's interrupt answer was asked for.
    drone_answered: u32,
    /// How often the frame time was read.
    time_asked: std::cell::Cell<u32>,
    /// The frame time.
    time: bt_core::time::FrameTime,
    /// How often the van's bone overrides were asked for.
    bones: u32,
    /// How often the button was asked.
    asked: u32,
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
        self.time_asked.set(self.time_asked.get() + 1);
        &self.time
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
        self.asked += 1;
        self.pressed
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
        self.drone_answered += 1;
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
    fn start_track(&mut self, track: i32) {
        self.tracks.push(track);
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
        self.health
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
impl SwimServices for TestWorld {
    fn next_unit(&mut self) -> f32 {
        unreachable!()
    }
    fn frame_masked(&mut self, mask: i32) -> i32 {
        unreachable!()
    }
    fn body_point(&mut self, player: PlayerSlot, part: BodyPart) -> Vec3 {
        unreachable!()
    }
    fn air_bubble_emitter(
        &mut self,
        player: PlayerSlot,
        point: &Vec3,
        half_size: f32,
    ) -> EmitterId {
        unreachable!()
    }
    fn set_velocity_box(&mut self, emitter: EmitterId, low: [i16; 3], high: [i16; 3]) {
        unreachable!()
    }
    fn ripples_at_player(&mut self, player: PlayerSlot, size: i32) {
        unreachable!()
    }
    fn splash_at_feet(&mut self, player: PlayerSlot, on: bool) {
        unreachable!()
    }
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: CollisionMode) {
        unreachable!()
    }
    fn set_physics_type(&mut self, player: PlayerSlot, mode: PlayerPhysicsMode) {
        unreachable!()
    }
    fn reset_terminal_velocity(&mut self, player: PlayerSlot) {
        unreachable!()
    }
    fn cancel_held_jiggy_dance(&mut self, player: PlayerSlot) {
        unreachable!()
    }
    fn play_voice_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    ) {
        unreachable!()
    }
    fn play_voice_random_pitch(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
    ) {
        unreachable!()
    }
}

#[allow(unused_variables)]
impl VanServices for TestWorld {
    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32) {
        unreachable!()
    }
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
        unreachable!()
    }
    fn play_random_cry(&mut self, player: PlayerSlot, pitch: f32) {
        unreachable!()
    }
    fn send_message_around(&mut self, position: &Vec3, message: Message, argument: i32) -> i32 {
        unreachable!()
    }
    fn set_source_positional(&mut self, source: SourceId, positional: bool) {}
    fn set_source_fixed_pan(&mut self, source: SourceId, pan: i32) {}
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32) {}
    fn play_source(&mut self, source: SourceId) {}
    fn van_bone_overrides(&mut self, player: PlayerSlot) -> BoneOverridesRef {
        self.bones += 1;
        BoneOverridesRef(0)
    }
    fn van_set_bone_weight(&mut self, overrides: BoneOverridesRef, weight: f32) {}
    fn van_add_bone_rotation(
        &mut self,
        overrides: BoneOverridesRef,
        bone: u8,
        weight: f32,
        rotation: Vec3,
    ) {
    }
    fn model_point(&mut self, player: PlayerSlot, point: i32) -> Vec3 {
        unreachable!()
    }
    fn set_initial_rotation(&mut self, emitter: EmitterId, x: i16, y: i16, z: i16) {
        unreachable!()
    }
    fn start_death(
        &mut self,
        player: PlayerSlot,
        speed: f32,
        vertical_velocity: f32,
        gravity: f32,
    ) {
        unreachable!()
    }
    fn update_death(&mut self, player: PlayerSlot) {
        unreachable!()
    }
    fn leave_death(&mut self, player: PlayerSlot) {
        unreachable!()
    }
    fn state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId {
        unreachable!()
    }
}

#[allow(unused_variables)]
impl CoinServices for TestWorld {
    fn start_jingle(&mut self, track: i32) {
        unreachable!()
    }
    fn spawn_coin_actor(&mut self, from: &Vec3) -> Option<ActorIndex> {
        unreachable!()
    }
    fn play_sound_script(&mut self, script: SoundScriptRef) {
        unreachable!()
    }
}

#[allow(unused_variables)]
impl CoinBoxWorld for TestWorld {
    fn coin_box_target(&mut self, coin_box: Option<MarkerId>) -> (i32, Vec3) {
        unreachable!()
    }
    fn coin_box_done(&mut self, coin_box: Option<MarkerId>) {
        unreachable!()
    }
}

impl ActorWorld for TestWorld {
    fn kind_of(&mut self, _actor_id: crate::actors::framework::kind::ActorId) -> Option<KindRef> {
        unreachable!()
    }
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _kind: KindRef) -> &ActorInfo<Self> {
        unreachable!()
    }
}

impl DeferredWorld for TestWorld {
    fn deferred(&self) -> &DeferredCalls<Self> {
        &self.queue
    }
    fn deferred_mut(&mut self) -> &mut DeferredCalls<Self> {
        &mut self.queue
    }
}

fn world() -> TestWorld {
    TestWorld {
        players: Players::new(),
        framework: Framework::default(),
        queue: DeferredCalls::default(),
        pressed: false,
        health: 0,
        tracks: Vec::new(),
        asked: 0,
        answered: 0,
        drone_answered: 0,
        time_asked: std::cell::Cell::new(0),
        time: bt_core::time::FrameTime::from_parts(0.0, 0),
        bones: 0,
    }
}

type Hook = StateHook<TestWorld>;
type Row = fn(StateScript) -> Option<Hook>;

/// Whether the getter hands out `exit`, `enter`, `update` and `interrupt` for its four scripts.
fn names_the_four(getter: Row, exit: Hook, enter: Hook, update: Hook, interrupt: Hook) {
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
    ($name:ident, $getter:ident, $vehicle:ty, $exit:ident, $enter:ident, $update:ident, $interrupt:ident) => {
        #[test]
        fn $name() {
            let exit = $exit::<TestWorld, $vehicle> as Hook;
            let enter = $enter::<TestWorld, $vehicle> as Hook;
            let update = $update::<TestWorld, $vehicle> as Hook;
            let interrupt = $interrupt::<TestWorld, $vehicle> as Hook;
            names_the_four($getter::<TestWorld>, exit, enter, update, interrupt);
            all_differ([exit, enter, update, interrupt]);
        }
    };
}

table_test!(
    detonator_sink_table_names_its_four_hooks,
    detonator_sink_hook,
    DetonatorSwim,
    sink_exit,
    sink_enter,
    sink_update,
    vehicle_interrupt_hook
);
table_test!(
    detonator_tread_table_names_its_four_hooks,
    detonator_tread_hook,
    DetonatorSwim,
    tread_exit,
    tread_enter,
    tread_update,
    vehicle_interrupt_hook
);
table_test!(
    detonator_swim_table_names_its_four_hooks,
    detonator_swim_hook,
    DetonatorSwim,
    swim_exit,
    swim_enter,
    swim_update,
    vehicle_interrupt_hook
);
table_test!(
    detonator_rest_table_names_its_four_hooks,
    detonator_swim_rest_hook,
    DetonatorSwim,
    rest_exit,
    rest_enter,
    rest_update,
    vehicle_interrupt_hook
);
table_test!(
    detonator_drone_table_names_its_four_hooks,
    detonator_swim_drone_hook,
    DetonatorSwim,
    drone_exit,
    drone_enter,
    drone_update,
    vehicle_drone_interrupt_hook
);
table_test!(
    van_sink_table_names_its_four_hooks,
    van_sink_hook,
    VanSwim,
    sink_exit,
    sink_enter,
    sink_update,
    vehicle_interrupt_hook
);
table_test!(
    van_tread_table_names_its_four_hooks,
    van_tread_hook,
    VanSwim,
    tread_exit,
    tread_enter,
    tread_update,
    vehicle_interrupt_hook
);
table_test!(
    van_swim_table_names_its_four_hooks,
    van_swim_hook,
    VanSwim,
    swim_exit,
    swim_enter,
    swim_update,
    vehicle_interrupt_hook
);
table_test!(
    van_rest_table_names_its_four_hooks,
    van_swim_rest_hook,
    VanSwim,
    rest_exit,
    rest_enter,
    rest_update,
    vehicle_interrupt_hook
);
table_test!(
    van_drone_table_names_its_four_hooks,
    van_swim_drone_hook,
    VanSwim,
    drone_exit,
    drone_enter,
    drone_update,
    vehicle_drone_interrupt_hook
);

#[test]
fn the_vehicles_hand_over_to_their_own_states() {
    type D = DetonatorSwim;
    type V = VanSwim;
    assert_eq!(PlayerStateId::DETONATOR_SWIM_DRONE, PlayerStateId(0x63));
    assert_eq!(PlayerStateId::DETONATOR_SWIM_REST, PlayerStateId(0x64));
    assert_eq!(<D as SwimVehicle<TestWorld>>::TREAD, PlayerStateId(0x10F));
    assert_eq!(<D as SwimVehicle<TestWorld>>::SWIM, PlayerStateId(0x110));
    assert_eq!(
        <D as SwimVehicle<TestWorld>>::LAND_IDLE,
        PlayerStateId(0x10C)
    );
    assert_eq!(
        <D as SwimVehicle<TestWorld>>::JUMP_OUT,
        PlayerStateId(0x107)
    );
    assert_eq!(<V as SwimVehicle<TestWorld>>::TREAD, PlayerStateId(0x11B));
    assert_eq!(<V as SwimVehicle<TestWorld>>::SWIM, PlayerStateId(0x11C));
    assert_eq!(
        <V as SwimVehicle<TestWorld>>::LAND_IDLE,
        PlayerStateId(0x11A)
    );
    assert_eq!(
        <V as SwimVehicle<TestWorld>>::JUMP_OUT,
        PlayerStateId(0x115)
    );
}

#[test]
fn the_detonator_asks_the_detonation_request_and_the_van_never() {
    let player = PlayerSlot(0);
    let mut w = world();
    w.pressed = true;
    w.health = 2;
    assert_eq!(
        <DetonatorSwim as SwimVehicle<TestWorld>>::detonation(&mut w, player),
        Some(PlayerStateId(0x10E))
    );
    assert_eq!(w.asked, 1);
    w.health = 1;
    assert_eq!(
        <DetonatorSwim as SwimVehicle<TestWorld>>::detonation(&mut w, player),
        None
    );
    assert_eq!(w.tracks.len(), 1, "the denied jingle plays once");
    w.pressed = false;
    assert_eq!(
        <DetonatorSwim as SwimVehicle<TestWorld>>::detonation(&mut w, player),
        None
    );
    // The van asks nothing: the button's test would count.
    let mut w = world();
    w.pressed = true;
    w.health = 5;
    assert_eq!(
        <VanSwim as SwimVehicle<TestWorld>>::detonation(&mut w, player),
        None
    );
    assert_eq!(w.asked, 0);
}

const OTHER_CLASS: StateClass = StateClass(6);

/// A world with player 0 whose state machine is `previous` → `next` over a table of three rows:
/// state 1 is of the family's class, state 2 of another.
fn world_changing(previous: i32, next: i32, family: StateClass) -> TestWorld {
    let mut w = world();
    let row = |id: i16, class: StateClass| StateRow {
        id,
        class,
        traits: StateTraits(0),
    };
    w.players.state_table = vec![row(0, OTHER_CLASS), row(1, family), row(2, OTHER_CLASS)];
    let mut player = Player::default();
    player.state.previous = PlayerStateId(previous);
    player.state.next = PlayerStateId(next);
    w.players.slots[0] = Some(Box::new(player));
    w
}

#[test]
fn the_detonators_interrupts_ask_their_own_answers() {
    let player = PlayerSlot(0);
    let mut w = world_changing(0, 0, StateClass::DETONATOR);
    <DetonatorSwim as SwimVehicle<TestWorld>>::interrupt(&mut w, player);
    assert_eq!((w.answered, w.drone_answered), (1, 0));
    <DetonatorSwim as SwimVehicle<TestWorld>>::drone_interrupt(&mut w, player);
    assert_eq!((w.answered, w.drone_answered), (1, 1));
}

#[test]
fn the_vans_interrupts_ask_their_own_answers() {
    let player = PlayerSlot(0);
    let mut w = world_changing(0, 0, StateClass::VAN);
    <VanSwim as SwimVehicle<TestWorld>>::interrupt(&mut w, player);
    assert_eq!((w.answered, w.drone_answered), (1, 0));
    <VanSwim as SwimVehicle<TestWorld>>::drone_interrupt(&mut w, player);
    assert_eq!((w.answered, w.drone_answered), (1, 1));
}

#[test]
fn the_thin_interrupt_hooks_ask_the_matching_interrupt_of_the_vehicle() {
    let player = PlayerSlot(0);
    let mut w = world_changing(0, 0, StateClass::DETONATOR);
    vehicle_interrupt_hook::<TestWorld, DetonatorSwim>(&mut w, player);
    assert_eq!((w.answered, w.drone_answered), (1, 0));
    vehicle_drone_interrupt_hook::<TestWorld, DetonatorSwim>(&mut w, player);
    assert_eq!((w.answered, w.drone_answered), (1, 1));
}

/// Whether the egg selection's no-cycle option is set on player 0.
fn no_cycle(w: &TestWorld) -> bool {
    let block = w.players.slots[0].as_ref().expect("player 0");
    block.egg_selection.options.0 & EggOptions::NO_CYCLE.0 != 0
}

fn set_no_cycle(w: &mut TestWorld, on: bool) {
    let block = w.players.slots[0].as_mut().expect("player 0");
    block.egg_selection.set_option(EggOptions::NO_CYCLE, on);
}

/// The sessions' enter, leave and update are told apart by their early returns: the enter
/// returns when the previous state is of the class (the leave there would clear the egg option),
/// the leave when the next one is (the enter there would set it), the update never (the
/// detonator's reads the frame time, the van's the bone overrides).
#[test]
fn the_detonator_hands_over_to_the_matching_session_function() {
    let player = PlayerSlot(0);
    let mut w = world_changing(1, 2, StateClass::DETONATOR);
    set_no_cycle(&mut w, true);
    <DetonatorSwim as SwimVehicle<TestWorld>>::enter_session(&mut w, player);
    assert!(no_cycle(&w));
    let mut w = world_changing(2, 1, StateClass::DETONATOR);
    set_no_cycle(&mut w, false);
    <DetonatorSwim as SwimVehicle<TestWorld>>::leave_session(&mut w, player);
    assert!(!no_cycle(&w));
    assert_eq!(w.time_asked.get(), 0);
    let mut w = world_changing(1, 1, StateClass::DETONATOR);
    <DetonatorSwim as SwimVehicle<TestWorld>>::update_session(&mut w, player);
    assert_eq!(w.time_asked.get(), 1);
}

#[test]
fn the_van_hands_over_to_the_matching_session_function() {
    let player = PlayerSlot(0);
    let mut w = world_changing(1, 2, StateClass::VAN);
    set_no_cycle(&mut w, true);
    <VanSwim as SwimVehicle<TestWorld>>::enter_session(&mut w, player);
    assert!(no_cycle(&w));
    let mut w = world_changing(2, 1, StateClass::VAN);
    set_no_cycle(&mut w, false);
    <VanSwim as SwimVehicle<TestWorld>>::leave_session(&mut w, player);
    assert!(!no_cycle(&w));
    assert_eq!(w.bones, 0);
    let mut w = world_changing(1, 1, StateClass::VAN);
    <VanSwim as SwimVehicle<TestWorld>>::update_session(&mut w, player);
    assert_eq!(w.bones, 1);
}
