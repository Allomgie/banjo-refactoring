//! Controller state and rumble: the button hold counters of the four pads,
//! the stick normalisation, the getters of the pad state, and the rumble
//! request logic.
//!
//! Ports 26 of the 44 functions that the mapping assigns to this module, from
//! two translation units of the original:
//!
//! - `core1/1E2D890.c`, the controller manager: 21 functions. The stick
//!   normalisation (`func_80015D60`), the getters of the hold counters and
//!   of the pad state (`func_80015E80` to `func_80016068`, `func_800167F4`,
//!   `func_80016800`, `func_800169A8`, `func_80016B30` to `func_80016BBC`),
//!   and the two writers of the counters (`func_80016864`, `func_8001690C`).
//! - `core1/1E2F380.c`, the rumble part of that TU: `func_800183D4`,
//!   `func_80018704`, `func_800187B4`, `func_800187E8` and `func_80018820`.
//!   The music part of the TU belongs to `bt_audio::music`.
//!
//! The other 18 functions of the module are recorded in
//! `mapping/deferred.toml`. Five wait for callees that are not ported yet (the
//! frame time, the demo playback, the session queries, the timed-callback
//! queue, the angle helper): the per-frame update that fills the counters, the
//! stick angle, the rumble update and the two rumble envelopes. The other 13
//! are the OS glue around the pads and the motors (the joy thread and its SI
//! events, the motor start-up, access and thread), which the platform layer
//! replaces; see the platform interface below.
//!
//! # Platform interface
//!
//! The pads and the rumble motors are hardware, and `bt_input` does not touch
//! them (ARCHITECTURE D-19, R-3.3). The interface has two directions:
//!
//! - **Pads in.** Once per frame `bt_platform` reads the pads and passes a
//!   snapshot: per pad whether it answered, its button mask and its raw
//!   stick. The per-frame update (`func_8001608C`) takes the snapshot where
//!   the original reads the controllers through libultra under the SI lock.
//!   Everything after the read stays here: the hold counters, the edges, the
//!   stick normalisation and [`InputState`] as a whole. The oracle test runs
//!   the original update with stubs for the libultra calls, whose results are
//!   the snapshot.
//! - **Rumble out.** [`Rumble`] decides when a motor runs: the requests, the
//!   replacement of a running effect and, once ported, the envelopes. Where
//!   the original switches a motor through `__osMotorAccess` on its motor
//!   thread, the port returns a rumble command per channel (start or stop),
//!   which `bt_platform` carries out.
//! - **Not ported.** The OS glue: the joy thread and its SI events
//!   (`func_800165F0`, `func_8001662C`, `func_800166DC`, `func_80016734`,
//!   `func_80016810`, `func_80016BDC`), the motor start-up, access and thread
//!   (`func_80017FC0`, `func_80018028`, `func_80018090`, `func_80018108`,
//!   `func_8001817C`, `func_800184E8`, `func_80018634`), and the SI lock. When
//!   they are taken up (wave 1c), the mapping records them as replaced by the
//!   platform. A glue function that game code calls directly keeps its name
//!   here, as a function that returns the matching rumble command.
//!
//! # State
//!
//! The globals of the original become the fields of two owned structs, with
//! no global state (R-4.1). [`InputState`]:
//!
//! | Original | Field | Meaning |
//! |---|---|---|
//! | `D_8007DB54` | `stick_scale_key` | Anti-tamper key of the stick scale (see below) |
//! | `D_80079AF8` | `pads` | Per pad: button masks and normalised stick |
//! | `D_800799E0` | `hold_frames` | Per pad: frames each of 14 buttons has been held |
//! | `D_800799C0` | `combo_frames` | Per pad: frames of the L+R+B combo (two counters) |
//! | `D_80079B58` | `game_pad` | Pad 0 as the game sees it, after demo playback |
//! | `D_80079AC0` | `game_pad_hold_frames` | The 14 hold counters of `game_pad` |
//! | `D_80079D6C` | `pad_responding` | Per pad: the controller answered the last read |
//! | `D_80079D69` | `pads_updated` | The pads have been updated at least once |
//! | `D_80079B93` | `controller_error` | Error byte of controller 0 (`D_80079B90[0]`) |
//!
//! and [`Rumble`], from the motor table `D_8007B2D0` (four channels of 0x84
//! bytes) and the constant `D_80041730`:
//!
//! | Original | Field |
//! |---|---|
//! | `D_8007B2D0[n]` +0 | `channels[n].pak_present` |
//! | `D_8007B2D0[n]` +0xC | `channels[n].duration` |
//! | `D_8007B2D0[n]` +0x10 | `channels[n].elapsed` |
//! | `D_8007B2D0[n]` +0x14 | `channels[n].start_intensity` |
//! | `D_8007B2D0[n]` +0x18 | `channels[n].end_intensity` |
//! | `D_80041730` | `replace_threshold` |
//!
//! The other fields of a channel (the second flag at +4, the motor-on flag at
//! +8, the pak handle at +0x1C) belong to the deferred motor functions and
//! are added with them.
//!
//! The original declares several of these arrays with different element
//! types in different functions, and so reaches one array through other
//! symbols: `D_800799F8`, `D_80079A04` and `D_80079A14` are the hold counters
//! of pad 0 from the 7th, 10th and 14th button on, and `D_80079AF4` is the
//! 14th counter of `D_80079AC0`; `D_80079AFC` is the pressed mask in
//! `D_80079AF8`. Here each array exists once.
//!
//! # Equivalence decisions
//!
//! - **Anti-tamper (R-1.8, D-11).** The stick scale is not the constant 1/80:
//!   the original builds it from `0xE955CCDD - D_8007DB54`, which equals
//!   0.0125 only for the key 0xAD090010. `D_8007DB54` is in the BSS, so it is
//!   computed at start-up by anti-tamper code, not read from the ROM. The key
//!   is therefore an input of [`InputState`], zero until its owner sets it, and
//!   [`InputState::normalise_stick_axis`] computes the scale from it with the
//!   original algorithm. Whoever computes the key at start-up has to port that
//!   algorithm and set the field; until then the scale is the float with the
//!   bits `0xE955CCDD` (about -1.6e25), so the sticks read as huge values, as
//!   they do in the original before the key exists.
//! - **Rumble threshold.** A running effect may be replaced when less than
//!   `D_80041730` seconds remain. The C declares it as initialised data (a
//!   16-byte rodata object), so it is ROM content (R-1.10); it is a field of
//!   [`Rumble`] that the owner reads from the ROM. It is a tuning value, not a
//!   value of a public standard, so R-1.10a does not apply.
//! - **Indices.** The original takes `s32` pad, channel and button numbers and
//!   indexes its arrays unchecked, so an index past the end reads the
//!   neighbouring array. Here the indices are `usize` and a bad one panics. The
//!   callers pass 0 to 3 for pads and channels.
//! - **Unused parameters.** `func_80015ECC`, `func_80015F5C` and
//!   `func_80016038` take a pad (or an array) that they never read: they
//!   always answer for pad 0 as the game sees it. They have no such parameter
//!   here. `func_80015ECC` is declared `int` and has no `return`; its callers
//!   ignore the value, so the method returns the six counters it copies.
//! - **Getters return arrays.** The `out` pointers of the original become
//!   returned arrays of the same length.
//! - **Flags as `bool`.** `D_80079D69` and `D_80079D6C` are only tested, and
//!   only ever written as 0 or 1 by the deferred update.
//! - **Integer arithmetic.** The stick normalisation wraps like the 32-bit
//!   arithmetic of the original (R-4.5) and divides with Rust's `/`, which
//!   panics for a zero divisor and `MIN / -1` where the original stops on its
//!   `break` check.
//! - **Functions without a caller.** `func_80016038`, `func_8001690C`,
//!   `func_80016B78` and `func_80016B9C` have no caller in the game. They are
//!   ported and verified like the others, and their doc comments say so
//!   (porting guide §6.6).

/// Number of controller ports, and of rumble channels.
pub const PAD_COUNT: usize = 4;

/// Number of buttons that have a hold counter.
pub const BUTTON_COUNT: usize = 14;

/// The frames a pad's 14 buttons have been held, indexed by [`button`].
pub type HoldFrames = [i32; BUTTON_COUNT];

/// Indices into [`HoldFrames`]. The order is the order of the original's
/// counters, not the order of the bits in the button mask.
pub mod button {
    pub const A: usize = 0;
    pub const B: usize = 1;
    pub const C_LEFT: usize = 2;
    pub const C_DOWN: usize = 3;
    pub const C_UP: usize = 4;
    pub const C_RIGHT: usize = 5;
    pub const Z: usize = 6;
    pub const L: usize = 7;
    pub const R: usize = 8;
    pub const DPAD_UP: usize = 9;
    pub const DPAD_DOWN: usize = 10;
    pub const DPAD_LEFT: usize = 11;
    pub const DPAD_RIGHT: usize = 12;
    pub const START: usize = 13;
}

/// The value the stick scale is derived from: `STICK_SCALE_BASE` minus the
/// key.
const STICK_SCALE_BASE: u32 = 0xE955_CCDD;

/// The stick is normalised to this many steps either side of the middle.
const STICK_STEPS: i32 = 0x50;

/// Fixed-point factor of the timed-callback queue: 2^19.
const FIXED_POINT_ONE: f32 = 524_288.0;

/// Raw controller data: what the controller reports for one pad.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PadData {
    /// Button mask (A 0x8000, B 0x4000, Z 0x2000, start 0x1000, D-pad, L 0x20,
    /// R 0x10, C buttons).
    pub buttons: u16,
    pub stick_x: i8,
    pub stick_y: i8,
    /// Error bits of the last read; 0 when it succeeded.
    pub error: u8,
}

/// The state of one pad after the per-frame update.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PadState {
    /// Buttons down in this frame.
    pub current: u16,
    /// Buttons down in the frame before.
    pub previous: u16,
    /// Buttons that went down in this frame.
    pub pressed: u16,
    /// Buttons that went up in this frame.
    pub released: u16,
    /// The stick, normalised to about -1..1 (x, y).
    pub stick: [f32; 2],
}

/// The controller state: hold counters, button masks and sticks of the four
/// pads. See the module documentation for the globals behind the fields.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InputState {
    /// The anti-tamper key of the stick scale (`D_8007DB54`): 0xAD090010 in
    /// the game, which makes the scale 1/80. Zero until the start-up code has
    /// computed it.
    pub stick_scale_key: u32,
    pub pads: [PadState; PAD_COUNT],
    pub hold_frames: [HoldFrames; PAD_COUNT],
    /// Frames of the L+R+B combo: `[0]` from the pad itself, `[1]` from the
    /// pad as the game sees it (only pad 0 has one).
    pub combo_frames: [[i32; 2]; PAD_COUNT],
    /// Pad 0 after demo recording and playback.
    pub game_pad: PadData,
    /// The hold counters of [`InputState::game_pad`].
    pub game_pad_hold_frames: HoldFrames,
    /// Per pad: the controller answered its last read.
    pub pad_responding: [bool; PAD_COUNT],
    /// The pads have been updated at least once.
    pub pads_updated: bool,
    /// Error byte of controller 0 (non-zero: it does not answer).
    pub controller_error: u8,
}

impl InputState {
    /// Scales a raw stick axis to -80..80 steps between the dead zone and
    /// `upper`, times the stick scale (1/80 in the game, so the result runs
    /// from -1 to 1).
    ///
    /// The scale is `f32::from_bits(0xE955CCDD - stick_scale_key)`, the
    /// original's anti-tamper derivation; see the module documentation. A
    /// raw value inside the dead zone gives 0. `upper == dead_zone` divides
    /// by zero and panics, where the original stops on its division check;
    /// the callers pass fixed pairs (7 and 59, 7 and 61).
    #[doc(alias = "func_80015D60")]
    pub fn normalise_stick_axis(&self, stick: i32, dead_zone: i32, upper: i32) -> f32 {
        let scale = f32::from_bits(STICK_SCALE_BASE.wrapping_sub(self.stick_scale_key));
        let mut stick = stick;
        if stick > 0 {
            stick = if upper < stick {
                upper
            } else if stick < dead_zone {
                dead_zone
            } else {
                stick
            };
            stick = stick.wrapping_sub(dead_zone).wrapping_mul(STICK_STEPS)
                / upper.wrapping_sub(dead_zone);
        } else if stick < 0 {
            stick = if stick < upper.wrapping_neg() {
                upper.wrapping_neg()
            } else if dead_zone.wrapping_neg() < stick {
                dead_zone.wrapping_neg()
            } else {
                stick
            };
            stick = stick.wrapping_add(dead_zone).wrapping_mul(STICK_STEPS)
                / upper.wrapping_sub(dead_zone);
        }
        scale * stick as f32
    }

    /// Hold frames of A, B and the four C buttons of a pad, in the order of
    /// [`button`].
    #[doc(alias = "func_80015E80")]
    pub fn face_and_c_hold_frames(&self, pad: usize) -> [i32; 6] {
        let holds = &self.hold_frames[pad];
        [holds[0], holds[1], holds[2], holds[3], holds[4], holds[5]]
    }

    /// [`InputState::face_and_c_hold_frames`] for pad 0 as the game sees it.
    #[doc(alias = "func_80015ECC")]
    pub fn game_pad_face_and_c_hold_frames(&self) -> [i32; 6] {
        let holds = &self.game_pad_hold_frames;
        [holds[0], holds[1], holds[2], holds[3], holds[4], holds[5]]
    }

    /// One of the two L+R+B combo counters of a pad (`index` 0 or 1; see
    /// [`InputState::combo_frames`]).
    #[doc(alias = "func_80015F0C")]
    pub fn combo_hold_frames(&self, pad: usize, index: usize) -> i32 {
        self.combo_frames[pad][index]
    }

    /// Hold frames of Z, L and R of a pad.
    #[doc(alias = "func_80015F28")]
    pub fn shoulder_hold_frames(&self, pad: usize) -> [i32; 3] {
        let holds = &self.hold_frames[pad];
        [holds[button::Z], holds[button::L], holds[button::R]]
    }

    /// [`InputState::shoulder_hold_frames`] for pad 0 as the game sees it.
    #[doc(alias = "func_80015F5C")]
    pub fn game_pad_shoulder_hold_frames(&self) -> [i32; 3] {
        let holds = &self.game_pad_hold_frames;
        [holds[button::Z], holds[button::L], holds[button::R]]
    }

    /// Frames the start button of a pad has been held.
    #[doc(alias = "func_80015F84")]
    pub fn start_hold_frames(&self, pad: usize) -> i32 {
        self.hold_frames[pad][button::START]
    }

    /// Frames the start button has been held, or 0 while the pads have never
    /// been updated or controller 0 reports an error. Pad 0 is read as the
    /// game sees it (after demo playback).
    #[doc(alias = "func_80015FA0")]
    pub fn start_hold_frames_when_ready(&self, pad: usize) -> i32 {
        if !self.pads_updated || self.controller_error != 0 {
            return 0;
        }
        if pad != 0 {
            self.hold_frames[pad][button::START]
        } else {
            self.game_pad_hold_frames[button::START]
        }
    }

    /// Hold frames of the four D-pad directions of a pad (up, down, left,
    /// right).
    #[doc(alias = "func_80015FFC")]
    pub fn dpad_hold_frames(&self, pad: usize) -> [i32; 4] {
        let holds = &self.hold_frames[pad];
        [
            holds[button::DPAD_UP],
            holds[button::DPAD_DOWN],
            holds[button::DPAD_LEFT],
            holds[button::DPAD_RIGHT],
        ]
    }

    /// [`InputState::dpad_hold_frames`] for pad 0 as the game sees it.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80016038")]
    pub fn game_pad_dpad_hold_frames(&self) -> [i32; 4] {
        let holds = &self.game_pad_hold_frames;
        [
            holds[button::DPAD_UP],
            holds[button::DPAD_DOWN],
            holds[button::DPAD_LEFT],
            holds[button::DPAD_RIGHT],
        ]
    }

    /// The normalised stick of a pad (x, y).
    #[doc(alias = "func_80016068")]
    pub fn stick(&self, pad: usize) -> [f32; 2] {
        self.pads[pad].stick
    }

    /// The error byte of controller 0.
    #[doc(alias = "func_800167F4")]
    pub fn controller_error(&self) -> u8 {
        self.controller_error
    }

    /// Whether the controller of a pad answered its last read.
    #[doc(alias = "func_80016800")]
    pub fn pad_responding(&self, pad: usize) -> bool {
        self.pad_responding[pad]
    }

    /// Clears the button masks, sticks, combo counters and hold counters of
    /// all four pads. The counters of the pad as the game sees it are not
    /// touched.
    #[doc(alias = "func_80016864")]
    pub fn reset_pads(&mut self) {
        self.pads = [PadState::default(); PAD_COUNT];
        self.combo_frames = [[0; 2]; PAD_COUNT];
        self.hold_frames = [[0; BUTTON_COUNT]; PAD_COUNT];
    }

    /// Sets the hold counter of the Z button of a pad.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_8001690C")]
    pub fn set_z_hold_frames(&mut self, pad: usize, frames: i32) {
        self.hold_frames[pad][button::Z] = frames;
    }

    /// Pad 0 as the game sees it, after demo recording and playback.
    #[doc(alias = "func_800169A8")]
    pub fn game_pad(&self) -> &PadData {
        &self.game_pad
    }

    /// Frames a button of a pad has been held. `button` is an index of
    /// [`button`]; a larger one is out of range and panics, where the original
    /// reads the next pad's counters.
    #[doc(alias = "func_80016B30")]
    pub fn hold_frames(&self, pad: usize, button: usize) -> i32 {
        self.hold_frames[pad][button]
    }

    /// Frames a shoulder button of a pad has been held: 0 for Z, 1 for L, 2
    /// for R. A larger index runs on into the D-pad counters, as in the
    /// original, and panics past the end of the pad's counters.
    #[doc(alias = "func_80016B54")]
    pub fn shoulder_button_hold_frames(&self, pad: usize, shoulder: usize) -> i32 {
        self.hold_frames[pad][button::Z + shoulder]
    }

    /// Frames a D-pad direction of a pad has been held: 0 for up, 1 for down,
    /// 2 for left, 3 for right. A larger index runs on into the start counter,
    /// as in the original, and panics past the end of the pad's counters.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80016B78")]
    pub fn dpad_button_hold_frames(&self, pad: usize, direction: usize) -> i32 {
        self.hold_frames[pad][button::DPAD_UP + direction]
    }

    /// The buttons of `mask` that are down on a pad in this frame.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80016B9C")]
    pub fn held_buttons(&self, pad: usize, mask: u16) -> u32 {
        u32::from(self.pads[pad].current & mask)
    }

    /// The buttons of `mask` that went down on a pad in this frame.
    #[doc(alias = "func_80016BBC")]
    pub fn pressed_buttons(&self, pad: usize, mask: u16) -> u32 {
        u32::from(self.pads[pad].pressed & mask)
    }
}

/// One rumble channel (one controller port).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RumbleChannel {
    /// A rumble pak was found in the port.
    pub pak_present: bool,
    /// Length of the running effect, in seconds.
    pub duration: f32,
    /// Time the running effect has played, in seconds.
    pub elapsed: f32,
    /// Intensity at the start of the effect, 0 to about 1 (up to 3 in use).
    pub start_intensity: f32,
    /// Intensity at the end of the effect; the effect fades linearly from the
    /// start to this value.
    pub end_intensity: f32,
}

/// The rumble state of the four ports.
#[derive(Debug, Clone, PartialEq)]
pub struct Rumble {
    pub channels: [RumbleChannel; PAD_COUNT],
    /// A running effect with less than this many seconds left may be replaced
    /// by any new request (`D_80041730`, from the ROM).
    pub replace_threshold: f32,
}

impl Rumble {
    /// A rumble state with no pak and no running effect, as the BSS starts.
    pub fn new(replace_threshold: f32) -> Rumble {
        Rumble {
            channels: [RumbleChannel::default(); PAD_COUNT],
            replace_threshold,
        }
    }

    /// Starts an effect on a channel that has a pak. A `duration` of 0 is
    /// ignored. The running effect is replaced if `force` is set, if it has at
    /// most [`Rumble::replace_threshold`] seconds left, or if the new effect
    /// is not weaker (start plus end intensity not below the running one's).
    #[doc(alias = "func_80018704")]
    // The negated comparisons are written as the original makes them; they
    // differ from `>=` only for NaN, which the original traps on before.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    pub fn start(
        &mut self,
        channel: usize,
        start_intensity: f32,
        end_intensity: f32,
        duration: f32,
        force: bool,
    ) {
        if duration != 0.0 {
            let threshold = self.replace_threshold;
            let running = &mut self.channels[channel];
            if running.pak_present
                && (force
                    || !(threshold < running.duration - running.elapsed)
                    || !(start_intensity + end_intensity
                        < running.start_intensity + running.end_intensity))
            {
                running.elapsed = 0.0;
                running.duration = duration;
                running.start_intensity = start_intensity;
                running.end_intensity = end_intensity;
            }
        }
    }

    /// Requests an effect that fades from `start_intensity` to
    /// `end_intensity` over `duration` seconds; it does not interrupt a
    /// stronger running one (see [`Rumble::start`]).
    #[doc(alias = "func_800187B4")]
    pub fn request(
        &mut self,
        channel: usize,
        start_intensity: f32,
        end_intensity: f32,
        duration: f32,
    ) {
        self.start(channel, start_intensity, end_intensity, duration, false);
    }

    /// Like [`Rumble::request`], but replaces whatever is running.
    ///
    /// Its only caller is `overlays/ba/motor.c`, which wraps it for the
    /// player.
    #[doc(alias = "func_800187E8")]
    pub fn force(
        &mut self,
        channel: usize,
        start_intensity: f32,
        end_intensity: f32,
        duration: f32,
    ) {
        self.start(channel, start_intensity, end_intensity, duration, true);
    }

    /// Requests an effect of constant `intensity` for `duration` seconds.
    #[doc(alias = "func_80018820")]
    pub fn request_constant(&mut self, channel: usize, intensity: f32, duration: f32) {
        self.request(channel, intensity, intensity, duration);
    }

    /// [`Rumble::request`] with the arguments as the timed-callback queue
    /// passes them, in fixed point with 19 fractional bits.
    #[doc(alias = "func_800183D4")]
    pub fn request_fixed_point(
        &mut self,
        channel: usize,
        start_intensity: i32,
        end_intensity: i32,
        duration: i32,
    ) {
        let start_intensity = start_intensity as f32 / FIXED_POINT_ONE;
        let end_intensity = end_intensity as f32 / FIXED_POINT_ONE;
        let duration = duration as f32 / FIXED_POINT_ONE;
        self.request(channel, start_intensity, end_intensity, duration);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The key the game computes at start-up (R-1.8: the expected value of
    /// the supported ROM version).
    const GAME_KEY: u32 = 0xAD09_0010;

    fn state_with_key() -> InputState {
        InputState {
            stick_scale_key: GAME_KEY,
            ..InputState::default()
        }
    }

    #[test]
    fn game_key_gives_one_eightieth() {
        let state = state_with_key();
        // The scale is 0.0125 = 1/80 as an f32: one step above the dead zone.
        assert_eq!(state.normalise_stick_axis(8, 7, 59), 0.0125f32);
        assert_eq!(state.normalise_stick_axis(59, 7, 59), 0.0125f32 * 80.0);
        assert_eq!(state.normalise_stick_axis(-59, 7, 59), 0.0125f32 * -80.0);
        // Beyond the upper limit the axis stays at the limit.
        assert_eq!(state.normalise_stick_axis(127, 7, 59), 0.0125f32 * 80.0);
        assert_eq!(state.normalise_stick_axis(-128, 7, 61), 0.0125f32 * -80.0);
    }

    #[test]
    fn dead_zone_gives_zero() {
        let state = state_with_key();
        for stick in -7..=7 {
            assert_eq!(state.normalise_stick_axis(stick, 7, 59), 0.0);
        }
    }

    #[test]
    fn without_a_key_the_scale_comes_from_the_base() {
        let state = InputState::default();
        let scale = f32::from_bits(0xE955_CCDD);
        assert_eq!(state.normalise_stick_axis(59, 7, 59), scale * 80.0);
    }

    #[test]
    #[should_panic(expected = "divide by zero")]
    fn equal_dead_zone_and_upper_limit_divide_by_zero() {
        state_with_key().normalise_stick_axis(10, 7, 7);
    }

    fn numbered() -> InputState {
        let mut state = InputState::default();
        for (pad, holds) in state.hold_frames.iter_mut().enumerate() {
            for (index, frames) in holds.iter_mut().enumerate() {
                *frames = (pad * 100 + index) as i32;
            }
        }
        for (index, frames) in state.game_pad_hold_frames.iter_mut().enumerate() {
            *frames = 1000 + index as i32;
        }
        state
    }

    #[test]
    fn getters_pick_the_counters_of_their_buttons() {
        let state = numbered();
        assert_eq!(
            state.face_and_c_hold_frames(2),
            [200, 201, 202, 203, 204, 205]
        );
        assert_eq!(state.shoulder_hold_frames(1), [106, 107, 108]);
        assert_eq!(state.dpad_hold_frames(3), [309, 310, 311, 312]);
        assert_eq!(state.start_hold_frames(1), 113);
        assert_eq!(state.hold_frames(3, button::L), 307);
        assert_eq!(state.shoulder_button_hold_frames(2, 2), 208);
        assert_eq!(state.dpad_button_hold_frames(0, 3), 12);
        assert_eq!(state.game_pad_face_and_c_hold_frames()[5], 1005);
        assert_eq!(state.game_pad_shoulder_hold_frames(), [1006, 1007, 1008]);
        assert_eq!(state.game_pad_dpad_hold_frames(), [1009, 1010, 1011, 1012]);
    }

    #[test]
    fn start_hold_waits_for_the_first_update_and_a_working_controller() {
        let mut state = numbered();
        assert_eq!(state.start_hold_frames_when_ready(0), 0);
        state.pads_updated = true;
        assert_eq!(state.start_hold_frames_when_ready(0), 1013);
        assert_eq!(state.start_hold_frames_when_ready(2), 213);
        state.controller_error = 8;
        assert_eq!(state.start_hold_frames_when_ready(0), 0);
        assert_eq!(state.start_hold_frames_when_ready(2), 0);
        assert_eq!(state.controller_error(), 8);
    }

    #[test]
    fn reset_clears_the_pads_but_not_the_game_pad_counters() {
        let mut state = numbered();
        state.pads[1].pressed = 0x8000;
        state.pads[1].stick = [0.5, -0.5];
        state.combo_frames[2] = [3, 4];
        state.set_z_hold_frames(1, 77);
        assert_eq!(state.hold_frames(1, button::Z), 77);
        state.reset_pads();
        assert_eq!(state.pads, [PadState::default(); PAD_COUNT]);
        assert_eq!(state.combo_hold_frames(2, 1), 0);
        assert_eq!(state.hold_frames, [[0; BUTTON_COUNT]; PAD_COUNT]);
        assert_eq!(state.game_pad_hold_frames[0], 1000);
    }

    #[test]
    fn masks_select_the_requested_buttons() {
        let mut state = InputState::default();
        state.pads[2].current = 0xF0F0;
        state.pads[2].pressed = 0x00F0;
        assert_eq!(state.held_buttons(2, 0xFF00), 0xF000);
        assert_eq!(state.pressed_buttons(2, 0xFF00), 0);
        assert_eq!(state.pressed_buttons(2, 0x0030), 0x0030);
        assert_eq!(state.stick(2), [0.0, 0.0]);
        assert!(!state.pad_responding(2));
        assert_eq!(*state.game_pad(), PadData::default());
    }

    fn rumble() -> Rumble {
        let mut rumble = Rumble::new(0.1);
        rumble.channels[0].pak_present = true;
        rumble
    }

    #[test]
    fn a_request_starts_an_effect_on_a_channel_with_a_pak() {
        let mut rumble = rumble();
        rumble.request(0, 0.5, 0.25, 2.0);
        let channel = rumble.channels[0];
        assert_eq!(
            (
                channel.start_intensity,
                channel.end_intensity,
                channel.duration
            ),
            (0.5, 0.25, 2.0)
        );
        assert_eq!(channel.elapsed, 0.0);
        // No pak: nothing happens.
        rumble.request(1, 0.5, 0.25, 2.0);
        assert_eq!(rumble.channels[1], RumbleChannel::default());
    }

    #[test]
    fn a_zero_duration_is_ignored() {
        let mut rumble = rumble();
        rumble.request_constant(0, 1.0, 0.0);
        assert_eq!(rumble.channels[0].duration, 0.0);
        assert_eq!(rumble.channels[0].start_intensity, 0.0);
    }

    #[test]
    fn a_weaker_request_does_not_replace_a_running_effect() {
        let mut rumble = rumble();
        rumble.request_constant(0, 1.0, 5.0);
        rumble.channels[0].elapsed = 1.0;
        rumble.request_constant(0, 0.5, 3.0);
        assert_eq!(rumble.channels[0].duration, 5.0);
        assert_eq!(rumble.channels[0].elapsed, 1.0);
        // An equal one replaces it.
        rumble.request_constant(0, 1.0, 3.0);
        assert_eq!(rumble.channels[0].duration, 3.0);
        assert_eq!(rumble.channels[0].elapsed, 0.0);
        // A forced one replaces it too.
        rumble.force(0, 0.25, 0.25, 1.0);
        assert_eq!(rumble.channels[0].duration, 1.0);
        assert_eq!(rumble.channels[0].start_intensity, 0.25);
    }

    #[test]
    fn an_effect_that_is_nearly_over_is_replaced() {
        let mut rumble = rumble();
        rumble.request_constant(0, 3.0, 5.0);
        rumble.channels[0].elapsed = 4.95;
        rumble.request_constant(0, 0.5, 2.0);
        assert_eq!(rumble.channels[0].duration, 2.0);
    }

    #[test]
    fn fixed_point_arguments_are_scaled_by_two_to_the_nineteen() {
        let mut rumble = rumble();
        rumble.request_fixed_point(0, 524_288, 262_144, 1_048_576);
        let channel = rumble.channels[0];
        assert_eq!(
            (
                channel.start_intensity,
                channel.end_intensity,
                channel.duration
            ),
            (1.0, 0.5, 2.0)
        );
    }
}
