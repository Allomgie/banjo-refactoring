## Findings: bt_core::collections (from core1/1E38970.c, core2/1E8D2C0.c, core2/1EB3750.c, core2/freelist.c; core2/vector.c is replaced)

Ported: 40 functions in `crates/bt-core/src/collections.rs`, every item with
its `#[doc(alias)]`: 27 in P3 (the intrusive list, the run pool's 10, the bit
helpers' 8, the free list's 7) and 13 in P3b (the functions that create, grow,
shrink or free their container through the game heap; section "P3b" below).
`mapping/deferred.toml` has no entry for this module any more. `core2/vector.c`
(19 functions) is replaced by `Vec<T>` as a whole: the module doc has the
equivalence table and the specification has no entries for it.

Status: the specification covers 39 of the 40 ported functions with 122 entries
(decomp `dd255b2`, as built locally): 61,522 cases, 0 traps, 0 mismatches (P3:
36 entries, 18,348 cases; P3b: 86 entries, 43,174 cases, of which 45 entries
and 22,563 cases repeat the free list at other element sizes, see the end of
the P3b results). `func_800B3A40` has no
entry of its own (below); it runs for real in four compared functions.
Mapping:

| TU | Status | Why |
|---|---|---|
| `core1/1E38970.c` | `verified` | both functions ported and compared |
| `core2/freelist.c` | `verified` | all 10 functions ported and compared |
| `core2/1E8D2C0.c` | `verified` | all 18 functions ported; 17 compared directly, `func_800B3A40` through its four callers (`func_800B3B08`, `func_800B4134`, `func_800B3CDC`, `func_800B3FD0`) |
| `core2/1EB3750.c` | `in_progress` | the 10 functions of this module are ported and compared; the other 27 functions belong to `bt_game::subsystems::progress` |
| `core2/vector.c` | `ported`, `verification = "manual"` | replaced by the standard library, checked through its callers (below) |

The table that follows is the P3 result; the P3b functions are in their own
section at the end.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `func_80020E40` | `link_insert_after` (after has a next node) | 500 | 0 | 0 |
| `func_80020E40` | `link_insert_after` (after is last) | 500 | 0 | 0 |
| `func_80020E74` | `link_remove` (middle, first, last, alone: 4 entries) | 2,000 | 0 | 0 |
| `freelist_clear` | `FreeListPool::clear` | 500 | 0 | 0 |
| `freelist_at` | `FreeListPool::at` | 503 | 0 | 0 |
| `freelist_capacity` | `FreeListPool::capacity` | 500 | 0 | 0 |
| `freelist_data` | `FreeListPool::slots` | 500 | 0 | 0 |
| `freelist_is_element_alive` | `FreeListPool::is_element_alive` (random chain, fresh chain) | 1,006 | 0 | 0 |
| `freelist_used_count` | `FreeListPool::used_count` (random chain, fresh chain) | 1,000 | 0 | 0 |
| `freelist_erase` | `FreeListPool::erase` (random chain, fresh chain) | 1,004 | 0 | 0 |
| `func_800B39D0` | `RunPool::element_offset` | 503 | 0 | 0 |
| `func_800B39E8` | `RunPool::reset_free_list` (and zero capacity) | 1,000 | 0 | 0 |
| `func_800B3A40` | `RunPool::insert_free_run` | via `func_800B3B08`, `func_800B4134`, `func_800B3CDC`, `func_800B3FD0` | | |
| `func_800B3B08` | `RunPool::free_elements` (random list, packed list) | 1,012 | 0 | 0 |
| `func_800B3B8C` | `RunPool::split_run` | 530 | 0 | 0 |
| `func_800B3BDC` | `RunPool::take_first_element` | 502 | 0 | 0 |
| `func_800B4134` | `RunPool::compact_handle` (random list, packed list) | 1,000 | 0 | 0 |
| `func_800B4290` | `RunHandle::clear` | 503 | 0 | 0 |
| `func_800B42A0` | `RunPool::first_element` | 500 | 0 | 0 |
| `func_800B4374` | `RunPool::free_head` | 500 | 0 | 0 |
| `bitfield_get_bit` | `bit_array_get` | 508 | 0 | 0 |
| `bitfield_get_n_bits` | `bit_array_get_bits` | 530 | 0 | 0 |
| `bitfield_set_bit` | `bit_array_set` | 548 | 0 | 0 |
| `bitfield_set_n_bits` | `bit_array_set_bits` | 650 | 0 | 0 |
| `func_800DAA8C` | `BitFieldBuffer::reinit` | 516 | 0 | 0 |
| `func_800DAAF8` | `BitFieldBuffer::set_bit` | 524 | 0 | 0 |
| `func_800DAB54` | `BitFieldBuffer::get_bit` | 504 | 0 | 0 |
| `func_800DAB8C` | `BitFieldBuffer::fill` | 505 | 0 | 0 |

No function traps in the ranges used (the traps column is the float trap of
the runner; there is no float arithmetic here). There are no integer divisions
except the constant `/ 8` of the bit helpers, so IDO's `break 7` never
appears.

### Mutation check

The oracle test has teeth: 45 deliberate changes of the port (script
`claude-workspace/p3/agent/mutate.py`; each applied alone, the test run, the
file restored and its hash checked) were each caught by the function they
change, except two that are equivalent in the specified ranges:

- a dropped store or an off-by-one in each of the list, the bit helpers, the
  bit-field buffer, the free list and the run pool: the dropped back-link of
  the insertion, a wrong link in the removal, a mask or shift width, a
  clearing by XOR, a shift by `i & 15`, a signed compare (`bit > 0`, caught
  only by the high bit of `set_bits`), the fill running one bit too far, the
  reset clearing one word fewer, the used count starting at 0, an alive test
  with `<=`, the order of the two stores of the erase, a missing end of chain
  after the clear, `capacity - 1`, an offset of `+4` in the element address
  (caught by 11 entries), the size of the first free run after the reset, the
  merge test of the free run with the next one (`>=`), with the one before
  (`start` for `start - size`), the merged size, the link that `prev` gets,
  `>` for `>=` in the search for `prev`, the remainder of a split (size and
  next), the unlink of a run of one element, and in the compaction the
  adjacency test, the unlink, the length of the copy, the new start, the size
  of the freed range, and the last-run quirk (a compaction that also looks at
  the last run is caught by the packed entry only).
- **Not caught, equivalent:** `free_elements` without its `next != 0` guard
  (with an empty list the loop reaches the same `prev` for every range with
  `start + count > 0`, which is all the callers pass) and `take_first_element`
  with `size <= 1` for `size == 1` (differs only for a free run of size 0 or
  below, which a pool never holds; the specification draws sizes 1 to 3).
- One mutation was **not** caught at first and led to a change of the
  specification: dropping the store of the head's size in `reset_free_list`.
  The layout kept the head's size at 0, which is what a pool has, so the store
  could not show. The reset is now compared on a layout with a random head
  size (`RunPoolDirty`, `RunPoolNoCapacity`), and the mutation is caught, as is
  the missing store of the first run's link.

The boundary cases of the run pool (a freed range that touches the next run,
the one before, both) need the packed list: with the random list alone the
touching cases are rare, and the packed entries (a fixed list 0 -> 2 -> 5 -> 9)
make them common.

### Choices to check in the review

- **The three container models.** The list is a slice of `LinkNode` with
  index links; the free list is `FreeListPool<T>` (typed, link beside the
  payload); the run pool is `RunPool` with `Vec<u8>` storage (links written
  into the elements as the original does). The free list is typed because its
  ten users will want typed elements and the link overlay is harmless there;
  the run pool is bytes because it moves runs with a word copy and its free
  runs live inside the elements, so a typed pool would need the same bytes
  underneath. If the author prefers one model for both, the free list can be
  turned into bytes without touching the specification. A typed layer for the
  run pool's users (`func_800B3CDC` returns an element to be filled in) is a
  later step.
- **Names (R-5.1), all mine:** `LinkNode`, `link_insert_after`, `link_remove`,
  `FreeListPool`, `FreeListSlot`, `RunPool`, `RunLink`, `RunHandle`,
  `element_offset`, `reset_free_list`, `insert_free_run`, `free_elements`,
  `split_run`, `take_first_element`, `compact_handle`, `first_element`,
  `free_head`, `BitFieldBuffer::{reinit, set_bit, get_bit, fill}`,
  `bit_array_{get, get_bits, set, set_bits}`. `compact_handle` is the least
  certain: the function moves a handle down into the free run before it (the
  caller, `func_80800D40_gcboundDll`, calls it in a loop until nothing moves,
  then shrinks the pool tail), so it compacts the pool.
- **`func_800B3A40` without an entry (a stop under guide §10).** Its `prev`
  argument is a link inside the pool, which the specification cannot give
  (a pointer input is a separate object, and a pointer field refers to
  another object, never to an offset inside its own). With a separate object
  the test `other == prev` (is the free run before the new one adjacent) could
  never be true, so half of the function would not be compared. It is
  compared as part of `func_800B3B08` and `func_800B4134`, which build `prev`
  inside the pool and run it for real on the original side (`callees = "tu"`).
  The packed-list entries make the adjacent cases frequent (the mutation
  `insert_merge_prev` is caught). If the author wants a stand-alone entry,
  the runner needs a way to say "pointer into object k at offset o".
- **`split_run` and `take_first_element` take their pointers apart.** The
  original gets `run` (the free run's link) and `link` (the halfword that holds
  its index) as pointers, in the callers both inside the pool. The port takes
  a copy of the link and a `&mut i16`, and the specification gives them as
  separate arrays. That is the same behaviour as long as the stores to
  `*link` and to the new run do not overlap the old run's link, which holds
  for every real call (the new run is at least one element further on, and
  `link` is the `next` field of an earlier link).
- **Ranges.** Kept to what the callers pass: pools of 11 elements of 12 bytes
  (callers create pools of 10 elements of 0xC, 0x14 or 0x18 bytes), indices in
  the pool, handle ranges small enough for a compaction to stay inside the
  object, a free list of 8 slots of 6 bytes. Chains only go forward (run
  pool) or backward (free list), so they end. The bit helpers use a 10-byte
  array, starts below 32 and lengths up to 36, in order to compare the shift
  by the loop counter beyond 32 (the callers pass at most 32). The `set`
  argument of the bit setters is drawn from a wide set of values (the
  originals test it for non-zero; the callers pass 0 or 1).
- **Verification kind `snapshot`** is confirmed for the four TUs (R-6.5):
  every function reads or writes the defined contents of a list, a pool or a
  buffer; none is a pure function of its arguments in the sense of "no state"
  (the pointers matter), and none needs traces. The bit helpers on byte arrays
  would pass as `pure` by themselves, but their TU holds global state
  (`D_8011B990`, `D_8012C770`, ...), so the kind stays per TU.
  `callees = "tu"` is confirmed: the functions call only each other; the one
  outside callee, `aligned4_memcpy` (core1/memory.c, a leaf that copies words),
  runs for real through `allow` on `func_800B4134`. No stubs.
  `verification_source = "auto"` is removed from the four entries.
- **`core2/vector.c`: `ported`, `verification = "manual"`,
  `verification_source` removed.** The reason: the file is replaced by the
  standard library (`Vec<T>`) as a whole by the author's decision, so there is
  no Rust function to run against the original. What can be checked is its
  callers: when the 16 TUs that use it are ported, their tests exercise
  `Vec` operations in place of the original's, and the equivalence table in
  the module doc names the operation that replaces each function. The table
  covers the growth by 5 elements, element pointers becoming indices or
  references, the five handle-id variants that exist for the defragmenting
  heap, `remove` against `swap_remove` for the erase pair, and
  `func_800B2C1C` (no caller, use after reallocation).
- **`mapping/types.toml`** (R-5.4): a section "bt_core::collections (ported,
  P3)" with seven entries: `LinkNode`, `FreeListSlot`, `FreeListPool`,
  `RunPool`, `RunLink`, `RunHandle` and `BitFieldBuffer`. The earlier entries
  `FreeListSlot` and `FreeListPool` (agent pass S3b, "size unknown", with the
  note that the freelist may not need a Rust type) had the same names and
  origins as the new ones; names and origins must be unique, so I replaced
  them in place by the curated ones. `GrowableArray` (the vector) stays: it
  has no Rust type. `types_classify.py` was run; `mapping/types_local.toml`
  changed by 22 lines; `--check` passes.
- **`docs/TU_MAP.md`** was out of date (it had been before this port: the P2
  verification columns were missing too) and is regenerated by
  `tools/gen_tu_map.py`, so it also shows my status and kind changes.

### Findings

- **[G, latent]** `func_800B4134`: the search loop `while (*run)` tests the end
  of a free run against the handle only when that run has a successor, so the
  last free run of the list is never used for a compaction. If the last run
  ends exactly where the handle begins (a pool whose later elements are all
  in use), the handle is not moved. The effect is a missed compaction, no
  corruption. Reachable whenever the last run in the list lies directly in
  front of a handle (unknown how often). The port keeps the quirk; the packed
  entry draws a start of 10, the end of the last run, and compares that it
  does not move.
- **[G, latent]** `func_800B4134`: a handle that starts where the head link
  ends (start 0, the empty handle, with the head's size 0) matches in the
  first iteration, when the previous link is still a null pointer, and the
  original stores through it (a TLB exception). The caller
  (`func_80800D40_gcboundDll`) passes the run of a found record, which is
  not empty by construction (not checked). The port panics.
- **[G, latent]** `freelist_erase` does not check that the slot is in use. An
  index that is erased twice puts the slot in the chain twice and closes a
  cycle (`slot -> head's old next -> ... -> slot`); `freelist_is_element_alive`
  and `freelist_used_count` then never end. The callers erase indices they got
  from the allocation (not checked for double erases). The port loops the same
  way. The specification keeps the chains finite; `erase` itself is compared
  on chains where the slot is already free.
- **[G, latent]** All index arguments are unchecked: `freelist_at`,
  `freelist_erase`, and the run-pool functions take `s32`/`s16` indices and
  compute `base + index * element_size`. An index past the capacity reads or
  writes the next heap block. The port panics (slice index). The specification
  keeps every index inside the object.
- **[G, latent]** `bitfield_get_bit` and the other byte-array helpers divide a
  signed index by 8, so a negative index from -1 to -7 reads byte 0 (bit 7
  down to bit 1) instead of failing; the port does the same
  (`index / 8` truncates), and panics for -8 and below where the original
  reads before the array. The flag API subtracts the block's base from the
  flag number, so a flag number below its block base would show this
  (not checked). Lengths above 32 in `bitfield_get_n_bits` /
  `bitfield_set_n_bits` shift modulo 32 (`sllv`); the port uses
  `wrapping_shl` for the same, and the specification compares lengths up to 36.
- **[G, latent]** `func_800B39E8` links element 1 as the first free run
  whenever the capacity is not 0, even when the capacity is 1 (a pool created
  for 0 elements), which writes past the block. The only caller creates pools
  for 10 elements.
- **[G, latent]** `aligned4_memcpy` (core1/memory.c) copies whole words and
  rounds its length up, and requires 4-byte alignment. The run pool relies on
  element sizes that are multiples of four (the three callers pass 0xC, 0x14
  and 0x18). The port panics on an unaligned offset where the console takes an
  address error, and rounds the length up like the original.
- **[D]** `func_800B3A40` is typed `(OSMesgQueue *pool, struct OSIoMesgHdr
  *prev, ...)` by the decompiler; the first is the pool, the second a free run
  link `{next, size}`. `func_800B3BDC` takes the pool as `s32`, `func_800B42A0`
  as `void *`, `func_800B4134` as a pointer to the pool pointer (the callers
  pass the address of a field that holds it).
- **[D]** `func_800B4290` is declared `s32` and has no `return`; both callers
  ignore the value. The port returns nothing and the specification does not
  compare `v0`. `func_800B4374` has no declared type (K&R `int`) and returns
  `pool[2]`, the free list head; the specification compares the sign-extended
  word.
- **[D]** `func_800DAA8C(bitfield, num_bits, length)`: the mapping note says it
  "overwrites num_bits and clears length-1 words (looks buggy)". It is not
  buggy: `length` is the size of the whole buffer in 32-bit words, including
  the word of the count (the only caller passes 2 for 7 bits: the count plus
  one word of bits, `D_8012B020`). The note in `core2/1EB3750.c` should be
  corrected.
- **[D]** `vector_new` and `func_800DAA34` have no `return` statement; their
  callers use the pointer that is left in `$v0` (`func_800DAA34` is compared in P3b: the pointer it returns is the block).
- **[D]** `LocalHeap` (`func_800B3CDC` etc.) is `{element_size, capacity,
  free_head}` with `free_head` at byte 4. Byte 4 is also the first halfword of
  element 0, the head link; the head link's size (byte 6) is always 0. The
  header is therefore 4 bytes, not 6, and the mapping text "one heap block
  {s16 element_size, s16 capacity, s16 free_head}" describes element 0's first
  halfword as part of the header.
- **[done]** Runner: an address one past the end of an object used to be read as "end of the previous object", which broke every list case. Fixed in runner commit 582e1c3; the link layouts are 8-byte nodes again.
- **[done]** The `rust_notes` of the three TUs said "replaced by std"; they now say
  the types are ported as owned containers with the original's index and
  handle semantics (R-4.10: the next slot a request gets is observable; the
  audio engine needs the list as it is, ARCHITECTURE §4.7), and the
  `func_800DAA8C` note is corrected.
- **[Q] Functions without a caller** (search of the decomp at `dd255b2`,
  source, headers and assembly): `freelist_data`. Ported and verified, with "No
  caller in the game" in its doc comment (guide §6.6). The vector functions
  `vector_pop_back_n`, `vector_assign` and `func_800B2C1C` have none either;
  they are part of the replaced `vector.c` and are mentioned in the table.
- **[A]** Nothing outside the 27 functions reads the free-list link bytes of a
  used slot, or the payload bytes of a free one. The adapter lays the link
  over the first two bytes of every slot, and compares every byte of the
  object, so a function that wrote anywhere else would show; but an unported
  user that reads a freed element's first two bytes would see the old payload
  in Rust and the link in the original. Check when the users of the free list
  are ported (the ten TUs in the mapping).
- **[A]** The run pool's users never put a pool on a non-multiple-of-4 element
  size (see above) and always create it for 10 elements; the specification
  fixes both.
- **[E]** The list takes a slice and indices; the order of its four stores
  (and of the two stores of the removal) is the original's, so aliased nodes
  (a node inserted after itself, a removed node that is its own neighbour)
  behave alike. The specification uses distinct nodes, because it can only
  build separate objects.
- **[E]** `bitfield_set_bit` and `func_800DAAF8` take `set: bool`; the
  originals test the argument for non-zero, which the adapter reproduces with
  `set != 0` and the specification draws from a wide set of values. The
  clearing in `func_800DAAF8` subtracts the masked bit ("matching") where the
  port uses `&= !mask`: the same word.
- **[E]** `freelist_capacity` returns `i16` (the original's `s16`); the
  specification compares it as a sign-extended word. `freelist_clear` writes
  `i as i16` into the links as the original's s16 store does.
- **[E]** The pointers into the pool that the original returns
  (`func_800B39D0`, `func_800B3BDC`, `func_800B42A0`, `freelist_at`,
  `freelist_data`) become offsets or indices: `element_offset` returns the
  byte offset `index * element_size` (wrapping like the pointer arithmetic),
  `take_first_element` the element index, `first_element` an `Option` index.
  The adapter turns them back into "object k at offset o" and the oracle
  compares that.

### Where the findings went (revision)

- G findings: `docs/DEVIATIONS.md` §1 (eight rows for this port, and the rows
  of the scalar and controller ports).
- D findings: `docs/DECOMP_NOTES.md` (five rows for this port, and those of
  the scalar and controller ports).
- Q items about the TUs: `open_questions` of `core2/freelist.c` and
  `core2/1E8D2C0.c` in `mapping/core.toml`.

## P3b: the functions that use the game heap

Thirteen functions that the P3 port left out because they allocate through
`heap_alloc`, `heap_realloc` and `heap_free`. The runner serves these since
infrastructure step I11; the specification names them in its `[heap]` table.

### What was ported

| Original | Rust | What it does |
|---|---|---|
| `freelist_new` | `FreeListPool::<T>::new(capacity)` | `capacity + 1` slots, all free; the element size is `size_of::<T>()` |
| `freelist_next` | `FreeListPool::take_slot` | the slot at the head of the chain, and its index; with an empty chain the pool first grows by `FREE_LIST_GROWTH` (10) slots chained in front, so the first new slot comes out (R-4.10) |
| `freelist_free` | `FreeListPool::free(self)` | drops the pool |
| `func_800B42FC` | `RunPool::new(element_size, count)` | `count + 1` elements, the free list reset |
| `func_800B42DC` | `RunPool::free(self)` | drops the pool |
| `func_800B3C40` | `RunPool::grow(prev, count)` | adds `count` elements, links them as a free run behind element `prev`, returns `prev` (the link the caller carries on with) |
| `func_800B3CDC` | `RunPool::push_element(&mut handle)` | appends an element to a run: the first free element for an empty handle, in place if a free run follows the run, else the run moves into the first free run that fits it and one more; grows by `RUN_POOL_GROWTH` (10) with no free run, by length + `RUN_POOL_GROWTH_MARGIN` (5) with none that fits |
| `func_800B3EDC` | `RunPool::shrink_tail(amount)` | gives back `amount` (0: all) of the last free run if it ends at the capacity; returns the cut-off elements |
| `func_800B4354` | `RunPool::release_tail()` | `shrink_tail(0)` |
| `func_800B3FD0` | `RunPool::remove_element(&mut handle, index)` | removes an element of a run (moves the handle up when a free run ends where it begins), frees the last, then shrinks by `RUN_POOL_SHRINK_STEP` (10) |
| `func_800B422C` | `RunPool::free_handle(&mut handle)` | frees a run, shrinks by 10, clears the handle |
| `func_800DAA34` | `BitFieldBuffer::new(num_bits)` | `(num_bits + 31) >> 5` zero words and the count |
| `func_800DAA6C` | `BitFieldBuffer::free(self)` | drops the buffer |

The growth steps are named constants (R-4.11). Allocation is ownership: the
`new` functions return the container, growth and shrinking resize its `Vec`,
and the `free` methods take `self`.

### Results

| Original | Rust | Entries | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|---:|
| `freelist_new` | `FreeListPool::new` | 1 | 505 | 0 | 0 |
| `freelist_next` | `FreeListPool::take_slot` (random chain, fresh chain, growth) | 3 | 1,503 | 0 | 0 |
| `freelist_free` | `FreeListPool::free` | 1 | 500 | 0 | 0 |
| `func_800B42FC` | `RunPool::new` | 1 | 520 | 0 | 0 |
| `func_800B42DC` | `RunPool::free` | 1 | 500 | 0 | 0 |
| `func_800B3C40` | `RunPool::grow` | 1 | 506 | 0 | 0 |
| `func_800B3CDC` | `RunPool::push_element` (full pool, two stretches of a used pool, two of a tail pool, pools of 10 and 20 elements) | 7 | 3,500 | 0 | 0 |
| `func_800B3EDC` | `RunPool::shrink_tail` (tail run, all free, 20 elements, full, packed, random) | 6 | 3,048 | 0 | 0 |
| `func_800B4354` | `RunPool::release_tail` (tail run, all free, packed, random) | 4 | 2,000 | 0 | 0 |
| `func_800B3FD0` | `RunPool::remove_element` (seven pool and handle shapes) | 7 | 3,521 | 0 | 0 |
| `func_800B422C` | `RunPool::free_handle` (seven pool and handle shapes) | 7 | 3,500 | 0 | 0 |
| `func_800DAA34` | `BitFieldBuffer::new` | 1 | 508 | 0 | 0 |
| `func_800DAA6C` | `BitFieldBuffer::free` | 1 | 500 | 0 | 0 |

**Free list at other element sizes (revision).** The callers use elements of
8 to 0x70 bytes, so every function of the free list (`clear`, `at`, `capacity`,
`slots`, `is_element_alive`, `used_count`, `erase` with their fresh-chain
entries, and `new`, `take_slot` with growth, `free`) is also compared with
8, 0x18 and 0x50-byte elements: 15 entries per size, 45 entries, 22,563
cases, 0 mismatches. The adapter is generic over the payload size
(`Payload<const N: usize>`, chosen from the element size in the block header);
the layouts are those of the 6-byte list with the stride changed. The 6-byte
entries are unchanged.

No function traps and no real divergence turned up: every comparison (return
value, objects, new blocks, frees in order) matched the first time. What that
is worth is shown by the mutation check below, not by the first green run.

### How the heap is compared

- The adapter uses the full `Call`. A new block is `call.alloc` of the bytes
  the original's block has at the end (header and elements, in the original's
  layout); a free is `call.free` of the block's reference; a reallocation is
  the alloc of the new block, then the free of the old one, with the holder of
  the pool pointer set to the new block (the pool is reached through a
  `PoolRef` or `ListRef` object, as the callers hold it in a global or a
  struct).
- **Growth** leaves the old block as it was (the original reallocates before
  it writes) and the new block is the Rust pool.
- **Shrinking** changes the old block before the reallocation (the link that
  ends the list, the smaller size, and for a removal everything it did before
  the shrinking, including the header of a merged free run that lies in the
  part that is cut off). The old block is therefore the Rust pool plus the
  elements the port cut off. For that the shrinking functions return the cut-off
  bytes (`shrink_tail`, `release_tail`, `remove_element`, `free_handle`); callers
  ignore them. Without them the old block could not be rebuilt. The case that
  needs it is a removal that frees the last used element of a pool: the merged
  free run's header is written into the part that is then cut off.
- The specification builds the pools on purpose. With the random forward list
  of the P3 entries a push or a removal would write past the object (the sizes
  it draws do not have to fit between the links) and the branches would be rare.
  The new pool layouts have fixed free lists (a full pool, a used one, a tail
  pool whose last run ends at the end, a pool with one used element, a pool of
  20 elements, a pool that is all free), and the handles lie in stretches of
  used elements of their pool, so that pool and handle agree and every list
  stays finite.
- Uninitialised memory: a block of the served heap is zero, so every byte a
  function does not write is zero in the oracle and in the port (the payload of
  free-list slots, the elements of a new run pool, the words of a bit-field
  buffer, the tail a growth adds). The game has stale bytes there; no caller
  reads them before it writes them (the allocation hands out a slot or an
  element to be filled in). The port invents nothing: `Default` payloads and
  zeros.

### Mutation check (P3b)

51 deliberate changes (script `claude-workspace/p3b/agent/mutate.py`): 46 of
the new port code and 5 of the adapter. Each was applied alone, only the
original it should show in was run (a second run of the whole specification for
survivors was not needed), and both files were restored and their hashes
checked. 49 were caught by the entries they belong to; 2 survive and are
equivalent:

- **Caught:** the growth step of the free list (9 for 10), no growth, the
  growth loop in the wrong order, the head link left at 0 after a take, a
  creation with one slot too many or no clear; the run pool's capacity at
  creation, both growth constants, the link or size of the new tail run, the
  size of the resized storage; in the push: the first growth dropped, the
  adjacency test (`+ 1`), the fit test (`>` for `>=`), the length needed, the
  index of the previous run, the start of the handle, the source of the
  copy, the free of the old place, the count, and the write-back of a link
  after a take or a split; in the shrinking: `>` for `>=`, the tail test, the
  all-or-part test, the new size, the new capacity, the unlink of the last run,
  and the return of the cut-off bytes (caught by the adapter's own length
  check, which panics, not by a mismatch); for the whole tail `release` with
  amount 1; in the removal: the shrink step, the merge test, the merge for
  index 1 too, the move of the start, the length of the move, the source of the
  copy, the freed element, the clearing of the emptied handle; in the release of
  a handle: the clear, the empty guard, the count; in the bit-field buffer: the
  word count and the stored count; in the adapter: the free of the old block
  dropped, the free before the alloc (the order is compared), the old block of a
  shrinking not rebuilt, the free of `freelist_free` dropped, the holder not
  moved to the new block.
- **Not caught, equivalent (2):**
  - `RunPool::grow` without the store of 0 into the new tail run's `next`: the
    served heap is zero, so a store of 0 into a new block cannot be told from no
    store (the blind spot below). The same store matters in the game, where the
    block has stale bytes.
  - `remove_element` without its `next_of(0) != 0` guard: with an empty free
    list the search loop ends at once in both versions (the head's size is 0,
    handles start at 1 or more), so the guard is redundant.

The mutations that need the heap records to work were the point of the adapter
ones: a missing free, a free in the wrong place in the order and a holder that
is not updated are all caught, so the heap comparison is live.

### Choices to check in the review

- **Names (R-5.1), all mine:** `FreeListPool::{new, take_slot, free}` (`take_slot`
  and not `next`, which clippy reads as an iterator method),
  `RunPool::{new, free, grow, push_element, shrink_tail, release_tail,
  remove_element, free_handle}`, `BitFieldBuffer::{new, free}`, and the
  constants `FREE_LIST_GROWTH`, `RUN_POOL_GROWTH`, `RUN_POOL_GROWTH_MARGIN`,
  `RUN_POOL_SHRINK_STEP`. `push_element` is the least certain: the function
  appends one element to the handle's run, and it is the only one that hands an
  element out for the caller to fill in.
- **`take_slot` returns `(index, &mut T)`**: the original returns the pointer
  to the slot and the index through `index_out`. There is no `at_mut`; the
  users will need one when they are ported (`freelist_at` hands out the
  pointer for reading and writing).
- **The `free` methods take `self`** and only drop it. A function that does
  nothing is the port of `freelist_free`, `func_800B42DC` and `func_800DAA6C`; it
  keeps an entry point for the oracle (guide §6.8), and the oracle checks the
  free as a heap record.
- **The shrinking functions return the cut-off bytes** (above). The alternative
  is to rebuild the old block in the adapter from the pre-call bytes, which is
  wrong whenever the removal writes into the part that is cut off.
- **`RunPool::grow` returns its `prev`**, the link the original's caller
  carries on with (`s16 *`); in the port the link is the element whose `next`
  it is.
- **Links inside the pool are element indices, written back.** `push_element`
  calls `take_first_element` and `split_run`, which take a `&mut i16`, on a copy
  of the link and writes it back (`take_first_at`, `split_at`). The original
  stores the link before it writes the remainder of the split; the copy stores
  it after. The two writes go to different elements (the link's element lies
  before the run, the remainder behind it, because free runs only link
  forward), so the result is the same; the same argument as for the separate
  `link` in P3.
- **Element size of the free list.** The element size of the original is
  `size_of::<T>()` in the port. The adapter builds the Rust pool with a payload
  of 6, 8, 0x18 or 0x50 bytes by the element size of the block and compares
  all free-list functions at each (the callers use 8 to 0x70; sizes above
  0x50 are not built).
- **Ranges** follow the callers: pools of 10 elements of 0xC (also 4 to 24 for
  the creation), `freelist_new` capacities 0 to 40 (the callers pass 0 to 0x20),
  handles of 1 to 5 elements.

### Findings (P3b)

- **[G, unknown]** `func_800B3C40` (via `func_800B3CDC`): growing the pool does
  not merge the new tail run with a last free run that ends at the old
  capacity, so two adjacent free runs stay. A later search for a long enough
  run does not see their sum and may grow again; `func_800B3EDC` gives back
  only the new part. Reproduced; the oracle compares a growth behind a last run
  that touches the end (the used pool, grow after the run at 9). Reachability not
  measured.
- **[G, latent]** `freelist_new`, `func_800B42FC`, `func_800DAA34`: the size
  arguments are not checked; a negative capacity, a count of 0 or below, or a
  negative bit count gives a block too small for what the function writes first
  (for `func_800B42FC` this is the earlier `func_800B39E8` finding). The callers
  pass constants. The port panics.
- **[G, latent]** `freelist_next`: the capacity and the links are `s16`; past
  32,767 slots they wrap. The users create lists of 1 to 33 slots and grow by 10.
  The port truncates `capacity()` and the links alike, but the growth loop
  starts at the length of the `Vec`.
- **[D]** `func_800B42FC` passes a second, dead argument to `heap_alloc`.
- **[D]** `func_800B3C40` is typed to return a `BlockLink *`; it returns the
  address of the `next` halfword of element `prev`, which `func_800B3CDC` carries
  on as its `link`. `func_800B3CDC`, `func_800B3EDC` and `func_800B3C40` keep
  `s16 *` pointers into the pool block.
- **[D]** `core2/1EC2FD0.c` passes `func_800B3CDC` and `func_800B3FD0` a
  dead extra argument (the pointer the handle is derived from).
- **[D, confirmed]** `func_800DAA34` has no `return`; the pointer left in `$v0`
  is the block (the oracle compares the returned pointer with the new block
  in 508 cases).
- **[Q]** `func_800B3CDC` grows the pool twice in one call when a run of 10 or
  more elements has to move and no free run fits. The oracle shows one new block
  per growth through `Call::alloc`; the block of the first growth would be a third
  block that the Rust pool does not hold, so the adapter refuses runs of 10 and
  more and the specification keeps runs to 1 to 5. The longest run the game
  builds is unknown (the callers are `core2/1EC2FD0.c` and `gc/boundDll`); if a
  run of 10 can occur, the port is still right (the `Vec` just grows twice) but
  not compared.
- **[Q]** The run pool's users and the free list's users will need typed
  elements: `push_element` and `take_slot` hand out an element to fill in. The
  typed layer comes with the users (as in P3).
- **[A]** The served heap is zero, so a store of 0 into a new block cannot be
  told from no store (the tail run's `next` in `func_800B3C40`, the end of the
  chain in `freelist_new`; the second is covered by the `clear` entries on random
  memory). Unwritten bytes of a new block are zero here and stale in the game;
  nothing reads them before it writes them (the callers fill a handed-out slot or
  element in). Check when the ten free-list users and the run pool's two users
  are ported.
- **[E]** The game heap becomes ownership (module doc): `new` returns the
  container, growth and shrinking resize the `Vec`, `free` drops. A
  reallocation that moves the block in the original is the same value in the
  port; the oracle sees the move as the alloc of the new block and the free of
  the old.
- **[E]** The pointer the original returns into a pool (`func_800B3CDC`,
  `func_800B3C40`, `freelist_next`, `func_800B42FC`, `func_800DAA34`) becomes an
  index or the container itself; the adapter turns it back into "object k at
  offset o" for the block the pool lives in after the call.
- **[Q] Functions without a caller** (search of `src` and `include` of the
  decomp at `dd255b2`): `func_800DAA34` and `func_800DAA6C`. The game's one
  bit-field buffer is the static buffer of two words in `core2/1EA78C0.c`, so
  nothing allocates or frees one. Both are ported and compared, with "No caller
  in the game" in their doc comments (guide §6.6). The other eleven have
  callers: `func_800B3C40`, `func_800B3EDC` inside their TU (`func_800B3CDC`,
  `func_800B3FD0`, `func_800B422C`), the rest from `core2/1EC2FD0.c`,
  `gc/boundDll` and the ten users of the free list.

### Where the P3b findings went

- G findings: `docs/DEVIATIONS.md` §1 (three rows).
- D findings: `docs/DECOMP_NOTES.md` (three rows, and the `func_800DAA34` row
  extended).
- Q items: `open_questions` of `core2/freelist.c` and `core2/1E8D2C0.c` in
  `mapping/core.toml` (and the one for `core2/1EB3750.c`: the two functions without a caller).
- Mapping: `core2/freelist.c` and `core2/1E8D2C0.c` are `verified`;
  `core2/1EB3750.c` stays `in_progress` (27 other functions). The three entries of
  `mapping/deferred.toml` are removed. The `fields_note` of two catalogue
  entries (`FreeListPool`, `BitFieldBuffer`) said the functions were deferred; they
  now name the Rust functions. No type was added.
