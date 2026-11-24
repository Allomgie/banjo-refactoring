//! The button layer (`Buttons`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/input.md` fills it in
//! its own step (nothing is ported here yet).

use bt_input::mapping::BUTTON_COUNT;
use bt_input::mapping::ButtonHistory;

/// The buttons' block (`BaKey`, +0x40, 0x24 bytes).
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
