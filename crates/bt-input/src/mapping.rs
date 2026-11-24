//! The button history of a controller: when each button last went down or up,
//! the stick, and the queries on both.
//!
//! Ports `core2/1E965B0.c` (the "button history" of the player's input layer
//! `core2/bakey.c`): 15 of its 16 functions, as the methods of
//! [`ButtonHistory`]. The two `static` helpers of the TU, which compute the
//! address of a ring entry and of the stick values behind the ring, are the
//! indexing of the Rust fields. The 16th function, the defragmentation
//! wrapper `func_800BD0BC`, is not ported (see the equivalence decisions).
//!
//! # What the original keeps
//!
//! One heap object per controller reader: a 36-byte header, then a ring of
//! `ring_len` snapshots of 14 words each, then two floats (the stick). In
//! Rust the three parts are the fields of [`ButtonHistory`]:
//!
//! | Original | Field | Meaning |
//! |---|---|---|
//! | `counter` | `counter` | Frames since the history was created, plus 100; every update adds one |
//! | `unk4` | `ring.len()` | Snapshots in the ring (the callers use 2) |
//! | `unk5` | `mode` | [`HistoryMode`]: idle (0), countdown (1) or live (2) |
//! | `controller_index` | `controller_index` | The pad that is read; 0xFF before one is set |
//! | `unk8[14]` | `newest` | Per button: the ring entry holding its newest change |
//! | `unk16[14]` | `countdown` | Per button: frames until the countdown mode flips its state |
//! | `ButtonData[n]` | `ring` | Per entry and button: a [`ButtonState`] |
//! | the two floats behind the ring | `stick` | The stick as of the last live update |
//!
//! A button's ring holds its **changes**, not its frames. When the pad reports
//! a button in a different state than the newest entry, the update moves the
//! button's index on by one entry (modulo the ring length) and writes the
//! current counter and the new state there. So entry `newest` says since which
//! frame the button has been down or up, and the entry before it says the same
//! about the state before. `states_ago` in the queries counts entries back
//! from `newest`.
//!
//! # Buttons
//!
//! [`ControllerButton`] numbers the buttons in the order of the original's
//! `ButtonId` (start, Z, L, R, the D-pad, A, B, the C buttons), which is not
//! the order of the hold counters of `bt_input::controller`
//! ([`crate::controller::Button`]). The per-frame update fills 14 hold counters
//! in this order from four getters of the controller.
//!
//! # Equivalence decisions
//!
//! - **No heap.** The history is an owned value (`Box` or a field of its
//!   holder) instead of a heap block (ARCHITECTURE D-20). [`ButtonHistory::new`]
//!   is `func_800BD0DC` without the allocation, [`ButtonHistory::free`]
//!   (`func_800BD09C`) only consumes the value, and the defragmentation
//!   wrapper `func_800BD0BC` (`defrag` on the block, which returns its new
//!   address) has no counterpart: nothing moves a Rust value.
//! - **Ring length.** `unk4` is a byte, the allocation takes the full `s32`
//!   count. The callers pass 2. [`ButtonHistory::new`] takes a `u8`, so the
//!   ring and the byte can never differ.
//! - **Indices.** The original indexes the ring with the unchecked byte
//!   `newest` and with `(ring_len - states_ago + newest) % ring_len`, a signed
//!   remainder that is negative for `states_ago > ring_len + newest`; either
//!   one reads memory outside the ring. Here an index outside the ring panics.
//!   `newest` stays below the ring length through every function of the
//!   module, and the callers pass 0 and 1 for `states_ago`. A ring length of 0
//!   divides by zero in the original (its `break 7` check stops the game); `new`
//!   allows it, and every function that reads the ring then panics.
//! - **Buttons.** The original takes an `s32` button id and indexes unchecked;
//!   [`ControllerButton`] has 14 values and no others.
//! - **Mode.** The original takes any byte. Only 0, 1 and 2 occur (the history
//!   starts at 0, `func_800BD268` and the callers set 2, nothing sets 1);
//!   every other value would behave like 0. [`HistoryMode`] has the three.
//! - **Controller index.** The original stores the low byte of an `s32`. The
//!   callers pass the player's pad number, 0 to 3. A live update with an index
//!   outside 0 to 3 (0xFF before one is set) reads other memory in the original
//!   and panics here. `new` creates the history idle, so no update reads the
//!   pad before `set_controller` has been called; the callers that set the
//!   mode themselves (the two ball controls) set 2 after the index.
//! - **Time differences.** `counter - timestamp` is unsigned 32-bit arithmetic
//!   in the original, and the queries return it as `s32` or `u32`. The queries
//!   return `u32` throughout. A timestamp above the counter (which needs a
//!   history of more than 2^31 frames, about two years) would be negative in
//!   the `s32` and a huge value here; the bits are the same.
//! - **Timestamps are 31 bits.** An entry stores the counter in a 31-bit
//!   bitfield. [`ButtonState::new`] drops the top bit as the store does, so
//!   after 2^31 frames a stored timestamp is smaller than the counter and the
//!   differences wrap; the original does the same.
//! - **Stick.** The two floats are copied, not computed, so no floating-point
//!   exception or subnormal is involved (B-10 does not apply).
//! - **Dead code.** The countdown mode (`HistoryMode::Countdown`) is not used
//!   by the game: no caller passes mode 1 to `set_mode`, and nothing writes a
//!   non-zero `countdown` (the module only clears it). It is ported and
//!   compared like the rest.
//! - **Functions without a caller.** `func_800BCCFC` (its only caller,
//!   `bakey_func_8009191C`, is never called and discards the value) and
//!   `func_800BCEC0` (called only by the uncalled `bakey_releaseCount`) have
//!   no caller in the game (decomp `dd255b2`). `func_800BD138` is called only
//!   by `func_800BD0DC`. Their doc comments say so (porting guide §6.6).

use crate::controller::InputState;

/// Number of buttons whose history is kept.
pub const BUTTON_COUNT: usize = 14;

/// The counter a new history starts at: a button that has never changed
/// has been up for this many frames.
const INITIAL_COUNTER: u32 = 0x64;

/// The controller index of a history that has not been attached to a pad.
pub const NO_CONTROLLER: u8 = 0xFF;

/// The buttons of the controller, in the order of the original's `ButtonId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[doc(alias = "ButtonId")]
pub enum ControllerButton {
    Start,
    Z,
    L,
    R,
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
    A,
    B,
    CLeft,
    CDown,
    CUp,
    CRight,
}

impl ControllerButton {
    /// Every button, in the order of [`ControllerButton::index`].
    pub const ALL: [ControllerButton; BUTTON_COUNT] = [
        ControllerButton::Start,
        ControllerButton::Z,
        ControllerButton::L,
        ControllerButton::R,
        ControllerButton::DPadUp,
        ControllerButton::DPadDown,
        ControllerButton::DPadLeft,
        ControllerButton::DPadRight,
        ControllerButton::A,
        ControllerButton::B,
        ControllerButton::CLeft,
        ControllerButton::CDown,
        ControllerButton::CUp,
        ControllerButton::CRight,
    ];

    /// The position of the button in a history's per-button arrays.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// One button in one ring entry: since which frame it has been down or up.
///
/// The original packs it into a word: the timestamp in the upper 31 bits, the
/// pressed flag in bit 0 ([`ButtonState::to_word`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ButtonState {
    timestamp: u32,
    pressed: bool,
}

impl ButtonState {
    /// The timestamp is 31 bits wide.
    pub const TIMESTAMP_MASK: u32 = 0x7FFF_FFFF;

    /// A state since `timestamp`; the top bit of a 32-bit counter is dropped,
    /// as in the bitfield store.
    pub fn new(timestamp: u32, pressed: bool) -> ButtonState {
        ButtonState {
            timestamp: timestamp & Self::TIMESTAMP_MASK,
            pressed,
        }
    }

    /// The frame counter at which the button entered this state.
    pub fn timestamp(self) -> u32 {
        self.timestamp
    }

    /// Whether the button was down in this state.
    pub fn pressed(self) -> bool {
        self.pressed
    }

    /// The state from the word of the original's memory.
    pub fn from_word(word: u32) -> ButtonState {
        ButtonState {
            timestamp: word >> 1,
            pressed: word & 1 != 0,
        }
    }

    /// The word the original keeps this state in.
    pub fn to_word(self) -> u32 {
        (self.timestamp << 1) | u32::from(self.pressed)
    }
}

/// One entry of the ring: the state of each button, in the order of
/// [`ControllerButton`].
#[doc(alias = "ButtonData")]
pub type ButtonSnapshot = [ButtonState; BUTTON_COUNT];

/// What a history does with its update.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HistoryMode {
    /// The update only counts the frame. The state of a new history.
    #[default]
    Idle = 0,
    /// The update counts down a per-button timer and flips the button's state
    /// when it reaches zero. Not used by the game (see the module
    /// documentation).
    Countdown = 1,
    /// The update reads the pad whose index was set.
    Live = 2,
}

/// The history of the buttons and the stick of one controller reader.
///
/// See the module documentation for the original's object and the meaning of
/// the fields.
#[derive(Debug, Clone, PartialEq, Default)]
#[doc(alias = "unkfunc_800BCE84")]
pub struct ButtonHistory {
    /// Frames since creation, plus 100.
    pub counter: u32,
    pub mode: HistoryMode,
    /// The pad that live updates read ([`NO_CONTROLLER`] before one is set).
    pub controller_index: u8,
    /// Per button: the index of the ring entry with its newest change.
    pub newest: [u8; BUTTON_COUNT],
    /// Per button: frames until the countdown mode flips the state.
    pub countdown: [u8; BUTTON_COUNT],
    /// The ring of entries, each with a state per button.
    pub ring: Vec<ButtonSnapshot>,
    /// The stick (x, y) as of the last live update.
    pub stick: [f32; 2],
}

impl ButtonHistory {
    /// A history with a ring of `ring_len` entries, all buttons up since
    /// frame 0 and the counter at 100, attached to no pad and idle. The
    /// callers pass 2.
    #[doc(alias = "func_800BD0DC")]
    pub fn new(ring_len: u8) -> ButtonHistory {
        let mut history = ButtonHistory {
            counter: INITIAL_COUNTER,
            mode: HistoryMode::Idle,
            controller_index: NO_CONTROLLER,
            newest: [0; BUTTON_COUNT],
            countdown: [0; BUTTON_COUNT],
            ring: vec![[ButtonState::default(); BUTTON_COUNT]; usize::from(ring_len)],
            stick: [0.0; 2],
        };
        history.reset();
        history
    }

    /// Ends the history. The original returns the block to the heap; here
    /// the value is dropped.
    #[doc(alias = "func_800BD09C")]
    pub fn free(self) {}

    /// Forgets all changes: every button is up since frame 0, the ring
    /// indices and the countdowns are 0 and the stick is centred. The counter,
    /// the mode and the controller index stay.
    ///
    /// Called only by [`ButtonHistory::new`] in the game (decomp `dd255b2`).
    #[doc(alias = "func_800BD138")]
    pub fn reset(&mut self) {
        self.newest = [0; BUTTON_COUNT];
        self.countdown = [0; BUTTON_COUNT];
        for entry in &mut self.ring {
            *entry = [ButtonState::default(); BUTTON_COUNT];
        }
        self.stick = [0.0; 2];
    }

    /// The pad that live updates read.
    #[doc(alias = "func_800BCCF4")]
    pub fn controller_index(&self) -> u8 {
        self.controller_index
    }

    /// Reads the pad with this number from now on, in live mode.
    #[doc(alias = "func_800BD268")]
    pub fn set_controller(&mut self, controller: u8) {
        self.controller_index = controller;
        self.set_mode(HistoryMode::Live);
    }

    /// Sets the mode. Entering the countdown mode clears the countdowns.
    #[doc(alias = "func_800BD28C")]
    pub fn set_mode(&mut self, mode: HistoryMode) {
        self.mode = mode;
        if mode == HistoryMode::Countdown {
            self.countdown = [0; BUTTON_COUNT];
        }
    }

    /// The newest entry of a button's ring.
    fn newest_state(&self, button: ControllerButton) -> ButtonState {
        let slot = usize::from(self.newest[button.index()]);
        self.ring[slot][button.index()]
    }

    /// The ring entry `states_ago` changes before the newest one of a button
    /// (a negative number runs on past the newest, round the ring). Panics for
    /// an empty ring (a division by zero), and for an entry outside the ring,
    /// where the original reads other memory.
    fn slot_back(&self, button: ControllerButton, states_ago: i32) -> usize {
        let len = self.ring.len() as i32;
        let newest = i32::from(self.newest[button.index()]);
        let slot = len.wrapping_sub(states_ago).wrapping_add(newest) % len;
        slot as usize
    }

    /// Whether the button was down in the state `states_ago` changes back
    /// (0: the current state).
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800BCCFC")]
    pub fn pressed_states_ago(&self, button: ControllerButton, states_ago: i32) -> bool {
        let slot = self.slot_back(button, states_ago);
        self.ring[slot][button.index()].pressed()
    }

    /// How many frames the button spent in the state `states_ago` changes
    /// back. For 0 that is the current state, which has lasted until the
    /// counter; the callers ask for 1, the time the button was held or up
    /// before its last change.
    #[doc(alias = "func_800BCD78")]
    pub fn state_duration(&self, button: ControllerButton, states_ago: i32) -> u32 {
        let slot = self.slot_back(button, states_ago);
        let start = self.ring[slot][button.index()].timestamp();
        let end = if states_ago == 0 {
            self.counter
        } else {
            let next = (slot + 1) % self.ring.len();
            self.ring[next][button.index()].timestamp()
        };
        end.wrapping_sub(start)
    }

    /// Whether the button is down.
    #[doc(alias = "func_800BCE84")]
    pub fn is_pressed(&self, button: ControllerButton) -> bool {
        self.newest_state(button).pressed()
    }

    /// Frames since the button was released: 0 while it is down.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800BCEC0")]
    pub fn frames_since_released(&self, button: ControllerButton) -> u32 {
        let state = self.newest_state(button);
        if state.pressed() {
            return 0;
        }
        self.counter.wrapping_sub(state.timestamp())
    }

    /// Frames since the button was pressed: 0 while it is up.
    #[doc(alias = "func_800BCF28")]
    pub fn frames_since_pressed(&self, button: ControllerButton) -> u32 {
        let state = self.newest_state(button);
        if !state.pressed() {
            return 0;
        }
        self.counter.wrapping_sub(state.timestamp())
    }

    /// The stick (x, y) as of the last live update.
    #[doc(alias = "func_800BCF90")]
    pub fn stick(&self) -> [f32; 2] {
        self.stick
    }

    /// Whether the button went up in the last update.
    #[doc(alias = "func_800BCFC4")]
    pub fn just_released(&self, button: ControllerButton) -> bool {
        let state = self.newest_state(button);
        !state.pressed() && self.counter.wrapping_sub(state.timestamp()) == 1
    }

    /// Whether the button went down in the last update.
    #[doc(alias = "func_800BD030")]
    pub fn just_pressed(&self, button: ControllerButton) -> bool {
        let state = self.newest_state(button);
        state.pressed() && self.counter.wrapping_sub(state.timestamp()) == 1
    }

    /// Records the frame's button states. A button whose state differs from
    /// its newest entry moves on to the next entry of its ring, which gets the
    /// counter and the new state. Then the counter advances.
    ///
    /// - **Live:** a button is down while its hold counter in `input` (of the
    ///   pad `controller_index`) is not 0; the stick is copied from that pad.
    /// - **Countdown:** each running countdown ticks down, and flips its
    ///   button's state when it reaches 0.
    /// - **Idle:** only the counter advances.
    ///
    /// Panics in live mode if the controller index is not a pad (0 to 3).
    #[doc(alias = "func_800BD2D0")]
    pub fn update(&mut self, input: &InputState) {
        match self.mode {
            HistoryMode::Live => self.update_live(input),
            HistoryMode::Countdown => self.update_countdown(),
            HistoryMode::Idle => {}
        }
        self.counter = self.counter.wrapping_add(1);
    }

    /// The hold counters of the pad in the order of [`ControllerButton`]:
    /// start, then Z, L and R, the D-pad, and A, B and the C buttons.
    fn hold_frames_by_button(input: &InputState, pad: usize) -> [i32; BUTTON_COUNT] {
        let mut frames = [0; BUTTON_COUNT];
        frames[ControllerButton::Start.index()] = input.start_hold_frames(pad);
        frames[ControllerButton::Z.index()..ControllerButton::DPadUp.index()]
            .copy_from_slice(&input.shoulder_hold_frames(pad));
        frames[ControllerButton::DPadUp.index()..ControllerButton::A.index()]
            .copy_from_slice(&input.dpad_hold_frames(pad));
        frames[ControllerButton::A.index()..].copy_from_slice(&input.face_and_c_hold_frames(pad));
        frames
    }

    /// Moves a button's ring index on by one entry (round the ring) and stores
    /// a new state there.
    fn push_state(&mut self, button: usize, pressed: bool) {
        let len = self.ring.len() as u8;
        self.newest[button] = self.newest[button].wrapping_add(1) % len;
        let slot = usize::from(self.newest[button]);
        self.ring[slot][button] = ButtonState::new(self.counter, pressed);
    }

    fn update_live(&mut self, input: &InputState) {
        let pad = usize::from(self.controller_index);
        let frames = Self::hold_frames_by_button(input, pad);
        for (button, held) in frames.iter().enumerate() {
            let pressed = *held != 0;
            let newest = usize::from(self.newest[button]);
            if pressed != self.ring[newest][button].pressed() {
                self.push_state(button, pressed);
            }
        }
        self.stick = input.stick(pad);
    }

    fn update_countdown(&mut self) {
        for button in 0..BUTTON_COUNT {
            if self.countdown[button] != 0 {
                let newest = usize::from(self.newest[button]);
                let was_pressed = self.ring[newest][button].pressed();
                self.countdown[button] -= 1;
                if self.countdown[button] == 0 {
                    self.push_state(button, !was_pressed);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ControllerButton::*;

    /// An input state in which pad 1 holds exactly the given buttons, and its
    /// stick is `stick`.
    fn input_holding(held: &[ControllerButton], stick: [f32; 2]) -> InputState {
        use crate::controller::Button;
        let mut input = InputState::default();
        for b in held {
            let counter = match b {
                Start => Button::Start,
                Z => Button::Z,
                L => Button::L,
                R => Button::R,
                DPadUp => Button::DPadUp,
                DPadDown => Button::DPadDown,
                DPadLeft => Button::DPadLeft,
                DPadRight => Button::DPadRight,
                A => Button::A,
                B => Button::B,
                CLeft => Button::CLeft,
                CDown => Button::CDown,
                CUp => Button::CUp,
                CRight => Button::CRight,
            };
            input.hold_frames[1][counter.index()] = 3;
        }
        input.pads[1].stick = stick;
        input
    }

    fn live() -> ButtonHistory {
        let mut history = ButtonHistory::new(2);
        history.set_controller(1);
        history
    }

    #[test]
    fn a_new_history_has_every_button_up_since_frame_zero() {
        let history = ButtonHistory::new(2);
        assert_eq!(history.counter, 100);
        assert_eq!(history.controller_index(), NO_CONTROLLER);
        assert_eq!(history.mode, HistoryMode::Idle);
        for button in ControllerButton::ALL {
            assert!(!history.is_pressed(button));
            assert_eq!(history.frames_since_released(button), 100);
            assert_eq!(history.frames_since_pressed(button), 0);
            assert!(!history.just_released(button) && !history.just_pressed(button));
        }
        assert_eq!(history.stick(), [0.0, 0.0]);
    }

    #[test]
    fn an_idle_update_only_counts() {
        let mut history = ButtonHistory::new(2);
        history.update(&input_holding(&[A], [0.5, 0.5]));
        assert_eq!(history.counter, 101);
        assert!(!history.is_pressed(A));
        assert_eq!(history.stick(), [0.0, 0.0]);
    }

    #[test]
    fn every_button_is_read_from_its_own_counter() {
        for held in ControllerButton::ALL {
            let mut history = live();
            history.update(&input_holding(&[held], [0.0; 2]));
            for button in ControllerButton::ALL {
                assert_eq!(history.is_pressed(button), button == held, "{held:?}");
            }
        }
    }

    #[test]
    fn a_press_and_a_release_are_seen_for_one_frame() {
        let mut history = live();
        history.update(&input_holding(&[A, Start], [0.25, -0.75]));
        assert!(history.just_pressed(A) && history.just_pressed(Start));
        assert!(history.is_pressed(A) && !history.is_pressed(B));
        assert_eq!(history.frames_since_pressed(A), 1);
        assert_eq!(history.stick(), [0.25, -0.75]);
        history.update(&input_holding(&[A], [0.0, 0.0]));
        assert!(!history.just_pressed(A));
        assert_eq!(history.frames_since_pressed(A), 2);
        assert!(history.just_released(Start) && !history.is_pressed(Start));
        assert_eq!(history.frames_since_released(Start), 1);
        history.update(&input_holding(&[], [0.0, 0.0]));
        assert!(history.just_released(A));
        assert!(!history.just_released(Start));
        assert_eq!(history.frames_since_released(Start), 2);
    }

    #[test]
    fn the_durations_of_the_earlier_states_are_kept() {
        let mut history = live();
        // Up for 100 frames, down for 3 frames, up for 2 so far.
        history.update(&input_holding(&[B], [0.0; 2]));
        history.update(&input_holding(&[B], [0.0; 2]));
        history.update(&input_holding(&[B], [0.0; 2]));
        history.update(&input_holding(&[], [0.0; 2]));
        history.update(&input_holding(&[], [0.0; 2]));
        assert_eq!(history.state_duration(B, 0), 2);
        assert_eq!(history.state_duration(B, 1), 3);
        assert!(!history.pressed_states_ago(B, 0));
        assert!(history.pressed_states_ago(B, 1));
        // The ring has two entries, so the one before that is the current one.
        assert!(!history.pressed_states_ago(B, 2));
    }

    #[test]
    fn the_ring_wraps_round() {
        let mut history = ButtonHistory::new(3);
        history.set_controller(1);
        for frame in 0..7 {
            let held = if frame % 2 == 0 { vec![Z] } else { vec![] };
            history.update(&input_holding(&held, [0.0; 2]));
        }
        // Seven frames, the button changes on each of them (it starts up).
        assert_eq!(history.newest[Z.index()], 7 % 3);
        assert!(history.is_pressed(Z));
        assert_eq!(history.state_duration(Z, 1), 1);
    }

    #[test]
    fn a_timestamp_has_31_bits() {
        let state = ButtonState::new(0x8000_0005, true);
        assert_eq!(state.timestamp(), 5);
        assert_eq!(state.to_word(), (5 << 1) | 1);
        assert_eq!(ButtonState::from_word(state.to_word()), state);
        assert_eq!(ButtonState::from_word(0xFFFF_FFFE).timestamp(), 0x7FFF_FFFF);
    }

    #[test]
    fn the_countdown_flips_a_button_when_it_runs_out() {
        let mut history = ButtonHistory::new(2);
        history.set_mode(HistoryMode::Countdown);
        history.countdown[Z.index()] = 2;
        history.update(&InputState::default());
        assert!(!history.is_pressed(Z));
        history.update(&InputState::default());
        assert!(history.is_pressed(Z));
        assert_eq!(history.countdown[Z.index()], 0);
        assert_eq!(history.state_duration(Z, 1), 101);
        // Entering the mode clears the countdowns.
        history.countdown[A.index()] = 5;
        history.set_mode(HistoryMode::Countdown);
        assert_eq!(history.countdown, [0; BUTTON_COUNT]);
    }

    #[test]
    fn reset_keeps_the_counter_the_mode_and_the_pad() {
        let mut history = live();
        history.update(&input_holding(&[L], [1.0, 1.0]));
        history.reset();
        assert!(!history.is_pressed(L));
        assert_eq!(history.counter, 101);
        assert_eq!(history.mode, HistoryMode::Live);
        assert_eq!(history.controller_index(), 1);
        assert_eq!(history.stick(), [0.0, 0.0]);
    }

    #[test]
    #[should_panic(expected = "divisor of zero")]
    fn an_empty_ring_divides_by_zero() {
        ButtonHistory::new(0).state_duration(A, 1);
    }

    #[test]
    #[should_panic]
    fn a_live_update_without_a_pad_panics() {
        let mut history = ButtonHistory::new(2);
        history.set_mode(HistoryMode::Live);
        history.update(&InputState::default());
    }
}
