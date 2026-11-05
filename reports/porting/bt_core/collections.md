## Findings: bt_core::collections (from core1/1E38970.c, core2/1E8D2C0.c, core2/1EB3750.c, core2/freelist.c; core2/vector.c is replaced)

Ported: 27 functions in `crates/bt-core/src/collections.rs`, every item with
its `#[doc(alias)]`: the intrusive list (`link_insert_after`, `link_remove`),
the run pool (`RunPool`, `RunHandle`, 10 functions), the bit helpers
(`bit_array_*`, `BitFieldBuffer`, 8 functions) and the free list
(`FreeListPool`, 7 functions). 13 functions that allocate, grow, shrink or
free through the game heap are deferred to I11 (`mapping/deferred.toml`, three
entries, unchanged). `core2/vector.c` (19 functions) is replaced by `Vec<T>`
as a whole: the module doc has the equivalence table and the specification has
no entries for it.

Status: the specification covers 26 of the 27 ported functions with 36 entries
(decomp `dd255b2`, as built locally): 18,348 cases, 0 traps, 0 mismatches.
`func_800B3A40` has no entry of its own (below); it runs for real in two
compared functions. Mapping:

| TU | Status | Why |
|---|---|---|
| `core1/1E38970.c` | `verified` | both functions ported and compared |
| `core2/freelist.c` | `in_progress` | 3 functions deferred (I11) |
| `core2/1E8D2C0.c` | `in_progress` | 8 functions deferred (I11) |
| `core2/1EB3750.c` | `in_progress` | 2 functions deferred (I11); the other 27 functions belong to `bt_game::subsystems::progress` |
| `core2/vector.c` | `ported`, `verification = "manual"` | replaced by the standard library, checked through its callers (below) |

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
| `func_800B3A40` | `RunPool::insert_free_run` | via `func_800B3B08`, `func_800B4134` | | |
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
  callers use the pointer that is left in `$v0` (`func_800DAA34` is deferred).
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
