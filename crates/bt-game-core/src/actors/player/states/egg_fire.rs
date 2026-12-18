//! `actors::player::states::egg_fire` (TUs `bs/beggass.c`, `bs/begghead.c`; overlays `bsbeggass`,
//! `bsbegghead`): the pair's two egg states, fired from the rear (the "egg ass", state 0x0A) and
//! from the beak (the "egg head", state 0x09), and the shared helpers of the four egg states of
//! the cluster: Kazooie's two ([`kazooie::egg_fire`](super::kazooie::egg_fire)) are copies with
//! another animation, other marks and offsets. One parameterised module (INTERFACE §6.1, plan T2
//! and T3): [`EggFire`] says who fires and from where, the three helpers (`enter_egg_fire`,
//! `update_egg_fire`, `exit_egg_fire`) do the work, and each state's hooks are thin entries.
//! The module replaces the mapping's `states::egg_ass` and `states::egg_head` (plan N2).
//!
//! Equivalence decisions:
//! - The scratch words are the state's: word 0 the eggs queued, word 1 the eggs played so far,
//!   word 2 the kind the selection gave at entry (raw; the services take an [`EggKind`] built at
//!   the call).
//! - The queue is `min(queued + 1, burst(kind))` on `i32` (`func_800F1418` of the original, a
//!   leaf of the main code); the burst is the byte the shot table gives.
//! - The marks are the floats of the original (`anctrl_isAt`'s second argument), the offsets the
//!   floats of the calls; the four variants differ in them, in the repeat's start (and in
//!   Kazooie's rear egg in the repeat's duration), in the states they go to and in the table's
//!   interrupt entry, and nowhere else.
//! - A fall far, the decision and the state change come after the firing, in the original's order.
//! - Calls into other owners' code are services ([`EggFireServices`], [`CrouchServices`]), one
//!   method per original callee, stubbed one by one in the verification; the crouch's move
//!   table (another overlay) is reached through them too.

use super::crouch::{CrouchBounds, CrouchServices, Rider, ids};
use super::kazooie::{KazooieServices, held, hook_of, scratch_word, set_scratch_word};
use crate::actors::player::input::Intent;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    AbilityId, EggKind, PlayerAnimUpdateMode, PlayerIntentId, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::min_i32;
use bt_input::mapping::ControllerButton;

/// The ability the firing spends (`func_800C6DA0(0x43)`).
const EGG_ABILITY: AbilityId = AbilityId(0x43);

/// T2. From where the egg leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EggEnd {
    /// From the rear (a poop egg).
    Rear,
    /// From the beak (a shot egg).
    Beak,
}

/// T3. Which of the four egg states a helper works for: who fires and from where.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EggFire {
    /// The pair or Kazooie alone.
    pub rider: Rider,
    /// From the rear or from the beak.
    pub end: EggEnd,
}

impl EggFire {
    /// The pair's rear egg (state 0x0A).
    pub const PAIR_REAR: Self = Self {
        rider: Rider::Pair,
        end: EggEnd::Rear,
    };
    /// The pair's beak egg (state 0x09).
    pub const PAIR_BEAK: Self = Self {
        rider: Rider::Pair,
        end: EggEnd::Beak,
    };
    /// Kazooie's rear egg (state 0x68).
    pub const KAZOOIE_REAR: Self = Self {
        rider: Rider::Kazooie,
        end: EggEnd::Rear,
    };
    /// Kazooie's beak egg (state 0x67).
    pub const KAZOOIE_BEAK: Self = Self {
        rider: Rider::Kazooie,
        end: EggEnd::Beak,
    };

    /// The animation the state plays once.
    fn animation(self) -> i32 {
        match (self.rider, self.end) {
            (Rider::Pair, EggEnd::Rear) => 0x2B,
            (Rider::Pair, EggEnd::Beak) => 0x2A,
            (Rider::Kazooie, EggEnd::Rear) => 0x28E,
            (Rider::Kazooie, EggEnd::Beak) => 0x28D,
        }
    }

    /// The animation's duration.
    fn duration(self) -> f32 {
        match self.rider {
            Rider::Pair => 1.0,
            Rider::Kazooie => 0.75,
        }
    }

    /// The intent the state switches off while it runs (bits of `bainput_enable`).
    fn disabled_intent(self) -> PlayerIntentId {
        match self.end {
            EggEnd::Rear => PlayerIntentId::EXIT_FIRST_PERSON,
            EggEnd::Beak => PlayerIntentId::ENTER_FIRST_PERSON,
        }
    }

    /// The intent that queues one more egg.
    fn intent(self) -> Intent {
        match self.end {
            EggEnd::Rear => Intent::PoopEgg,
            EggEnd::Beak => Intent::ShootEgg,
        }
    }

    /// The state the fall far goes to.
    fn fall_state(self) -> PlayerStateId {
        match self.rider {
            Rider::Pair => ids::FALL,
            Rider::Kazooie => ids::KAZOOIE_FALL,
        }
    }

    /// The crouch the state goes back to when its animation has stopped with Z held.
    fn crouch_state(self) -> PlayerStateId {
        match self.rider {
            Rider::Pair => ids::CROUCH,
            Rider::Kazooie => ids::KAZOOIE_CROUCH,
        }
    }

    /// The idle the state goes to when its animation has stopped.
    fn idle_state(self) -> PlayerStateId {
        match self.rider {
            Rider::Pair => ids::IDLE,
            Rider::Kazooie => ids::KAZOOIE_IDLE,
        }
    }

    /// The animation time past which the crouch's move table is asked.
    fn threshold(self) -> f32 {
        match self.end {
            EggEnd::Rear => 0.6,
            EggEnd::Beak => 0.65,
        }
    }

    /// The mark at which the egg is repeated while eggs are queued, and the start it restarts
    /// from.
    fn repeat(self) -> (f32, f32) {
        match (self.rider, self.end) {
            (Rider::Pair, EggEnd::Rear) => (0.4885, 0.349),
            (Rider::Pair, EggEnd::Beak) => (0.5919, 0.3878),
            (Rider::Kazooie, EggEnd::Rear) => (0.6, 0.32),
            (Rider::Kazooie, EggEnd::Beak) => (0.55, 0.32),
        }
    }
}

/// What the egg states ask of other owners' code: one method per original callee (the oracle
/// stubs each at its address), beside [`CrouchServices`] and the family's services.
pub trait EggFireServices {
    /// `func_80094BC0`. The eggs left in the supply of the selected kind.
    fn egg_supply(&mut self, player: PlayerSlot) -> i32;
    /// `func_80094510`. The kind of egg the selection points at.
    fn selected_egg(&mut self, player: PlayerSlot) -> EggKind;
    /// `func_800944E0`. How many eggs one burst of a kind holds at most.
    fn egg_burst(&mut self, player: PlayerSlot, kind: EggKind) -> i32;
    /// `_baeggsetup_entrypoint_9`. The sound of laying an egg.
    fn play_laying_sound(&mut self, player: PlayerSlot);
    /// `_baeggsetup_entrypoint_2`. Lays an egg behind the player: its kind, the height and the
    /// distance.
    fn lay_egg(&mut self, player: PlayerSlot, kind: EggKind, height: f32, distance: f32);
    /// `_baeggsetup_entrypoint_10`. The sound of the beak opening.
    fn play_launch_sound(&mut self, player: PlayerSlot);
    /// `_baeggsetup_entrypoint_8`. The sound of a kind of egg.
    fn play_kind_sound(&mut self, player: PlayerSlot, kind: EggKind);
    /// `_baeggsetup_entrypoint_5`. Shoots an egg out of the beak: its kind and two offsets.
    fn shoot_egg(&mut self, player: PlayerSlot, kind: EggKind, forward: f32, up: f32);
    /// `_bscrouch_entrypoint_4`. The pair's crouch's move table (another overlay).
    fn pair_crouch_moves(&mut self, player: PlayerSlot, next: PlayerStateId) -> PlayerStateId;
    /// `_bskazcrouch_entrypoint_0`. Kazooie's crouch's move table (another overlay).
    fn kazooie_crouch_moves(&mut self, player: PlayerSlot, next: PlayerStateId) -> PlayerStateId;
}

/// The bound of the module: the crouch's bound and the egg states' services.
pub trait EggFireBounds: CrouchBounds + EggFireServices {}

impl<W> EggFireBounds for W where W: CrouchBounds + EggFireServices {}

/// The enter of the four egg states: Kazooie's session first, the animation once, the modes, the
/// stop, the pose of the beak or the expression, the queue (one egg queued, one played), the
/// kind the selection gives, and the intent the state switches off.
pub(crate) fn enter_egg_fire<W: EggFireBounds>(world: &mut W, player: PlayerSlot, fire: EggFire) {
    if fire.rider == Rider::Kazooie {
        world.enter_kazooie_session(player);
    }
    let settings = KazooieServices::animation_settings(world);
    world
        .player_mut(player)
        .animation
        .play_once(&settings, fire.animation(), fire.duration());
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(3),
    );
    let block = world.player_mut(player);
    block.yaw.set_bounded_speed(350.0, 14.0);
    block.physics.set_target_speed(0.0);
    match fire.end {
        EggEnd::Rear => block.appearance.set_beak_pose(1),
        EggEnd::Beak => block.appearance.set_expression(1),
    }
    set_scratch_word(world, player, 1, 1);
    set_scratch_word(world, player, 0, 1);
    let kind = EggFireServices::selected_egg(world, player);
    set_scratch_word(world, player, 2, u32::from(kind.0));
    world
        .player_mut(player)
        .action_input
        .enable(fire.disabled_intent(), false);
}

/// The kind the state fires (scratch word 2, as the selection gave it at entry).
fn egg_kind<W: EggFireBounds>(world: &W, player: PlayerSlot) -> EggKind {
    EggKind(scratch_word(world, player, 2) as u8)
}

/// A frame of the four egg states: one more egg is queued when the intent asks and the supply
/// allows (never above the burst), the eggs leave at the animation's marks and the animation
/// restarts for the next queued egg, then the fall, the crouch and the idle decide.
pub(crate) fn update_egg_fire<W: EggFireBounds>(world: &mut W, player: PlayerSlot, fire: EggFire) {
    let has_eggs = EggFireServices::egg_supply(world, player) != 0;
    if CrouchServices::wants_move(world, player, fire.intent())
        && CrouchServices::can_fire_egg(world, player)
    {
        let kind = egg_kind(world, player);
        let burst = EggFireServices::egg_burst(world, player, kind);
        let queued = scratch_word(world, player, 0) as i32;
        set_scratch_word(
            world,
            player,
            0,
            min_i32(queued.wrapping_add(1), burst) as u32,
        );
    }
    if has_eggs {
        fire_at_marks(world, player, fire);
        repeat_when_queued(world, player, fire);
    }
    let mut next = PlayerStateId::NONE;
    if KazooieServices::is_falling_far(world, player) {
        next = fire.fall_state();
    }
    if held(world, player, ControllerButton::Z) {
        if world.player(player).animation.controller().is_stopped() {
            next = fire.crouch_state();
        }
        if fire.threshold()
            < world
                .player(player)
                .animation
                .controller()
                .animation_timer()
        {
            next = match fire.rider {
                Rider::Pair => EggFireServices::pair_crouch_moves(world, player, next),
                Rider::Kazooie => EggFireServices::kazooie_crouch_moves(world, player, next),
            };
        }
    } else if world.player(player).animation.controller().is_stopped() {
        next = fire.idle_state();
    }
    KazooieServices::set_state(world, player, next);
}

/// Whether the animation passed a mark in this frame.
fn passed<W: EggFireBounds>(world: &W, player: PlayerSlot, mark: f32) -> bool {
    world.player(player).animation.controller().has_passed(mark)
}

/// The eggs leave at the marks of the animation: the rear egg is laid at one mark, the beak egg
/// opens the beak, sounds its kind and is shot at three.
fn fire_at_marks<W: EggFireBounds>(world: &mut W, player: PlayerSlot, fire: EggFire) {
    let kind = egg_kind(world, player);
    match fire.end {
        EggEnd::Rear => {
            let (mark, height, distance) = match fire.rider {
                Rider::Pair => (0.3837, 60.0, -18.0),
                Rider::Kazooie => (0.38, 45.0, 25.0),
            };
            if passed(world, player, mark) {
                EggFireServices::play_laying_sound(world, player);
                EggFireServices::lay_egg(world, player, kind, height, distance);
                KazooieServices::use_ability(world, EGG_ABILITY);
            }
        }
        EggEnd::Beak => {
            let (shot_mark, forward, up) = match fire.rider {
                Rider::Pair => (0.4704, 80.0, 120.0),
                Rider::Kazooie => (0.43, 33.0, 80.0),
            };
            if passed(world, player, 0.1) {
                EggFireServices::play_launch_sound(world, player);
            }
            if passed(world, player, 0.4) {
                EggFireServices::play_kind_sound(world, player, kind);
            }
            if passed(world, player, shot_mark) {
                EggFireServices::shoot_egg(world, player, kind, forward, up);
                KazooieServices::use_ability(world, EGG_ABILITY);
            }
        }
    }
}

/// At the repeat's mark, with eggs still queued, the animation starts again from the repeat's
/// start and one more egg counts as played (Kazooie's rear egg also sets the duration first).
fn repeat_when_queued<W: EggFireBounds>(world: &mut W, player: PlayerSlot, fire: EggFire) {
    let (mark, start) = fire.repeat();
    if passed(world, player, mark)
        && scratch_word(world, player, 1) < scratch_word(world, player, 0)
    {
        let controller = world.player_mut(player).animation.controller_mut();
        if fire == EggFire::KAZOOIE_REAR {
            controller.set_duration(0.498_214_22);
        }
        controller.set_start(start);
        controller.start();
        let played = scratch_word(world, player, 1);
        set_scratch_word(world, player, 1, played.wrapping_add(1));
    }
}

/// The exit of the four egg states: the intent on again, the gravity back, the pose of the beak or
/// the expression away, and Kazooie's session's exit last.
pub(crate) fn exit_egg_fire<W: EggFireBounds>(world: &mut W, player: PlayerSlot, fire: EggFire) {
    world
        .player_mut(player)
        .action_input
        .enable(fire.disabled_intent(), true);
    KazooieServices::reset_gravity(world, player);
    let block = world.player_mut(player);
    match fire.end {
        EggEnd::Rear => block.appearance.set_beak_pose(0),
        EggEnd::Beak => block.appearance.set_expression(0),
    }
    if fire.rider == Rider::Kazooie {
        world.leave_kazooie_session(player);
    }
}

/// The interrupt entry of the pair's egg rows (`func_8009AB78`, 4c's).
pub fn egg_interrupt<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    StateAnswers::answer_interrupt_carrying(world, player);
}

/// The enter hook of the pair's rear egg.
#[doc(alias = "bsbeggass_entrypoint_0")]
#[doc(alias = "_bsbeggass_entrypoint_0")]
pub fn egg_ass_enter<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    enter_egg_fire(world, player, EggFire::PAIR_REAR);
}

/// The update hook of the pair's rear egg.
#[doc(alias = "bsbeggass_entrypoint_1")]
#[doc(alias = "_bsbeggass_entrypoint_1")]
pub fn egg_ass_update<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    update_egg_fire(world, player, EggFire::PAIR_REAR);
}

/// The exit hook of the pair's rear egg.
#[doc(alias = "bsbeggass_entrypoint_2")]
#[doc(alias = "_bsbeggass_entrypoint_2")]
pub fn egg_ass_exit<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    exit_egg_fire(world, player, EggFire::PAIR_REAR);
}

/// The pair's rear egg's row of the state table (`D_808002A0_bsbeggass`).
#[doc(alias = "bsbeggass_entrypoint_3")]
#[doc(alias = "_bsbeggass_entrypoint_3")]
#[must_use]
pub fn egg_ass_hook<W: EggFireBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        egg_ass_exit::<W>,
        egg_ass_enter::<W>,
        egg_ass_update::<W>,
        egg_interrupt::<W>,
    )
}

/// The enter hook of the pair's beak egg.
#[doc(alias = "bsbegghead_entrypoint_0")]
#[doc(alias = "_bsbegghead_entrypoint_0")]
pub fn egg_head_enter<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    enter_egg_fire(world, player, EggFire::PAIR_BEAK);
}

/// The update hook of the pair's beak egg.
#[doc(alias = "bsbegghead_entrypoint_1")]
#[doc(alias = "_bsbegghead_entrypoint_1")]
pub fn egg_head_update<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    update_egg_fire(world, player, EggFire::PAIR_BEAK);
}

/// The exit hook of the pair's beak egg.
#[doc(alias = "bsbegghead_entrypoint_2")]
#[doc(alias = "_bsbegghead_entrypoint_2")]
pub fn egg_head_exit<W: EggFireBounds>(world: &mut W, player: PlayerSlot) {
    exit_egg_fire(world, player, EggFire::PAIR_BEAK);
}

/// The pair's beak egg's row of the state table (`D_808002E0_bsbegghead`).
#[doc(alias = "bsbegghead_entrypoint_3")]
#[doc(alias = "_bsbegghead_entrypoint_3")]
#[must_use]
pub fn egg_head_hook<W: EggFireBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        egg_head_exit::<W>,
        egg_head_enter::<W>,
        egg_head_update::<W>,
        egg_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests;
