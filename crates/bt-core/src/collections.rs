//! Rare's containers: the intrusive doubly linked list of the audio library,
//! the index-stable slot pool (free list), the run pool addressed by
//! `{start, count}` handles, and the bit helpers (byte arrays and the
//! bit-field buffer). The growable vector of the original is `Vec<T>`.
//!
//! # What is ported
//!
//! 27 functions from four translation units (decomp `dd255b2`):
//!
//! - `core1/1E38970.c` (the audio library's `alLink`/`alUnlink`), 2 functions:
//!   [`link_insert_after`] and [`link_remove`].
//! - `core2/1E8D2C0.c` (the run pool), 10 functions, as methods of [`RunPool`]
//!   and [`RunHandle`]: the element address, the reset of the free list, the
//!   insertion and release of free runs, the split of a run, the take of its
//!   first element, the compaction of a handle, the handle clear, the first
//!   element of a handle, and the free-list head.
//! - `core2/1EB3750.c` (the bit helpers; its flag API belongs to
//!   `bt_game::subsystems::progress`), 8 functions: the four byte-array
//!   helpers [`bit_array_get`], [`bit_array_get_bits`], [`bit_array_set`] and
//!   [`bit_array_set_bits`], and four methods of [`BitFieldBuffer`].
//! - `core2/freelist.c` (the free list), 7 functions, as methods of
//!   [`FreeListPool`].
//!
//! # What is deferred
//!
//! 13 functions that allocate, grow, shrink or free through the game heap
//! wait for infrastructure step I11 (a heap served by the runner, so that
//! they can be compared): `freelist_new`, `freelist_next` (growth by 10
//! slots) and `freelist_free`; the run pool's `func_800B3C40`,
//! `func_800B3CDC`, `func_800B3EDC`, `func_800B3FD0`, `func_800B422C`,
//! `func_800B42DC`, `func_800B42FC` and `func_800B4354`; and the bit-field
//! buffer's `func_800DAA34` and `func_800DAA6C`. They are in
//! `mapping/deferred.toml`. The types below are built so that they fit: the
//! free list and the run pool own `Vec` storage that can grow and shrink, and
//! the link of a new tail is written with the accessors that exist already.
//! The capacities stay named in the deferred code (R-4.11): the free list
//! grows by 10 slots when its chain is empty; the run pool grows by 10
//! elements, or by the length of the run it needs plus 5.
//!
//! # `core2/vector.c` is replaced by `Vec<T>`
//!
//! The author decided that `vector.c` is replaced as a whole by the standard
//! library (porting guide §6.6, `docs/DEVIATIONS.md`), so it has no port per
//! function and no entry in the harness specification. Its 19 functions in
//! `bt_core::collections` (the two others, `vector_defrag` and
//! `vector_update_pointers`, are `none::replaced_by_std`):
//!
//! | Original | What it does | Replacement |
//! |---|---|---|
//! | `func_800B2890` | handle id to vector pointer (core1 handle table) | no handle table: the owner holds the `Vec`, borrowed where needed |
//! | `vector_clear` | `end = begin` | `Vec::clear` |
//! | `vector_begin` | pointer to the first element | `as_slice`, `iter` |
//! | `vector_end` | pointer one past the last element | the end of `iter`; loops over `begin..end` become `for x in &v` |
//! | `vector_at` | pointer to element `index`, unchecked | `&v[index]` / `&mut v[index]`; out of range panics where the original reads beyond |
//! | `vector_index_of` | `(element - begin) / element_size` | callers keep indices; with a reference, `iter().position(\|e\| ptr::eq(e, element))` |
//! | `vector_size` | `(end - begin) / element_size` | `Vec::len` |
//! | `vector_push_back` | the next element, uninitialised; when full the block grows to `size + 5` elements | `Vec::push(value)`; the growth step is not observable except as memory |
//! | `func_800B2A58` | handle variant of `vector_push_back` | `Vec::push` |
//! | `vector_insert` | push, then move the elements from `index` up by one, return the slot | `Vec::insert(index, value)`; the original does not check `index <= size` |
//! | `func_800B2C1C` | handle variant of `vector_insert`; no caller, and it keeps the vector pointer across the push, which may move the block (a use after reallocation) | `Vec::insert`; the bug cannot be written with a borrowed `Vec` |
//! | `vector_free` | return the block to the heap | dropping the `Vec` |
//! | `func_800B2D48` | handle variant of `vector_free` | dropping the `Vec` |
//! | `vector_new` | allocate a block for `count` elements of `element_size` bytes (no `return` statement in the C; the callers use the pointer left in `$v0`) | `Vec::with_capacity(count)`; the element size is the type parameter |
//! | `func_800B2DC0` | handle variant of `vector_new` (heap class 5) | `Vec::with_capacity` |
//! | `vector_erase` | move the later elements down by one, shrink; order kept | `Vec::remove(index)` |
//! | `vector_erase_unordered` | overwrite with the last element, shrink; order changes | `Vec::swap_remove(index)` |
//! | `vector_pop_back_n` | `end -= count * element_size`; no caller | `Vec::truncate(len - count)` |
//! | `vector_assign` | copy a value into slot `index`; no caller | `v[index] = value` |
//!
//! Points the table summarises:
//!
//! - **Growth by 5.** The original grows a full vector to `size + 5` elements,
//!   a `Vec` grows geometrically. Neither is observable by the game, which
//!   only sees `size`; only the memory use differs.
//! - **Pointers become indices or references.** The original hands out element
//!   pointers and `vector_push_back` may move the block, so a pointer held
//!   across a push is stale. The call sites hold an index, or a borrow that
//!   the push ends.
//! - **Handle-id variants.** `func_800B2890`, `func_800B2A58`, `func_800B2C1C`,
//!   `func_800B2D48` and `func_800B2DC0` keep the vector in the core1 handle
//!   table so that the defragmenting heap can move it. The port has no such
//!   heap (R-3.6); a variant is the same operation as its pointer twin.
//! - **Order.** `vector_erase` keeps the order of the remaining elements
//!   (`Vec::remove`); `vector_erase_unordered` moves the last element into the
//!   gap (`Vec::swap_remove`). A caller that iterates while erasing sees the
//!   same sequence only if it uses the matching call (R-4.10).
//! - **`func_800B2C1C`** has no caller in the game and a use after
//!   reallocation (its comment in the original says so). It disappears with
//!   the rest; nothing needs it.
//!
//! # Types
//!
//! The containers are owned Rust values with the original's index and handle
//! semantics. They keep `Vec` storage instead of heap blocks, so no raw
//! pointers are involved.
//!
//! - [`LinkNode`]: a node of the intrusive list. The original's nodes point
//!   to each other and are embedded in the audio structures; the port keeps
//!   them in a slice and addresses a node by its index.
//! - [`FreeListPool`]: slots addressed by a stable index, with a chain of
//!   free slots. Slot 0 is the head of the chain and never holds data, so the
//!   usable indices start at 1 and the callers' indices are the same as in
//!   the original. The payload type is a parameter. In the original the link of a
//!   free slot overlays the first two bytes of the element; here the link is a
//!   field of the slot next to the payload, so a freed element keeps its old
//!   payload (see the equivalence decisions).
//! - [`RunPool`], [`RunLink`], [`RunHandle`]: one block of fixed-size
//!   elements shared by many variable-length runs. The pool stores its
//!   elements as bytes with the free-run links written into the first four
//!   bytes of the free run's first element, as the original does. A run is
//!   addressed by a [`RunHandle`] (`start`, `count`); index 0 means "empty".
//!   The bytes are the model because the pool moves runs of elements with a
//!   word copy and keeps links inside the elements; a typed layer can sit on
//!   top when the pool's users are ported.
//! - [`BitFieldBuffer`]: a bit count and the words that hold the bits.
//!
//! # Equivalence decisions
//!
//! - **Indices and handles are `i32`/`i16` as in the original** and are not
//!   range-checked beyond what Rust's slice indexing does: an index outside
//!   the storage panics where the original reads or writes neighbouring
//!   memory. The callers pass valid indices; the harness specification keeps
//!   them in range.
//! - **Pointer arguments that point into the pool** (`prev`, `run`, `link` of
//!   the run pool) are an element index, a copy of the link, and a `&mut i16`
//!   respectively. The original's pointer comparison `other == prev` is the
//!   comparison of two element addresses ([`RunPool::element_offset`]).
//! - **Link overlay.** The free list keeps the link in the slot, not in the
//!   payload's first bytes. This is unobservable while a slot is free (nothing
//!   reads the payload of a free slot) and while it is in use (the link of a
//!   used slot is never read: the chain only visits free slots). The test
//!   adapter lays the link over the first two bytes when it writes the state
//!   back, so the comparison is byte-exact against the original.
//! - **Word copies.** `aligned4_memcpy` copies whole words forwards and
//!   rounds the length up; [`RunPool::compact_handle`] does the same on its
//!   byte storage, including the overlap case, and panics where the original
//!   would take an address error (an element offset that is not a multiple
//!   of four).
//! - **Shifts.** The bit helpers shift by the loop counter as the hardware
//!   does (`wrapping_shl`: the amount is taken modulo 32), so a length above
//!   32 reproduces the original instead of panicking.
//! - **`set` flags.** `bitfield_set_bit` and `func_800DAAF8` test `set` for
//!   non-zero; the port takes a `bool`, and the adapter passes `set != 0`.
//!   `func_800DAAF8` clears a bit by subtracting the masked bit; `&= !mask`
//!   gives the same word.
//! - **`func_800DAA8C`** stores `num_bits` and clears `length - 1` words. Its
//!   caller passes 2 for a buffer of one word plus the count: `length` is the
//!   size of the whole buffer in 32-bit words, including the count (it is not
//!   buggy, as the mapping note suspected).
//! - **Functions without a caller.** [`FreeListPool::slots`]
//!   (`freelist_data`) has no caller in the game (decomp `dd255b2`).

/// A node of an intrusive doubly linked list.
///
/// The original's `next` and `prev` are pointers to other nodes (or null);
/// here they are indices into the slice that holds the nodes. The caller keeps
/// the payload next to the node (the original embeds the node in it) and uses
/// the same index for both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LinkNode {
    /// The node after this one, if any.
    pub next: Option<usize>,
    /// The node before this one, if any.
    pub prev: Option<usize>,
}

/// Inserts `node` into the list directly after `after`.
///
/// The stores happen in the original's order, so a node that is inserted
/// after itself or after its own predecessor ends up as in the original.
#[doc(alias = "func_80020E40")]
pub fn link_insert_after(links: &mut [LinkNode], node: usize, after: usize) {
    links[node].next = links[after].next;
    links[node].prev = Some(after);
    if let Some(following) = links[after].next {
        links[following].prev = Some(node);
    }
    links[after].next = Some(node);
}

/// Removes `node` from its list by joining its neighbours. The node keeps its
/// own `next` and `prev`.
#[doc(alias = "func_80020E74")]
pub fn link_remove(links: &mut [LinkNode], node: usize) {
    if let Some(following) = links[node].next {
        links[following].prev = links[node].prev;
    }
    if let Some(preceding) = links[node].prev {
        links[preceding].next = links[node].next;
    }
}

/// Reads bit `index` of a byte array: bit `index % 8` of byte `index / 8`
/// (the division truncates towards zero like the original's).
#[doc(alias = "bitfield_get_bit")]
pub fn bit_array_get(array: &[u8], index: i32) -> bool {
    array[(index / 8) as usize] & (1 << (index & 7)) != 0
}

/// Reads `length` bits starting at bit `start` into an integer, the first bit
/// as bit 0.
#[doc(alias = "bitfield_get_n_bits")]
pub fn bit_array_get_bits(array: &[u8], start: i32, length: i32) -> i32 {
    let mut result = 0;
    for i in 0..length {
        let bit = i32::from(bit_array_get(array, start.wrapping_add(i)));
        result |= bit.wrapping_shl(i as u32);
    }
    result
}

/// Sets or clears bit `index` of a byte array.
#[doc(alias = "bitfield_set_bit")]
pub fn bit_array_set(array: &mut [u8], index: i32, set: bool) {
    let byte = &mut array[(index / 8) as usize];
    if set {
        *byte |= 1 << (index & 7);
    } else {
        *byte &= !(1 << (index & 7));
    }
}

/// Sets or clears `length` bits starting at bit `start` from the bits of
/// `value`, bit 0 of `value` first.
#[doc(alias = "bitfield_set_n_bits")]
pub fn bit_array_set_bits(array: &mut [u8], start: i32, value: i32, length: i32) {
    for i in 0..length {
        let bit = 1i32.wrapping_shl(i as u32) & value;
        bit_array_set(array, start.wrapping_add(i), bit != 0);
    }
}

/// A bit count and the words that hold the bits (bit `i` is bit `i % 32` of
/// word `i / 32`).
///
/// In the game it is a static buffer of two words, the count and one word of
/// bits, used by the trigger-type set of the timers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BitFieldBuffer {
    /// The number of bits that [`BitFieldBuffer::fill`] touches.
    pub num_bits: i32,
    /// The words of bits.
    pub words: Vec<u32>,
}

impl BitFieldBuffer {
    /// Stores the bit count and clears the first `length - 1` words.
    ///
    /// `length` is the size of the whole buffer in 32-bit words, including
    /// the word of the count (the game passes 2 for 7 bits).
    #[doc(alias = "func_800DAA8C")]
    pub fn reinit(&mut self, num_bits: i32, length: i32) {
        self.num_bits = num_bits;
        for i in 1..length {
            self.words[(i - 1) as usize] = 0;
        }
    }

    /// Sets or clears bit `index`.
    #[doc(alias = "func_800DAAF8")]
    pub fn set_bit(&mut self, index: i32, set: bool) {
        let word = &mut self.words[(index >> 5) as usize];
        let mask = 1u32 << (index & 0x1F);
        if set {
            *word |= mask;
        } else {
            *word &= !mask;
        }
    }

    /// Reads bit `index`.
    #[doc(alias = "func_800DAB54")]
    pub fn get_bit(&self, index: i32) -> bool {
        self.words[(index >> 5) as usize] & (1u32 << (index & 0x1F)) != 0
    }

    /// Sets or clears the first `num_bits` bits.
    #[doc(alias = "func_800DAB8C")]
    pub fn fill(&mut self, set: bool) {
        for i in 0..self.num_bits {
            self.set_bit(i, set);
        }
    }
}

/// One slot of a [`FreeListPool`]: the link to the next free slot, and the
/// payload.
///
/// The link is only meaningful while the slot is free; it ends the chain at 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FreeListSlot<T> {
    /// Index of the next free slot, or 0 at the end of the chain.
    pub next_free: i16,
    /// The element.
    pub value: T,
}

/// A pool of slots addressed by a stable index.
///
/// Slot 0 is the head of the chain of free slots and never holds an element,
/// so the capacity includes it and usable indices start at 1. An allocation
/// takes the slot the head points to; an erase puts the slot at the front of
/// the chain, so the most recently erased slot is handed out next (R-4.10).
/// The pool grows by 10 slots when the chain is empty; that step is deferred
/// with `freelist_next`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FreeListPool<T> {
    /// The slots, head first. The length is the original's `capacity`.
    pub slots: Vec<FreeListSlot<T>>,
}

impl<T> FreeListPool<T> {
    /// Links every slot to the next one: the chain visits 1, 2, ... and ends
    /// after the last slot.
    #[doc(alias = "freelist_clear")]
    pub fn clear(&mut self) {
        let capacity = self.slots.len();
        for i in 1..capacity {
            self.slots[i - 1].next_free = i as i16;
        }
        self.slots[capacity - 1].next_free = 0;
    }

    /// The element in slot `index` (a free slot too).
    #[doc(alias = "freelist_at")]
    pub fn at(&self, index: i32) -> &T {
        &self.slots[index as usize].value
    }

    /// The number of slots, the head included.
    #[doc(alias = "freelist_capacity")]
    pub fn capacity(&self) -> i16 {
        self.slots.len() as i16
    }

    /// All slots, starting with the head.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "freelist_data")]
    pub fn slots(&self) -> &[FreeListSlot<T>] {
        &self.slots
    }

    /// Whether slot `index` is in use: it is not on the chain of free slots.
    ///
    /// Walks the chain from the head, as the original does; a chain that
    /// loops (an index erased twice) never ends there either.
    #[doc(alias = "freelist_is_element_alive")]
    pub fn is_element_alive(&self, index: i32) -> bool {
        let mut current = 0usize;
        while self.slots[current].next_free != 0 {
            let next = self.slots[current].next_free;
            if i32::from(next) == index {
                return false;
            }
            current = next as usize;
        }
        true
    }

    /// The number of slots in use: the capacity minus the head and the free
    /// slots on the chain.
    #[doc(alias = "freelist_used_count")]
    pub fn used_count(&self) -> i32 {
        let mut free_count = 1;
        let mut current = 0usize;
        while self.slots[current].next_free != 0 {
            free_count += 1;
            current = self.slots[current].next_free as usize;
        }
        i32::from(self.capacity()) - free_count
    }

    /// Puts slot `index` at the front of the chain of free slots.
    #[doc(alias = "freelist_erase")]
    pub fn erase(&mut self, index: i32) {
        let head = self.slots[0].next_free;
        self.slots[index as usize].next_free = head;
        self.slots[0].next_free = index as i16;
    }
}

/// The header of a free run of a [`RunPool`], written into the first four
/// bytes of the run's first element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RunLink {
    /// Index of the next free run (higher than this one), or 0.
    pub next: i16,
    /// The number of elements in the run.
    pub size: i16,
}

/// The place of a variable-length run of elements in a [`RunPool`]: the index
/// of its first element and its length. `start == 0` is the empty handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RunHandle {
    /// Index of the first element, or 0 for an empty run.
    pub start: i16,
    /// The number of elements.
    pub count: i16,
}

impl RunHandle {
    /// Makes the handle empty.
    #[doc(alias = "func_800B4290")]
    pub fn clear(&mut self) {
        self.count = 0;
        self.start = self.count;
    }
}

/// A block of fixed-size elements shared by many runs.
///
/// Element 0 is the head of the list of free runs: its first four bytes are a
/// [`RunLink`] whose `next` is the first free run (0 if the pool is full).
/// The free runs are kept in increasing order of their first element and are
/// merged with their neighbours when elements are returned. A run that is in
/// use is owned by a [`RunHandle`]. Elements are `element_size` bytes (a
/// multiple of four, at least four) and the links are stored big-endian, as
/// in the original.
///
/// Creating the pool, growing and shrinking its tail and freeing it are
/// deferred (they use the game heap).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RunPool {
    /// Bytes per element.
    pub element_size: i16,
    /// The number of elements, the head included.
    pub capacity: i16,
    /// The element storage, `capacity * element_size` bytes.
    pub elements: Vec<u8>,
}

impl RunPool {
    /// The byte offset of element `index` in [`RunPool::elements`]:
    /// `index * element_size`, wrapping like the original's pointer
    /// arithmetic.
    #[doc(alias = "func_800B39D0")]
    pub fn element_offset(&self, index: i32) -> i32 {
        index.wrapping_mul(i32::from(self.element_size))
    }

    fn at(&self, index: i32) -> usize {
        usize::try_from(self.element_offset(index)).expect("element before the pool")
    }

    fn read_i16(&self, at: usize) -> i16 {
        i16::from_be_bytes([self.elements[at], self.elements[at + 1]])
    }

    fn write_i16(&mut self, at: usize, value: i16) {
        self.elements[at..at + 2].copy_from_slice(&value.to_be_bytes());
    }

    /// The `next` of the link at element `index`.
    fn next_of(&self, index: i32) -> i16 {
        self.read_i16(self.at(index))
    }

    /// The `size` of the link at element `index`.
    fn size_of(&self, index: i32) -> i16 {
        self.read_i16(self.at(index) + 2)
    }

    fn set_next(&mut self, index: i32, value: i16) {
        let at = self.at(index);
        self.write_i16(at, value);
    }

    fn set_size(&mut self, index: i32, value: i16) {
        let at = self.at(index) + 2;
        self.write_i16(at, value);
    }

    /// The link of the free run that starts at element `index`.
    pub fn link(&self, index: i32) -> RunLink {
        RunLink {
            next: self.next_of(index),
            size: self.size_of(index),
        }
    }

    /// Copies `length` bytes between elements in whole words, forwards, as
    /// `aligned4_memcpy` does: the length is rounded up to a multiple of four
    /// and an offset that is not a multiple of four is an address error.
    fn copy_words(&mut self, dst: usize, src: usize, length: i32) {
        assert!(
            dst.is_multiple_of(4) && src.is_multiple_of(4),
            "unaligned word copy"
        );
        let (mut dst, mut src, mut length) = (dst, src, length);
        while length > 0 {
            let word = [
                self.elements[src],
                self.elements[src + 1],
                self.elements[src + 2],
                self.elements[src + 3],
            ];
            self.elements[dst..dst + 4].copy_from_slice(&word);
            length -= 4;
            dst += 4;
            src += 4;
        }
    }

    /// Resets the free list to a single run that covers every element but
    /// the head.
    #[doc(alias = "func_800B39E8")]
    pub fn reset_free_list(&mut self) {
        self.set_size(0, 0);
        if self.capacity != 0 {
            self.set_next(0, 1);
            let first = i32::from(self.next_of(0));
            self.set_next(first, 0);
            self.set_size(first, self.capacity.wrapping_sub(1));
        } else {
            self.set_next(0, 0);
        }
    }

    /// Links the free run `[start, start + count)` into the list after the
    /// run `prev` (the head is index 0), merging it with the run that follows
    /// it if they touch, and with `prev` if they touch.
    ///
    /// Cannot be compared on its own in the harness (its `prev` is an
    /// element of the pool, which the specification cannot express), so it
    /// is compared through [`RunPool::free_elements`] and
    /// [`RunPool::compact_handle`], which run it for real.
    #[doc(alias = "func_800B3A40")]
    pub fn insert_free_run(&mut self, prev: i32, start: i32, count: i32) {
        let following = i32::from(self.next_of(prev));
        if following == start.wrapping_add(count) {
            let other = i32::from(self.next_of(prev));
            let other_next = self.next_of(other);
            self.set_next(start, other_next);
            let merged = i32::from(self.size_of(other)).wrapping_add(count);
            self.set_size(start, merged as i16);
        } else {
            let prev_next = self.next_of(prev);
            self.set_next(start, prev_next);
            self.set_size(start, count as i16);
        }
        let other = start.wrapping_sub(i32::from(self.size_of(prev)));
        if self.element_offset(other) == self.element_offset(prev) {
            let merged = i32::from(self.size_of(prev)) + i32::from(self.size_of(start));
            self.set_size(prev, merged as i16);
            let run_next = self.next_of(start);
            self.set_next(prev, run_next);
        } else {
            self.set_next(prev, start as i16);
        }
    }

    /// Returns the elements `[start, start + count)` to the free list: finds
    /// the last free run that begins before the end of the range and inserts
    /// the range after it.
    #[doc(alias = "func_800B3B08")]
    pub fn free_elements(&mut self, start: i32, count: i32) {
        let mut prev = 0;
        if self.next_of(0) != 0 {
            let end_index = start.wrapping_add(count);
            loop {
                if i32::from(self.next_of(prev)) >= end_index {
                    break;
                }
                prev = i32::from(self.next_of(prev));
                if self.next_of(prev) == 0 {
                    break;
                }
            }
        }
        self.insert_free_run(prev, start, count);
    }

    /// Takes the first `count` elements of the free run `run` and makes the
    /// rest a run of its own.
    ///
    /// `link` holds the index of the run (the head's `next`, or the `next` of
    /// the run before it); it is advanced by `count`, and the remainder gets
    /// `run`'s `next` and `size - count` at its new index.
    #[doc(alias = "func_800B3B8C")]
    pub fn split_run(&mut self, run: RunLink, link: &mut i16, count: i32) {
        *link = i32::from(*link).wrapping_add(count) as i16;
        let rest = i32::from(*link);
        self.set_next(rest, run.next);
        self.set_size(rest, i32::from(run.size).wrapping_sub(count) as i16);
    }

    /// Takes the first element of the free run at `*link` and returns its
    /// index. A run of one element is unlinked, a longer one is split.
    #[doc(alias = "func_800B3BDC")]
    pub fn take_first_element(&mut self, link: &mut i16) -> i32 {
        let index = i32::from(*link);
        let run = self.link(index);
        if run.size == 1 {
            *link = run.next;
        } else {
            self.split_run(run, link, 1);
        }
        index
    }

    /// Moves the elements of `handle` down into the free run that ends where
    /// the handle begins, and frees the space they leave behind. Returns
    /// whether it moved them.
    ///
    /// The search skips the last run of the list: the loop ends when a run has
    /// no successor, before that run is tested.
    ///
    /// # Panics
    ///
    /// Where the original dereferences a null pointer: a handle that begins
    /// where the head ends (an empty handle).
    #[doc(alias = "func_800B4134")]
    pub fn compact_handle(&mut self, handle: &mut RunHandle) -> bool {
        let mut prev: Option<i32> = None;
        let mut run = 0;
        while self.next_of(run) != 0 {
            if i32::from(handle.start) == i32::from(self.size_of(run)) + run {
                let prev = prev.expect("null free-list link");
                let run_next = self.next_of(run);
                self.set_next(prev, run_next);
                let run_size = i32::from(self.size_of(run));
                let length = i32::from(handle.count).wrapping_mul(i32::from(self.element_size));
                let (dst, src) = (self.at(run), self.at(i32::from(handle.start)));
                self.copy_words(dst, src, length);
                handle.start = run as i16;
                self.free_elements(i32::from(handle.start) + i32::from(handle.count), run_size);
                return true;
            }
            prev = Some(run);
            run = i32::from(self.next_of(run));
        }
        false
    }

    /// The index of the first element of `handle`, or `None` for an empty
    /// handle.
    #[doc(alias = "func_800B42A0")]
    pub fn first_element(&self, handle: RunHandle) -> Option<i32> {
        (handle.start != 0).then(|| i32::from(handle.start))
    }

    /// The index of the first free run (0 if there is none).
    #[doc(alias = "func_800B4374")]
    pub fn free_head(&self) -> i16 {
        self.next_of(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nodes(n: usize) -> Vec<LinkNode> {
        vec![LinkNode::default(); n]
    }

    #[test]
    fn insert_and_remove_keep_both_directions() {
        let mut links = nodes(3);
        link_insert_after(&mut links, 1, 0);
        link_insert_after(&mut links, 2, 0);
        // 0 -> 2 -> 1
        assert_eq!(links[0].next, Some(2));
        assert_eq!(links[2].prev, Some(0));
        assert_eq!(links[2].next, Some(1));
        assert_eq!(links[1].prev, Some(2));
        assert_eq!(links[1].next, None);
        link_remove(&mut links, 2);
        assert_eq!(links[0].next, Some(1));
        assert_eq!(links[1].prev, Some(0));
        // the removed node keeps its own links
        assert_eq!(links[2].next, Some(1));
        assert_eq!(links[2].prev, Some(0));
    }

    #[test]
    fn remove_at_the_ends() {
        let mut links = nodes(2);
        link_insert_after(&mut links, 1, 0);
        link_remove(&mut links, 1);
        assert_eq!(links[0].next, None);
        link_remove(&mut links, 0);
        assert_eq!(links[0].next, None);
    }

    #[test]
    fn bit_arrays_use_the_low_bit_first() {
        let mut array = [0u8; 4];
        bit_array_set(&mut array, 9, true);
        assert_eq!(array, [0, 2, 0, 0]);
        assert!(bit_array_get(&array, 9));
        assert!(!bit_array_get(&array, 8));
        bit_array_set_bits(&mut array, 4, 0b1011, 4);
        assert_eq!(array[0], 0b1011_0000);
        assert_eq!(bit_array_get_bits(&array, 4, 4), 0b1011);
        // bits 6 and 7 of byte 0 (0, 1) and bits 8 and 9 of byte 1 (0, 1)
        assert_eq!(bit_array_get_bits(&array, 6, 4), 0b1010);
        bit_array_set(&mut array, 9, false);
        assert_eq!(array[1], 0);
    }

    #[test]
    fn bit_field_buffer_counts_the_whole_buffer() {
        let mut buffer = BitFieldBuffer {
            num_bits: 0,
            words: vec![u32::MAX],
        };
        buffer.reinit(7, 2);
        assert_eq!((buffer.num_bits, buffer.words[0]), (7, 0));
        buffer.fill(true);
        assert_eq!(buffer.words[0], 0x7F);
        buffer.set_bit(3, false);
        assert!(!buffer.get_bit(3));
        assert!(buffer.get_bit(4));
        buffer.fill(false);
        assert_eq!(buffer.words[0], 0);
    }

    fn free_list(capacity: usize) -> FreeListPool<u32> {
        let mut pool = FreeListPool {
            slots: vec![FreeListSlot::default(); capacity],
        };
        pool.clear();
        pool
    }

    #[test]
    fn a_cleared_free_list_chains_every_slot() {
        let pool = free_list(4);
        let links: Vec<i16> = pool.slots().iter().map(|s| s.next_free).collect();
        assert_eq!(links, [1, 2, 3, 0]);
        assert_eq!(pool.capacity(), 4);
        assert_eq!(pool.used_count(), 0);
        assert!(!pool.is_element_alive(2));
    }

    #[test]
    fn erase_hands_the_slot_out_first() {
        let mut pool = free_list(4);
        // allocate slots 1 and 2 by hand: the head moves on
        pool.slots[0].next_free = 3;
        assert_eq!(pool.used_count(), 2);
        assert!(pool.is_element_alive(1));
        assert!(pool.is_element_alive(2));
        assert!(!pool.is_element_alive(3));
        pool.erase(1);
        assert_eq!(pool.slots[0].next_free, 1);
        assert_eq!(pool.slots[1].next_free, 3);
        assert!(!pool.is_element_alive(1));
        assert_eq!(pool.used_count(), 1);
        pool.slots[2].value = 7;
        assert_eq!(*pool.at(2), 7);
    }

    fn run_pool(capacity: i16) -> RunPool {
        let mut pool = RunPool {
            element_size: 8,
            capacity,
            elements: vec![0; capacity as usize * 8],
        };
        pool.reset_free_list();
        pool
    }

    #[test]
    fn a_new_run_pool_is_one_free_run() {
        let pool = run_pool(5);
        assert_eq!(pool.free_head(), 1);
        assert_eq!(pool.link(0).size, 0);
        assert_eq!(pool.link(1), RunLink { next: 0, size: 4 });
        assert_eq!(pool.element_offset(3), 24);
    }

    #[test]
    fn taking_and_freeing_merge_the_runs_again() {
        let mut pool = run_pool(5);
        let mut link = pool.free_head();
        assert_eq!(pool.take_first_element(&mut link), 1);
        pool.set_next(0, link);
        assert_eq!(pool.free_head(), 2);
        assert_eq!(pool.link(2), RunLink { next: 0, size: 3 });
        pool.free_elements(1, 1);
        assert_eq!(pool.free_head(), 1);
        assert_eq!(pool.link(1), RunLink { next: 0, size: 4 });
    }

    #[test]
    fn a_handle_moves_down_into_the_run_before_it() {
        let mut pool = run_pool(8);
        // free runs [1, 3) and [5, 8); the handle owns [3, 5)
        pool.set_next(0, 1);
        pool.set_next(1, 5);
        pool.set_size(1, 2);
        pool.set_next(5, 0);
        pool.set_size(5, 3);
        for (i, byte) in pool.elements[24..40].iter_mut().enumerate() {
            *byte = 0x10 + i as u8;
        }
        let mut handle = RunHandle { start: 3, count: 2 };
        assert!(pool.compact_handle(&mut handle));
        assert_eq!(handle, RunHandle { start: 1, count: 2 });
        assert_eq!(pool.elements[8], 0x10);
        assert_eq!(pool.elements[23], 0x1F);
        assert_eq!(pool.free_head(), 3);
        assert_eq!(pool.link(3), RunLink { next: 0, size: 5 });
        // nothing is left to move
        assert!(!pool.compact_handle(&mut handle));
    }

    #[test]
    fn handles_clear_and_resolve() {
        let pool = run_pool(5);
        let mut handle = RunHandle { start: 4, count: 2 };
        assert_eq!(pool.first_element(handle), Some(4));
        handle.clear();
        assert_eq!(handle, RunHandle::default());
        assert_eq!(pool.first_element(handle), None);
    }
}
