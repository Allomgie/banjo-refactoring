//! `actors::transformations::mumbo::states::wand_attack` (TU `bs/mum/attack.c`, overlay
//! `bsmumattack`): Mumbo's wand attack (0xF7): the swing, a charge while B is held, the release.
//!
//! Scratch (G7): the phase is the word +0x15C ([`WandAttackPhase`]); byte 0 of the word +0x160
//! is the charge's sound source (0 none); +0x164 is the wand's light (0 none); +0x168 is a mark
//! only the enter writes (no reader); the float +0x16C is the light's brightness.

use super::common::{MumboBounds, enter_mumbo_session, leave_mumbo_session, mumbo_interrupt, row};
use crate::actors::framework::world::SoundScriptRef;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook,
    StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_audio::sfx::SourceId;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::{PlaybackType, TimingMode};

/// The attack's phases (the scratch word +0x15C), closed: only the setter writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WandAttackPhase {
    /// Nothing: the exit's phase.
    Idle,
    /// The swing, up to the wand's raise.
    Swing,
    /// The charge: the wand's loop while B is held, for at most 3 seconds.
    Charge,
    /// The release: the animation goes on to its end.
    Release,
}

impl WandAttackPhase {
    /// The scratch word of the phase.
    fn word(self) -> u32 {
        match self {
            Self::Idle => 0,
            Self::Swing => 1,
            Self::Charge => 2,
            Self::Release => 3,
        }
    }

    /// The phase of a scratch word; the original's `switch` has no `default`.
    fn from_word(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Idle),
            1 => Some(Self::Swing),
            2 => Some(Self::Charge),
            3 => Some(Self::Release),
            _ => None,
        }
    }
}

/// The player's flag the swing sets while the wand strikes (0x2C).
const STRIKE_FLAG: PlayerFlagId = PlayerFlagId(0x2C);
/// The charge's step timer and its length.
const CHARGE_TIMER: StepTimerId = StepTimerId(0);
const CHARGE_TIME: f32 = 3.0;
/// The charge's sound script (a symbol of the overlay's data; `D_808006F0_bsmumattack`).
const CHARGE_SCRIPT: SoundScriptRef = SoundScriptRef(0);
/// The byte of the scratch the charge's sound source is.
const SOURCE_BYTE: usize = 4;

/// The attack's animation (index) and its duration.
const ATTACK_ANIMATION: i32 = 0x9F;
const ATTACK_DURATION: f32 = 1.0;
/// The yaw's turn while attacking: the speed and the limit.
const ATTACK_YAW: (f32, f32) = (300.0, 3.5);
/// The loop's range of the charge, and where the animation has to be to enter it.
const CHARGE_LOOP: (f32, f32) = (0.5666, 0.6333);
/// The swing's times: the strike's start, the voice's, the charge's start and its decision.
const STRIKE_START: f32 = 0.15;
const VOICE_TIME: f32 = 0.1815;
const CHARGE_START: f32 = 0.335;
const DECISION_TIME: f32 = 0.5666;
/// The swing's voice and its sound (pitch).
const SWING_VOICE: i32 = 0x50D;
const SWING_SOUND: (i32, f32) = (0x3FF, 1.13);
/// The charge's seconds that scale the intensity, the pitch and the brightness.
const CHARGE_SCALE_TIME: f32 = 0.7;
const CHARGE_PITCH: (f32, f32) = (0.5, 1.0);
/// Where the charge's timer fades the glow, and ends the strike.
const FADE_AT: f32 = 0.4;
const STRIKE_END_AT: f32 = 0.2;
/// The two voices of a full charge (a coin decides).
const RELEASE_VOICES: (i32, i32) = (0x512, 0x513);
const VOICE_CHANCE: f32 = 0.5;
/// The release ends in the landing when the animation passed this.
const RELEASE_END: f32 = 0.9;
/// The radius of the wand's strike.
const STRIKE_RADIUS: f32 = 60.0;
/// The light's radii, and its colours' scales (bright / dim).
const LIGHT_RADII: (f32, f32) = (120.0, 500.0);
const BRIGHT_SCALE: f32 = 255.0;
const DIM_SCALE: f32 = 100.0;

/// Ends the charge's effects (`func_80800000_bsmumattack`): the sound source and the light.
#[doc(alias = "func_80800000_bsmumattack")]
pub fn release_charge_effects<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let source = world.player(player).scratch.byte(SOURCE_BYTE);
    if source != 0 {
        world.finish_source(SourceId(source));
        world.player_mut(player).scratch.set_byte(SOURCE_BYTE, 0);
    }
    let light = world.player(player).scratch.words[2];
    if light != 0 {
        world.reset_light(light);
        world.player_mut(player).scratch.words[2] = 0;
    }
}

/// Forgets the charge's effects without ending them (`func_80800054_bsmumattack`).
#[doc(alias = "func_80800054_bsmumattack")]
pub fn forget_charge_effects<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let scratch = &mut world.player_mut(player).scratch;
    scratch.set_byte(SOURCE_BYTE, 0);
    scratch.words[2] = 0;
}

/// Starts the charge's effects (`func_80800060_bsmumattack`): the sound source and a light of
/// full brightness.
#[doc(alias = "func_80800060_bsmumattack")]
pub fn start_charge_effects<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let source = world.start_source(player, None, CHARGE_SCRIPT);
    let light = world.allocate_light();
    let scratch = &mut world.player_mut(player).scratch;
    scratch.set_byte(SOURCE_BYTE, source.0);
    scratch.words[2] = light;
    scratch.floats[0] = 1.0;
}

/// Sets the charge's sound pitch while the source runs (`func_808000AC_bsmumattack`).
#[doc(alias = "func_808000AC_bsmumattack")]
pub fn set_charge_pitch<W: MumboBounds>(world: &mut W, player: PlayerSlot, strength: f32) {
    let source = world.player(player).scratch.byte(SOURCE_BYTE);
    if source != 0 {
        world.set_source_pitch(SourceId(source), strength);
    }
}

/// Places and colours the wand's light, if it has one (`func_808000E0_bsmumattack`): at the
/// wand's tip, then its radii and its colour (the original's order): white by the brightness in a
/// bright light, red otherwise (the brightness cut to an integer: stop point C12).
#[doc(alias = "func_808000E0_bsmumattack")]
pub fn update_wand_light<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let light = world.player(player).scratch.words[2];
    if light == 0 {
        return;
    }
    let position = world.wand_tip(player);
    world.set_light_position(light, &position);
    let brightness = world.player(player).scratch.floats[0];
    let color = if world.bright_light() {
        let level = truncate_to_i32(brightness * BRIGHT_SCALE);
        (level, level, level)
    } else {
        (truncate_to_i32(brightness * DIM_SCALE), 0, 0)
    };
    world.set_light_radii(light, LIGHT_RADII.0, LIGHT_RADII.1);
    world.set_light_color(light, color.0, color.1, color.2);
}

/// Switches the attack to a phase (`func_808001B4_bsmumattack`, K&R: the player comes from the
/// caller): the phase is stored first. Idle sets the animation's timing by frames; the swing wants
/// the glow; the charge loops a short range at thirtieths of a second for 3 seconds; the release
/// stops the strike, fades the glow and plays the animation to its end.
#[doc(alias = "func_808001B4_bsmumattack")]
pub fn set_attack_phase<W: MumboBounds>(world: &mut W, player: PlayerSlot, phase: WandAttackPhase) {
    world.player_mut(player).scratch.words[0] = phase.word();
    match phase {
        WandAttackPhase::Idle => {
            let controller = world.player_mut(player).animation.controller_mut();
            controller.set_timing_mode(TimingMode::Frame);
        }
        WandAttackPhase::Swing => world.want_wand_glow(player),
        WandAttackPhase::Charge => {
            let controller = world.player_mut(player).animation.controller_mut();
            if controller.animation_timer() >= CHARGE_LOOP.1 {
                controller.set_animation_timer(CHARGE_LOOP.0);
            }
            controller.set_subrange(CHARGE_LOOP.0, CHARGE_LOOP.1);
            controller.set_playback_type(PlaybackType::LoopSubrange);
            controller.set_timing_mode(TimingMode::FixedThirtieth);
            world
                .player_mut(player)
                .step_timers
                .set(CHARGE_TIMER, CHARGE_TIME);
        }
        WandAttackPhase::Release => {
            world.player_mut(player).flags.clear(STRIKE_FLAG);
            world.fade_wand_glow(player);
            let block = world.player_mut(player);
            let controller = block.animation.controller_mut();
            controller.set_timing_mode(TimingMode::Frame);
            controller.set_playback_type(PlaybackType::Once);
            block.animation.set_end(1.0);
        }
    }
}

/// The attack's exit (`func_808002E8_bsmumattack`): the idle phase, the wand's sparkles off, the
/// effects ended, the strike over, the glow dropped, the session's end.
#[doc(alias = "func_808002E8_bsmumattack")]
pub fn attack_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    set_attack_phase(world, player, WandAttackPhase::Idle);
    world.set_wand_intensity(player, 0.0);
    release_charge_effects(world, player);
    world.player_mut(player).flags.clear(STRIKE_FLAG);
    world.drop_wand_glow(player);
    leave_mumbo_session(world, player);
}

/// The attack's enter (`func_80800344_bsmumattack`): the session, a fresh glow, the swing's
/// animation, the modes and the yaw's turn; standing still.
#[doc(alias = "func_80800344_bsmumattack")]
pub fn attack_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    world.reset_wand_glow(player);
    world.player_mut(player).scratch.words[3] = 1;
    forget_charge_effects(world, player);
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_once_smooth(
        &settings,
        ATTACK_ANIMATION,
        ATTACK_DURATION,
    );
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(3),
        TurnMode(8),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.yaw.set_bounded_speed(ATTACK_YAW.0, ATTACK_YAW.1);
    block.physics.set_target_speed(0.0);
    block.scratch.words[0] = WandAttackPhase::Idle.word();
    set_attack_phase(world, player, WandAttackPhase::Swing);
}

/// The attack's update (`func_808003DC_bsmumattack`): by the phase; the strike while its flag is
/// set, the light, and the state.
#[doc(alias = "func_808003DC_bsmumattack")]
pub fn attack_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    match WandAttackPhase::from_word(world.player(player).scratch.words[0]) {
        Some(WandAttackPhase::Swing) => swing_update(world, player),
        Some(WandAttackPhase::Charge) => charge_update(world, player),
        Some(WandAttackPhase::Release) => {
            world.set_wand_intensity(player, 0.0);
            if world
                .player(player)
                .animation
                .controller()
                .has_passed(RELEASE_END)
            {
                next = PlayerStateId::MUMBO_LAND;
            }
        }
        Some(WandAttackPhase::Idle) | None => {}
    }
    if world.player(player).flags.get(STRIKE_FLAG) != 0 {
        world.strike_with_wand(player, STRIKE_RADIUS);
    }
    update_wand_light(world, player);
    world.set_state(player, next);
}

/// The swing's part of the update: the strike's start, the voice, the charge's start, and at the
/// decision the charge (B held) or the release.
fn swing_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let passed =
        |world: &mut W, time: f32| world.player(player).animation.controller().has_passed(time);
    if passed(world, STRIKE_START) {
        world.player_mut(player).flags.set(STRIKE_FLAG);
    }
    if passed(world, VOICE_TIME) {
        world.play_voice(player, SWING_VOICE, 1.0);
        world.play_sound_plain(player, SWING_SOUND.0, SWING_SOUND.1);
    }
    if passed(world, CHARGE_START) {
        world.set_wand_intensity(player, 1.0);
        start_charge_effects(world, player);
    }
    if passed(world, DECISION_TIME) {
        let next = if world.button_held(player, ControllerButton::B) {
            WandAttackPhase::Charge
        } else {
            WandAttackPhase::Release
        };
        set_attack_phase(world, player, next);
    }
}

/// The charge's part of the update: the timer runs down and scales the sparkles, the pitch and the
/// brightness; the glow fades and the strike ends near the end; at the end a voice; B released or
/// the time up leaves for the release.
fn charge_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_time().delta();
    world
        .player_mut(player)
        .step_timers
        .count_down(CHARGE_TIMER, delta);
    let time = world.player(player).step_timers.get(CHARGE_TIMER);
    let scale = |low: f32, high: f32| remap_clamped(time, 0.0, CHARGE_SCALE_TIME, low, high);
    world.set_wand_intensity(player, scale(0.0, 1.0));
    set_charge_pitch(world, player, scale(CHARGE_PITCH.0, CHARGE_PITCH.1));
    world.player_mut(player).scratch.floats[0] = scale(0.0, 1.0);
    if world
        .player(player)
        .step_timers
        .fell_through(CHARGE_TIMER, FADE_AT)
    {
        world.fade_wand_glow(player);
    }
    if world
        .player(player)
        .step_timers
        .fell_through(CHARGE_TIMER, STRIKE_END_AT)
    {
        world.player_mut(player).flags.clear(STRIKE_FLAG);
    }
    let timed_out = world.player(player).step_timers.is_zero(CHARGE_TIMER);
    if timed_out {
        let voice = if world.random_unit() < VOICE_CHANCE {
            RELEASE_VOICES.0
        } else {
            RELEASE_VOICES.1
        };
        world.play_voice(player, voice, 1.0);
    }
    if !world.button_held(player, ControllerButton::B) || timed_out {
        set_attack_phase(world, player, WandAttackPhase::Release);
    }
}

/// The attack's row of the state table (`bsmumattack_entrypoint_0`).
#[doc(alias = "bsmumattack_entrypoint_0")]
#[doc(alias = "_bsmumattack_entrypoint_0")]
pub fn attack_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        attack_exit,
        attack_enter,
        attack_update,
        mumbo_interrupt,
    )
}
