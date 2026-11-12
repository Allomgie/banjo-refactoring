## Findings: bt_render::model, effects part (from overlays/db/palette.c, overlays/db/shift.c, overlays/db/morph.c, overlays/gl/packvtx.c, overlays/db/anim.c)

The vertex effects of a model that live in overlays (wave 3d, unit w7): the colour palette
entries, the texture shift, the morph targets, the packed vertex colours of the per-actor
instance cache and the CPU skinning. The renderer's draw part and the runtime part of
`bt_render::model` are other units (`model_draw.md`, `model_runtime.md`); this part adds
five submodules to them.

Ported: 15 functions of 5 TUs (the brief said 14: `overlays/db/morph.c` has 6 functions, five
entrypoints and the lookup `func_80800000_dbmorph`, which the brief counted without). All
are items of the port; `crates/bt-render/src/model.rs` has the module doc, the code is in
five files under `model/`:

| File | TU | Functions | Items |
|---|---|---:|---|
| `palette.rs` | `overlays/db/palette.c` | 2 | `unpack_entry`, `pack_entry` |
| `uv_projection.rs` | `overlays/db/shift.c` | 3 | `ShiftSection::{record_count, project_record}`, `project_onto_axes` |
| `morph.rs` | `overlays/db/morph.c` | 6 | `MorphSection::{find_record, first_field, record_count, target_count, apply_weights, transform_flagged_vertices}` |
| `vertex_instances/packed_vertices.rs` | `overlays/gl/packvtx.c` | 2 | `pack_vertices`, `PackedVertices::release` |
| `skinning.rs` | `overlays/db/anim.c` | 2 | `SkinningSection::{pose_vertices, pose_vertices_with_normals}` |

`section_bytes.rs` is a private helper (bounds-checked big-endian reads) for the three section
parsers; it ports nothing.

Compared against the original in the MIPS runner (decomp `dd255b2`): 19 entries (15 distinct
originals), 10,153 cases, 42 traps, 0 undefined, 0 mismatches. Specifications
`verification/specs/bt_render/model/palette.toml`, `uv_projection.toml`, `morph.toml`,
`vertex_instances.toml` (the packed vertex overlay; the runtime part's are
`runtime_instances*.toml`), `skinning.toml` and `skinning_rom.toml` (the same two functions over
the sections of the ROM, with big lists); adapter `port_tests/src/render_model_effects.rs`, test
`port_tests/tests/render_model_effects.rs`.

Verification kinds (R-6.5): the mapping's automatic `command_list` is changed for all five TUs:
nothing here writes a display list. `palette.c` and `shift.c` are `pure` (functions of arrays and
a section); `morph.c`, `anim.c` and `packvtx.c` are `snapshot` (they read and write defined
vertex data, and `packvtx.c` the heap). The `verification_source` keys go.

What the oracle compared, and what it could not:

- The sections (morph, shift, skinning) are assets of the case (I9). Every function that reads
  one ran on sections the test makes up (600 each; bytes the test invents, never ROM content),
  because the structure the functions rely on (the flagged vertices, the number of normals, the
  alignment) has to match the lists they work on; the morph getters and the lookup also ran on
  the morph sections of the 25 models of the ROM that have one, the walk of the targets was checked
  against the record sizes of those 25 (the test sums the parsed targets), and both skinning functions ran on the
  skinning sections of the 106 models that have one (41 with normals), with lists and buffers big
  enough for the largest (3000 vertices, 100 matrices, groups of 200 points and 781 normals).
- The assembly transforms of points and normals (`func_80116568`, `func_801163B0`,
  `core2/1EEFCA0.s`) and the scratch buffer (`func_80100480`) are stubs: the stubs write fixed
  numbers of random points and normals into the scratch objects, and the port's environment
  writes the same. The oracle therefore compares what the overlays do with the transformed
  values (the scatter, the order of the calls, the sizes, the conversions), not the transform
  itself. The transform is for the unit that ports `core2/1EEFCA0.s` (Q below).

| Original | Rust | Spec | Cases | Traps | Mismatches |
|---|---|---|---:|---:|---:|
| `dbpalette_entrypoint_0` | `unpack_entry` | `palette.toml` | 500 | 0 | 0 |
| `dbpalette_entrypoint_1` | `pack_entry` | `palette.toml` | 524 | 0 | 0 |
| `func_80800000_dbshift` | `project_onto_axes` | `uv_projection.toml` | 500 | 0 | 0 |
| `dbshift_entrypoint_0` | `ShiftSection::record_count` | `uv_projection.toml` | 600 | 0 | 0 |
| `dbshift_entrypoint_1` | `ShiftSection::project_record` | `uv_projection.toml` | 600 | 42 | 0 |
| `func_80800000_dbmorph` | `MorphSection::find_record` | `morph.toml` | 750 | 0 | 0 |
| `dbmorph_entrypoint_0` | `MorphSection::first_field` | `morph.toml` | 750 | 0 | 0 |
| `dbmorph_entrypoint_1` | `MorphSection::record_count` | `morph.toml` | 750 | 0 | 0 |
| `dbmorph_entrypoint_2` | `MorphSection::target_count` | `morph.toml` | 627 | 0 | 0 |
| `dbmorph_entrypoint_3` | `MorphSection::apply_weights` | `morph.toml` | 600 | 0 | 0 |
| `dbmorph_entrypoint_4` | `MorphSection::transform_flagged_vertices` | `morph.toml` | 600 | 0 | 0 |
| `glpackvtx_entrypoint_0 (white-ish tint)` | `pack_vertices` | `vertex_instances.toml` | 502 | 0 | 0 |
| `glpackvtx_entrypoint_0 (other tints)` | `pack_vertices` | `vertex_instances.toml` | 502 | 0 | 0 |
| `glpackvtx_entrypoint_0 (no tint)` | `pack_vertices` | `vertex_instances.toml` | 500 | 0 | 0 |
| `glpackvtx_entrypoint_1` | `PackedVertices::release` | `vertex_instances.toml` | 501 | 0 | 0 |
| `dbanim_entrypoint_0` | `SkinningSection::pose_vertices` | `skinning.toml` | 600 | 0 | 0 |
| `dbanim_entrypoint_1` | `SkinningSection::pose_vertices_with_normals` | `skinning.toml` | 600 | 0 | 0 |
| `dbanim_entrypoint_0 (ROM)` | `SkinningSection::pose_vertices` | `skinning_rom.toml` | 106 | 0 | 0 |
| `dbanim_entrypoint_1 (ROM)` | `SkinningSection::pose_vertices_with_normals` | `skinning_rom.toml` | 41 | 0 | 0 |

Mutation check: 153 changes, one at a time, of every comparison, boundary, constant, offset, operand and
order in the five files that I could think of (`scripts/mutate.py` of the worker: it applies a change,
touches the source, runs the oracle of the changed module's specifications and restores the file);
150 were caught, 1 does not compile, 2 are equivalent. The first run had 8 survivors; 5 were gaps and are
closed:

- `dbmorph_entrypoint_4` reads the points from the instance's list when it is dirty and from the base list
  otherwise; the stub of the transform overwrites the scratch buffer, so the source was invisible
  (`if dirty` inverted survived). The stubs of `func_80116568` now log the first 12 values of their
  source (`i16[12]`) in place of its pointer, and `func_801163B0` the first 16 bytes of its normals
  (`i8[16]`), built by the adapter from the port's parsed values: that compares the gather and the
  parsing of the points and normals (three mutants of the skinning parser: the points' offset, the
  normals' stride and their byte order survived the same way).
- `pack_vertices` with the palette skipped for a vertex whose flags word is 0 survived: random flags
  words are almost never 0. `PackList` has the flags of vertices 0 and 1 with the special value 0.

The other survivors are equivalent: `((x * f) as u32) >> 8` as a byte equals the arithmetic shift as a
byte (the shifts differ only above bit 23), and a change that disabled the tint without a palette
that I wrote with an empty body. The one that does not compile was the unsigned conversion for the
skinning's normals (the function is not imported there); the same change in the morph's colour
channel was caught.

## Findings: bt_render::model::{palette, uv_projection, morph, skinning, vertex_instances::packed_vertices}

- **[Q]** The assembly unit `core2/1EEFCA0.s` (`func_801163B0`, `func_8011649C`, `func_801164E0`,
  `func_80116568`, `func_80116684`) is mapped to `bt_render::model` as a `[[non_c]]` unit and nobody
  has ported it. `skinning` and `morph` need two of its functions: they are methods of
  `SkinningEnvironment` (like `func_80116684` in `bone_matrices`), the oracle stubs them, and
  their maths is not checked. Who ports the unit, and whether its functions then come into
  `skinning.rs` or a module of their own, is open. (Since answered: the unit is ported as
  `bt_render::model::point_transforms`; the trait's transform methods call those ports by
  default, the oracle of these TUs keeps its stubs, and the maths is checked by the oracle of
  `point_transforms`.) The transform of the points is `round.w.s`
  of a 3x3-and-translation product (nearest even), that of the normals multiplies by a
  constant (`D_80126630`, whose bits are those of 1/127) and the 3x3 part; the unit needs
  `mfc0`/`mtc0` of the status register (the FR bit), which the runner has not been tried
  with.
- **[D]** `dbmorph_entrypoint_2` is declared without arguments and calls the lookup without
  arguments: it works through `$a0` and `$a1`, the section and the id. The port takes both. No
  caller in the decomp (`decomp_notes.md`).
- **[D]** `DBMorphModel.dirty` is the lowest bit of the count word of the vertex list (the bit the
  instance cache sets on its copies); `Mass47DBAnimVertex` is a view of `N64Vertex`;
  `Mass44PackedVertex` is 10 bytes, not the 8 of the mapping's summary; the second argument of
  `glpackvtx_entrypoint_0` (`palette`) is the data of an animation asset in its only caller.
  `dbpalette_entrypoint_1` and `glpackvtx_entrypoint_1` are declared `s32` and have no
  `return`. `dbshift_entrypoint_1` takes the vertex list and the point as `s32`.
- **[G, latent]** Unchecked vertex numbers and counts in all three sections; the reset loops of
  `dbmorph_entrypoint_3/4` run past the list when a record counts more flagged vertices than the
  list has; the assembly transform loops run once before they test the count, so a group with 0
  points writes one point too many (`deviations.md`). All rows are "the port panics".
- **[A]** The alignment of a morph target (`(address & 3)` in the C) is relative to the section's
  first byte in the port. That is the same if the section starts at a multiple of 4, which the
  loader's alignment and the header offsets give (no model of the ROM has a section offset that is
  not a multiple of 4; checked) and which the harness's asset areas have too.
- **[A]** The zero-weight branch of `dbmorph_entrypoint_3` skips a target up to exactly `-2`, the blend
  stops at any value below `-1`; the port's parser stops at the first value below `-1` for both.
  The same for every target of the ROM's sections (the walk agrees with the record sizes). The
  oracle cannot tell the two apart (the made-up sections end with `-2`).
- **[A]** The unwritten byte of a packed vertex (`+9`) is whatever the heap block held; the oracle's
  served heap hands out zeroed blocks, so a difference there would be invisible to it. The port
  writes 0.
- **[A]** The scratch buffers' stale entries (a group with fewer normals than vertex numbers, or
  more `-1` than points) are read from the buffer the caller keeps; the oracle's stubs fill 6
  points and 8 normals, 200 points and 800 normals with the ROM's sections, and the rest of the
  scratch objects is random bytes that both sides see alike.
- **[A]** The functions with floats were run with the special values of B-10 only where the inputs are
  plain floats: `project_onto_axes` switched them off (`b10 = "…"`, a vector along (1, 1) gives
  0/0 and the original stops where the port returns NaN); `deviations_sec5.md` has its row
  (unreachable). The weights of the morph and the moving point of the texture shift are
  small-integer products that cannot be subnormal (a halfword or an integer times a normal
  float is not), so no row.
- **[A]** `project_onto_axes` returns NaN where the original stops on the invalid operation: a
  division of 0 by 0 (parallel axes and an offset along them). The only caller converts
  the quotient into an `int`, which stops the port too (`truncate_to_i32`), so the call
  chain agrees; the oracle compares that chain through `dbshift_entrypoint_1` (42 traps).
- **[E]** The scratch buffer of `func_80100480` becomes a `ScratchBuffers` the caller keeps. The original's
  buffer persists and grows, never shrinks, and its stale entries are read by the skinning's
  index lists; the port keeps the Vecs and grows them the same. The allocation, the frame stamp
  and the defragmentation of the slots disappear (D-20). The environment is told of each
  request in the original's order.
- **[E]** The sections are parsed once into typed records (`ShiftSection`, `MorphSection`,
  `SkinningSection`); the original walks the bytes at each call. The walks are the same (records
  by their size, targets one after the other, index lists up to the first value below `-1`). A
  section that does not parse (a negative count, bytes that end too soon) gives a `ModelError`
  where the original reads whatever follows; no section of the ROM does that.
- **[E]** The dirty bit of the instance's list is a `bool` in `MorphInstance`, not a method of
  `VertexList` (which keeps the count word whole): the adapter reads and writes bit 0.
- **[E]** The packed overlay is `vertex_instances::packed_vertices`, a submodule of the runtime part's
  `vertex_instances`, as the mapping gives `overlays/gl/packvtx.c` to that module. The environment
  trait of the instance cache (`VertexInstanceEnvironment::pack_vertices`) is implemented with
  `pack_vertices` by whoever owns the packed buffers; nothing in the merged part changed except the
  `pub mod` line and one sentence of the module doc.
- **[E]** The palette is read through a `PaletteReader` trait in the packing, once per vertex, because
  the original asks the palette overlay for each vertex and the oracle stubs that call (the
  overlay is another one than the loaded one). `PaletteEntries` implements it with
  `palette::unpack_entry`.
- **[E]** The `normal` loop of `dbanim_entrypoint_1` takes the next normal for each vertex written, as
  the original does (`norms += 3` in the vertex branch), not one per point.

Functions without a caller in the game (decomp `dd255b2`): `dbmorph_entrypoint_2` and all three
functions of `overlays/db/shift.c`; their doc comments say so. `dbmorph_entrypoint_0` has none either
(the halfword it returns has no known meaning).

Decisions a reviewer should check: 

1. The two assembly transforms (`func_80116568`, `func_801163B0`) and the scratch request
   (`func_80100480`) are methods of `skinning::SkinningEnvironment`, with the scratch buffers kept by the caller
   as `ScratchBuffers`; the methods get the whole scratch buffer as destination, because the stub writes a
   fixed number of entries. The alternative, porting the two assembly functions here, was left out: the
   unit `core2/1EEFCA0.s` is not mine, and one of them needs a constant that is initialised data
   (`D_80126630`, the bits of 1/127), which guide §8 does not let me decide. (Since: the unit is
   ported, and the transform methods default to the ports; they take the group's points and
   normals, not the group.)
2. The sections are parsed into typed records inside `bt_render` (not `bt_assets::model`, where the other
   sections' parsers are), as the brief placed the functions; they use `bt_assets::model::ModelError`
   and `VertexList`, and a private reader (`section_bytes.rs`). The dirty bit is not in `VertexList` (that
   would be a change of `bt_assets`).
3. The packed vertex overlay is a submodule of `vertex_instances`; `PackedVertex` is the full 10-byte
   catalogue type (position, colour, extra byte), not only the colour.
4. The made-up sections: the oracle's cases for morph, shift and skinning are mostly sections the test
   builds (the sizes are small so that the lists, flags and scratch objects fit); the ROM sections are used where
   the specification can hold them (the lookup and getters of the morph; both skinning functions with big
   lists in `skinning_rom.toml`), and `render_model_effects_sections.rs` checks the structure the
   port assumes on the 25 morph and 106 skinning sections (record sizes, separators, normals).
   The ROM's morph blend and transform were not run on real data (the all-flagged lists they need
   cannot be written as a layout without one field per vertex).
5. `b10` is switched off for `project_onto_axes` and the specials removed (reason in the specification
   and in `deviations_sec5.md`).
6. Verification kinds: `pure` for palette and shift, `snapshot` for the rest (the mapping's automatic
   `command_list` is wrong for all five TUs).
7. The statuses in `mapping.toml` are `verified` for the five TUs; `overlays/db/anim.c` and
   `overlays/db/morph.c` depend on stubs of unported assembly, which the reviewer may want to read as
   `ported` until the assembly unit is done.

Foundation: nothing added (no display lists). Merged parts changed: `model.rs` (the `mod` lines and the
module doc of the new part) and `vertex_instances.rs` (`pub mod packed_vertices;` and one sentence of its
doc). Open questions: the one on `core2/1EEFCA0.s` above; and whether `bt_render::model` wants
`VertexList` to carry the dirty bit.
