//! The unit tests' stand-in world of the water's surface: a roster with one player, a log of every
//! service call and scripted answers; the services the four states never call stop the test.

#![allow(
    unused_imports,
    unused_variables,
    dead_code,
    clippy::too_many_lines,
    clippy::needless_pass_by_value
)]

use super::{CrouchServices, KazooieSessionServices};
use crate::actors::player::EggKind;
use crate::actors::player::abilities::flamethrower::FlameRaySource;
use crate::actors::player::appearance::face::BlinkSequence;
use crate::actors::player::input::{Intent, MoveCheck};
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::states::egg_fire::EggFireServices;
use crate::actors::player::states::flamethrower::FlamethrowerServices;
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
pub(crate) const SLOT: PlayerSlot = PlayerSlot(0);

/// The world.
#[derive(Default)]
pub(crate) struct ClusterWorld {
    pub(crate) players: Players<ClusterWorld>,
    /// Every service call, in order, with its arguments.
    pub(crate) log: Vec<String>,
    /// The buttons that went down, that are up and that are held.
    pub(crate) pressed: Vec<ControllerButton>,
    pub(crate) released: Vec<ControllerButton>,
    pub(crate) held: Vec<ControllerButton>,
    /// The intents the player asks for.
    pub(crate) intents: Vec<Intent>,
    /// The ability ids that are learned.
    pub(crate) learned: Vec<AbilityId>,
    pub(crate) water: bool,
    pub(crate) falling_far: bool,
    pub(crate) steep: bool,
    pub(crate) slip: bool,
    pub(crate) split_up: bool,
    pub(crate) busy: bool,
    pub(crate) fire_ok: bool,
    pub(crate) supply: i32,
    pub(crate) kind: u8,
    pub(crate) burst: i32,
    pub(crate) delta: f32,
    pub(crate) drone: PlayerStateId,
    pub(crate) attack: PlayerStateId,
    pub(crate) jump: PlayerStateId,
    pub(crate) kazooie_jump: PlayerStateId,
    pub(crate) passenger: (i32, Vec3),
    pub(crate) pair_moves: PlayerStateId,
    pub(crate) kazooie_moves: PlayerStateId,
    pub(crate) stand: PlayerStateId,
    pub(crate) kazooie_stand: PlayerStateId,
    /// What the item spend sets the state word to.
    pub(crate) spent: Option<i32>,
}

impl ClusterWorld {
    /// A world whose player has a controller.
    pub(crate) fn new() -> Self {
        let mut world = ClusterWorld::default();
        let mut player = Player::new(SLOT);
        player.animation.controller = Some(AnimationController::new(
            &mut PoseCache::new(),
            &AnimationSettings::new(0),
        ));
        world.players.slots[SLOT.index()] = Some(Box::new(player));
        world
    }

    /// The player.
    pub(crate) fn me(&mut self) -> &mut Player<ClusterWorld> {
        self.player_mut(SLOT)
    }

    /// The logged calls whose text starts with `name`.
    pub(crate) fn calls(&self, name: &str) -> Vec<&str> {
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

impl PoseBuffers for ClusterWorld {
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

impl AnimationEvaluator for ClusterWorld {
    type Asset = ();
    fn animation_asset(&mut self, _: i16) -> Self::Asset {
        unreachable!()
    }
    fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
        unreachable!()
    }
}

impl PlayersState for ClusterWorld {
    fn players(&self) -> &Players<Self> {
        &self.players
    }
    fn players_mut(&mut self) -> &mut Players<Self> {
        &mut self.players
    }
}

impl SoloStateTablesWorld for ClusterWorld {
    fn solo_state_tables(&self) -> &SoloStateTables {
        unreachable!()
    }
}

impl KazooieMovesWorld for ClusterWorld {
    fn claw_clamber_interrupt(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn shock_sparks(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
}

impl KazooieServices for ClusterWorld {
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
        self.log.push(format!("step_at_frame {_frame} {_kind}"));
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
        self.log.push(format!("drone_state {_request:?}"));
        self.drone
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
        self.log.push("reset_gravity".into());
    }
    fn disable_marker_collision(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn enable_marker_collision(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn ability_learned(&mut self, _ability: AbilityId) -> bool {
        self.log.push(format!("ability_learned {:#x}", _ability.0));
        self.learned.contains(&_ability)
    }
    fn use_ability(&mut self, _ability: AbilityId) {
        self.log.push(format!("use_ability {:#x}", _ability.0));
    }
    fn move_ready(&mut self, _player: PlayerSlot, _which: MoveCheck) -> bool {
        unreachable!()
    }
    fn is_dragon_kazooie(&mut self) -> bool {
        unreachable!()
    }
    fn button_held(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        self.log.push(format!("button_held {_button:?}"));
        self.held.contains(&_button)
    }
    fn button_pressed(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        self.log.push(format!("button_pressed {_button:?}"));
        self.pressed.contains(&_button)
    }
    fn button_released(&mut self, _player: PlayerSlot, _button: ControllerButton) -> bool {
        self.log.push(format!("button_released {_button:?}"));
        self.released.contains(&_button)
    }
    fn wants(&mut self, _player: PlayerSlot, _intent: Intent) -> bool {
        self.log.push(format!("wants {_intent:?}"));
        self.intents.contains(&_intent)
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
        unreachable!()
    }
    fn state_after_rest(&mut self, _player: PlayerSlot) -> PlayerStateId {
        unreachable!()
    }
    fn answer_interrupt(&mut self, _player: PlayerSlot) {
        self.log.push("answer_interrupt".into());
    }
    fn answer_interrupt_carrying(&mut self, _player: PlayerSlot) {
        self.log.push("answer_interrupt_carrying".into());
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
        self.log.push("in_water".into());
        self.water
    }
    fn about_to_land(&mut self, _player: PlayerSlot, _max_height: i32) -> bool {
        unreachable!()
    }
    fn is_falling_far(&mut self, _player: PlayerSlot) -> bool {
        self.log.push("is_falling_far".into());
        self.falling_far
    }
    fn sliding_on_steep(&mut self, _player: PlayerSlot) -> bool {
        self.log.push("sliding_on_steep".into());
        self.steep
    }
    fn align_to_floor_scaled(&mut self, _player: PlayerSlot, _reversed: bool, _scale: f32) {
        unreachable!()
    }
    fn animation_settings(&mut self) -> AnimationSettings {
        AnimationSettings::new(0)
    }
    fn frame_delta(&mut self) -> f32 {
        self.delta
    }
}

impl KazooieSessionServices for ClusterWorld {
    fn enter_kazooie_session(&mut self, _: PlayerSlot) {
        self.log.push("enter_session".into());
    }
    fn leave_kazooie_session(&mut self, _: PlayerSlot) {
        self.log.push("leave_session".into());
    }
}

impl CrouchServices for ClusterWorld {
    fn wants_move(&mut self, _: PlayerSlot, intent: Intent) -> bool {
        self.log.push(format!("wants_move {intent:?}"));
        self.intents.contains(&intent)
    }
    fn slip_requested(&mut self, _: PlayerSlot) -> bool {
        self.log.push("slip_requested".into());
        self.slip
    }
    fn play_slide_loop(&mut self, _: PlayerSlot) {
        self.log.push("play_slide_loop".into());
    }
    fn puff_cycle(&mut self, _: PlayerSlot) {
        self.log.push("puff_cycle".into());
    }
    fn is_split_up(&mut self, _: PlayerSlot) -> bool {
        self.log.push("is_split_up".into());
        self.split_up
    }
    fn backpack_busy(&mut self, _: PlayerSlot) -> bool {
        self.log.push("backpack_busy".into());
        self.busy
    }
    fn attack_state(&mut self, _: PlayerSlot, next: PlayerStateId) -> PlayerStateId {
        self.log.push(format!("attack_state {}", next.0));
        self.attack
    }
    fn jump_state(&mut self, _: PlayerSlot) -> PlayerStateId {
        self.log.push("jump_state".into());
        self.jump
    }
    fn kazooie_jump_state(&mut self, _: PlayerSlot) -> PlayerStateId {
        self.log.push("kazooie_jump_state".into());
        self.kazooie_jump
    }
    fn spend_item(&mut self, state: &mut i32, failure: i32, success: i32, item: i32, amount: i32) {
        self.log.push(format!(
            "spend_item {state} {failure} {success} {item} {amount}"
        ));
        if let Some(value) = self.spent {
            *state = value;
        }
    }
    fn pick_passenger(&mut self, _: PlayerSlot, position: &Vec3) -> (i32, Vec3) {
        self.log.push(format!(
            "pick_passenger {} {} {}",
            position.x, position.y, position.z
        ));
        self.passenger
    }
    fn can_fire_egg(&mut self, _: PlayerSlot) -> bool {
        self.log.push("can_fire_egg".into());
        self.fire_ok
    }
}

impl EggFireServices for ClusterWorld {
    fn egg_supply(&mut self, _: PlayerSlot) -> i32 {
        self.log.push("egg_supply".into());
        self.supply
    }
    fn selected_egg(&mut self, _: PlayerSlot) -> EggKind {
        self.log.push("selected_egg".into());
        EggKind(self.kind)
    }
    fn egg_burst(&mut self, _: PlayerSlot, kind: EggKind) -> i32 {
        self.log.push(format!("egg_burst {}", kind.0));
        self.burst
    }
    fn play_laying_sound(&mut self, _: PlayerSlot) {
        self.log.push("laying_sound".into());
    }
    fn lay_egg(&mut self, _: PlayerSlot, kind: EggKind, height: f32, distance: f32) {
        self.log
            .push(format!("lay_egg {} {height} {distance}", kind.0));
    }
    fn play_launch_sound(&mut self, _: PlayerSlot) {
        self.log.push("launch_sound".into());
    }
    fn play_kind_sound(&mut self, _: PlayerSlot, kind: EggKind) {
        self.log.push(format!("kind_sound {}", kind.0));
    }
    fn shoot_egg(&mut self, _: PlayerSlot, kind: EggKind, forward: f32, up: f32) {
        self.log
            .push(format!("shoot_egg {} {forward} {up}", kind.0));
    }
    fn pair_crouch_moves(&mut self, _: PlayerSlot, next: PlayerStateId) -> PlayerStateId {
        self.log.push(format!("pair_crouch_moves {}", next.0));
        self.pair_moves
    }
    fn kazooie_crouch_moves(&mut self, _: PlayerSlot, next: PlayerStateId) -> PlayerStateId {
        self.log.push(format!("kazooie_crouch_moves {}", next.0));
        self.kazooie_moves
    }
}

impl FlamethrowerServices for ClusterWorld {
    fn play_squawk(&mut self, _: PlayerSlot) {
        self.log.push("squawk".into());
    }
    fn start_flamethrower(&mut self, _: PlayerSlot, source: FlameRaySource) {
        self.log.push(format!("start_flamethrower {source:?}"));
    }
    fn fire_flamethrower(&mut self, _: PlayerSlot) {
        self.log.push("fire_flamethrower".into());
    }
    fn end_flamethrower(&mut self, _: PlayerSlot) {
        self.log.push("end_flamethrower".into());
    }
    fn stop_flamethrower(&mut self, _: PlayerSlot) {
        self.log.push("stop_flamethrower".into());
    }
    fn update_flamethrower(&mut self, _: PlayerSlot) {
        self.log.push("update_flamethrower".into());
    }
    fn stand_next_state(&mut self, _: PlayerSlot, next: PlayerStateId) -> PlayerStateId {
        self.log.push(format!("stand_next_state {}", next.0));
        self.stand
    }
    fn kazooie_stand_next_state(&mut self, _: PlayerSlot, next: PlayerStateId) -> PlayerStateId {
        self.log
            .push(format!("kazooie_stand_next_state {}", next.0));
        self.kazooie_stand
    }
}
