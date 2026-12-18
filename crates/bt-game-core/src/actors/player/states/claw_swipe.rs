//! `actors::player::states::claw_swipe` (TU `bs/claw.c`): Banjo's claw swipe (state 0x06), the basic
//! ground attack; a second press in its window chains into the Breegull bash.
//!
//! Equivalence decisions:
//! - The marks and the window bounds are `f32` literals (the original's `0.2288f` and so on).
//! - `restore` in the exit is called without the player in the C; the player is still in the
//!   register.
//! - The attack flag is set while one of three windows holds: each is a mark or an open range of
//!   the animation's timer, tested in the original's short-circuit order.
//! - The state table (`D_80800400_bsclaw`) is the getter [`claw_swipe_hook`].

use super::beak_barge::BeakBargeBounds;
use super::kazooie::hook_of;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    StateHook, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_input::mapping::ControllerButton;

/// The attack flag (0x1F).
const ATTACK_FLAG: PlayerFlagId = PlayerFlagId(0x1F);
/// The combo window's timer (step timer 0).
const COMBO_TIMER: StepTimerId = StepTimerId(0);
/// The Breegull bash (row 0x189), the standing state (1) and the water's (0x4C).
const BREEGULL_BASH_STATE: PlayerStateId = PlayerStateId(0x189);
const STAND_STATE: PlayerStateId = PlayerStateId(1);
const WATER_STATE: PlayerStateId = PlayerStateId(0x4C);

/// The claw swipe's exit hook (`bsclaw_entrypoint_0`).
#[doc(alias = "bsclaw_entrypoint_0")]
pub fn claw_swipe_exit<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot) {
    world.restore_hit_spheres(player);
    world.use_ability(AbilityId(0x47));
    world.player_mut(player).flags.clear(ATTACK_FLAG);
    world.set_expression(player, 0);
}

/// The claw swipe's enter hook (`bsclaw_entrypoint_1`): the combo window opens only with the
/// ability 0x32.
#[doc(alias = "bsclaw_entrypoint_1")]
pub fn claw_swipe_enter<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, 5, 1.4);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    let this = world.player_mut(player);
    let ideal = this.yaw.ideal();
    this.physics.set_target_yaw(ideal);
    this.physics.set_target_speed(80.0);
    this.flags.clear(ATTACK_FLAG);
    world.set_expression(player, 1);
    let window = if world.ability_learned(AbilityId(0x32)) {
        0.24
    } else {
        0.0
    };
    world
        .player_mut(player)
        .step_timers
        .set(COMBO_TIMER, window);
    world.save_hit_spheres(player);
    world.set_hit_bone(player, 2, 3);
    world.set_hit_radius(player, 2, 40.0);
}

/// The claw swipe's update hook (`bsclaw_entrypoint_2`).
#[doc(alias = "bsclaw_entrypoint_2")]
pub fn claw_swipe_update<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let time = world.player(player).animation.timer();
    if world.player(player).step_timers.get(COMBO_TIMER) != 0.0
        && world.button_pressed(player, ControllerButton::B)
    {
        next = BREEGULL_BASH_STATE;
    }
    let delta = world.frame_delta();
    world
        .player_mut(player)
        .step_timers
        .count_down(COMBO_TIMER, delta);
    if world.player(player).animation.is_at(0.5129) {
        let this = world.player_mut(player);
        let yaw = this.yaw.get();
        this.physics.set_horizontal_velocity(yaw, 360.0);
    }
    if world.player(player).animation.is_at(0.6539) {
        world.player_mut(player).physics.set_target_speed(0.0);
    }
    let animation = &world.player(player).animation;
    let in_window = animation.is_at(0.1488)
        || (time > 0.0488 && time < 0.2488)
        || animation.is_at(0.3288)
        || (time > 0.2288 && time < 0.4288)
        || animation.is_at(0.5788)
        || (time > 0.4788 && time < 0.6788);
    if in_window {
        world.player_mut(player).flags.set(ATTACK_FLAG);
    } else {
        world.player_mut(player).flags.clear(ATTACK_FLAG);
    }
    if world.player(player).animation.is_at(0.5788) {
        world.player_mut(player).physics.set_target_speed(0.0);
    }
    if world.player(player).animation.is_at(0.1188) {
        world.play_voice(player, 0x442C, 1.13);
    }
    if world.player(player).animation.is_at(0.2888) {
        world.play_voice(player, 0x442C, 1.1);
    }
    if world.player(player).animation.is_at(0.5) {
        world.play_voice(player, 0x442C, 1.32);
    }
    if world.player(player).animation.is_stopped() {
        next = STAND_STATE;
    }
    if world.in_water(player) {
        next = WATER_STATE;
    }
    if world.button_pressed(player, ControllerButton::A) {
        next = world.jump_state(player);
    }
    world.set_state(player, next);
}

/// The claw swipe's state table (`bsclaw_entrypoint_3`).
#[doc(alias = "bsclaw_entrypoint_3")]
#[must_use]
pub fn claw_swipe_hook<W: BeakBargeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        claw_swipe_exit::<W>,
        claw_swipe_enter::<W>,
        claw_swipe_update::<W>,
        <W as StateAnswers>::answer_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::super::beak_barge::probe::{AttackProbe, SLOT};
    use super::*;
    use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};

    /// Installs a sine table that the test computes (the original's is read from the ROM).
    fn install_sine_table() {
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

    fn asked(state: PlayerStateId) -> Vec<String> {
        vec![format!("set_state{:?}", (state,))]
    }

    fn state_asked(probe: &AttackProbe) -> Vec<String> {
        probe
            .calls("set_state")
            .iter()
            .map(|line| line.to_string())
            .collect()
    }

    #[test]
    fn the_combo_window_opens_only_with_the_ability() {
        for (learned, window) in [(false, 0.0_f32), (true, 0.24)] {
            let mut probe = AttackProbe::new();
            if learned {
                probe.learned.push(0x32);
            }
            claw_swipe_enter(&mut probe, SLOT);
            assert_eq!(probe.me().step_timers.get(COMBO_TIMER), window);
            assert_eq!(
                probe.calls("ability_learned"),
                [format!("ability_learned{:?}", (AbilityId(0x32),))]
            );
        }
    }

    #[test]
    fn the_second_swipe_needs_the_window_and_the_b_button() {
        let mut probe = AttackProbe::new();
        probe.me().step_timers.set(COMBO_TIMER, 0.2);
        probe.buttons.push(("button_pressed", ControllerButton::B));
        claw_swipe_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(BREEGULL_BASH_STATE));
        assert_eq!(BREEGULL_BASH_STATE, PlayerStateId(0x189));
        // The wrong button, or a closed window, does not start it.
        let mut probe = AttackProbe::new();
        probe.me().step_timers.set(COMBO_TIMER, 0.2);
        probe.buttons.push(("button_pressed", ControllerButton::Z));
        claw_swipe_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(PlayerStateId::NONE));
        let mut probe = AttackProbe::new();
        probe.buttons.push(("button_pressed", ControllerButton::B));
        claw_swipe_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(PlayerStateId::NONE));
    }

    #[test]
    fn the_jump_button_asks_for_the_jump_and_beats_the_water() {
        let mut probe = AttackProbe::new();
        probe.buttons.push(("button_pressed", ControllerButton::A));
        probe.set("jump_state", 0x2D);
        probe.set("in_water", 1);
        claw_swipe_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(PlayerStateId(0x2D)));
        let mut probe = AttackProbe::new();
        probe.set("in_water", 1);
        claw_swipe_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(WATER_STATE));
        assert!(probe.calls("jump_state").is_empty());
    }

    #[test]
    fn the_attack_flag_follows_the_window_around_the_marks() {
        let controller = |probe: &mut AttackProbe, time: f32| {
            let controller = probe.me().animation.controller_mut();
            controller.set_timer(time);
            controller.set_animation_timer(time);
        };
        for (time, on) in [
            (0.04, false),
            (0.0488, false),
            (0.4288, false),
            (0.4788, false),
            (0.6788, false),
            (0.06, true),
            (0.24, true),
            (0.3, true),
            (0.45, false),
            (0.5, true),
            (0.7, false),
        ] {
            install_sine_table();
            let mut probe = AttackProbe::new();
            controller(&mut probe, time);
            claw_swipe_update(&mut probe, SLOT);
            assert_eq!(!probe.me().flags.is_clear(ATTACK_FLAG), on, "time {time}");
        }
    }

    #[test]
    fn the_exit_uses_the_ability_and_clears_the_flag() {
        let mut probe = AttackProbe::new();
        probe.me().flags.set(ATTACK_FLAG);
        claw_swipe_exit(&mut probe, SLOT);
        assert!(probe.me().flags.is_clear(ATTACK_FLAG));
        assert_eq!(
            probe.calls("use_ability"),
            [format!("use_ability{:?}", (AbilityId(0x47),))]
        );
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(claw_swipe_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, claw_swipe_exit::<P>));
        assert!(is(StateScript::Enter, claw_swipe_enter::<P>));
        assert!(is(StateScript::Update, claw_swipe_update::<P>));
        assert!(is(
            StateScript::Interrupt,
            <P as StateAnswers>::answer_interrupt
        ));
    }
}
