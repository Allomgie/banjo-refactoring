# Plan 5d-3 U5: `bt_game_content::world::environments::jolly_rogers_lagoon::piglets_pool`, `bt_game_content::world::environments::jolly_rogers_lagoon::map_sections` (from `ch/poolkids.c` (the pool controller), `gc/mapsects/_lagoonbot.c`, `gc/mapsects/_lagoonmid.c`, `gc/mapsects/_lagoontop.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-3 (2026-12-23):** heading and originals named in full
> (12 functions; the tool counts 9 open and 3 "ported", because main's
> `LagoonPart` variants carry the three hooks' aliases: none of the three
> is ported, this unit ports all 12 and moves the aliases, D-W5-104); §2.1 (new) gives main's
> items, `ufo_interior.md` §0.4 the group's. The pool's fade is the kernel
> `ScaleAlpha` (D-W5-100), not a visitor (C2, C5). C2's first test is
> `section_holds_point`. Record:
> `claude-workspace/wave5/coord/plancheck/PC_5d-3.md`.

Group conventions and group-wide questions: `ufo_interior.md` §0, §11.

## 1. Summary

`piglets_pool`: the controller of the piglets' pool (the third kind of
`poolkids.c`; the piglets are 5c-3's). The pool has two map mesh layers:
the dirty water (gone once `POOL_CLEANED`) and the cold water (gone once
`POOL_WARMED`). In the cleaning cutscene (0x2A) the dirty layer fades out
over 4 seconds; in the warming cutscene (0x29) the cold layer over 2.1
seconds of a 6-second countdown with steam; the vertex alphas are scaled
by a mesh kernel while the layer is in view. `map_sections`: the
lagoon's three maps' section set-ups and per-frame hooks (4d L7): which
sections are drawn and which show the water's translucent layer, by the
camera's place and pitch. The bottom and middle maps run one code with
their own content (R-param, N-9); the top map has its own.

## 2. Contract (ids C…)

No random draw, no wrap in either module. One stop point: the kernel
(C5) converts each alpha product to an integer before
its first store; the factors are in 0..1, never NaN (§9).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chpoolkids_entrypoint_2` | – | – | none | – | none | – | – | – |
| C2 | `func_80800B68_chpoolkids` (update) | block 0 (T2) | `section_holds_point(section)` → the loop sound `update_loop_sound_in_range(own, position, dirty, no range)` (while dirty, or off with a handle); fade 1: countdown, `cleaned` remap_cosine_eased(4 → 0), done → clean, none; fade 2: countdown, C6, `set_map_part(3, 1)`, `warmed` remap_cosine_eased(2.1 → 0), done → warm, none; a layer left and the groups of map layer 1 exist: cold not warm and `short_box_is_visible` → `run_mesh_kernel(groups, 1, C5)`; dirty likewise with 2 | none | – | none | – | – | sound |
| C3 | `func_80800D3C_chpoolkids` (message) | – | `ACTIVATED` → C4, 1; else 0 | none | – | none | – | – | – |
| C4 | `func_80800D74_chpoolkids` (K&R) | block 0 | flags 0x166, 0x167; `section_at(position)`; fade none, countdowns and amounts 0; the ending: both flags on; a flag on: its amount 1; cutscene 0x2A runs → fade 1, `cleaned` 0, countdown 4, `reset_activity_radius(everywhere)`; else 0x29 → fade 2, `warmed` 0, countdown 6, the same; clean / warm by amount = 1; `set_map_part(3, 0)`, `set_map_part(2, !clean)`; the two layers' `mesh_group_bounds`; `create_mesh_effect_as(groups, 0x8D, layer, host 1)` × 2 | none | – | none | – | – | – |
| C5 | `chpoolkids_entrypoint_3` (vertex callback) | the controller's `warmed`, `cleaned` | layer 1: the kernel `ScaleAlpha(1 − warmed)`; 2: `ScaleAlpha(1 − cleaned)` | the kernel's conversion of each product (no store before the first) | the byte stored | none | layers 1, 2; others nothing | the C is called back with the marker, the port computes the factor first | – |
| C6 | `func_808011A8_chpoolkids` (K&R) | – | `move_slot_emitter(0x23)`; one `run_particle_script` at the ROM point (scale × 1.15) | none | – | none | – | – | – |
| C7 | `gcmapsects_lagoonbot_entrypoint_0`, `gcmapsects_lagoonmid_entrypoint_0` | the map's sections | `reserve_sections(4)`; four `add_section` rows; three `link_sections`; per section `set_section_wants_sky(0)`, `set_section_shows_translucent(0)`; `set_section_hook(Some(part))`; `set_vertex_set_mask(2)` | none | – | none | parts bottom, middle | – | – |
| C8 | `gcmapsects_lagoonbot_entrypoint_1`, `gcmapsects_lagoonmid_entrypoint_1` (hook) | `translucent_visible` | `current_view_position`, `_rotation`; pitch signed, yaw normalised (`bt_math::trig`); F8's `update_translucent` | none | – | none | – | – | – |
| C9 | `gcmapsects_lagoontop_entrypoint_0` | sections | `reserve_sections(5)`; five rows; four links; two sections no sky / translucent; the hook; no vertex set mask | none | – | none | – | – | – |
| C10 | `gcmapsects_lagoontop_entrypoint_1` (74 lines) | records' flags (DRAWN, HOLDS_POINT), `translucent_visible` | the camera; per drawn record, in the order 1, 0, 4, 2, 4: conditions on the camera's place and angles, on records 0, 2 and 4 also a sphere test, clear `DRAWN` and `HOLDS_POINT` (record 0's first branch clears `DRAWN` only); `update_translucent`; record 0 holds the point → record 1 holds it | none | – | none | – | the records (4d L7) | – |

### 2.1 Main items of the calls (plan check 5d-3, 2026-12-23)

Trait `PigletsPoolServices: ActorWorld` for the pool. The map sections
have no actor: `bt_game` implements main's `world::scene::map_sections::
JollyRogersLagoonWorld::{set_up_lagoon_sections, run_lagoon_section_hook}
(part: LagoonPart)` (today `not_ported!`) by calling this unit's `set_up`
and `run_hook`, bound by `SceneState + ViewWorld + ContentWorld`. The rest
is `ufo_interior.md` §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| `section_drawn`, the section (C2, C4) | `_gcmapsects_entrypoint_5`, `_4` | `spatial::map_sections::{section_holds_point(world, section: i32) -> bool, section_at(world, &Vec3) -> i32}` | S |
| `box_in_view` (C2) | `func_800E3DC0` | `short_box_is_visible(low: &ShortVec3, high: &ShortVec3) -> bool` (name as `TwinkleWorld`; replaces the name of Q-5d3-6) | S |
| `mesh_bounds` (C4) | `_glidmake_entrypoint_2` | `ModelRenderWorld::mesh_group_bounds(groups, mesh) -> MeshBounds` | S |
| `keep_active` (C4) | `_subaddieDll_entrypoint_4` | `kit::util::reset_activity_radius(actor, true)` | S |
| the kernel (C2, C5) | `_glid_entrypoint_0` | `ModelRenderWorld::run_mesh_kernel(groups, mesh, MeshKernel::ScaleAlpha(f32))`; the variant is decided (D-W5-100, -101), not on main yet: the first lander adds it | S |
| the steam (C6) | `func_800B5BE4` | `SharedEmitterCache::move_slot_emitter(index)`; no world method on main: a services method of that name | S |
| the section set-ups (C7, C9) | `_gcmapsects_entrypoint_0` to `_3`, `_10`, `_12`, `_14` | `world::scene::map_sections::{add_section(models: [i16; 2], origin, low, high, water_level), set_section_wants_sky, set_section_shows_translucent, link_sections, reserve_sections, set_section_hook(Option<LagoonPart>), set_vertex_set_mask}` | called directly (the hooks' own bound) |
| the sphere tests (C8, C10) | `func_800E3E8C` | `ViewWorld::current_view_sees_sphere(centre, radius)` | the hooks' own bound |

## 3. State

Pool: data block 0 (T2); the loop sound's handle (the actor's +0x5F).
Map sections: 4d L7's `MapSections` (`records`, `translucent_visible: u8`), through `SceneState`; no
state of their own; content in `MapSectionsData`.

## 4. Types (ids T…)

- **T1** the layers' bounds are main's `mesh_fx::MeshBounds` (two
  `ShortVec3`); no own type.
- **T2** `PoolState { section, fade: PoolFade, countdown, countdown_start
  [no reader, O10], cleaned, clean: bool [O1], dirty_bounds, warmed, warm:
  bool [O1], cold_bounds }`.
- **T3** `PoolFade { None, Cleaning, Warming }` [O2: 0, 1, 2; the C's `s16`].
- **T4** `PoolLayer { Cold = 1, Dirty = 2 }` (the mesh ids; O2: the C
  leaves other ids alone, none is passed).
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
| F2 | `func_80800B68_chpoolkids` | `update` with `run_fade` | hook | C2 | fixed |
| F3 | `func_80800D3C_chpoolkids` | `on_message` | hook | C3 | fixed |
| F4 | `func_80800D74_chpoolkids` | `set_up` | fn | C4 | fixed |
| F5 | `chpoolkids_entrypoint_3` | `fade_kernel(state: &PoolState, layer: PoolLayer) -> MeshKernel` (`ScaleAlpha(1 − amount)`) | fn | C5 | preferred (Q-5d3-1; D-W5-27, -100) |
| F6 | `func_808011A8_chpoolkids` | `steam` | fn | C6 | fixed |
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

Local hunk on main, by this unit (D-W5-104): `bt-game-core`'s
`world/scene/map_sections.rs` loses the three aliases on `LagoonPart`'s
variants; `hook_lower` carries those of `_lagoonbot` and `_lagoonmid`,
`hook_top` that of `_lagoontop`.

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
  finite countdowns): in 0..1 `ScaleAlpha` of 5d-1 and 5d-2 rounds as this
  callback does (towards zero, no clamp needed).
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
- **Q-PC5d3-3** (plan check): the aliases of the three section hooks sit on
  the variants of main's `LagoonPart`, so the hooks count as ported.
  **Answered (provisional, D-W5-104, 2026-12-23):** this unit moves them
  to its hook functions (hunk in `world/scene/map_sections.rs`, §6).

## 12. Checks

- [x] All 12 functions read; each once (merged pairs named).
- [x] Contract complete; C5's stop point named.
- [x] Declarations compile.
- [x] 4d L7's record flags on main: `SectionFlags::{DRAWN, HOLDS_POINT}`
      (plan check).
