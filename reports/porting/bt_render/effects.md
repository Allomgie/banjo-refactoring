# Findings: bt_render::effects (from core2/1E93280.c, core2/1EAC200.c, overlays/su/fade.c)

Worker w5, wave 3b layer C. **Partly ported**: 12 of about 64 functions. The module is
`crates/bt-render/src/effects.rs` with the submodules `effects/tint.rs`, `effects/fog.rs` and
`effects/screen_flash.rs`; the specifications are `verification/specs/bt_render/effects/*.toml`;
the adapter and the test are `port_tests/src/render_effects.rs` and
`port_tests/tests/render_effects.rs` of the runner.

## What is ported, and what is not

| Part | Original | Rust | Functions |
|---|---|---|---|
| screen tint | `core2/1E93280.c` | `effects::tint` | 3 of 3 |
| fog | `core2/1EAC200.c` (the fog; the cube grid's layer counts of the file are another module) | `effects::fog` | 6 of 6 |
| screen flash queue | `overlays/su/fade.c` | `effects::screen_flash` | 3 of 3 |

**Not started** (the context of this run ran out, not a blocker): the cinematic letterbox
(`core2/1E9E480.c`, 4), the underwater view (`core2/1EEE770.c`, 2), the screen transition objects
(`core2/1EA1DA0.c`, 19) with the transition overlay (`overlays/gc/transitionDll.c`, 13, submodule
`transition`), the bubble (`overlays/ch/bubble.c`, 1, submodule `bubble`), the planar mirror
(`core2/1E95F80.c`, 7) and the player's shadows (`core2/1E7F6A0.c`, 6): 52 functions. Their
mapping entries stay `planned`; `deferred.toml` gets nothing (nothing waits for anything: the work
has not been done). The skeleton specifications for these parts (`effects.toml`,
`effects/bubble.toml`, `effects/transition.toml`) are removed from the worker's copy; the
skeleton tool writes them again from the mapping.

The three finished parts are what the later parts call: the letterbox and the underwater view
draw with the tint, the tint clears the fog's colour flag, the transition overlay draws with the
tint as well. The design of the later parts, as far as it follows from this run:

- the fog's colour flag lives in `FogState`, which the tint functions take as `&mut`; whoever calls
  them (the frame state of the effects) owns one `FogState`;
- `FogEnvironment` is the model for the questions of the rest of the game (methods name the
  originals in their docs, no `doc(alias)`);
- the vector of `core2/vector.c` is `Vec<T>` wherever the original's vector grows without bound.

## Foundation additions

Two commands in `gfx/display_list.rs` and `gfx/gbi.rs`, with unit tests of the bit layout
(every field alone at its largest value, and the wrap), and one static name:

| Addition | Original |
|---|---|
| `Command::SetFogColor(Rgba8)` | `gDPSetFogColor` (`G_SETFOGCOLOR`, 0xF8) |
| `Command::SetFogFactor { multiplier: i16, offset: i16 }` | `gSPFogFactor` (`G_MOVEWORD`, `G_MW_FOG`) |
| `StaticData::TintSetup` | `D_8011A6E0`, symbol in `port_tests/src/display_list.rs` |

No existing variant or encoding is changed. The fog factor of `func_800D2A44` is the word
`0xDB080000` + the two halves, which the mapping calls `gSPFogFactor`.

## Verification

All 12 functions have at least one entry; the oracle test runs three specifications, 0
mismatches, 0 undefined cases.

| Function | Rust | Entries | Cases | Traps |
|---|---|---|---|---|
| `func_800B9990` | `call_tint_setup` | 1 | 500 | 0 |
| `func_800B99CC` | `tint_active_scissor` | 1 | 525 | 0 |
| `func_800B9A24` | `tint_rectangle` | 1 | 7700 | 0 |
| `func_800D2910` | `FogState::enable_range` | 1 | 502 | 0 |
| `func_800D2970` | `FogState::reset` | 1 | 500 | 0 |
| `func_800D298C` | `FogState::load_map` | 1 | 500 | 0 |
| `func_800D2A44` | `FogState::emit_fog_factor` | 5 (no player; player above water; player underwater; equal clip distances; far plane nearer than the near plane) | 500 each | 17, 21, 21, 0, 17 |
| `func_800D2C54` | `FogState::emit_fog_color` | 1 | 500 | 0 |
| `func_800D2CC4` | `FogState::invalidate_color` | 1 | 500 | 0 |
| `sufade_entrypoint_0` | `ScreenFlashQueue::push` | 1 | 525 + 1500 populated | 0 |
| `sufade_entrypoint_1` | `ScreenFlashQueue::draw_and_clear` | 1 | 1500 populated only | 0 |
| `sufade_entrypoint_2` | `ScreenFlashQueue::free` | 1 | 500 + 1500 populated | 0 |

- **The tint** runs `func_800E7FCC` and `func_800D2CC4` for real. The cursor input has five
  commands at most.
- **The fog's stubs**: the current map, the chain pane, player, in-use, camera and underwater flag, and
  the camera's clip range (`func_800E3CB8`, two out-parameters). The clip range is a stub, not
  `View::clip_range` run for real, because the original's function reads the *current view*
  of the camera module and the fog's case would have to build that state too; the port
  asks through `FogEnvironment::clip_range` [A]. The traps are the float conversions of the factor
  (infinite quotients for a distance of 0 or equal near and far distances); the port panics where the
  console stops, and the state written before the stop (the chosen colour) is compared.
- **The screen flash queue** is a vector of the heap. The standard generator can only make a NULL
  pointer, so the test adds populated cases like `tests/time.rs`: 0 to 8 flashes in a vector with
  room for 0 to 8 more, over random stale bytes, full one case in three. The adapter models the heap
  block of the original's vector (creation with room for one entry, an append in the room, the move of a
  full block to room for five more entries and the free of the old one) and the overlay's scratch array
  `B_80800160_sufade`; the heap records are compared, so the adapter's model is checked
  against `vector_new` and `vector_push_back`, and the port's contribution is the entries (the bytes and
  their order) and the draw. `sufade_entrypoint_1` has no standard case: with a NULL queue the original reads
  address 0, which the runner reads and the console does not (see the finding below); the port
  panics.

## Mutation check

One change at a time to the port (every comparison, boundary, constant, order and write that came to
mind in each part), each run against the oracle test (the list is the script `scripts/mutate.py` of the
worker). 55 mutations were run: 54 caught, 1 survived (equivalent).

| Part | Run | Caught |
|---|---|---|
| tint | 15 | 15 (texture step, colour order, alpha, quarter scale, each edge, tile, s, dt/dy, the fog flag in both functions, scissor x/y and width/height) |
| fog | 32 | 31 (flag bits, table end, map test, count, near/far, colour, reset, count test, slot tests, depth test, the 2.0, 256, sign of the offset, the limit, halves of the command, the flag, the order of the stubs' answers) |
| screen flash | 8 | 8 (reverse order, no clear, alpha, colour order, free) |

Two rounds were needed:

- The first round let eight survive. Six were gaps of the test: the populated cases of the draw
  compared the objects and the heap but not the display lists, and the adapter wrote the vector's `end`
  and the free without asking the port's queue; both are fixed (the comparison now includes
  `Observation::lists` and `overruns`; the adapter reads the port's queue after the call), and the draw
  and free mutants are caught.
- Two were gaps of the specification: the camera's clip range never had its far plane equal to a fog
  distance or nearer than its near plane. The specification has the special value 500 for the far plane
  and the near distance, and a fifth entry of `func_800D2A44` with the planes reversed; both mutants
  (`far < near` and `far == near` as `<=`) are caught.

The survivor is equivalent for the ranges of the specification: the multiplier converted with a saturating
`as i32` instead of `truncate_to_i32`. The conversion differs only for a multiplier beyond the `i32` range,
which needs `fog_at_far - fog_at_near` below about 2^-23 (fog distances that differ in the 7th digit);
then the offset, converted next with the same `far_z`, stops the game as well unless `fog_at_near` is exactly
0. No fog table of the game is that close, and the random cases do not reach it [A].


## Findings

### G (bugs of the game)

- **[G, unknown]** `sufade_entrypoint_1`: the draw reads the queue's vector without a NULL check; the queue
  is created by the first flash. The port panics. (Fragment: deviations.)
- **[G, latent]** `func_800D2910`: the index of the range selects 0x14 bytes of the fog block without a
  bounds check. The only caller passes 0 and 1; the port takes a two-valued `FogRangeSlot`. (Fragment:
  deviations.)

### D (decomp artefacts)

- **[D]** `func_800D2A44`: `func_800A9478` and `func_800A93E4` are declared `void *`; the chain passes a pane
  index, a player index and a camera handle (integers).
- **[D]** `func_800B9A24`: the word `0xF8…` is `G_SETFOGCOLOR`, not a prim colour (the mapping said "prim/blend
  colour"; the mapping fragment corrects its evidence). A tint is drawn in the RDP's fog colour, which is why
  it clears the fog's colour flag.
- **[D]** `sufade_entrypoint_0` passes a third argument to the two-argument `vector_new`;
  `sufade_entrypoint_2` is declared `s32` without a `return`; the cursor of `func_800B9990`, `func_800B99CC`
  is declared `u8 **`, `s32`. (Fragment: decomp_notes.)

### Q (open questions)

- **[Q]** Which fog range is which: `FogRangeSlot::Surface` and `::Submerged` follow the likely use (the
  camera's underwater flag chooses the second range, and so does having no player). The flag is
  `state[0xC]` of the effect of `core2/1EEE770.c`, whose port is still to do.
- **[Q]** The task text asks to keep the capacities of "the screen flash queue and the transition objects".
  The flash queue is a growing vector (five more entries when full), not a pool; it is `Vec<T>` with no
  capacity ([E] below). The transition objects (a pool of five) are not ported yet.

### E (equivalence decisions)

- **[E]** The vector of the flash queue is a `Vec` (`core2/vector.c` is replaced as a whole, `bt_core::collections`).
- **[E]** The fog's colour flag and the `enabled` byte of a range are `bool`; the specification keeps them
  to 0 and 1, as the original only stores those.
- **[E]** The index of a range is an enum of two values (see the G finding).
- **[E]** `sufade_entrypoint_2` returns nothing (the original has no `return`, its callers ignore the value).

### A (assumptions)

- **[A]** The adapter's model of `vector_new`/`vector_push_back` (the heap block's layout and the growth by five) is
  checked by the oracle on the original's side only through the compared heap records; the port itself has no
  vector code.
- **[A]** The camera's clip range is a stub (see Verification).
- **[A]** A flash is only drawn through `tint_active_scissor`, and the scissor is the frame state's; its
  value is taken from the block `D_8012D5D0` (the same assumption as in `bt_render::gfx::fill`).

## For the integration

- `lib_rs.txt`: `pub mod render_effects;` (the one adapter; it exposes `SPEC` and `candidate`; the
  specification of the registry entry is `tint.toml`, the test runs `SPECS`).
- Types: `FogState`, `FogRange`, `FogMapEntry`, `ScreenFlash` (`integration/types.toml`; checked on a scratch
  copy with `types_classify.py --check`, 0 problems).
- Mapping: `core2/1E93280.c` and `overlays/su/fade.c` ported; `core2/1EAC200.c` stays in progress (the cube
  grid functions of the file belong to another module).

## Part 2: letterbox, underwater view, bubble, mirror, shadows

Ported from `core2/1E9E480.c` (the letterbox, 4 functions), `core2/1EEE770.c`
(the underwater view, 2), `overlays/ch/bubble.c` (the bubble, 1),
`core2/1E95F80.c` (the planar mirror, 6 of 8) and `core2/1E7F6A0.c` (the
shadows, 2 of 6): 15 of the 20 functions the brief names. The other five are
deferred with reasons (below). Compared against the original in the runner
(`port_tests/tests/render_effects_scene.rs`, adapter
`port_tests/src/render_effects_scene.rs`, specifications
`verification/specs/bt_render/effects/{letterbox,underwater,bubble,mirror,shadow}.toml`),
0 mismatches in all entries.

| Module | Original | Functions | Kind |
|---|---|---|---|
| `effects::letterbox` | `core2/1E9E480.c` | `func_800C524C`, `func_800C52F4`, `func_800C53EC`, `func_800C5668` | `command_list` |
| `effects::underwater` | `core2/1EEE770.c` | `func_80114EEC`, `func_80114FA4` | `command_list` |
| `effects::bubble` | `overlays/ch/bubble.c` | `chbubble_entrypoint_0` | `command_list` |
| `effects::mirror` | `core2/1E95F80.c` | `func_800BC690`, `func_800BC8A0`, `func_800BCC28`, `func_800BCC58`, `func_800BCC84`, `func_800BCC90` | `command_list` |
| `effects::shadow` | `core2/1E7F6A0.c` | `func_800A5EC4`, `func_800A61D4` | `command_list` |

### Oracle results

| Function | Cases | Traps | Mismatches |
|---|---|---|---|
| `func_800C524C` `set_bar_height` | 1006 | 0 | 0 |
| `func_800C52F4` `Letterbox::start_opening` | 1006 | 0 | 0 |
| `func_800C53EC` `Letterbox::start_closing` | 1006 | 0 | 0 |
| `func_800C5668` `Letterbox::draw` | 1002 | 63 (float to int) | 0 |
| `func_80114EEC` `UnderwaterView::wobble` (mode allows / forbids) | 1002 + 1002 | 0 | 0 |
| `func_80114FA4` `UnderwaterView::draw_tint` | 1000 | 0 | 0 |
| `chbubble_entrypoint_0` `draw_bubble` | 1788 | 0 | 0 |
| `func_800BC690` `MirrorState::set_up` | 1000 | 0 | 0 |
| `func_800BC8A0` `MirrorState::release` | 1000 | 0 | 0 |
| `func_800BCC28` `MirrorState::reflect` | 1000 | 0 | 0 (B-10 values off, see below) |
| `func_800BCC58`, `func_800BCC84`, `func_800BCC90` | 1000 each | 0 | 0 |
| `func_800A5EC4` `blit_shadow_image` | 6000 | 0 | 0 |
| `func_800A61D4` `begin_shadow_model_draw` | 1000 | 0 | 0 |

### Mutation check

162 changes of the port, one at a time (comparisons, boundaries, constants, loop bounds, writes, the order of calls, swapped operands, removed statements), each run against the entries of the changed function (`scripts/mutate.py`; the oracle takes seconds, the rebuild most of the time).

| Function | Changes | Caught at once |
|---|---|---|
| `func_800C524C`, `func_800C52F4`, `func_800C53EC`, `func_800C5668` (letterbox) | 6, 12, 6, 7 | 31 of 31 |
| `func_80114EEC`, `func_80114FA4` (underwater) | 10, 13 | 10 of 10, 11 of 13 |
| `chbubble_entrypoint_0` (bubble) | 46 | 45 of 46 |
| `func_800BC690`, `func_800BC8A0`, `func_800BCC28`, `func_800BCC58`, `func_800BCC84`, `func_800BCC90` (mirror) | 26, 2, 1, 3, 1, 3 | 25 of 26, 0 of 2, 8 of 8 |
| `func_800A5EC4`, `func_800A61D4` (shadow) | 23, 3 | 22 of 23, 3 of 3 |

155 of 162 were caught at once. The seven that survived:

- **`FULL_TINT_DEPTH` 3000 to 2999** (`func_80114FA4`): a gap of the specification. The depths between 2999 and 3000 were not drawn. Closed: the specification has the special values 2999.5 and 2999.99; the change is caught now.
- **`>` to `>=` on the depth** (`func_80114FA4`): equivalent. At exactly 3000.0 the product with 0.00033333333 rounds to 1.0 in single precision, the value of the other branch.
- **`<` to `<=` in the culling of the bubble**: a gap of the specification (the case of equal squared distances needs three random numbers to agree). Closed by the unit tests of `bubble.rs` (`a_bubble_at_exactly_the_largest_distance_is_drawn`, which stops in the projection); the change fails them.
- **The mirror's buffer size** (`MIRROR_BUFFER_COMMANDS` 3000 to 6000): a gap of the adapter, which allocated the original's 0x5DC0 bytes itself. Closed: the adapter allocates the size of the port's buffers; the change is caught now.
- **Two changes in `MirrorState::release`** (`if self.active` to `if !self.active`, and no clearing of `active`): gaps of the adapter, which did the freeing from the original's flag and not from what the port did. Closed: the adapter frees when the port drops its buffers and writes back the port's `active`; both changes are caught now.
- **`& 0x1FF` to `& 0x3FF` on the tile line of the blit** (`func_800A5EC4`): equivalent. The command keeps 9 bits of the line whatever the mask (`gDPSetTile`'s `_SHIFTL(line, 9, 9)`), so a line of 512 and one of 0 give the same word; the mask is in the port because the original has it.

After the closures all 162 are caught or equivalent (the two equivalent ones are the second and the last).

### Findings: bt_render::effects part 2

- **[Q, resolved]** The open question of the fog (`FogRangeSlot`): the flag the fog asks the player's camera for (`func_8010FFD8`) is the `submerged` byte of the underwater effect (`+0xC`, written by `func_801151C4` from a ray up to the water surface). The names `Surface` and `Submerged` of slice 1 are right; the doc of `FogRangeSlot` says so now. The mapping fragment replaces the `open_questions` of `core2/1EAC200.c`.
- **[G, latent]** `func_800A5EC4`: a width over 4096 texels gives a strip of 0 rows, so the loop never advances and writes commands without end; a width that rounds to 0 in 16 bits divides by zero. The caller passes the extents of the shadow's bounding box (at most 304 by 228). The port panics (`deviations.md`).
- **[G, unknown]** `func_800C5668`: the full height of a bar is 0 for a viewport exactly as high as the 16:9 picture of its width, and then the alpha is 0/0 or n/0 (the console stops); it is negative for a viewport wider than 16:9. The game's viewports are 304 by 228 (`deviations.md`).
- **[G, latent]** `func_800BC690` leaks the two buffers of an earlier set-up if it runs without `func_800BC8A0` in between (the port drops them).
- **[D]** `func_800BCC28`: the parameters are named `point` and `result` the wrong way round; the first is the result. The port's `MirrorState::reflect(&self, point) -> Vec3` follows the callers (`decomp_notes.md`).
- **[D]** Three structs for one letterbox bar (`LocalView`, `EntryC54F0`, `LocalEntry`), three for the underwater block, separate globals for the fields of the mirror's block, an unused argument of `func_80114EEC`, and the bubble's unwritten vertex flag and discarded first texture size (`decomp_notes.md`).
- **[Q]** The brief says 7 functions for the mirror and names `func_800BC690`, `func_800BC8A0`, `func_800BC8F8`, `func_800BC948`, `func_800BCC28`, `func_800BCC58`, `func_800BCC84`; the mapping (`functions = "all"`) has an eighth, `func_800BCC90` (a K&R definition, the appender of the mirror's matrix command), which is ported (`push_mirror_matrix`).
- **[Q]** The two deferred entries that waited for the letterbox (`func_800A8BD4` of `bt_render::gfx`, waits for `func_800C5668`; `func_800C54F0` of `bt_render::camera`, waits for `func_800C524C`) are ready now; they stay in `mapping/deferred.toml` because the functions are not ported and `check_mapping.py coverage` counts them as deferred. Whoever ports them takes the entries out. `Letterbox::bars` is what `func_800C54F0` advances (`state`, `height`, `step`, `target`), `set_bar_height` what it calls; the port of `func_800C54F0` needs nothing else from this unit.
- **[Q]** `bt_render::camera::current::Mirror` (`is_active`, `reflect`) is implemented by `MirrorState::is_reflecting` and `MirrorState::reflect`; the frame driver (wave 4) does that.
- **[Q]** `BubbleVertex` of `overlays/ch/bubble.c` is a local view of `N64Vertex`; adding it as an alias needs a complete copy of the `N64Vertex` entry (`bt_assets`), which this unit does not touch.
- **[A]** The bar state byte holds 0 to 3, the flag bytes of the mirror's and the underwater block 0 and 1, `table_index` of the underwater effect 0 (the build's table has the one entry; the specification draws 0 to 2 over three entries of its own). Other values are undefined in the port (the adapter returns `undefined` for a bar state above 3).
- **[A]** The viewport handle and the view of a slot are objects of the case and never NULL in the letterbox (the original passes the pointers on without a test; a NULL would stop `func_80015B34`/`func_80015CE8`, which are stubs).
- **[A]** The bubble's textures: the stub of `func_800D674C` returns the same sprite object for 0x9CC and 0x9CB (a stub keyed by the asset id is not built, the brief's known limit); the ids are compared as arguments and the commands point to the object with the id's offset. Which of the two ids a command names is therefore checked by the argument log and the order of the calls, not by the object.
- **[A]** The halfword at +6 of the bubble's eight vertices is not written by the original; the port writes 0 into `N64Vertex::flags` and the adapter leaves the bytes of the case's buffer as they are.
- **[A]** The integer division by zero of `func_800A5EC4` (a width that rounds to 0) is a `break` of the original (`Exception`), which the harness cannot compare with a panic (only `float_to_int` is a trap kind). The specification keeps the width out of it; a unit test checks the port's panic.
- **[E]** The letterbox keeps the five bars as an owned array; `LetterboxSlots` extends `ViewSlots` with the viewport handle and the view of a slot (tokens the frame driver hands out) and with the two functions of other modules that `set_bar_height` calls with them (`func_80015B34`, `func_80015CE8`); the original's order of calls is kept.
- **[E]** The underwater block is a struct whose flags are `bool`; the table of tints (`D_80124A50`, ROM content) is an argument indexed by `table_index`. The colour is computed in single precision as the C does (`colour + (-colour) * fade`), the result converted to `s32`.
- **[E]** The bubble writes into `FrameBuffers` (list, matrix pool, vertex pool) in place of the three cursors of `BubbleDrawContext`; the view (`func_800E3980`, `func_800E401C`), the matrix stack and the projection (`is_on_current_screen`) are what `bt_render::camera` ports. The 32 by 32 copy of the colour image is `Address::ImageAt`.
- **[E]** The mirror's two buffers are owned `DisplayList`s of 3000 commands (0x5DC0 bytes); the fixed-point matrix of the mirror is `Address::MirrorMatrix` (a field of the mirror's state, not data of the build); the table of the mirrors is an argument.
- **[E]** The shadow blit's colour tables (`D_8011A380`, `D_8011A390`) are arguments of `begin_shadow_model_draw`, which sets two colours and the render mode of `DrawSettings`.

### B-10

`func_800BCC28` (`MirrorState::reflect`): a point component just above the smallest normal float times a matrix element below 1 gives a subnormal product; the console flushes it to zero, the port keeps it. 14 of 1048 cases differ with the B-10 values on, none with them off. Unreachable (the points are positions of the world). The specification switches the values off with that reason; `deviations_sec5.md` has the row. The wobble and the lens functions the underwater and letterbox entries run for real have no float input with bounds, so the B-10 values do not apply there.

### Additions to the foundation

- `gfx/modes.rs`: `GeometryMode::LOD`, `TextureLod`.
- `gfx/display_list.rs`: `Command::Texture` (`gSPTexture`), `Command::SetTextureLod` (`gDPSetTextureLOD`), `Command::LoadVertices` (`gSPVertex`), `Command::Triangles2` (`gSP2Triangles`, both flags 0).
- `gfx/gbi.rs`: the encodings of those four, `texture_lod_code`, and unit tests that check the bit layout by words worked out from `gbi.h`.
- `gfx/address.rs`: `Address::ImageAt { image, offset }` (a place inside an image of the platform), `Address::MirrorMatrix`, `StaticData::ShadowBlitSetup` (`D_8011A2F8`), `StaticData::ShadowBlitEnd` (`D_8011A350`).
- Runner, `port_tests/src/display_list.rs`: the arms for the two new addresses (`CaseAddresses::image_at`, `CaseAddresses::mirror_matrix`, the constant `MIRROR_MATRIX`), the two `static_symbol` arms. An adapter that points into a different object for the mirror matrix overrides `mirror_matrix`.
- `bt_render::effects::fog`: nothing changed in the code; the fragments carry the answer to the open question.

## Part 3: the screen transitions (from core2/1EA1DA0.c and overlays/gc/transitionDll.c)

Worker w1. **Partly ported**: 28 of 33 functions of the unit are ported and compared; 4 are deferred (the
draws) and 1 has no Rust counterpart (the defragmentation). The Rust modules are
`crates/bt-render/src/effects/transition_objects.rs` (the pool, `core2/1EA1DA0.c`) and
`crates/bt-render/src/effects/transition.rs` (the overlay `overlays/gc/transitionDll.c`); the
specifications are `verification/specs/bt_render/effects/transition.toml`,
`transition_objects.toml` and `transition_objects_full.toml`; the adapter and the test are
`port_tests/src/render_effects_transition.rs` and `port_tests/tests/render_effects_transition.rs`
of the runner.

### What is ported, and what is not

| Original | Rust | State |
|---|---|---|
| `func_800C9150` `func_800C91C8` `func_800C9214` `func_800C929C` `func_800C92A8` `func_800C9310` | `TransitionPool::find_or_create`, `find`, `release`, `forget_all`, `update_all`, `release_all` | ported |
| `func_800C9510` `func_800C954C` `func_800C95D4` `func_800C96CC` `func_800C9714` | `main_covers_screen`, `main_is_active`, `main_is_idle`, `has_finished`, `is_active_or_missing` | ported |
| `func_800C9588` | `main_transition_distance` | ported |
| `func_800C9598` `func_800C9610` `func_800C964C` `func_800C968C` | `start_main_entry`, `start_main_exit`, `start_main_listed`, `start_listed` | ported |
| `func_80800000_gctransitionDll` `func_8080004C_gctransitionDll` | `find_descriptor`, `find_map_transitions` | ported |
| `func_808000D8_gctransitionDll` | `Transition::start` | ported |
| `gctransitionDll_entrypoint_1` to `_9` | `start_entry_transition`, `is_idle`, `is_active`, `covers_screen`, `start_idle`, `start_exit_transition`, `start_listed_transition`, `init`, `update` | ported |
| `func_800C9484` | none | **no counterpart**: the defragmentation of the transition blocks on the heap (porting guide §6.6); the mapping target should become `none::replaced_by_std` like `func_800C9074` |
| `func_800C9358` `func_800C940C` | none | **deferred** (`deferred.toml` fragment): the draws of the pool, which call the overlay's draw |
| `gctransitionDll_entrypoint_0` `func_80800098_gctransitionDll` | none | **deferred** (`deferred.toml` fragment): the draw of one transition and the pane scale it uses |

The draw was not started: it needs the view context with its matrix stack and the model settings in
the case, a trait for the model draw `func_800DE448` (which is deferred itself and takes no list),
and the split screen for the pane scale. The pool and the overlay logic it draws from are done.

### Design

- **The pool** is the original's five pointers and its count, `TransitionPool`: an array of blocks
  (the heap blocks) next to an array of slots that hold the index of their block, so that moving a
  slot (what a release does) moves an index and the object stays. The slots behind the count keep
  what they held, like the original's stale pointers.
- **The object** is `Transition` (0x34 bytes): the id, a frame counter, a copy of the 0x14-byte
  descriptor it was started from, the kind, the clock flag, the model, the rotation, the time, the
  animation controller (an opaque 32-bit handle) and the update counter.
- **The tables** (descriptors, the list `gctransitionDll_entrypoint_7` indexes, the per-map table)
  are arguments (`TransitionData`), ROM content.
- **The environment** (`TransitionEnvironment`) stands for the animation controller (not ported, the
  trait stays small, as the brief says), the music tracks (`func_800FC6B0`, `FCB54`, `FCA90`,
  `FC8EC` of `bt_audio::music::tracks`: a trait method each, because running them for real needs
  a whole track manager that no case sets up), the world's switches, the video interface
  (`osViBlack`), the player-control lock, the two clocks, the map, and the heap's `free`.
  `bt_assets::anim::AnimationSettings` (`func_800E6A00`) runs for real.
- **A start can release the object.** `Transition::start` returns `Fate::Release` where the original
  calls `func_800C9214(self)`; the pool releases the object after the call that returned it.

### Equivalence decisions and assumptions

- **[E]** Release instead of free inside the start. The original frees the object from the pool in
  the middle of the update and then increments the freed object's counter (see G below); the port
  finishes the update and releases afterwards. The bytes of the freed block are the same, the
  adapter compares them (the block's last contents go through `free_block`).
- **[E]** `func_800C929C` (the count to 0) leaks the blocks in the original; the port drops them.
  The oracle cannot see the difference (the adapter ignores dropped blocks): assumption [A] below.
- **[E]** The callers that pass an id the prototypes do not show (`func_800C968C`, `func_800C96CC`,
  `func_800C9714`) get it as an explicit parameter.
- **[E]** The dependency on `bt_assets::anim`: `Transition::init` takes `&AnimationSettings`
  (`func_800E6A00`); that module is merged in this worktree.
- **[A]** The pool's slots in the specification point to five blocks of 0x34 bytes, the first
  `count` live (0 to 4 in `transition_objects.toml`, 5 in `transition_objects_full.toml`); a case
  never releases a block it did not allocate in the same call from a pointer given as an input
  (`func_800C9214` is compared with an object that is no slot's; its work is compared through every
  function that releases).
- **[A]** The adapter hands the original's `bzero` + `heap_alloc` result to the port as a zeroed
  `Transition`; the 2 padding bytes at 0x1E and 0x1F are not modelled and stay as they are.
- **[A]** `func_800C929C`: dropping the blocks cannot be seen by the oracle, as the port's state is
  rebuilt from the case each time.
- **[A]** Descriptor tables in the specifications have the ids 1 to 24 and end with id 0; the per-map
  table names ids in 1 to 24 and ends with map 0; the stub of `func_800EA05C` returns 2. A real
  table that names a missing descriptor (the original reads from address 1) is outside the cases
  (the port panics there).
- **[A]** The stubs of the time steps (`func_800D8FF8`, `_glintrosyncDll_entrypoint_5`) return
  values in +-1e6 ("random"), never NaN.

### Findings

- **[G, unknown]** `func_800C9150`: nothing checks the pool's count before the new pointer is stored;
  with five objects in use the sixth pointer overwrites the count byte `D_8012AB54` (and its three
  padding bytes). The port panics. In DEVIATIONS (fragment).
- **[G, latent]** `gctransitionDll_entrypoint_1` and `_6` read the kind of the looked-up descriptor
  without a test for NULL: a per-map table that names a missing descriptor makes the original read
  from address 1. The tables of the build are consistent. In DEVIATIONS (fragment); the port panics.
- **[G, reachable, harmless]** `gctransitionDll_entrypoint_9` increments the object's update counter after
  the start has released the object (`func_800C9214` freed the block). In DEVIATIONS (fragment).
- **[D]** `func_800C968C`, `func_800C96CC`, `func_800C9714` are defined without (or with) fewer
  parameters than the callers pass, and call `func_800C91C8()` without an argument, which works
  because `$a0` still holds the id. In DECOMP_NOTES (fragment).
- **[D]** `func_800C9598`, `func_800C9610`, `func_800C964C`, `func_800C968C` are declared `int` without a
  `return`. In DECOMP_NOTES.
- **[D]** `Transition49`, `TransitionQueryState`, `TransS18` and the `Actor *` of
  `gctransitionDll_entrypoint_6` are four views of the one 0x34-byte transition object. The
  descriptor tables are declared as int arrays; their asset field is a model, not a sound as the
  mapping summary says. `func_808000D8` passes float durations as `s32`. In DECOMP_NOTES.
- **[Q]** What `func_8008B188` (a flag of the animation controller, set to 0 for the zoom out) and
  `func_80090684` (the lock that the zoom sets on the player) do exactly; the port names them by use.
  What the descriptor ids 0xA, 0x10, 0x11 and 0x16 to 0x19 select in the draw (deferred). Why a flag of
  the animation settings selects the intro's clock for the time step. In the TU's `open_questions`.
- **[Q]** `func_800C9714` returns true when the transition is missing and `func_800C954C` returns false
  in the same case; `func_800C9714` is named `is_active_or_missing` for that. Whether it is meant is
  not known; the callers (`overlays/ch/fpsgame.c`) read it as "wait while it returns true".
- **[Q]** The verification kind of the two TUs is changed from the suggested `command_list` to
  `snapshot` for the ported part (none of its functions writes a display list); the draw, when it is
  ported, will be compared as a command list. `verification_source` is removed for the overlay in the
  mapping fragment.

### Foundation additions

None.

### Verification

Three specifications, 0 mismatches, 0 undefined cases, 0 traps. Every function has at least one entry
(`Transition::start` has two: with and without a descriptor). Cases per entry: 1000 to 1013 in
`transition.toml`, 1500 to 1506 in `transition_objects.toml` (count 0 to 4), 500 in
`transition_objects_full.toml` (count 5, all objects the main transition).

**Traps in the specifications.** `func_800C9214` is compared with an object that is no slot's (an input
cannot alias a state object), so its release work is compared through `release_all`, `update_all` and the
starts. The create paths run with at most four objects (the full pool overflows in the original).

**Mutation check.** 113 mutations were written; 40 were run, because the machine was loaded (about 4
minutes per build): 37 in the first selection and the 3 survivors re-run after closing the gaps.
Caught 36 of 37 first, then 39 of 40 in all: the survivors were the time step with a constant delta
(the stubs returned +-1e6, which clamps; now 0.3 and 0.45), the upper wrap boundary of the rotation
(the range had no value of exactly 360 after the quarter turn; specials 450, 270, -270 added) and
`release: last takes the slot` (`.or(self.slots[0])` on a slot that is never empty when it is read:
**equivalent**). The unrun mutations are listed in `scripts/mutate.py` of the worker.

## Wave 3 tail (2026-11-15)

The draws of the screen transitions are ported: `gctransitionDll_entrypoint_0` as `Transition::draw`,
`func_80800098_gctransitionDll` as `Transition::scale_for_pane` (both in
`bt_render::effects::transition`, `overlays/gc/transitionDll.c`), and `func_800C9358`, `func_800C940C` as
`TransitionPool::draw_pane_transitions` and `draw_main_transition` (`bt_render::effects::transition_objects`,
`core2/1EA1DA0.c`). With them all 14 functions of the overlay and 18 of the 19 transition functions of the pool's file
are ported and compared (`func_800C9484`, the defragmentation, has no counterpart). The rows "deferred" in the
table of part 3 above are superseded. The deferred draw of a frame (`func_800A73F4`, `func_800A7840`) no longer waits
for the transitions.

### Findings: bt_render::effects::transition, transition_objects (from overlays/gc/transitionDll.c, core2/1EA1DA0.c)

- **[E]** The draw does not own the things it calls: the camera of the view, the model settings and draw, the pose of
  the animation controller, the asset cache and the tint share the frame's matrix stack, matrix pool, fog and list, which
  one `&mut` cannot hand to the draw and to them at once. They are the methods of `TransitionRenderer`, called where
  and in the order the original calls them; `PaneAspect` (the pane's aspect ratio) is a trait of its own so that the
  pane scale can be called and tested without the rest, and `PaneStepper` (the split screen) is the pool's.
  The list is the draw's argument and goes to the methods that write into it. This is the pattern of
  `ParticleRenderer`.
- **[E]** The original's `func_800DE448` takes the frame's buffers from `func_800A7180()`, not from the `gdl` the draw
  was given; in the game they are the same. `draw_model` gets the list, and an implementation draws into it. The
  oracle's stub of `func_800A7180` hands out an object of its own, so the adapter's `draw_model` writes the model's
  commands and matrices into that object's cursors, and the draw's own (the camera, the filter commands, the tint,
  the pane steps) into `gdl`'s. See the first assumption below.
- **[E]** The overlay's data (the clip range `D_808010E4`/`D_808010E8`, the colours `D_808010CC`/`D_808010D8`) is ROM
  content: `TransitionDrawData` is an argument (R-1.10).
- **[E]** The raw words `0xE3001201` and `0xE3001801` are `gDPSetTextureFilter` and `gDPSetColorDither`
  (`SetTextureFilter`, `SetColorDither`): point and no dither before an animated model, bilinear and the magic square
  after a held one, bilinear alone at the end of the other kinds. Row for DECOMP_NOTES in the fragment.
- **[E]** The roll of the model's rotation is the zeroed vector's (`func_800EFD24`) unless a zoom sets it; `scale` is set
  in every path that reads it, so the port needs no initial value. The vector set-up (`func_800EFA4C`) and the clearing
  are `Vec3::new` and `Vec3::ZERO`.
- **[E]** The zoom out of the descriptor `0x11` compares the phase as a signed word (`(s32) phase < 3`); the object keeps
  it as `u32`, so the draw casts. The oracle compares the high bit (`phase` takes `0x80000000`, `0xFFFFFFFF`).
- **[E]** `func_80800098_gctransitionDll(s32 *self, f32 *scale)` reads the object's id as the pane; the port takes the
  id from the object and returns the scaled size, `scale * (aspect * 0.75)` with the ratio's product formed first
  (an association the oracle sees: `ps-association`).
- **[E]** `func_800C9358` steps to the pane `id` (negative: `None`, go on from the current pane) before every object but the
  main one, and binds the full-screen pane at the end whenever the pool is not empty, also when the main object is its
  only object. `func_800C940C` draws the first object with the id 4 and returns. Both take a second parameter that
  the original hands to the pane functions, which do not read it; the port has none.
- **[D]** Four rows for DECOMP_NOTES in the fragment: `func_80800098` reads the first word of the object as the pane;
  `gdl` is the pointer to the frame's cursors and the model draw finds the same buffers itself; the second parameter of
  the pool's draws is unused; the raw words are other-mode commands.
- **[D]** The mapping's asm review of `gctransitionDll_entrypoint_0` says the easing `func_800F1480` is used for the
  kinds `0x17` and `0x19`; the code applies it to the descriptor id `0xA` (the ids `0x17` and `0x19` shrink without
  easing). The TU's `rust_notes` in the mapping fragment says so; the asm review entry itself is not changed here.
- **[A]** The order of the model's commands among the draw's own cannot be seen by the oracle (the two sets of commands
  go to two objects, see the second finding): that the draw writes the model between its two filter commands and
  after the camera is by the code, and by the unit tests of `Transition::draw` (call order with a recording renderer),
  which compare `load_camera`, the filter commands and the model's call in one list.
- **[A]** The duration of a descriptor is not 0 (the fades and the zooms divide by it): the specifications keep it from
  a quarter of a second to 4. A duration of 0 gives an infinite or undefined progress, where the conversion of a
  fade's alpha stops (the port panics in `truncate_to_i32`, unit test
  `a_fade_with_an_infinite_progress_stops_where_the_console_does`).
- **[A]** The aspect ratio of a pane is a fixed value per entry (1.3333334, 1.7777778, 0.5): the stub's value is not a
  random float, which could be a NaN or subnormal. The pane scale has an entry per value and a `b10` reason: a size
  just above the smallest normal float times 0.375 is subnormal (the console flushes it); a zoom's size is at least
  0.1 or a table value of the order of 1.
- **[A]** `func_8008B304` (the evaluation of the animation) and `func_8008B4D4` (its pose) are stubs: their effect is
  the pose container, which the model draw's stubs do not read either. The pose, a random `i32`, goes to the pose
  variant of the model settings and on to the stub of `func_800AE160`, where it is compared.
- **[A]** The sine table is installed from the build by the test (`trig::install_tables`); the camera's rebuild and the
  ease of the zoom out read it.
- **[Q]** None.

### Verification

Two new specifications. `effects/transition_draw.toml` (module `bt_render::effects::transition`, 12 entries of the
draw and 3 of the pane scale, 400 cases each, 0 traps, 0 undefined): the entries fix the kind of the object by a layout
of their own (`Draw_hold_plain`, `Draw_zoom_in_posed`, ...: hold, zoom in, zoom out, fade, flash and the other kinds,
each with and without a controller), the ids of the descriptor that the switches test, the phase around 3 (also the
high bit) and, for the flash, times around half the duration. `effects/transition_objects_draw.toml` (module
`bt_render::effects::transition_objects`, `func_800C9358` with 40 stops of 600 cases, where a letterbox bar of height 0
divides by zero in its alpha and the traps are compared, and `func_800C940C`): the pool with up to five objects of
any kind, the split screen of `gfx/split_screen_step.toml` (the viewport pool, the five panes, the frame scissors,
the render target, the letterbox bars). Both files are generated by `scripts/gen_transition_draw.py` of the port
worker from `model/draw.toml`, `camera/current.toml`, `gfx/split_screen_step.toml` and `transition_objects.toml`, so
that the globals have one description. The callees that run for real: the camera of the view (`func_800E41CC`,
`func_800E4208`, `func_800E3C8C`, `func_800E3BAC`, `func_800E3C30`, `func_800E3CE8`, `func_800E44FC`), the model
settings and the model draw with the node walker, the tint, the ease, the step to the next pane, the letterbox draw,
the binding of the full-screen pane. The stubs: the model draw's (see `model/draw.toml`), the asset cache
(`func_800D674C`, a model object that may be missing), `func_800A7180`, `func_8008B304`, `func_8008B4D4`,
`func_800A8AF0` and `func_800E42B4`.

The adapter is `render_effects_transition.rs`. The oracle world is shared, not copied: `ModelRender` and `ModelState`
in `render_model_draw_entry.rs` (the model draw's world as the draw entry's adapter builds it, run with the frame's
buffers and written back at the end), `ScreenWorld` in `render_gfx_screen.rs` (the split screen, the letterbox and
the stubs of the step), and the public `read_view`, `write_view`, `view_bytes` and `pointee` of `render_camera.rs`.
The `Pool` of the draw entry's adapter now answers the question whether the translation of the stack fits a
fixed-point matrix (`translation_exceeds_fixed_point`), where it stopped on it before (`unreachable!`: the draw entry
never asks); its own test is unchanged. Unit tests in `transition.rs` and `transition_objects.rs` (a recording
renderer): the order of the calls and the commands of every kind, the signed phase, the fixed-size zoom out's hidden
phases, the infinite progress, the pane scale, the order of the pool's steps and draws, the full-screen pane with only
the main object, the empty pool, the negative id, the first main object.

### Mutation check (part 3)

125 mutants (111 of `Transition::draw`, `scale_for_pane` and their constants, 14 of the pool's draws): 123 caught by
the oracle, 2 survived (the camera's order, the filter and dither commands, the ids, the signs of the turns, the
sizes, the colours and the boundaries of the fades, the order of the pane steps and draws, the binding at the end,
the first main object are all caught). The two survivors are equivalent: `td-zo-reset-always` (the settings are reset
after a draw: the model draw resets them itself at its end, so a second reset changes nothing) and
`td-flash-boundary` (`<` for `<=` at the progress 0.5: both branches give exactly 1.0 there, `1.0 - 0.0 / 0.5`).
