//! `actors::player::states::ride` (TU `bs/ride.c`, overlay `bsride`): the player rides a vehicle actor.
//! Four states, each a row of the state table with its own getter: the generic ride (0x7C), whose animation
//! follows the vehicle's speed; the scripted ride (0x12A), whose animation the interrupts choose from a ROM
//! table; the hand cart (0xB7), whose pumping the cart's actor times; and the flying saucer (0x12B), whose
//! first-person aiming the interrupt 0x4B switches. Every ride finds its vehicle in the enter, keeps the
//! vehicle's marker in the scratch (word 0, the marker's number plus one, 0 for none) and falls (0x2F) once
//! the vehicle is gone.
//!
//! The scratch holds, beside the vehicle, the scripted ride's pose (word 1), the saucer's aiming mode
//! (word 1 again: the two states share the word) and, for the generic ride, the vehicle's previous position
//! (floats 0 to 2).
//!
//! The vehicles' own functions are wave 5's (the hand cart's pump time, the saucer's steering): two methods
//! of [`RideServices`], which the concrete world forwards to the minigames' owner. The scripted ride's rows
//! (`D_808009D0_bsride`, 8 rows of 20 bytes) are ROM content: the concrete world names the table
//! ([`RideTablesWorld`]).
//!
//! Equivalence decisions:
//! - Every update stores its scratch (the previous position, the animation's duration and timer) before it
//!   requests the state, the original's order. The real `bs_setState` runs the ride's exit
//!   (`detach_from_vehicle`: the vehicle word, the shadow, the collision mode, the roll and the pitch), none
//!   of which the update's stores touch, and the next state's enter.
//! - `func_80800000_bsride` (the common enter) and the exits' common part are K&R definitions called
//!   without the player (the register still holds it): the port passes the player. The vehicle search
//!   reads the first word of the actor it finds (the actor's marker) through a null pointer when there is
//!   no vehicle: the port panics.
//! - The float arguments of `baanim_playForDuration_loopSmooth` are passed as the bits of an `int` (0.9, 0.7,
//!   1.8, 0.83); the port passes the floats.
//! - The ride states' enter, update and exit functions are declared `int` or `void` without a result no
//!   caller reads; the port returns nothing.
//! - The generic ride and the hand cart share an interrupt (`func_8011C`, `func_8066C`) and an exit
//!   (`func_8016C`, `func_805B8`): duplicates, one function each with both aliases.

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::appearance::animation::AnimationBounds;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::movement::MovementDataAccess;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::{
    FirstPersonMode, InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerFlagId,
    PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{self, Vec3};

/// The state a ride falls into once its vehicle is gone (the fall, row 0x2F).
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
/// The interrupt that ends a ride (the vehicle lets the player go).
const LEAVE_INTERRUPT: InterruptId = InterruptId(0x28);
/// The interrupt that toggles the saucer's aiming.
const AIM_INTERRUPT: InterruptId = InterruptId(0x4B);
/// The generic ride's animation, its duration and the speed range its duration follows.
const RIDE_ANIMATION: i32 = 0x256;
const RIDE_DURATION: f32 = 0.9;
const RIDE_SLOW_DURATION: f32 = 0.22;
const RIDE_FASTEST_SPEED: f32 = 2000.0;
/// The scripted ride's loop, its duration and the model's scale while it lasts.
const SCRIPTED_ANIMATION: i32 = 0x281;
const SCRIPTED_DURATION: f32 = 0.7;
const SCRIPTED_SCALE: f32 = 1.35;
/// The hand cart's animation and duration.
const HAND_CART_ANIMATION: i32 = 0x83;
const HAND_CART_DURATION: f32 = 1.8;
/// The saucer's animation and duration.
const SAUCER_ANIMATION: i32 = 0x481;
const SAUCER_DURATION: f32 = 0.83;
/// The collision mode a ride keeps the player in (only the tracker), the saucer's, and the normal one.
const RIDE_COLLISION: CollisionMode = CollisionMode::TRACKER_ONLY;
const SAUCER_COLLISION: CollisionMode = CollisionMode(6);
const NORMAL_COLLISION: CollisionMode = CollisionMode::SWEEP;
/// The flags the saucer's aiming sets and clears.
const AIM_REQUESTED_FLAG: PlayerFlagId = PlayerFlagId(0x24);
const VIEW_FROZEN_FLAG: PlayerFlagId = PlayerFlagId(0x2E);
/// The first-person options the saucer's aiming switches (all four bits).
const AIM_OPTIONS: u32 = 0xF;

/// One row of the scripted ride's table (`D_808009D0_bsride`, the decomp's `Mass47Ride`): which animation
/// an interrupt starts and how. The table ends with the row whose interrupt is 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RideAnimation {
    /// +0x00. The interrupt the row answers.
    pub interrupt: i16,
    /// +0x02. The animation the row plays.
    pub animation: i16,
    /// +0x04. The animation's duration.
    pub duration: f32,
    /// +0x08. 1 for a loop, else the animation plays once over a subrange.
    pub loops: u8,
    /// +0x09. 1 if the row waits for the trigger time before it follows another animation.
    pub waits: u8,
    /// +0x0A. The pose the row sets: 1 starts the pose, 0 ends it.
    pub pose: u8,
    /// +0x0B. Padding.
    pub pad: u8,
    /// +0x0C. The end of the subrange a once-played row plays over.
    pub subrange_end: f32,
    /// +0x10. The animation time a waiting row follows after.
    pub trigger_time: f32,
}

/// Where the world keeps the scripted ride's table (ROM content: the concrete world names it).
pub trait RideTablesWorld {
    /// `D_808009D0_bsride`. The eight rows of the table of the scripted ride's interrupts.
    fn ride_animations(&self) -> &[RideAnimation; 8];
}

/// What the rides ask of other owners' code: one method per original callee that is not a block of the
/// player (the verification adapter answers each by a stub at the callee's address). A narrow trait of this
/// unit; the two vehicle functions are wave 5's (the minigames).
pub trait RideServices {
    /// `func_8009FFD8`. Sets the animation's, the yaw's, the turn's and the physics' mode at once.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// `bs_setState`. Asks for a state; `NONE` stays.
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `func_80099B94`. The answer most states give to an interrupt.
    fn answer_interrupt(&mut self, player: PlayerSlot);
    /// `_subaddiefind_entrypoint_2` and the read of the first word of the actor it finds: the marker of
    /// the first actor of an id (the last in the array), `None` for no actor.
    fn find_vehicle(&mut self, actor_id: i32) -> Option<MarkerId>;
    /// `func_800961AC`. Sets the player's collision mode.
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: CollisionMode);
    /// `bafpctrl_entrypoint_14`. Sets the first-person control's mode.
    fn set_first_person(&mut self, player: PlayerSlot, mode: FirstPersonMode);
    /// `bafpctrl_entrypoint_9`. Stores whether the body follows the first-person view.
    fn set_first_person_follows_body(&mut self, player: PlayerSlot, follows: u8);
    /// `bafpctrl_entrypoint_11`. Sets the bits of a mask in the first-person control's options, or clears them.
    fn set_first_person_options(&mut self, player: PlayerSlot, mask: u32, on: bool);
    /// `func_800F817C`. Sets whether the model is shown in the pane of a player's slot.
    fn set_shown_in_own_view(&mut self, slot: PlayerSlot, shown: i32);
    /// `func_8009D89C`. The sound of the step cycle at a pitch.
    fn play_step_cycle(&mut self, player: PlayerSlot, pitch: f32);
    /// `_chhandcart_entrypoint_1`. The animation time the cart's pumping has reached (wave 5, the
    /// minigames).
    fn hand_cart_pump_time(&mut self, vehicle: MarkerId) -> f32;
    /// `_chflysaucer_entrypoint_0`. Steers the saucer for the animation's time (wave 5, the minigames).
    fn steer_flying_saucer(&mut self, vehicle: MarkerId, animation_time: f32);
}

/// The bound of the ride states: the animation, the movement's data, the ride's table and the services.
pub trait RideBounds:
    AnimationBounds + MovementDataAccess + RideTablesWorld + RideServices
{
}

impl<W> RideBounds for W where
    W: AnimationBounds + MovementDataAccess + RideTablesWorld + RideServices
{
}

// ================================================================ the scratch

/// The ridden vehicle (word 0: the marker's number plus one, 0 for none).
fn ride_vehicle(scratch: &StateScratch) -> Option<MarkerId> {
    match scratch.words[0] {
        0 => None,
        word => Some(MarkerId(
            u8::try_from(word - 1).expect("the vehicle's marker number is below 255"),
        )),
    }
}

fn set_ride_vehicle(scratch: &mut StateScratch, vehicle: Option<MarkerId>) {
    scratch.words[0] = vehicle.map_or(0, |marker| u32::from(marker.0) + 1);
}

/// The scripted ride's pose (word 1): 0 the base loop, 1 the pose of an interrupt's animation.
fn ride_pose(scratch: &StateScratch) -> u32 {
    scratch.words[1]
}

fn set_ride_pose(scratch: &mut StateScratch, pose: u32) {
    scratch.words[1] = pose;
}

/// The saucer's aiming mode (word 1, the scripted ride's pose seen by the other state).
fn saucer_mode(scratch: &StateScratch) -> u32 {
    scratch.words[1]
}

fn set_saucer_mode(scratch: &mut StateScratch, mode: u32) {
    scratch.words[1] = mode;
}

/// The vehicle's previous position (floats 0 to 2).
fn ride_previous_position(scratch: &StateScratch) -> Vec3 {
    Vec3 {
        x: scratch.floats[0],
        y: scratch.floats[1],
        z: scratch.floats[2],
    }
}

fn set_ride_previous_position(scratch: &mut StateScratch, position: &Vec3) {
    scratch.floats[0] = position.x;
    scratch.floats[1] = position.y;
    scratch.floats[2] = position.z;
}

/// The row of a state: the exit, the enter, the update and the interrupt hook.
fn row<W>(
    script: StateScript,
    exit: StateHook<W>,
    enter: StateHook<W>,
    update: StateHook<W>,
    interrupt: StateHook<W>,
) -> Option<StateHook<W>> {
    match script {
        StateScript::Exit => Some(exit),
        StateScript::Enter => Some(enter),
        StateScript::Update => Some(update),
        StateScript::Interrupt => Some(interrupt),
    }
}

// ================================================================ the common parts

/// The rides' common enter part (`func_80800000_bsride`, K&R): finds the vehicle the handover names and
/// keeps its marker, stops, casts no shadow, narrows the collision to the tracker, sets the modes and
/// takes the eggs' cycling away.
///
/// # Panics
///
/// If no actor of the handover's id exists: the original reads the marker through a null pointer.
#[doc(alias = "func_80800000_bsride")]
pub fn attach_to_vehicle<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    let actor_id = world.players().handover.ride_actor();
    let vehicle = world
        .find_vehicle(actor_id)
        .expect("the vehicle of the ride exists");
    let block = world.player_mut(player);
    set_ride_vehicle(&mut block.scratch, Some(vehicle));
    block.physics.set_target_speed(0.0);
    block.common.set_casts_shadow(0);
    world.set_collision_mode(player, RIDE_COLLISION);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(7),
    );
    world
        .player_mut(player)
        .egg_selection
        .set_option(EggOptions::NO_CYCLE, true);
}

/// The rides' common exit part (`func_8080008C_bsride`): no vehicle, the eggs' cycling back, the shadow
/// back, the normal collision, the roll and the pitch to level.
#[doc(alias = "func_8080008C_bsride")]
pub fn detach_from_vehicle<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    set_ride_vehicle(&mut block.scratch, None);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, false);
    block.common.set_casts_shadow(1);
    world.set_collision_mode(player, NORMAL_COLLISION);
    let block = world.player_mut(player);
    block.roll.set_ideal(0.0);
    block.pitch.set_ideal(0.0);
}

/// The vehicle lets the player go (`func_808000F0_bsride`): the handover forgets the ridden actor, then the
/// common exit part.
#[doc(alias = "func_808000F0_bsride")]
pub fn leave_vehicle<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    world.players_mut().handover.set_ride_actor(0);
    detach_from_vehicle(world, player);
}

/// The interrupt of the generic ride and of the hand cart (`func_8080011C_bsride`, `func_8080066C_bsride`):
/// the vehicle's release is answered "taken" after the player left it; every other interrupt is answered as
/// a state does.
#[doc(alias = "func_8080011C_bsride")]
#[doc(alias = "func_8080066C_bsride")]
pub fn ride_interrupt<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == LEAVE_INTERRUPT {
        leave_vehicle(world, player);
        world
            .player_mut(player)
            .state
            .set_reply(InterruptReply::ACCEPTED);
    } else {
        world.answer_interrupt(player);
    }
}

/// The exit of the generic ride and of the hand cart (`func_8080016C_bsride`, `func_808005B8_bsride`, both
/// K&R without the player): the common exit part.
#[doc(alias = "func_8080016C_bsride")]
#[doc(alias = "func_808005B8_bsride")]
pub fn ride_exit<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    detach_from_vehicle(world, player);
}

/// The state a ride asks for: the fall once the vehicle is gone.
fn fall_without_vehicle<W: RideBounds>(world: &W, player: PlayerSlot) -> PlayerStateId {
    if ride_vehicle(&world.player(player).scratch).is_none() {
        FALL_STATE
    } else {
        PlayerStateId::NONE
    }
}

// ================================================================ the generic ride (0x7C)

/// The generic ride's enter (`func_8080018C_bsride`): the common enter part, the ride's loop and the
/// vehicle's position in the scratch.
#[doc(alias = "func_8080018C_bsride")]
pub fn ride_enter<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    attach_to_vehicle(world, player);
    let settings = *world.animation_settings();
    let block = world.player_mut(player);
    block
        .animation
        .play_loop_smooth(&settings, RIDE_ANIMATION, RIDE_DURATION);
    let position = block.position.get();
    set_ride_previous_position(&mut block.scratch, &position);
}

/// The generic ride's update (`func_808001CC_bsride`): the animation's duration follows how far the vehicle
/// went in the frame (0.9 at rest, 0.22 from 2000 units a second; a frame of no time gives an infinite
/// speed and the shortest duration); the fall once the vehicle is gone.
#[doc(alias = "func_808001CC_bsride")]
pub fn ride_update<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    let position = world.player(player).position.get();
    let previous = ride_previous_position(&world.player(player).scratch);
    let mut delta = Vec3::ZERO;
    vec3::subtract(&mut delta, &position, &previous);
    set_ride_previous_position(&mut world.player_mut(player).scratch, &position);
    let speed = vec3::length(&delta) / world.frame_delta();
    let duration = remap_clamped(
        speed,
        0.0,
        RIDE_FASTEST_SPEED,
        RIDE_DURATION,
        RIDE_SLOW_DURATION,
    );
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_duration(duration);
    let next = fall_without_vehicle(world, player);
    world.set_state(player, next);
}

/// The generic ride's row (`bsride_entrypoint_0`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bsride_entrypoint_0")]
pub fn ride_hook<W: RideBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, ride_exit, ride_enter, ride_update, ride_interrupt)
}

// ================================================================ the scripted ride (0x12A)

/// The scripted ride's interrupt (`func_808002A0_bsride`): the first row of the table (up to the row of
/// interrupt 0) that answers the interrupt decides whether its animation starts (it does when the pose
/// begins, when another animation than the row's runs while no pose is on, or when a pose's waiting row's
/// trigger time has passed) and replies "taken" whether or not it played; an interrupt of no row is
/// answered as a ride's.
#[doc(alias = "func_808002A0_bsride")]
pub fn ride_scripted_interrupt<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    let interrupt = world.player(player).state.interrupt();
    let matched = world
        .ride_animations()
        .iter()
        .take_while(|row| row.interrupt != 0)
        .find(|row| i32::from(row.interrupt) == interrupt.0)
        .copied();
    let Some(row) = matched else {
        ride_interrupt(world, player);
        return;
    };
    let block = world.player_mut(player);
    let pose = ride_pose(&block.scratch);
    let controller = block.animation.controller();
    let same_animation = controller.animation_id() == i32::from(row.animation);
    let rearm = row.pose == 1 && pose == 0;
    let follow = row.pose == 1
        && pose == 1
        && row.waits == 1
        && row.trigger_time < controller.animation_timer();
    let plain = row.pose == 0 && pose == 0;
    if rearm || (plain && !same_animation) || follow {
        let settings = *world.animation_settings();
        let controller = world.player_mut(player).animation.controller_mut();
        controller.reset(&settings);
        controller.set_animation_index(row.animation);
        controller.set_duration(row.duration);
        if row.loops == 1 {
            controller.set_playback_type(bt_render::animation::controller::PlaybackType::Loop);
        } else {
            controller.set_playback_type(bt_render::animation::controller::PlaybackType::Once);
            controller.set_subrange(0.0, row.subrange_end);
        }
        controller.start();
        if row.pose == 1 {
            world.play_step_cycle(player, 1.0);
        }
        set_ride_pose(&mut world.player_mut(player).scratch, u32::from(row.pose));
    }
    world
        .player_mut(player)
        .state
        .set_reply(InterruptReply::ACCEPTED);
}

/// The scripted ride's exit (`func_808004AC_bsride`): the model's scale back, the common exit part.
#[doc(alias = "func_808004AC_bsride")]
pub fn ride_scripted_exit<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).model.set_scale(1.0);
    detach_from_vehicle(world, player);
}

/// The scripted ride's enter (`func_808004D8_bsride`): the common enter part, the base loop, the model's
/// scale and no pose.
#[doc(alias = "func_808004D8_bsride")]
pub fn ride_scripted_enter<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    attach_to_vehicle(world, player);
    let settings = *world.animation_settings();
    let block = world.player_mut(player);
    block
        .animation
        .play_loop_smooth(&settings, SCRIPTED_ANIMATION, SCRIPTED_DURATION);
    block.model.set_scale(SCRIPTED_SCALE);
    set_ride_pose(&mut block.scratch, 0);
}

/// The scripted ride's update (`func_80800524_bsride`): a pose that has stopped goes back to the base
/// loop; the fall once the vehicle is gone.
#[doc(alias = "func_80800524_bsride")]
pub fn ride_scripted_update<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    if ride_pose(&block.scratch) == 1 && block.animation.controller().is_stopped() {
        let settings = *world.animation_settings();
        let block = world.player_mut(player);
        block
            .animation
            .play_loop_smooth(&settings, SCRIPTED_ANIMATION, SCRIPTED_DURATION);
        set_ride_pose(&mut block.scratch, 0);
    }
    let next = fall_without_vehicle(world, player);
    world.set_state(player, next);
}

/// The scripted ride's row (`bsride_entrypoint_1`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bsride_entrypoint_1")]
pub fn ride_scripted_hook<W: RideBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        ride_scripted_exit,
        ride_scripted_enter,
        ride_scripted_update,
        ride_scripted_interrupt,
    )
}

// ================================================================ the hand cart (0xB7)

/// The hand cart's enter (`func_808005D8_bsride`): the common enter part and the pump loop.
#[doc(alias = "func_808005D8_bsride")]
pub fn ride_hand_cart_enter<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    attach_to_vehicle(world, player);
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_loop_smooth(
        &settings,
        HAND_CART_ANIMATION,
        HAND_CART_DURATION,
    );
}

/// The hand cart's update (`func_8080060C_bsride`): the animation's time follows the cart's pumping; the
/// fall once the cart is gone.
#[doc(alias = "func_8080060C_bsride")]
pub fn ride_hand_cart_update<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    let next = match ride_vehicle(&world.player(player).scratch) {
        Some(vehicle) => {
            let time = world.hand_cart_pump_time(vehicle);
            world
                .player_mut(player)
                .animation
                .controller_mut()
                .set_animation_timer(time);
            PlayerStateId::NONE
        }
        None => FALL_STATE,
    };
    world.set_state(player, next);
}

/// The hand cart's row (`bsride_entrypoint_2`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bsride_entrypoint_2")]
pub fn ride_hand_cart_hook<W: RideBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        ride_exit,
        ride_hand_cart_enter,
        ride_hand_cart_update,
        ride_interrupt,
    )
}

// ================================================================ the flying saucer (0x12B)

/// Sets the saucer's aiming mode (`func_808006D0_bsride`, 0 off, 1 the first person available, 2 aiming):
/// the mode is stored first; 1 turns the first person off and shows the model in the player's own pane, 2
/// takes the body off the view, switches the options on, makes the first person active and asks for the aim;
/// 0 turns it off, the options off and the frozen view's flag away; every other mode stores only.
#[doc(alias = "func_808006D0_bsride")]
pub fn set_saucer_aim<W: RideBounds>(world: &mut W, player: PlayerSlot, mode: u32) {
    set_saucer_mode(&mut world.player_mut(player).scratch, mode);
    match mode {
        0 => {
            world.set_first_person(player, FirstPersonMode::OFF);
            world.set_first_person_options(player, AIM_OPTIONS, false);
            world.player_mut(player).flags.clear(VIEW_FROZEN_FLAG);
        }
        1 => {
            world.set_first_person(player, FirstPersonMode::OFF);
            let own = world.player(player).slot;
            world.set_shown_in_own_view(own, 1);
        }
        2 => {
            world.set_first_person_follows_body(player, 0);
            world.set_first_person_options(player, AIM_OPTIONS, true);
            world.set_first_person(player, FirstPersonMode::ACTIVE);
            world.player_mut(player).flags.set(AIM_REQUESTED_FLAG);
        }
        _ => {}
    }
}

/// The saucer's interrupt (`func_80800798_bsride`): the release as the ride's; the interrupt 0x4B switches
/// the aiming (from the aim back to the first person available, else to the aim), both answered "taken";
/// every other interrupt is answered as a state does.
#[doc(alias = "func_80800798_bsride")]
pub fn ride_flying_saucer_interrupt<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    let interrupt = world.player(player).state.interrupt();
    if interrupt == LEAVE_INTERRUPT {
        leave_vehicle(world, player);
        world
            .player_mut(player)
            .state
            .set_reply(InterruptReply::ACCEPTED);
    } else if interrupt == AIM_INTERRUPT {
        let aiming = saucer_mode(&world.player(player).scratch) == 2;
        set_saucer_aim(world, player, if aiming { 1 } else { 2 });
        world
            .player_mut(player)
            .state
            .set_reply(InterruptReply::ACCEPTED);
    } else {
        world.answer_interrupt(player);
    }
}

/// The saucer's exit (`func_8080084C_bsride`): the aiming off, the common exit part.
#[doc(alias = "func_8080084C_bsride")]
pub fn ride_flying_saucer_exit<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    set_saucer_aim(world, player, 0);
    detach_from_vehicle(world, player);
}

/// The saucer's enter (`func_80800878_bsride`): the common enter part, the saucer's loop, the modes, no
/// speed, no shadow (all again), the saucer's collision and the first person available.
#[doc(alias = "func_80800878_bsride")]
pub fn ride_flying_saucer_enter<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    attach_to_vehicle(world, player);
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_loop_smooth(
        &settings,
        SAUCER_ANIMATION,
        SAUCER_DURATION,
    );
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(7),
    );
    let block = world.player_mut(player);
    block.physics.set_target_speed(0.0);
    block.common.set_casts_shadow(0);
    world.set_collision_mode(player, SAUCER_COLLISION);
    set_saucer_mode(&mut world.player_mut(player).scratch, 0);
    set_saucer_aim(world, player, 1);
}

/// The saucer's update (`func_80800904_bsride`): the frozen view's flag while the aim is on; the saucer is
/// steered by the animation's time; the fall once the saucer is gone.
#[doc(alias = "func_80800904_bsride")]
pub fn ride_flying_saucer_update<W: RideBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let block = world.player_mut(player);
    if saucer_mode(&block.scratch) == 2 {
        block.flags.set(VIEW_FROZEN_FLAG);
    }
    match ride_vehicle(&world.player(player).scratch) {
        Some(vehicle) => {
            let time = world
                .player(player)
                .animation
                .controller()
                .animation_timer();
            world.steer_flying_saucer(vehicle, time);
        }
        None => next = FALL_STATE,
    }
    world.set_state(player, next);
}

/// The saucer's row (`bsride_entrypoint_3`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bsride_entrypoint_3")]
pub fn ride_flying_saucer_hook<W: RideBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        ride_flying_saucer_exit,
        ride_flying_saucer_enter,
        ride_flying_saucer_update,
        ride_flying_saucer_interrupt,
    )
}

#[cfg(test)]
pub(crate) mod test_world;

#[cfg(test)]
mod tests;
