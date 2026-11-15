//! The screen transition objects: a pool of at most five.
//!
//! Ported from `core2/1EA1DA0.c` (decomp `dd255b2`), the part of that file
//! that is the front end of the transition overlay: 16 of its 19 functions
//! (see below for the other three). The behaviour of one object is in
//! [`super::transition`]; this module is the list of the objects and the
//! questions and commands that the rest of the game addresses to the *main*
//! transition, the object with the id [`MAIN_TRANSITION_ID`].
//!
//! # Ported functions
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800C9150` | [`TransitionPool::find_or_create`] |
//! | `func_800C91C8` | [`TransitionPool::find`] |
//! | `func_800C9214` | [`TransitionPool::release`] |
//! | `func_800C929C` | [`TransitionPool::forget_all`] |
//! | `func_800C92A8` | [`TransitionPool::update_all`] |
//! | `func_800C9310` | [`TransitionPool::release_all`] |
//! | `func_800C9510` | [`TransitionPool::main_covers_screen`] |
//! | `func_800C954C` | [`TransitionPool::main_is_active`] |
//! | `func_800C9588` | [`main_transition_distance`] |
//! | `func_800C9598` | [`TransitionPool::start_main_entry`] |
//! | `func_800C95D4` | [`TransitionPool::main_is_idle`] |
//! | `func_800C9610` | [`TransitionPool::start_main_exit`] |
//! | `func_800C964C` | [`TransitionPool::start_main_listed`] |
//! | `func_800C968C` | [`TransitionPool::start_listed`] |
//! | `func_800C96CC` | [`TransitionPool::has_finished`] |
//! | `func_800C9714` | [`TransitionPool::is_active_or_missing`] |
//!
//! # Not ported here
//!
//! - `func_800C9484` defragments the objects on the heap (`defrag`, and the
//!   rebase of a controller handle after it): there is no heap to compact in
//!   the port (porting guide §6.6), so it has no Rust counterpart.
//! - `func_800C9358` and `func_800C940C` draw the transitions. They call the
//!   transition overlay's draw, which calls the model renderer, and
//!   `func_800C9358` also steps to the next pane with `func_800A8BD4`
//!   (`bt_render::gfx::screen::Screen::step_to_next_pane`, ported). They are
//!   in `mapping/deferred.toml`, waiting for the overlay's draw.
//!
//! # Original global to field
//!
//! | Original | Rust |
//! |---|---|
//! | `D_8012AB40` (five pointers) | [`TransitionPool::slots`] |
//! | `D_8012AB54` (the count behind them) | [`TransitionPool::count`] |
//!
//! # Equivalence decisions
//!
//! - **Blocks and slots.** The original's objects are blocks of the heap,
//!   and the pool is five pointers to them and a count. The port keeps the
//!   five slots and the count, and the blocks in an array next to them; a
//!   slot holds the index of its block, the handle of the object. Moving a
//!   slot (as a release does) moves the index, so the object stays where it
//!   is, as it does in the original. The slots behind the count keep what
//!   they held, like the original's stale pointers.
//! - **The pool is full.** Nothing in the original checks the count before
//!   it stores the sixth pointer, which lands on the count itself
//!   (`D_8012AB54` follows the five slots). The port panics where the
//!   original would do that (category G, in `DEVIATIONS.md`). The ids the
//!   game creates are the main transition (4) and the players' (0 to 3), so
//!   the pool never holds more than five.
//! - **The leak of `func_800C929C`.** It sets the count to 0 without freeing
//!   the blocks; the game frees the whole heap right after. The port drops
//!   the blocks at that point, so a later creation finds room.
//! - **Callers that pass an id the prototypes do not show.** The original
//!   defines `func_800C968C`, `func_800C96CC` and `func_800C9714` without
//!   (or with fewer) parameters and calls `func_800C91C8` without an
//!   argument, which works because the argument register still holds the
//!   caller's id; the callers all pass the id (category D). The port passes
//!   it explicitly.
//! - **Return values.** `func_800C9598`, `func_800C9610`, `func_800C964C` and
//!   `func_800C968C` are declared `int` and return nothing; their callers do
//!   not read a value. The port returns nothing. `func_800C9150` returns the
//!   pointer to the object, which is the handle here.
//! - **The release.** A start that asks for its object's release
//!   ([`Fate::Release`]) is followed by [`TransitionPool::release`] in every
//!   function that starts a transition, as the original does inside the
//!   start.

use bt_assets::anim::AnimationSettings;

use super::transition::{Fate, Transition, TransitionData, TransitionEnvironment};

/// How many transition objects the pool holds: the slots behind
/// `D_8012AB40`.
pub const TRANSITION_SLOTS: usize = 5;

/// The id of the main transition, the one that fades the screen between maps.
pub const MAIN_TRANSITION_ID: i32 = 4;

/// The distance the main transition's camera looks from.
#[doc(alias = "func_800C9588")]
pub const fn main_transition_distance() -> f32 {
    300.0
}

/// The handle of an object of the pool: the index of its block (the
/// original's pointer to the object).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransitionHandle(pub usize);

/// The pool of transition objects.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TransitionPool {
    /// The blocks of the objects (the original's heap blocks).
    blocks: [Option<Transition>; TRANSITION_SLOTS],
    /// The slots (`D_8012AB40`): the first `count` hold the live objects.
    slots: [Option<TransitionHandle>; TRANSITION_SLOTS],
    /// How many slots are in use (`D_8012AB54`).
    count: usize,
}

impl TransitionPool {
    /// An empty pool.
    pub fn new() -> TransitionPool {
        TransitionPool::default()
    }

    /// A pool in a given state: the blocks, the slots and the count.
    ///
    /// # Panics
    ///
    /// If the count is more than the slots, if a slot in use is empty or
    /// holds a block that is not there.
    pub fn from_parts(
        blocks: [Option<Transition>; TRANSITION_SLOTS],
        slots: [Option<TransitionHandle>; TRANSITION_SLOTS],
        count: usize,
    ) -> TransitionPool {
        assert!(count <= TRANSITION_SLOTS, "more objects than slots");
        for slot in &slots[..count] {
            let handle = slot.expect("a slot in use holds an object");
            assert!(
                blocks.get(handle.0).is_some_and(Option::is_some),
                "a slot in use holds a missing block"
            );
        }
        TransitionPool {
            blocks,
            slots,
            count,
        }
    }

    /// The slots, as the original's `D_8012AB40` holds them.
    #[doc(alias = "D_8012AB40")]
    pub fn slots(&self) -> &[Option<TransitionHandle>; TRANSITION_SLOTS] {
        &self.slots
    }

    /// How many slots are in use.
    #[doc(alias = "D_8012AB54")]
    pub fn count(&self) -> usize {
        self.count
    }

    /// The block of an object, if there is one.
    pub fn block(&self, handle: TransitionHandle) -> Option<&Transition> {
        self.blocks.get(handle.0).and_then(Option::as_ref)
    }

    /// The block of an object, for the owner of the handle to change.
    pub fn block_mut(&mut self, handle: TransitionHandle) -> Option<&mut Transition> {
        self.blocks.get_mut(handle.0).and_then(Option::as_mut)
    }

    /// The object of a slot in use; the invariant of the pool
    /// ([`TransitionPool::from_parts`]) guarantees it.
    fn live(&self, handle: TransitionHandle) -> &Transition {
        self.block(handle).expect("a slot in use holds a block")
    }

    /// Runs a step of the object's own (an update or a start) and applies
    /// the fate it returns.
    fn run<E: TransitionEnvironment>(
        &mut self,
        handle: TransitionHandle,
        env: &mut E,
        step: impl FnOnce(&mut Transition, &mut E) -> Fate,
    ) {
        let object = self.block_mut(handle).expect("a slot in use holds a block");
        let fate = step(object, env);
        self.apply(handle, fate, env);
    }

    /// The handle of the live object with the id, the first in slot order.
    #[doc(alias = "func_800C91C8")]
    pub fn find(&self, id: i32) -> Option<TransitionHandle> {
        self.slots[..self.count]
            .iter()
            .map(|slot| slot.expect("a slot in use holds an object"))
            .find(|&handle| self.live(handle).id == id)
    }

    /// Returns the object with the id, making it if there is none: a new
    /// object is zeroed, takes the next slot and is initialised, which
    /// starts the idle kind.
    ///
    /// # Panics
    ///
    /// If the pool is full (see the module doc).
    #[doc(alias = "func_800C9150")]
    pub fn find_or_create(
        &mut self,
        id: i32,
        settings: &AnimationSettings,
        env: &mut impl TransitionEnvironment,
    ) -> TransitionHandle {
        if let Some(handle) = self.find(id) {
            return handle;
        }
        assert!(
            self.count < TRANSITION_SLOTS,
            "the transition pool is full: the original stores the pointer over its count"
        );
        let handle = TransitionHandle(
            self.blocks
                .iter()
                .position(Option::is_none)
                .expect("a pool with a free slot has a free block"),
        );
        self.blocks[handle.0] = Some(Transition::default());
        self.slots[self.count] = Some(handle);
        self.count += 1;
        self.run(handle, env, |object, env| object.init(id, settings, env));
        handle
    }

    /// Releases an object: its block is freed and the last object takes its
    /// slot. Does nothing for a handle that is not in a slot in use.
    #[doc(alias = "func_800C9214")]
    pub fn release(&mut self, handle: TransitionHandle, env: &mut impl TransitionEnvironment) {
        let in_use = &self.slots[..self.count];
        if let Some(i) = in_use.iter().position(|slot| *slot == Some(handle)) {
            if let Some(block) = self.blocks[handle.0].take() {
                env.free_block(handle, &block);
            }
            self.count -= 1;
            self.slots[i] = self.slots[self.count];
        }
    }

    /// Forgets every object without freeing it: the count goes to 0.
    ///
    /// The original leaves the blocks to the heap's reset that follows; the
    /// port drops them.
    #[doc(alias = "func_800C929C")]
    pub fn forget_all(&mut self) {
        self.count = 0;
        self.blocks = [None; TRANSITION_SLOTS];
    }

    /// Updates every object once, in slot order. An object that releases
    /// itself leaves the next one to take its slot, which is not updated in
    /// this pass.
    #[doc(alias = "func_800C92A8")]
    pub fn update_all(&mut self, env: &mut impl TransitionEnvironment) {
        let mut i = 0;
        while i < self.count {
            let handle = self.slots[i].expect("a slot in use holds an object");
            self.run(handle, env, |object, env| object.update(env));
            i += 1;
        }
    }

    /// Starts the idle kind on the first object until none is left: an
    /// object that is idle already is released by the second start.
    #[doc(alias = "func_800C9310")]
    pub fn release_all(&mut self, env: &mut impl TransitionEnvironment) {
        while self.count != 0 {
            let handle = self.slots[0].expect("a slot in use holds an object");
            self.run(handle, env, |object, env| object.start_idle(env));
        }
    }

    /// Whether the main transition hides the world; false without one.
    #[doc(alias = "func_800C9510")]
    pub fn main_covers_screen(&self) -> bool {
        self.find(MAIN_TRANSITION_ID)
            .is_some_and(|handle| self.live(handle).covers_screen())
    }

    /// Whether the main transition runs something; false without one.
    #[doc(alias = "func_800C954C")]
    pub fn main_is_active(&self) -> bool {
        self.find(MAIN_TRANSITION_ID)
            .is_some_and(|handle| self.live(handle).is_active())
    }

    /// Starts the entry transition of the current map on the main
    /// transition, which is made if need be.
    ///
    /// # Panics
    ///
    /// If the pool is full, or the overlay's tables are incomplete.
    #[doc(alias = "func_800C9598")]
    pub fn start_main_entry(
        &mut self,
        data: &TransitionData<'_>,
        settings: &AnimationSettings,
        env: &mut impl TransitionEnvironment,
    ) {
        let handle = self.find_or_create(MAIN_TRANSITION_ID, settings, env);
        self.run(handle, env, |object, env| {
            object.start_entry_transition(data, env)
        });
    }

    /// Whether the main transition is idle; true without one.
    #[doc(alias = "func_800C95D4")]
    pub fn main_is_idle(&self) -> bool {
        self.find(MAIN_TRANSITION_ID)
            .is_none_or(|handle| self.live(handle).is_idle())
    }

    /// Starts the exit transition of the current map on the main
    /// transition, which is made if need be.
    ///
    /// # Panics
    ///
    /// If the pool is full, or the overlay's tables are incomplete.
    #[doc(alias = "func_800C9610")]
    pub fn start_main_exit(
        &mut self,
        data: &TransitionData<'_>,
        settings: &AnimationSettings,
        env: &mut impl TransitionEnvironment,
    ) {
        let handle = self.find_or_create(MAIN_TRANSITION_ID, settings, env);
        self.run(handle, env, |object, env| {
            object.start_exit_transition(data, env)
        });
    }

    /// Starts the listed transition `index` on the main transition, which is
    /// made if need be.
    ///
    /// # Panics
    ///
    /// If the pool is full, or the index is not in the list.
    #[doc(alias = "func_800C964C")]
    pub fn start_main_listed(
        &mut self,
        index: i32,
        data: &TransitionData<'_>,
        settings: &AnimationSettings,
        env: &mut impl TransitionEnvironment,
    ) {
        self.start_listed(MAIN_TRANSITION_ID, index, data, settings, env);
    }

    /// Starts the listed transition `index` on the object with the id, which
    /// is made if need be.
    ///
    /// # Panics
    ///
    /// If the pool is full, or the index is not in the list.
    #[doc(alias = "func_800C968C")]
    pub fn start_listed(
        &mut self,
        id: i32,
        index: i32,
        data: &TransitionData<'_>,
        settings: &AnimationSettings,
        env: &mut impl TransitionEnvironment,
    ) {
        let handle = self.find_or_create(id, settings, env);
        self.run(handle, env, |object, env| {
            object.start_listed_transition(data, index, env)
        });
    }

    /// Whether the object with the id exists and its kind is the kind its
    /// descriptor says to go on with, which is how a transition that has run
    /// its course stands.
    #[doc(alias = "func_800C96CC")]
    pub fn has_finished(&self, id: i32) -> bool {
        self.find(id).is_some_and(|handle| {
            let object = self.live(handle);
            object.descriptor.next_kind == object.kind
        })
    }

    /// Whether the object with the id runs something other than idle; true
    /// when there is no such object.
    #[doc(alias = "func_800C9714")]
    pub fn is_active_or_missing(&self, id: i32) -> bool {
        self.find(id)
            .is_none_or(|handle| self.live(handle).is_active())
    }

    /// Releases the object if its start asked for that.
    fn apply(
        &mut self,
        handle: TransitionHandle,
        fate: Fate,
        env: &mut impl TransitionEnvironment,
    ) {
        if fate == Fate::Release {
            self.release(handle, env);
        }
    }
}
