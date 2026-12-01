//! The face: the blink sequences, the eyes and the appearance block (`core2/1E6E870.c`,
//! `core2/1E79FD0.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/face.md` fills it in. Step K0-c ports the
//! level-0 setters of the two blocks: [`EyeBlink::close_to_idle`] (`func_80095124`),
//! [`EyeBlink::open`] (`func_8009518C`), [`Appearance::set_expression_after`] (`func_800A0D14`),
//! [`Appearance::set_banjo_alone`] (`func_800A0D68`) and [`Appearance::set_feet`]
//! (`func_800A0DB8`). Step K0-G ports [`apply_part_selectors`] (`func_800A0714`): the part
//! selectors of the model draw, from the player's appearance block.
//!
//! Wave 4c's rest ports the remaining 30 functions of the three translation units: the blink
//! sequence of `core2/1E6A190.c` ([`set_sequence_mode`], [`init_face_sequence`],
//! [`start_sequence`], [`stop_sequence`], [`update_face_sequence`]), the eyelids of
//! `core2/1E6E870.c` ([`init_eyelids`], [`update_eyelids`], [`EyeBlink::close`],
//! [`Appearance::eyelid`], [`Appearance::set_eyelid`]) and the appearance getters and setters of
//! `core2/1E79FD0.c` ([`update_appearance`], [`Appearance::reset`] and the byte setters). The three
//! size functions (`func_800908A0`, `func_80094F80`, `func_800A06E0`) are dropped (D-20).
//!
//! Equivalence decisions:
//! - A blink sequence outside the three, or a sequence whose entries run out, is a glitch
//!   candidate: the original reads through the NULL the selector hands out; the port panics. The
//!   callers pass literals.
//! - The setters of the appearance block store the low byte of their argument.
//! - The channel of an eyelid setter is an `int` in the original and indexes the four channels
//!   without a test; a channel beyond the four writes beside the block. The callers pass
//!   literals (glitch candidate): the port panics with a message of its own.
//! - `func_8009518C` is declared `int` in the original and returns nothing a caller reads.
//! - `func_800A0714` reads the appearance block's bytes +0x0D to +0x17 and its two eyelid floats
//!   (+0x00, +0x04) and sets the parts of the model it is given; the eyelids pick a part by
//!   `lerp(eyelid, 1, n)` truncated to an `int`. The two models of the multiplayer panes read a
//!   byte of a ROM table by the pane of the player's view slot ([`PaneParts`]); a pane beyond the
//!   table reads beside it and panics (glitch candidate).

use crate::actors::framework::world::{EngineWorld, ModelRenderWorld};
use crate::actors::player::OptionalComponent;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::subsystems::camera::CameraState;
use crate::subsystems::camera::player_control::player_pane;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{abs_f32, lerp};

/// T1. The blink sequence (`BaUnknown20`, 0xC bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FaceSequence {
    /// +0x00: the running sequence [O2: only `start_sequence` writes it, with the three ids].
    pub sequence: BlinkSequence,
    /// +0x04: the time left of the current entry.
    pub timer: f32,
    /// +0x08: the current entry.
    pub entry: u8,
    /// +0x09: 1 stopped, 2 running \[O2: the setter stores its argument\].
    pub mode: u8,
}

/// T5. The eyelids (0x20 bytes): four channels.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct EyeBlink {
    pub channels: [EyelidChannel; 4],
}
impl EyeBlink {
    pub const ENDED: i32 = 1;
    pub const RUNNING: i32 = 2;
}

/// T8. The appearance parameters (0x18 bytes). Bytes +0x0D to +0x17 are
/// part selectors the states set; each setter stores its argument's low
/// byte \[O1\].
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Appearance {
    /// +0x00, +0x04: the eyelids of channels 0 and 1, 0 open to 1 closed.
    pub eyelids: [f32; 2],
    pub expression_delay: f32,  // +0x08
    pub pending_expression: u8, // +0x0C
    pub beak_pose: u8,          // +0x0D (egg assault)
    pub leg_pose: u8,           // +0x0E (talon trot, hatch)
    /// +0x0F: the shoes' feet (the interface's `set_byte_0f`).
    pub feet: u8,
    pub expression: u8,        // +0x10
    pub long_legs: u8,         // +0x11
    pub pack_shown: u8,        // +0x12
    pub idle_hands: u8,        // +0x13 (Mumbo)
    pub casting_hands: u8,     // +0x14 (Mumbo)
    pub torpedo_pose: u8,      // +0x15
    pub first_person_part: u8, // +0x16
    /// +0x17: Banjo is alone; the pair's parts are not set (the interface's `set_byte_17`).
    pub banjo_alone: u8,
}

/// T2. A blink sequence of the ROM (`D_80117D80`, `D_80117CFC`, `D_80117CC0`) \[O2: 0 to 2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct BlinkSequence(pub i32);
impl BlinkSequence {
    pub const ONCE: Self = Self(0);
    pub const IDLE: Self = Self(1);
    pub const DOUBLE: Self = Self(2);
}

/// T6. One eyelid channel (8 bytes; +0x05 to +0x07 padding \[O10\]).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct EyelidChannel {
    pub duration: f32,      // +0x00
    pub state: EyelidState, // +0x04 [O2]
}

/// T7. What an eyelid does [O2: the update's switch has no default; the
/// table's channel entries start state 1 only].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct EyelidState(pub u8);
impl EyelidState {
    pub const IDLE: Self = Self(0);
    pub const CLOSING: Self = Self(1);
    pub const CLOSED: Self = Self(2);
    pub const OPENING: Self = Self(3);
    pub const OPENING_NOW: Self = Self(4);
    pub const CLOSING_TO_IDLE: Self = Self(5);
}

/// T4. The three sequences (ROM content, loaded at run time into `Players::appearance`).
#[derive(Clone, Debug, Default)]
pub struct BlinkTables {
    pub sequences: [Vec<BlinkEntry>; 3],
}

/// T9. The parts the two models of the multiplayer panes choose by the pane (ROM content, loaded at
/// run time into `Players::appearance`): `first` is `D_80119250`, `second` is `D_80119254`.
#[derive(Clone, Debug, Default)]
pub struct PaneParts {
    pub first: Vec<u8>,
    pub second: Vec<u8>,
}

/// T3. One entry of a blink sequence (ROM content, 0xC bytes; R-1.10).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlinkEntry {
    /// The time until the next entry.
    pub wait: f32,
    /// The eyelid channel to close (4: the end, or the loop when `wait` is not 0).
    pub channel: u8,
    /// The time the eyelid takes to close.
    pub close_time: f32,
}

impl EyeBlink {
    /// The channel `channel` of the four, or a panic for a channel beyond them (the original
    /// writes beside the block; glitch candidate, the callers pass literals).
    fn channel_mut(&mut self, channel: i32, setter: &str) -> &mut EyelidChannel {
        usize::try_from(channel)
            .ok()
            .and_then(|channel| self.channels.get_mut(channel))
            .unwrap_or_else(|| {
                panic!("EyeBlink::{setter}: the channel {channel} is not one of the four channels (0 to 3)")
            })
    }

    /// Starts a channel closing and then going back to idle, in `duration` seconds
    /// (`func_80095124`: the state 5, the duration).
    ///
    /// # Panics
    ///
    /// For a channel outside 0 to 3 (the original writes beside the block).
    #[doc(alias = "func_80095124")]
    pub fn close_to_idle(&mut self, channel: i32, duration: f32) {
        let channel = self.channel_mut(channel, "close_to_idle");
        channel.state = EyelidState::CLOSING_TO_IDLE;
        channel.duration = duration;
    }

    /// Starts a channel opening at once, in `duration` seconds (`func_8009518C`: the state 4,
    /// the duration).
    ///
    /// # Panics
    ///
    /// For a channel outside 0 to 3 (the original writes beside the block).
    #[doc(alias = "func_8009518C")]
    pub fn open(&mut self, channel: i32, duration: f32) {
        let channel = self.channel_mut(channel, "open");
        channel.state = EyelidState::OPENING_NOW;
        channel.duration = duration;
    }
}

impl EyeBlink {
    /// Starts a channel closing in `duration` seconds (`func_800950FC`: the state 1, the duration).
    ///
    /// # Panics
    ///
    /// For a channel outside 0 to 3 (the original writes beside the block).
    #[doc(alias = "func_800950FC")]
    pub fn close(&mut self, channel: i32, duration: f32) {
        let channel = self.channel_mut(channel, "close");
        channel.state = EyelidState::CLOSING;
        channel.duration = duration;
    }
}

impl EyeBlink {
    /// Closes both eyes, then back to idle, in 0.09 s (`func_8009514C`: channels 0 and 1).
    #[doc(alias = "func_8009514C")]
    pub fn close_eyes(&mut self) {
        self.close_to_idle(0, 0.09);
        self.close_to_idle(1, 0.09);
    }

    /// Opens both eyes at once, in 0.034 s (`func_800951B4`: channels 0 and 1).
    #[doc(alias = "func_800951B4")]
    pub fn open_eyes(&mut self) {
        self.open(0, 0.034);
        self.open(1, 0.034);
    }
}

impl Appearance {
    /// The eyelid value of channel 0 or 1 (`func_800A0C2C`, `func_800A0C38`).
    ///
    /// # Panics
    ///
    /// For `which` beyond 1.
    #[doc(alias = "func_800A0C2C")]
    #[doc(alias = "func_800A0C38")]
    pub fn eyelid_of(&self, which: usize) -> f32 {
        self.eyelids[which]
    }

    /// Stores the eyelid value of channel 0 or 1 (`func_800A0D74`, `func_800A0D84`).
    ///
    /// # Panics
    ///
    /// For `which` beyond 1.
    #[doc(alias = "func_800A0D74")]
    #[doc(alias = "func_800A0D84")]
    pub fn set_eyelid_of(&mut self, which: usize, value: f32) {
        self.eyelids[which] = value;
    }

    /// The eyelid value of a channel (`func_80094F88`): only the channels 0 and 1 are wired up,
    /// any other channel reads 0.
    #[doc(alias = "func_80094F88")]
    pub fn eyelid(&self, channel: i32) -> f32 {
        match channel {
            0 | 1 => self.eyelid_of(channel as usize),
            _ => 0.0,
        }
    }

    /// Stores the eyelid value of a channel (`func_80095004`): the channels 0 and 1 only, any other
    /// channel stores nothing.
    #[doc(alias = "func_80095004")]
    pub fn set_eyelid(&mut self, channel: i32, value: f32) {
        if matches!(channel, 0 | 1) {
            self.set_eyelid_of(channel as usize, value);
        }
    }

    /// The expression (`func_800A0C20`).
    #[doc(alias = "func_800A0C20")]
    pub fn expression(&self) -> i32 {
        i32::from(self.expression)
    }

    /// Sets the expression in 0.2 s (`func_800A0D44`: [`Appearance::set_expression_after`]).
    #[doc(alias = "func_800A0D44")]
    pub fn set_expression_soon(&mut self, expression: i32) {
        self.set_expression_after(expression, 0.2);
    }

    /// Resets the block (`func_800A0C44`): the expression to 0 at once, the poses to 0, the eyelids
    /// open, the feet and the pack shown to 1, the long legs and the torpedo pose to 0. The
    /// hands, the first-person part and the lone-Banjo byte stay.
    #[doc(alias = "func_800A0C44")]
    pub fn reset(&mut self) {
        self.set_expression(0);
        self.set_leg_pose(0);
        self.set_beak_pose(0);
        self.set_eyelid_of(0, 0.0);
        self.set_eyelid_of(1, 0.0);
        self.set_feet(1);
        self.set_long_legs(0);
        self.set_pack_shown(1);
        self.set_torpedo_pose(0);
    }

    /// Counts the expression's delay down by `delta` and applies the pending expression when it
    /// has run out (the body of `func_800A0DDC` after the delta is read).
    pub fn count_down(&mut self, delta: f32) {
        if self.expression_delay != 0.0 {
            self.expression_delay -= delta;
            if self.expression_delay <= 0.0 {
                self.expression = self.pending_expression;
            }
        }
    }

    /// Sets the pack shown (`func_800A0CD0`; the low byte of the argument).
    #[doc(alias = "func_800A0CD0")]
    pub fn set_pack_shown(&mut self, value: i32) {
        self.pack_shown = value as u8;
    }

    /// Sets the beak pose (`func_800A0CDC`; the low byte).
    #[doc(alias = "func_800A0CDC")]
    pub fn set_beak_pose(&mut self, value: i32) {
        self.beak_pose = value as u8;
    }

    /// Sets the leg pose (`func_800A0CE8`; the low byte).
    #[doc(alias = "func_800A0CE8")]
    pub fn set_leg_pose(&mut self, value: i32) {
        self.leg_pose = value as u8;
    }

    /// Sets the first-person part (`func_800A0D94`; the low byte).
    #[doc(alias = "func_800A0D94")]
    pub fn set_first_person_part(&mut self, value: i32) {
        self.first_person_part = value as u8;
    }

    /// Sets the casting hands (`func_800A0DA0`; the low byte; the original returns nothing a
    /// caller reads).
    #[doc(alias = "func_800A0DA0")]
    pub fn set_casting_hands(&mut self, value: i32) {
        self.casting_hands = value as u8;
    }

    /// Sets the idle hands (`func_800A0DAC`; the low byte).
    #[doc(alias = "func_800A0DAC")]
    pub fn set_idle_hands(&mut self, value: i32) {
        self.idle_hands = value as u8;
    }

    /// Sets the torpedo pose (`func_800A0DC4`; the low byte).
    #[doc(alias = "func_800A0DC4")]
    pub fn set_torpedo_pose(&mut self, value: i32) {
        self.torpedo_pose = value as u8;
    }

    /// Sets the long legs (`func_800A0DD0`; the low byte).
    #[doc(alias = "func_800A0DD0")]
    pub fn set_long_legs(&mut self, value: i32) {
        self.long_legs = value as u8;
    }

    /// Sets the expression at once (`func_800A0CF4`: [`Appearance::set_expression_after`] with a
    /// delay of 0).
    #[doc(alias = "func_800A0CF4")]
    pub fn set_expression(&mut self, expression: i32) {
        self.set_expression_after(expression, 0.0);
    }

    /// Sets the expression, after `delay` seconds (`func_800A0D14`; at once for a delay of 0).
    ///
    /// The delay and the pending expression are stored first; the expression itself changes
    /// only for a delay equal to 0 (also -0), else the countdown of the update applies the
    /// pending one. The expression keeps the low byte of its argument.
    #[doc(alias = "func_800A0D14")]
    pub fn set_expression_after(&mut self, expression: i32, delay: f32) {
        self.expression_delay = delay;
        self.pending_expression = expression as u8;
        if delay == 0.0 {
            self.expression = expression as u8;
        }
    }

    /// Sets whether Banjo is alone (`func_800A0D68`; the low byte of the argument).
    #[doc(alias = "func_800A0D68")]
    pub fn set_banjo_alone(&mut self, value: i32) {
        self.banjo_alone = value as u8;
    }

    /// Sets the shoes' feet (`func_800A0DB8`; the low byte of the argument).
    #[doc(alias = "func_800A0DB8")]
    pub fn set_feet(&mut self, value: i32) {
        self.feet = value as u8;
    }
}

/// Sets the mode of the blink sequence (`func_800908F0`): the mode is stored as given; the
/// component switch of the face sequence (4) is off in mode 1, on in any other.
#[doc(alias = "func_800908F0")]
pub fn set_sequence_mode<W: PlayersState>(world: &mut W, player: PlayerSlot, mode: i32) {
    let block = world.player_mut(player);
    block.face_sequence.mode = mode as u8;
    block
        .switches
        .set(OptionalComponent::FaceSequence, u32::from(mode != 1));
}

/// Clears the blink sequence and stops it (`func_80090938`).
#[doc(alias = "func_80090938")]
pub fn init_face_sequence<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).face_sequence = FaceSequence::default();
    set_sequence_mode(world, player, 1);
}

/// The entries of a sequence of the ROM table (`func_800908A8`).
///
/// # Panics
///
/// For a sequence outside 0 to 2 (the original hands out NULL and reads through it).
fn sequence_entries<W: PlayersState>(world: &W, sequence: BlinkSequence) -> &[BlinkEntry] {
    usize::try_from(sequence.0)
        .ok()
        .and_then(|index| world.players().appearance.blinks.sequences.get(index))
        .unwrap_or_else(|| {
            panic!(
                "blink sequence {} is not one of the three (0 to 2)",
                sequence.0
            )
        })
}

/// Starts a blink sequence (`func_8009097C`, with the table lookup `func_800908A8` and the three
/// wrappers `func_800909CC` [`BlinkSequence::IDLE`], `func_800909EC` [`BlinkSequence::ONCE`] and
/// `func_80090A0C` [`BlinkSequence::DOUBLE`]): from its first entry, running (mode 2).
///
/// # Panics
///
/// For a sequence outside 0 to 2.
#[doc(alias = "func_8009097C")]
#[doc(alias = "func_800908A8")]
#[doc(alias = "func_800909CC")]
#[doc(alias = "func_800909EC")]
#[doc(alias = "func_80090A0C")]
pub fn start_sequence<W: PlayersState>(world: &mut W, player: PlayerSlot, sequence: BlinkSequence) {
    let first_wait = sequence_entries(world, sequence)[0].wait;
    let block = &mut world.player_mut(player).face_sequence;
    block.sequence = sequence;
    block.entry = 0;
    block.timer = first_wait;
    set_sequence_mode(world, player, 2);
}

/// Stops the blink sequence (`func_80090A2C`).
#[doc(alias = "func_80090A2C")]
pub fn stop_sequence<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    set_sequence_mode(world, player, 1);
}

/// Steps the blink sequence by the frame time (`func_80090A4C`): the timer of the entry runs down;
/// when it is spent the entry's eyelid channel closes, and the next entry starts with the
/// overshoot carried in. An end entry (channel 4) stops the sequence when its wait is 0, else the
/// sequence starts over. Nothing happens for a frame time of 0 or less.
///
/// # Panics
///
/// For a sequence outside 0 to 2 or an entry beyond the sequence's end.
#[doc(alias = "func_80090A4C")]
pub fn update_face_sequence<W: PlayersState + EngineWorld>(world: &mut W, player: PlayerSlot) {
    let mut time_left = world.frame_time().delta();
    // Written as the original's tests: a NaN delta does nothing, and a NaN overshoot ends the loop.
    if time_left.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return;
    }
    loop {
        let block = &mut world.player_mut(player).face_sequence;
        block.timer -= time_left;
        let timer = block.timer;
        if timer > 0.0 {
            return;
        }
        time_left = abs_f32(timer);
        let (sequence, index) = {
            let block = &world.player(player).face_sequence;
            (block.sequence, usize::from(block.entry))
        };
        let entries = sequence_entries(world, sequence);
        let (first, current, next) = (entries[0], entries[index], entries[index + 1]);
        world
            .player_mut(player)
            .eye_blink
            .close(i32::from(current.channel), current.close_time);
        let start = if next.channel == 4 {
            if next.wait == 0.0 {
                set_sequence_mode(world, player, 1);
                return;
            }
            world.player_mut(player).face_sequence.entry = 0;
            first
        } else {
            world.player_mut(player).face_sequence.entry += 1;
            next
        };
        world.player_mut(player).face_sequence.timer = start.wait;
        if time_left.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            return;
        }
    }
}

/// Opens all four eyelid channels to idle and stores 0 for both eyelid values (`func_80095068`:
/// each channel gets the duration 1 and the state 0).
#[doc(alias = "func_80095068")]
pub fn init_eyelids<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    for channel in 0..4 {
        block.eye_blink.channels[channel as usize] = EyelidChannel {
            duration: 1.0,
            state: EyelidState::IDLE,
        };
        block.appearance.set_eyelid(channel, 0.0);
    }
}

/// Steps the four eyelid channels by the frame time (`func_800951F4`): closing channels raise the
/// eyelid value by the frame time over the duration, opening channels lower it; a state beyond
/// the five does nothing.
#[doc(alias = "func_800951F4")]
pub fn update_eyelids<W: PlayersState + EngineWorld>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_time().delta();
    let block = world.player_mut(player);
    for channel in 0..4 {
        let mut value = block.appearance.eyelid(channel);
        let entry = &mut block.eye_blink.channels[channel as usize];
        match entry.state {
            EyelidState::CLOSING => {
                value += delta / entry.duration;
                if value > 1.0 {
                    value = 1.0;
                    entry.state = EyelidState::CLOSED;
                }
                block.appearance.set_eyelid(channel, value);
            }
            EyelidState::CLOSED => entry.state = EyelidState::OPENING,
            EyelidState::OPENING | EyelidState::OPENING_NOW => {
                value -= delta / entry.duration;
                if value < 0.0 {
                    value = 0.0;
                    entry.state = EyelidState::IDLE;
                }
                block.appearance.set_eyelid(channel, value);
            }
            EyelidState::CLOSING_TO_IDLE => {
                value += delta / entry.duration;
                if value > 1.0 {
                    value = 1.0;
                    entry.state = EyelidState::IDLE;
                }
                block.appearance.set_eyelid(channel, value);
            }
            _ => {}
        }
    }
}

/// Counts the expression's delay down by the frame time (`func_800A0DDC`); the frame time is read
/// only while a delay runs.
#[doc(alias = "func_800A0DDC")]
pub fn update_appearance<W: PlayersState + EngineWorld>(world: &mut W, player: PlayerSlot) {
    if world.player(player).appearance.expression_delay != 0.0 {
        let delta = world.frame_time().delta();
        world.player_mut(player).appearance.count_down(delta);
    }
}

/// Sets the part selector of two parts to one value.
fn set_pair<W: ModelRenderWorld>(world: &mut W, parts: [i32; 2], value: i32) {
    world.set_part_selector(parts[0], value);
    world.set_part_selector(parts[1], value);
}

/// The part a closed-to-open eyelid picks: the eyelid mapped from 1 up to `top`, truncated.
fn eyelid_part(eyelid: f32, top: f32) -> i32 {
    truncate_to_i32(lerp(eyelid, 1.0, top))
}

/// The byte of a pane table, or a panic for a pane beside the table.
fn pane_part(table: &[u8], pane: i32, name: &str) -> i32 {
    let part = usize::try_from(pane).ok().and_then(|pane| table.get(pane));
    i32::from(*part.unwrap_or_else(|| {
        panic!("apply_part_selectors: the pane {pane} is beside the {name} table")
    }))
}

/// Applies the appearance to the player's own model (`func_800A06E8`:
/// [`apply_part_selectors`] with the model block's asset id).
///
/// # Panics
///
/// As [`apply_part_selectors`].
#[doc(alias = "func_800A06E8")]
pub fn apply_appearance<W: PlayersState + ModelRenderWorld + CameraState>(
    world: &mut W,
    player: PlayerSlot,
) {
    let model_id = i32::from(world.player(player).model.model_id());
    apply_part_selectors(world, player, model_id);
}

/// Clears the part selectors and sets them for a model from the player's appearance block: the
/// face, hands, feet, pack and legs the states chose and the eyelids' parts; each model has its
/// own parts. A model without parts leaves the selectors cleared.
///
/// # Panics
///
/// "apply_part_selectors: the pane … is beside the table …" for a pane the ROM tables of the
/// models 0x988 and 0x98D do not cover (glitch candidate: the original reads beside the table);
/// "view slot out of range" for a player outside the eight view slots.
#[doc(alias = "func_800A0714")]
pub fn apply_part_selectors<W: PlayersState + ModelRenderWorld + CameraState>(
    world: &mut W,
    player: PlayerSlot,
    model_id: i32,
) {
    let look = world.player(player).appearance;
    world.clear_part_selectors();
    match model_id {
        0x607 | 0x608 | 0x61F | 0x992 => {
            if look.banjo_alone == 0 {
                set_pair(world, [9, 15], i32::from(look.expression));
                set_pair(world, [10, 16], i32::from(look.leg_pose));
                set_pair(world, [11, 17], i32::from(look.beak_pose));
                let feet = i32::from(look.feet);
                set_pair(world, [34, 38], feet);
                set_pair(world, [35, 39], feet);
                let legs = i32::from(look.long_legs) + 1;
                set_pair(world, [42, 46], legs);
                set_pair(world, [43, 47], legs);
            }
            let pack = i32::from(look.pack_shown);
            for part in [3, 4, 7, 18] {
                world.set_part_selector(part, pack);
            }
            set_pair(world, [53, 57], eyelid_part(look.eyelids[0], 8.0));
            set_pair(world, [52, 56], eyelid_part(look.eyelids[1], 8.0));
        }
        0x61C | 0x83A | 0x993 => {
            world.set_part_selector(3, if look.torpedo_pose != 0 { 2 } else { 1 });
            let feet = i32::from(look.feet);
            set_pair(world, [6, 7], feet);
            let legs = i32::from(look.long_legs) + 1;
            set_pair(world, [4, 5], legs);
            world.set_part_selector(0x33, eyelid_part(look.eyelids[0], 5.0));
            world.set_part_selector(0x32, eyelid_part(look.eyelids[1], 5.0));
        }
        0x665 => {
            world.set_part_selector(4, i32::from(look.idle_hands));
            world.set_part_selector(5, i32::from(look.casting_hands));
            world.set_part_selector(1, eyelid_part(look.eyelids[1], 4.0));
        }
        0x60D => {
            world.set_part_selector(1, eyelid_part(look.eyelids[0], 4.0));
            world.set_part_selector(2, eyelid_part(look.eyelids[1], 4.0));
        }
        0x609 => {
            world.set_part_selector(0x33, eyelid_part(look.eyelids[0], 4.0));
            world.set_part_selector(0x32, eyelid_part(look.eyelids[1], 4.0));
        }
        0x60B | 0x60C | 0x623 | 0x624 | 0x626 | 0x998 => {
            world.set_part_selector(0x33, eyelid_part(look.eyelids[0], 5.0));
            world.set_part_selector(0x32, eyelid_part(look.eyelids[1], 5.0));
        }
        0x988 => {
            let pane = player_pane(world, player);
            let part = pane_part(&world.players().appearance.pane_parts.first, pane, "first");
            set_pair(world, [5, 4], part);
            world.set_part_selector(3, i32::from(look.first_person_part));
        }
        0x98D => {
            let pane = player_pane(world, player);
            let part = pane_part(
                &world.players().appearance.pane_parts.second,
                pane,
                "second",
            );
            world.set_part_selector(4, part);
        }
        0x984 | 0x986 => world.set_part_selector(1, i32::from(look.first_person_part)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eyes() -> EyeBlink {
        EyeBlink {
            channels: [EyelidChannel {
                duration: 0.0,
                state: EyelidState::IDLE,
            }; 4],
        }
    }

    fn appearance() -> Appearance {
        Appearance {
            eyelids: [0.0; 2],
            expression_delay: 9.0,
            pending_expression: 9,
            beak_pose: 1,
            leg_pose: 2,
            feet: 3,
            expression: 4,
            long_legs: 5,
            pack_shown: 6,
            idle_hands: 7,
            casting_hands: 8,
            torpedo_pose: 9,
            first_person_part: 10,
            banjo_alone: 11,
        }
    }

    #[test]
    fn eyelid_setters_write_state_and_duration_of_their_channel() {
        let mut blink = eyes();
        blink.close_to_idle(2, 0.09);
        blink.open(3, 0.034);
        assert_eq!(blink.channels[2].state, EyelidState::CLOSING_TO_IDLE);
        assert_eq!(blink.channels[2].duration, 0.09);
        assert_eq!(blink.channels[3].state, EyelidState::OPENING_NOW);
        assert_eq!(blink.channels[3].duration, 0.034);
        assert_eq!(blink.channels[0], eyes().channels[0]);
        assert_eq!(blink.channels[1], eyes().channels[1]);
    }

    #[test]
    #[should_panic(expected = "EyeBlink::close_to_idle: the channel 4 is not one of the four")]
    fn a_fifth_channel_panics_in_close_to_idle() {
        eyes().close_to_idle(4, 1.0);
    }

    #[test]
    #[should_panic(expected = "EyeBlink::open: the channel -1 is not one of the four")]
    fn a_negative_channel_panics_in_open() {
        eyes().open(-1, 1.0);
    }

    #[test]
    fn the_expression_changes_at_once_only_without_a_delay() {
        let mut block = appearance();
        block.set_expression_after(0x105, 0.2);
        assert_eq!((block.pending_expression, block.expression), (5, 4));
        assert_eq!(block.expression_delay, 0.2);
        block.set_expression_after(0x106, -0.0);
        assert_eq!((block.pending_expression, block.expression), (6, 6));
        assert_eq!(block.expression_delay.to_bits(), (-0.0f32).to_bits());
    }

    #[test]
    fn the_byte_setters_keep_the_low_byte() {
        let mut block = appearance();
        block.set_banjo_alone(0x1FF);
        block.set_feet(-2);
        assert_eq!((block.banjo_alone, block.feet), (0xFF, 0xFE));
        assert_eq!(block.beak_pose, 1);
    }

    #[test]
    fn close_starts_state_one_and_the_eyelid_getters_read_two_channels() {
        let mut blink = eyes();
        blink.close(1, 0.25);
        assert_eq!(blink.channels[1].state, EyelidState::CLOSING);
        assert_eq!(blink.channels[1].duration, 0.25);
        let mut block = appearance();
        block.set_eyelid(1, 0.5);
        block.set_eyelid(2, 0.75);
        assert_eq!(block.eyelid(1), 0.5);
        assert_eq!(block.eyelid(2), 0.0);
        assert_eq!(block.eyelids, [0.0, 0.5]);
        assert_eq!(block.eyelid_of(1), 0.5);
    }

    #[test]
    fn the_countdown_applies_the_pending_expression_when_the_delay_is_spent() {
        let mut block = appearance();
        block.count_down(4.0);
        assert_eq!((block.expression, block.expression_delay), (4, 5.0));
        block.count_down(5.0);
        assert_eq!((block.expression, block.expression_delay), (9, 0.0));
        block.expression = 1;
        block.count_down(1.0);
        assert_eq!(block.expression, 1);
    }

    #[test]
    fn reset_and_the_byte_setters_keep_the_low_byte() {
        let mut block = appearance();
        block.reset();
        assert_eq!(block.expression(), 0);
        assert_eq!((block.feet, block.pack_shown, block.long_legs), (1, 1, 0));
        assert_eq!((block.idle_hands, block.banjo_alone), (7, 11));
        block.set_pack_shown(0x1FF);
        assert_eq!(block.pack_shown, 0xFF);
        block.set_expression_soon(0x105);
        assert_eq!((block.pending_expression, block.expression_delay), (5, 0.2));
    }
}
