//! The pose buffer cache: the pool of time-limited pose buffers that the
//! animations of the game share (`core2/1E64F00.c`, the first part: 12
//! functions).
//!
//! # What the original does
//!
//! A pose is the transform of every bone of a skeleton (109 bones, 40 bytes
//! each), kept in a buffer that the pose buffer library hands out by handle
//! ([`PoseBuffers`]). An animation does not own its buffers. It owns *slots*:
//! indices into a pool of 6-byte entries (a handle, a time to live and a
//! used flag). A slot is claimed once ([`PoseCache::claim_slot`]); the buffer
//! behind it is allocated on first use and given back by the cache when it
//! has not been asked for in 60 frames ([`PoseCache::age_buffers`]). Every
//! request for a slot's buffer ([`PoseCache::refresh_slot`]) sets its time to
//! live back to 60. The pool starts with 10 entries and grows by 10 when
//! every entry is claimed.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8008B610` | [`PoseCache::initialise`] |
//! | `func_8008B64C` | [`PoseCache::free_all`] |
//! | `func_8008B6E0` | [`PoseCache::release_stale_buffers`] |
//! | `func_8008B768` | [`PoseCache::release_all_and_shrink`] |
//! | `func_8008B850` | [`PoseCache::age_buffers`] |
//! | `func_8008B8E0` | [`PoseCache::claim_slot`] |
//! | `func_8008B90C` | [`PoseCache::slot_holds_buffer`] |
//! | `func_8008B954` | [`PoseCache::release_slot`] |
//! | `func_8008B9C4` | [`PoseCache::refresh_slot`] |
//! | `func_8008BA5C` | [`PoseCache::defragment`] (empty) |
//! | `func_8008BAC0` | `PoseCache::claim_free_entry` (private) |
//! | `func_8008BBC0` | `PoseCache::clear_entries` (private) |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_80126CC0` (the pool's start), `D_80126CC4` (its end) | [`PoseCache::entries`]: a vector, passed in |
//!
//! # Equivalence decisions
//!
//! * **The pool is a `Vec`.** The original keeps the entries in a heap block
//!   and two pointers; `heap_realloc` moves the block when the pool grows or
//!   shrinks. The vector does the same without the pointers: the entry
//!   count is the length. The growth step (10) and the minimum after a
//!   flush (10) are kept. When the original's heap runs out `heap_realloc`
//!   fails and the next store goes through a null pointer; the vector grows
//!   until the process runs out of memory. The pool grows by 10 entries only
//!   when every entry is claimed, once per ten animations that exist at the
//!   same time, so the game does not get near that \[A\].
//! * **A pool that does not exist.** `D_80126CC0` is zero until
//!   `func_8008B610` runs, and the loops of the other functions then do
//!   nothing: [`PoseCache::new`] is the same empty pool, and
//!   [`PoseCache::claim_slot`] grows it by 10 like the original.
//! * **The defragmentation is dropped** (D-20): `func_8008BA5C` only moves
//!   the pool's block, so [`PoseCache::defragment`] does nothing. It is not
//!   compared with the original (the runner does not serve the defragmenting
//!   heap).
//! * **New entries.** The block `heap_realloc` returns holds stale bytes in
//!   the original; `func_8008BBC0` zeroes the entries that a growth adds, and
//!   [`PoseCache::release_all_and_shrink`] (which grows a pool shorter than
//!   10 entries to 10 without clearing them) is only called on the pool of
//!   10 or more entries that [`PoseCache::initialise`] and the growth keep
//!   \[A\]. The port's entries are zero. `Vec::resize` already makes the
//!   new entries empty, so the port's `clear_entries` after a growth changes
//!   nothing; it stays as the ported function.
//! * **The handle** of an entry is `Option<PoseHandle>`: the original's 0
//!   for "no buffer" is `None` ([`PoseHandle::from_word`],
//!   [`PoseHandle::word`]). The flush asks the library to release handle 0
//!   for an entry without a buffer; the port passes [`PoseHandle::ZERO`]
//!   there.
//! * **The used flag** is an `s16` in the original that only the pool
//!   functions write (1 or 0); it is a `bool` here.
//! * **A slot that is not in the pool.** The original reads and writes 6
//!   bytes at `slot * 6 - 6` from the pool's start whatever the slot is, so
//!   slot 0 reaches the memory before the pool. The port panics (an index out
//!   of bounds). The slots the game uses come from
//!   [`PoseCache::claim_slot`], and the pool never shrinks below its last
//!   used entry \[A\].

use super::{PoseBuffers, PoseHandle};

/// The entries a new pool has (`heap_alloc(0x3C)` of 6-byte entries).
pub const INITIAL_ENTRY_COUNT: usize = 10;

/// The entries the pool grows by when every one is claimed.
pub const GROWTH_ENTRY_COUNT: usize = 10;

/// The entries the pool keeps at least when it shrinks after a flush.
pub const MINIMUM_ENTRY_COUNT: usize = 10;

/// The frames a pose buffer stays after the last request for it: the time to
/// live [`PoseCache::refresh_slot`] sets.
pub const BUFFER_LIFETIME_FRAMES: i16 = 0x3C;

/// The largest time to live at which [`PoseCache::release_stale_buffers`]
/// still frees a buffer: one that has not been asked for in the last frames.
pub const STALE_LIFETIME_LIMIT: i16 = 0x3A;

/// A claimed place in the pool: the index of its entry plus one (0 is not a
/// slot). The animations hold three of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoseSlot(pub i16);

impl PoseSlot {
    /// The value an animation holds before it has claimed a slot.
    pub const NONE: PoseSlot = PoseSlot(0);

    /// The slot of the entry at `index` (0-based).
    fn of_entry(index: usize) -> PoseSlot {
        // The pool never gets near 32768 entries: the original stores the
        // index in an `s16` as well.
        PoseSlot((index + 1) as i16)
    }

    /// The 0-based index of the slot's entry. Slot 0 gives an index that no
    /// pool holds: see the module documentation.
    fn index(self) -> usize {
        (isize::from(self.0) - 1) as usize
    }
}

/// One entry of the pool (6 bytes in the original).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PoolEntry {
    /// The handle of the pose buffer behind the slot.
    pub handle: Option<PoseHandle>,
    /// The frames left before the buffer is given back.
    pub time_to_live: i16,
    /// Whether a slot has claimed the entry.
    pub used: bool,
}

/// What [`PoseCache::refresh_slot`] hands out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotBuffer<B> {
    /// The slot's pose buffer.
    pub buffer: B,
    /// Whether the buffer was allocated by this request (it then holds the
    /// identity pose).
    pub newly_allocated: bool,
}

/// The pool of pose buffers (`D_80126CC0`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PoseCache {
    entries: Vec<PoolEntry>,
}

impl PoseCache {
    /// The pool before `func_8008B610` has run: no entries.
    pub fn new() -> PoseCache {
        PoseCache::default()
    }

    /// A pool with the given entries, for tests and the harness.
    pub fn from_entries(entries: Vec<PoolEntry>) -> PoseCache {
        PoseCache { entries }
    }

    /// The entries of the pool, in slot order.
    pub fn entries(&self) -> &[PoolEntry] {
        &self.entries
    }

    /// Creates the pool with [`INITIAL_ENTRY_COUNT`] cleared entries
    /// (`func_8008B610`). An earlier pool is dropped without giving its
    /// buffers back, as the original leaks its block.
    #[doc(alias = "func_8008B610")]
    pub fn initialise(&mut self) {
        self.entries = vec![PoolEntry::default(); INITIAL_ENTRY_COUNT];
    }

    /// Gives back every buffer of a claimed entry, releases the entries and
    /// frees the pool (`func_8008B64C`). The time to live is left as it is.
    /// Returns the entries as the freed block last held them, for the
    /// harness that compares the block's bytes.
    #[doc(alias = "func_8008B64C")]
    pub fn free_all(&mut self, buffers: &mut impl PoseBuffers) -> Vec<PoolEntry> {
        for entry in &mut self.entries {
            if entry.used {
                if let Some(handle) = entry.handle.take() {
                    buffers.release_pose(handle);
                }
                entry.used = false;
            }
        }
        std::mem::take(&mut self.entries)
    }

    /// Gives back the buffer of every claimed entry that has not been asked
    /// for in the last frames, one with a time to live of
    /// [`STALE_LIFETIME_LIMIT`] or less (`func_8008B6E0`). The entries stay
    /// claimed. The original is declared `int` and returns nothing.
    #[doc(alias = "func_8008B6E0")]
    pub fn release_stale_buffers(&mut self, buffers: &mut impl PoseBuffers) {
        for entry in &mut self.entries {
            if !entry.used || entry.time_to_live > STALE_LIFETIME_LIMIT {
                continue;
            }
            if let Some(handle) = entry.handle.take() {
                buffers.release_pose(handle);
            }
        }
    }

    /// Gives back the buffer of every claimed entry (also an entry without
    /// one: the library is asked to release handle 0) and shrinks the pool to
    /// the last claimed entry, but not below [`MINIMUM_ENTRY_COUNT`]
    /// (`func_8008B768`). The entries stay claimed, with a time to live of
    /// 0.
    #[doc(alias = "func_8008B768")]
    pub fn release_all_and_shrink(&mut self, buffers: &mut impl PoseBuffers) {
        let mut count = 0;
        for (index, entry) in self.entries.iter_mut().enumerate() {
            if entry.used {
                entry.time_to_live = 0;
                buffers.release_pose(entry.handle.take().unwrap_or(PoseHandle::ZERO));
                count = index + 1;
            }
        }
        let count = count.max(MINIMUM_ENTRY_COUNT);
        self.entries.resize(count, PoolEntry::default());
    }

    /// The per-frame update: every claimed entry that holds a buffer ages by
    /// one frame, and the buffer goes back when the time to live is used up
    /// (`func_8008B850`).
    #[doc(alias = "func_8008B850")]
    pub fn age_buffers(&mut self, buffers: &mut impl PoseBuffers) {
        for entry in &mut self.entries {
            if !entry.used {
                continue;
            }
            let Some(handle) = entry.handle else {
                continue;
            };
            entry.time_to_live = entry.time_to_live.wrapping_sub(1);
            if entry.time_to_live <= 0 {
                buffers.release_pose(handle);
                entry.handle = None;
            }
        }
    }

    /// Claims an entry for a new slot, without a buffer and with a time to
    /// live of 0, and returns the slot (`func_8008B8E0`). The pool grows by
    /// [`GROWTH_ENTRY_COUNT`] when no entry is free.
    #[doc(alias = "func_8008B8E0")]
    pub fn claim_slot(&mut self) -> PoseSlot {
        let index = self.claim_free_entry();
        let entry = &mut self.entries[index];
        entry.time_to_live = 0;
        entry.handle = None;
        PoseSlot::of_entry(index)
    }

    /// Whether the slot holds a pose buffer at the moment (`func_8008B90C`).
    #[doc(alias = "func_8008B90C")]
    pub fn slot_holds_buffer(&self, slot: PoseSlot) -> bool {
        self.entries[slot.index()].handle.is_some()
    }

    /// Gives the slot's buffer back, if it has one, and releases the slot
    /// (`func_8008B954`). The time to live goes to 0.
    #[doc(alias = "func_8008B954")]
    pub fn release_slot(&mut self, slot: PoseSlot, buffers: &mut impl PoseBuffers) {
        let entry = &mut self.entries[slot.index()];
        if let Some(handle) = entry.handle.take() {
            buffers.release_pose(handle);
        }
        entry.used = false;
        entry.time_to_live = 0;
    }

    /// Sets the slot's time to live to [`BUFFER_LIFETIME_FRAMES`] and returns
    /// its pose buffer; a slot without one gets a new buffer first
    /// (`func_8008B9C4`).
    #[doc(alias = "func_8008B9C4")]
    pub fn refresh_slot<P: PoseBuffers>(
        &mut self,
        slot: PoseSlot,
        buffers: &mut P,
    ) -> SlotBuffer<P::Buffer> {
        let entry = &mut self.entries[slot.index()];
        entry.time_to_live = BUFFER_LIFETIME_FRAMES;
        let newly_allocated = entry.handle.is_none();
        let handle = *entry.handle.get_or_insert_with(|| buffers.allocate_pose());
        SlotBuffer {
            buffer: buffers.pose_buffer(handle),
            newly_allocated,
        }
    }

    /// Defragments the pool's block (`func_8008BA5C`): nothing, since there
    /// is no defragmenting heap (D-20).
    #[doc(alias = "func_8008BA5C")]
    pub fn defragment(&mut self) {}

    /// Claims the first free entry, growing the pool by
    /// [`GROWTH_ENTRY_COUNT`] cleared entries when there is none, and
    /// returns its 0-based index (`func_8008BAC0`).
    #[doc(alias = "func_8008BAC0")]
    fn claim_free_entry(&mut self) -> usize {
        let index = match self.entries.iter().position(|entry| !entry.used) {
            Some(index) => index,
            None => {
                let old_count = self.entries.len();
                self.entries
                    .resize(old_count + GROWTH_ENTRY_COUNT, PoolEntry::default());
                // The original's clearing of the new entries: `resize` has
                // made them empty already.
                self.clear_entries(old_count, old_count + GROWTH_ENTRY_COUNT);
                old_count
            }
        };
        self.entries[index].used = true;
        index
    }

    /// Clears the entries from `start` up to `end` (exclusive), 0-based
    /// (`func_8008BBC0`).
    #[doc(alias = "func_8008BBC0")]
    fn clear_entries(&mut self, start: usize, end: usize) {
        for entry in &mut self.entries[start..end] {
            *entry = PoolEntry::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pose library that records what it was asked and hands out handles
    /// 1, 2, 3 and so on.
    #[derive(Default)]
    struct Library {
        next_handle: i16,
        released: Vec<i16>,
    }

    impl PoseBuffers for Library {
        type Buffer = i16;

        fn allocate_pose(&mut self) -> PoseHandle {
            self.next_handle += 1;
            PoseHandle(self.next_handle)
        }

        fn release_pose(&mut self, handle: PoseHandle) {
            self.released.push(handle.0);
        }

        fn pose_buffer(&mut self, handle: PoseHandle) -> i16 {
            handle.0
        }

        fn reset_pose_to_identity(&mut self, _pose: i16) {}

        fn blend_poses(&mut self, _destination: i16, _from: i16, _to: i16, _blend: f32) {}
    }

    #[test]
    fn a_new_pool_is_empty_and_the_first_claim_creates_ten_entries() {
        let mut cache = PoseCache::new();
        assert!(cache.entries().is_empty());
        let slot = cache.claim_slot();
        assert_eq!(slot, PoseSlot(1));
        assert_eq!(cache.entries().len(), 10);
        assert!(cache.entries()[0].used);
    }

    #[test]
    fn the_pool_grows_by_ten_when_every_entry_is_claimed() {
        let mut cache = PoseCache::new();
        cache.initialise();
        for expected in 1..=10 {
            assert_eq!(cache.claim_slot(), PoseSlot(expected));
        }
        assert_eq!(cache.entries().len(), 10);
        assert_eq!(cache.claim_slot(), PoseSlot(11));
        assert_eq!(cache.entries().len(), 20);
    }

    #[test]
    fn a_buffer_lives_sixty_frames_after_the_last_request() {
        let mut library = Library::default();
        let mut cache = PoseCache::new();
        cache.initialise();
        let slot = cache.claim_slot();
        let first = cache.refresh_slot(slot, &mut library);
        assert!(first.newly_allocated);
        for _ in 0..59 {
            cache.age_buffers(&mut library);
        }
        assert!(cache.slot_holds_buffer(slot));
        cache.age_buffers(&mut library);
        assert!(!cache.slot_holds_buffer(slot));
        assert_eq!(library.released, vec![1]);
        // The next request allocates again.
        let second = cache.refresh_slot(slot, &mut library);
        assert!(second.newly_allocated);
        assert_eq!(second.buffer, 2);
    }

    #[test]
    fn a_refresh_keeps_the_buffer_and_restarts_the_lifetime() {
        let mut library = Library::default();
        let mut cache = PoseCache::new();
        cache.initialise();
        let slot = cache.claim_slot();
        cache.refresh_slot(slot, &mut library);
        for _ in 0..30 {
            cache.age_buffers(&mut library);
        }
        let again = cache.refresh_slot(slot, &mut library);
        assert!(!again.newly_allocated);
        assert_eq!(again.buffer, 1);
        assert_eq!(cache.entries()[0].time_to_live, BUFFER_LIFETIME_FRAMES);
    }

    #[test]
    fn the_flush_gives_back_every_buffer_and_shrinks_to_the_last_claimed_entry() {
        let mut library = Library::default();
        let mut cache = PoseCache::new();
        for _ in 0..13 {
            let slot = cache.claim_slot();
            cache.refresh_slot(slot, &mut library);
        }
        assert_eq!(cache.entries().len(), 20);
        for slot in 14..=20 {
            assert!(!cache.entries()[slot - 1].used);
        }
        cache.release_all_and_shrink(&mut library);
        assert_eq!(cache.entries().len(), 13);
        assert!(cache.entries().iter().all(|entry| entry.handle.is_none()));
        assert!(cache.entries().iter().all(|entry| entry.used));
        assert_eq!(library.released.len(), 13);
    }

    #[test]
    fn the_flush_asks_the_library_to_release_handle_zero_for_an_entry_without_a_buffer() {
        let mut library = Library::default();
        let mut cache = PoseCache::new();
        cache.claim_slot();
        cache.release_all_and_shrink(&mut library);
        assert_eq!(library.released, vec![0]);
        assert_eq!(cache.entries().len(), 10);
    }

    #[test]
    fn stale_buffers_are_those_not_asked_for_in_the_last_frames() {
        let mut library = Library::default();
        let mut cache = PoseCache::new();
        let fresh = cache.claim_slot();
        let stale = cache.claim_slot();
        cache.refresh_slot(fresh, &mut library);
        cache.refresh_slot(stale, &mut library);
        cache.age_buffers(&mut library);
        cache.age_buffers(&mut library);
        cache.age_buffers(&mut library);
        cache.refresh_slot(fresh, &mut library);
        cache.release_stale_buffers(&mut library);
        assert!(cache.slot_holds_buffer(fresh));
        assert!(!cache.slot_holds_buffer(stale));
    }

    #[test]
    fn freeing_the_pool_gives_back_the_buffers_and_empties_it() {
        let mut library = Library::default();
        let mut cache = PoseCache::new();
        let slot = cache.claim_slot();
        cache.refresh_slot(slot, &mut library);
        let freed = cache.free_all(&mut library);
        assert!(cache.entries().is_empty());
        assert_eq!(library.released, vec![1]);
        assert_eq!(freed.len(), 10);
        assert!(
            freed
                .iter()
                .all(|entry| entry.handle.is_none() && !entry.used)
        );
    }

    #[test]
    fn releasing_a_slot_frees_the_entry_for_the_next_claim() {
        let mut library = Library::default();
        let mut cache = PoseCache::new();
        let first = cache.claim_slot();
        let second = cache.claim_slot();
        cache.refresh_slot(first, &mut library);
        cache.release_slot(first, &mut library);
        assert_eq!(library.released, vec![1]);
        assert_eq!(cache.claim_slot(), first);
        assert_ne!(first, second);
    }
}
