//! The animation playback controller: the timeline of one animation, its
//! playback type, direction and subrange, and the transition from the
//! previous animation (`core2/anctrl.c`, 43 functions).
//!
//! # What the original does
//!
//! A controller (0x3C bytes) holds a normalised timer from 0 to just under 1,
//! the subrange it plays, the duration of one run in seconds, the animation's
//! index, a playback type and flags, and the animation object that does the
//! pose work ([`AnimationInstance`], at +0x1C). Once per frame the owner calls
//! [`AnimationController::update`]: it moves the timer by the time step over
//! the duration, in the direction of play, and hands the new timer to the
//! animation object; it also advances the transition from the previous
//! animation. [`AnimationController::evaluate`] then turns the timer into a
//! pose.
//!
//! | Playback type | The timer |
//! |---|---|
//! | [`PlaybackType::Once`] | runs from the start to the end of the subrange (just under 1 at most), then the type becomes [`PlaybackType::Stopped`] |
//! | [`PlaybackType::Loop`] | wraps around the whole range |
//! | [`PlaybackType::Stopped`] | stays; only the transition advances |
//! | [`PlaybackType::LoopSubrange`] | wraps around the subrange |
//! | [`PlaybackType::None`] | nothing happens |
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8008A990` | [`AnimationController::step_seconds`] |
//! | `func_8008AA0C` | [`AnimationController::advance_transition`] |
//! | `func_8008AAC0` | [`AnimationController::advance_looping`] |
//! | `func_8008AB84` | [`AnimationController::advance_subrange_looping`] |
//! | `func_8008AC4C` | [`AnimationController::advance_once`] |
//! | `func_8008AD80`, `func_8008B518` | [`AnimationController::new`] |
//! | `func_8008ADBC`, `func_8008B5E8` | [`AnimationController::free`] |
//! | `func_8008ADE4` | [`AnimationController::update`] |
//! | `func_8008AEB4` | [`AnimationController::defragment`] (empty) |
//! | `anctrl_setIndex` | [`AnimationController::set_animation_index`] |
//! | `func_8008AEDC` | [`AnimationController::animation`] |
//! | `func_8008AEE4` | [`AnimationController::set_pose_callback`] |
//! | `func_8008AF04` | [`AnimationController::set_pose_callback_argument`] |
//! | `anctrl_reset` | [`AnimationController::reset`] |
//! | `func_8008AFCC` | [`AnimationController::set_start_position`] |
//! | `anctrl_start` | [`AnimationController::start`] |
//! | `func_8008B10C` | [`AnimationController::set_animation_timer`] |
//! | `anctrl_setPlaybackType` | [`AnimationController::set_playback_type`] |
//! | `func_8008B188` | [`AnimationController::set_direction`] |
//! | `anctrl_setSmoothTransition` | [`AnimationController::set_smooth_transition`] |
//! | `anctrl_setDuration` | [`AnimationController::set_duration`] |
//! | `func_8008B1C8` | [`AnimationController::set_transition_duration`] |
//! | `anctrl_setSubrange` | [`AnimationController::set_subrange`] |
//! | `func_8008B238` | [`AnimationController::subrange`] |
//! | `anctrl_setStart` | [`AnimationController::set_start`] |
//! | `anctrl_getIndex` | [`AnimationController::animation_id`] |
//! | `anctrl_getPlaybackType` | [`AnimationController::playback_type`] |
//! | `func_8008B28C` | [`AnimationController::direction`] |
//! | `func_8008B29C` | [`AnimationController::smooth_transition`] |
//! | `func_8008B2AC` | [`AnimationController::duration`] |
//! | `anctrl_getAnimTimer` | [`AnimationController::animation_timer`] |
//! | `func_8008B2D4` | [`AnimationController::timer`] |
//! | `func_8008B2DC` | [`AnimationController::set_timer`] |
//! | `func_8008B2E8` | [`AnimationController::set_timing_mode`] |
//! | `func_8008B304` | [`AnimationController::evaluate`] |
//! | `anctrl_isStopped` | [`AnimationController::is_stopped`] |
//! | `anctrl_isAt` | [`AnimationController::has_passed`] |
//! | `func_8008B4A8` | [`AnimationController::set_looping`] |
//! | `func_8008B4C4` | [`AnimationController::looping`] |
//! | `func_8008B4D4` | [`AnimationController::current_pose`] |
//! | `func_8008B4F4` | [`AnimationController::byte_size`] |
//!
//! # The words of the controller
//!
//! | Offset | Field |
//! |---|---|
//! | +0x00 | the timer ([`AnimationController::timer`]) |
//! | +0x04, +0x08 | the subrange start and end |
//! | +0x0C | the duration in seconds |
//! | +0x10 | the duration of the transition in seconds |
//! | +0x14 | the start position, used when the default start is off |
//! | +0x18 | the animation index (`s16`) |
//! | +0x1A | the playback type |
//! | +0x1B | flags, bit 7 the direction, bit 6 the smooth transition, bit 5 the default start, bits 4 and 3 the timing mode, bit 2 the looping flag |
//! | +0x1C | the animation object |
//!
//! # Equivalence decisions
//!
//! * **The controller is an owned struct** with the animation object as a
//!   field. The allocation (`heap_alloc(0x3C)`, `func_8008AD80`) and the free
//!   (`heap_free`, `func_8008ADBC`) are [`AnimationController::new`] and
//!   [`AnimationController::free`]; `func_8008B4F4` and `func_8008C0B8` (the
//!   sizes the callers allocate with) stay as [`AnimationController::byte_size`]
//!   and [`AnimationInstance::byte_size`] and are not needed in Rust. The
//!   defragmentation (`func_8008AEB4`) moves the block and is dropped (D-20).
//! * **The flag bits and the types are fields.** The direction, the smooth
//!   transition, the default start and the looping flag are `bool`s or an
//!   enum ([`Direction`]); the setters of the original keep the lowest bit
//!   of their `s32` argument, and every caller passes 0 or 1 \[A\]. The
//!   playback type is an enum ([`PlaybackType`]) with the original's values;
//!   the callers pass the constants 1 to 4. The two spare bits of the flag
//!   byte are not read by any function and are not a field.
//! * **The timing mode** ([`TimingMode`]) picks the time step: the frame time
//!   (`func_800D8FF8`, `bt_core::time::FrameTime::delta`), a fixed step of
//!   `0.033333` seconds, or the intro-sync step (`_glintrosyncDll_entrypoint_5`).
//!   Value 3 is none of the three cases and behaves as the frame time. The
//!   steps are asked for through [`ControllerTiming`], where the original asks
//!   for them, so a mode that asks twice in one update asks twice.
//! * **The default mode flag** (`func_800E6A00`,
//!   `bt_assets::anim::AnimationSettings::default_mode_flag`) is an argument
//!   of [`AnimationController::new`] and [`AnimationController::reset`]; a
//!   set flag makes the timing mode intro-sync.
//! * **Missing arguments.** `func_8008AEE4` and `func_8008AF04` are declared
//!   with one parameter in the decomp, but read their second, which their
//!   callers (`core2/baanim.c`, `overlays/su/baddie/taxi.c`) pass; the port
//!   takes it as a parameter. `func_8008AEE4`, `func_8008AF04`,
//!   `func_8008B304` and `func_8008B5E8` are declared `int` and return
//!   nothing in the port: no caller reads their result. `func_8008B4D4`
//!   returns the pose buffer that its callee `func_8008C27C` returns (the
//!   decomp has no `return`).
//! * **Division by zero.** The duration, the transition duration and the
//!   subrange's length are divisors. An all-zero division traps on the
//!   console (0/0), a division of a nonzero value gives infinity and a trap in
//!   the next conversion; the port panics at the conversions
//!   ([`truncate_to_i32`]) and divides to NaN or infinity otherwise. The game
//!   sets durations from its animation tables, none of which is zero \[A\].
//! * **The conversion in the wrap.** `new_timer -= (s32) new_timer`
//!   converts the float to an `s32` first, which traps for a value beyond
//!   the `s32` range; the port panics there too.
//!
//! # Findings
//!
//! See `reports/porting/bt_render/animation.md`.

use bt_assets::anim::AnimationSettings;
use bt_core::math::float::truncate_to_i32;

use super::instance::{AnimationInstance, PoseMode, PostProcess};
use super::pose_cache::PoseCache;
use super::{AnimationEvaluator, ControllerTiming};

/// The bytes of a controller in the original (`func_8008B4F4`): the animation
/// object's 0x20 plus the 0x1C before it.
pub const CONTROLLER_BYTE_SIZE: i32 = 0x3C;

/// The time step of [`TimingMode::FixedThirtieth`] in seconds.
pub const FIXED_STEP_SECONDS: f32 = 0.033_333;

/// The largest timer: just under 1, the last frame of an animation.
pub const LAST_TIMER: f32 = 0.999_999;

/// The duration `func_8008B518` gives a new controller, in seconds.
pub const NEW_DURATION_SECONDS: f32 = 2.1234;

/// The duration `anctrl_reset` gives, in seconds.
pub const RESET_DURATION_SECONDS: f32 = 2.5678;

/// The duration of the transition from the previous animation that a new or
/// reset controller has, in seconds.
pub const DEFAULT_TRANSITION_SECONDS: f32 = 0.2;

/// How the timer moves (the byte at +0x1A).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackType {
    /// The controller does nothing (0).
    None,
    /// Plays once, then stops (1).
    Once,
    /// Loops around the whole range (2).
    Loop,
    /// Stopped: the timer stays (3).
    Stopped,
    /// Loops around the subrange (4).
    LoopSubrange,
}

impl PlaybackType {
    /// The value in the original's byte.
    pub const fn code(self) -> u8 {
        match self {
            PlaybackType::None => 0,
            PlaybackType::Once => 1,
            PlaybackType::Loop => 2,
            PlaybackType::Stopped => 3,
            PlaybackType::LoopSubrange => 4,
        }
    }

    /// The type of a value of the original's byte; `None` for a value no
    /// caller stores (above 4).
    pub const fn from_code(code: u8) -> Option<PlaybackType> {
        match code {
            0 => Some(PlaybackType::None),
            1 => Some(PlaybackType::Once),
            2 => Some(PlaybackType::Loop),
            3 => Some(PlaybackType::Stopped),
            4 => Some(PlaybackType::LoopSubrange),
            _ => None,
        }
    }
}

/// Which way the timer runs (bit 7 of the flag byte).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// The timer decreases (0).
    Backward,
    /// The timer increases (1).
    Forward,
}

/// Where the time step comes from (bits 4 and 3 of the flag byte).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimingMode {
    /// The frame time (0).
    Frame,
    /// A fixed step of [`FIXED_STEP_SECONDS`] (1).
    FixedThirtieth,
    /// The step of the intro synchronisation (2).
    IntroSync,
    /// No function sets this (3); it behaves like [`TimingMode::Frame`].
    Unassigned,
}

impl TimingMode {
    /// The value in the original's two bits.
    pub const fn code(self) -> u8 {
        match self {
            TimingMode::Frame => 0,
            TimingMode::FixedThirtieth => 1,
            TimingMode::IntroSync => 2,
            TimingMode::Unassigned => 3,
        }
    }

    /// The mode of the lowest two bits of `code`.
    pub const fn from_code(code: u32) -> TimingMode {
        match code & 3 {
            0 => TimingMode::Frame,
            1 => TimingMode::FixedThirtieth,
            2 => TimingMode::IntroSync,
            _ => TimingMode::Unassigned,
        }
    }
}

/// The animation playback controller (0x3C bytes in the original).
#[derive(Debug)]
#[doc(alias = "AnimCtrl")]
pub struct AnimationController<E: AnimationEvaluator> {
    timer: f32,
    subrange_start: f32,
    subrange_end: f32,
    duration: f32,
    transition_duration: f32,
    start_position: f32,
    animation_index: i16,
    playback_type: PlaybackType,
    direction: Direction,
    smooth_transition: bool,
    default_start: bool,
    timing_mode: TimingMode,
    looping: bool,
    animation: AnimationInstance<E>,
}

impl<E: AnimationEvaluator> AnimationController<E> {
    /// Rebuilds a controller from its words, for the harness and the tests.
    #[allow(clippy::too_many_arguments)]
    pub fn from_parts(
        timer: f32,
        subrange: (f32, f32),
        duration: f32,
        transition_duration: f32,
        start_position: f32,
        animation_index: i16,
        playback_type: PlaybackType,
        direction: Direction,
        smooth_transition: bool,
        default_start: bool,
        timing_mode: TimingMode,
        looping: bool,
        animation: AnimationInstance<E>,
    ) -> Self {
        AnimationController {
            timer,
            subrange_start: subrange.0,
            subrange_end: subrange.1,
            duration,
            transition_duration,
            start_position,
            animation_index,
            playback_type,
            direction,
            smooth_transition,
            default_start,
            timing_mode,
            looping,
            animation,
        }
    }

    /// Creates a controller (`func_8008AD80`, which allocates it, and
    /// `func_8008B518`, which sets it up): not playing, the whole range
    /// forward from the default start, a duration of [`NEW_DURATION_SECONDS`],
    /// the smooth transition of [`DEFAULT_TRANSITION_SECONDS`], looping, and
    /// an animation object in [`PoseMode::Triple`] with its slots claimed from
    /// `cache`. The timing mode is intro-sync when the default mode flag is
    /// set.
    #[doc(alias = "func_8008AD80")]
    #[doc(alias = "func_8008B518")]
    pub fn new(cache: &mut PoseCache, settings: &AnimationSettings) -> Self {
        let animation = AnimationInstance::new(PoseMode::Triple, cache);
        let mut controller = AnimationController {
            timer: 0.0,
            subrange_start: 0.0,
            subrange_end: 0.0,
            duration: 0.0,
            transition_duration: 0.0,
            start_position: 0.0,
            animation_index: 0,
            playback_type: PlaybackType::None,
            direction: Direction::Backward,
            smooth_transition: false,
            default_start: true,
            timing_mode: Self::default_timing_mode(settings),
            looping: true,
            animation,
        };
        controller.set_subrange(0.0, 1.0);
        controller.set_duration(NEW_DURATION_SECONDS);
        controller.set_transition_duration(DEFAULT_TRANSITION_SECONDS);
        controller.set_smooth_transition(true);
        controller.set_direction(Direction::Forward);
        controller
    }

    /// The timing mode a new or reset controller gets.
    fn default_timing_mode(settings: &AnimationSettings) -> TimingMode {
        if settings.default_mode_flag() != 0 {
            TimingMode::IntroSync
        } else {
            TimingMode::Frame
        }
    }

    /// Gives the controller's pose slots back to the cache and drops the
    /// controller (`func_8008ADBC`, `func_8008B5E8`).
    #[doc(alias = "func_8008ADBC")]
    #[doc(alias = "func_8008B5E8")]
    pub fn free(self, cache: &mut PoseCache, env: &mut E) {
        self.animation.release_slots(cache, env);
    }

    /// Defragments the controller's block (`func_8008AEB4`): nothing, since
    /// there is no defragmenting heap (D-20).
    #[doc(alias = "func_8008AEB4")]
    pub fn defragment(&mut self) {}

    /// The time step for the controller's timing mode, in seconds
    /// (`func_8008A990`).
    #[doc(alias = "func_8008A990")]
    pub fn step_seconds(&self, timing: &mut impl ControllerTiming) -> f32 {
        match self.timing_mode {
            TimingMode::Frame | TimingMode::Unassigned => timing.frame_delta(),
            TimingMode::FixedThirtieth => FIXED_STEP_SECONDS,
            TimingMode::IntroSync => timing.intro_sync_delta(),
        }
    }

    /// Advances the blend factor of the transition from the previous
    /// animation by the time step over the transition's duration; at 1 the
    /// animation object is told that the transition has finished
    /// (`func_8008AA0C`). Nothing happens without the smooth transition or
    /// once the blend has reached 1.
    #[doc(alias = "func_8008AA0C")]
    pub fn advance_transition(&mut self, timing: &mut impl ControllerTiming) {
        if self.smooth_transition {
            let mut blend = self.animation.blend();
            if blend < 1.0 {
                blend += self.step_seconds(timing) / self.transition_duration;
                if blend >= 1.0 {
                    self.animation.mark_transition_finished();
                    blend = 1.0;
                }
                self.animation.set_blend(blend);
            }
        }
    }

    /// The signed step of the timer for one update: the time step over the
    /// duration, negative when the timer runs backward.
    fn signed_step(&self, timing: &mut impl ControllerTiming) -> f32 {
        let step = self.step_seconds(timing) / self.duration;
        match self.direction {
            Direction::Forward => step,
            Direction::Backward => -step,
        }
    }

    /// Plays [`PlaybackType::Loop`]: the timer wraps around the whole range
    /// (`func_8008AAC0`).
    #[doc(alias = "func_8008AAC0")]
    pub fn advance_looping(&mut self, timing: &mut impl ControllerTiming) {
        self.advance_transition(timing);
        self.timer = self.animation.timer();
        let step = self.signed_step(timing);
        let mut new_timer = self.timer + step;
        if new_timer < 0.0 {
            new_timer += 1.0;
        }
        new_timer -= truncate_to_i32(new_timer) as f32;
        self.animation.set_timer(new_timer);
    }

    /// Plays [`PlaybackType::LoopSubrange`]: the timer wraps around the
    /// subrange when it reaches the end (`func_8008AB84`).
    #[doc(alias = "func_8008AB84")]
    pub fn advance_subrange_looping(&mut self, timing: &mut impl ControllerTiming) {
        self.advance_transition(timing);
        self.timer = self.animation.timer();
        let step = self.signed_step(timing);
        let mut position = self.timer + step;
        if self.subrange_end <= position {
            let range = self.subrange_end - self.subrange_start;
            let phase = (position - self.subrange_start) / range;
            position = self.subrange_start + (phase - truncate_to_i32(phase) as f32) * range;
        }
        self.animation.set_timer(position);
    }

    /// Plays [`PlaybackType::Once`]: the timer stops at 0, at the end of the
    /// subrange or at [`LAST_TIMER`], and the playback type becomes
    /// [`PlaybackType::Stopped`] (`func_8008AC4C`).
    #[doc(alias = "func_8008AC4C")]
    pub fn advance_once(&mut self, timing: &mut impl ControllerTiming) {
        self.advance_transition(timing);
        self.timer = self.animation.timer();
        let step = self.signed_step(timing);
        let mut new_timer = self.timer + step;
        if new_timer < 0.0 {
            new_timer = 0.0;
            self.set_playback_type(PlaybackType::Stopped);
        } else if new_timer > self.subrange_end || new_timer > LAST_TIMER {
            if new_timer > self.subrange_end {
                new_timer = self.subrange_end;
            }
            if new_timer > LAST_TIMER {
                new_timer = LAST_TIMER;
            }
            self.set_playback_type(PlaybackType::Stopped);
        } else {
            new_timer -= truncate_to_i32(new_timer) as f32;
        }
        self.animation.set_timer(new_timer);
    }

    /// The per-frame update: moves the timer as the playback type says and
    /// passes the looping flag to the animation object (`func_8008ADE4`). A
    /// stopped controller only advances its transition.
    #[doc(alias = "func_8008ADE4")]
    pub fn update(&mut self, timing: &mut impl ControllerTiming) {
        match self.playback_type {
            PlaybackType::Once => {
                self.advance_once(timing);
                self.animation.set_use_span(self.looping);
            }
            PlaybackType::Loop => {
                self.advance_looping(timing);
                self.animation.set_use_span(self.looping);
            }
            PlaybackType::LoopSubrange => {
                self.advance_subrange_looping(timing);
                self.animation.set_use_span(self.looping);
            }
            PlaybackType::Stopped => {
                self.advance_transition(timing);
                self.animation.set_use_span(self.looping);
            }
            PlaybackType::None => {}
        }
    }

    /// Sets the index of the animation that [`AnimationController::start`]
    /// plays (`anctrl_setIndex`).
    #[doc(alias = "anctrl_setIndex")]
    pub fn set_animation_index(&mut self, animation_index: i16) {
        self.animation_index = animation_index;
    }

    /// The animation object (`func_8008AEDC`: the address 0x1C bytes into the
    /// controller).
    #[doc(alias = "func_8008AEDC")]
    pub fn animation(&self) -> &AnimationInstance<E> {
        &self.animation
    }

    /// The animation object, for the owner to set up.
    pub fn animation_mut(&mut self) -> &mut AnimationInstance<E> {
        &mut self.animation
    }

    /// Sets the post-process callback of the animation object
    /// (`func_8008AEE4`).
    #[doc(alias = "func_8008AEE4")]
    pub fn set_pose_callback(&mut self, callback: Option<PostProcess<E>>) {
        self.animation.set_callback(callback);
    }

    /// Sets the argument the callback gets (`func_8008AF04`).
    #[doc(alias = "func_8008AF04")]
    pub fn set_pose_callback_argument(&mut self, argument: i32) {
        self.animation.set_callback_argument(argument);
    }

    /// Resets the controller for a new animation: looping, from the default
    /// start, timer and start position 0, the smooth transition on, the
    /// whole range, a duration of [`RESET_DURATION_SECONDS`], the transition
    /// of [`DEFAULT_TRANSITION_SECONDS`], forward, and the timing mode of a
    /// new controller (`anctrl_reset`). The looping flag stays.
    #[doc(alias = "anctrl_reset")]
    pub fn reset(&mut self, settings: &AnimationSettings) {
        self.playback_type = PlaybackType::Loop;
        self.default_start = true;
        self.timer = 0.0;
        self.start_position = 0.0;
        self.set_smooth_transition(true);
        self.set_subrange(0.0, 1.0);
        self.set_duration(RESET_DURATION_SECONDS);
        self.set_transition_duration(DEFAULT_TRANSITION_SECONDS);
        self.set_direction(Direction::Forward);
        self.set_timing_mode(Self::default_timing_mode(settings).code().into());
    }

    /// Puts the animation's timer at the start: 0 going forward and
    /// [`LAST_TIMER`] going backward from the default start, else the start
    /// position; the controller's timer follows (`func_8008AFCC`).
    #[doc(alias = "func_8008AFCC")]
    pub fn set_start_position(&mut self) {
        if self.default_start {
            if self.direction == Direction::Forward {
                self.animation.set_timer(0.0);
            } else {
                self.animation.set_timer(LAST_TIMER);
            }
        } else {
            self.animation.set_timer(self.start_position);
        }
        self.timer = self.animation.timer();
    }

    /// Starts the animation at the controller's index (`anctrl_start`). With
    /// the smooth transition and an animation already playing, the new one
    /// fades in from the old (blend 0); otherwise it starts at once (blend
    /// 1).
    #[doc(alias = "anctrl_start")]
    pub fn start(&mut self) {
        if self.smooth_transition && self.animation.animation_id() != 0 {
            self.animation.request_pose_swap();
            self.animation.set_animation_id(self.animation_index);
            self.set_start_position();
            self.animation.set_blend(0.0);
        } else {
            self.animation.request_pose_reset();
            self.animation.set_animation_id(self.animation_index);
            self.set_start_position();
            self.animation.set_blend(1.0);
        }
    }

    /// Sets the animation object's timer (`func_8008B10C`).
    #[doc(alias = "func_8008B10C")]
    pub fn set_animation_timer(&mut self, timer: f32) {
        self.animation.set_timer(timer);
    }

    /// Sets the playback type; once and stopped clear the looping flag, loop
    /// and loop-subrange set it (`anctrl_setPlaybackType`).
    #[doc(alias = "anctrl_setPlaybackType")]
    pub fn set_playback_type(&mut self, playback_type: PlaybackType) {
        self.playback_type = playback_type;
        match playback_type {
            PlaybackType::Once | PlaybackType::Stopped => self.looping = false,
            PlaybackType::Loop | PlaybackType::LoopSubrange => self.looping = true,
            PlaybackType::None => {}
        }
    }

    /// Sets the direction (`func_8008B188`).
    #[doc(alias = "func_8008B188")]
    pub fn set_direction(&mut self, direction: Direction) {
        self.direction = direction;
    }

    /// Switches the smooth transition from the previous animation on or off
    /// (`anctrl_setSmoothTransition`).
    #[doc(alias = "anctrl_setSmoothTransition")]
    pub fn set_smooth_transition(&mut self, smooth: bool) {
        self.smooth_transition = smooth;
    }

    /// Sets the duration of one run in seconds (`anctrl_setDuration`).
    #[doc(alias = "anctrl_setDuration")]
    pub fn set_duration(&mut self, duration: f32) {
        self.duration = duration;
    }

    /// Sets the duration of the transition in seconds (`func_8008B1C8`).
    #[doc(alias = "func_8008B1C8")]
    pub fn set_transition_duration(&mut self, transition_duration: f32) {
        self.transition_duration = transition_duration;
    }

    /// Sets the subrange: the fractional parts of `start` and `end`, but an
    /// end of exactly 1 stays 1 (`anctrl_setSubrange`).
    #[doc(alias = "anctrl_setSubrange")]
    pub fn set_subrange(&mut self, start: f32, end: f32) {
        self.subrange_start = start - truncate_to_i32(start) as f32;
        if end != 1.0 {
            self.subrange_end = end - truncate_to_i32(end) as f32;
        } else {
            self.subrange_end = end;
        }
    }

    /// The subrange's start and end (`func_8008B238`).
    #[doc(alias = "func_8008B238")]
    pub fn subrange(&self) -> (f32, f32) {
        (self.subrange_start, self.subrange_end)
    }

    /// Sets the start position and turns the default start off
    /// (`anctrl_setStart`).
    #[doc(alias = "anctrl_setStart")]
    pub fn set_start(&mut self, start: f32) {
        self.default_start = false;
        self.start_position = start;
    }

    /// The asset id of the animation the animation object plays
    /// (`anctrl_getIndex`).
    #[doc(alias = "anctrl_getIndex")]
    pub fn animation_id(&self) -> i32 {
        self.animation.animation_id()
    }

    /// The playback type (`anctrl_getPlaybackType`).
    #[doc(alias = "anctrl_getPlaybackType")]
    pub fn playback_type(&self) -> PlaybackType {
        self.playback_type
    }

    /// The direction (`func_8008B28C`).
    #[doc(alias = "func_8008B28C")]
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// Whether the smooth transition is on (`func_8008B29C`).
    #[doc(alias = "func_8008B29C")]
    pub fn smooth_transition(&self) -> bool {
        self.smooth_transition
    }

    /// The duration of one run in seconds (`func_8008B2AC`).
    #[doc(alias = "func_8008B2AC")]
    pub fn duration(&self) -> f32 {
        self.duration
    }

    /// The animation object's timer (`anctrl_getAnimTimer`).
    #[doc(alias = "anctrl_getAnimTimer")]
    pub fn animation_timer(&self) -> f32 {
        self.animation.timer()
    }

    /// The controller's own timer: the animation's at the last update
    /// (`func_8008B2D4`).
    #[doc(alias = "func_8008B2D4")]
    pub fn timer(&self) -> f32 {
        self.timer
    }

    /// Sets the controller's own timer (`func_8008B2DC`).
    #[doc(alias = "func_8008B2DC")]
    pub fn set_timer(&mut self, timer: f32) {
        self.timer = timer;
    }

    /// Sets the timing mode; the lowest two bits of `timing_mode` count
    /// (`func_8008B2E8`).
    #[doc(alias = "func_8008B2E8")]
    pub fn set_timing_mode(&mut self, timing_mode: u32) {
        self.timing_mode = TimingMode::from_code(timing_mode);
    }

    /// The timing mode.
    pub fn timing_mode(&self) -> TimingMode {
        self.timing_mode
    }

    /// The duration of the transition from the previous animation in
    /// seconds.
    pub fn transition_duration(&self) -> f32 {
        self.transition_duration
    }

    /// The start position, used when the default start is off.
    pub fn start_position(&self) -> f32 {
        self.start_position
    }

    /// The index of the animation that [`AnimationController::start`]
    /// plays.
    pub fn animation_index(&self) -> i16 {
        self.animation_index
    }

    /// Whether the animation starts at the default start (0 forward, just
    /// under 1 backward) and not at the start position.
    pub fn default_start(&self) -> bool {
        self.default_start
    }

    /// Evaluates the animation into the pose (`func_8008B304`).
    #[doc(alias = "func_8008B304")]
    pub fn evaluate(&mut self, cache: &mut PoseCache, env: &mut E) {
        self.animation.evaluate(cache, env);
    }

    /// Whether the playback type is [`PlaybackType::Stopped`]
    /// (`anctrl_isStopped`).
    #[doc(alias = "anctrl_isStopped")]
    pub fn is_stopped(&self) -> bool {
        self.playback_type == PlaybackType::Stopped
    }

    /// Whether the timer has passed `target` since the last update
    /// (`anctrl_isAt`): between the controller's timer, the animation's
    /// timer at the last update, and the animation's timer now, in the
    /// direction of play, wrapping around the end. False when the timer did
    /// not move.
    #[doc(alias = "anctrl_isAt")]
    pub fn has_passed(&self, target: f32) -> bool {
        let animation_timer = self.animation.timer();
        if animation_timer == self.timer {
            return false;
        }
        if self.direction == Direction::Forward {
            if self.timer < animation_timer {
                self.timer <= target && target < animation_timer
            } else {
                self.timer <= target || target < animation_timer
            }
        } else if animation_timer < self.timer {
            target <= self.timer && animation_timer < target
        } else {
            target <= self.timer || animation_timer < target
        }
    }

    /// Sets the looping flag (`func_8008B4A8`); the original keeps the lowest
    /// bit of its argument.
    #[doc(alias = "func_8008B4A8")]
    pub fn set_looping(&mut self, looping: bool) {
        self.looping = looping;
    }

    /// The looping flag (`func_8008B4C4`).
    #[doc(alias = "func_8008B4C4")]
    pub fn looping(&self) -> bool {
        self.looping
    }

    /// The current pose buffer (`func_8008B4D4`).
    #[doc(alias = "func_8008B4D4")]
    pub fn current_pose(&self, cache: &mut PoseCache, env: &mut E) -> E::Buffer {
        self.animation.current_pose(cache, env)
    }

    /// The bytes the controller takes in the original (`func_8008B4F4`): 0x3C.
    #[doc(alias = "func_8008B4F4")]
    pub const fn byte_size() -> i32 {
        CONTROLLER_BYTE_SIZE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::fake::{Call, Fake};
    use crate::animation::instance::PoseCommand;

    fn controller() -> (AnimationController<Fake>, PoseCache, Fake) {
        let mut cache = PoseCache::new();
        cache.initialise();
        let controller = AnimationController::new(&mut cache, &AnimationSettings::new(0));
        let env = Fake {
            delta: 0.1,
            intro: 0.05,
            ..Fake::default()
        };
        (controller, cache, env)
    }

    #[test]
    fn a_new_controller_has_the_defaults_of_the_original() {
        let (controller, mut cache, _) = controller();
        assert_eq!(controller.playback_type(), PlaybackType::None);
        assert_eq!(controller.direction(), Direction::Forward);
        assert!(controller.smooth_transition());
        assert!(controller.looping());
        assert_eq!(controller.duration(), 2.1234);
        assert_eq!(controller.subrange(), (0.0, 1.0));
        assert_eq!(controller.timing_mode(), TimingMode::Frame);
        assert_eq!(cache.entries().iter().filter(|entry| entry.used).count(), 3);
        let intro = AnimationController::<Fake>::new(&mut cache, &AnimationSettings::new(1));
        assert_eq!(intro.timing_mode(), TimingMode::IntroSync);
        assert_eq!(AnimationController::<Fake>::byte_size(), 0x3C);
    }

    #[test]
    fn each_timing_mode_asks_its_own_source() {
        let (mut controller, _, mut env) = controller();
        assert_eq!(controller.step_seconds(&mut env), 0.1);
        controller.set_timing_mode(1);
        assert_eq!(controller.step_seconds(&mut env), FIXED_STEP_SECONDS);
        controller.set_timing_mode(2);
        assert_eq!(controller.step_seconds(&mut env), 0.05);
        controller.set_timing_mode(3);
        assert_eq!(controller.step_seconds(&mut env), 0.1);
        assert_eq!(
            env.calls,
            vec![Call::FrameDelta, Call::IntroSync, Call::FrameDelta]
        );
    }

    #[test]
    fn looping_wraps_around_the_whole_range_in_both_directions() {
        let (mut controller, _, mut env) = controller();
        controller.set_duration(1.0);
        controller.set_playback_type(PlaybackType::Loop);
        controller.set_animation_timer(0.95);
        controller.update(&mut env);
        assert!((controller.animation_timer() - 0.05).abs() < 1e-6);
        assert!(controller.animation().use_span());
        controller.set_direction(Direction::Backward);
        controller.set_animation_timer(0.05);
        controller.update(&mut env);
        assert!((controller.animation_timer() - 0.95).abs() < 1e-6);
    }

    #[test]
    fn a_run_once_stops_at_the_end_and_clears_the_looping_flag() {
        let (mut controller, _, mut env) = controller();
        controller.set_duration(1.0);
        controller.set_playback_type(PlaybackType::Once);
        assert!(!controller.looping());
        controller.set_animation_timer(0.95);
        controller.update(&mut env);
        assert_eq!(controller.animation_timer(), LAST_TIMER);
        assert!(controller.is_stopped());
        assert!(!controller.animation().use_span());
    }

    #[test]
    fn a_run_once_backward_stops_at_zero() {
        let (mut controller, _, mut env) = controller();
        controller.set_duration(1.0);
        controller.set_direction(Direction::Backward);
        controller.set_playback_type(PlaybackType::Once);
        controller.set_animation_timer(0.05);
        controller.update(&mut env);
        assert_eq!(controller.animation_timer(), 0.0);
        assert!(controller.is_stopped());
    }

    #[test]
    fn a_run_once_stops_at_the_end_of_the_subrange() {
        let (mut controller, _, mut env) = controller();
        controller.set_duration(1.0);
        controller.set_subrange(0.0, 0.5);
        controller.set_playback_type(PlaybackType::Once);
        controller.set_animation_timer(0.45);
        controller.update(&mut env);
        assert_eq!(controller.animation_timer(), 0.5);
        assert!(controller.is_stopped());
    }

    #[test]
    fn the_subrange_loop_wraps_around_the_subrange() {
        let (mut controller, _, mut env) = controller();
        controller.set_duration(1.0);
        controller.set_subrange(0.25, 0.75);
        controller.set_playback_type(PlaybackType::LoopSubrange);
        controller.set_animation_timer(0.7);
        controller.update(&mut env);
        // 0.7 + 0.1 = 0.8 is 0.05 past the end: 0.25 + 0.05.
        assert!((controller.animation_timer() - 0.3).abs() < 1e-5);
    }

    #[test]
    fn a_stopped_controller_only_advances_the_transition() {
        let (mut controller, _, mut env) = controller();
        controller.set_playback_type(PlaybackType::Stopped);
        controller.set_animation_timer(0.4);
        controller.animation_mut().set_blend(0.5);
        controller.set_transition_duration(1.0);
        controller.update(&mut env);
        assert_eq!(controller.animation_timer(), 0.4);
        assert!((controller.animation().blend() - 0.6).abs() < 1e-6);
        controller.animation_mut().set_blend(0.95);
        controller.update(&mut env);
        assert_eq!(controller.animation().blend(), 1.0);
        assert!(controller.animation().transition_finished());
    }

    #[test]
    fn a_controller_without_a_playback_type_does_nothing() {
        let (mut controller, _, mut env) = controller();
        controller.animation_mut().set_blend(0.5);
        controller.update(&mut env);
        assert_eq!(controller.animation().blend(), 0.5);
        assert!(env.calls.is_empty());
    }

    #[test]
    fn start_plays_at_once_without_an_animation_and_fades_in_with_one() {
        let (mut controller, _, _) = controller();
        controller.set_animation_index(12);
        controller.start();
        assert_eq!(controller.animation_id(), 12);
        assert_eq!(controller.animation().blend(), 1.0);
        assert_eq!(controller.animation().command(), PoseCommand::ResetPose);
        controller.set_animation_index(13);
        controller.start();
        assert_eq!(controller.animation_id(), 13);
        assert_eq!(controller.animation().blend(), 0.0);
        assert_eq!(controller.animation().command(), PoseCommand::SwapPoses);
        controller.set_smooth_transition(false);
        controller.start();
        assert_eq!(controller.animation().blend(), 1.0);
    }

    #[test]
    fn the_start_position_is_the_default_end_or_the_given_one() {
        let (mut controller, _, _) = controller();
        controller.set_start_position();
        assert_eq!(controller.animation_timer(), 0.0);
        controller.set_direction(Direction::Backward);
        controller.set_start_position();
        assert_eq!(controller.animation_timer(), LAST_TIMER);
        assert_eq!(controller.timer(), LAST_TIMER);
        controller.set_start(0.4);
        controller.set_start_position();
        assert_eq!(controller.animation_timer(), 0.4);
        assert!(!controller.default_start());
    }

    #[test]
    fn the_subrange_keeps_the_fraction_and_an_end_of_one() {
        let (mut controller, _, _) = controller();
        controller.set_subrange(2.25, 1.0);
        assert_eq!(controller.subrange(), (0.25, 1.0));
        controller.set_subrange(0.5, 3.75);
        assert_eq!(controller.subrange(), (0.5, 0.75));
    }

    #[test]
    fn has_passed_follows_the_direction_and_the_wrap() {
        let (mut controller, _, _) = controller();
        controller.set_timer(0.2);
        controller.set_animation_timer(0.2);
        assert!(!controller.has_passed(0.2));
        controller.set_animation_timer(0.4);
        assert!(controller.has_passed(0.3));
        assert!(controller.has_passed(0.2));
        assert!(!controller.has_passed(0.4));
        assert!(!controller.has_passed(0.1));
        // A wrap: from 0.9 round to 0.1.
        controller.set_timer(0.9);
        controller.set_animation_timer(0.1);
        assert!(controller.has_passed(0.95));
        assert!(controller.has_passed(0.05));
        assert!(!controller.has_passed(0.5));
        controller.set_direction(Direction::Backward);
        controller.set_timer(0.4);
        controller.set_animation_timer(0.2);
        assert!(controller.has_passed(0.3));
        assert!(controller.has_passed(0.4));
        assert!(!controller.has_passed(0.2));
    }

    #[test]
    fn the_playback_type_setter_sets_the_looping_flag() {
        let (mut controller, _, _) = controller();
        for (playback_type, looping) in [
            (PlaybackType::Once, false),
            (PlaybackType::Loop, true),
            (PlaybackType::Stopped, false),
            (PlaybackType::LoopSubrange, true),
        ] {
            controller.set_playback_type(playback_type);
            assert_eq!(controller.looping(), looping);
        }
        controller.set_playback_type(PlaybackType::None);
        assert!(controller.looping());
        assert_eq!(PlaybackType::from_code(5), None);
        assert_eq!(PlaybackType::from_code(4), Some(PlaybackType::LoopSubrange));
    }

    #[test]
    fn reset_restores_the_play_settings_but_keeps_the_looping_flag() {
        let (mut controller, _, _) = controller();
        controller.set_playback_type(PlaybackType::Once);
        controller.set_duration(9.0);
        controller.set_direction(Direction::Backward);
        controller.set_smooth_transition(false);
        controller.set_start(0.5);
        controller.set_timer(0.7);
        controller.reset(&AnimationSettings::new(3));
        assert_eq!(controller.playback_type(), PlaybackType::Loop);
        assert_eq!(controller.duration(), RESET_DURATION_SECONDS);
        assert_eq!(controller.direction(), Direction::Forward);
        assert!(controller.smooth_transition());
        assert!(controller.default_start());
        assert_eq!(controller.timer(), 0.0);
        assert_eq!(controller.start_position(), 0.0);
        assert_eq!(controller.timing_mode(), TimingMode::IntroSync);
        // `anctrl_reset` does not touch the looping flag.
        assert!(!controller.looping());
    }

    #[test]
    fn freeing_a_controller_gives_its_slots_back() {
        let (mut controller, mut cache, mut env) = controller();
        controller.animation_mut().set_animation_id(2);
        controller.evaluate(&mut cache, &mut env);
        let pose = controller.current_pose(&mut cache, &mut env);
        assert_eq!(pose, 1);
        controller.free(&mut cache, &mut env);
        assert!(cache.entries().iter().all(|entry| !entry.used));
        assert!(env.calls.contains(&Call::Release(1)));
    }

    #[test]
    fn the_looping_flag_and_the_callback_setters_are_plain_stores() {
        let (mut controller, _, _) = controller();
        controller.set_looping(false);
        assert!(!controller.looping());
        controller.set_looping(true);
        assert!(controller.looping());
        controller.set_pose_callback_argument(7);
        assert_eq!(controller.animation().callback_argument(), 7);
        controller.set_pose_callback(None);
        assert!(controller.animation().callback().is_none());
        controller.defragment();
    }
}
