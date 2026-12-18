//! `actors::transformations::golden_goliath` (TU `bs/statue.c`, overlay `bsstatue`): the states of
//! the Golden Goliath of Mayahem Temple (class 7): drone 0xFE, jump 0xFB, kick 0xFC, rest 0x70,
//! timeout 0xFD, return 0xF8, idle 0xF9 and walk 0xFA, with the family's session (the hit
//! spheres, the stick's zones, the collision size, the shadow, the lights, the egg option) and the
//! 75-second countdown in timer slot 2, which the drone and the rest keep stopped and the
//! handover keeps between sessions. The golden statue actor kind (`ch/gold/statue.c`) is in
//! [`statue`].
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1): the hooks are `<state>_<script>`
//! functions over the family's bounds, the state table's getters are `<state>_hook`, and each
//! hook ends in at most one `set_state`.
//!
//! Equivalence decisions:
//! - The phase bytes stay raw in the scratch (G1): an enum with `of(byte)` each; a byte outside it
//!   runs no arm (the originals' `switch` has no `default`). The setters take the enum: every call
//!   site passes a literal (O5).
//! - A call without arguments (`bsstatue_entrypoint_0()`, `func_80800050_bsstatue()`, …) passes
//!   the player still in `$a0` (G4). `func_80800078_bsstatue` and `func_8080009C_bsstatue` are
//!   `int` without `return` in the C and hand the callee's answer through: they return a `bool`
//!   here (G5).
//! - The countdown's enable flag is a `bool` (O1: every caller passes 0 or 1).
//! - The timeout's and the return's updates have no `set_state` (as the original).
//! - The services the states call on other owners' code are the narrow trait
//!   [`GoliathServices`] beside the T-Rex family's [`TrexServices`] (the concrete world implements
//!   them by calling the owners' functions, the verification adapter by stubs).
//!
//! Stop point (a panic, one row in DEVIATIONS): the countdown's display is the time converted to
//! an integer, which stops the game for a time outside the `i32` range (the handover's saved
//! value is between 0 and 75).

pub mod statue;

use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::appearance::animation::AnimationBounds;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::states::rest::{
    RestBounds, enter_rest, leave_rest, state_after_rest, update_rest,
};
use crate::actors::player::{
    AbilityId, InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode,
    PlayerSlot, PlayerStateId, StateClass, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::trex::states::{InterruptServices, TrexServices};
use crate::actors::transformations::trex::states::{
    JUMP_BUTTON, ROAR_BUTTON, drone_interrupt_hook, row,
};
use crate::subsystems::dialog::DialogId;
use crate::subsystems::progress::GameFlag;
use crate::subsystems::timers::{TimerSlot, TimerWorld};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::lerp;
use bt_render::animation::controller::PlaybackType;

// ===================================================================== names

impl PlayerStateId {
    /// The golden goliath's drone.
    pub const GOLDEN_GOLIATH_DRONE: Self = Self(0xFE);
    /// The golden goliath's jump.
    pub const GOLDEN_GOLIATH_JUMP: Self = Self(0xFB);
    /// The golden goliath's kick.
    pub const GOLDEN_GOLIATH_KICK: Self = Self(0xFC);
    /// The golden goliath's rest.
    pub const GOLDEN_GOLIATH_REST: Self = Self(0x70);
    /// The golden goliath's timeout (the form runs out).
    pub const GOLDEN_GOLIATH_TIMEOUT: Self = Self(0xFD);
    /// The golden goliath's return (back to the statue).
    pub const GOLDEN_GOLIATH_RETURN: Self = Self(0xF8);
    /// The golden goliath's idle.
    pub const GOLDEN_GOLIATH_IDLE: Self = Self(0xF9);
    /// The golden goliath's walk.
    pub const GOLDEN_GOLIATH_WALK: Self = Self(0xFA);
}

impl InterruptId {
    /// Sent by the golden statue each frame the player is in its territory.
    pub const GOLIATH_AT_STATUE: Self = Self(0x82);
}

impl PlayerFlagId {
    /// Set while the kick's blow is live.
    pub const STATUE_KICK: Self = Self(0x2B);
    /// Set while the jump's stomp is live.
    pub const STATUE_STOMP: Self = Self(0x2D);
}

/// The ability the goliath's jump needs to rise on a held button (`func_8008D544`).
const JUMP_ABILITY: AbilityId = AbilityId(0x0A);

// ================================================================== services

/// The services of other owners' code the goliath's states call, beyond the T-Rex family's
/// [`TrexServices`] and the timers: one method per original function.
pub trait GoliathServices {
    /// `func_800A4D6C`. Sets the camera's zoom scales for the player.
    fn set_zoom_scales(&mut self, player: PlayerSlot, flat: f32, height: f32);
    /// `func_800A25DC`. The player's lights on or off.
    fn set_lights_active(&mut self, player: PlayerSlot, active: bool);
    /// `func_800A2018`. Sets the floor tint's mode (-1 goes back to the one before).
    fn set_floor_tint_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_80095964`. Makes the collision skip the water surfaces or see them again.
    fn skip_water_surfaces(&mut self, player: PlayerSlot, on: bool);
    /// `func_8009EA7C`. The time the handover keeps between two sessions.
    fn statue_value(&mut self) -> f32;
    /// `func_8009EB00`. Keeps the time left in the handover.
    fn set_statue_value(&mut self, value: f32);
    /// `func_800A2EAC`. Settles the footsteps after a landing.
    fn settle_steps(&mut self, player: PlayerSlot);
    /// `func_8008E944`. Takes the player's marker out of the collisions.
    fn disable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8008E95C`. Puts the player's marker back into the collisions.
    fn enable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_800A05DC`. Warps back to the map the form was entered from.
    fn return_to_map(&mut self, player: PlayerSlot);
    /// `func_8009EBD0`. Takes the newest return point off the stack.
    fn pop_return_point(&mut self);
    /// `_badialog_entrypoint_4`. A dialog once per game flag; whether it started.
    fn start_dialog_once(
        &mut self,
        player: PlayerSlot,
        dialog: DialogId,
        options: u32,
        flag: GameFlag,
    ) -> bool;
    /// `func_800FC660`. A sound of the interface.
    fn play_interface_sound(&mut self, sound: i32);
    /// `func_80099A58`. The word of the player's interrupt block the interrupt carries.
    fn interrupt_word(&mut self, player: PlayerSlot) -> i32;
    /// `_badrone_entrypoint_31`. Whether the drone walks.
    fn drone_is_walking(&mut self, player: PlayerSlot) -> bool;
    /// `func_8009DB04`. A sound at the player, with a pitch and a volume.
    fn play_player_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_800A2D2C`. The walk's footstep sound at a frame of the animation.
    fn footstep_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i32);
}

/// The family's bounds: the animation's, the T-Rex family's, the goliath's services and the
/// timers.
pub trait GoliathBounds:
    AnimationBounds + TrexServices + InterruptServices + GoliathServices + TimerWorld
{
}

impl<W> GoliathBounds for W where
    W: AnimationBounds + TrexServices + InterruptServices + GoliathServices + TimerWorld
{
}

// ============================================================== the phases

/// T1 \[G1\]. The jump's phases (byte 0 of the scratch); 0 is the exit's call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoliathJumpPhase {
    /// 0: the exit's call.
    Ended = 0,
    /// 1: crouching.
    Crouch = 1,
    /// 2: rising.
    Rising = 2,
    /// 3: falling.
    Falling = 3,
    /// 4: the stomp.
    Stomp = 4,
    /// 5: landed.
    Landed = 5,
}

impl GoliathJumpPhase {
    /// The phase of a scratch byte.
    pub fn of(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Ended),
            1 => Some(Self::Crouch),
            2 => Some(Self::Rising),
            3 => Some(Self::Falling),
            4 => Some(Self::Stomp),
            5 => Some(Self::Landed),
            _ => None,
        }
    }
}

/// T2 \[G1\]. The timeout's phases (byte 0 of the scratch).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoliathTimeoutPhase {
    /// 1: waiting for the dialog to end.
    Dialog = 1,
    /// 2: the farewell.
    Farewell = 2,
    /// 3: the end.
    End = 3,
}

impl GoliathTimeoutPhase {
    /// The phase of a scratch byte.
    pub fn of(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::Dialog),
            2 => Some(Self::Farewell),
            3 => Some(Self::End),
            _ => None,
        }
    }
}

// ================================================================ the scratch

/// Byte 0 (+0x15C): the state's phase \[G2\].
fn phase(scratch: &StateScratch) -> u8 {
    scratch.byte(0)
}

/// Stores byte 0 (+0x15C).
fn set_phase(scratch: &mut StateScratch, value: u8) {
    scratch.set_byte(0, value);
}

/// Word 1 (+0x160): the walk played a sound at the last step.
fn step_sound_mut(scratch: &mut StateScratch) -> &mut u32 {
    &mut scratch.words[1]
}

/// Word 2 (+0x164): the timeout dialog's end count.
fn dialog_ends_mut(scratch: &mut StateScratch) -> &mut u32 {
    &mut scratch.words[2]
}

/// Word 3 (+0x168): the frame of the last `GOLIATH_AT_STATUE`.
fn statue_frame_mut(scratch: &mut StateScratch) -> &mut u32 {
    &mut scratch.words[3]
}

// ============================================================== the countdown

/// Starts or stops the countdown (`func_80800000_bsstatue`; the player is not read): the timer's
/// enable count changes only when the timer's state differs from `enable`.
#[doc(alias = "func_80800000_bsstatue")]
pub fn set_timer_enabled<W: GoliathBounds>(world: &mut W, _player: PlayerSlot, enable: bool) {
    let running = world.timer_running(TimerSlot::GOLIATH);
    if running != enable {
        world.enable_timer(TimerSlot::GOLIATH, enable);
    }
}

/// The time left (`func_80800050_bsstatue`): the timer's display as a float.
#[doc(alias = "func_80800050_bsstatue")]
pub fn time_left<W: GoliathBounds>(world: &mut W, _player: PlayerSlot) -> f32 {
    f32::from(world.timer_display(TimerSlot::GOLIATH))
}

/// Whether the countdown ran out (`func_80800078_bsstatue`, `int` without `return`: the callee's
/// answer).
#[doc(alias = "func_80800078_bsstatue")]
pub fn timer_expired<W: GoliathBounds>(world: &mut W, _player: PlayerSlot) -> bool {
    world.timer_expired(TimerSlot::GOLIATH)
}

/// Whether the countdown runs (`func_8080009C_bsstatue`, `int` without `return`: the callee's
/// answer).
#[doc(alias = "func_8080009C_bsstatue")]
pub fn timer_running<W: GoliathBounds>(world: &mut W, _player: PlayerSlot) -> bool {
    world.timer_running(TimerSlot::GOLIATH)
}

/// Starts the countdown at a time (`func_808000C0_bsstatue`): the display is the time converted
/// to an integer and stored as a halfword.
///
/// # Panics
///
/// For a time outside the `i32` range, where the original stops the game at the conversion.
#[doc(alias = "func_808000C0_bsstatue")]
pub fn start_countdown<W: GoliathBounds>(world: &mut W, _player: PlayerSlot, time: f32) {
    world.start_timer(TimerSlot::GOLIATH, time, truncate_to_i32(time) as i16);
    world.enable_timer(TimerSlot::GOLIATH, true);
}

/// Whether the statue's signal came this frame (`func_80800104_bsstatue`): the frame stored by
/// the last `GOLIATH_AT_STATUE` is the current one.
#[doc(alias = "func_80800104_bsstatue")]
pub fn statue_signal_this_frame<W: GoliathBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let frame = world.frame_counter().frames();
    world.player(player).scratch.words[3] == frame as u32
}

/// Starts the countdown at 75 seconds (`bsstatue_entrypoint_1`; `TransformationsWorld`'s
/// `start_goliath_timer` forwards here).
#[doc(alias = "bsstatue_entrypoint_1")]
pub fn start_goliath_timer<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    start_countdown(world, player, 75.0);
}

/// Marks the last second (`bsstatue_entrypoint_0`; no caller outside the states): `NO_TALK` is
/// set once a second or less is left.
#[doc(alias = "bsstatue_entrypoint_0")]
pub fn mark_time_running_out<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    if time_left(world, player) <= 1.0 {
        world.player_mut(player).flags.set(PlayerFlagId::NO_TALK);
    }
}

// ================================================================== the session

/// Leaves the family (`func_80800130_bsstatue`; every exit hook of the family): unless the next
/// state is of the class too, the egg option, the hit spheres, the stick's zones, the collision,
/// the probe, the zoom, the shadow, the water skip, the lights and the floor tint are put back,
/// the time left goes into the handover and the countdown stops.
#[doc(alias = "func_80800130_bsstatue")]
pub fn leave_golden_goliath_session<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    if block
        .state
        .next_is(&world.players().state_table, StateClass::GOLDEN_GOLIATH)
    {
        return;
    }
    let block = world.player_mut(player);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, false);
    block.hit_spheres.restore();
    block.stick.pop_zones();
    block.collision.reset_size();
    block.collision.set_probe_top(0.0);
    world.set_zoom_scales(player, 1.0, 1.0);
    let block = world.player_mut(player);
    block.model.set_shadow_scale(1.0);
    world.skip_water_surfaces(player, false);
    world.set_lights_active(player, true);
    world.set_floor_tint_mode(player, -1);
    let left = time_left(world, player);
    world.set_statue_value(left);
    set_timer_enabled(world, player, false);
}

/// Enters the family (`func_808001FC_bsstatue`; every enter hook of the family): unless the
/// previous state is of the class too, the flag of the end is cleared and the hit spheres, the
/// zones, the zoom, the collision, the probe and the shadow are set; a countdown that does not run
/// starts at the handover's value; the water skip, the lights, the floor tint and the egg option
/// are set and the frame of the statue's signal goes one back.
///
/// # Panics
///
/// For a handover value outside the `i32` range (see [`start_countdown`]).
#[doc(alias = "func_808001FC_bsstatue")]
pub fn enter_golden_goliath_session<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    if block
        .state
        .previous_is(&world.players().state_table, StateClass::GOLDEN_GOLIATH)
    {
        return;
    }
    let block = world.player_mut(player);
    block.flags.clear(PlayerFlagId::GOLIATH_EXPIRED);
    block.hit_spheres.save();
    block.hit_spheres.set_radius(0, 150.0);
    block.hit_spheres.set_height(0, 80.0);
    block.hit_spheres.set_radius(1, 160.0);
    block.hit_spheres.set_height(1, -90.0);
    world.set_zoom_scales(player, 1.5, 1.0);
    let block = world.player_mut(player);
    block.stick.push_zones();
    block.stick.set_zone_max(0, 0.12);
    block.stick.set_zone_max(1, 1.0);
    block.collision.set_size(200.0, 110.0);
    block.collision.set_probe_top(200.0);
    block.model.set_shadow_scale(3.599_990_8);
    if !timer_running(world, player) {
        let saved = world.statue_value();
        start_countdown(world, player, saved);
    }
    world.skip_water_surfaces(player, true);
    world.set_lights_active(player, false);
    world.set_floor_tint_mode(player, 0);
    let block = world.player_mut(player);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, true);
    let frame = world.frame_counter().frames();
    *statue_frame_mut(&mut world.player_mut(player).scratch) = frame.wrapping_sub(1) as u32;
}

// ============================================================== the interrupts

/// The interrupt hook of most states (`func_808003B4_bsstatue`): the codes of the other
/// transformations' business are ignored, the statue's signal stores the frame, anything else is
/// answered as a state does.
#[doc(alias = "func_808003B4_bsstatue")]
pub fn answer_interrupt_hook<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    match world.player(player).state.interrupt().0 {
        0x20 | 0x21 | 0x23 | 0x24 | 0x2D | 0x2E | 0x51 | 0x52 => {
            world
                .player_mut(player)
                .state
                .set_reply(InterruptReply::IGNORED);
        }
        0x82 => {
            let frame = world.frame_counter().frames();
            let block = world.player_mut(player);
            *statue_frame_mut(&mut block.scratch) = frame as u32;
            block.state.set_reply(InterruptReply::ACCEPTED);
        }
        _ => world.answer_interrupt(player),
    }
}

/// The timeout's interrupt hook (`func_80800D20_bsstatue`): code 0x81 counts the dialog's end
/// when the dialog is the farewell's; anything else is the common hook's.
#[doc(alias = "func_80800D20_bsstatue")]
pub fn timeout_interrupt<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt().0 == 0x81 {
        if world.interrupt_word(player) == 0x11E8 {
            let scratch = &mut world.player_mut(player).scratch;
            let ends = dialog_ends_mut(scratch);
            *ends = ends.wrapping_add(1);
        }
        world
            .player_mut(player)
            .state
            .set_reply(InterruptReply::ACCEPTED);
        return;
    }
    answer_interrupt_hook(world, player);
}

// ===================================================================== helpers

/// The stick's push on the target speed (`func_80800BEC_bsstatue`): 0 in the dead zone, in the
/// first zone the zone's position over 100 to 650; the other zones leave it.
#[doc(alias = "func_80800BEC_bsstatue")]
pub fn apply_stick_speed<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let position = block.stick.zone_position();
    match block.stick.zone() {
        StickZone::Dead => block.physics.set_target_speed(0.0),
        StickZone::First => block.physics.set_target_speed(lerp(position, 100.0, 650.0)),
        _ => {}
    }
}

/// The air control of the jump (`func_80800790_bsstatue`): a handled fall stops the horizontal
/// motion, anything else follows the stick.
#[doc(alias = "func_80800790_bsstatue")]
pub fn steer_in_air<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).flags.get(PlayerFlagId::FALL_HANDLED) != 0 {
        world.player_mut(player).physics.stop_horizontal();
    } else {
        apply_stick_speed(world, player);
    }
}

/// The three sound cues of the timeout's and the return's animation (`func_8080147C_bsstatue`).
#[doc(alias = "func_8080147C_bsstatue")]
pub fn play_stomp_cues<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).animation.is_at(0.16) {
        world.play_player_sound(player, 0x632, 0.8, 0x2EE0);
    }
    if world.player(player).animation.is_at(0.39) {
        world.play_player_sound(player, 0x632, 0.7, 0x3E80);
    }
    if world.player(player).animation.is_at(0.74) {
        world.play_player_sound(player, 0x632, 0.6, 0x4E20);
    }
}

/// The jump's phase setter (`func_8080054C_bsstatue`): the byte is stored first; each phase
/// starts its animation part and its motion.
#[doc(alias = "func_8080054C_bsstatue")]
pub fn set_jump_phase<W: GoliathBounds>(world: &mut W, player: PlayerSlot, new: GoliathJumpPhase) {
    let settings = *world.animation_settings();
    set_phase(&mut world.player_mut(player).scratch, new as u8);
    match new {
        GoliathJumpPhase::Crouch => {
            let controller = world.player_mut(player).animation.controller_mut();
            controller.reset(&settings);
            controller.set_animation_index(0x1EF);
            controller.set_duration(1.2);
            controller.set_subrange(0.0, 0.2833);
            controller.set_playback_type(PlaybackType::Once);
            controller.start();
            world.set_modes(
                player,
                PlayerAnimUpdateMode(1),
                YawUpdateMode(1),
                TurnMode(3),
                PlayerPhysicsMode(6),
            );
            let block = world.player_mut(player);
            block.physics.set_target_speed(0.0);
            if block.stick.distance() != 0.0 {
                let angle = world.stick_angle_in_view(player);
                world.player_mut(player).yaw.set_ideal(angle);
            }
        }
        GoliathJumpPhase::Rising => {
            let block = world.player_mut(player);
            block.animation.set_end_and_duration(0.4656, 0.8);
            let ideal = block.yaw.ideal();
            block.physics.set_target_yaw(ideal);
            apply_stick_speed(world, player);
            let block = world.player_mut(player);
            let ideal = block.yaw.ideal();
            let speed = block.physics.target_speed();
            block.physics.set_horizontal_velocity(ideal, speed);
            block.physics.set_vertical_velocity(710.0);
            block.physics.set_gravity(-2400.0);
        }
        GoliathJumpPhase::Falling => world
            .player_mut(player)
            .animation
            .set_end_and_duration(0.5456, 8.0),
        GoliathJumpPhase::Stomp => {
            let block = world.player_mut(player);
            block.hit_spheres.set_radius(2, 250.0);
            block.hit_spheres.set_height(2, -180.0);
            block.hit_spheres.set_bone(2, 2);
            block.flags.set(PlayerFlagId::STATUE_STOMP);
            block.animation.set_end_and_duration(1.0, 1.2);
        }
        GoliathJumpPhase::Landed => {
            world.settle_steps(player);
            let block = world.player_mut(player);
            block.flags.clear(PlayerFlagId::STATUE_STOMP);
            block.hit_spheres.set_radius(2, 0.0);
            block.physics.set_target_speed(0.0);
        }
        GoliathJumpPhase::Ended => {
            world.reset_gravity(player);
            world
                .player_mut(player)
                .flags
                .clear(PlayerFlagId::STATUE_STOMP);
        }
    }
}

/// The end of the form (`func_80800D84_bsstatue`): back to the map, the return point is taken
/// off and the flag of the end is set.
#[doc(alias = "func_80800D84_bsstatue")]
pub fn end_goliath<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    world.return_to_map(player);
    world.pop_return_point();
    world
        .player_mut(player)
        .flags
        .set(PlayerFlagId::GOLIATH_EXPIRED);
}

/// The farewell (H1): the animation, the modes, the stop and the jingle; the timeout's phase 2
/// and the return's enter.
fn play_farewell<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, 0x1F1, 2.0);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.physics.set_target_speed(0.0);
    block.physics.set_velocity(None);
    world.play_interface_sound(0x17);
}

/// The timeout's phase setter (`func_80800DB8_bsstatue`): the byte is stored first; the dialog
/// phase loops the idle animation and counts from 0, the farewell plays, the end ends the form.
#[doc(alias = "func_80800DB8_bsstatue")]
pub fn set_timeout_phase<W: GoliathBounds>(
    world: &mut W,
    player: PlayerSlot,
    new: GoliathTimeoutPhase,
) {
    set_phase(&mut world.player_mut(player).scratch, new as u8);
    match new {
        GoliathTimeoutPhase::Dialog => {
            let settings = *world.animation_settings();
            world
                .player_mut(player)
                .animation
                .play_loop_smooth(&settings, 0x1EE, 6.5);
            world.set_modes(
                player,
                PlayerAnimUpdateMode(1),
                YawUpdateMode(1),
                TurnMode(2),
                PlayerPhysicsMode(2),
            );
            let block = world.player_mut(player);
            block.physics.set_target_speed(0.0);
            block.physics.set_velocity(None);
            *dialog_ends_mut(&mut block.scratch) = 0;
        }
        GoliathTimeoutPhase::Farewell => play_farewell(world, player),
        GoliathTimeoutPhase::End => end_goliath(world, player),
    }
}

// ================================================================== drone (0xFE)

/// The drone's exit (`func_80800474_bsstatue`): a walking drone keeps the countdown stopped
/// only while it walks, so it starts again.
#[doc(alias = "func_80800474_bsstatue")]
pub fn drone_exit<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    if world.drone_is_walking(player) {
        set_timer_enabled(world, player, true);
    }
    world.drone_exit(player);
    leave_golden_goliath_session(world, player);
}

/// The drone's enter (`func_808004B4_bsstatue`): a walking drone stops the countdown.
#[doc(alias = "func_808004B4_bsstatue")]
pub fn drone_enter<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    enter_golden_goliath_session(world, player);
    world.drone_enter(player);
    if world.drone_is_walking(player) {
        set_timer_enabled(world, player, false);
    }
}

/// The drone's update (`func_808004F4_bsstatue`): the timeout when the countdown ran out.
#[doc(alias = "func_808004F4_bsstatue")]
pub fn drone_update<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.drone_update(player);
    if timer_expired(world, player) {
        next = PlayerStateId::GOLDEN_GOLIATH_TIMEOUT;
    }
    world.set_state(player, next);
}

/// The drone's row of the state table (`bsstatue_entrypoint_2`).
#[doc(alias = "bsstatue_entrypoint_2")]
pub fn drone_hook<W: GoliathBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit,
        drone_enter,
        drone_update,
        drone_interrupt_hook,
    )
}

// =================================================================== jump (0xFB)

/// The jump's exit (`func_808007D4_bsstatue`): the phase ends; the idle next stops the speed.
#[doc(alias = "func_808007D4_bsstatue")]
pub fn jump_exit<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    leave_golden_goliath_session(world, player);
    set_jump_phase(world, player, GoliathJumpPhase::Ended);
    let block = world.player_mut(player);
    if block.state.next() == PlayerStateId::GOLDEN_GOLIATH_IDLE {
        block.physics.set_target_speed(0.0);
    }
}

/// The jump's enter (`func_8080081C_bsstatue`): the crouch starts.
#[doc(alias = "func_8080081C_bsstatue")]
pub fn jump_enter<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    enter_golden_goliath_session(world, player);
    set_phase(&mut world.player_mut(player).scratch, 0);
    set_jump_phase(world, player, GoliathJumpPhase::Crouch);
}

/// The jump's update (`func_8080084C_bsstatue`): the phases follow the animation and the landing;
/// a released button cuts the rise short (or no ability to hold it).
#[doc(alias = "func_8080084C_bsstatue")]
pub fn jump_update<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    mark_time_running_out(world, player);
    let velocity = world.player(player).physics.velocity();
    if (world.button_released(player, JUMP_BUTTON) && velocity.y > 0.0)
        || !world.ability_learned(JUMP_ABILITY)
    {
        world.reset_gravity(player);
    }
    match GoliathJumpPhase::of(phase(&world.player(player).scratch)) {
        Some(GoliathJumpPhase::Crouch) => {
            if world.player(player).animation.is_stopped() {
                set_jump_phase(world, player, GoliathJumpPhase::Rising);
            }
        }
        Some(GoliathJumpPhase::Rising) => {
            steer_in_air(world, player);
            if world.player(player).animation.is_stopped() {
                set_jump_phase(world, player, GoliathJumpPhase::Falling);
            }
        }
        Some(GoliathJumpPhase::Falling) => {
            steer_in_air(world, player);
            if world.about_to_land(player, 0x5A) {
                set_jump_phase(world, player, GoliathJumpPhase::Stomp);
            }
        }
        Some(GoliathJumpPhase::Stomp) => {
            steer_in_air(world, player);
            if world.player(player).is_stable() {
                set_jump_phase(world, player, GoliathJumpPhase::Landed);
            }
        }
        Some(GoliathJumpPhase::Landed) => {
            if world.player(player).animation.is_stopped() {
                next = PlayerStateId::GOLDEN_GOLIATH_IDLE;
            }
        }
        Some(GoliathJumpPhase::Ended) | None => {}
    }
    world.set_state(player, next);
}

/// The jump's row of the state table (`bsstatue_entrypoint_3`).
#[doc(alias = "bsstatue_entrypoint_3")]
pub fn jump_hook<W: GoliathBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        jump_exit,
        jump_enter,
        jump_update,
        answer_interrupt_hook,
    )
}

// =================================================================== kick (0xFC)

/// The kick's exit (`func_808009C0_bsstatue`): the blow's sphere and flag go.
#[doc(alias = "func_808009C0_bsstatue")]
pub fn kick_exit<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    block.hit_spheres.set_height(2, 0.0);
    block.hit_spheres.set_bone(2, 3);
    block.hit_spheres.set_radius(2, 0.0);
    block.flags.clear(PlayerFlagId::STATUE_KICK);
    leave_golden_goliath_session(world, player);
}

/// The kick's enter (`func_80800A24_bsstatue`): the blow's sphere and the animation.
#[doc(alias = "func_80800A24_bsstatue")]
pub fn kick_enter<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    enter_golden_goliath_session(world, player);
    let settings = *world.animation_settings();
    let block = world.player_mut(player);
    block.hit_spheres.set_radius(2, 110.0);
    block.hit_spheres.set_bone(2, 3);
    block.animation.play_once_smooth(&settings, 0x1F0, 1.3);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
}

/// The kick's update (`func_80800AA8_bsstatue`): the three grunts, the blow's flag over its
/// frames, the idle at the end.
#[doc(alias = "func_80800AA8_bsstatue")]
pub fn kick_update<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    mark_time_running_out(world, player);
    if world.player(player).animation.is_at(0.05) {
        world.play_sound_random_pitch(player, 0x4A1, 0.88, 0.92, 7000);
    }
    if world.player(player).animation.is_at(0.4) {
        world.play_sound_random_pitch(player, 0x632, 0.6, 0.65, 12000);
    }
    if world.player(player).animation.is_at(0.85) {
        world.play_sound_random_pitch(player, 0x4A1, 0.94, 0.98, 6000);
    }
    if world.player(player).animation.is_at(0.5) {
        world
            .player_mut(player)
            .flags
            .clear(PlayerFlagId::STATUE_KICK);
    }
    if world.player(player).animation.is_at(0.3597) {
        world
            .player_mut(player)
            .flags
            .set(PlayerFlagId::STATUE_KICK);
    }
    if world.player(player).animation.is_stopped() {
        next = PlayerStateId::GOLDEN_GOLIATH_IDLE;
    }
    world.set_state(player, next);
}

/// The kick's row of the state table (`bsstatue_entrypoint_4`).
#[doc(alias = "bsstatue_entrypoint_4")]
pub fn kick_hook<W: GoliathBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        kick_exit,
        kick_enter,
        kick_update,
        answer_interrupt_hook,
    )
}

// =================================================================== rest (0x70)

/// The rest's exit (`func_80800C64_bsstatue`): the countdown runs again.
#[doc(alias = "func_80800C64_bsstatue")]
pub fn rest_exit<W: GoliathBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    set_timer_enabled(world, player, true);
    leave_rest(world, player);
    leave_golden_goliath_session(world, player);
}

/// The rest's enter (`func_80800C98_bsstatue`): the countdown stops.
#[doc(alias = "func_80800C98_bsstatue")]
pub fn rest_enter<W: GoliathBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_golden_goliath_session(world, player);
    enter_rest(world, player);
    set_timer_enabled(world, player, false);
}

/// The rest's update (`func_80800CCC_bsstatue`): the state the rest goes on to when it is over.
#[doc(alias = "func_80800CCC_bsstatue")]
pub fn rest_update<W: GoliathBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if update_rest(world, player) {
        next = state_after_rest(world, player);
    }
    TrexServices::set_state(world, player, next);
}

/// The rest's row of the state table (`bsstatue_entrypoint_5`).
#[doc(alias = "bsstatue_entrypoint_5")]
pub fn rest_hook<W: GoliathBounds + RestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        rest_exit,
        rest_enter,
        rest_update,
        answer_interrupt_hook,
    )
}

// ================================================================ timeout (0xFD)

/// The timeout's exit (`func_80800EAC_bsstatue`): the marker collides again.
#[doc(alias = "func_80800EAC_bsstatue")]
pub fn timeout_exit<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    world.enable_marker_collision(player);
    leave_golden_goliath_session(world, player);
}

/// The timeout's enter (`func_80800ED4_bsstatue`): the marker stops colliding; the farewell
/// dialog starts once and the state waits for it, else it goes on to the farewell.
#[doc(alias = "func_80800ED4_bsstatue")]
pub fn timeout_enter<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    enter_golden_goliath_session(world, player);
    world.disable_marker_collision(player);
    if world.start_dialog_once(player, DialogId(0x11E8), 4, GameFlag(0x51)) {
        set_timeout_phase(world, player, GoliathTimeoutPhase::Dialog);
        return;
    }
    set_timeout_phase(world, player, GoliathTimeoutPhase::Farewell);
}

/// The timeout's update (`func_80800F3C_bsstatue`): the cues; the dialog's end goes on to the
/// farewell, the farewell's end to the end. No `set_state` (as the original).
#[doc(alias = "func_80800F3C_bsstatue")]
pub fn timeout_update<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    play_stomp_cues(world, player);
    match GoliathTimeoutPhase::of(phase(&world.player(player).scratch)) {
        Some(GoliathTimeoutPhase::Dialog) => {
            if *dialog_ends_mut(&mut world.player_mut(player).scratch) != 0 {
                set_timeout_phase(world, player, GoliathTimeoutPhase::Farewell);
            }
        }
        Some(GoliathTimeoutPhase::Farewell) => {
            if world.player(player).animation.is_at(0.9) {
                set_timeout_phase(world, player, GoliathTimeoutPhase::End);
            }
        }
        Some(GoliathTimeoutPhase::End) | None => {}
    }
}

/// The timeout's row of the state table (`bsstatue_entrypoint_6`).
#[doc(alias = "bsstatue_entrypoint_6")]
pub fn timeout_hook<W: GoliathBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        timeout_exit,
        timeout_enter,
        timeout_update,
        timeout_interrupt,
    )
}

// ================================================================ return (0xF8)

/// The return's exit (`func_80800FCC_bsstatue`).
#[doc(alias = "func_80800FCC_bsstatue")]
pub fn return_exit<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    leave_golden_goliath_session(world, player);
}

/// The return's enter (`func_80800FEC_bsstatue`): the farewell.
#[doc(alias = "func_80800FEC_bsstatue")]
pub fn return_enter<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    enter_golden_goliath_session(world, player);
    play_farewell(world, player);
}

/// The return's update (`func_80801060_bsstatue`): the cues; the animation's end ends the form.
/// No `set_state` (as the original).
#[doc(alias = "func_80801060_bsstatue")]
pub fn return_update<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    play_stomp_cues(world, player);
    if world.player(player).animation.is_at(0.9) {
        end_goliath(world, player);
    }
}

/// The return's row of the state table (`bsstatue_entrypoint_7`).
#[doc(alias = "bsstatue_entrypoint_7")]
pub fn return_hook<W: GoliathBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        return_exit,
        return_enter,
        return_update,
        answer_interrupt_hook,
    )
}

// ================================================================== idle (0xF9)

/// The idle's exit (`func_808010B4_bsstatue`).
#[doc(alias = "func_808010B4_bsstatue")]
pub fn idle_exit<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    leave_golden_goliath_session(world, player);
}

/// The idle's enter (`func_808010D4_bsstatue`): the idle's animation loops.
#[doc(alias = "func_808010D4_bsstatue")]
pub fn idle_enter<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    enter_golden_goliath_session(world, player);
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, 0x1EE, 6.5);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.yaw.set_bounded_speed(300.0, 3.5);
    block.physics.set_target_speed(0.0);
}

/// The idle's update (`func_80801144_bsstatue`): the look, the walk, the return or the kick on B,
/// the jump on A and the timeout, the last one asked for winning.
#[doc(alias = "func_80801144_bsstatue")]
pub fn idle_update<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    mark_time_running_out(world, player);
    if world.first_person_requested(player) {
        next = world.request_drone(player, DroneRequest::Look);
    }
    if world.player(player).stick.zone() == StickZone::First {
        next = PlayerStateId::GOLDEN_GOLIATH_WALK;
    }
    if world.button_pressed(player, ROAR_BUTTON) {
        next = if statue_signal_this_frame(world, player) {
            PlayerStateId::GOLDEN_GOLIATH_RETURN
        } else {
            PlayerStateId::GOLDEN_GOLIATH_KICK
        };
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::GOLDEN_GOLIATH_JUMP;
    }
    if timer_expired(world, player) {
        next = PlayerStateId::GOLDEN_GOLIATH_TIMEOUT;
    }
    world.set_state(player, next);
}

/// The idle's row of the state table (`bsstatue_entrypoint_8`).
#[doc(alias = "bsstatue_entrypoint_8")]
pub fn idle_hook<W: GoliathBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        idle_exit,
        idle_enter,
        idle_update,
        answer_interrupt_hook,
    )
}

// ================================================================== walk (0xFA)

/// The walk's exit (`func_80801218_bsstatue`).
#[doc(alias = "func_80801218_bsstatue")]
pub fn walk_exit<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    leave_golden_goliath_session(world, player);
}

/// The walk's enter (`func_80801238_bsstatue`): the walk's animation loops over its ranges.
#[doc(alias = "func_80801238_bsstatue")]
pub fn walk_enter<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    enter_golden_goliath_session(world, player);
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, 0x1E5, 1.38);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(2),
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.yaw.set_bounded_speed(300.0, 3.5);
    block.animation.set_duration_range(0.3, 4.0);
    block.animation.set_speed_range(100.0, 650.0, 2.0, 0.9);
    block.animation.set_duration_scale(1.0);
    *step_sound_mut(&mut block.scratch) = 0;
}

/// The walk's update (`func_808012E8_bsstatue`): the footsteps at two frames, a grunt now and then
/// at them (one draw per frame, a second for its pitch), then the state the stick and the buttons
/// ask for.
#[doc(alias = "func_808012E8_bsstatue")]
pub fn walk_update<W: GoliathBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    mark_time_running_out(world, player);
    world.footstep_at_frame(player, 0.4917, 3);
    world.footstep_at_frame(player, 0.9917, 4);
    if world.player(player).animation.is_at(0.4917) || world.player(player).animation.is_at(0.9917)
    {
        let played = *step_sound_mut(&mut world.player_mut(player).scratch);
        if played == 0 && world.rng_mut().next_unit() < 0.55 {
            *step_sound_mut(&mut world.player_mut(player).scratch) = 1;
            let pitch = world.rng_mut().next_float_in(0.88, 0.96);
            world.play_player_sound(player, 0x4A1, pitch, 5000);
        } else {
            *step_sound_mut(&mut world.player_mut(player).scratch) = 0;
        }
    }
    apply_stick_speed(world, player);
    let block = world.player(player);
    if block.stick.zone() == StickZone::Dead && block.physics.slower_than(3.0) {
        next = PlayerStateId::GOLDEN_GOLIATH_IDLE;
    }
    if world.button_pressed(player, ROAR_BUTTON) {
        next = if statue_signal_this_frame(world, player) {
            PlayerStateId::GOLDEN_GOLIATH_RETURN
        } else {
            PlayerStateId::GOLDEN_GOLIATH_KICK
        };
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::GOLDEN_GOLIATH_JUMP;
    }
    if timer_expired(world, player) {
        next = PlayerStateId::GOLDEN_GOLIATH_TIMEOUT;
    }
    world.set_state(player, next);
}

/// The walk's row of the state table (`bsstatue_entrypoint_9`).
#[doc(alias = "bsstatue_entrypoint_9")]
pub fn walk_hook<W: GoliathBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        walk_exit,
        walk_enter,
        walk_update,
        answer_interrupt_hook,
    )
}

#[cfg(test)]
#[path = "golden_goliath/test_world.rs"]
pub(crate) mod test_world;

#[cfg(test)]
#[path = "golden_goliath/states_tests.rs"]
mod states_tests;
