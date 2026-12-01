//! The interrupt's arguments and its deferred queue (`Interrupt`, `core2/1E72EA0.c`).
//!
//! The block at +0xC0 of a player: the arguments a sender fills in for the running state's hook
//! and the queue of five interrupts a state could not take. This step (4c K0-a) ports the getters
//! [`Interrupt::value`] (`func_80099A34`, `func_80099A40`), [`Interrupt::marker`]
//! (`func_80099A4C`), [`Interrupt::word`] (`func_80099A58`, `func_80099A64`, `func_80099A70`) and
//! [`Interrupt::position`] (`func_80099A7C`), the setters [`Interrupt::set_marker`]
//! (`func_8009AD14`) and [`Interrupt::set_word`] (`func_8009AD20`, and the two words that follow
//! it, `func_8009AD2C` and `func_8009AD38`, merged into the one item), and
//! [`Interrupt::queue`] (`func_8009989C`). Wave 4c's rest adds the setters of the floats
//! ([`Interrupt::set_value`], `func_8009ACF4` and `func_8009AD04`) and of the position
//! ([`Interrupt::set_position`], `func_8009AD44`), the reset ([`Interrupt::reset`],
//! `func_8009AC6C`) and the replay of one queued interrupt ([`replay_queued_interrupt`],
//! `func_80099970`).
//!
//! Equivalence decisions:
//!
//! * A float or word index beyond the block's two floats or three words panics (Q-4c3-6): the
//!   original's getters are one function per field and the merged items take the index.
//! * The queue is a fixed array: a freed entry keeps its arguments, and a queued interrupt leaves
//!   the entry's second and third words as they were (O3, O10).
//! * The replay copies the arguments back and frees the entry **before** it sends the code, so a
//!   hook that queues the same code again finds the entry free.

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::InterruptArgs;
use crate::actors::player::InterruptId;
use crate::actors::player::PlayerSlot;
use crate::actors::player::QueuedInterrupt;
use crate::actors::player::state_machine::control_locks::SendBounds;
use crate::actors::player::state_machine::send_interrupt;
use bt_core::math::vec3::Vec3;

/// interrupt T1. +0xC0, 0xF0 bytes.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Interrupt {
    pub args: InterruptArgs, // +0x00
    /// +0x24: no function of the group reads or writes it (interrupt §3).
    pub unknown_24: u32,
    pub queue: [QueuedInterrupt; Interrupt::QUEUE_ROOM], // +0x28
}
impl Interrupt {
    pub const QUEUE_ROOM: usize = 5;
}

impl Interrupt {
    /// The float of the arguments at `index` (0 or 1).
    ///
    /// # Panics
    ///
    /// If `index` is beyond the two floats.
    #[doc(alias = "func_80099A34")]
    #[doc(alias = "func_80099A40")]
    pub fn value(&self, index: usize) -> f32 {
        *self
            .args
            .values
            .get(index)
            .unwrap_or_else(|| panic!("interrupt value {index} is beyond the two of the block"))
    }

    /// The marker of the arguments.
    #[doc(alias = "func_80099A4C")]
    pub fn marker(&self) -> Option<MarkerId> {
        self.args.marker
    }

    /// The word of the arguments at `index` (0 to 2).
    ///
    /// # Panics
    ///
    /// If `index` is beyond the three words.
    #[doc(alias = "func_80099A58")]
    #[doc(alias = "func_80099A64")]
    #[doc(alias = "func_80099A70")]
    pub fn word(&self, index: usize) -> i32 {
        *self
            .args
            .words
            .get(index)
            .unwrap_or_else(|| panic!("interrupt word {index} is beyond the three of the block"))
    }

    /// The position of the arguments.
    #[doc(alias = "func_80099A7C")]
    pub fn position(&self) -> Vec3 {
        self.args.position
    }

    /// Sets the marker of the arguments.
    #[doc(alias = "func_8009AD14")]
    pub fn set_marker(&mut self, marker: Option<MarkerId>) {
        self.args.marker = marker;
    }

    /// Sets the word of the arguments at `index` (0 to 2).
    ///
    /// # Panics
    ///
    /// If `index` is beyond the three words.
    #[doc(alias = "func_8009AD20")]
    #[doc(alias = "func_8009AD2C")]
    #[doc(alias = "func_8009AD38")]
    pub fn set_word(&mut self, index: usize, value: i32) {
        *self
            .args
            .words
            .get_mut(index)
            .unwrap_or_else(|| panic!("interrupt word {index} is beyond the three of the block")) =
            value;
    }

    /// Sets the float of the arguments at `index` (0 or 1).
    ///
    /// # Panics
    ///
    /// If `index` is beyond the two floats.
    #[doc(alias = "func_8009ACF4")]
    #[doc(alias = "func_8009AD04")]
    pub fn set_value(&mut self, index: usize, value: f32) {
        *self
            .args
            .values
            .get_mut(index)
            .unwrap_or_else(|| panic!("interrupt value {index} is beyond the two of the block")) =
            value;
    }

    /// Sets the position of the arguments (a copy).
    #[doc(alias = "func_8009AD44")]
    pub fn set_position(&mut self, position: &Vec3) {
        self.args.position = *position;
    }

    /// The init step of the block: the first word is 0, the marker none, the position zero and
    /// the code of each of the five queue entries 0. The floats, the second and third words,
    /// `unknown_24` and the entries' arguments keep their bytes.
    #[doc(alias = "func_8009AC6C")]
    pub fn reset(&mut self) {
        self.args.words[0] = 0;
        self.args.marker = None;
        self.args.position = Vec3::default();
        for entry in &mut self.queue {
            entry.id = InterruptId(0);
        }
    }

    /// Takes the first queued interrupt in use: copies its float, marker, first word and
    /// position back into the arguments (in that order), frees the entry and returns its code.
    /// The entry's second and third words are not copied.
    fn take_queued(&mut self) -> Option<InterruptId> {
        let entry = self.queue.iter_mut().find(|entry| entry.id.0 != 0)?;
        let queued = *entry;
        entry.id = InterruptId(0);
        self.args.values = queued.args.values;
        self.args.marker = queued.args.marker;
        self.args.words[0] = queued.args.words[0];
        self.args.position = queued.args.position;
        Some(queued.id)
    }

    /// Queues `interrupt` with a copy of the arguments for a later frame: into the first free
    /// entry, unless an entry holds the code already (a free entry holds 0) or all are taken.
    /// The entry's second and third words keep their bytes.
    #[doc(alias = "func_8009989C")]
    pub fn queue(&mut self, interrupt: InterruptId) {
        if self.queue.iter().any(|entry| entry.id == interrupt) {
            return;
        }
        let args = self.args;
        if let Some(entry) = self.queue.iter_mut().find(|entry| entry.id.0 == 0) {
            entry.id = interrupt;
            entry.args.words[0] = args.words[0];
            entry.args.values = args.values;
            entry.args.marker = args.marker;
            entry.args.position = args.position;
        }
    }
}

/// Sends one queued interrupt again (`func_80099970`, the lifecycle's update): the first entry in
/// use gets its arguments copied back, is freed, and its code is sent. One entry per call;
/// nothing for an empty queue.
#[doc(alias = "func_80099970")]
pub fn replay_queued_interrupt<W: SendBounds>(world: &mut W, player: PlayerSlot) {
    let queued = world.player_mut(player).interrupt.take_queued();
    if let Some(interrupt) = queued {
        send_interrupt(world, player, interrupt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(seed: f32) -> InterruptArgs {
        InterruptArgs {
            values: [seed, seed + 1.0],
            position: Vec3::new(seed + 2.0, seed + 3.0, seed + 4.0),
            marker: Some(MarkerId(7)),
            words: [10, 11, 12],
        }
    }

    fn interrupt() -> Interrupt {
        let free = QueuedInterrupt {
            args: InterruptArgs {
                words: [-1, -2, -3],
                ..args(100.0)
            },
            id: InterruptId(0),
        };
        Interrupt {
            args: args(1.0),
            unknown_24: 0,
            queue: [free; Interrupt::QUEUE_ROOM],
        }
    }

    #[test]
    fn the_getters_and_setters_address_one_field_each() {
        let mut interrupt = interrupt();
        assert_eq!((interrupt.value(0), interrupt.value(1)), (1.0, 2.0));
        assert_eq!(interrupt.position(), Vec3::new(3.0, 4.0, 5.0));
        assert_eq!(interrupt.marker(), Some(MarkerId(7)));
        interrupt.set_marker(None);
        interrupt.set_word(2, -5);
        assert_eq!(interrupt.marker(), None);
        assert_eq!([0, 1, 2].map(|index| interrupt.word(index)), [10, 11, -5]);
    }

    #[test]
    #[should_panic(expected = "interrupt word 3 is beyond the three of the block")]
    fn a_word_beyond_the_third_panics() {
        interrupt().word(3);
    }

    #[test]
    #[should_panic(expected = "interrupt value 2 is beyond the two of the block")]
    fn a_value_beyond_the_second_panics() {
        interrupt().value(2);
    }

    #[test]
    fn queue_takes_the_first_free_entry_and_keeps_its_other_words() {
        let mut interrupt = interrupt();
        interrupt.queue(InterruptId(5));
        assert_eq!(interrupt.queue[0].id, InterruptId(5));
        assert_eq!(interrupt.queue[0].args.values, [1.0, 2.0]);
        assert_eq!(interrupt.queue[0].args.words, [10, -2, -3]);
        interrupt.args.words[0] = 99;
        interrupt.queue(InterruptId(6));
        // the second entry copied word 0 only: words 1 and 2 are the entry's own
        assert_eq!(interrupt.queue[1].args.words, [99, -2, -3]);
        assert_eq!(interrupt.queue[1].id, InterruptId(6));
    }

    #[test]
    fn queue_ignores_a_code_queued_already_and_a_full_queue() {
        let mut interrupt = interrupt();
        interrupt.queue(InterruptId(5));
        interrupt.args.values[0] = 50.0;
        interrupt.queue(InterruptId(5));
        assert_eq!(interrupt.queue[1].id, InterruptId(0));
        for code in 6..10 {
            interrupt.queue(InterruptId(code));
        }
        let full = interrupt.clone();
        interrupt.queue(InterruptId(99));
        assert_eq!(interrupt, full);
    }

    #[test]
    fn queue_of_the_code_zero_finds_a_free_entry_holding_it() {
        let mut interrupt = interrupt();
        let before = interrupt.clone();
        interrupt.queue(InterruptId(0));
        assert_eq!(interrupt, before);
    }

    #[test]
    fn the_float_and_position_setters_store_one_field_each() {
        let mut interrupt = interrupt();
        interrupt.set_value(1, -9.0);
        interrupt.set_position(&Vec3::new(7.0, 8.0, 9.0));
        assert_eq!((interrupt.value(0), interrupt.value(1)), (1.0, -9.0));
        assert_eq!(interrupt.position(), Vec3::new(7.0, 8.0, 9.0));
    }

    #[test]
    #[should_panic(expected = "interrupt value 2 is beyond the two of the block")]
    fn setting_a_value_beyond_the_second_panics() {
        interrupt().set_value(2, 0.0);
    }

    #[test]
    fn the_reset_clears_the_first_word_marker_position_and_codes_only() {
        let mut interrupt = interrupt();
        interrupt.unknown_24 = 5;
        interrupt.queue[1].id = InterruptId(0x1F);
        interrupt.queue[4].id = InterruptId(0x20);
        interrupt.reset();
        assert_eq!(interrupt.word(0), 0);
        assert_eq!(interrupt.marker(), None);
        assert_eq!(interrupt.position(), Vec3::default());
        assert_eq!(
            (interrupt.value(0), interrupt.word(1), interrupt.unknown_24),
            (1.0, 11, 5)
        );
        assert!(interrupt.queue.iter().all(|entry| entry.id.0 == 0));
        assert_eq!(interrupt.queue[1].args.words, [-1, -2, -3]);
    }

    #[test]
    fn taking_a_queued_interrupt_frees_the_first_entry_in_use_and_copies_five_fields() {
        let mut interrupt = interrupt();
        interrupt.queue[2] = QueuedInterrupt {
            args: args(50.0),
            id: InterruptId(0x21),
        };
        interrupt.queue[3].id = InterruptId(0x22);
        assert_eq!(interrupt.take_queued(), Some(InterruptId(0x21)));
        assert_eq!(interrupt.queue[2].id.0, 0);
        assert_eq!(interrupt.queue[3].id, InterruptId(0x22));
        assert_eq!((interrupt.value(0), interrupt.value(1)), (50.0, 51.0));
        assert_eq!(interrupt.position(), Vec3::new(52.0, 53.0, 54.0));
        assert_eq!([0, 1, 2].map(|index| interrupt.word(index)), [10, 11, 12]);
        assert_eq!(interrupt.take_queued(), Some(InterruptId(0x22)));
        assert_eq!(interrupt.take_queued(), None);
    }
}
