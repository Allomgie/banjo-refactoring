//! `actors::player::states::twirl` (TU `bs/twirl.c`, overlay `bstwirl`): the pair's twirl (0x31),
//! a spinning dash of 1.3 seconds at a target speed of 600 that ends in the landing (0x20), the
//! fall (0x2F), the landing in water (0x4C) or a jump.
//!
//! Equivalence decisions:
//! - The twirl sets the flag 0x29 (`TWIRLING`) on its enter and clears it on its exit; the
//!   original names no other use of it here.
//! - The voice of the enter is one of two clips, chosen by a random number below 0.5.
//! - The state table (`D_808002C0_bstwirl`) is the getter [`twirl_hook`].

use super::answers::StateAnswers;
use super::beak_barge::AttackServices;
use super::kazooie::hook_of;
use super::walk::WalkServices;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    PlayersState, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_input::mapping::ControllerButton;

/// What the twirl asks of other owners' code beside [`AttackServices`] and [`WalkServices`].
pub trait TwirlServices {
    /// `func_800DC0C0`. A random number in [0, 1).
    fn next_unit(&mut self) -> f32;
}

/// The bound of the twirl's functions.
pub trait TwirlBounds: PlayersState + AttackServices + WalkServices + TwirlServices {}

impl<W> TwirlBounds for W where W: PlayersState + AttackServices + WalkServices + TwirlServices {}

/// The flag the twirl keeps set while it lasts (`baflag_set(self, 0x29)`).
const TWIRLING: PlayerFlagId = PlayerFlagId(0x29);
/// The ability the twirl marks as used on its exit.
const TWIRL_ABILITY: AbilityId = AbilityId(0x48);

/// The states the twirl ends in (the numbers are the original's).
const LANDING_STATE: PlayerStateId = PlayerStateId(0x20);
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
const WATER_LANDING_STATE: PlayerStateId = PlayerStateId(0x4C);

/// The twirl's animation and its duration.
const TWIRL_ANIMATION: i32 = 0x4F;
const TWIRL_DURATION: f32 = 1.3;
/// The target speed of the dash.
const TWIRL_SPEED: f32 = 600.0;
/// The yaw's bounded speed during the twirl: the limit and the rate.
const TWIRL_YAW_LIMIT: f32 = 300.0;
const TWIRL_YAW_RATE: f32 = 6.5;
/// The two voice clips of the enter.
const FIRST_VOICE: i32 = 0x57C;
const SECOND_VOICE: i32 = 0x57E;
/// The update's marks in the animation and the voice at the first.
const VOICE_MARK: f32 = 0.18;
const VOICE_SOUND: i32 = 0x5A7;
const VOICE_VOLUME: i32 = 26000;
const DUST_ON_MARK: f32 = 0.3;
const DUST_OFF_MARK: f32 = 0.75;
const END_MARK: f32 = 0.8011;
/// The animation's time after which a twirl off the floor falls.
const FALL_AFTER: f32 = 0.6;

/// The twirl's exit (`func_80800000_bstwirl`, F9): the expression 0, the twirl marked as used, the
/// flag cleared and the dust's mode 1.
#[doc(alias = "func_80800000_bstwirl")]
pub fn twirl_exit<W: TwirlBounds>(world: &mut W, player: PlayerSlot) {
    world.set_expression(player, 0);
    world.use_ability(TWIRL_ABILITY);
    world.player_mut(player).flags.clear(TWIRLING);
    world.set_dust_mode(player, 1);
}

/// The twirl's enter (`bstwirl_init`, F9): the animation once, the modes, the yaw's bounded speed,
/// the target yaw at the ideal, the velocity along the ideal yaw at the speed the target had, then
/// the target speed 600, the expression 1, the flag and one of the two voices.
#[doc(alias = "bstwirl_init")]
pub fn twirl_enter<W: TwirlBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once(&settings, TWIRL_ANIMATION, TWIRL_DURATION);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(0xE),
    );
    let this = world.player_mut(player);
    this.yaw.set_bounded_speed(TWIRL_YAW_LIMIT, TWIRL_YAW_RATE);
    let ideal = this.yaw.ideal();
    this.physics.set_target_yaw(ideal);
    let speed = this.physics.target_speed();
    this.physics.set_horizontal_velocity(ideal, speed);
    this.physics.set_target_speed(TWIRL_SPEED);
    world.set_expression(player, 1);
    world.player_mut(player).flags.set(TWIRLING);
    let sound = if world.next_unit() < 0.5 {
        FIRST_VOICE
    } else {
        SECOND_VOICE
    };
    world.play_voice(player, sound, 1.0);
}

/// The twirl's update (`bstwirl_update`, F9): the target yaw follows the ideal; a voice at 0.18,
/// the dust's mode 2 at 0.3 and 1 at 0.75; at 0.8011 the target speed 0 and the landing; A starts a
/// jump; after 0.6 off the floor the fall; in water the landing in water; then the state the
/// player's flags ask for.
#[doc(alias = "bstwirl_update")]
pub fn twirl_update<W: TwirlBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let this = world.player_mut(player);
    let ideal = this.yaw.ideal();
    this.physics.set_target_yaw(ideal);
    if world.player(player).animation.is_at(VOICE_MARK) {
        world.play_voice_with_volume(player, VOICE_SOUND, 1.0, VOICE_VOLUME);
    }
    if world.player(player).animation.is_at(DUST_ON_MARK) {
        world.set_dust_mode(player, 2);
    }
    if world.player(player).animation.is_at(DUST_OFF_MARK) {
        world.set_dust_mode(player, 1);
    }
    if world.player(player).animation.is_at(END_MARK) {
        world.player_mut(player).physics.set_target_speed(0.0);
        next = LANDING_STATE;
    }
    if world.button_pressed(player, ControllerButton::A) {
        next = world.jump_state(player);
    }
    if FALL_AFTER < world.player(player).animation.timer() && !world.is_stable(player) {
        next = FALL_STATE;
    }
    if world.in_water(player) {
        next = WATER_LANDING_STATE;
    }
    let next = world.state_from_flags(player, next);
    world.set_state(player, next);
}

/// The twirl's state table (`D_808002C0_bstwirl`, `bstwirl_entrypoint_0`): the hook of a script.
#[doc(alias = "bstwirl_entrypoint_0")]
#[must_use]
pub fn twirl_hook<W: TwirlBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        twirl_exit::<W>,
        twirl_enter::<W>,
        twirl_update::<W>,
        <W as StateAnswers>::answer_interrupt_carrying,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};
    use crate::actors::player::states::walk::probe::{clear_answers, set_answer};
    use std::cell::Cell;

    thread_local! {
        static UNIT: Cell<f32> = const { Cell::new(0.0) };
    }

    impl TwirlServices for AttackProbe {
        fn next_unit(&mut self) -> f32 {
            UNIT.with(Cell::get)
        }
    }

    fn fresh() -> AttackProbe {
        clear_answers();
        UNIT.with(|unit| unit.set(0.0));
        AttackProbe::new()
    }

    #[test]
    fn the_enter_picks_the_voice_below_a_half_and_sets_the_flag() {
        for (unit, sound) in [(0.49, 0x57C), (0.5, 0x57E), (0.9, 0x57E)] {
            let mut probe = fresh();
            UNIT.with(|cell| cell.set(unit));
            twirl_enter(&mut probe, SLOT);
            assert!(probe
                .log
                .iter()
                .any(|line| line.starts_with("play_voice") && line.contains(&sound.to_string())));
            assert!(!probe.me().flags.is_clear(TWIRLING));
            assert_eq!(probe.me().physics.target_speed(), 600.0);
        }
    }

    #[test]
    fn the_enter_throws_along_the_ideal_yaw_at_the_old_target_speed() {
        let mut probe = fresh();
        probe.me().yaw.ideal = 90.0;
        probe.me().physics.set_target_speed(100.0);
        twirl_enter(&mut probe, SLOT);
        assert_eq!(probe.me().physics.target_yaw(), 90.0);
        assert!((probe.me().physics.horizontal_speed() - 100.0).abs() < 1e-3);
        assert_eq!(probe.calls("set_modes").len(), 1);
        assert_eq!(probe.me().physics.target_speed(), 600.0);
    }

    #[test]
    fn the_exit_clears_the_flag_marks_the_ability_and_resets_the_dust() {
        let mut probe = fresh();
        probe.me().flags.set(TWIRLING);
        twirl_exit(&mut probe, SLOT);
        assert!(probe.me().flags.is_clear(TWIRLING));
        assert_eq!(
            probe.log,
            [
                "set_expression(0,)",
                "use_ability(AbilityId(72),)",
                "set_dust_mode(1,)"
            ]
        );
    }

    #[test]
    fn the_update_follows_the_ideal_yaw_and_ends_in_the_state_the_flags_ask_for() {
        let mut probe = fresh();
        probe.me().yaw.ideal = 45.0;
        set_answer("state_from_flags", 0x33);
        twirl_update(&mut probe, SLOT);
        assert_eq!(probe.me().physics.target_yaw(), 45.0);
        assert_eq!(
            probe.calls("set_state"),
            [format!("set_state{:?}", (PlayerStateId(0x33),))]
        );
    }

    #[test]
    fn water_overrides_the_fall_and_the_jump_and_the_fall_needs_an_unstable_floor() {
        let mut probe = fresh();
        probe.buttons.push(("button_pressed", ControllerButton::A));
        probe.set("jump_state", 0x51);
        twirl_update(&mut probe, SLOT);
        assert_eq!(
            probe.calls("set_state"),
            [format!("set_state{:?}", (PlayerStateId(0x51),))]
        );
        probe.set("in_water", 1);
        probe.log.clear();
        twirl_update(&mut probe, SLOT);
        assert_eq!(
            probe.calls("set_state"),
            [format!("set_state{:?}", (PlayerStateId(0x4C),))]
        );
    }

    #[test]
    fn the_twirl_hook_hands_out_its_four_functions() {
        type P = AttackProbe;
        let is = |got: StateHook<P>, expected: StateHook<P>| std::ptr::fn_addr_eq(got, expected);
        let carrying: StateHook<P> = <P as StateAnswers>::answer_interrupt_carrying;
        assert!(is(twirl_hook::<P>(StateScript::Exit), twirl_exit::<P>));
        assert!(is(twirl_hook::<P>(StateScript::Enter), twirl_enter::<P>));
        assert!(is(twirl_hook::<P>(StateScript::Update), twirl_update::<P>));
        assert!(is(twirl_hook::<P>(StateScript::Interrupt), carrying));
    }
}
