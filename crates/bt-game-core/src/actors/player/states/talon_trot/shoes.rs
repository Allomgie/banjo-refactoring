//! `actors::player::states::talon_trot::shoes` (TU `bs/btrot.c`, entry points 40 to 55 and the helpers
//! `func_80802380`, `func_808025D8`, `func_808029D8`, `func_80802A4C`): the states of the two shoes that
//! change the trot's jump and walk, each as `<state>_enter`, `_update`, `_exit` and the state table's
//! getter `<state>_hook`. The springy step shoes' jump (0x9C) is a spring in two phases; the claw
//! clamber boots have a jump (0x95) in four phases and a wall walk (0x17C) and idle (0x17B) with a
//! session of their own ([`enter_claw_clamber_session`], [`leave_claw_clamber_session`]) nested inside
//! the trot's session.
//!
//! The phase of a jump is word 0 of the scratch (the springy jump's and the claw jump's, one word each
//! state); a phase beyond the arms runs no arm and stays as it was set (the originals' `switch` has no
//! `default`). The wall walk's flag is U2's `trot_on_wall` (word 1), which the session sets and clears.
//!
//! What the states ask of other owners' code (the shoes' puffs and alarm, the shoes' wall walk and its
//! path tests, the player's shadow, lighting and camera, the voice, the fall height) is the narrow trait
//! [`TalonTrotShoesServices`]: one method per original callee.
//!
//! Equivalence decisions:
//! - The calls without arguments (`func_80800538_bsbtrot()`, `baphysics_reset_gravity()`,
//!   `func_80802A4C_bsbtrot()` and the like in the K&R definitions) pass the player still in `$a0`: the
//!   port passes it. The int result of `func_808029D8_bsbtrot` (declared `int` without `return`) is read
//!   by no caller.
//! - `baanim_getAnimCtrlPtr()` without arguments in the claw jump's update reads the pointer only; the
//!   port reads the controller where the original reads it.

use super::movement::row;
use super::{
    FALL_STATE, JUMP_BUTTON, TalonTrotBounds, apply_trot_speed, enter_talon_trot_session,
    leave_talon_trot_session, set_trot_on_wall, set_walk_animation_speed, switch_trot_animation,
    take_off_shoes_on_b, talon_trot_interrupt, trot_end_wanted, trot_footsteps, trot_jump_state,
    trot_next_state, update_turbo_floor, walk_animation,
};
use crate::actors::player::input::conditions::shoes_mode_is;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::states::beak_barge::AttackServices;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId, ShoesMode,
    StateHook, StateScript, StateTraits, TurnMode, YawUpdateMode,
};
use bt_core::math::vec3::Vec3;
use bt_render::animation::controller::PlaybackType;

/// The state a fall that will hurt goes to (row 0x3D).
const FALL_DAMAGE_STATE: PlayerStateId = PlayerStateId(0x3D);
/// The state of the water (row 0x2D).
const WATER_STATE: PlayerStateId = PlayerStateId(0x2D);
/// The state the clamber's landing in water goes to (row 0x4C).
const WATER_LANDING_STATE: PlayerStateId = PlayerStateId(0x4C);
/// The camera mode the wall walk forces.
const WALL_WALK_CAMERA: u8 = 0x19;
/// The lighting mode of the wall walk.
const WALL_WALK_LIGHTING: i32 = 3;

impl PlayerStateId {
    /// The springy step shoes' jump (row 0x9C).
    pub const SPRINGY_STEP_JUMP: Self = Self(0x9C);
    /// The claw clamber boots' jump (row 0x95).
    pub const CLAW_CLAMBER_JUMP: Self = Self(0x95);
    /// The claw clamber boots' wall walk (row 0x17C).
    pub const CLAW_CLAMBER_WALK: Self = Self(0x17C);
    /// The claw clamber boots' idle on the wall (row 0x17B).
    pub const CLAW_CLAMBER_IDLE: Self = Self(0x17B);
}

/// What the shoes' states ask of other owners' code: one method per original callee (the verification
/// adapter answers each by a stub at the callee's address). A narrow trait of this unit (note 12).
pub trait TalonTrotShoesServices {
    /// `bashoes_entrypoint_17`. The springy step shoes' big puff at the feet.
    fn spring_puff_large(&mut self, player: PlayerSlot);
    /// `bashoes_entrypoint_16`. The springy step shoes' small puff at the feet.
    fn spring_puff_small(&mut self, player: PlayerSlot);
    /// `bashoes_entrypoint_5`. Mutes the countdown's beeps and the shoes' run-out, or not.
    fn set_alarm_muted(&mut self, player: PlayerSlot, muted: bool);
    /// `func_8009DEC0`. A sound on the voice source at a pitch and a volume, each drawn between two.
    fn play_voice_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    );
    /// `func_800956B8`. The height the fall damage counts from, set to where the player is.
    fn reset_fall_height(&mut self, player: PlayerSlot);
    /// `bashoessuck_entrypoint_3`. Starts the wall walk (the collision mode).
    fn enter_wall_walk(&mut self, player: PlayerSlot);
    /// `bashoessuck_entrypoint_2`. Leaves the wall walk.
    fn leave_wall_walk(&mut self, player: PlayerSlot);
    /// `bashoessuck_entrypoint_4`. A frame of the wall walk.
    fn update_wall_walk(&mut self, player: PlayerSlot);
    /// `bashoessuck_entrypoint_1`. Where the wall path ends.
    fn clamber_exit_point(&mut self, player: PlayerSlot) -> Vec3;
    /// `bashoes_entrypoint_2`. The kind of the claw clamber boots' wall (the byte as it is).
    fn clamber_kind(&mut self, player: PlayerSlot) -> u8;
    /// `bamovespline_entrypoint_1`. Whether the player moves backwards along the path within a radius of
    /// its start.
    fn near_path_start(&mut self, player: PlayerSlot, radius: f32) -> bool;
    /// `bamovespline_entrypoint_2`. Whether the player is at the end of the path.
    fn path_at_end(&mut self, player: PlayerSlot) -> bool;
    /// `bamovespline_entrypoint_3`. Whether the path's side flag is set.
    fn path_side_flag(&mut self, player: PlayerSlot) -> bool;
    /// `func_80092880`. The player's shadow on (1) or off (0).
    fn set_shadow_enabled(&mut self, player: PlayerSlot, enabled: i32);
    /// `func_800A2018`. The player's lighting mode; -1 returns to the remembered one.
    fn set_lighting_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800A4DA4`. Forces a camera mode.
    fn force_camera(&mut self, player: PlayerSlot, mode: u8);
    /// `func_800A4E30`. Gives the camera back.
    fn clear_forced_camera(&mut self, player: PlayerSlot);
}

/// The bound of the shoes' states: the trot's own bound and their services.
pub trait TalonTrotShoesBounds: TalonTrotBounds + TalonTrotShoesServices {}

impl<W> TalonTrotShoesBounds for W where W: TalonTrotBounds + TalonTrotShoesServices {}

// ============================================================ the scratch

/// The springy jump's phase (+0x15C).
fn springy_jump_phase(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

fn set_springy_jump_phase_word(scratch: &mut StateScratch, phase: u32) {
    scratch.words[0] = phase;
}

/// The claw clamber jump's phase (+0x15C).
fn clamber_jump_phase(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

fn set_clamber_jump_phase_word(scratch: &mut StateScratch, phase: u32) {
    scratch.words[0] = phase;
}

// ======================================================= the springy step jump

/// Enters a phase of the springy step shoes' jump (`func_80802380_bsbtrot`): 0 gives the gravity back; 1
/// starts the spring's animation once, smoothly, and the physics with the gravity of -2700; 2 lets the
/// shoes puff and shoots the player up at 2383 with a voice; any other phase runs no arm. The word keeps
/// the phase.
#[doc(alias = "func_80802380_bsbtrot")]
pub fn set_springy_jump_phase<W: TalonTrotShoesBounds>(
    world: &mut W,
    player: PlayerSlot,
    phase: u32,
) {
    match phase {
        0 => world.reset_gravity(player),
        1 => {
            let settings = world.animation_settings();
            world
                .player_mut(player)
                .animation
                .play_once_smooth(&settings, 0x298, 1.9);
            world.set_modes(
                player,
                PlayerAnimUpdateMode::NORMAL,
                YawUpdateMode(1),
                TurnMode(3),
                PlayerPhysicsMode(6),
            );
            let block = world.player_mut(player);
            block.physics.set_target_speed(0.0);
            block.physics.set_gravity(-2700.0);
        }
        2 => {
            world.spring_puff_large(player);
            world.set_physics_mode(player, PlayerPhysicsMode(6));
            world
                .player_mut(player)
                .physics
                .set_vertical_velocity(2383.0);
            world.play_voice_random(player, 0x4598, 0.95, 1.05, 0x7FFF, 0x7FFF);
        }
        _ => {}
    }
    set_springy_jump_phase_word(&mut world.player_mut(player).scratch, phase);
}

/// The springy jump's exit (`bsbtrot_entrypoint_40`, K&R): the phase 0, the shoes used up (the available
/// mode), the alarm unmuted, the session's end.
#[doc(alias = "bsbtrot_entrypoint_40")]
pub fn springy_step_jump_exit<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    set_springy_jump_phase(world, player, 0);
    world.set_shoes(player, ShoesMode::AVAILABLE);
    world.set_alarm_muted(player, false);
    leave_talon_trot_session(world, player);
}

/// The springy jump's enter (`bsbtrot_entrypoint_41`, K&R): the session, the alarm muted, the phase word
/// cleared, the phase 1.
#[doc(alias = "bsbtrot_entrypoint_41")]
pub fn springy_step_jump_enter<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_trot_session(world, player);
    world.set_alarm_muted(player, true);
    set_springy_jump_phase_word(&mut world.player_mut(player).scratch, 0);
    set_springy_jump_phase(world, player, 1);
}

/// The springy jump's update (`bsbtrot_entrypoint_42`): in the phase 1 the spring's release at 0.4744 of
/// the animation (phase 2); in the phase 2 the small puff during the first 0.87 of it, the stick's speed,
/// and the fall once the animation is over.
#[doc(alias = "bsbtrot_entrypoint_42")]
pub fn springy_step_jump_update<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    match springy_jump_phase(&world.player(player).scratch) {
        1 => {
            if world.player(player).animation.is_at(0.4744) {
                set_springy_jump_phase(world, player, 2);
            }
        }
        2 => {
            if world.player(player).animation.timer() < 0.87 {
                world.spring_puff_small(player);
            }
            apply_trot_speed(world, player);
            if world.player(player).animation.is_stopped() {
                next = FALL_STATE;
            }
        }
        _ => {}
    }
    world.set_state(player, next);
}

/// The springy jump's row of the state table (`bsbtrot_entrypoint_43`): the interrupt is the shared
/// answer ([`springy_step_jump_interrupt`]).
#[doc(alias = "bsbtrot_entrypoint_43")]
pub fn springy_step_jump_hook<W: TalonTrotShoesBounds>(
    script: StateScript,
) -> Option<StateHook<W>> {
    row(
        script,
        springy_step_jump_exit,
        springy_step_jump_enter,
        springy_step_jump_update,
        springy_step_jump_interrupt,
    )
}

/// The springy jump's interrupt hook: the table's entry is the shared answer (`func_80099B94`).
pub fn springy_step_jump_interrupt<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    <W as AttackServices>::answer_interrupt(world, player);
}

// ===================================================== the claw clamber jump

/// Enters a phase of the claw clamber boots' jump (`func_808025D8_bsbtrot`): 1 starts the jump's
/// animation (the first 0.4 of it, once, from 0.1734), heads for the stick (or keeps the yaw), and jumps
/// at 693 under a gravity of -1200 with a voice; 2, 3 and 4 shorten and then finish the animation; any
/// other phase runs no arm. The word keeps the phase.
#[doc(alias = "func_808025D8_bsbtrot")]
pub fn set_clamber_jump_phase<W: TalonTrotShoesBounds>(
    world: &mut W,
    player: PlayerSlot,
    phase: u32,
) {
    match phase {
        1 => {
            let settings = world.animation_settings();
            let controller = world.player_mut(player).animation.controller_mut();
            controller.reset(&settings);
            controller.set_animation_index(0x11F);
            controller.set_duration(0.9);
            controller.set_transition_duration(0.1);
            controller.set_start(0.1734);
            controller.set_subrange(0.0, 0.4);
            controller.set_playback_type(PlaybackType::Once);
            controller.start();
            world.set_modes(
                player,
                PlayerAnimUpdateMode::NORMAL,
                YawUpdateMode(1),
                TurnMode(3),
                PlayerPhysicsMode(6),
            );
            if world.player(player).stick.distance() != 0.0 {
                let angle = world.stick_angle_in_view(player);
                world.player_mut(player).yaw.set_ideal(angle);
            }
            let ideal = world.player(player).yaw.ideal();
            world.player_mut(player).physics.set_target_yaw(ideal);
            apply_trot_speed(world, player);
            let block = world.player_mut(player);
            let yaw = block.yaw.ideal();
            let speed = block.physics.target_speed();
            block.physics.set_horizontal_velocity(yaw, speed);
            block.physics.set_vertical_velocity(693.0);
            block.physics.set_gravity(-1200.0);
            world.play_voice(player, 0x4432, 1.0);
        }
        2 => world
            .player_mut(player)
            .animation
            .set_end_and_duration(0.6, 4.0),
        3 => world
            .player_mut(player)
            .animation
            .set_end_and_duration(0.7734, 0.9),
        4 => {
            world.refresh_footsteps(player);
            world.player_mut(player).animation.set_end(1.0);
        }
        _ => {}
    }
    set_clamber_jump_phase_word(&mut world.player_mut(player).scratch, phase);
}

/// The claw clamber jump's exit (`bsbtrot_entrypoint_44`, K&R): the gravity back, the session's end.
#[doc(alias = "bsbtrot_entrypoint_44")]
pub fn claw_clamber_jump_exit<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    leave_talon_trot_session(world, player);
}

/// The claw clamber jump's enter (`bsbtrot_entrypoint_45`): the session, the phase word cleared, the
/// phase 1.
#[doc(alias = "bsbtrot_entrypoint_45")]
pub fn claw_clamber_jump_enter<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_trot_session(world, player);
    set_clamber_jump_phase_word(&mut world.player_mut(player).scratch, 0);
    set_clamber_jump_phase(world, player, 1);
}

/// The claw clamber jump's update (`bsbtrot_entrypoint_46`): the turbo floor; the speed stopped while the
/// flag 0x0F is set, else the stick's; the gravity let go with the button on the way up; the phases (1
/// waits for the rising animation, 2 for the landing's height, 3 for the floor, 4 for the animation's end,
/// then the trot's next state); in the air the fall damage and the water.
#[doc(alias = "bsbtrot_entrypoint_46")]
pub fn claw_clamber_jump_update<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_turbo_floor(world, player);
    if world.player(player).flags.get(PlayerFlagId::FALL_HANDLED) != 0 {
        world.player_mut(player).physics.stop_horizontal();
    } else {
        apply_trot_speed(world, player);
    }
    let velocity = world.player(player).physics.velocity();
    if world.button_released(player, JUMP_BUTTON) && velocity.y > 0.0 {
        world.reset_gravity(player);
    }
    match clamber_jump_phase(&world.player(player).scratch) {
        1 => {
            if world.player(player).animation.controller().is_stopped() {
                set_clamber_jump_phase(world, player, 2);
            }
        }
        2 => {
            if world.about_to_land(player, 0x82) {
                set_clamber_jump_phase(world, player, 3);
            }
        }
        3 => {
            world.align_to_floor(player, true);
            if world.is_stable(player) {
                set_clamber_jump_phase(world, player, 4);
            }
        }
        4 => {
            if world.player(player).animation.controller().is_stopped() {
                next = PlayerStateId::TALON_TROT_IDLE;
            }
            next = trot_next_state(world, player, next);
        }
        _ => {}
    }
    if !world.is_stable(player) {
        if world.will_take_fall_damage(player) {
            next = FALL_DAMAGE_STATE;
        }
        if world.in_water(player) {
            next = WATER_LANDING_STATE;
        }
    }
    world.set_state(player, next);
}

/// The claw clamber jump's row (`bsbtrot_entrypoint_47`): the interrupt is the trot's
/// ([`talon_trot_interrupt`]).
#[doc(alias = "bsbtrot_entrypoint_47")]
pub fn claw_clamber_jump_hook<W: TalonTrotShoesBounds>(
    script: StateScript,
) -> Option<StateHook<W>> {
    row(
        script,
        claw_clamber_jump_exit,
        claw_clamber_jump_enter,
        claw_clamber_jump_update,
        talon_trot_interrupt,
    )
}

// ===================================================== the claw clamber session

/// The start of the claw clamber states (`func_808029D8_bsbtrot`, K&R): unless the state before has the
/// wall-walk trait, the wall walk starts, the wall flag is set, the shadow goes off, the lighting mode
/// becomes 3 and the camera is forced to 0x19.
#[doc(alias = "func_808029D8_bsbtrot")]
pub fn enter_claw_clamber_session<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    let previous_walks = world
        .player(player)
        .state
        .previous_has(&world.players().state_table, StateTraits::WALL_WALK);
    if previous_walks {
        return;
    }
    world.enter_wall_walk(player);
    set_trot_on_wall(&mut world.player_mut(player).scratch, true);
    world.set_shadow_enabled(player, 0);
    world.set_lighting_mode(player, WALL_WALK_LIGHTING);
    world.force_camera(player, WALL_WALK_CAMERA);
}

/// The end of the claw clamber states (`func_80802A4C_bsbtrot`, K&R): unless the state after has the
/// wall-walk trait, the wall walk ends, the wall flag is cleared, the shadow comes back, the lighting
/// returns to the remembered mode and the camera is given back.
#[doc(alias = "func_80802A4C_bsbtrot")]
pub fn leave_claw_clamber_session<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    let next_walks = world
        .player(player)
        .state
        .next_has(&world.players().state_table, StateTraits::WALL_WALK);
    if next_walks {
        return;
    }
    world.leave_wall_walk(player);
    set_trot_on_wall(&mut world.player_mut(player).scratch, false);
    world.set_shadow_enabled(player, 1);
    world.set_lighting_mode(player, -1);
    world.clear_forced_camera(player);
}

// ====================================================== the claw clamber walk

/// The wall walk's enter (`bsbtrot_entrypoint_48`): the trot's session, the clamber's, the walking loop
/// by the shoes, the modes and the walk animation's speed range.
#[doc(alias = "bsbtrot_entrypoint_48")]
pub fn claw_clamber_walk_enter<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_trot_session(world, player);
    enter_claw_clamber_session(world, player);
    let animation = super::walk_animation(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, animation, 0.53);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(2),
        YawUpdateMode(1),
        TurnMode(9),
        PlayerPhysicsMode(0x12),
    );
    set_walk_animation_speed(world, player);
}

/// The wall walk's update (`bsbtrot_entrypoint_49`): the fall height, the shoes off on B, the walk
/// animation's speed, the turbo floor, the walking animation, the wall walk's frame, the stick's speed
/// and the footsteps; then the decision, each overriding the one before: the idle on the wall when the
/// stick rests and the player is slow; the end when asked for or when the boots are off; the jump's state
/// on a press of the jump button; the water; the fall at the path's start; the walk at the path's side
/// flag; at the path's end the drone's jump to the exit point (for the wall kind 2) or the walk.
#[doc(alias = "bsbtrot_entrypoint_49")]
pub fn claw_clamber_walk_update<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.reset_fall_height(player);
    take_off_shoes_on_b(world, player);
    set_walk_animation_speed(world, player);
    update_turbo_floor(world, player);
    let animation = walk_animation(world, player);
    switch_trot_animation(world, player, animation);
    world.update_wall_walk(player);
    apply_trot_speed(world, player);
    trot_footsteps(world, player);
    let block = world.player(player);
    if block.stick.zone() == StickZone::Dead && block.physics.slower_than(1.0) {
        next = PlayerStateId::CLAW_CLAMBER_IDLE;
    }
    if trot_end_wanted(world, player)
        || !shoes_mode_is(world, player, ShoesMode::CLAW_CLAMBER_BOOTS)
    {
        next = PlayerStateId::TALON_TROT_END;
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = trot_jump_state(world, player, next);
    }
    if world.in_water(player) {
        next = WATER_STATE;
    }
    if world.near_path_start(player, 100.0) {
        next = PlayerStateId::TALON_TROT_FALL;
    }
    if world.path_side_flag(player) {
        next = PlayerStateId::TALON_TROT_WALK;
    }
    if world.path_at_end(player) {
        if world.clamber_kind(player) == 2 {
            let point = world.clamber_exit_point(player);
            next = world.request_drone(player, DroneRequest::JumpTo(&point));
        } else {
            next = PlayerStateId::TALON_TROT_WALK;
        }
    }
    world.set_state(player, next);
}

/// The wall walk's exit (`bsbtrot_entrypoint_50`): the clamber's session's end, then the trot's.
#[doc(alias = "bsbtrot_entrypoint_50")]
pub fn claw_clamber_walk_exit<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    leave_claw_clamber_session(world, player);
    leave_talon_trot_session(world, player);
}

/// The wall walk's row (`bsbtrot_entrypoint_51`): the interrupt is the trot's.
#[doc(alias = "bsbtrot_entrypoint_51")]
pub fn claw_clamber_walk_hook<W: TalonTrotShoesBounds>(
    script: StateScript,
) -> Option<StateHook<W>> {
    row(
        script,
        claw_clamber_walk_exit,
        claw_clamber_walk_enter,
        claw_clamber_walk_update,
        talon_trot_interrupt,
    )
}

// ====================================================== the claw clamber idle

/// The idle on the wall's enter (`bsbtrot_entrypoint_52`, K&R): the trot's session, the clamber's, the
/// standing loop of the boots, the modes and the speed 0.
#[doc(alias = "bsbtrot_entrypoint_52")]
pub fn claw_clamber_idle_enter<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_trot_session(world, player);
    enter_claw_clamber_session(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, 0x86, 1.3);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(9),
        PlayerPhysicsMode(0x12),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
}

/// The idle on the wall's update (`bsbtrot_entrypoint_53`): the shoes off on B, the turbo floor, the wall
/// walk's frame; the end when the boots are off; the trot's decision over that.
#[doc(alias = "bsbtrot_entrypoint_53")]
pub fn claw_clamber_idle_update<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    take_off_shoes_on_b(world, player);
    update_turbo_floor(world, player);
    world.update_wall_walk(player);
    if !shoes_mode_is(world, player, ShoesMode::CLAW_CLAMBER_BOOTS) {
        next = PlayerStateId::TALON_TROT_END;
    }
    let next = trot_next_state(world, player, next);
    world.set_state(player, next);
}

/// The idle on the wall's exit (`bsbtrot_entrypoint_54`): the clamber's session's end, then the trot's.
#[doc(alias = "bsbtrot_entrypoint_54")]
pub fn claw_clamber_idle_exit<W: TalonTrotShoesBounds>(world: &mut W, player: PlayerSlot) {
    leave_claw_clamber_session(world, player);
    leave_talon_trot_session(world, player);
}

/// The idle on the wall's row (`bsbtrot_entrypoint_55`): the interrupt is the trot's.
#[doc(alias = "bsbtrot_entrypoint_55")]
pub fn claw_clamber_idle_hook<W: TalonTrotShoesBounds>(
    script: StateScript,
) -> Option<StateHook<W>> {
    row(
        script,
        claw_clamber_idle_exit,
        claw_clamber_idle_enter,
        claw_clamber_idle_update,
        talon_trot_interrupt,
    )
}

#[cfg(test)]
#[path = "shoes_tests.rs"]
mod tests;
