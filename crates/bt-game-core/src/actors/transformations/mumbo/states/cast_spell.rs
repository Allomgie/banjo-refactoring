//! `actors::transformations::mumbo::states::cast_spell` (TU `bs/mum/cast.c`, overlay
//! `bsmumcast`): Mumbo's cast of a spell (0x11E), started by the pad's request (interrupt 0x43).
//!
//! The phase is the scratch word +0x15C ([`CastPhase`], G7, O2): 1 raises the wand, 2 holds it
//! (the spell is asked for) until the cast is done, 3 lowers it; 4 only continues a cast already
//! running (entered with Mumbo casting). The setter stores the phase before its start (O7).

use super::common::{MumboBounds, enter_mumbo_session, leave_mumbo_session, row};
use crate::actors::player::{
    InterruptId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use crate::subsystems::progress::GameFlag;

impl GameFlag {
    /// Set while a spell has been asked for and not yet finished (`0x9DE`): the cast state sets
    /// it, the spell's target runs while it is set and clears it.
    pub const MUMBO_SPELL_ASKED: GameFlag = GameFlag(0x9DE);
    /// Set when the spell is done (`0x9DF`); the cast state clears it as it asks.
    pub const MUMBO_SPELL_DONE: GameFlag = GameFlag(0x9DF);
}

/// Mumbo's cast phases (the scratch word +0x15C): the original's `switch` has no `default`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CastPhase(pub u32);

impl CastPhase {
    /// The state's start: no phase yet.
    pub const NONE: Self = Self(0);
    /// The wand goes up.
    pub const RAISE: Self = Self(1);
    /// The wand is held until the spell is done.
    pub const HOLD: Self = Self(2);
    /// The wand goes down.
    pub const LOWER: Self = Self(3);
    /// A cast that is already running: the end of the lowering.
    pub const CONTINUE: Self = Self(4);
}

/// The animation indices, durations and the sound of the phases.
const RAISE_ANIMATION: (i32, f32) = (0xFC, 3.0);
const HOLD_ANIMATION: (i32, f32) = (0x4A1, 1.71);
const LOWER_ANIMATION: (i32, f32) = (0xFB, 3.0);
const CONTINUE_START: f32 = 0.9999;
const LOWER_SOUND: (i32, f32, i32) = (0x3FE, 1.0, 0x7FFF);
/// The music track of the spell, the fade's volume and time.
const SPELL_TRACK: i32 = 0x60;
const FADE: (i32, i32) = (0, 0x708);
/// The animation times: the hands change at `HANDS_TIME`, the spell bag's effect at `EFFECT_TIME`
/// (raise); the cue flag is set at `CUE_TIME` (lower).
const HANDS_TIME: f32 = 0.3608;
const EFFECT_TIME: f32 = 0.5;
const CUE_TIME: f32 = 0.2;
/// The flag the spell's actor sets when its cast is done, and the cue flag of the spell bag.
const CAST_CUE: GameFlag = GameFlag(0x9F3);
/// The interrupts the cast ignores: the code of the pad's own request among them.
const IGNORED: [InterruptId; 6] = [
    InterruptId(0x15),
    InterruptId(0x1C),
    InterruptId(0x1D),
    InterruptId(0x1E),
    InterruptId(0x25),
    InterruptId::CAST_SPELL,
];

/// Switches the cast to a phase (`func_80800000_bsmumcast`, K&R: the player comes from the
/// caller): the phase is stored first.
#[doc(alias = "func_80800000_bsmumcast")]
pub fn set_cast_phase<W: MumboBounds>(world: &mut W, player: PlayerSlot, phase: CastPhase) {
    world.player_mut(player).scratch.words[0] = phase.0;
    let settings = *world.animation_settings();
    match phase {
        CastPhase::RAISE => {
            world.player_mut(player).animation.play_once_smooth(
                &settings,
                RAISE_ANIMATION.0,
                RAISE_ANIMATION.1,
            );
            stand_still(world, player, 3);
        }
        CastPhase::HOLD => {
            world.player_mut(player).animation.play_loop_smooth(
                &settings,
                HOLD_ANIMATION.0,
                HOLD_ANIMATION.1,
            );
            world.players_mut().handover.set_mumbo_casting(1);
            world.start_spell_track(SPELL_TRACK);
            world.set_game_flag(GameFlag::MUMBO_SPELL_ASKED);
        }
        CastPhase::LOWER => {
            world.store_game_flag(GameFlag::MUMBO_SPELL_DONE, 0);
            world.player_mut(player).animation.play_once_smooth(
                &settings,
                LOWER_ANIMATION.0,
                LOWER_ANIMATION.1,
            );
            world.play_sound(player, LOWER_SOUND.0, LOWER_SOUND.1, LOWER_SOUND.2);
            world.fade_track(SPELL_TRACK, FADE.0, FADE.1);
            world.stop_track(SPELL_TRACK);
            world.players_mut().handover.set_mumbo_casting(0);
        }
        CastPhase::CONTINUE => {
            world.player_mut(player).animation.play_once_from(
                &settings,
                RAISE_ANIMATION.0,
                RAISE_ANIMATION.1,
                CONTINUE_START,
            );
            stand_still(world, player, 2);
            let block = world.player_mut(player);
            block.appearance.set_idle_hands(0);
            block.appearance.set_casting_hands(1);
        }
        _ => {}
    }
}

/// The modes of the phases that stand still (the physics mode differs: 3 and 2) and no speed.
fn stand_still<W: MumboBounds>(world: &mut W, player: PlayerSlot, turn: i32) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(turn),
        PlayerPhysicsMode(3),
    );
    let block = world.player_mut(player);
    block.physics.set_velocity(None);
    block.physics.set_target_speed(0.0);
}

/// The cast's exit (`bsmumcast_entrypoint_0`): the marker collides again, the hands as at rest,
/// the session's end.
#[doc(alias = "bsmumcast_entrypoint_0")]
pub fn cast_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    world.enable_marker_collision(player);
    let block = world.player_mut(player);
    block.appearance.set_casting_hands(0);
    block.appearance.set_idle_hands(1);
    leave_mumbo_session(world, player);
}

/// The cast's enter (`bsmumcast_entrypoint_1`): the session, turned to the interrupt's point;
/// a running cast goes on at the end of its lowering, a new one raises the wand.
#[doc(alias = "bsmumcast_entrypoint_1")]
pub fn cast_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    world.disable_marker_collision(player);
    let block = world.player_mut(player);
    let point = block.interrupt.position();
    block.turn_to_point(&point);
    block.scratch.words[0] = CastPhase::NONE.0;
    let phase = if world.players().handover.mumbo_casting() != 0 {
        CastPhase::CONTINUE
    } else {
        CastPhase::RAISE
    };
    set_cast_phase(world, player, phase);
}

/// The cast's interrupt (`bsmumcast_entrypoint_2`): the listed codes get no answer at all (the reply
/// stays as it was), the others get the default answer.
#[doc(alias = "bsmumcast_entrypoint_2")]
pub fn cast_interrupt<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    if IGNORED.contains(&world.player(player).state.interrupt()) {
        return;
    }
    world.answer_interrupt(player);
}

/// The cast's update (`bsmumcast_entrypoint_3`): by the phase; the end of the lowering leaves for
/// the idle, or for the cutscene's state when the player is locked.
#[doc(alias = "bsmumcast_entrypoint_3")]
pub fn cast_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    match CastPhase(world.player(player).scratch.words[0]) {
        CastPhase::RAISE => {
            if world.player(player).animation.is_stopped() {
                set_cast_phase(world, player, CastPhase::HOLD);
            }
            if world.player(player).animation.is_at(HANDS_TIME) {
                let block = world.player_mut(player);
                block.appearance.set_idle_hands(0);
                block.appearance.set_casting_hands(1);
            }
            if world.player(player).animation.is_at(EFFECT_TIME) {
                world.spell_bag_effect(player);
            }
        }
        CastPhase::HOLD => {
            if world.game_flag(GameFlag::MUMBO_SPELL_DONE) {
                set_cast_phase(world, player, CastPhase::LOWER);
            }
        }
        CastPhase::LOWER => {
            if world.player(player).animation.is_at(HANDS_TIME) {
                let block = world.player_mut(player);
                block.appearance.set_idle_hands(1);
                block.appearance.set_casting_hands(0);
            }
            if world.player(player).animation.is_at(CUE_TIME) {
                world.set_game_flag(CAST_CUE);
            }
            if world.player(player).animation.is_stopped() {
                next = if world.player(player).is_locked() {
                    world.cutscene_state(player)
                } else {
                    PlayerStateId::MUMBO_IDLE
                };
            }
        }
        CastPhase::CONTINUE => set_cast_phase(world, player, CastPhase::LOWER),
        _ => {}
    }
    world.set_state(player, next);
}

/// The cast's row of the state table (`bsmumcast_entrypoint_4`).
#[doc(alias = "bsmumcast_entrypoint_4")]
#[doc(alias = "_bsmumcast_entrypoint_4")]
pub fn cast_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, cast_exit, cast_enter, cast_update, cast_interrupt)
}
