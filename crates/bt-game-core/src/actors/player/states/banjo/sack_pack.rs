//! `actors::player::states::banjo::sack_pack` (TU `bs/ban/sack.c`): Banjo alone inside his backpack
//! (state class 18): getting in (0x163), standing (0x165), hopping (0x166), floating in water
//! (0x167), the jump (0x169), getting out (0x164), the two knockbacks with the model's spin (0x7D,
//! 0x7E) and the pack's wrappers of the drone (0x6E) and the rest (0x80).
//!
//! The session of a state of the class: the first state to start it pushes the stick's zones and
//! the water's depths and hides the pack ([`enter_sack_pack_session`]); the last to leave undoes it
//! ([`leave_sack_pack_session`]). The interrupts 0x7F and 0x80 lock and unlock getting out; 0xC is
//! ignored.
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; every hook takes the world and the
//!   slot. The bound is [`SackPackBounds`]: Kazooie's moves' bound ([`KazooieMovesBounds`]) plus the
//!   narrow trait [`SackPackServices`], one method per original callee the others do not have. The
//!   player's own blocks (animation, physics, yaw, turn control, pitch, roll, stick, step timers,
//!   scratch) are used directly.
//! - The scratch (the four words at +0x15C) is read through byte and float views: byte 0 is the
//!   step of the jump, the hop and the spin ([`SackAirStep`], [`SackSpinStep`]), byte 1 "floating",
//!   byte 2 "inside" (getting in), byte 3 "getting out is locked"; float 0 is the hop's landing
//!   speed and the spin's last rate, float 1 and 2 the spin's start and end yaw.
//! - The state ids and the interrupt codes the module hands over to or matches are its own
//!   [`ids`] (4c-3 declares none of them yet; plan N2, N3).
//! - Thirteen calls of the C have no argument (K&R: `baphysics_reset_terminal_velocity()`,
//!   `baphysics_reset_gravity()`, `func_80800400`, `func_80800A78`, the session's, the drone's and
//!   the rest's): the register still holds the player (asm checked), so the port passes it
//!   (category D).
//! - Matching artefacts carry no behaviour and are not ported: the copy `arg | 0` of the session's
//!   leave, the pointer step of the jump's enter (it clears bytes 0 and 1, which the port does
//!   directly), the unused result of `func_80801178` and its first store (the spin's step is
//!   written at the end of `func_8080101C`), the copies into locals.
//! - `func_80800084` is `func_80800000` with the jump allowed: one function, [`sack_button_state`].
//!   `func_8080143C` and `func_808014B4` equal `func_80801318` and `func_80801390`: one function
//!   each ([`sack_pack_ow_exit`], [`sack_pack_ow_update`]).
//! - Getting in starts the session at 0.5145 of its animation, not on entering; its exit starts it
//!   first when it was not started, so the leave always pairs ([`sack_pack_enter_exit`]).
//! - The terminal velocity the floating sets is a bit pattern in an integer register of the C (the
//!   O32 slot of a float argument): the float it names.
//! - Two draws of the random source (the jump's and the hop's sound pitch in [0.96, 1.04)), each at
//!   step 1.
//! - The state tables (`D_80801E10_bsbansack` to `D_80801EA0_bsbansack`) are the ten getters
//!   `sack_pack_*_hook`; no stop point.

use crate::actors::player::collision::CollisionMode;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::states::kazooie::KazooieServices;
use crate::actors::player::states::kazooie::die::{KazooieMovesBounds, KazooieMovesServices};
use crate::actors::player::states::kazooie::{
    hook_of, kazooie_drone_interrupt, kazooie_interrupt, pressed, released,
};
use crate::actors::player::states::rest::{RestBounds, enter_rest, leave_rest, update_rest};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerIntentId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    PlayersState, StateClass, StateHook, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_core::math::angle::signed_angle_difference;
use bt_core::math::scalar::{lerp, remap_clamped};
use bt_core::math::trig::sin_degrees;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The states the module sets, hands over to or tests, and the interrupts it matches (the numbers
/// are the original's).
pub mod ids {
    use crate::actors::player::{InterruptId, PlayerStateId};

    /// 0x01: the state getting out ends in and a slip asks for.
    pub const SLIDE: PlayerStateId = PlayerStateId(0x01);
    /// 0x04: the walk getting out goes on in when the stick asks.
    pub const WALK: PlayerStateId = PlayerStateId(0x04);
    /// 0x3D: the fall's damage.
    pub const FALL_DAMAGE: PlayerStateId = PlayerStateId(0x3D);
    /// 0x4C: the water.
    pub const WATER: PlayerStateId = PlayerStateId(0x4C);
    /// 0x6E: the drone's wrapper.
    pub const SACK_PACK_DRONE: PlayerStateId = PlayerStateId(0x6E);
    /// 0x7D: the light knockback.
    pub const SACK_PACK_OW: PlayerStateId = PlayerStateId(0x7D);
    /// 0x7E: the heavy knockback.
    pub const SACK_PACK_OW_HEAVY: PlayerStateId = PlayerStateId(0x7E);
    /// 0x80: the rest's wrapper.
    pub const SACK_PACK_REST: PlayerStateId = PlayerStateId(0x80);
    /// 0x163: getting in.
    pub const SACK_PACK_ENTER: PlayerStateId = PlayerStateId(0x163);
    /// 0x164: getting out.
    pub const SACK_PACK_LEAVE: PlayerStateId = PlayerStateId(0x164);
    /// 0x165: standing.
    pub const SACK_PACK_IDLE: PlayerStateId = PlayerStateId(0x165);
    /// 0x166: hopping.
    pub const SACK_PACK_HOP: PlayerStateId = PlayerStateId(0x166);
    /// 0x167: floating in water.
    pub const SACK_PACK_FLOAT: PlayerStateId = PlayerStateId(0x167);
    /// 0x169: the jump.
    pub const SACK_PACK_JUMP: PlayerStateId = PlayerStateId(0x169);

    /// 0x7F: getting out is locked.
    pub const LOCK_SACK_EXIT: InterruptId = InterruptId(0x7F);
    /// 0x80: getting out is unlocked.
    pub const UNLOCK_SACK_EXIT: InterruptId = InterruptId(0x80);
    /// 0x0C: an interrupt the pack ignores.
    pub const IGNORED: InterruptId = InterruptId(0x0C);
}
use ids::{
    FALL_DAMAGE, IGNORED, LOCK_SACK_EXIT, SACK_PACK_FLOAT, SACK_PACK_HOP, SACK_PACK_IDLE,
    SACK_PACK_JUMP, SACK_PACK_LEAVE, SLIDE, UNLOCK_SACK_EXIT, WALK, WATER,
};

/// Step timer 0: the spin's.
const SPIN_TIMER: StepTimerId = StepTimerId(0);
/// Intent 2 (`bainput_enable`'s second argument): the one getting in switches off.
const ENTER_INTENT: PlayerIntentId = PlayerIntentId(2);
/// The class of the pack's states (the original's 0x12).
const PACK_CLASS: StateClass = StateClass::SACK_PACK;

/// Scratch byte 0 (+0x15C): the step.
const STEP: usize = 0;
/// Scratch byte 1 (+0x15D): floating.
const FLOATING: usize = 1;
/// Scratch byte 2 (+0x15E): inside.
const INSIDE: usize = 2;
/// Scratch byte 3 (+0x15F): getting out is locked.
const EXIT_LOCKED: usize = 3;
/// Scratch float 0 (+0x16C): the hop's landing speed, the spin's last rate.
const SPEED: usize = 0;
/// Scratch float 1 (+0x170): the spin's start yaw.
const SPIN_FROM: usize = 1;
/// Scratch float 2 (+0x174): the spin's end yaw.
const SPIN_TO: usize = 2;

/// T1. The steps of the jump and of the hop (byte 0; the setters' parameter, the byte stays raw).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SackAirStep {
    /// 0: leaving the state.
    Leave = 0,
    /// 1: the push-off.
    Lift = 1,
    /// 2: the rise.
    Rise = 2,
    /// 3: the fall.
    Fall = 3,
    /// 4: the landing.
    Land = 4,
}

impl SackAirStep {
    /// The step a scratch byte holds; `None` for a byte beyond the five (the original's `switch`
    /// has no arm for it).
    #[must_use]
    pub fn from_byte(byte: u8) -> Option<Self> {
        Some(match byte {
            0 => Self::Leave,
            1 => Self::Lift,
            2 => Self::Rise,
            3 => Self::Fall,
            4 => Self::Land,
            _ => return None,
        })
    }
}

/// T1. The steps of the knockbacks' spin (byte 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SackSpinStep {
    /// 0: leaving the state.
    Leave = 0,
    /// 1: the spin.
    Spin = 1,
    /// 2: settling to the end yaw.
    Settle = 2,
}

impl SackSpinStep {
    /// The step a scratch byte holds; `None` for a byte beyond the three.
    #[must_use]
    pub fn from_byte(byte: u8) -> Option<Self> {
        Some(match byte {
            0 => Self::Leave,
            1 => Self::Spin,
            2 => Self::Settle,
            _ => return None,
        })
    }
}

/// What the pack's states ask of other owners' code besides [`KazooieMovesBounds`]: one method per
/// original callee (the oracle stubs each at its address). A new narrow trait (note 12): the
/// concrete world forwards each method to its owner's function.
pub trait SackPackServices {
    /// `_babackpack_get_state`. The backpack's state.
    fn backpack_state(&mut self, player: PlayerSlot) -> i32;
    /// `_babackpack_set_state`. Sets the backpack's state.
    fn set_backpack_state(&mut self, player: PlayerSlot, state: i32);
    /// `func_800A0CD0`. Shows or hides the backpack's model.
    fn set_pack_shown(&mut self, player: PlayerSlot, shown: i32);
    /// `func_800A106C`. Saves the water's two depths and takes new ones.
    fn push_depths(&mut self, player: PlayerSlot, surface_offset: f32, float_depth: f32);
    /// `func_800A1040`. Restores the water's two depths.
    fn pop_depths(&mut self, player: PlayerSlot);
    /// `func_800961AC`. Sets the player's collision mode.
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: CollisionMode);
    /// `func_80096364`. The floor's height.
    fn floor_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_800964DC`. The water surface's height.
    fn water_height(&mut self, player: PlayerSlot) -> f32;
    /// `_babounce_entrypoint_10`. The knockback's landing check (the result is not used).
    fn knockback_landed(&mut self, player: PlayerSlot);
    /// `func_8009D7A4`. The next sound of the hop cycle at a random pitch.
    fn play_hop_cycle(&mut self, player: PlayerSlot, pitch_min: f32, pitch_max: f32);
    /// `func_800A2EEC`. A step of a kind.
    fn step(&mut self, player: PlayerSlot, kind: i8);
    /// `func_800A2FCC`. A step's variant of a kind.
    fn step_variant(&mut self, player: PlayerSlot, kind: i8);
    /// `func_8009DB04`. A sound at a pitch and a volume.
    fn play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_800DC178`. A random float between the bounds.
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_80092BE8`. The yaw the model is drawn at.
    fn drawn_yaw(&mut self, player: PlayerSlot) -> f32;
    /// `func_8009328C`. Sets the yaw the model is drawn at.
    fn set_drawn_yaw(&mut self, player: PlayerSlot, yaw: f32);
    /// `func_800931AC`. Chooses how the drawn yaw follows the player's.
    fn set_model_facing(&mut self, player: PlayerSlot, facing: i32);
    /// `func_8008E148`. Whether a slide is requested.
    fn slip_requested(&mut self, player: PlayerSlot) -> bool;
    /// `bainput_enable`. Switches an intent on or off.
    fn enable_intent(&mut self, player: PlayerSlot, intent: PlayerIntentId, on: bool);
}

/// The bound of the pack's functions.
pub trait SackPackBounds: KazooieMovesBounds + SackPackServices {}

impl<W> SackPackBounds for W where W: KazooieMovesBounds + SackPackServices {}

/// Whether the stick is out of its dead zone (`bastick_getZone` above 0).
fn stick_out<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).stick.zone() > StickZone::Dead
}

/// Plays an animation once with the smooth transition (`baanim_playForDuration_onceSmooth`).
fn play_once<W: SackPackBounds>(world: &mut W, player: PlayerSlot, animation: i32, duration: f32) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, animation, duration);
}

/// Plays an animation in a loop with the smooth transition (`baanim_playForDuration_loopSmooth`).
fn play_loop<W: SackPackBounds>(world: &mut W, player: PlayerSlot, animation: i32, duration: f32) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, animation, duration);
}

/// Sets the four modes the states share (`func_8009FFD8`).
fn modes<W: SackPackBounds>(world: &mut W, player: PlayerSlot, modes: (i32, i32, i32, i32)) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode(modes.0),
        YawUpdateMode(modes.1),
        TurnMode(modes.2),
        PlayerPhysicsMode(modes.3),
    );
}

/// Hides the pack and sets the backpack's state: the pair `func_800A0CD0(0)` and
/// `_babackpack_set_state(state)`.
fn hide_pack<W: SackPackBounds>(world: &mut W, player: PlayerSlot, state: i32) {
    world.set_pack_shown(player, 0);
    world.set_backpack_state(player, state);
}

/// Sets the pitch's and the roll's ideal to 0 (`func_8009BF5C(0)`, `baroll_setIdeal(0)`).
fn level_off<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
}

/// The target speed of the walk, 0 (`baphysics_set_target_horizontal_velocity(0)`).
fn stand_still<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).physics.set_target_speed(0.0);
}

/// Turns toward the stick when it is out of the centre (`bastick_distance`, then
/// `yaw_setIdeal(bastick_getAngleRelativeToBanjo)`).
fn steer_to_stick<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).stick.distance() != 0.0 {
        let angle = world.stick_angle_in_view(player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
}

/// Starts the jump animation (`anctrl_reset`, index 0x144, a subrange from 0, the duration, played
/// once).
fn start_jump_animation<W: SackPackBounds>(
    world: &mut W,
    player: PlayerSlot,
    subrange_end: f32,
    duration: f32,
) {
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(0x144);
    controller.set_subrange(0.0, subrange_end);
    controller.set_duration(duration);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
}

/// The state the buttons and the slide ask for (`func_80800000_bsbansack`, `func_80800084_bsbansack`
/// with the jump allowed): A starts the jump when it is allowed, a slip asks for the slide, Z let go
/// (unless getting out is locked) asks for getting out; the last that holds wins, else `next`.
#[doc(alias = "func_80800000_bsbansack")]
#[doc(alias = "func_80800084_bsbansack")]
pub fn sack_button_state<W: SackPackBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
    jump_allowed: bool,
) -> PlayerStateId {
    let mut next = next;
    if jump_allowed && pressed(world, player, ControllerButton::A) {
        next = SACK_PACK_JUMP;
    }
    if world.slip_requested(player) {
        next = SLIDE;
    }
    if world.player(player).scratch.byte(EXIT_LOCKED) == 0
        && released(world, player, ControllerButton::Z)
    {
        next = SACK_PACK_LEAVE;
    }
    next
}

/// The pack's interrupt dispatch (`func_80800100_bsbansack`): 0x7F locks getting out, 0x80 unlocks
/// it, 0xC is ignored, any other goes to the hook `otherwise`.
#[doc(alias = "func_80800100_bsbansack")]
pub fn sack_dispatch<W: SackPackBounds>(
    world: &mut W,
    player: PlayerSlot,
    otherwise: StateHook<W>,
) {
    match world.player(player).state.interrupt() {
        LOCK_SACK_EXIT => world.player_mut(player).scratch.set_byte(EXIT_LOCKED, 1),
        UNLOCK_SACK_EXIT => world.player_mut(player).scratch.set_byte(EXIT_LOCKED, 0),
        IGNORED => {}
        _ => otherwise(world, player),
    }
}

/// The interrupt hook most of the pack's states give (`func_80800168_bsbansack`): the default
/// answer for the other codes.
#[doc(alias = "func_80800168_bsbansack")]
pub fn sack_interrupt<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    sack_dispatch(world, player, kazooie_interrupt::<W>);
}

/// The drone's interrupt hook (`func_8080018C_bsbansack`): the drone's answer for the other codes.
#[doc(alias = "func_8080018C_bsbansack")]
pub fn sack_drone_interrupt<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    sack_dispatch(world, player, kazooie_drone_interrupt::<W>);
}

/// The knockbacks' interrupt hook (`func_808001B0_bsbansack`): the answer that defers the other
/// codes.
#[doc(alias = "func_808001B0_bsbansack")]
pub fn sack_interrupt_later<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    sack_dispatch(
        world,
        player,
        <W as KazooieMovesServices>::answer_interrupt_later,
    );
}

/// The speed the stick asks (`func_808001D4_bsbansack`): none in the dead zone, else the stick's
/// place in its zone between 100 and 500.
#[doc(alias = "func_808001D4_bsbansack")]
pub fn sack_walk_speed<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    let position = this.stick.zone_position();
    if this.stick.zone() == StickZone::Dead {
        this.physics.set_target_speed(0.0);
    } else {
        this.physics.set_target_speed(lerp(position, 100.0, 500.0));
    }
}

/// The end of a pack state (`func_80800238_bsbansack`): when the next state is a pack state, the
/// pack stays hidden and the backpack at 4; else the backpack goes to 1 (unless it is), the pack is
/// shown, and the stick's zones and the water's depths come back.
#[doc(alias = "func_80800238_bsbansack")]
pub fn leave_sack_pack_session<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world.player(player).state.next_is(table, PACK_CLASS) {
        if world.backpack_state(player) != 4 {
            hide_pack(world, player, 4);
        }
    } else {
        if world.backpack_state(player) != 1 {
            world.set_backpack_state(player, 1);
        }
        world.set_pack_shown(player, 1);
        world.player_mut(player).stick.pop_zones();
        world.pop_depths(player);
    }
}

/// The start of a pack state (`func_808002D4_bsbansack`): when the state before was not a pack
/// state, the pack is hidden, the backpack goes to 4, the stick's zones are pushed and narrowed,
/// the water's depths pushed (-10, 10), the walk stopped and getting out unlocked.
#[doc(alias = "func_808002D4_bsbansack")]
pub fn enter_sack_pack_session<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if !world.player(player).state.previous_is(table, PACK_CLASS) {
        hide_pack(world, player, 4);
        let this = world.player_mut(player);
        this.stick.push_zones();
        this.stick.set_zone_max(0, 0.12);
        this.stick.set_zone_max(1, 1.0);
        world.push_depths(player, -10.0, 10.0);
        stand_still(world, player);
        world.player_mut(player).scratch.set_byte(EXIT_LOCKED, 0);
    }
}

/// What the player does about the floor while it falls (`func_80800368_bsbansack`): near the floor
/// pitch and roll follow it at half, else both go upright.
#[doc(alias = "func_80800368_bsbansack")]
pub fn settle_on_landing<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    if world.about_to_land(player, 30) {
        world.align_to_floor_scaled(player, false, 0.5);
    } else {
        level_off(world, player);
    }
}

/// Floating's physics (`func_808003C0_bsbansack`): the gravity 100, the terminal velocity the C
/// passes as a bit pattern, collision mode 3.
#[doc(alias = "func_808003C0_bsbansack")]
pub fn set_float_physics<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    let physics = &mut world.player_mut(player).physics;
    physics.set_gravity(100.0);
    physics.set_terminal_velocity(f32::from_bits(0x4305_547B));
    world.set_collision_mode(player, CollisionMode::SWEEP_IN_WATER);
}

/// Floating's physics undone (`func_80800400_bsbansack`): the terminal velocity and the gravity back
/// to their defaults, collision mode 1.
#[doc(alias = "func_80800400_bsbansack")]
pub fn reset_float_physics<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_terminal_velocity(player);
    world.reset_gravity(player);
    world.set_collision_mode(player, CollisionMode::SWEEP);
}

/// Starts floating once (`func_80800A14_bsbansack`): the vertical velocity stops when it was
/// falling, and the floating's physics are set.
#[doc(alias = "func_80800A14_bsbansack")]
pub fn start_floating<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).scratch.byte(FLOATING) == 0 {
        world.player_mut(player).scratch.set_byte(FLOATING, 1);
        if world.player(player).physics.vertical_velocity() < 0.0 {
            world.player_mut(player).physics.set_vertical_velocity(0.0);
        }
        set_float_physics(world, player);
    }
}

/// Stops floating (`func_80800A78_bsbansack`): the physics are reset when it was on.
#[doc(alias = "func_80800A78_bsbansack")]
pub fn stop_floating<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).scratch.byte(FLOATING) != 0 {
        world.player_mut(player).scratch.set_byte(FLOATING, 0);
        reset_float_physics(world, player);
    }
}

/// Whether the player sinks in water (`func_80800AA4_bsbansack`): in water with a falling vertical
/// velocity.
#[doc(alias = "func_80800AA4_bsbansack")]
pub fn sinking_in_water<W: SackPackBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.in_water(player) && world.player(player).physics.vertical_velocity() < 0.0
}

/// The floating state's exit hook (`func_80800434_bsbansack`): the floating's physics undone, then
/// the session's end.
#[doc(alias = "func_80800434_bsbansack")]
pub fn sack_pack_float_exit<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    reset_float_physics(world, player);
    leave_sack_pack_session(world, player);
}

/// The floating state's enter hook (`func_8080045C_bsbansack`): the session, the float animation,
/// the modes and the floating's physics.
#[doc(alias = "func_8080045C_bsbansack")]
pub fn sack_pack_float_enter<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_sack_pack_session(world, player);
    play_loop(world, player, 0x28B, 1.5);
    modes(world, player, (1, 1, 1, 2));
    set_float_physics(world, player);
}

/// The floating state's update hook (`func_808004B0_bsbansack`): the hop when the stick asks, and
/// the buttons.
#[doc(alias = "func_808004B0_bsbansack")]
pub fn sack_pack_float_update<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if stick_out(world, player) {
        next = SACK_PACK_HOP;
    }
    let next = sack_button_state(world, player, next, true);
    world.set_state(player, next);
}

/// The floating state's table (`D_80801E10_bsbansack`, `bsbansack_entrypoint_0`).
#[doc(alias = "bsbansack_entrypoint_0")]
#[must_use]
pub fn sack_pack_float_hook<W: SackPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        sack_pack_float_exit::<W>,
        sack_pack_float_enter::<W>,
        sack_pack_float_update::<W>,
        sack_interrupt::<W>,
    )
}

/// Getting in's exit hook (`func_80800508_bsbansack`): the session is started first when the
/// animation did not reach its start, then ended.
#[doc(alias = "func_80800508_bsbansack")]
pub fn sack_pack_enter_exit<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).scratch.byte(INSIDE) == 0 {
        enter_sack_pack_session(world, player);
    }
    leave_sack_pack_session(world, player);
}

/// Getting in's enter hook (`func_80800540_bsbansack`): not inside yet, the animation, the modes,
/// the walk stopped, a voice, and intent 2 off.
#[doc(alias = "func_80800540_bsbansack")]
pub fn sack_pack_enter_enter<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).scratch.set_byte(INSIDE, 0);
    play_once(world, player, 0x143, 2.0);
    modes(world, player, (1, 1, 3, 2));
    stand_still(world, player);
    world.play_voice(player, 0x583, 1.0);
    world.enable_intent(player, ENTER_INTENT, false);
}

/// Getting in's update hook (`func_808005BC_bsbansack`): intent 2 on; the sounds and the footsteps
/// along the animation; the pack hidden at 0.123; inside, with the session started, at 0.5145; the
/// stand when the animation stops.
#[doc(alias = "func_808005BC_bsbansack")]
pub fn sack_pack_enter_update<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.enable_intent(player, ENTER_INTENT, true);
    if world.player(player).animation.is_at(0.19) {
        world.play_voice(player, 0x57C, 1.0);
    }
    if world.player(player).animation.is_at(0.2) {
        world.play_sound_plain(player, 0x3FF, 0.9);
    }
    if world.player(player).animation.is_at(0.48) {
        world.refresh_footsteps(player);
    }
    if world.player(player).animation.is_at(0.52) {
        world.play_voice(player, 0x584, 1.0);
    }
    if world.player(player).animation.is_at(0.123) {
        hide_pack(world, player, 2);
    }
    if world.player(player).animation.is_at(0.5145) {
        world.player_mut(player).scratch.set_byte(INSIDE, 1);
        enter_sack_pack_session(world, player);
    }
    if world.player(player).animation.is_stopped() {
        next = SACK_PACK_IDLE;
    }
    world.set_state(player, next);
}

/// Getting in's table (`D_80801E20_bsbansack`, `bsbansack_entrypoint_1`).
#[doc(alias = "bsbansack_entrypoint_1")]
#[must_use]
pub fn sack_pack_enter_hook<W: SackPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        sack_pack_enter_exit::<W>,
        sack_pack_enter_enter::<W>,
        sack_pack_enter_update::<W>,
        sack_interrupt::<W>,
    )
}

/// Getting out's interrupt hook (`func_80800710_bsbansack`): 0xC is answered by the default once
/// the animation is past 0.42; every other code by the pack's dispatch.
#[doc(alias = "func_80800710_bsbansack")]
pub fn sack_pack_leave_interrupt<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == IGNORED {
        if world.player(player).animation.timer() > 0.42 {
            world.answer_interrupt(player);
        }
    } else {
        sack_interrupt(world, player);
    }
}

/// Getting out's exit hook (`func_8080077C_bsbansack`): the gravity back, then the session's end.
#[doc(alias = "func_8080077C_bsbansack")]
pub fn sack_pack_leave_exit<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    leave_sack_pack_session(world, player);
}

/// Getting out's enter hook (`func_808007A4_bsbansack`): the session, the animation, the modes, the
/// gravity -800 and the push up.
#[doc(alias = "func_808007A4_bsbansack")]
pub fn sack_pack_leave_enter<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_sack_pack_session(world, player);
    play_once(world, player, 0x28A, 1.0);
    modes(world, player, (1, 1, 3, 6));
    let physics = &mut world.player_mut(player).physics;
    physics.set_gravity(-800.0);
    physics.set_vertical_velocity(300.0);
}

/// Getting out's update hook (`func_80800810_bsbansack`): the sounds and the footsteps along the
/// animation; the stick's speed before 0.515, none after; the pack shown at 0.7307; stopped, the
/// stand; past 0.8 with the stick, the walk; past 0.95 in water deeper than 80, the water.
#[doc(alias = "func_80800810_bsbansack")]
pub fn sack_pack_leave_update<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.2) {
        world.play_voice(player, 0x583, 1.1);
    }
    if world.player(player).animation.is_at(0.2) {
        world.play_sound_plain(player, 0x3FF, 0.9);
    }
    if world.player(player).animation.is_at(0.73) {
        world.refresh_footsteps(player);
    }
    if world.player(player).animation.is_at(0.77) {
        world.play_voice(player, 0x584, 1.1);
    }
    if world.player(player).animation.timer() < 0.515 {
        sack_walk_speed(world, player);
    } else {
        stand_still(world, player);
    }
    if world.player(player).animation.is_at(0.7307) {
        world.set_backpack_state(player, 1);
        world.set_pack_shown(player, 1);
    }
    if world.player(player).animation.is_stopped() {
        next = SLIDE;
    }
    if world.player(player).animation.timer() > 0.8 && stick_out(world, player) {
        next = WALK;
    }
    if world.player(player).animation.timer() > 0.95 && world.in_water(player) {
        let surface = world.water_height(player);
        let floor = world.floor_height(player);
        if surface - floor > 80.0 {
            next = WATER;
        }
    }
    world.set_state(player, next);
}

/// Getting out's table (`D_80801E30_bsbansack`, `bsbansack_entrypoint_2`).
#[doc(alias = "bsbansack_entrypoint_2")]
#[must_use]
pub fn sack_pack_leave_hook<W: SackPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        sack_pack_leave_exit::<W>,
        sack_pack_leave_enter::<W>,
        sack_pack_leave_update::<W>,
        sack_pack_leave_interrupt::<W>,
    )
}

/// Sets the jump's step (`func_80800AF4_bsbansack`): the byte first, then the step's own work.
#[doc(alias = "func_80800AF4_bsbansack")]
pub fn set_sack_jump_step<W: SackPackBounds>(world: &mut W, player: PlayerSlot, step: SackAirStep) {
    world.player_mut(player).scratch.set_byte(STEP, step as u8);
    match step {
        SackAirStep::Lift => {
            stop_floating(world, player);
            let pitch = world.next_float_in(0.96, 1.04);
            world.play_sound(player, 0x3F0, pitch, 10000);
            modes(world, player, (1, 1, 1, 2));
            world.player_mut(player).physics.set_gravity(-1350.0);
            steer_to_stick(world, player);
            let this = world.player_mut(player);
            let velocity = this.physics.horizontal_speed();
            this.physics.set_target_speed(velocity);
            let ideal = this.yaw.ideal();
            this.physics.set_target_yaw(ideal);
            let ideal = this.yaw.ideal();
            this.physics.set_horizontal_velocity(ideal, velocity);
            start_jump_animation(world, player, 0.35, 0.7);
            world
                .player_mut(player)
                .physics
                .set_vertical_velocity(710.0);
        }
        SackAirStep::Rise => {
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(0.65, 3.0);
        }
        SackAirStep::Fall => {
            if world.in_water(player) {
                start_floating(world, player);
            }
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(0.98, 0.7);
        }
        SackAirStep::Land => {
            if world.in_water(player) {
                start_floating(world, player);
            }
            world.player_mut(player).turn_control.set_mode(TurnMode(3));
            world.step_variant(player, 0);
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(0.98, 0.7);
        }
        SackAirStep::Leave => {
            stop_floating(world, player);
            world.reset_gravity(player);
            level_off(world, player);
        }
    }
}

/// The jump's exit hook (`func_80800D4C_bsbansack`): step 0, then the session's end.
#[doc(alias = "func_80800D4C_bsbansack")]
pub fn sack_pack_jump_exit<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    set_sack_jump_step(world, player, SackAirStep::Leave);
    leave_sack_pack_session(world, player);
}

/// The jump's enter hook (`func_80800D78_bsbansack`): the session, bytes 0 and 1 cleared, step 1.
#[doc(alias = "func_80800D78_bsbansack")]
pub fn sack_pack_jump_enter<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_sack_pack_session(world, player);
    let scratch = &mut world.player_mut(player).scratch;
    scratch.set_byte(FLOATING, 0);
    scratch.set_byte(STEP, 0);
    set_sack_jump_step(world, player, SackAirStep::Lift);
}

/// The jump's update hook (`func_80800DAC_bsbansack`): a short jump when A is let go while rising,
/// the stick's speed, then by the step the animation's end, the landing and the buttons (the jump
/// cannot start again); the fall's damage overrides.
#[doc(alias = "func_80800DAC_bsbansack")]
pub fn sack_pack_jump_update<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if released(world, player, ControllerButton::A)
        && world.player(player).physics.vertical_velocity() > 0.0
    {
        world.reset_gravity(player);
    }
    sack_walk_speed(world, player);
    match SackAirStep::from_byte(world.player(player).scratch.byte(STEP)) {
        Some(SackAirStep::Lift) => {
            if world.player(player).animation.is_at(0.1) {
                world.play_hop_cycle(player, 0.95, 1.05);
            }
            if world.about_to_land(player, 0x82) || sinking_in_water(world, player) {
                set_sack_jump_step(world, player, SackAirStep::Fall);
            } else if world.player(player).animation.is_stopped() {
                set_sack_jump_step(world, player, SackAirStep::Rise);
            }
            next = sack_button_state(world, player, PlayerStateId::NONE, false);
        }
        Some(SackAirStep::Rise) => {
            if world.about_to_land(player, 0x5A) || sinking_in_water(world, player) {
                set_sack_jump_step(world, player, SackAirStep::Fall);
            }
            next = sack_button_state(world, player, PlayerStateId::NONE, false);
        }
        Some(SackAirStep::Fall) => {
            settle_on_landing(world, player);
            if world.is_stable(player) || world.in_water(player) {
                set_sack_jump_step(world, player, SackAirStep::Land);
            }
            next = sack_button_state(world, player, PlayerStateId::NONE, false);
        }
        Some(SackAirStep::Land) => {
            settle_on_landing(world, player);
            if world.player(player).animation.is_stopped() {
                if world.player(player).physics.target_speed() > 0.0 {
                    next = SACK_PACK_HOP;
                } else if world.in_water(player) {
                    next = SACK_PACK_FLOAT;
                } else {
                    next = SACK_PACK_IDLE;
                }
            } else {
                stand_still(world, player);
            }
            next = sack_button_state(world, player, next, true);
        }
        Some(SackAirStep::Leave) | None => {}
    }
    if world.will_take_fall_damage(player) {
        next = FALL_DAMAGE;
    }
    world.set_state(player, next);
}

/// The jump's table (`D_80801E40_bsbansack`, `bsbansack_entrypoint_3`).
#[doc(alias = "bsbansack_entrypoint_3")]
#[must_use]
pub fn sack_pack_jump_hook<W: SackPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        sack_pack_jump_exit::<W>,
        sack_pack_jump_enter::<W>,
        sack_pack_jump_update::<W>,
        sack_interrupt::<W>,
    )
}

/// Sets the knockbacks' spin step (`func_8080101C_bsbansack`; the step's own work first, then the
/// byte): 0 makes the player's ideal yaw the spin's end yaw and the model follows the player; 1
/// starts the spin at the drawn yaw (1.2 s); 2 settles from the drawn yaw to the end yaw, the end
/// wrapped into [180, 540) above the start (0.5 s).
#[doc(alias = "func_8080101C_bsbansack")]
pub fn set_spin_step<W: SackPackBounds>(world: &mut W, player: PlayerSlot, step: SackSpinStep) {
    match step {
        SackSpinStep::Leave => {
            let this = world.player_mut(player);
            let end = this.scratch.floats[SPIN_TO];
            this.yaw.set_ideal(end);
            this.yaw.apply_ideal();
            world.set_model_facing(player, 1);
        }
        SackSpinStep::Spin => {
            let yaw = world.player(player).yaw.get();
            world.player_mut(player).scratch.floats[SPIN_TO] = yaw;
            world.set_drawn_yaw(player, yaw);
            world.set_model_facing(player, 3);
            world.player_mut(player).step_timers.set(SPIN_TIMER, 1.2);
        }
        SackSpinStep::Settle => {
            let drawn = world.drawn_yaw(player);
            let this = world.player_mut(player);
            this.scratch.floats[SPIN_FROM] = drawn;
            let delta = signed_angle_difference(this.scratch.floats[SPIN_TO], drawn);
            let mut wrapped = delta;
            if delta < 0.0 {
                wrapped = 360.0 + delta;
            }
            if wrapped < 180.0 {
                wrapped += 360.0;
            }
            this.scratch.floats[SPIN_TO] = this.scratch.floats[SPIN_FROM] + wrapped;
            this.step_timers.set(SPIN_TIMER, 0.5);
        }
    }
    world.player_mut(player).scratch.set_byte(STEP, step as u8);
}

/// Ends the spin (`func_80801158_bsbansack`): step 0.
#[doc(alias = "func_80801158_bsbansack")]
pub fn end_spin<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    set_spin_step(world, player, SackSpinStep::Leave);
}

/// Starts the spin (`func_80801178_bsbansack`): step 1 (the C clears byte 0 first and the step's
/// own store overwrites it).
#[doc(alias = "func_80801178_bsbansack")]
pub fn start_spin<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    set_spin_step(world, player, SackSpinStep::Spin);
}

/// One frame of the spin (`func_8080119C_bsbansack`): the timer counts down; spinning, the drawn
/// yaw turns by a rate of the time left and the landing starts the settling; settling, the drawn
/// yaw follows a quarter sine to the end yaw. True once the settling's time is up.
#[doc(alias = "func_8080119C_bsbansack")]
pub fn update_spin<W: SackPackBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let mut drawn = world.drawn_yaw(player);
    let delta = world.frame_delta();
    world
        .player_mut(player)
        .step_timers
        .count_down(SPIN_TIMER, delta);
    match SackSpinStep::from_byte(world.player(player).scratch.byte(STEP)) {
        Some(SackSpinStep::Spin) => {
            let timer = world.player(player).step_timers.get(SPIN_TIMER);
            let rate = remap_clamped(timer, 0.0, 1.2, 700.0, 1400.0);
            drawn += rate * delta;
            world.set_drawn_yaw(player, drawn);
            if world.about_to_land(player, 1) {
                world.player_mut(player).scratch.floats[SPEED] = rate;
                set_spin_step(world, player, SackSpinStep::Settle);
            }
            false
        }
        Some(SackSpinStep::Settle) => {
            let timer = world.player(player).step_timers.get(SPIN_TIMER);
            let blend = remap_clamped(timer, 0.0, 0.5, 1.0, 0.0);
            let scratch = world.player(player).scratch;
            let range = scratch.floats[SPIN_TO] - scratch.floats[SPIN_FROM];
            drawn = sin_degrees(blend * 90.0) * range + scratch.floats[SPIN_FROM];
            world.set_drawn_yaw(player, drawn);
            world.player(player).step_timers.get(SPIN_TIMER) == 0.0
        }
        Some(SackSpinStep::Leave) | None => false,
    }
}

/// The knockbacks' exit hook (`func_80801318_bsbansack`, `func_8080143C_bsbansack`): the spin ended,
/// the knockback ended, the session's end.
#[doc(alias = "func_80801318_bsbansack")]
#[doc(alias = "func_8080143C_bsbansack")]
pub fn sack_pack_ow_exit<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    end_spin(world, player);
    world.end_knockback(player);
    leave_sack_pack_session(world, player);
}

/// The enter of both knockbacks: the session, the animation, the knockback of `mode` and the spin.
fn start_sack_ow<W: SackPackBounds>(world: &mut W, player: PlayerSlot, mode: i32) {
    enter_sack_pack_session(world, player);
    play_once(world, player, 0x28C, 1.2);
    world.start_knockback(player, mode);
    start_spin(world, player);
}

/// The light knockback's enter hook (`func_80801348_bsbansack`).
#[doc(alias = "func_80801348_bsbansack")]
pub fn sack_pack_ow_enter<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    start_sack_ow(world, player, 1);
}

/// The heavy knockback's enter hook (`func_8080146C_bsbansack`).
#[doc(alias = "func_8080146C_bsbansack")]
pub fn sack_pack_ow_heavy_enter<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    start_sack_ow(world, player, 2);
}

/// The knockbacks' update hook (`func_80801390_bsbansack`, `func_808014B4_bsbansack`): the stick's
/// speed while the knockback flies, the spin's frame (the stand when it is over), and on landing
/// the hop when the stick asks and the buttons.
#[doc(alias = "func_80801390_bsbansack")]
#[doc(alias = "func_808014B4_bsbansack")]
pub fn sack_pack_ow_update<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.knocked_into_air(player) {
        sack_walk_speed(world, player);
    }
    world.knockback_landed(player);
    if update_spin(world, player) {
        next = SACK_PACK_IDLE;
    }
    if world.about_to_land(player, 1) {
        if stick_out(world, player) {
            next = SACK_PACK_HOP;
        }
        next = sack_button_state(world, player, next, true);
    }
    world.set_state(player, next);
}

/// The light knockback's table (`D_80801E50_bsbansack`, `bsbansack_entrypoint_4`).
#[doc(alias = "bsbansack_entrypoint_4")]
#[must_use]
pub fn sack_pack_ow_hook<W: SackPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        sack_pack_ow_exit::<W>,
        sack_pack_ow_enter::<W>,
        sack_pack_ow_update::<W>,
        sack_interrupt_later::<W>,
    )
}

/// The heavy knockback's table (`D_80801E60_bsbansack`, `bsbansack_entrypoint_5`).
#[doc(alias = "bsbansack_entrypoint_5")]
#[must_use]
pub fn sack_pack_ow_heavy_hook<W: SackPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        sack_pack_ow_exit::<W>,
        sack_pack_ow_heavy_enter::<W>,
        sack_pack_ow_update::<W>,
        sack_interrupt_later::<W>,
    )
}

/// The drone wrapper's exit hook (`func_80801560_bsbansack`): the drone's exit, the session's end.
#[doc(alias = "func_80801560_bsbansack")]
pub fn sack_pack_drone_exit<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_exit(player);
    leave_sack_pack_session(world, player);
}

/// The drone wrapper's enter hook (`func_80801588_bsbansack`): the session, the drone's enter.
#[doc(alias = "func_80801588_bsbansack")]
pub fn sack_pack_drone_enter<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_sack_pack_session(world, player);
    world.drone_enter(player);
}

/// The drone wrapper's update hook (`func_808015B0_bsbansack`): the drone's update.
#[doc(alias = "func_808015B0_bsbansack")]
pub fn sack_pack_drone_update<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
}

/// The drone wrapper's table (`D_80801E70_bsbansack`, `bsbansack_entrypoint_6`).
#[doc(alias = "bsbansack_entrypoint_6")]
#[must_use]
pub fn sack_pack_drone_hook<W: SackPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        sack_pack_drone_exit::<W>,
        sack_pack_drone_enter::<W>,
        sack_pack_drone_update::<W>,
        sack_drone_interrupt::<W>,
    )
}

/// The rest wrapper's exit hook (`func_808015E4_bsbansack`): the rest's end, the session's end.
#[doc(alias = "func_808015E4_bsbansack")]
pub fn sack_pack_rest_exit<W: SackPackBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_sack_pack_session(world, player);
}

/// The rest wrapper's enter hook (`func_8080160C_bsbansack`): the session, the rest's enter.
#[doc(alias = "func_8080160C_bsbansack")]
pub fn sack_pack_rest_enter<W: SackPackBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_sack_pack_session(world, player);
    enter_rest(world, player);
}

/// The rest wrapper's update hook (`func_80801634_bsbansack`): the stand once the rest's update
/// says so.
#[doc(alias = "func_80801634_bsbansack")]
pub fn sack_pack_rest_update<W: SackPackBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if update_rest(world, player) {
        next = SACK_PACK_IDLE;
    }
    <W as KazooieServices>::set_state(world, player, next);
}

/// The rest wrapper's table (`D_80801E80_bsbansack`, `bsbansack_entrypoint_7`).
#[doc(alias = "bsbansack_entrypoint_7")]
#[must_use]
pub fn sack_pack_rest_hook<W: SackPackBounds + RestBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        sack_pack_rest_exit::<W>,
        sack_pack_rest_enter::<W>,
        sack_pack_rest_update::<W>,
        sack_interrupt::<W>,
    )
}

/// Sets the hop's step (`func_80801680_bsbansack`): the byte first, then the step's own work.
#[doc(alias = "func_80801680_bsbansack")]
pub fn set_sack_hop_step<W: SackPackBounds>(world: &mut W, player: PlayerSlot, step: SackAirStep) {
    world.player_mut(player).scratch.set_byte(STEP, step as u8);
    match step {
        SackAirStep::Lift => start_hop(world, player),
        SackAirStep::Rise => {
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(0.7965, 3.0);
        }
        SackAirStep::Fall => {
            if world.in_water(player) {
                start_floating(world, player);
            }
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(0.98, 0.7);
        }
        SackAirStep::Land => {
            let mut duration_scale = 1.0;
            let this = world.player_mut(player);
            let speed = this.physics.horizontal_speed() * 0.25;
            this.scratch.floats[SPEED] = speed;
            this.turn_control.set_mode(TurnMode(3));
            let speed = this.scratch.floats[SPEED];
            this.physics.set_target_speed(speed);
            world.step_variant(player, 0);
            if world.in_water(player) {
                start_floating(world, player);
                duration_scale = 0.4;
            }
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(0.98, 0.7 * duration_scale);
        }
        SackAirStep::Leave => {
            stop_floating(world, player);
            level_off(world, player);
        }
    }
}

/// The hop's step 1: the push-off. The jump's height and the animation's length follow the stick's
/// speed (both a little under 0.6 of it in water, where the player may also jump off the water).
fn start_hop<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    let in_water = world.in_water(player);
    let do_jump = world.is_stable(player) || in_water;
    stop_floating(world, player);
    let pitch = world.next_float_in(0.96, 1.04);
    world.play_sound(player, 0x3F0, pitch, 10000);
    world.step(player, 4);
    modes(world, player, (1, 1, 1, 2));
    steer_to_stick(world, player);
    sack_walk_speed(world, player);
    let velocity = world.player(player).physics.target_speed();
    let (duration, jump_velocity) = if in_water {
        (
            remap_clamped(velocity, 100.0, 500.0, 0.35, 0.7 * 0.6),
            remap_clamped(velocity, 100.0, 500.0, 346.75, 693.5 * 0.6),
        )
    } else {
        (
            remap_clamped(velocity, 100.0, 500.0, 0.35, 0.7),
            remap_clamped(velocity, 100.0, 500.0, 346.75, 693.5),
        )
    };
    let this = world.player_mut(player);
    let ideal = this.yaw.ideal();
    this.physics.set_target_yaw(ideal);
    let ideal = this.yaw.ideal();
    this.physics.set_horizontal_velocity(ideal, velocity);
    start_jump_animation(world, player, 0.6466, duration);
    if do_jump {
        world
            .player_mut(player)
            .physics
            .set_vertical_velocity(jump_velocity);
    }
}

/// The hop's exit hook (`func_80801A04_bsbansack`): step 0, then the session's end.
#[doc(alias = "func_80801A04_bsbansack")]
pub fn sack_pack_hop_exit<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    set_sack_hop_step(world, player, SackAirStep::Leave);
    leave_sack_pack_session(world, player);
}

/// The hop's enter hook (`func_80801A30_bsbansack`): the session, bytes 1 and 0 cleared, step 1.
#[doc(alias = "func_80801A30_bsbansack")]
pub fn sack_pack_hop_enter<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_sack_pack_session(world, player);
    let scratch = &mut world.player_mut(player).scratch;
    scratch.set_byte(FLOATING, 0);
    scratch.set_byte(STEP, 0);
    set_sack_hop_step(world, player, SackAirStep::Lift);
}

/// The hop's update hook (`func_80801A64_bsbansack`): the stick's speed, then by the step a sound,
/// the animation's end, the landing and the buttons; at the end of the landing the next hop when
/// the walk goes on; the fall's damage overrides.
#[doc(alias = "func_80801A64_bsbansack")]
pub fn sack_pack_hop_update<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    sack_walk_speed(world, player);
    match SackAirStep::from_byte(world.player(player).scratch.byte(STEP)) {
        Some(SackAirStep::Lift) => {
            if world.player(player).animation.is_at(0.05) {
                world.play_voice_random(player, 0x58A, (0.95, 1.05), (9000, 11000));
            }
            if world.about_to_land(player, 0x82) || sinking_in_water(world, player) {
                set_sack_hop_step(world, player, SackAirStep::Fall);
            } else if world.player(player).animation.is_stopped() {
                set_sack_hop_step(world, player, SackAirStep::Rise);
            }
            next = sack_button_state(world, player, PlayerStateId::NONE, true);
        }
        Some(SackAirStep::Rise) => {
            if world.about_to_land(player, 0x82) || sinking_in_water(world, player) {
                set_sack_hop_step(world, player, SackAirStep::Fall);
            }
            next = sack_button_state(world, player, PlayerStateId::NONE, true);
        }
        Some(SackAirStep::Fall) => {
            settle_on_landing(world, player);
            if world.is_stable(player) || world.in_water(player) {
                set_sack_hop_step(world, player, SackAirStep::Land);
            }
            next = sack_button_state(world, player, PlayerStateId::NONE, true);
        }
        Some(SackAirStep::Land) => {
            settle_on_landing(world, player);
            if world.player(player).animation.is_stopped() {
                if world.player(player).physics.target_speed() > 0.0 {
                    set_sack_hop_step(world, player, SackAirStep::Lift);
                } else if world.in_water(player) {
                    next = SACK_PACK_FLOAT;
                } else {
                    next = SACK_PACK_IDLE;
                }
            } else {
                let speed = world.player(player).scratch.floats[SPEED];
                world.player_mut(player).physics.set_target_speed(speed);
            }
            next = sack_button_state(world, player, next, true);
        }
        Some(SackAirStep::Leave) | None => {}
    }
    if world.will_take_fall_damage(player) {
        next = FALL_DAMAGE;
    }
    world.set_state(player, next);
}

/// The hop's table (`D_80801E90_bsbansack`, `bsbansack_entrypoint_8`).
#[doc(alias = "bsbansack_entrypoint_8")]
#[must_use]
pub fn sack_pack_hop_hook<W: SackPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        sack_pack_hop_exit::<W>,
        sack_pack_hop_enter::<W>,
        sack_pack_hop_update::<W>,
        sack_interrupt::<W>,
    )
}

/// The standing state's exit hook (`func_80801CB4_bsbansack`): the session's end.
#[doc(alias = "func_80801CB4_bsbansack")]
pub fn sack_pack_idle_exit<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    leave_sack_pack_session(world, player);
}

/// The standing state's enter hook (`func_80801CD4_bsbansack`): the session, the idle animation,
/// the modes.
#[doc(alias = "func_80801CD4_bsbansack")]
pub fn sack_pack_idle_enter<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_sack_pack_session(world, player);
    play_loop(world, player, 0x289, 1.0);
    modes(world, player, (1, 1, 1, 2));
}

/// The standing state's update hook (`func_80801D20_bsbansack`): the hop when the stick asks, the
/// floating in water, the buttons, the fall's damage.
#[doc(alias = "func_80801D20_bsbansack")]
pub fn sack_pack_idle_update<W: SackPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if stick_out(world, player) {
        next = SACK_PACK_HOP;
    }
    if world.in_water(player) {
        next = SACK_PACK_FLOAT;
    }
    next = sack_button_state(world, player, next, true);
    if world.will_take_fall_damage(player) {
        next = FALL_DAMAGE;
    }
    world.set_state(player, next);
}

/// The standing state's table (`D_80801EA0_bsbansack`, `bsbansack_entrypoint_9`).
#[doc(alias = "bsbansack_entrypoint_9")]
#[must_use]
pub fn sack_pack_idle_hook<W: SackPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        sack_pack_idle_exit::<W>,
        sack_pack_idle_enter::<W>,
        sack_pack_idle_update::<W>,
        sack_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod world;
