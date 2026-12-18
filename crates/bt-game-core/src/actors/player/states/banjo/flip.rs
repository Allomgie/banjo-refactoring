//! `actors::player::states::banjo::flip` (TU `bs/ban/bflip.c`, overlay `bsbanbflip`): Banjo's own flip (state
//! 0x6C): the crouch, the high jump with the stick's steering and the landing step.
//!
//! Equivalence decisions:
//! - The scratch word 0 (+0x15C) is the step. The setter stores the whole word last, as the original does
//!   (its parameter is the state enum, so any value is stored), which is why [`FlipStep`] is a number with
//!   named values and not an enum; the enter stores 0 before it enters step 1.
//! - Step 3 (the landing) is never set: no caller in the original passes 3 (the exit passes 0, the enter 1 and
//!   the crouch 2). The setter's step 3 and the update's step-3 arm, with the landing animation's sound test,
//!   are the original's code and are ported as it has them; the sound test at 0.2394 asks for the landing
//!   animation, which only step 3 plays, so it is unreachable too.
//! - In the launch (step 2) the original tests the address of the stick-distance function inside the branch
//!   that already needs a distance; the test is always true and has no port.
//! - The landing's "slow walk" is the state 2 (the original's `BS_STATE_1_SLOW_WALK`, the enum's second 1,
//!   as in the flap flip's).
//! - The state table (`D_80800510_bsbanbflip`) is the getter [`banjo_flip_hook`]; its interrupt entry is
//!   `func_80099B94` ([`StateAnswers::answer_interrupt`]).
//! - This is not the flap flip of `bs/bflip.c` ([`super::super::flap_flip`]): another group's state; no code
//!   is shared.

use crate::actors::player::input::stick::StickZone;
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::states::beak_barge::AttackServices;
use crate::actors::player::states::feathery_flap::FlightServices;
use crate::actors::player::states::kazooie::hook_of;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState,
    StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::lerp;
use bt_core::math::vec3::Vec3;
use bt_render::animation::controller::PlaybackType;

/// The bound of the flip's functions.
pub trait BanjoFlipBounds: PlayersState + AttackServices + FlightServices {}

impl<W> BanjoFlipBounds for W where W: PlayersState + AttackServices + FlightServices {}

/// The step of the flip (the word at +0x15C): 0 ends it, 1 is the crouch, 2 the air, 3 the landing (never set).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlipStep(pub u32);

impl FlipStep {
    /// 0: the flip ends (the exit's step).
    pub const LEAVE: Self = Self(0);
    /// 1: the crouch.
    pub const CROUCH: Self = Self(1);
    /// 2: the high jump.
    pub const AIR: Self = Self(2);
    /// 3: the landing (no caller sets it).
    pub const LAND: Self = Self(3);
}

/// The step (word 0, +0x15C).
fn flip_step(scratch: &StateScratch) -> FlipStep {
    FlipStep(scratch.words[0])
}

/// The ability the flip uses up.
const FLIP_ABILITY: AbilityId = AbilityId(0x3E);
/// The animations of the crouch (`ASSET_27B_ANIM_BANBFLIP`) and of the landing (`ASSET_4B_ANIM_BSBFLIP_ENTER`).
const CROUCH_ANIMATION: i16 = 0x27B;
const LANDING_ANIMATION: i16 = 0x4B;
/// The slow walk (2: the original's `BS_STATE_1_SLOW_WALK`), the fall (0x2F), the water's landing (0x4C) and the
/// ledge grip (0xA8).
const SLOW_WALK_STATE: PlayerStateId = PlayerStateId(2);
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
const WATER_STATE: PlayerStateId = PlayerStateId(0x4C);
const LEDGE_GRIP_STATE: PlayerStateId = PlayerStateId(0xA8);

/// The speed of the flip's launch from the stick's zone (`func_80800000_bsbanbflip`): 0 in the dead zone, else
/// between 80 and 200 by the stick's place in the zone.
#[doc(alias = "func_80800000_bsbanbflip")]
pub fn flip_steer<W: BanjoFlipBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    let position = this.stick.zone_position();
    let speed = if this.stick.zone() == StickZone::Dead {
        0.0
    } else {
        lerp(position, 80.0, 200.0)
    };
    this.physics.set_target_speed(speed);
}

/// Sets the step (`__bsbanbflip_set_substate`): 0 ends the flip, 1 is the crouch, 2 the high jump, 3 the landing;
/// the step is stored last, also when no arm matches.
#[doc(alias = "__bsbanbflip_set_substate")]
pub fn set_flip_step<W: BanjoFlipBounds>(world: &mut W, player: PlayerSlot, step: FlipStep) {
    match step {
        FlipStep::LEAVE => {
            world.use_ability(FLIP_ABILITY);
            world.reset_gravity(player);
            world.reset_terminal_velocity(player);
            world.set_expression_soon(player, 0);
            world.player_mut(player).stick.reset_zones();
        }
        FlipStep::CROUCH => {
            let settings = world.animation_settings();
            let controller = world.player_mut(player).animation.controller_mut();
            controller.reset(&settings);
            controller.set_smooth_transition(false);
            controller.set_animation_index(CROUCH_ANIMATION);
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
        }
        FlipStep::AIR => {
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
            this.physics.set_vertical_velocity(800.0);
            this.physics.set_gravity(-1200.0);
            this.physics.set_terminal_velocity(-533.3);
            this.animation.controller_mut().set_duration(1.9);
            world.play_voice(player, 0x5A6, 1.0);
        }
        FlipStep::LAND => {
            let settings = world.animation_settings();
            let controller = world.player_mut(player).animation.controller_mut();
            controller.reset(&settings);
            controller.set_animation_index(LANDING_ANIMATION);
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
    world.player_mut(player).scratch.words[0] = step.0;
}

/// The flip's exit hook (`bsbanbflip_end`).
#[doc(alias = "bsbanbflip_end")]
pub fn banjo_flip_exit<W: BanjoFlipBounds>(world: &mut W, player: PlayerSlot) {
    set_flip_step(world, player, FlipStep::LEAVE);
}

/// The flip's enter hook (`bsbanbflip_init`).
#[doc(alias = "bsbanbflip_init")]
pub fn banjo_flip_enter<W: BanjoFlipBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).scratch.words[0] = 0;
    set_flip_step(world, player, FlipStep::CROUCH);
}

/// The flip's update hook (`bsbanbflip_update`).
#[doc(alias = "bsbanbflip_update")]
pub fn banjo_flip_update<W: BanjoFlipBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let this = world.player(player);
    if this.animation.is_at(0.2394)
        && this.animation.controller().playback_type() != PlaybackType::Loop
        && this.animation.controller().animation_id() == i32::from(LANDING_ANIMATION)
    {
        world.play_effect_with_volume(player, 0x3FF, 0.558, 22000);
    }
    match flip_step(&world.player(player).scratch) {
        FlipStep::CROUCH => {
            if world.player(player).animation.is_at(0.1837) {
                set_flip_step(world, player, FlipStep::AIR);
            }
        }
        FlipStep::AIR => {
            flip_steer(world, player);
            if world.player(player).animation.is_stopped() {
                next = FALL_STATE;
            }
            if world.can_grip_grab(player) {
                next = LEDGE_GRIP_STATE;
            }
        }
        FlipStep::LAND => {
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

/// The flip's state table (`D_80800510_bsbanbflip`, `bsbanbflip_entrypoint_3`).
#[doc(alias = "bsbanbflip_entrypoint_3")]
#[must_use]
pub fn banjo_flip_hook<W: BanjoFlipBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        banjo_flip_exit::<W>,
        banjo_flip_enter::<W>,
        banjo_flip_update::<W>,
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
    fn the_steer_is_zero_in_the_dead_zone_and_between_80_and_200_elsewhere() {
        let mut probe = AttackProbe::new();
        in_zone(&mut probe, StickZone::Dead, 0.5);
        probe.me().physics.set_target_speed(99.0);
        flip_steer(&mut probe, SLOT);
        assert_eq!(probe.me().physics.target_speed(), 0.0);
        for (zone, position, speed) in [
            (StickZone::First, 0.0, 80.0),
            (StickZone::First, 0.5, 140.0),
            (StickZone::Second, 1.0, 200.0),
        ] {
            in_zone(&mut probe, zone, position);
            flip_steer(&mut probe, SLOT);
            assert_eq!(probe.me().physics.target_speed(), speed);
        }
    }

    #[test]
    fn the_step_is_stored_last_also_when_no_arm_matches() {
        let mut probe = AttackProbe::new();
        set_flip_step(&mut probe, SLOT, FlipStep(9));
        assert_eq!(probe.me().scratch.words[0], 9);
        assert!(probe.log.is_empty());
        set_flip_step(&mut probe, SLOT, FlipStep::LEAVE);
        assert_eq!(probe.me().scratch.words[0], 0);
        assert_eq!(
            probe.calls("use_ability"),
            [format!("use_ability{:?}", (FLIP_ABILITY,))]
        );
    }

    #[test]
    fn the_landing_stops_and_shows_the_neutral_face() {
        let mut probe = AttackProbe::new();
        probe.me().physics.set_target_speed(50.0);
        set_flip_step(&mut probe, SLOT, FlipStep::LAND);
        assert_eq!(probe.me().scratch.words[0], 3);
        assert_eq!(probe.me().physics.target_speed(), 0.0);
        assert_eq!(probe.calls("refresh_footsteps").len(), 1);
        assert_eq!(probe.calls("set_expression"), ["set_expression(0,)"]);
    }

    #[test]
    fn the_enter_clears_the_step_before_the_crouch_sets_it() {
        let mut probe = AttackProbe::new();
        probe.me().scratch.words[0] = 3;
        banjo_flip_enter(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.words[0], 1);
        assert_eq!(probe.me().stick.zones.upper[0], 0.03);
    }

    #[test]
    fn the_water_wins_in_every_step() {
        for step in 0..4 {
            let mut probe = AttackProbe::new();
            probe.me().scratch.words[0] = step;
            probe.set("in_water", 1);
            banjo_flip_update(&mut probe, SLOT);
            assert_eq!(
                probe.calls("set_state"),
                [format!("set_state{:?}", (WATER_STATE,))]
            );
        }
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(banjo_flip_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, banjo_flip_exit::<P>));
        assert!(is(StateScript::Enter, banjo_flip_enter::<P>));
        assert!(is(StateScript::Update, banjo_flip_update::<P>));
        assert!(is(
            StateScript::Interrupt,
            <P as StateAnswers>::answer_interrupt
        ));
    }
}
