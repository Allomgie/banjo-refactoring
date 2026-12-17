//! `actors::player::states::stand` (TU `bs/stand.c`, overlay `bsstand`): the pair at rest. The idle
//! (0x01) with its fidget sequences, the landing that follows a hard fall (0x20), the pair's wrapper
//! of the drone (0x98) and the decision every one of them asks, [`stand_next_state`] (the
//! flamethrower of the pair asks it too).
//!
//! Equivalence decisions:
//! - The idle's four scratch words are views: the fidget position (word 0), the fidget sequence
//!   (word 1, [`FidgetSequence`]), the sequence's length (word 2) and the turning flag (word 3).
//! - The two sequences are ROM content ([`StandTables`], read through [`StandTablesWorld`]; no
//!   value is written here). Their lengths are the code's: 6 for the pair split up, 21 for the pair
//!   together.
//! - A step of a sequence is a set of bits, tested one after the other in a fixed order
//!   ([`FidgetStep`]); the bit 1 is never tested and is kept.
//! - The update of the original is cut into four calls in its order (`turn_in_place`, the
//!   decision, `play_fidget_cues`, `advance_fidget`), then the far fall and the state change.
//! - The 19 cues of a long fidget and the nine of a chained one are lists of `(mark, cue)` pairs
//!   walked in order, one test of the animation's time per pair, as the original (a mark that
//!   stands twice is tested twice).
//! - `_bsstand_entrypoint_8` is the decision's own function with the caller's arguments left in
//!   place (a K&R call without arguments); they are one item, [`stand_next_state`]. It returns 0
//!   after the pair's swap, where the original returns early.
//! - The state tables (`D_80800D98_bsstand`, `D_80800DA8_bsstand`, `D_80800DB8_bsstand`) are the
//!   getters [`stand_hook`], [`landing_hook`] and [`stand_drone_hook`]; the last one's two trailing
//!   null entries are never reached (a script is 0 to 3).
//! - The drone's hooks and the first person's block of eggs are services, one method per original
//!   callee ([`StandServices`], as every unit that wraps the drone redeclares them).

use super::answers::StateAnswers;
use super::beak_barge::AttackServices;
use super::kazooie::hook_of;
use super::walk::WalkServices;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::{DroneRequest, StateScratch};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// A step of a fidget sequence (T1, \[O3\]: bits tested singly in a fixed order; bit 1 is never
/// tested and kept).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FidgetStep(pub u8);

impl FidgetStep {
    /// The idle's late expression: the face smiles and relaxes near the end.
    pub const IDLE_LATE_EXPRESSION: Self = Self(0x02);
    /// The idle's squawk and early expression.
    pub const IDLE_SQUAWK: Self = Self(0x04);
    /// The idle itself, the loop.
    pub const IDLE: Self = Self(0x08);
    /// The long fidget (animation 0x95, with its cues).
    pub const LONG_FIDGET: Self = Self(0x10);
    /// The long fidget that goes on into a second animation (0x95, then 0xF6).
    pub const LONG_FIDGET_CHAINED: Self = Self(0x20);
    /// The short fidget (animation 0xAE).
    pub const SHORT_FIDGET: Self = Self(0x40);

    /// Whether every bit of `bits` is set.
    #[must_use]
    pub const fn has(self, bits: Self) -> bool {
        self.0 & bits.0 != 0
    }
}

/// T2. The two fidget sequences (ROM, D-11): `alone` (`D_80800D70_bsstand`) is the pair split up,
/// `together` (`D_80800D78_bsstand`) the pair together. The loader of `bt_game` fills them from the
/// ROM, the first 6 and the first 21 bytes; no value is written in the code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StandTables {
    /// The sequence of the pair split up (`D_80800D70_bsstand`, 6 steps read).
    pub alone: Vec<FidgetStep>,
    /// The sequence of the pair together (`D_80800D78_bsstand`, 21 steps read).
    pub together: Vec<FidgetStep>,
}

impl StandTables {
    /// The step at a position of a sequence, if the sequence has that many.
    #[must_use]
    pub fn step(&self, sequence: FidgetSequence, position: usize) -> Option<FidgetStep> {
        match sequence {
            FidgetSequence::Alone => self.alone.get(position).copied(),
            FidgetSequence::Together => self.together.get(position).copied(),
        }
    }
}

/// Where the world keeps the stand's ROM tables (the plan's `StateTablesWorld` of group S1 owns
/// them once it is ported, and this trait's one method moves there). The world answers one step
/// at a time (`StandTables::step` for a world that holds the tables as a value).
pub trait StandTablesWorld {
    /// The step at a position of a sequence; `None` beyond the sequence's end.
    fn fidget_step(&self, sequence: FidgetSequence, position: u32) -> Option<FidgetStep>;
}

/// T3. Which fidget sequence the idle plays (scratch word 1; \[O2\]: written 0 or 1 only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum FidgetSequence {
    /// The pair split up (`D_80800D70_bsstand`).
    Alone = 0,
    /// The pair together (`D_80800D78_bsstand`).
    Together = 1,
}

impl FidgetSequence {
    /// The sequence of a scratch word.
    ///
    /// # Panics
    ///
    /// For a word other than 0 and 1 (glitch candidate: the original reads a table row beside the
    /// two).
    #[must_use]
    pub fn from_word(word: u32) -> Self {
        match word {
            0 => Self::Alone,
            1 => Self::Together,
            _ => panic!("stand: the fidget sequence word is neither 0 nor 1"),
        }
    }
}

/// What the pair's standing states ask of other owners' code beside [`AttackServices`] and
/// [`WalkServices`]: one method per original callee (the verification adapter answers each by a
/// stub at the callee's address). The player's own blocks are used directly.
pub trait StandServices {
    /// `func_8009CBDC`. The class of a state (the raw halfword of its row).
    fn state_class(&mut self, player: PlayerSlot, state: PlayerStateId) -> i32;
    /// `func_80098840`. Lets go of what the player holds on (the climb's release).
    fn release(&mut self, player: PlayerSlot);
    /// `func_8008E23C`. Whether the pair is split up.
    fn is_split_up(&mut self, player: PlayerSlot) -> bool;
    /// `func_800909CC` ([`BlinkSequence::IDLE`](crate::actors::player::appearance::face::BlinkSequence)).
    /// Starts the idle blink sequence.
    fn start_idle_blink(&mut self, player: PlayerSlot);
    /// `func_800909EC` ([`BlinkSequence::ONCE`](crate::actors::player::appearance::face::BlinkSequence)).
    /// Starts the blink sequence that runs once.
    fn start_blink_once(&mut self, player: PlayerSlot);
    /// `func_80090A2C`. Stops the blink sequence.
    fn stop_blink_sequence(&mut self, player: PlayerSlot);
    /// `func_8009514C`. Closes the player's eyes.
    fn close_eyes(&mut self, player: PlayerSlot);
    /// `func_800951B4`. Opens the player's eyes.
    fn open_eyes(&mut self, player: PlayerSlot);
    /// `func_8009DF58`. A sound on the effect source at the plain volume.
    fn play_effect(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `_bsdrone_entrypoint_0`. The drone state's enter hook.
    fn drone_enter(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_1`. The drone state's update hook.
    fn drone_update(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_2`. The drone state's exit hook.
    fn drone_exit(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_3`. The drone state's interrupt hook.
    fn drone_interrupt(&mut self, player: PlayerSlot);
    /// `_bafpctrl_entrypoint_10`. Sets the first person's block of eggs
    /// (`FirstPerson::eggs_blocked`).
    fn set_eggs_blocked(&mut self, player: PlayerSlot, blocked: u8);
}

/// The bound of the pair's standing functions.
pub trait StandBounds:
    PlayersState + AttackServices + WalkServices + StandServices + StandTablesWorld
{
}

impl<W> StandBounds for W where
    W: PlayersState + AttackServices + WalkServices + StandServices + StandTablesWorld
{
}

/// The states (the numbers are the original's).
const IDLE_STATE: PlayerStateId = PlayerStateId(0x01);
const WALK_STATE: PlayerStateId = PlayerStateId(0x02);
const FAST_WALK_STATE: PlayerStateId = PlayerStateId(0x03);
const RUN_STATE: PlayerStateId = PlayerStateId(0x04);
const CROUCH_STATE: PlayerStateId = PlayerStateId(0x07);
const CREEP_STATE: PlayerStateId = PlayerStateId(0x1F);
const WATER_STATE: PlayerStateId = PlayerStateId(0x2D);
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
const MEETING_STATE: PlayerStateId = PlayerStateId(0xB8);
/// The state the idle was entered from when the pair's carried thing is let go (the class 0xA).
const RELEASING_CLASS: i32 = 0xA;
/// The previous state whose animation goes on without the smooth transition.
const NO_SMOOTH_FROM: PlayerStateId = PlayerStateId(0x5B);

/// The idle's scratch words (+0x15C to +0x168).
const FIDGET_POSITION: usize = 0;
const FIDGET_SEQUENCE: usize = 1;
const FIDGET_LENGTH: usize = 2;
const TURNING_IN_PLACE: usize = 3;

/// The sequence lengths of the original's enter: the pair split up, the pair together.
const ALONE_LENGTH: u32 = 6;
const TOGETHER_LENGTH: u32 = 21;

/// The idle's animation and the time (seconds) it takes.
const IDLE_ANIMATION: i32 = 0x6F;
const IDLE_DURATION: f32 = 5.5;
/// The long fidget's animations and their durations.
const LONG_FIDGET_ANIMATION: i32 = 0x95;
const LONG_FIDGET_DURATION: f32 = 5.5;
const SHORT_FIDGET_ANIMATION: i32 = 0xAE;
const SHORT_FIDGET_DURATION: f32 = 4.3;
/// The animation the chained fidget goes on into and its duration.
const CHAINED_ANIMATION: i16 = 0xF6;
const CHAINED_DURATION: f32 = 5.0;
/// The time in the animation at which a step is over.
const STEP_END: f32 = 0.9999;
/// The time in the long fidget at which the chain switches.
const CHAIN_AT: f32 = 0.37;
/// The landing's animation and the two times at which it gives its voice.
const LANDING_ANIMATION: i32 = 0xD2;
const LANDING_VOICE_MARKS: [f32; 2] = [0.8264, 0.8864];

/// One cue of a fidget: what happens when the animation passes its mark.
#[derive(Clone, Copy, Debug, PartialEq)]
enum FidgetCue {
    /// A sound on the effect source at a volume (`func_8009DF94`).
    Effect { sound: i32, pitch: f32, volume: i32 },
    /// The same, then the controller's fading rumble (`_bamotor_entrypoint_1`).
    EffectWithRumble { sound: i32, pitch: f32, volume: i32 },
    /// A sound on the effect source at the plain volume (`func_8009DF58`).
    PlainEffect { sound: i32, pitch: f32 },
    /// A sound on the voice source at a volume (`func_8009DF18`).
    Voice { sound: i32, pitch: f32, volume: i32 },
    /// The eyes close (`func_8009514C`).
    CloseEyes,
    /// The eyes open (`func_800951B4`).
    OpenEyes,
    /// The blink sequence that runs once starts (`func_800909EC`).
    BlinkOnce,
}

/// The cues of the long fidget (`func_80800274_bsstand`), in the original's order.
const LONG_FIDGET_CUES: [(f32, FidgetCue); 19] = [
    (
        0.2057,
        FidgetCue::EffectWithRumble {
            sound: 0x418,
            pitch: 1.8,
            volume: 16000,
        },
    ),
    (0.2057, FidgetCue::CloseEyes),
    (
        0.2555,
        FidgetCue::EffectWithRumble {
            sound: 0x418,
            pitch: 1.8,
            volume: 16000,
        },
    ),
    (
        0.2896,
        FidgetCue::EffectWithRumble {
            sound: 0x418,
            pitch: 1.8,
            volume: 16000,
        },
    ),
    (
        0.3,
        FidgetCue::Effect {
            sound: 0x445,
            pitch: 1.0,
            volume: 28000,
        },
    ),
    (0.3607, FidgetCue::OpenEyes),
    (
        0.4183,
        FidgetCue::PlainEffect {
            sound: 0x43EF,
            pitch: 1.6,
        },
    ),
    (
        0.455,
        FidgetCue::PlainEffect {
            sound: 0x43EF,
            pitch: 1.45,
        },
    ),
    (
        0.49,
        FidgetCue::PlainEffect {
            sound: 0x43EF,
            pitch: 1.4,
        },
    ),
    (0.5397, FidgetCue::BlinkOnce),
    (
        0.6619,
        FidgetCue::EffectWithRumble {
            sound: 0x418,
            pitch: 1.8,
            volume: 16000,
        },
    ),
    (0.6688, FidgetCue::CloseEyes),
    (
        0.6964,
        FidgetCue::EffectWithRumble {
            sound: 0x418,
            pitch: 1.8,
            volume: 16000,
        },
    ),
    (0.7747, FidgetCue::OpenEyes),
    (
        0.7822,
        FidgetCue::Effect {
            sound: 0x449,
            pitch: 1.0,
            volume: 14000,
        },
    ),
    (
        0.8322,
        FidgetCue::Effect {
            sound: 0x449,
            pitch: 1.0,
            volume: 14000,
        },
    ),
    (
        0.8669,
        FidgetCue::Effect {
            sound: 0x449,
            pitch: 1.0,
            volume: 14000,
        },
    ),
    (
        0.9048,
        FidgetCue::Effect {
            sound: 0x449,
            pitch: 1.0,
            volume: 14000,
        },
    ),
    (0.9649, FidgetCue::BlinkOnce),
];

/// The cues of the chained fidget's second animation, in the original's order.
const CHAINED_CUES: [(f32, FidgetCue); 9] = [
    (
        0.069,
        FidgetCue::Effect {
            sound: 0x434,
            pitch: 1.4,
            volume: 18000,
        },
    ),
    (
        0.1677,
        FidgetCue::Effect {
            sound: 0x4454,
            pitch: 1.0,
            volume: 18000,
        },
    ),
    (
        0.2441,
        FidgetCue::Effect {
            sound: 0x4454,
            pitch: 1.03,
            volume: 18000,
        },
    ),
    (
        0.3141,
        FidgetCue::Effect {
            sound: 0x4454,
            pitch: 1.06,
            volume: 18000,
        },
    ),
    (
        0.3859,
        FidgetCue::Effect {
            sound: 0x4454,
            pitch: 1.5,
            volume: 32000,
        },
    ),
    (
        0.414,
        FidgetCue::Voice {
            sound: 0x41E,
            pitch: 1.0,
            volume: 18000,
        },
    ),
    (
        0.6187,
        FidgetCue::Effect {
            sound: 0x445B,
            pitch: 1.7,
            volume: 18000,
        },
    ),
    (
        0.7108,
        FidgetCue::Effect {
            sound: 0x445B,
            pitch: 1.6,
            volume: 18000,
        },
    ),
    (
        0.7927,
        FidgetCue::Effect {
            sound: 0x445B,
            pitch: 1.5,
            volume: 18000,
        },
    ),
];

/// The fidget sequence the idle plays (`func_80800000_bsstand`, F1): the original looks the row of
/// its sequence table up by scratch word 1 and hands its address back; the port names the sequence.
///
/// # Panics
///
/// For a sequence word other than 0 and 1 (glitch candidate: the original reads a table row beside
/// the two).
#[doc(alias = "func_80800000_bsstand")]
#[must_use]
pub fn current_fidget_sequence(scratch: &StateScratch) -> FidgetSequence {
    FidgetSequence::from_word(scratch.words[FIDGET_SEQUENCE])
}

/// The step the idle plays now: the byte of the current sequence at the current position (the
/// callers of F1 read it through the row F1 hands back).
///
/// # Panics
///
/// For a sequence word beside 0 and 1 and for a position beyond the sequence (glitch candidates:
/// the original reads outside its tables).
#[must_use]
pub fn current_fidget_step<W: StandTablesWorld>(world: &W, scratch: &StateScratch) -> FidgetStep {
    world
        .fidget_step(
            current_fidget_sequence(scratch),
            scratch.words[FIDGET_POSITION],
        )
        .expect("stand: the fidget position lies outside its sequence")
}

/// The position after `position` (`func_80800018_bsstand`, F2): one on, back to 0 at the
/// sequence's length (word 2, compared signed).
#[doc(alias = "func_80800018_bsstand")]
#[must_use]
pub fn next_fidget_position(scratch: &StateScratch, position: u32) -> u32 {
    let next = (position as i32).wrapping_add(1);
    if next >= scratch.words[FIDGET_LENGTH] as i32 {
        0
    } else {
        next as u32
    }
}

/// The state the pair's standing goes on to (`func_80800038_bsstand` and
/// `bsstand_entrypoint_8`, F3; the flamethrower of the pair asks it too): the stick's zone (the
/// creep, the walk, the fast walk, the run; no change for the dead zone), Z held (the crouch), the
/// attack button, A (the jump, then the duo's meeting, else the swap, which asks for no state), the
/// first person, a requested slide, the water; the state the player's flags then ask for. `next`
/// is what the caller starts from.
#[doc(alias = "func_80800038_bsstand")]
#[doc(alias = "bsstand_entrypoint_8")]
pub fn stand_next_state<W: StandBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    let mut next = next;
    match world.player(player).stick.zone() {
        StickZone::Dead => {}
        StickZone::First => next = CREEP_STATE,
        StickZone::Second => next = WALK_STATE,
        StickZone::Third => next = FAST_WALK_STATE,
        StickZone::Fourth => next = RUN_STATE,
    }
    if world.button_held(player, ControllerButton::Z) {
        next = CROUCH_STATE;
    }
    if world.button_pressed(player, ControllerButton::B) {
        next = world.attack_state(player, next, false);
    }
    if world.button_pressed(player, ControllerButton::A) {
        next = world.jump_state(player);
        if world.duo_meeting_and_together(player) {
            next = MEETING_STATE;
        } else if world.ready_for_duo(player) {
            world.take_off_shoes_and_swap(player);
            return PlayerStateId::NONE;
        }
    }
    if world.wants_first_person(player) {
        next = world.drone_state(player, DroneRequest::Look);
    }
    if world.slip_requested(player) {
        next = world.drone_state(player, DroneRequest::Slide);
    }
    if world.in_water(player) {
        next = WATER_STATE;
    }
    world.state_from_flags(player, next)
}

/// Does what one cue says.
fn play_cue<W: StandBounds>(world: &mut W, player: PlayerSlot, cue: FidgetCue) {
    match cue {
        FidgetCue::Effect {
            sound,
            pitch,
            volume,
        } => world.play_effect_with_volume(player, sound, pitch, volume),
        FidgetCue::EffectWithRumble {
            sound,
            pitch,
            volume,
        } => {
            world.play_effect_with_volume(player, sound, pitch, volume);
            world.rumble(
                player,
                RumbleRequest::Fading {
                    start: 0.5,
                    end: 0.25,
                    duration: 0.4,
                },
            );
        }
        FidgetCue::PlainEffect { sound, pitch } => world.play_effect(player, sound, pitch),
        FidgetCue::Voice {
            sound,
            pitch,
            volume,
        } => world.play_voice_with_volume(player, sound, pitch, volume),
        FidgetCue::CloseEyes => world.close_eyes(player),
        FidgetCue::OpenEyes => world.open_eyes(player),
        FidgetCue::BlinkOnce => world.start_blink_once(player),
    }
}

/// Walks a list of cues: one test of the animation's time per pair, in order.
fn play_cues<W: StandBounds>(world: &mut W, player: PlayerSlot, cues: &[(f32, FidgetCue)]) {
    for &(mark, cue) in cues {
        if world.player(player).animation.is_at(mark) {
            play_cue(world, player, cue);
        }
    }
}

/// The long fidget's sounds, rumble and eyes (`func_80800274_bsstand`, F4).
#[doc(alias = "func_80800274_bsstand")]
pub fn play_long_fidget_cues<W: StandBounds>(world: &mut W, player: PlayerSlot) {
    play_cues(world, player, &LONG_FIDGET_CUES);
}

/// The idle's enter (`bsstand_entrypoint_0`, F5): a state of the class 0xA lets go of what it held;
/// the idle animation starts (without the smooth transition from the state 0x5B); the modes, the
/// target speed 0 and the idle blink; the sequence is the split pair's (length 6) or the pair
/// together's (length 21); position, mode and turning flag 0.
#[doc(alias = "bsstand_entrypoint_0")]
pub fn stand_enter<W: StandBounds>(world: &mut W, player: PlayerSlot) {
    let previous = world.player(player).state.previous;
    if world.state_class(player, previous) == RELEASING_CLASS {
        world.release(player);
    }
    let settings = world.animation_settings();
    let animation = &mut world.player_mut(player).animation;
    if previous == NO_SMOOTH_FROM {
        animation.play_once(&settings, IDLE_ANIMATION, IDLE_DURATION);
    } else {
        animation.play_once_smooth(&settings, IDLE_ANIMATION, IDLE_DURATION);
    }
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    world.start_idle_blink(player);
    let (sequence, length) = if world.is_split_up(player) {
        (FidgetSequence::Alone, ALONE_LENGTH)
    } else {
        (FidgetSequence::Together, TOGETHER_LENGTH)
    };
    let words = &mut world.player_mut(player).scratch.words;
    words[FIDGET_SEQUENCE] = sequence as u32;
    words[FIDGET_LENGTH] = length;
    words[FIDGET_POSITION] = 0;
    words[TURNING_IN_PLACE] = 0;
}

/// The first part of the idle's update (C5 a): the stick off centre in the dead zone turns the
/// pair in place at a bounded speed; else, after such a turn, the yaw it came to stays.
fn turn_in_place<W: StandBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    if this.stick.zone() == StickZone::Dead && this.stick.distance() > 0.0 {
        this.scratch.words[TURNING_IN_PLACE] = 1;
        this.yaw.set_update_mode(YawUpdateMode(3));
        this.yaw.set_bounded_speed(200.0, 14.0);
    } else {
        if this.scratch.words[TURNING_IN_PLACE] != 0 {
            let yaw = this.yaw.get();
            this.yaw.set_ideal(yaw);
        }
        this.scratch.words[TURNING_IN_PLACE] = 0;
        this.yaw.set_update_mode(YawUpdateMode(1));
    }
}

/// The step's cues (C6): the idle's squawk and expressions, the long fidget's cues, the chained
/// fidget's cues and its switch to the second animation.
fn play_fidget_cues<W: StandBounds>(world: &mut W, player: PlayerSlot) {
    let step = current_fidget_step(world, &world.player(player).scratch);
    if step.has(FidgetStep::IDLE) {
        if step.has(FidgetStep::IDLE_SQUAWK) {
            if world.player(player).animation.is_at(0.0909) {
                world.play_squawk(player);
            }
            if world.player(player).animation.is_at(0.0909) {
                world.set_expression(player, 1);
            }
            if world.player(player).animation.is_at(0.6818) {
                world.set_expression(player, 0);
            }
        }
        if step.has(FidgetStep::IDLE_LATE_EXPRESSION) {
            if world.player(player).animation.is_at(0.7727) {
                world.set_expression(player, 1);
            }
            if world.player(player).animation.is_at(STEP_END) {
                world.set_expression(player, 0);
            }
        }
    } else if step.has(FidgetStep::LONG_FIDGET_CHAINED) {
        if world.player(player).animation.controller().animation_id() == LONG_FIDGET_ANIMATION {
            play_long_fidget_cues(world, player);
            if world.player(player).animation.is_at(CHAIN_AT) {
                let settings = world.animation_settings();
                let controller = world.player_mut(player).animation.controller_mut();
                controller.reset(&settings);
                controller.set_transition_duration(0.1);
                controller.set_animation_index(CHAINED_ANIMATION);
                controller.set_duration(CHAINED_DURATION);
                controller.set_playback_type(PlaybackType::Once);
                controller.start();
            }
        } else {
            play_cues(world, player, &CHAINED_CUES);
        }
    } else if step.has(FidgetStep::LONG_FIDGET) {
        play_long_fidget_cues(world, player);
    }
}

/// The step's end (C7): at the end of the animation the position goes on, and the new step starts
/// its animation, tested in this order: the long fidget, the short fidget, the chained fidget, the
/// idle. A step with none of these bits starts nothing.
fn advance_fidget<W: StandBounds>(world: &mut W, player: PlayerSlot) {
    if !world.player(player).animation.is_at(STEP_END) {
        return;
    }
    let scratch = world.player(player).scratch;
    let position = next_fidget_position(&scratch, scratch.words[FIDGET_POSITION]);
    world.player_mut(player).scratch.words[FIDGET_POSITION] = position;
    let step = current_fidget_step(world, &world.player(player).scratch);
    let settings = world.animation_settings();
    if step.has(FidgetStep::LONG_FIDGET) {
        let animation = &mut world.player_mut(player).animation;
        animation.play_once_smooth(&settings, LONG_FIDGET_ANIMATION, LONG_FIDGET_DURATION);
        animation.controller_mut().start();
        world.set_expression(player, 1);
        world.stop_blink_sequence(player);
    } else if step.has(FidgetStep::SHORT_FIDGET) {
        let animation = &mut world.player_mut(player).animation;
        animation.play_once_smooth(&settings, SHORT_FIDGET_ANIMATION, SHORT_FIDGET_DURATION);
        animation.controller_mut().start();
        world.set_expression(player, 0);
        world.stop_blink_sequence(player);
    } else if step.has(FidgetStep::LONG_FIDGET_CHAINED) {
        world.player_mut(player).animation.play_once_smooth(
            &settings,
            LONG_FIDGET_ANIMATION,
            LONG_FIDGET_DURATION,
        );
        world.set_expression(player, 1);
        world.stop_blink_sequence(player);
    } else if step.has(FidgetStep::IDLE) {
        let animation = &world.player(player).animation;
        let start = if animation.controller().animation_id() == IDLE_ANIMATION {
            animation.timer()
        } else {
            world.start_idle_blink(player);
            0.0
        };
        let controller = world.player_mut(player).animation.controller_mut();
        controller.reset(&settings);
        controller.set_animation_index(IDLE_ANIMATION as i16);
        controller.set_duration(IDLE_DURATION);
        controller.set_playback_type(PlaybackType::Loop);
        controller.set_start(start);
        controller.start();
        world.set_expression(player, 0);
    }
}

/// The idle's update (`bsstand_entrypoint_1`, F5): the turn in place, the decision, the step's
/// cues, the step's end, then the far fall and the state change.
#[doc(alias = "bsstand_entrypoint_1")]
pub fn stand_update<W: StandBounds>(world: &mut W, player: PlayerSlot) {
    turn_in_place(world, player);
    let mut next = stand_next_state(world, player, PlayerStateId::NONE);
    play_fidget_cues(world, player);
    advance_fidget(world, player);
    if world.is_falling_far(player) {
        next = FALL_STATE;
    }
    world.set_state(player, next);
}

/// The idle's exit (`bsstand_entrypoint_2`, F5): the expression 0, the blink sequence stopped, the
/// eyes open.
#[doc(alias = "bsstand_entrypoint_2")]
pub fn stand_exit<W: StandBounds>(world: &mut W, player: PlayerSlot) {
    world.set_expression(player, 0);
    world.stop_blink_sequence(player);
    world.open_eyes(player);
}

/// The idle's state table (`D_80800D98_bsstand`, `bsstand_entrypoint_3`): the hook of a script.
#[doc(alias = "bsstand_entrypoint_3")]
#[must_use]
pub fn stand_hook<W: StandBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        stand_exit::<W>,
        stand_enter::<W>,
        stand_update::<W>,
        <W as StateAnswers>::answer_interrupt_carrying,
    )
}

/// The landing's enter (`bsstand_entrypoint_4`, F6): the modes and the target speed 0.
#[doc(alias = "bsstand_entrypoint_4")]
pub fn landing_enter<W: StandBounds>(world: &mut W, player: PlayerSlot) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
}

/// The landing's update (`bsstand_entrypoint_5`, F6): the two voice cues of the landing animation
/// (0xD2); the idle (1) once it has stopped, else nothing, then the decision's state.
#[doc(alias = "bsstand_entrypoint_5")]
pub fn landing_update<W: StandBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.controller().animation_id() == LANDING_ANIMATION {
        for mark in LANDING_VOICE_MARKS {
            if world.player(player).animation.is_at(mark) {
                world.play_voice_with_volume(player, 0x449, 1.0, 0x36B0);
            }
        }
    }
    if world.player(player).animation.is_stopped() {
        next = IDLE_STATE;
    }
    let next = stand_next_state(world, player, next);
    world.set_state(player, next);
}

/// The landing's exit (`bsstand_entrypoint_6`, F6): nothing.
#[doc(alias = "bsstand_entrypoint_6")]
pub fn landing_exit<W: StandBounds>(_world: &mut W, _player: PlayerSlot) {}

/// The landing's state table (`D_80800DA8_bsstand`, `bsstand_entrypoint_7`): the hook of a script.
#[doc(alias = "bsstand_entrypoint_7")]
#[must_use]
pub fn landing_hook<W: StandBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        landing_exit::<W>,
        landing_enter::<W>,
        landing_update::<W>,
        <W as StateAnswers>::answer_interrupt_carrying,
    )
}

/// The drone's enter hook (`bsstand_entrypoint_9`, F7).
#[doc(alias = "bsstand_entrypoint_9")]
pub fn stand_drone_enter<W: StandBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_enter(player);
}

/// The drone's update hook (`bsstand_entrypoint_10`, F7).
#[doc(alias = "bsstand_entrypoint_10")]
pub fn stand_drone_update<W: StandBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
}

/// The drone's exit hook (`bsstand_entrypoint_11`, F7): the first person's block of eggs is lifted,
/// then the drone's exit.
#[doc(alias = "bsstand_entrypoint_11")]
pub fn stand_drone_exit<W: StandBounds>(world: &mut W, player: PlayerSlot) {
    world.set_eggs_blocked(player, 0);
    world.drone_exit(player);
}

/// The drone's interrupt hook, the table's fourth entry (`_bsdrone_entrypoint_3`, F7).
pub fn stand_drone_interrupt<W: StandBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_interrupt(player);
}

/// The drone state's table (`D_80800DB8_bsstand`, `bsstand_entrypoint_12`): the hook of a script.
#[doc(alias = "bsstand_entrypoint_12")]
#[must_use]
pub fn stand_drone_hook<W: StandBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        stand_drone_exit::<W>,
        stand_drone_enter::<W>,
        stand_drone_update::<W>,
        stand_drone_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests;
