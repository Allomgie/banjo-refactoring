//! Frame timing: the frame counters, the delta time, frame pacing, the
//! frame-count throttle, the countdown helpers and the queue of timed calls.
//!
//! # What is ported
//!
//! The mapping gives this module forty functions from six translation units
//! of the decomp (`dd255b2`); 39 are ported, grouped by the global state they
//! work on (the fortieth, `func_800CA174`, is dropped, see the equivalence
//! decisions). The original keeps this state in loose globals (R-4.1); every
//! group is an owned value here whose methods are the functions, and whoever
//! runs the frame owns the values.
//!
//! - **The frame counter** ([`FrameCounter`], `core1/1E29B60.c`, 3 functions):
//!   the number of frames since the game started. The game uses it as a cheap
//!   timer, by masking it ([`FrameCounter::masked`]) to flash or pulse
//!   something every few frames.
//! - **Frame pacing** ([`FramePacing`], `core1/1E2C940.c`, 3 functions): the
//!   minimum number of video retraces per frame (2 is 30 frames per second;
//!   a few scenes ask for 3 or 4) and the retraces the last frame took.
//! - **The delta time** ([`FrameTime`], `core2/1EB2840.c`, 14 functions): the
//!   retraces of the last frame, clamped to 1..=15, and the time step in
//!   seconds that the whole game logic runs on, plus the helpers that count a
//!   timer down or up by that step. The one countdown step they all use
//!   (`core2/1ECA640.c`, 1 function) is [`countdown_step`].
//! - **The frame-count throttle** ([`FrameThrottle`], `core2/1EA0690.c`, 4
//!   functions): four channels that each allow an action at most once every
//!   five frames, on a frame counter of their own.
//! - **The timed-function queue** ([`TimedQueue`], [`TimedCall`],
//!   `core2/1EA1DA0.c`, 14 of 15 functions): calls to game code that are due
//!   some seconds from now, kept in the order of their due time.
//!
//! The other functions of those translation units belong to other modules (the
//! main loop and the game modes to `bt_game::session`, the video code to
//! `bt_platform`, the abilities to `bt_game::subsystems::progress`, the lights
//! and screen transitions to `bt_render`, the delayed sound and dialog actions
//! to `bt_game::subsystems::cutscene`).
//!
//! # Using the delta time
//!
//! `func_800D8FF8` (the "game speed", [`FrameTime::delta`]) is called from 295
//! translation units. A function of a later module that needs the time step
//! takes the step as a `f32` argument (or a `&FrameTime`); the owner of the
//! frame passes `frame_time.delta()`. Nothing here reads a global. The frame's
//! owner calls [`FrameTime::update`] once per frame with the retraces the
//! frame took ([`FramePacing::retraces_last_frame`] in the game, or a value
//! the platform layer chooses, ARCHITECTURE B-4).
//!
//! # Using the timed-function queue
//!
//! Queue a call with [`TimedQueue::schedule`], giving the delay in seconds and
//! a [`TimedCall`]: a function pointer taking the game context `C` and, as the
//! original does, up to five raw 32-bit words or a block of 0x50 bytes. Once
//! per frame run the calls that are due. The callbacks may queue more calls,
//! so the context normally owns the queue, and the run loop is written
//! against the context:
//!
//! ```ignore
//! if game.timed_calls.advance(frame_time.delta()) {
//!     while let Some(call) = game.timed_calls.pop_due() {
//!         call.run(game);
//!     }
//! }
//! ```
//!
//! [`TimedQueue::run_due`] and [`TimedQueue::flush`] do the same for a caller
//! whose callbacks do not touch the queue.
//!
//! # Equivalence decisions
//!
//! - **The queue's vector is a `Vec`.** The original keeps the entries in a
//!   `core2/vector.c` vector: a heap block of 0x70-byte entries that is created
//!   with room for 8, grows by 5 when full, and is freed when the last entry has
//!   run (or on a flush or discard). The capacity, the growth and the free are
//!   not observable by the game (a heap query that the game reads has a fixed
//!   answer, D-20); `Vec` replaces them, the same way `bt_core::collections`
//!   replaces `vector.c`. The queue exists before its first entry, and an
//!   empty queue behaves like the absent vector of the original. The oracle
//!   test models the vector's byte effects in its adapter (see the report).
//! - **The arity dispatch and the argument words.** The original stores a
//!   count (0 to 6) and six words and calls the callback with that many of
//!   them, or with a pointer to the 0x50-byte block that is part of the entry.
//!   [`TimedCall`] has one variant per count and holds only the words that are
//!   passed, so the unused words of the original's entry (always zero from its
//!   wrappers) do not exist. The count 5 is dispatched by `func_800C986C` but no
//!   function queues it; the variant exists so that the dispatcher is ported
//!   whole. A count above 6 does nothing in the original and cannot be created
//!   by any caller, so it has no variant.
//! - **The generic insertion and its wrappers are one function.**
//!   `func_800C9750` takes a count and five words; its callers are the six
//!   wrappers `func_800C9DAC`, `func_800C9DE4`, `func_800C9E20`,
//!   `func_800C9E64`, `func_800C9EAC` and `func_800C9EF8`, which differ only in
//!   the count (and, for the last, in copying the block). All seven are
//!   [`TimedQueue::schedule`]; the variant of [`TimedCall`] says which.
//! - **`func_800C9B84` and `func_800CA060` are one function.** The first
//!   empties the vector and keeps its memory, the second frees it. With a `Vec`
//!   both are [`TimedQueue::clear`]; the queue's elapsed time stays as it is in
//!   both.
//! - **`func_800CA174` is not ported.** It re-bases the vector's internal
//!   pointers after a heap defragmentation; Rust never moves the memory behind
//!   a `Vec` (ARCHITECTURE §5). Its mapping target should be
//!   `none::replaced_by_std`.
//! - **Return values the C leaves in the register.** `func_800C9750` and
//!   `func_800C9DAC` have no `return`, and the value they leave in `$v0` is
//!   the address of the new entry; no caller reads it. [`TimedQueue::schedule`]
//!   returns the entry's position in the queue instead, which the oracle test
//!   compares against that address. `func_800D9078` (also without `return`)
//!   returns the result of its countdown step, which its callers use.
//!   `func_800D9058` has an implicit `int` return and `func_800D91B8` takes its
//!   argument in the K&R style; both are plain typed functions here.
//! - **A call without its argument.** `func_800D91EC` calls `func_800D91B8()`
//!   with no argument and relies on `$a0` still holding its own first argument
//!   (the timer); [`FrameTime::count_up_to_limit`] passes the timer
//!   explicitly.
//! - **The conversion of `func_800D9058` can trap.** The float-to-int
//!   conversion goes through `truncate_to_i32`, which panics where the
//!   console stops the game (R-4.5b). Its callers pass 2.0 and a random value
//!   in 0.5..0.8, so the trap cannot be reached.
//! - **Out-of-range channels.** `func_800C70F0` and `func_800C710C` index
//!   an array of four without a check. Their only caller
//!   (`overlays/gc/zoombox.c`, for the second) passes 0 to 3, so the original
//!   never leaves the array; the port indexes with a bounds check and panics
//!   for a channel of 4 or more (category G, latent).
//! - **NaN.** A NaN time step or timer would stop the original in its
//!   comparisons (B-7); the port computes a value. It cannot arise from
//!   arithmetic in the running game, and the specification keeps NaN and
//!   infinities out of the ranges.
//! - **Subnormal results (B-10), a deviation.** [`countdown_step`] subtracts
//!   the step from the timer. With a timer and a step that are both within a
//!   factor of two of the smallest normal float the difference is subnormal:
//!   the console flushes it to zero and reports the timer as run out, the port
//!   keeps the tiny positive value and reports it as running. The step is 0 or
//!   at least 0.01 in the running game, and a difference of two floats that are
//!   not tiny is never subnormal, so no timer value of the game reaches it
//!   (unreachable); `docs/DEVIATIONS.md` §5 lists it. The helpers of
//!   [`FrameTime`] inherit it only for a step that tiny, which the frame time
//!   never has.
//! - **Counters wrap.** The frame counters wrap at 2^31 frames (more than two
//!   years of play at 30 frames per second) as the original's `s32` does; the
//!   port wraps explicitly.
//! - **Functions without a caller.** `func_800C70F0`, `func_800C9FD0` and
//!   `func_800D902C` have no caller anywhere in the game (decomp `dd255b2`).
//!   `func_800C9750` is called only by the wrappers. They are ported and
//!   verified like the others; their doc comments say so.

use crate::math::float::truncate_to_i32;
use crate::math::scalar::clamp_i32;

/// Seconds in one video retrace: 1/60, as the original rounds it to `f32`.
pub const VI_FRAME_SECONDS: f32 = 0.016_666_668;

/// The largest time step in seconds. A frame that took longer (a lag spike)
/// still advances the game by this much at most.
pub const MAX_DELTA_SECONDS: f32 = 0.050_000_004;

/// The fewest retraces a frame counts for.
pub const MIN_VI_FRAMES: i32 = 1;

/// The most retraces a frame counts for.
pub const MAX_VI_FRAMES: i32 = 15;

/// The time step after [`FrameTime::reset`], in seconds.
pub const RESET_DELTA_SECONDS: f32 = 0.01;

/// Game frames per second at the usual two retraces per frame. The
/// "30 fps frames" helpers scale seconds by this.
pub const FRAMES_PER_SECOND: f32 = 30.0;

/// The frame counter of the whole game: the frames since it was last cleared.
///
/// The main loop, which belongs to `bt_game::session`, calls
/// [`FrameCounter::advance`] once per frame and clears the counter when it
/// starts the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameCounter {
    frames: i32,
}

impl FrameCounter {
    /// A counter at zero, as the original's global is before the game starts.
    pub const fn new() -> FrameCounter {
        FrameCounter { frames: 0 }
    }

    /// A counter at the given frame (to load a saved state).
    pub const fn from_frames(frames: i32) -> FrameCounter {
        FrameCounter { frames }
    }

    /// The frames counted so far.
    #[doc(alias = "func_8001211C")]
    pub const fn frames(&self) -> i32 {
        self.frames
    }

    /// The counter masked with `mask`. The game uses it as a timer: with a
    /// mask of `0x3` the result is zero every fourth frame.
    #[doc(alias = "func_8001210C")]
    pub const fn masked(&self, mask: i32) -> i32 {
        self.frames & mask
    }

    /// Sets the counter back to zero.
    #[doc(alias = "func_80012128")]
    pub fn reset(&mut self) {
        self.frames = 0;
    }

    /// Counts one frame. This is the increment in the original's main loop
    /// (`func_800123F4`, `bt_game::session`), which skips it in one state of
    /// the in-game mode (`func_800A8184() == 4`, a pause whose meaning is
    /// still open); the caller decides that. Wraps like the original's `s32`.
    /// Not an original function of its own.
    pub fn advance(&mut self) {
        self.frames = self.frames.wrapping_add(1);
    }
}

/// Frame pacing: how many video retraces a frame takes at least, and how many
/// the last one took.
///
/// The video code (`bt_platform::gfx_backend`) waits at the end of a frame
/// until that many retraces have passed, and records how many there were
/// ([`FramePacing::set_retraces_last_frame`]). The next frame's time step comes
/// from that number. A few scenes (the bubble elevator, the cable car, the
/// cannon, the onion and the pod) raise the minimum while they run and restore
/// the old value afterwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FramePacing {
    min_retraces: i32,
    retraces_last_frame: u16,
}

impl Default for FramePacing {
    fn default() -> FramePacing {
        FramePacing::new()
    }
}

impl FramePacing {
    /// The usual minimum, two retraces per frame (30 frames per second).
    pub const DEFAULT_MIN_RETRACES: i32 = 2;

    /// The state the video set-up leaves: two retraces per frame, one
    /// retrace in the last (nonexistent) frame.
    pub const fn new() -> FramePacing {
        FramePacing {
            min_retraces: Self::DEFAULT_MIN_RETRACES,
            retraces_last_frame: 1,
        }
    }

    /// A pacing state with the given values (to load a saved state).
    pub const fn from_parts(min_retraces: i32, retraces_last_frame: u16) -> FramePacing {
        FramePacing {
            min_retraces,
            retraces_last_frame,
        }
    }

    /// Sets the minimum number of retraces per frame.
    #[doc(alias = "func_80015178")]
    pub fn set_min_retraces(&mut self, retraces: i32) {
        self.min_retraces = retraces;
    }

    /// The minimum number of retraces per frame.
    #[doc(alias = "func_80015184")]
    pub const fn min_retraces(&self) -> i32 {
        self.min_retraces
    }

    /// The retraces the last frame took. The original reads the 16-bit
    /// counter as a signed halfword; the value is a few retraces, far from
    /// the sign bit.
    #[doc(alias = "func_80014F4C")]
    pub const fn retraces_last_frame(&self) -> i32 {
        self.retraces_last_frame as i16 as i32
    }

    /// Records the retraces the frame just ended took. The original's frame
    /// wait (`func_800151BC`, `bt_platform::gfx_backend`) does this; it is
    /// not an original function.
    pub fn set_retraces_last_frame(&mut self, retraces: u16) {
        self.retraces_last_frame = retraces;
    }
}

/// The delta time of the frame: the retraces it took and the time step in
/// seconds that the game logic uses, with the helpers that step timers by it.
///
/// A timer is an `f32` in seconds that its owner keeps; the helpers take it
/// by `&mut`. The names say what happens at the end of the countdown.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FrameTime {
    delta: f32,
    vi_frames: i32,
}

impl FrameTime {
    /// Both values zero, as the original's globals are before the first
    /// [`FrameTime::reset`].
    pub const fn new() -> FrameTime {
        FrameTime {
            delta: 0.0,
            vi_frames: 0,
        }
    }

    /// A frame time with the given values (to load a saved state).
    pub const fn from_parts(delta: f32, vi_frames: i32) -> FrameTime {
        FrameTime { delta, vi_frames }
    }

    /// Sets the time step in seconds, at most [`MAX_DELTA_SECONDS`].
    #[doc(alias = "func_800D8F50")]
    pub fn set_delta(&mut self, delta: f32) {
        if delta < MAX_DELTA_SECONDS {
            self.delta = delta;
        } else {
            self.delta = MAX_DELTA_SECONDS;
        }
    }

    /// Sets the time step to [`RESET_DELTA_SECONDS`] and the retraces to
    /// zero.
    #[doc(alias = "func_800D8F84")]
    pub fn reset(&mut self) {
        self.delta = RESET_DELTA_SECONDS;
        self.vi_frames = 0;
    }

    /// Starts a frame that took `vi_frames` retraces: the count is clamped to
    /// 1..=15 and the time step becomes that many sixtieths of a second (at
    /// most [`MAX_DELTA_SECONDS`]).
    #[doc(alias = "func_800D8FA0")]
    pub fn update(&mut self, vi_frames: i32) {
        self.vi_frames = clamp_i32(vi_frames, MIN_VI_FRAMES, MAX_VI_FRAMES);
        self.set_delta(self.vi_frames as f32 * VI_FRAME_SECONDS);
    }

    /// The clamped retraces of the last frame. The original returns the
    /// `s32` as an unsigned integer; the value is 0 to 15.
    #[doc(alias = "func_800D8FEC")]
    pub const fn vi_frames(&self) -> u32 {
        self.vi_frames as u32
    }

    /// The time step in seconds ("game speed").
    #[doc(alias = "func_800D8FF8")]
    pub const fn delta(&self) -> f32 {
        self.delta
    }

    /// The time step without the clamp to [`MAX_DELTA_SECONDS`]: the retraces
    /// times a sixtieth of a second.
    #[doc(alias = "func_800D9004")]
    pub fn unclamped_delta(&self) -> f32 {
        self.vi_frames as f32 * VI_FRAME_SECONDS
    }

    /// The time step in frames of 30 per second: 1.0 for two retraces.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800D902C")]
    pub fn delta_in_frames(&self) -> f32 {
        self.delta() * FRAMES_PER_SECOND
    }

    /// Counts a timer down by the time step ([`countdown_step`]); `true` when
    /// it reaches zero in this step.
    #[doc(alias = "func_800D9078")]
    pub fn step_timer(&self, timer: &mut f32) -> bool {
        countdown_step(timer, self.delta())
    }

    /// Like [`FrameTime::step_timer`], but a timer that is not positive is
    /// set to zero and counts as run out (`true`).
    #[doc(alias = "func_800D90A4")]
    pub fn step_timer_or_expire(&self, timer: &mut f32) -> bool {
        if *timer > 0.0 {
            return countdown_step(timer, self.delta());
        }
        *timer = 0.0;
        true
    }

    /// Counts a timer down by the time step without stopping at zero; when
    /// it falls below `limit` it is set to `limit` and the result is `true`.
    #[doc(alias = "func_800D90F8")]
    pub fn count_down_to_limit(&self, timer: &mut f32, limit: f32) -> bool {
        *timer -= self.delta();
        if *timer < limit {
            *timer = limit;
            return true;
        }
        false
    }

    /// Counts a timer down by the time step; when it falls below zero it is
    /// increased by `period` and the result is `true`. A repeating timer.
    #[doc(alias = "func_800D9154")]
    pub fn count_down_repeating(&self, timer: &mut f32, period: f32) -> bool {
        *timer -= self.delta();
        if *timer < 0.0 {
            *timer += period;
            return true;
        }
        false
    }

    /// Counts a timer up by the time step and returns it.
    #[doc(alias = "func_800D91B8")]
    pub fn count_up(&self, timer: &mut f32) -> f32 {
        *timer += self.delta();
        *timer
    }

    /// Counts a timer up by the time step; when it exceeds `limit` it is set
    /// to `limit` and the result is `true`. The original calls
    /// `func_800D91B8` without its argument and gets the timer from the
    /// register that still holds it.
    #[doc(alias = "func_800D91EC")]
    pub fn count_up_to_limit(&self, timer: &mut f32, limit: f32) -> bool {
        if limit < self.count_up(timer) {
            *timer = limit;
            return true;
        }
        false
    }
}

/// Seconds as frames of 30 per second, truncated: 1.5 seconds are 45 frames.
///
/// # Panics
///
/// If `seconds * 30` is outside the `i32` range, infinite, NaN or subnormal
/// (the console stops the game at that conversion).
#[doc(alias = "func_800D9058")]
pub fn seconds_to_frames(seconds: f32) -> i32 {
    let scaled = seconds * FRAMES_PER_SECOND;
    truncate_to_i32(scaled)
}

/// Counts a timer down by `delta`: a positive timer is reduced, and when it
/// is then zero or below it is set to zero and the result is `true`. A timer
/// that is not positive is left alone and the result is `false`.
#[doc(alias = "func_800F1574")]
pub fn countdown_step(timer: &mut f32, delta: f32) -> bool {
    if *timer > 0.0 {
        *timer -= delta;
        if *timer <= 0.0 {
            *timer = 0.0;
            return true;
        }
    }
    false
}

/// The number of channels of a [`FrameThrottle`].
pub const THROTTLE_CHANNELS: usize = 4;

/// Frames a channel of a [`FrameThrottle`] stays closed after it fired.
pub const THROTTLE_INTERVAL_FRAMES: i32 = 5;

/// Four channels that each allow an action at most once every
/// [`THROTTLE_INTERVAL_FRAMES`] frames, counted on a frame counter of their
/// own that the caller advances once per frame. Its only user is the zoom box
/// overlay (`overlays/gc/zoombox.c`), which asks one channel per box.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameThrottle {
    last_fired: [i32; THROTTLE_CHANNELS],
    frame: i32,
}

impl FrameThrottle {
    /// All channels at frame zero, the counter at zero.
    pub const fn new() -> FrameThrottle {
        FrameThrottle {
            last_fired: [0; THROTTLE_CHANNELS],
            frame: 0,
        }
    }

    /// A throttle with the given values (to load a saved state).
    pub const fn from_parts(last_fired: [i32; THROTTLE_CHANNELS], frame: i32) -> FrameThrottle {
        FrameThrottle { last_fired, frame }
    }

    /// The frame each channel fired in last.
    pub const fn last_fired(&self) -> [i32; THROTTLE_CHANNELS] {
        self.last_fired
    }

    /// The throttle's own frame counter.
    pub const fn frame(&self) -> i32 {
        self.frame
    }

    /// Marks a channel as having fired in the current frame, without asking.
    ///
    /// No caller in the game (decomp `dd255b2`).
    ///
    /// # Panics
    ///
    /// If `channel` is 4 or more. The original writes outside its array;
    /// callers never pass more than 3 (category G, latent).
    #[doc(alias = "func_800C70F0")]
    pub fn mark_fired(&mut self, channel: usize) {
        self.last_fired[channel] = self.frame;
    }

    /// Asks a channel to fire: `true`, and the channel is marked in the
    /// current frame, when the last firing is more than
    /// [`THROTTLE_INTERVAL_FRAMES`] frames ago; otherwise `false`. The test is
    /// an unsigned comparison, so it also holds when the counter wrapped.
    ///
    /// # Panics
    ///
    /// If `channel` is 4 or more (see [`FrameThrottle::mark_fired`]).
    #[doc(alias = "func_800C710C")]
    pub fn try_fire(&mut self, channel: usize) -> bool {
        let last = &mut self.last_fired[channel];
        if (last.wrapping_add(THROTTLE_INTERVAL_FRAMES) as u32) < self.frame as u32 {
            *last = self.frame;
            return true;
        }
        false
    }

    /// Sets every channel back to frame zero. The counter keeps running.
    #[doc(alias = "func_800C7170")]
    pub fn reset(&mut self) {
        self.last_fired = [0; THROTTLE_CHANNELS];
    }

    /// Counts one frame. Wraps like the original's `s32`.
    #[doc(alias = "func_800C718C")]
    pub fn advance(&mut self) {
        self.frame = self.frame.wrapping_add(1);
    }
}

/// The size of the argument block of [`TimedCall::Block`].
pub const BLOCK_SIZE: usize = 0x50;

/// The room a [`TimedQueue`] reserves for entries when it first needs any
/// (the original's vector is created with room for 8).
pub const QUEUE_INITIAL_CAPACITY: usize = 8;

/// A call into game code with its arguments, as the queue stores it.
///
/// The callback takes the context `C` that the game passes to
/// [`TimedCall::run`], and the stored arguments: raw 32-bit words as in the
/// original (integers, bit patterns of floats, or handles that the callback
/// knows how to read), or a block of [`BLOCK_SIZE`] bytes that the callback
/// receives by reference.
pub enum TimedCall<C> {
    /// A callback without arguments.
    NoArgs(fn(&mut C)),
    /// A callback with one word.
    OneArg(fn(&mut C, u32), u32),
    /// A callback with two words.
    TwoArgs(fn(&mut C, u32, u32), [u32; 2]),
    /// A callback with three words.
    ThreeArgs(fn(&mut C, u32, u32, u32), [u32; 3]),
    /// A callback with four words.
    FourArgs(fn(&mut C, u32, u32, u32, u32), [u32; 4]),
    /// A callback with five words. The original's dispatcher handles this
    /// count, but none of its callers queues one.
    FiveArgs(fn(&mut C, u32, u32, u32, u32, u32), [u32; 5]),
    /// A callback with a block of [`BLOCK_SIZE`] bytes.
    Block(fn(&mut C, &[u8; BLOCK_SIZE]), [u8; BLOCK_SIZE]),
}

impl<C> TimedCall<C> {
    /// Calls the callback with its arguments.
    #[doc(alias = "func_800C986C")]
    pub fn run(self, context: &mut C) {
        match self {
            TimedCall::NoArgs(callback) => callback(context),
            TimedCall::OneArg(callback, a) => callback(context, a),
            TimedCall::TwoArgs(callback, [a, b]) => callback(context, a, b),
            TimedCall::ThreeArgs(callback, [a, b, c]) => callback(context, a, b, c),
            TimedCall::FourArgs(callback, [a, b, c, d]) => callback(context, a, b, c, d),
            TimedCall::FiveArgs(callback, [a, b, c, d, e]) => callback(context, a, b, c, d, e),
            TimedCall::Block(callback, block) => callback(context, &block),
        }
    }
}

/// A queued call and the time it is due.
pub struct TimedEntry<C> {
    /// The due time in seconds on the queue's clock ([`TimedQueue::elapsed`]).
    pub due: f32,
    /// What to call.
    pub call: TimedCall<C>,
}

/// The queue of timed calls: calls to game code that are due some seconds from
/// now, in the order of their due time.
///
/// The queue has a clock that starts at zero when the first call is queued
/// into an empty queue and runs only while the queue is not empty. A call's due
/// time is the clock plus its delay, so calls queued at different moments stay
/// in order. Entries with the same due time run in the order they were
/// queued.
pub struct TimedQueue<C> {
    entries: Vec<TimedEntry<C>>,
    elapsed: f32,
}

impl<C> Default for TimedQueue<C> {
    fn default() -> TimedQueue<C> {
        TimedQueue::new()
    }
}

impl<C> TimedQueue<C> {
    /// An empty queue with its clock at zero.
    pub const fn new() -> TimedQueue<C> {
        TimedQueue {
            entries: Vec::new(),
            elapsed: 0.0,
        }
    }

    /// A queue with the given entries (in due order) and clock (to load a
    /// saved state).
    pub fn from_parts(entries: Vec<TimedEntry<C>>, elapsed: f32) -> TimedQueue<C> {
        TimedQueue { entries, elapsed }
    }

    /// The queued entries, the next due first.
    pub fn entries(&self) -> &[TimedEntry<C>] {
        &self.entries
    }

    /// The queue's clock in seconds.
    pub const fn elapsed(&self) -> f32 {
        self.elapsed
    }

    /// Queues a call to run `delay` seconds from now, and returns its
    /// position in the queue. In an empty queue the clock restarts at zero
    /// first. The call goes before the first entry that is due later, so
    /// among equal due times the earlier one runs first.
    ///
    /// This is the generic insertion `func_800C9750` and its six wrappers:
    /// `func_800C9DAC` ([`TimedCall::NoArgs`]), `func_800C9DE4`
    /// ([`TimedCall::OneArg`]), `func_800C9E20` ([`TimedCall::TwoArgs`]),
    /// `func_800C9E64` ([`TimedCall::ThreeArgs`]), `func_800C9EAC`
    /// ([`TimedCall::FourArgs`]) and `func_800C9EF8` ([`TimedCall::Block`]).
    /// The original returns the address of the new entry from the first and
    /// the second; the position is the equivalent.
    ///
    /// `func_800C9750` has no caller outside the wrappers (decomp `dd255b2`).
    #[doc(alias = "func_800C9750")]
    #[doc(alias = "func_800C9DAC")]
    #[doc(alias = "func_800C9DE4")]
    #[doc(alias = "func_800C9E20")]
    #[doc(alias = "func_800C9E64")]
    #[doc(alias = "func_800C9EAC")]
    #[doc(alias = "func_800C9EF8")]
    pub fn schedule(&mut self, delay: f32, call: TimedCall<C>) -> usize {
        if self.entries.capacity() == 0 {
            self.entries.reserve_exact(QUEUE_INITIAL_CAPACITY);
        }
        let mut due = delay;
        if self.entries.is_empty() {
            self.elapsed = 0.0;
        } else {
            due += self.elapsed;
        }
        let mut position = 0;
        while position < self.entries.len() {
            if due < self.entries[position].due {
                break;
            }
            position += 1;
        }
        self.entries.insert(position, TimedEntry { due, call });
        position
    }

    /// Whether no call is queued.
    #[doc(alias = "func_800C9F94")]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Drops every queued call without running it. The clock stays as it is.
    ///
    /// This is both `func_800C9B84` (which keeps the vector's memory) and
    /// `func_800CA060` (which frees it); the difference does not exist for a
    /// `Vec` that the queue owns.
    #[doc(alias = "func_800C9B84")]
    #[doc(alias = "func_800CA060")]
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Sets the queue's clock back to zero.
    #[doc(alias = "func_800CA098")]
    pub fn reset_elapsed(&mut self) {
        self.elapsed = 0.0;
    }

    /// Starts a frame: if the queue is not empty, advances its clock by
    /// `delta` seconds and returns `true`; otherwise does nothing and returns
    /// `false`. Follow it with [`TimedQueue::pop_due`] until that returns
    /// `None`. This is the first half of `func_800CA0A8`.
    pub fn advance(&mut self, delta: f32) -> bool {
        if self.is_empty() {
            return false;
        }
        self.elapsed += delta;
        true
    }

    /// Takes the first call out of the queue if it is due, that is if the
    /// clock has reached its due time. The second half of `func_800CA0A8`,
    /// one iteration of its loop; a callback that runs after the call has been
    /// taken may queue more.
    pub fn pop_due(&mut self) -> Option<TimedCall<C>> {
        let head = self.entries.first()?;
        if self.elapsed < head.due {
            return None;
        }
        Some(self.entries.remove(0).call)
    }

    /// Takes the first call out of the queue, due or not. One iteration of
    /// `func_800C9FD0`.
    pub fn pop_front(&mut self) -> Option<TimedCall<C>> {
        if self.entries.is_empty() {
            return None;
        }
        Some(self.entries.remove(0).call)
    }

    /// Advances the clock by `delta` seconds and runs the calls that are due,
    /// in order, through `run`, which also gets the queue so that a callback
    /// can queue more. Nothing happens in an empty queue.
    ///
    /// `delta` is the frame's time step ([`FrameTime::delta`]), which the
    /// original reads from its global.
    #[doc(alias = "func_800CA0A8")]
    pub fn run_due(&mut self, delta: f32, mut run: impl FnMut(&mut Self, TimedCall<C>)) {
        if !self.advance(delta) {
            return;
        }
        while let Some(call) = self.pop_due() {
            run(self, call);
        }
    }

    /// Runs every queued call, due or not, in order, through `run`, until
    /// the queue is empty (calls queued by a callback included).
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800C9FD0")]
    pub fn flush(&mut self, mut run: impl FnMut(&mut Self, TimedCall<C>)) {
        while let Some(call) = self.pop_front() {
            run(self, call);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_counter_masks_and_wraps() {
        let mut counter = FrameCounter::new();
        counter.advance();
        counter.advance();
        counter.advance();
        assert_eq!(counter.frames(), 3);
        assert_eq!(counter.masked(0x2), 2);
        assert_eq!(counter.masked(0x4), 0);
        counter.reset();
        assert_eq!(counter.frames(), 0);
        let mut counter = FrameCounter::from_frames(i32::MAX);
        counter.advance();
        assert_eq!(counter.frames(), i32::MIN);
        assert_eq!(counter.masked(-1), i32::MIN);
    }

    #[test]
    fn pacing_reads_the_retraces_as_a_signed_halfword() {
        let mut pacing = FramePacing::new();
        assert_eq!(pacing.min_retraces(), 2);
        assert_eq!(pacing.retraces_last_frame(), 1);
        pacing.set_min_retraces(3);
        assert_eq!(pacing.min_retraces(), 3);
        pacing.set_retraces_last_frame(0xFFFF);
        assert_eq!(pacing.retraces_last_frame(), -1);
        pacing.set_retraces_last_frame(4);
        assert_eq!(pacing.retraces_last_frame(), 4);
    }

    #[test]
    fn delta_time_clamps_retraces_and_seconds() {
        let mut time = FrameTime::new();
        time.reset();
        assert_eq!(time.delta(), 0.01);
        assert_eq!(time.vi_frames(), 0);
        time.update(2);
        assert_eq!(time.vi_frames(), 2);
        assert_eq!(time.delta(), 2.0 * VI_FRAME_SECONDS);
        assert_eq!(time.unclamped_delta(), 2.0 * VI_FRAME_SECONDS);
        // Three retraces are 0.05 s: the clamp starts there.
        time.update(3);
        assert_eq!(time.delta(), MAX_DELTA_SECONDS);
        time.update(100);
        assert_eq!(time.vi_frames(), 15);
        assert_eq!(time.delta(), MAX_DELTA_SECONDS);
        assert_eq!(time.unclamped_delta(), 15.0 * VI_FRAME_SECONDS);
        time.update(-5);
        assert_eq!(time.vi_frames(), 1);
        assert_eq!(time.delta(), VI_FRAME_SECONDS);
        assert_eq!(time.delta_in_frames(), VI_FRAME_SECONDS * 30.0);
    }

    #[test]
    fn set_delta_clamps_at_the_maximum() {
        let mut time = FrameTime::new();
        time.set_delta(0.04);
        assert_eq!(time.delta(), 0.04);
        time.set_delta(0.07);
        assert_eq!(time.delta(), MAX_DELTA_SECONDS);
        time.set_delta(MAX_DELTA_SECONDS);
        assert_eq!(time.delta(), MAX_DELTA_SECONDS);
    }

    #[test]
    fn seconds_become_thirtieths_truncated() {
        assert_eq!(seconds_to_frames(2.0), 60);
        assert_eq!(seconds_to_frames(0.5), 15);
        assert_eq!(seconds_to_frames(0.049), 1);
        assert_eq!(seconds_to_frames(-0.049), -1);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn seconds_trap_out_of_range() {
        seconds_to_frames(1.0e10);
    }

    #[test]
    fn countdown_stops_at_zero() {
        let mut timer = 0.5;
        assert!(!countdown_step(&mut timer, 0.2));
        assert_eq!(timer, 0.5 - 0.2);
        assert!(countdown_step(&mut timer, 0.4));
        assert_eq!(timer, 0.0);
        // A timer at zero (or negative) is left alone.
        assert!(!countdown_step(&mut timer, 0.4));
        assert_eq!(timer, 0.0);
        let mut negative = -1.0;
        assert!(!countdown_step(&mut negative, 0.1));
        assert_eq!(negative, -1.0);
    }

    #[test]
    fn timer_helpers_step_by_the_delta() {
        let time = FrameTime::from_parts(0.25, 3);
        let mut timer = 1.0;
        assert!(!time.step_timer(&mut timer));
        assert_eq!(timer, 0.75);
        let mut timer = 0.25;
        assert!(time.step_timer(&mut timer));
        assert_eq!(timer, 0.0);

        let mut timer = 0.0;
        assert!(time.step_timer_or_expire(&mut timer));
        let mut timer = -3.0;
        assert!(time.step_timer_or_expire(&mut timer));
        assert_eq!(timer, 0.0);
        let mut timer = 1.0;
        assert!(!time.step_timer_or_expire(&mut timer));
        assert_eq!(timer, 0.75);

        let mut timer = 1.0;
        assert!(!time.count_down_to_limit(&mut timer, 0.5));
        assert_eq!(timer, 0.75);
        assert!(!time.count_down_to_limit(&mut timer, 0.5));
        assert_eq!(timer, 0.5);
        assert!(time.count_down_to_limit(&mut timer, 0.5));
        assert_eq!(timer, 0.5);

        let mut timer = 0.3;
        assert!(!time.count_down_repeating(&mut timer, 1.0));
        assert!(time.count_down_repeating(&mut timer, 1.0));
        assert_eq!(timer, 0.3 - 0.25 - 0.25 + 1.0);

        let mut timer = 1.0;
        assert_eq!(time.count_up(&mut timer), 1.25);
        assert_eq!(timer, 1.25);
        assert!(!time.count_up_to_limit(&mut timer, 1.5));
        assert_eq!(timer, 1.5);
        assert!(time.count_up_to_limit(&mut timer, 1.5));
        assert_eq!(timer, 1.5);
        let mut timer = 5.0;
        assert!(time.count_up_to_limit(&mut timer, 1.0));
        assert_eq!(timer, 1.0);
    }

    #[test]
    fn pacing_default_is_the_state_after_video_set_up() {
        assert_eq!(FramePacing::default(), FramePacing::new());
    }

    #[test]
    fn throttle_opens_a_channel_every_sixth_frame() {
        let mut throttle = FrameThrottle::new();
        let mut fired = Vec::new();
        for frame in 0..20 {
            if throttle.try_fire(1) {
                fired.push(frame);
            }
            throttle.advance();
        }
        // Frame 0: 0 + 5 < 0 is false; first open at frame 6 (5 < 6).
        assert_eq!(fired, [6, 12, 18]);
        assert_eq!(throttle.last_fired(), [0, 18, 0, 0]);
        // The other channels are independent.
        assert!(throttle.try_fire(3));
        assert!(!throttle.try_fire(3));
        throttle.reset();
        assert_eq!(throttle.last_fired(), [0; 4]);
        assert_eq!(throttle.frame(), 20);
    }

    #[test]
    fn throttle_marks_and_compares_unsigned() {
        let mut throttle = FrameThrottle::from_parts([0; 4], 100);
        throttle.mark_fired(2);
        assert_eq!(throttle.last_fired(), [0, 0, 100, 0]);
        assert!(!throttle.try_fire(2));
        // A negative last frame is a huge unsigned value: not due.
        let mut throttle = FrameThrottle::from_parts([-10, 0, 0, 0], 100);
        assert!(!throttle.try_fire(0));
        // The counter wrapped past i32::MAX: still compared as unsigned.
        let mut throttle = FrameThrottle::from_parts([i32::MAX - 2, 0, 0, 0], i32::MIN);
        assert!(!throttle.try_fire(0));
    }

    #[test]
    #[should_panic]
    fn throttle_rejects_a_fifth_channel() {
        FrameThrottle::new().try_fire(4);
    }

    #[derive(Default)]
    struct Log {
        calls: Vec<String>,
        queue: TimedQueue<Log>,
    }

    fn call0(log: &mut Log) {
        log.calls.push("call0".to_string());
    }
    fn call1(log: &mut Log, a: u32) {
        log.calls.push(format!("call1 {a}"));
    }
    fn call2(log: &mut Log, a: u32, b: u32) {
        log.calls.push(format!("call2 {a} {b}"));
    }
    fn call3(log: &mut Log, a: u32, b: u32, c: u32) {
        log.calls.push(format!("call3 {a} {b} {c}"));
    }
    fn call4(log: &mut Log, a: u32, b: u32, c: u32, d: u32) {
        log.calls.push(format!("call4 {a} {b} {c} {d}"));
    }
    fn call5(log: &mut Log, a: u32, b: u32, c: u32, d: u32, e: u32) {
        log.calls.push(format!("call5 {a} {b} {c} {d} {e}"));
    }
    fn block(log: &mut Log, block: &[u8; BLOCK_SIZE]) {
        log.calls
            .push(format!("block {} {}", block[0], block[BLOCK_SIZE - 1]));
    }
    fn requeue(log: &mut Log) {
        log.calls.push("requeue".to_string());
        log.queue.schedule(0.5, TimedCall::NoArgs(call0));
    }
    fn clear_queue(log: &mut Log) {
        log.calls.push("clear".to_string());
        log.queue.clear();
    }

    #[test]
    fn dispatch_passes_the_stored_words() {
        let mut log = Log::default();
        TimedCall::NoArgs(call0).run(&mut log);
        TimedCall::OneArg(call1, 1).run(&mut log);
        TimedCall::TwoArgs(call2, [1, 2]).run(&mut log);
        TimedCall::ThreeArgs(call3, [1, 2, 3]).run(&mut log);
        TimedCall::FourArgs(call4, [1, 2, 3, 4]).run(&mut log);
        TimedCall::FiveArgs(call5, [1, 2, 3, 4, 5]).run(&mut log);
        let mut data = [0u8; BLOCK_SIZE];
        data[0] = 7;
        data[BLOCK_SIZE - 1] = 9;
        TimedCall::Block(block, data).run(&mut log);
        assert_eq!(
            log.calls,
            [
                "call0",
                "call1 1",
                "call2 1 2",
                "call3 1 2 3",
                "call4 1 2 3 4",
                "call5 1 2 3 4 5",
                "block 7 9"
            ]
        );
    }

    #[test]
    fn schedule_keeps_due_order_and_equal_times_in_order() {
        let mut queue = TimedQueue::<Log>::new();
        assert!(queue.is_empty());
        assert_eq!(queue.schedule(2.0, TimedCall::OneArg(call1, 20)), 0);
        assert_eq!(queue.schedule(1.0, TimedCall::OneArg(call1, 10)), 0);
        assert_eq!(queue.schedule(2.0, TimedCall::OneArg(call1, 21)), 2);
        assert_eq!(queue.schedule(3.0, TimedCall::OneArg(call1, 30)), 3);
        assert_eq!(queue.schedule(1.0, TimedCall::OneArg(call1, 11)), 1);
        let due: Vec<f32> = queue.entries().iter().map(|e| e.due).collect();
        assert_eq!(due, [1.0, 1.0, 2.0, 2.0, 3.0]);
        let mut log = Log::default();
        queue.flush(|_, call| call.run(&mut log));
        assert_eq!(
            log.calls,
            ["call1 10", "call1 11", "call1 20", "call1 21", "call1 30"]
        );
        assert!(queue.is_empty());
    }

    #[test]
    fn the_clock_restarts_in_an_empty_queue_only() {
        let mut queue = TimedQueue::<Log>::new();
        queue.schedule(1.0, TimedCall::NoArgs(call0));
        assert!(queue.advance(0.75));
        assert_eq!(queue.elapsed(), 0.75);
        // Not empty: the delay is added to the clock.
        queue.schedule(0.5, TimedCall::NoArgs(call0));
        assert_eq!(queue.entries()[1].due, 1.25);
        let mut log = Log::default();
        queue.run_due(0.5, |_, call| call.run(&mut log));
        assert_eq!(log.calls.len(), 2);
        assert!(queue.is_empty());
        assert_eq!(queue.elapsed(), 1.25);
        // Empty again: the clock restarts and the delay stands alone.
        queue.schedule(0.5, TimedCall::NoArgs(call0));
        assert_eq!(queue.elapsed(), 0.0);
        assert_eq!(queue.entries()[0].due, 0.5);
        // An empty queue does not advance.
        let mut empty = TimedQueue::<Log>::new();
        assert!(!empty.advance(1.0));
        assert_eq!(empty.elapsed(), 0.0);
    }

    #[test]
    fn run_due_runs_the_due_calls_only() {
        let mut queue = TimedQueue::<Log>::new();
        queue.schedule(0.5, TimedCall::OneArg(call1, 1));
        queue.schedule(1.5, TimedCall::OneArg(call1, 2));
        let mut log = Log::default();
        queue.run_due(0.25, |_, call| call.run(&mut log));
        assert!(log.calls.is_empty());
        queue.run_due(0.25, |_, call| call.run(&mut log));
        assert_eq!(log.calls, ["call1 1"]);
        queue.run_due(1.0, |_, call| call.run(&mut log));
        assert_eq!(log.calls, ["call1 1", "call1 2"]);
        assert!(queue.is_empty());
    }

    #[test]
    fn a_callback_may_queue_more_calls() {
        let mut log = Log::default();
        log.queue.schedule(0.5, TimedCall::NoArgs(requeue));
        // The queue lives in the context: run it with the primitives.
        assert!(log.queue.advance(0.5));
        while let Some(call) = log.queue.pop_due() {
            call.run(&mut log);
        }
        // The callback ran after its entry left the queue, which was then
        // empty: the new call restarts the clock and is due 0.5 s later.
        assert_eq!(log.calls, ["requeue"]);
        assert_eq!(log.queue.entries().len(), 1);
        assert_eq!(log.queue.entries()[0].due, 0.5);
        // The queue was empty when the callback queued: the clock restarted.
        assert_eq!(log.queue.elapsed(), 0.0);
    }

    #[test]
    fn a_callback_may_clear_the_queue() {
        let mut log = Log::default();
        log.queue.schedule(0.0, TimedCall::NoArgs(clear_queue));
        log.queue.schedule(0.0, TimedCall::NoArgs(call0));
        assert!(log.queue.advance(0.1));
        while let Some(call) = log.queue.pop_due() {
            call.run(&mut log);
        }
        assert_eq!(log.calls, ["clear"]);
        assert!(log.queue.is_empty());
    }

    #[test]
    fn flush_runs_calls_queued_by_callbacks_too() {
        let mut queue = TimedQueue::<Log>::new();
        queue.schedule(10.0, TimedCall::NoArgs(call0));
        queue.schedule(20.0, TimedCall::OneArg(call1, 5));
        let mut log = Log::default();
        queue.flush(|_, call| call.run(&mut log));
        assert_eq!(log.calls, ["call0", "call1 5"]);
        assert!(queue.is_empty());
    }

    #[test]
    fn clear_keeps_the_clock_and_reset_zeroes_it() {
        let mut queue = TimedQueue::<Log>::new();
        queue.schedule(1.0, TimedCall::NoArgs(call0));
        queue.advance(0.5);
        queue.clear();
        assert!(queue.is_empty());
        assert_eq!(queue.elapsed(), 0.5);
        queue.reset_elapsed();
        assert_eq!(queue.elapsed(), 0.0);
    }
}
