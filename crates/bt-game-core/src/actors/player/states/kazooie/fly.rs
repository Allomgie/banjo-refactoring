//! `actors::player::states::kazooie::fly` (TU `bs/kaz/fly.c`, overlay `bskazfly`): Kazooie's solo
//! flight, ten states in session class 9 (take-off, fly, beak bomb, recovery, crash, bonk, hit,
//! bounce, locked flight and drone flight; ids 0x161 to 0x17A) that share the 0x20-byte
//! [`FlightMemory`](super::super::memory::FlightMemory) (plan `4d/s3/kazooie_fly.md`).
//!
//! The TU is a copy of `bs/bfly.c` with other literals. Everything the two TUs share is
//! [`states::fly`](super::super::fly)'s and carries both aliases there (Q-4d-6, option a: the
//! session, the dive's helpers, the crash's sounds, the exits, the drone's hooks, the take-off, the
//! fly state's parts, the recovery's and the crash's bodies, each taking a [`FlightProfile`]).
//! This module holds what differs: the [`FlightProfile::KAZOOIE`] literals, the hooks whose
//! structure differs from Banjo-Kazooie's and the ten getters.
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; a hook takes the world and the
//!   slot. The bound is [`KazooieFlightBounds`]: the flight states' [`FlightBounds`] and the one
//!   service the crash adds ([`KazooieFlightServices`]).
//! - The K&R calls without arguments (`_bafly_entrypoint_15()` in the knocked states' exit,
//!   `_bafly_entrypoint_18()` in the bounce's, the interrupt's code getter, the animation's
//!   accessor) are each the hook's first call: the register still holds the player, so the port
//!   passes the player (category D of the plan; see `states::fly`).
//! - The raw words of the K&R calls are float bit patterns the callee reads as floats: the port
//!   passes the floats (as in `states::fly`).
//! - The two knocked states (the bonk and the hit) share one update and one exit: the original
//!   holds two byte-identical copies of each, both aliases are on [`knocked_update`] and
//!   [`knocked_exit`].
//! - The recovery's update reads the physics' velocity into a local it never uses
//!   (`func_8009BB24`); the port omits the read, the callee has no effect.
//! - The crash's enter reads the previous state before its first call (the value is the one at
//!   entry); the port reads it first as well.
//! - The state ids 0x162 to 0x179 are named here (a proposal to 4c-3's block, plan §8 N1); the
//!   states of other families are the owners' names ([`ids`](super::ids); the crash, 0x176, is
//!   `AFTER_TUMBLE` there).
//! - Kazooie's flight has no third state to leave the recovery for: the profile's three-entry list
//!   of the states the recovery's exit sound plays for repeats the fly state.
//! - The sparkle's particle script is ROM content: [`KAZOOIE_FLIGHT_SPARKLE`] is its place in the
//!   world's registry (a placeholder number, distinct from Banjo-Kazooie's).

use super::super::fly::{
    CrashPhase, DiveEnds, DivePhase, FlightBounds, FlightProfile, FlightTuning,
    JIGGY_DANCE_REQUEST, animation_at, answer_interrupt_hook, answer_interrupt_later_hook,
    beak_bomb_requested, beak_bomb_step, begin_crash, begin_fly, begin_recovery, begin_take_off,
    climb_and_fly, crash_dust_ring, crash_dying, crash_exit, crash_tumble, enter_flight_session,
    flight_bounce_exit, flight_drone_enter, flight_drone_exit, flight_drone_interrupt,
    flight_drone_update, flight_locked_exit, leave_flight_session, leave_fly, leave_recovery,
    memory, phase_of, set_boost_pending, set_dive_phase, set_modes, set_phase, set_state,
    take_jiggy_dance_request, take_off_exit, take_off_step, use_queued_flap,
};
use super::hook_of;
use super::ids::{
    AFTER_TUMBLE, FALL_INTO_WATER, IN_WATER, KAZOOIE_FALL, KAZOOIE_GLIDE, KAZOOIE_IDLE,
    KAZOOIE_TUMBLE, KAZOOIE_WALK,
};
use crate::actors::framework::world::ParticleScriptRef;
use crate::actors::player::input::Intent;
use crate::actors::player::movement::flight::{
    crash_launch, flight_next_state, landing_next_state, leave_flight, steer_flight, take_off,
    update_wing_sound,
};
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::states::beak_barge::AttackServices;
use crate::actors::player::states::feathery_flap::FlightCalls;
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};
use bt_core::math::scalar::max_f32;

/// The states of Kazooie's flight that no other family names (the numbers are the original's;
/// plan §8 N1 proposes them to 4c-3, which declares only some of the ids yet).
pub mod flight_ids {
    use crate::actors::player::PlayerStateId;

    /// 0x101: the state a hit that leaves no health ends the dive in (Banjo-Kazooie's 0x41).
    pub const KAZOOIE_KNOCKED_OUT: PlayerStateId = PlayerStateId(0x101);
    /// 0x162: free flight.
    pub const KAZOOIE_FLY: PlayerStateId = PlayerStateId(0x162);
    /// 0x173: the bounce off a bouncy surface.
    pub const KAZOOIE_FLIGHT_BOUNCE: PlayerStateId = PlayerStateId(0x173);
    /// 0x174: the beak bomb.
    pub const KAZOOIE_BEAK_BOMB: PlayerStateId = PlayerStateId(0x174);
    /// 0x175: the recovery after a beak bomb.
    pub const KAZOOIE_RECOVERY: PlayerStateId = PlayerStateId(0x175);
    /// 0x177: the bonk.
    pub const KAZOOIE_BONK: PlayerStateId = PlayerStateId(0x177);
    /// 0x179: the hit.
    pub const KAZOOIE_FLIGHT_HIT: PlayerStateId = PlayerStateId(0x179);
}
use flight_ids::{
    KAZOOIE_BEAK_BOMB, KAZOOIE_BONK, KAZOOIE_FLIGHT_BOUNCE, KAZOOIE_FLIGHT_HIT, KAZOOIE_FLY,
    KAZOOIE_KNOCKED_OUT, KAZOOIE_RECOVERY,
};

/// T2. The sparkles' particle script of `bs/kaz/fly.c` (ROM content; the number is its place in
/// the registry of 4a group 1, a placeholder like Banjo-Kazooie's).
#[doc(alias = "D_80801C10_bskazfly")]
pub const KAZOOIE_FLIGHT_SPARKLE: ParticleScriptRef = ParticleScriptRef(1);

impl FlightProfile {
    /// Kazooie alone (`bs/kaz/fly.c`): her animations, her faster flight, her dive's ends and her
    /// sounds.
    pub const KAZOOIE: FlightProfile = FlightProfile {
        take_off_animation: 0xAB,
        take_off_duration: 1.4,
        launch_at: 0.39,
        fly: KAZOOIE_FLY,
        fly_animation: 0xAA,
        fly_animation_duration: 0.62,
        tuning: FlightTuning {
            speed: 800.0,
            terminal_velocity: -50.0,
            boost_lift: 600.0,
        },
        aiming_states: [KAZOOIE_FLIGHT_BOUNCE, KAZOOIE_BEAK_BOMB, KAZOOIE_FLIGHT_HIT],
        dive_animation: 0x29D,
        dive_loop_animation: 0x29E,
        dive_sound: 0x442E,
        sparkle: KAZOOIE_FLIGHT_SPARKLE,
        dive_ends: DiveEnds {
            recovery: KAZOOIE_RECOVERY,
            plunge: FALL_INTO_WATER,
            bounce: KAZOOIE_FLIGHT_BOUNCE,
            bonk: KAZOOIE_BONK,
            knocked_out: KAZOOIE_KNOCKED_OUT,
            crash: AFTER_TUMBLE,
        },
        recovery_animation: 0x288,
        recovery_animation_duration: 0.18,
        recovery_sound: 0x442F,
        recovery_exit_states: [IN_WATER, KAZOOIE_FLY, KAZOOIE_FLY],
        recovery_exit_sound: 0x4435,
        crash_animation: 0x11D,
        crash_animation_duration: 1.3,
        crash_second_thud: 0x4454,
        get_up_animation: 0x11E,
        get_up_duration: 1.6,
    };
}

/// What Kazooie's flight asks of other owners' code besides the flight states' own
/// ([`FlightBounds`]): one method per original callee (a narrow trait of group S3, note 12).
pub trait KazooieFlightServices {
    /// `_bssplat_entrypoint_0`. A hard landing: the fall's damage, the sound, the dust, the camera
    /// shake (`PlayerStatesWorld::land_hard` of group S1 names the same original).
    fn land_hard(&mut self, player: PlayerSlot);
}

/// The bound of Kazooie's flight states' functions.
pub trait KazooieFlightBounds: FlightBounds + KazooieFlightServices {}

impl<W> KazooieFlightBounds for W where W: FlightBounds + KazooieFlightServices {}

// ------------------------------------------------------------------------------- the hooks

/// F1. The interrupt of most of the ten states: 9 (a jiggy dance asks), else the default answer.
#[doc(alias = "func_80801AF0_bskazfly")]
pub fn kazooie_flight_interrupt<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == JIGGY_DANCE_REQUEST {
        take_jiggy_dance_request(world, player);
    } else {
        <W as StateAnswers>::answer_interrupt(world, player);
    }
}

/// F2. The take-off's enter.
#[doc(alias = "func_80800248_bskazfly")]
pub fn take_off_enter<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    begin_take_off(world, player, &FlightProfile::KAZOOIE);
}

/// F2. A frame of the take-off.
#[doc(alias = "func_80800320_bskazfly")]
pub fn take_off_update<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    take_off_step(world, player, &FlightProfile::KAZOOIE);
}

/// F3. The fly state's enter.
#[doc(alias = "func_8080042C_bskazfly")]
pub fn fly_enter<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    begin_fly(world, player, &FlightProfile::KAZOOIE);
}

/// F3. A frame of the fly state (C1): the steering, the flap and the climb, the beak bomb's
/// cooldown and request, the water and the landing.
#[doc(alias = "func_80800540_bskazfly")]
pub fn fly_update<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId(0);
    steer_flight(world, player);
    world.player_mut(player).pitch_by_stick(300.0, 80.0);
    update_wing_sound(world, player);
    let boost = use_queued_flap(world, player);
    climb_and_fly(world, player, boost, &FlightProfile::KAZOOIE.tuning);
    let delta = <W as AttackServices>::frame_delta(world);
    let memory = memory(world, player);
    memory.countdown = max_f32(memory.countdown - delta, 0.0);
    if beak_bomb_requested(world, player) {
        next = KAZOOIE_BEAK_BOMB;
    }
    if <W as AttackServices>::in_water(world, player) {
        next = IN_WATER;
    }
    if world.player(player).can_land_from_flight() {
        next = KAZOOIE_IDLE;
    }
    let delta = <W as AttackServices>::frame_delta(world);
    world.player_mut(player).boost.update(delta);
    set_state(world, player, next);
}

/// F3. The fly state's exit.
#[doc(alias = "func_808008A8_bskazfly")]
pub fn fly_exit<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    leave_fly(world, player, &FlightProfile::KAZOOIE);
}

/// F4. The beak bomb's enter: the session, then the aiming phase.
#[doc(alias = "func_80800CF4_bskazfly")]
pub fn beak_bomb_enter<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    enter_flight_session(world, player);
    set_phase(world, player, 0);
    set_dive_phase(world, player, DivePhase::Aiming, &FlightProfile::KAZOOIE);
}

/// F4. A frame of the beak bomb.
#[doc(alias = "func_80800EB4_bskazfly")]
pub fn beak_bomb_update<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    beak_bomb_step(world, player, &FlightProfile::KAZOOIE);
}

/// F4. The beak bomb's exit: the dive's end, then the session's.
#[doc(alias = "func_808010DC_bskazfly")]
pub fn beak_bomb_exit<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    set_dive_phase(world, player, DivePhase::Ending, &FlightProfile::KAZOOIE);
    leave_flight_session(world, player);
}

/// F5. The recovery's enter.
#[doc(alias = "func_8080111C_bskazfly")]
pub fn recovery_enter<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    begin_recovery(world, player, &FlightProfile::KAZOOIE);
}

/// F5. A frame of the recovery (C2): the fall at the ground's reach, the hover time (a pending
/// boost and the fly state when it runs out), the glide, the floor and the water.
#[doc(alias = "func_80801248_bskazfly")]
pub fn recovery_update<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId(0);
    if <W as AttackServices>::about_to_land(world, player, 90) {
        next = KAZOOIE_FALL;
    }
    let delta = <W as AttackServices>::frame_delta(world);
    let memory = memory(world, player);
    memory.countdown -= delta;
    if memory.countdown < 0.0 {
        set_boost_pending(&mut world.player_mut(player).scratch, 1);
        next = KAZOOIE_FLY;
    }
    if <W as FlightCalls>::wants(world, player, Intent::Glide) {
        next = KAZOOIE_GLIDE;
    }
    if world.player(player).is_stable() {
        <W as AttackServices>::refresh_footsteps(world, player);
        next = KAZOOIE_WALK;
    }
    if <W as AttackServices>::in_water(world, player) {
        next = IN_WATER;
    }
    set_state(world, player, next);
}

/// F5. The recovery's exit.
#[doc(alias = "func_80801320_bskazfly")]
pub fn recovery_exit<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    leave_recovery(world, player, &FlightProfile::KAZOOIE);
}

/// F6. The crash's enter (C3): the damage of the fall, or the hard landing when the tumble led
/// here, the death's announcement, the dust and the phase.
#[doc(alias = "func_80801448_bskazfly")]
pub fn crash_enter<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    let previous = world.player(player).state.previous();
    begin_crash(world, player, &FlightProfile::KAZOOIE);
    if previous == KAZOOIE_TUMBLE {
        world.land_hard(player);
    } else {
        world.change_health(player, -1);
    }
    if world.health(player) == 0 {
        world.announce_death(player);
    }
    crash_dust_ring(world, player);
    world.disable_marker_collision(player);
    set_phase(world, player, CrashPhase::Tumbling as u32);
}

/// F6. A frame of the crash (C4): the tumble, the get-up that ends where the player may stand or
/// has fallen far, the dying.
#[doc(alias = "func_80801640_bskazfly")]
pub fn crash_update<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    let profile = &FlightProfile::KAZOOIE;
    let mut next = PlayerStateId(0);
    world.align_to_floor(player, false);
    match CrashPhase::of(phase_of(world, player)) {
        Some(CrashPhase::Tumbling) => crash_tumble(world, player, profile),
        Some(CrashPhase::GettingUp) => {
            if world.player(player).animation.controller().is_stopped() {
                next = KAZOOIE_IDLE;
            }
            if world.player(player).is_falling_far() {
                next = KAZOOIE_FALL;
            }
        }
        Some(CrashPhase::Dying) => crash_dying(world, player, profile.crash_second_thud),
        None => {}
    }
    set_state(world, player, next);
}

/// F7. The bonk's enter (`crash_launch`'s mode 0).
#[doc(alias = "func_80801800_bskazfly")]
pub fn bonk_enter<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    enter_flight_session(world, player);
    crash_launch(world, player, 0, 0x11C, 0.9);
}

/// F7. The hit's enter (`crash_launch`'s mode 1).
#[doc(alias = "func_80801898_bskazfly")]
pub fn flight_hit_enter<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    enter_flight_session(world, player);
    crash_launch(world, player, 1, 0x11C, 0.9);
}

/// F7. The update of the bonk and of the hit (the two are one function).
#[doc(alias = "func_80801838_bskazfly")]
#[doc(alias = "func_808018D0_bskazfly")]
pub fn knocked_update<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    flight_next_state(world, player, KAZOOIE_FLY, KAZOOIE_IDLE);
}

/// F7. The exit of the bonk and of the hit (the two are one function).
#[doc(alias = "func_8080185C_bskazfly")]
#[doc(alias = "func_808018F4_bskazfly")]
pub fn knocked_exit<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    leave_flight(world, player);
    leave_flight_session(world, player);
}

/// F8. The bounce's enter: the session, the take-off's launch.
#[doc(alias = "func_80801930_bskazfly")]
pub fn flight_bounce_enter<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    enter_flight_session(world, player);
    take_off(world, player, 0x120, 0.9);
}

/// F8. A frame of the bounce: the landing sets the pending boost.
#[doc(alias = "func_80801964_bskazfly")]
pub fn flight_bounce_update<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    if landing_next_state(world, player, KAZOOIE_FLY, KAZOOIE_IDLE) {
        set_boost_pending(&mut world.player_mut(player).scratch, 1);
    }
}

/// F9. The locked flight's enter (C6): the fly animation, the camera, then the session.
#[doc(alias = "func_808019C8_bskazfly")]
pub fn flight_locked_enter<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    let profile = &FlightProfile::KAZOOIE;
    let settings = <W as AttackServices>::animation_settings(world);
    world.player_mut(player).animation.play_loop_smooth(
        &settings,
        profile.fly_animation,
        profile.fly_animation_duration,
    );
    set_modes(world, player, 1, 1, 3, 7);
    <W as AttackServices>::set_expression(world, player, 1);
    world.force_camera(player, 3);
    enter_flight_session(world, player);
}

/// F9. A frame of the locked flight: the wing's sound, and the fly state when the lock is gone.
#[doc(alias = "func_80801A38_bskazfly")]
pub fn flight_locked_update<W: KazooieFlightBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId(0);
    if animation_at(world, player, 0.1358) {
        world.play_voice_random(player, 0x3FF, 0.6, 0.7, 10000, 12000);
    }
    if !world.player(player).is_locked() {
        next = KAZOOIE_FLY;
    }
    set_state(world, player, next);
}

// ------------------------------------------------------------------------ the getters (F10)

/// The take-off's table (`bskazfly_entrypoint_0`).
#[doc(alias = "bskazfly_entrypoint_0")]
#[must_use]
pub fn take_off_hook<W: KazooieFlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        take_off_exit::<W>,
        take_off_enter::<W>,
        take_off_update::<W>,
        kazooie_flight_interrupt::<W>,
    )
}

/// The fly state's table (`bskazfly_entrypoint_1`).
#[doc(alias = "bskazfly_entrypoint_1")]
#[must_use]
pub fn fly_hook<W: KazooieFlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        fly_exit::<W>,
        fly_enter::<W>,
        fly_update::<W>,
        kazooie_flight_interrupt::<W>,
    )
}

/// The beak bomb's table (`bskazfly_entrypoint_2`).
#[doc(alias = "bskazfly_entrypoint_2")]
#[must_use]
pub fn beak_bomb_hook<W: KazooieFlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        beak_bomb_exit::<W>,
        beak_bomb_enter::<W>,
        beak_bomb_update::<W>,
        kazooie_flight_interrupt::<W>,
    )
}

/// The recovery's table (`bskazfly_entrypoint_3`).
#[doc(alias = "bskazfly_entrypoint_3")]
#[must_use]
pub fn recovery_hook<W: KazooieFlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        recovery_exit::<W>,
        recovery_enter::<W>,
        recovery_update::<W>,
        kazooie_flight_interrupt::<W>,
    )
}

/// The crash's table (`bskazfly_entrypoint_4`): the interrupt is the deferring default answer.
#[doc(alias = "bskazfly_entrypoint_4")]
#[must_use]
pub fn crash_hook<W: KazooieFlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        crash_exit::<W>,
        crash_enter::<W>,
        crash_update::<W>,
        answer_interrupt_later_hook::<W>,
    )
}

/// The bonk's table (`bskazfly_entrypoint_5`).
#[doc(alias = "bskazfly_entrypoint_5")]
#[must_use]
pub fn bonk_hook<W: KazooieFlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        knocked_exit::<W>,
        bonk_enter::<W>,
        knocked_update::<W>,
        kazooie_flight_interrupt::<W>,
    )
}

/// The hit's table (`bskazfly_entrypoint_6`).
#[doc(alias = "bskazfly_entrypoint_6")]
#[must_use]
pub fn flight_hit_hook<W: KazooieFlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        knocked_exit::<W>,
        flight_hit_enter::<W>,
        knocked_update::<W>,
        kazooie_flight_interrupt::<W>,
    )
}

/// The bounce's table (`bskazfly_entrypoint_7`): the interrupt is the default answer.
#[doc(alias = "bskazfly_entrypoint_7")]
#[must_use]
pub fn flight_bounce_hook<W: KazooieFlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        flight_bounce_exit::<W>,
        flight_bounce_enter::<W>,
        flight_bounce_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The locked flight's table (`bskazfly_entrypoint_8`): the interrupt is the default answer.
#[doc(alias = "bskazfly_entrypoint_8")]
#[must_use]
pub fn flight_locked_hook<W: KazooieFlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        flight_locked_exit::<W>,
        flight_locked_enter::<W>,
        flight_locked_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The drone flight's table (`bskazfly_entrypoint_9`): the drone state's own hooks.
#[doc(alias = "bskazfly_entrypoint_9")]
#[must_use]
pub fn flight_drone_hook<W: KazooieFlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        flight_drone_exit::<W>,
        flight_drone_enter::<W>,
        flight_drone_update::<W>,
        flight_drone_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests;
