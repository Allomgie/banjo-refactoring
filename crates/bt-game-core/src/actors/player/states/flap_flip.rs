//! `actors::player::states::flap_flip` (TU `bs/bflip.c`, overlay `bsbflip`): Banjo-Kazooie's flap flip
//! (state 0x12): the crouch, the high backflip, the hold pose and the landing.
//!
//! Equivalence decisions:
//! - The scratch word 0 (+0x15C) is the phase, a view (`flip_phase`); `set_flip_phase` stores it
//!   last, as the original does, and the enter stores 0 before it enters the phase 1.
//! - In the launch (phase 2) the original tests the address of the stick-distance function inside the
//!   branch that already needs a distance; the test is always true and has no port.
//! - The hold pose's arm leaves at once on the floor (the original's `break`): the arm's later tests run
//!   only in the air ([`flap_flip_update`]).
//! - The state table (`D_80800620_bsbflip`) is the getter [`flap_flip_hook`]; its interrupt entry is
//!   `func_80099B94` ([`StateAnswers::answer_interrupt`]).

use super::beak_barge::AttackServices;
use super::feathery_flap::FlightServices;
use super::kazooie::hook_of;
use crate::actors::player::input::Intent;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState,
    StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::lerp;
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The bound of the flap flip's functions.
pub trait FlapFlipBounds: PlayersState + AttackServices + FlightServices {}

impl<W> FlapFlipBounds for W where W: PlayersState + AttackServices + FlightServices {}

/// The phase (word 0, +0x15C).
fn flip_phase(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

/// The ability the flip uses up.
const FLIP_ABILITY: AbilityId = AbilityId(0x3E);
/// The animations of the crouch and the landing (`ASSET_4B_ANIM_BSBFLIP_ENTER`) and of the hold pose
/// (`ASSET_4C_ANIM_BSBFLIP_HOLD`).
const ENTER_ANIMATION: i16 = 0x4B;
const HOLD_ANIMATION: i16 = 0x4C;
/// The slow walk (2: the original's `BS_STATE_1_SLOW_WALK`, the enum's second 1), the beak buster (0xF), the fall (0x2F), the fall that hurts (0x3D), the
/// water's landing (0x4C) and the ledge grip (0xA8).
const SLOW_WALK_STATE: PlayerStateId = PlayerStateId(2);
pub const BEAK_BUSTER_STATE: PlayerStateId = PlayerStateId(0x0F);
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
const FALL_DAMAGE_STATE: PlayerStateId = PlayerStateId(0x3D);
const WATER_STATE: PlayerStateId = PlayerStateId(0x4C);
pub const LEDGE_GRIP_STATE: PlayerStateId = PlayerStateId(0xA8);

/// The speed of the flip's launch from the stick's zone (`func_80800000_bsbflip`): 0 in the dead zone,
/// else between 80 and 200 by the stick's place in the zone.
#[doc(alias = "func_80800000_bsbflip")]
pub fn apply_flip_speed<W: FlapFlipBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    let position = this.stick.zone_position();
    let speed = if this.stick.zone() == StickZone::Dead {
        0.0
    } else {
        lerp(position, 80.0, 200.0)
    };
    this.physics.set_target_speed(speed);
}

/// Sets the phase (`func_80800064_bsbflip`): 0 ends the flip, 1 is the crouch, 2 the launch, 3 the hold
/// pose and 4 the landing; the phase is stored last, also when no arm matches.
#[doc(alias = "func_80800064_bsbflip")]
pub fn set_flip_phase<W: FlapFlipBounds>(world: &mut W, player: PlayerSlot, phase: u32) {
    match phase {
        0 => {
            world.use_ability(FLIP_ABILITY);
            world.reset_gravity(player);
            world.reset_terminal_velocity(player);
            world.set_expression_soon(player, 0);
            world.player_mut(player).stick.reset_zones();
        }
        1 => {
            let settings = world.animation_settings();
            let this = world.player_mut(player);
            let controller = this.animation.controller_mut();
            controller.reset(&settings);
            controller.set_smooth_transition(false);
            controller.set_animation_index(ENTER_ANIMATION);
            controller.set_duration(2.3);
            controller.set_subrange(0.0, 0.7866);
            controller.set_start(0.0);
            controller.set_playback_type(PlaybackType::Once);
            controller.start();
            world.set_modes(
                player,
                PlayerAnimUpdateMode::NORMAL,
                YawUpdateMode(1),
                TurnMode(2),
                PlayerPhysicsMode(3),
            );
            let this = world.player_mut(player);
            this.stick.set_zone_max(0, 0.03);
            this.stick.set_zone_max(1, 1.0);
            world.set_expression(player, 1);
            world.play_squawk(player);
        }
        2 => {
            if world.player(player).stick.distance() != 0.0 {
                let this = world.player_mut(player);
                this.yaw.set_update_mode(YawUpdateMode::UNBOUNDED);
                this.turn_control.set_mode(TurnMode(3));
                let angle = world.stick_angle_in_view(player);
                let this = world.player_mut(player);
                this.yaw.set_ideal(angle);
                this.yaw.turn_within(1.0);
                set_physics_mode(world, player, PlayerPhysicsMode(6));
                let this = world.player_mut(player);
                let ideal = this.yaw.ideal();
                this.physics.set_target_yaw(ideal);
                this.physics.set_target_speed(200.0);
                let ideal = this.yaw.ideal();
                let speed = this.physics.target_speed();
                this.physics.set_horizontal_velocity(ideal, speed);
            } else {
                set_physics_mode(world, player, PlayerPhysicsMode(6));
                world.player_mut(player).physics.set_target_speed(0.0);
            }
            let this = world.player_mut(player);
            this.physics.set_vertical_velocity(920.0);
            this.physics.set_gravity(-1200.0);
            this.physics.set_terminal_velocity(-533.3);
            this.animation.controller_mut().set_duration(1.9);
            world.play_voice(player, 0x5A6, 1.0);
        }
        3 => {
            let settings = world.animation_settings();
            let controller = world.player_mut(player).animation.controller_mut();
            controller.reset(&settings);
            controller.set_smooth_transition(false);
            controller.set_animation_index(HOLD_ANIMATION);
            controller.set_duration(0.13);
            controller.set_playback_type(PlaybackType::Loop);
            controller.start();
        }
        4 => {
            let settings = world.animation_settings();
            let controller = world.player_mut(player).animation.controller_mut();
            controller.reset(&settings);
            controller.set_animation_index(ENTER_ANIMATION);
            controller.set_duration(2.2);
            controller.set_start(0.8566);
            controller.set_playback_type(PlaybackType::Once);
            controller.start();
            set_physics_mode(world, player, PlayerPhysicsMode(3));
            let physics = &mut world.player_mut(player).physics;
            physics.set_target_speed(0.0);
            physics.set_velocity(Some(&Vec3::ZERO));
            world.refresh_footsteps(player);
            world.set_expression(player, 0);
        }
        _ => {}
    }
    world.player_mut(player).scratch.words[0] = phase;
}

/// The flip's exit hook (`bsbflip_end`).
#[doc(alias = "bsbflip_end")]
pub fn flap_flip_exit<W: FlapFlipBounds>(world: &mut W, player: PlayerSlot) {
    set_flip_phase(world, player, 0);
}

/// The flip's enter hook (`bsbflip_init`).
#[doc(alias = "bsbflip_init")]
pub fn flap_flip_enter<W: FlapFlipBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).scratch.words[0] = 0;
    set_flip_phase(world, player, 1);
}

/// The flip's update hook (`bsbflip_update`).
#[doc(alias = "bsbflip_update")]
pub fn flap_flip_update<W: FlapFlipBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let this = world.player(player);
    if this.animation.is_at(0.2394)
        && this.animation.controller().playback_type() != PlaybackType::Loop
        && this.animation.controller().animation_id() == i32::from(ENTER_ANIMATION)
    {
        world.play_effect_with_volume(player, 0x3FF, 0.558, 22000);
    }
    match flip_phase(&world.player(player).scratch) {
        1 => {
            if world.player(player).animation.is_at(0.1837) {
                set_flip_phase(world, player, 2);
            }
        }
        2 => {
            apply_flip_speed(world, player);
            if world.player(player).animation.is_stopped() {
                set_flip_phase(world, player, 3);
            }
            if world.wants(player, Intent::BeakBuster) {
                next = BEAK_BUSTER_STATE;
            }
            if world.can_grip_grab(player) {
                next = LEDGE_GRIP_STATE;
            }
        }
        3 => {
            if world.will_take_fall_damage(player) {
                next = FALL_DAMAGE_STATE;
            }
            if world.button_released(player, ControllerButton::A) {
                next = FALL_STATE;
            }
            if world.is_stable(player) {
                next = world.state_from_buttons(player, next);
                set_flip_phase(world, player, 4);
            } else {
                if world.wants(player, Intent::BeakBuster) {
                    next = BEAK_BUSTER_STATE;
                }
                if world.can_grip_grab(player) {
                    next = LEDGE_GRIP_STATE;
                }
            }
        }
        4 => {
            if world.player(player).animation.is_stopped() {
                next = SLOW_WALK_STATE;
            }
            next = world.state_from_buttons(player, next);
        }
        _ => {}
    }
    if world.in_water(player) {
        next = WATER_STATE;
    }
    world.set_state(player, next);
}

/// The flip's state table (`D_80800620_bsbflip`, `bsbflip_entrypoint_3`).
#[doc(alias = "bsbflip_entrypoint_3")]
#[must_use]
pub fn flap_flip_hook<W: FlapFlipBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        flap_flip_exit::<W>,
        flap_flip_enter::<W>,
        flap_flip_update::<W>,
        <W as StateAnswers>::answer_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::input::stick::StickZones;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};

    fn in_zone(probe: &mut AttackProbe, zone: StickZone, position: f32) {
        probe.me().stick.zones = StickZones {
            position,
            zone,
            upper: [0.0; 5],
        };
    }

    #[test]
    fn the_speed_is_zero_in_the_dead_zone_and_between_80_and_200_elsewhere() {
        let mut probe = AttackProbe::new();
        in_zone(&mut probe, StickZone::Dead, 0.5);
        probe.me().physics.set_target_speed(99.0);
        apply_flip_speed(&mut probe, SLOT);
        assert_eq!(probe.me().physics.target_speed(), 0.0);
        for (zone, position, speed) in [
            (StickZone::First, 0.0, 80.0),
            (StickZone::First, 0.5, 140.0),
            (StickZone::Second, 1.0, 200.0),
            (StickZone::Fourth, 0.25, 110.0),
        ] {
            in_zone(&mut probe, zone, position);
            apply_flip_speed(&mut probe, SLOT);
            assert_eq!(probe.me().physics.target_speed(), speed);
        }
    }

    #[test]
    fn the_phase_is_stored_last_and_also_when_no_arm_matches() {
        let mut probe = AttackProbe::new();
        set_flip_phase(&mut probe, SLOT, 9);
        assert_eq!(probe.me().scratch.words[0], 9);
        assert!(probe.log.is_empty());
        set_flip_phase(&mut probe, SLOT, 0);
        assert_eq!(probe.me().scratch.words[0], 0);
        assert_eq!(
            probe.calls("use_ability"),
            [format!("use_ability{:?}", (FLIP_ABILITY,))]
        );
    }

    #[test]
    fn the_enter_clears_the_phase_before_the_crouch_sets_it() {
        let mut probe = AttackProbe::new();
        probe.me().scratch.words[0] = 3;
        flap_flip_enter(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.words[0], 1);
        assert_eq!(probe.me().stick.zones.upper[0], 0.03);
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(flap_flip_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, flap_flip_exit::<P>));
        assert!(is(StateScript::Enter, flap_flip_enter::<P>));
        assert!(is(StateScript::Update, flap_flip_update::<P>));
        assert!(is(
            StateScript::Interrupt,
            <P as StateAnswers>::answer_interrupt
        ));
    }
}
