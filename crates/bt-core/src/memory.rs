//! Memory management of the original: the heap, its handle table, the
//! defragmentation and the out-of-memory path. All of it is replaced by Rust
//! ownership (decision D-20 and ARCHITECTURE §5), as `core2/vector.c` was
//! replaced by `Vec<T>` (see [`crate::collections`]).
//! What stays as code is what the game can read: the answers of the heap's
//! queries, which are fixed here.
//!
//! # What is ported
//!
//! Nothing is ported function by function, and there is no oracle test for
//! this module: the original is a block allocator over a 2.9 MB region of
//! RDRAM, and the port has no such region. The module holds
//!
//! - the size of the original heap ([`MAIN_HEAP_SIZE`]), and
//! - the two answers of the heap's queries that game code reads:
//!   [`heap_bytes_free`] and [`largest_free_block`] (fixed answers, see
//!   below).
//!
//! The 67 functions of the translation units that belong here are all
//! accounted for in the tables below. The callers of the
//! allocator are verified with the runner's served heap (I11), which gives a
//! caller the same block layout on both sides, so the allocator is not needed
//! to verify them.
//!
//! # Equivalence decisions
//!
//! - **Ownership.** A caller of `heap_alloc` holds a `Box` or a `Vec`, one of
//!   `heap_realloc` a `Vec` that it resizes, and one of `heap_free` drops the
//!   value (`heap_free(NULL)` does nothing in the original, as dropping a
//!   `None` does nothing here). A request of size 0 gives a valid block in the
//!   original and an empty `Vec` here.
//! - **Allocation size.** `heap_get_allocation_size` returns the size that
//!   was asked for, not the rounded size of the block: the block header
//!   keeps the slack (`allocation_overhead`), which `heap_alloc_sided` and
//!   the resize set to the block size minus the request minus the header. It
//!   is `Vec::len` (in bytes for a byte buffer; callers that keep an element
//!   count use that count).
//! - **Movable handles.** The table of 249 handles (`func_8001B668` and its
//!   siblings) exists so that the defragmenter can move the block behind a
//!   handle and fix up the pointers of its owner. A Rust value does not move
//!   behind a reference, so a handle becomes the owned value itself (or an
//!   index into the owner's `Vec`), and the type-specific fix-ups (types 1, 3
//!   and 5) are not needed. Storing handles in actors as `s16` is a decision
//!   of the actor port, not of this module.
//! - **Defragmentation is dropped** (ARCHITECTURE §5), with the incremental
//!   handle pass, the pinned block of `heap_realloc`, the byte budget and the
//!   tidy thread. `x = defrag(x)` at a call site is deleted; so are the
//!   `*_defrag` functions of the other TUs.
//! - **`do_tidy` and the map-load pass.** `func_800A7FD4` (`do_tidy`) and
//!   `func_800A71E0` (the 15-pass compaction after a map load) only call
//!   defragmentation, with one exception that the module of their TU must
//!   keep: `func_800A71E0` starts with `func_800D58CC()`, which releases the
//!   assets whose release was deferred (`core2/1EAED30.c`; it is also called
//!   from `core2/1E99980.c` and from `core2/1E80A70.c` itself). That call is
//!   not a defragmentation. Every other callee of `do_tidy` was checked to be
//!   a defragmentation, a pointer re-store after one, or empty
//!   [A: read one by one in the decomp, except `func_80017840`, which is
//!   assembly and was not read].
//! - **No scratch lifetime.** The five scratch buffers of `core2/1ED9D70.c`
//!   are grow-only buffers that are freed after 31 unused frames. Their users
//!   (`core2/1EE8860.c`, `overlays/db/anim.c`, `overlays/db/morph.c`) fill a
//!   buffer before they read it, in the same call. Each becomes a `Vec` that
//!   the user owns and reuses, grown with `resize`; the age-out only returns
//!   memory. The slots have element sizes of 3, 4, 12, 12 and 6 bytes; the
//!   users use slot 1 (4 bytes: one `f32`), slot 2 (12 bytes: three `f32`)
//!   and slot 4 (6 bytes: three `i16`), and the Rust element types give those
//!   sizes. Slots 0 and 3 have no user in the decomp. [A: no other TU reads
//!   the slots, and no user reads stale contents.]
//! - **Uninitialised memory.** A block from `heap_alloc` holds whatever was in
//!   the heap (the heap is cleared once, at boot). New `Vec`s are zeroed. A
//!   caller that reads a block before it writes it would differ; that is a
//!   bug in the caller, found when it is ported (see the module docs of
//!   `bt_core::collections` and `bt_core::time` for the cases seen so far).
//!
//! # Fixed answers (DEVIATIONS.md §4)
//!
//! The PC has no 4 MB limit, so the heap is never short of memory, never
//! fragmented and never evicts a cache to make room:
//!
//! - **Free space and the largest free block.** [`heap_bytes_free`] and
//!   [`largest_free_block`] both answer [`MAIN_HEAP_SIZE`]. Callers:
//!   `func_800942D0` (`core2/1E6B900.c`: whether the player's high-detail
//!   model fits, `>= 0x32001` after adding a per-variant allowance);
//!   `func_800A9F30` (`core2/1E837B0.c`: whether the largest block exceeds a
//!   per-map threshold of 256,000 or 358,400 bytes. A true answer means
//!   plenty: the overlay ageing of `func_8008160C` unloads an overlay after
//!   31 idle passes instead of 6 (overlays are linked statically, so this
//!   caller goes), and the asset cache trim `func_800D6E54` in its mode 1
//!   runs only when the cache is more than 85 % full, instead of on every
//!   call); and the free-memory line of the debugger overlay
//!   (`overlays/gz/reg.c`). **The fixed value is a decision for the
//!   author**: it makes the high-detail player model always fit and the
//!   cache trim run only when the cache itself is nearly full, which is the
//!   setting of a game with plenty of memory.
//! - **Fragmentation.** `func_8001BD50(0.4)` (is the largest free block under
//!   0.4 of all free bytes) would be false. Its only caller, the draw
//!   function `func_800A7840` of `core2/1E80A70.c`, runs `do_tidy` on a
//!   true answer, so the whole `if` is dropped with `do_tidy` and the answer
//!   needs no function. The flag `D_80127650` that the same draw function
//!   uses to skip the check after a tidy is dropped with it.
//! - **Out of memory.** `func_800A9D90` never runs: the PC allocator does not
//!   fail. Its two stages evict, in turn, the overlays (`func_8008160C`), the
//!   asset caches of levels 2 and 3 (`func_800BFCC4`, `func_800D6E54`),
//!   `func_8008B6E0`, `func_800FFD10`, the scratch buffers
//!   (`func_80100670`), the deferred asset release (`func_800D58CC`), and
//!   `func_800B59E0`; its second stage sets the "memory was purged" word
//!   of the game core through `func_800A8168`. Because nothing sets it,
//!   `func_800A8178` (read by `core2/1E99980.c` before the pause screen is
//!   drawn) always returns 0, and the module of `core2/1E80A70.c` keeps no
//!   writer for it. The fault 5 crash screen of `func_8001A6C0` (no free
//!   block left) cannot be reached either.
//! - **Handle table full.** `func_8001B668` returns handle 0 when all 249
//!   slots are taken (and, with all 249 taken, searches past the end of the
//!   table until it meets a zero word). Without the table there is no such limit (a raised
//!   capacity, R-4.11).
//!
//! # The functions
//!
//! `core1/tidy.c`, the background thread that ran `do_tidy` (all dropped):
//!
//! | Original | What it does | Replacement |
//! |---|---|---|
//! | `func_800133A0` | creates the start and stop queues and the tidy thread | dropped; the call in the game's start-up goes |
//! | `func_80013430` | stops and destroys the thread | dropped; the call in the shutdown goes |
//! | `func_80013460` | whether the start queue is empty (no caller) | dropped |
//! | `func_80013474` | whether the stop queue is empty; `func_800151BC` of `core1/1E2C940.c` waits (`osYieldThread`) while it is not and the overlay loader is busy | dropped: no stop message is ever sent, so the answer is always "empty" and the wait loop of the frame swap does not run |
//! | `func_80013488` | sends the start signal in game mode 1 | dropped, with its call before the retrace wait |
//! | `func_800134C4` | sends the stop signal | dropped, with its calls |
//! | `func_80013500` | sets the thread's priority | dropped, with its call |
//! | `func_80013538` | whether the thread is busy (`D_800773E0`; no caller) | dropped |
//! | `func_80013544` | the thread: wait for start, run `do_tidy` up to twice, wait for stop | dropped |
//!
//! `core1/heap.c`, the allocator (20 functions):
//!
//! | Original | What it does | Replacement |
//! |---|---|---|
//! | `func_8001A6C0` | raises fault 5 when no block is free | dropped (allocation does not fail) |
//! | `heap_update_empty_block` | merges a freed block with free neighbours | dropped |
//! | `heap_init_empty_block` | turns a block into a free block and files it in the size-sorted free list | dropped |
//! | `heap_setup` | initialises the three sentinel blocks; clears the heap at boot | dropped; the boot's call goes |
//! | `heap_bytes_used` | bytes in use (`D_8003F750`; no caller) | dropped |
//! | `find_free_block` | finds a free block: side 0 first fit, side 1 last fit, side 2 first fit from the bottom | dropped; the three sides give no difference to a caller |
//! | `has_free_block_after` | whether a block for the size exists (`func_800A9D90` only) | dropped with the eviction |
//! | `heap_alloc` | `heap_alloc_sided(size, 0)` | `Box::new`, `Vec::with_capacity` or `vec![..; n]` in the caller |
//! | `heap_alloc_sided` | allocation on side 0 (bottom), 1 (top, long-lived) or 2 (movable); evicts caches on failure | as `heap_alloc`; the side only decides where the block lies |
//! | `heap_merge_free_block` | merges a free block into the free list | dropped |
//! | `heap_free` | frees a block (nothing for NULL) | drop of the owner |
//! | `heap_resize_block_internal`, `heap_resize_block` | shrink a block in place and free the rest | dropped (`Vec::truncate`, `shrink_to_fit` in the caller if wanted) |
//! | `heap_realloc` | grows or shrinks a block, in place or by move; pins the block against defragmentation | `Vec::resize` (contents are kept, as in the original) |
//! | `heap_get_allocation_size` | the size that was requested (see above) | `Vec::len` |
//! | `func_8001B3A0` | flags a block as a handle block (`unkC_29`) | dropped |
//! | `func_8001B3B0` | flags a block as an overlay block (`unkC_28`; `core2/overlays.c`) | dropped with the overlay loader |
//! | `heap_bytes_free` | `D_8007BF00 - used` | [`heap_bytes_free`] (fixed) |
//! | `heap_bytes_allocated` | the heap size, `D_8007BF00` (used by the block search) | [`MAIN_HEAP_SIZE`] |
//! | `heap_largest_free` | number of free blocks, largest to `*size_out` (`func_8001BD50` only) | dropped (see fragmentation) |
//!
//! `core1/defrag.c` (all dropped):
//!
//! | Original | What it does | Replacement |
//! |---|---|---|
//! | `func_8001B840` | clears the byte budget of a pass | dropped |
//! | `func_8001B84C` | clears the "something moved" flag | dropped |
//! | `func_8001B858` | reads the flag (its result is not used) | dropped |
//! | `func_8001B864` | pins a block | dropped |
//! | `defrag_next`, `defrag_prev`, `defrag` | move a block towards a free neighbour and return its new address | `x = defrag(x)` is deleted at the call site |
//! | `is_prev_free` | whether the block before is free (the overlay loader's choice of a place) | dropped with the overlay loader |
//!
//! `core1/1E32FE0.c`, the movable-handle table (10 functions):
//!
//! | Original | What it does | Replacement |
//! |---|---|---|
//! | `func_8001B4B0` | clears the 249 handle slots at `heap_setup` | dropped |
//! | `func_8001B4E8` | an empty counting loop | dropped |
//! | `func_8001B50C` | clears the "pass done this frame" flag (`core2/1EC3810.c`, every frame) | dropped, with its call |
//! | `func_8001B518` | the incremental defragmentation of the handles (20 or 250 per pass) with the type-specific pointer fix-up | dropped |
//! | `func_8001B668` | allocates a handle block (side 2), 0 when full | `Vec::new` or `vec![0; size]` owned by the user (the 18 TUs that call it) |
//! | `func_8001B710` | `heap_realloc` of the block of a handle | `Vec::resize` |
//! | `func_8001B754` | frees the block and clears the slot | drop of the `Vec` |
//! | `func_8001B798` | the pointer behind a handle | a borrow of the `Vec` |
//! | `func_8001B7B8` | the allocation size of a handle's block | `Vec::len`; the function has no `return`, and its callers (`core2/1ED8C80.c`, `overlays/su/baddie/store.c`) read the value that the call to `heap_get_allocation_size` left in `$v0` |
//! | `func_8001B7F0` | `memset` of a handle's block | `slice::fill` |
//!
//! `core1/1E33860.c`, helpers of the block search (7 functions):
//!
//! | Original | What it does | Replacement |
//! |---|---|---|
//! | `func_8001BD30` | rounds up to a multiple of 16 (only the block search uses it) | dropped |
//! | `func_8001BD50` | fragmentation test | see fixed answers: false, and the caller is dropped |
//! | `func_8001BDAC` | the size of the `count`-th largest free block, 0 at the start of the heap; both callers pass `count = 1` | [`largest_free_block`] (fixed) |
//! | `func_8001BE94` | first fit walking backwards (no caller) | dropped |
//! | `func_8001BF80` | first fit over the free list for a size (`func_8001C070` only) | dropped |
//! | `func_8001C070` | whether `func_8001BF80` finds a block (no caller). It calls `func_8001BF80` with no argument | dropped (a bug of the original, DEVIATIONS.md §1) |
//! | `func_8001C0A0` | first fit forwards over state 0 blocks (side 2 allocation) | dropped |
//!
//! `core1/1E36310.c`, the heap bounds (3 functions):
//!
//! | Original | What it does | Replacement |
//! |---|---|---|
//! | `func_8001E7E0` | the end of the heap, 0x80400000 | dropped (no RDRAM address) |
//! | `func_8001E7E8` | sets end, start and size (`D_8007E998`, `D_8007E990`, `D_8007E994`) | dropped |
//! | `func_8001E830` | the heap size, 0x2C8800 | [`MAIN_HEAP_SIZE`] |
//!
//! `core1/1E389F0.c`, the audio heap of libultra (2 functions). By content
//! they belong to the audio port: they are a bump allocator that the audio
//! engine's start-up uses for its synthesiser, voices and reverb buffers
//! (callers `core1/1E2A0E0.c`, `1E36640.c`, `1E38AA0.c`, `1E39740.c`,
//! `1E39CE0.c`, `1E3EDE0.c`). The mapping puts them with libultra's audio
//! library in `bt_platform::audio_backend` (author, 2026-11-09); the rows
//! stay here as a pointer.
//!
//! | Original | What it does | Replacement |
//! |---|---|---|
//! | `func_80020EC0` | `alHeapInit`: base, length, cursor = base, count = 0 | dropped; the audio port owns the allocations |
//! | `func_80020EE4` | `alHeapDBAlloc`: `(num * size + 15) & !15` bytes from the cursor, NULL when the heap is used up | `vec![0; num * size]` in the audio port. The 16-byte rounding matters only for DMA alignment. The heap has a fixed length, so the NULL of an exhausted heap is not reached by the original's fixed sequence of allocations [A: the sizes were not added up] |
//!
//! `core2/1E80A70.c`, `do_tidy` (2 functions of the game core):
//!
//! | Original | What it does | Replacement |
//! |---|---|---|
//! | `func_800A71E0` | after a map load: the deferred asset release, then 15 passes of the `*_defrag` functions | the deferred asset release stays, as a call of the asset module; the passes are dropped (see above) |
//! | `func_800A7FD4` | `do_tidy`: the `*_defrag` functions of ~40 TUs, `defragment_overlays`, the handle pass | dropped |
//!
//! `core2/1E83680.c`, the out-of-memory eviction (1 function):
//!
//! | Original | What it does | Replacement |
//! |---|---|---|
//! | `func_800A9D90` | two stages of cache eviction until a block fits; 1 on success, 0 when nothing helped | dropped: the allocation does not fail (fixed answer) |
//!
//! `core2/1ED9D70.c`, the scratch buffers (6 functions; the TU's other 15
//! functions belong to `bt_render::model`). By content they are scratch space
//! of the model animation code (`db/anim`, `db/morph`, the environment map)
//! and could live there:
//!
//! | Original | What it does | Replacement |
//! |---|---|---|
//! | `func_80100480` | returns the slot's buffer, allocated or grown to `count` elements, and stamps the frame | a `Vec` owned by the user, `resize`d to `count` elements |
//! | `func_8010052C` | empty | dropped |
//! | `func_80100534` | frees the slots unused for 31 frames (called every frame by `core2/1EC3810.c` and at a map load) | dropped (returns memory only) |
//! | `func_801005B8` | defragments the slots | dropped |
//! | `func_80100610` | frees all slots (map change, `overlays/gs/worldDll.c`) | dropped (`Vec::clear` and `shrink_to_fit` in the user if wanted) |
//! | `func_80100670` | `func_80100610`, called by the eviction | dropped |

/// Size of the original's main heap in bytes (the region
/// `[0x80400000 - 0x2C8800, 0x80400000)` of RDRAM).
///
/// It is the value that the fixed answers of the heap queries start from.
#[doc(alias = "func_8001E830")]
#[doc(alias = "heap_bytes_allocated")]
#[doc(alias = "D_8007BF00")]
pub const MAIN_HEAP_SIZE: i32 = 0x2C8800;

/// Free bytes of the heap: always all of it. See the module doc, "Fixed
/// answers", for the callers and for what the value decides.
pub const fn heap_bytes_free() -> i32 {
    MAIN_HEAP_SIZE
}

/// Size of the largest free block of the heap: always all of it. See the
/// module doc, "Fixed answers", for the callers and for what the value
/// decides.
#[doc(alias = "func_8001BDAC")]
#[doc(alias = "heap_largest_free")]
pub const fn largest_free_block() -> i32 {
    MAIN_HEAP_SIZE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_answers_clear_the_callers_thresholds() {
        // func_800942D0: `largest + allowance >= 0x32001`, the allowance is
        // 0x13880 at most; func_800A9F30: `threshold < largest`, with the
        // thresholds 256,000 (default) and 0x15E * 1024 (the per-map table).
        assert!(largest_free_block() >= 0x32001);
        assert!(256_000 < largest_free_block());
        assert!(0x15E * 1024 < largest_free_block());
        assert_eq!(heap_bytes_free(), largest_free_block());
    }
}
