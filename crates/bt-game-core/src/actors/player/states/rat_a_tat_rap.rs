//! `actors::player::states::rat_a_tat_rap` (TU `bs/bpeck.c`): Banjo-Kazooie's mid-air peck attack
//! (state 0x11): hovers, opens two hit spheres on each peck, then lands, falls or enters water.
//!
//! Equivalence decisions:
//! - The scratch words are views: the phase (+0x15C), the pecks counted (+0x160), the slowed flag
//!   (+0x164) and the peck phase's timer (float 0, +0x16C).
//! - The enter's test of the previous state is six comparisons in the original, five of them
//!   decided by the others (`!= 5` holds for 8 and 0x95; the three `!=` tests hold for 0x95 only
//!   by the last one): it reduces to "the previous state is 8 or 0x95" and is ported reduced.
//! - The marks are `f32` literals (the original passes their bit patterns as `int`).
//! - The update calls the controller getter without the player in the C; the player is still in
//!   the register.
//! - The state table (`D_808004A0_bsbpeck`) is the getter [`rat_a_tat_rap_hook`].

use super::beak_barge::BeakBargeBounds;
use super::kazooie::hook_of;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_render::animation::controller::{Direction, PlaybackType};

/// The flag set while the state lasts (0x2A).
const PECK_FLAG: PlayerFlagId = PlayerFlagId(0x2A);
/// The jump's state (row 8) and the springy step shoes' jump (0x95), which the hover follows.
const JUMP_STATE: PlayerStateId = PlayerStateId(8);
const SPRINGY_JUMP_STATE: PlayerStateId = PlayerStateId(0x95);
/// The fall (0x2F), the standing state (1) and the water's (0x4C).
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
const STAND_STATE: PlayerStateId = PlayerStateId(1);
const WATER_STATE: PlayerStateId = PlayerStateId(0x4C);

/// The rap's enter hook (`bsbpeck_entrypoint_0`).
#[doc(alias = "bsbpeck_entrypoint_0")]
pub fn rat_a_tat_rap_enter<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot) {
    let previous = world.previous_state(player);
    let slowed = previous == JUMP_STATE || previous == SPRINGY_JUMP_STATE;
    world.player_mut(player).scratch.words[2] = u32::from(slowed);
    if world.fall_mode(player) == 1 {
        world.set_fall_mode(player, 2);
    }
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once(&settings, 0x1A, 0.2);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(6),
    );
    let this = world.player_mut(player);
    this.yaw.set_bounded_speed(1200.0, 10.0);
    world.set_expression(player, 1);
    let this = world.player_mut(player);
    this.physics.set_gravity(-1400.0);
    this.physics.set_vertical_velocity(120.0);
    world.save_hit_spheres(player);
    world.set_hit_radius(player, 0, 35.0);
    world.set_hit_radius(player, 1, 42.0);
    world.set_hit_orbit(player, 1, -38.0, 0.0, 105.0);
    world.set_hit_orbit(player, 0, -38.0, 0.0, -7.0);
    let this = world.player_mut(player);
    this.scratch.words[1] = 0;
    this.scratch.words[0] = 0;
    this.flags.set(PECK_FLAG);
}

/// One peck: the voice's pitch by the pecks so far, the vertical boost again (`func_80800168_bsbpeck`).
#[doc(alias = "func_80800168_bsbpeck")]
pub fn peck_once<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot) {
    let pitch = match world.player(player).scratch.words[1] {
        0 => 1.13,
        1 => 1.1,
        2 => 1.32,
        _ => 1.0,
    };
    world.player_mut(player).flags.set(PlayerFlagId::HAS_PECKED);
    world.play_voice(player, 0x442C, pitch);
    let this = world.player_mut(player);
    this.physics.set_vertical_velocity(120.0);
    this.scratch.words[1] = this.scratch.words[1].wrapping_add(1);
}

/// The rap's update hook (`bsbpeck_entrypoint_1`).
#[doc(alias = "bsbpeck_entrypoint_1")]
pub fn rat_a_tat_rap_update<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.apply_walk_speed(player);
    if world.player(player).scratch.words[2] != 0 {
        let this = world.player_mut(player);
        let speed = this.physics.target_speed() * 0.1;
        this.physics.set_target_speed(speed);
    }
    match world.player(player).scratch.words[0] as i32 {
        0 => {
            if world.player(player).animation.is_at(0.9126) {
                let controller = world.player_mut(player).animation.controller_mut();
                controller.set_animation_index(0x19);
                controller.set_start(0.0);
                controller.set_duration(0.35);
                controller.set_playback_type(PlaybackType::Loop);
                controller.start();
                let this = world.player_mut(player);
                this.scratch.words[0] = 1;
                this.scratch.floats[0] = 0.5;
            }
        }
        1 => {
            if world.player(player).animation.is_at(0.1621) {
                peck_once(world, player);
            }
            if world.player(player).animation.is_at(0.7) {
                peck_once(world, player);
            }
            let delta = world.frame_delta();
            let this = world.player_mut(player);
            this.scratch.floats[0] -= delta;
            if this.scratch.floats[0] < 0.0 {
                let settings = world.animation_settings();
                let controller = world.player_mut(player).animation.controller_mut();
                controller.reset(&settings);
                controller.set_smooth_transition(false);
                controller.set_animation_index(0x1A);
                controller.set_direction(Direction::Backward);
                controller.set_duration(0.2);
                controller.set_playback_type(PlaybackType::Once);
                controller.start();
                world.player_mut(player).scratch.words[0] = 2;
            }
        }
        2 if world.player(player).animation.is_stopped() => next = FALL_STATE,
        _ => {}
    }
    if world.is_stable(player) {
        world.refresh_footsteps(player);
        next = STAND_STATE;
    }
    if world.in_water(player) {
        next = WATER_STATE;
    }
    world.set_state(player, next);
}

/// The rap's exit hook (`bsbpeck_entrypoint_2`).
#[doc(alias = "bsbpeck_entrypoint_2")]
pub fn rat_a_tat_rap_exit<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).flags.clear(PECK_FLAG);
    world.use_ability(AbilityId(0x46));
    world.restore_hit_spheres(player);
    world.set_expression(player, 0);
    world.reset_gravity(player);
}

/// The rap's state table (`bsbpeck_entrypoint_3`).
#[doc(alias = "bsbpeck_entrypoint_3")]
#[must_use]
pub fn rat_a_tat_rap_hook<W: BeakBargeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        rat_a_tat_rap_exit::<W>,
        rat_a_tat_rap_enter::<W>,
        rat_a_tat_rap_update::<W>,
        <W as StateAnswers>::answer_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::super::beak_barge::probe::{AttackProbe, SLOT};
    use super::*;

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
    fn the_rap_after_a_jump_slows_the_walk() {
        for (previous, slowed) in [
            (JUMP_STATE, 1),
            (SPRINGY_JUMP_STATE, 1),
            (PlayerStateId(1), 0),
            (PlayerStateId(JUMP_STATE.0 + 1), 0),
        ] {
            let mut probe = AttackProbe::new();
            probe.set("previous_state", i64::from(previous.0));
            rat_a_tat_rap_enter(&mut probe, SLOT);
            assert_eq!(probe.me().scratch.words[2], slowed);
        }
    }

    #[test]
    fn the_fall_mode_one_becomes_two_and_no_other_changes() {
        for (mode, changed) in [(1, true), (0, false), (2, false)] {
            let mut probe = AttackProbe::new();
            probe.set("fall_mode", mode);
            rat_a_tat_rap_enter(&mut probe, SLOT);
            assert_eq!(probe.calls("set_fall_mode").len(), usize::from(changed));
        }
    }

    #[test]
    fn the_pecks_rise_in_pitch_then_stay() {
        let mut probe = AttackProbe::new();
        for _ in 0..5 {
            peck_once(&mut probe, SLOT);
        }
        let pitches: Vec<String> = probe
            .calls("play_voice")
            .iter()
            .map(|line| line.to_string())
            .collect();
        let expected: Vec<String> = [1.13_f32, 1.1, 1.32, 1.0, 1.0]
            .iter()
            .map(|pitch| format!("play_voice{:?}", (0x442C, *pitch)))
            .collect();
        assert_eq!(pitches, expected);
        assert_eq!(probe.me().scratch.words[1], 5);
        assert!(!probe.me().flags.is_clear(PlayerFlagId::HAS_PECKED));
    }

    #[test]
    fn the_landing_ends_the_rap_and_the_water_wins() {
        let mut probe = AttackProbe::new();
        probe.set("is_stable", 1);
        rat_a_tat_rap_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(STAND_STATE));
        assert_eq!(probe.calls("refresh_footsteps").len(), 1);
        let mut probe = AttackProbe::new();
        probe.set("is_stable", 1);
        probe.set("in_water", 1);
        rat_a_tat_rap_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(WATER_STATE));
        let mut probe = AttackProbe::new();
        rat_a_tat_rap_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(PlayerStateId::NONE));
    }

    #[test]
    fn the_peck_timer_runs_down_to_the_backward_turn() {
        let mut probe = AttackProbe::new();
        probe.me().scratch.words[0] = 1;
        probe.me().scratch.floats[0] = 0.5;
        probe.set_float("frame_delta", 0.3);
        rat_a_tat_rap_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.words[0], 1);
        rat_a_tat_rap_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.words[0], 2);
    }

    #[test]
    fn the_slowed_walk_is_a_tenth() {
        let mut probe = AttackProbe::new();
        probe.me().scratch.words[2] = 1;
        probe.me().physics.set_target_speed(100.0);
        rat_a_tat_rap_update(&mut probe, SLOT);
        assert_eq!(probe.me().physics.target_speed(), 100.0 * 0.1);
    }

    #[test]
    fn the_exit_ends_the_flag_and_uses_the_ability() {
        let mut probe = AttackProbe::new();
        probe.me().flags.set(PECK_FLAG);
        rat_a_tat_rap_exit(&mut probe, SLOT);
        assert!(probe.me().flags.is_clear(PECK_FLAG));
        assert_eq!(
            probe.calls("use_ability"),
            [format!("use_ability{:?}", (AbilityId(0x46),))]
        );
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(rat_a_tat_rap_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, rat_a_tat_rap_exit::<P>));
        assert!(is(StateScript::Enter, rat_a_tat_rap_enter::<P>));
        assert!(is(StateScript::Update, rat_a_tat_rap_update::<P>));
        assert!(is(
            StateScript::Interrupt,
            <P as StateAnswers>::answer_interrupt
        ));
    }
}
