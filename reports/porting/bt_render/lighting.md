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
