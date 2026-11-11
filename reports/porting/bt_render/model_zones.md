## Findings: bt_render::model::zones and bt_render::model::mesh_groups (from overlays/db/zone.c, overlays/gl/zone.c, overlays/gl/id.c, overlays/gl/idmake.c)

Wave 3d, unit w5: the zones of a model and its mesh-group instance. `crates/bt-render/src/model/zones.rs` and
`mesh_groups.rs` have the module docs; `model.rs` lists them.

Ported: 27 functions of four overlay TUs (the brief said 20: the K&R definitions `glzone_entrypoint_2`,
`glid_entrypoint_0` to `_4` and `glidmake_entrypoint_2` are in the mapping's counts, not in the skeleton's).

| TU | Functions | Rust |
|---|---:|---|
| `overlays/db/zone.c` | 6 | `ZoneList`, `Zone::contains` |
| `overlays/gl/zone.c` | 7 | `ZoneSet`, `locate_zone` |
| `overlays/gl/id.c` | 7 | `MeshGroups` iteration and setters |
| `overlays/gl/idmake.c` | 7 | `MeshGroups` measurements and `build`, `vertex_group_section_offset`, `group_vertex_count` |

Compared against the original in the MIPS runner (decomp `dd255b2`): 4 specifications, 35 entries (26 distinct
originals), about 17,500 cases, 35 traps (the float-to-int traps of `dbzone_entrypoint_1`), 0 undefined, 0 mismatches.
Specifications `verification/specs/bt_render/model/zones.toml` (overlay `dbzone`), `zones_gl.toml` (`glzone`),
`mesh_groups_id.toml` (`glid`) and `mesh_groups.toml` (`glidmake`), one overlay each because a run loads one overlay;
adapter `port_tests/src/render_model_zones.rs` with the helper `render_model_mesh_groups.rs`, test
`port_tests/tests/render_model_zones.rs`. **Not compared: `glidmake_entrypoint_5`** (`MeshGroups::build`, unit tests
only, see Q-1).

Verification kinds (R-6.5): the mapping's automatic `command_list` for all four TUs changed to `snapshot`: none of the
functions writes a display list; they read and write defined state (zone lists, sets, instances) and the heap.

| Original | Rust | Spec | Cases | Traps | Mismatches |
|---|---|---|---:|---:|---:|
| `dbzone_entrypoint_0` | `ZoneList::any_inside` | zones | 500 | 0 | 0 |
| `func_8080010C_dbzone` (2 entries) | `Zone::contains` | zones | 503 + 505 | 0 | 0 |
| `dbzone_entrypoint_1` | `ZoneList::update_inside_flags` | zones | 503 | 35 | 0 |
| `dbzone_entrypoint_2` | `ZoneList::zone_contains` | zones | 502 | 0 | 0 |
| `dbzone_entrypoint_3`, `_4` | `first_zone_containing`, `zones_containing` | zones | 500 each | 0 | 0 |
| `glzone_entrypoint_0`, `_1`, `_2`, `_3`, `_4`, `_6` | `ZoneSet::new`, drop, `clear`, `mark`, `flag`, `any_active` | zones_gl | 500 to 503 | 0 | 0 |
| `glzone_entrypoint_5` (5 entries, other stub results) | `locate_zone` | zones_gl | 503 each | 0 | 0 |
| `glid_entrypoint_5`, `_6` | `set_vertex_list`, `set_other_vertex_list` | mesh_groups_id | 503 each | 0 | 0 |
| `glid_entrypoint_0` to `_4` (K&R) | `for_each_run`, `_in_both_lists`, `for_each_vertex`, `_with_normals`, `_of_all_groups` | mesh_groups_id | 500 each | 0 | 0 |
| `func_80800000_glidmake` (2 entries) | `applied_translation` | mesh_groups | 500 each | 0 | 0 |
| `glidmake_entrypoint_0`, `_2` (2 entries each) | `group_center`, `group_bounding_box` | mesh_groups | 500 each | 0 | 0 |
| `glidmake_entrypoint_1`, `_3`, `_4` | `vertex_group_section_offset`, `group_vertex_count`, drop | mesh_groups | 500 to 502 | 0 | 0 |
| `glidmake_entrypoint_5` | `MeshGroups::build` | none | | | |

## Design

* **Zones.** `ZoneList` is the model's zone section read from its bytes (the boxes are ROM content); the flag byte is a
  `bool`. `ZoneSet` keeps the original byte layout (count, one flag byte per zone), because `glzone_entrypoint_3`/`_4`
  index it directly and `_6` adds one: the callers use two numberings (the 1-based zone number of `locate_zone` and
  0-based ids). `locate_zone` (the lookup with hysteresis) takes its two questions to `dbzone` as the trait
  `ZoneQueries`; `ZoneList::locator` is the real pair.
* **Mesh groups.** `MeshGroups` owns the chunks (`GroupChunk`: id, `VertexRun`s, a copy of the original vertices)
  instead of the heap block with self-relative sizes. The header's two vertex-list addresses are an opaque
  `VertexListRef`; the iteration functions take the vertices as slices, the callbacks are closures. The id section
  comes from `bt_assets::model::vertex_groups::VertexGroups` (the port of `dbid`).

## What the oracle compares

* **Only one overlay is loaded in a run.** The queries to other overlays (`_dbzone_entrypoint_2/_3`, `_dbid_entrypoint_2`,
  `_dbvtxnormal_entrypoint_0`) and the asset cache (`func_800D674C`) are stubs, with the objects the I17 stubs hand out.
  The adapter makes the loader calls in the original's order and gives the port what the stub answered: for
  `glzone_entrypoint_5` through the trait, for the box and the count through an id section the adapter writes for the
  one group the stub's object stands for (the port looks the group up by id, so a wrong id is caught).
* **The callbacks** are function pointers, which the runner cannot call into the port. The callback input is the
  address of an unrelated resident function (a special value, in the specification), and that function is a stub
  that logs the call (the group id, the pointees of the original vertex and the vertex, the count, the argument).
  The port's closure makes the same logged call. The pointer's position comes from the chunk the adapter parsed;
  the bytes come from the slice the port passed (assumption \[A\] for an empty run: the bytes are the object's).
* **Fixed shapes.** The instance object has two chunks of 0x80 bytes with two runs each (counts 0 to 3), so every
  length is within the object; the vertex lists have 12 vertices.

## Mutation check

58 mutants (54 first, 4 more for `glid_entrypoint_3` once it was in the specification) of `zones.rs` and `mesh_groups.rs`, one change each (`scripts/mutate.py`): every comparison of the point
test, the scaling and the origin, the flag, `any` against `all`, the order of the search, the lookup's constant and
wrap, the set's count, size, clear range, flag value and numbering, the chunk search, every offset of the original
vertices, the run range, the box's initial value, minimum, maximum, translation and zero test, the rounding of the
centre, the id of the lookup, the count, the section, the two setters, the normals of a run. **54 of the first 54 run: 52 caught, 2 survived (both gaps, 0 equivalent); the 4 added were caught at once:**

* `point[2] <= bounds[5]` became `<`: gap. The boxes were drawn unordered, so a point on the upper z border rarely
  passed the other five tests. Closed: the boxes of the lists are ordered (minimum from -20 to 0, maximum from 0 to
  20) and `func_8080010C_dbzone` has a second entry with small boxes and points (-3 to 3), so every border is hit.
* `position` replaced by `rposition` in `first_zone_containing`: gap, same cause (a position in two zones was rare).
  Closed with the ordered boxes.

All 58 are caught after that (the two survivors and the four added re-run alone against the final specifications).

## Findings

* **[D]** `dbzone_entrypoint_2`: declared `void`, but the result of the point test stays in `$v0` and
  `glzone_entrypoint_5` branches on it through an `s32` declaration. The port returns it; the oracle compares the register.
* **[D]** `glzone_entrypoint_3` (an `s32` without a `return`), `glidmake_entrypoint_0` (an `int` without a `return`, its
  group id declared as an `s16` array but used as an `int`), `glidmake_entrypoint_1` (an `int` without a `return`; the
  register holds the section pointer): the port returns nothing, or the section offset as the last call left it.
* **[D]** `func_80800000_glidmake` returns a pointer to a translation vector (three floats at +8, tested with
  `func_800EEEA8`), not a matrix as its caller's name suggests; `func_800EF0B4` adds it to the `s16` corners.
* **[G, latent]** `glzone_entrypoint_3`, `_4`, `_6`, `_2`: no check of the zone number against the count; ep3 with 0
  overwrites the count byte. The port panics past the set and keeps the layout otherwise.
* **[G, latent]** `dbzone_entrypoint_0`, `_2`: zone ids past the list read behind it. The port panics.
* **[G, unknown]** `dbzone_entrypoint_4`: writes into the caller's buffer without a limit. The port panics when the
  slice is too small.
* **[G, latent]** `glidmake_entrypoint_5`: a group without indices reads the next record's first word; a repeated
  group id uses the first group's run count for both. The port panics for the first and builds from the group's own
  indices for the second.
* **[A]** `glidmake_entrypoint_5` (`MeshGroups::build`) is not compared with the original (Q-1). It has unit tests. The
  same arithmetic of the vertex copies is covered through the iteration functions only on the side that reads them.
* **[A]** `glid_entrypoint_1`: the two vertex lists are different memory (the port takes two `&mut` slices).
* **[A]** The callbacks of the kernels read only the vertex they are given (`glid_entrypoint_3` passes the vertex's own
  normal, not the normals behind it).
* **[A]** Negative vertex numbers, run counts and sizes: the data of the ROM has none that the port could meet; the
  port converts with `try_from` and panics.
* **[E]** The heap block of the instance is an owned structure; its header's two vertex-list addresses are an opaque
  `VertexListRef`; `glidmake_entrypoint_4` and `glzone_entrypoint_1` are `Drop`.
* **[Q-1]** `glidmake_entrypoint_5` needs the overlay `dbid` in the image (its three results fix the block's size and
  layout), or a stub keyed by value (the run count of each group id), and the address of an object a stub hands out
  (the block holds it at +0x14; pointer fields in a new block are compared as raw bytes). Both are runner steps.
  An alternative that would work today is a family of specifications with fixed index patterns and constant stub
  results (one group shape per file); it needs the address problem solved first.
* **[Q-2]** Whether the callers of `glid_entrypoint_5`/`_6` (the sky and map loaders) hold a `VertexListRef` of the
  model's own list or of a per-actor copy is theirs to decide; the type is opaque on purpose.
* **[Q-3]** The zone numbering (1-based flag index in `ZoneSet::mark`/`flag`, 0-based ids in `any_active`) is as in the
  callers; a typed `ZoneId` would need the renderer and the enemy zone tracking, both of which are later units.

## Decisions a reviewer should check

* `ZoneSet` keeps the raw byte layout (including the count-overwrite quirk) instead of a `Vec<bool>`.
* `locate_zone` over a trait; the real wiring is `ZoneList::locator` (tested in unit tests, and its two queries
  are compared separately in `zones.toml`).
* `MeshGroups::build` panics for a group without indices (the original reads garbage).
* The callback hack of the specification (an unrelated resident function as a stub) and the adapter's reading of the
  pointer positions from the parsed chunk.
* The mapping's `verification` for `overlays/gl/idmake.c` stays `ported`, not `verified`, because of Q-1.

## Additions to the foundation

None.

## Open questions

Q-1 to Q-3 above.
