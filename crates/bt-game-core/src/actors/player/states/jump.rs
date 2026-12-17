//! `actors::player::states::jump` (TU `bs/jump.c`, overlay `bsjump`): Banjo-Kazooie in the air.
//! The jump (0x05), the fall (0x2F), the forced jump (0x51), the drop (0x3F) and the tumbling
//! fall (0x3D), each a phase machine over the animation that ends on landing, with their state
//! tables, and the jump's two shared helpers (the hop's sound and the word the jump leaves for
//! the stand).
//!
//! Equivalence decisions:
//! - The scratch words are views: the phase (word 0, `jump_phase`), "the previous state had
//!   the trait 1" (word 1, `jumped_from_surface`; kept as the raw word the original's
//!   `func_8009CA70` returns, which is not always 0 or 1) and "plain jump" (word 2; the flag
//!   of a spring pad AND not split up, 0 or 1).
//! - The phase machine of the jump's update is cut into `jump_phase_step`; the three
//!   "air move" tests (the air flap, the rat-a-tat rap or the beak buster for Banjo-Kazooie,
//!   the pack whack for Banjo) are `air_move_state`, which reads in the order each of the
//!   three states reads (the plan's O7).
//! - The comma expression in the fall's update (`cancel_held_jiggy_dance` before the flag test)
//!   is two statements in that order. The fall's phase 1 arm and the jump's phase 2 arm do
//!   nothing.
//! - The original's `func_8008D544(player)` is a tail of one call, `ability_learned(10)`; the
//!   port asks the ability directly (`JUMP_GRAVITY_ABILITY`).
//! - Every state table (`D_80801110_bsjump`, `D_80801120_bsjump`, `D_80801130_bsjump`,
//!   `D_80801140_bsjump`, `D_80801150_bsjump`) is a getter: [`jump_hook`], [`fall_hook`],
//!   [`forced_jump_hook`], [`drop_hook`], [`tumble_hook`]. The interrupt entry of four of them is
//!   the default answer `func_80099B94` ([`AttackServices::answer_interrupt`]), the drop's is
//!   `func_80099AA8` ([`JumpServices::answer_interrupt_later`]).
//! - The services of the original's other owners that [`AttackServices`] does not name are the
//!   methods of [`JumpServices`], one per original callee; the doc of each names the original
//!   and, where one is on main in another trait, that trait's method. The methods the flight
//!   states' `FlightServices` also names (`func_8008E260`, `func_8008DA24`, the intents,
//!   `func_8009DB04`, `func_8009FC80`, `bastick_getAngleRelativeToBanjo`) are redeclared here,
//!   because that trait's adapter answers three of the four intents only.

use super::beak_barge::AttackServices;
use super::kazooie::hook_of;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::input::Intent;
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    PlayersState, StateHook, StateScript, StepTimerId, TransformationId, TurnMode, YawUpdateMode,
};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// What the jump family (the jump, the splat, the knockbacks) asks of other owners' code beside
/// [`AttackServices`] (one method per original callee; the verification adapter answers each by a
/// stub at the callee's address).
pub trait JumpServices {
    /// `bastick_getAngleRelativeToBanjo`. The stick's angle turned by the view of the camera.
    /// Redeclares `FlightServices::stick_angle_in_view`.
    fn stick_angle_in_view(&mut self, player: PlayerSlot) -> f32;
    /// `func_8008E260`. Whether the fall ahead does damage. Redeclares
    /// `FlightServices::will_take_fall_damage`.
    fn will_take_fall_damage(&mut self, player: PlayerSlot) -> bool;
    /// `bainput_func_80097DF4` ([`Intent::AirFlap`]), `bainput_func_80097F08`
    /// ([`Intent::RatATatRap`]), `bainput_should_beak_bust` ([`Intent::BeakBuster`]) and
    /// `bainput_func_80097EC8` ([`Intent::PackWhack`]): whether the intent is wanted. Redeclares
    /// `FlightServices::wants`.
    fn wants(&mut self, player: PlayerSlot, intent: Intent) -> bool;
    /// `func_8008DA24`. Whether the player may grip a ledge. Redeclares
    /// `FlightServices::can_grip_grab`.
    fn can_grip_grab(&mut self, player: PlayerSlot) -> bool;
    /// `func_8009DB04`. A sound at the player with a pitch and a volume. Redeclares
    /// `FlightServices::play_sound`.
    fn play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009FC80`. One sparkle (the air bubbles) at the player. Redeclares
    /// `FlightServices::spawn_player_sparkle`.
    fn spawn_player_sparkle(&mut self, player: PlayerSlot);
    /// `func_8008E23C`. Whether the pair is split up. Stands for `PartyWorld::is_split_up`.
    fn is_split_up(&mut self, player: PlayerSlot) -> bool;
    /// `func_8009CBDC`. The class of a state (the raw halfword of its row). Stands for
    /// `state_class`.
    fn state_class(&mut self, player: PlayerSlot, state: PlayerStateId) -> i32;
    /// `func_80098840`. Lets go of what the player holds on (the climb's release).
    fn release(&mut self, player: PlayerSlot);
    /// `func_8009CA70`. The bits of a state's traits that are set among `traits`, as the
    /// original returns them (raw). Stands for `StateMachineWorld::state_has`.
    fn state_has_bits(&mut self, player: PlayerSlot, state: PlayerStateId, traits: u32) -> u32;
    /// `bs_getNextState`. The state the player is about to enter.
    fn next_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_8009D7A4`. The hop's sounds of a state's start, with two pitches.
    fn play_hop_cycle(&mut self, player: PlayerSlot, pitch_min: f32, pitch_max: f32);
    /// `func_800964DC`. The height of the water at the player. Stands for
    /// `PlayerCollisionWorld::water_height`.
    fn water_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_8009C150`. The player's height. Stands for the position's `y`.
    fn height(&mut self, player: PlayerSlot) -> f32;
    /// `func_800961AC`. Sets the collision mode of the player. Stands for `set_collision_mode`.
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: CollisionMode);
    /// `func_8008E944`. The player's marker not collidable.
    fn disable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8008E95C`. The player's marker collidable.
    fn enable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8009F308`. The yaw from the player to its camera's view.
    fn yaw_to_view(&mut self, player: PlayerSlot) -> f32;
    /// `func_800A046C`. Cancels the held jiggy's dance.
    fn cancel_held_jiggy_dance(&mut self, player: PlayerSlot);
    /// `func_8009E0DC`. Stops the voice.
    fn stop_voice(&mut self, player: PlayerSlot);
    /// `bastick_distance`. How far the stick is pushed.
    fn stick_distance(&mut self, player: PlayerSlot) -> f32;
    /// `func_800A3274`. What the player is at the moment (the transformation).
    fn transformation(&mut self, player: PlayerSlot) -> TransformationId;
    /// `func_8009BFD8`. The pitch the player turns towards.
    fn pitch_ideal(&mut self, player: PlayerSlot) -> f32;
    /// `func_8009BF5C`. Sets the pitch the player turns towards.
    fn set_pitch_ideal(&mut self, player: PlayerSlot, pitch: f32);
    /// `func_800A042C`. Levels pitch and roll out.
    fn level_out(&mut self, player: PlayerSlot);
    /// `func_80093360`. Sets the height the model is drawn above the player's position.
    fn set_offset_height(&mut self, player: PlayerSlot, height: f32);
    /// `func_8008DD04`. Whether the player is falling far.
    fn is_falling_far(&mut self, player: PlayerSlot) -> bool;
    /// `func_80099AA8`. The answer of an interrupt that is put off.
    fn answer_interrupt_later(&mut self, player: PlayerSlot);
}

/// The bound of the jump family's functions.
pub trait JumpBounds: PlayersState + AttackServices + JumpServices {}

impl<W> JumpBounds for W where W: PlayersState + AttackServices + JumpServices {}

/// Which of the three air-move tests a jump state runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AirMoveGate {
    /// The jump: the rat-a-tat rap needs the player above the water or a start from the ground.
    Jump,
    /// The fall: the air flap needs the flag "has pecked" clear.
    Fall,
    /// The tumble: no gate.
    Tumble,
}

/// The ability whose answer the jump asks for its variable height (`func_8008D544`'s argument,
/// `func_800C6E38`'s in the exit).
const JUMP_GRAVITY_ABILITY: AbilityId = AbilityId(0x0A);
/// The ability the jump's exit uses up.
const JUMP_USED_ABILITY: AbilityId = AbilityId(0x3C);

/// The animation of the jump and its phases (`ASSET_08`), the short hop's (0xB0) and the
/// tumble's loop (0x68).
const JUMP_ANIMATION: i16 = 8;
const HOP_ANIMATION: i16 = 0xB0;
const TUMBLE_ANIMATION: i32 = 0x68;

/// The scratch words.
const PHASE_WORD: usize = 0;
const SURFACE_WORD: usize = 1;
const PLAIN_JUMP_WORD: usize = 2;

/// The flags (the numbers are the original's).
const HELD_JIGGY_DANCE_PENDING: PlayerFlagId = PlayerFlagId(0x07);
const TIME_UP_PENDING: PlayerFlagId = PlayerFlagId(0x06);
const TIME_UP_AGAIN_PENDING: PlayerFlagId = PlayerFlagId(0x14);

/// The step timers of the tumble.
const BOUNCE_TIMER: StepTimerId = StepTimerId(0);
const BOUNCE_SOUND_TIMER: StepTimerId = StepTimerId(1);

/// The states.
const STAND_STATE: PlayerStateId = PlayerStateId(0x01);
const RUN_STATE: PlayerStateId = PlayerStateId(0x04);
const BEAK_BUSTER_STATE: PlayerStateId = PlayerStateId(0x0F);
const AIR_FLAP_STATE: PlayerStateId = PlayerStateId(0x10);
const RAT_A_TAT_RAP_STATE: PlayerStateId = PlayerStateId(0x11);
const LANDING_STATE: PlayerStateId = PlayerStateId(0x20);
pub const FLAP_STATE: PlayerStateId = PlayerStateId(0x21);
pub const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
pub const FALL_DAMAGE_STATE: PlayerStateId = PlayerStateId(0x3D);
const WATER_STATE: PlayerStateId = PlayerStateId(0x4C);
pub const SPLAT_STATE: PlayerStateId = PlayerStateId(0x72);
const LEDGE_GRIP_STATE: PlayerStateId = PlayerStateId(0xA8);
const PACK_WHACK_STATE: PlayerStateId = PlayerStateId(0xE4);
const DIVE_STATE: PlayerStateId = PlayerStateId(0x0D);
/// The state before the jump whose animation the jump picks up (the rat-a-tat rap's).
const PICK_UP_STATE: PlayerStateId = PlayerStateId(0x11);
/// The state before the drop that keeps the animation's smooth start away (the flap flip's).
const NO_SMOOTH_STATE: PlayerStateId = PlayerStateId(0x12);
/// The class of the states of the climb.
const CLIMB_CLASS: i32 = 0x0A;

/// The phase (word 0, +0x15C).
fn jump_phase<W: PlayersState>(world: &W, player: PlayerSlot) -> u32 {
    world.player(player).scratch.words[PHASE_WORD]
}

fn set_jump_phase<W: PlayersState>(world: &mut W, player: PlayerSlot, phase: u32) {
    world.player_mut(player).scratch.words[PHASE_WORD] = phase;
}

/// The word "the previous state had the trait 1" (word 1, +0x160), as the original's
/// `func_8009CA70` left it.
fn jumped_from_surface<W: PlayersState>(world: &W, player: PlayerSlot) -> u32 {
    world.player(player).scratch.words[SURFACE_WORD]
}

/// The word "plain jump" (word 2, +0x164): 0 or 1.
fn plain_jump<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).scratch.words[PLAIN_JUMP_WORD] != 0
}

fn set_plain_jump<W: PlayersState>(world: &mut W, player: PlayerSlot, value: bool) {
    world.player_mut(player).scratch.words[PLAIN_JUMP_WORD] = u32::from(value);
}

/// Whether the flag `FALL_HANDLED` (0x0F) is set (`baflag_isTrue(player, 0xF)`).
fn fall_handled<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    !world
        .player(player)
        .flags
        .is_clear(PlayerFlagId::FALL_HANDLED)
}

/// The hop's sound (`func_80800000_bsjump`): the sounds of a state's start with two fixed
/// pitches (the original passes the pitches' bits as integers).
#[doc(alias = "func_80800000_bsjump")]
pub fn play_hop_sound<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    world.play_hop_cycle(
        player,
        f32::from_bits(0x3F68_F5C3),
        f32::from_bits(0x3F8B_851F),
    );
}

/// The word the jump left for the stand (`bsjump_entrypoint_16`, through `PlayerStatesWorld`'s
/// `jump_scratch_word`): the word "the previous state had the trait 1" as it is.
#[doc(alias = "bsjump_entrypoint_16")]
pub fn jump_scratch_word<W: PlayersState>(world: &W, player: PlayerSlot) -> i32 {
    jumped_from_surface(world, player) as i32
}

/// The state the three air-move intents ask for, or `next` where none does.
///
/// Banjo-Kazooie: the air flap (the fall only with the flag "has pecked" clear), the
/// rat-a-tat rap (the jump only when it did not start from a surface or the player is more
/// than 2 above the water) and the beak buster, each overwriting the one before; Banjo: the
/// pack whack; any other transformation: nothing. The intents are asked in this order and only
/// when the transformation is the one they belong to.
fn air_move_state<W: JumpBounds>(
    world: &mut W,
    player: PlayerSlot,
    mut next: PlayerStateId,
    gate: AirMoveGate,
) -> PlayerStateId {
    let transformation = world.transformation(player);
    if transformation == TransformationId::BANJO_KAZOOIE {
        let flapped = match gate {
            AirMoveGate::Fall => {
                world.wants(player, Intent::AirFlap)
                    && world
                        .player(player)
                        .flags
                        .is_clear(PlayerFlagId::HAS_PECKED)
            }
            AirMoveGate::Jump | AirMoveGate::Tumble => world.wants(player, Intent::AirFlap),
        };
        if flapped {
            next = AIR_FLAP_STATE;
        }
        if world.wants(player, Intent::RatATatRap) {
            let allowed = match gate {
                AirMoveGate::Jump => {
                    let above_water = world.height(player) - world.water_height(player);
                    let from_surface = jumped_from_surface(world, player) != 0;
                    !from_surface || above_water > 2.0
                }
                AirMoveGate::Fall | AirMoveGate::Tumble => true,
            };
            if allowed {
                next = RAT_A_TAT_RAP_STATE;
            }
        }
        if world.wants(player, Intent::BeakBuster) {
            next = BEAK_BUSTER_STATE;
        }
    } else if transformation == TransformationId::BANJO && world.wants(player, Intent::PackWhack) {
        next = PACK_WHACK_STATE;
    }
    next
}

/// The jump's phase machine (the switch of `bsjump_entrypoint_1`): the animation's end is
/// brought forward at the marks of the phases; phase 1 may end in the fall or the flap. The
/// state it asks for, or [`PlayerStateId::NONE`].
fn jump_phase_step<W: JumpBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    let mut next = PlayerStateId::NONE;
    match jump_phase(world, player) {
        0 => {
            if world.player(player).animation.is_stopped() {
                world
                    .player_mut(player)
                    .animation
                    .set_end_and_duration(0.6667, 4.0);
                set_jump_phase(world, player, 1);
            }
            if world.about_to_land(player, 0x82) {
                world
                    .player_mut(player)
                    .animation
                    .set_end_and_duration(1.0, 1.4);
                set_jump_phase(world, player, 2);
            }
        }
        1 => {
            if world.player(player).animation.is_stopped() {
                next = FALL_STATE;
            }
            if plain_jump(world, player) {
                set_plain_jump(world, player, false);
                next = FLAP_STATE;
            }
            if world.about_to_land(player, 0x5A) {
                world
                    .player_mut(player)
                    .animation
                    .set_end_and_duration(1.0, 2.0);
                set_jump_phase(world, player, 2);
            }
        }
        _ => {}
    }
    next
}

/// The state of a landing from the jump: the run when the player still wants to move, else the
/// landing's.
fn landing_state<W: JumpBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    world.refresh_footsteps(player);
    if world.player(player).physics.target_speed() != 0.0 {
        RUN_STATE
    } else {
        LANDING_STATE
    }
}

/// Sets the animation's modes of a jump state's start (the four stores the original makes
/// one by one, with the physics mode last).
fn set_air_modes<W: JumpBounds>(world: &mut W, player: PlayerSlot, physics: i32) {
    let this = world.player_mut(player);
    this.animation.set_update_mode(PlayerAnimUpdateMode::NORMAL);
    this.yaw.set_update_mode(YawUpdateMode(1));
    this.turn_control.set_mode(TurnMode(3));
    set_physics_mode(world, player, PlayerPhysicsMode(physics));
}

/// The jump's enter hook (`bsjump_entrypoint_0`): the plain jump's word, the release from a
/// climb, then either the pick-up of the rat-a-tat rap's animation or the jump proper (the
/// animation, the stick's yaw, the speed, the rise 610 from a surface or 710 and the gravity)
/// with the voice of the plain jump or the hop's sound.
#[doc(alias = "bsjump_entrypoint_0")]
pub fn jump_enter<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    let on_pad = !world
        .player(player)
        .flags
        .is_clear(PlayerFlagId::ON_SPRING_PAD);
    let plain = on_pad && !world.is_split_up(player);
    set_plain_jump(world, player, plain);
    let previous = world.previous_state(player);
    if world.state_class(player, previous) == CLIMB_CLASS {
        world.release(player);
    }
    if previous == PICK_UP_STATE {
        let controller = world.player_mut(player).animation.controller_mut();
        controller.set_subrange(0.0, 0.6667);
        controller.set_start(0.5042);
        controller.set_duration(8.0);
        controller.set_playback_type(PlaybackType::Once);
        set_jump_phase(world, player, 1);
        return;
    }
    let bits = world.state_has_bits(player, previous, 1);
    world.player_mut(player).scratch.words[SURFACE_WORD] = bits;
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(JUMP_ANIMATION);
    controller.set_duration(1.9);
    controller.set_transition_duration(0.134);
    controller.set_start(0.3);
    controller.set_subrange(0.0, 0.5042);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    if world.stick_distance(player) != 0.0 {
        let angle = world.stick_angle_in_view(player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
    let ideal = world.player(player).yaw.ideal();
    world.player_mut(player).physics.set_target_yaw(ideal);
    world.apply_walk_speed(player);
    let this = world.player_mut(player);
    let ideal = this.yaw.ideal();
    let speed = this.physics.target_speed();
    this.physics.set_horizontal_velocity(ideal, speed);
    let rise = if jumped_from_surface(world, player) != 0 {
        610.0
    } else {
        710.0
    };
    let this = world.player_mut(player);
    this.physics.set_vertical_velocity(rise);
    this.physics.set_gravity(-1350.0);
    set_jump_phase(world, player, 0);
    if plain_jump(world, player) {
        world.play_voice(player, 0x422, 1.0);
    } else {
        play_hop_sound(world, player);
    }
}

/// The jump's update hook (`bsjump_entrypoint_1`): the speed, the gravity of the released
/// button, the phases of the animation, the air moves, the ledge grip, the landing and the
/// water; one `set_state`.
#[doc(alias = "bsjump_entrypoint_1")]
pub fn jump_update<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    if plain_jump(world, player) {
        world.spawn_player_sparkle(player);
    }
    if fall_handled(world, player) {
        world.player_mut(player).physics.stop_horizontal();
    } else {
        world.apply_walk_speed(player);
    }
    let vertical = world.player(player).physics.velocity().y;
    if (world.button_released(player, ControllerButton::A)
        && vertical > 0.0
        && !plain_jump(world, player))
        || !world.ability_learned(JUMP_GRAVITY_ABILITY)
    {
        world.reset_gravity(player);
    }
    let mut next = jump_phase_step(world, player);
    if world.will_take_fall_damage(player) {
        next = FALL_DAMAGE_STATE;
    }
    if world.button_released(player, ControllerButton::A) {
        set_plain_jump(world, player, false);
    }
    next = air_move_state(world, player, next, AirMoveGate::Jump);
    if world.can_grip_grab(player) {
        next = LEDGE_GRIP_STATE;
    }
    if world.is_stable(player) {
        next = landing_state(world, player);
    }
    if vertical < 0.0 && world.in_water(player) {
        next = WATER_STATE;
    }
    world.set_state(player, next);
}

/// The jump's exit hook (`bsjump_entrypoint_2`): the ability's use and, unless the next state is
/// the rat-a-tat rap, the gravity back to the default.
#[doc(alias = "bsjump_entrypoint_2")]
pub fn jump_exit<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    if world.ability_learned(JUMP_GRAVITY_ABILITY) {
        world.use_ability(JUMP_USED_ABILITY);
    }
    if world.next_state(player) != RAT_A_TAT_RAP_STATE {
        world.reset_gravity(player);
    }
}

/// The jump's state table (`D_80801110_bsjump`, `bsjump_entrypoint_3`).
#[doc(alias = "bsjump_entrypoint_3")]
#[must_use]
pub fn jump_hook<W: JumpBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        jump_exit::<W>,
        jump_enter::<W>,
        jump_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// The fall's enter hook (`bsjump_entrypoint_4`): the vertical speed capped at 700 while a held
/// jiggy waits to dance, the short hop's animation.
#[doc(alias = "bsjump_entrypoint_4")]
pub fn fall_enter<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player(player);
    if !this.flags.is_clear(HELD_JIGGY_DANCE_PENDING) && this.physics.vertical_velocity() > 700.0 {
        world
            .player_mut(player)
            .physics
            .set_vertical_velocity(700.0);
    }
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(HOP_ANIMATION);
    controller.set_transition_duration(0.3);
    controller.set_duration(0.38);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    set_jump_phase(world, player, 0);
}

/// The fall's update hook (`bsjump_entrypoint_5`): the speed, the animation's start near the
/// ground (phase 0 to 1), then, with the flag "fall handled" clear, the damage ahead, the air
/// moves, the ledge grip and the water, or, with it set, the dive into water; the landing.
#[doc(alias = "bsjump_entrypoint_5")]
pub fn fall_update<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if fall_handled(world, player) {
        world.player_mut(player).physics.stop_horizontal();
    } else {
        world.apply_walk_speed(player);
    }
    if jump_phase(world, player) == 0 && world.about_to_land(player, 0x5A) {
        let settings = world.animation_settings();
        let controller = world.player_mut(player).animation.controller_mut();
        controller.reset(&settings);
        controller.set_animation_index(JUMP_ANIMATION);
        controller.set_start(0.6667);
        controller.set_duration(2.0);
        controller.set_playback_type(PlaybackType::Once);
        controller.start();
        set_jump_phase(world, player, 1);
    }
    if !fall_handled(world, player) {
        if world.will_take_fall_damage(player) {
            next = FALL_DAMAGE_STATE;
        }
        next = air_move_state(world, player, next, AirMoveGate::Fall);
        if world.can_grip_grab(player) {
            next = LEDGE_GRIP_STATE;
        }
        if world.in_water(player) {
            next = WATER_STATE;
        }
    } else if world.in_water(player) {
        world.cancel_held_jiggy_dance(player);
        let flags = &world.player(player).flags;
        if !flags.is_clear(TIME_UP_PENDING) || !flags.is_clear(TIME_UP_AGAIN_PENDING) {
            next = DIVE_STATE;
        }
    }
    if world.is_stable(player) {
        world.refresh_footsteps(player);
        next = LANDING_STATE;
    }
    world.set_state(player, next);
}

/// The fall's exit hook (`bsjump_entrypoint_6`): nothing.
#[doc(alias = "bsjump_entrypoint_6")]
pub fn fall_exit<W: JumpBounds>(_world: &mut W, _player: PlayerSlot) {}

/// The fall's state table (`D_80801120_bsjump`, `bsjump_entrypoint_7`).
#[doc(alias = "bsjump_entrypoint_7")]
#[must_use]
pub fn fall_hook<W: JumpBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        fall_exit::<W>,
        fall_enter::<W>,
        fall_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// The forced jump's enter hook (`bsjump_entrypoint_8`): the release, the jump's animation, the
/// push of 120 along the ideal yaw, the rise 710 with the gravity, the collision mode 6.
#[doc(alias = "bsjump_entrypoint_8")]
pub fn forced_jump_enter<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    world.release(player);
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(JUMP_ANIMATION);
    controller.set_duration(1.9);
    controller.set_transition_duration(0.134);
    controller.set_start(0.3);
    controller.set_subrange(0.0, 0.5042);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    set_air_modes(world, player, 3);
    let this = world.player_mut(player);
    let ideal = this.yaw.ideal();
    this.physics.set_target_yaw(ideal);
    this.physics.set_target_speed(120.0);
    let speed = this.physics.target_speed();
    this.physics.set_horizontal_velocity(ideal, speed);
    this.physics.set_vertical_velocity(710.0);
    this.physics.set_gravity(-1350.0);
    world.set_collision_mode(player, CollisionMode(6));
    set_jump_phase(world, player, 0);
    play_hop_sound(world, player);
}

/// The forced jump's update hook (`bsjump_entrypoint_9`): the collision mode back to the sweep
/// once the player falls, the phases of the animation, the ledge grip and the landing.
#[doc(alias = "bsjump_entrypoint_9")]
pub fn forced_jump_update<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).physics.velocity().y < 0.0 {
        world.set_collision_mode(player, CollisionMode(1));
    }
    match jump_phase(world, player) {
        0 => {
            if world.player(player).animation.controller().is_stopped() {
                let controller = world.player_mut(player).animation.controller_mut();
                controller.set_subrange(0.0, 0.6667);
                controller.set_duration(4.0);
                controller.set_playback_type(PlaybackType::Once);
                set_jump_phase(world, player, 1);
            }
            if world.about_to_land(player, 0x82) {
                let controller = world.player_mut(player).animation.controller_mut();
                controller.set_subrange(0.0, 1.0);
                controller.set_duration(1.4);
                controller.set_playback_type(PlaybackType::Once);
                set_jump_phase(world, player, 2);
            }
        }
        1 if world.about_to_land(player, 0x5A) => {
            let controller = world.player_mut(player).animation.controller_mut();
            controller.set_subrange(0.0, 1.0);
            controller.set_duration(2.0);
            controller.set_playback_type(PlaybackType::Once);
            set_jump_phase(world, player, 2);
        }
        _ => {}
    }
    if world.can_grip_grab(player) {
        next = LEDGE_GRIP_STATE;
    }
    if world.is_stable(player) {
        world.refresh_footsteps(player);
        next = LANDING_STATE;
    }
    world.set_state(player, next);
}

/// The forced jump's exit hook (`bsjump_entrypoint_10`): the collision mode back to the sweep
/// and the gravity to the default.
#[doc(alias = "bsjump_entrypoint_10")]
pub fn forced_jump_exit<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    world.set_collision_mode(player, CollisionMode(1));
    world.reset_gravity(player);
}

/// The forced jump's state table (`D_80801130_bsjump`, `bsjump_entrypoint_11`).
#[doc(alias = "bsjump_entrypoint_11")]
#[must_use]
pub fn forced_jump_hook<W: JumpBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        forced_jump_exit::<W>,
        forced_jump_enter::<W>,
        forced_jump_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// The drop's enter hook (`bsjump_entrypoint_12`): the jump's animation held at 0.6667 (with no
/// smooth start after the flap flip), the yaw towards the view, no speed, the marker not
/// collidable.
#[doc(alias = "bsjump_entrypoint_12")]
pub fn drop_enter<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    let smooth = world.previous_state(player) != NO_SMOOTH_STATE;
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(smooth);
    controller.set_animation_index(JUMP_ANIMATION);
    controller.set_transition_duration(0.3);
    controller.set_duration(1.9);
    controller.set_start(0.6667);
    controller.set_playback_type(PlaybackType::Stopped);
    controller.start();
    let yaw = world.yaw_to_view(player);
    world.player_mut(player).yaw.set_ideal(yaw);
    set_air_modes(world, player, 6);
    let this = world.player_mut(player);
    this.physics.set_target_speed(0.0);
    this.physics.set_velocity(None);
    set_jump_phase(world, player, 0);
    world.disable_marker_collision(player);
}

/// The drop's update hook (`bsjump_entrypoint_13`): near the ground the animation runs on to its
/// end (phase 0 to 1); on the floor the stand.
#[doc(alias = "bsjump_entrypoint_13")]
pub fn drop_update<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if jump_phase(world, player) == 0 && world.about_to_land(player, 0x5A) {
        let controller = world.player_mut(player).animation.controller_mut();
        controller.set_subrange(0.0, 1.0);
        controller.set_duration(2.0);
        controller.set_playback_type(PlaybackType::Once);
        set_jump_phase(world, player, 1);
    }
    if world.is_stable(player) {
        next = STAND_STATE;
    }
    world.set_state(player, next);
}

/// The drop's exit hook (`bsjump_entrypoint_14`): the marker collidable again.
#[doc(alias = "bsjump_entrypoint_14")]
pub fn drop_exit<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    world.enable_marker_collision(player);
}

/// The drop's state table (`D_80801140_bsjump`, `bsjump_entrypoint_15`).
#[doc(alias = "bsjump_entrypoint_15")]
#[must_use]
pub fn drop_hook<W: JumpBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        drop_exit::<W>,
        drop_enter::<W>,
        drop_update::<W>,
        <W as JumpServices>::answer_interrupt_later,
    )
}

/// The tumble's enter hook (`bsjump_entrypoint_17`): the looping animation, the model raised by
/// 60 and the two timers by the fall's mode (1: the bounce lasts, with a voice).
#[doc(alias = "bsjump_entrypoint_17")]
pub fn tumble_enter<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop(&settings, TUMBLE_ANIMATION, 0.35);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    world.set_offset_height(player, 60.0);
    if world.fall_mode(player) == 1 {
        let timers = &mut world.player_mut(player).step_timers;
        timers.set(BOUNCE_TIMER, 0.5);
        timers.set(BOUNCE_SOUND_TIMER, 0.41);
        world.play_voice_with_volume(player, 0x439, 1.0, 0x55F0);
    } else {
        let timers = &mut world.player_mut(player).step_timers;
        timers.set(BOUNCE_TIMER, 0.0);
        timers.set(BOUNCE_SOUND_TIMER, 0.01);
    }
    set_jump_phase(world, player, 0);
}

/// The tumble's update hook (`bsjump_entrypoint_18`): the two timers count down (the voice when
/// the second runs out), the speed, the pitch's ideal 20 further each frame once the second
/// timer is zero, the air moves while the first runs, the water, the splat on the floor.
#[doc(alias = "bsjump_entrypoint_18")]
pub fn tumble_update<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let delta = world.frame_delta();
    let timers = &mut world.player_mut(player).step_timers;
    let ran_out = timers.count_down(BOUNCE_SOUND_TIMER, delta);
    if ran_out {
        world.play_voice_with_volume(player, 0x446, 1.0, 32000);
    }
    world
        .player_mut(player)
        .step_timers
        .count_down(BOUNCE_TIMER, delta);
    world.apply_walk_speed(player);
    if world.player(player).step_timers.is_zero(BOUNCE_SOUND_TIMER) {
        let ideal = world.pitch_ideal(player);
        world.set_pitch_ideal(player, ideal + 20.0);
    }
    if world.player(player).step_timers.is_running(BOUNCE_TIMER) {
        next = air_move_state(world, player, next, AirMoveGate::Tumble);
    }
    if world.in_water(player) {
        next = WATER_STATE;
    }
    if world.is_stable(player) {
        next = SPLAT_STATE;
    }
    world.set_state(player, next);
}

/// The tumble's exit hook (`bsjump_entrypoint_19`): going on to an air move restarts the fall's
/// tracking (mode 3); pitch and roll level, the model's height back, the voice stopped.
#[doc(alias = "bsjump_entrypoint_19")]
pub fn tumble_exit<W: JumpBounds>(world: &mut W, player: PlayerSlot) {
    let next = world.next_state(player);
    if next == BEAK_BUSTER_STATE || next == AIR_FLAP_STATE || next == RAT_A_TAT_RAP_STATE {
        world.set_fall_mode(player, 3);
    }
    world.level_out(player);
    world.set_offset_height(player, 0.0);
    world.stop_voice(player);
}

/// The tumble's state table (`D_80801150_bsjump`, `bsjump_entrypoint_20`).
#[doc(alias = "bsjump_entrypoint_20")]
#[must_use]
pub fn tumble_hook<W: JumpBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        tumble_exit::<W>,
        tumble_enter::<W>,
        tumble_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// The probe of the family's unit tests: the attack states' probe answers the services of
/// [`AttackServices`]; this module answers [`JumpServices`] by a log and
/// by the answers a test sets with [`set_answer`].
#[cfg(test)]
pub(crate) mod probe {
    use super::*;
    use crate::actors::player::states::beak_barge::probe::AttackProbe;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    thread_local! {
        static ANSWERS: RefCell<BTreeMap<&'static str, i64>> = const { RefCell::new(BTreeMap::new()) };
    }

    /// Sets the answer of a service for the rest of the test (0 where none is set).
    pub(crate) fn set_answer(key: &'static str, value: i64) {
        ANSWERS.with(|answers| {
            answers.borrow_mut().insert(key, value);
        });
    }

    /// Forgets every answer.
    pub(crate) fn clear_answers() {
        ANSWERS.with(|answers| answers.borrow_mut().clear());
    }

    pub(crate) fn answer(key: &'static str) -> i64 {
        ANSWERS.with(|answers| answers.borrow().get(key).copied().unwrap_or(0))
    }

    /// The key under which a test says an intent is wanted (any answer set under it).
    pub(crate) fn intent_key(intent: Intent) -> &'static str {
        match intent {
            Intent::AirFlap => "wants_air_flap",
            Intent::RatATatRap => "wants_rat_a_tat_rap",
            Intent::BeakBuster => "wants_beak_buster",
            Intent::PackWhack => "wants_pack_whack",
            other => panic!("the intent {other:?} is none of the jump family's"),
        }
    }

    fn log(probe: &mut AttackProbe, text: String) {
        probe.log.push(text);
    }

    impl JumpServices for AttackProbe {
        fn stick_angle_in_view(&mut self, _: PlayerSlot) -> f32 {
            log(self, "stick_angle_in_view".to_string());
            answer("stick_angle_in_view") as f32
        }
        fn will_take_fall_damage(&mut self, _: PlayerSlot) -> bool {
            log(self, "will_take_fall_damage".to_string());
            answer("will_take_fall_damage") != 0
        }
        fn wants(&mut self, _: PlayerSlot, intent: Intent) -> bool {
            log(self, format!("wants{:?}", (intent,)));
            answer(intent_key(intent)) != 0
        }
        fn can_grip_grab(&mut self, _: PlayerSlot) -> bool {
            log(self, "can_grip_grab".to_string());
            answer("can_grip_grab") != 0
        }
        fn play_sound(&mut self, _: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
            log(self, format!("play_sound{:?}", (sound, pitch, volume)));
        }
        fn spawn_player_sparkle(&mut self, _: PlayerSlot) {
            log(self, "spawn_player_sparkle".to_string());
        }
        fn is_split_up(&mut self, _: PlayerSlot) -> bool {
            log(self, "is_split_up".to_string());
            answer("is_split_up") != 0
        }
        fn state_class(&mut self, _: PlayerSlot, state: PlayerStateId) -> i32 {
            log(self, format!("state_class{:?}", (state,)));
            answer("state_class") as i32
        }
        fn release(&mut self, _: PlayerSlot) {
            log(self, "release".to_string());
        }
        fn state_has_bits(&mut self, _: PlayerSlot, state: PlayerStateId, traits: u32) -> u32 {
            log(self, format!("state_has_bits{:?}", (state, traits)));
            answer("state_has_bits") as u32
        }
        fn next_state(&mut self, _: PlayerSlot) -> PlayerStateId {
            log(self, "next_state".to_string());
            PlayerStateId(answer("next_state") as i32)
        }
        fn play_hop_cycle(&mut self, _: PlayerSlot, pitch_min: f32, pitch_max: f32) {
            log(
                self,
                format!(
                    "play_hop_cycle{:?}",
                    (pitch_min.to_bits(), pitch_max.to_bits())
                ),
            );
        }
        fn water_height(&mut self, _: PlayerSlot) -> f32 {
            log(self, "water_height".to_string());
            answer("water_height") as f32
        }
        fn height(&mut self, _: PlayerSlot) -> f32 {
            log(self, "height".to_string());
            answer("height") as f32
        }
        fn set_collision_mode(&mut self, _: PlayerSlot, mode: CollisionMode) {
            log(self, format!("set_collision_mode{:?}", (mode.0,)));
        }
        fn disable_marker_collision(&mut self, _: PlayerSlot) {
            log(self, "disable_marker_collision".to_string());
        }
        fn enable_marker_collision(&mut self, _: PlayerSlot) {
            log(self, "enable_marker_collision".to_string());
        }
        fn yaw_to_view(&mut self, _: PlayerSlot) -> f32 {
            log(self, "yaw_to_view".to_string());
            answer("yaw_to_view") as f32
        }
        fn cancel_held_jiggy_dance(&mut self, _: PlayerSlot) {
            log(self, "cancel_held_jiggy_dance".to_string());
        }
        fn stop_voice(&mut self, _: PlayerSlot) {
            log(self, "stop_voice".to_string());
        }
        fn stick_distance(&mut self, _: PlayerSlot) -> f32 {
            log(self, "stick_distance".to_string());
            answer("stick_distance") as f32
        }
        fn transformation(&mut self, _: PlayerSlot) -> TransformationId {
            log(self, "transformation".to_string());
            TransformationId(answer("transformation") as _)
        }
        fn pitch_ideal(&mut self, _: PlayerSlot) -> f32 {
            log(self, "pitch_ideal".to_string());
            answer("pitch_ideal") as f32
        }
        fn set_pitch_ideal(&mut self, _: PlayerSlot, pitch: f32) {
            log(self, format!("set_pitch_ideal{:?}", (pitch,)));
        }
        fn level_out(&mut self, _: PlayerSlot) {
            log(self, "level_out".to_string());
        }
        fn set_offset_height(&mut self, _: PlayerSlot, height: f32) {
            log(self, format!("set_offset_height{:?}", (height,)));
        }
        fn is_falling_far(&mut self, _: PlayerSlot) -> bool {
            log(self, "is_falling_far".to_string());
            answer("is_falling_far") != 0
        }
        fn answer_interrupt_later(&mut self, _: PlayerSlot) {
            log(self, "answer_interrupt_later".to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::probe::{clear_answers, set_answer};
    use super::*;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};

    /// Installs a sine table that the test computes (the original's is read from the ROM).
    fn install_sine_table() {
        use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
        let words: Vec<u32> = (0..SINE_TABLE_LEN)
            .map(|k| match k {
                0 | 1024 => 0.0_f32.to_bits(),
                512 => 1.0_f32.to_bits(),
                1536 => (-1.0_f32).to_bits(),
                _ => (k as f32 * std::f32::consts::TAU / SINE_TABLE_LEN as f32)
                    .sin()
                    .to_bits(),
            })
            .collect();
        SineTable::from_words(&words).expect("2048 words").install();
    }

    fn fresh() -> AttackProbe {
        install_sine_table();
        clear_answers();
        AttackProbe::new()
    }

    #[test]
    fn the_hop_sound_passes_the_two_pitches_as_the_original_does() {
        let mut probe = fresh();
        play_hop_sound(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [format!(
                "play_hop_cycle{:?}",
                (0x3F68_F5C3_u32, 0x3F8B_851F_u32)
            )]
        );
    }

    #[test]
    fn the_scratch_word_for_the_stand_is_word_one_as_it_is() {
        let mut probe = fresh();
        probe.me().scratch.words = [7, 0x8000_0001, 9, 0];
        assert_eq!(jump_scratch_word(&probe, SLOT), 0x8000_0001_u32 as i32);
    }

    #[test]
    fn the_jump_enter_from_the_rat_a_tat_rap_picks_the_animation_up() {
        let mut probe = fresh();
        set_answer("previous_state", 0x11);
        probe.set("previous_state", 0x11);
        probe.me().scratch.words = [5, 6, 0, 0];
        jump_enter(&mut probe, SLOT);
        let words = probe.me().scratch.words;
        assert_eq!(words, [1, 6, 0, 0]);
        let controller = probe.me().animation.controller_mut();
        assert_eq!(controller.playback_type(), PlaybackType::Once);
        assert_eq!(probe.calls("state_has_bits").len(), 0);
    }

    #[test]
    fn the_jump_enter_rises_by_610_from_a_surface_and_by_710_otherwise() {
        for (bits, rise) in [(0u32, 710.0), (1, 610.0), (0x40, 610.0)] {
            let mut probe = fresh();
            probe.set("previous_state", 3);
            set_answer("state_has_bits", i64::from(bits));
            jump_enter(&mut probe, SLOT);
            assert_eq!(probe.me().physics.vertical_velocity(), rise);
            assert_eq!(probe.me().scratch.words[SURFACE_WORD], bits);
            assert_eq!(probe.me().physics.gravity(), -1350.0);
            assert_eq!(probe.me().scratch.words[PHASE_WORD], 0);
        }
    }

    #[test]
    fn the_jump_enter_releases_a_climb_and_asks_for_the_traits_of_the_previous_state() {
        let mut probe = fresh();
        probe.set("previous_state", 0x30);
        set_answer("state_class", i64::from(CLIMB_CLASS));
        jump_enter(&mut probe, SLOT);
        assert_eq!(probe.calls("release"), ["release"]);
        assert_eq!(
            probe.calls("state_class"),
            [format!("state_class{:?}", (PlayerStateId(0x30),))]
        );
        assert_eq!(
            probe.calls("state_has_bits"),
            [format!("state_has_bits{:?}", (PlayerStateId(0x30), 1u32))]
        );
    }

    #[test]
    fn the_jump_enter_asks_the_split_up_only_when_the_flag_is_set() {
        let mut probe = fresh();
        probe.set("previous_state", 3);
        jump_enter(&mut probe, SLOT);
        assert!(probe.calls("is_split_up").is_empty());
        let mut probe = fresh();
        probe.set("previous_state", 3);
        probe.me().flags.set(PlayerFlagId::ON_SPRING_PAD);
        jump_enter(&mut probe, SLOT);
        assert_eq!(probe.calls("is_split_up").len(), 1);
        assert_eq!(probe.me().scratch.words[PLAIN_JUMP_WORD], 1);
        assert_eq!(probe.calls("play_voice"), ["play_voice(1058, 1.0)"]);
        assert!(probe.calls("play_hop_cycle").is_empty());
        let mut probe = fresh();
        probe.set("previous_state", 3);
        probe.me().flags.set(PlayerFlagId::ON_SPRING_PAD);
        set_answer("is_split_up", 1);
        jump_enter(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.words[PLAIN_JUMP_WORD], 0);
        assert_eq!(probe.calls("play_hop_cycle").len(), 1);
    }

    #[test]
    fn the_jump_exit_uses_the_ability_when_learned_and_keeps_the_gravity_into_the_rap() {
        let mut probe = fresh();
        probe.learned.push(0x0A);
        set_answer("next_state", 0x11);
        jump_exit(&mut probe, SLOT);
        assert_eq!(probe.calls("use_ability").len(), 1);
        assert!(probe.calls("reset_gravity").is_empty());
        let mut probe = fresh();
        set_answer("next_state", 0x2F);
        jump_exit(&mut probe, SLOT);
        assert!(probe.calls("use_ability").is_empty());
    }

    #[test]
    fn the_phase_machine_of_the_jump_moves_on_at_its_marks() {
        let mut probe = fresh();
        probe.me().scratch.words = [0, 0, 0, 0];
        probe.set("about_to_land", 0x82);
        let next = jump_phase_step(&mut probe, SLOT);
        assert_eq!(next, PlayerStateId::NONE);
        assert_eq!(probe.me().scratch.words[PHASE_WORD], 2);
        let mut probe = fresh();
        probe.me().scratch.words = [1, 0, 1, 0];
        probe.set("about_to_land", 0x5A);
        let next = jump_phase_step(&mut probe, SLOT);
        assert_eq!(next, FLAP_STATE);
        assert_eq!(probe.me().scratch.words[PLAIN_JUMP_WORD], 0);
        assert_eq!(probe.me().scratch.words[PHASE_WORD], 2);
        let mut probe = fresh();
        probe.me().scratch.words = [1, 0, 0, 0];
        probe.set("about_to_land", 0x5A + 1);
        assert_eq!(jump_phase_step(&mut probe, SLOT), PlayerStateId::NONE);
        assert_eq!(probe.me().scratch.words[PHASE_WORD], 1);
    }

    #[test]
    fn the_tumble_exit_restarts_the_fall_tracking_only_for_an_air_move() {
        for (next, restarted) in [
            (0x0F, true),
            (0x10, true),
            (0x11, true),
            (0x12, false),
            (0x0E, false),
        ] {
            let mut probe = fresh();
            set_answer("next_state", next);
            tumble_exit(&mut probe, SLOT);
            assert_eq!(probe.calls("set_fall_mode").len(), usize::from(restarted));
            assert_eq!(probe.calls("level_out").len(), 1);
            assert_eq!(probe.calls("stop_voice").len(), 1);
        }
    }

    #[test]
    fn the_drop_enter_keeps_the_smooth_start_away_after_the_flap_flip() {
        for (previous, smooth) in [(0x12, false), (0x13, true), (0x11, true)] {
            let mut probe = fresh();
            probe.set("previous_state", previous);
            drop_enter(&mut probe, SLOT);
            assert_eq!(
                probe.me().animation.controller().smooth_transition(),
                smooth
            );
            assert_eq!(probe.calls("disable_marker_collision").len(), 1);
        }
    }

    #[test]
    fn each_jump_hook_hands_out_its_four_functions() {
        type P = AttackProbe;
        let is = |got: StateHook<P>, expected: StateHook<P>| std::ptr::fn_addr_eq(got, expected);
        let later: StateHook<P> = <P as JumpServices>::answer_interrupt_later;
        let answer: StateHook<P> = <P as AttackServices>::answer_interrupt;
        assert!(is(jump_hook::<P>(StateScript::Exit), jump_exit::<P>));
        assert!(is(jump_hook::<P>(StateScript::Enter), jump_enter::<P>));
        assert!(is(jump_hook::<P>(StateScript::Update), jump_update::<P>));
        assert!(is(jump_hook::<P>(StateScript::Interrupt), answer));
        assert!(is(fall_hook::<P>(StateScript::Exit), fall_exit::<P>));
        assert!(is(fall_hook::<P>(StateScript::Enter), fall_enter::<P>));
        assert!(is(fall_hook::<P>(StateScript::Update), fall_update::<P>));
        assert!(is(fall_hook::<P>(StateScript::Interrupt), answer));
        assert!(is(
            forced_jump_hook::<P>(StateScript::Exit),
            forced_jump_exit::<P>
        ));
        assert!(is(
            forced_jump_hook::<P>(StateScript::Enter),
            forced_jump_enter::<P>
        ));
        assert!(is(
            forced_jump_hook::<P>(StateScript::Update),
            forced_jump_update::<P>
        ));
        assert!(is(forced_jump_hook::<P>(StateScript::Interrupt), answer));
        assert!(is(drop_hook::<P>(StateScript::Exit), drop_exit::<P>));
        assert!(is(drop_hook::<P>(StateScript::Enter), drop_enter::<P>));
        assert!(is(drop_hook::<P>(StateScript::Update), drop_update::<P>));
        assert!(is(drop_hook::<P>(StateScript::Interrupt), later));
        assert!(is(tumble_hook::<P>(StateScript::Exit), tumble_exit::<P>));
        assert!(is(tumble_hook::<P>(StateScript::Enter), tumble_enter::<P>));
        assert!(is(
            tumble_hook::<P>(StateScript::Update),
            tumble_update::<P>
        ));
        assert!(is(tumble_hook::<P>(StateScript::Interrupt), answer));
    }

    #[test]
    fn the_two_interrupt_answers_are_two_functions() {
        type P = AttackProbe;
        let later: StateHook<P> = <P as JumpServices>::answer_interrupt_later;
        let answer: StateHook<P> = <P as AttackServices>::answer_interrupt;
        assert!(!std::ptr::fn_addr_eq(later, answer));
    }
}
