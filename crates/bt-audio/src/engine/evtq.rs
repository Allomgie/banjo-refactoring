//! The event queue of the audio engine: events ordered by time, each stored
//! with the delay after the event before it.
//!
//! # What is ported
//!
//! The first half of `core1/1E3DEF0.c` (decomp `dd255b2`), libultra's
//! `alEvtq*` functions as Rare changed them, 4 functions:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800263C0` (`alEvtqNew`) | [`EventQueue::new`] |
//! | `func_8002645C` (`alEvtqNextEvent`) | [`EventQueue::next_event`] |
//! | `func_80026500` (`alEvtqPostEvent`) | [`EventQueue::post`] |
//! | `func_800266B0` (`alEvtqFlushType`) | [`EventQueue::flush_type`] |
//!
//! The other half of the TU (registering a player with the synthesizer and
//! allocating voices) belongs to `bt_platform::audio_backend`.
//!
//! [`EventQueue::remove_where`] is the loop of `func_800266B0` with the test
//! as a parameter. The sound player has the same loop with another test
//! (`func_800201A4` of `core1/1E36640.c`), and uses it from there.
//!
//! # Shape
//!
//! The original queue is two intrusive lists of items: the free items and
//! the allocated ones, the events in the order they are due. An item holds
//! its link, the delay after the event before it (`delta`), and 16 bytes of
//! event. The port keeps the items in a pool and the links as indices
//! (`bt_core::collections::LinkNode`), with the two list heads as nodes 0
//! and 1 of the same slice, because the original's heads are nodes too: the
//! first item's `prev` is the head.
//!
//! The order of the free list is behaviour (which item a post takes), and so
//! is the last free item: a post only takes it for a caller that says so
//! (the players keep it for their own timer event, so that a full queue
//! cannot stop the player).
//!
//! # Equivalence decisions
//!
//! - **The event is a type parameter.** The original copies 16 bytes; what
//!   they mean is the player's business. [`EventQueue`] stores any `Copy`
//!   type. Only [`EventQueue::flush_type`] looks into an event, through
//!   [`TypedEvent`].
//! - **An empty queue is `None`.** `func_8002645C` writes the type -1 into
//!   the caller's event and returns a delay of 0;
//!   [`EventQueue::next_event`] returns `None`, and the caller does what it
//!   needs (the sound player marks its current event).
//! - **No interrupt masking.** The original masks interrupts around every
//!   function body, because the game thread posts while the audio thread
//!   runs. The port's queue is owned by its player and has no lock.
//! - **The event counter is dropped.** `func_800263C0` clears a counter
//!   behind the two list heads (libultra's `eventCount`); no function of the
//!   game reads or writes it afterwards (assumption A: no reference in the
//!   C of the audio library).
//! - **Arithmetic wraps like the original's.** The delays are `s32` and are
//!   added and subtracted without checks.
//! - **A posted delay of `i32::MAX`** means "after everything": the item is
//!   put at the end with a delay of 0, as in the original. The walk to the
//!   end still subtracts the delays it passes, which changes nothing that is
//!   stored.

use bt_core::collections::{LinkNode, link_insert_after, link_remove};

/// The node of the list of free items.
pub const FREE_LIST: usize = 0;
/// The node of the list of posted events, in the order they are due.
pub const POSTED_LIST: usize = 1;
/// The number of list heads in front of the item nodes: item `i` is node
/// `i + HEAD_NODES`.
pub const HEAD_NODES: usize = 2;

/// The delay that puts an event behind every other one.
pub const POST_AT_END: i32 = i32::MAX;

/// An event whose type code [`EventQueue::flush_type`] can read: the first
/// halfword of the original's 16 bytes.
pub trait TypedEvent {
    /// The type code.
    fn type_code(&self) -> i16;
}

/// One item of the pool: an event and its delay after the event before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct QueueItem<E> {
    /// Microseconds after the previous event of the queue (after "now" for
    /// the first one).
    pub delta: i32,
    /// The event. A free item keeps the event it held last.
    pub event: E,
}

/// The queue: a pool of items, the free ones and the posted ones.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EventQueue<E> {
    /// The links: [`FREE_LIST`], [`POSTED_LIST`], then one node per item.
    pub links: Vec<LinkNode>,
    /// The items; item `i` is node `i + HEAD_NODES`.
    pub items: Vec<QueueItem<E>>,
}

impl<E: Copy + Default> EventQueue<E> {
    /// A queue with `item_count` items, all free. Each item is put at the
    /// front of the free list, so the last one is the first to be used.
    #[doc(alias = "func_800263C0")]
    pub fn new(item_count: usize) -> EventQueue<E> {
        let mut queue = EventQueue {
            links: vec![LinkNode::default(); HEAD_NODES + item_count],
            items: vec![QueueItem::default(); item_count],
        };
        for item in 0..item_count {
            link_insert_after(&mut queue.links, item + HEAD_NODES, FREE_LIST);
        }
        queue
    }
}

impl<E: Copy> EventQueue<E> {
    /// Takes the first posted event out of the queue and returns it with its
    /// delay; `None` if nothing is posted. The item goes to the front of the
    /// free list.
    #[doc(alias = "func_8002645C")]
    pub fn next_event(&mut self) -> Option<(E, i32)> {
        let node = self.links[POSTED_LIST].next?;
        link_remove(&mut self.links, node);
        let event = self.items[node - HEAD_NODES].event;
        link_insert_after(&mut self.links, node, FREE_LIST);
        Some((event, self.items[node - HEAD_NODES].delta))
    }

    /// Posts `event` to happen `delta` microseconds from now: behind every
    /// event that is due at the same time or earlier. [`POST_AT_END`] puts
    /// it behind all events, with no delay after the last one.
    ///
    /// The event is dropped without a sign if no item is free, and also if
    /// only one is free and `use_last_item` is not set.
    #[doc(alias = "func_80026500")]
    pub fn post(&mut self, event: E, delta: i32, use_last_item: bool) {
        let Some(node) = self.links[FREE_LIST].next else {
            return;
        };
        if self.links[node].next.is_none() && !use_last_item {
            return;
        }
        link_remove(&mut self.links, node);
        self.items[node - HEAD_NODES].event = event;

        let at_end = delta == POST_AT_END;
        let mut delta = delta;
        let mut before = POSTED_LIST;
        loop {
            let Some(next) = self.links[before].next else {
                self.items[node - HEAD_NODES].delta = if at_end { 0 } else { delta };
                link_insert_after(&mut self.links, node, before);
                return;
            };
            let next_delta = self.items[next - HEAD_NODES].delta;
            if delta < next_delta {
                self.items[node - HEAD_NODES].delta = delta;
                self.items[next - HEAD_NODES].delta = next_delta.wrapping_sub(delta);
                link_insert_after(&mut self.links, node, before);
                return;
            }
            delta = delta.wrapping_sub(next_delta);
            before = next;
        }
    }

    /// Removes every posted event that `matches`. The delay of a removed
    /// event is added to the event behind it, so the others stay due at
    /// their times. The items go to the front of the free list in the order
    /// they are found.
    pub fn remove_where(&mut self, mut matches: impl FnMut(&E) -> bool) {
        let mut current = self.links[POSTED_LIST].next;
        while let Some(node) = current {
            let next = self.links[node].next;
            if matches(&self.items[node - HEAD_NODES].event) {
                if let Some(next) = next {
                    let removed = self.items[node - HEAD_NODES].delta;
                    let delta = &mut self.items[next - HEAD_NODES].delta;
                    *delta = delta.wrapping_add(removed);
                }
                link_remove(&mut self.links, node);
                link_insert_after(&mut self.links, node, FREE_LIST);
            }
            current = next;
        }
    }
}

impl<E: Copy + TypedEvent> EventQueue<E> {
    /// Removes every posted event of type `type_code`
    /// ([`EventQueue::remove_where`]).
    #[doc(alias = "func_800266B0")]
    pub fn flush_type(&mut self, type_code: i16) {
        self.remove_where(|event| event.type_code() == type_code);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl TypedEvent for i16 {
        fn type_code(&self) -> i16 {
            *self
        }
    }

    /// The posted events with their delays, in order.
    fn posted(queue: &EventQueue<i16>) -> Vec<(i16, i32)> {
        let mut out = Vec::new();
        let mut current = queue.links[POSTED_LIST].next;
        while let Some(node) = current {
            let item = &queue.items[node - HEAD_NODES];
            out.push((item.event, item.delta));
            current = queue.links[node].next;
        }
        out
    }

    #[test]
    fn a_new_queue_uses_its_last_item_first() {
        let mut queue = EventQueue::<i16>::new(3);
        assert_eq!(queue.links[FREE_LIST].next, Some(HEAD_NODES + 2));
        queue.post(7, 5, false);
        assert_eq!(queue.links[POSTED_LIST].next, Some(HEAD_NODES + 2));
    }

    #[test]
    fn events_are_ordered_by_time_and_keep_their_order_at_equal_times() {
        let mut queue = EventQueue::<i16>::new(8);
        queue.post(1, 100, false);
        queue.post(2, 30, false);
        queue.post(3, 100, false);
        queue.post(4, 0, false);
        assert_eq!(posted(&queue), vec![(4, 0), (2, 30), (1, 70), (3, 0)]);
        assert_eq!(queue.next_event(), Some((4, 0)));
        assert_eq!(queue.next_event(), Some((2, 30)));
    }

    #[test]
    fn the_last_item_is_kept_for_those_who_ask() {
        let mut queue = EventQueue::<i16>::new(2);
        queue.post(1, 1, false);
        queue.post(2, 2, false);
        assert_eq!(posted(&queue), vec![(1, 1)]);
        queue.post(3, 3, true);
        assert_eq!(posted(&queue), vec![(1, 1), (3, 2)]);
        queue.post(4, 4, true);
        assert_eq!(posted(&queue).len(), 2);
    }

    #[test]
    fn post_at_end_has_no_delay() {
        let mut queue = EventQueue::<i16>::new(4);
        queue.post(1, 50, false);
        queue.post(2, POST_AT_END, false);
        assert_eq!(posted(&queue), vec![(1, 50), (2, 0)]);
    }

    #[test]
    fn a_flushed_event_passes_its_delay_on() {
        let mut queue = EventQueue::<i16>::new(4);
        queue.post(1, 10, false);
        queue.post(2, 30, false);
        queue.post(1, 60, false);
        queue.flush_type(1);
        assert_eq!(posted(&queue), vec![(2, 30)]);
        assert_eq!(queue.next_event(), Some((2, 30)));
        assert_eq!(queue.next_event(), None);
    }
}
