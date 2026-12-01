//! The button layer (`Buttons`).
//!
//! Provenance: `core2/bakey.c`, plan `4c/g2/input.md` F1 to F8 (B1 to B11). Step 4c K0-a ported
//! the block's accessors and two queries: [`Buttons::set_lock`] (`bakey_setState`),
//! [`Buttons::all_locked`], [`Buttons::clockwork_hold`], [`Buttons::controller`],
//! [`Buttons::set_controller`], [`Buttons::held`] and [`Buttons::pressed`]. Wave 4c's rest adds
//! the constructor and the free ([`Buttons::new`], [`Buttons::free`]), the other queries of the
//! history ([`Buttons::held_frames`], [`Buttons::released`], [`Buttons::just_released`],
//! [`Buttons::released_frames`], [`Buttons::stick`], [`Buttons::state_frames`],
//! [`Buttons::was_pressed`]), [`Buttons::set_clockwork_hold`] and the frame's update
//! ([`update_buttons`]).
//!
//! Equivalence decisions:
//! - The original keeps a mask of the locked buttons beside the locks (+0x04); it is derived
//!   here ([`Buttons::all_locked`] asks the locks), input.md §3.
//! - The lock is a closed enum; `bakey_setState` takes an `int`, [`ButtonLock::from_raw`] is the
//!   door and panics for a value outside 0 to 2 (no caller passes one: O5).
//! - `held` and `pressed` read `previous_locks`, not `locks`: a lock set this frame takes effect
//!   after the next update (B8). The other queries of the history ignore the locks (B9), except
//!   `bakey_heldCount`, which reads `previous_locks` as `held` does.
//! - The history is owned (`bt_input::mapping::ButtonHistory`, D-20); `bakey_free` consumes it.
//! - `bakey_func_80091940` and `bakey_func_8009191C` are `void` in the decompilation, but
//!   the code hands the callee's `v0` through and the callers compare it signed (`< 9`, `< 7`):
//!   the port returns the count and the answer (B10; the callee's `u32` count compared as `i32`
//!   in the callers, [`crate::actors::player::input::intents`]).
//! - [`update_buttons`] takes the history out of the block while it reads the pads (two borrows of
//!   the world); the update order is the original's: the history, the lock of every button for a
//!   frame (when the control mask has no R-tap bit, the clockwork Kazooie holds the buttons or
//!   the block is fresh), then per button the last lock and the release of a one-frame lock (B11).

use crate::actors::framework::world::EngineWorld;
use crate::actors::player::{ControlMask, PlayerSlot, PlayersState};
use bt_input::mapping::{BUTTON_COUNT, ButtonHistory, ControllerButton};

/// The buttons' block (`BaKey`, +0x40, 0x24 bytes).
#[derive(Default)]
pub struct Buttons {
    /// +0x00: the controller's history (`bt_input::mapping`, owned: D-20).
    pub history: ButtonHistory,
    /// +0x08: set by the init; the first update locks every button for a frame and clears it \[O1\].
    pub fresh: bool,
    /// +0x09: held by the clockwork Kazooie's launch; every update locks the buttons while it
    /// is not 0 [O1: `bakey_func_80091C74` stores its argument].
    pub clockwork_hold: u8,
    /// +0x0A: the lock of each button this frame.
    pub locks: [ButtonLock; BUTTON_COUNT],
    /// +0x18: the lock of each button as the last update left it; the queries read it.
    pub previous_locks: [ButtonLock; BUTTON_COUNT],
    // +0x04, the mask of locked buttons, is derived from `locks` (input.md §3, preferred).
}

/// A button's lock (the bytes `state` and `prev_state` of `BaKey`) [O2: closed; the callers
/// pass the literals 0, 1, 2].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ButtonLock {
    #[default]
    Free = 0,
    Locked = 1,
    /// Locked until the next update releases it.
    ForFrame = 2,
}

impl ButtonLock {
    /// The door of `bakey_setState`: 0, 1 or 2; panics on any other value.
    pub fn from_raw(lock: i32) -> ButtonLock {
        match lock {
            0 => ButtonLock::Free,
            1 => ButtonLock::Locked,
            2 => ButtonLock::ForFrame,
            other => panic!("bakey_setState: the lock {other} is none of 0 to 2"),
        }
    }
}

impl Buttons {
    /// The block of a new player (`bakey_init`): a history over two entries, fresh, every lock
    /// free (the original also zeroes its mask of locked buttons, which the port derives).
    #[doc(alias = "bakey_init")]
    pub fn new() -> Buttons {
        Buttons {
            history: ButtonHistory::new(2),
            fresh: true,
            clockwork_hold: 0,
            locks: [ButtonLock::Free; BUTTON_COUNT],
            previous_locks: [ButtonLock::Free; BUTTON_COUNT],
        }
    }

    /// Ends the block (`bakey_free`): the history is dropped.
    #[doc(alias = "bakey_free")]
    pub fn free(self) {
        self.history.free();
    }

    /// Sets the button's lock (a one-frame lock does not replace a lock) and returns the lock
    /// the last update left.
    #[doc(alias = "bakey_setState")]
    pub fn set_lock(&mut self, button: ControllerButton, lock: i32) -> i32 {
        let lock = ButtonLock::from_raw(lock);
        let slot = button.index();
        if !(self.locks[slot] == ButtonLock::Locked && lock == ButtonLock::ForFrame) {
            self.locks[slot] = lock;
        }
        self.previous_locks[slot] as i32
    }

    /// Sets the lock of every button, in the order of the buttons (`bakey_func_80091C14`).
    #[doc(alias = "bakey_func_80091C14")]
    pub fn lock_all(&mut self, lock: i32) {
        for button in ControllerButton::ALL {
            self.set_lock(button, lock);
        }
    }

    /// Whether all fourteen buttons are locked.
    #[doc(alias = "bakey_getBitfield")]
    pub fn all_locked(&self) -> bool {
        self.locks.iter().all(|&lock| lock != ButtonLock::Free)
    }

    /// The byte the clockwork Kazooie's launch holds.
    #[doc(alias = "bakey_func_80091964")]
    pub fn clockwork_hold(&self) -> u8 {
        self.clockwork_hold
    }

    /// The pad the history reads.
    #[doc(alias = "bakey_getControllerIndex")]
    #[doc(alias = "func_800F54F0")]
    pub fn controller(&self) -> i32 {
        i32::from(self.history.controller_index())
    }

    /// Attaches the history to a pad (its low byte; the history goes live).
    #[doc(alias = "bakey_setControllerIndex")]
    pub fn set_controller(&mut self, controller: i32) {
        self.history.set_controller(controller as u8);
    }

    /// Whether the button is down; `false` while the button's last lock holds.
    #[doc(alias = "bakey_held")]
    pub fn held(&self, button: ControllerButton) -> bool {
        self.previous_locks[button.index()] == ButtonLock::Free && self.history.is_pressed(button)
    }

    /// Whether the button went down this frame; `false` while the button's last lock holds.
    #[doc(alias = "bakey_pressed")]
    pub fn pressed(&self, button: ControllerButton) -> bool {
        self.previous_locks[button.index()] == ButtonLock::Free && self.history.just_pressed(button)
    }

    /// For how many frames the button has been down; 0 while the button's last lock holds.
    #[doc(alias = "bakey_heldCount")]
    pub fn held_frames(&self, button: ControllerButton) -> u32 {
        if self.previous_locks[button.index()] != ButtonLock::Free {
            return 0;
        }
        self.history.frames_since_pressed(button)
    }

    /// Whether the button is up (the locks are ignored).
    #[doc(alias = "bakey_released")]
    pub fn released(&self, button: ControllerButton) -> bool {
        !self.history.is_pressed(button)
    }

    /// Whether the button went up in the last update (the locks are ignored).
    #[doc(alias = "bakey_newlyReleased")]
    pub fn just_released(&self, button: ControllerButton) -> bool {
        self.history.just_released(button)
    }

    /// For how many frames the button has been up; 0 while it is down (the locks are ignored).
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "bakey_releaseCount")]
    pub fn released_frames(&self, button: ControllerButton) -> u32 {
        self.history.frames_since_released(button)
    }

    /// The stick of the history (x, y; the locks are ignored).
    #[doc(alias = "bakey_getStick")]
    pub fn stick(&self) -> [f32; 2] {
        self.history.stick()
    }

    /// For how many frames the button spent in the state `states_ago` changes back (the callers
    /// ask for 1: the time before its last change). The history's own count, as `u32`.
    #[doc(alias = "bakey_func_80091940")]
    pub fn state_frames(&self, button: ControllerButton, states_ago: i32) -> u32 {
        self.history.state_duration(button, states_ago)
    }

    /// Whether the button was down in the state `states_ago` changes back.
    ///
    /// No caller in the game (decomp `dd255b2`; the original's value is dropped).
    #[doc(alias = "bakey_func_8009191C")]
    pub fn was_pressed(&self, button: ControllerButton, states_ago: i32) -> bool {
        self.history.pressed_states_ago(button, states_ago)
    }

    /// Sets the byte the clockwork Kazooie's launch holds (the low byte of the argument).
    #[doc(alias = "bakey_func_80091C74")]
    pub fn set_clockwork_hold(&mut self, hold: i32) {
        self.clockwork_hold = hold as u8;
    }
}

/// One frame of the buttons of a player (`bakey_update`): the history reads the pads; while the
/// control mask has no R-tap bit, the clockwork Kazooie holds the buttons or the block is fresh,
/// every button is locked for a frame (and the block is no longer fresh); then each button's last
/// lock becomes this frame's, and a one-frame lock is released.
///
/// # Panics
///
/// As [`ButtonHistory::update`] (a live history on no pad) and
/// [`crate::actors::player::state_machine::control_mask::ControlMaskStack::allows`] (an empty
/// stack).
#[doc(alias = "bakey_update")]
pub fn update_buttons<W: PlayersState + EngineWorld>(world: &mut W, player: PlayerSlot) {
    let mut history = std::mem::take(&mut world.player_mut(player).buttons.history);
    history.update(world.input());
    let player = world.player_mut(player);
    let buttons = &mut player.buttons;
    buttons.history = history;
    if !player.control_mask.allows(ControlMask::R_TAPS)
        || buttons.clockwork_hold != 0
        || buttons.fresh
    {
        buttons.fresh = false;
        buttons.lock_all(ButtonLock::ForFrame as i32);
    }
    for button in ControllerButton::ALL {
        let lock = buttons.locks[button.index()];
        buttons.previous_locks[button.index()] = lock;
        if lock == ButtonLock::ForFrame {
            buttons.set_lock(button, ButtonLock::Free as i32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_input::mapping::ButtonState;

    fn buttons() -> Buttons {
        Buttons {
            history: ButtonHistory::new(2),
            fresh: false,
            clockwork_hold: 0,
            locks: [ButtonLock::Free; BUTTON_COUNT],
            previous_locks: [ButtonLock::Free; BUTTON_COUNT],
        }
    }

    #[test]
    fn a_one_frame_lock_does_not_replace_a_lock() {
        let mut buttons = buttons();
        buttons.previous_locks[3] = ButtonLock::ForFrame;
        assert_eq!(buttons.set_lock(ControllerButton::R, 1), 2);
        assert_eq!(buttons.set_lock(ControllerButton::R, 2), 2);
        assert_eq!(buttons.locks[3], ButtonLock::Locked);
        buttons.set_lock(ControllerButton::R, 0);
        buttons.set_lock(ControllerButton::R, 2);
        assert_eq!(buttons.locks[3], ButtonLock::ForFrame);
    }

    #[test]
    #[should_panic(expected = "none of 0 to 2")]
    fn a_lock_outside_the_set_panics() {
        buttons().set_lock(ControllerButton::A, 3);
    }

    #[test]
    fn all_locked_needs_every_button() {
        let mut buttons = buttons();
        assert!(!buttons.all_locked());
        buttons.locks = [ButtonLock::ForFrame; BUTTON_COUNT];
        assert!(buttons.all_locked());
        buttons.locks[13] = ButtonLock::Free;
        assert!(!buttons.all_locked());
    }

    #[test]
    fn the_queries_read_the_last_lock_not_this_frames() {
        let mut buttons = buttons();
        buttons.history.counter = 101;
        buttons.history.ring[0][ControllerButton::B.index()] = ButtonState::new(100, true);
        assert!(buttons.held(ControllerButton::B) && buttons.pressed(ControllerButton::B));
        buttons.locks[ControllerButton::B.index()] = ButtonLock::Locked;
        assert!(buttons.held(ControllerButton::B));
        buttons.previous_locks[ControllerButton::B.index()] = ButtonLock::Locked;
        assert!(!buttons.held(ControllerButton::B) && !buttons.pressed(ControllerButton::B));
    }

    #[test]
    fn the_controller_is_the_historys_pad() {
        let mut buttons = buttons();
        buttons.set_controller(0x102);
        assert_eq!(buttons.controller(), 2);
    }

    #[test]
    fn a_new_block_is_fresh_with_every_lock_free() {
        let buttons = Buttons::new();
        assert!(buttons.fresh && buttons.clockwork_hold == 0);
        assert_eq!(buttons.locks, [ButtonLock::Free; BUTTON_COUNT]);
        assert_eq!(buttons.previous_locks, [ButtonLock::Free; BUTTON_COUNT]);
        assert_eq!(buttons.history.ring.len(), 2);
        buttons.free();
    }

    #[test]
    fn the_counts_read_the_last_lock_and_the_others_ignore_it() {
        let mut buttons = buttons();
        buttons.history.counter = 110;
        buttons.history.ring[0][ControllerButton::A.index()] = ButtonState::new(100, true);
        buttons.history.ring[0][ControllerButton::B.index()] = ButtonState::new(109, false);
        assert_eq!(buttons.held_frames(ControllerButton::A), 10);
        assert_eq!(buttons.released_frames(ControllerButton::B), 1);
        assert!(buttons.just_released(ControllerButton::B));
        assert!(buttons.released(ControllerButton::B) && !buttons.released(ControllerButton::A));
        buttons.previous_locks[ControllerButton::A.index()] = ButtonLock::Locked;
        assert_eq!(buttons.held_frames(ControllerButton::A), 0);
        assert!(!buttons.released(ControllerButton::A));
    }

    #[test]
    fn the_stick_and_the_past_states_come_from_the_history() {
        let mut buttons = buttons();
        buttons.history.stick = [0.5, -0.25];
        assert_eq!(buttons.stick(), [0.5, -0.25]);
        buttons.history.counter = 120;
        buttons.history.ring[1][ControllerButton::R.index()] = ButtonState::new(100, true);
        buttons.history.ring[0][ControllerButton::R.index()] = ButtonState::new(108, false);
        // Newest is entry 0 (the button went up at 108); the state before is entry 1.
        assert!(buttons.was_pressed(ControllerButton::R, 1));
        assert_eq!(buttons.state_frames(ControllerButton::R, 1), 8);
        assert_eq!(buttons.state_frames(ControllerButton::R, 0), 12);
    }

    #[test]
    fn the_clockwork_byte_is_the_low_byte() {
        let mut buttons = buttons();
        buttons.set_clockwork_hold(0x1FF);
        assert_eq!(buttons.clockwork_hold(), 0xFF);
        buttons.set_clockwork_hold(0x100);
        assert_eq!(buttons.clockwork_hold(), 0);
    }
}
