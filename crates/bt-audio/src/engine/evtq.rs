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
//! | `func_80026500` (`alEvtqPostEvent`) | [`EventQueue::post`], [`EventQueue::post_with_last_item`] |
//! | `func_800266B0` (`alEvtqFlushType`) | [`EventQueue::flush_type`] |
//!
//! The other half of the TU (registering a player with the synthesizer and
//! allocating voices) belongs to `bt_platform::audio_backend`.
//!
//! The players work on the queue in more ways than libultra's four
//! functions, and those live here too, so that the players never touch the
//! lists:
//!
//! - [`EventQueue::walk_posted`] is the walk of `func_800266B0` with the
//!   test and its consequence as a parameter. [`EventQueue::remove_where`]
//!   is `func_800266B0` with any test; the sound player's `func_800201A4`
//!   (`core1/1E36640.c`) and the sequence player's `func_800298E4` and
//!   `func_8002A6A4` (`core1/1E411A0.c`) are the same walk with other tests,
//!   and the latter two stop early.
//! - [`EventQueue::insert_by_delay`] is the sequence player's `func_80024C9C`
//!   (`core1/1E39CE0.c`), the insertion of a post for an item that holds its
//!   event already. Both share one walk.
//! - [`EventQueue::retime_where`] is the queue half of the sequence player's
//!   tempo change (`func_80024A5C`, `core1/1E39CE0.c`).
//!
//! # Shape
//!
//! The original queue is two intrusive lists of items: the free items and
//! the allocated ones, the events in the order they are due. An item holds
//! its link, the delay after the event before it (`delta`), and 16 bytes of
//! event. The port keeps the items in a pool and the links as indices
//! (`bt_core::collections::LinkNode`), with the two list heads as nodes 0
//! and 1 of the same slice, because the original's heads are nodes too: the
//! first item's `prev` is the head. Item `i` is node `i + HEAD_NODES`; the
//! lists are private, and [`EventQueue::from_parts`], [`EventQueue::links`]
//! and [`EventQueue::items`] hand them to the state checks as they are.
//!
//! The order of the free list is behaviour (which item a post takes), and so
//! is the last free item: only [`EventQueue::post_with_last_item`] takes it
//! (the players post their own timer event with it, so that a full queue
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
//! - **The switch of a post is two names.** `func_80026500` takes the last
//!   free item only for a caller that passes a flag; the port has
//!   [`EventQueue::post`] and [`EventQueue::post_with_last_item`].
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
//! - **Stores of one step in another order.** `func_80024C9C` writes the
//!   item's remaining delay at every step of its walk, the port once at the
//!   end; a removal adds the delay to the next item before or after the
//!   unlink, as each original does. Nothing between those stores can stop
//!   the console, so only the final values are seen.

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

/// What [`EventQueue::walk_posted`] does with the event it visits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visit {
    /// Leave the event and go on.
    Keep,
    /// Take the event out of the queue and go on.
    Remove,
    /// Leave the event and stop.
    Stop,
    /// Take the event out of the queue and stop.
    RemoveAndStop,
}

/// The queue: a pool of items, the free ones and the posted ones.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EventQueue<E> {
    /// The links: [`FREE_LIST`], [`POSTED_LIST`], then one node per item.
    links: Vec<LinkNode>,
    /// The items; item `i` is node `i + HEAD_NODES`.
    items: Vec<QueueItem<E>>,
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

impl<E> EventQueue<E> {
    /// A queue from its lists as they are: the links of the two heads and
    /// the items, and the items. Nothing is checked beyond the sizes; the
    /// state checks load the original's queue with it.
    ///
    /// # Panics
    ///
    /// If there is not one link more than items for each head.
    pub fn from_parts(links: Vec<LinkNode>, items: Vec<QueueItem<E>>) -> EventQueue<E> {
        assert_eq!(
            links.len(),
            items.len() + HEAD_NODES,
            "a queue has a link for each head and each item"
        );
        EventQueue { links, items }
    }

    /// The links: [`FREE_LIST`], [`POSTED_LIST`], then one node per item.
    pub fn links(&self) -> &[LinkNode] {
        &self.links
    }

    /// The items; item `i` is node `i + HEAD_NODES`.
    pub fn items(&self) -> &[QueueItem<E>] {
        &self.items
    }

    /// Whether no event is posted.
    pub fn is_empty(&self) -> bool {
        self.links[POSTED_LIST].next.is_none()
    }

    fn item(&self, node: usize) -> &QueueItem<E> {
        &self.items[node - HEAD_NODES]
    }

    fn item_mut(&mut self, node: usize) -> &mut QueueItem<E> {
        &mut self.items[node - HEAD_NODES]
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
        let item = *self.item(node);
        link_insert_after(&mut self.links, node, FREE_LIST);
        Some((item.event, item.delta))
    }

    /// Posts `event` to happen `delta` microseconds from now: behind every
    /// event that is due at the same time or earlier. [`POST_AT_END`] puts
    /// it behind all events, with no delay after the last one.
    ///
    /// The event is dropped without a sign if fewer than two items are
    /// free: the last one is kept for [`EventQueue::post_with_last_item`].
    #[doc(alias = "func_80026500")]
    pub fn post(&mut self, event: E, delta: i32) {
        self.post_item(event, delta, false);
    }

    /// [`EventQueue::post`], which may also take the last free item; the
    /// event is dropped only if none is free.
    #[doc(alias = "func_80026500")]
    pub fn post_with_last_item(&mut self, event: E, delta: i32) {
        self.post_item(event, delta, true);
    }

    fn post_item(&mut self, event: E, delta: i32, use_last_item: bool) {
        let Some(node) = self.links[FREE_LIST].next else {
            return;
        };
        if self.links[node].next.is_none() && !use_last_item {
            return;
        }
        link_remove(&mut self.links, node);
        self.item_mut(node).event = event;
        self.insert(node, delta, delta == POST_AT_END);
    }

    /// Puts an item that is in neither list into the posted list by its
    /// delay, which counts from now: behind every event that is due at the
    /// same time or earlier. The item's delay becomes the delay after the
    /// event before it. `node` is the item's node (item index plus
    /// [`HEAD_NODES`]); a node that is in a list is linked a second time,
    /// as in the original.
    ///
    /// It is the insertion of [`EventQueue::post`] for an item that holds
    /// its event already, without the special end ([`POST_AT_END`]).
    #[doc(alias = "func_80024C9C")]
    pub fn insert_by_delay(&mut self, node: usize) {
        let delta = self.item(node).delta;
        self.insert(node, delta, false);
    }

    /// The insertion walk: `node` goes in front of the first event that is
    /// due later than `delta`, with what is left of the delay, and that
    /// event keeps the rest of its own. At the end of the list the item
    /// gets what is left, or 0 for `at_end`.
    fn insert(&mut self, node: usize, delta: i32, at_end: bool) {
        let mut remaining = delta;
        let mut before = POSTED_LIST;
        while let Some(next) = self.links[before].next {
            let next_delta = self.item(next).delta;
            if remaining < next_delta {
                self.item_mut(next).delta = next_delta.wrapping_sub(remaining);
                self.item_mut(node).delta = remaining;
                link_insert_after(&mut self.links, node, before);
                return;
            }
            remaining = remaining.wrapping_sub(next_delta);
            before = next;
        }
        self.item_mut(node).delta = if at_end { 0 } else { remaining };
        link_insert_after(&mut self.links, node, before);
    }

    /// Walks the posted events from the first and does with each what
    /// `visit` says. `visit` gets the event and the microseconds from now
    /// until it is due (the delays summed, wrapping). The delay of a removed
    /// event is added to the event behind it, so the others stay due at
    /// their times; its item goes to the front of the free list.
    pub fn walk_posted(&mut self, mut visit: impl FnMut(&E, i32) -> Visit) {
        let mut due = 0i32;
        let mut current = self.links[POSTED_LIST].next;
        while let Some(node) = current {
            let next = self.links[node].next;
            let delta = self.item(node).delta;
            due = due.wrapping_add(delta);
            let visit = visit(&self.item(node).event, due);
            if matches!(visit, Visit::Remove | Visit::RemoveAndStop) {
                self.take_out(node);
                link_insert_after(&mut self.links, node, FREE_LIST);
                // The event behind carries the delay now.
                due = due.wrapping_sub(delta);
            }
            if matches!(visit, Visit::Stop | Visit::RemoveAndStop) {
                return;
            }
            current = next;
        }
    }

    /// Removes every posted event that `matches`
    /// ([`EventQueue::walk_posted`]). The items go to the front of the free
    /// list in the order they are found.
    pub fn remove_where(&mut self, mut matches: impl FnMut(&E) -> bool) {
        self.walk_posted(|event, _| {
            if matches(event) {
                Visit::Remove
            } else {
                Visit::Keep
            }
        });
    }

    /// Moves every posted event that `matches` to a new time: `retime` gets
    /// the microseconds from now until the event is due and returns the new
    /// ones.
    ///
    /// The steps are the sequence player's (`func_80024A5C`): the events
    /// leave the queue first, each with its due time as its delay and its
    /// delay passed on as by [`EventQueue::walk_posted`]. The first one
    /// found heads a list of its own and the others go in right behind that
    /// one, so the list holds the first, then the others from the last
    /// found. Then they go back in, in the list's order, by
    /// [`EventQueue::insert_by_delay`]. If `retime` panics, the events not
    /// yet back stay in that list, as at the original's trap.
    pub fn retime_where(
        &mut self,
        mut matches: impl FnMut(&E) -> bool,
        mut retime: impl FnMut(i32) -> i32,
    ) {
        let mut moved: Option<usize> = None;
        let mut due = 0i32;
        let mut current = self.links[POSTED_LIST].next;
        while let Some(node) = current {
            let next = self.links[node].next;
            let delta = self.item(node).delta;
            due = due.wrapping_add(delta);
            if matches(&self.item(node).event) {
                self.take_out(node);
                match moved {
                    Some(head) => link_insert_after(&mut self.links, node, head),
                    None => {
                        self.links[node] = LinkNode::default();
                        moved = Some(node);
                    }
                }
                self.item_mut(node).delta = due;
                due = due.wrapping_sub(delta);
            }
            current = next;
        }

        let mut current = moved;
        while let Some(node) = current {
            let next = self.links[node].next;
            self.item_mut(node).delta = retime(self.item(node).delta);
            self.insert_by_delay(node);
            current = next;
        }
    }

    /// Unlinks a posted item and adds its delay to the item behind it.
    fn take_out(&mut self, node: usize) {
        if let Some(next) = self.links[node].next {
            let delta = self.item(node).delta;
            let behind = &mut self.item_mut(next).delta;
            *behind = behind.wrapping_add(delta);
        }
        link_remove(&mut self.links, node);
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
            let item = queue.item(node);
            out.push((item.event, item.delta));
            current = queue.links[node].next;
        }
        out
    }

    #[test]
    fn a_new_queue_uses_its_last_item_first() {
        let mut queue = EventQueue::<i16>::new(3);
        assert_eq!(queue.links[FREE_LIST].next, Some(HEAD_NODES + 2));
        assert!(queue.is_empty());
        queue.post(7, 5);
        assert_eq!(queue.links[POSTED_LIST].next, Some(HEAD_NODES + 2));
        assert!(!queue.is_empty());
    }

    #[test]
    fn events_are_ordered_by_time_and_keep_their_order_at_equal_times() {
        let mut queue = EventQueue::<i16>::new(8);
        queue.post(1, 100);
        queue.post(2, 30);
        queue.post(3, 100);
        queue.post(4, 0);
        assert_eq!(posted(&queue), vec![(4, 0), (2, 30), (1, 70), (3, 0)]);
        assert_eq!(queue.next_event(), Some((4, 0)));
        assert_eq!(queue.next_event(), Some((2, 30)));
    }

    #[test]
    fn the_last_item_is_kept_for_those_who_ask() {
        let mut queue = EventQueue::<i16>::new(2);
        queue.post(1, 1);
        queue.post(2, 2);
        assert_eq!(posted(&queue), vec![(1, 1)]);
        queue.post_with_last_item(3, 3);
        assert_eq!(posted(&queue), vec![(1, 1), (3, 2)]);
        queue.post_with_last_item(4, 4);
        assert_eq!(posted(&queue).len(), 2);
    }

    #[test]
    fn post_at_end_has_no_delay() {
        let mut queue = EventQueue::<i16>::new(4);
        queue.post(1, 50);
        queue.post(2, POST_AT_END);
        assert_eq!(posted(&queue), vec![(1, 50), (2, 0)]);
    }

    #[test]
    fn a_flushed_event_passes_its_delay_on() {
        let mut queue = EventQueue::<i16>::new(4);
        queue.post(1, 10);
        queue.post(2, 30);
        queue.post(1, 60);
        queue.flush_type(1);
        assert_eq!(posted(&queue), vec![(2, 30)]);
        assert_eq!(queue.next_event(), Some((2, 30)));
        assert_eq!(queue.next_event(), None);
    }

    #[test]
    fn an_item_is_inserted_by_its_delay() {
        let mut queue = EventQueue::<i16>::new(4);
        queue.post(1, 10);
        queue.post(2, 30);
        // Take the next free item by hand, as the tempo change holds one.
        let node = queue.links[FREE_LIST].next.unwrap();
        link_remove(&mut queue.links, node);
        *queue.item_mut(node) = QueueItem {
            delta: 10,
            event: 3,
        };
        queue.insert_by_delay(node);
        assert_eq!(posted(&queue), vec![(1, 10), (3, 0), (2, 20)]);
    }

    #[test]
    fn a_walk_sees_due_times_and_stops_where_asked() {
        let mut queue = EventQueue::<i16>::new(6);
        queue.post(1, 10);
        queue.post(2, 30);
        queue.post(3, 60);
        queue.post(4, 100);
        let mut seen = Vec::new();
        queue.walk_posted(|&event, due| {
            seen.push((event, due));
            match event {
                2 => Visit::Remove,
                3 => Visit::RemoveAndStop,
                _ => Visit::Keep,
            }
        });
        // The due times stay those of the queue as it was.
        assert_eq!(seen, vec![(1, 10), (2, 30), (3, 60)]);
        assert_eq!(posted(&queue), vec![(1, 10), (4, 90)]);
    }

    #[test]
    fn retimed_events_go_back_in_at_their_new_times() {
        let mut queue = EventQueue::<i16>::new(6);
        queue.post(1, 10);
        queue.post(2, 30);
        queue.post(1, 60);
        queue.post(3, 100);
        // Every event of type 1 at twice its time from now.
        queue.retime_where(|&event| event == 1, |due| due * 2);
        assert_eq!(posted(&queue), vec![(1, 20), (2, 10), (3, 70), (1, 20)]);
    }
}
