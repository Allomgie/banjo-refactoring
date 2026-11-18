# Plan: bt_game::world::mesh_fx::vp and vp::{light, flicker, glow, scroll, wibble} (from overlays/vp/module.c, light.c, flicker.c, glow.c, scroll.c, wibble.c, decomp dd255b2)

Group decisions G1 to G8 and the group's questions: `registry.md` §0, §11.

## 1. Summary

The vertex effects are a second plug-in family for map layers: a layer's
model may carry a vertex-effect section whose records name effects (a
light grid that adds nearby lights, a flicker, a glow, a texture scroll,
a wibble) and the vertex groups each touches. The module makes one entry
per record, keeps a copy of the layer's vertices, bakes the static lights
in, runs each enabled entry's update per frame (which marks groups
dirty), and at draw time rebuilds each dirty group in view from the copy
through every entry and scatters it into the layer. **No model of the
ROM has a vertex-effect section** (every model has zero `vpl` records):
the family is dead in play; the port keeps it whole (functions without a
caller are ported) and the oracle is its only check.

Shape: `VertexEffects` (T13; the heap block, held by L7's map model)
with `Vec<VertexEffect>`; each entry's data is a `VertexEffectData`
enum (O3); the section is a typed record parsed by `bt_assets` (a demand,
Q-4dL6-9). The kinds' hooks are `match`es over the kind (R-hook, the
table `D_808008C0_vpmodule`).

## 2. Contract

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_vpmodule` | none | none | none | id as `int` | none | the records' ids (asset data) | – | −1 for an id outside the ranges |
| C2 | `vpmodule_entrypoint_0` (`world::scene::map_model`) | allocates the block; entries; the base copy; then C3 | heap alloc; C1 and the kind's create per record; `_dbvpl_entrypoint_1` (`copy_vertices_to_map`); C3 | the kinds' creates (none stop) | the tint as three `int`s passed on | none | the section is asset data (none in the ROM); NULL section → NULL | the block's header offsets derived (O10) | G-3: a record id outside the ranges gives kind −1 and indexes the create table before it: a panic `"vertex effects: record id outside every kind's range"`, DEVIATIONS row (category G: defined in the original as a read beside the table; unreachable with the ROM's assets) |
| C3 | `func_808005C4_vpmodule` (K&R; C2) | the work vertices, the base copy, the layer's vertices | per group: the light's bake (C14) by the table; the scatter | the bake's (C14) | the scatter's tag: the low 15 bits of the vertex's flag word | none | – | – | – |
| C4 | `vpmodule_entrypoint_1` (`map_model`) | frees everything | each entry's release; heap free | none | – | none | – | heap (I11) | – |
| C5 | `vpmodule_entrypoint_2` (no caller in the index; 4b-1 found one: Q-4b1-7) | each enabled entry's state; the groups' dirty bytes | the kind's update by the table | the updates' (C9, C12, C13) | enabled byte nonzero | none | – | – | – |
| C6 | `vpmodule_entrypoint_3` (`world::scene`) | dirty groups: copy into work, every entry's apply per key pair (enabled or not), scatter, dirty cleared | `func_800E3DC0` per dirty group; the kinds' applies | the applies' | – | none | the vertex set from the layer | – | the applies run for disabled entries too (the C's loop) |
| C7 | `vpmodule_entrypoint_4` (`world::scene`) | the first matching entry's enabled byte | none | none | `enabled`: the low byte as it comes (O1) | `as u8` | id from the scene's calls | – | returns 0/1 (O13) |
| C8 | `vplight_entrypoint_0` | allocates groups and the cell table | heap alloc | none | – | none | – | – | – |
| C9 | `vplight_entrypoint_2` | the groups' lights and counts; dirty bytes | `find_first`, then per light `moved`, `position`, `radii`, C10, `find_next` (order of the C) | C10's conversions; the light's stores before them | the light's id stored as its low byte | the count byte +1 (`wrapping_add`) | the light list's predicate and value are literals | – | a group already holding 14 lights: the C's capacity test (R-4.11: the light is not added) |
| C10 | `func_80800134_vplight` (K&R) | none (two out-arrays) | none | the float→s32 conversions of the six bounds | – | none | – | O6: the two corners returned | – |
| C11 | `func_808004B0_vplight` (no `return`) | none | `position` (`func_800C8800`) | the three float→s32 conversions | – | none | – | out-array returned (O6) | – |
| C12 | `func_80800518_vplight` | none | `radii_and_inverse_range` (`func_800C8898`) | three float→s32 conversions | – | none | – | returned (O6) | – |
| C13 | `vplight_entrypoint_3` (by C6) | the group's vertices' RGB | per light C11, C12, `color_or_black` (`func_800C8900`), `sqrtf` | the distance's conversion after `sqrtf` | – | the integer falloff products (`wrapping_mul` where the C's `int` can overflow), channels clamped at 255 | – | – | – |
| C14 | `vplight_entrypoint_4` (by C3) | all vertices' RGB | `find_first`, per light C11, C12, `func_800C8900`, `sqrtf`, `find_next` | as C13 | – | as C13 | – | – | – |
| C15 | `vpflicker_entrypoint_0`, `vpglow_entrypoint_0`, `vpscroll_entrypoint_0`, `vpwibble_entrypoint_0` | allocate the data with the keyed groups (H3) | heap alloc (wibble: `short_to_float` ×2, C18) | wibble: C18's | – | none | – | – | – |
| C16 | `vpflicker_entrypoint_2`, `vpglow_entrypoint_2`, `vpscroll_entrypoint_2`, `vpwibble_entrypoint_2` | the level/offset/phase; the groups' dirty bytes (H4) | flicker `next_secondary_float_in`; others frame time | scroll: the offset's conversion after its store | – | scroll's s16 store | – | – | – |
| C17 | `vpflicker_entrypoint_3`, `vpglow_entrypoint_3` (duplicates), `vpscroll_entrypoint_3`, `vpwibble_entrypoint_3` (applies) | the work vertices in place | wibble: `func_808003F0_vpwibble` per vertex | the per-channel conversions (scale), the y and tc conversions (wibble) | wibble's shade flag tested nonzero (not `== 1`) | scroll's t (`wrapping_add`) | – | – | the group index argument is unused by flicker/glow/scroll |
| C18 | `func_808000B0_vpwibble` (K&R) | the wave from the preset row and the record's bounds | `func_80800000_vpwibble` (F1 of `water.md`) | the division by the amplitude: no zero guard in this copy (a flat record with height 0 → division by zero, a stop) | – | none | – | – | – |
| C19 | `vplight_entrypoint_1`, `vpflicker_entrypoint_1`, `vpglow_entrypoint_1`, `vpscroll_entrypoint_1`, `vpwibble_entrypoint_1` | free the data | heap free | none | – | none | – | – | – |

Exceptions (O9 inputs): C9 stores the found light into a group before
the next light's conversions (O7: the order per light). Input: a light
at 1.0e10 (the position conversions stop) after one in range. C16
scroll: offset stored before the conversion. Input: offset 3.0e9. C18:
the stores before the division. Input: a record with flat bounds and a
preset of height 0.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the module's heap block (header, entries, base copy, work copy) | game state | T13 `VertexEffects` (held by L7's map model) |
| the kinds' heap data | game state | T6 to T10 |
| the section in the model asset (groups' dirty bytes written) | asset data written by the game (O8: the effects write into the asset) | `VertexEffectSection` (T3), a demand on `bt_assets` (Q-4dL6-9) |
| `D_808008C0_vpmodule` (the kinds' function pointers) | function-pointer table | `match` over `VertexEffectKind` |
| `D_80800700_vpwibble` (presets) | initialised data | `WibbleSettingsTable` (shared type, `water.md` T5) |

## 4. Types

Declared in `workers/p4d/l6/src/vp.rs`:

- **T1** `VertexGroupRecord { first_vertex: i16, vertex_count: u8,
  dirty: bool, low, high: ShortVec3, cell: i32 }` [preferred, demand on
  `bt_assets`; `dirty` O1].
- **T2** `VertexEffectRecord { id, low, high, group_keys: Vec<(u16,
  u16)>, keys: Vec<u8> }` [preferred, demand].
- **T3** `VertexEffectSection { grid_low, grid_high, grid_scale,
  grid_width, grid_plane, cell_count, groups, vertex_count,
  work_vertex_count, records }` [preferred, demand; R-4.8: parsed, no
  offsets in game code].
- **T4** `VertexEffectKind { Light, Wibble, Flicker, Glow, Scroll }`
  [fixed O2 + O4: `kind_of_id` returns `None` for the C's −1; G-3].
- **T5** `LightGroup { used: bool, light_count: u8, lights: [u8; 14] }`
  [fixed; capacity 14 (R-4.11)].
- **T6** `VertexLight { groups, cell_groups: Vec<Option<i16>> }` [fixed;
  O4: −1 is the one "none", tested `>= 0`].
- **T7** `VertexFlicker`, **T8** `VertexGlow`, **T9** `VertexScroll`,
  **T10** `VertexWibble { wave: WibbleWave, groups }` [fixed; T10 G5].
- **T11** `VertexEffectData` [fixed O3].
- **T12** `VertexEffect { enabled: u8, record: u16, data }` [fixed;
  `enabled` O1 raw].
- **T13** `VertexEffects { entries, base_vertices, work }` [fixed, the
  interface's name; `work` Q-4dL6-10].

## 5. Functions

| Id | Original(s) | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_vpmodule` | `kind_of_id(id) -> Option<VertexEffectKind>` | fn | C1 | fixed O4 |
| F2 | `vpmodule_entrypoint_0` | `new_vertex_effects(world, section, vertices, tint) -> Option<Box<VertexEffects>>` | fn | C2 | fixed |
| H1 | `func_808005C4_vpmodule` | `bake(world, effects, section, vertices)` | private fn | C3 | fixed |
| H2 | (the scatter in C3 and C6) | `scatter(work, layer)` | private fn | C3, C6 | fixed O7 |
| F3 | `vpmodule_entrypoint_1` | `free_vertex_effects(effects)` | fn | C4 | fixed |
| F4 | `vpmodule_entrypoint_2` | `update_vertex_effects(world, effects, section)` | fn | C5 | fixed |
| F5 | `vpmodule_entrypoint_3` | `apply_vertex_effects(world, effects, section, vertices)` | fn | C6 | fixed |
| F6 | `vpmodule_entrypoint_4` | `set_vertex_effect_enabled(effects, section, id, enabled) -> bool` | fn | C7 | fixed O13 |
| H3 | (repeated in four creates) | `keyed_groups(record, group_count) -> Vec<i16>` | private fn | C15 | fixed |
| H4 | (repeated in four updates) | `mark_dirty(section, groups)` | private fn | C16 | fixed |
| F7 | `vplight_entrypoint_1`, `vpflicker_entrypoint_1`, `vpglow_entrypoint_1`, `vpscroll_entrypoint_1`, `vpwibble_entrypoint_1` (duplicates) | `release_vertex_effect(data)` | fn | C19 | fixed |
| F8 | `vpflicker_entrypoint_3`, `vpglow_entrypoint_3` (duplicates) | `scale_colors_in_place(level, vertices)` | fn | C17 | fixed |
| F9 | `vplight_entrypoint_0` | `new_light(section, record) -> VertexLight` | fn | C8 | fixed |
| F10 | `func_80800134_vplight` | `cell_range(section, center, radius) -> ([i32; 3], [i32; 3])` | fn | C10 | fixed O6 |
| F11 | `vplight_entrypoint_2` | `update_light(world, light, section)` | fn | C9 | fixed |
| F12 | `func_808004B0_vplight` | `light_position(world, light) -> [i32; 3]` | private fn | C11 | fixed O6 |
| F13 | `func_80800518_vplight` | `light_radii(world, light) -> [i32; 3]` | private fn | C12 | fixed O6 |
| F14 | `vplight_entrypoint_3` | `apply_light(world, light, group, vertices)` | fn | C13 | fixed |
| F15 | `vplight_entrypoint_4` | `bake_light(world, vertices)` | fn | C14 | fixed |
| H5 | (repeated in C13, C14) | `falloff(distance, radii) -> i32` | private fn | C13, C14 | fixed O7 |
| F16 | `vpflicker_entrypoint_0` | `new_flicker` | fn | C15 | fixed |
| F17 | `vpflicker_entrypoint_2` | `update_flicker(rng, flicker, section)` | fn | C16 | fixed |
| F18 | `vpglow_entrypoint_0` | `new_glow` | fn | C15 | fixed |
| F19 | `vpglow_entrypoint_2` | `update_glow(frame_time, glow, section)` | fn | C16 | fixed |
| F20 | `vpscroll_entrypoint_0` | `new_scroll` | fn | C15 | fixed |
| F21 | `vpscroll_entrypoint_2` | `update_scroll(frame_time, scroll, section)` | fn | C16 | fixed |
| F22 | `vpscroll_entrypoint_3` | `scroll_in_place(offset, vertices)` | fn | C17 | fixed |
| F23 | `func_808000B0_vpwibble` | `derive_wave(wave, settings, id)` | private fn | C18 | fixed (copies that differ from `init_wibble`, G5) |
| F24 | `vpwibble_entrypoint_0` | `new_wibble(section, record, settings) -> VertexWibble` | fn | C15 | fixed |
| F25 | `vpwibble_entrypoint_2` | `update_wibble(frame_time, wibble, section)` | fn | C16 | fixed |
| F26 | `vpwibble_entrypoint_3` | `apply_wibble(wibble, vertices)` | fn | C17 | fixed (copies that differ from `wibble_vertices`, G5) |
| – | `func_80800000_vpwibble`, `func_808003F0_vpwibble` | `WibbleSettingsTable::find`, `WibbleWave::ripple_at` (`water.md` F1, F2) | – | C18, C17 | fixed G5 |

34 originals (module 7, light 8, flicker 4, glow 4, scroll 4, wibble 7):
34 planned; merged: F7 (5, duplicates), F8 (2, duplicates), two wibble
helpers into `water.md`'s F1/F2 (duplicates over a different table);
split 0 (H2 to H5 are repeated blocks, not splits of one function);
deferred 0; dropped 0. Every item's doc ends with "No caller in the game
(decomp dd255b2)" except F2's early return, which the game reaches (no
section).

Environment: `VertexEffectsWorld: VertexSectionWorld + EngineWorld +
ViewWorld + LightListWorld + WibbleTables`. `LightListWorld` names
`bt_render::lighting::light_list`'s ported functions (`find_first`,
`find_next` as a first/next pair of stubs: an iterator would collect
first and reorder the stub log against the per-light calls;
§5.3's iterator rule is kept in spirit by `LightId`, but the order of
calls decides). `VertexSectionWorld` gives the parsed section and the
layer's `VertexList`.

## 6. The cut

Files by the mapping (G8): `vp/mod.rs` (T1–T4, T11–T13, F1–F6, H1–H4,
F7, F8), `vp/light.rs` (T5, T6, F9–F15, H5), `vp/flicker.rs` (T7, F16,
F17), `vp/glow.rs` (T8, F18, F19), `vp/scroll.rs` (T9, F20–F22),
`vp/wibble.rs` (T10, F23–F26). The light's update (about 90 lines) is
cut by F10, F12, F13 (the C's own helpers); the two passes of the module
share H2; the four creates share H3, the four updates H4; the light's
apply and bake share H5 (the falloff, the same integer steps in the same
order).

## 7. Idioms

- F5: every entry's apply runs for each key pair of the group, enabled
  or not; only the update tests the switch.
- F11: a moved light is first dropped from the groups that hold it, then
  added to the groups of its cells; the C walks the groups in index order
  and the lights in the list's order.
- H2: the scatter's destination is the vertex's tag (the low 15 bits of
  its flag word), not its position in the group.
- F23 versus `init_wibble`: no zero-amplitude guard (the division stops);
  F26 tests the shade flag as nonzero where the leaf tests `== 1`.

## 8. Names

| N | Original | Name |
|---|---|---|
| N1 | header +0 … +0x30 | `grid_low`, `grid_high`, `grid_width`, `grid_plane`, `cell_count`, `groups`, `grid_scale`, `vertex_count`, `work_vertex_count`, `records` |
| N2 | group record +0 … +0x10 | `first_vertex`, `vertex_count`, `dirty`, `low`, `high`, `cell` |
| N3 | `base_vtx_off`, `scratch_off` | `base_vertices`, `work` |
| N4 | `func_80800000_vpmodule`, `func_808005C4_vpmodule` | `kind_of_id`, `bake` |
| N5 | `func_80800134_vplight`, `func_808004B0_vplight`, `func_80800518_vplight` | `cell_range`, `light_position`, `light_radii` |
| N6 | `func_808000B0_vpwibble` | `derive_wave` |
| N7 | `D_808008C0_vpmodule` | the `match` of `VertexEffectKind` |

## 9. For the specification and the adapter

- Assets: the ROM has no section, so the oracle needs synthetic
  sections: the specification builds the section as a struct input
  (`[[layout]]` of the header, groups and records) with ranges that keep
  offsets inside the block; I9's asset inputs cannot serve it (no asset
  has one). This is a harness need to report, not to design around: the
  layouts are nested by offsets (the runner's `points_to` covers a
  pointer, not an offset inside the same block). **Reported** for the
  runner (it may need a way to build offset-linked blocks).
- Stubs: the light list functions (`func_800C8760`, `_878C` with
  `nullable` objects as lights; `_8800`, `_883C`, `_8898`, `_8900`,
  `_89D8`); `func_800E3DC0` (`random_bool`); `_dbvpl_entrypoint_1`; heap
  served; frame time; the rng runs for real.
- Specials: record ids at each kind's range limits and one outside (G-3,
  its own entry with the panic as the expected stop); light counts 13,
  14 (the capacity); cell indices −1, 0, last; enabled 0, 1, 256.
- Unit tests: the scatter's tag mask; `kind_of_id` over every range.

## 10. Considered and rejected

- Dropping the family as dead: functions without a caller are ported
  (the guide); and the asset format may be used by mods (R-8.4).
- Raw offsets into the section in the game code: R-4.8.
- An iterator over the light list (§5.3): collecting first reorders the
  stub log against the per-light calls; the first/next pair is kept as
  two environment calls.
- The work copy as a local: it lives in the block the adapter compares
  (Q-4dL6-10).

## 11. Open questions

- **Q-4dL6-9 (demand on the owner of `bt_assets::model::vpl`).** The
  vertex-effect section (T1 to T3) parsed into typed records, and
  `VertexSectionWorld` giving it with the layer's `VertexList`. The
  ported `vpl` module has `find_record` and `copy_vertices_to_map` but no
  parse of the section's groups and records. Options: (a) `bt_assets`
  parses the section (T1–T3 move there); (b) the game crate parses it
  from the bytes (against R-4.8). Recommend (a). Blocks T1–T3, F2, F5.
  The types as declared here.
  **Answered (2026-11-18, P2-24):** (a): `bt_assets::model::vpl` parses the section into typed records (T1 to T3 move there), and `VertexSectionWorld` hands them out.
- **Q-4dL6-10. The work copy as state.** The module's block holds a
  work area of the largest group's vertices, written at the start of each
  group's apply and read only within it. It is scratch by use, but it is
  inside the block the adapter compares after the call. Options: (a) a
  field `work` (the adapter maps it); (b) a local, and the adapter
  derives the bytes from the last group's result (O10). (b) is exact
  only if the last group's work equals what the adapter can recompute.
  Recommend (a). Blocks T13.
  **Answered (2026-11-18, P2-134):** (a): a field `work`, which the adapter maps.

## 12. Checks

- [x] C read in full; all 34 once in §5 (two in `water.md` by merge).
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds: the light's radii and capacity, the range limits (§9).
- [x] Table pointers: records and groups by index (O14); the kind table
  by `match`.
- [x] O1/O2/O4 cited for `dirty`, `enabled`, the kind, the cell table.
- [x] O6 for F10, F12, F13; O7/O9 for C9, C16, C18.
- [x] Types grepped: `bt_assets::model::vpl` (find_record,
  copy_vertices_to_map, `VertexList`), `bt_render::lighting::light_list`
  (`LightId`, the ported queries); no section type exists.
- [x] One representation: bounds `ShortVec3` as in the asset.
- [x] Long function F11 cut by its helpers; ≤ 7 parameters.
- [x] Repeated blocks H2–H5 (O7 checked).
- [x] Names §8.
- [x] The presets as ROM content; no values.
- [x] No bodies, formulas or quoted C.
- [x] Ids everywhere; rejected forms §10.
- [x] Q-4dL6-9, Q-4dL6-10 with options.
- [x] Declarations compile.
