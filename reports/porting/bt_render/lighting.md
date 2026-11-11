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

# Porting report: bt_render::lighting, part 3 (the light set, the vertex lighting modes and the player's lighting)

Status: **ported and compared** except one function (`func_8010F070`, deferred). The unit covers eight
TUs (decomp `dd255b2`): `core2/1E8CC00.c` (the light set, 13 functions), `core2/1EE7960.c` (the
directional mode, 10), `core2/1EE8100.c` (the point-light mode, 6), `overlays/tr/angler.c` (2),
`core2/1EE8B70.c` (the additive glow, 4), `core2/1EE8860.c` (the environment map, 3),
`core2/1E7B250.c` (the floor tint, 7) and `core2/1E7BAB0.c` (the player's light query, 11 with the K&R
`func_800A25DC` that the dossier and the skeleton miss): 56 functions in all. **53 are ported and
compared against the original**, 1 is deferred, 2 are dropped (the heap defragmentations,
`func_8010E358` and `func_800A266C`; D-20). The brief counted 54: it took 9 functions for
`1E7BAB0.c`, 10 for `1EE7960.c`.

Verification kind: `snapshot` for all (the mapping's auto suggestion `command_list` is wrong for this
unit: nothing here writes a display list; the modes write the colours of a model's vertices and the
light state). Module files: `crates/bt-render/src/lighting/light_set.rs`, `directional.rs`,
`point_lights.rs` (with the Angler's overlay), `glow.rs`, `environment_map.rs`, `player.rs` and
`model_target.rs` (what the modes read of the model). Specifications:
`verification/specs/bt_render/lighting/models.toml` and `angler.toml` (overlay `trangler`), generated
by `workers/w8/scripts/gen_spec.py`; adapters `port_tests/src/render_lighting_models.rs` and
`render_lighting_angler.rs`, test `port_tests/tests/render_lighting_models.rs`.

## Findings: bt_render::lighting (from core2/1E8CC00.c, 1EE7960.c, 1EE8100.c, 1EE8B70.c, 1EE8860.c, 1E7B250.c, 1E7BAB0.c, overlays/tr/angler.c)

- **[E]** The light set (`1E8CC00.c`) is a struct with the room of the heap block (`capacity` entries,
  also the ones behind the cursor), and the cursor and the end pointer as entry indices. Nothing
  grows. The stale content of a slot (what `func_800B3390` hands out) is the stale content of the
  block, so the compared object bytes cover it. Equivalent because the callers only reach entries
  through the cursor and the end.
- **[E]** The three copies of the sorted insertion (`func_800B3390`, `func_8010E81C`,
  `func_8010F280`: nearest first by an `f32`, brightest first by an `s32`) are one generic function
  (`reserve_sorted`) with the break condition as an argument; each original is compared on its own
  entries of the specification.
- **[E]** The Angler's overlay (`overlays/tr/angler.c`) is not a copy: `PointLights::gather` and
  `PointLights::begin` take the pinned light as `Option<LightId>`. `func_8010EACC` and
  `func_8010EECC` are the case `None`; `func_80800000_trangler` and `trangler_entrypoint_0` the
  case `Some` (the second unpacks its argument, whose high half is a `u16`, so `abs` does nothing
  there). Both overlay entries are compared against the overlay (`angler.toml`).
- **[E]** The `model` argument of the lighting callbacks is the render context (`D_8012C948`); the
  port takes a `RenderContext` and a `LightingTarget` (the context, its address word and the bounds of
  the vertex block). The vertex block, the normals and the packed vertices are slices that the caller
  resolves; the point and glow modes take a vertex slice whose length is the vertex count, and the
  glow mode takes the dirty bit (bit 0 of the block's count word, see D below) as a `&mut bool`.
- **[E]** The matrix stack the callbacks push to and pop from (`func_800DF900`, `mlMtxPop`) is an
  argument (`&mut MatrixStack`), the inverse draw transform is `apply_inverse_of_draw_transform`
  of `bt_render::model::settings` (ported).
- **[E]** The light set of the player's query keeps the word of its block (`OwnedLightSet::word`):
  the model renderer's callback argument is the set's address. The caller of `set_active` and
  `configure_for_map` passes the word of the block a new set gets.
- **[E]** The per-map tables (`D_80119260`, `D_80119270`) are ROM content: arguments
  (`&[i16]`, `&[LightQueryMapRow]`); the oracle reads them from the build.
- **[E]** `func_8010E810` (the address of the draw state) is `PointLights::state`: the Rust callers
  hold the state.
- **[E]** `func_800A25D0` and the other K&R and argument-less functions take their blocks (category D).
- **[E]** `func_800B3494` returns the count of entries and `func_800B3748` the result of
  `func_800B36C0`: the C declares both `void` but ends with a call, and callers read `$v0`.
- **[A]** A fresh light set is zeroed (the heap block of the original holds whatever was there).
  Only `func_800B3390`'s caller could read the stale slot, and every caller writes the whole slot. The
  oracle's served heap is zeroed too, so this is the assumption, not a verified fact.
- **[A]** The adapter maps the port's panic "the pinned light has room" to the original's stop
  `BadAddress { addr: 36, access: Write }` (the write of -1.0 through the NULL result of
  `func_8010E924` to `+0x24`): an equivalence of two stops, written in the adapter.
- **[A]** A light set whose entries are all zero (the generator draws special values for fields) has a
  sum of weights of 0, and `func_8010E070` stops (0 times infinity): port and original stop in all such
  cases (93 of 301 for `DirectionalLighting::begin (copy)` in the last run before the input bytes grew).
  A light exactly at the lit position stops `func_800B3494` in the same way (13 cases); the port's panic
  message contains "out of range", which the harness reads as a float trap.
- **[A]** The branch `limit >= 3` of `func_800A21C8` cannot be reached with the build's table (its
  rows allow 0, 1 or 2 lights); the oracle compares the branch only where the map is not in the
  table and `claimed_count() > 0` (limit 2, disabled). The branch is kept as in the original.
- **[A]** The vertex-light modes assume the arrays they are given are as long as the vertex count:
  the original reads and writes behind them otherwise (the oracle keeps the counts in the room).
- **[D]** `func_800DF8D4()` is called without an argument by `func_8010E2C4`, `func_8010EECC`,
  `func_8010EF70`, and it reads the words at `+0x20` and `+0x34` of the render context (bone matrices
  and animation block); the decomp names them zones and a section. `func_800B3494`, `func_800B3748`,
  `func_800B38A8`, `func_800B38C8`, `func_800A25D0`, `func_800A25DC`, `func_800A2314` and
  `func_800A235C` have prototypes that hide what they take and return (`decomp_notes.md`).
  `LocalLight` of `1EE8100.c` is 0x28 bytes, not the catalogue's `SceneLight`.
- **[G, unknown]** The end pointer of a light set and the limit of the point and glow buffers are not
  checked against the room; the port panics (`deviations.md`).
- **[G, latent]** The Angler's pinned light writes through a possibly NULL result; a light exactly at
  the lit position stops the console (`deviations.md`).
- **[Q]** `func_8010F070` (the per-batch environment-map coordinates) waits for the hand-written
  `core2/1EEFCA0` (`func_801164E0`, `func_8011649C`, module `bt_render::model`) and the scratch pool
  `func_80100480` of `core2/1EDCA30`. Deferred (`deferred.toml`).
- **[Q]** Names the port could not confirm from the callees (bt_game, wave 4): the methods of
  `FloorTintEnvironment` (`top_state_has` is `func_80091E80(player, 4)`, `floor_class` is
  `func_800F40EC`, `has_floor` is `func_800965C8`). The tint modes are named by their effect (0 white,
  1 floor range from 50, 2 the maps of `D_80119260`, 3 held).
- **[Q]** The type catalogue: the entry of a light set's entry is the existing `SceneLight`
  (`light_set::SceneLight`); `types.toml` carries a complete copy of it with the third field renamed
  from `range` to `distance` (the three views call it distance or weight) and `1E7BAB0.c:LocalHit` as a
  third view. `LocalLight` of `1EE8100.c` is another record (0x28 bytes): `ModelSpaceLight`.
  `PackedVertex` (module `bt_render::model::vertex_instances` in the catalogue) lives in
  `bt_render::lighting::model_target` until that module is ported.
- **[Q, answered at integration]** The functions `func_8010E358` and `func_800A266C` are now
  mapped to `none::replaced_by_std` (`func_800B38E8` already was).
- **[Q]** `D_8013709C` has room for 9 entries and `D_80137250` for 5 (the space before the next symbol
  of the build); the callers' limits are not known (the callback argument of the actors). Whether a
  limit above them is reachable decides the G rows above.

## Functions

All with `snapshot`. Cases: 300 random cases of the generator (decoded from 64 KB of bytes each, so
that the objects of the inputs are filled too) and the harness' one base case, completed by the test
(the light vector, the light sets with sorted entries and a cursor and end, the draw states with their
cursor and limit, matrices near the identity, light ids, limits and keys taken from the case, and the
degenerate inputs that matter forced: a light exactly at the reach of a model or at the lit position,
a vertex exactly at a light's reach, the zero direction, a sum that makes the product exactly 256).
Traps are stops of the console (float-to-int, 0 times infinity) that port and original both made. The
harness draws a special value of an array element with a chance of 1 in 4 and does not enumerate the
combinations for arrays, so the entries do not rely on them.

| Function | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800B3310` | `LightSet::new` | 303 | 0 | 0 |
| `func_800B3370` | `LightSet::release` | 301 | 0 | 0 |
| `func_800B3390` | `LightSet::reserve_slot` | 305 | 0 | 0 |
| `func_800B3494` | `LightSet::gather` | 301 | 0 | 0 |
| `func_800B36C0` | `LightSet::push` | 348 | 0 | 0 |
| `func_800B3748` | `LightSet::add_directional_light` | 301 | 0 | 0 |
| `func_800B3784` | `LightSet::len` | 301 | 0 | 0 |
| `func_800B37A4` | `LightSet::entries` (the out pointers) | 301 | 0 | 0 |
| `func_800B37B8` | `LightSet::copy_ambient_to` | 301 | 0 | 0 |
| `func_800B37E4` | `LightSet::copy_from` | 301 | 0 | 0 |
| `func_800B388C` | `LightSet::set_limit` | 303 | 0 | 0 |
| `func_800B38A8` | `LightSet::set_ambient` | 302 | 0 | 0 |
| `func_800B38C8` | `LightSet::set_ambient_to_map_color` | 301 | 0 | 0 |
| `func_8010EF70` | `EnvironmentMap::begin` | 301 | 0 | 0 |
| `func_8010F270` | `EnvironmentMap::end` | 301 | 0 | 0 |
| `func_8010E810` | `PointLights::state` | 301 | 0 | 0 |
| `func_8010E81C` | `PointLights::reserve_entry` | 305 | 0 | 0 |
| `func_8010E924` | `PointLights::add_light` | 301 | 0 | 0 |
| `func_8010EACC` | `PointLights::gather` (2 entries: full context, position only) | 2 x 301 | 0 | 0 |
| `func_8010EECC` | `PointLights::begin` (2 entries) | 2 x 301 | 0 | 0 |
| `func_8010EBE4` | `PointLights::shade` | 301 | 0 | 0 |
| `func_80800000_trangler` | `PointLights::gather` with a pinned light (2 entries) | 2 x 301 | 0 | 0 |
| `trangler_entrypoint_0` | `PointLights::begin` with a pinned light (2 entries) | 2 x 301 | 0 | 0 |
| `func_8010F280` | `Glow::reserve_entry` | 302 | 0 | 0 |
| `func_8010F384` | `Glow::gather` (2 entries) | 2 x 301 | 0 | 0 |
| `func_8010F68C` | `Glow::apply` | 301 | 0 | 0 |
| `func_8010F950` | `Glow::begin` (2 entries) | 2 x 301 | 0 | 0 |
| `func_8010E070` | `DirectionalLighting::prepare` | 301 | 0 | 0 |
| `func_8010E204` | `DirectionalLighting::gather` | 301 | 0 | 0 |
| `func_8010E2C4` | `DirectionalLighting::begin` (2 entries: gather, copy) | 2 x 301 | 82 | 0 |
| `func_8010E334` | `DirectionalLighting::create_light_set` | 301 | 0 | 0 |
| `func_8010E390` | `DirectionalLighting::free_light_set` | 301 | 0 | 0 |
| `func_8010E3B8` | `DirectionalLighting::light_set` | 301 | 0 | 0 |
| `func_8010E3C4` | `DirectionalLighting::direction_in_bone_space` | 301 | 0 | 0 |
| `func_8010E4C4` | `DirectionalLighting::light_vertices` | 301 | 0 | 0 |
| `func_8010E7F4` | `DirectionalLighting::end` | 301 | 0 | 0 |
| `func_800A1960`, `func_800A21C0` | `floor_tint_size`, `light_query_size` | 301 each | 0 | 0 |
| `func_800A1968` | `FloorTint::sample_floor_color` (2 entries: active, inactive) | 302, 305 | 0 | 0 |
| `func_800A1F0C` | `FloorTint::rounded_color` | 301 | 0 | 0 |
| `func_800A1F78` | `FloorTint::init` (6 entries: random map, the 5 maps of the table) | 6 x 301 | 0 | 0 |
| `func_800A2018` | `FloorTint::set_mode` | 306 | 0 | 0 |
| `func_800A2058` | `FloorTint::frame_hook` | 301 | 0 | 0 |
| `func_800A2060` | `FloorTint::update` | 301 | 0 | 0 |
| `func_800A21C8` | `PlayerLightQuery::configure_for_map` (10 entries: random map, 9 maps of the table) | 10 x 301 | 0 | 0 |
| `func_800A22A8` | `PlayerLightQuery::disable` | 301 | 0 | 0 |
| `func_800A22C8` | `scale_color_by_tint` | 309 | 0 | 0 |
| `func_800A2314` | `PlayerLightQuery::set_ambient` | 302 | 0 | 0 |
| `func_800A235C` | `PlayerLightQuery::update` | 301 | 0 | 0 |
| `func_800A2534` | `PlayerLightQuery::begin_frame` | 301 | 0 | 0 |
| `func_800A2540` | `PlayerLightQuery::prepare_draw` | 302 | 0 | 0 |
| `func_800A25D0` | `PlayerLightQuery::active_flag` | 301 | 0 | 0 |
| `func_800A25DC` | `PlayerLightQuery::set_active` | 303 | 0 | 0 |

The stubs of the player/floor queries of `bt_game` (wave 4): `func_80091E80`, `func_8009C128`,
`func_80096364`, `func_80096628`, `func_80096604`, `func_800965E0`, `func_800962D4`, `func_800965D4`,
`func_80106790`, `_subaddiefade_entrypoint_9`, `func_800F40EC`, `func_800965C8`, `func_800EA05C`,
`func_80092B8C`; the log of their calls (callee, arguments, order) is compared. Everything else runs
for real: the light list, the vector library, the matrix stack, the model settings.

## Mutation check

200 mutants of the port (`crates/bt-render/src/lighting/*.rs`): every comparison and its boundary, the
flag, shift and scale constants, the order of operations, a removed store or copy, the capacities, the
direction of the sort, the copied channel, the arguments of the stubs. One change at a time, each run
against the entries of the changed module (all entries for `light_set.rs`) in `render_lighting_models`.
The driver (`workers/w8/scripts/mutate2.py`) is not part of the repository.

**193 caught, 7 survived**; the build of two mutants failed first (a literal that needed a type) and
they were rerun. The survivors:

| Mutant | Why it survives |
|---|---|
| `LightSet::gather`: `distance <= radii[0]` to `<` | equivalent: at equality the fade factor is `1 - 0 * x = 1.0` and the colour times 1.0 is the colour the first branch copies |
| `PointLights::shade`, `Glow::apply`: `inner < distance` to `<=` | equivalent: at equality the attenuation is `0x4000` and `(0x4000 << 16) >> 14` is the `0x10000` of the other branch (the glow's `0x4000 << 2` likewise) |
| `DirectionalLighting::gather`: `limit < 0` to `<= 0` | equivalent: with a limit of 0 the end pointer is 0, so the push of the directional light finds no room |
| `DirectionalLighting::light_vertices`: `value > 0` to `> 1` | equivalent: a dot product of 1 adds `(1 * colour) >> 15`, which is 0 for a colour below 32768 |
| `FloorTint::update`: `*channel < goal` to `<=` | equivalent: at equality the step adds 40 and the clamp returns the channel to the goal |
| `PlayerLightQuery::configure_for_map`: `limit >= 3` to `> 3` | the build's table allows 0, 1 or 2 lights, so the oracle never reaches a limit of 3; the unit test `a_limit_of_three_or_more_is_two` catches the mutant (checked) |

Gaps the mutation check found and the test now closes (the first run had more than thirty survivors): colours that
saturated the clamp (the draw states now get small colours in three quarters of the cases, and the
exact sum that makes a product 256), directions of length below 1 in the light sets (the directional
mode truncates them to 0; the sets now hold directions up to 256), the bone and animation words of
the render context (always 0 in the random cases), the equality of a distance with a light's reach
(placed exactly), a vertex at the squared reach of a light and at a distance of 1, buffers filled up to
their capacity, the stubs of the floor (the height, flags, class, height above the floor and colours
are now fixed per branch; a degenerate triangle, a position orthogonal to an edge, a first and third
colour that are equal), the position of the player near the lights, the input objects of the cases
(the byte stream was too short for them: most struct inputs were zero) and the zero direction.
B-10: the special values just above the smallest normal float are on for all entries except those
of eight functions (see `deviations_sec5.md`), where they showed a difference.

## B-10

The special values just above the smallest normal float are on for all entries except eight (the begin
and gather functions of the point and glow modes and the Angler's overlay, `func_8010EF70`,
`func_8010E3C4`), where they showed differences: a subnormal scale, position or direction gives
subnormal products or a conversion that stops the PC where the console continues (or the reverse).
Judged unreachable through the callers (a draw's scale is a model scale, positions are world
coordinates, directions are unit vectors); the row is in `deviations_sec5.md`.

## Not ported

- `func_8010F070` (deferred, see above).
- `func_8010E358`, `func_800A266C` (heap defragmentation), `func_800B38E8` (mapped to `none::replaced_by_std` already).

# Part 4: the map's point lights and the pre-lighting

Status: **ported and compared**. This part covers `bt_render::lighting::vertex_prelight`
(`overlays/db/light.c`, 2 functions) and `bt_render::lighting::map_point_lights`
(`overlays/rt/light.c`, 7 functions), decomp `dd255b2`, and a small new module,
`bt_render::lighting::light_section`, the borrowed view of the model's light
section that both overlays read. All 9 functions are ported and compared; nothing
is deferred.

Verification kind: `snapshot` for both (the mapping's auto suggestion
`command_list` is wrong: nothing here writes a display list).

## Findings: bt_render::lighting::vertex_prelight and ::map_point_lights

- **[E]** The light section is one block with four views in the decomp
  (`LightMesh1400`, `RtSrc`, `RtLightGrid32_*`); the port has one view,
  `LightSection`, with a checked constructor (`SectionTooShort`). `LightMesh1400::offset`
  is the cell count (the index list starts behind the cell table).
- **[E]** The grid block is an owned `PointLightGrid` (cells, records, and a copy of
  the section's placement, `GridBounds`, instead of the pointer to the section);
  the free is `PointLightGrid::release`. The vertex list is the slice
  `&mut [N64Vertex]` (`func_800B2190` is the address of its first vertex).
- **[E]** The scratch list `D_80135550` is a `CellScratch` that the caller owns
  and passes in, with the capacity 150 as a constant and the cut at 150 as in the
  original; its leftover entries and its NULL end pointer before the first
  collection are modelled, because the oracle compares the global.
- **[E]** The visibility test `func_800E3DC0` is a closure `(cell index, min, max)`
  (the game passes `camera::current::short_box_is_visible` with the current
  view). The cell index is there so that the adapter can say where the corners
  lie in the grid block; the game ignores it.
- **[E]** The normals of `dblight_entrypoint_1` (`_dbvtxnormal_entrypoint_0`, another
  overlay) are a function from the vertex index to three signed bytes.
- **[E]** `fixed_light_position` and `fixed_light_radii` write their results into
  an out array one component at a time: the third conversion of
  `func_808005AC_rtlight` can stop the console after two were written, and the oracle
  compares the array after a trap (the first version returned an array and
  differed on 19 of 300 cases: the oracle found it).
- **[A]** Memory the original leaves unwritten (the fields of an empty cell besides
  `dirty`, the sums before the first frame) is zero in the port; the oracle serves
  zeroed heap memory, so it cannot see a difference. Nothing reads them before they
  are written.
- **[A]** A section is consistent (strides and last cell fit the cell count, records
  inside the vertex count, a map has fewer than 32768 vertices and cells, so the
  `u16`/`s16` views of `first`, `count` and the cell count agree); the port panics
  otherwise where the original reads outside the block.
- **[A]** One value of `func_800E3DC0` per case: the harness gives every call of a
  stub in a case the same value, so a case sees all dirty cells visible or none
  (two entries of `rtlight_entrypoint_2`). A case with some cells visible and some
  not is not reached; the logic involved is one `continue`. The function itself is
  compared in `camera/current.toml`.
- **[A]** A light id above 255 is stored truncated in the `u8` slots (see
  `deviations.md`); the oracle's lights have ids 1 to 7.
- **[A]** The predicate of the searches: index 0 of the table `D_8011A9C0` is
  `func_800C8594` (flags AND mask) and index 2 is `func_800C8560` (changed and flags
  AND mask). The original runs the real table; the port passes the matching
  predicate. This makes `LightList::find_first` and `find_next` compared
  transitively with predicates 0 and 2 (part 1 had left them uncompared because it
  assumed the runner could not follow the table: it can, under `allow`, when the
  table is in the build's data). Predicate 1 (`func_800C8588`) is not reached.
- **[D]** See `decomp_notes.md`: four views of the section, three of the cell, two
  of the record, the unused third argument, the mapping's wrong "asm-only" note
  (the C exists and is a different pass from `rt/light.c`).
- **[G, latent]** See `deviations.md`: the unchecked cell index, the `u8` slots, the
  wrapping squared distance, a cell size of 0.
- **[Q]** The caller of `PointLightGrid::update` must pass the current view's
  visibility closure and the same `CellScratch` for the grids of both layers (or
  one each; the contents are dead between calls). Where the grid lives (`world::scene`
  or the renderer) is the mapping's Q-5.

| Function | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `dblight_entrypoint_0` | `vertex_prelight::apply_tint` | 1500 populated | 0 | 0 |
| `dblight_entrypoint_1` | `vertex_prelight::bake_static_lights` | 1500 populated | 0 | 0 |
| `func_80800000_rtlight` | `GridBounds::cell_coordinates` | 500, and the zero strides apart | 0 | 0 |
| `rtlight_entrypoint_0` | `PointLightGrid::release` | 500 | 0 | 0 |
| `rtlight_entrypoint_1` | `PointLightGrid::build` | 1500 populated | 0 | 0 |
| `func_8080036C_rtlight` | `PointLightGrid::collect_overlapping_cells` | 1500 populated (a quarter with up to 216 cells, so that the list of 150 fills) | 32 | 0 |
| `func_80800544_rtlight` | `fixed_light_position` | 1500 populated | 0 | 0 |
| `func_808005AC_rtlight` | `fixed_light_radii` | 1500 populated | 11 | 0 |
| `rtlight_entrypoint_2` | `PointLightGrid::update` | 2 x 1500 populated (cells visible, and none) | 57 and 29 | 0 |

The cases are built by `tests/render_lighting_points.rs` of the runner (the section,
the vertex list and the grid block are buffers of the case; the light vector is
built as for `map_lights`). A stride of 0 stops the original in a division and the
port panics; the harness compares the text of the outcome, so
`division_by_zero_stops_both` compares the two ends. B-10: no entry switches the
special values off; the oracle sees no subnormal difference.

## Mutation check

250 mutants of `map_point_lights.rs` (173), `vertex_prelight.rs` (61) and `light_section.rs`
(16): every comparison, boundary, constant, loop bound, write, order, index and
width of the ported functions, each run against the whole oracle test (driver
`workers/w3/scripts/mutate_points.py`, not part of the repository, on a copy of
both repositories). First run: 227 caught, 21 survived, 2 snippets missed the
source after `rustfmt` (rerun: both caught). Of the survivors:

- 3 were gaps and are closed, all caught by the rerun: the white-tint test on
  channel 1 (the test only varied channel 2: now any channel); the byte order of the
  section's vertex count (the adapter returned `undefined`, which the driver
  skipped: an undefined populated case is now a mismatch); and
  `radius[0] + 1 < dist` in the falloff (a light one unit beyond the inner sphere:
  a placement with a squared distance of inner * inner + 1 is now generated).
- 14 are equivalent: the four clamps `<` to `<=` in the cell range (the assigned
  value is the same); the order of the three position writes (no trap among them);
  `slots[..]` for `slots[first_used..]` (the slots before are 0 and skipped);
  `>= 0xFF` for `>= 0x100` in both clamps (255 either way); `radius[0] <= dist`
  (the falloff there is 0x4000, scale 0x10000, as the full scale); `n_dot_l <= 0`
  (a zero cosine adds 0); `dist < radii[0]` (the falloff there is 1.0); the shifts of
  the tint and of the colour sum with another signedness (the low byte or the `i16`
  store is the same); `saturating_add` for the sum (cannot overflow); the shift of
  the falloff product as unsigned (same after the later wrap, unreachable
  overflow); the removed `assert` in `LightSection::cell` (callers stay in range).
- 1 is a sensitivity limit: `NORMAL_SCALE` one digit lower (0.007874014): a change of
  one unit in the last place of a factor that is truncated afterwards. Not seen in 1500
  cases; the constant is the C literal (a value two digits higher is caught).

## What is left of part 4

Nothing is deferred. Open for the author: Q-5 (where the grid lives).

## Changes outside the new modules

- Port repository: `lighting.rs` (three `mod` lines and the module doc),
  `lighting/light_section.rs` (new), `lighting/vertex_prelight.rs`,
  `lighting/map_point_lights.rs`, the two specs.
- Foundation (`gfx/*`, `address.rs`, ...): no additions.
- Runner repository: `port_tests/src/render_lighting_points.rs` and
  `render_lighting_prelight.rs` (adapters), `port_tests/tests/render_lighting_points.rs`
  (three tests), `lib.rs` (two `pub mod` lines; no registry entry, the coordinator adds
  them).
