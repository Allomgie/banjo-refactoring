//! `actors::player::states::splat` (TU `bs/splat.c`, overlay `bssplat`): Banjo-Kazooie's hard
//! landing after a long fall (state 0x72): the flop animation, the get-up, then the stand, the
//! landing, the fall, the water or the death. [`land_hard`] (fall damage, the thud, the dust and
//! the shake) is also called by the Kazooie flight and Mumbo's splat.
//!
//! Equivalence decisions:
//! - The scratch word 0 (+0x15C) is the phase (`splat_phase`).
//! - `bssplat_entrypoint_0` tests the surface kind and plays the same thud either way; the
//!   test reads the player's collision block and has no effect (the plan's §10), so it has no
//!   port: the thud is one call.
//! - The fall's damage is the out-parameter of `func_800954E8` (the second member of
//!   `AttackServices::fall_damage`'s answer), negated with the wrap of a 32-bit store
//!   (the plan's \[A\]: the damage is a small number).
//! - The state table (`D_808002B0_bssplat`) is the getter [`splat_hook`]; its interrupt entry is
//!   `func_80099AA8` ([`StateAnswers::answer_interrupt_later`]).

use super::answers::StateAnswers;
use super::jump::JumpBounds;
use super::kazooie::hook_of;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::max_f32;

/// What the splat asks of other owners' code beside the jump family's services (one method per
/// original callee).
pub trait SplatServices {
    /// `func_800A17A8`. Changes the player's health. Stands for `PlayerWorld::change_health`.
    fn change_health(&mut self, player: PlayerSlot, delta: i32);
    /// `func_800A1718`. The player's health.
    fn health(&mut self, player: PlayerSlot) -> i32;
    /// `_badust_entrypoint_8`. The burst of dust of a landing.
    fn puff_burst(&mut self, player: PlayerSlot);
    /// `_badust_entrypoint_9`. The next puff of the dust cycle.
    fn puff_cycle(&mut self, player: PlayerSlot);
    /// `_bashake_entrypoint_0`. The camera's shake of a strength and a duration.
    fn impact_shake(&mut self, player: PlayerSlot, strength: i32, duration: i32);
    /// `func_80096694`. The kind of the surface under the player: a lookup without effects, whose answer the hard
    /// landing does not use (both of the original's branches play the same sound).
    fn surface_kind(&mut self, player: PlayerSlot) -> i32;
    /// `func_8009BD88`. Makes the player invulnerable for a short time.
    fn make_invulnerable_briefly(&mut self, player: PlayerSlot);
}

/// The bound of the splat's functions.
pub trait SplatBounds: JumpBounds + SplatServices {}

impl<W> SplatBounds for W where W: JumpBounds + SplatServices {}

/// The animations of the flop (`ASSET_46`) and of the get-up (`ASSET_D2`).
const FLOP_ANIMATION: i32 = 0x46;
const GET_UP_ANIMATION: i32 = 0xD2;

/// The states.
const STAND_STATE: PlayerStateId = PlayerStateId(0x01);
const LANDING_STATE: PlayerStateId = PlayerStateId(0x20);
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
const WATER_SURFACE_STATE: PlayerStateId = PlayerStateId(0x2D);
pub const DEATH_STATE: PlayerStateId = PlayerStateId(0x41);

/// The phase (word 0, +0x15C).
fn splat_phase<W: PlayersState>(world: &W, player: PlayerSlot) -> u32 {
    world.player(player).scratch.words[0]
}

/// The hard landing's effects (`bssplat_entrypoint_0`, F9, C12): the fall's damage taken off the
/// health, the thud, the burst of dust and the shake of the camera.
#[doc(alias = "bssplat_entrypoint_0")]
pub fn land_hard<W: SplatBounds>(world: &mut W, player: PlayerSlot) {
    let (_, damage) = world.fall_damage(player);
    world.change_health(player, damage.wrapping_neg());
    // The original tests the answer against 3 and plays the same sound in both branches.
    let _unused_surface_kind = world.surface_kind(player);
    world.play_sound(player, 0x417, 0.8, 0x7FFF);
    world.puff_burst(player);
    world.impact_shake(player, 3, 2);
}

/// The splat's enter hook (`func_8080009C_bssplat`, F10, C13): the flop animation, the landing's
/// effects and the voice; the marker is not collidable while the player lies there.
#[doc(alias = "func_8080009C_bssplat")]
pub fn splat_enter<W: SplatBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once(&settings, FLOP_ANIMATION, 1.1);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(3),
    );
    land_hard(world, player);
    world.play_voice_with_volume(player, 0x427, 1.0, 0x6D60);
    world.player_mut(player).scratch.words[0] = 0;
    world.disable_marker_collision(player);
}

/// The splat's update hook (`func_80800114_bssplat`): the target speed falls by 15 a frame to 0;
/// phase 0 raises dust above 140, ends in the fall when the player falls far and starts the
/// get-up when the flop is over (phase 1); phase 1 lands at 0.63 of the get-up, stands when it
/// is over or falls; water beats all of it unless the player stands on a floor, and without
/// health the death beats the water.
#[doc(alias = "func_80800114_bssplat")]
pub fn splat_update<W: SplatBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let speed = world.player(player).physics.target_speed();
    world
        .player_mut(player)
        .physics
        .set_target_speed(max_f32(0.0, speed - 15.0));
    match splat_phase(world, player) {
        0 => {
            if world.player(player).physics.target_speed() > 140.0 {
                world.puff_cycle(player);
            }
            if world.is_falling_far(player) {
                next = FALL_STATE;
            }
            if world.player(player).animation.controller().is_stopped() {
                let settings = world.animation_settings();
                let this = world.player_mut(player);
                this.animation
                    .play_once_smooth(&settings, GET_UP_ANIMATION, 2.25);
                this.scratch.words[0] = 1;
            }
        }
        1 => {
            if world.player(player).animation.controller().has_passed(0.63) {
                next = LANDING_STATE;
            }
            if world.player(player).animation.controller().is_stopped() {
                next = STAND_STATE;
            }
            if world.is_falling_far(player) {
                next = FALL_STATE;
            }
        }
        _ => {}
    }
    if !world.is_stable(player) && world.in_water(player) {
        next = WATER_SURFACE_STATE;
    }
    if world.health(player) == 0 {
        next = DEATH_STATE;
    }
    world.set_state(player, next);
}

/// The splat's exit hook (`func_80800274_bssplat`): the marker collidable again, a short
/// invulnerability.
#[doc(alias = "func_80800274_bssplat")]
pub fn splat_exit<W: SplatBounds>(world: &mut W, player: PlayerSlot) {
    world.enable_marker_collision(player);
    world.make_invulnerable_briefly(player);
}

/// The splat's state table (`D_808002B0_bssplat`, `bssplat_entrypoint_1`).
#[doc(alias = "bssplat_entrypoint_1")]
#[must_use]
pub fn splat_hook<W: SplatBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        splat_exit::<W>,
        splat_enter::<W>,
        splat_update::<W>,
        <W as StateAnswers>::answer_interrupt_later,
    )
}

#[cfg(test)]
mod probe {
    use super::*;
    use crate::actors::player::states::beak_barge::probe::AttackProbe;
    use crate::actors::player::states::jump::probe::answer;

    impl SplatServices for AttackProbe {
        fn change_health(&mut self, _: PlayerSlot, delta: i32) {
            self.log.push(format!("change_health{:?}", (delta,)));
        }
        fn health(&mut self, _: PlayerSlot) -> i32 {
            self.log.push("health".to_string());
            answer("health") as i32
        }
        fn puff_burst(&mut self, _: PlayerSlot) {
            self.log.push("puff_burst".to_string());
        }
        fn puff_cycle(&mut self, _: PlayerSlot) {
            self.log.push("puff_cycle".to_string());
        }
        fn impact_shake(&mut self, _: PlayerSlot, strength: i32, duration: i32) {
            self.log
                .push(format!("impact_shake{:?}", (strength, duration)));
        }
        fn surface_kind(&mut self, _: PlayerSlot) -> i32 {
            self.log.push("surface_kind".to_string());
            answer("surface_kind") as i32
        }
        fn make_invulnerable_briefly(&mut self, _: PlayerSlot) {
            self.log.push("make_invulnerable_briefly".to_string());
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
    fn the_hard_landing_takes_the_damage_off_and_makes_the_four_effects_in_order() {
        let mut probe = fresh();
        probe.set("fall_damage", 9);
        probe.set("fall_damage_kind", 4);
        land_hard(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "fall_damage".to_string(),
                format!("change_health{:?}", (-4,)),
                "surface_kind".to_string(),
                format!("play_sound{:?}", (0x417, 0.8_f32, 0x7FFF)),
                "puff_burst".to_string(),
                format!("impact_shake{:?}", (3, 2)),
            ]
        );
    }

    #[test]
    fn the_update_slows_the_target_speed_down_by_15_to_zero() {
        for (speed, expected) in [(100.0, 85.0), (10.0, 0.0), (15.0, 0.0), (15.5, 0.5)] {
            let mut probe = fresh();
            probe.me().physics.set_target_speed(speed);
            probe.set("is_stable", 1);
            set_answer("health", 1);
            splat_update(&mut probe, SLOT);
            assert_eq!(probe.me().physics.target_speed(), expected);
        }
    }

    #[test]
    fn the_dust_comes_above_the_target_speed_of_140_only() {
        for (speed, dust) in [(155.5, true), (155.0, false), (150.0, false)] {
            let mut probe = fresh();
            probe.me().physics.set_target_speed(speed);
            set_answer("health", 1);
            splat_update(&mut probe, SLOT);
            assert_eq!(probe.calls("puff_cycle").len(), usize::from(dust));
        }
    }

    #[test]
    fn a_player_without_health_dies_and_one_in_water_off_the_floor_surfaces() {
        let mut probe = fresh();
        splat_update(&mut probe, SLOT);
        assert!(probe.log.last().is_some());
        assert_eq!(probe.calls("health").len(), 1);
        let mut probe = fresh();
        probe.set("in_water", 1);
        set_answer("health", 1);
        splat_update(&mut probe, SLOT);
        let mut probe = fresh();
        probe.set("in_water", 1);
        probe.set("is_stable", 1);
        set_answer("health", 1);
        splat_update(&mut probe, SLOT);
        assert_eq!(probe.calls("in_water").len(), 0);
    }

    #[test]
    fn the_exit_makes_the_marker_collidable_and_the_player_briefly_invulnerable() {
        let mut probe = fresh();
        splat_exit(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            ["enable_marker_collision", "make_invulnerable_briefly"]
        );
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(splat_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, splat_exit::<P>));
        assert!(is(StateScript::Enter, splat_enter::<P>));
        assert!(is(StateScript::Update, splat_update::<P>));
        assert!(is(
            StateScript::Interrupt,
            <P as StateAnswers>::answer_interrupt_later
        ));
    }
}
