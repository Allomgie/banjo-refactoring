//! `actors::player::states::kazooie::walk` (TU `bs/kaz/move.c`): Kazooie alone walking and
//! running. The stick-to-speed step every state of hers calls ([`apply_kazooie_walk_speed`]), the
//! walk (0xBC) and the run (0xC7) with the shoes' animations, dust and steps, and the shoes' update
//! hook ([`kazooie_shoes_update`]).
//!
//! Equivalence decisions:
//! - [`shoes_speed_range`] returns the original's two out-parameters as an `Option` (O6): the
//!   original writes nothing for a shoes mode outside 3 to 5.
//! - The tail the walk's and the run's updates share (the original's two copies are equal after
//!   the first test) is [`walk_transition`] (F13); `None` is the original's early return after
//!   the duo swap, which makes no `set_state`.
//! - The hook tables (`D_80800C70_bskazmove`, `D_80800C80_bskazmove`) are the getters
//!   [`kazooie_walk_hook`] and [`kazooie_run_hook`]: a match over the script, in the table's
//!   order (exit, enter, update, interrupt).
//! - The scratch word 0 of the run holds the shoes mode of its last animation (a raw word).
//!
//! Glitch candidates (panics, one DEVIATIONS row each): a stick zone beyond 2 and a worn shoes mode
//! outside 3 to 5 leave the speed's two bounds uninitialised in the original
//! (`"kazooie walk speed: stick zone without a range"`, `"kazooie walk speed: shoes mode without a
//! range"`).

use super::{
    KazooieBounds, KazooieMovesWorld, held, hook_of, ids, kazooie_jump_state, kazooie_state_exit,
    leave_kazooie_state, pressed, scratch_word, set_scratch_word, wants,
};
use crate::actors::player::input::Intent;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, ShoesMode, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::lerp;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The run's scratch word: the shoes mode its animation was started for (+0x15C).
const RUN_SHOES_MODE: usize = 0;

/// The walk's animation (`ASSET_A7_ANIM_BSKAZMOVE_UNKNOWN`).
const WALK_ANIMATION: i16 = 0xA7;
/// The run's animation without shoes and in the turbo trainers (`ASSET_A6_…`).
const RUN_ANIMATION: i16 = 0xA6;
/// The run's animation in the claw clamber boots (`ASSET_24F_…`).
const RUN_ANIMATION_CLAMBER: i16 = 0x24F;
/// The run's animation in the springy step shoes (`ASSET_24D_…`).
const RUN_ANIMATION_SPRINGY: i16 = 0x24D;

/// The speed range of a worn shoes mode (`func_80800000_bskazmove`, F6; O6): the turbo trainers
/// run faster than the other two; `None` for any other mode, where the original writes neither
/// bound.
#[doc(alias = "func_80800000_bskazmove")]
#[must_use]
pub fn shoes_speed_range(mode: ShoesMode) -> Option<(f32, f32)> {
    match mode {
        ShoesMode::TURBO_TRAINERS => Some((250.0, 1200.0)),
        ShoesMode::CLAW_CLAMBER_BOOTS | ShoesMode::SPRINGY_STEP_SHOES => Some((250.0, 800.0)),
        _ => None,
    }
}

/// The target speed from the stick's zone (`bskazmove_entrypoint_0`, F7; 4d §5.2.1): zone 0 stops,
/// zones 1 and 2 interpolate the zone's position in the range of the shoes or of the walk and the
/// run.
///
/// # Panics
///
/// `"kazooie walk speed: stick zone without a range"` for a zone beyond 2 and `"kazooie walk
/// speed: shoes mode without a range"` for a worn shoes mode outside 3 to 5: the original leaves
/// the bounds unwritten and interpolates over stack garbage.
#[doc(alias = "bskazmove_entrypoint_0")]
pub fn apply_kazooie_walk_speed<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player(player);
    let (position, zone) = (this.stick.zone_position(), this.stick.zone());
    let has_shoes = this.wears_shoes();
    let mode = this.shoes.mode();
    let worn_range = || {
        shoes_speed_range(mode).unwrap_or_else(|| {
            panic!("kazooie walk speed: shoes mode without a range");
        })
    };
    let (value, min, max) = match zone {
        StickZone::Dead => (0.0, 0.0, 0.0),
        StickZone::First if has_shoes => {
            let (min, max) = worn_range();
            (position * 0.5, min, max)
        }
        StickZone::First => (position, 80.0, 250.0),
        StickZone::Second if has_shoes => {
            let (min, max) = worn_range();
            (position * 0.5 + 0.5, min, max)
        }
        StickZone::Second => (position, 250.0, 800.0),
        StickZone::Third | StickZone::Fourth => {
            panic!("kazooie walk speed: stick zone without a range");
        }
    };
    world
        .player_mut(player)
        .physics
        .set_target_speed(lerp(value, min, max));
}

/// The state the wing whack asks for from the walk and the run (`func_808001C4_bskazmove`, F8):
/// `next` with the shoes on; else, above the target speed 80 the wing whack in the air, below it
/// the one on the ground, when the attack is asked for.
#[doc(alias = "func_808001C4_bskazmove")]
pub fn walk_attack_state<W: KazooieBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    if world.player(player).wears_shoes() {
        return next;
    }
    let fast = world.player(player).physics.target_speed() > 80.0;
    if wants(world, player, Intent::WingWhack) {
        if fast {
            return ids::KAZOOIE_AIR_WING_WHACK;
        }
        return super::kazooie_attack_state(world, player);
    }
    next
}

/// B takes the shoes off (`func_8080025C_bskazmove`, F9): the shoes' mode becomes "available".
#[doc(alias = "func_8080025C_bskazmove")]
pub fn remove_shoes_on_b<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    if pressed(world, player, ControllerButton::B) {
        world.set_shoes(player, ShoesMode::AVAILABLE);
    }
}

/// The tail of the walk's and the run's updates (F13): the far fall, Z without shoes, B or the
/// wing whack, A (the jump, or the duo's swap), the slide, the water. `None` when the swap ran:
/// the original returns there without a `set_state`.
pub fn walk_transition<W: KazooieBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
    has_shoes: bool,
) -> Option<PlayerStateId> {
    let mut next = next;
    if world.is_falling_far(player) {
        next = ids::KAZOOIE_FALL;
    }
    if held(world, player, ControllerButton::Z) && !world.player(player).wears_shoes() {
        next = ids::KAZOOIE_Z_STATE;
    }
    if has_shoes {
        remove_shoes_on_b(world, player);
    } else {
        next = walk_attack_state(world, player, next);
    }
    if pressed(world, player, ControllerButton::A) {
        next = kazooie_jump_state(world, player);
        if world.player(player).physics.target_speed() == 0.0 && world.ready_for_duo(player) {
            world.take_off_shoes_and_swap(player);
            return None;
        }
    }
    if world.sliding_on_steep(player) {
        next = world.drone_state(player, DroneRequest::Slide);
    }
    if world.in_water(player) {
        next = ids::IN_WATER;
    }
    Some(world.state_from_flags(player, next))
}

/// The walk's enter hook (`bskazmove_entrypoint_2`): the walk animation from the run's timer when
/// the run comes before (else from 0), the modes, the duration and speed ranges.
#[doc(alias = "bskazmove_entrypoint_2")]
pub fn kazooie_walk_enter<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    super::enter_kazooie_state(world, player);
    let this = world.player(player);
    let timer = if this.state.previous() == ids::KAZOOIE_RUN {
        this.animation.timer()
    } else {
        0.0
    };
    let settings = world.animation_settings();
    let this = world.player_mut(player);
    let controller = this.animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(WALK_ANIMATION);
    controller.set_duration(0.43);
    controller.set_start(timer);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    let this = world.player_mut(player);
    this.animation.set_duration_range(0.3, 1.5);
    this.animation.set_speed_range(80.0, 250.0, 1.3, 0.45);
    this.animation.set_duration_scale(1.0);
}

/// The walk's update hook (`bskazmove_entrypoint_3`): the steps at their frames, the speed, the
/// stop, the run, then the common tail ([`walk_transition`]).
#[doc(alias = "bskazmove_entrypoint_3")]
pub fn kazooie_walk_update<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let this = world.player_mut(player);
    if this.stick.distance() == 0.0 {
        let yaw = this.yaw.get();
        this.yaw.set_ideal(yaw);
    }
    world.step_at_frame(player, 0.47, 4);
    world.step_at_frame(player, 0.97, 3);
    apply_kazooie_walk_speed(world, player);
    match world.player(player).stick.zone() {
        StickZone::Dead => {
            if world.player(player).physics.slower_than(3.0) {
                next = ids::KAZOOIE_IDLE;
            }
        }
        StickZone::Second => next = ids::KAZOOIE_RUN,
        _ => {}
    }
    let has_shoes = world.player(player).wears_shoes();
    if has_shoes {
        next = ids::KAZOOIE_RUN;
    }
    if let Some(state) = walk_transition(world, player, next, has_shoes) {
        world.set_state(player, state);
    }
}

/// The walk's state table (`D_80800C70_bskazmove`, `bskazmove_entrypoint_4`): the hook of a script.
#[doc(alias = "bskazmove_entrypoint_4")]
#[must_use]
pub fn kazooie_walk_hook<W: KazooieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_state_exit::<W>,
        kazooie_walk_enter::<W>,
        kazooie_walk_update::<W>,
        <W as KazooieMovesWorld>::claw_clamber_interrupt,
    )
}

/// The run's animation and speed range for a shoes mode (`bskazmove_entrypoint_5`, F14): the turbo
/// trainers, the claw clamber boots, the springy step shoes; any other mode (no shoes) runs as the
/// turbo trainers' animation with the walk's range of the boots. The animation continues from the
/// timer it was at.
#[doc(alias = "bskazmove_entrypoint_5")]
pub fn start_run_animation<W: KazooieBounds>(world: &mut W, player: PlayerSlot, mode: ShoesMode) {
    let timer = world.player(player).animation.timer();
    let settings = world.animation_settings();
    let this = world.player_mut(player);
    let animation = match mode {
        ShoesMode::TURBO_TRAINERS => {
            this.animation.set_speed_range(250.0, 1200.0, 0.54, 0.35);
            RUN_ANIMATION
        }
        ShoesMode::CLAW_CLAMBER_BOOTS => {
            this.animation.set_speed_range(250.0, 800.0, 0.8, 0.4);
            RUN_ANIMATION_CLAMBER
        }
        ShoesMode::SPRINGY_STEP_SHOES => {
            this.animation.set_speed_range(250.0, 800.0, 1.1, 0.7);
            RUN_ANIMATION_SPRINGY
        }
        _ => {
            this.animation.set_speed_range(250.0, 800.0, 0.54, 0.35);
            RUN_ANIMATION
        }
    };
    let controller = this.animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(animation);
    controller.set_duration(1.0);
    controller.set_transition_duration(0.1);
    controller.set_start(timer);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    this.animation.set_duration_scale(1.0);
    this.animation.set_duration_range(0.3, 1.5);
}

/// A changed shoes mode restarts the run's animation (`func_80800754_bskazmove`, F15).
#[doc(alias = "func_80800754_bskazmove")]
pub fn follow_shoes_mode<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    let mode = world.player(player).shoes.mode();
    if u32::from(mode.0) != scratch_word(world, player, RUN_SHOES_MODE) {
        set_scratch_word(world, player, RUN_SHOES_MODE, u32::from(mode.0));
        start_run_animation(world, player, mode);
    }
}

/// The run's dust, foot puffs and steps by the shoes mode (`bskazmove_entrypoint_6`, F16).
#[doc(alias = "bskazmove_entrypoint_6")]
pub fn run_effects<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    let mut plain_steps = true;
    let (mut step_b, mut step_a) = (0.7781, 0.2781);
    match world.player(player).shoes.mode() {
        ShoesMode::TURBO_TRAINERS => world.turbo_dust(player),
        ShoesMode::CLAW_CLAMBER_BOOTS => plain_steps = false,
        ShoesMode::SPRINGY_STEP_SHOES => {
            step_b = 0.1;
            step_a = 0.58;
            let controller = world.player(player).animation.controller();
            if controller.has_passed(step_a) {
                world.right_foot_puff(player);
            }
            if world
                .player(player)
                .animation
                .controller()
                .has_passed(step_b)
            {
                world.left_foot_puff(player);
            }
        }
        _ => {
            let controller = world.player(player).animation.controller();
            if controller.has_passed(0.2115) || controller.has_passed(0.7115) {
                world.puff_alternating(player);
            }
        }
    }
    if plain_steps {
        world.step_at_frame(player, step_a, 4);
        world.step_at_frame(player, step_b, 3);
    } else {
        world.step_variant_at_frame(player, step_a, 4);
        world.step_variant_at_frame(player, step_b, 3);
    }
}

/// The run's exit hook (`bskazmove_entrypoint_7`): the pitch and the roll back to level, then the
/// common exit.
#[doc(alias = "bskazmove_entrypoint_7")]
pub fn kazooie_run_exit<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
    leave_kazooie_state(world, player);
}

/// The run's enter hook (`bskazmove_entrypoint_8`): a dust puff when the walk was slower than 200,
/// the animation of the shoes, the modes, the pitch and roll rates.
#[doc(alias = "bskazmove_entrypoint_8")]
pub fn kazooie_run_enter<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    super::enter_kazooie_state(world, player);
    let this = world.player(player);
    if this.state.previous() == ids::KAZOOIE_WALK && this.physics.horizontal_speed() < 200.0 {
        world.puff_at(player, 0.0, 0.0);
    }
    set_scratch_word(world, player, RUN_SHOES_MODE, 0);
    follow_shoes_mode(world, player);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    let this = world.player_mut(player);
    this.pitch.set_rate(1000.0, 12.0);
    this.roll.set_rate(1000.0, 12.0);
}

/// The run's update hook (`bskazmove_entrypoint_9`): the animation by the shoes, the effects, the
/// floor alignment, the speed, the stop and the walk, then the common tail.
#[doc(alias = "bskazmove_entrypoint_9")]
pub fn kazooie_run_update<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let has_shoes = world.player(player).wears_shoes();
    follow_shoes_mode(world, player);
    run_effects(world, player);
    world.align_to_floor_scaled(player, false, 0.5);
    apply_kazooie_walk_speed(world, player);
    match world.player(player).stick.zone() {
        StickZone::Dead => {
            if world.player(player).physics.slower_than(18.0) {
                next = ids::KAZOOIE_IDLE;
            }
        }
        StickZone::First if !has_shoes && world.player(player).physics.slower_than(250.0) => {
            next = ids::KAZOOIE_WALK;
        }
        _ => {}
    }
    if let Some(state) = walk_transition(world, player, next, has_shoes) {
        world.set_state(player, state);
    }
}

/// The run's state table (`D_80800C80_bskazmove`, `bskazmove_entrypoint_10`): the hook of a script.
#[doc(alias = "bskazmove_entrypoint_10")]
#[must_use]
pub fn kazooie_run_hook<W: KazooieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_run_exit::<W>,
        kazooie_run_enter::<W>,
        kazooie_run_update::<W>,
        <W as KazooieMovesWorld>::claw_clamber_interrupt,
    )
}

/// The shoes' update hook (`bskazmove_entrypoint_11`, F19): in the turbo trainers with the stick in
/// the second zone past 0.8 the floor counts as wading, else not.
#[doc(alias = "bskazmove_entrypoint_11")]
pub fn kazooie_shoes_update<W: KazooieBounds>(world: &mut W, player: PlayerSlot, mode: ShoesMode) {
    let this = world.player(player);
    let wading = mode == ShoesMode::TURBO_TRAINERS
        && this.stick.zone() == StickZone::Second
        && this.stick.zone_position() > 0.8;
    world.set_wading_floor(player, u8::from(wading));
}
