//! Unit tests of the glide's states: the session's two ends, the interrupts, each state's enter,
//! update and exit with the order of what they ask of the world, the queued requests and the five
//! state-table rows. The oracle (`actors_player_states_kazooie_glide`) compares each function with
//! the original.

#![allow(unused_imports, clippy::too_many_lines)]

use super::glide_ids::{KAZOOIE_GLIDE_DRONE, KAZOOIE_GLIDE_KNOCKBACK, KAZOOIE_GLIDE_LOCKED};
use super::*;
use crate::actors::player::abilities::shoes::Shoes;
use crate::actors::player::appearance::face::BlinkSequence;
use crate::actors::player::input::MoveCheck;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::states::kazooie::KazooieMovesWorld;
use crate::actors::player::states::solo_tables::{SoloStateTables, SoloStateTablesWorld};
use crate::actors::player::{
    AbilityId, ControlLock, Player, Players, PlayersState, ShoesMode, StateClass, StateRow,
};
use bt_assets::anim::AnimationSettings;
use bt_render::animation::controller::AnimationController;
use bt_render::animation::controller::PlaybackType;
use bt_render::animation::pose_cache::PoseCache;
use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};
use std::ptr::fn_addr_eq;

/// A world with one player and what the services were asked, in order.
#[derive(Default)]
struct GlideWorld {
    players: Players<GlideWorld>,
    log: Vec<String>,
    rng: Rng,
    water: bool,
    stable: bool,
    landing: bool,
    delta: f32,
    z_released: bool,
    a_released: bool,
    flap_asked: bool,
    whack_asked: bool,
    height: f32,
    position: Vec3,
    origin: Vec3,
}

impl PoseBuffers for GlideWorld {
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

impl AnimationEvaluator for GlideWorld {
    type Asset = ();
    fn animation_asset(&mut self, _: i16) -> Self::Asset {
        unreachable!()
    }
    fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
        unreachable!()
    }
}

impl PlayersState for GlideWorld {
    fn players(&self) -> &Players<Self> {
        &self.players
    }
    fn players_mut(&mut self) -> &mut Players<Self> {
        &mut self.players
    }
}

impl SoloStateTablesWorld for GlideWorld {
    fn solo_state_tables(&self) -> &SoloStateTables {
        unreachable!()
    }
}

impl KazooieMovesWorld for GlideWorld {
    fn claw_clamber_interrupt(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
    fn shock_sparks(&mut self, _player: PlayerSlot) {
        unreachable!()
    }
}

impl KazooieServices for GlideWorld {
    fn enter_shoes_state(&mut self, _player: PlayerSlot) {
        self.log.push("enter_shoes".into());
    }
    fn leave_shoes_state(&mut self, _player: PlayerSlot) {
        self.log.push("leave_shoes".into());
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
    fn play_voice_with_volume(&mut self, _player: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
        self.log.push(format!("voice {sound} {pitch} {volume}"));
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
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    ) {
        self.log.push(format!(
            "modes {} {} {} {}",
            animation.0, yaw.0, turn.0, physics.0
        ));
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
        self.log.push("reset_gravity".into());
    }
    fn disable_marker_collision(&mut self, _player: PlayerSlot) {
        self.log.push("marker_off".into());
    }
    fn enable_marker_collision(&mut self, _player: PlayerSlot) {
        self.log.push("marker_on".into());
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
        false
    }
    fn button_released(&mut self, _player: PlayerSlot, button: ControllerButton) -> bool {
        self.log.push(format!("released {button:?}"));
        match button {
            ControllerButton::Z => self.z_released,
            ControllerButton::A => self.a_released,
            _ => false,
        }
    }
    fn wants(&mut self, _player: PlayerSlot, intent: Intent) -> bool {
        self.log.push(format!("wants {intent:?}"));
        match intent {
            Intent::FeatheryFlap => self.flap_asked,
            Intent::WingWhack => self.whack_asked,
            _ => false,
        }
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
    fn about_to_land(&mut self, _player: PlayerSlot, max_height: i32) -> bool {
        self.log.push(format!("about_to_land {max_height}"));
        self.landing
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
        AnimationSettings::default()
    }
    fn frame_delta(&mut self) -> f32 {
        self.delta
    }
}

impl KazooieGlideServices for GlideWorld {
    fn glide_rng_mut(&mut self) -> &mut Rng {
        &mut self.rng
    }
    fn glide_reset_terminal_velocity(&mut self, _: PlayerSlot) {
        self.log.push("reset_terminal_velocity".into());
    }
    fn glide_set_offset_height(&mut self, _: PlayerSlot, height: f32) {
        self.log.push(format!("offset_height {height}"));
    }
    fn glide_set_collision_mode(&mut self, _: PlayerSlot, mode: i32) {
        self.log.push(format!("collision_mode {mode}"));
    }
    fn glide_set_collision_size(&mut self, _: PlayerSlot, lift: f32, radius: f32) {
        self.log.push(format!("collision_size {lift} {radius}"));
    }
    fn glide_reset_collision_size(&mut self, _: PlayerSlot) {
        self.log.push("reset_collision_size".into());
    }
    fn glide_force_camera(&mut self, _: PlayerSlot, mode: i32) {
        self.log.push(format!("force_camera {mode}"));
    }
    fn glide_clear_forced_camera(&mut self, _: PlayerSlot) {
        self.log.push("clear_camera".into());
    }
    fn glide_start_flight(&mut self, _: PlayerSlot) {
        self.log.push("start_flight".into());
    }
    fn glide_set_fast(&mut self, _: PlayerSlot, value: u8) {
        self.log.push(format!("set_fast {value}"));
    }
    fn glide_steer_flight(&mut self, _: PlayerSlot) {
        self.log.push("steer".into());
    }
    fn glide_pitch_by_stick(&mut self, _: PlayerSlot, down: f32, up: f32) {
        self.log.push(format!("pitch_by_stick {down} {up}"));
    }
    fn glide_stop_wing_sound(&mut self, _: PlayerSlot) {
        self.log.push("stop_wing_sound".into());
    }
    fn glide_update_wing_sound(&mut self, _: PlayerSlot) {
        self.log.push("wing_sound".into());
    }
    fn glide_flight_physics(
        &mut self,
        _: PlayerSlot,
        upper: f32,
        lower: f32,
        speed: f32,
        gravity: f32,
        terminal: f32,
        top_gravity: f32,
        top_terminal: f32,
    ) {
        self.log.push(format!(
            "flight_physics {upper} {lower} {speed} {gravity} {terminal} {top_gravity} {top_terminal}"
        ));
    }
    fn glide_height_above_floor_or_water(&mut self, _: PlayerSlot) -> f32 {
        self.log.push("height".into());
        self.height
    }
    fn glide_set_hit_origin(&mut self, _: PlayerSlot, origin: HitOrigin) {
        self.log.push(format!("set_hit_origin {origin:?}"));
    }
    fn glide_hit_origin(&mut self, _: PlayerSlot) -> Vec3 {
        self.log.push("hit_origin".into());
        self.origin
    }
    fn glide_player_position(&mut self, _: PlayerSlot) -> Vec3 {
        self.log.push("position".into());
        self.position
    }
    fn glide_play_step_sound(&mut self, _: PlayerSlot) {
        self.log.push("step_sound".into());
    }
    fn glide_reset_fall_limits(&mut self, _: PlayerSlot) {
        self.log.push("reset_fall_limits".into());
    }
    fn glide_make_invulnerable_briefly(&mut self, _: PlayerSlot) {
        self.log.push("invulnerable".into());
    }
    fn glide_play_effect_with_volume(
        &mut self,
        _: PlayerSlot,
        sound: i32,
        pitch: f32,
        volume: i32,
    ) {
        self.log.push(format!("effect {sound} {pitch} {volume}"));
    }
}

const ME: PlayerSlot = PlayerSlot(0);
type Hook = StateHook<GlideWorld>;

/// The glide's trait on the glide's four states; the other rows have none.
fn glide_table() -> Vec<StateRow> {
    (0..0x200)
        .map(|id| StateRow {
            id,
            class: StateClass(0),
            traits: if matches!(id, 0xBE | 0x15B | 0x18D | 0x18E) {
                StateTraits::KAZOOIE_GLIDE
            } else {
                StateTraits(0)
            },
        })
        .collect()
}

/// A world around a player whose animation has a controller.
fn fresh() -> GlideWorld {
    let mut world = GlideWorld::default();
    world.players.slots[0] = Some(Box::new(Player::new(ME)));
    world.players.state_table = glide_table();
    let settings = AnimationSettings::default();
    let mut cache = PoseCache::default();
    world.player_mut(ME).animation.controller =
        Some(AnimationController::new(&mut cache, &settings));
    world
}

/// A world whose player comes from a glide state (the session's start does nothing).
fn inside() -> GlideWorld {
    let mut world = fresh();
    world.player_mut(ME).state.previous = KAZOOIE_GLIDE;
    world.player_mut(ME).state.next = KAZOOIE_GLIDE;
    world
}

fn log(world: &GlideWorld) -> Vec<&str> {
    world.log.iter().map(String::as_str).collect()
}

fn four(getter: fn(StateScript) -> Hook, exit: Hook, enter: Hook, update: Hook, interrupt: Hook) {
    assert!(fn_addr_eq(getter(StateScript::Exit), exit));
    assert!(fn_addr_eq(getter(StateScript::Enter), enter));
    assert!(fn_addr_eq(getter(StateScript::Update), update));
    assert!(fn_addr_eq(getter(StateScript::Interrupt), interrupt));
    assert!(!fn_addr_eq(exit, enter));
    assert!(!fn_addr_eq(enter, update));
    assert!(!fn_addr_eq(exit, update));
}

#[test]
fn the_glide_row_names_its_four_hooks() {
    four(
        glide_hook::<GlideWorld>,
        glide_exit::<GlideWorld>,
        glide_enter::<GlideWorld>,
        glide_update::<GlideWorld>,
        glide_interrupt::<GlideWorld>,
    );
}

#[test]
fn the_knockback_row_names_its_four_hooks() {
    four(
        knockback_hook::<GlideWorld>,
        knockback_exit::<GlideWorld>,
        knockback_enter::<GlideWorld>,
        knockback_update::<GlideWorld>,
        knockback_interrupt::<GlideWorld>,
    );
}

#[test]
fn the_flap_row_names_its_four_hooks() {
    four(
        feathery_flap_hook::<GlideWorld>,
        feathery_flap_exit::<GlideWorld>,
        feathery_flap_enter::<GlideWorld>,
        feathery_flap_update::<GlideWorld>,
        answer_interrupt_hook::<GlideWorld>,
    );
}

#[test]
fn the_locked_row_names_its_four_hooks() {
    four(
        glide_locked_hook::<GlideWorld>,
        glide_exit::<GlideWorld>,
        glide_locked_enter::<GlideWorld>,
        glide_locked_update::<GlideWorld>,
        glide_interrupt::<GlideWorld>,
    );
}

#[test]
fn the_drone_row_names_its_four_hooks() {
    four(
        glide_drone_hook::<GlideWorld>,
        glide_drone_exit::<GlideWorld>,
        glide_drone_enter::<GlideWorld>,
        glide_drone_update::<GlideWorld>,
        glide_drone_interrupt::<GlideWorld>,
    );
}

#[test]
fn the_interrupt_hooks_differ() {
    assert!(!fn_addr_eq(
        glide_interrupt::<GlideWorld> as Hook,
        answer_interrupt_hook::<GlideWorld> as Hook
    ));
    assert!(!fn_addr_eq(
        knockback_interrupt::<GlideWorld> as Hook,
        glide_interrupt::<GlideWorld> as Hook
    ));
    assert!(!fn_addr_eq(
        glide_drone_interrupt::<GlideWorld> as Hook,
        answer_interrupt_hook::<GlideWorld> as Hook
    ));
}

#[test]
fn the_glides_own_state_ids_are_the_originals() {
    assert_eq!(KAZOOIE_GLIDE_KNOCKBACK, PlayerStateId(0x15B));
    assert_eq!(KAZOOIE_GLIDE_LOCKED, PlayerStateId(0x18D));
    assert_eq!(KAZOOIE_GLIDE_DRONE, PlayerStateId(0x18E));
}

#[test]
fn the_thin_hooks_ask_the_worlds_answers() {
    let mut world = fresh();
    answer_interrupt_hook(&mut world, ME);
    glide_drone_interrupt(&mut world, ME);
    glide_drone_update(&mut world, ME);
    assert_eq!(log(&world), ["answer", "drone_interrupt", "drone_update"]);
}

#[test]
fn the_queued_requests_are_the_first_two_bytes_of_the_scratch_block() {
    let mut world = fresh();
    assert!(!flap_queued(&world, ME));
    assert!(!wing_whack_queued(&world, ME));
    set_queued(&mut world, ME, true, false);
    assert_eq!(world.player(ME).scratch.words[0], 0x0100_0000);
    assert!(flap_queued(&world, ME));
    assert!(!wing_whack_queued(&world, ME));
    set_queued(&mut world, ME, false, true);
    assert_eq!(world.player(ME).scratch.words[0], 0x0001_0000);
    assert!(!flap_queued(&world, ME));
    assert!(wing_whack_queued(&world, ME));
    world.player_mut(ME).scratch.words[0] = 0x00FF_00FF;
    assert!(!flap_queued(&world, ME));
    assert!(wing_whack_queued(&world, ME));
    world.player_mut(ME).scratch.words[0] = 0x8000_0000;
    assert!(flap_queued(&world, ME));
}

const END_OF_SESSION: [&str; 8] = [
    "reset_gravity",
    "reset_terminal_velocity",
    "offset_height 0",
    "reset_collision_size",
    "collision_mode 1",
    "clear_camera",
    "stop_wing_sound",
    "leave_shoes",
];

#[test]
fn the_session_ends_unless_the_next_state_is_a_glide_state() {
    for (next, ends) in [
        (0xBE, false),
        (0x15B, false),
        (0x18D, false),
        (0x18E, false),
        (0xBB, true),
        (0x15C, true),
        (0, true),
    ] {
        let mut world = fresh();
        world.player_mut(ME).state.next = PlayerStateId(next);
        world.player_mut(ME).pitch.ideal = 33.0;
        world.player_mut(ME).roll.ideal = 44.0;
        world.player_mut(ME).yaw.mode = YawUpdateMode(3);
        world
            .player_mut(ME)
            .flags
            .set(super::super::flag::IN_KAZOOIE_STATE);
        world.player_mut(ME).model.shadow.scale = 0.5;
        leave_glide_session(&mut world, ME);
        if ends {
            assert_eq!(log(&world), END_OF_SESSION, "next {next:#x}");
            assert_eq!(world.player(ME).pitch.ideal, 0.0);
            assert_eq!(world.player(ME).roll.ideal, 0.0);
            assert_eq!(world.player(ME).yaw.mode, YawUpdateMode(1));
            assert_eq!(
                world
                    .player(ME)
                    .flags
                    .get(super::super::flag::IN_KAZOOIE_STATE),
                0
            );
            assert_eq!(world.player(ME).model.shadow.scale, 1.0);
        } else {
            assert!(world.log.is_empty(), "next {next:#x}");
            assert_eq!(world.player(ME).pitch.ideal, 33.0);
            assert_eq!(world.player(ME).yaw.mode, YawUpdateMode(3));
            assert_eq!(
                world
                    .player(ME)
                    .flags
                    .get(super::super::flag::IN_KAZOOIE_STATE),
                1
            );
        }
    }
}

const START_OF_SESSION: [&str; 7] = [
    "enter_shoes",
    "start_flight",
    "set_fast 0",
    "offset_height 60",
    "collision_size 60 45",
    "collision_mode 4",
    "force_camera 23",
];

#[test]
fn the_session_starts_unless_the_state_before_was_a_glide_state() {
    for (previous, starts) in [
        (0xBE, false),
        (0x15B, false),
        (0x18D, false),
        (0x18E, false),
        (0xBB, true),
        (0x15C, true),
        (0, true),
    ] {
        let mut world = fresh();
        world.player_mut(ME).state.previous = PlayerStateId(previous);
        world.player_mut(ME).flags.set(PlayerFlagId::HAS_FLAPPED);
        world.player_mut(ME).flags.set(PlayerFlagId::HAS_PECKED);
        enter_glide_session(&mut world, ME);
        let block = world.player(ME);
        if starts {
            assert_eq!(log(&world), START_OF_SESSION, "previous {previous:#x}");
            assert_eq!(block.yaw.mode, YawUpdateMode(3));
            assert_eq!(
                (block.yaw.bounded_limit, block.yaw.bounded_rate),
                (500.0, 2.0)
            );
            assert_eq!((block.roll.limit, block.roll.rate), (500.0, 2.0));
            assert_eq!((block.pitch.limit, block.pitch.rate), (500.0, 1.2));
            assert_eq!(block.physics.gravity(), -300.0);
            assert_eq!(block.physics.terminal_velocity(), -50.0);
            assert_eq!(block.flags.get(PlayerFlagId::HAS_FLAPPED), 0);
            assert_eq!(block.flags.get(PlayerFlagId::HAS_PECKED), 0);
            assert_eq!(block.flags.get(super::super::flag::IN_KAZOOIE_STATE), 1);
        } else {
            assert!(world.log.is_empty(), "previous {previous:#x}");
            assert_eq!(block.flags.get(PlayerFlagId::HAS_FLAPPED), 1);
            assert_eq!(block.flags.get(PlayerFlagId::HAS_PECKED), 1);
        }
    }
}

#[test]
fn the_glide_takes_a_push_by_the_knockback() {
    let mut world = fresh();
    world.player_mut(ME).state.interrupt = 0x23;
    world.player_mut(ME).state.reply = InterruptReply(77);
    glide_interrupt(&mut world, ME);
    assert_eq!(log(&world), ["set_hit_origin Position", "set_state 347"]);
    assert_eq!(world.player(ME).state.reply, InterruptReply(2));
}

#[test]
fn the_glide_answers_every_other_interrupt_by_default() {
    for code in [0x22, 0x24, 0, 0x4C] {
        let mut world = fresh();
        world.player_mut(ME).state.interrupt = code;
        world.player_mut(ME).state.reply = InterruptReply(77);
        glide_interrupt(&mut world, ME);
        assert_eq!(log(&world), ["answer"], "code {code:#x}");
        assert_eq!(world.player(ME).state.reply, InterruptReply(77));
    }
}

#[test]
fn the_knockback_replies_to_a_push_and_changes_nothing_else() {
    let mut world = fresh();
    world.player_mut(ME).state.interrupt = 0x23;
    world.player_mut(ME).state.reply = InterruptReply(77);
    knockback_interrupt(&mut world, ME);
    assert!(world.log.is_empty());
    assert_eq!(world.player(ME).state.reply, InterruptReply(2));
    for code in [0x22, 0x24, 0] {
        let mut world = fresh();
        world.player_mut(ME).state.interrupt = code;
        knockback_interrupt(&mut world, ME);
        assert_eq!(log(&world), ["answer"], "code {code:#x}");
        assert_eq!(world.player(ME).state.reply, InterruptReply(0));
    }
}

#[test]
fn the_glide_exit_is_the_sessions_end() {
    let mut world = fresh();
    world.player_mut(ME).state.next = KAZOOIE_GLIDE;
    glide_exit(&mut world, ME);
    assert!(world.log.is_empty());
    world.player_mut(ME).state.next = KAZOOIE_IDLE;
    glide_exit(&mut world, ME);
    assert_eq!(log(&world), END_OF_SESSION);
}

#[test]
fn the_glide_enter_sets_the_modes_the_speed_and_the_timer() {
    let mut world = inside();
    world.height = 500.0;
    world.player_mut(ME).physics.set_vertical_velocity(10.0);
    world.player_mut(ME).scratch.words[0] = 0x0101_0000;
    glide_enter(&mut world, ME);
    assert_eq!(log(&world), ["modes 1 3 3 3", "height"]);
    let block = world.player(ME);
    assert_eq!(block.physics.target_speed(), 600.0);
    assert_eq!(block.physics.vertical_velocity(), 10.0);
    assert_eq!(block.step_timers.get(StepTimerId(0)), 0.38);
    assert_eq!(block.scratch.words[0], 0);
    assert_eq!(block.animation.controller().duration(), 0.8);
}

#[test]
fn the_hover_flag_holds_the_glide_still() {
    let mut world = inside();
    world.height = 500.0;
    world.player_mut(ME).flags.set(PlayerFlagId(9));
    glide_enter(&mut world, ME);
    assert_eq!(world.player(ME).physics.target_speed(), 0.0);
}

#[test]
fn the_glide_caps_the_vertical_speed_when_low_or_fast() {
    for (height, speed, capped) in [
        (99.9, 0.0, true),
        (100.0, 0.0, false),
        (100.1, 0.0, false),
        (500.0, 150.0, false),
        (500.0, 150.5, true),
        (500.0, 149.5, false),
        (500.0, -300.0, false),
        (50.0, -300.0, true),
        (50.0, 400.0, true),
    ] {
        let mut world = inside();
        world.height = height;
        world.player_mut(ME).physics.set_vertical_velocity(speed);
        glide_enter(&mut world, ME);
        let expected = if capped { 150.0 } else { speed };
        assert_eq!(
            world.player(ME).physics.vertical_velocity(),
            expected,
            "height {height}, speed {speed}"
        );
        assert_eq!(world.log.iter().filter(|c| *c == "height").count(), 1);
    }
}

const FLIGHT: [&str; 4] = [
    "steer",
    "pitch_by_stick 300 80",
    "wing_sound",
    "flight_physics 300 80 600 -300 -50 -700 -1000",
];

/// A glide whose timer is `timer` and whose frame lasts `delta`.
fn gliding(timer: f32, delta: f32) -> GlideWorld {
    let mut world = inside();
    world.delta = delta;
    world.player_mut(ME).step_timers.set(StepTimerId(0), timer);
    world
}

fn last(world: &GlideWorld) -> &str {
    world.log.last().map(String::as_str).unwrap()
}

#[test]
fn the_glide_update_runs_the_flight_in_order_before_it_asks() {
    let mut world = gliding(1.0, 0.1);
    glide_update(&mut world, ME);
    assert_eq!(
        log(&world),
        [
            FLIGHT[0],
            FLIGHT[1],
            FLIGHT[2],
            FLIGHT[3],
            "about_to_land 40",
            "released Z",
            "wants FeatheryFlap",
            "wants WingWhack",
            "set_state 0"
        ]
    );
    assert_eq!(world.player(ME).step_timers.get(StepTimerId(0)), 0.9);
}

#[test]
fn landing_soon_asks_nothing_of_the_button() {
    let mut world = gliding(1.0, 0.1);
    world.landing = true;
    glide_update(&mut world, ME);
    assert!(!world.log.iter().any(|c| c == "released Z"));
    assert_eq!(last(&world), "set_state 223");
}

#[test]
fn the_timer_is_done_at_exactly_zero_after_the_step() {
    for (timer, delta, done) in [
        (0.1, 0.1, true),
        (0.1, 0.099, false),
        (0.1, 0.5, true),
        (0.0, 0.1, true),
        (0.38, 0.0, false),
    ] {
        let mut world = gliding(timer, delta);
        world.z_released = true;
        glide_update(&mut world, ME);
        let expected = if done { "set_state 223" } else { "set_state 0" };
        assert_eq!(last(&world), expected, "timer {timer}, delta {delta}");
    }
}

#[test]
fn z_released_needs_the_timer_done_to_fall() {
    let mut world = gliding(1.0, 0.1);
    world.z_released = true;
    glide_update(&mut world, ME);
    assert_eq!(last(&world), "set_state 0");
    let mut world = gliding(0.05, 0.1);
    glide_update(&mut world, ME);
    assert_eq!(last(&world), "set_state 0");
}

#[test]
fn a_flap_or_a_wing_whack_once_the_timer_is_done() {
    let cases = [
        (false, false, false, false, "set_state 0"),
        (true, false, false, false, "set_state 348"),
        (false, true, false, false, "set_state 196"),
        (true, true, false, false, "set_state 196"),
        (false, false, true, false, "set_state 348"),
        (false, false, false, true, "set_state 196"),
        (false, false, true, true, "set_state 196"),
    ];
    for (flap, whack, flap_queued, whack_queued, expected) in cases {
        let mut world = gliding(0.05, 0.1);
        world.flap_asked = flap;
        world.whack_asked = whack;
        set_queued(&mut world, ME, flap_queued, whack_queued);
        glide_update(&mut world, ME);
        assert_eq!(
            last(&world),
            expected,
            "{flap} {whack} {flap_queued} {whack_queued}"
        );
    }
}

#[test]
fn before_the_timer_is_done_each_request_queues_itself_and_clears_the_other() {
    let cases = [
        (false, false, 0x0000_0000, 0x0101_0000),
        (true, false, 0x0100_0000, 0x0001_0000),
        (false, true, 0x0001_0000, 0x0100_0000),
        (true, true, 0x0001_0000, 0x0000_0000),
    ];
    for (flap, whack, expected, before) in cases {
        let mut world = gliding(1.0, 0.1);
        world.flap_asked = flap;
        world.whack_asked = whack;
        world.player_mut(ME).scratch.words[0] = before;
        glide_update(&mut world, ME);
        let after = world.player(ME).scratch.words[0];
        if flap || whack {
            assert_eq!(after, expected, "{flap} {whack}");
        } else {
            assert_eq!(after, before);
        }
        assert_eq!(last(&world), "set_state 0");
    }
}

#[test]
fn water_wins_over_everything_in_the_glide() {
    let mut world = gliding(0.05, 0.1);
    world.water = true;
    world.landing = true;
    world.flap_asked = true;
    world.whack_asked = true;
    glide_update(&mut world, ME);
    assert_eq!(last(&world), "set_state 352");
}

// The knock-back's enter turns the yaw through the sine table, which only the game installs from
// the ROM: the oracle compares it (the unit tests cannot install the table).

#[test]
fn the_knockback_update_goes_on_by_the_last_condition() {
    for (stopped, stable, expected) in [
        (false, false, "set_state 0"),
        (true, false, "set_state 190"),
        (false, true, "set_state 187"),
        (true, true, "set_state 187"),
    ] {
        let mut world = inside();
        world.stable = stable;
        let playback = if stopped {
            PlaybackType::Stopped
        } else {
            PlaybackType::Loop
        };
        world
            .player_mut(ME)
            .animation
            .controller_mut()
            .set_playback_type(playback);
        knockback_update(&mut world, ME);
        assert_eq!(last(&world), expected, "{stopped} {stable}");
    }
}

#[test]
fn the_knockback_exit_restores_the_player_before_the_session_ends() {
    let mut world = fresh();
    world.player_mut(ME).state.next = KAZOOIE_GLIDE;
    knockback_exit(&mut world, ME);
    assert_eq!(
        log(&world),
        ["reset_fall_limits", "marker_on", "invulnerable"]
    );
    let mut world = world_leaving();
    knockback_exit(&mut world, ME);
    let mut expected = vec!["reset_fall_limits", "marker_on", "invulnerable"];
    expected.extend(END_OF_SESSION);
    assert_eq!(log(&world), expected);
}

fn world_leaving() -> GlideWorld {
    let mut world = fresh();
    world.player_mut(ME).state.next = KAZOOIE_IDLE;
    world
}

#[test]
fn the_flap_enter_starts_a_descent() {
    let mut world = fresh();
    feathery_flap_enter(&mut world, ME);
    assert_eq!(log(&world), ["enter_shoes", "modes 1 1 1 2"]);
    let block = world.player(ME);
    assert_eq!(block.physics.gravity(), -1100.0);
    assert_eq!(block.physics.vertical_velocity(), 0.0);
    assert_eq!(block.step_timers.get(StepTimerId(0)), 1.7);
    assert_eq!(block.flags.get(PlayerFlagId::HAS_FLAPPED), 1);
    assert_eq!(block.animation.controller().duration(), 0.4);
}

#[test]
fn the_flap_exit_puts_the_limits_back_and_leaves_kazooies_state() {
    let mut world = fresh();
    feathery_flap_exit(&mut world, ME);
    assert_eq!(
        log(&world),
        ["reset_gravity", "reset_terminal_velocity", "leave_shoes"]
    );
}

/// A flap whose timer is `timer` and whose frame lasts `delta`, with the stick in the dead zone.
fn flapping(timer: f32, delta: f32) -> GlideWorld {
    let mut world = fresh();
    world.delta = delta;
    world.player_mut(ME).step_timers.set(StepTimerId(0), timer);
    world.player_mut(ME).stick.zones.zone = StickZone::Dead;
    world
}

#[test]
fn the_flap_maps_the_time_left_over_zero_to_one_point_two() {
    let cases = [
        (0.0, -1000.0, 0.7),
        (0.3, -752.5, 0.575),
        (0.6, -505.0, 0.45),
        (0.9, -257.5, 0.325),
        (1.2, -10.0, 0.2),
    ];
    for (left, terminal, duration) in cases {
        let mut world = flapping(left + 0.25, 0.25);
        feathery_flap_update(&mut world, ME);
        let block = world.player(ME);
        let near = |a: f32, b: f32| (a - b).abs() < 0.01;
        assert!(near(block.physics.terminal_velocity(), terminal), "{left}");
        assert!(
            near(block.animation.controller().duration(), duration),
            "{left}"
        );
    }
}

#[test]
fn the_flap_applies_the_walks_speed_first() {
    let mut world = flapping(1.0, 0.1);
    world.player_mut(ME).physics.set_target_speed(99.0);
    feathery_flap_update(&mut world, ME);
    assert_eq!(world.player(ME).physics.target_speed(), 0.0);
    let mut world = flapping(1.0, 0.1);
    world.player_mut(ME).stick.zones.zone = StickZone::First;
    world.player_mut(ME).stick.zones.position = 0.5;
    feathery_flap_update(&mut world, ME);
    assert_eq!(world.player(ME).physics.target_speed(), 165.0);
}

#[test]
fn the_flap_falls_when_the_time_is_short_and_a_is_released_or_when_landing() {
    // 1.7 - 0.5 is exactly 1.2: not less than 1.2.
    for (timer, a_released, landing, expected) in [
        (1.7, true, false, "set_state 0"),
        (1.6, true, false, "set_state 223"),
        (1.6, false, false, "set_state 0"),
        (3.0, true, false, "set_state 0"),
        (3.0, false, true, "set_state 223"),
        (1.6, false, true, "set_state 223"),
    ] {
        let mut world = flapping(timer, 0.5);
        world.a_released = a_released;
        world.landing = landing;
        feathery_flap_update(&mut world, ME);
        assert_eq!(last(&world), expected, "{timer} {a_released} {landing}");
    }
}

#[test]
fn the_flap_asks_a_only_when_the_time_is_short() {
    let mut world = flapping(3.0, 0.5);
    feathery_flap_update(&mut world, ME);
    assert!(!world.log.iter().any(|c| c.starts_with("released")));
    let mut world = flapping(1.0, 0.5);
    feathery_flap_update(&mut world, ME);
    assert!(world.log.iter().any(|c| c == "released A"));
}

#[test]
fn the_flap_goes_on_to_the_wing_whack_and_the_water_wins() {
    let mut world = flapping(3.0, 0.5);
    world.whack_asked = true;
    world.landing = true;
    feathery_flap_update(&mut world, ME);
    assert_eq!(last(&world), "set_state 196");
    world.log.clear();
    world.water = true;
    feathery_flap_update(&mut world, ME);
    assert_eq!(last(&world), "set_state 352");
}

#[test]
fn the_locked_glide_freezes_the_physics() {
    let mut world = inside();
    glide_locked_enter(&mut world, ME);
    assert_eq!(log(&world), ["modes 1 1 3 7"]);
    assert_eq!(world.player(ME).animation.controller().duration(), 0.8);
}

#[test]
fn the_locked_glide_ends_with_the_lock() {
    let mut world = inside();
    world.player_mut(ME).control_locks.push(ControlLock::LOCKED);
    glide_locked_update(&mut world, ME);
    assert_eq!(last(&world), "set_state 0");
    let mut world = inside();
    glide_locked_update(&mut world, ME);
    assert_eq!(last(&world), "set_state 190");
}

#[test]
fn the_drone_runs_its_hooks_inside_the_session() {
    let mut world = fresh();
    glide_drone_enter(&mut world, ME);
    let mut expected = START_OF_SESSION.to_vec();
    expected.push("drone_enter");
    assert_eq!(log(&world), expected);
    let mut world = world_leaving();
    glide_drone_exit(&mut world, ME);
    let mut expected = vec!["drone_exit"];
    expected.extend(END_OF_SESSION);
    assert_eq!(log(&world), expected);
}
