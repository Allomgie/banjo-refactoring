//! `actors::player::states::feathery_flap` (TU `bs/bflap.c`, overlay `bsbflap`): Banjo-Kazooie's feathery
//! flap (state 0x10), with the services the flap, the flip ([`flap_flip`](super::flap_flip)) and the shock
//! jump ([`shock_jump`](super::shock_jump)) ask of other owners' code ([`FlightServices`]).
//!
//! Equivalence decisions:
//! - The scratch words are views: the phase (word 0, +0x15C), the beats so far (word 1, +0x160), the
//!   time of the previous frame (float 0, +0x16C) and the time in the state (float 1, +0x170).
//! - The update's arms 1 to 3 share five calls (the fall's restart, the time, the beat count, the
//!   duration and the sounds); they are `flap_frame`, called by the arms in the original's order.
//! - The sounds' random draw (`func_800DC178`) is made only when the animation is the flap's loop and
//!   at its mark, in the original's short-circuit order.
//! - The marks are `f32` literals (the original passes the floats as such).
//! - The phase's `switch` has no arm for other values: nothing runs then.
//! - The state table (`D_80800750_bsbflap`) is the getter [`feathery_flap_hook`]; its interrupt entry is
//!   `func_80099B94` ([`AttackServices::answer_interrupt`]).

use super::beak_barge::AttackServices;
use super::kazooie::hook_of;
use crate::actors::player::input::Intent;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    PlayersState, StateHook, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_audio::sfx::{ListenerMode, ReleasePolicy, SourceId};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// What the flap, the flip and the shock jump ask of other owners' code besides what the six attack
/// states ask ([`AttackServices`]): one method per original callee (the verification adapter answers
/// each by a stub at the callee's address). A narrow trait of this group (note 12); the player's own
/// blocks are used directly.
pub trait FlightServices {
    /// `bastick_getAngleRelativeToBanjo`. The stick's angle turned by the view of the player's camera.
    fn stick_angle_in_view(&mut self, player: PlayerSlot) -> f32;
    /// `func_8008E260`. Whether the fall ahead does damage.
    fn will_take_fall_damage(&mut self, player: PlayerSlot) -> bool;
    /// `bainput_should_beak_bust` ([`Intent::BeakBuster`]) and `bainput_func_80097DF4`
    /// ([`Intent::AirFlap`]): whether the intent is wanted.
    fn wants(&mut self, player: PlayerSlot, intent: Intent) -> bool;
    /// `func_8008DA24`. Whether the player may grip a ledge.
    fn can_grip_grab(&mut self, player: PlayerSlot) -> bool;
    /// `func_800956B8`. Restarts the fall from the player's position.
    fn reset_fall_height(&mut self, player: PlayerSlot);
    /// `func_800A0D14`. The face's expression after some seconds.
    fn set_expression_after(&mut self, player: PlayerSlot, expression: i32, delay: f32);
    /// `func_800A0D44`. The face's expression in 0.2 seconds.
    fn set_expression_soon(&mut self, player: PlayerSlot, expression: i32);
    /// `func_800A0CE8`. The leg pose.
    fn set_leg_pose(&mut self, player: PlayerSlot, pose: i32);
    /// `func_8009DB04`. A sound at the player with a pitch and a volume.
    fn play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009DBF0`. A sound at the player at the standard volume.
    fn play_sound_plain(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8009DF58`. A sound on the effect source.
    fn play_effect(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_800DC178`. A random float between the bounds.
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_800A01F8`. The state the buttons ask for; `state` where none.
    fn state_from_buttons(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId;
    /// `func_80092BF4`. The height of the point the model turns about.
    fn pivot_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_80093300`. Sets the height of the point the model turns about.
    fn set_pivot_height(&mut self, player: PlayerSlot, height: f32);
    /// `func_8009C1B4`. Raises the player's position by `dy`.
    fn add_y(&mut self, player: PlayerSlot, dy: f32);
    /// `func_8009FC80`. One sparkle at the player.
    fn spawn_player_sparkle(&mut self, player: PlayerSlot);
    /// `func_8001211C`. The frame counter.
    fn frame_number(&mut self) -> i32;
    /// `func_800C2E04`. Takes a sound source of the pool.
    fn allocate_source(&mut self) -> SourceId;
    /// `func_800C3418`. Sets how a source is heard.
    fn set_listener_mode(&mut self, source: SourceId, mode: ListenerMode);
    /// `func_800C2E40`. Prepares a source to be played again.
    fn reinitialize_source(&mut self, source: SourceId);
    /// `func_800C330C`. Sets when a source is released.
    fn set_release_policy(&mut self, source: SourceId, policy: ReleasePolicy);
    /// `func_800C301C`. Sets a source's sound.
    fn set_source_sound(&mut self, source: SourceId, sound: i32);
    /// `func_800C3730`. Sets a source's pitch sweep (start, limit, speed).
    fn set_pitch_sweep(&mut self, source: SourceId, pitch: f32, limit: f32, speed: f32);
    /// `func_800C3BDC`. Plays a source.
    fn play_source(&mut self, source: SourceId);
    /// `func_800C2FDC`. Gives a source back to the pool.
    fn finish_source(&mut self, source: SourceId);
}

/// The bound of the feathery flap's functions.
pub trait FeatheryFlapBounds: PlayersState + AttackServices + FlightServices {}

impl<W> FeatheryFlapBounds for W where W: PlayersState + AttackServices + FlightServices {}

/// The phase (word 0, +0x15C).
fn flap_phase(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

/// The beats so far (word 1, +0x160).
fn flap_beats(scratch: &StateScratch) -> u32 {
    scratch.words[1]
}

/// The time of the previous frame (float 0, +0x16C).
fn flap_previous_time(scratch: &StateScratch) -> f32 {
    scratch.floats[0]
}

/// The time in the state (float 1, +0x170).
fn flap_time(scratch: &StateScratch) -> f32 {
    scratch.floats[1]
}

/// The flag set by the first flap (flag 0x12).
const HAS_FLAPPED: PlayerFlagId = PlayerFlagId::HAS_FLAPPED;
/// The step timer the flap lasts by (timer 0).
const FLAP_TIMER: StepTimerId = StepTimerId(0);
/// The ability the flap uses up.
const FLAP_ABILITY: AbilityId = AbilityId(0x3D);
/// The animations of the start (`ASSET_18_ANIM_BSBFLAP_ENTER`) and of the flap (`ASSET_17_ANIM_BSBFLAP`).
const ENTER_ANIMATION: i32 = 0x18;
const FLAP_ANIMATION: i16 = 0x17;
/// The fall (row 0x2F), the slow walk (2: the original's `BS_STATE_1_SLOW_WALK`, the enum's second 1), the beak buster (0xF), the ledge grip (0xA8), the water's
/// landing (0x4C) and the fall that hurts (0x3D).
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
const SLOW_WALK_STATE: PlayerStateId = PlayerStateId(2);
const BEAK_BUSTER_STATE: PlayerStateId = PlayerStateId(0x0F);
const LEDGE_GRIP_STATE: PlayerStateId = PlayerStateId(0xA8);
const WATER_STATE: PlayerStateId = PlayerStateId(0x4C);
const FALL_DAMAGE_STATE: PlayerStateId = PlayerStateId(0x3D);

/// The flap's enter hook (`bsbflap_init`).
#[doc(alias = "bsbflap_init")]
pub fn feathery_flap_enter<W: FeatheryFlapBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once(&settings, ENTER_ANIMATION, 0.3);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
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
    this.physics.set_vertical_velocity(0.0);
    this.physics.set_gravity(-1100.0);
    world.set_expression(player, 1);
    let this = world.player_mut(player);
    this.flags.set(HAS_FLAPPED);
    this.step_timers.set(FLAP_TIMER, 2.5);
    world.play_squawk(player);
    let scratch = &mut world.player_mut(player).scratch;
    scratch.words[1] = 0;
    scratch.words[0] = 0;
    scratch.floats[1] = 0.0;
}

/// Counts a beat when the animation is at its mark (`func_80800120_bsbflap`).
#[doc(alias = "func_80800120_bsbflap")]
pub fn count_flap_beat<W: FeatheryFlapBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).animation.is_at(0.9) {
        let scratch = &mut world.player_mut(player).scratch;
        scratch.words[1] = scratch.words[1].wrapping_add(1);
    }
}

/// The flap animation's duration by the beats so far (`func_80800168_bsbflap`).
#[doc(alias = "func_80800168_bsbflap")]
pub fn flap_duration(beats: u32) -> f32 {
    match beats {
        0 => 0.15,
        1 => 0.2,
        2 => 0.27,
        3 => 0.38,
        4 => 0.4,
        _ => 0.7,
    }
}

/// Sets the animation's duration by the beats (`func_808001D8_bsbflap`).
#[doc(alias = "func_808001D8_bsbflap")]
pub fn set_flap_duration<W: FeatheryFlapBounds>(world: &mut W, player: PlayerSlot) {
    let duration = flap_duration(flap_beats(&world.player(player).scratch));
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_duration(duration);
}

/// The time of the frame becomes the previous one and the frame's step is added (`func_80800210_bsbflap`).
#[doc(alias = "func_80800210_bsbflap")]
pub fn advance_flap_time<W: FeatheryFlapBounds>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_delta();
    let scratch = &mut world.player_mut(player).scratch;
    scratch.floats[0] = scratch.floats[1];
    scratch.floats[1] += delta;
}

/// Whether `time` lies between the previous frame's time and this frame's (`func_80800248_bsbflap`).
#[doc(alias = "func_80800248_bsbflap")]
pub fn flap_time_crossed(scratch: &StateScratch, time: f32) -> bool {
    flap_previous_time(scratch) <= time && time < flap_time(scratch)
}

/// The flap's sounds (`func_80800294_bsbflap`): the beat at 0.08 seconds, the voice late in the flap, and
/// an effect at the loop's start with a random pitch.
#[doc(alias = "func_80800294_bsbflap")]
pub fn play_flap_sounds<W: FeatheryFlapBounds>(world: &mut W, player: PlayerSlot) {
    if flap_time_crossed(&world.player(player).scratch, 0.08) {
        world.play_sound(player, 0x4435, 1.24, 0x4E20);
    }
    if 0.7 < flap_time(&world.player(player).scratch)
        && world.player(player).animation.is_at(0.5698)
    {
        world.play_voice_with_volume(player, 0x4431, 1.0, 22000);
    }
    let this = world.player(player);
    if this.animation.controller().animation_id() == i32::from(FLAP_ANIMATION)
        && this.animation.is_at(0.02)
    {
        let pitch = world.next_float_in(0.92, 1.02);
        world.play_effect_with_volume(player, 0x3FF, pitch, 16000);
    }
}

/// The five calls arms 1 to 3 of the update share, in the original's order.
fn flap_frame<W: FeatheryFlapBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_fall_height(player);
    advance_flap_time(world, player);
    count_flap_beat(world, player);
    set_flap_duration(world, player);
    play_flap_sounds(world, player);
}

/// Lets go of the flap: the gravity and the terminal velocity back, a slow animation.
fn end_flap<W: FeatheryFlapBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    world.reset_terminal_velocity(player);
    let this = world.player_mut(player);
    this.animation.controller_mut().set_duration(1.0);
}

/// The flap's update hook (`bsbflap_update`).
#[doc(alias = "bsbflap_update")]
pub fn feathery_flap_update<W: FeatheryFlapBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.apply_walk_speed(player);
    match flap_phase(&world.player(player).scratch) {
        0 => {
            world.reset_fall_height(player);
            advance_flap_time(world, player);
            play_flap_sounds(world, player);
            if world.player(player).animation.is_at(0.9) {
                let duration = flap_duration(flap_beats(&world.player(player).scratch));
                let this = world.player_mut(player);
                let controller = this.animation.controller_mut();
                controller.set_smooth_transition(false);
                controller.set_animation_index(FLAP_ANIMATION);
                controller.set_duration(duration);
                controller.set_playback_type(PlaybackType::Loop);
                controller.set_start(0.0);
                controller.start();
                this.physics.set_vertical_velocity(280.0);
                this.physics.set_gravity(-1100.0);
                this.physics.set_terminal_velocity(-399.9);
                this.scratch.words[0] = 1;
            }
        }
        1 => {
            flap_frame(world, player);
            if 0.67 <= flap_time(&world.player(player).scratch) {
                world.player_mut(player).scratch.words[0] = 2;
            }
        }
        2 => {
            flap_frame(world, player);
            if flap_beats(&world.player(player).scratch) == 4 {
                world.player_mut(player).scratch.words[0] = 3;
            }
            if world.button_released(player, ControllerButton::A) {
                end_flap(world, player);
                world.player_mut(player).scratch.words[0] = 4;
            }
        }
        3 => {
            flap_frame(world, player);
            if world.button_released(player, ControllerButton::A) {
                end_flap(world, player);
                world.set_fall_mode(player, 2);
                world.player_mut(player).scratch.words[0] = 4;
            } else {
                let physics = &mut world.player_mut(player).physics;
                let speed = physics.target_speed() * 0.35;
                physics.set_target_speed(speed);
            }
        }
        4 if world.will_take_fall_damage(player) => next = FALL_DAMAGE_STATE,
        _ => {}
    }
    let delta = world.frame_delta();
    let this = world.player_mut(player);
    this.step_timers.count_down(FLAP_TIMER, delta);
    if this.step_timers.is_zero(FLAP_TIMER) {
        next = FALL_STATE;
    }
    if world.wants(player, Intent::BeakBuster) {
        next = BEAK_BUSTER_STATE;
    }
    if world.can_grip_grab(player) {
        next = LEDGE_GRIP_STATE;
    }
    if world.is_stable(player) {
        world.refresh_footsteps(player);
        next = SLOW_WALK_STATE;
    }
    if world.in_water(player) {
        next = WATER_STATE;
    }
    world.set_state(player, next);
}

/// The flap's exit hook (`bsbflap_end`).
#[doc(alias = "bsbflap_end")]
pub fn feathery_flap_exit<W: FeatheryFlapBounds>(world: &mut W, player: PlayerSlot) {
    world.use_ability(FLAP_ABILITY);
    world.reset_gravity(player);
    world.reset_terminal_velocity(player);
    world.set_expression_after(player, 0, 0.2);
}

/// The flap's state table (`D_80800750_bsbflap`, `bsbflap_entrypoint_3`).
#[doc(alias = "bsbflap_entrypoint_3")]
#[must_use]
pub fn feathery_flap_hook<W: FeatheryFlapBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        feathery_flap_exit::<W>,
        feathery_flap_enter::<W>,
        feathery_flap_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// The test world of the flight and carry states: the attack states' probe, which answers the services of
/// the group with the answers "no", 0 and a zero vector, and logs each call.
#[cfg(test)]
pub(super) mod probe_services {
    use super::*;
    use crate::actors::player::states::beak_barge::probe::AttackProbe;

    impl FlightServices for AttackProbe {
        fn stick_angle_in_view(&mut self, _: PlayerSlot) -> f32 {
            self.log.push("stick_angle_in_view".to_string());
            0.0
        }
        fn will_take_fall_damage(&mut self, _: PlayerSlot) -> bool {
            self.log.push("will_take_fall_damage".to_string());
            false
        }
        fn wants(&mut self, _: PlayerSlot, intent: Intent) -> bool {
            self.log.push(format!("wants{:?}", (intent,)));
            false
        }
        fn can_grip_grab(&mut self, _: PlayerSlot) -> bool {
            self.log.push("can_grip_grab".to_string());
            false
        }
        fn reset_fall_height(&mut self, _: PlayerSlot) {
            self.log.push("reset_fall_height".to_string());
        }
        fn set_expression_after(&mut self, _: PlayerSlot, expression: i32, delay: f32) {
            self.log
                .push(format!("set_expression_after{:?}", (expression, delay)));
        }
        fn set_expression_soon(&mut self, _: PlayerSlot, expression: i32) {
            self.log
                .push(format!("set_expression_soon{:?}", (expression,)));
        }
        fn set_leg_pose(&mut self, _: PlayerSlot, pose: i32) {
            self.log.push(format!("set_leg_pose{:?}", (pose,)));
        }
        fn play_sound(&mut self, _: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
            self.log
                .push(format!("play_sound{:?}", (sound, pitch, volume)));
        }
        fn play_sound_plain(&mut self, _: PlayerSlot, sound: i32, pitch: f32) {
            self.log
                .push(format!("play_sound_plain{:?}", (sound, pitch)));
        }
        fn play_effect(&mut self, _: PlayerSlot, sound: i32, pitch: f32) {
            self.log.push(format!("play_effect{:?}", (sound, pitch)));
        }
        fn next_float_in(&mut self, low: f32, high: f32) -> f32 {
            self.log.push(format!("next_float_in{:?}", (low, high)));
            low
        }
        fn state_from_buttons(&mut self, _: PlayerSlot, state: PlayerStateId) -> PlayerStateId {
            self.log.push(format!("state_from_buttons{:?}", (state,)));
            state
        }
        fn pivot_height(&mut self, _: PlayerSlot) -> f32 {
            self.log.push("pivot_height".to_string());
            0.0
        }
        fn set_pivot_height(&mut self, _: PlayerSlot, height: f32) {
            self.log.push(format!("set_pivot_height{:?}", (height,)));
        }
        fn add_y(&mut self, _: PlayerSlot, dy: f32) {
            self.log.push(format!("add_y{:?}", (dy,)));
        }
        fn spawn_player_sparkle(&mut self, _: PlayerSlot) {
            self.log.push("spawn_player_sparkle".to_string());
        }
        fn frame_number(&mut self) -> i32 {
            self.log.push("frame_number".to_string());
            0
        }
        fn allocate_source(&mut self) -> SourceId {
            self.log.push("allocate_source".to_string());
            SourceId(5)
        }
        fn set_listener_mode(&mut self, source: SourceId, mode: ListenerMode) {
            self.log
                .push(format!("set_listener_mode{:?}", (source, mode)));
        }
        fn reinitialize_source(&mut self, source: SourceId) {
            self.log.push(format!("reinitialize_source{:?}", (source,)));
        }
        fn set_release_policy(&mut self, source: SourceId, policy: ReleasePolicy) {
            self.log
                .push(format!("set_release_policy{:?}", (source, policy)));
        }
        fn set_source_sound(&mut self, source: SourceId, sound: i32) {
            self.log
                .push(format!("set_source_sound{:?}", (source, sound)));
        }
        fn set_pitch_sweep(&mut self, source: SourceId, pitch: f32, limit: f32, speed: f32) {
            self.log.push(format!(
                "set_pitch_sweep{:?}",
                (source, pitch, limit, speed)
            ));
        }
        fn play_source(&mut self, source: SourceId) {
            self.log.push(format!("play_source{:?}", (source,)));
        }
        fn finish_source(&mut self, source: SourceId) {
            self.log.push(format!("finish_source{:?}", (source,)));
        }
    }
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
    fn the_flap_duration_follows_the_beats() {
        let table = [0.15, 0.2, 0.27, 0.38, 0.4, 0.7, 0.7];
        for (beats, duration) in (0..).zip(table) {
            assert_eq!(flap_duration(beats), duration);
        }
        assert_eq!(flap_duration(u32::MAX), 0.7);
    }

    #[test]
    fn a_time_is_crossed_from_the_previous_time_on_to_the_new_one_exclusive() {
        let scratch = |previous: f32, time: f32| {
            let mut scratch = StateScratch::default();
            scratch.floats[0] = previous;
            scratch.floats[1] = time;
            scratch
        };
        assert!(flap_time_crossed(&scratch(0.05, 0.1), 0.08));
        assert!(flap_time_crossed(&scratch(0.08, 0.1), 0.08));
        assert!(!flap_time_crossed(&scratch(0.05, 0.08), 0.08));
        assert!(!flap_time_crossed(&scratch(0.09, 0.1), 0.08));
        assert!(!flap_time_crossed(&scratch(0.1, 0.05), 0.08));
    }

    #[test]
    fn the_time_advances_by_the_frame_and_keeps_the_previous_one() {
        let mut probe = AttackProbe::new();
        probe.set_float("frame_delta", 0.25);
        probe.me().scratch.floats[1] = 1.0;
        advance_flap_time(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 1.0);
        assert_eq!(probe.me().scratch.floats[1], 1.25);
    }

    #[test]
    fn the_enter_clears_the_phase_the_beats_and_the_time() {
        install_sine_table();
        let mut probe = AttackProbe::new();
        probe.me().scratch.words = [7, 8, 9, 10];
        probe.me().scratch.floats = [1.0, 2.0, 3.0];
        feathery_flap_enter(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.words, [0, 0, 9, 10]);
        assert_eq!(probe.me().scratch.floats, [1.0, 0.0, 3.0]);
        assert_eq!(probe.me().step_timers.get(FLAP_TIMER), 2.5);
        assert!(!probe.me().flags.is_clear(HAS_FLAPPED));
    }

    #[test]
    fn the_exit_gives_the_ability_up_and_the_face_back() {
        let mut probe = AttackProbe::new();
        feathery_flap_exit(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                format!("use_ability{:?}", (FLAP_ABILITY,)),
                "reset_gravity".to_string(),
                "reset_terminal_velocity".to_string(),
                format!("set_expression_after{:?}", (0, 0.2_f32)),
            ]
        );
    }

    #[test]
    fn the_second_phase_starts_at_the_time_0_67_inclusive() {
        for (time, phase) in [(0.67_f32, 2), (0.66, 1)] {
            let mut probe = AttackProbe::new();
            probe.set_float("frame_delta", 0.0);
            probe.me().scratch.words[0] = 1;
            probe.me().scratch.floats[1] = time;
            feathery_flap_update(&mut probe, SLOT);
            assert_eq!(probe.me().scratch.words[0], phase, "time {time}");
        }
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(feathery_flap_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, feathery_flap_exit::<P>));
        assert!(is(StateScript::Enter, feathery_flap_enter::<P>));
        assert!(is(StateScript::Update, feathery_flap_update::<P>));
        assert!(is(
            StateScript::Interrupt,
            <P as AttackServices>::answer_interrupt
        ));
    }
}
