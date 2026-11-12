//! The sound-script interpreter (`func_800C4350` and its caller
//! `func_800C4AF0` of `core2/1E9A960.c`).
//!
//! A sound script is a list of 16-bit words that sets up a source: each word
//! holds an opcode in its low byte and an immediate in its high byte, and some
//! opcodes are followed by operand words. The list ends with a word of 0.
//! About 40 game TUs play their sounds from scripts, which live in the ROM's
//! data; the caller hands over the script as a slice of words.
//!
//! # Equivalence decisions
//!
//! - **The opcodes are an enum** ([`Opcode`], with the original's codes as
//!   discriminants) that [`SoundOp`] decodes from the stream, operands
//!   included; [`SoundSources::run_script`] carries each op out in the
//!   original's order. A word whose low byte is no opcode does nothing, and
//!   so does its immediate; only a word that is 0 as a whole ends the script.
//! - **Fractions are `1/256`.** The operands of the pitch, envelope and
//!   listener-volume opcodes are signed 16-bit numbers of 256ths; the code
//!   multiplies the operand by `0.00390625` in `f32`.
//! - **A script without its end word.** The original reads past the end of
//!   the data; the port panics ([`UNTERMINATED`]).
//! - **Opcodes 3 and 4 leave at once.** They return before the play that an
//!   earlier opcode requested ([`Opcode::Play`], [`Opcode::PlayOnce`]);
//!   reaching the end word plays when one did.

use bt_assets::RomSource;
use bt_core::math::vec3::{self, Vec3};

use super::{
    Context, Environment, ListenerMode, PitchMode, ReleasePolicy, SoundSources, SourceFlags,
    SourceId, SourceState, pitch_slot, stop_voice,
};

/// The panic message of a script that ends before its end word.
pub const UNTERMINATED: &str = "the sound script has no end word";

/// One sixth-bit fraction: the factor of the fractional operands.
const FRACTION: f32 = 0.003_906_25;

/// The opcodes of the interpreter, by the low byte of a script word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Opcode {
    /// Two distances (operands): the near and far radius of a positional
    /// source.
    AudibleRange = 1,
    /// Sets whether the volume falls off with the distance.
    DistanceFalloff = 2,
    /// Leaves the script and returns the handle.
    End = 3,
    /// Finishes the source and returns 0.
    Finish = 4,
    /// Sets the reverb.
    Reverb = 5,
    /// Sets the release policy.
    ReleasePolicy = 6,
    /// Sets the countdown.
    Countdown = 7,
    /// Sets a fixed pan.
    FixedPan = 8,
    /// Switches the pan smoothing on or off.
    SmoothPan = 9,
    /// Sets the pitch (one operand).
    Pitch = 10,
    /// A pitch sweep (three operands).
    PitchSweep = 11,
    /// A pitch curve (four operands).
    PitchCurve = 12,
    /// A random pitch between two bounds (two operands).
    RandomPitch = 13,
    /// A pitch wobble (three operands).
    PitchWobble = 14,
    /// Plays once: the policy "when ended", and a play at the end.
    PlayOnce = 15,
    /// Gives the source its defaults again.
    Reinitialize = 16,
    /// Plays at the end of the script.
    Play = 17,
    /// Cancels the play and stops a playing voice.
    Cancel = 18,
    /// Sets the sound (one operand).
    Sound = 19,
    /// Sets whether the source is positional (only with a position).
    Positional = 20,
    /// A timed envelope (three operands).
    Envelope = 21,
    /// Sets the volume (one operand).
    Volume = 22,
    /// A volume envelope with bounds and drift (three operands).
    VolumeEnvelope = 23,
    /// The full volume, 0x7FFF.
    FullVolume = 24,
    /// A random volume between two bounds (two operands).
    RandomVolume = 25,
    /// The factors for a listener above and under the water (two operands).
    ListenerVolumes = 26,
    /// Sets the listener mode.
    ListenerMode = 27,
    /// The source ducks the music.
    DuckMusic = 28,
    /// Sets the pitch to the default.
    DefaultPitch = 29,
    /// Sets the volume to the default.
    DefaultVolume = 30,
    /// The source counts as behind the listener always.
    AlwaysBehind = 31,
    /// Sets whether the volume follows the duck factor.
    VolumeDucked = 32,
    /// Sets the sound to the default.
    DefaultSound = 33,
    /// Sets whether the reverb is the effect mix itself.
    RawReverb = 34,
    /// A pitch rise, hold and fall (six operands).
    PitchRiseHoldFall = 35,
    /// Sets whether the source is audible at any distance.
    AlwaysAudible = 36,
}

impl Opcode {
    /// The opcode with this code, if it is one.
    pub const fn from_code(code: u8) -> Option<Opcode> {
        Some(match code {
            1 => Opcode::AudibleRange,
            2 => Opcode::DistanceFalloff,
            3 => Opcode::End,
            4 => Opcode::Finish,
            5 => Opcode::Reverb,
            6 => Opcode::ReleasePolicy,
            7 => Opcode::Countdown,
            8 => Opcode::FixedPan,
            9 => Opcode::SmoothPan,
            10 => Opcode::Pitch,
            11 => Opcode::PitchSweep,
            12 => Opcode::PitchCurve,
            13 => Opcode::RandomPitch,
            14 => Opcode::PitchWobble,
            15 => Opcode::PlayOnce,
            16 => Opcode::Reinitialize,
            17 => Opcode::Play,
            18 => Opcode::Cancel,
            19 => Opcode::Sound,
            20 => Opcode::Positional,
            21 => Opcode::Envelope,
            22 => Opcode::Volume,
            23 => Opcode::VolumeEnvelope,
            24 => Opcode::FullVolume,
            25 => Opcode::RandomVolume,
            26 => Opcode::ListenerVolumes,
            27 => Opcode::ListenerMode,
            28 => Opcode::DuckMusic,
            29 => Opcode::DefaultPitch,
            30 => Opcode::DefaultVolume,
            31 => Opcode::AlwaysBehind,
            32 => Opcode::VolumeDucked,
            33 => Opcode::DefaultSound,
            34 => Opcode::RawReverb,
            35 => Opcode::PitchRiseHoldFall,
            36 => Opcode::AlwaysAudible,
            _ => return None,
        })
    }

    /// The number of operand words after the opcode's word.
    pub const fn operand_count(self) -> usize {
        match self {
            Opcode::AudibleRange | Opcode::RandomPitch | Opcode::RandomVolume => 2,
            Opcode::ListenerVolumes => 2,
            Opcode::Pitch | Opcode::Sound | Opcode::Volume => 1,
            Opcode::PitchSweep | Opcode::PitchWobble | Opcode::Envelope => 3,
            Opcode::VolumeEnvelope => 3,
            Opcode::PitchCurve => 4,
            Opcode::PitchRiseHoldFall => 6,
            Opcode::DistanceFalloff
            | Opcode::End
            | Opcode::Finish
            | Opcode::Reverb
            | Opcode::ReleasePolicy
            | Opcode::Countdown
            | Opcode::FixedPan
            | Opcode::SmoothPan
            | Opcode::PlayOnce
            | Opcode::Reinitialize
            | Opcode::Play
            | Opcode::Cancel
            | Opcode::Positional
            | Opcode::FullVolume
            | Opcode::ListenerMode
            | Opcode::DuckMusic
            | Opcode::DefaultPitch
            | Opcode::DefaultVolume
            | Opcode::AlwaysBehind
            | Opcode::VolumeDucked
            | Opcode::DefaultSound
            | Opcode::RawReverb
            | Opcode::AlwaysAudible => 0,
        }
    }
}

/// One decoded op: the opcode with its immediate and operands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoundOp {
    /// The opcode, or `None` for a word that is no opcode (it does nothing).
    pub opcode: Option<Opcode>,
    /// The high byte of the word.
    pub immediate: u8,
    /// The operand words; the first [`Opcode::operand_count`] are meaningful.
    pub operands: [i16; 6],
}

impl SoundOp {
    /// Operand `index` as a fraction of 256 (`f32`).
    fn fraction(&self, index: usize) -> f32 {
        f32::from(self.operands[index]) * FRACTION
    }

    /// Operand `index` as a plain number.
    fn number(&self, index: usize) -> f32 {
        f32::from(self.operands[index])
    }
}

/// A script being read.
#[derive(Debug, Clone, Copy)]
pub struct ScriptReader<'a> {
    words: &'a [i16],
    at: usize,
}

impl<'a> ScriptReader<'a> {
    /// A reader at the start of the script.
    pub fn new(words: &'a [i16]) -> ScriptReader<'a> {
        ScriptReader { words, at: 0 }
    }

    fn next_word(&mut self) -> i16 {
        let word = *self.words.get(self.at).expect(UNTERMINATED);
        self.at += 1;
        word
    }

    /// Reads the next op; `None` at the end word.
    pub fn next_op(&mut self) -> Option<SoundOp> {
        let word = self.next_word();
        if word == 0 {
            return None;
        }
        let word = i32::from(word);
        let opcode = Opcode::from_code((word & 0xFF) as u8);
        let mut operands = [0i16; 6];
        if let Some(opcode) = opcode {
            for operand in operands.iter_mut().take(opcode.operand_count()) {
                *operand = self.next_word();
            }
        }
        Some(SoundOp {
            opcode,
            immediate: ((word & 0xFF00) >> 8) as u8,
            operands,
        })
    }
}

/// What carrying out an op decides about the rest of the script.
enum Flow {
    Continue,
    Return(SourceId),
}

impl SoundSources {
    /// Runs a sound script on a source, allocating one for
    /// [`SourceId::NONE`], and returns the handle ([`SourceId::NONE`] if none
    /// could be allocated, or if the script finished the source). With a
    /// position the source becomes positional. Without a script the source
    /// is played. `func_800C4350`.
    #[doc(alias = "func_800C4350")]
    pub fn run_script<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        handle: SourceId,
        position: Option<&Vec3>,
        script: Option<&[i16]>,
    ) -> SourceId {
        let handle = if handle.is_none() {
            self.allocate_source(ctx.env)
        } else {
            handle
        };
        if handle.is_none() {
            return SourceId::NONE;
        }
        if let Some(position) = position {
            let context = ctx.env.map_id();
            let source = &mut self.sources[usize::from(handle.0)];
            vec3::copy(&mut source.position, position);
            source.flags.insert(SourceFlags::POSITIONAL);
            source.positional = 1;
            source.context = context;
        }
        let Some(script) = script else {
            self.play(ctx, handle);
            return handle;
        };
        let mut reader = ScriptReader::new(script);
        let mut play_at_end = false;
        while let Some(op) = reader.next_op() {
            match self.apply_op(ctx, handle, position.is_some(), &op, &mut play_at_end) {
                Flow::Continue => {}
                Flow::Return(value) => return value,
            }
        }
        if play_at_end {
            self.play(ctx, handle);
        }
        handle
    }

    /// Runs a script on a new source and plays it (`func_800C4AF0`).
    #[doc(alias = "func_800C4AF0")]
    pub fn play_script<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        position: Option<&Vec3>,
        script: Option<&[i16]>,
    ) {
        let handle = self.run_script(ctx, SourceId::NONE, position, script);
        if handle.is_none() {
            return;
        }
        if position.is_none() {
            self.set_positional_flag(handle, 0);
        }
        self.set_policy(handle, ReleasePolicy::WHEN_ENDED);
        self.set_countdown(handle, 0);
        self.play(ctx, handle);
    }

    /// Carries out one op. `handle` is a source (not [`SourceId::NONE`]), so
    /// the setters of [`SoundSources`] that check for none write what the
    /// original's inlined stores write.
    fn apply_op<E: Environment, R: RomSource>(
        &mut self,
        ctx: &mut Context<'_, E, R>,
        handle: SourceId,
        has_position: bool,
        op: &SoundOp,
        play_at_end: &mut bool,
    ) -> Flow {
        let index = usize::from(handle.0);
        let immediate = u32::from(op.immediate);
        let Some(opcode) = op.opcode else {
            return Flow::Continue;
        };
        match opcode {
            Opcode::AudibleRange => {
                if has_position {
                    let (near, far) = (op.number(0), op.number(1));
                    let source = &mut self.sources[index];
                    source.positional = 1;
                    source.inner_radius_squared = near * near;
                    source.outer_radius_squared = far * far;
                    source.flags.insert(SourceFlags::POSITIONAL);
                }
            }
            Opcode::DistanceFalloff => self.sources[index].distance_falloff = op.immediate,
            Opcode::VolumeDucked => {
                if immediate != 0 {
                    self.sources[index]
                        .flags
                        .remove(SourceFlags::UNSCALED_VOLUME);
                } else {
                    self.sources[index]
                        .flags
                        .insert(SourceFlags::UNSCALED_VOLUME);
                }
            }
            Opcode::RawReverb => {
                if immediate != 0 {
                    self.sources[index].flags.remove(SourceFlags::RAW_REVERB);
                } else {
                    self.sources[index].flags.insert(SourceFlags::RAW_REVERB);
                }
            }
            Opcode::AlwaysAudible => {
                if immediate != 0 {
                    self.sources[index]
                        .flags
                        .insert(SourceFlags::ALWAYS_AUDIBLE);
                } else {
                    self.sources[index]
                        .flags
                        .remove(SourceFlags::ALWAYS_AUDIBLE);
                }
            }
            Opcode::End => return Flow::Return(handle),
            Opcode::Finish => {
                self.finish(ctx.env, handle);
                return Flow::Return(SourceId::NONE);
            }
            Opcode::Reverb => {
                let source = &mut self.sources[index];
                source.reverb = op.immediate;
                source.flags.insert(SourceFlags::REVERB);
            }
            Opcode::ReleasePolicy => self.sources[index].set_release_policy(immediate as i32),
            Opcode::Countdown => self.sources[index].countdown = op.immediate,
            Opcode::FixedPan => {
                let source = &mut self.sources[index];
                source.fixed_pan = op.immediate;
                source.flags.insert(SourceFlags::PAN);
            }
            Opcode::SmoothPan => self.sources[index].smooth_pan = u8::from(op.immediate != 0),
            Opcode::Pitch => self.set_pitch(handle, op.fraction(0)),
            Opcode::PitchSweep => {
                self.set_pitch_sweep(handle, op.fraction(0), op.fraction(1), op.fraction(2));
            }
            Opcode::PitchCurve => {
                // Unlike `set_pitch_curve`, the opcode leaves the pitch as it is.
                let source = &mut self.sources[index];
                source.mode = PitchMode::CURVE;
                source.pitch_parameters[pitch_slot::CURVE_START_TIME] = op.fraction(0);
                source.pitch_parameters[pitch_slot::CURVE_END_TIME] = op.fraction(1);
                source.pitch_parameters[pitch_slot::CURVE_START_PITCH] = op.fraction(2);
                source.pitch_parameters[pitch_slot::CURVE_END_PITCH] = op.fraction(3);
                source.flags.insert(SourceFlags::PITCH);
            }
            Opcode::RandomPitch => {
                let pitch = ctx.env.random_float(op.fraction(0), op.fraction(1));
                self.set_pitch(handle, pitch);
            }
            Opcode::DefaultPitch => self.set_pitch(handle, self.settings.default_pitch),
            Opcode::PitchWobble => {
                self.set_pitch_wobble(handle, op.fraction(0), op.fraction(1), op.fraction(2));
            }
            Opcode::PlayOnce => {
                let source = &mut self.sources[index];
                source.policy = ReleasePolicy::WHEN_ENDED;
                *play_at_end = true;
                source.countdown = 0;
            }
            Opcode::Reinitialize => self.reinitialize_source(ctx.env, handle),
            Opcode::Play => *play_at_end = true,
            Opcode::Cancel => {
                *play_at_end = false;
                let source = &mut self.sources[index];
                if source.state == SourceState::PLAYING {
                    stop_voice(source, &self.voices, ctx.env);
                    if let Some(callback) = source.stop_callback {
                        ctx.env
                            .call_stop_callback(callback, handle, source.callback_argument);
                    }
                }
            }
            Opcode::Sound => self.sources[index].sound = op.operands[0],
            Opcode::Positional => {
                if has_position {
                    let source = &mut self.sources[index];
                    source.positional = op.immediate;
                    if immediate != 0 {
                        source.flags.insert(SourceFlags::POSITIONAL);
                    } else {
                        source.flags.remove(SourceFlags::POSITIONAL);
                    }
                }
            }
            Opcode::Envelope => {
                self.start_envelope(handle, op.fraction(0), op.fraction(1), op.fraction(2));
            }
            Opcode::AlwaysBehind => self.sources[index].always_behind = 1,
            Opcode::Volume => self.set_volume(handle, i32::from(op.operands[0]) as u32),
            Opcode::VolumeEnvelope => self.enable_envelope(
                handle,
                i32::from(op.operands[0]),
                i32::from(op.operands[1]),
                op.number(2),
            ),
            Opcode::FullVolume => self.set_volume(handle, 0x7FFF),
            Opcode::RandomVolume => {
                let volume = ctx
                    .env
                    .random_int(i32::from(op.operands[0]), i32::from(op.operands[1]));
                self.set_volume(handle, volume as u32);
            }
            Opcode::DefaultVolume => {
                let volume = i32::from(self.settings.default_volume);
                self.set_volume(handle, volume as u32);
            }
            Opcode::ListenerVolumes => {
                let source = &mut self.sources[index];
                source.listener_volume = [op.fraction(0), op.fraction(1)];
            }
            Opcode::ListenerMode => self.set_listener_mode(handle, ListenerMode(immediate as i32)),
            Opcode::DuckMusic => self.sources[index].ducks_music = true,
            Opcode::DefaultSound => {
                let sound = i32::from(self.settings.default_sound);
                self.set_sound(handle, sound);
            }
            Opcode::PitchRiseHoldFall => {
                let source = &mut self.sources[index];
                source.mode = PitchMode::RISE_HOLD_FALL;
                source.pitch_parameters[pitch_slot::RISE_TIME] = op.fraction(0);
                source.pitch_parameters[pitch_slot::HOLD_TIME] = op.fraction(1);
                source.pitch_parameters[pitch_slot::FALL_TIME] = op.fraction(2);
                source.pitch_parameters[pitch_slot::RISE_PITCH] = op.fraction(3);
                source.pitch_parameters[pitch_slot::HOLD_PITCH] = op.fraction(4);
                source.pitch_parameters[pitch_slot::FALL_PITCH] = op.fraction(5);
                source.flags.insert(SourceFlags::PITCH);
            }
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_reads_its_operands() {
        // Opcode 10 with the pitch 1.5 (384/256), then opcode 24, then the end.
        let words = [10, 384, 24, 0];
        let mut reader = ScriptReader::new(&words);
        let op = reader.next_op().unwrap();
        assert_eq!(op.opcode, Some(Opcode::Pitch));
        assert_eq!(op.fraction(0), 1.5);
        assert_eq!(reader.next_op().unwrap().opcode, Some(Opcode::FullVolume));
        assert!(reader.next_op().is_none());
    }

    #[test]
    fn the_immediate_is_the_high_byte() {
        let words = [0x0105, 0];
        let op = ScriptReader::new(&words).next_op().unwrap();
        assert_eq!((op.opcode, op.immediate), (Some(Opcode::Reverb), 1));
    }

    #[test]
    fn a_word_with_an_unknown_opcode_does_nothing_and_does_not_end() {
        let words = [0x0100, 0x7F, 0];
        let mut reader = ScriptReader::new(&words);
        assert_eq!(reader.next_op().unwrap().opcode, None);
        assert_eq!(reader.next_op().unwrap().opcode, None);
        assert!(reader.next_op().is_none());
    }

    #[test]
    #[should_panic(expected = "no end word")]
    fn a_script_without_an_end_word_panics() {
        let words = [24];
        let mut reader = ScriptReader::new(&words);
        reader.next_op();
        reader.next_op();
    }
}
