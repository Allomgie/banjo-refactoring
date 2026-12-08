# Port report: `world::scene::map_sections` (L10)

## Wave 4d unit l7/scene_map_sections — the sections of a map cut into boxes (the scene's part of `gc/mapsects.c`)

Worker w2, session W4_P02. Status: **32 of 32 functions ported and verified** (the 32 originals of `overlays/gc/mapsects.c`
that belong to the scene: the plan's F1 to F32; the ten spatial functions `_4` to `_7`, `_20` to `_23`, `_25`, `_26` are the
later unit `l7/spatial_map_sections`). Port in `crates/bt-game-core/src/world/scene/map_sections.rs` (types, traits, all
32 functions and the private helpers `wish_of`, `draw_neighbours`); unit tests in `map_sections/tests.rs` (80, with a
logging test world). `MapSection` and `MapSections` moved here from the provisional declarations in `map_layers.rs`
(re-exported there). Every function carries its `#[doc(alias)]`.

### Findings and function table

Three oracle tests: `world_scene_map_sections` (13 entries: the set-up, the setters, the init and the free),
`world_scene_map_sections_frame` (8: the update, the loads and the vertex sets), `world_scene_map_sections_place` (11:
the draw, the placement and the mode). 600 cases per entry per run; 0 traps ("undefined") and 0 mismatches in every
entry of the last runs (w2-o0004, w2-o0007).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `gcmapsects_entrypoint_0` (592 B) | `add_section` | 600 | 0 | 0 |
| `gcmapsects_entrypoint_1`, `_2` | `set_section_wants_sky`, `set_section_shows_translucent` | 600 each | 0 | 0 |
| `gcmapsects_entrypoint_3` | `link_sections` | 600 | 0 | 0 |
| `gcmapsects_entrypoint_10` to `_14` | `reserve_sections`, `set_next_sky_and_translucent`, `set_section_hook`, `set_point_mode`, `set_vertex_set_mask` | 600 each | 0 | 0 |
| `gcmapsects_entrypoint_8` | `refresh_sections` | 600 | 0 | 0 |
| `gcmapsects_entrypoint_24` | `sections_lost_player` | 600 | 0 | 0 |
| `gcmapsects_entrypoint_15` | `init_sections` | 600 | 0 | 0 |
| `gcmapsects_entrypoint_16` | `free_sections` | 600 | 0 | 0 |
| `gcmapsects_entrypoint_9` | `update_sections` | 600 | 0 | 0 (1 before the fix, below) |
| `func_80800250_gcmapsects` | `load_section_textures` | 600 | 0 | 0 |
| `func_8080035C_gcmapsects` | `free_section_textures` | 600 | 0 | 0 |
| `func_808003F4_gcmapsects` | `unload_section` | 600 | 0 | 0 |
| `func_808005D0_gcmapsects` | `sync_vertex_sets` | 600 | 0 | 0 |
| `func_80800A08_gcmapsects` | `load_sections` | 600 | 0 | 0 |
| `func_80800B58_gcmapsects` | `stream_sections` | 600 | 0 | 0 |
| `func_80800C54_gcmapsects` | `unload_all_sections` | 600 | 0 | 0 |
| `gcmapsects_entrypoint_17` | `prepare_sections_for_draw` | 600 | 0 | 0 |
| `gcmapsects_entrypoint_18`, `_19` | `draw_opaque_sections`, `draw_translucent_sections` | 600 each | 0 | 0 |
| `gcmapsects_entrypoint_27` | `end_drawn_section_use` | 600 | 0 | 0 |
| `func_80800DC8_gcmapsects` | `enter_section_box` | 600 | 0 | 0 |
| `func_80801174_gcmapsects` | `show_section_if_visible` | 600 | 0 | 0 |
| `func_80801320_gcmapsects` | `enter_section_sphere` | 600 | 0 | 0 |
| `func_808013C0_gcmapsects` | `hide_linked_sections` | 600 | 0 | 0 |
| `func_80801554_gcmapsects` | `place_player` | 600 | 0 | 0 |
| `func_80801640_gcmapsects` | `place_camera` | 600 | 0 | 0 |
| `func_80801724_gcmapsects` | `set_section_mode` | 600 | 0 | 0 |

Mismatches the oracle found, and their fixes (all before the runs above):

- `update_sections` (stub-call order diverged): the wanted bit of a section in the init and the update is
  `keep_all & 1` (the original's `sll 5; andi 0x20`), not `keep_all != 0`. Port bug, fixed in `init_sections` and
  `update_sections`; a unit test pins it (`the_update_wants_every_section_when_keep_all_is_odd_only`).
- `add_section` (flag word): the original writes bits 31 to 28 (cleared), 27 and 24 (set) and leaves bits 26, 25 and 23
  to 0 as the block had them. The port's record is fresh (`SectionFlags(0)` plus those writes); the adapter keeps the
  stale bits of the heap block and masks them in the comparison (`0xF900_0000` / `0x06FF_FFFF`).
- `free_sections` (block bytes): the freed block keeps the post-unload state (textures, vertex sets NULL, flags
  without drawn/wanted/held). The port drops the vector, so the adapter reproduces that leftover in the record object.
- `update_sections`, `place_player`, `place_camera` (`LeftAllowedCode`): the geometry helpers `func_800EFB24` and
  `func_800EEFD4` are real code in the entries and are in `allow`; likewise the TU's own helpers in the init/free.

### Deviations from the plan

- **The bound is `MapSectionsWorld`**: `SceneState + MapSectionsServices + JollyRogersLagoonWorld`, with the unit's own
  narrow trait `MapSectionsServices` (one method per original callee, in the manner of `MapModelServices`). The plan
  preferred the long bound alias of the kit traits; the narrow trait lets the adapter implement the callees one by one.
  Evidence: the stubs of the specification are the callees.
- **`new_mesh_groups`, `draw_model`, `sphere_is_visible` and `box_is_visible` take the section index** (plan: the
  record). The original passes the record's address; the oracle's stubs map that address to the index.
- **`MapSections::default` is the boot state with the mode `Off`** (the enum has no zero value; the init writes the
  mode before any read). Plan: not stated.
- **The frame hook is an enum, not a function pointer.** `MapSections::hook: Option<LagoonPart>` and the up-call
  `JollyRogersLagoonWorld::run_lagoon_section_hook` replace the stored pointer to the resident stubs
  `_gcmapsects_lagoon{top,mid,bot}_entrypoint_1`; the set-ups (`_entrypoint_0`) are `set_up_lagoon_sections`. **There is
  no function-pointer hook in this unit, so there is no `fn_addr_eq` unit test**; the hook mutants (`hand-2`, `hand-15`)
  are caught by unit tests of the enum.
- None of the plan's fixed decisions is changed.

### C lookups

- `gcmapsects_entrypoint_15` / `_9` (mismatch): the wanted bit is `keep_all` bit 0 only (see above).
- `gcmapsects_entrypoint_0`: which flag bits the set-up writes and that bits 26, 25 and 23 to 0 stay stale (objdump of
  `.gcmapsects`, asm-verified).
- `gcmapsects_entrypoint_15` / `_16`: the init writes +0x70 = 0.0 and +0x7C = 0 and the free writes the same; nothing reads
  them (no fields). `func_800BF704` returns the block `D_801285B0`.
- `D_808029B0_gcmapsects`: the margin (50, 50, 50) per the C source (`SECTION_MARGIN`).
- The resident stubs `_gcmapsects_lagoon{top,mid,bot}_entrypoint_{0,1}` are the set-ups and the hooks (symbol table).

### Glitch candidates and narrowed domains

Rows in `integration/deviations.md` (three):

- **G-L7-8** `add_section` (`gcmapsects_entrypoint_0`): the capacity is never compared with the count; the original
  writes past the reserved block. Panic **"map sections: no room for section N (capacity C)"**. The oracle's populate
  keeps the count below the capacity; unit tests `adding_past_the_capacity_panics`, `adding_without_a_reservation_panics`.
- **G-L7-9** `load_section_textures`, `sync_vertex_sets`: a model the cache does not give is read through the null
  asset. Panic **"map sections: model N of section I not in the cache"**. Not an oracle trap: the oracle's stubbed
  getters never trap in the original, so the case cannot be compared; four unit tests.
- **G-L7-10** `free_sections`: the mode becomes `Off` without the mode change, so a free in the `Cutscene` mode leaves the
  control mask pushed. **Reproduced**; unit test `freeing_in_a_cutscene_leaves_the_control_mask_pushed`.

Narrowed domains of the oracle:

- The lagoon's set-up stubs add nothing in the oracle (a stub cannot call `add_section` with generated sections), so
  `init_sections` with a count other than 0 and its lagoon branch are covered by unit tests only.
- The populate steps keep the section count below the capacity (G-L7-8) and give every wanted model to the cache
  (G-L7-9).
- The hook callback of the frame and place specs is one callback `hook`, mapped to `LagoonPart::Top`; which part is called
  is unit-tested.

### Declarations added or missing

`MapSections`, `MapSection`, `SectionFlags`, `SectionMode`, `LagoonPart` in `integration/types.toml` (module
`bt_game::world::scene::map_sections`; `MapSection` and `MapSections` as complete copies replacing wave 4b's provisional
entries). Traits `MapSectionsServices` (the callees) and `JollyRogersLagoonWorld` (up-call to wave 5; plan T-id) are not
catalogued (the catalogue holds no trait kind). Missing: none.

### Deferred entries closed

None.

### Oracle, unit tests, gates

- Specifications `verification/specs/bt_game_core/world/scene_map_sections{,_frame,_place}.toml` (generated by
  `scripts/gen_map_sections_specs.py`); 600 cases per entry; whole runs 2.6 s, 16.4 s and 5.5 s (far below the 400 s limit,
  so no `_VERBOSE` cap is set in the mutation targets).
- Oracle runs until green: 7 (w2-o0001 to o0007, setup, frame and place; mismatch classes: stale flag bits, freed-block
  leftover, allow lists, the `keep_all & 1` port bug).
- Unit tests: 80 in `map_sections/tests.rs` (clippy clean).
- Gate runs: see the final report.

### Mutation check

`scripts/mutants.toml` was generated once by `scripts/make_mutants.py` (375 mutants, every `.rs` file of the unit past
`#[cfg(test)]`) plus 24 hand-written mutants appended by `scripts/append_mutants.py` (`hand-0` to `hand-23`: the setters'
stores, the link's slots, the lagoon match arms, the mode and the draw constants): 399 mutants, 32 targets, unit
`sections-unit`. The hook is an enum, not a function pointer: no `fn_addr_eq` test (see Deviations).

- **w2-0001** (full round, 399): 361 caught, 25 caught-unit, 4 survived, 9 build-error.
- **w2-0002** (`--only` the four survivors, now carrying `expect = "equivalent"`): expected-equivalent, 4. **w2-0004** (same four, after the gate's clippy fix in `tests.rs`): expected-equivalent, 4.

Classification of what is not `caught`:

- **build-error (9), zero mutants:** `A11` (`1 << 32` overflows at compile time), `A44`, `A54`, `A56` (an array length changed:
  mismatched types), `A59`, `A187`, `A197`, `A263`, `A279` (an index 2 into a two-element array: rejected at compile time).
- **caught-unit, expected (25):** the boot state of `MapSections::default` (`A31` to `A42`: the oracle's case state is
  always drawn, the unit test `the_boot_state_is_zero_with_the_mode_off` and the reservation/load tests see it); `A45`
  (`<` to `<=` at the capacity: the G-L7-8 panic, a unit test); `A75` (`records.reserve`, an allocation hint the
  oracle cannot see); the init's loop over a non-empty list (`A92`, `A93`, `A95` to `A98`, `A100` to `A102`, `hand-11`,
  `hand-12`: the oracle's lagoon set-up stubs add nothing, so only the unit tests reach a count other than 0); `hand-15`
  (the hook's part: unit test).
- **Equivalent (4, each carries `expect = "equivalent"` and a reason in `mutants.toml`):** `A94` (DRAWN store in the init's
  loop: the records are fresh from `add_section`, DRAWN is clear), `A97` (WAS_WANTED = WANTED: WANTED is clear in a fresh
  record), `A99` (`keep_all & 1` to `|`: `keep_all` is 1 whenever the loop runs), `hand-13` (`load_sections(keep_all)` to
  `0`: every section is wanted by then). The oracle cannot distinguish them (its set-ups add no sections); they are
  equivalent for the port's records, not a stub gap.
- Duplicates the tool notes: `hand-12` = `A95`, `hand-20` = `A167` (same text; both run).


### Helpers (new `port_tests/src` modules without `pub const SPEC`)

- `world_scene_map_sections/world.rs` — the world of the adapters: implements `SceneState`, `MapSectionsServices` and
  `JollyRogersLagoonWorld` over the case's stubs and the heap block of `D_801285B0`.
- `world_scene_map_sections/populate.rs` — the populate steps (draw the stubs' answers first, then the sections).
- `world_scene_map_sections/driver.rs` — `run_spec` with the `MAP_SECTIONS_ONLY` and `MAP_SECTIONS_VERBOSE_CASES` switches.

### Files and fragments

Port: `map_sections.rs`, `map_sections/tests.rs`; `map_layers.rs` re-exports `MapSection`, `MapSections`. Specifications: the
three files above. Adapters: `world_scene_map_sections{,_frame,_place}.rs` and the helpers; tests
`tests/world_scene_map_sections{,_frame,_place}.rs`. Fragments (`integration/`): `mapping.toml` (the TU stays "planned";
one sentence of rust_notes: the spatial part is a later unit), `types.toml`, `deviations.md`, `lib_rs.txt`.
