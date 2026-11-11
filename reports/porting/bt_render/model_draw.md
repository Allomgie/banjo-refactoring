## Findings: bt_render::model, part "draw" (from core1/1E2B7B0.c, core2/1EB52C0.c, core2/1EB57A0.c, core2/1EB5E70.c, core2/1EE0310.c)

Decomp `dd255b2`. Worker w5, wave 3b. This part of `bt_render::model` is **partly ported**: four of the
five TUs are complete and compared against the original in the runner, the fifth (`core2/1EB5E70.c`, the
renderer proper) has its settings and accessors ported and its geometry handlers and draw entry deferred.

### Status

| TU | Functions | Ported | Dropped | Deferred | Module | Specification |
|---|---|---|---|---|---|---|
| `core1/1E2B7B0.c` | 1 | 1 | 0 | 0 | `model::reflection` | `draw_look_at.toml` |
| `core2/1EB52C0.c` | 11 | 9 | 2 (`func_800DBB5C` empty, `func_800DBB64` defragmentation) | 0 | `model::anim_textures` | `draw_anim_textures*.toml` (5 files) |
| `core2/1EB57A0.c` | 8 | 7 | 1 (`func_800DC060` defragmentation) | 0 | `model::points` | `draw_points.toml` |
| `core2/1EE0310.c` | 8 | 6 (and the K&R helper) | 2 (`func_80106A20` empty, `func_80106A60` defragmentation) | 0 | `model::actor_lighting` | `draw_actor_lighting.toml` |
| `core2/1EB5E70.c` | 88 | 49 (settings, accessors, lifecycle) | 1 (`func_800DF874` defragmentation) | 38 (36 handlers and node walker, 3 draw functions; see below) | `model::settings` | `draw_settings.toml`, `draw_settings_stack.toml` |

The skeleton `draw.toml` is replaced by ten specifications named `draw_*.toml` (the split by TU and by the
state each part needs); every `[[function]]` of them has an adapter arm and passes.

### What is deferred, and why

`func_800DC580` to `func_800DE2A4` (the helpers, the 33 handlers of the geometry commands and the node
walker) and `func_800DE448`, `func_800DE498`, `func_800DF944` (the draw entry and its two callers) are not
ported: the porting session ended with the budget before they were started. Nothing in the runner stops the
handlers (they run through the table `D_8012CF8C`, and the handlers are in the TU, so the original can run
them); the design they need is described in the deferred entries (`mapping/deferred.toml`, two entries) and
here:

- the nodes are bytes of the model asset read by address: a `ModelMemory` trait with the `ModelAddress`
  of `bt_render::model::settings` (the original's pointer word, never used as a number);
- the commands they write point into the model's display-list block: an `Address` variant for a place in a
  model asset (`Address::ModelData`), with its arm in `port_tests::display_list::operand`;
- the matrices of the frame: the handlers write `mlMtxApply` into the frame's matrix buffer and a
  `gSPMatrix` push or pop; `bt_render::camera::current::MatrixPool` and `Command::Matrix` exist;
- the three tables of handlers (`D_8012306C`, `D_801230D0`, `D_80123134`) are `GeometryTable::{Local, Scaled,
  ScaledAndMoved}` and an enum with a `match` for the 25 commands (the settings already select the table);
- the bone matrix of a bone (`func_800ADE2C`, the runtime part of `bt_render::model`) goes through a trait.

The draw entry's callbacks (`D_8012C9A8`, `D_8012C9B0`, the tables `D_80123030` and `D_80123038`) are function
pointers of the original; the port stores them as ids (`DrawHook`) and the environment resolves them. The
oracle cannot call a function pointer that a case global holds if it leads out of the allowed code, so the
paths with callbacks stay unverified (assumption).

### Design decisions a reviewer should check

- **Settings.** `D_8012C82x`..`D_8012CA3x` and the render-context words at `D_8012C948` are one struct,
  `DrawSettings`, with the context as a field (`RenderContext`, catalogue `ModelRenderContext`). The setters
  and the reset are methods. `D_8012C9A4` is the alpha of the environment colour (a finding below), so it is
  `env_color[3]` and not a field of its own.
- **Addresses.** A pointer to model data (the texture, display-list and vertex blocks, the packed vertices,
  the vertex normals, the skin matrices, the section at +0x28) is a `ModelAddress`, the original's pointer
  word; a callback is a `DrawHook`; the pose container and the point buffer are handles. The renderer
  never computes with these words (only adds offsets), and reads through them only via the environment.
  The alternative, typed references into `bt_assets::model::Model`, needs the owner of the model data
  (the asset cache) to be ported; this is the shape the handlers need.
- **Render-mode table.** `D_80122DC8` and the nine words after it are the opaque and translucent list of each
  of five modes; the port's table holds `Address::Static(StaticData::Model…Modes…)`, eight new names with
  their symbols (`port_tests::display_list::static_symbol`).
- **Dropped functions** are the heap defragmentation and an empty body, as in the other units; the module docs
  say which.
- **The free list of the animated textures** keeps the link beside the slot (`bt_core::collections`); the
  original keeps it over the stride of the first entry. The adapter lays it over the stride of a free slot, and
  the specifications that write a slot's first entry (`func_800DBBF8`) have only live slots.

### Foundation additions

- `gfx/address.rs`: `StaticData::ModelOpaqueModes0..3`, `ModelTranslucentModes0..3` (the eight lists of the
  model renderer's render-mode table, `D_8011B9B0`, `D_8011C830`, `D_8011D6B0`, `D_801210B0`, `D_8011E530`,
  `D_8011F3B0`, `D_80120230`, `D_80121F30`), with `static_symbol` arms in `port_tests/src/display_list.rs`.
  No other change to `display_list.rs`, `modes.rs`, `combine.rs`, `gbi.rs` or the helper.

### Findings

- **[E]** `ModelPoints` (`core2/1EB57A0.c`): the heap block of 0x118 bytes is a value; the header word is not
  kept; `func_800DC060` (a call of `defrag`) is dropped with `x = func_800DC060(x)` of its callers.
- **[G, latent]** `func_800DBEFC`, `func_800DBF38`, `func_800DBF74`, `func_800DC028`: the point index is not
  checked (23 points). The port panics. Row in the DEVIATIONS fragment.
- **[D]** `func_800DBF74`: `index_b` is declared `s32 *` and used as an index.
- **[E]** `AnimTextures` (`core2/1EB52C0.c`): the pool `D_8012C7E0` is `Option<FreeListPool<AnimTextureSlot>>`
  (created for two slots on the first allocation, grown by ten, freed when the last slot is given back);
  `func_800DBB64` and `func_800DBB5C` are dropped.
- **[G, latent]** `func_800DB9FC`, `func_800DBE28`, `func_800DBE60`: the entry number is not checked (seven
  entries). The port panics. DEVIATIONS fragment.
- **[A]** The link of a free slot lies over the stride of the first entry in the original. The port keeps it
  beside the slot. Verified by the adapter for the live slots the game uses; `func_800DBBF8` on the head or a
  free slot writes over the chain in the original, and no caller does that.
- **[E]** `reflection_look_at` (`core1/1E2B7B0.c`): returns the fixed-point matrix instead of writing it through
  a pointer; the lights are an out-parameter, stored before the conversion can stop the game. The matrix is
  written at the cursor of the frame's matrix buffer, which the draw entry does not advance, so the next
  matrix overwrites it.
- **[E]** `DrawSettings::reset` (`func_800DE318`) keeps the selectors other than 1 and 2, the visibility, the
  last colour arguments, the render callbacks and the render-mode table, as the original does; the extra
  transform's values are not kept when the mode is cleared, because they are never read unless a setter writes
  them again (assumption A).
- **[D]** `D_8012C9A4` is the last word of the colour block `D_8012C988` (+0x1C, the environment alpha); the
  nine globals `D_8012C95C` to `D_8012C980` are fields of the union `D_8012C948` (+0x14 to +0x38).
- **[D]** `func_800DF440`, `func_800DF470`, `func_800DF4A4`, `func_800DF580` and about twenty more setters are
  declared `int` without a `return`; no caller reads a value. The port returns nothing (assumption A).
  `func_800DF8D4` has no `return` for a model without zones: its value is 0, which the oracle confirms.
- **[D]** `func_800DF8F8` and `func_800DF900` take the render context as `s32[1]`/`s32[4]`.
- **[D]** The word at +0x30 of the context (`D_8012C978`) is the model's vertex normals (the section at +0x38 of
  the model header), not an extra Tooie section.
- **[D]** `core2/1EE0310.c`: bit 6 of the word at actor+0x74 is `negative` in one local struct view and `special`
  in the other. The port has one field.
- **[D]** `func_80106DA4` is a K&R function that the dossier and the skeleton miss.
- **[G, latent]** `func_800DF33C`, `func_800DF744`, `func_800DF7C4`: the selector index is not checked (60
  selectors). The port panics. DEVIATIONS fragment.
- **[Q]** The meaning of the actor bit 6 (a subtractive light or an extra light from the ambient light).
- **[Q]** Where the three callbacks (`D_8012C9A8`, `D_8012C9B0`, `D_80123030`) are wired: the owner of the
  renderer resolves a `DrawHook`; the lighting callbacks of `core2/1EE7960.c` are layer C.
- **[A]** The scratch globals the handlers write (`D_8012CED0`, `D_8012CEE0`, `D_8012CEF0`, `D_8012CF00`,
  `D_8012CF10`, `D_8012CF20`, `D_8012CF30`, `D_8012CF40`, `D_8012CF50`, `D_8012CF60`, `D_8012CF70`,
  `D_8012CF80`, `D_8012CEC8`, `D_8012CEFC`, `D_8012CF2C`) are never read before they are written (module doc
  of the handlers when they are ported); they are not state words.
- **[A]** `func_800DF330` returns the address of `D_8012C840`, the place that holds the pose container; the port returns the field (`bone_matrices_mut`), and the adapter returns the global's address.

### Functions without a caller (decomp `dd255b2`)

`func_800DBE28` (the number of frames of an animated texture entry), `func_800DBF38` (a point as integers),
`func_800DBF74` (the direction between two points), `func_800DF490` (the post-draw hook), `func_800DF4A4`
(the display-list block), `func_800DF824` (the vertex normals), `func_800DF848` (a custom render mode),
`func_800DF33C` (a selector) and `func_80106C08` (the collector). Their documents end with "No caller in the
game" where the decomp shows none (`func_800DBE28`, `func_800DBF38`, `func_800DBF74`, `func_800DF490`,
`func_800DF4A4`, `func_800DF824`, `func_800DF848`, `func_800DF33C`, `func_80106C08`: checked against the
dossier's caller column).

### Mutation check

150 mutations of the ported code (every comparison, boundary, constant, order and store of the reset, the
setters, the free-list pool, the point buffer, the look-at and the lighting) were run against the entries of the
changed function: points 9/9, look-at 4/4, animated textures 27/27, lighting 35/35, settings 78 of which 75
were caught at the first run. Three survived:

- *reset clears the render-mode table* and *release only when a pose container is set*: gaps of the
  specification (mode 4 of the table started equal to mode 0; the pose container word was never 0). Closed:
  specials for the mode-4 words and for `D_8012C840`; both are caught now.
- *the selector index check allows 60*: equivalent (index 60 still panics on the 60-element array).

## Part 2: the geometry handlers and the draw entry

Decomp `dd255b2`. Worker w6, wave 3d. Module `bt_render::model::geometry`
(`crates/bt-render/src/model/geometry.rs`), specifications
`verification/specs/bt_render/model/geometry.toml` (the draw has bone matrices) and
`geometry_no_bones.toml` (it has none), adapter `render_model_geometry` in the runner.

### Status

| TU | Functions | Ported | Deferred | Module |
|---|---|---|---|---|
| `core2/1EB5E70.c`, `func_800DC580` to `func_800DE2A4` | 36 | 36 (35 Rust items) | 0 | `model::geometry` |
| `core2/1EB5E70.c`, `func_800DE448`, `func_800DE498`, `func_800DF944` | 3 | 0 | 3 (the draw entry and its two callers) | |

The 36 functions are 2 helpers (`scaled_point`, `scaled_and_moved_point`), the 33 handlers of the 25
commands in the three tables and the walker. The two empty handlers (`func_800DC61C`, `func_800DC628`) are
one Rust item (`NodeWalker::skip_node`); every other original has an item of its own. The draw entry stays
deferred (`mapping/deferred.toml`, entry updated in the fragment): it needs the lighting callbacks of
`core2/1EE7960.c` (worker w8, at the same time), the commands `gSPLookAtX` and `gSPLookAtY`, and a decision on
the callbacks held as function pointers. What it hands to the walker is `GeometryView`.

### Design decisions a reviewer should check

- **One walker struct.** `NodeWalker` holds what the handlers share for one run: the draw's settings
  (`DrawSettings`: the render context, the table, the selectors, the level selector, the point buffer, the
  zone state), the `GeometryView` the draw entry sets up, the matrix stack, the display list, the matrix pool
  and the environment. A handler is a method; the oracle calls each directly, as the original's table does.
- **The three tables are a `match`** on the table and the command (`NodeWalker::dispatch`,
  `GeometryCommand`). The contents of `D_8012306C`, `D_801230D0` and `D_80123134` were read from the data
  file of the decomp and are written as code, which the oracle verifies: each of the 25 commands runs as the
  first node of a chain in all three tables (25 entries of `func_800DE2A4`). This is the previous porter's
  design (see "What is deferred" above); the author should confirm that the dispatch counts as logic and
  not as ROM data (R-1.10).
- **Triplicates are three methods** with a private helper that places the points (`Placement`): the copies
  differ in the operation that places a point (the matrix stack, the scale, the scale and the position) and
  the level-of-detail and sort nodes of the first table have a branch the others lack (the level selector,
  the bone flag), so one method with a parameter would hide a branch that only one copy has.
- **The environment** (`GeometryEnvironment`) is eight methods: the bone matrix (`func_800ADE2C`), the point
  store (`func_800DC028`), the two visibility tests of the camera (`func_800E3E8C`, `func_800E3D0C`), the two
  overlay entries of the zone node (`_dbzone_entrypoint_0`, `_glzone_entrypoint_3`), the sphere-map pass of
  the lighting callbacks (`func_8010F070`) and the render callback `D_8012CEC4`. `ModelMemory` reads the
  nodes. The oracle runs the bone matrix, the vector library, the matrix stack, `mlMtxApply` and
  `osVirtualToPhysical` for real and the rest as stubs.
- **The matrix cursor** of `RenderBuffers` is the frame's `MatrixPool` (`write_stack_top` is `mlMtxApply`); the
  original advances the cursor by 0x40 after the commands, the pool at the write; nothing writes into the
  pool in between (the callbacks get no buffers).
- **A command that pushes writes `0xDA380002`**, which is `Command::Matrix` with `Load` and the push flag
  (F3DEX2 xors the push flag into the word). The first version of the port had the flag off; the oracle
  found it at the first run.

### Foundation additions

- `gfx/address.rs`: `Address::ModelData { word }` (a place in the model being drawn, by the pointer word of
  the original; arm `CaseAddresses::model_data` in `port_tests/src/display_list.rs`, by default the word as a
  token), `Address::StaticAt { data, offset }` (an offset into a table of the build; arm in `operand`), and
  `StaticData::ModelModeListsFlag2`, `ModelModeListsFlag128`, `ModelModeListsFlag256` (`D_80122DF0`,
  `D_80122EB0`, `D_80122F70`, with `static_symbol` arms). No change to `display_list.rs`, `modes.rs`,
  `combine.rs`, `gbi.rs` or the existing variants.

### Findings

- **[E]** The nodes are bytes of the model asset read through `ModelMemory` at the offsets of the decomp's
  per-handler structs; the pointer arithmetic of the original (`node + offset`) is `ModelAddress::offset`.
- **[E]** The two empty handlers are one function; the three copies of a handler are three methods (above).
- **[E]** The handlers' intermediate vectors and the facing value (`D_8012CEC8`, `D_8012CED0` to `D_8012CF80`)
  are locals. A search of the decomp finds no reader of any of them outside the TU, and in the TU each is
  written before it is read \[A\]; the specification does not make them state words.
- **[A]** The draw entry sets the display-list block, the bone matrices, the table of mode lists and the
  point buffer before the walker starts; a node that needs one of them panics where the original reads
  through a NULL pointer.
- **[A]** The render callback `D_8012CEC4` is 0 in every case of the specifications: the runner cannot call a
  function pointer that a case global holds. The paths that call it (`func_800DD65C`, `func_800DD728`,
  `func_800DD998`, `func_800DE0D8`, `func_800DE1C4`) are implemented from the original and covered by the
  unit tests only. `func_800DE0D8` does nothing without the callback, so its entry compares that it does
  nothing.
- **[A]** The sphere-map pass `func_8010F070` is a stub whose out-parameter is the value the handler passes by
  pointer (`*offset += count` in the original); the entries compare the arguments (the matrix as a reference
  into the stack, the value before the call, the count) and the order of the calls. Its effect on the model's
  vertices is the lighting unit's (worker w8).
- **[A]** The overlay entries of the zone node (`_dbzone_entrypoint_0`, `_glzone_entrypoint_3`) are stubs of
  the resident loader functions, not the overlay's code: the entries compare the arguments (the zone list
  pointer, the pointer to the node's zone numbers, the count) and the order. The overlay code itself belongs
  to the zone unit.
- **[G, latent]** Rows in the DEVIATIONS fragment: a command number beyond the table, a selector index
  outside 60, a mode node without a table of mode lists, a bone matrix without bone matrices, a node that
  runs itself (offset 0).
- **[D]** Rows in the DECOMP_NOTES fragment: `func_800DE2A4` called with a third argument, the 64-bit casts
  and the mask, the two empty functions, the type of `D_8012C820`.
- **[Q]** Whether a model asset holds the commands that a scaled table skips (2, 5, 18, 21 to 24 in tables 2
  and 3, and the zone node in table 3): the node is skipped as in the original. Open question in the mapping.
- **[Q]** Which commands the models of the game use. The handlers are called through the tables only, so the
  decomp's caller column is empty for all of them; whether the commands 4, 9, 11, 19 and 20 (no handler in
  any table) occur in a model is not known.
- **[A]** `D_8012C94C` (the position pointer of the render context) is read as the three floats at the
  pointer; the port holds them as a value (`RenderContext::position`), taken when the draw starts. A handler
  cannot change the vector the pointer names.
- **[B-10]** `func_800DC580` and `func_800DC5BC` (the helpers) differ from the console with a point component
  just above the smallest normal float: DEVIATIONS section 5 fragment (unreachable). The other entries pass
  with the B-10 values on (they apply to the inputs of a function, and the handlers' floats are state and node
  fields).

### Functions without a caller (decomp `dd255b2`)

None of the 36 has a direct caller: the walker and the draw entry reach them through the tables. They are not
"no caller" in the sense of the guide; their documents do not say so.

### Mutation check

238 mutations of `geometry.rs` (one line each: every comparison and its boundary, the boolean and the
logical operators, the matrix command's flags, the offsets of the node fields (+2), the arithmetic of the
placement, and the deletion of every statement that calls the stack, the list, the pool or the walker) were
run against all entries of the three specifications. A mutant is caught if the oracle test fails, or if the
test hangs or crashes (12 of them: an endless walk or a read outside a node's object). The list was cut to one
mutant per line, and the second and third batch took every other mutant of the lines from the walker on (the
first 18 mutants of the lines before it are the first batch); the oracle takes seconds, the rebuild of the
runner about 30.

| Batch | Mutants | Caught | Survived |
|---|---|---|---|
| lines of the placement helpers, the matrix commands and the walker | 18 | 18 | 0 |
| the handlers, even mutants | 110 | 104 | 6 |
| the handlers, odd mutants | 110 | 104 | 6 |

The 12 survivors, and how each was closed:

- *The paths with the render callback* (8 mutants: the argument tests and the pop of `bone_callbacks`,
  `matrix_callbacks` and the per-list callbacks, the value read by `bone_callbacks`): not reachable by the
  oracle, because `D_8012CEC4` is 0 in every case (assumption above). Closed by four unit tests of the module
  (`a_call_with_callbacks_...`, `the_bone_callbacks_...`, `the_matrix_callbacks_...`,
  `several_lists_with_callbacks_...`); every one of the eight is caught by them.
- *`<` against `<=` and `<=` against `<` in the distance test of the level-of-detail node* (2 mutants): a
  gap of the specification (random floats are never equal). Closed by `geometry_edges.toml`: the camera at
  (3, 0, 0), the node's point at the origin, and a minimum or a maximum of 3; both mutants are caught now.
- *`facing < 0.0` against `<= 0.0` in the sort node* (1 mutant): a gap, for the same reason, and also because
  the first test returns before the second is reached when the second child exists. Closed by the same file
  (two equal points, a facing of -0, and no second child); caught now.
- *`selector > 0` against `>= 0` in the select node* (1 mutant): equivalent, because a selector of 0 has
  returned before.

A gap in the first run that the mutation list could not show: the child offset of the bone node is a byte
(`u8`), and every offset of the specification was below 128. The offset 128 is a special value of the field
now, and the mutant that reads the byte as signed is caught (checked after the change).
