//! The queue of calls deferred to after the actor loop (`ch/bad/diesetup.c`,
//! `ch/bad/dieDll.c`): wave 4a, group 2 (`spawn_respawn.md` T12).
//! **Step K0-D declares the queue and the word conversions**; **step K0-g2
//! ports** `func_80800000_chbaddiesetup` ([`DeferredCalls::has_room`]) and
//! `func_800A5D60` (`DeferredWorld::deferred_mut`); step K1 ports the pushes
//! with 0, 4 and 5 words; **the rest (step spawn_b) ports** the other pushes
//! (`chbaddiesetup_entrypoint_1`, `_2`, `_3` and `_6`: all seven are the one
//! [`DeferredCalls::push`]), the block's allocation
//! ([`DeferredCalls::allocate`], `func_800A5C04`), the flush
//! ([`flush_deferred`], `chbaddieDll_entrypoint_3`) and the by-value spawn
//! wrappers `chbaddiesetup_entrypoint_7`, `_9` and `_10` ([`spawn_here`],
//! [`spawn_bounced`], [`spawn_bouncing`]).
//!
//! The queue depends on the world's type (it holds hooks), so it is not a
//! field of `Framework`: it is reached through `DeferredWorld` (R-generic).
//!
//! - **\[E\]** `func_800A5D60` gives the address of the state block
//!   `D_80127110` (the block pointer and the count). The plan merges it
//!   into the accessor [`DeferredWorld::deferred_mut`] (F56), which carries
//!   the alias.
//! - **\[E\]** The room test of `func_80800000_chbaddiesetup` is `count != 22`
//!   as the original writes it, so a count above 22 (which no push can make)
//!   still has room.
//! - **\[E\]** The original's block is 0x2C0 bytes from `heap_alloc` (22
//!   calls of 0x20 bytes); the port's is a box of 22 empty calls (the served
//!   heap hands out zeros too, so a call that was never pushed reads as no
//!   hook and no words). The call at `count` is only ever written by a push.
//! - **\[E\]** The flush ([`flush_deferred`]) reads the count again after
//!   every call and copies the call out before it runs the hook, so a hook
//!   that pushes (the original's block does not move) is run in the same
//!   flush, and the count is cleared at the end whatever the hooks did.
//! - **\[D\]** The by-value spawn wrappers take their position as three
//!   floats (the C passes a struct of an id and three floats); `SpawnAt`
//!   holds the id as an [`ActorId`] of 16 bits, so a wider id cannot be
//!   made (O5; the callers pass the kinds' ids).

use super::kind::ActorId;
use super::markers::MarkerId;
use super::spawn::spawn_at_point;
use super::world::{ActorWorld, DeferredWorld, PhysicsWorld};
use bt_core::math::vec3::Vec3;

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
    #[doc(alias = "chbaddiesetup_entrypoint_1")]
    #[doc(alias = "chbaddiesetup_entrypoint_2")]
    #[doc(alias = "chbaddiesetup_entrypoint_3")]
    #[doc(alias = "chbaddiesetup_entrypoint_4")]
    #[doc(alias = "chbaddiesetup_entrypoint_5")]
    #[doc(alias = "chbaddiesetup_entrypoint_6")]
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

    /// Makes the block of calls (`func_800A5C04`: `heap_alloc` of 0x2C0
    /// bytes, 22 calls of 0x20): 22 empty calls. The count is not touched, and
    /// a block that was there is replaced (the original loses it).
    #[doc(alias = "func_800A5C04")]
    pub fn allocate(&mut self) {
        self.calls = Some(Box::new([DeferredCall::default(); DEFERRED_CAPACITY]));
    }

    /// Whether a call can be queued: the block exists and holds fewer than
    /// 22 calls (the test is for exactly 22, as in the original).
    #[doc(alias = "func_80800000_chbaddiesetup")]
    pub fn has_room(&self) -> bool {
        self.calls.is_some() && usize::from(self.count) != DEFERRED_CAPACITY
    }
}

/// Runs the queued calls in order and empties the queue
/// (`chbaddieDll_entrypoint_3`): each call's hook gets as many words as the
/// call carries (0 to 6; a call with another count is skipped). A hook that
/// pushes is run in the same flush, and the count is 0 at the end.
///
/// # Panics
///
/// If a call to run has no hook, or the queue has no block (the original
/// reads and calls through NULL).
#[doc(alias = "chbaddieDll_entrypoint_3")]
pub fn flush_deferred<W: DeferredWorld>(world: &mut W) {
    let mut index = 0;
    while index < usize::from(world.deferred().count) {
        let call = world
            .deferred()
            .calls
            .as_ref()
            .expect("a queue that is flushed has its block")[index];
        if let Ok(words @ 0..=6) = usize::try_from(call.count) {
            let hook = call.hook.expect("a queued call has a hook");
            hook(world, &call.words[..words]);
        }
        index += 1;
    }
    world.deferred_mut().count = 0;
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

/// Spawns an actor at a position with yaw 0 (`chbaddiesetup_entrypoint_7`):
/// [`spawn_at_point`] without the result.
///
/// # Panics
///
/// As [`spawn_at_point`]: if a component of the position does not fit an
/// `i32`.
#[doc(alias = "chbaddiesetup_entrypoint_7")]
pub fn spawn_here<W: ActorWorld>(world: &mut W, spawn: &SpawnAt) {
    spawn_at_point(world, spawn.actor_id, &spawn.position, 0);
}

/// Spawns an actor at a position through the bounce
/// (`chbaddiesetup_entrypoint_9`: `_chbounce_entrypoint_6`).
#[doc(alias = "chbaddiesetup_entrypoint_9")]
pub fn spawn_bounced<W: PhysicsWorld>(world: &mut W, spawn: &SpawnAt) {
    world.spawn_with_bounce(spawn.actor_id, &spawn.position);
}

/// Sets the bounce's spawn angle, then spawns an actor at a position through
/// the bounce (`chbaddiesetup_entrypoint_10`: `_chbounce_entrypoint_2`, then
/// `_chbounce_entrypoint_6`; the original's parameter is called `speed`, P2-09
/// renamed it).
#[doc(alias = "chbaddiesetup_entrypoint_10")]
pub fn spawn_bouncing<W: PhysicsWorld>(world: &mut W, spawn: &SpawnAt, angle: f32) {
    world.set_bounce_angle(angle);
    world.spawn_with_bounce(spawn.actor_id, &spawn.position);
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

/// The signed word of a float: the integer a kind keeps in a float field of
/// the actor (the target pitch or yaw) is the same bits (O3, T26).
pub fn word_of(value: f32) -> i32 {
    i32::from_ne_bytes(value.to_bits().to_ne_bytes())
}

/// The float of a signed word ([`word_of`]).
pub fn float_of_word(word: i32) -> f32 {
    f32::from_bits(u32::from_ne_bytes(word.to_ne_bytes()))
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

    #[test]
    fn a_float_and_its_signed_word_are_the_same_bits() {
        assert_eq!(word_of(1.0), 0x3F80_0000);
        assert_eq!(word_of(-2.0), -0x4000_0000);
        assert_eq!(word_of(0.0), 0);
        assert_eq!(float_of_word(0x4048_0000), 3.125);
        assert_eq!(float_of_word(i32::MIN), -0.0);
        for value in [0.0_f32, 1.5, -77.25, 1e-30, f32::MAX] {
            assert_eq!(float_of_word(word_of(value)).to_bits(), value.to_bits());
        }
    }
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
mod spawn_b_tests {
    use super::*;
    use crate::actors::framework::world::Framework;
    use bt_core::math::vec3::Vec3;

    /// A world with a queue whose hooks log what they get.
    #[derive(Default)]
    struct FlushWorld {
        framework: Framework,
        queue: DeferredCalls<FlushWorld>,
        log: Vec<(&'static str, Vec<u32>)>,
        bounce: Vec<String>,
    }

    impl ActorWorld for FlushWorld {
        unreached_actor_world!("the unit tests of the flush");
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(
            &mut self,
            _: crate::actors::framework::kind::KindRef,
        ) -> &crate::actors::framework::kind::ActorInfo<Self> {
            unreachable!("no kind is asked")
        }
    }

    impl DeferredWorld for FlushWorld {
        fn deferred(&self) -> &DeferredCalls<Self> {
            &self.queue
        }
        fn deferred_mut(&mut self) -> &mut DeferredCalls<Self> {
            &mut self.queue
        }
    }

    impl PhysicsWorld for FlushWorld {
        k0d_update_bounce_unreached!("the K0-D additions");
        k0d_physics_world_stubs!("the K0-D additions");
        fn acquire_surface_attachment(
            &mut self,
        ) -> Option<crate::actors::framework::components::SurfaceAttachmentId> {
            unreachable!("no attachment")
        }
        fn release_surface_attachment(
            &mut self,
            _: crate::actors::framework::components::SurfaceAttachmentId,
        ) {
            unreachable!("no attachment")
        }
        fn set_bounce_angle(&mut self, angle: f32) {
            self.bounce.push(format!("angle {angle}"));
        }
        fn bounce_is_fresh(&mut self) -> bool {
            unreachable!("not asked")
        }
        fn spawn_with_bounce(&mut self, actor_id: ActorId, position: &Vec3) {
            self.bounce.push(format!(
                "spawn {:#x} {} {} {}",
                actor_id.0, position.x, position.y, position.z
            ));
        }
        fn slide_out_of_circle(&mut self, _: &mut Vec3, _: &Vec3, _: &Vec3, _: f32) -> bool {
            unreachable!("not asked")
        }
        fn init_carry(&mut self) {
            unreachable!("not asked")
        }
        fn free_carry(&mut self) {
            unreachable!("not asked")
        }
        fn clear_carry_slots(&mut self) {
            unreachable!("not asked")
        }
        fn record_carried_players(&mut self) {
            unreachable!("not asked")
        }
        fn move_carried_players(&mut self) {
            unreachable!("not asked")
        }
    }

    fn first(world: &mut FlushWorld, words: &[u32]) {
        world.log.push(("first", words.to_vec()));
    }

    fn second(world: &mut FlushWorld, words: &[u32]) {
        world.log.push(("second", words.to_vec()));
    }

    /// Queues a call that queues another one when it runs.
    fn pushing(world: &mut FlushWorld, words: &[u32]) {
        world.log.push(("pushing", words.to_vec()));
        world.queue.push(second, &[words[0] + 1, 7]);
    }

    fn world_with_block() -> FlushWorld {
        let mut world = FlushWorld::default();
        world.queue.allocate();
        world
    }

    #[test]
    fn allocate_makes_22_empty_calls_and_keeps_the_count() {
        let mut queue = DeferredCalls::<FlushWorld> {
            count: 5,
            ..DeferredCalls::default()
        };
        queue.allocate();
        let calls = queue.calls.as_ref().expect("the block");
        assert_eq!(calls.len(), 22);
        assert!(calls.iter().all(|c| c.hook.is_none() && c.count == 0));
        assert!(calls.iter().all(|c| c.words == [0; DEFERRED_WORDS]));
        assert_eq!(queue.count, 5);
        queue.calls.as_mut().unwrap()[3].count = 9;
        queue.allocate();
        assert_eq!(queue.calls.as_ref().unwrap()[3].count, 0, "a new block");
    }

    #[test]
    fn a_flush_runs_the_calls_in_order_with_their_words_and_empties_the_queue() {
        let mut world = world_with_block();
        world.queue.push(first, &[]);
        world.queue.push(second, &[1, 2, 3]);
        world.queue.push(first, &[9, 8, 7, 6, 5, 4]);
        flush_deferred(&mut world);
        assert_eq!(
            world.log,
            vec![
                ("first", vec![]),
                ("second", vec![1, 2, 3]),
                ("first", vec![9, 8, 7, 6, 5, 4]),
            ]
        );
        assert_eq!(world.queue.count, 0);
        // The block keeps its bytes (the calls are not erased).
        assert_eq!(world.queue.calls.as_ref().unwrap()[1].words[..3], [1, 2, 3]);
    }

    #[test]
    fn a_call_with_a_count_outside_0_to_6_is_skipped() {
        let mut world = world_with_block();
        world.queue.push(first, &[1]);
        world.queue.push(second, &[2]);
        world.queue.push(first, &[3]);
        world.queue.push(second, &[4]);
        {
            let calls = world.queue.calls.as_mut().unwrap();
            calls[0].count = 7;
            calls[1].count = -1;
            calls[2].count = i32::MIN;
            calls[3].count = 6;
        }
        flush_deferred(&mut world);
        assert_eq!(world.log, vec![("second", vec![4, 0, 0, 0, 0, 0])]);
        assert_eq!(world.queue.count, 0);
    }

    #[test]
    fn a_hook_that_pushes_runs_in_the_same_flush() {
        let mut world = world_with_block();
        world.queue.push(pushing, &[10]);
        world.queue.push(first, &[]);
        flush_deferred(&mut world);
        assert_eq!(
            world.log,
            vec![
                ("pushing", vec![10]),
                ("first", vec![]),
                ("second", vec![11, 7]),
            ]
        );
        assert_eq!(world.queue.count, 0);
    }

    #[test]
    fn a_flush_of_an_empty_queue_does_nothing() {
        let mut world = world_with_block();
        flush_deferred(&mut world);
        assert!(world.log.is_empty());
        let mut without_block = FlushWorld::default();
        flush_deferred(&mut without_block);
        assert_eq!(without_block.queue.count, 0);
    }

    #[test]
    #[should_panic(expected = "a queued call has a hook")]
    fn a_call_without_a_hook_is_a_panic() {
        let mut world = world_with_block();
        world.queue.count = 1;
        flush_deferred(&mut world);
    }

    #[test]
    #[should_panic(expected = "a queue that is flushed has its block")]
    fn a_count_without_a_block_is_a_panic() {
        let mut world = FlushWorld::default();
        world.queue.count = 1;
        flush_deferred(&mut world);
    }

    #[test]
    fn the_bounce_wrappers_call_in_the_originals_order() {
        let mut world = FlushWorld::default();
        let at = SpawnAt {
            actor_id: ActorId(0x1B5),
            position: Vec3::new(1.5, -2.0, 3.0),
        };
        spawn_bounced(&mut world, &at);
        spawn_bouncing(&mut world, &at, 0.25);
        assert_eq!(
            world.bounce,
            vec!["spawn 0x1b5 1.5 -2 3", "angle 0.25", "spawn 0x1b5 1.5 -2 3",]
        );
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
