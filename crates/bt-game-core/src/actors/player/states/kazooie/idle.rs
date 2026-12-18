//! `actors::player::states::kazooie::idle` (TU `bs/kaz/still.c`): Kazooie alone standing. The idle
//! (0xBB) with its fidget cycle and its turning in place, the landing (0xDE), the decision every
//! standing state asks ([`kazooie_stand_next_state`]; the flamethrower of Kazooie calls it too) and
//! Kazooie's wrappers of the drone (0x93) and rest (0x8F) states.
//!
//! Equivalence decisions:
//! - The idle's four scratch words are views: the mode (word 0, [`IdleMode`]), the fidget cursor
//!   (word 1), the turning flag (word 2) and the shoes mode its animation is for (word 3).
//! - The fidget cycle's order is ROM content ([`SoloStateTables::kazooie_fidgets`], four bytes
//!   read through [`SoloStateTablesWorld`]); the cursor wraps at 4.
//!
//! [`SoloStateTables::kazooie_fidgets`]: super::super::solo_tables::SoloStateTables::kazooie_fidgets
//! [`SoloStateTablesWorld`]: super::super::solo_tables::SoloStateTablesWorld
//! - `bskazstill_entrypoint_4` lacks its `return` in the C; the assembly leaves the callee's result
//!   in place, so it and `func_808001A4_bskazstill` are one function, [`kazooie_stand_next_state`]
//!   (F24, both aliases).
//! - The six voice calls of the idle's mode 2 are a loop over [`CHATTER_FRAMES`], in the original's
//!   order.
//! - The state tables (`D_808008A4`, `D_808008B4`, `D_808008C4`, `D_808008D4`) are the getters
//!   [`kazooie_idle_hook`], [`kazooie_land_hook`], [`kazooie_drone_hook`] and [`kazooie_rest_hook`];
//!   the rest table's three trailing zero words are never reached (a script is 0 to 3).

use super::{
    IdleMode, KazooieBounds, held, hook_of, ids, kazooie_carrying_interrupt,
    kazooie_drone_interrupt, kazooie_interrupt, kazooie_jump_state, kazooie_state_exit,
    leave_kazooie_state, pressed, scratch_word, set_scratch_word, wants,
};
use crate::actors::player::appearance::face::BlinkSequence;
use crate::actors::player::input::Intent;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::states::kazooie::KazooieServices;
use crate::actors::player::states::rest::{
    RestBounds, enter_rest, leave_rest, state_after_rest, update_rest,
};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, ShoesMode, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use bt_input::mapping::ControllerButton;

/// The idle's mode (+0x15C).
const MODE: usize = 0;
/// The idle's fidget cursor (+0x160).
const FIDGET_CURSOR: usize = 1;
/// The idle's turning flag (+0x164).
const TURNING: usize = 2;
/// The shoes mode the idle's animation is for (+0x168).
const SHOES_MODE: usize = 3;

/// The frames of the six voice calls of [`IdleMode::CHATTER`] (the code's literals).
pub const CHATTER_FRAMES: [f32; 6] = [0.3587, 0.3859, 0.5109, 0.5598, 0.8587, 0.8913];

/// The idle's mode as the scratch holds it.
fn idle_mode<W: KazooieBounds>(world: &W, player: PlayerSlot) -> IdleMode {
    IdleMode(scratch_word(world, player, MODE))
}

/// The next fidget mode from the ROM table (`func_80800000_bskazstill`, F20): the cursor wraps to
/// 0 from 4 on and steps after it reads.
#[doc(alias = "func_80800000_bskazstill")]
pub fn next_fidget<W: KazooieBounds>(world: &mut W, player: PlayerSlot) -> IdleMode {
    if scratch_word(world, player, FIDGET_CURSOR) >= 4 {
        set_scratch_word(world, player, FIDGET_CURSOR, 0);
    }
    let cursor = scratch_word(world, player, FIDGET_CURSOR);
    let mode = world.solo_state_tables().kazooie_fidgets[cursor as usize];
    set_scratch_word(world, player, FIDGET_CURSOR, cursor + 1);
    IdleMode(u32::from(mode))
}

/// Switches the idle's mode (`func_80800030_bskazstill`, F21): from no mode the idle is set up
/// first (the cursor and the turning flag, the modes, the stop, the blink sequence, the three
/// zones); modes 1 to 4 play their animation once, mode 5 loops the shoes' own (none for a mode
/// outside 3 to 5, as in the original).
#[doc(alias = "func_80800030_bskazstill")]
pub fn set_idle_mode<W: KazooieBounds>(world: &mut W, player: PlayerSlot, mode: IdleMode) {
    if idle_mode(world, player) == IdleMode::NONE {
        set_scratch_word(world, player, FIDGET_CURSOR, 0);
        set_scratch_word(world, player, TURNING, 0);
        world.set_modes(
            player,
            PlayerAnimUpdateMode::NORMAL,
            YawUpdateMode(1),
            TurnMode(1),
            PlayerPhysicsMode(2),
        );
        let this = world.player_mut(player);
        this.physics.set_target_speed(0.0);
        world.start_blink_sequence(player, BlinkSequence::IDLE);
        world.player_mut(player).stick.set_three_zones();
    }
    set_scratch_word(world, player, MODE, mode.0);
    let settings = world.animation_settings();
    let this = world.player_mut(player);
    match mode {
        IdleMode::STAND => this.animation.play_once_smooth(&settings, 0xA4, 6.5),
        IdleMode::CHATTER => this.animation.play_once_smooth(&settings, 0xA5, 6.5),
        IdleMode::FIDGET => this.animation.play_once_smooth(&settings, 0xAC, 5.7),
        IdleMode::FIDGET_LONG => this.animation.play_once_smooth(&settings, 0xAD, 5.3),
        IdleMode::ON_SHOES => {
            let shoes = this.shoes.mode();
            set_scratch_word(world, player, SHOES_MODE, u32::from(shoes.0));
            let this = world.player_mut(player);
            match shoes {
                ShoesMode::TURBO_TRAINERS => this.animation.play_loop_smooth(&settings, 0xA4, 6.5),
                ShoesMode::CLAW_CLAMBER_BOOTS => {
                    this.animation.play_loop_smooth(&settings, 0x24E, 1.4);
                }
                ShoesMode::SPRINGY_STEP_SHOES => {
                    this.animation.play_loop_smooth(&settings, 0x24B, 1.4);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

/// The state Kazooie's standing goes on to (`func_808001A4_bskazstill` and
/// `bskazstill_entrypoint_4`, F24; 4d §5.2.1): the stick's zone, the shoes' dust and B, the wing
/// whack or Z without shoes, A (the duo's swap, or the jump), the first person, the slide, the
/// water, the far fall; the last that applies wins. `next` is what the caller starts from.
#[doc(alias = "func_808001A4_bskazstill")]
#[doc(alias = "bskazstill_entrypoint_4")]
pub fn kazooie_stand_next_state<W: KazooieBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    let mut next = next;
    let has_shoes = world.player(player).wears_shoes();
    match world.player(player).stick.zone() {
        StickZone::First => {
            next = if has_shoes {
                ids::KAZOOIE_RUN
            } else {
                ids::KAZOOIE_WALK
            };
        }
        StickZone::Second => next = ids::KAZOOIE_RUN,
        _ => {}
    }
    if has_shoes {
        if world.player(player).shoes.mode() == ShoesMode::TURBO_TRAINERS {
            world.turbo_dust(player);
        }
        if pressed(world, player, ControllerButton::B) {
            world.set_shoes(player, ShoesMode::AVAILABLE);
        }
    } else {
        if held(world, player, ControllerButton::Z) {
            next = ids::KAZOOIE_Z_STATE;
        }
        if wants(world, player, Intent::WingWhack) {
            next = super::kazooie_attack_state(world, player);
        }
    }
    if pressed(world, player, ControllerButton::A) {
        if world.ready_for_duo(player) {
            world.take_off_shoes_and_swap(player);
        } else {
            next = kazooie_jump_state(world, player);
        }
    }
    if wants(world, player, Intent::EnterFirstPerson) {
        next = world.drone_state(player, DroneRequest::Look);
    }
    if world.sliding_on_steep(player) {
        next = world.drone_state(player, DroneRequest::Slide);
    }
    if world.in_water(player) {
        next = ids::IN_WATER;
    }
    if world.is_falling_far(player) {
        next = ids::KAZOOIE_FALL;
    }
    world.state_from_flags(player, next)
}

/// The idle's exit hook (`bskazstill_entrypoint_0`): the mode back to none, the blink sequence
/// stopped, the eyes open, the common exit.
#[doc(alias = "bskazstill_entrypoint_0")]
pub fn kazooie_idle_exit<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    set_idle_mode(world, player, IdleMode::NONE);
    world.stop_blink_sequence(player);
    world.open_eyes(player);
    leave_kazooie_state(world, player);
}

/// The idle's enter hook (`bskazstill_entrypoint_1`): the mode starts from none, with the shoes'
/// idle if they are worn, else the standing one.
#[doc(alias = "bskazstill_entrypoint_1")]
pub fn kazooie_idle_enter<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    super::enter_kazooie_state(world, player);
    set_scratch_word(world, player, MODE, IdleMode::NONE.0);
    if world.player(player).wears_shoes() {
        set_idle_mode(world, player, IdleMode::ON_SHOES);
    } else {
        set_idle_mode(world, player, IdleMode::STAND);
    }
}

/// Turning in place on the dead zone (the idle's update, first part): the stick off centre turns
/// the player; else on the turn's end the yaw's ideal becomes the yaw.
fn turn_in_place<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player(player);
    if this.stick.zone() == StickZone::Dead && this.stick.distance() > 0.0 {
        set_scratch_word(world, player, TURNING, 1);
        let yaw = &mut world.player_mut(player).yaw;
        yaw.set_update_mode(YawUpdateMode(3));
        yaw.set_bounded_speed(200.0, 14.0);
    } else {
        if scratch_word(world, player, TURNING) != 0 {
            let yaw = &mut world.player_mut(player).yaw;
            let current = yaw.get();
            yaw.set_ideal(current);
        }
        set_scratch_word(world, player, TURNING, 0);
        world
            .player_mut(player)
            .yaw
            .set_update_mode(YawUpdateMode(1));
    }
}

/// The idle's update hook (`bskazstill_entrypoint_2`): the turning, the mode's own work (the six
/// voice calls of mode 2, the shoes' changes), the next fidget when the animation stopped, then
/// the standing decision.
#[doc(alias = "bskazstill_entrypoint_2")]
pub fn kazooie_idle_update<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    turn_in_place(world, player);
    let has_shoes = world.player(player).wears_shoes();
    match idle_mode(world, player) {
        IdleMode::CHATTER => {
            for frame in CHATTER_FRAMES {
                if world
                    .player(player)
                    .animation
                    .controller()
                    .has_passed(frame)
                {
                    world.play_voice_with_volume(player, 0x418, 1.8, 16000);
                }
            }
            if has_shoes {
                set_idle_mode(world, player, IdleMode::ON_SHOES);
            }
        }
        IdleMode::ON_SHOES => {
            if has_shoes {
                let mode = u32::from(world.player(player).shoes.mode().0);
                if mode != scratch_word(world, player, SHOES_MODE) {
                    set_idle_mode(world, player, IdleMode::ON_SHOES);
                }
            } else {
                set_idle_mode(world, player, IdleMode::STAND);
            }
        }
        _ => {
            if has_shoes {
                set_idle_mode(world, player, IdleMode::ON_SHOES);
            }
        }
    }
    if world.player(player).animation.controller().is_stopped() {
        let mode = next_fidget(world, player);
        set_idle_mode(world, player, mode);
    }
    let next = kazooie_stand_next_state(world, player, PlayerStateId::NONE);
    world.set_state(player, next);
}

/// The idle's state table (`D_808008A4_bskazstill`, `bskazstill_entrypoint_3`): the hook of a
/// script.
#[doc(alias = "bskazstill_entrypoint_3")]
#[must_use]
pub fn kazooie_idle_hook<W: KazooieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_idle_exit::<W>,
        kazooie_idle_enter::<W>,
        kazooie_idle_update::<W>,
        kazooie_carrying_interrupt::<W>,
    )
}

/// The landing's enter hook (`bskazstill_entrypoint_6`): the modes, the stop.
#[doc(alias = "bskazstill_entrypoint_6")]
pub fn kazooie_land_enter<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    super::enter_kazooie_state(world, player);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
}

/// The landing's update hook (`bskazstill_entrypoint_7`): the idle when the animation stopped, then
/// the standing decision.
#[doc(alias = "bskazstill_entrypoint_7")]
pub fn kazooie_land_update<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_stopped() {
        next = ids::KAZOOIE_IDLE;
    }
    let next = kazooie_stand_next_state(world, player, next);
    world.set_state(player, next);
}

/// The landing's state table (`D_808008B4_bskazstill`, `bskazstill_entrypoint_8`).
#[doc(alias = "bskazstill_entrypoint_8")]
#[must_use]
pub fn kazooie_land_hook<W: KazooieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_state_exit::<W>,
        kazooie_land_enter::<W>,
        kazooie_land_update::<W>,
        kazooie_carrying_interrupt::<W>,
    )
}

/// The drone state's exit hook (`func_80800758_bskazstill`): the common exit, then the drone's.
#[doc(alias = "func_80800758_bskazstill")]
pub fn kazooie_drone_exit<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    leave_kazooie_state(world, player);
    world.drone_exit(player);
}

/// The drone state's enter hook (`func_80800780_bskazstill`): the common enter, then the drone's.
#[doc(alias = "func_80800780_bskazstill")]
pub fn kazooie_drone_enter<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    super::enter_kazooie_state(world, player);
    world.drone_enter(player);
}

/// The drone state's update hook (`func_808007A8_bskazstill`): the drone's.
#[doc(alias = "func_808007A8_bskazstill")]
pub fn kazooie_drone_update<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
}

/// The drone state's table (`D_808008C4_bskazstill`, `bskazstill_entrypoint_9`).
#[doc(alias = "bskazstill_entrypoint_9")]
#[must_use]
pub fn kazooie_drone_hook<W: KazooieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_drone_exit::<W>,
        kazooie_drone_enter::<W>,
        kazooie_drone_update::<W>,
        kazooie_drone_interrupt::<W>,
    )
}

/// The rest state's exit hook (`func_808007DC_bskazstill`): the rest's end, then the common exit.
#[doc(alias = "func_808007DC_bskazstill")]
pub fn kazooie_rest_exit<W: KazooieBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_kazooie_state(world, player);
}

/// The rest state's enter hook (`func_80800804_bskazstill`): the common enter, then the rest's.
#[doc(alias = "func_80800804_bskazstill")]
pub fn kazooie_rest_enter<W: KazooieBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    super::enter_kazooie_state(world, player);
    enter_rest(world, player);
}

/// The rest state's update hook (`func_8080082C_bskazstill`): once no control lock is in force the
/// state the rest ends in.
#[doc(alias = "func_8080082C_bskazstill")]
pub fn kazooie_rest_update<W: KazooieBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if update_rest(world, player) {
        next = state_after_rest(world, player);
    }
    <W as KazooieServices>::set_state(world, player, next);
}

/// The rest state's table (`D_808008D4_bskazstill`, `bskazstill_entrypoint_10`).
#[doc(alias = "bskazstill_entrypoint_10")]
#[must_use]
pub fn kazooie_rest_hook<W: KazooieBounds + RestBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_rest_exit::<W>,
        kazooie_rest_enter::<W>,
        kazooie_rest_update::<W>,
        kazooie_interrupt::<W>,
    )
}
