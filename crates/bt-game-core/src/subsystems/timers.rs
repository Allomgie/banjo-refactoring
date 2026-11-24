//! The shared countdown slots shown on the HUD (`g2/timers.md`).
//!
//! Ports the timer part of `core2/1EA78C0.c`: the nine countdowns of the game
//! (slot 1 is the air meter of `actors::player::vitals`). A timer runs while
//! its enable count is above 0, it is not paused, not held for this frame and
//! its slot's gates allow it (a cutscene, a locked player, frozen input, a
//! walking drone, by the slot's gate bits). It counts the frame time down to
//! 0, then calls its expiry hook once and stops; its displayed value (whole
//! steps of a maximum) goes to the HUD counter of the slot. Timers with
//! sounds play a rising tick between 5 and 1 seconds and an alarm below 1.
//!
//! Wave 4b's step K0-D declared the shared items: the timer id [`TimerSlot`]
//! (T27) and the expiry id [`TimerExpiry`] (T5), the state [`Timers`] (S9; not
//! generic: the expiry hook is an id that `bt_game` maps to its function,
//! P3-21) with its records [`Timer`], [`TimerConfig`] and [`TimerGates`], the
//! state trait [`TimerState`] (F9) and the service trait [`TimerWorld`] (F28
//! and the methods the plans add by R-up). This file holds the 26 functions
//! the plan assigns to the module, as free functions over the world (the
//! concrete `World` forwards the methods of [`TimerWorld`] to
//! [`update_timers`], [`hold_timer`], [`enable_timer`], [`start_timer`],
//! [`timer_display`], [`timer_running`] and [`timer_expired`]).
//!
//! # Original globals
//!
//! - `D_8012B030` (nine slots of 0x20 bytes and two sound bytes behind them)
//!   is [`Timers::slots`], [`Timers::alarm_sound`] and
//!   [`Timers::tick_sound_on`].
//! - `D_8011AA30` (nine rows of 6 bytes) is [`Timers::config`]: ROM content
//!   (R-1.10), loaded by `bt_game`.
//! - `D_8011AA68`, the preset of the alarm sound, is ROM content too. The
//!   sound call takes it as a sound script of the table the world loads
//!   ([`TIMER_ALARM_PRESET`]).
//!
//! # Equivalence decisions
//!
//! - **\[E\]** The slot getter `func_800CE3E0` is [`timer`] and
//!   [`timer_mut`]; a slot outside 0 to 8 addresses past the table in the
//!   original (the sound bytes and beyond). The port panics, "timers: no
//!   timer", a glitch candidate (G16; the callers pass constants and the
//!   slots of their own tables).
//! - **\[E\]** The expiry hook is an id and its argument ([`TimerExpiryCall`],
//!   P3-21). `func_800CE628` clears both before it calls the hook (so the
//!   hook can set a new one) and stores the enable count 0 after the call:
//!   [`update_timers`] takes the pair out of the slot, calls
//!   [`TimerWorld::run_timer_expiry`] and then clears the count. A slot
//!   without a hook keeps no argument; the original's argument word of such
//!   a slot is not read by any function, so the adapter does not compare it.
//! - **\[E\]** The enable count is an `i8` that a caller raises by one per
//!   call: 128 calls wrap it negative and stop the timer (G17). The count
//!   goes down by one unless it is 0; the wrap of `-128` to 127 is reproduced
//!   (`wrapping_sub`).
//! - **\[D\]** The K&R definitions `func_800CE3E0`, `func_800CE438` and
//!   `func_800CEC94`, and the callers of the slot getter and of
//!   `func_800CEA60` without an argument (`func_800CE864`, `func_800CE95C`,
//!   `func_800CE980`, `func_800CEA60`, `func_800CEA84`, `func_800CEAA8`,
//!   `func_800CEAD0`) leave the slot in its argument register; the port
//!   passes it. `func_800CEB54` is `int` without a `return` and leaves the
//!   answer of `func_800CEB08` in the result register, which three callers
//!   test: [`timer_crossed_time`] returns it. `func_800CE980` and
//!   `func_800CE9E8` are `int` without a `return`; no caller reads a result.
//! - **\[E\]** The four gate conditions are asked once per update and once
//!   per [`show_timer`]; [`timer_allowed`] takes them as a value
//!   ([`GateConditions`]; the original passes four `int`s).
//! - **\[E\]** The tick loop is a music track ([`TICK_SOUND`]); its pitch is
//!   the track's tempo (`func_800FCD14`). The alarm is a sound source: the
//!   world's `run_sound_script` returns the source, whose number is the
//!   byte stored in [`Timers::alarm_sound`] (0 means none).
//!
//! # Service methods
//!
//! The functions reach the other modules through their service traits
//! (R-reach): the HUD counters ([`UiWorld`]), the world's state
//! ([`ManagerWorld::world_state`]), the main player and its three conditions
//! ([`PlayerWorld`]), the cutscene ([`CutsceneWorld::in_cutscene`]), the
//! sounds ([`SoundWorld`], [`MusicWorld`]) and the hook ([`TimerWorld`]). The
//! frame time is state (`EngineWorld::frame_time`). Step `rest_timers` added
//! `PlayerWorld::{is_locked, input_frozen, is_walking_as_drone}` and
//! `MusicWorld::{stop_track, set_track_tempo}` (D-4b-5).
//!
//! [`UiWorld`]: crate::subsystems::ui::UiWorld
//! [`ManagerWorld::world_state`]: crate::world::manager::ManagerWorld::world_state
//! [`PlayerWorld`]: crate::actors::framework::world::PlayerWorld
//! [`CutsceneWorld::in_cutscene`]: crate::subsystems::cutscene::CutsceneWorld::in_cutscene
//! [`SoundWorld`]: crate::actors::framework::world::SoundWorld
//! [`MusicWorld`]: crate::actors::framework::world::MusicWorld

use crate::actors::framework::world::{
    EngineWorld, MusicWorld, PartyWorld, PlayerWorld, SoundScriptRef, SoundWorld,
};
use crate::actors::player::PlayerSlot;
use crate::subsystems::cutscene::CutsceneWorld;
use crate::subsystems::ui::{HudItem, UiWorld};
use crate::world::manager::{ManagerWorld, WorldState};
use bt_audio::sfx::SourceId;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;

/// One of the nine game timers (T27; O2). 1 is the air meter, 2 the Golden
/// Goliath's countdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimerSlot(pub i32);

impl TimerSlot {
    /// The number of timers.
    pub const COUNT: usize = 9;
    /// The air meter (`actors::player::vitals`).
    pub const AIR: TimerSlot = TimerSlot(1);
    /// The Golden Goliath's countdown (P4-05: Q-4dT3-9).
    pub const GOLIATH: TimerSlot = TimerSlot(2);
}

/// T5 \[fixed, Q-4b2-29, P3-21: §E Q-5a1-9 (b)\]. The expiry hook as an id:
/// the core stores it, `bt_game` maps it to its function (as the kinds'
/// registry does) through `TimerWorld::run_timer_expiry`, and a kind
/// compares ids, not `fn` pointers. The owners of the functions declare
/// the ids (4c-2's `air_ran_out`, 5a-1's waterfall grill) with the
/// numbers of the plan's id table (APPLY_DECISIONS #15; 0 is not used).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimerExpiry(pub u16);

/// The expiry and its argument (+0x18, +0x1C).
pub type TimerExpiryCall = (TimerExpiry, i32);

/// S9 [fixed: the interface's slots and two sound bytes; the ROM table;
/// no longer generic, the hook being an id (P3-21)].
#[derive(Default)]
pub struct Timers {
    /// T1.
    pub slots: [Timer; 9],
    /// T2: the handle of the alarm sound (0 none).
    pub alarm_sound: u8,
    /// T2: the tick loop plays.
    pub tick_sound_on: bool,
    /// T3.
    pub config: [TimerConfig; 9],
}

/// T6 \[fixed\]. One timer (0x20 bytes).
#[derive(Default)]
pub struct Timer {
    /// +0x00, +0x04: seconds left, and before this frame's step.
    pub time: f32,
    pub previous_time: f32,
    /// +0x08, +0x0A: the displayed value before this step, and now.
    pub previous_display: i16,
    pub display: i16,
    /// +0x0C, +0x10: the time and the display that are full.
    pub max_time: f32,
    pub max_display: i16,
    /// +0x12: runs while above 0 (G17).
    pub enable_count: i8,
    /// +0x13: a caller's pause (the setter stores its argument, O1).
    pub paused: u8,
    /// +0x14: held for one frame (cleared by every update).
    pub held: u8,
    /// +0x15: the sounds play even when the gates stop the timer.
    pub sounds_when_gated: u8,
    /// +0x16: a tick or the alarm played in the last update.
    pub sounds_active: bool,
    /// +0x18, +0x1C.
    pub on_expiry: Option<TimerExpiryCall>,
}

/// T7 \[fixed\]. A slot's row of `D_8011AA30`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimerConfig {
    /// The HUD counter that shows the timer.
    pub hud_item: HudItem,
    /// Ticks and alarm (C6).
    pub has_sounds: bool,
    /// What stops the timer (T8).
    pub gates: TimerGates,
}

/// T8 \[fixed\]. The gate bits of a slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimerGates(pub u16);

impl TimerGates {
    /// Bit 0: a locked main player.
    pub const LOCKED: u16 = 0x1;
    /// Bit 1: frozen input.
    pub const INPUT_FROZEN: u16 = 0x2;
    /// Bit 2: a cutscene.
    pub const CUTSCENE: u16 = 0x4;
    /// Bit 3: a drone walking to its target.
    pub const DRONE_WALK: u16 = 0x8;
}

/// The tick loop's sound id (a literal of the code).
pub const TICK_SOUND: u32 = 0x92;

/// F9. The state trait (not generic: the expiry is an id, P3-21).
pub trait TimerState {
    /// The state of `subsystems::timers`, to read.
    fn timers(&self) -> &Timers;
    /// The state of `subsystems::timers`, to change.
    fn timers_mut(&mut self) -> &mut Timers;
}

/// Up-calls into `subsystems::timers` (4b's F28 with the methods the plans
/// add by R-up: P4-05, Q-4dT3-9 for the timers' other callers and P3-21 for
/// the expiry). 4a's row 24 (`call_after`) is not a method of this trait:
/// the timed queue is `bt_core::time`'s, reached through `EngineWorld`.
pub trait TimerWorld {
    /// `func_800CE628` (4b F28): only while the world plays: each running timer that its gate allows counts down by the frame's time; at 0 its hook is taken out and called with the slot and the argument, then the timer stops; display and sound follow.
    fn update_timers(&mut self);
    /// `func_800CE864` \[D\] (4b F28): sets the timer's hold byte to 1.
    fn hold_timer(&mut self, timer: TimerSlot);
    /// (R-up, P4-05: Q-4dT3-9; `g2/timers.md` F11): the enable count up by one, or down by one unless 0.
    fn enable_timer(&mut self, slot: TimerSlot, enable: bool);
    /// (R-up; F12): time, previous and maximum time and the three displays; no hook, no gated sounds.
    fn start_timer(&mut self, slot: TimerSlot, time: f32, display: i16);
    /// (R-up; F19): the displayed value of the timer.
    fn timer_display(&mut self, slot: TimerSlot) -> i16;
    /// (R-up; F20): whether the timer runs.
    fn timer_running(&mut self, slot: TimerSlot) -> bool;
    /// (R-up; F21): whether the timer has run out.
    fn timer_expired(&mut self, slot: TimerSlot) -> bool;
    /// (R-up, P3-21: Q-5a1-9 (b); `g2/timers.md` T5): calls the function the expiry id stands for with the slot and the argument. `bt_game` implements it as the `match` over the ids (as the registry of kinds does): the core stores ids, not `fn` pointers.
    fn run_timer_expiry(&mut self, expiry: TimerExpiry, slot: TimerSlot, argument: i32);
}

/// T4. The sound script of the alarm (`D_8011AA68`, ROM content): a place in
/// the table of sound scripts the world loads (O14), as the kit's scripts.
/// The number is this unit's own pick: the world's table fixes the real one
/// when `bt_game` loads it.
pub const TIMER_ALARM_PRESET: SoundScriptRef = SoundScriptRef(4);

/// The seconds between which the tick plays (exclusive on both ends).
const TICK_FROM_SECONDS: f32 = 1.0;
const TICK_TO_SECONDS: f32 = 5.0;
/// The tick's tempo at one second left; it rises by a quarter of this per
/// second above one.
const TICK_TEMPO_BASE: f32 = 200000.0;
/// The display is cut a little below its step, so that an exactly full timer
/// shows its maximum.
const DISPLAY_BIAS: f32 = 0.0001;

/// T9 \[preferred\]. What the gates test, asked once per update.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GateConditions {
    /// A cutscene runs ([`TimerGates::CUTSCENE`]).
    pub cutscene: bool,
    /// The main player is locked ([`TimerGates::LOCKED`]).
    pub locked: bool,
    /// The main player's input is frozen ([`TimerGates::INPUT_FROZEN`]).
    pub input_frozen: bool,
    /// The main player is a drone that walks ([`TimerGates::DRONE_WALK`]).
    pub drone_walk: bool,
}

/// What this unit needs of the world: every service its functions call.
pub trait TimersEnv:
    TimerState
    + TimerWorld
    + ManagerWorld
    + PlayerWorld
    + PartyWorld
    + CutsceneWorld
    + UiWorld
    + SoundWorld
    + MusicWorld
    + EngineWorld
{
}

impl<W> TimersEnv for W where
    W: TimerState
        + TimerWorld
        + ManagerWorld
        + PlayerWorld
        + PartyWorld
        + CutsceneWorld
        + UiWorld
        + SoundWorld
        + MusicWorld
        + EngineWorld
{
}

/// The index of a slot in the nine; G16 outside them.
fn index_of(slot: TimerSlot) -> usize {
    match usize::try_from(slot.0) {
        Ok(index) if index < TimerSlot::COUNT => index,
        _ => panic!("timers: no timer {}", slot.0),
    }
}

/// The slot's timer. The original's `func_800CE3E0` computes the address of
/// the slot (G16: a slot outside 0 to 8 addresses past the table, the sound
/// bytes and beyond; the port panics).
#[doc(alias = "func_800CE3E0")]
pub fn timer<W: TimerState>(world: &W, slot: TimerSlot) -> &Timer {
    &world.timers().slots[index_of(slot)]
}

/// The slot's timer, to change (`func_800CE3E0`, see [`timer`]).
#[doc(alias = "func_800CE3E0")]
pub fn timer_mut<W: TimerState>(world: &mut W, slot: TimerSlot) -> &mut Timer {
    &mut world.timers_mut().slots[index_of(slot)]
}

/// Shows the timer's display on the slot's HUD counter (`func_800CE3F4`).
#[doc(alias = "func_800CE3F4")]
pub fn show_timer_value<W: TimerState + UiWorld>(world: &mut W, slot: TimerSlot) {
    let item = world.timers().config[index_of(slot)].hud_item;
    let display = timer(world, slot).display;
    world.show_counter(item, i32::from(display) as u32, 0);
}

/// The time that the display stands for (linear in the maxima), then the
/// display on the counter (`func_800CE438`).
#[doc(alias = "func_800CE438")]
pub fn time_from_display<W: TimerState + UiWorld>(world: &mut W, slot: TimerSlot) {
    let timer = timer_mut(world, slot);
    timer.time = remap_clamped(
        f32::from(timer.display),
        0.0,
        f32::from(timer.max_display),
        0.0,
        timer.max_time,
    );
    show_timer_value(world, slot);
}

/// The display from the time (1 to the maximum plus 1, less a little,
/// truncated); shown if asked (`func_800CE49C`).
///
/// # Panics
///
/// A time the conversion cannot take (NaN, out of the `i32` range): the
/// console stops there (R-4.5b).
#[doc(alias = "func_800CE49C")]
pub fn update_display<W: TimerState + UiWorld>(world: &mut W, slot: TimerSlot, show: bool) {
    let timer = timer_mut(world, slot);
    let steps = remap_clamped(
        timer.time,
        0.0,
        timer.max_time,
        1.0,
        f32::from(timer.max_display) + 1.0,
    );
    timer.display = truncate_to_i32(steps - DISPLAY_BIAS) as i16;
    if show {
        show_timer_value(world, slot);
    }
}

/// Clears every timer but its maxima; the config stays (`func_800CE524`).
#[doc(alias = "func_800CE524")]
pub fn clear_timers<W: TimerState>(world: &mut W) {
    for timer in &mut world.timers_mut().slots {
        timer.previous_display = 0;
        timer.display = 0;
        timer.time = 0.0;
        timer.previous_time = 0.0;
        timer.sounds_active = false;
        timer.sounds_when_gated = 0;
        timer.held = 0;
        timer.enable_count = 0;
        timer.paused = 0;
        timer.on_expiry = None;
    }
}

/// Whether the slot's gates let its timer run: false if a gate of the slot
/// meets its condition (`func_800CE59C`).
#[doc(alias = "func_800CE59C")]
pub fn timer_allowed<W: TimerState>(
    world: &W,
    slot: TimerSlot,
    conditions: GateConditions,
) -> bool {
    let gates = world.timers().config[index_of(slot)].gates.0;
    let stopped_by = |condition: bool, gate: u16| condition && gates & gate != 0;
    !(stopped_by(conditions.cutscene, TimerGates::CUTSCENE)
        || stopped_by(conditions.locked, TimerGates::LOCKED)
        || stopped_by(conditions.input_frozen, TimerGates::INPUT_FROZEN)
        || stopped_by(conditions.drone_walk, TimerGates::DRONE_WALK))
}

/// The four conditions the gates test, asked in the original's order
/// (`func_800CE628` and `func_800CEBD8` ask them the same way; F27).
///
/// The plan's helper takes no slot; the original asks the main player
/// before the conditions, in `show_timer` also when nothing is shown, so the
/// caller asks it and passes it here.
fn gate_conditions<W: TimersEnv>(world: &mut W, player: PlayerSlot) -> GateConditions {
    let cutscene = world.in_cutscene();
    let locked = world.is_locked(player);
    let input_frozen = world.input_frozen(player);
    let drone_walk = world.is_walking_as_drone(player);
    GateConditions {
        cutscene,
        locked,
        input_frozen,
        drone_walk,
    }
}

/// The frame's step of every timer, while the game is played: each running
/// timer that its gates allow counts down by the frame's time, calls its hook
/// at 0 and stops; the display and the sounds follow; the hold ends
/// (`func_800CE628`).
#[doc(alias = "func_800CE628")]
pub fn update_timers<W: TimersEnv>(world: &mut W) {
    if world.world_state() != WorldState::PLAYING {
        return;
    }
    let player = world.main_player();
    let delta = world.frame_time().unclamped_delta();
    let conditions = gate_conditions(world, player);
    for index in 0..TimerSlot::COUNT {
        let slot = TimerSlot(index as i32);
        let allowed = timer_allowed(world, slot, conditions);
        let timer = timer_mut(world, slot);
        if timer.enable_count > 0 && timer.paused == 0 && timer.held == 0 && allowed {
            timer.previous_time = timer.time;
            timer.previous_display = timer.display;
            timer.time -= delta;
            if timer.time < 0.0 {
                timer.time = 0.0;
                // The hook and its argument are cleared before the call, so
                // the hook can set a new one; the count follows the call.
                if let Some((expiry, argument)) = timer.on_expiry.take() {
                    world.run_timer_expiry(expiry, slot, argument);
                }
                timer_mut(world, slot).enable_count = 0;
            }
            update_display(world, slot, true);
        }
        if world.timers().config[index].has_sounds {
            update_timer_sounds(world, slot, allowed);
        }
        timer_mut(world, slot).held = 0;
    }
}

/// Stops the alarm and the tick (`func_800CE7DC`).
#[doc(alias = "func_800CE7DC")]
pub fn stop_timer_sounds<W: TimerState + SoundWorld + MusicWorld>(world: &mut W) {
    let alarm = world.timers().alarm_sound;
    if alarm != 0 {
        world.finish_source(SourceId(alarm));
        world.timers_mut().alarm_sound = 0;
    }
    if world.timers().tick_sound_on {
        world.stop_track(TICK_SOUND as i32);
        world.timers_mut().tick_sound_on = false;
    }
}

/// Sets the caller's pause of a timer; the byte is stored as it is
/// (`func_800CE83C`).
#[doc(alias = "func_800CE83C")]
pub fn set_timer_paused<W: TimerState>(world: &mut W, slot: TimerSlot, paused: u8) {
    timer_mut(world, slot).paused = paused;
}

/// Holds a timer for this frame: its hold byte is 1 until the next update
/// (`func_800CE864`, \[D\]: the slot stays in the argument register).
#[doc(alias = "func_800CE864")]
pub fn hold_timer<W: TimerState>(world: &mut W, slot: TimerSlot) {
    timer_mut(world, slot).held = 1;
}

/// Counts the enable count up by one, or down by one unless it is 0
/// (`func_800CE88C`). G17: the 128th enabling wraps the count negative and
/// stops the timer; the wrap is reproduced.
#[doc(alias = "func_800CE88C")]
pub fn enable_timer<W: TimerState>(world: &mut W, slot: TimerSlot, enable: bool) {
    let timer = timer_mut(world, slot);
    if enable {
        timer.enable_count = timer.enable_count.wrapping_add(1);
    } else if timer.enable_count != 0 {
        timer.enable_count = timer.enable_count.wrapping_sub(1);
    }
}

/// Starts a timer: its time, previous and maximum time, the three displays,
/// no hook and no gated sounds (`func_800CE8D8`). The enable count stays.
#[doc(alias = "func_800CE8D8")]
pub fn start_timer<W: TimerState>(world: &mut W, slot: TimerSlot, time: f32, display: i16) {
    let timer = timer_mut(world, slot);
    timer.sounds_when_gated = 0;
    timer.on_expiry = None;
    timer.previous_display = display;
    timer.display = display;
    timer.max_display = display;
    timer.max_time = time;
    timer.previous_time = time;
    timer.time = time;
}

/// Stores the hook and its argument (`func_800CE928`; no `return` in the
/// original, no caller reads one).
#[doc(alias = "func_800CE928")]
pub fn set_timer_expiry<W: TimerState>(
    world: &mut W,
    slot: TimerSlot,
    expiry: Option<TimerExpiryCall>,
) {
    timer_mut(world, slot).on_expiry = expiry;
}

/// The hook of a timer, without its argument (`func_800CE95C`, \[D\]: the
/// slot stays in the argument register).
#[doc(alias = "func_800CE95C")]
pub fn timer_expiry<W: TimerState>(world: &W, slot: TimerSlot) -> Option<TimerExpiry> {
    timer(world, slot).on_expiry.map(|(expiry, _)| expiry)
}

/// Sets the time and the previous time (the maximum raised to it), then the
/// display from it, shown unless `skip_hud` (`func_800CE980`, \[D\]).
#[doc(alias = "func_800CE980")]
pub fn set_timer_time<W: TimerState + UiWorld>(
    world: &mut W,
    slot: TimerSlot,
    time: f32,
    skip_hud: bool,
) {
    let timer = timer_mut(world, slot);
    if timer.max_time < time {
        timer.max_time = time;
    }
    timer.previous_time = time;
    timer.time = time;
    update_display(world, slot, !skip_hud);
}

/// Sets both displays (the maximum raised to it), then the time from the
/// display (`func_800CE9E8`). The original's argument is an `int`; the port
/// takes the halfword both displays store.
#[doc(alias = "func_800CE9E8")]
pub fn set_timer_display<W: TimerState + UiWorld>(world: &mut W, slot: TimerSlot, display: i16) {
    let timer = timer_mut(world, slot);
    if timer.max_display < display {
        timer.max_display = display;
    }
    timer.previous_display = display;
    timer.display = display;
    time_from_display(world, slot);
}

/// Lets the timer's sounds play even when its gates stop it (`func_800CEA38`;
/// the byte is stored as it is).
#[doc(alias = "func_800CEA38")]
pub fn set_timer_sounds_when_gated<W: TimerState>(world: &mut W, slot: TimerSlot, on: u8) {
    timer_mut(world, slot).sounds_when_gated = on;
}

/// The seconds left (`func_800CEA60`, \[D\]: the slot stays in the argument
/// register).
#[doc(alias = "func_800CEA60")]
pub fn timer_time<W: TimerState>(world: &W, slot: TimerSlot) -> f32 {
    timer(world, slot).time
}

/// The displayed value (`func_800CEA84`, \[D\]).
#[doc(alias = "func_800CEA84")]
pub fn timer_display<W: TimerState>(world: &W, slot: TimerSlot) -> i16 {
    timer(world, slot).display
}

/// Whether the timer runs: its enable count is above 0 (`func_800CEAA8`,
/// \[D\]).
#[doc(alias = "func_800CEAA8")]
pub fn timer_running<W: TimerState>(world: &W, slot: TimerSlot) -> bool {
    timer(world, slot).enable_count > 0
}

/// Whether the time is exactly 0 (`func_800CEAD0`, \[D\]).
#[doc(alias = "func_800CEAD0")]
pub fn timer_expired<W: TimerState>(world: &W, slot: TimerSlot) -> bool {
    timer_time(world, slot) == 0.0
}

/// Whether the timer is enabled and its time went from at least `threshold`
/// to below it in this step (`func_800CEB08`).
#[doc(alias = "func_800CEB08")]
pub fn crossed_time(timer: &Timer, threshold: f32) -> bool {
    timer.enable_count != 0 && threshold <= timer.previous_time && timer.time < threshold
}

/// [`crossed_time`] for a slot (`func_800CEB54`, \[D\]: `int` without a
/// `return`, it leaves the answer of `func_800CEB08` in the result register
/// and three callers test it).
#[doc(alias = "func_800CEB54")]
pub fn timer_crossed_time<W: TimerState>(world: &W, slot: TimerSlot, threshold: f32) -> bool {
    crossed_time(timer(world, slot), threshold)
}

/// Whether the timer is enabled and its display went from above `value` to
/// `value` or below in this step (`func_800CEB80`).
#[doc(alias = "func_800CEB80")]
pub fn timer_crossed_display<W: TimerState>(world: &W, slot: TimerSlot, value: i16) -> bool {
    let timer = timer(world, slot);
    timer.enable_count != 0 && value < timer.previous_display && value >= timer.display
}

/// Shows the slot's counter (`show_timer_value`) if asked and its gates allow
/// it; otherwise the counter is hidden (`func_800CEBD8`). The original asks
/// for the main player first, also when nothing is shown.
#[doc(alias = "func_800CEBD8")]
pub fn show_timer<W: TimersEnv>(world: &mut W, slot: TimerSlot, show: bool) {
    let player = world.main_player();
    if show {
        let conditions = gate_conditions(world, player);
        if timer_allowed(world, slot, conditions) {
            show_timer_value(world, slot);
            return;
        }
    }
    let item = world.timers().config[index_of(slot)].hud_item;
    world.hide_counter(item);
}

/// The sounds of a timer: the tick between 1 and 5 seconds (its tempo
/// rising with the time), the alarm between 0 and 1, both only for a running
/// timer that is allowed or sounds when gated (`func_800CEC94`, \[D\]).
#[doc(alias = "func_800CEC94")]
pub fn update_timer_sounds<W: TimerState + SoundWorld + MusicWorld>(
    world: &mut W,
    slot: TimerSlot,
    allowed: bool,
) {
    let timer = timer(world, slot);
    let time = timer.time;
    let was_active = timer.sounds_active;
    let may_sound = timer.enable_count > 0
        && timer.paused == 0
        && timer.held == 0
        && (!allowed || timer.sounds_when_gated != 0);
    let tick = may_sound && time > TICK_FROM_SECONDS && time < TICK_TO_SECONDS;
    let alarm = may_sound && time > 0.0 && time < TICK_FROM_SECONDS;
    if !(tick || alarm || was_active) {
        return;
    }
    if tick {
        if !world.timers().tick_sound_on {
            world.start_track_if_free(TICK_SOUND as i32);
            world.timers_mut().tick_sound_on = true;
        }
        let tempo = (time - TICK_FROM_SECONDS) * TICK_TEMPO_BASE / 4.0 + TICK_TEMPO_BASE;
        world.set_track_tempo(TICK_SOUND as i32, truncate_to_i32(tempo));
    } else if world.timers().tick_sound_on {
        world.stop_track(TICK_SOUND as i32);
        world.timers_mut().tick_sound_on = false;
    }
    if alarm {
        if world.timers().alarm_sound == 0 {
            let source = world.run_sound_script(None, None, Some(TIMER_ALARM_PRESET));
            world.timers_mut().alarm_sound = source.map_or(0, |source| source.0);
        }
        let source = source_of(world.timers().alarm_sound);
        world.play_source(source);
    } else if world.timers().alarm_sound != 0 {
        let source = world.timers().alarm_sound;
        world.finish_source(SourceId(source));
        world.timers_mut().alarm_sound = 0;
    }
    timer_mut(world, slot).sounds_active = tick || alarm;
}

/// The source a handle byte names; 0 names none.
fn source_of(handle: u8) -> Option<SourceId> {
    (handle != 0).then_some(SourceId(handle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_timer_slots_and_gates_have_the_plans_values() {
        assert_eq!(TimerSlot::COUNT, 9);
        assert_eq!(TimerSlot::AIR, TimerSlot(1));
        assert_eq!(TimerSlot::GOLIATH, TimerSlot(2));
        assert_eq!(TimerGates::LOCKED, 1 << 0);
        assert_eq!(TimerGates::INPUT_FROZEN, 1 << 1);
        assert_eq!(TimerGates::CUTSCENE, 1 << 2);
        assert_eq!(TimerGates::DRONE_WALK, 1 << 3);
        assert_eq!(TICK_SOUND, 0x92);
    }

    /// A world of the state only: enough for the functions that need no
    /// service.
    #[derive(Default)]
    struct OnlyTimers(Timers);

    impl TimerState for OnlyTimers {
        fn timers(&self) -> &Timers {
            &self.0
        }
        fn timers_mut(&mut self) -> &mut Timers {
            &mut self.0
        }
    }

    const SLOT: TimerSlot = TimerSlot(3);

    fn with_gates(slot: TimerSlot, gates: u16) -> OnlyTimers {
        let mut world = OnlyTimers::default();
        world.0.config[slot.0 as usize].gates = TimerGates(gates);
        world
    }

    #[test]
    fn a_slot_outside_the_nine_panics_with_its_number() {
        for slot in [9, 10, -1, i32::MIN] {
            let result = std::panic::catch_unwind(|| {
                let world = OnlyTimers::default();
                timer(&world, TimerSlot(slot)).time
            });
            let message = *result.unwrap_err().downcast::<String>().unwrap();
            assert_eq!(message, format!("timers: no timer {slot}"));
        }
        let mut world = OnlyTimers::default();
        timer_mut(&mut world, TimerSlot(8)).time = 1.0;
        assert_eq!(timer_time(&world, TimerSlot(8)), 1.0);
    }

    #[test]
    fn enabling_counts_up_and_wraps_at_128_calls() {
        let mut world = OnlyTimers::default();
        for _ in 0..127 {
            enable_timer(&mut world, SLOT, true);
        }
        assert_eq!(timer(&world, SLOT).enable_count, 127);
        assert!(timer_running(&world, SLOT));
        enable_timer(&mut world, SLOT, true);
        assert_eq!(timer(&world, SLOT).enable_count, -128);
        assert!(!timer_running(&world, SLOT));
    }

    #[test]
    fn disabling_counts_down_unless_zero_and_wraps_from_the_minimum() {
        let mut world = OnlyTimers::default();
        enable_timer(&mut world, SLOT, false);
        assert_eq!(timer(&world, SLOT).enable_count, 0);
        timer_mut(&mut world, SLOT).enable_count = 2;
        enable_timer(&mut world, SLOT, false);
        assert_eq!(timer(&world, SLOT).enable_count, 1);
        timer_mut(&mut world, SLOT).enable_count = -128;
        enable_timer(&mut world, SLOT, false);
        assert_eq!(timer(&world, SLOT).enable_count, 127);
        timer_mut(&mut world, SLOT).enable_count = -1;
        enable_timer(&mut world, SLOT, false);
        assert_eq!(timer(&world, SLOT).enable_count, -2);
    }

    #[test]
    fn starting_sets_the_times_and_displays_and_keeps_the_count() {
        let mut world = OnlyTimers::default();
        {
            let timer = timer_mut(&mut world, SLOT);
            timer.enable_count = 2;
            timer.paused = 7;
            timer.sounds_when_gated = 1;
            timer.on_expiry = Some((TimerExpiry(4), 9));
            timer.max_time = 1.0;
            timer.max_display = 1;
        }
        start_timer(&mut world, SLOT, 12.5, -3);
        let timer = timer(&world, SLOT);
        assert_eq!(
            (timer.time, timer.previous_time, timer.max_time),
            (12.5, 12.5, 12.5)
        );
        assert_eq!(
            (timer.display, timer.previous_display, timer.max_display),
            (-3, -3, -3)
        );
        assert_eq!((timer.enable_count, timer.paused), (2, 7));
        assert_eq!((timer.sounds_when_gated, timer.on_expiry), (0, None));
    }

    #[test]
    fn clearing_keeps_the_maxima_and_the_config() {
        let mut world = with_gates(SLOT, TimerGates::CUTSCENE);
        {
            let timer = timer_mut(&mut world, SLOT);
            *timer = Timer {
                time: 3.0,
                previous_time: 4.0,
                previous_display: 5,
                display: 6,
                max_time: 9.0,
                max_display: 8,
                enable_count: 3,
                paused: 1,
                held: 1,
                sounds_when_gated: 1,
                sounds_active: true,
                on_expiry: Some((TimerExpiry(1), 2)),
            };
        }
        world.0.alarm_sound = 5;
        clear_timers(&mut world);
        let timer = timer(&world, SLOT);
        assert_eq!((timer.time, timer.previous_time), (0.0, 0.0));
        assert_eq!((timer.display, timer.previous_display), (0, 0));
        assert_eq!((timer.max_time, timer.max_display), (9.0, 8));
        assert_eq!((timer.enable_count, timer.paused, timer.held), (0, 0, 0));
        assert!(!timer.sounds_active);
        assert_eq!((timer.sounds_when_gated, timer.on_expiry), (0, None));
        assert_eq!(world.0.config[3].gates, TimerGates(TimerGates::CUTSCENE));
        assert_eq!(world.0.alarm_sound, 5);
    }

    /// Only the condition of one gate bit.
    fn only(gate: u16) -> GateConditions {
        GateConditions {
            cutscene: gate == TimerGates::CUTSCENE,
            locked: gate == TimerGates::LOCKED,
            input_frozen: gate == TimerGates::INPUT_FROZEN,
            drone_walk: gate == TimerGates::DRONE_WALK,
        }
    }

    #[test]
    fn a_gate_stops_a_timer_only_under_its_condition() {
        let gates = [
            TimerGates::CUTSCENE,
            TimerGates::LOCKED,
            TimerGates::INPUT_FROZEN,
            TimerGates::DRONE_WALK,
        ];
        for gate in gates {
            let world = with_gates(SLOT, gate);
            assert!(timer_allowed(&world, SLOT, GateConditions::default()));
            assert!(!timer_allowed(&world, SLOT, only(gate)));
            for other in gates.into_iter().filter(|other| *other != gate) {
                assert!(timer_allowed(&world, SLOT, only(other)));
            }
        }
        let world = with_gates(SLOT, gates.iter().sum());
        for gate in gates {
            assert!(!timer_allowed(&world, SLOT, only(gate)));
        }
        let world = with_gates(SLOT, 0);
        assert!(timer_allowed(&world, SLOT, only(TimerGates::LOCKED)));
    }

    #[test]
    fn the_crossing_tests_have_their_boundaries() {
        let mut world = OnlyTimers::default();
        {
            let timer = timer_mut(&mut world, SLOT);
            timer.enable_count = 1;
            timer.previous_time = 5.0;
            timer.time = 4.5;
            timer.previous_display = 5;
            timer.display = 4;
        }
        // At least the threshold before, below it now.
        assert!(timer_crossed_time(&world, SLOT, 5.0));
        assert!(timer_crossed_time(&world, SLOT, 4.75));
        assert!(!timer_crossed_time(&world, SLOT, 5.5));
        assert!(!timer_crossed_time(&world, SLOT, 4.5));
        assert!(!timer_crossed_time(&world, SLOT, 4.0));
        // Above the value before, at or below it now.
        assert!(timer_crossed_display(&world, SLOT, 4));
        assert!(!timer_crossed_display(&world, SLOT, 5));
        assert!(!timer_crossed_display(&world, SLOT, 3));
        // A timer with a count other than 0 is enabled, also a negative one.
        timer_mut(&mut world, SLOT).enable_count = -1;
        assert!(timer_crossed_time(&world, SLOT, 5.0));
        assert!(timer_crossed_display(&world, SLOT, 4));
        timer_mut(&mut world, SLOT).enable_count = 0;
        assert!(!timer_crossed_time(&world, SLOT, 5.0));
        assert!(!timer_crossed_display(&world, SLOT, 4));
    }

    #[test]
    fn the_small_setters_and_readers_store_what_they_are_given() {
        let mut world = OnlyTimers::default();
        set_timer_paused(&mut world, SLOT, 0x57);
        set_timer_sounds_when_gated(&mut world, SLOT, 0xA5);
        hold_timer(&mut world, SLOT);
        assert_eq!(timer(&world, SLOT).paused, 0x57);
        assert_eq!(timer(&world, SLOT).sounds_when_gated, 0xA5);
        assert_eq!(timer(&world, SLOT).held, 1);
        assert_eq!(timer_expiry(&world, SLOT), None);
        set_timer_expiry(&mut world, SLOT, Some((TimerExpiry(6), -4)));
        assert_eq!(timer_expiry(&world, SLOT), Some(TimerExpiry(6)));
        assert_eq!(timer(&world, SLOT).on_expiry, Some((TimerExpiry(6), -4)));
        set_timer_expiry(&mut world, SLOT, None);
        assert_eq!(timer_expiry(&world, SLOT), None);
        // Only an exact 0 is expired; -0.0 equals 0.0.
        assert!(timer_expired(&world, SLOT));
        timer_mut(&mut world, SLOT).time = -0.0;
        assert!(timer_expired(&world, SLOT));
        timer_mut(&mut world, SLOT).time = 0.001;
        assert!(!timer_expired(&world, SLOT));
        timer_mut(&mut world, SLOT).display = -7;
        assert_eq!(timer_display(&world, SLOT), -7);
    }
}
