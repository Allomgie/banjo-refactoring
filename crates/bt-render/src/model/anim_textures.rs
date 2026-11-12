//! The animated-texture slots of models: a pool of blocks that hold, for up
//! to seven texture segments of a model, how far the animation of that
//! segment has come.
//!
//! Ported from `core2/1EB52C0.c` (decomp `dd255b2`): 9 of its 11 functions.
//!
//! # What the original does
//!
//! A model asset whose header names animated textures gets a slot when the
//! asset cache loads it (`func_800DBA84`, from `core2/1EAF950.c`) and gives
//! it back when the asset is released (`func_800DBB9C`). The slot holds
//! seven entries, each a descriptor copied from the model (`func_800DBBF8`:
//! the number of bytes one frame of the texture takes, the number of frames
//! and the speed in frames per second) and the current frame as a float.
//! Every frame the game advances all frames of all live slots by the speed
//! times the time step and wraps them at the number of frames
//! (`func_800DBC68`, from `core2/1EC3810.c`). The draw entry asks, for each
//! of the seven entries, for the byte offset of the current frame in the
//! model's texture block (`func_800DB9FC`) and points segment 15 down to
//! segment 9 there. The slots are kept in a free list, `D_8012C7E0`, created
//! with room for two when the first slot is taken and freed again when the
//! last is given back.
//!
//! | Original | Rust |
//! |---|---|
//! | `D_8012C7E0` | [`AnimTextures::pool`] |
//! | `func_800DB9D0` (the slot's address) | [`AnimTextures::slot`] |
//! | `func_800DB9FC` (the offset of the current frame) | [`AnimTextures::current_offset`] |
//! | `func_800DBA84` (take a slot) | [`AnimTextures::allocate_slot`] |
//! | `func_800DBB24` (free the pool) | [`AnimTextures::free_pool`] |
//! | `func_800DBB9C` (give a slot back) | [`AnimTextures::release_slot`] |
//! | `func_800DBBF8` (copy the descriptors) | [`AnimTextures::set_entries`] |
//! | `func_800DBC68` (advance the frames) | [`AnimTextures::advance`] |
//! | `func_800DBE28` (the number of frames) | [`AnimTextures::frame_count`] |
//! | `func_800DBE60` (set a frame) | [`AnimTextures::set_frame`] |
//!
//! # Not ported
//!
//! - `func_800DBB64` frees nothing and allocates nothing: it hands the pool
//!   to `freelist_defrag`. The heap defragmentation is replaced by Rust
//!   ownership (D-20, ARCHITECTURE §5), so the function is dropped with its
//!   call in the map's defragmentation.
//! - `func_800DBB5C` has an empty body and is dropped with its call in the
//!   frame update.
//!
//! # Equivalence decisions
//!
//! - **The pool is an `Option`**: `D_8012C7E0` is NULL until the first slot
//!   is taken and after the last one is given back. It is a
//!   [`FreeListPool`] (`core2/freelist.c`, `bt_core::collections`), which
//!   grows by ten slots when it is full, as the original does.
//! - **The link of a free slot** lies in the first two bytes of the slot in
//!   the original, which are also the stride of its first entry. The pool
//!   keeps the link next to the slot: the stride of a free slot is not the
//!   link here. No function reads the entries of a free slot (the draw entry
//!   asks for the slot of a live model, [`AnimTextures::advance`] skips the
//!   free ones) (assumption A).
//! - **Entry numbers** are `i32` as in the original, which does not check
//!   them: an entry of 7 or more reads or writes the next array of the slot
//!   (the frames behind the descriptors) or the next slot. The port panics
//!   (a bug of the game, latent: the callers pass 0 to 6).
//! - **The time step** is an argument of [`AnimTextures::advance`], as in
//!   `bt_core::time`: the caller passes what `func_800D8FF8` returns.
//! - **Float to integer.** The offset of a frame and the wrap test truncate
//!   the frame with [`truncate_to_i32`], which panics where the console stops
//!   (a frame beyond the `i32` range, NaN or subnormal, which a frame that
//!   starts at 0 and advances by the time step cannot reach).

use bt_core::collections::FreeListPool;
use bt_core::math::float::truncate_to_i32;

/// The number of entries of a slot: texture segments 15 down to 9 of a model.
pub const ANIM_ENTRY_COUNT: usize = 7;

/// The room the pool has when it is created: two slots (and the head of its
/// chain).
pub const ANIM_POOL_INITIAL_SLOTS: i32 = 2;

/// How one animated texture segment of a model animates: the descriptor the
/// model asset holds.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AnimTextureEntry {
    /// The bytes one frame of the texture takes; 0 for an unused entry.
    pub stride: i16,
    /// The number of frames after which the animation starts again.
    pub frame_count: i16,
    /// How many frames the animation advances per second.
    pub speed: f32,
}

/// One slot: the descriptors of a model's seven entries and the frame each
/// has come to (catalogue entry `AnimTextureSlot`, 0x54 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AnimTextureSlot {
    /// The descriptors, copied from the model.
    pub entries: [AnimTextureEntry; ANIM_ENTRY_COUNT],
    /// The current frame of each entry, with a fraction.
    pub frames: [f32; ANIM_ENTRY_COUNT],
}

/// The animated-texture slots of all loaded models.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimTextures {
    /// The pool of slots; none until the first slot is taken.
    #[doc(alias = "D_8012C7E0")]
    pub pool: Option<FreeListPool<AnimTextureSlot>>,
}

impl AnimTextures {
    fn pool_ref(&self) -> &FreeListPool<AnimTextureSlot> {
        self.pool
            .as_ref()
            .expect("the original reads the slots of a pool that does not exist")
    }

    fn slot_mut(&mut self, index: u8) -> &mut AnimTextureSlot {
        self.pool
            .as_mut()
            .expect("the original reads the slots of a pool that does not exist")
            .at_mut(i32::from(index))
    }

    /// The place of an entry number in a slot.
    ///
    /// # Panics
    ///
    /// If the entry is not 0 to 6, where the original reads or writes beyond
    /// the array.
    fn place(entry: i32) -> usize {
        match usize::try_from(entry) {
            Ok(place) if place < ANIM_ENTRY_COUNT => place,
            _ => panic!("animated texture entry {entry} is outside the slot"),
        }
    }

    /// The slot `index`.
    ///
    /// # Panics
    ///
    /// If there is no pool, or the slot is past its end, where the original
    /// reads memory that is not a slot.
    #[doc(alias = "func_800DB9D0")]
    pub fn slot(&self, index: u8) -> &AnimTextureSlot {
        self.pool_ref().at(i32::from(index))
    }

    /// The offset of the current frame of `entry` of `slot` in the model's
    /// texture block: the frame, truncated, times the stride. `None` for an
    /// entry that is not used (a stride of 0), where the original returns 0
    /// and leaves the offset alone.
    ///
    /// # Panics
    ///
    /// If the slot or the entry does not exist, or where the console stops in
    /// the truncation of the frame ([`truncate_to_i32`]).
    #[doc(alias = "func_800DB9FC")]
    pub fn current_offset(&self, slot: u8, entry: i32) -> Option<i32> {
        let anim = self.slot(slot);
        let entry = AnimTextures::place(entry);
        let stride = anim.entries[entry].stride;
        if stride != 0 {
            Some(truncate_to_i32(anim.frames[entry]).wrapping_mul(i32::from(stride)))
        } else {
            None
        }
    }

    /// Takes a slot, creating the pool if there is none, and clears the
    /// strides and the frames of its entries (an unused entry has a stride
    /// of 0). The frame counts and the speeds are not touched. Returns the
    /// slot's number.
    #[doc(alias = "func_800DBA84")]
    pub fn allocate_slot(&mut self) -> u8 {
        let pool = self
            .pool
            .get_or_insert_with(|| FreeListPool::new(ANIM_POOL_INITIAL_SLOTS));
        let (index, anim) = pool.take_slot();
        for (entry, frame) in anim.entries.iter_mut().zip(&mut anim.frames) {
            entry.stride = 0;
            *frame = 0.0;
        }
        // The original returns the slot number as a byte: a pool grown past
        // 255 slots wraps it.
        index as u8
    }

    /// Frees the pool, if there is one.
    #[doc(alias = "func_800DBB24")]
    pub fn free_pool(&mut self) {
        if let Some(pool) = self.pool.take() {
            pool.free();
        }
    }

    /// Gives `slot` back; the pool is freed when no slot is in use any more.
    /// Nothing happens without a pool.
    ///
    /// # Panics
    ///
    /// If the slot is past the end of the pool, where the original writes
    /// into the heap behind it.
    #[doc(alias = "func_800DBB9C")]
    pub fn release_slot(&mut self, slot: u8) {
        if let Some(pool) = self.pool.as_mut() {
            pool.erase(i32::from(slot));
            if pool.used_count() == 0 {
                self.free_pool();
            }
        }
    }

    /// Copies the seven descriptors of a model into `slot` and sets all its
    /// frames to 0.
    #[doc(alias = "func_800DBBF8")]
    pub fn set_entries(&mut self, slot: u8, entries: &[AnimTextureEntry; ANIM_ENTRY_COUNT]) {
        let anim = self.slot_mut(slot);
        anim.entries = *entries;
        anim.frames = [0.0; ANIM_ENTRY_COUNT];
    }

    /// Advances every used entry of every live slot by its speed times the
    /// time step `delta`, and takes the number of frames off an entry that
    /// has come to it. Nothing happens without a pool.
    ///
    /// # Panics
    ///
    /// Where the console stops in the truncation of a frame
    /// ([`truncate_to_i32`]).
    #[doc(alias = "func_800DBC68")]
    pub fn advance(&mut self, delta: f32) {
        let Some(pool) = self.pool.as_mut() else {
            return;
        };
        for i in 1..i32::from(pool.capacity()) {
            if !pool.is_element_alive(i) {
                continue;
            }
            let anim = pool.at_mut(i);
            for (entry, frame) in anim.entries.iter().zip(&mut anim.frames) {
                if entry.stride != 0 {
                    *frame += entry.speed * delta;
                    if truncate_to_i32(*frame) >= i32::from(entry.frame_count) {
                        *frame -= f32::from(entry.frame_count);
                    }
                }
            }
        }
    }

    /// The number of frames of `entry` of `slot`.
    ///
    /// No caller in the game (decomp `dd255b2`).
    ///
    /// # Panics
    ///
    /// If the slot or the entry does not exist.
    #[doc(alias = "func_800DBE28")]
    pub fn frame_count(&self, slot: u8, entry: i32) -> i32 {
        i32::from(self.slot(slot).entries[AnimTextures::place(entry)].frame_count)
    }

    /// Sets the current frame of `entry` of `slot`.
    ///
    /// # Panics
    ///
    /// If the slot or the entry does not exist.
    #[doc(alias = "func_800DBE60")]
    pub fn set_frame(&mut self, slot: u8, entry: i32, frame: i32) {
        let place = AnimTextures::place(entry);
        self.slot_mut(slot).frames[place] = frame as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(stride: i16, frame_count: i16, speed: f32) -> AnimTextureEntry {
        AnimTextureEntry {
            stride,
            frame_count,
            speed,
        }
    }

    fn entries_with_first(first: AnimTextureEntry) -> [AnimTextureEntry; ANIM_ENTRY_COUNT] {
        let mut entries = [AnimTextureEntry::default(); ANIM_ENTRY_COUNT];
        entries[0] = first;
        entries
    }

    #[test]
    fn the_first_slot_creates_the_pool_and_the_last_release_frees_it() {
        let mut textures = AnimTextures::default();
        assert!(textures.pool.is_none());
        let first = textures.allocate_slot();
        let second = textures.allocate_slot();
        assert_eq!((first, second), (1, 2));
        assert_eq!(textures.pool.as_ref().unwrap().used_count(), 2);
        textures.release_slot(first);
        assert!(textures.pool.is_some());
        textures.release_slot(second);
        assert!(textures.pool.is_none());
        // Without a pool a release does nothing.
        textures.release_slot(3);
        textures.advance(1.0);
        textures.free_pool();
    }

    #[test]
    fn a_third_slot_grows_the_pool() {
        let mut textures = AnimTextures::default();
        for expected in 1..=3 {
            assert_eq!(textures.allocate_slot(), expected);
        }
        assert_eq!(textures.pool.as_ref().unwrap().capacity(), 13);
    }

    #[test]
    fn an_allocated_slot_has_unused_entries_and_no_frames() {
        let mut textures = AnimTextures::default();
        // A slot that stays, so that the pool is not freed with the other.
        let _kept = textures.allocate_slot();
        let slot = textures.allocate_slot();
        textures.set_entries(slot, &entries_with_first(entry(0x400, 4, 2.0)));
        textures.set_frame(slot, 0, 3);
        textures.release_slot(slot);
        let slot = textures.allocate_slot();
        let anim = textures.slot(slot);
        assert!(anim.entries.iter().all(|entry| entry.stride == 0));
        assert!(anim.frames.iter().all(|&frame| frame == 0.0));
        // The frame count and the speed are not cleared.
        assert_eq!(anim.entries[0].frame_count, 4);
        assert_eq!(anim.entries[0].speed, 2.0);
    }

    #[test]
    fn the_offset_is_the_truncated_frame_times_the_stride() {
        let mut textures = AnimTextures::default();
        let slot = textures.allocate_slot();
        textures.set_entries(slot, &entries_with_first(entry(0x400, 4, 2.0)));
        assert_eq!(textures.current_offset(slot, 0), Some(0));
        textures.slot_mut(slot).frames[0] = 2.75;
        assert_eq!(textures.current_offset(slot, 0), Some(0x800));
        // An entry with a stride of 0 is unused.
        assert_eq!(textures.current_offset(slot, 1), None);
    }

    #[test]
    fn a_frame_advances_by_speed_times_time_and_wraps_at_the_frame_count() {
        let mut textures = AnimTextures::default();
        let slot = textures.allocate_slot();
        textures.set_entries(slot, &entries_with_first(entry(8, 4, 3.0)));
        textures.advance(0.5);
        assert_eq!(textures.slot(slot).frames[0], 1.5);
        textures.advance(0.5);
        textures.advance(0.5);
        // 1.5 + 1.5 + 1.5 = 4.5 reaches the 4 frames: 0.5 is left.
        assert_eq!(textures.slot(slot).frames[0], 0.5);
        // An unused entry does not move.
        assert_eq!(textures.slot(slot).frames[1], 0.0);
    }

    #[test]
    fn a_released_slot_is_not_advanced() {
        let mut textures = AnimTextures::default();
        let kept = textures.allocate_slot();
        let released = textures.allocate_slot();
        for slot in [kept, released] {
            textures.set_entries(slot, &entries_with_first(entry(8, 4, 1.0)));
        }
        textures.release_slot(released);
        textures.advance(1.0);
        assert_eq!(textures.slot(kept).frames[0], 1.0);
        assert_eq!(textures.slot(released).frames[0], 0.0);
    }

    #[test]
    fn the_getter_and_the_setter_of_a_frame() {
        let mut textures = AnimTextures::default();
        let slot = textures.allocate_slot();
        textures.set_entries(slot, &entries_with_first(entry(8, 9, 1.0)));
        assert_eq!(textures.frame_count(slot, 0), 9);
        textures.set_frame(slot, 6, -2);
        assert_eq!(textures.slot(slot).frames[6], -2.0);
    }

    #[test]
    #[should_panic(expected = "outside the slot")]
    fn an_entry_beyond_the_seventh_panics() {
        let mut textures = AnimTextures::default();
        let slot = textures.allocate_slot();
        textures.set_frame(slot, 7, 1);
    }
}
