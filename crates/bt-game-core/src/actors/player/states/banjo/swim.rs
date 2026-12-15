//! `actors::player::states::banjo::swim` (TU `bs/ban/swim.c`): Banjo under water when the pair is
//! split up.
//!
//! Four states of the dive session of `swim_underwater` (state class 11): the dive from the
//! surface ([`ids::BANJO_DIVE`], 0x6D) and the three paddles of rising speed
//! ([`BANJO_DIVE_PADDLE`] 0x81, [`ids::BANJO_DIVE_FASTER`] 0x82 and [`ids::BANJO_DIVE_FASTEST`]
//! 0x90). The TU's copies of the session's modes helper, of its start, of its end and of the exit
//! wrapper (`func_80800000_bsbanswim`, `func_80800030_bsbanswim`, `func_80800104_bsbanswim`,
//! `func_808001A8_bsbanswim`) are byte for byte the pair's and are not repeated: their aliases are
//! on [`set_swim_modes`], [`enter_dive_session`], [`leave_dive_session`] and [`session_exit`].
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; every hook takes the world and
//!   the slot. The bound is [`BanjoSwimBounds`]: the dive's bound ([`DiveBounds`]) and the narrow
//!   trait [`BanjoSwimServices`] for the two callees the paddles' session adds (whether the pair is
//!   split with nothing in the backpack, and the backpack's pose).
//! - The K&R calls without an argument (`baanim_getAnimCtrlPtr()`, `bs_getPreviousState()`,
//!   `bs_getNextState()`) still find the player in the argument register: the port passes it
//!   (category D).
//! - Float bit patterns the original passes as integer words to K&R callees (the animation's
//!   duration and start, the rates, the decays) are the floats they name.
//! - The paddle's enter passes the speed through a chain of 64-bit masks: it is a zero.
//! - The three paddles' updates are one function, `paddle_step`, with the literals in a
//!   `BanjoPaddle`; the three enters ([`paddle_enter`]) and the three exits ([`paddle_exit`])
//!   likewise. The paddle's own stroke keeps its state; the other two strokes switch to theirs.
//! - The dive from the surface is [`surface_dive_step`] with [`SurfaceDive::BANJO`].
//! - The state tables (`D_80800A30_bsbanswim` to `D_80800A60_bsbanswim`) are the four getters.

use crate::actors::player::movement::swim::SwimStroke;
use crate::actors::player::states::swim_underwater::ids::{BANJO_DIVE_PADDLE, OUT_OF_WATER};
use crate::actors::player::states::swim_underwater::{
    DiveBounds, SurfaceDive, answer_interrupt_hook, at, enter_dive_session, leave_dive_session,
    row, scratch, session_exit, set_swim_modes, steer_swim, stroke_of, surface_dive_step,
};
use crate::actors::player::{AbilityId, PlayerSlot, PlayerStateId, StateHook, StateScript};

/// The states this unit names (the numbers are the original's).
pub mod ids {
    use crate::actors::player::PlayerStateId;

    /// 0x6D: Banjo's dive from the surface (the pair is apart).
    pub const BANJO_DIVE: PlayerStateId = PlayerStateId(0x6D);
    /// 0x82: Banjo's faster paddle.
    pub const BANJO_DIVE_FASTER: PlayerStateId = PlayerStateId(0x82);
    /// 0x90: Banjo's fastest paddle.
    pub const BANJO_DIVE_FASTEST: PlayerStateId = PlayerStateId(0x90);
}

/// What the paddles' session asks of other owners' code beyond [`DiveBounds`]: one method per
/// original callee (the oracle stubs each at its address). A new narrow trait (note 12): the
/// concrete world forwards each method to its owner's function.
pub trait BanjoSwimServices {
    /// `func_8008E0E8`. Whether the pair is split and nothing rides in the backpack.
    fn swim_apart_and_backpack_free(&mut self, player: PlayerSlot) -> bool;
    /// `_bapackctrl_entrypoint_5`. How the backpack hangs (0 to 5).
    fn swim_set_backpack_pose(&mut self, player: PlayerSlot, pose: u32);
}

/// The bound of the four states.
pub trait BanjoSwimBounds: DiveBounds + BanjoSwimServices {}

impl<W> BanjoSwimBounds for W where W: DiveBounds + BanjoSwimServices {}

/// The ability the dive records (0x3F).
const DIVE_ABILITY: AbilityId = AbilityId(0x3F);
const DIVE_ANIMATION: i32 = 0x27D;
const PADDLE_ANIMATION: i32 = 0x27E;
const VOICE: i32 = 0x3FD;
/// The pose of the backpack while Banjo paddles alone, and the one it goes back to.
const PACK_PADDLING: u32 = 4;
const PACK_NORMAL: u32 = 3;

impl SurfaceDive {
    /// Banjo's dive: the descent ends at 0.37, the swim goes on at 300 with the decay 200 until
    /// 0.76.
    pub const BANJO: Self = Self {
        descend_until: 0.37,
        raise_speed: 300.0,
        decay: 200.0,
        swim_until: 0.76,
    };
}

/// T2. The literals in which the three paddles differ: the stroke that keeps the state, the speed
/// the swim is raised to on the frame the animation passes its point and on the others, and the
/// duration the enter gives the animation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BanjoPaddle {
    pub stroke: SwimStroke,
    pub boost_speed: f32,
    pub cruise_speed: f32,
    pub duration: f32,
}

impl BanjoPaddle {
    /// 0x81: the slow paddle (the first paddle button alone keeps it).
    pub const SLOW: Self = Self {
        stroke: SwimStroke::Glide,
        boost_speed: 320.0,
        cruise_speed: 250.0,
        duration: 1.0,
    };
    /// 0x82: the faster paddle (the second paddle button alone keeps it).
    pub const FASTER: Self = Self {
        stroke: SwimStroke::Paddle,
        boost_speed: 450.0,
        cruise_speed: 300.0,
        duration: 0.8,
    };
    /// 0x90: the fastest paddle (both buttons keep it).
    pub const FASTEST: Self = Self {
        stroke: SwimStroke::Fast,
        boost_speed: 600.0,
        cruise_speed: 400.0,
        duration: 0.7,
    };
}

/// The paddle a stroke other than none asks for.
fn paddle_state(stroke: SwimStroke) -> PlayerStateId {
    match stroke {
        SwimStroke::Glide => BANJO_DIVE_PADDLE,
        SwimStroke::Paddle => ids::BANJO_DIVE_FASTER,
        SwimStroke::Fast => ids::BANJO_DIVE_FASTEST,
        SwimStroke::None => PlayerStateId::NONE,
    }
}

// ----------------------------------------------------------------------------- the dive

/// The dive's enter hook (`func_808001C8_bsbanswim`): the move recorded, the animation once from
/// a tenth, the modes, the bounded turn, the session, the speed, the decay, the pitch's rate and
/// the descent's phase.
#[doc(alias = "func_808001C8_bsbanswim")]
pub fn dive_enter<W: BanjoSwimBounds>(world: &mut W, player: PlayerSlot) {
    world.use_ability(DIVE_ABILITY);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth_from(&settings, DIVE_ANIMATION, 1.7, 0.1);
    set_swim_modes(world, player);
    world.player_mut(player).yaw.set_bounded_speed(500.0, 5.0);
    enter_dive_session(world, player);
    world.raise_swim_speed(player, 0.0);
    world.set_swim_decay(player, 600.0);
    world.player_mut(player).pitch.set_rate(200.0, 2.5);
    scratch::set_dive_phase(&mut world.player_mut(player).scratch, 0);
}

/// The dive's update hook (`func_8080025C_bsbanswim`): the descent and the swim
/// ([`surface_dive_step`]), the sound at a point, out of water.
#[doc(alias = "func_8080025C_bsbanswim")]
pub fn dive_update<W: BanjoSwimBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = surface_dive_step(world, player, &SurfaceDive::BANJO);
    if at(world, player, 0.6) {
        world.play_voice(player, VOICE, 1.0);
    }
    if !world.in_water(player) {
        next = OUT_OF_WATER;
    }
    world.set_state(player, next);
}

// ------------------------------------------------------------------- the paddles' session

/// Whether a state is one of the three paddles (`func_80800390_bsbanswim`).
#[doc(alias = "func_80800390_bsbanswim")]
#[must_use]
pub fn is_paddle_state(state: PlayerStateId) -> bool {
    state == BANJO_DIVE_PADDLE
        || state == ids::BANJO_DIVE_FASTER
        || state == ids::BANJO_DIVE_FASTEST
}

/// The paddles' session's end, unless the next state is a paddle (`func_808003BC_bsbanswim`): the
/// backpack's pose back when the pair is split with the backpack free, then the dive session's end.
#[doc(alias = "func_808003BC_bsbanswim")]
pub fn leave_paddle_session<W: BanjoSwimBounds>(world: &mut W, player: PlayerSlot) {
    let next = world.player(player).state.next();
    if is_paddle_state(next) {
        return;
    }
    if world.swim_apart_and_backpack_free(player) {
        world.swim_set_backpack_pose(player, PACK_NORMAL);
    }
    leave_dive_session(world, player);
}

/// The paddles' session's start, unless the previous state is a paddle
/// (`func_8080040C_bsbanswim`): the stroke's animation in a loop, the modes, the dive session, the
/// speed, the decay, the approach rate and the backpack's pose when the pair is split with the
/// backpack free.
#[doc(alias = "func_8080040C_bsbanswim")]
pub fn enter_paddle_session<W: BanjoSwimBounds>(world: &mut W, player: PlayerSlot) {
    let previous = world.player(player).state.previous();
    if is_paddle_state(previous) {
        return;
    }
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, PADDLE_ANIMATION, 0.75);
    set_swim_modes(world, player);
    enter_dive_session(world, player);
    world.raise_swim_speed(player, 0.0);
    world.set_swim_decay(player, 600.0);
    world.player_mut(player).physics.set_approach_rate(2.0);
    if world.swim_apart_and_backpack_free(player) {
        world.swim_set_backpack_pose(player, PACK_PADDLING);
    }
}

/// The three paddles' exit (`func_8080049C_bsbanswim`, `func_80800670_bsbanswim`,
/// `func_80800848_bsbanswim`; byte-identical K&R wrappers): the session's end.
#[doc(alias = "func_8080049C_bsbanswim")]
#[doc(alias = "func_80800670_bsbanswim")]
#[doc(alias = "func_80800848_bsbanswim")]
pub fn paddle_exit<W: BanjoSwimBounds>(world: &mut W, player: PlayerSlot) {
    leave_paddle_session(world, player);
}

// ------------------------------------------------------------------------- the paddles

/// The enter of a paddle: the session, then the animation's duration.
fn begin_paddle<W: BanjoSwimBounds>(world: &mut W, player: PlayerSlot, paddle: &BanjoPaddle) {
    enter_paddle_session(world, player);
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_duration(paddle.duration);
}

/// The slow paddle's enter hook (`func_808004BC_bsbanswim`).
#[doc(alias = "func_808004BC_bsbanswim")]
pub fn paddle_enter<W: BanjoSwimBounds>(world: &mut W, player: PlayerSlot) {
    begin_paddle(world, player, &BanjoPaddle::SLOW);
}

/// The faster paddle's enter hook (`func_80800690_bsbanswim`).
#[doc(alias = "func_80800690_bsbanswim")]
pub fn paddle_faster_enter<W: BanjoSwimBounds>(world: &mut W, player: PlayerSlot) {
    begin_paddle(world, player, &BanjoPaddle::FASTER);
}

/// The fastest paddle's enter hook (`func_80800868_bsbanswim`).
#[doc(alias = "func_80800868_bsbanswim")]
pub fn paddle_fastest_enter<W: BanjoSwimBounds>(world: &mut W, player: PlayerSlot) {
    begin_paddle(world, player, &BanjoPaddle::FASTEST);
}

/// A frame of a paddle: steer, pitch and push; the swim raised to the boost speed on the frame the
/// animation passes its point and else to the cruise speed; the two strokes' sounds; the stroke
/// the buttons ask for (the paddle's own keeps the state, another one switches to its paddle, none
/// goes idle at the animation's end); then swimming high (the swim state) and out of water (1).
fn paddle_step<W: BanjoSwimBounds>(world: &mut W, player: PlayerSlot, paddle: &BanjoPaddle) {
    let mut next = PlayerStateId::NONE;
    steer_swim(world, player);
    if at(world, player, 0.512) {
        world.raise_swim_speed(player, paddle.boost_speed);
    } else {
        world.raise_swim_speed(player, paddle.cruise_speed);
    }
    if at(world, player, 0.17) {
        world.play_voice_with_volume(player, VOICE, 1.9, 10000);
    }
    if at(world, player, 0.67) {
        world.play_voice_with_volume(player, VOICE, 1.7, 10000);
    }
    let stroke = stroke_of(world, player);
    if stroke == SwimStroke::None {
        if at(world, player, 0.99) {
            next = PlayerStateId::DIVE_IDLE;
        }
    } else if stroke != paddle.stroke {
        next = paddle_state(stroke);
    }
    if world.swimming_high(player) {
        next = PlayerStateId::SWIM;
    }
    if !world.in_water(player) {
        next = OUT_OF_WATER;
    }
    world.set_state(player, next);
}

/// The slow paddle's update hook (`func_808004F4_bsbanswim`).
#[doc(alias = "func_808004F4_bsbanswim")]
pub fn paddle_update<W: BanjoSwimBounds>(world: &mut W, player: PlayerSlot) {
    paddle_step(world, player, &BanjoPaddle::SLOW);
}

/// The faster paddle's update hook (`func_808006CC_bsbanswim`).
#[doc(alias = "func_808006CC_bsbanswim")]
pub fn paddle_faster_update<W: BanjoSwimBounds>(world: &mut W, player: PlayerSlot) {
    paddle_step(world, player, &BanjoPaddle::FASTER);
}

/// The fastest paddle's update hook (`func_808008A4_bsbanswim`).
#[doc(alias = "func_808008A4_bsbanswim")]
pub fn paddle_fastest_update<W: BanjoSwimBounds>(world: &mut W, player: PlayerSlot) {
    paddle_step(world, player, &BanjoPaddle::FASTEST);
}

// ---------------------------------------------------------------------------- the getters

/// The dive's table (`D_80800A30_bsbanswim`, `bsbanswim_entrypoint_0`).
#[doc(alias = "bsbanswim_entrypoint_0")]
#[doc(alias = "_bsbanswim_entrypoint_0")]
#[must_use]
pub fn dive_hook<W: BanjoSwimBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        session_exit::<W>,
        dive_enter::<W>,
        dive_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The slow paddle's table (`D_80800A40_bsbanswim`, `bsbanswim_entrypoint_1`).
#[doc(alias = "bsbanswim_entrypoint_1")]
#[doc(alias = "_bsbanswim_entrypoint_1")]
#[must_use]
pub fn paddle_hook<W: BanjoSwimBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        paddle_exit::<W>,
        paddle_enter::<W>,
        paddle_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The faster paddle's table (`D_80800A50_bsbanswim`, `bsbanswim_entrypoint_2`).
#[doc(alias = "bsbanswim_entrypoint_2")]
#[doc(alias = "_bsbanswim_entrypoint_2")]
#[must_use]
pub fn paddle_faster_hook<W: BanjoSwimBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        paddle_exit::<W>,
        paddle_faster_enter::<W>,
        paddle_faster_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The fastest paddle's table (`D_80800A60_bsbanswim`, `bsbanswim_entrypoint_3`).
#[doc(alias = "bsbanswim_entrypoint_3")]
#[doc(alias = "_bsbanswim_entrypoint_3")]
#[must_use]
pub fn paddle_fastest_hook<W: BanjoSwimBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        paddle_exit::<W>,
        paddle_fastest_enter::<W>,
        paddle_fastest_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod world;
