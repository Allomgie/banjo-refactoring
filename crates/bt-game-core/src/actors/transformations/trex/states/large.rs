//! `actors::transformations::trex::states::large` (TU `bs/trexlarge.c`, overlay `bstrexlarge`):
//! the states of the large T-Rex (Terrydactyland's, class 17, states 0x147 to 0x152): landing,
//! death, drone, fall, jump, flinch, knockback, rest, roar, run, idle and walk, with the family's
//! session (the stick's zones, the camera's zoom, the shadow, the hit spheres, the collision
//! size, the gravity and the egg option), the ground grace after a landing, the fall's frame
//! count and the guard's interrupt filter. What both T-Rex forms share is in the parent module.
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1): the hooks are `<state>_<script>`
//! functions over the family's bounds, the state table's getters are `<state>_hook`, and each
//! hook ends in at most one `set_state`.
//!
//! Equivalence decisions:
//! - The scratch of the large form is raw words and bytes (G1): +0x15D the guard window, +0x15E
//!   whether the roar lowers the head, +0x160 the roar's shake (raw, `u32::MAX` none), +0x164
//!   the fall's frame count and +0x168 the ground grace; the signed or unsigned reading is
//!   made where the original makes it.
//! - The large T-Rex has no sound of its own to manage: its roar is the voice's one sound and a
//!   shake; the small form's source bookkeeping does not exist here.
//! - The interrupt filter takes the fallback hook as a parameter (the original passes a function
//!   address): the answer a state gives, or the drone's.
//! - The roar's update writes through the model's list of bone overrides, which the original
//!   assumes exists: a model without one stops the game (see [`roar_update`]).

use super::{IdleCues, JUMP_BUTTON, JumpTuning, RoarReach, Stride};
use super::{
    TrexBounds, TrexFallPhase, TrexJumpPhase, TrexSize, apply_stick_speed, death_interrupt_hook,
    drone_interrupt_hook, is_control_interrupt, move_next_state, phase, play_idle_cues, row,
    set_fall_phase, set_jump_phase, stand_next_state, start_stride,
};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::BoneOverridesRef;
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::states::rest::{
    RestBounds, enter_rest, leave_rest, state_after_rest, update_rest,
};
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, StateClass, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::trex::states::TrexServices;
use crate::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_core::math::scalar::{min_f32, remap_clamped};
use bt_core::math::vec3::Vec3;

// ===================================================================== names

impl InterruptId {
    /// Sent each frame by the Oogle Boogle cave's guard while the player is near (0x7E; wave 5's
    /// `ch/nicecavemenguard.c`).
    pub const CAVE_GUARD_PRESENT: Self = Self(0x7E);
}

/// The large T-Rex's roar reach (H4).
pub const REACH: RoarReach = RoarReach {
    near_squared: 160000.0,
    far_squared: 2250000.0,
};

/// The large T-Rex's jump (H3).
pub const JUMP: JumpTuning = JumpTuning {
    vertical_velocity: 900.0,
    gravity: -1350.0,
    pitch: (0.5, 0.55),
    volume: 25000,
};

/// The large T-Rex's idle cues (H9).
pub const IDLE_CUES: IdleCues = IdleCues {
    first: 0.095,
    second: 0.545,
    third: 0.82,
    fourth: 0.92,
    first_pitch: 0.9,
    second_pitch: (0.9, 1.1),
    third_pitch: 0.9,
    fourth_pitch: 1.0,
};

/// The run's stride (H9).
pub const RUN: Stride = Stride {
    animation: 0x1CF,
    duration: 0.7,
    physics: PlayerPhysicsMode(14),
    yaw_limit: 300.0,
    yaw_rate: 3.5,
    speeds: [400.0, 1000.0, 1.0, 0.6],
};

/// The walk's stride (H9).
pub const WALK: Stride = Stride {
    animation: 0x1CE,
    duration: 1.2,
    physics: PlayerPhysicsMode(14),
    yaw_limit: 300.0,
    yaw_rate: 3.5,
    speeds: [100.0, 400.0, 1.5, 1.0],
};

/// The knockback animation of the flinch and the knockback: the asset and the range's end.
const KNOCKBACK_ANIMATION: i32 = 0x147;
const KNOCKBACK_RANGE_END: f32 = 0.69;

/// The frames the ground grace lasts after a landing (the original's literal).
const GROUND_GRACE_FRAMES: u32 = 5;

// ================================================================ the scratch

/// +0x15D: the frames left of the cave guard's last interrupt.
const GUARD_WINDOW: usize = 1;
/// +0x15E: whether the roar lowers the head.
const LOOKS_DOWN: usize = 2;
/// +0x160 (word 1): the roar's shake, raw (`u32::MAX` none).
const ROAR_SHAKE: usize = 1;
/// +0x164 (word 2): the frames the player has been falling.
const FALL_FRAMES: usize = 2;
/// +0x168 (word 3): the ground grace.
const GROUND_GRACE: usize = 3;

// ================================================================== the services

/// What the large T-Rex's states ask of other owners' code beyond the family's
/// [`TrexServices`]: the camera's zoom and shakes, the variant steps, the
/// model's list of bone overrides.
pub trait TrexLargeServices {
    /// `func_800A4D6C`. The camera's zoom scales (flat and height) for the player.
    fn set_zoom_scales(&mut self, player: PlayerSlot, flat: f32, height: f32);
    /// `func_800A2D2C`. A step's sound at a frame of the animation, in its variant.
    fn step_variant_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8);
    /// `func_800A2EAC`. The footsteps settle after a landing.
    fn settle_steps(&mut self, player: PlayerSlot);
    /// `func_800E1610`. Starts a shake of the camera at a position.
    fn start_shake_at(
        &mut self,
        axis: ShakeAxis,
        amplitude: f32,
        decay: f32,
        position: &Vec3,
    ) -> ShakeRef;
    /// `func_800E144C`. Sets a shake's decay.
    fn set_shake_decay(&mut self, shake: ShakeRef, decay: f32);
    /// `func_80092AD8`. The model's list of bone overrides; `None` when it has none.
    fn bone_overrides(&mut self, player: PlayerSlot) -> Option<BoneOverridesRef>;
    /// `func_800E0AF0`. Sets the weight of a list of bone overrides.
    fn set_bone_override_weight(&mut self, overrides: BoneOverridesRef, weight: f32);
    /// `func_800E0AFC`. Adds a rotation of a bone (Euler angles in degrees) to the list.
    fn rotate_bone(&mut self, overrides: BoneOverridesRef, bone: u8, weight: f32, angles: Vec3);
}

/// The bound of the large T-Rex's states: the family's and the large form's services.
pub trait TrexLargeBounds: TrexBounds + TrexLargeServices {}

impl<W: TrexBounds + TrexLargeServices> TrexLargeBounds for W {}

// ============================================================== the ground grace

/// Starts the ground grace after a landing (`func_80800000_bstrexlarge`).
#[doc(alias = "func_80800000_bstrexlarge")]
pub fn start_ground_grace(scratch: &mut StateScratch) {
    scratch.words[GROUND_GRACE] = GROUND_GRACE_FRAMES;
}

/// Counts the ground grace down (`func_8080000C_bstrexlarge`): only while it is above 0 as a
/// signed word.
#[doc(alias = "func_8080000C_bstrexlarge")]
pub fn step_ground_grace(scratch: &mut StateScratch) {
    let grace = scratch.words[GROUND_GRACE] as i32;
    if grace > 0 {
        scratch.words[GROUND_GRACE] = (grace - 1) as u32;
    }
}

/// Whether the ground grace is over (`func_80800024_bstrexlarge`): the word, compared as an
/// unsigned number with 1, is 0.
#[doc(alias = "func_80800024_bstrexlarge")]
pub fn ground_grace_over(scratch: &StateScratch) -> bool {
    scratch.words[GROUND_GRACE] < 1
}

// ================================================================= the fall's frames

/// Whether the fall has lasted long enough to land (`func_80800034_bstrexlarge`): 4 frames.
#[doc(alias = "func_80800034_bstrexlarge")]
pub fn fell_long_enough(scratch: &StateScratch) -> bool {
    scratch.words[FALL_FRAMES] as i32 >= 4
}

/// Whether a frame counts toward the fall: it touched something without standing on it, is close
/// to the floor, hardly rises and falls fast.
fn is_fast_fall_frame(
    touching: bool,
    standing: bool,
    height: f32,
    displacement: &Vec3,
    velocity: f32,
) -> bool {
    touching && !standing && height < 70.0 && displacement.y < 5.0 && velocity < -100.0
}

/// The count of fall frames after one more (up to 100).
fn counted_fall_frames(frames: u32) -> u32 {
    let next = (frames as i32).wrapping_add(1) as f32;
    bt_core::math::float::truncate_to_i32(min_f32(next, 100.0)).cast_unsigned()
}

/// Counts the frames of a fall (`func_80800044_bstrexlarge`): a frame in the air that touched
/// something without standing on it, close to the floor, hardly rising and falling fast adds
/// one (up to 100); any other frame starts the count again.
#[doc(alias = "func_80800044_bstrexlarge")]
pub fn count_fall_frames<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let displacement = block.collision.displacement();
    let height = block.height_above_floor();
    let standing = block.collision.stable() != 0;
    let velocity = block.physics.vertical_velocity();
    let touching = block.collision.contact() != 0;
    let frames = &mut block.scratch.words[FALL_FRAMES];
    *frames = if is_fast_fall_frame(touching, standing, height, &displacement, velocity) {
        counted_fall_frames(*frames)
    } else {
        0
    };
}

// ============================================================== the interrupts

/// The interrupts the large T-Rex does not take: the hits and the squashes.
const HIT_CODES: [InterruptId; 11] = [
    InterruptId(0x20),
    InterruptId(0x21),
    InterruptId(0x2E),
    InterruptId(0x4E),
    InterruptId(0x51),
    InterruptId(0x52),
    InterruptId(0x59),
    InterruptId(0x5A),
    InterruptId(0x5B),
    InterruptId(0x5C),
    InterruptId(0x91),
];

/// The interrupt filter (`func_80800180_bstrexlarge`): the hits are ignored, the cave guard's
/// presence opens the guard window (byte 1 becomes 2) and anything else goes to the fallback.
#[doc(alias = "func_80800180_bstrexlarge")]
pub fn filter_interrupt<W: TrexBounds>(world: &mut W, player: PlayerSlot, fallback: StateHook<W>) {
    let interrupt = world.player(player).state.interrupt();
    if HIT_CODES.contains(&interrupt) {
        world
            .player_mut(player)
            .state
            .set_reply(InterruptReply::IGNORED);
    } else if interrupt == InterruptId::CAVE_GUARD_PRESENT {
        world.player_mut(player).scratch.set_byte(GUARD_WINDOW, 2);
    } else {
        fallback(world, player);
    }
}

/// The answer a state gives to an interrupt, behind the filter.
fn answer_fallback<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt(player);
}

/// The interrupt hook of most states (`func_8080024C_bstrexlarge`): the filter, then the answer.
#[doc(alias = "func_8080024C_bstrexlarge")]
pub fn answer_interrupt_hook<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    filter_interrupt(world, player, answer_fallback::<W>);
}

/// The drone's interrupt hook (`func_80800270_bstrexlarge`): the filter, then the drone's answer.
#[doc(alias = "func_80800270_bstrexlarge")]
pub fn drone_answer_hook<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    filter_interrupt(world, player, drone_interrupt_hook::<W>);
}

/// The roar's interrupt (`func_80800294_bstrexlarge`): the four control codes are left alone,
/// anything else is answered as a state does.
#[doc(alias = "func_80800294_bstrexlarge")]
pub fn roar_interrupt<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    if !is_control_interrupt(world.player(player).state.interrupt()) {
        answer_interrupt_hook(world, player);
    }
}

// ================================================================== the session

/// Leaves the family (`bstrexlarge_entrypoint_1`, K&R; every exit hook of the family): unless the
/// next state is of the class too, the zones, the zoom, the shadow, the hit spheres, the
/// collision size, the probe, the gravity, the water and the egg option are put back.
#[doc(alias = "bstrexlarge_entrypoint_1")]
pub fn leave_large_trex_session<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    if block
        .state
        .next_is(&world.players().state_table, StateClass::TREX_LARGE)
    {
        return;
    }
    world.player_mut(player).stick.pop_zones();
    world.set_zoom_scales(player, 1.0, 1.0);
    let block = world.player_mut(player);
    block.model.set_shadow_scale(1.0);
    block.hit_spheres.restore();
    block.collision.reset_size();
    block.collision.set_probe_top(0.0);
    world.reset_gravity(player);
    let block = world.player_mut(player);
    block.collision.skip_water_surfaces(false);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, false);
}

/// Enters the family (`bstrexlarge_entrypoint_2`, K&R; every enter hook of the family): unless
/// the previous state is of the class too, the zones, the zoom, the shadow, the two hit spheres,
/// the collision size, the probe, the gravity, the water and the egg option are set and the
/// scratch's guard window, head and fall count are cleared.
#[doc(alias = "bstrexlarge_entrypoint_2")]
pub fn enter_large_trex_session<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    if block
        .state
        .previous_is(&world.players().state_table, StateClass::TREX_LARGE)
    {
        return;
    }
    let block = world.player_mut(player);
    block.stick.push_zones();
    block.stick.set_zone_max(0, 0.12);
    block.stick.set_zone_max(1, 0.6);
    block.stick.set_zone_max(2, 1.0);
    world.set_zoom_scales(player, 1.75, 0.75);
    let block = world.player_mut(player);
    block.model.set_shadow_scale(6.0);
    block.hit_spheres.save();
    block.hit_spheres.set_radius(0, 180.0);
    block.hit_spheres.set_height(0, 0.0);
    block.hit_spheres.set_radius(1, 240.0);
    block.hit_spheres.set_height(1, 0.0);
    block.collision.set_size(400.0, 270.0);
    block.collision.set_probe_top(400.0);
    block.physics.set_gravity(-3000.0);
    block.collision.skip_water_surfaces(true);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, true);
    block.scratch.set_byte(GUARD_WINDOW, 0);
    block.scratch.set_byte(LOOKS_DOWN, 0);
    block.scratch.words[FALL_FRAMES] = 0;
}

/// The family's update (`bstrexlarge_entrypoint_3`, K&R; every update hook of the family): the
/// guard window counts down.
#[doc(alias = "bstrexlarge_entrypoint_3")]
pub fn update_large_trex_session<W: TrexBounds>(world: &mut W, player: PlayerSlot) {
    let scratch = &mut world.player_mut(player).scratch;
    let window = scratch.byte(GUARD_WINDOW);
    if window != 0 {
        scratch.set_byte(GUARD_WINDOW, window - 1);
    }
}

// ================================================================= landing (0x147)

/// The landing's exit (`func_80800560_bstrexlarge`).
#[doc(alias = "func_80800560_bstrexlarge")]
pub fn landing_exit<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    leave_large_trex_session(world, player);
}

/// The landing's enter (`func_80800580_bstrexlarge`): the ground grace starts.
#[doc(alias = "func_80800580_bstrexlarge")]
pub fn landing_enter<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    enter_large_trex_session(world, player);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.yaw.set_bounded_speed(300.0, 3.5);
    start_ground_grace(&mut block.scratch);
}

/// The landing's update (`func_808005D4_bstrexlarge`): idle when the animation has stopped.
#[doc(alias = "func_808005D4_bstrexlarge")]
pub fn landing_update<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    step_ground_grace(&mut world.player_mut(player).scratch);
    update_large_trex_session(world, player);
    if world.player(player).animation.is_stopped() {
        next = PlayerStateId::TREX_LARGE_IDLE;
    }
    let next = stand_next_state(world, player, TrexSize::Large, next);
    world.set_state(player, next);
}

/// The landing's row of the state table (`bstrexlarge_entrypoint_0`).
#[doc(alias = "bstrexlarge_entrypoint_0")]
pub fn landing_hook<W: TrexLargeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        landing_exit,
        landing_enter,
        landing_update,
        answer_interrupt_hook,
    )
}

// ================================================================== death (0x148)

/// The death's exit (`func_80800834_bstrexlarge`): the family's session only.
#[doc(alias = "func_80800834_bstrexlarge")]
pub fn death_exit<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    leave_large_trex_session(world, player);
}

/// The death's enter (`func_80800854_bstrexlarge`).
#[doc(alias = "func_80800854_bstrexlarge")]
pub fn death_enter<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    enter_large_trex_session(world, player);
}

/// The death's update (`func_80800874_bstrexlarge`).
#[doc(alias = "func_80800874_bstrexlarge")]
pub fn death_update<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    update_large_trex_session(world, player);
}

/// The death's row of the state table (`bstrexlarge_entrypoint_4`).
#[doc(alias = "bstrexlarge_entrypoint_4")]
pub fn death_hook<W: TrexLargeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        death_exit,
        death_enter,
        death_update,
        death_interrupt_hook,
    )
}

// ================================================================== drone (0x149)

/// The drone's exit (`func_808008A8_bstrexlarge`).
#[doc(alias = "func_808008A8_bstrexlarge")]
pub fn drone_exit<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    leave_large_trex_session(world, player);
    world.drone_exit(player);
}

/// The drone's enter (`func_808008D0_bstrexlarge`).
#[doc(alias = "func_808008D0_bstrexlarge")]
pub fn drone_enter<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    enter_large_trex_session(world, player);
    world.drone_enter(player);
}

/// The drone's update (`func_808008F8_bstrexlarge`).
#[doc(alias = "func_808008F8_bstrexlarge")]
pub fn drone_update<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
    update_large_trex_session(world, player);
}

/// The drone's row of the state table (`bstrexlarge_entrypoint_5`).
#[doc(alias = "bstrexlarge_entrypoint_5")]
pub fn drone_hook<W: TrexLargeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit,
        drone_enter,
        drone_update,
        drone_answer_hook,
    )
}

// =================================================================== fall (0x14A)

/// The fall's exit (`func_80800A00_bstrexlarge`).
#[doc(alias = "func_80800A00_bstrexlarge")]
pub fn fall_exit<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    leave_large_trex_session(world, player);
}

/// The fall's enter (`func_80800A20_bstrexlarge`): the phase starts at the falling.
#[doc(alias = "func_80800A20_bstrexlarge")]
pub fn fall_enter<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    enter_large_trex_session(world, player);
    set_fall_phase(world, player, TrexFallPhase::Falling);
}

/// The fall's update (`func_80800A50_bstrexlarge`): the landing is awaited; once the player
/// stands or has fallen long enough the footsteps settle and the landing state follows.
#[doc(alias = "func_80800A50_bstrexlarge")]
pub fn fall_update<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_large_trex_session(world, player);
    apply_stick_speed(world, player, TrexSize::Large);
    match TrexFallPhase::of(phase(&world.player(player).scratch)) {
        Some(TrexFallPhase::Falling) => {
            if world.about_to_land(player, 0x82) {
                set_fall_phase(world, player, TrexFallPhase::Landing);
            }
        }
        Some(TrexFallPhase::Landing) => {
            count_fall_frames(world, player);
            if world.player(player).is_stable() || fell_long_enough(&world.player(player).scratch) {
                world.settle_steps(player);
                world.player_mut(player).physics.set_target_speed(0.0);
                next = PlayerStateId::TREX_LARGE_LANDING;
            }
        }
        Some(TrexFallPhase::Ended) | None => {}
    }
    world.set_state(player, next);
}

/// The fall's row of the state table (`bstrexlarge_entrypoint_6`).
#[doc(alias = "bstrexlarge_entrypoint_6")]
pub fn fall_hook<W: TrexLargeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        fall_exit,
        fall_enter,
        fall_update,
        answer_interrupt_hook,
    )
}

// ============================================================== the roar's reach

/// Whether the roar reaches a point (`bstrexlarge_entrypoint_7`).
#[doc(alias = "bstrexlarge_entrypoint_7")]
pub fn roar_reaches<W: TrexBounds>(world: &mut W, player: PlayerSlot, target: &Vec3) -> bool {
    super::roar_reaches(world, player, target, &REACH)
}

// =================================================================== jump (0x14B)

/// The jump's exit (`func_80800DAC_bstrexlarge`): the gravity goes back, then the session is
/// left.
#[doc(alias = "func_80800DAC_bstrexlarge")]
pub fn jump_exit<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    set_jump_phase(world, player, TrexJumpPhase::Ended, &JUMP);
    leave_large_trex_session(world, player);
}

/// The jump's enter (`func_80800DD8_bstrexlarge`): the phase starts at the rising.
#[doc(alias = "func_80800DD8_bstrexlarge")]
pub fn jump_enter<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    enter_large_trex_session(world, player);
    set_jump_phase(world, player, TrexJumpPhase::Rising, &JUMP);
}

/// The jump's update (`func_80800E08_bstrexlarge`): the button's release cuts the rise short;
/// the landing is awaited, then the landing state.
#[doc(alias = "func_80800E08_bstrexlarge")]
pub fn jump_update<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_large_trex_session(world, player);
    let velocity = world.player(player).physics.velocity();
    if world.button_released(player, JUMP_BUTTON) && velocity.y > 0.0 {
        world.reset_gravity(player);
    }
    match TrexJumpPhase::of(phase(&world.player(player).scratch)) {
        Some(TrexJumpPhase::Rising) => {
            apply_stick_speed(world, player, TrexSize::Large);
            if world.about_to_land(player, 0x82) {
                set_jump_phase(world, player, TrexJumpPhase::Landing, &JUMP);
            }
        }
        Some(TrexJumpPhase::Landing) => {
            apply_stick_speed(world, player, TrexSize::Large);
            count_fall_frames(world, player);
            if world.player(player).is_stable() || fell_long_enough(&world.player(player).scratch) {
                world.settle_steps(player);
                world.player_mut(player).physics.set_target_speed(0.0);
                next = PlayerStateId::TREX_LARGE_LANDING;
            }
        }
        Some(TrexJumpPhase::Ended) | None => {}
    }
    world.set_state(player, next);
}

/// The jump's row of the state table (`bstrexlarge_entrypoint_8`).
#[doc(alias = "bstrexlarge_entrypoint_8")]
pub fn jump_hook<W: TrexLargeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        jump_exit,
        jump_enter,
        jump_update,
        answer_interrupt_hook,
    )
}

// ================================================================= flinch (0x14C)

/// The flinch's exit (`func_80800F2C_bstrexlarge`): the family's session only.
#[doc(alias = "func_80800F2C_bstrexlarge")]
pub fn flinch_exit<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    leave_large_trex_session(world, player);
}

/// The flinch's enter (`func_80800F4C_bstrexlarge`).
#[doc(alias = "func_80800F4C_bstrexlarge")]
pub fn flinch_enter<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    enter_large_trex_session(world, player);
}

/// The flinch's update (`func_80800F6C_bstrexlarge`).
#[doc(alias = "func_80800F6C_bstrexlarge")]
pub fn flinch_update<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    update_large_trex_session(world, player);
}

/// The flinch's row of the state table (`bstrexlarge_entrypoint_9`).
#[doc(alias = "bstrexlarge_entrypoint_9")]
pub fn flinch_hook<W: TrexLargeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        flinch_exit,
        flinch_enter,
        flinch_update,
        answer_interrupt_hook,
    )
}

// ============================================================== knockback (0x14D)

/// The knockback's exit (`func_80800FA0_bstrexlarge`).
#[doc(alias = "func_80800FA0_bstrexlarge")]
pub fn knockback_exit<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    leave_large_trex_session(world, player);
}

/// The knockback's enter (`func_80800FC8_bstrexlarge`): the knockback's second mode.
#[doc(alias = "func_80800FC8_bstrexlarge")]
pub fn knockback_enter<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    enter_large_trex_session(world, player);
    world.start_knockback(player, 2);
    world.play_knockback_animation(player, KNOCKBACK_ANIMATION, KNOCKBACK_RANGE_END);
}

/// The knockback's update (`func_80801008_bstrexlarge`): idle at the end.
#[doc(alias = "func_80801008_bstrexlarge")]
pub fn knockback_update<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_large_trex_session(world, player);
    if world.knockback_done(player) {
        next = PlayerStateId::TREX_LARGE_IDLE;
    }
    world.set_state(player, next);
}

/// The knockback's row of the state table (`bstrexlarge_entrypoint_10`).
#[doc(alias = "bstrexlarge_entrypoint_10")]
pub fn knockback_hook<W: TrexLargeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        knockback_exit,
        knockback_enter,
        knockback_update,
        answer_interrupt_hook,
    )
}

// =================================================================== rest (0x14E)

/// The rest's exit (`func_80801060_bstrexlarge`).
#[doc(alias = "func_80801060_bstrexlarge")]
pub fn rest_exit<W: TrexLargeBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_large_trex_session(world, player);
}

/// The rest's enter (`func_80801088_bstrexlarge`).
#[doc(alias = "func_80801088_bstrexlarge")]
pub fn rest_enter<W: TrexLargeBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_large_trex_session(world, player);
    enter_rest(world, player);
}

/// The rest's update (`func_808010B0_bstrexlarge`): the state the rest goes on to when it is over.
#[doc(alias = "func_808010B0_bstrexlarge")]
pub fn rest_update<W: TrexLargeBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if update_rest(world, player) {
        next = state_after_rest(world, player);
    }
    update_large_trex_session(world, player);
    TrexServices::set_state(world, player, next);
}

/// The rest's row of the state table (`bstrexlarge_entrypoint_11`).
#[doc(alias = "bstrexlarge_entrypoint_11")]
pub fn rest_hook<W: TrexLargeBounds + RestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        rest_exit,
        rest_enter,
        rest_update,
        answer_interrupt_hook,
    )
}

// =================================================================== roar (0x14F)

/// Starts the roar's shake (`func_80801110_bstrexlarge`): the camera shakes at the player, the
/// roar's voice sounds, the third hit sphere grows round the head and the pad rumbles.
#[doc(alias = "func_80801110_bstrexlarge")]
pub fn start_roar_shake<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    let position = world.player(player).position.get();
    let shake = world.start_shake_at(ShakeAxis::UP, 30.0, 1.0, &position);
    world.player_mut(player).scratch.words[ROAR_SHAKE] = shake.0 as u32;
    world.play_voice_with_volume(player, 0x56C, 1.0, 0x7FFF);
    let spheres = &mut world.player_mut(player).hit_spheres;
    spheres.set_bone(2, 1);
    spheres.set_radius(2, 600.0);
    world.rumble(
        player,
        RumbleRequest::Fading {
            start: 1.0,
            end: 1.0,
            duration: 5.0,
        },
    );
}

/// Ends the roar's shake (`func_808011A8_bstrexlarge`): a shake that was started decays, the
/// third hit sphere shrinks to nothing and the rumble is forced down.
#[doc(alias = "func_808011A8_bstrexlarge")]
pub fn end_roar_shake<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    let shake = world.player(player).scratch.words[ROAR_SHAKE];
    if shake != u32::MAX {
        world.set_shake_decay(ShakeRef(shake as i32), 0.86);
    }
    world.player_mut(player).hit_spheres.set_radius(2, 0.0);
    world.rumble(
        player,
        RumbleRequest::Forced {
            start: 1.0,
            end: 0.1,
            duration: 0.5,
        },
    );
}

/// Finishes the roar (`func_80801208_bstrexlarge`): the shake ends and the head comes up.
#[doc(alias = "func_80801208_bstrexlarge")]
pub fn finish_roar<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    end_roar_shake(world, player);
    world.player_mut(player).scratch.set_byte(LOOKS_DOWN, 0);
}

/// Prepares the roar (`func_80801230_bstrexlarge`): no shake yet; the head is lowered when the
/// guard window is open.
#[doc(alias = "func_80801230_bstrexlarge")]
pub fn prepare_roar(scratch: &mut StateScratch) {
    scratch.words[ROAR_SHAKE] = u32::MAX;
    let window = scratch.byte(GUARD_WINDOW);
    scratch.set_byte(LOOKS_DOWN, window);
}

/// The roar's exit (`func_80801244_bstrexlarge`).
#[doc(alias = "func_80801244_bstrexlarge")]
pub fn roar_exit<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    leave_large_trex_session(world, player);
    finish_roar(world, player);
}

/// The roar's enter (`func_8080126C_bstrexlarge`).
#[doc(alias = "func_8080126C_bstrexlarge")]
pub fn roar_enter<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    enter_large_trex_session(world, player);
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
    prepare_roar(&mut block.scratch);
}

/// The model's list of bone overrides, which the roar's update writes through.
///
/// # Panics
///
/// "large T-Rex roar: the model has no bone overrides" for a model without a list, where the
/// original writes through a null pointer (glitch candidate).
fn bone_overrides_of<W: TrexLargeServices>(world: &mut W, player: PlayerSlot) -> BoneOverridesRef {
    world
        .bone_overrides(player)
        .expect("large T-Rex roar: the model has no bone overrides")
}

/// The roar's update (`func_808012EC_bstrexlarge`): while the head is lowered the head and the
/// neck bend down; in a cutscene the turn mode 8 becomes 2; the props near are told of the roar
/// while the animation is in its middle; the marks start and end the shake; idle at the end.
///
/// # Panics
///
/// "large T-Rex roar: the model has no bone overrides" when the head is lowered and the model
/// has no list of bone overrides, where the original writes through a null pointer (glitch
/// candidate).
#[doc(alias = "func_808012EC_bstrexlarge")]
pub fn roar_update<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let timer = world.player(player).animation.timer();
    update_large_trex_session(world, player);
    if world.player(player).scratch.byte(LOOKS_DOWN) != 0 {
        let overrides = bone_overrides_of(world, player);
        world.set_bone_override_weight(overrides, 1.0);
        let angle = remap_clamped(timer, 0.75, 1.0, -25.0, 0.0);
        world.rotate_bone(overrides, 1, 1.0, Vec3::new(angle, 0.0, 0.0));
        world.rotate_bone(overrides, 0x12, 1.0, Vec3::new(angle, 0.0, 0.0));
    }
    if world.in_cutscene() && world.player(player).turn_control.mode() == TurnMode(8) {
        world.player_mut(player).turn_control.set_mode(TurnMode(2));
    }
    if (0.3..=0.7).contains(&timer) {
        let block = world.player(player);
        let position = block.position.get();
        let slot = block.slot.0;
        world.send_message_around(&position, Message::LARGE_ROAR, slot);
    }
    if world.player(player).animation.is_at(0.13) {
        start_roar_shake(world, player);
    }
    if world.player(player).animation.is_at(0.9) {
        end_roar_shake(world, player);
    }
    if world.player(player).animation.is_stopped() {
        next = PlayerStateId::TREX_LARGE_IDLE;
    }
    world.set_state(player, next);
}

/// The roar's row of the state table (`bstrexlarge_entrypoint_12`).
#[doc(alias = "bstrexlarge_entrypoint_12")]
pub fn roar_hook<W: TrexLargeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, roar_exit, roar_enter, roar_update, roar_interrupt)
}

// =================================================================== run (0x150)

/// The run's exit (`func_808014A4_bstrexlarge`).
#[doc(alias = "func_808014A4_bstrexlarge")]
pub fn run_exit<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    leave_large_trex_session(world, player);
}

/// The run's enter (`func_808014C4_bstrexlarge`): the stride starts and so does the ground grace.
#[doc(alias = "func_808014C4_bstrexlarge")]
pub fn run_enter<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    enter_large_trex_session(world, player);
    start_stride(world, player, &RUN);
    start_ground_grace(&mut world.player_mut(player).scratch);
}

/// The run's update (`func_80801574_bstrexlarge`): the footsteps at two frames, then the state
/// the stick asks for.
#[doc(alias = "func_80801574_bstrexlarge")]
pub fn run_update<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    step_ground_grace(&mut world.player_mut(player).scratch);
    update_large_trex_session(world, player);
    apply_stick_speed(world, player, TrexSize::Large);
    world.step_variant_at_frame(player, 0.5702, 3);
    world.step_variant_at_frame(player, 0.0702, 4);
    let next = move_next_state(world, player, TrexSize::Large, PlayerStateId::NONE);
    world.set_state(player, next);
}

/// The run's row of the state table (`bstrexlarge_entrypoint_13`).
#[doc(alias = "bstrexlarge_entrypoint_13")]
pub fn run_hook<W: TrexLargeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        run_exit,
        run_enter,
        run_update,
        answer_interrupt_hook,
    )
}

// =================================================================== idle (0x151)

/// The idle's exit (`func_80801604_bstrexlarge`): the blink sequence stops, the eyes open.
#[doc(alias = "func_80801604_bstrexlarge")]
pub fn idle_exit<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    world.stop_sequence(player);
    world.open_eyes(player);
    leave_large_trex_session(world, player);
}

/// The idle's enter (`func_80801634_bstrexlarge`): the idle's animation loops and the ground
/// grace starts.
#[doc(alias = "func_80801634_bstrexlarge")]
pub fn idle_enter<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    enter_large_trex_session(world, player);
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, 0x1D2, 8.5);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(3),
        TurnMode(2),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.yaw.set_bounded_speed(300.0, 3.5);
    block.physics.set_target_speed(0.0);
    world.start_idle_sequence(player);
    start_ground_grace(&mut world.player_mut(player).scratch);
}

/// The idle's update (`func_808016B4_bstrexlarge`): the four sound cues, then the state the
/// stick or a button asks for.
#[doc(alias = "func_808016B4_bstrexlarge")]
pub fn idle_update<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    step_ground_grace(&mut world.player_mut(player).scratch);
    update_large_trex_session(world, player);
    play_idle_cues(world, player, &IDLE_CUES);
    apply_stick_speed(world, player, TrexSize::Large);
    let next = stand_next_state(world, player, TrexSize::Large, PlayerStateId::NONE);
    world.set_state(player, next);
}

/// The idle's row of the state table (`bstrexlarge_entrypoint_14`).
#[doc(alias = "bstrexlarge_entrypoint_14")]
pub fn idle_hook<W: TrexLargeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        idle_exit,
        idle_enter,
        idle_update,
        answer_interrupt_hook,
    )
}

// =================================================================== walk (0x152)

/// The walk's exit (`func_808017DC_bstrexlarge`).
#[doc(alias = "func_808017DC_bstrexlarge")]
pub fn walk_exit<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    leave_large_trex_session(world, player);
}

/// The walk's enter (`func_808017FC_bstrexlarge`): the stride starts and so does the ground
/// grace.
#[doc(alias = "func_808017FC_bstrexlarge")]
pub fn walk_enter<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    enter_large_trex_session(world, player);
    start_stride(world, player, &WALK);
    start_ground_grace(&mut world.player_mut(player).scratch);
}

/// The walk's update (`func_808018AC_bstrexlarge`): the footsteps at two frames, then the state
/// the stick asks for.
#[doc(alias = "func_808018AC_bstrexlarge")]
pub fn walk_update<W: TrexLargeBounds>(world: &mut W, player: PlayerSlot) {
    step_ground_grace(&mut world.player_mut(player).scratch);
    update_large_trex_session(world, player);
    apply_stick_speed(world, player, TrexSize::Large);
    world.step_variant_at_frame(player, 0.8977, 3);
    world.step_variant_at_frame(player, 0.3977, 4);
    let next = move_next_state(world, player, TrexSize::Large, PlayerStateId::NONE);
    world.set_state(player, next);
}

/// The walk's row of the state table (`bstrexlarge_entrypoint_15`).
#[doc(alias = "bstrexlarge_entrypoint_15")]
pub fn walk_hook<W: TrexLargeBounds>(script: StateScript) -> Option<StateHook<W>> {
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
    fn the_ground_grace_is_five_frames_and_stops_at_zero() {
        let mut scratch = StateScratch::default();
        assert!(ground_grace_over(&scratch));
        start_ground_grace(&mut scratch);
        assert!(!ground_grace_over(&scratch));
        for _ in 0..5 {
            step_ground_grace(&mut scratch);
        }
        assert!(ground_grace_over(&scratch));
        step_ground_grace(&mut scratch);
        assert_eq!(scratch.words[3], 0);
    }

    #[test]
    fn a_negative_grace_is_neither_over_nor_counted() {
        let mut scratch = StateScratch::default();
        scratch.words[3] = u32::MAX;
        assert!(!ground_grace_over(&scratch));
        step_ground_grace(&mut scratch);
        assert_eq!(scratch.words[3], u32::MAX);
    }

    #[test]
    fn four_frames_of_falling_are_long_enough() {
        let mut scratch = StateScratch::default();
        scratch.words[2] = 3;
        assert!(!fell_long_enough(&scratch));
        scratch.words[2] = 4;
        assert!(fell_long_enough(&scratch));
        scratch.words[2] = u32::MAX;
        assert!(!fell_long_enough(&scratch));
    }

    #[test]
    fn the_roar_lowers_the_head_as_far_as_the_guard_window_was_open() {
        let mut scratch = StateScratch::default();
        scratch.set_byte(GUARD_WINDOW, 2);
        prepare_roar(&mut scratch);
        assert_eq!(scratch.words[1], u32::MAX);
        assert_eq!(scratch.byte(LOOKS_DOWN), 2);
    }

    #[test]
    fn a_fast_fall_frame_needs_every_condition_at_its_boundary() {
        let low = Vec3::new(0.0, 4.9, 0.0);
        assert!(is_fast_fall_frame(true, false, 69.9, &low, -100.1));
        assert!(!is_fast_fall_frame(false, false, 69.9, &low, -100.1));
        assert!(!is_fast_fall_frame(true, true, 69.9, &low, -100.1));
        assert!(!is_fast_fall_frame(true, false, 70.0, &low, -100.1));
        assert!(!is_fast_fall_frame(
            true,
            false,
            69.9,
            &Vec3::new(0.0, 5.0, 0.0),
            -100.1
        ));
        assert!(!is_fast_fall_frame(true, false, 69.9, &low, -100.0));
    }

    #[test]
    fn the_fall_count_rises_by_one_to_100() {
        assert_eq!(counted_fall_frames(0), 1);
        assert_eq!(counted_fall_frames(3), 4);
        assert_eq!(counted_fall_frames(98), 99);
        assert_eq!(counted_fall_frames(99), 100);
        assert_eq!(counted_fall_frames(100), 100);
        assert_eq!(counted_fall_frames(u32::MAX), 0);
    }

    #[test]
    fn the_roars_reach_is_the_originals() {
        assert_eq!(REACH.near_squared, 160000.0);
        assert_eq!(REACH.far_squared, 2250000.0);
    }

    #[test]
    fn the_hit_codes_are_the_eleven_ones() {
        assert_eq!(HIT_CODES.len(), 11);
        assert!(!HIT_CODES.contains(&InterruptId::CAVE_GUARD_PRESENT));
    }

    #[test]
    fn the_state_ids_of_the_large_form_follow_the_small_ones() {
        assert_eq!(PlayerStateId::TREX_LARGE_LANDING.0, 0x147);
        assert_eq!(PlayerStateId::TREX_LARGE_WALK.0, 0x152);
    }

    /// A world with only the model's list of bone overrides.
    struct Bones(Option<BoneOverridesRef>);

    impl TrexLargeServices for Bones {
        fn set_zoom_scales(&mut self, _: PlayerSlot, _: f32, _: f32) {}
        fn step_variant_at_frame(&mut self, _: PlayerSlot, _: f32, _: i8) {}
        fn settle_steps(&mut self, _: PlayerSlot) {}
        fn start_shake_at(&mut self, _: ShakeAxis, _: f32, _: f32, _: &Vec3) -> ShakeRef {
            ShakeRef(0)
        }
        fn set_shake_decay(&mut self, _: ShakeRef, _: f32) {}
        fn bone_overrides(&mut self, _: PlayerSlot) -> Option<BoneOverridesRef> {
            self.0
        }
        fn set_bone_override_weight(&mut self, _: BoneOverridesRef, _: f32) {}
        fn rotate_bone(&mut self, _: BoneOverridesRef, _: u8, _: f32, _: Vec3) {}
    }

    #[test]
    fn the_roar_writes_through_the_models_list() {
        let mut world = Bones(Some(BoneOverridesRef(7)));
        assert_eq!(
            bone_overrides_of(&mut world, PlayerSlot(0)),
            BoneOverridesRef(7)
        );
    }

    #[test]
    #[should_panic(expected = "the model has no bone overrides")]
    fn a_model_without_a_list_stops_the_roar() {
        bone_overrides_of(&mut Bones(None), PlayerSlot(0));
    }

    #[test]
    fn the_message_is_0x1b() {
        assert_eq!(Message::LARGE_ROAR.0, 0x1B);
    }
}
