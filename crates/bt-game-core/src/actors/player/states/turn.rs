//! `actors::player::states::turn` (TU `bs/turn.c`, overlay `bsturn`): the pair's skid turn (0x0C).
//! The pair brakes from the speed it had, kicks up dust on three of every six frames and, when the
//! state ends, faces the other way (the yaw turned by 180 degrees).
//!
//! Equivalence decisions:
//! - The scratch holds the dust counter (word 0, signed: -1 to 5) and the speed at the entry
//!   (float 0).
//! - The enter calls the four mode setters one by one (the animation's, the yaw's, the turn's and
//!   the physics'), as the original does; it does not use the combined setter of the other states.
//! - The exit stops in the normalising of the yaw before any store for a yaw that is not a number or
//!   beyond the range of the normalising (the platform's stop for a float that does not fit an
//!   integer, \[O9\]); the port's yaw setter stops in the same place.
//! - The state table (`D_80800360_bsturn`) is the getter [`turn_hook`].

use super::answers::StateAnswers;
use super::beak_barge::AttackServices;
use super::kazooie::hook_of;
use super::walk::WalkServices;
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::remap_clamped;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// What the skid turn asks of other owners' code beside [`AttackServices`] and [`WalkServices`].
pub trait TurnServices {
    /// `func_8009DEC0`. A sound on the voice source, the pitch drawn between two values and the
    /// volume between two (the original passes the pitches as the bits of their floats).
    fn play_voice_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    );
}

/// The bound of the skid turn's functions.
pub trait TurnBounds: PlayersState + AttackServices + WalkServices + TurnServices {}

impl<W> TurnBounds for W where W: PlayersState + AttackServices + WalkServices + TurnServices {}

/// The states (the numbers are the original's).
const RUN_STATE: PlayerStateId = PlayerStateId(0x04);
const CROUCH_STATE: PlayerStateId = PlayerStateId(0x07);

/// The skid's animation, its duration and the duration of its transition.
const TURN_ANIMATION: i16 = 0xE;
const TURN_DURATION: f32 = 0.3;
const TURN_TRANSITION: f32 = 0.1;
/// The turn's voice: the sound, the pitch's two bounds and the volume's two.
const TURN_VOICE: i32 = 0x411;
const TURN_VOICE_PITCH: (f32, f32) = (0.95, 1.05);
const TURN_VOICE_VOLUME: (i32, i32) = (0x7530, 0x7D00);
/// The dust counter wraps to -1 from this value on.
const DUST_COUNTER_LIMIT: i32 = 6;
/// The yaw offset of the first and the third puff and the share of the speed they get.
const DUST_YAW_OFFSET: f32 = 10.0;
const DUST_SIDE_SPEED: f32 = 0.88;

/// The counter of the dust (scratch word 0), signed.
fn dust_count<W: PlayersState>(world: &W, player: PlayerSlot) -> i32 {
    world.player(player).scratch.words[0] as i32
}

/// The turn's enter (`bsturn_entrypoint_0`, F8): the skid animation (a smooth start, once), the
/// four modes, the horizontal speed kept as the entry speed, the voice and the counter at 0.
#[doc(alias = "bsturn_entrypoint_0")]
pub fn turn_enter<W: TurnBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(TURN_ANIMATION);
    controller.set_duration(TURN_DURATION);
    controller.set_transition_duration(TURN_TRANSITION);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    let this = world.player_mut(player);
    this.animation.set_update_mode(PlayerAnimUpdateMode::NORMAL);
    this.yaw.set_update_mode(YawUpdateMode(1));
    this.turn_control.set_mode(TurnMode(2));
    set_physics_mode(world, player, PlayerPhysicsMode(3));
    let velocity = world.player(player).physics.velocity();
    let entry_speed = (velocity.x * velocity.x + velocity.z * velocity.z).sqrt();
    let this = world.player_mut(player);
    this.scratch.floats[0] = entry_speed;
    world.play_voice_random(
        player,
        TURN_VOICE,
        TURN_VOICE_PITCH.0,
        TURN_VOICE_PITCH.1,
        TURN_VOICE_VOLUME.0,
        TURN_VOICE_VOLUME.1,
    );
    world.player_mut(player).scratch.words[0] = 0;
}

/// The turn's update (`bsturn_entrypoint_1`, F8): the target speed falls from the entry speed to 0
/// over the animation's time from 0.18 to 1; the counter steps (back to -1 from 6 on) and a puff of
/// dust follows for -1, 0 and 1; the run (4) when the animation has stopped, the crouch (7) while Z
/// is held, the attack or the jump when their buttons are pressed.
#[doc(alias = "bsturn_entrypoint_1")]
pub fn turn_update<W: TurnBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let this = world.player_mut(player);
    let speed = remap_clamped(
        this.animation.timer(),
        0.18,
        1.0,
        this.scratch.floats[0],
        0.0,
    );
    this.physics.set_target_speed(speed);
    let mut count = dust_count(world, player).wrapping_add(1);
    if count >= DUST_COUNTER_LIMIT {
        count = -1;
    }
    world.player_mut(player).scratch.words[0] = count as u32;
    let this = world.player(player);
    let yaw = this.physics.target_yaw();
    let speed = this.physics.horizontal_speed();
    match count {
        -1 => world.puff_at(player, yaw - DUST_YAW_OFFSET, speed * DUST_SIDE_SPEED),
        0 => world.puff_at(player, yaw, speed),
        1 => world.puff_at(player, yaw + DUST_YAW_OFFSET, speed * DUST_SIDE_SPEED),
        _ => {}
    }
    if world.player(player).animation.is_stopped() {
        next = RUN_STATE;
    }
    if world.button_held(player, ControllerButton::Z) {
        next = CROUCH_STATE;
    }
    if world.button_pressed(player, ControllerButton::B) {
        next = world.attack_state(player, next, false);
    }
    if world.button_pressed(player, ControllerButton::A) {
        next = world.jump_state(player);
    }
    world.set_state(player, next);
}

/// The turn's exit (`bsturn_entrypoint_2`, F8): the yaw turned by 180 degrees, the pitch's and the
/// roll's ideal back to 0.
#[doc(alias = "bsturn_entrypoint_2")]
pub fn turn_exit<W: TurnBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    let yaw = this.yaw.get();
    this.yaw.set(yaw - 180.0);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
}

/// The turn's state table (`D_80800360_bsturn`, `bsturn_entrypoint_3`): the hook of a script.
#[doc(alias = "bsturn_entrypoint_3")]
#[must_use]
pub fn turn_hook<W: TurnBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        turn_exit::<W>,
        turn_enter::<W>,
        turn_update::<W>,
        <W as StateAnswers>::answer_interrupt_carrying,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};
    use crate::actors::player::states::walk::probe::{clear_answers, set_answer};
    use bt_core::math::vec3::Vec3;

    impl TurnServices for AttackProbe {
        fn play_voice_random(
            &mut self,
            _: PlayerSlot,
            sound: i32,
            pitch_min: f32,
            pitch_max: f32,
            volume_min: i32,
            volume_max: i32,
        ) {
            self.log.push(format!(
                "play_voice_random{:?}",
                (sound, pitch_min, pitch_max, volume_min, volume_max)
            ));
        }
    }

    fn fresh() -> AttackProbe {
        clear_answers();
        AttackProbe::new()
    }

    #[test]
    fn the_enter_keeps_the_entry_speed_plays_the_voice_and_zeroes_the_counter() {
        let mut probe = fresh();
        probe
            .me()
            .physics
            .set_velocity(Some(&Vec3::new(3.0, 99.0, 4.0)));
        probe.me().scratch.words[0] = 5;
        turn_enter(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 5.0);
        assert_eq!(probe.me().scratch.words[0], 0);
        assert_eq!(
            probe.calls("play_voice_random"),
            [format!(
                "play_voice_random{:?}",
                (0x411, 0.95f32, 1.05f32, 0x7530, 0x7D00)
            )]
        );
        assert_eq!(probe.me().yaw.mode, YawUpdateMode(1));
        assert_eq!(probe.me().turn_control.mode, TurnMode(2));
    }

    #[test]
    fn the_counter_wraps_to_minus_1_and_puffs_for_minus_1_0_and_1_only() {
        let mut probe = fresh();
        probe.me().scratch.words[0] = 4;
        let mut counts = Vec::new();
        let mut puffs = Vec::new();
        for _ in 0..8 {
            probe.log.clear();
            turn_update(&mut probe, SLOT);
            counts.push(probe.me().scratch.words[0] as i32);
            puffs.push(probe.calls("puff_at").len());
        }
        assert_eq!(counts, [5, -1, 0, 1, 2, 3, 4, 5]);
        assert_eq!(puffs, [0, 1, 1, 1, 0, 0, 0, 0]);
    }

    #[test]
    fn the_side_puffs_turn_by_10_degrees_at_88_percent() {
        let mut probe = fresh();
        probe.me().physics.set_target_yaw(100.0);
        probe
            .me()
            .physics
            .set_velocity(Some(&Vec3::new(50.0, 0.0, 0.0)));
        probe.me().scratch.words[0] = u32::MAX - 1;
        for _ in 0..3 {
            turn_update(&mut probe, SLOT);
        }
        assert_eq!(
            probe.calls("puff_at"),
            [
                format!("puff_at{:?}", (90.0f32, 50.0f32 * 0.88)),
                format!("puff_at{:?}", (100.0f32, 50.0f32)),
                format!("puff_at{:?}", (110.0f32, 50.0f32 * 0.88)),
            ]
        );
    }

    #[test]
    fn the_decision_order_is_stop_then_z_then_attack_then_jump() {
        let mut probe = fresh();
        probe
            .me()
            .animation
            .controller_mut()
            .set_playback_type(PlaybackType::Once);
        turn_update(&mut probe, SLOT);
        let first = probe.calls("set_state").len();
        assert_eq!(first, 1);
        probe.buttons.push(("button_held", ControllerButton::Z));
        probe.log.clear();
        turn_update(&mut probe, SLOT);
        assert_eq!(
            probe.calls("set_state"),
            [format!("set_state{:?}", (PlayerStateId(7),))]
        );
        probe.buttons.push(("button_pressed", ControllerButton::B));
        set_answer("attack_state", 0x30);
        probe.log.clear();
        turn_update(&mut probe, SLOT);
        assert_eq!(
            probe.calls("attack_state"),
            [format!("attack_state{:?}", (PlayerStateId(7), false))]
        );
        probe.buttons.push(("button_pressed", ControllerButton::A));
        probe.set("jump_state", 0x51);
        probe.log.clear();
        turn_update(&mut probe, SLOT);
        assert_eq!(
            probe.calls("set_state"),
            [format!("set_state{:?}", (PlayerStateId(0x51),))]
        );
    }

    #[test]
    fn the_exit_turns_the_yaw_by_180_and_levels_pitch_and_roll() {
        let mut probe = fresh();
        probe.me().yaw.angle = 270.0;
        probe.me().pitch.angle = 12.0;
        turn_exit(&mut probe, SLOT);
        assert_eq!(probe.me().yaw.get(), 90.0);
        assert_eq!(probe.me().pitch.ideal, 0.0);
        assert_eq!(probe.me().roll.ideal, 0.0);
    }

    #[test]
    fn the_turn_hook_hands_out_its_four_functions() {
        type P = AttackProbe;
        let is = |got: StateHook<P>, expected: StateHook<P>| std::ptr::fn_addr_eq(got, expected);
        let carrying: StateHook<P> = <P as StateAnswers>::answer_interrupt_carrying;
        assert!(is(turn_hook::<P>(StateScript::Exit), turn_exit::<P>));
        assert!(is(turn_hook::<P>(StateScript::Enter), turn_enter::<P>));
        assert!(is(turn_hook::<P>(StateScript::Update), turn_update::<P>));
        assert!(is(turn_hook::<P>(StateScript::Interrupt), carrying));
    }
}
