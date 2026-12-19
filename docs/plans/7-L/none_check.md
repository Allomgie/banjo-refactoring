# Check of the `none::*` targets (group 7-L, part B; decomp dd255b2, port main 8b59a5b)

**Scope.** All 48 `none::*` targets of `mapping/core.toml` and `mapping/overlays.toml`: 41 `none::replaced_by_std` and 7 `none::matching_artifact`. Two TUs carry two `replaced_by_std` targets each (core2/1E83B90.c, core2/1EA1DA0.c), and one target has no function (core1/core1bss2.c). That makes 136 functions: 126 `replaced_by_std`, 10 `matching_artifact`.

**Method.**
- The list comes from `B/workers/p7/g7_L/scripts/none_split.py`, with the C of every function dumped by `none_dump.sh`.
- Every function was read in full in the C, and its callers were looked up in the decomp's index.
- Where the answer of a function is read by someone, the reader was read too.

**Result.** `none` holds for all 136. No function holds game logic, keeps state that a ported function reads, or has a game caller whose port must do something in its place, except for the two cases noted where the port already does it (core2/1E80A70.c `func_800A71E0`, core2/1EAAD80.c `func_800D1510`). Three open questions remain (§49): the alias, one record update, and one caveat for later porters.

Shorthand used in the tables: **D-20** = the defragmenting heap, handles and pointer re-basing are replaced by Rust ownership (a value does not move); **R-3.6** = overlay residency does not exist with static linking; **D-21** = anti-tamper checks dropped.

## 1. `none::replaced_by_std` core1/tidy.c (all, 9)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core1/tidy.c | `func_800133A0` | creates the tidy thread and its two queues | the thread only runs `do_tidy` (defragmentation) | none: no thread |
| | `func_80013430` | destroys the thread | as above | none |
| | `func_80013460` | reports whether a start message is pending | no caller | none |
| | `func_80013474` | reports whether a stop message is pending | its reader `func_800151BC` waits while one is pending; none is ever sent, so the reader's loop never runs | constant "no message" in the reader |
| | `func_80013488` | sends the start message | it is sent only when a frame-mode test holds; it only starts the defragmentation | none |
| | `func_800134C4` | sends the stop message | as above | none |
| | `func_80013500` | sets the thread's priority | no thread | none |
| | `func_80013538` | reports whether the thread is busy | no caller | none |
| | `func_80013544` | the thread's loop: waits, runs `do_tidy` up to twice | only defragments | none |

## 2. `none::matching_artifact` core1/1E2F380.c (listed, 2)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core1/1E2F380.c | `func_8001862C` | empty function | no effect, no caller | — |
| | `func_80017840` | empty function (assembly, in the file's head include) | its only caller is `do_tidy`, dropped | — |

## 3. `none::matching_artifact` core1/1E31B40.c (listed, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core1/1E31B40.c | `func_8001A010` | empty function | no effect, no caller | — |

## 4. `none::replaced_by_std` core1/heap.c (listed, 13)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core1/heap.c | `func_8001A6C0` | raises fault 5 and returns 0 (allocation failure) | the allocator does not fail (DEVIATIONS §4) | allocation failure aborts |
| | `heap_update_empty_block` | merges a free block with free neighbours | free-list upkeep (D-20) | the global allocator |
| | `heap_init_empty_block` | turns a block into a free block and links it | as above | the global allocator |
| | `heap_setup` | builds the heap at boot, optionally zeroing it | no heap; the zeroing has its note in `bt_core::memory` | `Vec`/`Box` start initialised |
| | `heap_bytes_used` | returns the used-bytes counter | read only by `heap_bytes_free`, whose fixed answer is in `bt_core::memory` | fixed answer |
| | `find_free_block` | searches the free list for a fit | D-20 | the global allocator |
| | `has_free_block_after` | whether a fit exists | its caller is the OOM handler (§13), which never runs | none |
| | `heap_merge_free_block` | merges two free blocks | D-20 | none |
| | `heap_resize_block_internal` | shrinks or grows a block in place | D-20 | `Vec::resize` |
| | `heap_resize_block` | wrapper of the above with merge | D-20 | `Vec::resize` |
| | `func_8001B3A0` | sets the "movable" flag of a block | for the handle table (D-20) | none |
| | `func_8001B3B0` | sets the "overlay" flag of a block | for the overlay loader (R-3.6) | none |
| | `heap_largest_free` | returns the number of free blocks; writes the largest size out | its only caller is the fragmentation test (§8), dropped | none (see the alias finding) |

## 5. `none::replaced_by_std` core1/1E32FE0.c (listed, 4)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core1/1E32FE0.c | `func_8001B4B0` | clears the handle table | the handle table exists for the defragmenter (D-20) | none |
| | `func_8001B4E8` | counts up to the table's end (no effect) | no effect, no caller | none |
| | `func_8001B50C` | clears the word at the table's end | handle table (D-20) | none |
| | `func_8001B518` | incremental defragmentation of handle blocks with per-type fix-ups | D-20 | none |

## 6. `none::replaced_by_std` core1/defrag.c (all, 8)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core1/defrag.c | `defrag` | moves a block into a free neighbour; returns the new address | every `x = defrag(x)` is deleted (D-20) | none: values do not move |
| | `defrag_next` | the move toward the following block | as above | none |
| | `defrag_prev` | the move toward the preceding block | as above | none |
| | `func_8001B840` | clears the pass's byte budget counter | defragmentation state | none |
| | `func_8001B84C` | clears the "moved" flag | as above | none |
| | `func_8001B858` | returns the "moved" flag | read only by `do_tidy` (dropped) | none |
| | `func_8001B864` | sets the pinned block | its caller `heap_realloc` pins during the move (D-20) | none |
| | `is_prev_free` | whether the preceding block is free | its caller is the overlay loader (R-3.6) | none |

## 7. `none::replaced_by_std` core1/memory.c (all, 5)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core1/memory.c | `rare_memcpy` | byte copy; a negative length copies nothing | a plain copy | `<[u8]>::copy_from_slice` |
| | `aligned4_memcpy` | word copy, the length rounded up to whole words | a plain copy; callers pass whole words | `copy_from_slice` on the rounded length |
| | `rare_memmove` | overlapping byte copy | no caller | `<[T]>::copy_within` |
| | `aligned4_memmove` | overlapping word copy, the length rounded down | callers keep the rounding if they pass odd lengths | `copy_within` on the rounded length |
| | `rare_memset` | byte fill; a negative length fills nothing | a plain fill | `<[u8]>::fill` |

## 8. `none::replaced_by_std` core1/1E33860.c (listed, 6)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core1/1E33860.c | `func_8001BD30` | rounds up to 16 | used only by the block searches | none |
| | `func_8001BD50` | fragmentation test (largest free block vs. a fraction of all free bytes) | its caller drops the whole `if` (answer "not fragmented") | none |
| | `func_8001BE94` | backward first-fit search | no caller | none |
| | `func_8001BF80` | first-fit search over the free-list links | used only by `func_8001C070` | none |
| | `func_8001C070` | whether the search above finds a block | no caller | none |
| | `func_8001C0A0` | forward first-fit search | its caller is `find_free_block` (§4) | none |

## 9. `none::replaced_by_std` core1/1E36310.c (listed, 2)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core1/1E36310.c | `func_8001E7E0` | returns the heap's end address | RDRAM addresses vanish | none |
| | `func_8001E7E8` | stores the heap's start and end | the size survives as `bt_core::memory::MAIN_HEAP_SIZE` | a constant |

## 10. `none::matching_artifact` core1/core1bss2.c (all, 0)

No function. A bss-only placement file; its variables belong to the audio modules named in the record.

## 11. `none::replaced_by_std` core2/1E7BAB0.c (listed, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E7BAB0.c | `func_800A266C` | defragments the player's light set | D-20 | none |

## 12. `none::replaced_by_std` core2/1E80A70.c (listed, 3)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E80A70.c | `func_800A71E0` | runs the cache's deferred releases, then defragments every subsystem | the release is ported (`SlotTable::flush_all_deferred`) and both callers keep it (`release_deferred_assets` in bt-game `session/game.rs` and bt-game-core `world/manager/map_change.rs`); the rest is D-20; its second call is an empty function | the caller's `release_deferred_assets` |
| | `func_800A7FD4` | `do_tidy`: defragments everything and sets the once-per-frame guard word | the guard is read only by the gfx frame draw's tidy test, dropped with it | none |
| | `func_800A86D8` | defragments the split-screen view | D-20 | none |

## 13. `none::replaced_by_std` core2/1E83680.c (all, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E83680.c | `func_800A9D90` | out-of-memory handler: evicts caches stage by stage; the second stage marks the game "purged" | the allocator does not fail, so it never runs; the purged word's reader therefore always sees 0 (DEVIATIONS §4) | none |

## 14. `none::replaced_by_std` core2/1E83B90.c (listed, 4 of 6)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E83B90.c | `func_800AB980` | allocates the first block of the triangle scratch list | the chunk list is a `Vec` in the ported query | `Vec::new` |
| | `func_800AB9D0` | frees every block of the list | as above | drop |
| | `func_800ABB34` | advances the entry cursor, allocating the next block when full | as above | `Vec::push` |
| | `func_800ABC0C` | advances the cursor over existing blocks | as above | slice iteration |

## 15. `none::replaced_by_std` core2/1E83B90.c (listed, 2 of 6)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E83B90.c | `func_800ABA20` | defragments the scratch blocks and relinks them | D-20 | none |
| | `func_800ABA9C` | frees trailing blocks unused for 40 frames | memory upkeep; the list's contents are scratch | `Vec` keeps its buffer |

## 16. `none::replaced_by_std` core2/1E875C0.c (listed, 2)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E875C0.c | `func_800AE5F0` | defragments a bone matrix list and its override list | D-20 | none |
| | `func_800AE080` | handle to block (null for 0) | the owner holds the list | a reference |

## 17. `none::replaced_by_std` core2/1E8A670.c (listed, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E8A670.c | `func_800B26C8` | defrag wrapper | D-20; no caller | none |

## 18. `none::replaced_by_std` core2/vector.c (listed, 2)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/vector.c | `vector_defrag` | moves a vector and re-bases its pointers | D-20 | none: a `Vec` does not move |
| | `vector_update_pointers` | re-bases begin/end/capacity after a move | as above | none |

## 19. `none::replaced_by_std` core2/freelist.c (listed, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/freelist.c | `freelist_defrag` | defrag wrapper | D-20 | none |

## 20. `none::replaced_by_std` core2/1E8CC00.c (listed, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E8CC00.c | `func_800B38E8` | defragments a light set and re-bases its cursors | D-20 | none |

## 21. `none::replaced_by_std` core2/1E8DC70.c (all, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E8DC70.c | `func_800B4380` | `vector_defrag` on the three vectors of the lights overlay | D-20 | none |

## 22. `none::replaced_by_std` core2/1E8DFA0.c (listed, 2)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E8DFA0.c | `func_800B5548` | moves an emitter and re-bases its three particle-range pointers | D-20 | none |
| | `func_800B562C` | defragments the emitter array | D-20 | none |

## 23. `none::replaced_by_std` core2/1E8EFC0.c (listed, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E8EFC0.c | `func_800B5A6C` | defragments the cached emitters | D-20 | none |

## 24. `none::replaced_by_std` core2/1E8F430.c (listed, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E8F430.c | `func_800B5E3C` | `vector_defrag` of the print queue | D-20 | none |

## 25. `none::replaced_by_std` core2/1E965B0.c (listed, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E965B0.c | `func_800BD0BC` | defrag of a button history | D-20 | none |

## 26. `none::matching_artifact` core2/1E993C0.c (listed, 3)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1E993C0.c | `func_800BFCB4` | empty function | no effect | — |
| | `func_800BFCBC` | empty function | no effect | — |
| | `func_800BFCC4` | empty function with one ignored argument | no effect; its callers' ports drop the call | — |

## 27. `none::replaced_by_std` core2/1EA0690.c (listed, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EA0690.c | `func_800C7150` | defrag passthrough | D-20 | none |

## 28. `none::replaced_by_std` core2/1EA1DA0.c (listed, 2 of 3)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EA1DA0.c | `func_800C9074` | `vector_defrag` of the light vector | D-20 | none |
| | `func_800C9484` | defragments the transition objects | D-20 | none |

## 29. `none::replaced_by_std` core2/1EA1DA0.c (listed, 1 of 3)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EA1DA0.c | `func_800CA174` | `vector_defrag` of the timed queue | D-20 | none |

## 30. `none::replaced_by_std` core2/1EA3AA0.c (listed, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EA3AA0.c | `func_800CA384` | defrag of a view | D-20 | none |

## 31. `none::replaced_by_std` core2/1EAAD80.c (listed, 4)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EAAD80.c | `func_800D1510` | allocates the item counts, then resets them | the allocation is ownership; the reset is ported (`Inventory::reset`) and the game start keeps it (`reset_items` in bt-game `session/game_init.rs`) | the owned counts array |
| | `func_800D154C` | moves the counts to the other heap side every few hundred frames | anti-tamper relocation (D-21, D-20); the values do not change | none |
| | `func_800D15CC` | defrag of the counts | D-20 | none |
| | `func_800D1604` | frees the counts | ownership | drop |

## 32. `none::replaced_by_std` core2/1EAED30.c (listed, 3)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EAED30.c | `func_800D5688` | `vector_defrag` of the two release queues | D-20 | none |
| | `func_800D5804` | defragments an asset's block and updates its table entry | D-20, D-23 | none |
| | `func_800D58AC` | wrapper of `func_800D5688` | as above | none |

## 33. `none::replaced_by_std` core2/1EAF950.c (listed, 2)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EAF950.c | `func_800D6550` | per-entry defragmentation by entry type | D-20, D-23 | none |
| | `func_800D6D68` | incremental scan, a bounded number of entries per call | as above | none |

## 34. `none::replaced_by_std` core2/1EB93C0.c (listed, 3)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EB93C0.c | `func_800DFCE8` | handle to pose | the owner holds the pose | a reference |
| | `func_800E0018` | defrag of a pose and its self-pointer fix | D-20 | none |
| | `func_800E0040` | self-pointer fix after a relocation | D-20 | none |

## 35. `none::replaced_by_std` core2/1EBA250.c (listed, 3)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EBA250.c | `func_800E0A28` | handle to override list | the owner holds the list | a reference |
| | `func_800E0A98` | defrag of the list and its entry-array fix | D-20 | none |
| | `func_800E0AC0` | entry-array fix after a relocation | D-20 | none |

## 36. `none::replaced_by_std` core2/1EBE020.c (listed, 2)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EBE020.c | `func_800E4C7C` | defragments each stream slot and a small block | D-20, D-23 | none |
| | `func_800E692C` | allocates that small block at boot | the block is read only by its allocation and its defrag | none |

## 37. `none::replaced_by_std` core2/1EC0300.c (listed, 8)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EC0300.c | `func_800E6A10` | strcat | string primitive | `Vec::extend_from_slice` |
| | `func_800E6A58` | append one character | as above | `Vec::push` |
| | `func_800E70DC` | strcmp with the result −1/0/1 | no caller | `Ord::cmp` |
| | `func_800E715C` | strcpy | as above | `clear` + `extend_from_slice` |
| | `func_800E7188` | strlen | as above | `len()` / `position(0)` |
| | `func_800E72E0` | to upper case in place | as above | `make_ascii_uppercase` |
| | `func_800E7324` | to lower case in place | as above | `make_ascii_lowercase` |
| | `func_800E73D4` | clears a string | as above | `clear` |

Caveat for the callers' porters (R-4.11): the callers' buffers have fixed sizes, and a caller that overflows one in the original must keep its bound in the port.

## 38. `none::replaced_by_std` core2/1EC7E20.c (listed, 5)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EC7E20.c | `func_800EE530` | defrag of one field of an id-effect entry | D-20; no caller | none |
| | `func_800EE55C` | defrag of a block and re-base of an end pointer | as above | none |
| | `func_800EE5AC` | defrag of one field | as above | none |
| | `func_800EE5D8` | defrags a block and patches the references to it | D-20 | none |
| | `func_800EE670` | per-type defrag of each entry, then of the vector | D-20 | none |

## 39. `none::replaced_by_std` core2/1ED3880.c (all, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1ED3880.c | `func_800F9F90` | defrags every pointer of a key/pointer table, then the table | D-20 | none |

## 40. `none::replaced_by_std` core2/1ED8C80.c (listed, 2)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1ED8C80.c | `func_800FFE08` | defragments the actor sub-pools | D-20 | none |
| | `func_80100230` | whether an active actor lies outside its radius from a point | used only by the overlay unload test (R-3.6) | none |

## 41. `none::matching_artifact` core2/1ED8C80.c (listed, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1ED8C80.c | `func_800FFBE4` | empty function | no effect | — |

## 42. `none::replaced_by_std` core2/1ED9D70.c (listed, 6)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1ED9D70.c | `func_8010052C` | empty function | no effect | — |
| | `func_80100534` | frees scratch buffers unused for 31 frames | memory upkeep; `ScratchBuffers` keeps its buffers (Q-7L-B3) | grow-only `Vec` |
| | `func_801005B8` | defragments the scratch buffers | D-20 | none |
| | `func_80100610` | frees every scratch buffer | ownership | drop |
| | `func_80100670` | wrapper of the above for the OOM handler | never runs (§13) | none |
| | `func_80100E54` | defragments the instance pools | D-20 | none |

## 43. `none::replaced_by_std` core2/1EDFED0.c (listed, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EDFED0.c | `func_80106630` | `vector_defrag` of the actor vector | D-20 | none |

## 44. `none::matching_artifact` core2/1EE1500.c (all, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EE1500.c | `func_80107C10` | empty defrag hook | no effect | — |

## 45. `none::replaced_by_std` core2/1EE7920.c (all, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EE7920.c | `func_8010E030` | defrag of one global block | D-20. The block's owner, which the record calls unknown, is `overlays/su/quiz.c` (it allocates and clears it; Q-7L-B2) | none |

## 46. `none::replaced_by_std` core2/1EE7960.c (listed, 1)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| core2/1EE7960.c | `func_8010E358` | defragments the directional mode's light set | D-20 | none |

## 47. `none::matching_artifact` overlays/gs/worldDll.c (listed, 2)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| overlays/gs/worldDll.c | `func_8080054C_gsworldDll` | empty debug-print function | no effect | — |
| | `gsworldDll_entrypoint_4` | reads a volatile word and calls the empty function | no observable effect; no caller | — |

## 48. `none::replaced_by_std` overlays/gz/trace.c (listed, 8)

| TU | Function | What it does | Why `none` holds | Std item / idiom |
|---|---|---|---|---|
| overlays/gz/trace.c | `func_80800000_gztrace` | whether an address is a word-aligned code address | the debug crash trace only | `std::backtrace` |
| | `func_80800038_gztrace` | strcpy | as above | `String::push_str` |
| | `func_80800068_gztrace` | strcat | as above | `push_str` |
| | `func_808000B8_gztrace` | strlen | as above | `len()` |
| | `func_808000E8_gztrace` | fits a string into a width: pads, or keeps head and tail with a separator | as above | `format!` with width |
| | `func_80800290_gztrace` | writes a value as lower-case hex | as above | `format!("{:x}")` |
| | `func_808003D0_gztrace` | reads the section pointers of an overlay's trace header | R-3.6 | none |
| | `func_808004B0_gztrace` | unwinds one stack frame by scanning the prologue | as above | `std::backtrace::Backtrace` |

## 49. Exceptions and open questions

No strict exception: no game logic, no state read by a ported function, no game caller left without its replacement. The two functions that do something beyond memory upkeep are covered in the port already (§12 `func_800A71E0`, §31 `func_800D1510`).

**The alias finding (`heap_largest_free`).**
- In C, `heap_largest_free` returns the number of free blocks and writes the largest free size through its argument. Its only caller is the fragmentation test `func_8001BD50`, which is dropped (§8).
- The port carries `#[doc(alias = "heap_largest_free")]` on `bt_core::memory::largest_free_block()` (memory.rs:261–262, beside its correct alias `func_8001BDAC`). That function answers "the largest free block", the fixed answer of `func_8001BDAC`. It is not a port of `heap_largest_free`, which returns a count and has no reader left.
- memory.rs's own table (line 155) lists `heap_largest_free` as "dropped (see fragmentation)".
- **Verdict: the mapping is right and the port's alias is wrong.** The alias probably slipped there from `heap_bytes_free()` two items above (memory.rs:254). That function has the same name as the C `heap_bytes_free`, which is mapped to `bt_core::memory`, but it carries no alias, so the index counts `heap_bytes_free` as unported.

**Open questions.**
- **Q-7L-B1 (port: the aliases).** Remove `heap_largest_free` from `largest_free_block()`'s aliases, and add `#[doc(alias = "heap_bytes_free")]` to `heap_bytes_free()`. Options: those two edits, or move `heap_bytes_free` to `none::*` too. Recommendation: the two edits (the function exists and has readers in the game: the fixed answer). This is the same item as Q-7L-6's `heap_bytes_free` part.
  **Answered (2026-12-19):** the two alias edits in `bt_core::memory`; by the hygiene unit (regex, aliases, mapping; one porter unit with the gate).
- **Q-7L-B2 (record).** core2/1EE7920.c's record says the owner of `D_80127614` is unknown. It is `overlays/su/quiz.c`, which allocates the block and clears it. Recommendation: update the TU's open question in the mapping record when the su overlays are classified.
  **Answered (2026-12-19):** update the record when the su overlays are classified.
- **Q-7L-B3 (caveat for later porters).** `func_80100534` frees scratch buffers that went unused for 31 frames, so a buffer requested again starts from a new block. `ScratchBuffers` keeps the old contents instead. That is equivalent only if every user writes a buffer before it reads it, which holds for the two ported users (skinning, environment map). Recommendation: say so in `ScratchBuffers`' doc and check it for each later user; no mapping change.
  **Answered (2026-12-19):** say so in `ScratchBuffers`' doc and check it for each later user.
