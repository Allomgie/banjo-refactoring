# Plan 5d-3 U5: `world::environments::jolly_rogers_lagoon::{piglets_pool, map_sections}` (from `ch/poolkids.c` (the pool controller), `gc/mapsects/_lagoonbot.c`, `_lagoonmid.c`, `_lagoontop.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions and group-wide questions: `ufo_interior.md` §0, §11.

## 1. Summary

`piglets_pool`: the controller of the piglets' pool (the third kind of
`poolkids.c`; the piglets are 5c-3's). The pool has two map mesh layers:
the dirty water (gone once `POOL_CLEANED`) and the cold water (gone once
`POOL_WARMED`). In the cleaning cutscene (0x2A) the dirty layer fades out
over 4 seconds; in the warming cutscene (0x29) the cold layer over 2.1
seconds of a 6-second countdown with steam; the vertex alphas are scaled
by a mesh visitor while the layer is in view. `map_sections`: the
lagoon's three maps' section set-ups and per-frame hooks (4d L7): which
sections are drawn and which show the water's translucent layer, by the
camera's place and pitch. The bottom and middle maps run one code with
their own content (R-param, N-9); the top map has its own.

## 2. Contract (ids C…)

No random draw, no wrap in either module. One stop point: the visitor
(C5) converts each alpha product to an integer (`truncate_to_i32`) before
its first store; the factors are in 0..1, never NaN (§9).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chpoolkids_entrypoint_2` | – | – | none | – | none | – | – | – |
| C2 | `func_80800B68` (update) | block 0 (T2) | `section_drawn` → the loop sound (on while dirty, or off with the handle); fade 1: countdown, `cleaned` remap(4 → 0), done → clean, none; fade 2: countdown, C6, `set_map_part(3, 1)`, `warmed` remap(2.1 → 0), done → warm, none; a layer left: groups(1), cold not warm and `box_in_view` → `visit_mesh(1, PoolLayer)`; dirty likewise with 2 | none | – | none | – | – | sound |
| C3 | `func_80800D3C` (message) | – | `ACTIVATED` → C4, 1; else 0 | none | – | none | – | – | – |
| C4 | `func_80800D74` (K&R) | block 0 | the section; amounts 0; flags 0x166, 0x167 (both in the ending); cutscene 0x2A runs → fade 1, countdown 4, `keep_active`; else 0x29 → fade 2, countdown 6, `keep_active`; clean / warm by amount = 1; `set_map_part(3, 0)`, `set_map_part(2, !clean)`; the two layers' bounds (`mesh_bounds`); `create_mesh_effect_as(groups, 0x8D, layer, 1)` × 2 | none | – | none | – | – | – |
| C5 | `chpoolkids_entrypoint_3` (visitor) | the controller's block (by marker) | layer 1: alphas × (1 − warmed); 2: × (1 − cleaned) | `truncate_to_i32` of each product (no store before the first) | the byte stored | none | layers 1, 2; others nothing | the marker → block | – |
| C6 | `func_808011A8` (K&R) | – | emitter 0x23; one run at the ROM point (scale × 1.15) | none | – | none | – | – | – |
| C7 | `gcmapsects_lagoonbot_entrypoint_0`, `gcmapsects_lagoonmid_entrypoint_0` | the map's sections | `reserve_sections(4)`; four `add_section` rows; three links; per section no sky, no translucent; `set_section_hook(part)`; `set_vertex_set_mask(2)` | none | – | none | parts bottom, middle | – | – |
| C8 | `gcmapsects_lagoonbot_entrypoint_1`, `…mid…_1` (hook) | `translucent_visible` | camera pose; pitch and yaw (bt_core); F8's `update_translucent` | none | – | none | – | – | – |
| C9 | `gcmapsects_lagoontop_entrypoint_0` | sections | `reserve_sections(5)`; five rows; four links; two sections no sky / translucent; the hook | none | – | none | – | – | – |
| C10 | `gcmapsects_lagoontop_entrypoint_1` (74 lines) | records' flags (DRAWN, HOLDS_POINT), `translucent_visible` | camera; `hide_unless_seen` on records 1, 0, 4, 2, 4 by three sphere tests; `update_translucent`; record 0 holds the point → record 1 holds it | none | – | none | – | the records (4d L7) | – |

## 3. State

Pool: data block 0 (T2); the loop sound's handle (the actor's +0x5F).
Map sections: 4d L7's `MapSections` (records, `translucent_visible`); no
state of their own; content in `MapSectionsData`.

## 4. Types (ids T…)

- **T1** `LayerBounds { low: [i16;3], high: [i16;3] }` (L6's bounds pair).
- **T2** `PoolState { section, fade: PoolFade, countdown, countdown_start
  [no reader, O10], cleaned, clean: bool [O1], dirty_bounds, warmed, warm:
  bool [O1], cold_bounds }`.
- **T3** `PoolFade { None, Cleaning, Warming }` [O2: 0, 1, 2; the C's `s16`].
- **T4** `PoolLayer { Cold = 1, Dirty = 2 }` (the visitor's layer; O2:
  other ids do nothing).
- **T5** `literals::{POOL_CLEANED, POOL_WARMED, CLEANING_CUTSCENE,
  WARMING_CUTSCENE, STEAM_PART, DIRTY_PART, LAYER_EFFECT, STEAM_EMITTER}`
  (5c-3's N1 names, Q-5d3-4).
- **T6** `MapSectionsData { top, mid, bottom: PartSections }`,
  `PartSections { sections: Vec<SectionRow>, links, without_sky,
  view_tests: Vec<ViewTest>, translucent_centre }` (K6, ROM content).

## 5. Functions (ids F…)

Declarations: `src/jolly_rogers_lagoon/piglets_pool.rs`, `map_sections.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chpoolkids_entrypoint_2` | `piglets_pool::info` / `entry` | pub fn | C1 | fixed |
| F2 | `func_80800B68` | `update` with `run_fade` | hook | C2 | fixed |
| F3 | `func_80800D3C` | `on_message` | hook | C3 | fixed |
| F4 | `func_80800D74` | `set_up` | fn | C4 | fixed |
| F5 | `chpoolkids_entrypoint_3` | `fade_layer(layer, state, source, target)` (`MeshVisitor::PoolLayer`) | pub fn | C5 | preferred (Q-5d3-1) |
| F6 | `func_808011A8` | `steam` | fn | C6 | fixed |
| F7 | `gcmapsects_lagoonbot_entrypoint_0`, `gcmapsects_lagoonmid_entrypoint_0` | `set_up_lower(world, part)` (one code, the part's content) | pub fn | C7 | preferred |
| F8 | `gcmapsects_lagoonbot_entrypoint_1`, `gcmapsects_lagoonmid_entrypoint_1` | `hook_lower(world, part)`, helpers `camera_view`, `update_translucent` | pub fn | C8 | preferred |
| F9 | `gcmapsects_lagoontop_entrypoint_0` | `set_up_top` | pub fn | C9 | fixed |
| F10 | `gcmapsects_lagoontop_entrypoint_1` | `hook_top`, helper `hide_unless_seen` | pub fn | C10 | fixed |
| – | (dispatch) | `set_up(world, part)`, `run_hook(world, part)`: what `JollyRogersLagoonWorld::{set_up_lagoon_sections, run_lagoon_section_hook}` (4d L7 P4-15) call | pub fn | – | fixed by L7 |

12 originals (F7, F8 hold two each).

## 6. The cut

Two files. F8 and F10 share `update_translucent` (the height and pitch
tests, then the sphere refill; O7: the same order in the three hooks,
checked). F10's five record tests are one helper `hide_unless_seen(record,
test)` called in the C's order.

## 7. Idioms

- **The bottom and middle maps are the same code** with different data:
  R-param over `LagoonPart` (5-0 N-9), the content per part in
  `MapSectionsData`.
- **The pool's loop sound** is called each frame "on" while dirty; once
  clean only while a handle exists (to stop it).

## 8. Names (ids N…)

- **N8** `cleaned`, `warmed`, `clean`, `warm`, `PoolFade::{Cleaning,
  Warming}`, `PoolLayer::{Cold, Dirty}`, `fade_layer`, `steam`;
  `set_up_lower`, `hook_lower`, `set_up_top`, `hook_top`,
  `update_translucent`, `hide_unless_seen`.

## 9. For the specification and the adapter

- C2: fade 1 and 2 at the countdown's band; each layer in / out of view;
  the section not drawn (nothing).
- C4: the four flag combinations; each cutscene; the ending.
- C5: factors 0, 1 and between; no NaN (the amounts come from remaps of
  finite countdowns).
- C8 / C10: camera heights and pitches at the tests' bands; the sphere
  in / out; record 0 holding / not.
- The adapter derives the block's words and the layer bounds.

## 10. Considered and rejected

- Three separate hook pairs (one per map): the lower two are one code.
- `Option<f32>` fades: the C keeps the amount and the done flag apart.

## 11. Open questions (ids Q-5d3-…)

- Q-5d3-1 (U1): `MeshVisitor::PoolLayer`. Q-5d3-4 (U1): the flag names.
  Q-5d3-6 (U1): `box_in_view`. All answered in U1 (P1-21; P2-27: T5's
  `POOL_CLEANED`, `POOL_WARMED` re-export the T8 constants; P2-31).

## 12. Checks

- [x] All 12 functions read; each once (merged pairs named).
- [x] Contract complete; C5's stop point named.
- [x] Declarations compile.
- [ ] Not checked: 4d L7's record flags beyond DRAWN and HOLDS_POINT.
