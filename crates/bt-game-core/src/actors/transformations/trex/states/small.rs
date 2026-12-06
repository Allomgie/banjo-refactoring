//! `actors::transformations::trex::states::small` (TU `bs/trexsmall.c`, overlay `bstrexsmall`):
//! the states of the small T-Rex (Terrydactyland's, class 16, states 0x13B to 0x146): landing,
//! death, drone, fall, jump, flinch, knockback, rest, roar, run, idle and walk, with the family's
//! session (the stick's zones, the shadow, the hit spheres, the collision size, the gravity and
//! the egg option), the roar's sound and the death's dust ring. What both T-Rex forms share is
//! in the parent module.
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1): the hooks are `<state>_<script>`
//! functions over the family's bounds, the state table's getters are `<state>_hook`, and each
//! hook ends in at most one `set_state`.
//!
//! Equivalence decisions:
//! - The phases and the roar's sound mode are raw bytes of the scratch (G1): an enum with
//!   `of(byte)` each; a byte outside it runs no arm (the originals' `switch` has no `default`).
//! - The roar's sound description (`D_80801AF0_bstrexsmall`, 24 bytes) is ROM content of the
//!   overlay: [`ROAR_SOUND`] names it, the world reads it.
//! - The roar's message goes to the props near the player with the player's slot as its
//!   argument (the original reads the slot's word of the record).
//! - The source id of the roar's sound is kept as a byte (the original's `sb`).
//! - The interrupt hooks the table names (`_basudie_entrypoint_11`, `_bsdrone_entrypoint_3`)
//!   are the shared thin hooks.

use super::{
    IdleCues, JUMP_BUTTON, JumpTuning, ROAR_BUTTON, RoarReach, Stride, TrexBounds, TrexFallPhase,
    TrexJumpPhase, TrexSize, apply_stick_speed, death_interrupt_hook, drone_interrupt_hook,
    is_control_interrupt, move_next_state, phase, play_idle_cues, row, set_fall_phase,
    set_jump_phase, set_phase, stand_next_state, start_stride,
};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::SoundScriptRef;
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateClass, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use bt_audio::sfx::SourceId;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{max_f32, max_i32};
use bt_core::math::vec3::Vec3;
use bt_render::animation::controller::PlaybackType;

// ===================================================================== names

impl Message {
    /// The large T-Rex's roar (wave 5's kinds answer it).
    pub const LARGE_ROAR: Self = Self(0x1B);
    /// The small T-Rex's short roar.
    pub const SMALL_ROAR_SHORT: Self = Self(0x1D);
    /// The small T-Rex's long roar.
    pub const SMALL_ROAR_LONG: Self = Self(0x1E);
}

/// `D_80801AF0_bstrexsmall`: the roar's sound description (ROM content of the overlay).
pub const ROAR_SOUND: SoundScriptRef = SoundScriptRef(0);

/// The small T-Rex's roar reach (H4).
pub const REACH: RoarReach = RoarReach {
    near_squared: 40000.0,
    far_squared: 250000.0,
};

/// The small T-Rex's jump (H3).
pub const JUMP: JumpTuning = JumpTuning {
    vertical_velocity: 1100.0,
    gravity: -1800.0,
    pitch: (1.3, 1.35),
    volume: 22000,
};

/// The small T-Rex's idle cues (H9): the frames.
pub const IDLE_CUES: IdleCues = IdleCues {
    first: 0.095,
    second: 0.545,
    third: 0.82,
    fourth: 0.92,
    first_pitch: 1.2,
    second_pitch: (1.2, 1.4),
    third_pitch: 1.2,
    fourth_pitch: 1.3,
};

/// The run's stride (H9).
pub const RUN: Stride = Stride {
    animation: 0x1CF,
    duration: 0.7,
    physics: PlayerPhysicsMode(2),
    yaw_limit: 500.0,
    yaw_rate: 6.5,
    speeds: [300.0, 600.0, 0.86, 0.48],
};

/// The walk's stride (H9).
pub const WALK: Stride = Stride {
    animation: 0x1CE,
    duration: 1.2,
    physics: PlayerPhysicsMode(2),
    yaw_limit: 500.0,
    yaw_rate: 6.5,
    speeds: [100.0, 300.0, 1.15, 0.61],
};

/// The knockback animation of the flinch and the knockback: the asset and the range's end.
const KNOCKBACK_ANIMATION: i32 = 0x147;
const KNOCKBACK_RANGE_END: f32 = 0.69;

// =================================================================== phases

/// T5 \[G1\]. The death's phases (byte 0): falling, bouncing, sliding, lying.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeathPhase {
    Falling = 0,
    Bouncing = 1,
    Sliding = 2,
    Lying = 3,
}

impl DeathPhase {
    fn of(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Falling),
            1 => Some(Self::Bouncing),
            2 => Some(Self::Sliding),
            3 => Some(Self::Lying),
            _ => None,
        }
    }
}

/// T6 \[G1\]. The roar's phases (byte 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoarPhase {
    /// 0: not started or over.
    Ended = 0,
    /// 1: the start (until the roar's mark).
    Start = 1,
    /// 2: the short roar.
    Short = 2,
    /// 3: the long roar.
    Long = 3,
}

impl RoarPhase {
    /// The phase of a scratch byte.
    pub fn of(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Ended),
            1 => Some(Self::Start),
            2 => Some(Self::Short),
            3 => Some(Self::Long),
            _ => None,
        }
    }
}

/// T6 \[G1\]. The roar's sound modes (byte 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoarSound {
    /// 0: none yet.
    Ended = 0,
    /// 1: silent.
    Silent = 1,
    /// 2: playing.
    Playing = 2,
    /// 3: fading out.
    Fading = 3,
}

impl RoarSound {
    /// The mode of a scratch byte.
    pub fn of(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Ended),
            1 => Some(Self::Silent),
            2 => Some(Self::Playing),
            3 => Some(Self::Fading),
            _ => None,
        }
    }
}

// ================================================================= the scratch

/// +0x15D: whether the roar's button is held (it chooses the long roar).
const ROAR_HELD: usize = 1;
/// +0x15E: the roar's sound mode.
const ROAR_MODE: usize = 2;
/// +0x160: the roar's sound source (0 none).
const ROAR_SOURCE: usize = 4;
/// +0x16C: the death's speed (floats\[0\]).
const DEATH_SPEED: usize = 0;

// ============================================================== the interrupts

/// The interrupt hook of most states (`func_8080005C_bstrexsmall`): the answer a state gives.
#[doc(alias = "func_8080005C_bstrexsmall")]
pub fn answer_interrupt_hook<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt(player);
}

/// The roar's interrupt (`func_8080007C_bstrexsmall`): the four control codes are left alone,
/// anything else is answered as a state does.
#[doc(alias = "func_8080007C_bstrexsmall")]
pub fn roar_interrupt<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    if !is_control_interrupt(world.player(player).state.interrupt()) {
        world.answer_interrupt(player);
    }
}

// ============================================================= the roar's sound

/// Sets the roar's sound mode (`func_808000C8_bstrexsmall`): a source of the old mode 0 is
/// forgotten; the silent and the ended modes finish a source that plays; the playing mode starts
/// one (kept as a byte).
#[doc(alias = "func_808000C8_bstrexsmall")]
pub fn set_roar_sound<W: TrexBounds>(world: &mut W, player: PlayerSlot, mode: RoarSound) {
    let scratch = &mut world.player_mut(player).scratch;
    if scratch.byte(ROAR_MODE) == 0 {
        scratch.set_byte(ROAR_SOURCE, 0);
    }
    scratch.set_byte(ROAR_MODE, mode as u8);
    match mode {
        RoarSound::Ended | RoarSound::Silent => {
            let source = world.player(player).scratch.byte(ROAR_SOURCE);
            if source != 0 {
                world.finish_source(SourceId(source));
                world.player_mut(player).scratch.set_byte(ROAR_SOURCE, 0);
            }
        }
        RoarSound::Playing => {
            let source = world.start_source(player, None, ROAR_SOUND);
            world
                .player_mut(player)
                .scratch
                .set_byte(ROAR_SOURCE, source.0);
        }
        RoarSound::Fading => {}
    }
}

// ================================================================== the session

/// Leaves the family (`bstrexsmall_entrypoint_1`, K&R; every exit hook of the family): unless the
/// next state is of the class too, the roar's sound ends and the zones, the shadow, the hit
/// spheres, the collision size, the probe, the gravity and the egg option are put back.
#[doc(alias = "bstrexsmall_entrypoint_1")]
pub fn leave_small_trex_session<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    if block
        .state
        .next_is(&world.players().state_table, StateClass::TREX_SMALL)
    {
        return;
    }
    set_roar_sound(world, player, RoarSound::Ended);
    let block = world.player_mut(player);
    block.stick.pop_zones();
    block.model.set_shadow_scale(1.0);
    block.hit_spheres.restore();
    block.collision.reset_size();
    block.collision.set_probe_top(0.0);
    world.reset_gravity(player);
    world
        .player_mut(player)
        .egg_selection
        .set_option(EggOptions::NO_CYCLE, false);
}

/// Enters the family (`bstrexsmall_entrypoint_2`, K&R; every enter hook of the family): unless the
/// previous state is of the class too, the roar's mode starts silent and the zones, the shadow,
/// the two hit spheres, the collision size, the probe, the gravity and the egg option are set.
#[doc(alias = "bstrexsmall_entrypoint_2")]
pub fn enter_small_trex_session<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    if block
        .state
        .previous_is(&world.players().state_table, StateClass::TREX_SMALL)
    {
        return;
    }
    world.player_mut(player).scratch.set_byte(ROAR_MODE, 0);
    set_roar_sound(world, player, RoarSound::Silent);
    let block = world.player_mut(player);
    block.stick.push_zones();
    block.stick.set_zone_max(0, 0.12);
    block.stick.set_zone_max(1, 0.6);
    block.stick.set_zone_max(2, 1.0);
    block.model.set_shadow_scale(1.5);
    block.hit_spheres.save();
    block.hit_spheres.set_radius(0, 70.0);
    block.hit_spheres.set_height(0, 0.0);
    block.hit_spheres.set_radius(1, 80.0);
    block.hit_spheres.set_height(1, 0.0);
    block.collision.set_size(100.0, 56.0);
    block.collision.set_probe_top(125.0);
    block.physics.set_gravity(-3000.0);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, true);
}

/// The family's update (`bstrexsmall_entrypoint_3`, K&R; every update hook of the family): the
/// roar's sound fades out by 60000 volume units a second and ends at 0.
///
/// # Panics
///
/// For a frame time that makes the new volume leave the `i32` range, where the original stops
/// the game at the conversion to an integer.
#[doc(alias = "bstrexsmall_entrypoint_3")]
pub fn update_small_trex_session<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let scratch = world.player(player).scratch;
    let source = scratch.byte(ROAR_SOURCE);
    if source != 0 && RoarSound::of(scratch.byte(ROAR_MODE)) == Some(RoarSound::Fading) {
        let volume = i32::from(world.source_volume(SourceId(source)));
        let frame_time = world.frame_time().delta();
        let fade = max_i32(0, truncate_to_i32(volume as f32 - frame_time * 60000.0));
        if fade != 0 {
            let source = world.player(player).scratch.byte(ROAR_SOURCE);
            world.set_source_volume(SourceId(source), fade as u32);
        } else {
            set_roar_sound(world, player, RoarSound::Silent);
        }
    }
}

// ================================================================= landing (0x13B)

/// The landing's exit (`func_80800364_bstrexsmall`).
#[doc(alias = "func_80800364_bstrexsmall")]
pub fn landing_exit<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    leave_small_trex_session(world, player);
}

/// The landing's enter (`func_80800384_bstrexsmall`).
#[doc(alias = "func_80800384_bstrexsmall")]
pub fn landing_enter<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    enter_small_trex_session(world, player);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).yaw.set_bounded_speed(500.0, 6.5);
}

/// The landing's update (`func_808003D0_bstrexsmall`): idle when the animation has stopped.
#[doc(alias = "func_808003D0_bstrexsmall")]
pub fn landing_update<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player);
    update_small_trex_session(world, player);
    if world.player(player).animation.is_stopped() {
        next = PlayerStateId::TREX_SMALL_IDLE;
    }
    let next = stand_next_state(world, player, TrexSize::Small, next);
    world.set_state(player, next);
}

/// The landing's row of the state table (`bstrexsmall_entrypoint_0`).
#[doc(alias = "bstrexsmall_entrypoint_0")]
pub fn landing_hook<W: TrexBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        landing_exit,
        landing_enter,
        landing_update,
        answer_interrupt_hook,
    )
}

// ================================================================== death (0x13C)

/// The death's dust ring (`func_80800680_bstrexsmall`): eight low puffs round the player.
#[doc(alias = "func_80800680_bstrexsmall")]
pub fn puff_dust_ring<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let mut angle = 0.0_f32;
    while angle < 360.0 {
        world.puff_low(player, angle, 230.0);
        angle += 45.0;
    }
}

/// The death's exit (`func_8080070C_bstrexsmall`): the pitch and the roll level out.
#[doc(alias = "func_8080070C_bstrexsmall")]
pub fn death_exit<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_death(player);
    let block = world.player_mut(player);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
}

/// The death's enter (`func_80800744_bstrexsmall`): the animation plays once without the smooth
/// transition, the death starts with the camera and the cry plays.
#[doc(alias = "func_80800744_bstrexsmall")]
pub fn death_enter<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    let block = world.player_mut(player);
    block.scratch.floats[DEATH_SPEED] = 250.0;
    let speed = block.scratch.floats[DEATH_SPEED];
    let controller = block.animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(0x148);
    controller.set_subrange(0.0, 0.12);
    controller.set_duration(4.5);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    world.start_death_with_camera(player, speed, 800.0, -2400.0, 10.0);
    world.player_mut(player).pitch.set_rate(1000.0, 12.0);
    world.play_random_cry(player, 1.4);
    set_phase(&mut world.player_mut(player).scratch, 0);
}

/// The death's update (`func_80800818_bstrexsmall`): falls, bounces (the dust ring, the cry and
/// the rumble), slides on (the dust) and lies; the speed drops by 7 a frame.
#[doc(alias = "func_80800818_bstrexsmall")]
pub fn death_update<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    world.update_death(player);
    let speed = world.player(player).scratch.floats[DEATH_SPEED];
    world.player_mut(player).physics.set_target_speed(speed);
    match DeathPhase::of(phase(&world.player(player).scratch)) {
        Some(DeathPhase::Falling) => {
            if world.about_to_land(player, 0x5A) {
                set_phase(
                    &mut world.player_mut(player).scratch,
                    DeathPhase::Bouncing as u8,
                );
            }
        }
        Some(DeathPhase::Bouncing) => {
            if world.player(player).is_stable() {
                world.play_voice_with_volume(player, 0x428, 1.0, 0x4650);
                world.rumble(
                    player,
                    RumbleRequest::Fading {
                        start: 1.0,
                        end: 1.0,
                        duration: 0.4,
                    },
                );
                puff_dust_ring(world, player);
                world.play_death_cry_low(player);
                let block = world.player_mut(player);
                block.animation.set_end_and_duration(0.6, 2.5);
                set_phase(&mut block.scratch, DeathPhase::Sliding as u8);
            }
        }
        Some(DeathPhase::Sliding) => {
            let block = world.player_mut(player);
            let speed = max_f32(block.scratch.floats[DEATH_SPEED] - 7.0, 0.0);
            block.scratch.floats[DEATH_SPEED] = speed;
            if speed > 140.0 {
                world.puff_cycle(player);
            }
            let block = world.player_mut(player);
            if block.animation.controller().is_stopped() {
                block.animation.set_end(1.0);
                set_phase(&mut block.scratch, DeathPhase::Lying as u8);
                block.scratch.floats[DEATH_SPEED] = 0.0;
            }
        }
        Some(DeathPhase::Lying) | None => {}
    }
    world.set_state(player, PlayerStateId::NONE);
}

/// The death's row of the state table (`bstrexsmall_entrypoint_4`).
#[doc(alias = "bstrexsmall_entrypoint_4")]
pub fn death_hook<W: TrexBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        death_exit,
        death_enter,
        death_update,
        death_interrupt_hook,
    )
}

// ================================================================== drone (0x13D)

/// The drone's exit (`func_80800998_bstrexsmall`).
#[doc(alias = "func_80800998_bstrexsmall")]
pub fn drone_exit<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    leave_small_trex_session(world, player);
    world.drone_exit(player);
}

/// The drone's enter (`func_808009C0_bstrexsmall`).
#[doc(alias = "func_808009C0_bstrexsmall")]
pub fn drone_enter<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    enter_small_trex_session(world, player);
    world.drone_enter(player);
}

/// The drone's update (`func_808009E8_bstrexsmall`).
#[doc(alias = "func_808009E8_bstrexsmall")]
pub fn drone_update<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
    update_small_trex_session(world, player);
}

/// The drone's row of the state table (`bstrexsmall_entrypoint_5`).
#[doc(alias = "bstrexsmall_entrypoint_5")]
pub fn drone_hook<W: TrexBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit,
        drone_enter,
        drone_update,
        drone_interrupt_hook,
    )
}

// =================================================================== fall (0x13E)

/// The fall's exit (`func_80800AF0_bstrexsmall`).
#[doc(alias = "func_80800AF0_bstrexsmall")]
pub fn fall_exit<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    leave_small_trex_session(world, player);
}

/// The fall's enter (`func_80800B10_bstrexsmall`): the phase starts at the falling (the original
/// clears the byte first, which the phase setter's own store makes no difference to).
#[doc(alias = "func_80800B10_bstrexsmall")]
pub fn fall_enter<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    enter_small_trex_session(world, player);
    set_fall_phase(world, player, TrexFallPhase::Falling);
}

/// The fall's update (`func_80800B40_bstrexsmall`): the landing is awaited, then the landing
/// state.
#[doc(alias = "func_80800B40_bstrexsmall")]
pub fn fall_update<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_small_trex_session(world, player);
    apply_stick_speed(world, player, TrexSize::Small);
    match TrexFallPhase::of(phase(&world.player(player).scratch)) {
        Some(TrexFallPhase::Falling) => {
            if world.about_to_land(player, 0x82) {
                set_fall_phase(world, player, TrexFallPhase::Landing);
            }
        }
        Some(TrexFallPhase::Landing) => {
            world.align_to_floor(player);
            if world.player(player).is_stable() {
                world.refresh_footsteps(player);
                world.player_mut(player).physics.set_target_speed(0.0);
                next = PlayerStateId::TREX_SMALL_LANDING;
            }
        }
        Some(TrexFallPhase::Ended) | None => {}
    }
    world.set_state(player, next);
}

/// The fall's row of the state table (`bstrexsmall_entrypoint_6`).
#[doc(alias = "bstrexsmall_entrypoint_6")]
pub fn fall_hook<W: TrexBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        fall_exit,
        fall_enter,
        fall_update,
        answer_interrupt_hook,
    )
}

// ================================================================= roar reach

/// Whether a roar reaches a point (`bstrexsmall_entrypoint_7`, the attack classifier's test): the
/// shared helper over the small T-Rex's distances.
#[doc(alias = "bstrexsmall_entrypoint_7")]
pub fn roar_reaches<W: TrexBounds>(world: &mut W, player: PlayerSlot, target: &Vec3) -> bool {
    super::roar_reaches(world, player, target, &REACH)
}

// =================================================================== jump (0x13F)

/// The jump's exit (`func_80800E94_bstrexsmall`): the jump ends (the gravity returns), the
/// session is left.
#[doc(alias = "func_80800E94_bstrexsmall")]
pub fn jump_exit<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    set_jump_phase(world, player, TrexJumpPhase::Ended, &JUMP);
    leave_small_trex_session(world, player);
}

/// The jump's enter (`func_80800EC0_bstrexsmall`): the phase starts at the rising (the original
/// clears the byte first, which the phase setter's own store makes no difference to).
#[doc(alias = "func_80800EC0_bstrexsmall")]
pub fn jump_enter<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    enter_small_trex_session(world, player);
    set_jump_phase(world, player, TrexJumpPhase::Rising, &JUMP);
}

/// The jump's update (`func_80800EF0_bstrexsmall`): the button's release cuts the rise short;
/// the landing is awaited, then the landing state.
#[doc(alias = "func_80800EF0_bstrexsmall")]
pub fn jump_update<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_small_trex_session(world, player);
    let velocity = world.player(player).physics.velocity();
    if world.button_released(player, JUMP_BUTTON) && velocity.y > 0.0 {
        world.reset_gravity(player);
    }
    match TrexJumpPhase::of(phase(&world.player(player).scratch)) {
        Some(TrexJumpPhase::Rising) => {
            apply_stick_speed(world, player, TrexSize::Small);
            if world.about_to_land(player, 0x82) {
                set_jump_phase(world, player, TrexJumpPhase::Landing, &JUMP);
            }
        }
        Some(TrexJumpPhase::Landing) => {
            world.align_to_floor(player);
            apply_stick_speed(world, player, TrexSize::Small);
            if world.player(player).is_stable() {
                world.refresh_footsteps(player);
                world.player_mut(player).physics.set_target_speed(0.0);
                next = PlayerStateId::TREX_SMALL_LANDING;
            }
        }
        Some(TrexJumpPhase::Ended) | None => {}
    }
    world.set_state(player, next);
}

/// The jump's row of the state table (`bstrexsmall_entrypoint_8`).
#[doc(alias = "bstrexsmall_entrypoint_8")]
pub fn jump_hook<W: TrexBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        jump_exit,
        jump_enter,
        jump_update,
        answer_interrupt_hook,
    )
}

// ================================================================= flinch (0x140)

/// The flinch's exit (`func_80801004_bstrexsmall`).
#[doc(alias = "func_80801004_bstrexsmall")]
pub fn flinch_exit<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    leave_small_trex_session(world, player);
}

/// The flinch's enter (`func_8080102C_bstrexsmall`): the knockback's first mode.
#[doc(alias = "func_8080102C_bstrexsmall")]
pub fn flinch_enter<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    enter_small_trex_session(world, player);
    world.start_knockback(player, 1);
    world.play_knockback_animation(player, KNOCKBACK_ANIMATION, KNOCKBACK_RANGE_END);
}

/// The flinch's update (`func_8080106C_bstrexsmall`): the eyes open half way, idle at the end.
#[doc(alias = "func_8080106C_bstrexsmall")]
pub fn flinch_update<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_small_trex_session(world, player);
    if world.player(player).animation.is_at(0.5) {
        world.open_eyes(player);
    }
    if world.knockback_done(player) {
        next = PlayerStateId::TREX_SMALL_IDLE;
    }
    world.set_state(player, next);
}

/// The flinch's row of the state table (`bstrexsmall_entrypoint_9`).
#[doc(alias = "bstrexsmall_entrypoint_9")]
pub fn flinch_hook<W: TrexBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        flinch_exit,
        flinch_enter,
        flinch_update,
        answer_interrupt_hook,
    )
}

// ============================================================== knockback (0x141)

/// The knockback's exit (`func_808010E8_bstrexsmall`).
#[doc(alias = "func_808010E8_bstrexsmall")]
pub fn knockback_exit<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    leave_small_trex_session(world, player);
}

/// The knockback's enter (`func_80801110_bstrexsmall`): the knockback's second mode.
#[doc(alias = "func_80801110_bstrexsmall")]
pub fn knockback_enter<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    enter_small_trex_session(world, player);
    world.start_knockback(player, 2);
    world.play_knockback_animation(player, KNOCKBACK_ANIMATION, KNOCKBACK_RANGE_END);
}

/// The knockback's update (`func_80801150_bstrexsmall`): idle at the end.
#[doc(alias = "func_80801150_bstrexsmall")]
pub fn knockback_update<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_small_trex_session(world, player);
    if world.knockback_done(player) {
        next = PlayerStateId::TREX_SMALL_IDLE;
    }
    world.set_state(player, next);
}

/// The knockback's row of the state table (`bstrexsmall_entrypoint_10`).
#[doc(alias = "bstrexsmall_entrypoint_10")]
pub fn knockback_hook<W: TrexBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        knockback_exit,
        knockback_enter,
        knockback_update,
        answer_interrupt_hook,
    )
}

// =================================================================== rest (0x142)

/// The rest's exit (`func_808011A8_bstrexsmall`).
#[doc(alias = "func_808011A8_bstrexsmall")]
pub fn rest_exit<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_rest(player);
    leave_small_trex_session(world, player);
}

/// The rest's enter (`func_808011D0_bstrexsmall`).
#[doc(alias = "func_808011D0_bstrexsmall")]
pub fn rest_enter<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    enter_small_trex_session(world, player);
    world.enter_rest(player);
}

/// The rest's update (`func_808011F8_bstrexsmall`): the state the rest goes on to when it is over.
#[doc(alias = "func_808011F8_bstrexsmall")]
pub fn rest_update<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.update_rest(player) {
        next = world.state_after_rest(player);
    }
    update_small_trex_session(world, player);
    world.set_state(player, next);
}

/// The rest's row of the state table (`bstrexsmall_entrypoint_11`).
#[doc(alias = "bstrexsmall_entrypoint_11")]
pub fn rest_hook<W: TrexBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        rest_exit,
        rest_enter,
        rest_update,
        answer_interrupt_hook,
    )
}

// =================================================================== roar (0x143)

/// Sends a roar's message to the props near the player (`func_80801258_bstrexsmall`), with the
/// player's slot as its argument.
#[doc(alias = "func_80801258_bstrexsmall")]
pub fn send_roar_message<W: TrexBounds>(world: &mut W, player: PlayerSlot, message: Message) {
    let block = world.player(player);
    let position = block.position.get();
    let slot = block.slot.0;
    world.send_message_around(&position, message, slot);
}

/// Sets the roar's phase (`func_80801294_bstrexsmall`): the old short and long phases send their
/// message; the byte is stored before the phase's work.
#[doc(alias = "func_80801294_bstrexsmall")]
pub fn set_roar_phase<W: TrexBounds>(world: &mut W, player: PlayerSlot, new: RoarPhase) {
    match RoarPhase::of(phase(&world.player(player).scratch)) {
        Some(RoarPhase::Short) => send_roar_message(world, player, Message::SMALL_ROAR_SHORT),
        Some(RoarPhase::Long) => send_roar_message(world, player, Message::SMALL_ROAR_LONG),
        _ => {}
    }
    set_phase(&mut world.player_mut(player).scratch, new as u8);
    match new {
        RoarPhase::Ended => set_roar_sound(world, player, RoarSound::Fading),
        RoarPhase::Start => {
            enter_small_trex_session(world, player);
            let settings = *world.animation_settings();
            world
                .player_mut(player)
                .animation
                .play_once_smooth(&settings, 0x1D0, 3.1);
            world.set_modes(
                player,
                PlayerAnimUpdateMode(1),
                YawUpdateMode(3),
                TurnMode(8),
                PlayerPhysicsMode(2),
            );
            let block = world.player_mut(player);
            block.yaw.set_bounded_speed(55.0, 0.8);
            block.physics.set_target_speed(0.0);
            block.scratch.set_byte(ROAR_HELD, 1);
        }
        RoarPhase::Short => world
            .player_mut(player)
            .animation
            .controller_mut()
            .set_subrange(0.0, 0.29),
        RoarPhase::Long => world
            .player_mut(player)
            .animation
            .controller_mut()
            .set_subrange(0.0, 0.49),
    }
}

/// The roar's exit (`func_808013E8_bstrexsmall`).
#[doc(alias = "func_808013E8_bstrexsmall")]
pub fn roar_exit<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    leave_small_trex_session(world, player);
    set_roar_phase(world, player, RoarPhase::Ended);
}

/// The roar's enter (`func_80801414_bstrexsmall`).
#[doc(alias = "func_80801414_bstrexsmall")]
pub fn roar_enter<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    set_phase(&mut world.player_mut(player).scratch, 0);
    set_roar_phase(world, player, RoarPhase::Start);
}

/// The roar's update (`func_80801438_bstrexsmall`): in a cutscene the turn mode 8 becomes 2; the
/// start's marks start the sound and choose the short or the long roar by the button; the roars
/// fade the sound and end in idle.
#[doc(alias = "func_80801438_bstrexsmall")]
pub fn roar_update<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_small_trex_session(world, player);
    if world.in_cutscene() && world.player(player).turn_control.mode() == TurnMode(8) {
        world.player_mut(player).turn_control.set_mode(TurnMode(2));
    }
    match RoarPhase::of(phase(&world.player(player).scratch)) {
        Some(RoarPhase::Start) => {
            if world.player(player).animation.is_at(0.13) {
                set_roar_sound(world, player, RoarSound::Playing);
            }
            if world.button_just_released(player, ROAR_BUTTON) {
                world.player_mut(player).scratch.set_byte(ROAR_HELD, 0);
            }
            if world.player(player).animation.is_at(0.2) {
                if world.player(player).scratch.byte(ROAR_HELD) != 0 {
                    set_roar_phase(world, player, RoarPhase::Long);
                } else {
                    set_roar_phase(world, player, RoarPhase::Short);
                }
            }
        }
        Some(RoarPhase::Short) => {
            if world.player(player).animation.is_at(0.25) {
                set_roar_sound(world, player, RoarSound::Fading);
            }
            if world.player(player).animation.is_stopped() {
                next = PlayerStateId::TREX_SMALL_IDLE;
            }
        }
        Some(RoarPhase::Long) => {
            if world.player(player).animation.is_at(0.45) {
                set_roar_sound(world, player, RoarSound::Fading);
            }
            if world.player(player).animation.is_stopped() {
                next = PlayerStateId::TREX_SMALL_IDLE;
            }
        }
        Some(RoarPhase::Ended) | None => {}
    }
    world.set_state(player, next);
}

/// The roar's row of the state table (`bstrexsmall_entrypoint_12`).
#[doc(alias = "bstrexsmall_entrypoint_12")]
pub fn roar_hook<W: TrexBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, roar_exit, roar_enter, roar_update, roar_interrupt)
}

// =================================================================== run (0x144)

/// The run's exit (`func_808015BC_bstrexsmall`).
#[doc(alias = "func_808015BC_bstrexsmall")]
pub fn run_exit<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    leave_small_trex_session(world, player);
}

/// The run's enter (`func_808015DC_bstrexsmall`).
#[doc(alias = "func_808015DC_bstrexsmall")]
pub fn run_enter<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    enter_small_trex_session(world, player);
    start_stride(world, player, &RUN);
}

/// The run's update (`func_80801688_bstrexsmall`): the footsteps at two frames, then the state
/// the stick asks for.
#[doc(alias = "func_80801688_bstrexsmall")]
pub fn run_update<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    update_small_trex_session(world, player);
    apply_stick_speed(world, player, TrexSize::Small);
    world.align_to_floor(player);
    world.step_at_frame(player, 0.5702, 3);
    world.step_at_frame(player, 0.0702, 4);
    let next = move_next_state(world, player, TrexSize::Small, PlayerStateId::NONE);
    world.set_state(player, next);
}

/// The run's row of the state table (`bstrexsmall_entrypoint_13`).
#[doc(alias = "bstrexsmall_entrypoint_13")]
pub fn run_hook<W: TrexBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        run_exit,
        run_enter,
        run_update,
        answer_interrupt_hook,
    )
}

// =================================================================== idle (0x145)

/// The idle's exit (`func_80801718_bstrexsmall`): the blink sequence stops, the eyes open.
#[doc(alias = "func_80801718_bstrexsmall")]
pub fn idle_exit<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    world.stop_sequence(player);
    world.open_eyes(player);
    leave_small_trex_session(world, player);
}

/// The idle's enter (`func_80801748_bstrexsmall`): the idle's animation loops, with a longer
/// transition after the roar.
#[doc(alias = "func_80801748_bstrexsmall")]
pub fn idle_enter<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    enter_small_trex_session(world, player);
    let settings = *world.animation_settings();
    let block = world.player_mut(player);
    let transition = if block.state.previous() == PlayerStateId::TREX_SMALL_ROAR {
        0.5
    } else {
        0.2
    };
    let controller = block.animation.controller_mut();
    controller.reset(&settings);
    controller.set_transition_duration(transition);
    controller.set_animation_index(0x1D2);
    controller.set_duration(8.5);
    controller.set_start(0.13);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(3),
        TurnMode(2),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.yaw.set_bounded_speed(500.0, 6.5);
    block.physics.set_target_speed(0.0);
    world.start_idle_sequence(player);
}

/// The idle's update (`func_80801844_bstrexsmall`): the four sound cues, then the state the
/// stick or a button asks for.
#[doc(alias = "func_80801844_bstrexsmall")]
pub fn idle_update<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    world.align_to_floor(player);
    update_small_trex_session(world, player);
    play_idle_cues(world, player, &IDLE_CUES);
    apply_stick_speed(world, player, TrexSize::Small);
    let next = stand_next_state(world, player, TrexSize::Small, PlayerStateId::NONE);
    world.set_state(player, next);
}

/// The idle's row of the state table (`bstrexsmall_entrypoint_14`).
#[doc(alias = "bstrexsmall_entrypoint_14")]
pub fn idle_hook<W: TrexBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        idle_exit,
        idle_enter,
        idle_update,
        answer_interrupt_hook,
    )
}

// =================================================================== walk (0x146)

/// The walk's exit (`func_80801970_bstrexsmall`).
#[doc(alias = "func_80801970_bstrexsmall")]
pub fn walk_exit<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    leave_small_trex_session(world, player);
}

/// The walk's enter (`func_80801990_bstrexsmall`).
#[doc(alias = "func_80801990_bstrexsmall")]
pub fn walk_enter<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    enter_small_trex_session(world, player);
    start_stride(world, player, &WALK);
}

/// The walk's update (`func_80801A3C_bstrexsmall`): the footsteps at two frames, then the state
/// the stick asks for.
#[doc(alias = "func_80801A3C_bstrexsmall")]
pub fn walk_update<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    update_small_trex_session(world, player);
    apply_stick_speed(world, player, TrexSize::Small);
    world.align_to_floor(player);
    world.step_at_frame(player, 0.8977, 3);
    world.step_at_frame(player, 0.3977, 4);
    let next = move_next_state(world, player, TrexSize::Small, PlayerStateId::NONE);
    world.set_state(player, next);
}

/// The walk's row of the state table (`bstrexsmall_entrypoint_15`).
#[doc(alias = "bstrexsmall_entrypoint_15")]
pub fn walk_hook<W: TrexBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        walk_exit,
        walk_enter,
        walk_update,
        answer_interrupt_hook,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_phases_of_the_death_the_roar_and_its_sound_are_bytes_zero_to_three() {
        for (byte, phase) in [
            DeathPhase::Falling,
            DeathPhase::Bouncing,
            DeathPhase::Sliding,
            DeathPhase::Lying,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(DeathPhase::of(byte as u8), Some(phase));
        }
        assert_eq!(DeathPhase::of(4), None);
        for (byte, phase) in [
            RoarPhase::Ended,
            RoarPhase::Start,
            RoarPhase::Short,
            RoarPhase::Long,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(RoarPhase::of(byte as u8), Some(phase));
        }
        assert_eq!(RoarPhase::of(4), None);
        for (byte, mode) in [
            RoarSound::Ended,
            RoarSound::Silent,
            RoarSound::Playing,
            RoarSound::Fading,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(RoarSound::of(byte as u8), Some(mode));
        }
        assert_eq!(RoarSound::of(4), None);
        assert_eq!(RoarSound::of(0xFF), None);
    }

    #[test]
    fn the_roars_sound_is_the_first_script_of_the_overlay() {
        assert_eq!(ROAR_SOUND, SoundScriptRef(0));
    }

    #[test]
    fn the_roars_messages_are_the_props_codes() {
        assert_eq!(Message::LARGE_ROAR.0, 0x1B);
        assert_eq!(Message::SMALL_ROAR_SHORT.0, 0x1D);
        assert_eq!(Message::SMALL_ROAR_LONG.0, 0x1E);
    }
}
