//! The kind's own state: the four blocks of an actor (wave 5's kind pattern,
//! `docs/plans/5-0/INTERFACE.md` §3.2).
//!
//! In the original a kind keeps its state in four places of the actor: the
//! local block (+0x18, 0x20 bytes) and up to three data blocks behind the
//! handles at +0x82. Every kind casts the bytes to a struct of its own. In
//! the port each of the four is a [`KindBlock`]: empty, or an owned, typed
//! state behind a trait object. An empty block is the original's zeroed block
//! (a handle of 0 for a data block).
//!
//! A kind declares a plain struct, writes `impl KindState for Slab {}` and
//! reaches it in short borrows through [`local`], [`local_mut`],
//! [`local_part_mut`], [`block`], [`block_mut`], [`block_part`],
//! [`block_part_mut`] and [`set_block`]: the borrow
//! is of the world, so the compiler refuses one that is alive across a call
//! through the world.
//!
//! A block no ported kind has typed holds [`RawLocal`], the bytes as the
//! original has them. The framework's own tests, the snapshot of a map's
//! actors and the three data-block functions of stage F
//! ([`Actor::resize_local_data`], [`Actor::local_data`],
//! [`Actor::local_data_or_new`]) work on it.
//!
//! **\[A\]** The original reads the bytes of whatever the block holds. A
//! raw view of a block that holds another kind's typed state, and the view
//! of a typed state as another type, panic here (R-other).

use super::array::{Actor, ActorIndex};
use super::world::ActorWorld;
use std::any::Any;
use std::fmt::Debug;

/// What every state type gives without writing it: copy, comparison and the
/// way back to the concrete type. Implemented for every type that can be a
/// state.
pub trait KindStateBase: Any + Debug {
    /// A copy of the state as a boxed state (the snapshot's path).
    fn clone_state(&self) -> Box<dyn KindState>;

    /// Whether `other` is a state of the same type and equal to this one.
    fn eq_state(&self, other: &dyn KindState) -> bool;

    /// The state as [`Any`], to get back its type.
    fn as_any(&self) -> &dyn Any;

    /// As [`KindStateBase::as_any`], to change it.
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: KindState + Clone + PartialEq> KindStateBase for T {
    fn clone_state(&self) -> Box<dyn KindState> {
        Box::new(self.clone())
    }

    fn eq_state(&self, other: &dyn KindState) -> bool {
        other.as_any().downcast_ref::<T>() == Some(self)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// The state a kind keeps in one block of its actor. A kind declares a plain
/// struct (`Clone`, `PartialEq`, `Debug`, and `Default` where the block is
/// made from the zeroed block) and writes `impl KindState for Slab {}`.
///
/// The provided methods are the framework's views of a block whatever its
/// kind (the places where the original's kit reads a kind's block): a state
/// that takes part overrides them (R-view).
pub trait KindState: KindStateBase {
    /// The duration and the elapsed time of the timed fade, which the block's
    /// first two words hold while the actor fades over a duration; `None` for
    /// a state that does not answer the view.
    ///
    /// The fade is given by value, not as a reference into the block: a
    /// [`RawLocal`] keeps the words as big-endian bytes, so it can only
    /// build the fade from them (and write it back with
    /// [`KindState::set_timed_fade`]), never lend an `f32` that lives in them.
    fn timed_fade(&self) -> Option<TimedFade> {
        None
    }

    /// Stores the timed fade's words; `false` for a state that does not
    /// answer the view (nothing is stored).
    fn set_timed_fade(&mut self, fade: TimedFade) -> bool {
        let _ = fade;
        false
    }
}

/// The timed mode of the fade (`kit::fade`): the block's first two words, a
/// duration and the time elapsed so far, in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TimedFade {
    /// The duration (+0x18 of the actor).
    pub duration: f32,
    /// The elapsed time (+0x1C).
    pub elapsed: f32,
}

/// A state that holds a library's state as a part (the switch's words in the
/// block of the kind that is a switch; the walker's header in front of its
/// kind's own data). A library's hooks are generic over the host's state and
/// reach their part through this trait.
pub trait Embeds<P>: KindState {
    /// The part, to read.
    fn part(&self) -> &P;

    /// The part, to change.
    fn part_mut(&mut self) -> &mut P;
}

impl<P: KindState> Embeds<P> for P {
    fn part(&self) -> &P {
        self
    }

    fn part_mut(&mut self) -> &mut P {
        self
    }
}

/// A block no code has typed: the bytes as the original has them, in the
/// console's byte order. For the framework's own tests, for the snapshot and
/// for a block no ported kind has typed yet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawLocal(pub Vec<u8>);

impl RawLocal {
    /// A block of `len` zero bytes.
    pub fn zeroed(len: usize) -> RawLocal {
        RawLocal(vec![0; len])
    }

    /// A word of the block (big-endian, as the console reads it).
    ///
    /// # Panics
    ///
    /// If the block is shorter than the word's end.
    pub fn word(&self, at: usize) -> u32 {
        u32::from_be_bytes(self.0[at..at + 4].try_into().expect("four bytes"))
    }

    /// Stores a word (big-endian).
    ///
    /// # Panics
    ///
    /// If the block is shorter than the word's end.
    pub fn set_word(&mut self, at: usize, word: u32) {
        self.0[at..at + 4].copy_from_slice(&word.to_be_bytes());
    }
}

impl KindState for RawLocal {
    fn timed_fade(&self) -> Option<TimedFade> {
        Some(TimedFade {
            duration: f32::from_bits(self.word(0)),
            elapsed: f32::from_bits(self.word(4)),
        })
    }

    fn set_timed_fade(&mut self, fade: TimedFade) -> bool {
        self.set_word(0, fade.duration.to_bits());
        self.set_word(4, fade.elapsed.to_bits());
        true
    }
}

/// One of the four blocks a kind keeps its state in: the local block or a data
/// block. Empty is the zeroed block (a data block's handle of 0).
#[derive(Debug, Default)]
pub struct KindBlock(Option<Box<dyn KindState>>);

impl Clone for KindBlock {
    fn clone(&self) -> Self {
        KindBlock(self.0.as_ref().map(|state| state.clone_state()))
    }
}

impl PartialEq for KindBlock {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (None, None) => true,
            (Some(a), Some(b)) => a.eq_state(b.as_ref()),
            _ => false,
        }
    }
}

impl KindBlock {
    /// A block of raw bytes.
    pub fn raw(bytes: &[u8]) -> KindBlock {
        let mut block = KindBlock::default();
        block.set(RawLocal(bytes.to_vec()));
        block
    }

    /// Whether the block holds nothing (the zeroed block, a handle of 0).
    pub fn is_empty(&self) -> bool {
        self.0.is_none()
    }

    /// Puts a state into the block (the original fills or allocates it).
    pub fn set<T: KindState>(&mut self, state: T) {
        self.0 = Some(Box::new(state));
    }

    /// Empties the block (a data block freed).
    pub fn clear(&mut self) {
        self.0 = None;
    }

    /// The state, if the block holds one of this type.
    pub fn get<T: KindState>(&self) -> Option<&T> {
        self.0.as_ref()?.as_any().downcast_ref()
    }

    /// The state, to change it, if the block holds one of this type.
    pub fn get_mut<T: KindState>(&mut self) -> Option<&mut T> {
        self.0.as_mut()?.as_any_mut().downcast_mut()
    }

    /// The state of a block the kind has filled.
    ///
    /// # Panics
    ///
    /// If the block is empty or holds another type (the original would read
    /// another kind's bytes).
    pub fn expect<T: KindState>(&self) -> &T {
        self.get().expect("the block holds this kind's state")
    }

    /// As [`KindBlock::expect`], to change it.
    pub fn expect_mut<T: KindState>(&mut self) -> &mut T {
        self.get_mut().expect("the block holds this kind's state")
    }

    /// The state, made from the zeroed block if the block is empty.
    ///
    /// # Panics
    ///
    /// If the block holds another type.
    pub fn or_default<T: KindState + Default>(&mut self) -> &mut T {
        if self.0.is_none() {
            self.set(T::default());
        }
        self.expect_mut()
    }

    /// The framework's view of whatever the block holds.
    pub fn state_mut(&mut self) -> Option<&mut dyn KindState> {
        self.0.as_deref_mut()
    }

    /// The timed fade's words (R-view): the zeroed block's are 0.
    ///
    /// # Panics
    ///
    /// If the block holds a state that does not answer the view.
    pub fn timed_fade(&self) -> TimedFade {
        match &self.0 {
            None => TimedFade::default(),
            Some(state) => state
                .timed_fade()
                .expect("a block the timed fade reads answers the view"),
        }
    }

    /// Stores the timed fade's words into the block, which an empty block
    /// first becomes [`Actor::LOCAL_SIZE`] raw zero bytes for.
    ///
    /// # Panics
    ///
    /// If the block holds a state that does not answer the view.
    pub fn set_timed_fade(&mut self, fade: TimedFade) {
        let state = self
            .0
            .get_or_insert_with(|| Box::new(RawLocal::zeroed(Actor::LOCAL_SIZE)));
        assert!(
            state.set_timed_fade(fade),
            "a block the timed fade writes answers the view"
        );
    }

    /// The block's bytes, if it holds raw bytes (R-raw); `None` if it is
    /// empty.
    ///
    /// # Panics
    ///
    /// If the block holds a typed state.
    pub fn raw_bytes(&self) -> Option<&[u8]> {
        self.0
            .as_ref()
            .map(|_| self.expect::<RawLocal>().0.as_slice())
    }

    /// The block's bytes, to change them; `None` if it is empty.
    ///
    /// # Panics
    ///
    /// If the block holds a typed state.
    pub fn raw_bytes_mut(&mut self) -> Option<&mut [u8]> {
        if self.is_empty() {
            return None;
        }
        Some(self.expect_mut::<RawLocal>().0.as_mut_slice())
    }

    /// The block's bytes, to change them; an empty block first becomes `len`
    /// zero bytes (the original's zeroed block).
    ///
    /// # Panics
    ///
    /// If the block holds a typed state.
    pub fn zeroed_bytes_mut(&mut self, len: usize) -> &mut [u8] {
        if self.0.is_none() {
            self.set(RawLocal::zeroed(len));
        }
        self.expect_mut::<RawLocal>().0.as_mut_slice()
    }
}

/// The state in the actor's local block (+0x18), made from the zeroed block on
/// first use. The borrow ends before the next call through the world.
///
/// # Panics
///
/// If the block holds a state of another type.
pub fn local_mut<W: ActorWorld, T: KindState + Default>(
    world: &mut W,
    actor: ActorIndex,
) -> &mut T {
    world.actors_mut().get_mut(actor).local.or_default()
}

/// The state in the actor's local block, to read.
///
/// # Panics
///
/// If the block is empty or holds a state of another type.
pub fn local<W: ActorWorld, T: KindState>(world: &W, actor: ActorIndex) -> &T {
    world.actors().get(actor).local.expect()
}

/// A library's part of the state in the actor's local block: the host's state
/// `S` is made from the zeroed block on first use.
///
/// # Panics
///
/// If the block holds a state of another type than `S`.
pub fn local_part_mut<W: ActorWorld, S: Embeds<P> + Default, P>(
    world: &mut W,
    actor: ActorIndex,
) -> &mut P {
    world
        .actors_mut()
        .get_mut(actor)
        .local
        .or_default::<S>()
        .part_mut()
}

/// The state in data block `slot` of the actor (`func_80100094`), to read.
///
/// # Panics
///
/// If `slot` is 3 or more, or the block is missing or holds another type.
pub fn block<W: ActorWorld, T: KindState>(world: &W, actor: ActorIndex, slot: usize) -> &T {
    world.actors().get(actor).local_data[slot].expect()
}

/// The state in data block `slot` of the actor, to change it.
///
/// # Panics
///
/// As [`block`].
pub fn block_mut<W: ActorWorld, T: KindState>(
    world: &mut W,
    actor: ActorIndex,
    slot: usize,
) -> &mut T {
    world.actors_mut().get_mut(actor).local_data[slot].expect_mut()
}

/// A library's part of the host state `S` in data block `slot` of the actor, to
/// read (the data-block twin of [`local_part_mut`]; the walker's part is in
/// block 0).
///
/// # Panics
///
/// If `slot` is 3 or more, or the block is missing or holds another type than
/// `S`.
pub fn block_part<W: ActorWorld, S: Embeds<P>, P>(world: &W, actor: ActorIndex, slot: usize) -> &P {
    world.actors().get(actor).local_data[slot]
        .expect::<S>()
        .part()
}

/// A library's part of the host state `S` in data block `slot` of the actor, to
/// change it. The block is not made here: the library's start makes it.
///
/// # Panics
///
/// As [`block_part`].
pub fn block_part_mut<W: ActorWorld, S: Embeds<P>, P>(
    world: &mut W,
    actor: ActorIndex,
    slot: usize,
) -> &mut P {
    world.actors_mut().get_mut(actor).local_data[slot]
        .expect_mut::<S>()
        .part_mut()
}

/// Makes data block `slot` of the actor from `state` (`func_80100074`, with the
/// size of the state's original block).
///
/// # Panics
///
/// If `slot` is 3 or more.
pub fn set_block<W: ActorWorld, T: KindState>(
    world: &mut W,
    actor: ActorIndex,
    slot: usize,
    state: T,
) {
    world.actors_mut().get_mut(actor).local_data[slot].set(state);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::snapshot::test_world::world_of;
    use crate::actors::framework::world::ActorWorld;

    #[derive(Clone, Debug, Default, PartialEq)]
    struct A {
        timer: f32,
    }
    impl KindState for A {}

    #[derive(Clone, Debug, Default, PartialEq)]
    struct B {
        fade: TimedFade,
    }
    impl KindState for B {
        fn timed_fade(&self) -> Option<TimedFade> {
            Some(self.fade)
        }

        fn set_timed_fade(&mut self, fade: TimedFade) -> bool {
            self.fade = fade;
            true
        }
    }

    #[derive(Clone, Debug, Default, PartialEq)]
    struct Host {
        part: A,
        own: u32,
    }
    impl KindState for Host {}
    impl Embeds<A> for Host {
        fn part(&self) -> &A {
            &self.part
        }

        fn part_mut(&mut self) -> &mut A {
            &mut self.part
        }
    }

    #[test]
    fn an_empty_block_is_the_zeroed_block() {
        let block = KindBlock::default();
        assert!(block.is_empty());
        assert_eq!(block.raw_bytes(), None);
        assert_eq!(block.timed_fade(), TimedFade::default());
        assert_eq!(block.get::<A>(), None);
    }

    #[test]
    fn a_block_is_copied_and_compared_with_its_state() {
        let mut block = KindBlock::default();
        block.or_default::<A>().timer = 0.5;
        let copy = block.clone();
        assert_eq!(copy, block);
        block.expect_mut::<A>().timer = 1.0;
        assert_ne!(copy, block);
        assert_eq!(copy.expect::<A>().timer, 0.5);
        // The same bytes of another type, and an empty block, are unequal.
        let mut other = KindBlock::default();
        other.set(B::default());
        assert_ne!(other, KindBlock::default());
        assert_ne!(other, copy);
    }

    #[test]
    fn a_block_of_another_type_answers_none_and_clear_empties_it() {
        let mut block = KindBlock::default();
        block.set(A::default());
        assert!(block.get::<B>().is_none());
        assert!(block.get_mut::<B>().is_none());
        block.clear();
        assert!(block.is_empty());
    }

    #[test]
    #[should_panic(expected = "the block holds this kind's state")]
    fn expecting_the_wrong_type_panics() {
        let mut block = KindBlock::default();
        block.set(A::default());
        let _ = block.expect::<B>();
    }

    #[test]
    fn the_views_answer_for_typed_and_raw_states() {
        let fade = TimedFade {
            duration: 2.0,
            elapsed: 0.5,
        };
        let mut typed = KindBlock::default();
        typed.set(B::default());
        typed.set_timed_fade(fade);
        assert_eq!(typed.timed_fade(), fade);
        assert_eq!(typed.expect::<B>().fade, fade);

        let mut raw = KindBlock::default();
        raw.set_timed_fade(fade);
        assert_eq!(raw.timed_fade(), fade);
        let bytes = raw.raw_bytes().expect("filled");
        assert_eq!(bytes.len(), Actor::LOCAL_SIZE);
        assert_eq!(bytes[..4], 2.0f32.to_be_bytes());
        assert_eq!(bytes[4..8], 0.5f32.to_be_bytes());
        assert!(bytes[8..].iter().all(|&byte| byte == 0));
    }

    #[test]
    #[should_panic(expected = "answers the view")]
    fn a_state_that_does_not_answer_the_fade_view_panics() {
        let mut block = KindBlock::default();
        block.set(A::default());
        let _ = block.timed_fade();
    }

    #[test]
    fn raw_bytes_of_an_empty_block_are_made_zeroed() {
        let mut block = KindBlock::default();
        block.zeroed_bytes_mut(0x20)[3] = 7;
        assert_eq!(block.raw_bytes().map(<[u8]>::len), Some(0x20));
        assert_eq!(KindBlock::raw(block.raw_bytes().unwrap()), block);
    }

    #[test]
    fn a_library_part_is_reached_through_its_host() {
        let mut block = KindBlock::default();
        <Host as Embeds<A>>::part_mut(block.or_default::<Host>()).timer = 3.0;
        assert_eq!(<Host as Embeds<A>>::part(block.expect::<Host>()).timer, 3.0);
        assert_eq!(block.expect::<Host>().own, 0);
        let mut itself = A::default();
        <A as Embeds<A>>::part_mut(&mut itself).timer = 1.0;
        assert_eq!(itself.timer, 1.0);
    }

    #[test]
    fn the_accessors_reach_the_local_block_and_the_data_blocks_of_an_actor() {
        let mut world = world_of(vec![Actor::default(), Actor::default()], vec![]);
        let (first, second) = (ActorIndex(0), ActorIndex(1));
        // The local block is made from the zeroed block on first use.
        assert!(world.actors().get(first).local.is_empty());
        local_mut::<_, A>(&mut world, first).timer = 2.5;
        assert_eq!(local::<_, A>(&world, first).timer, 2.5);
        assert!(
            world.actors().get(second).local.is_empty(),
            "another actor's block"
        );
        // A library's part, through its host.
        <Host as Embeds<A>>::part_mut(
            world
                .actors_mut()
                .get_mut(second)
                .local
                .or_default::<Host>(),
        )
        .timer = 1.0;
        local_part_mut::<_, Host, A>(&mut world, second).timer += 1.0;
        assert_eq!(local::<_, Host>(&world, second).part.timer, 2.0);
        // The data blocks, slot by slot.
        set_block(&mut world, first, 1, B::default());
        assert!(world.actors().get(first).local_data[0].is_empty());
        assert!(world.actors().get(first).local_data[2].is_empty());
        block_mut::<_, B>(&mut world, first, 1).fade.duration = 4.0;
        assert_eq!(block::<_, B>(&world, first, 1).fade.duration, 4.0);
        assert!(world.actors().get(second).local_data[1].is_empty());
    }

    #[test]
    fn the_accessors_reach_the_actor_they_are_asked_for_and_make_what_is_missing() {
        let mut world = world_of(vec![Actor::default(); 3], vec![]);
        let (zero, one, two) = (ActorIndex(0), ActorIndex(1), ActorIndex(2));
        local_mut::<_, A>(&mut world, two).timer = 7.0;
        assert!(world.actors().get(zero).local.is_empty());
        assert!(world.actors().get(one).local.is_empty());
        assert_eq!(local::<_, A>(&world, two).timer, 7.0);
        // The part of a host that was never made is made with its host.
        local_part_mut::<_, Host, A>(&mut world, one).timer = 3.0;
        assert_eq!(local::<_, Host>(&world, one).part.timer, 3.0);
        assert!(world.actors().get(zero).local.is_empty());
    }

    #[test]
    fn setting_a_block_replaces_what_it_held_and_empty_blocks_are_equal() {
        let mut block = KindBlock::default();
        assert_eq!(block, KindBlock::default(), "two zeroed blocks");
        block.set(A { timer: 1.0 });
        block.set(B::default());
        assert!(block.get::<A>().is_none(), "the earlier state is gone");
        assert!(block.get::<B>().is_some());
        assert_ne!(block, KindBlock::default());
    }

    #[test]
    fn the_bytes_of_a_raw_block_are_there_to_change_and_an_empty_block_has_none() {
        let mut block = KindBlock::default();
        assert!(block.raw_bytes_mut().is_none());
        let mut block = KindBlock::raw(&[1, 2, 3, 4]);
        block.raw_bytes_mut().expect("the raw block's bytes")[2] = 9;
        assert_eq!(block.raw_bytes(), Some(&[1, 2, 9, 4][..]));
    }

    #[test]
    fn a_library_part_in_a_data_block_is_reached_through_its_host() {
        let mut world = world_of(vec![Actor::default(); 2], vec![]);
        let (zero, one) = (ActorIndex(0), ActorIndex(1));
        set_block(&mut world, one, 0, Host::default());
        block_part_mut::<_, Host, A>(&mut world, one, 0).timer = 4.0;
        assert_eq!(block_part::<_, Host, A>(&world, one, 0).timer, 4.0);
        assert_eq!(block::<_, Host>(&world, one, 0).own, 0);
        assert!(world.actors().get(zero).local_data[0].is_empty());
        // A state that is its own part.
        set_block(&mut world, zero, 2, A { timer: 1.5 });
        assert_eq!(block_part::<_, A, A>(&world, zero, 2).timer, 1.5);
    }

    #[test]
    #[should_panic(expected = "the block holds this kind's state")]
    fn a_library_part_of_a_block_the_host_has_not_made_panics() {
        let mut world = world_of(vec![Actor::default()], vec![]);
        let _ = block_part_mut::<_, Host, A>(&mut world, ActorIndex(0), 0);
    }

    #[test]
    #[should_panic(expected = "the block holds this kind's state")]
    fn reading_a_block_the_kind_has_not_made_panics() {
        let world = world_of(vec![Actor::default()], vec![]);
        let _ = block::<_, A>(&world, ActorIndex(0), 0);
    }
}
