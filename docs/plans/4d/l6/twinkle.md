# Plan: bt_game::world::mesh_fx::twinkle (from overlays/id/twinkle.c, twinklea.c, twinklecolour.c, decomp dd255b2)

Group decisions G1 to G8 and the group's questions: `registry.md` §0, §11.

## 1. Summary

The twinkle picks a random vertex of its mesh as a centre, gathers up to
ten vertices around it and fades each towards white and back, with a
random delay per point; when all are done it waits and starts again. The
twinkle alpha shows the same points on another mesh (mesh id 200 higher)
by setting their alpha. The colour twinkle keeps a number of sparkles,
each fading a vertex towards a palette colour, and re-seeds each one that
is done; it runs only while its bounds are in view.

Shape: `TwinkleEffect` with its points in an owned box of ten; a shared
`CenterPick` for the centre search of both twinkles (G4);
`TwinkleColourEffect` with a `Vec<Sparkle>`; the twinkle alpha keeps no
state of its own (Q-4dL6-7). The gathering callbacks are `LeafKernel`
variants that write into the state (G3).

## 2. Contract

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `idtwinkle_entrypoint_0` (per vertex) | reads centre, radius², the points; appends a point | none | none | – | the squared distance in `int` (`wrapping_mul`, `wrapping_add` for far vertices) | any | – | – |
| C2 | `idtwinkle_entrypoint_1`, `idtwinklecolour_entrypoint_1` (per vertex) | counter, centre | none | none | – | counter s16 +1 (`wrapping_add`) | – | the pick's offsets in either state (+0xE/+0x24/+0x26 and +0xE/+0x1C/+0x1E) | – |
| C3 | `idtwinkle_entrypoint_2` (kernel) | reads the points; dst RGB | none | the float→integer conversion of the blend per channel | – | byte stores | fade 0 to 1 | – | the kernel's state is the register's (a missing argument at the call, [D], asm checked) |
| C4 | `func_80800478_idtwinkle` (2 callers in the TU) | pick, radius², count, points | `next_secondary_int_in`, per-vertex C2 run, `next_secondary_int_in`, per-vertex C1 run, `next_secondary_float_in` per point | none | – | radius squared in `int` (`wrapping_mul`) | – | – | – |
| C5 | `idtwinkle_entrypoint_3` | frees the points | heap free | none | – | none | – | the block's handle | [D] |
| C6 | `idtwinkle_entrypoint_4` | vertex count, radii, max delay, timer, points (allocated, not cleared), count 0 | `_glidmake_entrypoint_2`, `_glidmake_entrypoint_3`, `sqrtf`, `next_secondary_float_in`, heap alloc of ten points | the conversion of the square root of the summed squares: the sizes are s16 differences and the sum is an `int`, both wrapping; a negative sum gives a NaN and the conversion stops; the vertex count is stored before | local id | size s16 (`wrapping_sub`), the sum (`wrapping_mul`, `wrapping_add`) | local id 0 to 99; bounds any (spec) | heap block (I11) | – |
| C7 | `idtwinkle_entrypoint_5` | timer, the points' delay, fade, rate, done | frame time; C4 when the wait ends; the kernel run; `next_secondary_float_in` when all are done | none | `rate` as an s8 | `rate` negated (`wrapping_neg`) | rate ±10 from C4; spec any s8 | – | – |
| C8 | `idtwinkle_entrypoint_6` (`idtwinklea_entrypoint_2`) | reads points, count; writes two out-words | none | none | – | none | – | the out-words are the twinkle alpha's state (Q-4dL6-7) | – |
| C9 | `idtwinklea_entrypoint_0` | nothing kept | none | none | – | none | – | – | [D] |
| C10 | `idtwinklea_entrypoint_2` | writes its two words (through C8) | `idworld_entrypoint_2` (mesh − 200), `idtwinkle_entrypoint_6`, the kernel run | none | – | the mesh id minus 200 (`int`) | mesh 2000 to 2099 | entry pointer ↔ index | nothing without a twinkle |
| C11 | `idtwinklea_entrypoint_3` (kernel) | dst alpha | none | none | – | none | – | – | the clamp above one is dead and kept |
| C12 | `idtwinklecolour_entrypoint_0` (per vertex) | current sparkle: position, blend, rate, palette index, placed, done | `next_secondary_int_in` (palette 0 to 1) | none | – | squared distance as C1 | – | – | – |
| C13 | `idtwinklecolour_entrypoint_2` (kernel) | reads sparkles, palette (ROM) by `palette_index`; dst RGB | none (the blend is inline) | as C3 | `palette_index` indexes the table as it comes | byte stores | the game writes 0 or 1 (C12) or 0 (the zeroed block); an index beyond the table's rows reads beside it: a panic `"twinkle colour: palette index beyond the table"`, DEVIATIONS row, not reachable in play (only C12 writes it) | the palette by symbol | – |
| C14 | `func_80800574_idtwinklecolour` | pick, radius², current | `next_secondary_int_in`, C2 run, `next_secondary_int_in`, C12 run | none | sparkle index as s16 | as C4 | 0 to count − 1 | – | – |
| C15 | `idtwinklecolour_entrypoint_3` | frees the sparkles | heap free | none | – | none | – | – | – |
| C16 | `idtwinklecolour_entrypoint_4` | bounds, vertex count, radii, count, sparkles (zeroed), then C14 per sparkle | `_glidmake_entrypoint_2`, `_glidmake_entrypoint_3`, `sqrtf`, heap alloc (zeroed), C14 × count | as C6 | the local id's low half as `count`; tested ≤ 0 or > 20 → 5 | as C6 | local id 0 to 99 | heap block | – |
| C17 | `idtwinklecolour_entrypoint_5` | the sparkles' blends and states | frame time, `short_box_is_visible`, the kernel, C14 for each done sparkle | none | – | rate negated as C7 | – | – | – |
| C18 | `idtwinklea_entrypoint_1` | – | – | – | – | – | – | – | release hook, merged into `light::release_nothing` (G7) |

Exceptions: C6 and C16 store the vertex count before the conversion that
can stop (O7 by stop point). Stopping input: bounds with two axes of
size 32767 and one of 32767 (the summed squares wrap negative).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the three effects' data | game state | T3, T4, T6 |
| the points block (heap, 0xA0) | game state | `TwinkleEffect::points: Option<Box<[TwinklePoint; 10]>>` |
| the sparkles block (heap, zeroed) | game state | `TwinkleColourEffect::sparkles: Vec<Sparkle>` |
| `D_80800970_idtwinklecolour` | initialised data | `TwinklePalette` (T7), read from the ROM (D-11); `TwinklePaletteTable` names it |

## 4. Types

Declared in `workers/p4d/l6/src/twinkle.rs`:

- `TWINKLE_POINT_CAPACITY = 10` (R-4.11: a full list gathers no more).
- **T1** `TwinklePoint { fade, delay, position: [i16; 3], done: bool,
  rate: i8 }` [fixed; `done` O1].
- **T2** `CenterPick { center: [i16; 3], counter: i16, index: i16 }`
  [fixed G4: duplicates merged; the offsets differ per state, the
  adapter maps both].
- **T3** `TwinkleEffect { vertex_count, pick, radius_squared: i32,
  min_radius, max_radius, timer, max_delay, count: i16, points }` [fixed;
  +0..+0xB are not fields (nobody writes or reads them, O10); `points`
  O4: allocated by the init, `None` after the release].
- **T4** `TwinkleAlphaEffect` (unit struct) [fixed O10, Q-4dL6-7].
- **T5** `Sparkle { blend, position: [i16; 3], placed: bool, rate: i8,
  palette_index: u8, done: bool }` [fixed; `placed`, `done` O1].
- **T6** `TwinkleColourEffect { low, high: ShortVec3, vertex_count, pick,
  radius_squared, min_radius, max_radius, current: i16, count: i16,
  sparkles: Vec<Sparkle> }` [fixed; `count` keeps the stored s16 (O5:
  the low half of the local id), the vector's length equals it].
- **T7** `TwinklePalette { colors: Vec<[u8; 3]> }` [fixed R-1.10].

## 5. Functions

| Id | Original(s) | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `idtwinkle_entrypoint_0` | `gather_point(twinkle, vertex)` | fn | C1 | fixed |
| F2 | `idtwinkle_entrypoint_1`, `idtwinklecolour_entrypoint_1` (duplicates) | `pick_center(pick, vertex)` | fn | C2 | fixed G4 |
| F3 | `idtwinkle_entrypoint_2` | `whiten_points(twinkle, src, dst)` | fn | C3 | fixed |
| F4 | `func_80800478_idtwinkle` | `gather_points(world, twinkle, groups, mesh)` | private fn | C4 | fixed O7 |
| F5 | `idtwinkle_entrypoint_3` | `release_twinkle(twinkle)` | fn | C5 | fixed |
| F6 | `idtwinkle_entrypoint_4` | `init_twinkle(world, twinkle, local_id, groups, mesh)` | fn | C6 | fixed |
| F7 | `idtwinkle_entrypoint_5` | `update_twinkle(world, twinkle, groups, mesh)` | fn | C7 | fixed |
| F8 | `idtwinkle_entrypoint_6` | `TwinkleEffect::current_points(&self) -> &[TwinklePoint]` | method | C8 | fixed O6 |
| F9 | `idtwinklea_entrypoint_0` | `init_twinkle_alpha(twinkle)` | fn | C9 | fixed |
| F10 | `idtwinklea_entrypoint_2` | `update_twinkle_alpha(world, twinkle, groups, mesh)` | fn | C10 | fixed |
| F11 | `idtwinklea_entrypoint_3` | `show_points(points, src, dst)` | fn | C11 | fixed |
| F12 | `idtwinklecolour_entrypoint_0` | `place_sparkle(rng, colour, vertex)` | fn | C12 | fixed |
| F13 | `idtwinklecolour_entrypoint_2` | `tint_sparkles(colour, palette, src, dst)` | fn | C13 | fixed |
| F14 | `func_80800574_idtwinklecolour` | `reseed_sparkle(world, colour, groups, mesh, index)` | private fn | C14 | fixed O7 |
| F15 | `idtwinklecolour_entrypoint_3` | `release_twinkle_colour(colour)` | fn | C15 | fixed |
| F16 | `idtwinklecolour_entrypoint_4` | `init_twinkle_colour(world, colour, local_id, groups, mesh)` | fn | C16 | fixed |
| F17 | `idtwinklecolour_entrypoint_5` | `update_twinkle_colour(world, colour, groups, mesh)` | fn | C17 | fixed |
| – | `idtwinklea_entrypoint_1` | `light::release_nothing` | – | C18 | fixed G7 |

19 originals (twinkle 8, twinklea 4, twinklecolour 7): 19 planned;
merged: F2 (2, duplicates), one release into G7; split 0; deferred 0;
dropped 0.

Environment: `TwinkleWorld { find_map_twinkle(mesh: i32) ->
Option<MapEffectIndex>; twinkle_points(MapEffectIndex) ->
Vec<TwinklePoint> }` (the two cross-TU calls of F10, each a stub);
`TwinklePaletteTable` (ROM table); `EngineWorld + ViewWorld +
ModelRenderWorld` for the rest.

## 6. The cut

One file `twinkle.rs` (the mapping's module). No function over 80 lines;
F4 and F14 are the same search in two TUs with different gatherers:
copies that differ (the point store and the sparkle store), sharing F2.

## 7. Idioms

- F7: the kernel runs only on the frames without a wait (the `else`);
  the count of done points is compared after the kernel.
- F12: the sparkle is placed at the first qualifying vertex of the walk;
  the walk does not stop (the callback keeps being called).
- The points' list is not cleared by the init: `count` 0 makes the
  stale points unread; the box starts zeroed in the port (`Default`), the
  adapter compares only the first `count` points [A: no reader beyond].

## 8. Names

| N | Original | Name |
|---|---|---|
| N1 | twinkle +0xC, +0xE, +0x14, +0x18, +0x1A, +0x1C, +0x20, +0x24, +0x26, +0x28, +0x2C | `vertex_count`, `pick.center`, `radius_squared`, `min_radius`, `max_radius`, `timer`, `max_delay`, `pick.counter`, `pick.index`, `count`, `points` |
| N2 | point +0, +4, +8, +0xE, +0xF | `fade`, `delay`, `position`, `done`, `rate` |
| N3 | colour +0/+6, +0x20, +0x22, +0x24 | `low`/`high`, `current`, `count`, `sparkles` |
| N4 | sparkle +0, +4, +0xA, +0xB, +0xC, +0xD | `blend`, `position`, `placed`, `rate`, `palette_index`, `done` |
| N5 | `func_80800478_idtwinkle`, `func_80800574_idtwinklecolour` | `gather_points`, `reseed_sparkle` |
| N6 | `D_80800970_idtwinklecolour` | `TwinklePalette` |

## 9. For the specification and the adapter

- Layouts: twinkle 0x30 with the points block (10 × 0x10) as an object;
  colour 0x28 with the sparkles block (count × 0x14); the palette as
  `[[rom]]`.
- Stubs: `_glidmake_entrypoint_2` (bounds out-pointers, ranges reaching
  the wrap of C6), `_glidmake_entrypoint_3`; `sqrtf` runs for real; the
  per-vertex runs `_glid_entrypoint_2` with C1/C2/C12 as callbacks
  (I19 `then` into the real kernels, so the gathering is compared);
  `_idworld_entrypoint_2` (nullable object), `_idtwinkle_entrypoint_6`
  (out-words into the case's state); `func_800E3DC0` (`random_bool`);
  heap served (I11).
- Specials: timer 0, just above 0; delay 0; fade around 0 and 1; rate
  −128, −10, 10, 127; count 0, 9, 10 (the capacity); colour count 0, 1,
  20, 21, −1 (the ≤ 0 / > 20 test), done flags all set and none.
- Fixed contexts: the gathering depends on vertex positions within the
  radius; a file `twinkle_gather.toml` with a fixed centre and radius and
  vertex lists that hold 0, 10 and 11 vertices inside.

## 10. Considered and rejected

- `Vec<TwinklePoint>` with a capacity: the block is fixed at ten and
  stale points stay in place; a box of ten keeps it (R-4.11).
- Storing the twinkle alpha's two words as fields: Q-4dL6-7.
- One function for F4 and F14: different gatherers and stores; the
  shared part is F2.

## 11. Open questions

- **Q-4dL6-7. The twinkle alpha's two words (O10).** `idtwinklea`'s
  state is two words that `idtwinkle_entrypoint_6` writes (the twinkle's
  point range) just before the kernel reads them, in the same update; no
  other code reads them. Options: (a) not fields: the adapter writes the
  two words from the twinkle's state after the call (O10, "bytes nobody
  reads that follow from other state"); (b) a field holding the twinkle's
  `MapEffectIndex`. (a) is exact only when the twinkle exists; without
  one the original leaves the words as they were, which the adapter
  keeps. Recommend (a). Blocks T4, F10.
  **Answered (2026-11-18, P2-132):** (a): not fields; the adapter writes the two words (O10).

## 12. Checks

- [x] C read in full; all 19 once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds with bands; fixed contexts named (§9).
- [x] Table pointers: the palette (O14 by index), the registry's entry.
- [x] O1 for `done`, `placed`; O4 `points`; O5 `count` (stored half,
  evidence in C16).
- [x] O6 for F8; O7/O9 for C6, C16.
- [x] Types grepped: no point or sparkle type in `bt_render`; L5's
  `effects::sparkle` is a particle, not this.
- [x] One representation: positions as `[i16; 3]` (vertex shorts); bounds
  as `ShortVec3` only where `short_box_is_visible` takes them (conversion
  at C17's call).
- [x] No long functions; ≤ 7 parameters.
- [x] Repeated block: F2 (O7 checked).
- [x] Names §8.
- [x] The palette as ROM content; no values.
- [x] No bodies, formulas or quoted C.
- [x] Ids everywhere; rejected forms §10.
- [x] Q-4dL6-7 with options.
- [x] Declarations compile.
