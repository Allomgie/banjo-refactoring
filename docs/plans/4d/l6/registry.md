# Plan: bt_game::world::mesh_fx::registry (from overlays/id/world.c, overlays/id/worldmake.c, decomp dd255b2)

## Progress note (group L6)

**State: complete** (2026-11-17). All eight unit plans are written; the
declarations compile (`cargo check` in `workers/p4d/l6`, no errors, no
warnings under the crate's allows). A resumed run has nothing left to do
but the final answer.

**The cut** (160 functions, about 4,476 lines of C by the interface plan's
count; the mapping's file lengths are the numbers below):

| Unit | Plan | Modules (TUs) | Fns | C lines |
|---|---|---|---|---|
| U1 | `registry.md` | `registry` (`id/world.c`, `id/worldmake.c`) and the group's shared types | 16 | 295 |
| U2 | `light.md` | `light`, `scroll`, `glow` (`id/light.c`, `scroll.c`, `glow.c`, `glowa.c`) | 18 | 164 |
| U3 | `flash.md` | `flash` (`id/flash.c`, `flasha.c`, `flashbaddie.c`) | 14 | 177 |
| U4 | `water.md` | `water`, `wave`, `wibble`, `flame` (`id/water.c`, `wave.c`, `wibble.c`, `flame.c`) | 23 | 462 |
| U5 | `twinkle.md` | `twinkle` (`id/twinkle.c`, `twinklea.c`, `twinklecolour.c`) | 19 | 330 |
| U6 | `bounce.md` | `bounce` (`id/bounce.c`) | 11 | 356 |
| U7 | `vp.md` | `vp`, `vp::{light, flicker, glow, scroll, wibble}` (`vp/*.c`) | 34 | 838 |
| U8 | `furnace_fire.md` | `furnace_fire`, `gold_hoard` (`ch/boiler/id.c`, `ch/idgoldhorde.c`) | 25 | 334 |

**Done:** every unit plan; the declarations of every function with its
`doc(alias)` (checked by `workers/p4d/l6/tools/fns.py`: all 160 originals
carry an alias, none twice); `cargo check`.
**Next:** nothing in scope.
**Answers applied (2026-11-18):** Q-4dL6-1 to -13 (P3-11, P3-10, P2-07,
P4-07, P1-20, P2-103, P2-132, P2-133, P2-24, P2-134, P2-135, P1-17,
P2-29); crate: `MeshFx::bounce_count`, the furnace's block and +0x58
docs. **Open:** none.

**TUs read in full** (every function's C, its callers and the structs it
touches; `cf.py`/`fn.py`, the assembly where the C was in doubt through
`tools/dis.sh` from the pinned ELF): all 25 TU parts above. Callers
outside the group read for argument domains: `gc/mapDll.c`,
`gc/mapsects.c`, `gc/skyDll.c`, `core2/1EDED00.c` (the root),
`core2/1EC3810.c` (the frame), `core2/1E8DFA0.c` (particles),
`ch/boiler/boss.c`, and the wave-5 callers of `idworld` (boggy, fire/gen,
mine/light, lava/columns, entrancebridge, dippy, lakebits, toxicpools).

**§3 documents read:** see §12 of this plan (the group's list).

## 0. Group decisions (G; referenced by every unit)

- **G1 [fixed R-object].** A leaf's hooks take its data type by `&mut`
  (`&mut LightEffect`, …). Both holders use them: the registry hands its
  entry's `MapEffectData` view (H3 to H5), the root's actor table takes
  the data out of the slot, calls the hook, stores it back (F13). No
  leaf function sees a holder.
- **G2 [fixed O2 newtype].** The init hooks' fifth argument is
  `MeshEffectHost` (T1). Wibble (U4 F11) and bounce (U6 F6) read it; the
  root's actor dispatch passes `ACTOR`. This answers Q-4b4-15 (Q-4dL6-2).
- **G3 [fixed R-hook].** The kernels the leaves pass to
  `_glid_entrypoint_0/1/2` become `LeafKernel` (T8), run by
  `ModelRenderWorld::run_leaf_kernel`; the kinds that call back into the
  game (furnace fire, gold hoard) become `MeshVisitor` (T9), run by
  `ModelRenderWorld::visit_mesh`, which calls `visit_mesh_run` (F14);
  bounce's three kernels become `BounceKernel`, run by
  `run_bounce_kernel` with the effect's state. The verification logs each
  kernel by symbol (I19). Demand Q-4dL6-3.
- **G4 [fixed, duplicates merged].** `CenterPick` is the one centre search
  of the twinkle and the colour twinkle (U5).
- **G5 [fixed, Q-4d-6 answered per pair].** `id/wibble.c` and
  `vp/wibble.c`: shared `WibbleWave`, `WibbleSettingsTable::find` and
  `WibbleWave::ripple_at` (byte-identical copies, merged); the derivation
  of the wave and the kernels stay separate (copies that differ: the
  zero-amplitude guard, the bright-mode test, in place against two
  lists). U4 owns the shared items; U7 uses them.
- **G6 [fixed §6.1 of the 4d interface].** `id/flash.c` and
  `id/flashbaddie.c` are one item each for the kernel and the init; the
  update takes `FlashSource` (U3).
- **G7 [fixed].** The empty release hooks of twelve leaves are one item,
  `light::release_nothing` (U2 F6), with all aliases (duplicates).
- **G8 [fixed, mapping].** Files follow the mapping's modules:
  `world/mesh_fx/{registry, light, scroll, glow, flash, water, wave,
  wibble, flame, twinkle, bounce, furnace_fire, gold_hoard}.rs` and
  `world/mesh_fx/vp/{mod, light, flicker, glow, scroll, wibble}.rs`. The
  scratch crate groups them by unit; the porter splits by the mapping.

## 1. Summary

The registry keeps the map's mesh effects: one entry per mesh group whose
id lies in a range of a kind, made when a map layer is loaded, updated
each frame while enabled, released with its owner or with the map. The
kind decides which leaf's init, update and release run on the entry's
data. Four lookups give wave 5 an entry of a kind by mesh id.

Shape: `MapMeshEffects` (a field of the root's `MeshFx`) holds
`Option<Vec<MapMeshEffect>>`; an entry is owner, mesh id, switch and a
`MapEffectData` enum with one variant per kind (O3: the kind never
changes). Hooks are three `match`es (H3 to H5). The world-facing
functions are free functions over `RegistryWorld`; the root's service
trait gets them as `MeshFxWorld` methods (F15).

## 2. Contract

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_idworld` (5 callers in the TU) | reads `D_80127EF8` entries (mesh +4, type +6) | none | none | `mesh` compared as the s16 field widened | none | any `int`; the callers pass their own argument | entry index from the returned pointer (O14) | – |
| C1b | `idworld_entrypoint_0` to `_3` (wave 5: boggy, fire/gen, mine/light, lava/columns, entrancebridge; flash U3) | as C1 | C1 | none | – | none | literals of the callers; flash passes its mesh id minus a literal | pointer ↔ index | – |
| C1c | `idworld_entrypoint_4` (the environments dippy pool, lake, toxic pools) | reads owner +0, mesh, type | none | none | – | none | the callers' owner is a map layer's groups (from `func_800BEA88`) | as C1 | toxicpools uses the result without a test: its NULL read is a panic of the caller (5-0), a glitch candidate |
| C2 | `func_80800000_idworldmake` (3 callers in the TU) | appends to `D_80127EF8` (creates it on first use), writes owner, mesh, type, switch 1 | `vector_new` (first), `vector_push`, the kind's init hook | none in the registry; the hooks' own (their units) | the kind byte from the range tables' literals | none | kind 0 to 15 from H1/H2 | the vector's handle and capacity are derived; the new element's untouched bytes are zero [A: never read before written] | heap growth (D-20) |
| C3 | `idworldmake_entrypoint_0` (mapDll, mapsects, skyDll; the host 1, 2, 3) | via C2 | `func_800BEA88`'s group list walk, C2 per id in range | none | – | none | owner: a layer's groups; host: 1 to 3 (literals at the three callers) | – | – |
| C4 | `idworldmake_entrypoint_1` (wave 5: four callers with literals) | via C2 | group walk, C2 | none | `range_id` and `mesh` as `int` | none | literals only (see Q-4dL6-11) | – | – |
| C5 | `idworldmake_entrypoint_2` (`world::scene::map_sections`, two calls) | removes entries of an owner | release hook per entry, `vector_erase` (ordered) | none | – | none | owner of a loaded layer | element order after erase | G-1: after each removal the walk restarts at the second entry; index 0 is never re-tested (reachable when the first two entries share an owner) |
| C6 | `idworldmake_entrypoint_3` (`world::manager::lifecycle`) | frees every entry, the vector, sets NULL | release hook per entry in order, `vector_free` | none | – | none | – | NULL ↔ `None` | – |
| C6b | `idworldmake_entrypoint_4` (`world::manager::lifecycle`) | nothing | none | none | – | none | – | – | – |
| C7 | `idworld_entrypoint_5` (`world::manager`, `core2/1EC3810.c`, after its own NULL test) | reads each entry's switch | update hook per enabled entry, in order | none here | switch tested nonzero | none | – | – | no NULL test: without entries it reads through NULL (panic `"map mesh effects: update without a registry"`) |
| C8 | `idworldmake_entrypoint_5`, `_6`, `_7` (`world::scene`, one call each) | write the switch byte (+7) of matching entries | none | none | `enabled`: the low byte of the `int` as it comes (O1) | low byte truncation (`as u8`) | `kinds`: a literal of `world::scene`; owner a layer's groups | – | no NULL test (panic as C7, own message each) |

Exceptions: C5 is a reproduced bug (G-1, category G, DEVIATIONS row). C7
and C8 read through NULL without entries (panic, unique messages,
DEVIATIONS rows; glitch candidates: the callers test or run after a
create). No stop point lies in the registry itself; O9 has no case here.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| `D_80127EF8` (the registry's vector) | game state | `MeshFx::map_effects: MapMeshEffects` (R-field, demand Q-4dL6-1) |
| `D_80800AB0_idworldmake` (init and release pointers per kind) | function-pointer table | H3, H5 (`match`) |
| `D_808002C0_idworld` (update pointers per kind) | function-pointer table | H4 (`match`) |
| the range tables of ep0 and ep1 | code (literals in `if` chains) | H1, H2 |
| the defragmentation glue of `core2/1EC7E20.c` for the vector | mechanism dropped | nothing (D-20) |

## 4. Types

Declared in `workers/p4d/l6/src/registry.rs`; summary:

- **T1** `MeshEffectHost(pub i32)` [fixed O2 newtype; consts `MAP_MODEL`,
  `MAP_SECTION`, `SKY`, `ACTOR`; `is_map_layer` is wibble's test]. A
  newtype, not an enum: the leaves compare it with literals and have no
  defined reaction to other values; the constructor keeps the value.
- **T2** `MapMeshEffectKind` [fixed O2: written only from the range
  literals] `#[repr(u8)]`, 16 variants, discriminant = type number = bit
  of the mask. `of_mesh_id` (H1), `of_range_id` (H2) return the kind and
  the local id.
- **T3** `MapMeshEffectKinds(pub u32)` [fixed §7 of the interface; O2 bit
  set; the raw word kept because mapsects passes a literal mask]. `of`,
  `contains`.
- **T4** `MapEffectData` [fixed O3: one variant per kind; no mode change].
- **T5** `MapMeshEffect { owner: MeshGroupsRef, mesh: i16, enabled: u8,
  data: MapEffectData }` [fixed; `enabled` O1: stored as it comes, read
  by `is_enabled`].
- **T6** `MapEffectIndex(pub usize)` [fixed O14].
- **T7** `MapMeshEffects { entries: Option<Vec<MapMeshEffect>> }` [fixed
  O4: one NULL test].
- **T8** `LeafKernel<'a>` [fixed G3], **T9** `MeshVisitor` [fixed G3].

Catalogue entries (`mapping/types.toml`): T1 (`int` host argument of the
`id*` init hooks), T2 (+6 of `D_80127EF8`'s elements), T3 (the mask of
`_idworldmake_entrypoint_6`), T5 (`D_80127EF8` element, 0xA8), T7
(`D_80127EF8`).

## 5. Functions

| Id | Original(s) | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_idworld` | `MapMeshEffects::find` | method | C1 | fixed |
| F2 | `idworld_entrypoint_0`, `_1`, `_2`, `_3` | `find_glow_alpha`, `find_flash_alpha`, `find_twinkle`, `find_controller` | methods | C1b | fixed |
| F3 | `idworld_entrypoint_4` | `find_wibble` | method | C1c | fixed |
| F4 | `func_80800000_idworldmake` | `make_entry` | private fn | C2 | fixed |
| F5 | `idworldmake_entrypoint_0` | `create_mesh_effects` | fn | C3 | fixed |
| F6 | `idworldmake_entrypoint_1` | `create_mesh_effect_as` | fn | C4 | fixed |
| F7 | `idworldmake_entrypoint_2` | `remove_mesh_effects` | fn | C5 | fixed |
| F8 | `idworldmake_entrypoint_3` | `free_map_mesh_effects` | fn | C6 | fixed |
| F8b | `idworldmake_entrypoint_4` | `init_map_mesh_effects` (empty; 4d F9's name) | fn | C6b | fixed |
| F9 | `idworldmake_entrypoint_5` | `set_enabled` | method | C8 | fixed |
| F10 | `idworldmake_entrypoint_6` | `set_enabled_except` | method | C8 | fixed |
| F11 | `idworldmake_entrypoint_7` | `set_mesh_enabled` | method | C8 | fixed |
| F12 | `idworld_entrypoint_5` | `update_map_mesh_effects` | fn | C7 | fixed |
| H1, H2 | (inline in ep0, ep1) | `MapMeshEffectKind::of_mesh_id`, `of_range_id` | assoc fn | C3, C4 | fixed |
| H3–H5 | (the two pointer tables) | `init_map_effect`, `update_map_effect`, `release_map_effect` | private fn | C2, C7, C5/C6 | fixed |
| F13 | (the root's actor-table rows of L6) | `init/update/release_actor_mesh_effect` | fn | – | fixed G1 |
| F14 | (the kernel callback) | `visit_mesh_run` | fn | – | fixed G3 |
| F15 | – | `MapMeshFxWorld` (the 4d F9 methods of L6) | trait | – | fixed (Q-4dL6-6) |

16 originals: 16 planned, 0 merged across them (F2's four getters stay
four items: they differ in the kind), 0 split, 0 deferred, 0 dropped.

Signatures (the scratch crate's): `find(&self, mesh: i32, kind) ->
Option<MapEffectIndex>`; the getters `(&self, mesh: i32)`;
`find_wibble(&self, owner: MeshGroupsRef, mesh: i32)`; `make_entry<W>(world,
owner, mesh: i16, kind, local_id: i32, host)`; `create_mesh_effects<W>(world,
owner, host)`; `create_mesh_effect_as<W>(world, owner, range_id: i32, mesh:
i32, host)`; `remove_mesh_effects<W>(world, owner)`;
`free_map_mesh_effects<W>(world)`; `update_map_mesh_effects<W>(world)`;
`set_enabled(&mut self, owner, enabled: i32)`, `set_enabled_except(…,
except: MapMeshEffectKinds)`, `set_mesh_enabled(…, mesh: i32, enabled:
i32)`.

Environment: `RegistryWorld: MeshFxState + RootMeshFxWorld + EngineWorld +
ModelRenderWorld + ViewWorld + ManagerWorld + PlayerWorld` (each leaf's
own bound is a subset; the porter widens `RegistryWorld` by the leaves'
traits as they compile). The hooks take the data out of the entry
(`std::mem::replace` with the kind's `new`) while they borrow the world,
and store it back (R-object), so no `&mut` of the registry is held across
a world call.

`F15 MapMeshFxWorld`: the 4d interface's F9 methods of L6 with Q-4b1-7's
types, plus `update_vertex_effects` (Q-4b1-7 (3)) and eight methods for
wave 5 (R-up): `create_mesh_effect_as`, `find_map_glow_alpha`,
`glow_alpha_level`, `find_map_controller`, `map_controller_mut`,
`find_map_wibble`, `set_wibble_height_offset`, `water_height`.

## 6. The cut

One file `registry.rs`; no function over 80 lines (ep0 is the longest, a
range chain: H1). The range chains of ep0 and ep1 are two functions (H1,
H2), not one with a flag: ep1's set is a strict subset with a different
end of the flame range, so they are copies that differ.

## 7. Idioms

- F7: not `retain`. The original erases in order and restarts the walk
  at the second element after every removal; the port walks by index the
  same way (G-1).
- F5: the order of entries is the order of the layer's group list (R-4.10).
- C8's switch is the `int`'s low byte: `enabled as u8`.

## 8. Names

| N | Original | Name |
|---|---|---|
| N1 | `D_80127EF8` | `MeshFx::map_effects` |
| N2 | entry +0/+4/+6/+7/+8 | `owner`, `mesh`, kind, `enabled`, `data` |
| N3 | the fifth init argument | `host: MeshEffectHost` |
| N4 | `func_80800000_idworld` | `find` |
| N5 | `idworld_entrypoint_0..4` | `find_glow_alpha`, `find_flash_alpha`, `find_twinkle`, `find_controller`, `find_wibble` |
| N6 | `idworld_entrypoint_5` | `update_map_mesh_effects` |
| N7 | `idworldmake_entrypoint_0..7` | `create_mesh_effects`, `create_mesh_effect_as`, `remove_mesh_effects`, `free_map_mesh_effects`, `init_map_mesh_effects`, `set_enabled`, `set_enabled_except`, `set_mesh_enabled` |
| N8 | `func_80800000_idworldmake` | `make_entry` |
| N9 | the "type" numbers | `MapMeshEffectKind` (light … twinkle colour) |

Vocabulary of the group: *effect* (one entry or slot), *kind*, *mesh*
(a mesh group id), *owner* (the groups an entry belongs to), *host*,
*kernel* (a per-run function), *level* (a 0-to-1 brightness), *run* (a
contiguous span of vertices of one group).

## 9. For the specification and the adapter

- State: `D_80127EF8` as a block (the vector header and its elements, a
  layout of 0xA8 bytes with owner, mesh, type, switch, and the leaf's
  layout per kind; the adapter maps the kind byte to `MapEffectData`'s
  variant and back).
- Stubs: `func_800BEA88` (the layer's groups; the group list walk of
  `_glid`), `vector_new`/`vector_push`/`vector_erase`/`vector_free` run
  for real or as the served heap (I11); each leaf hook called from C2, C5,
  C6, C7 is a stub at its address (I19) unless the specification runs the
  leaf's TU too.
- Specials: the range limits of H1/H2 (each boundary and its neighbours,
  101 to 2299 and the 1998/1999 end of ep1's flame range); `enabled`
  0, 1, 2, 255, 256, −1 (the low byte); the mask with each single bit
  and all bits.
- G-1's case: three entries, the first two of the same owner.
- Unit tests: F13 (the dispatch for the actor table) has no original
  function; a test asserts that each `LeafKind` reaches its leaf's hook
  with `MeshEffectHost::ACTOR`.

## 10. Considered and rejected

- A `HashMap` by mesh id: R-4.10, the first match in order is behaviour.
- `retain` for F7: changes which entries are tested (G-1).
- An enum for the host: the leaves compare with literals and keep the
  value (O2's newtype form).
- One `create` with a flag for ep0/ep1: copies that differ (§6).
- `MapMeshEffectKinds` as `bitflags`: the raw word comes from callers as
  a literal; a newtype with `of` and `contains` is enough.

## 11. Open questions

The group's questions are written here once; the other plans refer to them.

- **Q-4dL6-1 (demand on 4b-4).** Fields of the root's `MeshFx` (T50):
  `map_effects: MapMeshEffects` (`D_80127EF8`) and `bounce: MeshBounce`
  (`D_80135480` to `_82`); `MeshEffectData` (T53) with L6's types
  (`LightEffect`, `ScrollEffect`, `WaterEffect`, `GlowEffect`,
  `WaveEffect`, `GlowAlphaEffect`, `FlashAlphaEffect`, `WibbleEffect`,
  `FlameEffect`, `BounceEffect`) in place of the stand-in. Q-4b4-17 is
  confirmed: every L6 data type fits the 0xA0 bytes (the largest is the
  flame's). The frame caller's NULL test (`core2/1EC3810.c`) reads
  `map_effects.entries.is_some()`. Blocks: T7, U6 T1. Recommend: as
  proposed.
  **Settled (2026-11-18, P3-11):** L6 confirms 4b-4's layout; the root's `MeshFx` gets `map_effects: MapMeshEffects` and `bounce: MeshBounce` (applied to 4b-4 by part A, P4-07).
- **Q-4dL6-2 (answers Q-4b4-15).** The host argument is read (wibble,
  bounce); the root's actor dispatch passes `MeshEffectHost::ACTOR`.
  Options: (a) the hooks take `MeshEffectHost` (G2); (b) an `i32`.
  Recommend (a).
  **Settled (2026-11-18, P3-10):** (a): the hooks take `MeshEffectHost`, and the root's actor dispatch passes `MeshEffectHost::ACTOR`.
- **Q-4dL6-3 (demand on 4a g1 / 4b-1, `ModelRenderWorld`).** Four new
  methods: `mesh_group_vertex_count(groups, mesh) -> i16`,
  `run_leaf_kernel(groups, mesh, LeafKernel)`, `visit_mesh(groups, mesh,
  MeshVisitor)`, `run_bounce_kernel(groups, mesh, BounceKernel, &mut
  BounceEffect)`, standing for `_glid_entrypoint_0/1/2` with L6's kernels
  (the root's own `MeshKernel` stays `Copy` and unchanged). Options: (a)
  these; (b) a generic closure parameter (the stub log then cannot name
  the kernel); (c) one enum shared with the root. Recommend (a). Blocks
  G3.
  **Answered (2026-11-18, P2-07):** (a): the four `ModelRenderWorld` methods are added.
- **Q-4dL6-4 (demand on 4b-4).** `MeshFx::bounce_active` (`D_80135483`)
  is a count, incremented by each bounce init and decremented by each
  release (wrapping `u8`), not a flag: rename `bounce_count` and drop any
  `bool`. Blocks U6 F5, F6. Recommend: rename.
  **Answered (2026-11-18, P4-07):** `MeshFx::bounce_count: u8` (a count, wrapping), applied to 4b-4 by part A.
- **Q-4dL6-5 (against ARCHITECTURE §4.16).** §4.16 decides "a two-phase
  update (flash reads flasha)". The original updates every entry in one
  pass in order; a flash before its flash alpha reads the previous
  frame's level, one after it the current. Options: (a) one pass in the
  registry's order, as the original; (b) two phases (every flash alpha
  first). (b) changes behaviour for the maps where the flash comes first.
  Recommend (a); amend §4.16's wording. Blocks F12.
  **Answered (2026-11-18, P1-20):** (a): one pass in the registry's order, as the oracle; ARCHITECTURE §4.16's wording is amended (in the port repo, outside the plan editors' paths).
- **Q-4dL6-6 (against 4d INTERFACE F9 `MeshFxWorld`).** The plan uses
  Q-4b1-7's types (owner `MeshGroupsRef`, the vertex set
  `Option<VertexBufferRef>`, `update_vertex_effects`), the host as
  `MeshEffectHost` (not `argument: i32`), the mask as
  `MapMeshEffectKinds`, and `new_vertex_effects(section:
  Option<ModelSectionRef>, vertices: Option<VertexBufferRef>, tint: [i32;
  3])` (the C's three trailing arguments are the vertex set and a tint
  passed to the model's copy; not `out, argument`). Plus eight methods
  for wave 5 (F15). Recommend: amend F9 so. The scratch crate's
  `MapMeshFxWorld` is the form.
  **Answered (2026-11-18, P2-103):** Q-4b1-7's types (`MeshGroupsRef`, the vertex set `Option<VertexBufferRef>`), and the interface F9 amended to the scratch crate's `MapMeshFxWorld`.
- **Q-4dL6-11 (O5 narrowing).** (1) `create_mesh_effect_as`: `range_id`
  and `mesh` stay `i32` (no narrowing: the specification covers any
  `int`; only literals reach it, from four wave-5 kinds' C, none
  data-driven, no pointer). (2) `MeshEffectHost` keeps the `i32` (no
  narrowing). (3) `kinds` stays a raw `u32` inside the newtype. Nothing
  is narrowed in U1; the question records the evidence for the author.
  Recommend: no narrowing.
  **Answered (2026-11-18, P2-135):** accepted: nothing is narrowed in U1.

Further group questions, written in their units: Q-4dL6-7 (twinkle),
Q-4dL6-8 (water), Q-4dL6-9 and Q-4dL6-10 (vp), Q-4dL6-12 and
Q-4dL6-13 (furnace fire).

## 12. Checks

- [x] C of every function read in full; every function once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds: the range limits are specials (§9).
- [x] Table pointers: entry pointers are `MapEffectIndex` (O14).
- [x] Closed sets / flags: T1, T2, T3 (O2), `enabled` (O1), T7 (O4).
- [x] No `&mut` output; no stop-point exception in this unit.
- [x] No duplicate type: grepped `bt_game_core`, `bt_render`, the 4b-4
  scratch (`workers/p4b/g4/src/mesh_fx.rs`) and the 4d scratch for
  mesh-effect, host and kind types; none exists.
- [x] One representation: mesh ids are `i16` in entries, `i32` at the
  entry points (the C's `int` arguments), converted at F4.
- [x] No function over 80 lines without helpers; ≤ 7 parameters (F4 has 6).
- [x] Repeated blocks: the three hook tables are three `match`es.
- [x] No placeholder names; glossary §8.
- [x] Initialised data: the pointer tables become `match`; no values.
- [x] No bodies, formulas or quoted C.
- [x] Decisions have ids and are fixed or preferred; rejected forms §10.
- [x] Open questions with options and recommendation.
- [x] Declarations compile (`cargo check`, 2026-11-17).

**§3 documents (the group's reading):** stage F's record (§4, §8 to §11)
and its code snapshot; the 4d interface plan (§3, §4.4, §5.1, §5.2 F9,
§5.4, §5.5, §6, §7, §8, Q-4d-6), `QUESTIONS_W4_W5.md` (parts A to C for
Q-4d-*), the 4b-4 root plan `mesh_fx.md` in full and its scratch, the
4a interface §15 rows, 4b-1's `manager.md` questions and `scene_map.md`
trait, the 5-0 interface's rows for the mesh effects; the mapping
entries of all 25 TU parts (`m4c.py`); ARCHITECTURE §4.16 and the
decision log; PORTING_GUIDE §3, §6 (6.1 to 6.9), §7, §8; RULES ids
R-1.9, R-1.10, R-1.10a, R-4.1, R-4.3 to R-4.11, R-5.1, R-5.3, R-7.4 to
R-7.6; VERIFICATION §3 and §4 (and §6); REVIEW_CRITERIA §4 and §5. Read
partly: the 4b and 4c interface plans (searched for the rows L6 uses,
not read whole).
