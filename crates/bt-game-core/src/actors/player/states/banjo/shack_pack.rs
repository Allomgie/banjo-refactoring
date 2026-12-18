//! `actors::player::states::banjo::shack_pack` (TU `bs/ban/shack.c`): Banjo alone as a shack, the
//! backpack he hides in (state class 19): getting in (0x16A), standing (0x16C), walking (0x16D),
//! the jump (0x16E), getting out (0x16B) and the pack's wrappers of the drone (0x5E) and the rest
//! (0x5F).
//!
//! The session of a state of the class: the first state to start it pushes the stick's zones, sets
//! the backpack's state to 5 and the collision's size ([`enter_shack_pack_session`]); the last to
//! leave undoes it ([`leave_shack_pack_session`]).
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; every hook takes the world and the
//!   slot. The bound is [`ShackSnoozeBounds`]: the sack pack's bound ([`SackPackBounds`]: the
//!   backpack, the stick, the sounds and the intents the packs share) plus the narrow trait
//!   [`ShackSnoozeServices`] with one method per original callee the others do not have. The
//!   player's own blocks (animation, physics, stick, step timers, scratch) are used directly.
//! - The scratch (the four words at +0x15C): byte 0 is the jump's phase ([`ShackJumpPhase`]), byte 1
//!   "inside" (getting in), word 1 "landed once" (the jump).
//! - The state ids and the buttons the module matches are the sack pack's [`ids`] where they are the
//!   same, and its own [`ids`] where they are not.
//! - Twenty calls of the C have no argument (K&R: the session's two functions, the drone's and the
//!   rest's, `baanim_getAnimCtrlPtr` of getting out's update): the register still holds the player
//!   (asm checked), so the port passes it (category D).
//! - Matching artefacts carry no behaviour and are not ported: the copy `arg | 0` of the session's
//!   enter, the empty `if` of getting in's exit, the copy of the animation's block pointer, the
//!   casts and the `| … & 0xFF` of the standing's update.
//! - The parameterless wrappers `func_80800430`, `func_80800928` and `func_80800BF0` (their only
//!   call is the session's leave) are [`leave_shack_pack_session`] itself, which is a hook too.
//! - `func_80800074` is `func_80800000` with the walk asked for when the stick is out: the two are
//!   [`shack_button_state`] and [`shack_move_state`].
//! - The interrupt hooks of the tables (`func_80099B94`, `_bsdrone_entrypoint_3`) are
//!   [`kazooie_interrupt`] and [`kazooie_drone_interrupt`]: no thin copy of them here.
//! - One draw of the random source: the walk's stride sound at 0.51 of the animation.
//! - The state tables (`D_80800CB0_bsbanshack` to `D_80800D10_bsbanshack`) are the seven getters
//!   `shack_pack_*_hook`; no stop point.

use super::sack_pack::SackPackBounds;
use super::sack_pack::ids::{FALL_DAMAGE, SLIDE};
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::states::kazooie::KazooieServices;
use crate::actors::player::states::kazooie::{
    hook_of, kazooie_drone_interrupt, kazooie_interrupt, pressed, released,
};
use crate::actors::player::states::rest::{RestBounds, enter_rest, leave_rest, update_rest};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerIntentId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    PlayersState, StateClass, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::lerp;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The states the module sets and matches (the numbers are the original's).
pub mod ids {
    use crate::actors::player::PlayerStateId;

    /// 0x16A: getting in.
    pub const SHACK_PACK_ENTER: PlayerStateId = PlayerStateId(0x16A);
    /// 0x16B: getting out.
    pub const SHACK_PACK_LEAVE: PlayerStateId = PlayerStateId(0x16B);
    /// 0x16C: standing.
    pub const SHACK_PACK_IDLE: PlayerStateId = PlayerStateId(0x16C);
    /// 0x16D: walking.
    pub const SHACK_PACK_WALK: PlayerStateId = PlayerStateId(0x16D);
    /// 0x16E: the jump.
    pub const SHACK_PACK_JUMP: PlayerStateId = PlayerStateId(0x16E);
}
use ids::{SHACK_PACK_IDLE, SHACK_PACK_JUMP, SHACK_PACK_LEAVE, SHACK_PACK_WALK};

/// What the shack's and the snooze pack's states ask of other owners' code besides
/// [`SackPackBounds`]: one method per original callee (the oracle stubs each at its address). A new
/// narrow trait (note 12): the concrete world forwards each method to its owner's function.
pub trait ShackSnoozeServices {
    /// `func_8008CA98`. Evaluates the player's animation at its timer.
    fn evaluate_player_animation(&mut self, player: PlayerSlot);
    /// `func_800959C8`. Sets the collision's size: how high the sweep lifts and how wide it is.
    fn set_collision_size(&mut self, player: PlayerSlot, lift: f32, radius: f32);
    /// `func_80095A40`. Sets the collision's size to its default.
    fn reset_collision_size(&mut self, player: PlayerSlot);
    /// `func_8009590C`. Sets how high the tracker looks for a step.
    fn set_probe_top(&mut self, player: PlayerSlot, height: f32);
    /// `func_800A1718`. The player's health.
    fn health(&mut self, player: PlayerSlot) -> i32;
    /// `func_800A1760`. The player's health at the most.
    fn max_health(&mut self, player: PlayerSlot) -> i32;
    /// `func_800A17A8`. Changes the player's health.
    fn change_health(&mut self, player: PlayerSlot, delta: i32);
    /// `func_8009DFD4`. A sound on the effect source at a pitch and a volume drawn between two each.
    fn play_effect_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch: (f32, f32),
        volume: (i32, i32),
    );
    /// `func_800DC0C0`. A random float in [0, 1).
    fn next_unit(&mut self) -> f32;
}

/// The bound of the shack's and the snooze pack's functions.
pub trait ShackSnoozeBounds: SackPackBounds + ShackSnoozeServices {}

impl<W> ShackSnoozeBounds for W where W: SackPackBounds + ShackSnoozeServices {}

/// The class of the shack's states (the original's 0x13).
const SHACK_CLASS: StateClass = StateClass::SHACK_PACK;
/// Intent 5 (`bainput_enable`'s second argument): the one getting in switches off.
const ENTER_INTENT: PlayerIntentId = PlayerIntentId(5);
/// Scratch byte 0 (+0x15C): the jump's phase.
const PHASE: usize = 0;
/// Scratch byte 1 (+0x15D): inside.
const INSIDE: usize = 1;
/// Scratch word 1 (+0x160): the jump has landed once.
const LANDED: usize = 1;

/// T1. The jump's phases (byte 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShackJumpPhase {
    /// 0: leaving the state.
    Leave = 0,
    /// 1: the rise.
    Rise = 1,
    /// 2: the fall.
    Fall = 2,
    /// 3: the landing.
    Land = 3,
}

impl ShackJumpPhase {
    /// The phase a scratch byte holds; `None` for a byte beyond the four (the original's `switch`
    /// has no arm for it).
    #[must_use]
    pub fn from_byte(byte: u8) -> Option<Self> {
        Some(match byte {
            0 => Self::Leave,
            1 => Self::Rise,
            2 => Self::Fall,
            3 => Self::Land,
            _ => return None,
        })
    }
}

/// Whether the stick is out of its dead zone (`bastick_getZone` above 0).
pub(super) fn stick_out<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).stick.zone() > StickZone::Dead
}

/// The target speed of the walk, 0 (`baphysics_set_target_horizontal_velocity(0)`).
pub(super) fn stand_still<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).physics.set_target_speed(0.0);
}

/// Plays an animation once with the smooth transition (`baanim_playForDuration_onceSmooth`).
pub(super) fn play_once_smooth<W: ShackSnoozeBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, animation, duration);
}

/// Plays an animation in a loop with the smooth transition (`baanim_playForDuration_loopSmooth`).
pub(super) fn play_loop_smooth<W: ShackSnoozeBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, animation, duration);
}

/// Sets the four modes the states share (`func_8009FFD8`).
pub(super) fn set_modes<W: ShackSnoozeBounds>(
    world: &mut W,
    player: PlayerSlot,
    modes: (i32, i32, i32, i32),
) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode(modes.0),
        YawUpdateMode(modes.1),
        TurnMode(modes.2),
        PlayerPhysicsMode(modes.3),
    );
}

/// The state the buttons and the slide ask for (`func_80800000_bsbanshack`): A pressed starts the
/// jump, a slip asks for the slide, a fall's damage ahead for 0x3D, Z let go for getting out; the
/// last that holds wins, else `next`.
#[doc(alias = "func_80800000_bsbanshack")]
pub fn shack_button_state<W: ShackSnoozeBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    let mut next = next;
    if pressed(world, player, ControllerButton::A) {
        next = SHACK_PACK_JUMP;
    }
    if world.slip_requested(player) {
        next = SLIDE;
    }
    if world.will_take_fall_damage(player) {
        next = FALL_DAMAGE;
    }
    if released(world, player, ControllerButton::Z) {
        next = SHACK_PACK_LEAVE;
    }
    next
}

/// [`shack_button_state`] with the walk asked for first when the stick is out
/// (`func_80800074_bsbanshack`).
#[doc(alias = "func_80800074_bsbanshack")]
pub fn shack_move_state<W: ShackSnoozeBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    let next = if stick_out(world, player) {
        SHACK_PACK_WALK
    } else {
        next
    };
    shack_button_state(world, player, next)
}

/// The speed the stick asks (`func_80800100_bsbanshack`): none in the dead zone, else the stick's
/// place in its zone between 30 and 300.
#[doc(alias = "func_80800100_bsbanshack")]
pub fn shack_walk_speed<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    let position = this.stick.zone_position();
    if this.stick.zone() == StickZone::Dead {
        this.physics.set_target_speed(0.0);
    } else {
        this.physics.set_target_speed(lerp(position, 30.0, 300.0));
    }
}

/// The end of a shack state (`func_80800164_bsbanshack`, and the wrappers `func_80800430`,
/// `func_80800928`, `func_80800BF0`, which only call it): when the next state is a shack state the
/// backpack stays at 5; else the backpack goes to 1 (unless it is), the pack is shown, the way out
/// is animated (unless the state is getting out itself), the collision's size is reset and the
/// stick's zones come back. A hook too.
#[doc(alias = "func_80800164_bsbanshack")]
#[doc(alias = "func_80800430_bsbanshack")]
#[doc(alias = "func_80800928_bsbanshack")]
#[doc(alias = "func_80800BF0_bsbanshack")]
pub fn leave_shack_pack_session<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world.player(player).state.next_is(table, SHACK_CLASS) {
        if world.backpack_state(player) != 5 {
            world.set_backpack_state(player, 5);
        }
    } else {
        if world.backpack_state(player) != 1 {
            world.set_backpack_state(player, 1);
        }
        world.set_pack_shown(player, 1);
        if world.player(player).state.current() != SHACK_PACK_LEAVE {
            let settings = world.animation_settings();
            world
                .player_mut(player)
                .animation
                .play_once(&settings, 0x6F, 5.5);
            world.evaluate_player_animation(player);
        }
        world.reset_collision_size(player);
        world.player_mut(player).stick.pop_zones();
    }
}

/// The start of a shack state (`func_8080021C_bsbanshack`): when the state before was not a shack
/// state, the backpack goes to 5, the pack is hidden, the stick's zones are pushed and narrowed and
/// the collision's size and probe are set (53 high, 25 wide).
#[doc(alias = "func_8080021C_bsbanshack")]
pub fn enter_shack_pack_session<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if !world.player(player).state.previous_is(table, SHACK_CLASS) {
        world.set_backpack_state(player, 5);
        world.set_pack_shown(player, 0);
        let this = world.player_mut(player);
        this.stick.push_zones();
        this.stick.set_zone_max(0, 0.12);
        this.stick.set_zone_max(1, 1.0);
        world.set_collision_size(player, 53.0, 25.0);
        world.set_probe_top(player, 53.0);
    }
}

/// Getting in's exit hook (`func_808002AC_bsbanshack`): inside, the session's end; else the pack
/// is shown and the backpack goes to 1 (unless it is).
#[doc(alias = "func_808002AC_bsbanshack")]
pub fn shack_pack_enter_exit<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).scratch.byte(INSIDE) != 0 {
        leave_shack_pack_session(world, player);
    } else if world.backpack_state(player) != 1 {
        world.set_pack_shown(player, 1);
        world.set_backpack_state(player, 1);
    }
}

/// Getting in's enter hook (`func_8080030C_bsbanshack`): not inside yet, the animation, the modes,
/// the walk stopped, and intent 5 off.
#[doc(alias = "func_8080030C_bsbanshack")]
pub fn shack_pack_enter_enter<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).scratch.set_byte(INSIDE, 0);
    play_once_smooth(world, player, 0x145, 1.4);
    set_modes(world, player, (1, 1, 3, 2));
    stand_still(world, player);
    world.enable_intent(player, ENTER_INTENT, false);
}

/// Getting in's update hook (`func_8080037C_bsbanshack`): intent 5 on; a sound at 0.31; inside, with
/// the session started, at 0.1976; the stand when the animation stops.
#[doc(alias = "func_8080037C_bsbanshack")]
pub fn shack_pack_enter_update<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.enable_intent(player, ENTER_INTENT, true);
    if world.player(player).animation.is_at(0.31) {
        world.play_sound_plain(player, 0x3FF, 0.9);
    }
    if world.player(player).animation.is_at(0.1976) {
        world.player_mut(player).scratch.set_byte(INSIDE, 1);
        enter_shack_pack_session(world, player);
    }
    if world.player(player).animation.is_stopped() {
        next = SHACK_PACK_IDLE;
    }
    world.set_state(player, next);
}

/// Getting in's table (`D_80800CB0_bsbanshack`, `bsbanshack_entrypoint_0`).
#[doc(alias = "bsbanshack_entrypoint_0")]
#[must_use]
pub fn shack_pack_enter_hook<W: ShackSnoozeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        shack_pack_enter_exit::<W>,
        shack_pack_enter_enter::<W>,
        shack_pack_enter_update::<W>,
        kazooie_interrupt::<W>,
    )
}

/// Getting out's enter hook (`func_80800450_bsbanshack`): the session, the animation, the modes and
/// the walk stopped.
#[doc(alias = "func_80800450_bsbanshack")]
pub fn shack_pack_leave_enter<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    enter_shack_pack_session(world, player);
    play_once_smooth(world, player, 0x295, 1.4);
    set_modes(world, player, (1, 1, 1, 2));
    stand_still(world, player);
}

/// Getting out's update hook (`func_808004AC_bsbanshack`): the two steps' sounds as the animation
/// passes 0.29 and 0.74, the push up at 0.1351, the pack shown with the backpack at 1 at 0.6757, and
/// state 1 when the animation stops.
#[doc(alias = "func_808004AC_bsbanshack")]
pub fn shack_pack_leave_update<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.controller().has_passed(0.29) {
        world.play_voice_random(player, 0x583, (0.95, 1.05), (0x55F0, 0x55F0));
    }
    if world.player(player).animation.controller().has_passed(0.74) {
        world.play_voice_random(player, 0x584, (0.95, 1.05), (0x55F0, 0x55F0));
    }
    if world.player(player).animation.is_at(0.1351) {
        world
            .player_mut(player)
            .physics
            .set_vertical_velocity(600.0);
    }
    if world.player(player).animation.is_at(0.6757) {
        world.set_backpack_state(player, 1);
        world.set_pack_shown(player, 1);
    }
    if world.player(player).animation.is_stopped() {
        next = SLIDE;
    }
    world.set_state(player, next);
}

/// Getting out's table (`D_80800CC0_bsbanshack`, `bsbanshack_entrypoint_1`).
#[doc(alias = "bsbanshack_entrypoint_1")]
#[must_use]
pub fn shack_pack_leave_hook<W: ShackSnoozeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        leave_shack_pack_session::<W>,
        shack_pack_leave_enter::<W>,
        shack_pack_leave_update::<W>,
        kazooie_interrupt::<W>,
    )
}

/// Switches the jump to a phase (`func_808005DC_bsbanshack`): the phase's start, then the byte.
#[doc(alias = "func_808005DC_bsbanshack")]
pub fn set_shack_jump_phase<W: ShackSnoozeBounds>(
    world: &mut W,
    player: PlayerSlot,
    phase: ShackJumpPhase,
) {
    match phase {
        ShackJumpPhase::Leave => world.reset_gravity(player),
        ShackJumpPhase::Rise => {
            world.player_mut(player).scratch.words[LANDED] = 0;
            let settings = world.animation_settings();
            let controller = world.player_mut(player).animation.controller_mut();
            controller.reset(&settings);
            controller.set_animation_index(0x294);
            controller.set_duration(1.0);
            controller.set_transition_duration(0.134);
            controller.set_start(0.14);
            controller.set_subrange(0.0, 0.7);
            controller.set_playback_type(PlaybackType::Once);
            controller.start();
            set_modes(world, player, (1, 1, 1, 2));
            let physics = &mut world.player_mut(player).physics;
            physics.set_vertical_velocity(610.0);
            physics.set_gravity(-1000.0);
            world.play_voice_with_volume(player, 0x589, 1.0, 0x3A98);
        }
        ShackJumpPhase::Fall => {
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(0.81, 3.2);
        }
        ShackJumpPhase::Land => {
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(1.0, 0.8);
        }
    }
    world
        .player_mut(player)
        .scratch
        .set_byte(PHASE, phase as u8);
}

/// The jump's exit hook (`func_80800744_bsbanshack`): phase 0, then the session's end.
#[doc(alias = "func_80800744_bsbanshack")]
pub fn shack_pack_jump_exit<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    set_shack_jump_phase(world, player, ShackJumpPhase::Leave);
    leave_shack_pack_session(world, player);
}

/// The jump's enter hook (`func_80800770_bsbanshack`): the session, byte 0 cleared, phase 1.
#[doc(alias = "func_80800770_bsbanshack")]
pub fn shack_pack_jump_enter<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    enter_shack_pack_session(world, player);
    world.player_mut(player).scratch.set_byte(PHASE, 0);
    set_shack_jump_phase(world, player, ShackJumpPhase::Rise);
}

/// The jump's update hook (`func_808007A0_bsbanshack`): a short jump when A is let go while rising;
/// by the phase the stick's speed, the animation's end and the landing; landed, the footsteps once,
/// the stand when the animation stops and the buttons; the fall's damage overrides.
#[doc(alias = "func_808007A0_bsbanshack")]
pub fn shack_pack_jump_update<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if released(world, player, ControllerButton::A)
        && world.player(player).physics.vertical_velocity() > 0.0
    {
        world.reset_gravity(player);
    }
    match ShackJumpPhase::from_byte(world.player(player).scratch.byte(PHASE)) {
        Some(ShackJumpPhase::Rise) => {
            shack_walk_speed(world, player);
            if world.player(player).animation.is_stopped() {
                set_shack_jump_phase(world, player, ShackJumpPhase::Fall);
            }
            if world.about_to_land(player, 0x5A) {
                set_shack_jump_phase(world, player, ShackJumpPhase::Land);
            }
        }
        Some(ShackJumpPhase::Fall) => {
            shack_walk_speed(world, player);
            if world.about_to_land(player, 0x5A) {
                set_shack_jump_phase(world, player, ShackJumpPhase::Land);
            }
        }
        Some(ShackJumpPhase::Land) => {
            if world.is_stable(player) {
                if world.player(player).scratch.words[LANDED] == 0 {
                    world.player_mut(player).scratch.words[LANDED] = 1;
                    world.refresh_footsteps(player);
                }
                if world.player(player).animation.is_stopped() {
                    next = SHACK_PACK_IDLE;
                }
                next = shack_move_state(world, player, next);
                if next == PlayerStateId::NONE {
                    stand_still(world, player);
                }
            }
        }
        Some(ShackJumpPhase::Leave) | None => {}
    }
    if world.will_take_fall_damage(player) {
        next = FALL_DAMAGE;
    }
    world.set_state(player, next);
}

/// The jump's table (`D_80800CD0_bsbanshack`, `bsbanshack_entrypoint_2`).
#[doc(alias = "bsbanshack_entrypoint_2")]
#[must_use]
pub fn shack_pack_jump_hook<W: ShackSnoozeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        shack_pack_jump_exit::<W>,
        shack_pack_jump_enter::<W>,
        shack_pack_jump_update::<W>,
        kazooie_interrupt::<W>,
    )
}

/// The walk's enter hook (`func_80800948_bsbanshack`): the session, the walk loop, the modes, the
/// duration and speed ranges and the duration scale 1.
#[doc(alias = "func_80800948_bsbanshack")]
pub fn shack_pack_walk_enter<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    enter_shack_pack_session(world, player);
    play_loop_smooth(world, player, 0x146, 0.7);
    set_modes(world, player, (2, 1, 1, 2));
    let animation = &mut world.player_mut(player).animation;
    animation.set_duration_range(0.1, 5.0);
    animation.set_speed_range(30.0, 300.0, 0.8, 0.5);
    animation.set_duration_scale(1.0);
}

/// The walk's update hook (`func_808009E4_bsbanshack`): the stick's speed, the steps at 0.25 and
/// 0.75, a stride's voice at 0.51 (one of two by the random source), the stand when the stick rests
/// and the player has almost stopped, and the buttons.
#[doc(alias = "func_808009E4_bsbanshack")]
pub fn shack_pack_walk_update<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    shack_walk_speed(world, player);
    world.step_at_frame(player, 0.25, 4);
    world.step_at_frame(player, 0.75, 3);
    if world.player(player).animation.is_at(0.51) {
        let sound = if world.next_unit() < 0.5 {
            0x58A
        } else {
            0x58B
        };
        world.play_voice_with_volume(player, sound, 1.0, 0x1388);
    }
    if !stick_out(world, player) && world.player(player).physics.slower_than(3.0) {
        next = SHACK_PACK_IDLE;
    }
    let next = shack_button_state(world, player, next);
    world.set_state(player, next);
}

/// The walk's table (`D_80800CE0_bsbanshack`, `bsbanshack_entrypoint_3`).
#[doc(alias = "bsbanshack_entrypoint_3")]
#[must_use]
pub fn shack_pack_walk_hook<W: ShackSnoozeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        leave_shack_pack_session::<W>,
        shack_pack_walk_enter::<W>,
        shack_pack_walk_update::<W>,
        kazooie_interrupt::<W>,
    )
}

/// The drone wrapper's exit hook (`func_80800AD0_bsbanshack`): the drone's exit, the session's end.
#[doc(alias = "func_80800AD0_bsbanshack")]
pub fn shack_pack_drone_exit<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_exit(player);
    leave_shack_pack_session(world, player);
}

/// The drone wrapper's enter hook (`func_80800AF8_bsbanshack`): the session, the drone's enter.
#[doc(alias = "func_80800AF8_bsbanshack")]
pub fn shack_pack_drone_enter<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    enter_shack_pack_session(world, player);
    world.drone_enter(player);
}

/// The drone wrapper's update hook (`func_80800B20_bsbanshack`): the drone's update.
#[doc(alias = "func_80800B20_bsbanshack")]
pub fn shack_pack_drone_update<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
}

/// The drone wrapper's table (`D_80800CF0_bsbanshack`, `bsbanshack_entrypoint_4`).
#[doc(alias = "bsbanshack_entrypoint_4")]
#[must_use]
pub fn shack_pack_drone_hook<W: ShackSnoozeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        shack_pack_drone_exit::<W>,
        shack_pack_drone_enter::<W>,
        shack_pack_drone_update::<W>,
        kazooie_drone_interrupt::<W>,
    )
}

/// The rest wrapper's exit hook (`func_80800B54_bsbanshack`): the rest's end, the session's end.
#[doc(alias = "func_80800B54_bsbanshack")]
pub fn shack_pack_rest_exit<W: ShackSnoozeBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_shack_pack_session(world, player);
}

/// The rest wrapper's enter hook (`func_80800B7C_bsbanshack`): the session, the rest's start.
#[doc(alias = "func_80800B7C_bsbanshack")]
pub fn shack_pack_rest_enter<W: ShackSnoozeBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_shack_pack_session(world, player);
    enter_rest(world, player);
}

/// The rest wrapper's update hook (`func_80800BA4_bsbanshack`): the stand when the rest is over.
#[doc(alias = "func_80800BA4_bsbanshack")]
pub fn shack_pack_rest_update<W: ShackSnoozeBounds + RestBounds>(
    world: &mut W,
    player: PlayerSlot,
) {
    let next = if update_rest(world, player) {
        SHACK_PACK_IDLE
    } else {
        PlayerStateId::NONE
    };
    <W as KazooieServices>::set_state(world, player, next);
}

/// The rest wrapper's table (`D_80800D00_bsbanshack`, `bsbanshack_entrypoint_5`).
#[doc(alias = "bsbanshack_entrypoint_5")]
#[must_use]
pub fn shack_pack_rest_hook<W: ShackSnoozeBounds + RestBounds>(
    script: StateScript,
) -> StateHook<W> {
    hook_of(
        script,
        shack_pack_rest_exit::<W>,
        shack_pack_rest_enter::<W>,
        shack_pack_rest_update::<W>,
        kazooie_interrupt::<W>,
    )
}

/// The standing's enter hook (`func_80800C10_bsbanshack`): the session, the idle loop, the modes and
/// the walk stopped.
#[doc(alias = "func_80800C10_bsbanshack")]
pub fn shack_pack_idle_enter<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    enter_shack_pack_session(world, player);
    play_loop_smooth(world, player, 0x293, 5.4);
    set_modes(world, player, (1, 1, 1, 2));
    stand_still(world, player);
}

/// The standing's update hook (`func_80800C6C_bsbanshack`): the walk, the jump, the slide, the fall's
/// damage or getting out as the stick and the buttons ask.
#[doc(alias = "func_80800C6C_bsbanshack")]
pub fn shack_pack_idle_update<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let next = shack_move_state(world, player, PlayerStateId::NONE);
    world.set_state(player, next);
}

/// The standing's table (`D_80800D10_bsbanshack`, `bsbanshack_entrypoint_6`).
#[doc(alias = "bsbanshack_entrypoint_6")]
#[must_use]
pub fn shack_pack_idle_hook<W: ShackSnoozeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        leave_shack_pack_session::<W>,
        shack_pack_idle_enter::<W>,
        shack_pack_idle_update::<W>,
        kazooie_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(super) mod world;
