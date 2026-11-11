# Porting report: bt_render::lighting (first part: the light list)

Status: **partial**. This report covers `bt_render::lighting::light_list`
(from `core2/1EA1DA0.c`, decomp `dd255b2`): 33 of the 37 functions the mapping
gives to `bt_render::lighting` in that TU are ported, 29 of them are compared
against the original. The rest of the unit (the light set `1E8CC00`, the
player lighting `1E7B250` and `1E7BAB0`, the vertex lighting modes `1EE7960`,
`1EE8100`, `1EE8860`, `1EE8B70`, `overlays/tr/angler.c`, and the four
submodules `animator`, `map_lights`, `map_point_lights`, `vertex_prelight`) is
**not ported**; see "What is left".

Verification kind: `snapshot` (the mapping's auto suggestion `command_list` is
wrong for this part: nothing in it writes a display list).

## Findings: bt_render::lighting::light_list (from core2/1EA1DA0.c)

- **[E]** The vector `D_8012AB00` (a `core2/vector.c` vector of 0x1C-byte
  elements) is a `Vec<PointLight>` in `LightList`, with the four global words
  beside it. Ids are the original's 1-based numbers (`LightId`). Equivalent
  because the callers only index the vector and the vector library is replaced
  as a whole (`bt_core::collections`).
- **[E]** The six default values of a new and of a reset light
  (`D_8011A9CC` to `D_8011AA00`) are initialised data of the build: they are
  passed in as `LightDefaults` (the adapter reads them from the build).
- **[E]** `func_800C8960`, `func_800C8F08`: the NULL checks of the two pointers
  become `Option` arguments.
- **[E]** The light's pad bytes (0xD to 0xF, 0x1A, 0x1B) are not fields: no
  function of the unit reads or writes them. The adapter leaves them alone and
  the comparison covers the whole object, so an unintended write would show.
- **[A]** `func_800C8A98` (new light): a light pushed by `vector_push_back` is
  not cleared in the original and the defaults are compared with its stale
  bytes (position, radii, colour), which decides whether the moved flag is
  set. The port starts a pushed light from zero. The oracle test zeroes the
  room behind the vector, so this is the assumption that the heap block of a
  new vector reads as zero when a light is pushed, not a verified fact. The
  reuse of a free slot (stale but defined bytes) is compared in full.
- **[A]** `func_800C8A98`: the growth of a full vector (`+ 5` elements through
  the served heap, new block address in `D_8012AB00`) is not compared; the
  adapter reports a pushed light that does not fit as undefined and the test
  never builds a full vector. `bt_core::time` models that growth in its
  adapter; the same code was not needed here for the default paths.
- **[A]** `func_800C8560` returns nothing on the unchanged path (D, below):
  the port returns 0; the oracle agrees on all 509 cases (`$v0` holds the
  local, 0).
- **[A]** The return values of `func_800C8960`, `func_800C8900`,
  `func_800C8800`, `func_800C8C90`, `func_800C8F08`, `func_800C87B8`,
  `func_800C87DC` and the setters are leftovers (no `return`); the port returns
  nothing and the oracle does not compare them. Not checked against the callers (the
  callers were not read for this); the generated C has no `return` in
  these functions.
- **[D]** `func_800C8800`: the output is declared `Actor **`; it is a
  `f32[3]`. `func_800C8560`: no `return` on one path. The view `LightEntry29`
  of `overlays/gc/lightsDll.c` has an `s32[3]` position while the setters
  store `s16[3]`. (`decomp_notes.md`)
- **[G, latent]** `func_800C8A98` depends on uninitialised heap memory for a
  freshly pushed light (see the first [A]); the original's result is
  unreachable to observe except through the moved flag. (`deviations.md`)
- **[G, latent]** Light ids are not bounds-checked in any accessor; an id
  beyond the vector (or 0 or negative) reads outside it. The port panics.
- **[Q]** Names: `D_8012AB04` and `D_8012AB10` are called the map's ambient and
  second colour after the map set-up (`gclightsDll_entrypoint_5` stores
  entry 6 of the stream in the second); what the second colour is used for is
  open (callers: trashcompactor, mapDll, fade). `D_8012AB1C` is named
  "direction colour" after `func_800C8F08`'s pairing with the direction
  vector (the C names it "ambient" in `func_800C8960`).
- **[Q]** The flag byte at 0x15 has no names for its bits (callers pass masks;
  0xB for a new light, 0xD once the map set-up claims it).
- **[Q]** The four predicate searches (`func_800C85A0`, `func_800C8678`,
  `func_800C8760`, `func_800C878C`) are ported (`find_first`, `find_next`, with
  the predicate as an argument) but cannot be compared: the predicate is
  chosen from `D_8011A9C0`, a table of function pointers in the build's data,
  and the runner does not build function pointers from case globals.
  Deferred for the comparison (`deferred.toml`). They have no unit test either
  beyond compiling; the guide's rule is to list them.
- **[Q]** `func_800C9074` (`vector_defrag` of the light vector) has no Rust
  counterpart (R-3.6); it should be marked `none::replaced_by_std` at
  integration. `func_800C90AC`, `func_800C90D0`, `func_800C90F4`,
  `func_800C911C` and `func_800C9128` forward to the `gclightsDll`
  entrypoints and wait for `map_lights`.

## Functions

All with `snapshot`, in `verification/specs/bt_render/lighting/light_list.toml`.
Cases are the generator's 500 (functions that do not use the vector) or 1500
populated cases (the others), plus the special-value combinations.

| Function | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800C8560` | `PointLight::changed_flags_match` | 509 | 0 | 0 |
| `func_800C8588` | `PointLight::claimed_byte` | 500 | 0 | 0 |
| `func_800C8594` | `PointLight::masked_flags` | 509 | 0 | 0 |
| `func_800C87B8` | `LightList::copy_map_ambient_color` | 500 | 0 | 0 |
| `func_800C87DC` | `LightList::copy_map_secondary_color` | 500 | 0 | 0 |
| `func_800C8800` | `LightList::position` | 1500 | 0 | 0 |
| `func_800C883C` | `LightList::radii` | 1500 | 0 | 0 |
| `func_800C8898` | `LightList::radii_and_inverse_range` | 1500 | 0 | 0 |
| `func_800C8900` | `LightList::color_or_black` | 1500 | 0 | 0 |
| `func_800C8960` | `LightList::directional_light` (3 entries: both, colour only, direction only) | 3 x 500 | 0 | 0 |
| `func_800C89A8` | `LightList::flags` | 1500 | 0 | 0 |
| `func_800C89D8` | `LightList::moved` | 1500 | 0 | 0 |
| `func_800C8A08` | `LightList::end_frame` | 1500 | 0 | 0 |
| `func_800C8A98` | `LightList::allocate` | 1500 | 0 | 0 |
| `func_800C8B84` | `LightList::reset_to_defaults` | 1500 | 0 | 0 |
| `func_800C8BF4` | `LightList::slot_count` | 1500 | 0 | 0 |
| `func_800C8C18` | `LightList::claimed_count` | 1500 | 0 | 0 |
| `func_800C8C90` | `LightList::set_map_ambient_color` | 500 | 0 | 0 |
| `func_800C8CB8` | `LightList::set_position` | 1500 | 0 | 0 |
| `func_800C8D4C` | `LightList::set_radii` | 1500 | 0 | 0 |
| `func_800C8E54` | `LightList::set_radii_pair` | 1500 | 0 | 0 |
| `func_800C8E84` | `LightList::set_color` | 1500 | 0 | 0 |
| `func_800C8F08` | `LightList::set_directional_light` (3 entries) | 3 x 500 | 0 | 0 |
| `func_800C8F64` | `LightList::set_flags` | 1500 | 0 | 0 |
| `func_800C8FB0` | `LightList::set_color (components)` (same Rust function as `func_800C8E84`) | 1500 | 0 | 0 |
| `func_800C8FE0` | `LightList::set_lit` | 1500 | 0 | 0 |
| `func_800C9044` | `LightList::lit` | 1500 | 0 | 0 |

Float-to-int traps: the specified ranges of `set_position`, `set_radii` and
`set_radii_pair` stay inside the `i32` range, so no case traps; the port
panics where the original would (`truncate_to_i32`) and the entries keep
`traps = "float_to_int"`.

B-10: `set_directional_light` (the two entries with a direction) switches the
special values off, with the reason in the spec (normalising a vector of tiny
components divides 0 by 0 on the console; the callers pass unit-scale
directions). Not entered in DEVIATIONS section 5: it is a trap, not a
subnormal result (category A).

## Mutation check

47 mutants of `light_list.rs` (every comparison, flag value, constant, copied
field and write order of the functions in the table), each run against the
whole oracle test: 46 caught, 1 survived, and that one is equivalent
(`if outer < inner` to `<=`: when the two are equal, the assignment changes
nothing). Two mutants first survived (the green and blue channel of the colour
compare removed): a gap in the test, which gave either all channels equal or
none; the test now also changes one channel by one, and both are caught. The
driver is `workers/w3/scripts/mutate.py` (not part of the repository).

## What is left (not ported)

`core2/1E7B250.c` (7), `core2/1E7BAB0.c` (9), `core2/1E8CC00.c` (13),
`core2/1EE7960.c` (10), `core2/1EE8100.c` (6), `core2/1EE8860.c` (3),
`core2/1EE8B70.c` (4), `overlays/tr/angler.c` (2), `overlays/su/lights.c` (17),
`overlays/gc/lightsDll.c` (6), `overlays/rt/light.c` (7), `overlays/db/light.c`
(2), and in `core2/1EA1DA0.c` the eight functions listed above. The skeleton
specs `lighting/animator.toml`, `map_lights.toml`, `map_point_lights.toml` and
`vertex_prelight.toml` are untouched (they still have TODO markers); the
umbrella skeleton `lighting.toml` was replaced by `lighting/light_list.toml`.

# Part 2: the map lights and the animator

Status: **partial**. This part covers `bt_render::lighting::map_lights`
(`overlays/gc/lightsDll.c`, 6 functions, and the five wrappers of
`core2/1EA1DA0.c`) and `bt_render::lighting::animator` (`overlays/su/lights.c`,
17 functions), decomp `dd255b2`. `vertex_prelight` (`overlays/db/light.c`, 2) and
`map_point_lights` (`overlays/rt/light.c`, 7) are **not ported**; see "What is
left of part 2".

Verification kind: `snapshot` for both (the mapping's auto suggestion
`command_list` is wrong: nothing here writes a display list).

## Findings: bt_render::lighting::map_lights (from overlays/gc/lightsDll.c)

- **[E]** The wrappers `func_800C90AC`, `func_800C90D0`, `func_800C90F4` and
  `func_800C9128` pass `&D_8012AB00` to the entrypoints 0 to 3; the port passes
  the `LightList`, and the wrapper names are aliases of the same functions
  (`create_light_list`, `free_light_list`, `parse_lights`, `nearest_light`).
  `func_800C911C` returns that address: `light_list_handle` returns the list.
- **[E]** The overlay's initialised data (`D_80800560`, `D_8080056C`,
  `D_80800578`: ambient colour, second colour, direction) is ROM content:
  `MapLightDefaults`, an argument; the spec reads it as `[[rom]]` words. The
  second colour and the colour of the directional light are one array in the
  original (`D_8080056C`).
- **[E]** The temporary vector of reserved light ids (`vector_new(4, 0x10)`)
  is a `Vec`; its heap blocks are not observable.
- **[E]** The record chain of `entrypoint_2` is written as the original's
  `else if` chain with the same short-circuit order, so a record whose tag
  matches but whose payload does not falls through to the next test with the
  stream's one-tag look-ahead (unit-tested).
- **[A]** `func_80800000` calls `entrypoint_1()` without an argument; it frees
  the vector `lights` points to because `$a0` still holds it. Not seen by the
  oracle (it is not compared, below).
- **[A]** The values of the missing `return`s: `entrypoint_1`, `entrypoint_5`,
  `func_800C90D0` and `func_800C90F4` are not compared (the port returns
  nothing). `func_800C9128` is compared and returns the callee's index: the
  wrapper has no `return`, but its `$v0` is `entrypoint_3`'s.
- **[D]** See `decomp_notes.md`: the call without an argument, the K&R `color`
  of `entrypoint_5`, the missing returns.
- **[G, latent]** A tag that no record accepts hangs the parse (`deviations.md`).
- **[Q]** `gclightsDll_entrypoint_0`, `_1`, `_3` and `func_80800000` take
  `lights`, a pointer to the word that holds the vector; the game always
  passes `&D_8012AB00`. They are compared through the wrappers, whose argument
  that is. The runner cannot give an input the address of a state global, and
  an arena copy of the state block would not be the state. The reviewer should
  confirm that comparing through the wrappers is enough.
- **[Q]** `entrypoint_2`, `func_800C90F4` and `func_80800000` (which only
  `entrypoint_2` calls) are ported and unit-tested but not compared: the
  stream reader is `gsmaker`, an overlay that cannot be loaded next to
  `gclightsDll` (all overlays share one window), and a stub would have to
  answer a different value per tag in one call. They are not in the spec; the
  mapping's `rust_notes` say so.

| Function | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800C90AC` (= `entrypoint_0`) | `create_light_list` | 1500 populated | 0 | 0 |
| `func_800C90D0` (= `entrypoint_1`) | `free_light_list` | 1500 populated | 0 | 0 |
| `func_800C911C` | `light_list_handle` | 500 | 0 | 0 |
| `func_800C9128` (= `entrypoint_3`) | `nearest_light` | 1500 populated | 0 | 0 |
| `gclightsDll_entrypoint_4` | `new_light` | 1500 populated | 0 | 0 |
| `gclightsDll_entrypoint_5` | `set_map_secondary_color` | 503 | 0 | 0 |
| `gclightsDll_entrypoint_2`, `func_800C90F4`, `func_80800000_gclightsDll` | `parse_lights`, `reset_light_list` | not compared (unit tests) | | |

## Findings: bt_render::lighting::animator (from overlays/su/lights.c)

- **[E]** The callback table `D_80800A00` (the update and finish function per
  kind, function pointers into the overlay's data) is a `match` on the kind:
  `TweenSlot::update` and `finish`. The table names functions of the same TU
  and is code structure; the `update` entry runs the original through the
  table and covers every kind, so the match is checked against the build's
  table. The reviewer should decide whether the table counts as ROM content
  (R-1.10): if it does, the dispatch would have to be read from the ROM.
- **[E]** The 0x3C-byte slot is `TweenSlot { light, elapsed, duration, tween }`
  with a `Tween` enum for the kind and its data. The bytes a kind does not use
  are not modelled; the adapter leaves them alone and the comparison covers the
  whole object, so an unintended write would show. A freed slot keeps its
  light, elapsed time and duration (the original writes the elapsed time
  before the finish function frees the slot).
- **[E]** The pool is `Option<Vec<TweenSlot>>` (`None` is the NULL pointer);
  it grows as the original's `vector_push_back` does (one slot of room, then
  five more), so there is no fixed capacity (R-4.11: the original has none).
- **[E]** `func_80800000_sulights` is private (`LightAnimator::start`) and
  compared through the seven entrypoints that call it.
- **[A]** A pool made by the first tween is a block of the served heap
  (`vector_new(0x3C, 1)`); the adapter reports it with its bytes (header with
  raw heap addresses, one slot, the rest zero). The growth of a full pool is
  not compared: a push beyond the test pool's room is undefined in the
  adapter, and the test pools hold at most seven slots before a push.
- **[A]** `slot->light` is a byte: ids above 255 are truncated and never
  cancelled. The test uses ids 1 to 8 for the starts, and 0 to 300 (and the
  ids of the pool's slots) for the cancel.
- **[D]** See `decomp_notes.md`: `LightPositionState` and `LightMotionState`
  are radii, not positions (this answers the mapping's open question);
  `sulights_entrypoint_1`, `_3` and `_6` have wrong parameter types; four
  functions lack their `return`.
- **[G, latent]** `sulights_entrypoint_9` on a NULL pool; the byte id
  (`deviations.md`).
- **[Q]** A flicker's speed shares the slot field of the duration, and the
  update clamps the elapsed time to it; the flicker resets its own elapsed
  time and never finishes. As ported.

| Function | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_808000D0_sulights` | `TweenSlot::release` | 1500 | 0 | 0 |
| `func_808000D8_sulights` | `TweenSlot::update_color` | 1500 | 0 | 0 |
| `func_80800194_sulights` | `TweenSlot::update_radii` | 1500 | 0 | 0 |
| `func_8080021C_sulights` | `TweenSlot::update_flicker` | 1500 | 0 | 0 |
| `func_80800340_sulights` | `TweenSlot::restart_color_ping_pong` | 1500 | 0 | 0 |
| `func_8080038C_sulights` | `TweenSlot::restart_radii_ping_pong` | 1500 | 0 | 0 |
| `sulights_entrypoint_0` | `LightAnimator::fade_color` | 1500 | 0 | 0 |
| `sulights_entrypoint_1` | `LightAnimator::fade_color_from_current` | 1500 | 0 | 0 |
| `sulights_entrypoint_2` | `LightAnimator::fade_radii` | 1500 | 0 | 0 |
| `sulights_entrypoint_3` | `LightAnimator::fade_radii_from_current` | 1500 | 0 | 0 |
| `sulights_entrypoint_4` | `LightAnimator::flicker_color` | 1500 | 0 | 0 |
| `sulights_entrypoint_5` | `LightAnimator::ping_pong_color` | 1500 | 0 | 0 |
| `sulights_entrypoint_6` | `LightAnimator::ping_pong_radii` | 1500 | 0 | 0 |
| `sulights_entrypoint_7` | `LightAnimator::cancel` | 1500 | 0 | 0 |
| `sulights_entrypoint_8` | `LightAnimator::free` | 1500 | 0 | 0 |
| `sulights_entrypoint_9` | `LightAnimator::update` | 1500 | 0 | 0 |
| `func_80800000_sulights` | private `LightAnimator::start`, through the entrypoints | | | |

All cases are built by the oracle test (`tests/render_lighting_maps.rs`): a
light vector with three to seven lights, and a pool that is missing in a
quarter of the cases or has up to seven slots of every kind, with elapsed
times at 0, half, just below and at the duration. No case ends in a trap or
is undefined.

## Mutation check

89 mutants of `map_lights.rs` (26) and `animator.rs` (63): every comparison,
boundary, constant, flag value, write, order, sign and loop bound of the
compared functions, each run against the whole oracle test (driver
`workers/w3/scripts/mutate.py`, not part of the repository). Results of the
first run: 68 caught, 4 did not build (a non-exhaustive match: caught by the
compiler), 2 snippets missed the source (rerun), 15 survived. Of the
survivors:

- 3 were gaps in the test and are closed: the lights were removed from the
  list by `create_light_list` and `free_light_list` without a case that had
  lights (the adapter now also checks that the list is empty afterwards and
  `create_light_list` runs on populated cases), and `nearest_light` had no
  two equally near lights (now one case in three has them); two `<` to `<=`
  mutants of the duration bound in the ping-pong entrypoints needed a duration
  of exactly 0.001 (the populated cases now draw 0, 0.001, just below and 0.002
  in one case of three). All closed ones are caught by the rerun.
- 6 are equivalent: a no-op line; `duration <= MIN_DURATION` in the fade and the
  flicker (equal gives the same value 0.001); `elapsed >= duration` for the
  clamp (assigns the same value); cancel without the `Free` check (a free slot
  is released again); and `next_unit() >= 0.5` (differs only when the draw is
  exactly 0.5, 1 in 8 million: not seen, an unreachable-by-sampling gap).
- 1 is a gap that cannot be closed here: the light byte truncated to 7 bits
  instead of 8 shows only for ids above 127, and the test vectors have room
  for eight lights. Marked as an assumption above.

The rerun of the closed gaps: 6 of 7 caught, the seventh is the `>= 0.5`
mutant.

## What is left of part 2

- `bt_render::lighting::vertex_prelight` (`dblight_entrypoint_0`, `_1`) and
  `bt_render::lighting::map_point_lights` (`func_80800000_rtlight` to
  `rtlight_entrypoint_2`) are not ported. The skeleton specs
  `vertex_prelight.toml` and `map_point_lights.toml` are untouched. Notes for
  whoever ports them: `dblight_entrypoint_0` is plain integer maths over a
  vertex array and a section (a model object in the arena plus the
  `func_800B2190` base, which the original runs for real) and can be compared
  as it is. `dblight_entrypoint_1` calls `_dbvtxnormal_entrypoint_0` (another
  overlay; I18 `per_arg` on the vertex index would give an object per
  vertex) and the predicate searches `func_800C8760` and `func_800C878C`
  (`LightList::find_first`, `find_next`), whose predicate is chosen from the
  function-pointer table `D_8011A9C0`: the original side runs it, the Rust
  side needs the predicate for `(0, 4)` as an argument. `rtlight_entrypoint_2`
  needs the same searches with `(2, 2)`, `func_800E3DC0` (ported:
  `short_box_is_visible`, with the camera state) and the scratch list
  `D_80135550`, and `rtlight_entrypoint_1` builds a block from `heap_alloc`
  (the served heap) over the model's vertex list.

## Changes outside the new modules

- `light_list.rs`: `LightList::clear_lights` (empties the vector, for
  `map_lights`); nothing else.
- Foundation (`gfx/*`, `address.rs`, ...): no additions.
- Runner repository: `port_tests/src/render_lighting_maps.rs` and
  `render_lighting_animator.rs` (adapters; the animator adapter uses the
  light-vector helpers of the first), `port_tests/tests/render_lighting_maps.rs`
  (two tests), `lib.rs`.
