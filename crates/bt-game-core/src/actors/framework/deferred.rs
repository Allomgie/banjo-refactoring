//! The queue of calls deferred to after the actor loop (`ch/bad/diesetup.c`,
//! `ch/bad/dieDll.c`): wave 4a, group 2 (`spawn_respawn.md` T12).
//! **Step K0-D declares the queue and the word conversions**; **step K0-g2
//! ports** `func_80800000_chbaddiesetup` ([`DeferredCalls::has_room`]) and
//! `func_800A5D60` (`DeferredWorld::deferred_mut`); the pushes
//! (`chbaddiesetup_entrypoint_0` to `_6`), the flush and the by-value
//! spawn wrappers are the unit's rest.
//!
//! The queue depends on the world's type (it holds hooks), so it is not a
//! field of `Framework`: it is reached through `DeferredWorld` (R-generic).
//!
//! - **\[E\]** `func_800A5D60` gives the address of the state block
//!   `D_80127110` (the block pointer and the count). The plan merges it
//!   into the accessor [`DeferredWorld::deferred_mut`](super::world::DeferredWorld::deferred_mut) (F56), which carries
//!   the alias.
//! - **\[E\]** The room test of `func_80800000_chbaddiesetup` is `count != 22`
//!   as the original writes it, so a count above 22 (which no push can make)
//!   still has room.

use super::markers::MarkerId;
use bt_core::math::vec3::Vec3;

use super::kind::ActorId;

/// The number of calls the queue holds (R-4.11: a full queue drops the
/// call, as the original does).
pub const DEFERRED_CAPACITY: usize = 22;

/// The number of words a deferred call can carry.
pub const DEFERRED_WORDS: usize = 6;

/// A hook the queue calls after the actor loop, with the words queued.
pub type DeferredHook<W> = fn(&mut W, &[u32]);

/// One queued call, 0x20 bytes in the original. The words a push does not
/// write keep their old values (O10: the oracle compares the block).
pub struct DeferredCall<W> {
    /// The hook (+0x00); `None` for the stored 0.
    pub hook: Option<DeferredHook<W>>,
    /// The words (+0x04).
    pub words: [u32; DEFERRED_WORDS],
    /// How many words the call carries (+0x1C).
    pub count: i32,
}

impl<W> Clone for DeferredCall<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for DeferredCall<W> {}

impl<W> Default for DeferredCall<W> {
    /// An empty call: no hook, no words.
    fn default() -> Self {
        DeferredCall {
            hook: None,
            words: [0; DEFERRED_WORDS],
            count: 0,
        }
    }
}

/// The queue of deferred calls (T12): the block of `D_80127110` and its
/// count (`D_80127114`).
pub struct DeferredCalls<W> {
    /// The block of calls; `None` before the population's set-up and after
    /// its tear-down (a push then drops the call, as the original).
    pub calls: Option<Box<[DeferredCall<W>; DEFERRED_CAPACITY]>>,
    /// The number of calls queued.
    pub count: u8,
}

impl<W> Default for DeferredCalls<W> {
    /// No block, no calls.
    fn default() -> Self {
        DeferredCalls {
            calls: None,
            count: 0,
        }
    }
}

impl<W> DeferredCalls<W> {
    /// Queues a call of a hook with words (`chbaddiesetup_entrypoint_0` to
    /// `_6`, seven copies that differ in the number of words): the hook, the
    /// words given and their number are stored in the next call and the count
    /// goes up. The call's other words keep their old bytes (O10). Nothing
    /// is queued when there is no room (no block, or 22 calls).
    ///
    /// # Panics
    ///
    /// For more than six words, and for a count above 22 (the test of the
    /// room is for exactly 22, so the original writes the call beside its
    /// block there; no push makes such a count, so the glitch is latent).
    #[doc(alias = "chbaddiesetup_entrypoint_0")]
    #[doc(alias = "chbaddiesetup_entrypoint_4")]
    #[doc(alias = "chbaddiesetup_entrypoint_5")]
    pub fn push(&mut self, hook: DeferredHook<W>, words: &[u32]) {
        assert!(
            words.len() <= DEFERRED_WORDS,
            "a deferred call carries at most {DEFERRED_WORDS} words, not {}",
            words.len()
        );
        if !self.has_room() {
            return;
        }
        assert!(
            usize::from(self.count) < DEFERRED_CAPACITY,
            "a deferred call is queued inside the block"
        );
        let call = &mut self.calls.as_mut().expect("has_room says the block exists")
            [usize::from(self.count)];
        call.hook = Some(hook);
        call.words[..words.len()].copy_from_slice(words);
        call.count = words.len() as i32;
        self.count += 1;
    }

    /// Whether a call can be queued: the block exists and holds fewer than
    /// 22 calls (the test is for exactly 22, as in the original).
    #[doc(alias = "func_80800000_chbaddiesetup")]
    pub fn has_room(&self) -> bool {
        self.calls.is_some() && usize::from(self.count) != DEFERRED_CAPACITY
    }
}

/// An actor id and a position, as the by-value spawn wrappers take them (the
/// arguments a caller defers).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnAt {
    /// The kind to spawn.
    pub actor_id: ActorId,
    /// Where to spawn it.
    pub position: Vec3,
}

/// The word of a float: the callers of the deferred calls pass floats as
/// their bit patterns (Q-4a-6, O5).
pub fn float_word(value: f32) -> u32 {
    value.to_bits()
}

/// The float of a word ([`float_word`]).
pub fn word_float(word: u32) -> f32 {
    f32::from_bits(word)
}

/// The word of a marker: its slot plus one (0 stands for no marker).
pub fn marker_word(marker: MarkerId) -> u32 {
    u32::from(marker.0) + 1
}

/// The marker of a word ([`marker_word`]); `None` for 0.
///
/// # Panics
///
/// If the word is no marker's (more than the pool's slots).
pub fn word_marker(word: u32) -> Option<MarkerId> {
    let slot = word.checked_sub(1)?;
    Some(MarkerId(u8::try_from(slot).expect(
        "a queued word that names a marker holds its slot plus one",
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::world::DeferredWorld;

    #[test]
    fn a_float_travels_as_its_bit_pattern() {
        for value in [0.0, -0.0, 1.5, -1234.25, f32::MIN_POSITIVE, f32::MAX] {
            assert_eq!(word_float(float_word(value)).to_bits(), value.to_bits());
        }
        assert_eq!(float_word(1.0), 0x3F80_0000);
        assert_eq!(float_word(-2.0), 0xC000_0000);
        assert_eq!(word_float(0x4048_0000), 3.125);
        assert!(word_float(0x7FC0_0000).is_nan());
    }

    #[test]
    fn a_marker_travels_as_its_slot_plus_one() {
        assert_eq!(marker_word(MarkerId(0)), 1);
        assert_eq!(marker_word(MarkerId(199)), 200);
        assert_eq!(word_marker(0), None);
        assert_eq!(word_marker(1), Some(MarkerId(0)));
        assert_eq!(word_marker(200), Some(MarkerId(199)));
        for slot in 0..=255u8 {
            assert_eq!(
                word_marker(marker_word(MarkerId(slot))),
                Some(MarkerId(slot))
            );
        }
    }

    #[test]
    #[should_panic(expected = "a queued word that names a marker holds its slot plus one")]
    fn a_word_beyond_the_pool_names_no_marker() {
        let _ = word_marker(0x102);
    }

    #[test]
    fn the_queue_starts_without_a_block() {
        let queue = DeferredCalls::<()>::default();
        assert!(queue.calls.is_none());
        assert_eq!(queue.count, 0);
        let call = DeferredCall::<()>::default();
        assert!(call.hook.is_none() && call.words == [0; 6] && call.count == 0);
        assert_eq!((DEFERRED_CAPACITY, DEFERRED_WORDS), (22, 6));
    }

    #[test]
    fn the_queue_has_room_for_exactly_22_calls_and_a_block() {
        let mut queue = DeferredCalls::<()>::default();
        assert!(!queue.has_room(), "no block, no room");
        queue.count = 3;
        assert!(!queue.has_room(), "the count does not make a block");
        queue.calls = Some(Box::new([DeferredCall::default(); DEFERRED_CAPACITY]));
        for count in 0..=21 {
            queue.count = count;
            assert!(queue.has_room(), "{count} calls");
        }
        queue.count = 22;
        assert!(!queue.has_room(), "full");
        for count in [23, 100, 255] {
            queue.count = count;
            assert!(queue.has_room(), "the test is for exactly 22 ({count})");
        }
        queue.count = 0;
        assert!(queue.has_room());
    }

    struct QueueWorld {
        framework: crate::actors::framework::world::Framework,
        queue: DeferredCalls<QueueWorld>,
    }

    impl crate::actors::framework::world::ActorWorld for QueueWorld {
        unreached_actor_world!("the unit tests of deferred");
        fn framework(&self) -> &crate::actors::framework::world::Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut crate::actors::framework::world::Framework {
            &mut self.framework
        }
        fn kind_info(
            &mut self,
            _: crate::actors::framework::kind::KindRef,
        ) -> &crate::actors::framework::kind::ActorInfo<Self> {
            unreachable!("no kind is asked")
        }
    }

    impl DeferredWorld for QueueWorld {
        fn deferred(&self) -> &DeferredCalls<Self> {
            &self.queue
        }
        fn deferred_mut(&mut self) -> &mut DeferredCalls<Self> {
            &mut self.queue
        }
    }

    #[test]
    fn the_accessor_hands_out_the_worlds_queue() {
        let mut world = QueueWorld {
            framework: Default::default(),
            queue: DeferredCalls::default(),
        };
        world.deferred_mut().count = 9;
        assert_eq!(world.queue.count, 9);
        assert_eq!(world.deferred_mut().count, 9);
    }
}

#[cfg(test)]
mod k1_tests {
    use super::*;

    fn hook(_: &mut (), _: &[u32]) {}

    #[test]
    fn a_push_stores_the_words_given_and_leaves_the_others() {
        let mut queue = DeferredCalls::<()>::default();
        queue.push(hook, &[1]);
        assert_eq!(queue.count, 0, "no block: the call is dropped");
        queue.calls = Some(Box::new([DeferredCall::default(); DEFERRED_CAPACITY]));
        queue.calls.as_mut().unwrap()[0].words = [9; DEFERRED_WORDS];
        queue.push(hook, &[1, 2]);
        let call = queue.calls.as_ref().unwrap()[0];
        assert_eq!((queue.count, call.count), (1, 2));
        assert_eq!(call.words, [1, 2, 9, 9, 9, 9]);
        assert!(call.hook.is_some());
    }

    #[test]
    fn a_full_queue_drops_the_call_and_seven_words_are_a_fault() {
        let mut queue = DeferredCalls::<()> {
            calls: Some(Box::new([DeferredCall::default(); DEFERRED_CAPACITY])),
            ..DeferredCalls::default()
        };
        for _ in 0..DEFERRED_CAPACITY + 3 {
            queue.push(hook, &[]);
        }
        assert_eq!(usize::from(queue.count), DEFERRED_CAPACITY);
        let result = std::panic::catch_unwind(|| {
            let mut queue = DeferredCalls::<()>::default();
            queue.push(hook, &[0; 7]);
        });
        assert!(result.is_err());
    }

    #[test]
    #[should_panic(expected = "a deferred call is queued inside the block")]
    fn a_count_beside_the_block_is_a_panic_at_the_push() {
        fn hook(_: &mut (), _: &[u32]) {}
        let mut queue: DeferredCalls<()> = DeferredCalls {
            calls: Some(Box::new([DeferredCall::default(); DEFERRED_CAPACITY])),
            count: 23,
        };
        queue.push(hook, &[]);
    }
}
