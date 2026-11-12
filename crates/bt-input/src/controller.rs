//! Controller state and rumble: the button hold counters of the four pads,
//! the stick normalisation, the getters of the pad state, and the rumble
//! request logic.
//!
//! Accounts for all 44 functions that the mapping assigns to this module, from
//! two translation units of the original: 37 are ported (36 of them compared
//! against the original in the MIPS runner, one checked by unit tests only),
//! and 7 are OS glue that the platform replaces.
//!
//! - `core1/1E2D890.c`, the controller manager: 29 functions. The per-frame
//!   update (`func_8001608C`), the stick normalisation (`func_80015D60`) and
//!   the stick direction (`func_80016A74`), the getters of the hold counters
//!   and of the pad state (`func_80015E80` to `func_80016068`, `func_800167F4`,
//!   `func_80016800`, `func_800169A8`, `func_80016B30` to `func_80016BBC`), the
//!   two writers of the counters (`func_80016864`, `func_8001690C`), and the
//!   two pieces of pad glue that game code reaches: the read of the pads
//!   (`func_800165F0`, here [`InputState::read_pads`]) and the pad count
//!   (`func_80016BDC`, here [`polled_pad_count`]).
//! - `core1/1E2F380.c`, the rumble part of that TU: 15 functions. The
//!   requests (`func_800183D4`, `func_80018704`, `func_800187B4`,
//!   `func_800187E8`, `func_80018820`), the effect clock (`func_80018444`), the
//!   two envelopes (`func_80018854`, `func_800189A8`), and the motor control:
//!   start and stop (`func_80017FC0`, `func_80018028`), the motor thread's
//!   decision (`func_8001817C`, here [`Rumble::motor_tick`]) and stop-all
//!   (`func_80018634`). The music part of the TU belongs to `bt_audio::music`.
//!
//! The seven functions that are not ported are listed under "Not ported"
//! below.
//!
//! # Platform interface
//!
//! The pads and the rumble motors are hardware, and `bt_input` does not touch
//! them (ARCHITECTURE D-19, R-3.3). The interface has two directions:
//!
//! - **Pads in.** Once per frame `bt_platform` reads the pads and passes the
//!   readings to [`InputState::read_pads`], which stores them where the
//!   original's joy thread (`func_800165F0`, `osContGetReadData`) stores
//!   them: a pad that answered updates its buttons and stick, a pad that did
//!   not updates only its error byte. The per-frame update
//!   ([`InputState::update`], `func_8001608C`) then works on the stored
//!   readings. Everything after the read stays here: the hold counters, the
//!   edges, the stick normalisation and [`InputState`] as a whole.
//!   [`polled_pad_count`] gives the platform the number of pads to read.
//! - **Rumble out.** [`Rumble`] decides when a motor runs: the requests, the
//!   replacement of a running effect, the envelopes and the on-off pattern of
//!   the motor. Where the original switches a motor through
//!   `__osMotorAccess` under the SI lock on its motor thread, the port returns
//!   a [`MotorCommand`] per channel, which `bt_platform` carries out. The
//!   platform also finds the rumble paks and reports back whether a motor
//!   answers: it sets [`RumbleChannel::pak_present`] and
//!   [`RumbleChannel::motor_ready`].
//! - **Session in.** The per-frame update asks the session two things about
//!   the special sequences (the Jiggywiggy challenge and the attract demo); the
//!   session implements [`DemoSession`] for it. `bt_input` may not call
//!   upwards (R-3.2), so the two calls of the original (`func_800A9CAC`,
//!   `func_800A9CDC` in `core2/1E831D0.c`) are the two methods of a trait.
//!
//! # Order within a frame
//!
//! In the original the parts run on three threads. The joy thread stores the
//! readings when the scheduler's controller event arrives (`func_800165F0`,
//! here [`InputState::read_pads`]). The main loop (`core1/1E29B60.c`) runs
//! [`InputState::update`] and then [`Rumble::advance_elapsed`] once per
//! frame; two other places call the update too (`core2/1E80A70.c` in one game
//! mode, `core2/1E831D0.c`). The rumble envelopes are calls on the timed queue
//! of `bt_core::time`, which the frame runs, and the motor thread runs
//! [`Rumble::motor_tick`] once per retrace. In the port the platform reads
//! the pads and calls `read_pads` before the update. The module that owns
//! this order is the main loop of `bt_game`, decided when it is ported in
//! wave 4 (author, 2026-11-09).
//!
//! # Not ported
//!
//! Seven functions are pure OS glue that the platform replaces (ARCHITECTURE
//! §5, porting guide §6.6). No game code calls them, so no function of
//! `bt_input` keeps their names:
//!
//! - the joy thread: its loop (`func_8001662C`), its entry (`func_800166DC`)
//!   and the start-up that creates it and runs `osContInit`
//!   (`func_80016734`), and `func_80016810`, which the scheduler calls on its
//!   controller timer event (`core1/1E2B840.c`, under the macro name
//!   `pfsManager_getStartReadData`) to start the next pad read
//!   (`osContStartReadData`) when the SI lock is free. The platform reads the
//!   pads once per frame and calls [`InputState::read_pads`];
//! - the motor start-up and recovery: `func_800184E8` (`osPfsInit` and
//!   `osMotorInit` of the four ports, and the motor thread), `func_80018090`
//!   (retry the motor start-up of a port that has a pak but no working
//!   motor, every 60th tick) and `func_80018108` (look for a pak in a port
//!   whose controller answers, one port every 16th tick). They find paks and
//!   start motors; the platform does that and sets
//!   [`RumbleChannel::pak_present`] and [`RumbleChannel::motor_ready`].
//!
//! The SI lock that the glue takes (`func_80016934` and its helpers) belongs
//! to `bt_platform::os`.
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
//! | `D_80079B40` | `raw_pads` | Per pad: the last readings, which a demo overwrites for pad 0 |
//! | `D_80079B58` | `game_pad` | The real pad 0, copied before a demo replaces its input |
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
//! | `D_8007B2D0[n]` +4 | `channels[n].motor_ready` |
//! | `D_8007B2D0[n]` +8 | `channels[n].motor_on` |
//! | `D_8007B2D0[n]` +0xC | `channels[n].duration` |
//! | `D_8007B2D0[n]` +0x10 | `channels[n].elapsed` |
//! | `D_8007B2D0[n]` +0x14 | `channels[n].start_intensity` |
//! | `D_8007B2D0[n]` +0x18 | `channels[n].end_intensity` |
//! | `D_8007B4E0` (a `static` of `func_8001817C`) | `motor_ticks` |
//! | `D_80041730` | `replace_threshold` |
//!
//! The pak handle of a channel (+0x1C, the `OSPfs` that libultra fills) is
//! platform state and has no field here.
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
//!   always answer for the real pad 0 (`game_pad`, see below). They have no
//!   such parameter here. `func_80015ECC` is declared `int` and has no
//!   `return`; its callers ignore the value, so the method returns the six
//!   counters it copies.
//! - **Getters return arrays.** The `out` pointers of the original become
//!   returned arrays of the same length.
//! - **Flags as `bool`.** `D_80079D69` and `D_80079D6C` are only tested, and
//!   only ever written as 0 or 1 by the update.
//! - **The real pad and the demo's pad.** The update copies pad 0 into
//!   `D_80079B58` ([`InputState::game_pad`]) *before* the demo's record
//!   replaces the buttons and the stick of `D_80079B40[0]`
//!   ([`InputState::raw_pads`]). So `game_pad` and its counters
//!   (`game_pad_hold_frames`, the second combo counter) follow the real
//!   controller, while pad 0 of `pads`, `hold_frames` and the first combo
//!   counter follow the demo while one plays. The earlier text of this
//!   module and of the type catalogue called `game_pad` "pad 0 after demo
//!   playback", which is the opposite; the update shows it (and the
//!   callers fit: the attract demo ends on a real START press,
//!   `func_80015FA0`). The getters and their ports were right, only the
//!   description was wrong.
//! - **The stored readings.** The joy thread (`func_800165F0`) calls
//!   `osContGetReadData`, which copies buttons and stick of a pad only if
//!   its error byte is zero, and always copies the error byte. A pad that
//!   did not answer therefore keeps its last buttons and stick (the demo's,
//!   for pad 0). [`InputState::read_pads`] does the same. The whole read is
//!   skipped while `D_80079B90[0].errno` ([`InputState::controller_error`])
//!   is not zero, so with no controller in port 1 no pad is read at all and
//!   all four keep zero buttons and a zero error byte, which the update turns
//!   into "answering". The readings are stored when the platform has them,
//!   not at an SI event as in the original; the update sees the same data.
//! - **Anti-tamper kill switch dropped (D-21).** The joy thread's entry
//!   (`func_800166DC`) probes the EEPROM and, if it is smaller than 16 Kbit,
//!   sets the error byte of controller 0 to 8, which makes `func_800165F0`
//!   never read a pad. The check no longer runs during play: the port has no
//!   such penalty. `controller_error` is whatever the platform reports for
//!   port 1. With the supported ROM every game has the 16 Kbit EEPROM, so the
//!   check passes (DEVIATIONS §3).
//! - **Thread priority.** The update sets the joy thread's priority to 0, the
//!   lowest, around its work (`osGetThreadPri`, `osSetThreadPri`), so that the
//!   joy thread cannot run and store a reading half way through. The port has
//!   no joy thread; the call pair is dropped.
//! - **A random draw per frame.** The update calls `func_800DC0C0` once per
//!   frame and discards the number. That advances the primary random stream,
//!   which later draws depend on (R-4.7), so [`InputState::update`] draws
//!   one number from the [`Rng`] passed to it at the same point.
//! - **The special-sequence queries.** `func_800A9CAC` (a special sequence
//!   is active) and `func_800A9CDC` (set the byte that tells the session the
//!   demo's input is used up) are in `core2/1E831D0.c`, which belongs to
//!   `bt_game::session` and is above this crate. They are the methods of
//!   [`DemoSession`]; the oracle test stubs them.
//! - **The pad count.** `func_80016BDC` calls `osContSetCh(channel)`, whose
//!   argument is a `u8` and which clamps to four. [`polled_pad_count`] returns
//!   the `u8` the original passes; the platform clamps as libultra does. The
//!   original has no `return` (a K&R `int`), and the callers ignore the value.
//! - **The stick direction.** The `magnitude_out` pointer of `func_80016A74`
//!   may be NULL (the baddie code passes 0); [`InputState::stick_direction`]
//!   returns the magnitude with the angle, and a caller that does not want it
//!   drops it. A stick in the middle has no angle (`None`), where the
//!   original returns -1. The angle is converted with `truncate_to_i32`,
//!   which panics where the console stops (R-4.5b); it is between 0 and 360,
//!   so it cannot be reached. `sqrtf` is `f32::sqrt`: both are IEEE square
//!   roots.
//! - **Rumble effect clock.** `func_80018444` reads the frame time through
//!   `func_800D8FF8`; [`Rumble::advance_elapsed`] takes the [`FrameTime`].
//! - **Envelopes and the timed queue.** The two envelopes put calls into the
//!   queue of timed calls (`func_800C9EAC`, [`TimedQueue::schedule`] with
//!   [`TimedCall::FourArgs`]) whose callback is the fixed-point request
//!   (`func_800183D4`). In Rust the callback is
//!   [`run_scheduled_request`], generic over a context that owns the
//!   [`Rumble`] ([`HasRumble`]); the envelopes take a [`RequestQueue`] by
//!   `&mut`, which [`TimedQueue`] is for such a context. The
//!   original's point list is a pointer and a count (`s16`); here it is a
//!   slice, so a count below 2 and a point list shorter than the count do
//!   not exist. The conversions to fixed point are `truncate_to_i32`, which
//!   panics where the console stops: for values beyond about 4096
//!   (2^31 / 2^19), which the callers do not pass. A trap in the middle
//!   leaves the calls already queued in the queue, as in the original.
//! - **The motor decision.** The motor thread's loop (`func_8001817C`) waits
//!   for a video retrace event, then, per channel with a pak, decides whether
//!   the motor is on in this tick and starts or stops it when that changes.
//!   [`Rumble::motor_tick`] is that decision, for one tick, and returns the
//!   commands; the waiting, the periodic pak search (every 16th tick, one
//!   port) and the retry of the motor start-up (every 60th tick) are the
//!   platform's (`func_80018108`, `func_80018090`). The decision is the
//!   duty cycle of the motor: from the intensity `i` of the running effect it
//!   takes the period `(1 - i) * 8 + 1` ticks (truncated); an intensity above
//!   0.875 is always on, an intensity of 0 is on every 9th tick. Nothing is changed
//!   while a special sequence is active (`func_800A9CAC`), but the on-off flag
//!   still follows the decision, as in the original; the motor then stays as
//!   it was until the flag changes again. Start and stop are only commands
//!   for a channel whose motor answers ([`RumbleChannel::motor_ready`]).
//! - **Motor commands.** `func_80017FC0` and `func_80018028` turn a motor on
//!   and off through `__osMotorAccess` under the SI lock and note whether the
//!   access worked; [`Rumble::start_motor`] and [`Rumble::stop_motor`]
//!   give the command (nothing for a channel whose motor does not answer),
//!   and the platform reports a failed access by clearing `motor_ready`.
//!   `func_80018634` (stop all, on pause and on the scheduler's pre-NMI
//!   event) restarts the motor of each channel that has one and stops it
//!   three times; [`Rumble::stop_all`] gives a stop command per such
//!   channel and leaves `motor_on` alone, as the original does, so the
//!   tick starts the motor again only when the effect's pattern changes.
//! - **Not compared by the oracle.** The motor thread cannot be called: it is
//!   an endless loop on a message queue. [`Rumble::motor_tick`] is checked by
//!   unit tests against the decision as read from the C (category A in the
//!   report). The functions it uses to give the commands
//!   ([`Rumble::start_motor`], [`Rumble::stop_motor`]) are compared.
//! - **Integer arithmetic.** The stick normalisation wraps like the 32-bit
//!   arithmetic of the original (R-4.5) and divides with Rust's `/`, which
//!   panics for a zero divisor and `MIN / -1` where the original stops on its
//!   `break` check.
//! - **Functions without a caller.** `func_80016038`, `func_8001690C`,
//!   `func_80016B78` and `func_80016B9C` have no caller in the game. They are
//!   ported and verified like the others, and their doc comments say so
//!   (porting guide §6.6).

use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::trig::atan2_degrees_with_hypot;
use bt_core::time::{FrameTime, TimedCall, TimedQueue};

use crate::playback::DemoPlayback;

/// Number of controller ports, and of rumble channels.
pub const PAD_COUNT: usize = 4;

/// Number of buttons that have a hold counter.
pub const BUTTON_COUNT: usize = 14;

/// The frames a pad's 14 buttons have been held, indexed by
/// [`Button::index`].
pub type HoldFrames = [i32; BUTTON_COUNT];

/// The buttons that have a hold counter, in the order of the original's
/// counters (not the order of the bits in the button mask).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    A,
    B,
    CLeft,
    CDown,
    CUp,
    CRight,
    Z,
    L,
    R,
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
    Start,
}

impl Button {
    /// Every button, in the order of [`Button::index`].
    pub const ALL: [Button; BUTTON_COUNT] = [
        Button::A,
        Button::B,
        Button::CLeft,
        Button::CDown,
        Button::CUp,
        Button::CRight,
        Button::Z,
        Button::L,
        Button::R,
        Button::DPadUp,
        Button::DPadDown,
        Button::DPadLeft,
        Button::DPadRight,
        Button::Start,
    ];

    /// The position of the button's counter in [`HoldFrames`].
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The button's bit in a pad's button mask (libultra's `CONT_*` bits).
    pub const fn mask(self) -> u16 {
        match self {
            Button::A => 0x8000,
            Button::B => 0x4000,
            Button::CLeft => 0x0002,
            Button::CDown => 0x0004,
            Button::CUp => 0x0008,
            Button::CRight => 0x0001,
            Button::Z => 0x2000,
            Button::L => 0x0020,
            Button::R => 0x0010,
            Button::DPadUp => 0x0800,
            Button::DPadDown => 0x0400,
            Button::DPadLeft => 0x0200,
            Button::DPadRight => 0x0100,
            Button::Start => 0x1000,
        }
    }
}

/// The buttons of [`InputState::face_and_c_hold_frames`].
const FACE_AND_C: [Button; 6] = [
    Button::A,
    Button::B,
    Button::CLeft,
    Button::CDown,
    Button::CUp,
    Button::CRight,
];

/// The buttons of [`InputState::shoulder_hold_frames`].
const SHOULDERS: [Button; 3] = [Button::Z, Button::L, Button::R];

/// The buttons of [`InputState::dpad_hold_frames`].
const DPAD: [Button; 4] = [
    Button::DPadUp,
    Button::DPadDown,
    Button::DPadLeft,
    Button::DPadRight,
];

/// The value the stick scale is derived from: `STICK_SCALE_BASE` minus the
/// key.
const STICK_SCALE_BASE: u32 = 0xE955_CCDD;

/// The stick is normalised to this many steps either side of the middle.
const STICK_STEPS: i32 = 0x50;

/// Fixed-point factor of the timed-callback queue: 2^19.
const FIXED_POINT_ONE: f32 = 524_288.0;

/// Raw stick values up to this distance from the middle count as zero.
const STICK_DEAD_ZONE: i32 = 7;

/// Raw stick values from this distance on count as full deflection on the x
/// axis (`0x3B`) and on the y axis (`0x3D`).
const STICK_X_UPPER: i32 = 0x3B;
const STICK_Y_UPPER: i32 = 0x3D;

/// The bit of a controller's error byte that says it did not answer
/// (`CONT_NO_RESPONSE_ERROR`).
const NO_RESPONSE_ERROR: u8 = 0x08;

/// What the per-frame update asks the session about the special sequences
/// (the Jiggywiggy challenge and the attract demo), whose input comes from a
/// recording. The session (`bt_game::session`) is above this crate and
/// implements it.
///
/// The methods stand for functions of `bt_game::session`, so they carry no
/// `#[doc(alias)]` (porting guide §5); each names its original in its doc.
pub trait DemoSession {
    /// Whether a special sequence is active, so that recorded input replaces
    /// pad 0 (the kind byte of the sequence state is not 0).
    ///
    /// The original's `func_800A9CAC` (`core2/1E831D0.c`).
    fn sequence_active(&self) -> bool;

    /// Tells the session that the recorded input has run out: sets the byte
    /// of the sequence state that the session reads to end the demo, if it
    /// is not set yet.
    ///
    /// The original's `func_800A9CDC` (`core2/1E831D0.c`).
    fn recorded_input_ended(&mut self);
}

/// What a rumble motor is told to do. The platform carries it out
/// (`__osMotorAccess` in the original) and, if the motor does not answer,
/// clears [`RumbleChannel::motor_ready`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorCommand {
    /// Turn the motor on.
    Start,
    /// Turn the motor off.
    Stop,
}

/// The pads the platform reads after the game asked for `channel` of them
/// (`func_80016BDC`, which calls `osContSetCh`).
///
/// The game narrows the polling to one or two pads on its menus and widens it
/// to four again. The value is what the original hands to `osContSetCh`, a
/// `u8`: the platform polls that many pads, at most [`PAD_COUNT`] (libultra's
/// own clamp), and passes only their readings to [`InputState::read_pads`].
/// The original has no `return` (a K&R `int`); its callers ignore the value.
#[doc(alias = "func_80016BDC")]
pub fn polled_pad_count(channel: i32) -> u8 {
    channel as u8
}

/// A game context that owns the [`Rumble`] state, so that the timed-call queue
/// can run the requests that the envelopes put in it.
pub trait HasRumble {
    /// The rumble state of the context.
    fn rumble_mut(&mut self) -> &mut Rumble;
}

/// Where the envelopes put their requests: the queue of timed calls
/// (`func_800C9EAC`). Each request is due `delay` seconds from now and is
/// the four words of [`run_scheduled_request`]. [`TimedQueue`] is one, for a
/// context that owns the [`Rumble`].
pub trait RequestQueue {
    /// Queues a request: `request` is the channel and the start intensity,
    /// the end intensity and the duration in fixed point, as the callback
    /// takes them.
    fn schedule_request(&mut self, delay: f32, request: [u32; 4]);
}

impl<C: HasRumble> RequestQueue for TimedQueue<C> {
    fn schedule_request(&mut self, delay: f32, request: [u32; 4]) {
        self.schedule(
            delay,
            TimedCall::FourArgs(run_scheduled_request::<C>, request),
        );
    }
}

/// The callback of the timed-call queue for a rumble request in fixed point
/// (`func_800183D4`, [`Rumble::request_fixed_point`]), in the form
/// [`TimedCall::FourArgs`] takes: the context and the four words that were
/// queued (channel, start intensity, end intensity and duration; the three
/// last are `i32` in fixed point). Not an original function of its own.
pub fn run_scheduled_request<C: HasRumble>(
    context: &mut C,
    channel: u32,
    start_intensity: u32,
    end_intensity: u32,
    duration: u32,
) {
    context.rumble_mut().request_fixed_point(
        channel as usize,
        start_intensity as i32,
        end_intensity as i32,
        duration as i32,
    );
}

/// A point of a rumble curve: a time and an intensity, both in the curve's
/// own units (the original's curves are arrays of `f32` pairs in the data of
/// an overlay).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RumblePoint {
    pub time: f32,
    pub intensity: f32,
}

/// The direction and size of a stick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StickDirection {
    /// The direction in degrees from 0 to 360 (about: 360 can occur), truncated
    /// to an integer; `None` when the stick is in the middle (the original
    /// returns -1).
    pub angle: Option<i32>,
    /// The distance from the middle, at most 1.
    pub magnitude: f32,
}

/// The fixed-point form of a rumble value for the timed-call queue: the
/// product with 2^19, truncated.
fn to_fixed_point(value: f32) -> i32 {
    truncate_to_i32(value * FIXED_POINT_ONE)
}

/// The four words of a queued rumble request: the channel, and the start
/// intensity, the end intensity and the duration in fixed point, converted
/// in that order (a conversion that panics leaves the later ones undone, as
/// on the console).
fn request_words(channel: usize, from: f32, to: f32, duration: f32) -> [u32; 4] {
    [
        channel as u32,
        to_fixed_point(from) as u32,
        to_fixed_point(to) as u32,
        to_fixed_point(duration) as u32,
    ]
}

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
    /// The last readings of the four pads (`D_80079B40`, libultra's
    /// `OSContPad` array): what [`InputState::read_pads`] stores and the demo
    /// playback overwrites for pad 0. [`InputState::update`] works on them.
    pub raw_pads: [PadData; PAD_COUNT],
    pub pads: [PadState; PAD_COUNT],
    pub hold_frames: [HoldFrames; PAD_COUNT],
    /// Frames of the L+R+B combo: `[0]` from the pad's readings (the demo's
    /// for pad 0 while one plays), `[1]` from the real pad (only pad 0 has
    /// one).
    pub combo_frames: [[i32; 2]; PAD_COUNT],
    /// The real pad 0: the readings of pad 0 as they were before a demo
    /// replaced them in [`InputState::raw_pads`] (`D_80079B58`).
    pub game_pad: PadData,
    /// The hold counters of [`InputState::game_pad`], the real pad 0.
    pub game_pad_hold_frames: HoldFrames,
    /// Per pad: the controller answered its last read.
    pub pad_responding: [bool; PAD_COUNT],
    /// The pads have been updated at least once.
    pub pads_updated: bool,
    /// Error byte of controller 0 (non-zero: it does not answer).
    pub controller_error: u8,
}

/// Counts one more frame for each button of `buttons` that is down in
/// `holds`, and sets the others to 0.
fn count_hold_frames(holds: &mut HoldFrames, buttons: u16) {
    for (frames, button) in holds.iter_mut().zip(Button::ALL) {
        *frames = if buttons & button.mask() != 0 {
            frames.wrapping_add(1)
        } else {
            0
        };
    }
}

/// The counters of `buttons` in `holds`, in the order given.
fn counters<const N: usize>(holds: &HoldFrames, buttons: [Button; N]) -> [i32; N] {
    buttons.map(|button| holds[button.index()])
}

/// One frame of an L+R+B combo counter: `None` while L and R are not both
/// down, else `frames` one frame on if B is down too, or 0 if it is not.
fn combo_step(buttons: u16, frames: i32) -> Option<i32> {
    let shoulders = Button::L.mask() | Button::R.mask();
    if buttons & shoulders != shoulders {
        return None;
    }
    Some(if buttons & Button::B.mask() != 0 {
        frames.wrapping_add(1)
    } else {
        0
    })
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

    /// Stores the readings of the pads that the platform polled, as libultra's
    /// `osContGetReadData` does for the joy thread (`func_800165F0`): per pad
    /// its error byte, and, if that is zero, its buttons and stick. A pad that
    /// did not answer keeps its last buttons and stick. Nothing is read while
    /// the error byte of controller 0 ([`InputState::controller_error`]) is
    /// not zero. `readings` holds the polled pads from pad 0 on (see
    /// [`polled_pad_count`]); the other pads keep what they have.
    #[doc(alias = "func_800165F0")]
    pub fn read_pads(&mut self, readings: &[PadData]) {
        if self.controller_error != 0 {
            return;
        }
        for (pad, reading) in self.raw_pads.iter_mut().zip(readings) {
            pad.error = reading.error;
            if reading.error == 0 {
                pad.buttons = reading.buttons;
                pad.stick_x = reading.stick_x;
                pad.stick_y = reading.stick_y;
            }
        }
    }

    /// The per-frame update: takes the stored readings of the four pads and
    /// brings the hold counters, the combo counters, the pressed and
    /// released masks and the normalised sticks up to date.
    ///
    /// In this order, as the original does it: pad 0 is copied to
    /// [`InputState::game_pad`]; if a special sequence is active, the demo
    /// playback replaces the buttons and stick of pad 0 in
    /// [`InputState::raw_pads`], and the frame time takes the retraces of the
    /// recorded frame (or, when the records have run out, the session is told);
    /// one number is drawn from the primary random stream and dropped; then
    /// per pad: whether it answered, the combo counters (L and R held, and B
    /// counted), the 14 hold counters, and for pad 0 the same two for the real
    /// pad; the masks (`current` becomes `previous`, the new `current` comes
    /// from the readings, `pressed` is the buttons that went down and
    /// `released` those that went up); and the two stick axes (dead zone 7,
    /// full deflection at 59 on x and 61 on y). Finally the pads count as
    /// updated.
    ///
    /// The counters wrap at 2^31 frames (more than two years), as the
    /// original's do.
    #[doc(alias = "func_8001608C")]
    pub fn update(
        &mut self,
        demo: &mut DemoPlayback,
        session: &mut impl DemoSession,
        frame_time: &mut FrameTime,
        rng: &mut Rng,
    ) {
        let real = self.raw_pads[0];
        self.game_pad.stick_x = real.stick_x;
        self.game_pad.stick_y = real.stick_y;
        self.game_pad.buttons = real.buttons;

        if session.sequence_active() {
            let step = demo.next_input(&mut self.raw_pads[0]);
            if step.has_more {
                frame_time.update(i32::from(step.frame_retraces));
            } else {
                session.recorded_input_ended();
            }
        }
        rng.next_unit();

        for pad in 0..PAD_COUNT {
            let reading = self.raw_pads[pad];
            self.pad_responding[pad] = reading.error & NO_RESPONSE_ERROR == 0;

            match combo_step(reading.buttons, self.combo_frames[pad][0]) {
                Some(frames) => self.combo_frames[pad][0] = frames,
                // Without L and R both down, the pad's readings clear both counters.
                None => self.combo_frames[pad] = [0; 2],
            }
            count_hold_frames(&mut self.hold_frames[pad], reading.buttons);

            if pad == 0 {
                let buttons = self.game_pad.buttons;
                count_hold_frames(&mut self.game_pad_hold_frames, buttons);
                // Without L and R both down, the real pad leaves its counter as it is.
                if let Some(frames) = combo_step(buttons, self.combo_frames[pad][1]) {
                    self.combo_frames[pad][1] = frames;
                }
            }

            let stick = [
                self.normalise_stick_axis(
                    i32::from(reading.stick_x),
                    STICK_DEAD_ZONE,
                    STICK_X_UPPER,
                ),
                self.normalise_stick_axis(
                    i32::from(reading.stick_y),
                    STICK_DEAD_ZONE,
                    STICK_Y_UPPER,
                ),
            ];
            let state = &mut self.pads[pad];
            state.previous = state.current;
            state.current = reading.buttons;
            state.pressed = state.current & !state.previous;
            state.released = state.previous & !state.current;
            state.stick = stick;
        }
        self.pads_updated = true;
    }

    /// The direction and size of the stick of a pad: the angle in degrees
    /// (0 to the right, 90 up), or `None` while the stick is exactly in the
    /// middle, and the distance from the middle, at most 1.
    ///
    /// # Panics
    ///
    /// As [`atan2_degrees_with_hypot`], whose table lookup the console stops on
    /// if the stick is outside -1..1 by enough to leave the table (the
    /// normalised stick never is, with the game's key).
    #[doc(alias = "func_80016A74")]
    pub fn stick_direction(&self, pad: usize) -> StickDirection {
        let [x, y] = self.stick(pad);
        let magnitude = (x * x + y * y).sqrt();
        let angle =
            (magnitude != 0.0).then(|| truncate_to_i32(atan2_degrees_with_hypot(y, x, magnitude)));
        StickDirection {
            angle,
            magnitude: if magnitude > 1.0 { 1.0 } else { magnitude },
        }
    }

    /// Hold frames of A, B and the four C buttons of a pad, in the order of
    /// [`Button`].
    #[doc(alias = "func_80015E80")]
    pub fn face_and_c_hold_frames(&self, pad: usize) -> [i32; 6] {
        counters(&self.hold_frames[pad], FACE_AND_C)
    }

    /// [`InputState::face_and_c_hold_frames`] for the real pad 0.
    #[doc(alias = "func_80015ECC")]
    pub fn game_pad_face_and_c_hold_frames(&self) -> [i32; 6] {
        counters(&self.game_pad_hold_frames, FACE_AND_C)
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
        counters(&self.hold_frames[pad], SHOULDERS)
    }

    /// [`InputState::shoulder_hold_frames`] for the real pad 0.
    #[doc(alias = "func_80015F5C")]
    pub fn game_pad_shoulder_hold_frames(&self) -> [i32; 3] {
        counters(&self.game_pad_hold_frames, SHOULDERS)
    }

    /// Frames the start button of a pad has been held.
    #[doc(alias = "func_80015F84")]
    pub fn start_hold_frames(&self, pad: usize) -> i32 {
        self.hold_frames[pad][Button::Start.index()]
    }

    /// Frames the start button has been held, or 0 while the pads have never
    /// been updated or controller 0 reports an error. Pad 0 is read from the
    /// real pad ([`InputState::game_pad`]), not from the demo's input.
    #[doc(alias = "func_80015FA0")]
    pub fn start_hold_frames_when_ready(&self, pad: usize) -> i32 {
        if !self.pads_updated || self.controller_error != 0 {
            return 0;
        }
        if pad != 0 {
            self.hold_frames[pad][Button::Start.index()]
        } else {
            self.game_pad_hold_frames[Button::Start.index()]
        }
    }

    /// Hold frames of the four D-pad directions of a pad (up, down, left,
    /// right).
    #[doc(alias = "func_80015FFC")]
    pub fn dpad_hold_frames(&self, pad: usize) -> [i32; 4] {
        counters(&self.hold_frames[pad], DPAD)
    }

    /// [`InputState::dpad_hold_frames`] for the real pad 0.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80016038")]
    pub fn game_pad_dpad_hold_frames(&self) -> [i32; 4] {
        counters(&self.game_pad_hold_frames, DPAD)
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
        self.hold_frames[pad][Button::Z.index()] = frames;
    }

    /// The real pad 0, before a demo replaces its input (see the field
    /// [`InputState::game_pad`]).
    #[doc(alias = "func_800169A8")]
    pub fn game_pad(&self) -> &PadData {
        &self.game_pad
    }

    /// Frames a button of a pad has been held. The original takes the
    /// counter's index and would read the next pad's counters past 13; the
    /// game passes constant buttons (A, B and C-down).
    #[doc(alias = "func_80016B30")]
    pub fn hold_frames(&self, pad: usize, button: Button) -> i32 {
        self.hold_frames[pad][button.index()]
    }

    /// Frames a shoulder button of a pad has been held: 0 for Z, 1 for L, 2
    /// for R. A larger index runs on into the D-pad counters, as in the
    /// original, and panics past the end of the pad's counters.
    #[doc(alias = "func_80016B54")]
    pub fn shoulder_button_hold_frames(&self, pad: usize, shoulder: usize) -> i32 {
        self.hold_frames[pad][Button::Z.index() + shoulder]
    }

    /// Frames a D-pad direction of a pad has been held: 0 for up, 1 for down,
    /// 2 for left, 3 for right. A larger index runs on into the start counter,
    /// as in the original, and panics past the end of the pad's counters.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80016B78")]
    pub fn dpad_button_hold_frames(&self, pad: usize, direction: usize) -> i32 {
        self.hold_frames[pad][Button::DPadUp.index() + direction]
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
    /// A rumble pak was found in the port. The platform finds the paks and
    /// sets this (`func_800184E8`, `func_80018108`).
    pub pak_present: bool,
    /// The pak's motor answers: the platform started it successfully
    /// (`osMotorInit`) and its last switch worked (`__osMotorAccess`). The
    /// platform sets and clears it; start and stop commands are only given
    /// while it is set.
    pub motor_ready: bool,
    /// The motor is meant to be running in this tick: the result of the
    /// on-off pattern of the running effect ([`Rumble::motor_tick`]).
    pub motor_on: bool,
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
    /// The ticks of the motor decision so far (the `static` counter of
    /// `func_8001817C`, at `D_8007B4E0`); it sets the rhythm of the on-off
    /// pattern.
    pub motor_ticks: i32,
}

impl Rumble {
    /// A rumble state with no pak and no running effect, as the BSS starts.
    pub fn new(replace_threshold: f32) -> Rumble {
        Rumble {
            channels: [RumbleChannel::default(); PAD_COUNT],
            replace_threshold,
            motor_ticks: 0,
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

    /// Moves the clock of every running effect on by the frame time, up to
    /// the effect's duration. A channel without a pak has no effect.
    #[doc(alias = "func_80018444")]
    pub fn advance_elapsed(&mut self, frame_time: &FrameTime) {
        let delta = frame_time.delta();
        for channel in self.channels.iter_mut().filter(|c| c.pak_present) {
            let next = channel.elapsed + delta;
            channel.elapsed = if channel.duration < next {
                channel.duration
            } else {
                next
            };
        }
    }

    /// The command that turns the motor of a channel on: `None` for a channel
    /// whose motor does not answer.
    #[doc(alias = "func_80017FC0")]
    pub fn start_motor(&self, channel: usize) -> Option<MotorCommand> {
        self.channels[channel]
            .motor_ready
            .then_some(MotorCommand::Start)
    }

    /// The command that turns the motor of a channel off: `None` for a channel
    /// whose motor does not answer.
    #[doc(alias = "func_80018028")]
    pub fn stop_motor(&self, channel: usize) -> Option<MotorCommand> {
        self.channels[channel]
            .motor_ready
            .then_some(MotorCommand::Stop)
    }

    /// The commands that stop every motor that answers. The game gives it on
    /// pause, when it unloads a section, and on the scheduler's pre-NMI event.
    /// The original restarts each motor (`osMotorInit`) and stops it three
    /// times; the platform may do that for a [`MotorCommand::Stop`]. The
    /// `motor_on` flags are not changed.
    #[doc(alias = "func_80018634")]
    pub fn stop_all(&self) -> [Option<MotorCommand>; PAD_COUNT] {
        std::array::from_fn(|channel| self.stop_motor(channel))
    }

    /// One tick of the motor decision (the body of the motor thread's loop,
    /// `func_8001817C`; one tick per video retrace): for every channel with a
    /// pak, works out whether the motor is on in this tick, and gives the
    /// command if that changed. See the module documentation.
    ///
    /// The motor is off when no effect runs (`elapsed` equals `duration`).
    /// Otherwise the intensity `i` is the effect's start intensity fading
    /// linearly to its end intensity over its duration, and the pattern has a
    /// period of `(1 - i) * 8 + 1` ticks (truncated): it is on in the ticks
    /// that are a multiple of the period, always on for a period of 1 or
    /// less, and, for a period of 0, on if `i` is above 0. While
    /// `sequence_active` is set the flags change but no command is given.
    ///
    /// # Panics
    ///
    /// If the period is out of the `i32` range, infinite or NaN
    /// (`truncate_to_i32`): the console stops there. The callers give
    /// intensities of 0 to 3.
    #[doc(alias = "func_8001817C")]
    pub fn motor_tick(&mut self, sequence_active: bool) -> [Option<MotorCommand>; PAD_COUNT] {
        self.motor_ticks = self.motor_ticks.wrapping_add(1);
        let tick = self.motor_ticks;
        let mut commands = [None; PAD_COUNT];
        for (index, command) in commands.iter_mut().enumerate() {
            let channel = &mut self.channels[index];
            if !channel.pak_present {
                continue;
            }
            let was_on = channel.motor_on;
            channel.motor_on = if channel.elapsed != channel.duration {
                let intensity = remap_clamped(
                    channel.elapsed,
                    0.0,
                    channel.duration,
                    channel.start_intensity,
                    channel.end_intensity,
                );
                let period = truncate_to_i32((1.0 - intensity) * 8.0 + 1.0);
                if period < 2 {
                    period != 0 || 0.0 < intensity
                } else {
                    tick % period == 0
                }
            } else {
                false
            };
            if was_on != channel.motor_on && !sequence_active {
                *command = if channel.motor_on {
                    self.start_motor(index)
                } else {
                    self.stop_motor(index)
                };
            }
        }
        commands
    }

    /// Puts the four stages of an envelope into the queue of timed calls, for
    /// a channel with a pak: the intensity rises from 0 to `peak` over
    /// `attack` seconds, falls to `sustain_level` over `decay` seconds, holds
    /// that for `sustain` seconds, and falls to 0 over `release` seconds. Each
    /// stage is a request in fixed point ([`run_scheduled_request`]) due when
    /// the stage before it ends.
    ///
    /// The queue's clock restarts if the queue is empty ([`TimedQueue::schedule`]).
    ///
    /// # Panics
    ///
    /// If a value times 2^19 is out of the `i32` range, infinite or NaN
    /// (`truncate_to_i32`): the console stops there, with the stages before it
    /// already queued.
    #[doc(alias = "func_80018854")]
    #[allow(clippy::too_many_arguments)]
    pub fn schedule_envelope(
        &self,
        queue: &mut impl RequestQueue,
        channel: usize,
        peak: f32,
        sustain_level: f32,
        attack: f32,
        decay: f32,
        sustain: f32,
        release: f32,
    ) {
        if !self.channels[channel].pak_present {
            return;
        }
        let stages = [
            (0.0, 0.0, peak, attack),
            (attack, peak, sustain_level, decay),
            (attack + decay, sustain_level, sustain_level, sustain),
            (attack + decay + sustain, sustain_level, 0.0, release),
        ];
        for (delay, from, to, duration) in stages {
            queue.schedule_request(delay, request_words(channel, from, to, duration));
        }
    }

    /// Puts the stages of a rumble curve into the queue of timed calls, for a
    /// channel with a pak: one stage per pair of consecutive points, due at
    /// the first point's time and fading the intensity from the first
    /// point's to the second's over the time between them. Times are
    /// multiplied by `time_scale` and intensities by `intensity_scale`. A
    /// curve of fewer than two points queues nothing.
    ///
    /// # Panics
    ///
    /// As [`Rumble::schedule_envelope`].
    #[doc(alias = "func_800189A8")]
    pub fn schedule_curve(
        &self,
        queue: &mut impl RequestQueue,
        channel: usize,
        points: &[RumblePoint],
        time_scale: f32,
        intensity_scale: f32,
    ) {
        if !self.channels[channel].pak_present {
            return;
        }
        for pair in points.windows(2) {
            let start_time = pair[0].time * time_scale;
            let end_time = pair[1].time * time_scale;
            let start_intensity = pair[0].intensity * intensity_scale;
            let end_intensity = pair[1].intensity * intensity_scale;
            queue.schedule_request(
                start_time,
                request_words(
                    channel,
                    start_intensity,
                    end_intensity,
                    end_time - start_time,
                ),
            );
        }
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
    use crate::playback::InputRecord;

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
        assert_eq!(state.hold_frames(3, Button::L), 307);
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
        assert_eq!(state.hold_frames(1, Button::Z), 77);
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

    // ---- the readings and the per-frame update ----

    fn reading(buttons: u16, stick_x: i8, stick_y: i8) -> PadData {
        PadData {
            buttons,
            stick_x,
            stick_y,
            error: 0,
        }
    }

    /// A session with a fixed answer that notes the end of the recording.
    #[derive(Default)]
    struct FakeSession {
        active: bool,
        ended: u32,
    }

    impl DemoSession for FakeSession {
        fn sequence_active(&self) -> bool {
            self.active
        }

        fn recorded_input_ended(&mut self) {
            self.ended += 1;
        }
    }

    /// One update with no demo playing.
    fn update_plain(state: &mut InputState) {
        let mut demo = DemoPlayback::default();
        let mut session = FakeSession::default();
        state.update(
            &mut demo,
            &mut session,
            &mut FrameTime::new(),
            &mut Rng::new(),
        );
    }

    #[test]
    fn reading_the_pads_stores_what_libultra_stores() {
        let mut state = InputState::default();
        state.read_pads(&[
            reading(0x8000, 10, -10),
            PadData {
                error: 8,
                ..reading(0x4000, 5, 5)
            },
        ]);
        assert_eq!(state.raw_pads[0], reading(0x8000, 10, -10));
        // A pad that did not answer gets its error byte and nothing else.
        assert_eq!(state.raw_pads[1].error, 8);
        assert_eq!(state.raw_pads[1].buttons, 0);
        assert_eq!(state.raw_pads[1].stick_x, 0);
        // Pads past the polled ones keep what they have.
        assert_eq!(state.raw_pads[2], PadData::default());
        // A pad that answers again takes its buttons, and its error byte clears.
        state.read_pads(&[reading(0, 0, 0), reading(0x2000, 1, 2)]);
        assert_eq!(state.raw_pads[1], reading(0x2000, 1, 2));
        // A pad that stops answering keeps its last buttons and stick.
        state.read_pads(&[
            reading(0, 0, 0),
            PadData {
                error: 4,
                ..reading(0, 0, 0)
            },
        ]);
        assert_eq!(state.raw_pads[1].buttons, 0x2000);
        assert_eq!(state.raw_pads[1].stick_y, 2);
        assert_eq!(state.raw_pads[1].error, 4);
    }

    #[test]
    fn nothing_is_read_while_controller_zero_has_an_error() {
        let mut state = InputState {
            controller_error: 8,
            ..InputState::default()
        };
        state.read_pads(&[reading(0x8000, 1, 1)]);
        assert_eq!(state.raw_pads, [PadData::default(); PAD_COUNT]);
    }

    #[test]
    fn the_polled_pad_count_is_the_unsigned_byte() {
        assert_eq!(polled_pad_count(1), 1);
        assert_eq!(polled_pad_count(4), 4);
        assert_eq!(polled_pad_count(0x101), 1);
        assert_eq!(polled_pad_count(-1), 255);
    }

    #[test]
    fn the_update_counts_held_buttons_and_resets_released_ones() {
        let mut state = state_with_key();
        state.raw_pads[1] = reading(0x8000 | 0x0800 | 0x1000, 0, 0);
        update_plain(&mut state);
        update_plain(&mut state);
        assert_eq!(state.hold_frames(1, Button::A), 2);
        assert_eq!(state.hold_frames(1, Button::DPadUp), 2);
        assert_eq!(state.start_hold_frames(1), 2);
        assert_eq!(state.hold_frames(1, Button::B), 0);
        assert_eq!(state.hold_frames(0, Button::A), 0);
        state.raw_pads[1].buttons = 0x8000;
        update_plain(&mut state);
        assert_eq!(state.hold_frames(1, Button::A), 3);
        assert_eq!(state.hold_frames(1, Button::DPadUp), 0);
        // Every button has its own counter and mask.
        for button in Button::ALL {
            let mut state = InputState::default();
            state.raw_pads[3].buttons = button.mask();
            update_plain(&mut state);
            let mut expected = [0; BUTTON_COUNT];
            expected[button.index()] = 1;
            assert_eq!(state.hold_frames[3], expected, "{button:?}");
        }
        // The masks are the 14 bits of the controller's buttons.
        let all = Button::ALL
            .iter()
            .fold(0, |bits, button| bits | button.mask());
        assert_eq!(all, 0xFF3F);
    }

    #[test]
    fn the_update_tracks_edges_and_marks_the_pads_updated() {
        let mut state = InputState::default();
        assert!(!state.pads_updated);
        state.raw_pads[2].buttons = 0x8001;
        update_plain(&mut state);
        assert!(state.pads_updated);
        let pad = state.pads[2];
        assert_eq!(
            (pad.current, pad.previous, pad.pressed, pad.released),
            (0x8001, 0, 0x8001, 0)
        );
        state.raw_pads[2].buttons = 0x0001 | 0x4000;
        update_plain(&mut state);
        let pad = state.pads[2];
        assert_eq!(
            (pad.current, pad.previous, pad.pressed, pad.released),
            (0x4001, 0x8001, 0x4000, 0x8000)
        );
        assert_eq!(state.pressed_buttons(2, 0xFFFF), 0x4000);
        assert_eq!(state.held_buttons(2, 0x0001), 0x0001);
    }

    #[test]
    fn the_update_normalises_the_sticks_with_their_own_limits() {
        let mut state = state_with_key();
        state.raw_pads[0] = reading(0, 127, -128);
        update_plain(&mut state);
        let scale = f32::from_bits(0xE955_CCDD - GAME_KEY);
        assert_eq!(state.stick(0), [80.0 * scale, -80.0 * scale]);
        state.raw_pads[0] = reading(0, 7, -7);
        update_plain(&mut state);
        assert_eq!(state.stick(0), [0.0, 0.0]);
        // One step above the dead zone on each axis, the limits differ: x
        // reaches full deflection at 59, y at 61.
        state.raw_pads[0] = reading(0, 59, 59);
        update_plain(&mut state);
        assert_eq!(state.stick(0)[0], 80.0 * scale);
        assert!(state.stick(0)[1] < 80.0 * scale);
    }

    #[test]
    fn the_update_notes_which_pads_answer() {
        let mut state = InputState::default();
        state.raw_pads[1].error = 8;
        state.raw_pads[2].error = 4;
        update_plain(&mut state);
        assert_eq!(
            state.pad_responding,
            [true, false, true, true],
            "bit 8 means no answer"
        );
    }

    #[test]
    fn the_combo_counts_l_r_and_b_together() {
        let mut state = InputState::default();
        state.raw_pads[0].buttons = 0x0020 | 0x0010 | 0x4000;
        update_plain(&mut state);
        update_plain(&mut state);
        // Both counters of pad 0: the readings and the real pad are the same.
        assert_eq!(state.combo_hold_frames(0, 0), 2);
        assert_eq!(state.combo_hold_frames(0, 1), 2);
        // Without B the counter goes back to 0 while L and R stay down.
        state.raw_pads[0].buttons = 0x0020 | 0x0010;
        update_plain(&mut state);
        assert_eq!(state.combo_hold_frames(0, 0), 0);
        assert_eq!(state.combo_hold_frames(0, 1), 0);
        // Without L the counters are cleared; other pads have only the first.
        state.raw_pads[0].buttons = 0x0020 | 0x0010 | 0x4000;
        state.raw_pads[1].buttons = 0x0020 | 0x0010 | 0x4000;
        update_plain(&mut state);
        assert_eq!(state.combo_hold_frames(0, 0), 1);
        assert_eq!(state.combo_hold_frames(1, 0), 1);
        assert_eq!(state.combo_hold_frames(1, 1), 0);
        // The second counter follows the real pad, the first the demo's input:
        // the real pad holds L, R and B while the demo's record holds nothing.
        state.raw_pads[0].buttons = 0x0020 | 0x0010 | 0x4000;
        let mut demo = DemoPlayback {
            records: vec![InputRecord::default(); 3],
            ..DemoPlayback::default()
        };
        let mut session = FakeSession {
            active: true,
            ended: 0,
        };
        state.update(
            &mut demo,
            &mut session,
            &mut FrameTime::new(),
            &mut Rng::new(),
        );
        assert_eq!(state.combo_frames[0], [0, 1]);
    }

    #[test]
    fn the_counters_wrap_at_the_end_of_the_s32() {
        let mut state = InputState::default();
        state.raw_pads[0].buttons = 0x0020 | 0x0010 | 0x4000 | 0x8000;
        state.combo_frames[0] = [i32::MAX, i32::MAX];
        state.hold_frames[0][Button::A.index()] = i32::MAX;
        state.game_pad_hold_frames[Button::A.index()] = i32::MAX;
        update_plain(&mut state);
        assert_eq!(state.combo_frames[0], [i32::MIN, i32::MIN]);
        assert_eq!(state.hold_frames[0][Button::A.index()], i32::MIN);
        assert_eq!(state.game_pad_hold_frames[Button::A.index()], i32::MIN);
    }

    #[test]
    fn a_demo_replaces_pad_zero_but_not_the_real_pad() {
        let mut state = InputState::default();
        state.raw_pads[0] = reading(0x2000, 0, 0);
        let mut demo = DemoPlayback {
            records: vec![
                InputRecord {
                    stick_x: 30,
                    stick_y: -30,
                    buttons: 0x8000,
                    frame_retraces: 3,
                },
                InputRecord::default(),
            ],
            ..DemoPlayback::default()
        };
        let mut session = FakeSession {
            active: true,
            ended: 0,
        };
        let mut time = FrameTime::new();
        state.update(&mut demo, &mut session, &mut time, &mut Rng::new());
        // The real pad (Z) is in game_pad and its counters, the demo's input
        // (A and the stick) is in pad 0 of the readings and the counters.
        assert_eq!(state.game_pad.buttons, 0x2000);
        assert_eq!(state.game_pad_hold_frames[Button::Z.index()], 1);
        assert_eq!(state.game_pad_hold_frames[Button::A.index()], 0);
        assert_eq!(state.hold_frames(0, Button::A), 1);
        assert_eq!(state.hold_frames(0, Button::Z), 0);
        assert_eq!(state.raw_pads[0].stick_x, 30);
        assert_eq!(state.game_pad.stick_x, 0);
        // The recorded frame's retraces set the frame time (3 retraces: 0.05 s).
        assert_eq!(time.vi_frames(), 3);
        assert_eq!(session.ended, 0);
        // The last record is never played: the session is told, and the
        // frame time is left alone.
        state.update(&mut demo, &mut session, &mut time, &mut Rng::new());
        assert_eq!(session.ended, 1);
        assert_eq!(time.vi_frames(), 3);
    }

    #[test]
    fn the_update_draws_one_random_number_a_frame() {
        let mut state = InputState::default();
        let mut rng = Rng::new();
        let mut expected = Rng::new();
        let mut demo = DemoPlayback::default();
        let mut session = FakeSession::default();
        for _ in 0..3 {
            state.update(&mut demo, &mut session, &mut FrameTime::new(), &mut rng);
            expected.next_unit();
        }
        assert_eq!(rng, expected);
        assert_ne!(rng, Rng::new());
    }

    #[test]
    fn a_stick_in_the_middle_has_no_direction() {
        let state = InputState::default();
        let direction = state.stick_direction(0);
        assert_eq!(direction.angle, None);
        assert_eq!(direction.magnitude, 0.0);
    }

    // ---- the effect clock and the motor control ----

    #[test]
    fn running_effects_advance_by_the_frame_time_up_to_their_duration() {
        let mut rumble = rumble();
        rumble.channels[2].pak_present = true;
        rumble.channels[0].duration = 1.0;
        rumble.channels[2].duration = 0.04;
        rumble.channels[1].duration = 1.0;
        let time = FrameTime::from_parts(0.05, 3);
        rumble.advance_elapsed(&time);
        rumble.advance_elapsed(&time);
        assert_eq!(rumble.channels[0].elapsed, 0.05 + 0.05);
        // Capped at the duration.
        assert_eq!(rumble.channels[2].elapsed, 0.04);
        // A channel without a pak is not touched.
        assert_eq!(rumble.channels[1].elapsed, 0.0);
    }

    #[test]
    fn motor_commands_exist_only_for_a_motor_that_answers() {
        let mut rumble = rumble();
        assert_eq!(rumble.start_motor(0), None);
        assert_eq!(rumble.stop_all(), [None; PAD_COUNT]);
        rumble.channels[0].motor_ready = true;
        rumble.channels[3].motor_ready = true;
        assert_eq!(rumble.start_motor(0), Some(MotorCommand::Start));
        assert_eq!(rumble.stop_motor(0), Some(MotorCommand::Stop));
        assert_eq!(rumble.stop_motor(1), None);
        assert_eq!(
            rumble.stop_all(),
            [
                Some(MotorCommand::Stop),
                None,
                None,
                Some(MotorCommand::Stop)
            ]
        );
        // Stopping all motors leaves the on-off flags as they are.
        rumble.channels[0].motor_on = true;
        rumble.stop_all();
        assert!(rumble.channels[0].motor_on);
    }

    /// A rumble state with a running effect of the given intensity.
    fn steady(intensity: f32) -> Rumble {
        let mut rumble = rumble();
        rumble.channels[0].motor_ready = true;
        rumble.channels[0].duration = 100.0;
        rumble.channels[0].elapsed = 1.0;
        rumble.channels[0].start_intensity = intensity;
        rumble.channels[0].end_intensity = intensity;
        rumble
    }

    /// The commands for channel 0 over `ticks` ticks, as `(tick, command)`.
    fn commands_of(rumble: &mut Rumble, ticks: i32) -> Vec<(i32, MotorCommand)> {
        (1..=ticks)
            .filter_map(|tick| rumble.motor_tick(false)[0].map(|command| (tick, command)))
            .collect()
    }

    #[test]
    fn a_full_intensity_effect_keeps_the_motor_on() {
        for intensity in [1.0, 0.95, 1.1, 2.0, 3.0] {
            let mut rumble = steady(intensity);
            let commands = commands_of(&mut rumble, 40);
            assert_eq!(
                commands,
                vec![(1, MotorCommand::Start)],
                "intensity {intensity}"
            );
            assert!(rumble.channels[0].motor_on);
        }
    }

    #[test]
    fn a_weak_effect_pulses_with_its_period() {
        // Intensity 0: a period of 9 ticks, on in the ticks that are multiples
        // of 9 (the counter starts at 1 on the first tick).
        let mut rumble = steady(0.0);
        let commands = commands_of(&mut rumble, 28);
        assert_eq!(
            commands,
            vec![
                (9, MotorCommand::Start),
                (10, MotorCommand::Stop),
                (18, MotorCommand::Start),
                (19, MotorCommand::Stop),
                (27, MotorCommand::Start),
                (28, MotorCommand::Stop),
            ]
        );
        // Intensity 0.5: a period of 5.
        let mut rumble = steady(0.5);
        let commands = commands_of(&mut rumble, 11);
        assert_eq!(
            commands,
            vec![
                (5, MotorCommand::Start),
                (6, MotorCommand::Stop),
                (10, MotorCommand::Start),
                (11, MotorCommand::Stop),
            ]
        );
        // Intensity 0.875: (1 - 0.875) * 8 + 1 = 2, a period of 2.
        let mut rumble = steady(0.875);
        let commands = commands_of(&mut rumble, 4);
        assert_eq!(
            commands,
            vec![
                (2, MotorCommand::Start),
                (3, MotorCommand::Stop),
                (4, MotorCommand::Start)
            ]
        );
    }

    #[test]
    fn the_intensity_fades_from_start_to_end_over_the_duration() {
        let mut rumble = steady(0.0);
        rumble.channels[0].start_intensity = 1.0;
        rumble.channels[0].end_intensity = 0.0;
        rumble.channels[0].duration = 10.0;
        // Half way the intensity is 0.5, a period of 5.
        rumble.channels[0].elapsed = 5.0;
        assert_eq!(commands_of(&mut rumble, 5), vec![(5, MotorCommand::Start)]);
        // At the start the intensity is 1: always on.
        let mut rumble = steady(0.0);
        rumble.channels[0].start_intensity = 1.0;
        rumble.channels[0].duration = 10.0;
        rumble.channels[0].elapsed = 0.0;
        assert_eq!(commands_of(&mut rumble, 5), vec![(1, MotorCommand::Start)]);
    }

    #[test]
    fn the_motor_is_off_when_the_effect_is_over_or_absent() {
        let mut rumble = steady(1.0);
        assert_eq!(commands_of(&mut rumble, 2), vec![(1, MotorCommand::Start)]);
        rumble.channels[0].elapsed = rumble.channels[0].duration;
        assert_eq!(rumble.motor_tick(false)[0], Some(MotorCommand::Stop));
        assert!(!rumble.channels[0].motor_on);
        assert_eq!(rumble.motor_tick(false)[0], None);
    }

    #[test]
    fn a_channel_without_a_pak_is_left_alone() {
        let mut rumble = steady(1.0);
        rumble.channels[0].pak_present = false;
        assert_eq!(rumble.motor_tick(false), [None; PAD_COUNT]);
        assert!(!rumble.channels[0].motor_on);
    }

    #[test]
    fn during_a_sequence_the_flag_follows_but_no_command_is_given() {
        let mut rumble = steady(1.0);
        assert_eq!(rumble.motor_tick(true), [None; PAD_COUNT]);
        assert!(rumble.channels[0].motor_on);
        // The flag has not changed since, so no command comes out afterwards
        // either: the motor stays as it was.
        assert_eq!(rumble.motor_tick(false), [None; PAD_COUNT]);
    }

    #[test]
    fn a_motor_that_does_not_answer_gets_no_command_but_the_flag_follows() {
        let mut rumble = steady(1.0);
        rumble.channels[0].motor_ready = false;
        assert_eq!(rumble.motor_tick(false), [None; PAD_COUNT]);
        assert!(rumble.channels[0].motor_on);
    }

    #[test]
    fn the_tick_counter_wraps_like_an_s32() {
        let mut rumble = steady(0.0);
        rumble.motor_ticks = i32::MAX;
        rumble.motor_tick(false);
        assert_eq!(rumble.motor_ticks, i32::MIN);
        // The remainder keeps the sign of the counter, as C's does; -2^31 is a
        // multiple of 9 only if 9 divides it, which it does not.
        assert_eq!(i32::MIN % 9, -2);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn a_period_out_of_range_stops_where_the_console_stops() {
        let mut rumble = steady(3.0e9);
        rumble.motor_tick(false);
    }

    // ---- the envelopes and the queue of timed calls ----

    /// A game context that owns the rumble state and the queue of timed calls.
    struct Game {
        rumble: Rumble,
        queue: TimedQueue<Game>,
    }

    impl HasRumble for Game {
        fn rumble_mut(&mut self) -> &mut Rumble {
            &mut self.rumble
        }
    }

    fn game() -> Game {
        Game {
            rumble: rumble(),
            queue: TimedQueue::new(),
        }
    }

    /// Runs the queue for one frame of `delta` seconds, as the main loop does:
    /// the clock advances, the due calls are taken out one by one and run
    /// (a call may queue more).
    fn run_queue(game: &mut Game, delta: f32) -> usize {
        let mut ran = 0;
        if game.queue.advance(delta) {
            while let Some(call) = game.queue.pop_due() {
                call.run(game);
                ran += 1;
            }
        }
        ran
    }

    fn words_of(game: &Game) -> Vec<(f32, [u32; 4])> {
        game.queue
            .entries()
            .iter()
            .map(|entry| match &entry.call {
                TimedCall::FourArgs(_, words) => (entry.due, *words),
                _ => panic!("a four-word call"),
            })
            .collect()
    }

    #[test]
    fn an_envelope_queues_four_stages_in_fixed_point() {
        let mut game = game();
        game.rumble
            .schedule_envelope(&mut game.queue, 0, 1.0, 0.5, 0.25, 0.5, 1.0, 0.25);
        assert_eq!(
            words_of(&game),
            vec![
                (0.0, [0, 0, 524_288, 131_072]),
                (0.25, [0, 524_288, 262_144, 262_144]),
                (0.75, [0, 262_144, 262_144, 524_288]),
                (1.75, [0, 262_144, 0, 131_072]),
            ]
        );
    }

    #[test]
    fn an_envelope_for_a_channel_without_a_pak_queues_nothing() {
        let mut game = game();
        game.rumble
            .schedule_envelope(&mut game.queue, 1, 1.0, 0.5, 0.25, 0.5, 1.0, 0.25);
        assert!(game.queue.is_empty());
    }

    #[test]
    fn the_stages_of_an_envelope_play_one_after_the_other() {
        // The frame loop of the game: the effect clock and the queue advance
        // by the same time step, so that each stage has run out when the next
        // is due and replaces it.
        let mut game = game();
        let time = FrameTime::from_parts(0.05, 3);
        game.rumble
            .schedule_envelope(&mut game.queue, 0, 1.0, 0.5, 0.25, 0.5, 1.0, 0.25);
        let mut seen = Vec::new();
        for _ in 0..50 {
            game.rumble.advance_elapsed(&time);
            run_queue(&mut game, time.delta());
            let channel = game.rumble.channels[0];
            seen.push((channel.start_intensity, channel.end_intensity));
        }
        assert_eq!(seen[0], (0.0, 1.0), "the first stage runs at once");
        assert!(
            seen.contains(&(1.0, 0.5)),
            "then the fall to the sustain level"
        );
        assert!(seen.contains(&(0.5, 0.5)), "then the hold");
        assert_eq!(seen[49], (0.5, 0.0), "and at the end the release");
        assert!(game.queue.is_empty());
    }

    #[test]
    fn a_curve_queues_one_stage_per_pair_of_points() {
        let mut game = game();
        let points = [
            RumblePoint {
                time: 0.0,
                intensity: 0.0,
            },
            RumblePoint {
                time: 0.5,
                intensity: 1.0,
            },
            RumblePoint {
                time: 1.0,
                intensity: 0.5,
            },
        ];
        game.rumble
            .schedule_curve(&mut game.queue, 0, &points, 2.0, 2.0);
        assert_eq!(
            words_of(&game),
            vec![
                (0.0, [0, 0, 1_048_576, 524_288]),
                (1.0, [0, 1_048_576, 524_288, 524_288]),
            ]
        );
        // Fewer than two points queue nothing.
        let mut game = self::game();
        game.rumble
            .schedule_curve(&mut game.queue, 0, &points[..1], 2.0, 2.0);
        game.rumble
            .schedule_curve(&mut game.queue, 0, &[], 2.0, 2.0);
        assert!(game.queue.is_empty());
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn an_envelope_value_out_of_range_stops_where_the_console_stops() {
        let mut game = game();
        game.rumble
            .schedule_envelope(&mut game.queue, 0, 5000.0, 0.5, 0.25, 0.5, 1.0, 0.25);
    }

    #[test]
    fn the_stages_before_a_trap_stay_queued() {
        let mut game = game();
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            // The release is out of range: the three stages before it are queued.
            game.rumble
                .schedule_envelope(&mut game.queue, 0, 1.0, 0.5, 0.25, 0.5, 1.0, 5000.0);
        }));
        assert!(stopped.is_err());
        assert_eq!(game.queue.entries().len(), 3);
    }
}
