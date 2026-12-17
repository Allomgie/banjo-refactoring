//! `actors::player::states::ow` (TU `bs/ow.c`, overlay `bsow`): Banjo-Kazooie's light hurt
//! knockback (state 0x0E): the bounce of 4c-4's knockback with the hurt animation, the eyes
//! opening, the steering while the player is thrown, then the stand, the tumbling fall or the
//! water. The heavier knockback of `rebound` shares its services ([`BounceServices`]).
//!
//! Equivalence decisions:
//! - The knockback is the bounce of `ba/bounce` (4c-4): its entries are the methods of
//!   [`BounceServices`], one per original callee, with the original named in each doc.
//! - The state table (`D_80800150_bsow`) is the getter [`ow_hook`]; its interrupt entry is
//!   `func_80099AA8` ([`StateAnswers::answer_interrupt_later`]).

use super::answers::StateAnswers;
use super::jump::JumpBounds;
use super::kazooie::hook_of;
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};

/// What the two knockbacks ask of the bounce of 4c-4 (one method per original callee).
pub trait BounceServices {
    /// `_babounce_entrypoint_4`. Starts a knockback of a mode (1 light, 2 heavy). Stands for
    /// `start_knockback`.
    fn start_knockback(&mut self, player: PlayerSlot, mode: i32);
    /// `_babounce_entrypoint_5`. Plays a knockback's animation up to a point of its range.
    /// Stands for `play_knockback_animation`.
    fn play_knockback_animation(&mut self, player: PlayerSlot, animation: i32, range_end: f32);
    /// `_babounce_entrypoint_1`. The phase of the knockback (2 once the player lands). Stands for
    /// the knockback's `phase`.
    fn knockback_phase(&mut self, player: PlayerSlot) -> i32;
    /// `_babounce_entrypoint_2`. Whether the player was thrown into the air. Stands for
    /// `knocked_into_air`.
    fn knocked_into_air(&mut self, player: PlayerSlot) -> bool;
    /// `_babounce_entrypoint_9`. Whether the knockback is over. Stands for `knockback_done`.
    fn knockback_done(&mut self, player: PlayerSlot) -> bool;
    /// `_babounce_entrypoint_3`. Ends the knockback. Stands for `end_knockback`.
    fn end_knockback(&mut self, player: PlayerSlot);
    /// `func_800951B4`. Opens both eyes at once.
    fn open_eyes(&mut self, player: PlayerSlot);
}

/// The bound of the two knockbacks' functions.
pub trait BounceBounds: JumpBounds + BounceServices {}

impl<W> BounceBounds for W where W: JumpBounds + BounceServices {}

/// The hurt animation (`ASSET_4D`).
const OW_ANIMATION: i32 = 0x4D;

/// The states: the stand, the tumbling fall and the water's landing.
const STAND_STATE: PlayerStateId = PlayerStateId(0x01);
const FALL_DAMAGE_STATE: PlayerStateId = PlayerStateId(0x3D);
const WATER_STATE: PlayerStateId = PlayerStateId(0x4C);

/// The ow's enter hook (`bsow_entrypoint_0`, F11, C14): the light knockback and its animation.
#[doc(alias = "bsow_entrypoint_0")]
pub fn ow_enter<W: BounceBounds>(world: &mut W, player: PlayerSlot) {
    world.start_knockback(player, 1);
    world.play_knockback_animation(player, OW_ANIMATION, 0.5344);
}

/// The ow's update hook (`bsow_entrypoint_1`): the eyes open at 0.3 of the animation, the player
/// steers while thrown, the stand when the knockback is over; in its second phase the damage
/// ahead ends in the tumbling fall and the water, with the player not rising, in the landing.
#[doc(alias = "bsow_entrypoint_1")]
pub fn ow_update<W: BounceBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.3) {
        world.open_eyes(player);
    }
    if world.knocked_into_air(player) {
        world.apply_walk_speed(player);
    }
    if world.knockback_done(player) {
        next = STAND_STATE;
    }
    if world.knockback_phase(player) == 2 {
        if world.will_take_fall_damage(player) {
            next = FALL_DAMAGE_STATE;
        }
        if world.in_water(player) && world.player(player).physics.vertical_velocity() <= 0.0 {
            next = WATER_STATE;
        }
    }
    world.set_state(player, next);
}

/// The ow's exit hook (`bsow_entrypoint_2`): the knockback ends.
#[doc(alias = "bsow_entrypoint_2")]
pub fn ow_exit<W: BounceBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
}

/// The ow's state table (`D_80800150_bsow`, `bsow_entrypoint_3`).
#[doc(alias = "bsow_entrypoint_3")]
#[must_use]
pub fn ow_hook<W: BounceBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        ow_exit::<W>,
        ow_enter::<W>,
        ow_update::<W>,
        <W as StateAnswers>::answer_interrupt_later,
    )
}

#[cfg(test)]
pub(crate) mod probe {
    use super::*;
    use crate::actors::player::states::beak_barge::probe::AttackProbe;
    use crate::actors::player::states::jump::probe::answer;

    impl BounceServices for AttackProbe {
        fn start_knockback(&mut self, _: PlayerSlot, mode: i32) {
            self.log.push(format!("start_knockback{:?}", (mode,)));
        }
        fn play_knockback_animation(&mut self, _: PlayerSlot, animation: i32, range_end: f32) {
            self.log.push(format!(
                "play_knockback_animation{:?}",
                (animation, range_end)
            ));
        }
        fn knockback_phase(&mut self, _: PlayerSlot) -> i32 {
            self.log.push("knockback_phase".to_string());
            answer("knockback_phase") as i32
        }
        fn knocked_into_air(&mut self, _: PlayerSlot) -> bool {
            self.log.push("knocked_into_air".to_string());
            answer("knocked_into_air") != 0
        }
        fn knockback_done(&mut self, _: PlayerSlot) -> bool {
            self.log.push("knockback_done".to_string());
            answer("knockback_done") != 0
        }
        fn end_knockback(&mut self, _: PlayerSlot) {
            self.log.push("end_knockback".to_string());
        }
        fn open_eyes(&mut self, _: PlayerSlot) {
            self.log.push("open_eyes".to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::jump::probe::{clear_answers, set_answer};
    use super::*;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};

    fn fresh() -> AttackProbe {
        clear_answers();
        AttackProbe::new()
    }

    #[test]
    fn the_enter_starts_the_light_knockback_with_its_animation() {
        let mut probe = fresh();
        ow_enter(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                format!("start_knockback{:?}", (1,)),
                format!("play_knockback_animation{:?}", (0x4D, 0.5344_f32)),
            ]
        );
    }

    #[test]
    fn the_player_steers_while_thrown_and_stands_when_the_knockback_is_over() {
        let mut probe = fresh();
        set_answer("knocked_into_air", 1);
        set_answer("knockback_done", 1);
        ow_update(&mut probe, SLOT);
        assert_eq!(probe.calls("apply_walk_speed").len(), 1);
        assert_eq!(probe.calls("set_state"), ["set_state(PlayerStateId(1),)"]);
    }

    #[test]
    fn the_second_phase_asks_the_damage_ahead_and_the_water() {
        let mut probe = fresh();
        set_answer("knockback_phase", 2);
        ow_update(&mut probe, SLOT);
        assert_eq!(probe.calls("will_take_fall_damage").len(), 1);
        assert_eq!(probe.calls("in_water").len(), 1);
        let mut probe = fresh();
        set_answer("knockback_phase", 1);
        ow_update(&mut probe, SLOT);
        assert!(probe.calls("will_take_fall_damage").is_empty());
        assert!(probe.calls("in_water").is_empty());
    }

    #[test]
    fn the_exit_ends_the_knockback() {
        let mut probe = fresh();
        ow_exit(&mut probe, SLOT);
        assert_eq!(probe.log, ["end_knockback"]);
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(ow_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, ow_exit::<P>));
        assert!(is(StateScript::Enter, ow_enter::<P>));
        assert!(is(StateScript::Update, ow_update::<P>));
        assert!(is(
            StateScript::Interrupt,
            <P as StateAnswers>::answer_interrupt_later
        ));
    }
}
