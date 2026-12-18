//! `actors::player::states::shock_jump` (TU `bs/hock.c`, overlay `bsbshock`): Banjo-Kazooie's shock jump
//! pad: the charge on the pad (state 0x21) and the high jump from it (0x22). Kazooie's own shock jump is
//! [`kazooie::shock_jump`](super::kazooie::shock_jump).
//!
//! Equivalence decisions:
//! - The scratch: word 0 "A is still held" (the charge), word 1 the charge's phase (0 rising, 1 landing;
//!   no arm for others) and, in the jump, a flag that is only ever stored 0 (its test always holds, plan
//!   C10); the first byte of the word at +0x164 is the charge sound's source ([`shock_source`]).
//! - The charge's `func_8001211C() % 2` is `frame_number() % 2 != 0` on an `i32` (a negative counter
//!   gives -1: true, as the original's remainder).
//! - The jump's update calls the controller getter without the player in the C, and its exit reads the
//!   next state without it; the player is still in the register.
//! - The state tables (`D_80800870_bsbshock`, `D_80800880_bsbshock`) are the getters
//!   [`shock_jump_charge_hook`] and [`shock_jump_hook`]; the interrupt entry of both is `func_80099B94`
//!   ([`StateAnswers::answer_interrupt`]).

use super::beak_barge::AttackServices;
use super::feathery_flap::FlightServices;
use super::kazooie::hook_of;
use crate::actors::player::input::Intent;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState,
    StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_audio::sfx::{ListenerMode, ReleasePolicy, SourceId};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The bound of the shock jump's functions.
pub trait ShockJumpBounds: PlayersState + AttackServices + FlightServices {}

impl<W> ShockJumpBounds for W where W: PlayersState + AttackServices + FlightServices {}

/// The state of the high jump from the pad (0x22).
pub const SHOCK_JUMP: PlayerStateId = PlayerStateId(0x22);

/// "A is still held" (word 0, +0x15C).
fn shock_charged(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

/// The phase (word 1, +0x160).
fn shock_phase(scratch: &StateScratch) -> u32 {
    scratch.words[1]
}

/// The byte of the charge sound's source (the first byte of the word at +0x164, byte 8 from +0x15C).
const SOURCE_BYTE: usize = 8;

/// The charge sound's source (the first byte of the word at +0x164).
pub fn shock_source(scratch: &StateScratch) -> SourceId {
    SourceId(scratch.byte(SOURCE_BYTE))
}

/// Stores the charge sound's source.
pub fn set_shock_source(scratch: &mut StateScratch, source: SourceId) {
    scratch.set_byte(SOURCE_BYTE, source.0);
}

/// The charge's animation (`ASSET_48`) and the jump's (`ASSET_49`).
const CHARGE_ANIMATION: i16 = 0x48;
const JUMP_ANIMATION: i16 = 0x49;
/// The ability the high jump uses.
const SHOCK_JUMP_ABILITY: AbilityId = AbilityId(0x45);
/// The standing state (1), the feathery flap (0x10), the rat-a-tat rap (0x11), the beak buster (0xF), the
/// fall (0x2F), the fall that hurts (0x3D), the water's landing (0x4C) and the ledge grip (0xA8).
const STAND_STATE: PlayerStateId = PlayerStateId(1);
pub const FEATHERY_FLAP_STATE: PlayerStateId = PlayerStateId(0x10);
pub const RAT_A_TAT_RAP_STATE: PlayerStateId = PlayerStateId(0x11);
const BEAK_BUSTER_STATE: PlayerStateId = PlayerStateId(0x0F);
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
const FALL_DAMAGE_STATE: PlayerStateId = PlayerStateId(0x3D);
const WATER_STATE: PlayerStateId = PlayerStateId(0x4C);
const LEDGE_GRIP_STATE: PlayerStateId = PlayerStateId(0xA8);
/// The height the model's pivot and the position are lowered by during the charge and the jump.
const CROUCH: f32 = 87.0;

/// The yaw the stick asks for, the speed of the walk and the horizontal velocity along the ideal: the
/// part both enters share.
fn steer<W: ShockJumpBounds>(world: &mut W, player: PlayerSlot) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    if world.player(player).stick.distance() != 0.0 {
        let angle = world.stick_angle_in_view(player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
    let ideal = world.player(player).yaw.ideal();
    world.player_mut(player).physics.set_target_yaw(ideal);
    world.apply_walk_speed(player);
    let this = world.player_mut(player);
    let ideal = this.yaw.ideal();
    let speed = this.physics.target_speed();
    this.physics.set_horizontal_velocity(ideal, speed);
}

/// The charge's enter hook (`bsbshock_entrypoint_0`): the crouch, the steering and a sound source
/// looping the charge's sound.
#[doc(alias = "bsbshock_entrypoint_0")]
pub fn shock_jump_charge_enter<W: ShockJumpBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(CHARGE_ANIMATION);
    controller.set_transition_duration(0.4);
    controller.set_duration(4.2);
    controller.set_subrange(0.0, 0.1061);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    steer(world, player);
    world.set_leg_pose(player, 1);
    world.set_expression(player, 1);
    world.play_squawk(player);
    let source = world.allocate_source();
    set_shock_source(&mut world.player_mut(player).scratch, source);
    world.set_listener_mode(source, ListenerMode::UNAFFECTED);
    world.reinitialize_source(source);
    world.set_release_policy(source, ReleasePolicy::HELD);
    world.set_source_sound(source, 0x41D);
    world.set_pitch_sweep(source, 1.4, 0.4, -1.2);
    world.set_pivot_height(player, -CROUCH);
    world.add_y(player, -CROUCH);
    let scratch = &mut world.player_mut(player).scratch;
    scratch.words[0] = 1;
    scratch.words[1] = 0;
}

/// The charge's update hook (`bsbshock_entrypoint_1`): sparkles, the landing's second part of the
/// animation, the charge sound, and the way on to the fall damage, the idle, the flap, the beak buster,
/// the high jump or the water.
#[doc(alias = "bsbshock_entrypoint_1")]
pub fn shock_jump_charge_update<W: ShockJumpBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.is_stable(player) {
        // The original takes the remainder by 2 of a signed counter; only its being zero matters.
        if world.frame_number() % 2 != 0 {
            world.spawn_player_sparkle(player);
        }
    } else {
        world.spawn_player_sparkle(player);
    }
    world.apply_walk_speed(player);
    let rising = world.player(player).physics.velocity().y;
    if world.button_released(player, ControllerButton::A) && rising > 0.0 {
        world.reset_gravity(player);
    }
    match shock_phase(&world.player(player).scratch) {
        0 => {
            if world.will_take_fall_damage(player) {
                next = FALL_DAMAGE_STATE;
            }
            if world.about_to_land(player, 0x82) {
                let controller = world.player_mut(player).animation.controller_mut();
                controller.set_subrange(0.0, 1.0);
                controller.set_duration(2.8);
                controller.set_playback_type(PlaybackType::Once);
                world.player_mut(player).scratch.words[1] = 1;
            }
        }
        1 => {
            if world.player(player).animation.is_at(0.11) {
                let source = shock_source(&world.player(player).scratch);
                world.play_source(source);
            }
            if world.player(player).animation.is_at(0.4036) {
                world
                    .player_mut(player)
                    .animation
                    .controller_mut()
                    .set_duration(1.4);
            }
            if world.player(player).animation.is_stopped() {
                next = STAND_STATE;
            }
        }
        _ => {}
    }
    if world.about_to_land(player, 0x3C) {
        if world.player(player).animation.timer() < 0.3637
            && world.button_released(player, ControllerButton::A)
        {
            world.player_mut(player).scratch.words[0] = 0;
        }
        if world.is_stable(player) {
            world.player_mut(player).physics.set_target_speed(0.0);
        }
    } else {
        if world.wants(player, Intent::AirFlap) {
            next = FEATHERY_FLAP_STATE;
        }
        if world.wants(player, Intent::BeakBuster) {
            next = BEAK_BUSTER_STATE;
        }
    }
    let this = world.player(player);
    if this.animation.is_at(0.3637) && shock_charged(&this.scratch) != 0 {
        next = SHOCK_JUMP;
    }
    if world.player(player).animation.is_at(0.4653) {
        world
            .player_mut(player)
            .physics
            .set_vertical_velocity(180.0);
        world.set_pivot_height(player, 0.0);
        world.add_y(player, CROUCH);
    }
    if rising < 0.0 && world.in_water(player) {
        next = WATER_STATE;
    }
    world.set_state(player, next);
}

/// The charge's exit hook (`bsbshock_entrypoint_2`): the sound source given back, the face and legs
/// reset, the crouch undone when the pivot is still lowered.
#[doc(alias = "bsbshock_entrypoint_2")]
pub fn shock_jump_charge_exit<W: ShockJumpBounds>(world: &mut W, player: PlayerSlot) {
    let source = shock_source(&world.player(player).scratch);
    world.finish_source(source);
    world.set_leg_pose(player, 0);
    world.set_expression(player, 0);
    if world.pivot_height(player) != 0.0 {
        world.set_pivot_height(player, 0.0);
        world.add_y(player, CROUCH);
    }
}

/// The charge's state table (`D_80800870_bsbshock`, `bsbshock_entrypoint_3`).
#[doc(alias = "bsbshock_entrypoint_3")]
#[must_use]
pub fn shock_jump_charge_hook<W: ShockJumpBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        shock_jump_charge_exit::<W>,
        shock_jump_charge_enter::<W>,
        shock_jump_charge_update::<W>,
        <W as StateAnswers>::answer_interrupt,
    )
}

/// The jump's enter hook (`bsbshock_entrypoint_4`): the launch animation from its middle, the steering,
/// 1250 up with the gravity -1200, the ability used.
#[doc(alias = "bsbshock_entrypoint_4")]
pub fn shock_jump_enter<W: ShockJumpBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(JUMP_ANIMATION);
    controller.set_duration(0.8);
    controller.set_start(0.6739);
    controller.set_subrange(0.0, 1.0);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    steer(world, player);
    let this = world.player_mut(player);
    this.physics.set_vertical_velocity(1250.0);
    this.physics.set_gravity(-1200.0);
    world.play_sound_plain(player, 0x408, 1.0);
    world.set_leg_pose(player, 1);
    world.set_expression(player, 1);
    world.use_ability(SHOCK_JUMP_ABILITY);
    world.set_pivot_height(player, -CROUCH);
    world.add_y(player, -CROUCH);
    world.play_effect(player, 0x43A, 1.0);
    world.player_mut(player).scratch.words[1] = 0;
}

/// The jump's update hook (`bsbshock_entrypoint_5`): sparkles while the flag is clear, the exits to the
/// fall, the tumble, the flap, the beak buster and the ledge.
#[doc(alias = "bsbshock_entrypoint_5")]
pub fn shock_jump_update<W: ShockJumpBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.apply_walk_speed(player);
    let rising = world.player(player).physics.velocity().y;
    if world.player(player).animation.is_at(0.7618) {
        world
            .player_mut(player)
            .animation
            .controller_mut()
            .set_duration(3.0);
    }
    if world.button_released(player, ControllerButton::A) && rising > 0.0 {
        world.reset_gravity(player);
    }
    if shock_phase(&world.player(player).scratch) == 0 {
        world.spawn_player_sparkle(player);
        if rising < 0.0 {
            next = FALL_STATE;
        }
    }
    if !world.is_stable(player) {
        if world.will_take_fall_damage(player) {
            next = FALL_DAMAGE_STATE;
        }
        if world.wants(player, Intent::AirFlap) {
            next = FEATHERY_FLAP_STATE;
        }
        if world.wants(player, Intent::BeakBuster) {
            next = BEAK_BUSTER_STATE;
        }
        if world.can_grip_grab(player) {
            next = LEDGE_GRIP_STATE;
        }
    }
    world.set_state(player, next);
}

/// The jump's exit hook (`bsbshock_entrypoint_6`): the gravity back unless the rap follows, the face and
/// legs reset, the crouch undone.
#[doc(alias = "bsbshock_entrypoint_6")]
pub fn shock_jump_exit<W: ShockJumpBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.next() != RAT_A_TAT_RAP_STATE {
        world.reset_gravity(player);
    }
    world.set_leg_pose(player, 0);
    world.set_expression(player, 0);
    world.set_pivot_height(player, 0.0);
    world.add_y(player, CROUCH);
}

/// The jump's state table (`D_80800880_bsbshock`, `bsbshock_entrypoint_7`).
#[doc(alias = "bsbshock_entrypoint_7")]
#[must_use]
pub fn shock_jump_hook<W: ShockJumpBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        shock_jump_exit::<W>,
        shock_jump_enter::<W>,
        shock_jump_update::<W>,
        <W as StateAnswers>::answer_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};

    /// Installs a sine table that the test computes (the original's is read from the ROM).
    fn install_sine_table() {
        use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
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

    #[test]
    fn the_source_is_the_first_byte_of_the_word_at_0x164() {
        let mut scratch = StateScratch::default();
        scratch.words[2] = 0x1234_5678;
        assert_eq!(shock_source(&scratch), SourceId(0x12));
        set_shock_source(&mut scratch, SourceId(0xAB));
        assert_eq!(scratch.words[2], 0xAB34_5678);
        assert_eq!(scratch.words[0], 0);
        assert_eq!(scratch.words[3], 0);
    }

    #[test]
    fn the_charge_takes_a_source_and_sets_it_up_in_the_originals_order() {
        install_sine_table();
        let mut probe = AttackProbe::new();
        shock_jump_charge_enter(&mut probe, SLOT);
        let source = SourceId(5);
        let after = probe
            .log
            .iter()
            .skip_while(|line| *line != "allocate_source")
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            after,
            [
                "allocate_source".to_string(),
                format!("set_listener_mode{:?}", (source, ListenerMode::UNAFFECTED)),
                format!("reinitialize_source{:?}", (source,)),
                format!("set_release_policy{:?}", (source, ReleasePolicy::HELD)),
                format!("set_source_sound{:?}", (source, 0x41D)),
                format!("set_pitch_sweep{:?}", (source, 1.4_f32, 0.4_f32, -1.2_f32)),
                format!("set_pivot_height{:?}", (-87.0_f32,)),
                format!("add_y{:?}", (-87.0_f32,)),
            ]
        );
        assert_eq!(shock_source(&probe.me().scratch), source);
        assert_eq!(probe.me().scratch.words[2] >> 24, 5);
    }

    #[test]
    fn the_charge_gives_its_source_back_and_undoes_a_lowered_pivot_only() {
        let mut probe = AttackProbe::new();
        set_shock_source(&mut probe.me().scratch, SourceId(7));
        shock_jump_charge_exit(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                format!("finish_source{:?}", (SourceId(7),)),
                format!("set_leg_pose{:?}", (0,)),
                format!("set_expression{:?}", (0,)),
                "pivot_height".to_string(),
            ]
        );
    }

    #[test]
    fn the_hooks_hand_out_the_four_functions_of_their_states() {
        type P = AttackProbe;
        let charge = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(shock_jump_charge_hook::<P>(script), expected)
        };
        assert!(charge(StateScript::Exit, shock_jump_charge_exit::<P>));
        assert!(charge(StateScript::Enter, shock_jump_charge_enter::<P>));
        assert!(charge(StateScript::Update, shock_jump_charge_update::<P>));
        assert!(charge(
            StateScript::Interrupt,
            <P as StateAnswers>::answer_interrupt
        ));
        let jump = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(shock_jump_hook::<P>(script), expected)
        };
        assert!(jump(StateScript::Exit, shock_jump_exit::<P>));
        assert!(jump(StateScript::Enter, shock_jump_enter::<P>));
        assert!(jump(StateScript::Update, shock_jump_update::<P>));
        assert!(jump(
            StateScript::Interrupt,
            <P as StateAnswers>::answer_interrupt
        ));
    }
}
