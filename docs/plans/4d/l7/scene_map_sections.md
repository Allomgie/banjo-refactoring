# Plan: `bt_game_core::world::scene::map_sections` (from `gc/mapsects.c`, the scene's part; decomp `dd255b2`)

Group-wide questions and the progress note: `lifecycle.md`. This unit:
Q-4dL7-26 to Q-4dL7-31, G-L7-8 to G-L7-10.

## 1. Summary

Some maps (in the game only the three parts of Jolly Roger's Lagoon) are
cut into sections: boxes with an opaque and a translucent model, up to
four neighbours, and flags. Wave 5's set-up of each lagoon map reserves
and adds its sections and sets a frame hook. Each frame the update
resets the frame's flags, switches between play and cutscene mode (the
cutscene mode masks the main player's controls), places the player and
the camera in the sections (a section that holds the point is drawn with
its neighbours and wanted), runs the hook, unloads the sections nobody
wants, loads or streams the wanted models, and keeps each wanted
section's vertex sets (mesh groups with mesh effects) bound to its
model. Before the draw the camera is placed again, the sky is loaded or
freed as the drawn sections want, and the map's translucent layer is
shown or hidden; the two draw passes draw the drawn sections' opaque and
translucent models. Shape: R-leaf of `world::scene`; the state is the
leaf's struct `MapSections` (+0x68..+0x83 of 4b-1's `MapModel`, field
`sections`, Q-4dL7-7), shared with the spatial part
(`spatial_map_sections.md`), which reads it through `SceneState`. The
root calls the leaf through `SceneWorld`'s leaf methods (4b-1's names);
wave 5 calls the set-up functions directly (they are `pub`) and the leaf
calls wave 5 through the up-call trait `JollyRogersLagoonWorld`.

## 2. Contract (ids C)

"The block" is `MapSections`; "a section" one of its records; flags are
`SectionFlags`' bits.

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `gcmapsects_entrypoint_0` (wave 5's set-ups) | w a new record at the count: origin, low, high (copies), low − margin, high + margin, centre (low + high)·0.5, radius (distance centre–low), models (the `s16` arguments as halfwords), neighbours and links 0xFF, textures none, flags: DRAWN, HOLDS_POINT, WANTED, MODEL_HELD clear, WANTS_SKY and SHOWS_TRANSLUCENT set, vertex sets none, water level; the count + 1 | `scene().map_model()`; `Vec3` copy, sub, add, add, scale, distance (the original's `func_800EE7F8`, `func_800EF3DC`, `func_800EF04C`, `func_800EE780`, `func_800EF334`, `func_800EEAD4`) | none | – | the count is a byte (G-L7-8 first) | the lagoon's tables | `D_808029B0` (rom: the margin) | – |
| C2 | `_1` | rw the section's flag byte: WANTS_SKY = bit 0 of `on` | – | none | – | none | a section index (`s16`) | – | – |
| C3 | `_2` | as C2: SHOWS_TRANSLUCENT | – | none | – | none | as C2 | – | – |
| C4 | `_3` | w the first free neighbour of `a` (= `b`), then of `b` (= `a`); a full list is left | – | none | – | none | two section indices | – | – |
| C5 | `_10` | for `count` ≠ 0: w capacity (its low byte), the records (room for the low byte of `count`) | – (D-20: the allocation) | none | – | none | the lagoon's counts | – | the heap block |
| C6 | `_11` | w `next_sky`, `next_translucent` (low bytes) | – | none | – | none | – | – | no caller in the game |
| C7 | `_12` | w `hook` | – | none | – | none | the lagoon's hooks | the pointer → `LagoonPart` | – |
| C8 | `_13` | w `point_mode` (low byte) | – | none | – | none | – | – | no caller |
| C9 | `_14` | w `vertex_set_mask` (low byte) | – | none | – | none | 2 (lagoon mid, bottom) | – | – |
| C10 | `_15` (`init_sections`, `map_model.md` C8) | w in this order: records none, count 0, capacity 0, `loaded` 0, `sky_wanted` 1, `translucent_visible` 1, `sky_shown` 1, `mode` Off, `current` −1, `player_placed` 0, `hook` none, `next_sky` 0, `next_translucent` 0, `point_mode` 0, `vertex_set_mask` 0; for the lagoon's maps: wave 5's set-up, `keep_all` 1; count ≠ 0: C32(Play); per section: DRAWN 0, HOLDS_POINT 1, WAS_WANTED = WANTED, WANTED = `keep_all`; then C23(`keep_all`) | `current_map`; `set_up_lagoon_sections(Top/Mid/Bottom)` for `JRL_JOLLY_ROGERS_LAGOON`, `JRL_ATLANTIS`, `JRL_SEA_BOTTOM` (code literals); C32; C23 | none | – | none | – | `D_801285B0` +0x68..+0x83 | +0x70, +0x7C (O10) |
| C11 | `_16` (`free_sections`, `map_model.md` C10) | when count or capacity ≠ 0: C25, the records dropped, count 0, capacity 0, `loaded` 0, `sky_wanted` 1, `translucent_visible` 1, `mode` Off (without C32: G-L7-10) | C25 | none | – | none | – | – | +0x70, +0x7C (O10), the heap block |
| C12 | `_8` (`refresh_sections`, 4b-1) | w `loaded` 0 | – | none | – | none | – | – | – |
| C13 | `_9` (`update_sections`, 4b-1) | w `sky_wanted` = `next_sky`, `translucent_visible` = `next_translucent`; per section: DRAWN 0, HOLDS_POINT 0, WAS_WANTED = WANTED, WANTED = `keep_all`; Play in a cutscene → C32(Cutscene), Cutscene outside one → C32(Play); then Play: C30, C31; Cutscene: `loaded` 0; the hook; per section not WANTED: C21; `loaded` 0: C23(`keep_all`), else C24; per WANTED section: C22(i, the opaque model if cached) | `in_cutscene` (asked per test); C32; C30; C31; `run_lagoon_section_hook`; C21; C23; C24; `asset_if_cached`; C22 | none | – | none | – | – | – |
| C14 | `_17` (`prepare_sections_for_draw`, 4b-1) | rw `sky_shown` (= `sky_wanted` when they differ) | C31 [D]; `load_sky` when wanted, else `free_sky` (only on a change); `set_layer_visible(Translucent, translucent_visible)` | none | – | none | – | – | – |
| C15 | `_18` (`draw_opaque_sections`, 4b-1) | per DRAWN section with an opaque model in the cache | `cached_asset`; `model_vertices`; `apply_map_part_selectors`; `set_render_mode(1)`; `texture_slot_of`, `set_anim_texture_slot` (≠ 0); `set_texture_block(textures[0])`; `set_vertex_block`; `set_frustum_test(false)`; `set_draw_distance(FAR)`; `select_geometry_table(2)`; `draw_model(list, origin, none, 1.0, none, model)`; not drawn: `end_asset_use(id)` | none | – | none | – | `R_808029A0` (the far distance, a code constant) | the list argument (not read; 4a's `draw_model` takes it) |
| C16 | `_19` (`draw_translucent_sections`, 4b-1) | as C15 for the translucent model | as C15 in this order: `cached_asset`, `model_vertices`, `apply_map_part_selectors`, `set_render_mode(2)`, `set_frustum_test(false)`, `set_draw_distance(FAR)`, `set_texture_block(textures[1])`, `set_vertex_block`, `select_geometry_table(2)`, `draw_model`, `end_asset_use` | none | – | none | – | – | as C15 |
| C17 | `_24` (`sections_lost_player`, 4b-1 F `section_check`) | r `player_placed`, `current` | – | none | `player_placed` ≠ 0 and `current` = −1 | none | – | – | – |
| C18 | `_27` | r count, the section's DRAWN, opaque model | `scene().map_model()`; `asset_if_cached`; `end_asset_use` | none | 1 when used, else 0 | none | a section index | – | no caller |
| C19 | `func_80800250_gcmapsects` (C23) | per layer with no textures and a model: w textures (when the model has a texture section) | `cached_asset`; `has_texture_section`; `load_textures`; `free_entry(id)` | none | – | none | a section index | – | – |
| C20 | `func_8080035C_gcmapsects` (C25) | per layer: textures freed, cleared | `free_textures` | none | – | none | as C19 | – | – |
| C21 | `func_808003F4_gcmapsects` (C13, C25) | w WANTED 0, DRAWN 0; MODEL_HELD: release, clear; vertex sets freed, cleared | `adjust_holds_of(opaque, false)` (held); `asset_in_cache`, `free_entry` (opaque); translucent ≠ 0 in the cache: `adjust_holds_of(false)`, `free_entry`; `is_streaming`, `cancel_stream` (opaque); per vertex set: `remove_mesh_effects`, `free_mesh_groups` | none | – | none | as C19 | – | – |
| C22 | `func_808005D0_gcmapsects` (C13; NONMATCHING, from the asm) | no model: per vertex set: freed, cleared; else per layer i with a model, bit i of `vertex_set_mask` and no set: w the set (built when the layer's model has a mesh-group section, else none), then its effects; then per set: bound | no model: `remove_mesh_effects`, `free_mesh_groups`; else: the layer's model (layer 0: the argument; layer 1: `cached_asset(models[1])`), `has_mesh_group_section`, `new_mesh_groups(models[i], origin)`, `create_vertex_set_effects(set, 2)`; per set: the model as before, `model_vertices`, `set_mesh_group_vertices` | none | – | none | as C19; the opaque model if cached | – | – |
| C23 | `func_80800A08_gcmapsects` (C10, C13) | per section, WANTED or `load_all`: opaque model ≠ 0 not cached: loaded, held, MODEL_HELD set; translucent likewise (no flag); every section: C19; outside a cutscene: `loaded` 1 | `asset_in_cache`, `mark_map_asset`, `cached_asset`, `adjust_holds_of(id, true)`; C19; `in_cutscene` | none | – | none | `keep_all` | – | – |
| C24 | `func_80800B58_gcmapsects` (C13) | per WANTED section whose opaque model is not cached: streamed in: loaded, held, MODEL_HELD set; not yet: DRAWN 0, HOLDS_POINT 0 | `asset_in_cache`, `stream_step`, `cached_asset`, `adjust_holds_of(id, true)` | none | – | none | – | – | – |
| C25 | `func_80800C54_gcmapsects` (C11) | per section: C21, C20 | – | none | – | none | – | – | the return (none: the decomp's `int` has no value; no caller reads it) |
| C26 | `func_80800DC8_gcmapsects` (C30, C31) | in sphere and box: w DRAWN, WANTED, HOLDS_POINT; WANTS_SKY: `sky_wanted` 1; SHOWS_TRANSLUCENT: `translucent_visible` 1; per neighbour until 0xFF: DRAWN, WANTED | `is_point_in_sphere(centre, radius)`, then `is_point_in_box(low, high)` | none | the index; −1 (`None`) | none | a section index, a point | – | – |
| C27 | `func_80801174_gcmapsects` (C31) | DRAWN already: 1; visible: as C26 without HOLDS_POINT, 1; else 0 | `sphere_is_visible(centre, radius)`, then `box_is_visible(low, high)` | none | 1/0 | none | a section index | – | – |
| C28 | `func_80801320_gcmapsects` (C30, C31) | HOLDS_POINT already: 1; in the sphere: WANTED, HOLDS_POINT, 1; else 0 | `is_point_in_sphere` | none | 1/0 | none | as C26 | – | the result (no caller reads it) |
| C29 | `func_808013C0_gcmapsects` (C31) | HOLDS_POINT: per link until 0xFF: the linked section's DRAWN 0 | – | none | – | none | a section index | – | – |
| C30 | `func_80801554_gcmapsects` (C13) | main player present: `point_mode` 0: C26 over all, `current` = the last index found or −1, `player_placed` 1; else C28 over all | `player_position`; `main_player_present`; C26 / C28 | none | – | none | – | – | – |
| C31 | `func_80801640_gcmapsects` (C13, C14) | `point_mode` 0: C26 over all; else C27, C28 per section, then C29 over all | `camera_position`; C26 / C27, C28, C29 | none | – | none | – | – | – |
| C32 | `func_80801724_gcmapsects` (C10, C13) | leaving Cutscene: the mask popped; w `mode`; entering Cutscene: mask `SECTIONS_CUTSCENE_MASK` pushed | `main_player`, `pop_control_mask`; `main_player`, `push_control_mask` (4c's facade, Q-4dL7-29) | none | – | none | Play, Cutscene | – | – |

**Exceptions.** None (O6, O7, O9). C26 to C28 return their results; the
flag stores come before the return as in the original.

**[D] forms.**

- C14 calls C31 without its argument (C31 is K&R; the register still
  holds the block, asm read): the port passes the world.
- C12's decomp argument type (an actor) is wrong: it is the block.
- C17's decomp C has no return when `player_placed` is 0; the asm
  returns the test's 0 there (read): no undefined value.
- C22 is `NONMATCHING` and its partials are wrong (mapping): it is
  ported from the asm (read: the layer test, the mask bit, the build's
  arguments are the model id and the section's origin, the binding loop
  over both sets).
- C2, C3, C4 are K&R with `s16` indices.
- C15 and C16 take the frame's list (the second argument), which the
  original does not read; 4a's `draw_model` takes the list.

**G rows.**

- **G-L7-8.** C1 does not test the capacity; past it the original writes
  beside the records' block. Panic "map sections: no room for section
  {count} (capacity {capacity})" (R-4.11; DEVIATIONS row). Unreachable
  when wave 5's set-ups reserve their own counts (their data).
- **G-L7-9.** C19 and C22 read through a null model when the cache
  gives none for a section's model (the original reads the null asset's
  header). Panic "map sections: model {id} of section {index} not in
  the cache" (DEVIATIONS row; glitch candidate: reachability unknown).
- **G-L7-10 (reproduced).** C11 sets `mode` to Off without C32; a map
  freed in Cutscene mode leaves the player's mask pushed (Q-4dL7-30,
  P1-23: reproduced with a DEVIATIONS row; no opt-in fix).

## 3. State (ids T)

T1 `MapSections` is the leaf's state (R-leaf), the field `sections` of
4b-1's `MapModel` (demand on 4b-1, Q-4dL7-7: it replaces
`sections_enabled` and `unknown_78`; Q-4dL7-26 for the readers of +0x77).
The adapter maps it onto `D_801285B0` +0x68..+0x83 and the records onto
the heap block (count·0x58).

## 4. Types (ids T)

```rust
pub struct MapSections {
    pub records: Vec<MapSection>,       // +0x68, count +0x77
    pub capacity: u8,                   // +0x76
    pub hook: Option<LagoonPart>,       // +0x6C (R-hook)
    pub current: i16,                   // +0x74, -1 none [O2]
    pub loaded: u8,                     // +0x78
    pub next_sky: u8,                   // +0x79
    pub sky_shown: u8,                  // +0x7A
    pub sky_wanted: u8,                 // +0x7B
    pub next_translucent: u8,           // +0x7D
    pub translucent_visible: u8,        // +0x7E
    pub mode: SectionMode,              // +0x7F
    pub point_mode: u8,                 // +0x80
    pub vertex_set_mask: u8,            // +0x81
    pub player_placed: u8,              // +0x82
    pub keep_all: u8,                   // +0x83
}
pub struct MapSection {
    pub origin: Vec3, pub low: Vec3, pub high: Vec3,
    pub centre: Vec3, pub radius: f32, pub water_level: f32,
    pub neighbours: [u8; 4], pub hidden_links: [u8; 4],
    pub models: [u16; 2],
    pub textures: [Option<TextureBlockRef>; 2],
    pub flags: SectionFlags,
    pub vertex_sets: [Option<MeshGroupsRef>; 2],
}
pub struct SectionFlags(pub u32);   // DRAWN 31, HOLDS_POINT 30, WANTED 29,
                                    // MODEL_HELD 28, WANTS_SKY 27,
                                    // WAS_WANTED 26, SHOWS_TRANSLUCENT 24
pub enum SectionMode { Play = 1, Cutscene = 2, Off = 3 }
pub enum LagoonPart { Top, Mid, Bottom }
pub trait JollyRogersLagoonWorld {     // up-call to wave 5
    fn set_up_lagoon_sections(&mut self, part: LagoonPart);
    fn run_lagoon_section_hook(&mut self, part: LagoonPart);
}
```

- T1 [fixed]; the bytes the module keeps as bytes are O1 (their writers
  store low bytes). `current` stays an `i16` with −1 (O2): the spatial
  part reads it and C17 compares it.
- T2 [fixed]. `hidden_links` is only ever 0xFF in the game (C1 writes
  it, nothing else): C29 never hides a section; ported as it is.
- T3 [fixed, names P] (R-bit): the word keeps the bit positions; bit 25
  is never set or read (a free bit). The byte writers C2, C3 write the
  top byte (bits 27 and 24).
- T4 [fixed] (O2: exactly the three values written).
- T5 [fixed] (R-hook: the pointer's three targets are wave 5's hooks; the
  set-ups are chosen by C10's map test).
- `SECTIONS_CUTSCENE_MASK` [fixed]: the code literal C32 pushes (4c's
  `ControlMask`).
- `FAR` [fixed]: the far distance of C15, C16 (a code constant of the
  TU's late rodata, `R_808029A0`).

Catalogue: `MapSections`, `MapSection`, `SectionFlags`, `SectionMode`,
`LagoonPart`, `JollyRogersLagoonWorld`, `SECTIONS_CUTSCENE_MASK`, `FAR`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `gcmapsects_entrypoint_0` | `fn add_section<W: SceneState>(world, models: [i16; 2], origin: &Vec3, low: &Vec3, high: &Vec3, water_level: f32)` | ported | C1 | fixed |
| F2 | `_1` | `fn set_section_wants_sky<W: SceneState>(world, section: i16, on: i32)` | ported [D] | C2 | fixed |
| F3 | `_2` | `fn set_section_shows_translucent<W: SceneState>(world, section: i16, on: i32)` | ported [D] | C3 | fixed |
| F4 | `_3` | `fn link_sections<W: SceneState>(world, a: i16, b: i16)` | ported [D] | C4 | fixed |
| F5 | `_10` | `fn reserve_sections<W: SceneState>(world, count: i32)` | ported | C5 | fixed |
| F6 | `_11` | `fn set_next_sky_and_translucent<W: SceneState>(world, sky: i32, translucent: i32)` | ported (no caller) | C6 | fixed |
| F7 | `_12` | `fn set_section_hook<W: SceneState>(world, hook: Option<LagoonPart>)` | ported | C7 | fixed |
| F8 | `_13` | `fn set_point_mode<W: SceneState>(world, mode: i32)` | ported (no caller) | C8 | fixed |
| F9 | `_14` | `fn set_vertex_set_mask<W: SceneState>(world, mask: i32)` | ported | C9 | fixed |
| F10 | `_15` | `init_sections<W: MapSectionsWorld>(world)` | ported | C10 | fixed |
| F11 | `_16` | `free_sections<W: MapSectionsWorld>(world)` | ported | C11 | fixed |
| F12 | `_8` | `refresh_sections<W: SceneState>(world)`; `SceneWorld::refresh_sections` (4b-1; its doc says that it only clears `loaded` and the wanted models load again at the next update, Q-4dL7-31) | ported [D] | C12 | fixed |
| F13 | `_9` | `update_sections<W: MapSectionsWorld>(world)`; `SceneWorld::update_sections` | ported | C13 | fixed |
| F14 | `_17` | `prepare_sections_for_draw<W: MapSectionsWorld>(world)`; `SceneWorld::prepare_sections_for_draw` | ported | C14 | fixed |
| F15 | `_18` | `draw_opaque_sections<W: MapSectionsWorld>(world, list: &mut DisplayList)`; `SceneWorld::draw_opaque_sections` | ported | C15 | fixed |
| F16 | `_19` | `draw_translucent_sections<W: MapSectionsWorld>(world, list)`; `SceneWorld::draw_translucent_sections` | ported | C16 | fixed |
| F17 | `_24` | `sections_lost_player<W: SceneState>(world: &W) -> bool`; `SceneWorld::sections_lost_player` | ported [D] | C17 | fixed |
| F18 | `_27` | `fn end_drawn_section_use<W: MapSectionsWorld>(world, section: i32) -> bool` | ported (no caller) | C18 | fixed |
| F19 | `func_80800250_gcmapsects` | `fn load_section_textures<W>(world, index: usize)` | ported | C19 | fixed |
| F20 | `func_8080035C_gcmapsects` | `fn free_section_textures<W>(world, index: usize)` | ported | C20 | fixed |
| F21 | `func_808003F4_gcmapsects` | `fn unload_section<W>(world, index: usize)` | ported | C21 | fixed |
| F22 | `func_808005D0_gcmapsects` | `fn sync_vertex_sets<W>(world, index: usize, model: Option<AssetRef>)` | ported (asm) | C22 | fixed |
| F23 | `func_80800A08_gcmapsects` | `fn load_sections<W>(world, load_all: u8)` | ported | C23 | fixed |
| F24 | `func_80800B58_gcmapsects` | `fn stream_sections<W>(world)` | ported | C24 | fixed |
| F25 | `func_80800C54_gcmapsects` | `fn unload_all_sections<W>(world)` | ported | C25 | fixed |
| F26 | `func_80800DC8_gcmapsects` | `fn enter_section_box<W: SceneState>(world, index, point: &Vec3) -> Option<usize>` | ported | C26 | fixed |
| F27 | `func_80801174_gcmapsects` | `fn show_section_if_visible<W>(world, index) -> bool` | ported | C27 | fixed |
| F28 | `func_80801320_gcmapsects` | `fn enter_section_sphere<W: SceneState>(world, index, point) -> bool` | ported | C28 | fixed |
| F29 | `func_808013C0_gcmapsects` | `fn hide_linked_sections<W: SceneState>(world, index)` | ported | C29 | fixed |
| F30 | `func_80801554_gcmapsects` | `fn place_player<W>(world)` | ported | C30 | fixed |
| F31 | `func_80801640_gcmapsects` | `fn place_camera<W>(world)` | ported [D] | C31 | fixed |
| F32 | `func_80801724_gcmapsects` | `fn set_section_mode<W>(world, mode: SectionMode)` | ported | C32 | fixed |

`MapSectionsWorld` [preferred]: bound alias `SceneState + SceneWorld +
ManagerWorld + ModelWorld + ModelRenderWorld + ViewWorld + CutsceneWorld
+ PlayerWorld + MeshFxWorld + JollyRogersLagoonWorld` (+ the lower
crates' names of Q-4dL7-28, a stand-in trait in the scratch crate).
Unnamed `<W>` above is `MapSectionsWorld`. Every function once: 32
ported, none merged, split, deferred or dropped (F6, F8, F18 have no
caller: kept, 4b's rule for the functions of a ported TU).

## 6. The cut

One unit (32 functions, 629 lines). The spatial part of the TU is the
unit `spatial_map_sections.md`; the four lagoon files are wave 5's.

## 7. Idioms

- The loops run over `0..records.len()` by index and re-borrow the
  section per step (the callees take `&mut W`); C26's neighbour loop
  reads the neighbour list first, then writes the neighbours.
- C13 asks `in_cutscene` once per `match` arm as the original does (two
  tests at most); the second `match` reads the mode C32 may have changed.
- C30 keeps the last section found (later indices win), then writes
  `current` and `player_placed` once.
- C15/C16: one function each (the call orders differ: the log).
- C22: two loops (create, then bind) as the original; layer 1's model is
  asked of the cache in each loop.
- The free (C11) drops the records; the textures and the vertex sets are
  freed before (C25), as the original.

## 8. Names (ids N)

N1 (4b-1's, kept): `refresh_sections`, `update_sections`,
`prepare_sections_for_draw`, `draw_opaque_sections`,
`draw_translucent_sections`, `sections_lost_player`. N2 (`map_model.md`'s
calls): `init_sections`, `free_sections`. N3 (P): the rest of §5, the
flag names, `LagoonPart`, `SectionMode`, `JollyRogersLagoonWorld`.

## 9. For the specification and the adapter

- `overlay = "gcmapsects"`; the block `D_801285B0` +0x68..+0x83 and the
  records' heap block (`count·0x58`, layout T2); the margin `D_808029B0`
  `[[rom]]`.
- Stubs: the asset cache (`in_cache`, `stream_step` with both answers),
  the textures, the mesh groups, the mesh effects, the view tests, the
  player's position and presence, the control mask, `in_cutscene` with a
  sequence, `current_map` with the three lagoon maps and another; wave
  5's set-ups as stubs that call C1 to C9 with generated sections (the
  lagoon data is wave 5's).
- G-L7-8 and G-L7-9 are trap entries; G-L7-10 a plain case (Cutscene,
  then C11, then C10).

## 10. Considered and rejected

- **A `fn` pointer for the hook:** the core cannot name wave 5's
  functions; the enum and the up-call trait are the 4d rule.
- **`current: Option<usize>`:** the spatial part's cached-section test
  and C17 compare the halfword; an `Option` would need a conversion at
  three places for no gain (O2 allows the raw −1).
- **Dropping `hidden_links` and C29 (never effective in the game):** the
  function is in the scope and cheap; reproduce.
- **Clearing `keep_all` at the init:** the original never clears it.

## 11. Open questions

- **Q-4dL7-26 (against 4b-1: +0x77).** 4b-1's `sections_enabled`
  (+0x77) is the count of `records`; `map_has_sections`
  (`func_800BFAA4`), `func_800BF8B0` and `section_value_at`
  (`func_800BEAAC`) read `sections.records.len() as u8` (O1).
  Part of Q-4dL7-7's demand.
  **Answered (2026-11-18, P4-04):** +0x77 is the records' count; applied to 4b-1's plan by part A.
- **Q-4dL7-27 (against wave 5: the lagoon).** The set-ups and the hooks
  are reached through `JollyRogersLagoonWorld` (`set_up_lagoon_sections`,
  `run_lagoon_section_hook`), wave 5's demand; the hooks get the world
  and reach `MapSections` through `SceneState`.
  **Answered (2026-11-18, P4-15):** wave 5's plans take `JollyRogersLagoonWorld`'s set-ups and hooks as written.
- **Q-4dL7-28 (lower crates' names).** The asset cache's hold, stream
  and in-cache tests, the model textures' load and free, the mesh
  groups' build and free and L6's `remove_mesh_effects` are named as
  `bt_assets`/`bt_render` items and L6's trait (Q-4dL7-23's rule); the
  scratch crate has them as a stand-in trait.
  **Answered (2026-11-18, P4-03):** listed in the lower-crate follow-up; the porters take the crates' names when they port.
- **Q-4dL7-29 (against 4c: the control mask).** `func_800F4CC0` and
  `func_800F4CEC` are 4c's facade over `ControlMaskStack::pop`/`push`
  of the main player; the plan names them `pop_control_mask`,
  `push_control_mask(mask)` on 4c's `PlayerWorld`. Recommendation: 4c's
  names win.
  **Answered (2026-11-18, P4-08):** the control-mask facade is added by 4c under the proposed names (4c's names win when they differ).
- **Q-4dL7-30 (G-L7-10).** Reproduce the mask left pushed by a free in
  Cutscene mode (planned) or pop it (a fix, opt-in)?
  **Answered (2026-11-18, P1-23):** reproduce, with G-L7-10's DEVIATIONS row; the opt-in fix is not taken.
- **Q-4dL7-31 (4b-1's name `refresh_sections`).** C12 only clears
  `loaded` (the wanted models are loaded again at the next update);
  recommendation: keep 4b-1's name.
  **Answered (2026-11-18, P2-33):** 4b-1's name `refresh_sections` stays, and its doc states the effect (F12).

## 12. Checks

- [x] Every function once (32); C17, C22 and C14's call against the asm.
- [x] O5: the indices come from the loops or wave 5's set-ups; the point
  from the player or the camera; the mode from C10, C13.
- [x] O10: +0x70, +0x7C are write-only (asm of the TU and of the root
  read).
- [x] Declarations compile (`src/scene_map_sections.rs`).
- [ ] Not checked: the lower crates' names (Q-4dL7-28); the lagoon
  hooks' writes beyond +0x7E (wave 5's files, not in the scope).
