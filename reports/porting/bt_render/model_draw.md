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

## Part 3: the draw entry

Decomp `dd255b2`. Worker w5, wave 3e. Module `bt_render::model::draw`
(`crates/bt-render/src/model/draw.rs`), specifications
`verification/specs/bt_render/model/draw.toml` (the draw), `draw_filled.toml` (a render context without
blocks of its own, so the draw takes them from the model), `draw_edges.toml` (the equal cases of the
culling comparisons), `draw_callbacks.toml` (the callbacks that function pointers hold) and
`draw_screen.toml` (the screen-space draw), adapter `render_model_draw_entry` in the runner. The files are
generated by `scripts/gen_spec.py` of the worker (a helper of the porter's session; the files are what
counts).

### Status

| TU | Functions | Ported | Deferred | Module |
|---|---|---|---|---|
| `core2/1EB5E70.c`, `func_800DE448`, `func_800DE498`, `func_800DF944` | 3 | 3 (2 Rust items) | 0 | `model::draw` |

`func_800DE448` (the public draw: it takes the frame's buffers from `func_800A7180` and calls
`func_800DE498`) and `func_800DE498` (the draw proper) are one Rust function, `ModelDraw::draw`, as the
guide merges thin wrappers (§6.7); each has its own entries in the specification. `func_800DF944` (the
screen-space draw for the HUD and the menus) is `ModelDraw::draw_in_screen_space`. With part 1 (47
functions) and part 2 (36), every function of `core2/1EB5E70.c` that the mapping keeps is ported
(`func_800DF874` is dropped with the heap defragmentation). The `deferred.toml` entry of the TU is
removed (fragment).

### Design decisions a reviewer should check

- **`ModelDraw` and its environment.** A struct of references (the settings, the view the walker gets,
  the environment-map state, the fog, the matrix stack, the display list, the matrix pool and the
  environment), as `NodeWalker` is. What the draw asks of the rest of the game is `DrawEnvironment`
  (supertrait `GeometryEnvironment`, so the walker runs on the same environment): the camera's position
  and scale, the asset cache, the animated textures, the pose container (make, update, write to the
  pool), the look-at ring's store, the zone and animation overlays, the projection reload, and the
  hooks and callbacks. `ScreenDrawEnvironment` adds what only the screen-space draw asks (the
  orthographic projection, the widescreen setting, the pane's aspect). `DrawMatrixPool` is `MatrixPool`
  plus the pool's next slot (the skin matrices start there). The node walker, the settings' reset, the
  reflection look-at, the fog colour and the lighting callbacks of the environment map run for real.
- **The callbacks held as function pointers** (`D_8012C9A8`, `D_8012C9B0`, the table `D_80123030`) are
  `DrawHook` ids; the environment tells which hooks a callback set holds (`callback_hooks`) and runs
  them (`run_hook`, `run_begin_callback`, `run_end_callback`); the geometry hook becomes
  `GeometryView::render_callback`. The author has not decided this; the design is kept in those four
  methods and `CallbackHooks` so that it is easy to replace. **The oracle covers these paths**, against
  the brief's expectation: the runner cannot call a function pointer a case global holds, but it stops
  a call at the entry of a stubbed function, and the pointers are memory of the build. The cases write
  the addresses of three functions of the lighting unit (`func_8010F280`, `func_8010F384`,
  `func_8010F68C`, stubbed) into the hooks and into the table `D_80123030` (a state block), and the
  adapter turns the `DrawHook` word back into the stub's name. So which callback the draw calls, with
  which arguments, between which commands, and what it leaves in `D_8012CEC4` are compared. Only the
  geometry callback's calls by the walker's handlers (lists with callbacks) stay with the unit tests of
  `bt_render::model::geometry`. The technique works for any function-pointer table that lives in memory
  (a table in the ROM's data is memory too); worth telling the other porters of wave 3.
- **Camera, asset cache, animated textures, pose container, overlays are stubs** (the view's state, which
  the oracle would otherwise need in the case, stays out): the draw's logic around them (when it asks,
  with which arguments, in which order, what it does with the answers) is what is compared. These
  functions have their own specifications. A stub answers alike for every call of a case, so the seven
  animated-texture entries answer alike and a draw that took one entry's offset for another would not
  show; the unit test `animated_textures_set_the_segments_from_15_down` answers by entry.
- **The projection reload and the orthographic projection run for real** (`ViewContext::reload_projection`
  and `load_orthographic` inside the adapter's environment, from the state words `D_8012D508`,
  `D_8012D558`, `D_8012D554` and `widescreen_enabled`), because they write into the list. `guOrtho` and
  `guMtxIdent` are stubs that write nothing (as in the camera's specification), so the pool shows zero
  matrices in front of the model matrix.
- **A skinned model multiplies the model matrix onto the projection** (`G_MTX_PROJECTION`, no push) and the
  draw's end reloads the projection with `func_800E4640` instead of popping the model-view stack: the
  comment of the decomp says "push" and is wrong (DECOMP_NOTES fragment). The bone matrices start one
  matrix after the model matrix (`D_8012C948 + 0x38` = the cursor after it plus 64 bytes), which the port
  reads from the pool (`DrawMatrixPool::next_slot`).
- **`GeometryView` is kept between draws**: it holds the globals `D_8012C820`, `D_8012CE58`, `D_8012CE98`,
  `D_8012CEA8`, `D_8012CEAC` and `D_8012CEC4`, which the draw writes and later draws read or overwrite.
- **The look-at ring.** The 32 look-ats are memory the RSP reads (`gSPLookAtX`, `gSPLookAtY`); the
  environment stores the two lights and writes the cache back (`write_look_at`), the settings keep the
  cursor. The matrix of the look-at is written at the matrix cursor, which the draw does not advance, and
  overwritten by the model matrix: the port drops it.

### Foundation additions

- `gfx/modes.rs`: `PipelineMode` (`G_PM_*`), `LookAtAxis` (`G_MVO_LOOKATX`, `G_MVO_LOOKATY`).
- `gfx/display_list.rs`: `Command::SetPipelineMode` (`gDPPipelineMode`), `Command::SetLookAt` (`gSPLookAtX`,
  `gSPLookAtY`; one variant, the macros differ in the offset only).
- `gfx/gbi.rs`: their encodings (`0xE3000800` with the data word `0x00800000` for one primitive;
  `0xDC08000A` and `0xDC08030A` for the lights) with unit tests of the words.
- `gfx/address.rs`: `Address::LookAtRing { slot, offset }` (the ring `D_8012CA40`, state of the renderer),
  `StaticData::ModelEndModes` (`D_80122DB0`).
- Runner: `static_symbol` arm, `CaseAddresses::look_at_ring` (by default the build's array; the draw's
  adapter names the case's ring object), `LOOK_AT_RING` and `LOOK_AT_SIZE`, and `write_lights_at` in the
  adapter `render_model_draw` (the lights of a slot of the ring). No existing variant or encoding changed.

### The cases

| Entry (original, Rust) | Cases | Traps | Mismatches |
|---|---|---|---|
| `func_800DE498`, `draw` | 301 | 0 | 0 |
| `func_800DE498`, `draw (no position)` | 300 | 0 | 0 |
| `func_800DE498`, `draw (no rotation, no extra transform)` | 300 | 0 | 0 |
| `func_800DE498`, `draw (not visible)` | 301 | 0 | 0 |
| `func_800DE498`, `draw (animated textures not used)` | 301 | 0 | 0 |
| `func_800DE498`, `draw (no skeleton)` | 301 | 0 | 0 |
| `func_800DE498`, `draw (too far)` | 301 | 0 | 0 |
| `func_800DE498`, `draw (distant)` | 301 | 0 | 0 |
| `func_800DE498`, `draw (model from the asset cache)` | 300 | 0 | 0 |
| `func_800DE498`, `draw (blocks from the model)`, `(blocks from the model, no skeleton)` | 301 each | 0 | 0 |
| `func_800DE448`, `draw (blocks from the model, the frame's buffers)` | 301 | 0 | 0 |
| `func_800DE498`, `draw (edge: axes)`, `(edge: distance)`, `(edge: shrink)`, `(edge: mixed axes)` | 60 each | 0 | 0 |
| `func_800DE498`, `draw (callbacks)`, `(callbacks, no skeleton)` | 301 each | 0 | 0 |
| `func_800DE448`, `draw (the frame's buffers)` | 300 | 0 | 0 |
| `func_800DE448`, `draw (the frame's buffers, model given)` | 301 | 0 | 0 |
| `func_800DF944`, `draw_in_screen_space` and its two variants (no coordinates and offset; model from the cache) | 300 each | 0 | 0 |

No traps arise: the specifications keep every matrix inside the range of the fixed-point conversion (a
first version of the `distant` entry let a position of 20000 meet an extra-transform matrix of magnitude
2, which stops the console; the adapter does not model what the stopped original had written before it
stops, so the range was narrowed). 20 unit tests of the module cover what the oracle cannot see and the
paths that are easier to state there.

`draw.toml` gives the pointers of the render context (`points_to`) an object in every case: the harness
never made one NULL, so the paths that fill the context from the model's header and make the pose
container did not run (the mutation check showed it: the offsets of the header and the pose paths
survived). `draw_filled.toml` fixes the four block pointers and the pose container to NULL.

### Findings

- **[E]** `func_800DE448` and `func_800DE498` are one Rust function (the frame's buffers are the caller's
  list and pool); each stays in the specification with its own entries.
- **[E]** The callbacks that function pointers hold are `DrawHook` ids that the environment resolves
  (above); the oracle compares them through stubs the pointers name.
- **[E]** The render context's copies of the arguments (`position`, `rotation`, `extra_transform`,
  `extra_rotation`) are values, not pointers into the draw's frame; the unit tests check them. The context
  is two state words in the specification (the scale, and the blocks from +0x14), because the first
  pointer points into the draw's frame, which a case cannot compare.
- **[E]** The geometry flags are read once; the original reads them at every use, and nothing in between
  writes the model.
- **[D]** The comment on the skinned model's matrix command says "push"; the word is a multiplication onto
  the projection without a push, and the end reloads the projection (DECOMP_NOTES fragment).
- **[D]** `ModelBinHeader`'s texture offset (+8) and flags (+0xA) are halfwords, the dossier's "+8 textures"
  read a word; the struct views the model asset (`Model`) and gets the alias in the types fragment.
- **[D]** `D_8012CA08` is `u8[]` and read as a word (the two arguments of the render callbacks); the
  look-at matrix is written and overwritten; `func_800DF944`'s `ImageStruct *model` is a model asset;
  `_dbanim_entrypoint_0` and `_1` have no prototype (DECOMP_NOTES fragment).
- **[G, latent]** Rows in the DEVIATIONS fragment: a render mode beyond the table, the skinned flag without a
  skeleton, a look-at matrix that stops the console, a look-at cursor outside the ring.
- **[A]** The animation block (+0x34) and the skin matrices (+0x38) of the render context are written by the
  draw only and cleared by its reset, so they are NULL when a draw starts (the specification fixes them
  to 0); a caller that set them would see the port use the pointer as a pool offset.
- **[A]** The camera's roll `D_8012CEB0` is written by `func_800E39A8` with the angles (the stub writes it
  into the case's object) and read by nothing; the rotation copy `D_8012CEB8` is written and read by
  nothing: the port does not keep it (a search of the decomp).
- **[A]** The stubs return one value per case: the seven animated-texture entries answer alike, the camera's
  scale is 1.0 in every entry, the sphere test answers 1 or 0 by entry.
- **[A]** The callback table has four records in the specification (the build's has more); the callback
  set is 0 to 3.
- **[Q]** Whether the author accepts `DrawHook` ids (and the four methods) as the representation of the
  callbacks held as function pointers.
- **[Q]** Which callback sets `D_80123030` holds and which the game uses; whether a model of the game has
  geometry flag 64 without a skeleton or a render mode beyond the table (both stop the port).
- **[B-10]** The entries with a scale input keep the special values off with a reason (`b10`): the products
  of a scale just above the smallest normal float are subnormal; DEVIATIONS section 5 fragment
  (unreachable; the number of cases that differ with the values on was not measured).

### Deferred entries that waited for the draw

The draw entry is ported, so three other entries of `mapping/deferred.toml` no longer wait for it
(`deferred.toml` fragment):

- `bt_render::effects::mirror` (`func_800BC948`): `waits_for = []`; what is left is the redirection of the
  cursor into the mirror's block, the frame driver's (**bt_game**, wave 4), in `waits_for_step`.
- `bt_render::effects` shadows (`func_800A5DB0`, `func_800A6250`, `func_800A69F0`, `func_800A6B24`):
  `waits_for = []`; what is left is the player, the backpack and the shadow actor's owner (**bt_game**,
  wave 4), in `waits_for_step`.
- `bt_render::effects::transition` overlay (`gctransitionDll_entrypoint_0`,
  `func_80800098_gctransitionDll`): `waits_for = []` and **nothing else**: it can be ported in the next
  batch of the effects (its draw needs the view context and the matrix stack in the case, which the
  camera's adapter shows).

### Functions without a caller (decomp `dd255b2`)

None of the three: `func_800DE448` has 36 calling TUs, `func_800DE498` 16 and `func_800DF944` 4.

### Mutation check

190 mutations of `draw.rs`, one change each: every comparison and its boundary, the boolean and logical
operators, the constants (segments, offsets of the header, flags, sizes, the blend alpha), the colour
arithmetic and channels, the fade, the commands (a deleted push, a changed enum), the order of arguments
(camera, look-at, extra transform), each reset, every flag test, the pose and zone paths, the hooks and
callbacks, and the screen-space draw. Each was run against all specifications of the unit (build about
30 s, oracle about 12 s); the survivors of the oracle were then run against the unit tests.

| Round | Mutants | Caught by the oracle | Caught by the unit tests only | Survived |
|---|---|---|---|---|
| first run | 190 | 168 | 11 | 11 |
| after the gaps below were closed (re-run of the 22 that mattered) | 190 | 181 | 5 | 4 |

The 11 that survived both, and how each was closed or judged:

- *`||` against `&&` between the y and z limits of the axis test* (2): a gap, because every position of the
  `Far` entry is far on all axes. Closed by `draw_edges.toml`, entry `mixed axes` (each axis far or near on
  its own); caught.
- *`<` against `<=` in the shrink of the draw distance*: **equivalent**, because at equality the assignment
  stores the same value.
- *The offsets of the header words +0xC (display lists) and +0x38 (normals) and the fill from the display
  lists, and the signed read of the vertex radius*: a gap, because the render context's pointers had an
  object in every case. Closed by `draw_filled.toml` (NULL blocks) and radii with the value 40000; caught.
- *`<` against `<=` at the start of the fade*: **equivalent**, because the fade factor is 256 there and
  `alpha * 256 / 256` is the alpha.
- *The bound of the look-at slot (`<` against `<=`)*: **equivalent in practice**: the cursor never leaves
  0 to 31 (the draw wraps it), and the assertion only guards that.
- *The context word the environment map is begun with*: **equivalent for the oracle**, because the end
  callback of the same draw clears it; only the lighting callbacks, which run in between, read it.
- *Not setting the geometry callback in the view* (`D_8012CEC4`): the walker's handlers that call back are
  not in the cases' node chains, and the callback is cleared at the end. Closed by a unit test (a node of
  command 17 runs the callback the callback set holds); caught there.

The 11 caught by the unit tests only in the first run: the camera's scale operator (closed: the entries
`distant` and `not visible` give the draw distance scales of 0.5 and 2; caught by the oracle now), the
header offsets of the textures and the vertices and two fill tests (closed by `draw_filled.toml`; caught
by the oracle now), the pose variant test and the pose handed to the context (closed by NULL pose
containers in `draw_filled.toml`; caught now). Five stay with the unit tests: **the pool cursor read
before the bone matrices are written** (the stub writes no matrices, so the pool does not move in the
oracle; the unit test `a_skinned_model_multiplies_the_projection...` has a stub that writes three), **the
copies of the rotation, the extra transform and the extra rotation in the render context** (the context's
pointers into the draw's frame are not state words; `the_render_context_keeps_the_arguments_of_the_draw`),
and the geometry callback above.
