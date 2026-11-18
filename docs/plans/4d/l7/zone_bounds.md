# Plan: `bt_game_core::world::spatial::zone_bounds` (from `gc/boundDll.c` and `gs/propsDll.c`'s entry point 2; decomp `dd255b2`)

Group-wide questions and the progress note: `lifecycle.md`. This unit:
Q-4dL7-57 to Q-4dL7-63, G-L7-18 to G-L7-20.

## 1. Summary

The builder of the map's zone bounds (4b-1's `ZoneBounds`, `Spatial::zones`,
`spatial_zones.md`): it empties, makes and frees the three lists of groups
and the pool of 0x18-byte volumes; it turns a cube's zone props into
volumes (territories, their blockers, regions, sound areas) in the cube
grid's two passes; a volume joins a nearby group with its key, or a new
group; a blocker joins every territory group it touches. Then it merges
the groups of equal key whose volumes touch, moves each territory group's
blockers behind its volumes and counts them, computes each group's circle
and each volume's squared radius, and moves the runs down in the pool.
Shape: R-leaf of `world::spatial`, free functions generic over
`ZoneBoundsWorld`; the root reaches the six steps through 4b-1's
`ZoneWorld` (R-up names of 4b-1); the cube grid's leaf calls
`register_cube_zones` directly (sibling leaf, Q-4dL7-63). No state of
its own.

## 2. Contract (ids C)

"The pool" is `ZoneBounds::volumes` (`RunPool`, `bt_core::collections`);
a group's run is its `RunHandle` (+0x18; +0x1A its count). "Touches"
(C31): some volume of the group's whole run has `(position.y −
volume.y)² < height_band²` (the position's `y` as `f32`) and
`is_point_in_circle_xz(position as f32, (volume.whole_radius + margin) as
f32, volume.centre)` (`func_800F0064`, strict).

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `gcboundDll_entrypoint_0` (4b-1 `reset_zone_bounds`, `func_800CB988`) | w the three counts and arrays (empty), `set_enabled` (all 1), the pool (none) | – | none | – | none | – | `D_8012AE80` as a block | the blocks it forgets (D-20) |
| C2 | `_1` (`init_zone_bounds`, `CB9B4`) | w the three arrays (empty), the pool | `RunPool::new(ZONE_VOLUME_SIZE, ZONE_POOL_START)` | none | – | none | – | – | the lists' zero-size blocks (D-20) |
| C3 | `func_808000AC_gcboundDll` (C4) | w one list (empty) | per group `free_handle(run)` | none | – | none | a list with and without an array | – | the pool after the frees (C4 drops it) |
| C4 | `_2` (`free_zone_bounds`, `CB9D8`) | w the lists, the pool (none) | C3 ×3, the pool's free | none | – | none | – | – | – |
| C5 | `func_808001A8_gcboundDll` (C7 to C9) | w a new element of the group's run: the centre (`short_to_float`), `whole_radius` (`as i16`, O1), `half_height` (`truncate_to_i32(height as f32 · 0.5) as i16`), then the flag halfword's value, walls, blocker, kind; the low halfword of the flags word keeps the pool's bytes | `push_element(run)` | `truncate_to_i32` (not reached: heights ≤ 2555) | – | the stores' widths (O1) | the radius 0 to 2555, the height 5 to 2555 | – | `radius` (+0x10) until C18 |
| C6 | `func_80800280_gcboundDll` (C7 to C9) | w the list (one more group): packed 0x100 (counts 0, switched on), `set` = the key, the run empty | – | none | – | none | a key 0 to 65535 | – | the new group's centre and radius until C18 (the original's are the reallocated block's bytes; the port's zero) |
| C7 | `_3` (`func_800CBA68`; C32) | w via C5, C6 | not a blocker: the groups with the key in order (C27), the first that C31 finds (margin: the radius) gets C5, return; blocker: every group (C27 with `any`), each that C31 finds gets C5; none: C6 then C5 (kind 0) | as C5 | – | none | value 0 to 2047; walls, blocker | – | the key argument C31 ignores [D] |
| C8 | `_4` (`CBAC8`; C32) | as C7, list 1 | C27, C31 (first with the key), else C6; C26; C5 (value 0, no walls, no blocker) | as C5 | – | none | kind id 0 to 3 | – | – |
| C9 | `_5` (`CBB18`; C32) | as C7, list 2 | as C8 without C26: the kind id as the kind; walls = the reverb bit | as C5 | – | none | kind 0 to 3 | – | – |
| C10 | `func_80800630`, `_654` (C11), `_688`, `_700` [D: K&R wrappers] | r the run handle | `first_element` | none | begin and end of the whole run: `run.count` volumes (not the packed counts, 0 while building) | none | runs with volumes (G-L7-19) | – | – |
| C13 | `func_808006A8`, `_6E0` [D: K&R] (C18) | – | 4b-1's `ZoneBounds::volume_span` (Q-4dL7-58) | none | – | none | – | – | – |
| C16 | `func_80800720_gcboundDll` (C17) | as C24 | C24 per group of a list | none | – | none | – | – | – |
| C17 | `_6` (`sort_zone_volumes`, `CB9FC`) | r/w the territories' runs | per territory group: the exchange passes (from the second-to-last volume down to the first; from each, while it is a blocker and the next is not, C23 and step on), C24; C16 for lists 1, 2 | none | – | none | runs of one and more volumes | – | – |
| C18 | `func_808008D8_gcboundDll` (C22) | w per group: each volume's `radius = r·r` (`f32`), the blockers' too; `centre = ((min.x + max.x)·0.5, 0, (min.z + max.z)·0.5)` of the box of the volumes' squares (`x ± r`, `z ± r`; the first volume sets all four, then strict comparisons); `radius` = the largest `(r + √(dz² + dx²))²` over the volumes (from 0) | `f32::sqrt` | none | a group without volumes (only blockers): the box start (`D_808015B0`, `D_808015B8`), `radius` 0 | none | lists with no array or no group (nothing) | – | `D_808015C0`, `D_808015C8` (written before read, O10) |
| C19 | `_7` (`merge_zone_groups`, `CBA20`) | as C25 | C25 ×3 | none | – | none | – | – | – |
| C20 | `func_80800CA8_gcboundDll` (C21) | r the groups' run starts | – | none | the group whose run starts lowest at or after `first` and below `best`; `best` updated; an exact start at once; none for no array or `first == best` | none | – | – | – |
| C21 | `func_80800D40_gcboundDll` (C22) | r/w the pool, the run handles | `free_head`; while a group is found (C20 over the three lists, `best` from 0, the last found wins): `compact_handle(run)`, `first = best + 1`; then `release_tail` | none | – | none | a pool without free runs (only the tail release) | – | – |
| C22 | `_8` (`finish_zone_bounds`, `CBA44`) | as C18, C21 | C18 ×3, C21 | none | – | none | – | – | – |
| C23 | `func_80800E6C_gcboundDll` (C17) | r/w two pool elements | – | none | – | none | – | – | – |
| C24 | `func_80800EBC_gcboundDll` (C16, C17) | w the packed word: volumes = `run.count − blockers` (bits 31..9), blockers (bits 7..0, the low byte, O1) | – | none | – | 23 and 8 bits | – | – | – |
| C25 | `func_80800F6C_gcboundDll` (C19; asm read) | r/w a list, the pool | per group `cur`, per later `other` with the same key, both with volumes: per volume pair `is_point_in_circle_xz(a, (ra + rb) as f32, b)`; on the first hit: every volume of `other` pushed into `cur`'s run (`push_element`, then the copy), `free_handle(other)`, `other`'s blocker byte then volume count cleared, the scan of `other` restarts at `cur + 1`; then each empty group takes the next group with volumes (the copy; the source's run cleared); the list is cut at its first empty group | none | – | none | equal keys touching through a third group (order) | – | the null tests of the count and list addresses [D] |
| C26 | `func_8080132C_gcboundDll` (C8) | – | – | none | 1 → 1, 2 → 2, 3 → 4, else 7 | none | 0 to 3 | – | – |
| C27 | `func_80801370_gcboundDll`, `_13D4` (list 0, `any`), `_141C` (list 1), `_1450` (list 2) [D: K&R] | r a list | – | none | the next group after `previous` (the first for none) with `set == key`, or any with `any` | none | – | – | – |
| C31 | `func_80801484_gcboundDll` (C7 to C9) | r the run | `short_to_float`, `func_800F0064` | none | – | none | the band's edge, the circle's edge | – | – |
| C32 | `gspropsDll_entrypoint_2` (cube grid C7, `register_cube_zones`) | r the cube's node props | per prop: kind 7 whose blocker bit (+0x10 bit 6) equals `pass != 0`: H1, C7 (key: the prop's id +0x08; value: bits 31..21; walls: bit 9; blocker: bit 6); in pass 0 also kind 9: H1, C8 (kind id: bits 1..0) and kind 12: H1, C9 (kind: bits 1..0, reverb: bit 9) | none | H1: radius = the top nine bits of +0x06 (×5 with +0x10 bit 5); height = the top nine bits of +0x0C × 5, 0 → 300 | none | pass 0, 1 (only tested); a cube with no node props | – | the cube's null test [D]; the node run's first call without an argument [D] |

**Exceptions.**

- O6: C20's `best` is an in-and-out value across the three lists (its
  start decides the early answer); `&mut i32` keeps C21's three calls
  plain.
- O7: C24 and C25 store two bit fields of the packed word; the port
  writes the word once (nothing reads between the stores).

**[D] forms.**

- The pointer helpers (C10, C13) and the per-list finders (C27) are K&R
  wrappers that pass the group or the list on in the registers (asm
  read: `_6A8` calls `_688` with `$a0`, `$a1` unchanged).
- C31 gets the key as its third argument and does not read it.
- C32 calls the node run's first function without an argument; the cube
  is still in `$a0` (asm read).
- C25's null tests of the count's and the list's addresses never fire
  (addresses inside the block).
- C32's cube null test never fires (the cube grid passes its cubes).
- C18's integer store of the group's radius is `0.0`.
- C1 does not free what it forgets; C2's lists are zero-size blocks
  (D-20: empty `Vec`s).

**G rows.**

- **G-L7-18.** C17's exchange pass: after an exchange that reaches the
  run's last volume, the original tests the element beside the run's end
  (asm read; a non-blocker there would be exchanged with it). The port
  panics "zone_bounds: the blocker sort read beside a group's run"
  (DEVIATIONS row). Not a glitch candidate: the two passes add a
  territory group's blockers after its volumes (pass 1 after pass 0 and
  the merge), so no exchange happens in the game's flow.
- **G-L7-19.** A group with an empty run (C10's begin is null; C17, C24
  read below address 0) or no pool (C5, C21): the original crashes. The
  port panics "zone_bounds: a group without volumes" / "zone_bounds: no
  volume pool" (DEVIATIONS rows). Not glitch candidates: C6's groups get
  a volume at once, C25 cuts the empty ones, the cube grid builds after
  C2.
- **G-L7-20 (D-20).** C25's copy loop reads `other`'s volumes through
  addresses taken before the pushes; a push that grows the pool moves
  the block, and the original reads the old (freed) block. The port
  reads by place in the current pool: the same bytes while the heap has
  not written into the freed block (nothing else allocates in the loop).
  No DEVIATIONS row (D-20) on the condition that the porter confirms the
  bytes read equal the moved ones (the oracle cases include a growing
  merge); otherwise a DEVIATIONS row "the merge reads the moved pool"
  (Q-4dL7-61, P1-30).

## 3. State (ids T)

None of its own: it writes 4b-1's `ZoneBounds` through `SpatialState`.
The overlay's data `D_808015B0`, `D_808015B8` (the box start) are
read-only values of the ROM; the word `R_808015A0` (the height band's
square) is a float literal of the code, a plain constant (Q-4dL7-62,
P2-02); `D_808015C0`, `D_808015C8` are written before they are read
(O10: no constant).

## 4. Types (ids T)

```rust
pub struct ZonePlacement { pub position: ShortVec3, pub radius: i32, pub height: i32 }
pub struct VolumeBits { pub value: u32, pub blocker: bool, pub kind: u32, pub walls: bool }
```

T1, T2 [preferred] (F5 would otherwise take nine arguments). Constants
[fixed; code literals]: `ZONE_POOL_START`, `ZONE_VOLUME_SIZE`,
`DEFAULT_ZONE_HEIGHT`, `ZONE_SIZE_FACTOR`, `TERRITORY_PROP_KIND`,
`REGION_PROP_KIND`, `SOUND_AREA_PROP_KIND`, `HEIGHT_BAND_SQUARED`
(`R_808015A0`, a code literal: P2-02); the ROM value behind a function:
`box_start()`. Catalogue: `ZonePlacement`, `VolumeBits`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `gcboundDll_entrypoint_0` | `clear_zone_lists<W>(world)`; `ZoneWorld::clear_zone_lists` (4b-1) | ported [D] | C1 | fixed |
| F2 | `_1` | `allocate_zone_bounds<W>(world)`; 4b-1 | ported [D] | C2 | fixed |
| F3 | `func_808000AC_gcboundDll` | `release_zone_list(bounds, list: ZoneList)` | ported | C3 | fixed |
| F4 | `_2` | `release_zone_bounds<W>(world)`; 4b-1 | ported | C4 | fixed |
| F5 | `func_808001A8_gcboundDll` | `push_volume(bounds, list, group: usize, placement: &ZonePlacement, bits: VolumeBits)` | ported | C5 | fixed |
| F6 | `func_80800280_gcboundDll` | `new_zone_group(bounds, list, key: i32) -> usize` | ported | C6 | fixed |
| F7 | `_3`, alias `func_800CBA68` | `add_territory_volume<W>(world, key, placement, value: u32, walls: bool, blocker: bool)` | ported | C7 | fixed |
| F8 | `_4`, alias `func_800CBAC8` | `add_region_volume<W>(world, key, placement, kind_id: u32)` | ported | C8 | fixed |
| F9 | `_5`, alias `func_800CBB18` | `add_sound_area_volume<W>(world, key, placement, kind: u32, reverb: bool)` | ported | C9 | fixed |
| F10 | `func_80800630_gcboundDll` | `run_span(bounds, group: &ZoneGroup) -> Range<i32>` (begin and end become one range) | ported | C10 | fixed |
| F11 | `func_80800654_gcboundDll` | – | merged into F10 | C10 | fixed |
| F12 | `func_80800688_gcboundDll` | – | merged into F10 (K&R wrapper) | C10 | fixed |
| F13 | `func_808006A8_gcboundDll` | – | merged into 4b-1's `ZoneBounds::volume_span` (Q-4dL7-58) | C13 | fixed |
| F14 | `func_808006E0_gcboundDll` | – | merged as F13 (K&R wrapper) | C13 | fixed |
| F15 | `func_80800700_gcboundDll` | – | merged into F10 (K&R wrapper of F11) | C10 | fixed |
| F16 | `func_80800720_gcboundDll` | `count_blockers_in_list(bounds, list)` | ported | C16 | fixed |
| F17 | `_6` | `sort_volumes_in_groups<W>(world)`; 4b-1 | ported | C17 | fixed |
| F18 | `func_808008D8_gcboundDll` | `measure_zone_groups(bounds, list)`; `box_start()` for the data | ported (63 lines) | C18 | fixed |
| F19 | `_7` | `merge_overlapping_groups<W>(world)`; 4b-1 | ported | C19 | fixed |
| F20 | `func_80800CA8_gcboundDll` | `next_run_owner(bounds, list, first: i32, best: &mut i32) -> Option<usize>` | ported | C20 | fixed |
| F21 | `func_80800D40_gcboundDll` | `compact_volume_pool(bounds)` | ported | C21 | fixed |
| F22 | `_8` | `close_zone_groups<W>(world)`; 4b-1 | ported | C22 | fixed |
| F23 | `func_80800E6C_gcboundDll` | `swap_volumes(pool: &mut RunPool, a: i32, b: i32)` | ported | C23 | fixed |
| F24 | `func_80800EBC_gcboundDll` | `count_blockers(bounds, list, group: usize)` | ported | C24 | fixed |
| F25 | `func_80800F6C_gcboundDll` | `merge_groups_in_list(bounds, list)` | ported (from the asm; 56 lines) | C25 | fixed |
| F26 | `func_8080132C_gcboundDll` | `region_kind_mask(kind_id: u32) -> u32` | ported | C26 | fixed |
| F27 | `func_80801370_gcboundDll` | `next_group(bounds, list, previous: Option<usize>, key: i32, any: bool) -> Option<usize>` | ported | C27 | fixed |
| F28 | `func_808013D4_gcboundDll` | – | merged into F27 (list 0, `any` passed) | C27 | fixed |
| F29 | `func_8080141C_gcboundDll` | – | merged into F27 (list 1, `any` false) | C27 | fixed |
| F30 | `func_80801450_gcboundDll` | – | merged into F27 (list 2, `any` false) | C27 | fixed |
| F31 | `func_80801484_gcboundDll` | `group_touches(bounds, group, position: &ShortVec3, margin: i32) -> bool`; `HEIGHT_BAND_SQUARED` | ported [D] | C31 | fixed |
| F32 | `gspropsDll_entrypoint_2` | `register_cube_zones<W>(world, cube: CubeRef, pass: i32)` | ported [D] | C32 | fixed |

Helpers [preferred]: H1 `zone_placement(world, node) -> ZonePlacement`
(the block F32 repeats three times: radius, large bit, height, default);
H2 `store_volume(pool, place, &ZoneVolume)` (4b-1's `to_bytes` at a
place). `ZoneBoundsWorld` [preferred]: `SpatialState + ZoneWorld` + 4a's
node prop reads (stand-in `ZoneBoundsCallees`). 32 functions: 24 ported,
8 merged (F11, F12, F15 into F10; F13, F14 into 4b-1's `volume_span`;
F28 to F30 into F27), none split, deferred or dropped.

## 6. The cut

One unit (32 functions, 564 lines); `gs/propsDll.c`'s other functions are
`actors::framework::props`' (the mapping). Inside the file: the lifecycle
(F1 to F4), the adding (F5 to F9, F26, F27, F31, F32), the closing steps
(F16 to F25).

## 7. Idioms

- Addresses become pool places (`i32`, `RunPool`'s element index) and
  group indices (`usize`); "begin to end" loops are ranges. C17's
  backward pass runs a signed place from `end − 2` down to the first
  place; C24 from `end − 1` down.
- C25: two index loops over the list; a merge sets the inner index to
  `cur + 1`; the list's length is read at each step; the compaction
  copies the group (`list[cur] = list[other]`) and clears the source's
  run handle (`RunHandle::clear`); the cut is `truncate` at the first
  group whose run is empty.
- C18 keeps the original's sums: `x − r`, `x + r` with `r` as `f32`; the
  first volume sets the box; `dz² + dx²` in that order; the square
  stored is `dist · dist`.
- C7's two paths stay apart (`if blocker`): the first fit returns; the
  blocker goes on through every group.
- The flag halfword: F5 builds bits 31..16 from `VolumeBits` and keeps
  bits 15..0 of the pushed element (Q-4dL7-59).

## 8. Names (ids N)

N1 (4b-1's, R-up on `ZoneWorld`): `clear_zone_lists`,
`allocate_zone_bounds`, `release_zone_bounds`, `sort_volumes_in_groups`,
`merge_overlapping_groups`, `close_zone_groups`. N2 (cube grid's plan):
`register_cube_zones`. N3 (P): the rest of §5, the constants, T1, T2,
"blocker" for bit 20.

## 9. For the specification and the adapter

- `overlay = "gcboundDll"`, `"gspropsDll"`; `D_8012AE80` as a block (three
  counts and arrays, the 200 bytes, the pool pointer at +0xE0); the pool
  as `RunPool`'s layout (`allow` for the pool's functions, which are
  ported); the cube with 0x14-byte node props.
- Real callees: `func_800EE88C`, `func_800F0064`, the pool's functions,
  `heap_realloc` (the list) as the runner's heap.
- Cases: the band (`dy²` at the band's square and one step below); the
  circle's edge (`ra + rb` exact, strict); merge chains (A touches C only
  through B; equal keys apart); blocker-only groups (the box start);
  blockers in several groups; kind ids 0 to 3; pass 0 and 1 with both
  blocker bits; height 0 (300); the large bit; a merge that grows the
  pool (G-L7-20); a pool with free runs before runs (C21).
- Unit tests only: G-L7-18 and G-L7-19's panics; 256 blockers (the
  byte's wrap).

## 10. Considered and rejected

- **The mapping's `Vec<ZoneVolume>` per group (no pool):** 4b-1 keeps
  `RunPool`; the runs' places and the pool's size are state the oracle
  compares (C21 moves them).
- **Dropping C21 as defragmentation (D-20):** it is not the heap's; it
  changes the run handles and the pool, both 4b-1 state.
- **One generic "add" over the three lists:** they differ (any-key
  blockers in list 0; the kind's mask in list 1); three functions over
  F5, F6, F27, F31.
- **An iterator for F27:** C7 interleaves the walk with pushes into the
  pool; `next_group(previous)` mirrors that without borrowing the list.
- **`R_808015A0` as initialised data read from the ROM** (the planner's
  assumption): rejected by Q-4dL7-62 (P2-02); a literal is code wherever
  the compiler keeps it, so it is the constant `HEIGHT_BAND_SQUARED`.

## 11. Open questions

- **Q-4dL7-57 (answers 4b-1's Q-4b1-9 and its unchecked point on entry
  point 8).** Entry point 8 computes each group's circle and each
  volume's squared radius, then moves the runs down in the pool and
  shrinks it. `finish_zone_bounds` / `close_zone_groups` fit; kept.
  **Settled (2026-11-18, P3-05):** 4b-1 takes L7's reading of entry point 8.
- **Q-4dL7-58 (against 4b-1: `volume_span`).** `func_808006A8_gcboundDll`
  and `_6E0` compute what 4b-1's `ZoneBounds::volume_span` computes (the
  first place to the volumes' end by the packed count). Demand: the
  aliases go on that method.
  **Answered (2026-11-18, P4-04):** `volume_span` is shared with the leaf (the aliases on 4b-1's method); applied to 4b-1's plan by part A.
- **Q-4dL7-59 (against 4b-1: `ZoneVolume`'s bits, R-bit).** 4b-1 names
  bits 19..17 (`kind`) and 16 (`has_walls`). The leaf writes bits 31..21
  (the prop's value) and 20 (the blocker) and tests 20 (C17, C24).
  Demand: accessors `value`, `is_blocker` and setters for the four.
  Until then F5 composes the halfword (`VolumeBits`).
  **Answered (2026-11-18, P4-04):** `ZoneVolume`'s bits 31..21 get their accessors on 4b-1 (applied by part A).
- **Q-4dL7-60 (against 4a group 2: node prop reads; extends
  Q-4dL7-51).** C32 reads the radius bits (+0x06 top nine), the height
  bits (+0x0C top nine), the large bit (+0x10 bit 5), the blocker bit
  (bit 6), the walls bit (bit 9), the kind id (bits 1..0) and the value
  (bits 31..21). Accessors on `NodeProp` (stand-in
  `ZoneBoundsCallees`).
  **Answered (2026-11-18, P4-01):** `NodeProp`'s reads are applied to the 4a plans by part A.
- **Q-4dL7-61 (G-L7-20, for the author).** The stale read after a growing
  push is treated as D-20 (no DEVIATIONS row). Alternative: a row "the
  merge reads the moved pool".
  **Answered (2026-11-18, P1-30):** D-20, as planned, if the porter confirms that the bytes read equal the moved ones; otherwise a DEVIATIONS row (G-L7-20).
- **Q-4dL7-62 (ROM values).** `R_808015A0` (a float literal the compiler
  keeps in `.late_rodata`) and `D_808015B0`, `D_808015B8` (initialised
  data) are not stated in the plan; the porter reads the data from the
  ROM.
  **Answered (2026-11-18, P2-02):** the literal is code and becomes the plain constant `HEIGHT_BAND_SQUARED`; only `D_808015B0`, `D_808015B8` are ROM content (against the planner's assumption; §10).
- **Q-4dL7-63 (against `cube_grid.md`).** The cube grid's C7 calls
  `register_cube_zones` directly (sibling leaf); its stand-in method in
  `CubeGridCallees` goes and `CubeGridWorld` gains `ZoneBoundsWorld`.
  **Answered (2026-11-18, P2-138):** accepted: the direct call through `ZoneBoundsWorld`.

## 12. Checks

- [x] Every function once (32: 24 ported, 8 merged); C17, C25, C20, C21,
  C31 and C32's bits and calls against the asm.
- [x] O5: keys, positions, sizes from the cube's node props; lists and
  pool from 4b-1's state.
- [x] No value of initialised data (the two ROM values and the literal
  by name only).
- [x] No function over 80 lines (C32 75 with H1 shorter; C18 63).
- [x] Declarations compile (`src/zone_bounds.rs`).
- [ ] Not checked: the pool's growth inside C25 against the runner's
  heap (G-L7-20, the porter's first oracle run).
