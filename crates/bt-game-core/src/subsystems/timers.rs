//! The shared countdown slots shown on the HUD.
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the timer id [`TimerSlot`] (T27) and
//! the expiry id [`TimerExpiry`] (T5), the state [`Timers`] (S9; not generic:
//! the expiry hook is an id that `bt_game` maps to its function, P3-21) with
//! its records [`Timer`], [`TimerConfig`] and [`TimerGates`], the state trait
//! [`TimerState`] (F9) and the service trait [`TimerWorld`] (F28 and the methods
//! the plans add by R-up). The module is one file (`g2/timers.md` section 6),
//! which the functions of `core2/1EA78C0.c` (the countdown part) fill.
//!
//! Original globals: `D_8012B030` is [`Timers::slots`], `D_8011AA30` is
//! [`Timers::config`] (ROM content, loaded by `bt_game`).

use crate::subsystems::ui::HudItem;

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
}
