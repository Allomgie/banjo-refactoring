//! The button layer (`Buttons`).
//!
//! Provenance: `core2/bakey.c`, plan `4c/g2/input.md` F3 to F6 (B3 to B8). This step (4c K0-a)
//! ports the block's accessors and queries: [`Buttons::set_lock`] (`bakey_setState`),
//! [`Buttons::all_locked`], [`Buttons::clockwork_hold`], [`Buttons::controller`],
//! [`Buttons::set_controller`], [`Buttons::held`] and [`Buttons::pressed`]. The constructor, the
//! update and the other queries are other steps'.
//!
//! Equivalence decisions:
//! - The original keeps a mask of the locked buttons beside the locks (+0x04); it is derived
//!   here ([`Buttons::all_locked`] asks the locks), input.md §3.
//! - The lock is a closed enum; `bakey_setState` takes an `int`, [`ButtonLock::from_raw`] is the
//!   door and panics for a value outside 0 to 2 (no caller passes one: O5).
//! - `held` and `pressed` read `previous_locks`, not `locks`: a lock set this frame takes effect
//!   after the next update (B8).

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
}
