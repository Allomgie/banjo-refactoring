//! `actors::player::states::beak_buster` (TU `bs/bbuster.c`): Banjo's beak buster (state 0x0F).
//!
//! Equivalence decisions:
//! - The scratch bytes are views (the indexes count from +0x15C, big-endian as the original's
//!   `bytes[]`): the hit byte, the landed byte, the sound, rumble and voice counters, the still
//!   counter and the phase byte; float 0 (+0x16C) is the phase's timer.
//! - `set_buster_phase` stores the phase byte first, as the original does.
//! - The still counter wraps as the byte does (`wrapping_add`); the update tests it against 4.
//! - The state table (`D_80800730_bsbbuster`) is the getter [`beak_buster_hook`].

use super::beak_barge::BeakBargeBounds;
use super::kazooie::hook_of;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    StateHook, StateScratch, StateScript, TurnMode, YawUpdateMode,
};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The byte the buster's hit state is in (+0x15E): 1 while it falls, 2 on the impact.
const HIT_BYTE: usize = 2;
/// The sound counter (+0x15C).
const SOUND_BYTE: usize = 0;
/// The landed byte (+0x15D).
const LANDED_BYTE: usize = 1;
/// The rumble counter (+0x15F).
const RUMBLE_BYTE: usize = 3;
/// The still counter (+0x160).
const STILL_BYTE: usize = 4;
/// The phase byte (+0x161).
const PHASE_BYTE: usize = 5;
/// The voice counter (+0x162).
const VOICE_BYTE: usize = 6;

/// The flag of the dive's hit (0x21), the spent dive's (0x23) and the impact's (0x27).
const HIT_FLAG: PlayerFlagId = PlayerFlagId(0x21);
const DIVE_SPENT: PlayerFlagId = PlayerFlagId(0x23);
const IMPACT_FLAG: PlayerFlagId = PlayerFlagId(0x27);
/// The landed flag read into the landed byte (0x08).
const LANDED_FLAG: PlayerFlagId = PlayerFlagId(0x08);
/// The bill drill (row 0xB6), the damaged landing (0x72), the landing (0x20), the water landing (0x4C).
pub const BILL_DRILL_STATE: PlayerStateId = PlayerStateId(0xB6);
const FALL_DAMAGE_STATE: PlayerStateId = PlayerStateId(0x72);
const LANDING_STATE: PlayerStateId = PlayerStateId(0x20);
const WATER_STATE: PlayerStateId = PlayerStateId(0x4C);
/// The animation of the buster (`ASSET_1D_ANIM_BSBBUSTER`).
const BUSTER_ANIMATION: i16 = 0x1D;

fn byte(world: &impl crate::actors::player::PlayersState, player: PlayerSlot, index: usize) -> u8 {
    world.player(player).scratch.byte(index)
}

fn buster_phase(scratch: &StateScratch) -> u8 {
    scratch.byte(PHASE_BYTE)
}

/// Sets the phase (`bsbbuster_setSubstate`): the phase byte first, then 2 slows the animation, 3
/// starts the slam, 4 the impact and 5 the recovery.
#[doc(alias = "bsbbuster_setSubstate")]
pub fn set_buster_phase<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot, phase: u8) {
    world.player_mut(player).scratch.set_byte(PHASE_BYTE, phase);
    match phase {
        2 => {
            world
                .player_mut(player)
                .animation
                .controller_mut()
                .set_duration(0.4);
        }
        3 => {
            world.reset_gravity(player);
            let this = world.player_mut(player);
            this.physics.set_terminal_velocity(-5000.0);
            this.physics.set_gravity(-20000.0);
            this.physics.set_vertical_velocity(2300.0);
            this.physics.set_target_speed(0.0);
            this.scratch.set_byte(HIT_BYTE, 1);
        }
        4 => {
            world.player_mut(player).flags.set(IMPACT_FLAG);
            world.impact_shake_quiet(player, 3, 2);
            world.step(player, 0);
            world.landing_rings(player, 0.0);
            let this = world.player_mut(player);
            this.physics.set_velocity(None);
            this.physics.set_gravity(0.0);
            this.physics.set_target_speed(0.0);
            world.area_hit_at_player(player, 150.0);
            let this = world.player_mut(player);
            this.scratch.set_byte(HIT_BYTE, 2);
            this.scratch.floats[0] = 0.09;
        }
        5 => {
            let this = world.player_mut(player);
            if !this.flags.is_clear(DIVE_SPENT) {
                this.physics.set_vertical_velocity(400.0);
                this.physics.set_gravity(-800.0);
            } else {
                this.physics.set_vertical_velocity(730.0);
                this.physics.set_gravity(-2110.0);
            }
            this.animation.set_end_and_duration(0.7299, 1.9);
        }
        _ => {}
    }
}

/// The buster's exit hook (`bsbbuster_end`): the gravity and the terminal velocity back, the plain
/// face and the hit flags off.
#[doc(alias = "bsbbuster_end")]
pub fn beak_buster_exit<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    world.reset_terminal_velocity(player);
    world.set_expression(player, 0);
    let this = world.player_mut(player);
    this.flags.clear(HIT_FLAG);
    this.flags.clear(IMPACT_FLAG);
}

/// The buster's enter hook (`bsbbuster_init`): the animation, the modes, no gravity, the flags
/// cleared and the counters zero; phase 1.
#[doc(alias = "bsbbuster_init")]
pub fn beak_buster_enter<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(BUSTER_ANIMATION);
    controller.set_duration(1.02);
    controller.set_subrange(0.0, 0.455);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    let this = world.player_mut(player);
    this.physics.set_gravity(0.0);
    this.physics.set_target_speed(0.0);
    this.physics.set_velocity(None);
    world.set_expression(player, 1);
    let this = world.player_mut(player);
    this.flags.clear(DIVE_SPENT);
    this.flags.clear(HIT_FLAG);
    this.flags.clear(IMPACT_FLAG);
    this.scratch.set_byte(LANDED_BYTE, 0);
    this.scratch.set_byte(HIT_BYTE, 0);
    this.scratch.floats[0] = 0.0001;
    this.scratch.set_byte(VOICE_BYTE, 0);
    this.scratch.set_byte(SOUND_BYTE, 0);
    this.scratch.set_byte(RUMBLE_BYTE, 0);
    this.scratch.set_byte(STILL_BYTE, 0);
    this.scratch.set_byte(PHASE_BYTE, 0);
    set_buster_phase(world, player, 1);
}

/// The buster's update hook (`bsbbuster_update`): the hover, the slam with its sounds and its
/// rumble, the impact and the recovery, then the water and the hit flag.
#[doc(alias = "bsbbuster_update")]
pub fn beak_buster_update<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.24) {
        world.play_squawk(player);
    }
    match buster_phase(&world.player(player).scratch) {
        1 => {
            world.apply_walk_speed(player);
            if world.player(player).animation.is_stopped() {
                set_buster_phase(world, player, 2);
            }
            if world.player(player).animation.is_at(0.3637)
                && world.button_held(player, ControllerButton::Z)
                && world.ability_learned(AbilityId(0x19))
            {
                next = BILL_DRILL_STATE;
            }
        }
        2 => {
            world.apply_walk_speed(player);
            let delta = world.frame_delta();
            let this = world.player_mut(player);
            this.scratch.floats[0] -= delta;
            if this.scratch.floats[0] <= 0.0 {
                set_buster_phase(world, player, 3);
            }
        }
        3 => buster_falling(world, player, &mut next),
        4 => {
            let delta = world.frame_delta();
            let this = world.player_mut(player);
            this.flags.clear(IMPACT_FLAG);
            this.scratch.set_byte(HIT_BYTE, 0);
            if world.invulnerability_state(player) == 1 {
                world.make_invulnerable(player, 0.9);
            }
            let this = world.player_mut(player);
            this.scratch.floats[0] -= delta;
            if this.scratch.floats[0] <= 0.0 {
                set_buster_phase(world, player, 5);
            }
        }
        5 => {
            world.apply_walk_speed(player);
            if world.player(player).animation.is_stopped() {
                world
                    .player_mut(player)
                    .animation
                    .set_end_and_duration(0.74, 15.0);
            }
            if world.is_stable(player) {
                let controller = world.player_mut(player).animation.controller_mut();
                controller.set_subrange(0.0, 1.0);
                controller.set_duration(1.9);
                controller.set_playback_type(PlaybackType::Once);
                next = LANDING_STATE;
            }
        }
        _ => {}
    }
    if world.in_water(player) {
        next = WATER_STATE;
    }
    let this = world.player_mut(player);
    if this.scratch.byte(HIT_BYTE) != 0 {
        this.flags.set(HIT_FLAG);
    } else {
        this.flags.clear(HIT_FLAG);
    }
    world.set_state(player, next);
}

/// The slam's frame (the update's phase 3): the sound, the voice and the rumble once each, the
/// landed and still counters, and the impact when the floor is near.
fn buster_falling<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot, next: &mut PlayerStateId) {
    if byte(world, player, SOUND_BYTE) == 0 && world.player(player).physics.velocity().y < 0.0 {
        world.play_effect_with_volume(player, 0x442F, 1.2, 0x7530);
        let this = world.player_mut(player);
        let counter = this.scratch.byte(SOUND_BYTE).wrapping_add(1);
        this.scratch.set_byte(SOUND_BYTE, counter);
    }
    if byte(world, player, VOICE_BYTE) == 0 && world.about_to_land(player, 0x8C) {
        world.play_voice(player, 0x40D, 1.0);
        let this = world.player_mut(player);
        let counter = this.scratch.byte(VOICE_BYTE).wrapping_add(1);
        this.scratch.set_byte(VOICE_BYTE, counter);
    }
    if byte(world, player, RUMBLE_BYTE) == 0 && world.about_to_land(player, 0x4B) {
        world.rumble(
            player,
            RumbleRequest::Fading {
                start: 1.0,
                end: 0.7,
                duration: 0.2,
            },
        );
        let this = world.player_mut(player);
        let counter = this.scratch.byte(RUMBLE_BYTE).wrapping_add(1);
        this.scratch.set_byte(RUMBLE_BYTE, counter);
    }
    let this = world.player_mut(player);
    let landed = u8::from(!this.flags.is_clear(LANDED_FLAG));
    this.scratch.set_byte(LANDED_BYTE, landed);
    let displacement = world.displacement(player);
    let this = world.player_mut(player);
    let still = if displacement.y.abs() < 1.0 {
        this.scratch.byte(STILL_BYTE).wrapping_add(1)
    } else {
        0
    };
    this.scratch.set_byte(STILL_BYTE, still);
    if this.scratch.byte(HIT_BYTE) == 2 {
        this.scratch.set_byte(HIT_BYTE, 0);
    }
    if world.is_stable(player) || landed != 0 || still >= 4 {
        set_buster_phase(world, player, 4);
        if world.fall_damage(player).0 != 0 {
            *next = FALL_DAMAGE_STATE;
        }
    }
}

/// The buster's state table (`D_80800730_bsbbuster`, `bsbbuster_entrypoint_0`).
#[doc(alias = "bsbbuster_entrypoint_0")]
#[must_use]
pub fn beak_buster_hook<W: BeakBargeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        beak_buster_exit::<W>,
        beak_buster_enter::<W>,
        beak_buster_update::<W>,
        <W as StateAnswers>::answer_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::super::beak_barge::probe::{AttackProbe, SLOT};
    use super::*;
    use bt_core::math::vec3::Vec3;

    fn in_phase(phase: u8) -> AttackProbe {
        let mut probe = AttackProbe::new();
        probe.me().scratch.set_byte(PHASE_BYTE, phase);
        probe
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
    fn the_voice_and_the_rumble_each_wait_for_their_own_height_and_come_once() {
        // The floor is 100 away: the voice (within 140) speaks, the rumble (within 75) waits.
        let mut probe = in_phase(3);
        probe.set("about_to_land", 100);
        probe.set_vector("displacement", Vec3::new(0.0, -500.0, 0.0));
        beak_buster_update(&mut probe, SLOT);
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(probe.calls("play_voice").len(), 1);
        assert!(probe.calls("rumble").is_empty());
        // Now the floor is 50 away: the rumble follows, once, and the voice does not repeat.
        probe.set("about_to_land", 50);
        beak_buster_update(&mut probe, SLOT);
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(probe.calls("play_voice").len(), 1);
        assert_eq!(probe.calls("rumble").len(), 1);
        assert_eq!(
            probe.calls("about_to_land")[..2],
            [
                format!("about_to_land{:?}", (0x8C,)),
                format!("about_to_land{:?}", (0x4B,))
            ]
        );
    }

    #[test]
    fn the_dive_sound_waits_for_the_fall() {
        let mut probe = in_phase(3);
        probe.set_vector("displacement", Vec3::new(0.0, -500.0, 0.0));
        beak_buster_update(&mut probe, SLOT);
        assert!(probe.calls("play_effect_with_volume").is_empty());
        probe.me().physics.set_vertical_velocity(-1.0);
        beak_buster_update(&mut probe, SLOT);
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(
            probe.calls("play_effect_with_volume"),
            [format!(
                "play_effect_with_volume{:?}",
                (0x442F, 1.2_f32, 0x7530)
            )]
        );
    }

    #[test]
    fn the_slam_lands_on_a_floor_on_the_landed_flag_or_after_four_still_frames() {
        let mut probe = in_phase(3);
        probe.set_vector("displacement", Vec3::new(0.0, 0.5, 0.0));
        for frame in 1..=3 {
            beak_buster_update(&mut probe, SLOT);
            assert_eq!(buster_phase(&probe.me().scratch), 3, "frame {frame}");
        }
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(buster_phase(&probe.me().scratch), 4);
        // A move of a whole unit or more is not still.
        let mut probe = in_phase(3);
        probe.set_vector("displacement", Vec3::new(0.0, 1.0, 0.0));
        for _ in 0..6 {
            beak_buster_update(&mut probe, SLOT);
        }
        assert_eq!(buster_phase(&probe.me().scratch), 3);
        // The floor or the landed flag ends it at once.
        let mut probe = in_phase(3);
        probe.set_vector("displacement", Vec3::new(0.0, -9.0, 0.0));
        probe.set("is_stable", 1);
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(buster_phase(&probe.me().scratch), 4);
        let mut probe = in_phase(3);
        probe.set_vector("displacement", Vec3::new(0.0, -9.0, 0.0));
        probe.me().flags.set(LANDED_FLAG);
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(buster_phase(&probe.me().scratch), 4);
        assert_eq!(probe.me().scratch.byte(LANDED_BYTE), 1);
    }

    #[test]
    fn the_impact_asks_for_the_damaged_landing_only_with_damage() {
        let mut probe = in_phase(3);
        probe.set("is_stable", 1);
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(PlayerStateId::NONE));
        let mut probe = in_phase(3);
        probe.set("is_stable", 1);
        probe.set("fall_damage", 2);
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(FALL_DAMAGE_STATE));
    }

    #[test]
    fn the_impact_makes_the_player_invulnerable_only_in_state_one() {
        for (state, calls) in [(1, 1), (0, 0), (2, 0)] {
            let mut probe = in_phase(4);
            probe.set("invulnerability_state", state);
            probe.me().scratch.floats[0] = 1.0;
            beak_buster_update(&mut probe, SLOT);
            assert_eq!(
                probe.calls("make_invulnerable").len(),
                calls,
                "state {state}"
            );
        }
    }

    #[test]
    fn the_impact_lasts_until_its_timer_runs_out_then_the_recovery_starts() {
        let mut probe = in_phase(4);
        probe.me().scratch.floats[0] = 1.0;
        probe.set_float("frame_delta", 0.4);
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(buster_phase(&probe.me().scratch), 4);
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(buster_phase(&probe.me().scratch), 4);
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(buster_phase(&probe.me().scratch), 5);
    }

    #[test]
    fn the_recovery_lands_on_a_floor_and_the_water_wins() {
        let mut probe = in_phase(5);
        probe.set("is_stable", 1);
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(LANDING_STATE));
        let mut probe = in_phase(5);
        probe.set("is_stable", 1);
        probe.set("in_water", 1);
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(WATER_STATE));
        let mut probe = in_phase(5);
        beak_buster_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(PlayerStateId::NONE));
    }

    #[test]
    fn the_hit_flag_follows_the_hit_byte() {
        let mut probe = in_phase(0);
        probe.me().scratch.set_byte(HIT_BYTE, 1);
        beak_buster_update(&mut probe, SLOT);
        assert!(!probe.me().flags.is_clear(HIT_FLAG));
        probe.me().scratch.set_byte(HIT_BYTE, 0);
        beak_buster_update(&mut probe, SLOT);
        assert!(probe.me().flags.is_clear(HIT_FLAG));
    }

    #[test]
    fn the_recovery_phase_picks_the_climb_by_the_spent_dive() {
        let mut probe = in_phase(0);
        set_buster_phase(&mut probe, SLOT, 5);
        assert_eq!(probe.me().physics.velocity().y, 730.0);
        assert_eq!(probe.me().physics.gravity(), -2110.0);
        let mut probe = in_phase(0);
        probe.me().flags.set(DIVE_SPENT);
        set_buster_phase(&mut probe, SLOT, 5);
        assert_eq!(probe.me().physics.velocity().y, 400.0);
        assert_eq!(probe.me().physics.gravity(), -800.0);
        assert_eq!(buster_phase(&probe.me().scratch), 5);
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(beak_buster_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, beak_buster_exit::<P>));
        assert!(is(StateScript::Enter, beak_buster_enter::<P>));
        assert!(is(StateScript::Update, beak_buster_update::<P>));
        assert!(is(
            StateScript::Interrupt,
            <P as StateAnswers>::answer_interrupt
        ));
    }
}
