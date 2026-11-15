## Findings: bt_render::gfx, the display-list foundation (from core2/1EC0F10.c, core2/1EC1380.c, core2/1E95650.c)

The first unit of wave 3b (A0). It designs the display list of the port
(typed commands, their addresses, their encoding into the words of `gbi.h`)
and ports the first functions on top of it.

Ported: 32 functions in `crates/bt-render/src/gfx/`: the render-state cache
`render_state.rs` (`core2/1EC0F10.c`, all 12), the frame set-up `frame.rs`
(`core2/1EC1380.c`, 16 of 17) and the fill rectangles `fill.rs` (the last four
functions of `core2/1E95650.c`). The display list is `display_list.rs`,
`address.rs`, `modes.rs`, `combine.rs` and `gbi.rs`; these port no function of
their own. Deferred: `func_800E7F40` (it only calls `func_80014DD4`, which a
later unit ports; fragment `deferred.toml`). The brief listed three functions
of `core2/1E95650.c`; the mapping gives `bt_render::gfx` a fourth,
`func_800BC474`, which the other three are built on (a K&R definition that
the dossier's function table does not show), so it is ported and verified
with them.

Compared against the original in the MIPS runner (decomp `dd255b2`):
52 entries (32 distinct originals), 30521 cases, 784 traps, 0 undefined, 0 mismatches. Specifications
`verification/specs/bt_render/gfx/render_state.toml`,
`render_state_unset.toml`, `frame.toml`, `frame_filter.toml` and `fill.toml`
(the skeleton `gfx.toml` is split by TU and removed; the later unit of the
module gets a new skeleton for its functions); adapter
`port_tests/src/render_gfx.rs` with the helper `port_tests/src/display_list.rs`,
test `port_tests/tests/render_gfx.rs`. The kind of all three TUs is confirmed
`command_list`: what the functions write into the list is their result. The
two TUs with globals are also compared in their state (the cache and the
scissors are block state words), which the kind does not exclude.

| Original | Rust | Spec | Cases | Traps | Mismatches |
|---|---|---|---:|---:|---:|
| `func_800E7620` | `RenderStateCache::reset` | `render_state.toml` | 500 | 0 | 0 |
| `func_800E765C` | `RenderStateCache::flush_pipe_sync` | `render_state.toml` | 500 | 0 | 0 |
| `func_800E7694` | `RenderStateCache::request_pipe_sync` | `render_state.toml` | 500 | 0 | 0 |
| `func_800E76A4` | `RenderStateCache::set_combiner` | `render_state.toml` | 503 | 0 | 0 |
| `func_800E7778` | `RenderStateCache::set_cycle_type` | `render_state.toml` | 504 | 0 | 0 |
| `func_800E7828` | `RenderStateCache::set_prim_color` | `render_state.toml` | 502 | 0 | 0 |
| `func_800E7828` | `RenderStateCache::set_prim_color` | `render_state.toml` | 503 | 0 | 0 |
| `func_800E78C8` | `RenderStateCache::set_texture_filter` | `render_state.toml` | 503 | 0 | 0 |
| `func_800E7928` | `RenderStateCache::set_texture_lut` | `render_state.toml` | 503 | 0 | 0 |
| `func_800E7988` | `RenderStateCache::set_texture_perspective` | `render_state.toml` | 502 | 0 | 0 |
| `func_800E79E8` | `RenderStateCache::begin` | `render_state.toml` | 500 | 0 | 0 |
| `func_800E7A2C` | `RenderStateCache::reset` | `render_state.toml` | 500 | 0 | 0 |
| `func_800E7A4C` | `RenderStateCache::end` | `render_state.toml` | 500 | 0 | 0 |
| `func_800E7620` | `RenderStateCache::reset` | `render_state_unset.toml` | 500 | 0 | 0 |
| `func_800E7828` | `RenderStateCache::set_prim_color` | `render_state_unset.toml` | 502 | 0 | 0 |
| `func_800E79E8` | `RenderStateCache::begin` | `render_state_unset.toml` | 500 | 0 | 0 |
| `func_800E7A4C` | `RenderStateCache::end` | `render_state_unset.toml` | 500 | 0 | 0 |
| `func_800E7A90` | `FrameState::set_scissor` | `frame.toml` | 980 | 0 | 0 |
| `func_800E7A90` | `FrameState::set_scissor` | `frame.toml` | 920 | 784 | 0 |
| `func_800E7B88` | `FrameState::load_base_state` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7BC8` | `set_depth_image` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7BC8` | `set_depth_image` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7BC8` | `set_depth_image` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7C28` | `FrameState::clear_depth_image` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7C28` | `FrameState::clear_depth_image` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7C28` | `FrameState::clear_depth_image` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7CF4` | `set_color_image` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7D4C` | `FrameState::clear_color_image` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7DAC` | `FrameState::apply_frame_scissor` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7DE4` | `clear_depth_rectangle` | `frame.toml` | 680 | 0 | 0 |
| `func_800E7DE4` | `clear_depth_rectangle` | `frame.toml` | 680 | 0 | 0 |
| `func_800E7E70` | `FrameState::begin_frame` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7E70` | `FrameState::begin_frame` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7E70` | `FrameState::begin_frame` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7EC0` | `FrameState::sync_and_apply_frame_scissor` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7EF4` | `end_frame` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7F60` | `FrameState::reset_scissor` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7FB0` | `FrameState::set_frame_scissor` | `frame.toml` | 548 | 0 | 0 |
| `func_800E7FCC` | `FrameState::active_scissor` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7FF8` | `FrameState::set_face_culling` | `frame.toml` | 507 | 0 | 0 |
| `func_800E8078` | `restore_face_culling` | `frame.toml` | 500 | 0 | 0 |
| `func_800E7A90` | `FrameState::set_scissor` | `frame_filter.toml` | 500 | 0 | 0 |
| `func_800E7A90` | `FrameState::set_scissor` | `frame_filter.toml` | 900 | 0 | 0 |
| `func_800E7C28` | `FrameState::clear_depth_image` | `frame_filter.toml` | 500 | 0 | 0 |
| `func_800E7D4C` | `FrameState::clear_color_image` | `frame_filter.toml` | 500 | 0 | 0 |
| `func_800E7DAC` | `FrameState::apply_frame_scissor` | `frame_filter.toml` | 500 | 0 | 0 |
| `func_800E7E70` | `FrameState::begin_frame` | `frame_filter.toml` | 500 | 0 | 0 |
| `func_800E7EC0` | `FrameState::sync_and_apply_frame_scissor` | `frame_filter.toml` | 500 | 0 | 0 |
| `func_800BC410` | `fill_active_scissor` | `fill.toml` | 548 | 0 | 0 |
| `func_800BC474` | `fill_rectangle` | `fill.toml` | 2660 | 0 | 0 |
| `func_800BC580` | `fill_rectangle_black` | `fill.toml` | 788 | 0 | 0 |
| `func_800BC5B0` | `fill_rectangle_farthest_depth` | `fill.toml` | 788 | 0 | 0 |

The 784 traps are the entry of `func_800E7A90` with any 32-bit values: the
console stops in the float conversion of an edge of 2^29 pixels or more, and
the port panics for the same inputs. No case is undefined in the port (the
test fails if one is).

Not compared, and how they are covered:

| What | Coverage |
|---|---|
| `RenderStateCache::new`, `FrameState::new` (the zeroed start state) | unit tests; the oracle sets every state word before a case |
| The encoding of variants no ported function writes (the other image formats and pixel sizes, the interlaced scissor modes, the coverage and depth modes and blender inputs of other render modes, the combiner inputs outside the three presets, `Address::Frame`) | unit tests in `gbi.rs`, with words worked out by hand from `gbi.h` |
| `func_800E7F40` | deferred |

## Design

- **A display list is a `DisplayList` of `Command`s** (`gfx::display_list`).
  `Command` is an enum with one variant per command the functions write, 18
  so far: `PipeSync`, `FullSync`, `EndList`, `CallList`, `SetSegment`,
  `GeometryMode`, `SetCombine`, `SetCycleType`, `SetTextureFilter`,
  `SetTextureLut`, `SetTexturePerspective`, `SetRenderMode`, `SetPrimColor`,
  `SetScissor`, `SetFillColor`, `FillRectangle`, `SetColorImage`,
  `SetDepthImage`. A function takes `&mut DisplayList` and pushes. There is
  no raw word in any variant.
- **Typed fields** (`gfx::modes`, `gfx::combine`). Modes and formats are
  enums without numbers. The combiner has an enum per place (`ColorA` to
  `ColorD`, `AlphaTerm`, `AlphaFactor`), because `gbi.h` gives one number
  to different inputs in different places. The render mode is one struct of
  flags, coverage and depth mode and the blender of each cycle; the macros'
  presets are constants (`RenderMode::TRANSLUCENT_SURFACE`, `Blend::PASS`).
  Packed numbers are value types that do what the macro does to its argument:
  `ScreenCoord::from_pixels` (the float scaling of `gDPSetScissor`, which
  stops where the console stops) and `from_whole_pixels` (the 10 bits of
  `gDPFillRectangle`), `Rgba5551::from_rgb8`, `DepthPixel`. `GeometryMode` is
  the one type with the numbers of `gbi.h`: a set of flags that the game
  itself keeps and compares as a word.
- **Addresses** (`gfx::address`). `Address::Static(StaticData)` names
  initialised data of the build (five lists so far; ROM content, never
  copied), `Segmented` is a segment and an offset, `Image` an `ImageHandle`
  of the platform, `Frame` a place in a per-frame buffer (defined for the
  later units, not used yet).
- **The encoding** (`gfx::gbi`) is the only code with bit positions: one
  `const fn` per command or family with a table of words, bits and fields
  from the macro, and a code function per enum. 15 unit tests check every
  field at its edges and every variant, against words worked out by hand.
  `encode` returns the first word and an operand that is data or the typed
  address.
- **State is owned.** `RenderStateCache` (`D_8012D580`) and `FrameState`
  (`D_8012D5D0`, `D_8012D5E0`). The redundant-change filters and the lazy
  pipe sync are kept exactly.
- **What is not ported yet goes through `FrameEnvironment`**: the render
  target (`core2/1E82660.c`), the depth image (platform), the pause and
  world-drawing questions (game). Its methods are called lazily and in the
  original's order.
- **Layout.** The five display-list files lie directly under `gfx/` and
  not in `gfx/display_list/`, because `tools/check_mapping.py tree` allows
  one level of files below a mapped module.

## What the oracle compares, and the test double

- The list: every command the original wrote from the start of the buffer to
  the cursor, against the port's commands encoded by `gbi::encode`. Static
  lists are compared as the build's symbol (`D_80123310`, `D_80123340`,
  `D_80123418`, `D_80123428`, `D_8011A730`), the call of segment 7 as its
  word, an image as the physical address of the pointer its stub returned.
- The state: the 40 bytes of the cache (its two bytes of padding included),
  the two scissors, the geometry-mode word, and the target's size (which no
  function may change); the cursor's cell; the array `func_800E7FCC` fills.
- The stub log: which of `func_8001A0A8`, `func_800A8184`, `func_800EA358`,
  `func_800A989C` and `func_800A9800` were called, in order. The branches on
  their values have an entry each (no depth image; paused; any other mode).
- Callees of other TUs run for real: the colour library (`func_800F2EFC`,
  `func_800F371C`, `func_800F2E7C`), the fill helpers from the frame set-up,
  `func_800E7FCC` from the scissor fill, and `osVirtualToPhysical`.
- Settings that hold one of a few values have a range of one valid value and
  the others as special values, because the generator has no "one of" range.
  Filters that write nothing on a repeated value have entries or files whose
  values are 0 or 1 (`frame_filter.toml`, the first entry of
  `func_800E7828`).

## Mutation check

372 mutations, one at a time, each run against the whole oracle test (the
port was rebuilt for each and the file restored after it): every comparison,
store, flush, command, order of commands and of questions to the environment,
constant and argument of the 32 functions (92 in `render_state.rs`, 93 in
`frame.rs`, 24 in `fill.rs`), the value types and presets (25 in `modes.rs`
and `address.rs`) and the encoding (138 in `gbi.rs`: every opcode, every
shift and width the functions use, the codes of the enums). Script
`scripts/mutate.py` of the worker with its log `scripts/mutation_results.txt`
(not kept in the repositories).

**363 caught, 9 survived.** The first run caught 357; three mutations showed
gaps, which are closed:

- *The scissor compared in 16 bits* (x, and height): a value past 16 bits
  whose low bits are the active field must still be written. No case had
  such a value with the other three fields equal. `frame_filter.toml` has an
  entry for it now (values of 65536 and 65537 against fields of 0 and 1);
  both mutations are caught.
- *The active scissor changed before the command is built*: only visible
  when the function then stops, and the adapter did not write the port's
  state back after a panic. It does now, so the state at a stop is compared;
  caught in all 784 stop cases.

The survivors:

| Mutation | Why it survives |
|---|---|
| The right edge of the scissor with a saturating instead of a wrapping sum | equivalent: with a left edge that converts (below 2^29), a sum that overflows is past 2^29 either way, so both stop in the same edge |
| `end_frame` resets the render target before the two commands | not visible to the oracle: the stub log and the list are compared separately [A] |
| `reset_scissor` also clears the frame scissor first | equivalent: the next line sets it |
| Whole-pixel coordinates wrap at 2048 instead of 1024 | equivalent in the list: the encoding keeps 12 bits of the quarter pixels. The unit test of `ScreenCoord::from_whole_pixels` catches it |
| Whole-pixel coordinates by the remainder with the sign | equivalent for the callers: the fill clamps every edge to 0 first, so the value is never negative. The unit test catches it |
| The command keeps 15 bits of the image width before the encoding | equivalent: the encoding keeps 12 |
| The second cycle's alpha `d` taken from the first cycle | not visible: all three presets have the same alpha `d` in both cycles. The unit test of the combiner's fields catches it |
| The code of `ColorA::Noise`; the code of `BlendColor::Fog` | no ported function writes these inputs (two of the variants that only the unit tests of `gbi.rs` cover) |

Three more mutations of the first list did not apply or compile (one used a
function that is not `const`, two had a pattern that `rustfmt` had joined);
they were repaired and are among the 372.

## Findings

- **[G, latent]** `func_800E7A90`: the scissor's edges go through a float
  (`gDPSetScissor`), so an edge of 2^29 pixels or more stops the game in the
  conversion — reachable only with an argument no caller passes (all pass
  16-bit values). Reproduced; DEVIATIONS §1.
- **[G, latent]** `func_800E7FF8`: every geometry mode other than exactly
  `G_CULL_BACK` selects the front-face list for the culling segment, also 0
  (no culling) and `G_CULL_BACK` with another flag — reachable only if a
  caller passes something other than the two culling flags, which the one
  caller does not. Reproduced; DEVIATIONS §1.
- **[G, unknown]** `func_800BC474`, `func_800BC5B0`: the rectangle's edges
  are clamped to 0 from below only and wrap at 1024 — whether the rectangle
  of `overlays/ch/jiggy/gamenew.c` (through `func_800E7DE4`) can reach past
  the screen is not traced. Reproduced; DEVIATIONS §1 and the TU's open
  questions.
- **[D]** `func_800E8078`: `core2/1EBB4F0.c` passes a second argument that the
  function does not take.
- **[D]** `func_800E7A2C`: takes the cursor and does not use it; it is the
  reset.
- **[D]** `RenderState.unk25`: a flag that `func_800E79E8` sets and
  `func_800E7A4C` clears, read by nothing. Ported as `block_open`.
- **[D]** `D_8012D5E0`: written by `func_800E7FF8`, read by nothing. Ported
  as `FrameState::face_culling`.
- **[D]** `func_800BC410`, `func_800BC580`: declare the cursor as `s32`;
  `func_800BC474` is a K&R definition.
- **[D]** `core2/1E8F430.c`: declares the setters with `s32` settings (one
  without a prototype) and passes the constants of `gbi.h` as numbers.
- **[Q]** The stopped console. When `func_800E7A90` stops in a float
  conversion, the original has moved the cursor past the command and, if the
  stop is in the right or bottom edge, stored the first word. The port panics
  before it appends. A port cannot differ from a stopped console in a way
  the game sees, but the harness compares what was stored. The adapter
  rebuilds this residue (`stopped_scissor`, from the port's own conversion
  and encoding), so that the 784 stop cases are compared in everything else
  (that both sides stop, the state, the cell).
  The alternative is to keep such inputs out of the specification (no caller
  passes them) and not to compare the stop. To be decided by the author.
- **[Q]** `block_open` and `face_culling` are state nothing reads. They are
  kept, because the original has them and the oracle compares them. Whether
  they are dropped is the author's call.
- **[Q]** `FrameEnvironment` is a seam for one wave: when `core2/1E82660.c`
  (the render target) is ported, its three render-target methods become that
  unit's type, and `TargetSize` may fold into it.
- **[Q]** `ImageHandle` is a number the platform gives a meaning to. Phase 2
  may want an enum (frame buffer, depth buffer, off-screen target) instead,
  since the backend has to tell the depth clear (the depth image bound as the
  colour image) from a colour clear; that needs the units that own those
  images.
- **[Q]** Static lists (`StaticData`) are names only. How the platform loads
  them from the ROM and interprets them (they are words of `gbi.h`, some with
  segmented addresses) is a phase 2 question, noted in the decision-log
  entry.
- **[Q]** The tree check allows one level of files below a mapped module,
  so the display list is five sibling modules of `gfx` and not
  `gfx::display_list::{address, modes, combine, gbi}`. If the nested form is
  wanted, the check needs a change.
- **[Q]** The dossier's function table does not list `func_800BC474` (a K&R
  definition with the parameter types after the parameter list); the mapping
  has it. The dossier tool may miss other K&R definitions.
- **[A]** The addresses of the image stubs (`0x80300000`, `0x80340000`) lie
  in no section of the build, so the harness keeps the physical address as a
  word and the adapter does the same — checked by the test itself: a symbol
  there would be a mismatch in every case.
- **[A]** The typed settings restrict the domain to the constants of `gbi.h`
  that the callers pass; the original's behaviour for other words (stored and
  written unchanged; a combiner above 2 writes a pipe sync and no command) is
  not run — check by the callers (`core2/1E8F430.c` is the only one).
- **[A]** A cached colour is four bytes or four times -1; mixed states are
  not run — the four words are only written together.
- **[A]** `end_frame`: whether the render target is reset before or after
  the two commands is not visible to the oracle (the stub log and the list
  are compared separately); the port keeps the original's order.
- **[A]** The zeroed start states (`new()`) are argued from the C (the
  globals are in `.bss`), not seen by the oracle.
- **[E]** Typed commands instead of words; addresses as names; `None` for
  the reset's -1; the colour kept as bytes; `func_800BC5B0` and
  `func_800BC474` through one body; the colour of `func_800BC474` as `Rgb8`;
  `func_800E7FCC` returns the rectangle; the pause test as a question to the
  game — each in the module doc of its file, with the reason.

## Decisions a reviewer should check

1. The shape of `Command` and its field types (`display_list.rs`,
   `modes.rs`, `combine.rs`): one variant per macro, the other-mode commands
   as five variants with one encoding function, `GeometryMode` as a flag
   word, `RenderMode` as one struct for both arguments of the macro.
2. Enums without numbers, all numbers in `gbi.rs`.
3. `Address` and its four kinds, and `ImageHandle` as an opaque number.
4. The flat module layout under `gfx/`.
5. `FrameEnvironment` as the interface to the render target, the platform
   and the game, and `game_is_paused` instead of the game's mode number.
6. `func_800E7F40` deferred instead of stubbed.
7. The residue of the stopped console in the adapter.
8. The specifications' way to draw "one of a few values" (a range of one
   value plus special values), and the two files for repeated values and for
   the unknown colour.

---

## Findings: bt_render::gfx, the screen (from core1/1E2B840.c, core1/1E2C940.c, core1/mlmtx.c, core1/1E31B40.c, core2/1E80A70.c, core2/1E82660.c, core2/1E99980.c, core2/1EC1990.c, core2/1EC1380.c)

The second unit of the module (wave 3b, worker w4): everything the mapping
gives to `bt_render::gfx` that the foundation above did not port. Where this
part and the part above disagree (the foundation's "deferred" and "not ported
yet" notes on `func_800E7F40`, the render target and `FrameEnvironment`), this
part is the newer state.

Ported: 53 of 57 functions, in new files directly under
`crates/bt-render/src/gfx/` and one addition to `frame.rs`:

| File | Original | Functions |
|---|---|---|
| `viewport.rs` | `core1/1E2C940.c`, the viewport pool | 9 |
| `matrix.rs` | `core1/mlmtx.c`, `mlMtxApply` and `func_80018BC4` (with libultra's `guMtxF2L`) | 2 |
| `arena.rs` | `core1/1E31B40.c`, the buffers of the frame, and `func_800A7180` of `core2/1E80A70.c` | 6 + 1 (`func_8001A570` is empty: an alias on `FrameArenas::allocate`, no entry) |
| `split_screen.rs` | `core2/1E80A70.c`, the split screen | 24 |
| `render_target.rs` | `core2/1E82660.c` | 3 |
| `offscreen.rs` | `core2/1EC1990.c` | 5 |
| `frame_copy.rs` | `core2/1E99980.c`, `func_800C0BC0` | 1 |
| `frame.rs` (`end_list`) | `func_80014DD4` of `core1/1E2B840.c` and `func_800E7F40` of `core2/1EC1380.c`, one function | 2 |
| `screen.rs` | none: `Screen`, the state the functions that cross TUs work on | 0 |

Not ported: `func_800A86D8` (defragmentation of the full-screen view, porting
guide §6.6). Deferred (fragment `deferred.toml`): `func_800A8BD4` (it calls
`func_800C5668` of `bt_render::effects`, which draws the letterbox into the
list), and `func_800A73F4` and `func_800A7840` (the drawing of a frame, a
sequence of calls into the game that append to the list). The brief counted
"about 55"; the mapping gives 57 (the K&R definitions `func_800A9828` and
`func_800A8BD4` are not in the dossier's tables; `func_800C0BC0` is missing
there because of a stray `#if 0`).

Compared against the original in the MIPS runner (decomp `dd255b2`): 91
entries (52 distinct originals), 63496 cases, 3576 traps, 0 undefined, 0
mismatches. Specifications `verification/specs/bt_render/gfx/`:
`viewport.toml`, `viewport_full.toml`, `matrix.toml`, `matrix_large.toml`,
`arena.toml`, `arena_empty.toml`, `arena_standard.toml`,
`arena_map_lists.toml`, `split_screen.toml`, `split_screen_in_use.toml`,
`split_screen_variant.toml`, `render_target.toml`,
`render_target_image.toml`, `offscreen.toml`, `offscreen_freed.toml`,
`frame_copy.toml`, `end_list.toml`, and one more entry in `frame.toml`. The
skeleton `gfx.toml` is removed. Adapter `port_tests/src/render_gfx_screen.rs`
with the test `port_tests/tests/render_gfx_screen.rs`; `func_80014DD4` and
`func_800E7F40` are two arms of the foundation's adapter `render_gfx.rs`.
The first unit's 52 entries (30521 cases) still pass.

Verification kinds (R-6.5). `core2/1EC1990.c` is confirmed `command_list`
(`verification_source` removed). The other TUs are split and their larger
part belongs to `bt_platform` or `bt_game`, so their kind (`snapshot`,
automatic) is left for the porter of that part; this unit's functions in
them are `command_list` where they write a list (`func_80014DD4`,
`func_800157EC`, `func_800A8B24`, `func_800A8BA8`, `func_800A8CCC`,
`func_800C0BC0`) and `snapshot` otherwise, which is what the specification
files say.

| Original | Rust | Spec | Cases | Traps | Mismatches |
|---|---|---|---:|---:|---:|
| `func_800E7F40` | `end_list` | `frame.toml` | 500 | 0 | 0 |
| `func_80014DD4` | `end_list` | `end_list.toml` | 500 | 0 | 0 |
| `func_800157EC` | `ViewportPool::set_viewport` | `viewport.toml` | 507 | 0 | 0 |
| `func_80015828` | `ViewportPool::take_slot` | `viewport.toml` | 500 | 0 | 0 |
| `func_80015860` | `ViewportPool::release_slot` | `viewport.toml` | 502 | 0 | 0 |
| `func_80015878` | `ViewportPool::clear_released_slots` | `viewport.toml` | 500 | 0 | 0 |
| `func_800158E4` | `ViewportPool::free_handle` | `viewport.toml` | 507 | 0 | 0 |
| `func_8001592C` | `ViewportPool::create_handle` | `viewport.toml` | 1268 | 0 | 0 |
| `func_8001592C` | `ViewportPool::create_handle` | `viewport.toml` | 860 | 796 | 0 |
| `func_80015A70` | `ViewportPool::set_handle_transform` | `viewport.toml` | 12788 | 0 | 0 |
| `func_80015A70` | `ViewportPool::set_handle_transform` | `viewport.toml` | 5108 | 2280 | 0 |
| `func_80015B34` | `ViewportPool::move_handle` | `viewport.toml` | 1700 | 0 | 0 |
| `func_80015CC0` | `ViewportPool::handle_rect` | `viewport.toml` | 500 | 0 | 0 |
| `func_80015828` | `ViewportPool::take_slot` | `viewport_full.toml` | 200 | 0 | 0 |
| `func_8001592C` | `ViewportPool::create_handle` | `viewport_full.toml` | 200 | 0 | 0 |
| `func_80015B34` | `ViewportPool::move_handle` | `viewport_full.toml` | 200 | 0 | 0 |
| `func_80018BC4` | `translation_exceeds_fixed_point` | `matrix.toml` | 500 | 0 | 0 |
| `mlMtxApply` | `top_as_fixed_point` | `matrix.toml` | 500 | 0 | 0 |
| `func_80018BC4` | `translation_exceeds_fixed_point` | `matrix_large.toml` | 500 | 0 | 0 |
| `mlMtxApply` | `top_as_fixed_point` | `matrix_large.toml` | 500 | 500 | 0 |
| `func_8001A324` | `FrameArenas::free` | `arena.toml` | 500 | 0 | 0 |
| `func_8001A3A0` | `FrameArenas::start` | `arena.toml` | 500 | 0 | 0 |
| `func_8001A4B8` | `FrameArenas::swap` | `arena.toml` | 500 | 0 | 0 |
| `func_8001A578` | `FrameArenas::allocate_map_buffers` | `arena.toml` | 500 | 0 | 0 |
| `func_8001A63C` | `FrameArenas::free_map_buffers` | `arena.toml` | 500 | 0 | 0 |
| `func_8001A324` | `FrameArenas::free` | `arena_empty.toml` | 500 | 0 | 0 |
| `func_8001A3A0` | `FrameArenas::start` | `arena_empty.toml` | 500 | 0 | 0 |
| `func_8001A578` | `FrameArenas::allocate_map_buffers` | `arena_empty.toml` | 500 | 0 | 0 |
| `func_8001A63C` | `FrameArenas::free_map_buffers` | `arena_empty.toml` | 500 | 0 | 0 |
| `func_8001A324` | `FrameArenas::free` | `arena_standard.toml` | 500 | 0 | 0 |
| `func_8001A4B8` | `FrameArenas::swap` | `arena_standard.toml` | 500 | 0 | 0 |
| `func_8001A578` | `FrameArenas::allocate_map_buffers` | `arena_standard.toml` | 500 | 0 | 0 |
| `func_8001A4B8` | `FrameArenas::swap` | `arena_map_lists.toml` | 500 | 0 | 0 |
| `func_8001A63C` | `FrameArenas::free_map_buffers` | `arena_map_lists.toml` | 500 | 0 | 0 |
| `func_8001A3A0` | `FrameArenas::start` | `arena_map_lists.toml` | 500 | 0 | 0 |
| `func_800A8380` | `SplitScreen::layout_index` | `split_screen.toml` | 507 | 0 | 0 |
| `func_800A8424` | `SplitScreen::layout_rect` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A84EC` | `SplitScreen::rebuild_pane` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A861C` | `SplitScreen::init` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A8984` | `SplitScreen::view` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A89A0` | `SplitScreen::viewport` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A89BC` | `SplitScreen::set_current` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A89F8` | `SplitScreen::current` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A8A44` | `SplitScreen::pane_layout_rect` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A8A88` | `SplitScreen::set_field_of_view` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A8AD4` | `SplitScreen::field_of_view` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A8BA8` | `Screen::begin_frame` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A8BA8` | `Screen::begin_frame` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A8BA8` | `Screen::begin_frame` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A8D00` | `SplitScreen::set_screen_size` | `split_screen.toml` | 540 | 0 | 0 |
| `func_800A85A8` | `SplitScreen::rebuild_panes` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A8670` | `SplitScreen::update_lenses` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A8710` | `SplitScreen::shutdown` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A877C` | `SplitScreen::add_pane` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A87FC` | `SplitScreen::remove_pane` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A88C4` | `SplitScreen::bind_view` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A8948` | `SplitScreen::unbind_view` | `split_screen.toml` | 500 | 0 | 0 |
| `func_800A85A8` | `SplitScreen::rebuild_panes` | `split_screen_in_use.toml` | 500 | 0 | 0 |
| `func_800A8670` | `SplitScreen::update_lenses` | `split_screen_in_use.toml` | 500 | 0 | 0 |
| `func_800A8710` | `SplitScreen::shutdown` | `split_screen_in_use.toml` | 500 | 0 | 0 |
| `func_800A877C` | `SplitScreen::add_pane` | `split_screen_in_use.toml` | 500 | 0 | 0 |
| `func_800A87FC` | `SplitScreen::remove_pane` | `split_screen_in_use.toml` | 500 | 0 | 0 |
| `func_800A88C4` | `SplitScreen::bind_view` | `split_screen_in_use.toml` | 500 | 0 | 0 |
| `func_800A8948` | `SplitScreen::unbind_view` | `split_screen_in_use.toml` | 500 | 0 | 0 |
| `func_800A8A04` | `SplitScreen::pane_rect` | `split_screen_in_use.toml` | 500 | 0 | 0 |
| `func_800A8AF0` | `SplitScreen::aspect_ratio` | `split_screen_in_use.toml` | 500 | 0 | 0 |
| `func_800A8B24` | `Screen::bind_current_pane` | `split_screen_in_use.toml` | 500 | 0 | 0 |
| `func_800A8CCC` | `Screen::bind_full_screen_pane` | `split_screen_in_use.toml` | 500 | 0 | 0 |
| `func_800A7180` | `FrameArenas::current` | `split_screen_in_use.toml` | 500 | 0 | 0 |
| `func_800A8380` | `SplitScreen::layout_index` | `split_screen_variant.toml` | 508 | 0 | 0 |
| `func_800A8A44` | `SplitScreen::pane_layout_rect` | `split_screen_variant.toml` | 500 | 0 | 0 |
| `func_800A861C` | `SplitScreen::init` | `split_screen_variant.toml` | 500 | 0 | 0 |
| `func_800A9800` | `Screen::reset_render_target` | `render_target.toml` | 500 | 0 | 0 |
| `func_800A9828` | `Screen::set_render_target` | `render_target.toml` | 540 | 0 | 0 |
| `func_800A989C` | `RenderTarget::color_image` | `render_target.toml` | 500 | 0 | 0 |
| `func_800A9800` | `Screen::reset_render_target` | `render_target_image.toml` | 500 | 0 | 0 |
| `func_800A9828` | `Screen::set_render_target` | `render_target_image.toml` | 540 | 0 | 0 |
| `func_800A989C` | `RenderTarget::color_image` | `render_target_image.toml` | 500 | 0 | 0 |
| `func_800E80A0` | `OffscreenTarget::allocate` | `offscreen.toml` | 500 | 0 | 0 |
| `func_800E8104` | `Screen::free_offscreen_target` | `offscreen.toml` | 500 | 0 | 0 |
| `func_800E8144` | `Screen::select_offscreen_target` | `offscreen.toml` | 500 | 0 | 0 |
| `func_800E817C` | `Screen::begin_offscreen_frame` | `offscreen.toml` | 500 | 0 | 0 |
| `func_800E817C` | `Screen::begin_offscreen_frame` | `offscreen.toml` | 500 | 0 | 0 |
| `func_800E817C` | `Screen::begin_offscreen_frame` | `offscreen.toml` | 500 | 0 | 0 |
| `func_800E81D0` | `OffscreenTarget::image` | `offscreen.toml` | 500 | 0 | 0 |
| `func_800E80A0` | `OffscreenTarget::allocate` | `offscreen_freed.toml` | 500 | 0 | 0 |
| `func_800E8104` | `Screen::free_offscreen_target` | `offscreen_freed.toml` | 500 | 0 | 0 |
| `func_800E8144` | `Screen::select_offscreen_target` | `offscreen_freed.toml` | 500 | 0 | 0 |
| `func_800E817C` | `Screen::begin_offscreen_frame` | `offscreen_freed.toml` | 500 | 0 | 0 |
| `func_800E81D0` | `OffscreenTarget::image` | `offscreen_freed.toml` | 500 | 0 | 0 |
| `func_800C0BC0` | `copy_frame_image` | `frame_copy.toml` | 21 | 0 | 0 |

The 3576 traps: `func_8001592C` (796) and `func_80015A70` (2280) with values
of 2^29 and more, where the console stops in the conversion of a viewport's
translation or scale, and `mlMtxApply` (500) with elements of magnitude 32768
and more. The port panics for the same inputs. What the console has stored
when it stops is compiler scheduling (IDO moved the conversions between the
stores); the adapter rebuilds it (`stopped_create`, `stopped_transform`,
`stopped_matrix`), as the foundation does for the scissor.

Not compared, and how they are covered:

| What | Coverage |
|---|---|
| The zeroed start states (`ViewportPool::new`, `SplitScreen::new`, `RenderTarget::new`, `OffscreenTarget::new`, `FrameArenas::new`) | unit tests; the oracle sets every state word |
| That a swap empties the buffers it hands out, and `Arena::push`, `DisplayList::push` with a capacity | unit tests; the original has no fill of its own (the cursors are the caller's) |
| A full pool (no free slot, a ninth handle), a pane without a viewport where the original reads it, a swap without buffers | unit tests of the panics; the original does not stop there (it writes past its tables, or reads at address 0), see the findings |
| The clipping of `Command::scissored_texture_rectangle` at the left and the top | unit tests against the macro worked out by hand; the one caller passes no negative edge |
| The encoding of the new commands at values the functions do not write | unit tests of `gbi.rs` |
| `func_8001A570` (empty), `func_800A86D8` (not ported) | no entry |
| The alignment of the off-screen image to 64 bytes | not visible: the served heap's blocks are aligned; in the port it is the platform's |

## Design of this unit

- **`Screen`** (`screen.rs`) groups the frame state, the render target, the
  viewport pool, the split screen and the off-screen target. A function
  whose original reaches across these (a change of the target, the binding
  of a pane, the off-screen frame) is a method of `Screen`, written in the
  module of its TU; a function that needs one part is a method of that part
  and takes the others it needs as arguments (`SplitScreen::rebuild_pane`
  takes the pool). The frame's buffers are a value of their own
  (`FrameArenas`), so that a list of the buffers can be written while the
  screen is borrowed.
- **Capacities (R-4.11), the question the foundation left open.**
  `DisplayList` has an optional capacity, and the matrix and vertex buffers
  are `Arena<T>` with one. `FrameArenas` creates them with the original's
  sizes as named constants (in elements). A full buffer panics: the original
  has no check and overruns its heap block. Reason: the rule keeps the
  capacity and what happens when it is full; "overruns the heap" has no
  counterpart, a silent growth would raise the capacity (a deviation), and
  the panic is the stop that the console reaches a little later. A list
  without a capacity (`DisplayList::new`) stays for lists that are not the
  frame's, and for the tests.
- **Viewports.** The pool keeps the original's slots and marks, because
  which slot a command points to is what the list holds
  (`Address::Viewport { slot }`). Handles are numbers (`HandleId`).
- **The camera code and the platform** are reached through two traits,
  `ViewEnvironment` (nine calls into `bt_render::camera`, with an opaque
  `ViewHandle`) and `TargetEnvironment` (the frame buffer, the depth image,
  the off-screen image, two questions to the game). `FrameBridge` answers
  the foundation's `FrameEnvironment` from a `RenderTarget` and a
  `TargetEnvironment`. The trait methods name their original in the doc text
  and carry no doc alias, so that a function of another module does not
  look ported to `check_mapping.py`.
- **The layout table** `D_8011A420` is ROM content: `SplitScreen::new` takes
  it, the specifications read it from the build word by word, and the unit
  tests use a made-up table.
- **A texture rectangle** is one typed command that stands for three
  commands of the microcode (`Command::slots`, `gbi::encode_all`).
- **The vertex buffer** holds `bt_assets::model::N64Vertex`, the existing
  type of the 16-byte vertex; no second vertex type.

## Additions to the foundation

- `display_list.rs`: `Command::SetViewport`, `SetTextureImage`, `SetTile`,
  `LoadSync`, `LoadTile`, `SetTileSize`, `TextureRectangle`;
  `Command::slots`, `Command::scissored_texture_rectangle` (the computation
  of `gSPScisTextureRectangle`); `DisplayList::with_capacity`, `capacity`,
  `slots`, `clear`, and two private fields of `DisplayList` (`push` panics
  when a bounded list is full). Re-exports of `TexelCoord`, `TileIndex`,
  `TileWrap`.
- `address.rs`: `Address::Viewport { slot }`; `StaticData::FrameCopySetup`
  (`D_8011A7E0`) and `StaticData::FrameCopyEnd` (`D_8011A840`).
- `modes.rs`: `TileIndex`, `TexelCoord`, `TileWrap`;
  `ScreenCoord::from_quarters_wrapping`.
- `gbi.rs`: the encodings of the seven commands (`set_viewport`, `set_tile`,
  `tile_rectangle` for the two tile commands, `texture_rectangle` and
  `texture_rectangle_half`, `set_image` reused for the texture image, the
  load sync through `no_parameter`), `encode_all`, `matrix_words` and
  `viewport_halfwords` (the layouts of libultra's `Mtx` and `Vp`), seven
  unit tests. `encode` is unchanged for every existing command; for a
  texture rectangle it returns the first of the three.
- `port_tests/src/display_list.rs`: the two symbols, the arm of
  `Address::Viewport` with `CaseAddresses::viewport` (default: the build's
  `D_800797B8`), and `commands` goes through `gbi::encode_all`.
- `port_tests/src/render_gfx.rs` (the foundation's adapter): the arm of
  `end_list`, `SPEC_END_LIST`, and `read_rect` and `write_rect` made
  `pub(crate)`.
- `frame.rs`: `end_list` and its doc; nothing else of the foundation's
  functions is changed.

No existing variant or encoding was changed, and none was found wrong.

## Mutation check of this unit

271 mutations, one at a time, each run against the entries of the changed
function (the port rebuilt for each, the file restored after it): every
comparison, bound, constant, store, call, order and argument of the 53
functions (51 in `viewport.rs`, 14 in `matrix.rs`, 27 in `arena.rs`, 99 in
`split_screen.rs`, 12 in `render_target.rs`, 20 in `offscreen.rs`, 45 in
`frame_copy.rs`, 3 for `end_list`). Script `scripts/mutate.py` of the worker
with its log `scripts/out/mutations_3.txt` (not kept in the repositories).

**265 caught, 6 survived.** The first run caught 262; three mutations showed
gaps in the specifications, which are closed:

- *The layout entry with a saturating product* (`pane * 2 + 2`): the panes
  past 2^30 were only in the file without the second set of arrangements.
  `split_screen_variant.toml` has them now.
- *The current pane clamped to 0*: no state had -1. `split_screen.toml` (and
  the other files without a function that indexes with it) draws -1 now.
- *The field of view plus 0.0*: differs for -0.0 only, which the range did
  not have; it is a special value of the pane's field now.

The survivors:

| Mutation | Why it survives |
|---|---|
| The left edge gets its line for any part but 0 (instead of for 1) | equivalent for the build's table, whose parts are what the game laid out; the unit test with a made-up table catches it |
| The top edge gets its line for 1 only (instead of for any part but 0) | the same |
| The layout's products saturate instead of wrapping | no overflow in the oracle: the half sizes are 16-bit sizes and the table's parts small. The unit test catches it |
| `rebuild_pane` clears the pane's viewport before it creates the new one | equivalent: the next line stores it |
| The reset passes 304 by 228 instead of 0 and 0 | equivalent: 0 selects these defaults |
| The tile's line length without the rounding up (`+ 7`) | equivalent: 64 bytes are whole 64-bit words |

## Findings of this unit

- **[G, latent]** `func_80015828` (and `func_8001592C`, `func_80015A70`,
  `func_80015B34`): with no free slot the search takes index 32 and writes
  over the first viewport and past the array — reachable only if more than
  32 slots are in use or released in one frame; five panes change at most
  one each. The port panics. DEVIATIONS §1.
- **[G, latent]** `func_8001592C`: a ninth handle is written over the slot
  marks — the split screen holds five. The port panics. DEVIATIONS §1.
- **[G, reachable, no visible effect traced]** `func_800A87FC`: the recount
  of the panes in use reads the removed pane four times, so the count is 0
  whatever is left. The one caller removes all panes from the highest down
  in one call. Reproduced. DEVIATIONS §1 and the TU's open questions.
- **[G, unknown]** `func_800A8A04`, `func_800A8AF0`, `func_800A8B24`: the
  viewport of a pane is read without a test (address 0 for a pane that is
  not in use; the pane before the table for the current pane -1). The port
  panics. DEVIATIONS §1.
- **[G, unknown]** `func_800E8104`, `func_800E81D0`: the pointer to the
  off-screen image survives the free and is handed out afterwards.
  Reproduced (`OffscreenTarget::image` stays). DEVIATIONS §1.
- **[G, reachable]** `func_800C0BC0`: the tile loops run one tile past the
  image in both directions, so the copy loads and draws 16 columns and 28
  rows that are not part of the image. Reproduced. DEVIATIONS §1.
- **[G, unknown]** The frame's buffers have no check of their size, and a
  swap before the allocation hands out NULL. The port panics in both cases.
  DEVIATIONS §1.
- **[D]** `func_800A8AF0` is declared `void` and returns the aspect ratio in
  `$f0`; every caller reads it. DECOMP_NOTES.
- **[D]** `func_800A8A88` passes a third argument to `func_800CA558`, which
  takes two. DECOMP_NOTES.
- **[D]** `func_800A8B24`, `func_800A8BA8`, `func_800A8CCC`, `func_800A8BD4`:
  an unused last argument; cursors declared `s32`; `int` functions that
  return nothing. DECOMP_NOTES.
- **[D]** `D_80127674` and `D_80127678` are the second and third word of
  `D_80127670`, `D_801276BC` is a field of `D_80127688`; the names `left`,
  `top`, `right`, `bottom` are x, y, width and height. DECOMP_NOTES.
- **[D]** `func_800A9AA4` (`core2/1E831D0.c`) calls `func_800E817C` without
  its argument; `$a0` still holds the cursor. DECOMP_NOTES.
- **[D]** The viewport handle is declared in five ways in
  `core1/1E2C940.c`, and the viewport array twice. DECOMP_NOTES.
- **[D]** `core2/1E99980.c`: the summary's 224 lines are 228; a stray
  `#if 0` with an invalid header precedes `func_800C0BC0`. DECOMP_NOTES.
- **[Q]** `func_800E817C` makes the frame buffer the render target before it
  sets the frame up, so "the off-screen frame" is set up for the frame
  buffer. Ported as it is; what the 160 by 128 picture shows depends on the
  caller (`core2/1E831D0.c`, `bt_game`). In the TU's open questions.
- **[Q]** `D_8003F5E0`: an `s16` that starts as -1, gets -1 from
  `func_80015878` and is read by nothing. The port drops it (the adapter
  stores the -1). If it has a reader outside the decomp's C (none found),
  it needs a field. In the TU's open questions.
- **[Q]** The off-screen image is created through
  `TargetEnvironment::create_color_image`, a call into the platform, where
  the original calls `heap_alloc`. D-20 says a caller of the heap holds an
  owned value; an image the RDP draws into is the platform's
  (`ImageHandle`, as the foundation's doc of that type says), so the port
  asks the platform. To be confirmed by the author.
- **[Q]** `FrameEnvironment::reset_render_target` cannot be answered by
  `FrameBridge` (a reset changes the scissors and the split screen, which
  the frame set-up has borrowed); it is `unreachable!` there. The one
  function that asks, `end_frame`, is called by the deferred frame driver.
  When that is ported, the method should leave the trait and `end_frame`
  become a method of `Screen`.
- **[Q]** The layout variant `D_80127678` is never set, so entries 7 to 9
  of the table are unused by the game. Kept (state the original has, and
  compared).
- **[Q]** The dossier misses `func_800A9828`, `func_800A8BD4` (K&R) and
  `func_800C0BC0` (behind `#if 0`); the mapping has them.
- **[A]** `osWritebackDCache` runs for real on the original's side; its
  cache instructions do nothing in the runner — checked by the test itself
  (a store or a stop would be a mismatch).
- **[A]** The addresses of handles in the specifications (`0x80079718 + 12
  * n`) are the US build's; the adapter takes the table's address from the
  build's symbol, so a wrong number in a specification is an undefined case
  and fails the test.
- **[A]** The images of stubs and inputs (`0x80300000`, `0x80340000`,
  `0x80360000`, `0x80380000`) lie in no section of the build and are
  compared as words, as in the foundation.
- **[A]** The slot marks are -1, 0 and 1 and the handle marks 0 and 1; the
  set in use is 0 or 1; other values are not run — these are the only values
  the functions store.
- **[A]** The buffers a swap hands out are known by capacities the adapter
  gives them; that a swap empties them is not seen by the oracle (unit
  test).
- **[A]** `func_800A7180` returns the address of the three cursors, which
  the port does not have; the adapter calls `FrameArenas::current` and
  returns the address, so the entry shows only that the original returns
  that address.
- **[A]** The alignment loop of `func_800E80A0` is not seen (aligned heap
  blocks).
- **[A]** A full pool, a pane without a viewport and a swap without buffers
  are not run against the original (it does not stop there in a way a port
  could match); the specifications keep the last handles and slots free.
- **[E]** Handles as numbers; views and images as opaque handles; the
  layout table as a field read from the ROM; `func_800A87FC`'s count as a
  store of 0; `func_8001A578` takes the game's answer as an argument;
  `func_800A877C` returns nothing and `func_800A8AF0` returns the ratio; one
  function for `func_80014DD4` and `func_800E7F40`; the three cursors as the
  fill of the buffers — each in the module doc of its file, with the reason.

## Decisions a reviewer should check (this unit)

1. `func_800A73F4`, `func_800A7840` and `func_800A8BD4` deferred, by the rule
   that a callee which writes into the list cannot be a stub; the brief's
   design guidance suggested a trait for the game's side of the frame
   driver.
2. `Screen` as the owner of the five states, and `impl Screen` blocks in the
   modules of the TUs.
3. The capacity of `DisplayList` and `Arena`, and the panic when full.
4. `Address::Viewport { slot }` as the new kind of address.
5. One typed `TextureRectangle` for three commands of the microcode, with
   `encode_all` next to `encode`.
6. The off-screen image as a platform image (`create_color_image`), and the
   stale handle after the free.
7. The panics where the original has no check (full pool, ninth handle,
   pane without a viewport, swap without buffers).
8. The dropped `D_8003F5E0` and `osWritebackDCache`.
9. The residues of the stopped console in the adapter, three more of them.
10. The catalogue names (`RspViewport`, `ViewportSlotState`, `ScreenPane`,
    `LayoutRect`, `FrameBufferSet`) chosen to be unique; `RenderTarget`
    lists only `D_80127754` as its global, because the foundation's
    `TargetSize` entry already lists the two size globals.

## Wave 3 tail (2026-11-15)

`func_800A8BD4` (the step to the next player pane) is ported as `Screen::step_to_next_pane`
(`core2/1E80A70.c`); with it 25 of the 29 functions of the file that the mapping gives to this module are ported
and compared (`func_800A86D8` is defragmentation; `func_800A73F4` and `func_800A7840` stay deferred).

### Findings: bt_render::gfx::split_screen (from core2/1E80A70.c)

- **[E]** The first pane (`start`, an `s32`, negative to go on from the current pane) is an `Option<usize>`: `Some(pane)`
  makes the pane before it the current one (`start - 1`, so 0 is the original's -1 and `None` in the port). The second
  argument of the original only travels to `func_800A8B24`, which ignores it, and is dropped. The return value is a
  `bool`.
- **[E]** The letterbox bars of the pane left are drawn by `Letterbox::draw` (`func_800C5668`), which runs for real. It
  asks the frame driver for the viewport of a slot only; the private `PaneViewports` answers that with
  `SplitScreen::pane_rect` and stops on every other question of `ViewSlots` (it asks none). The bars, the fog flag
  and the colour of the bars (`D_8011A880`, ROM content, an argument as in `Letterbox::draw`) are arguments of the
  step, as they are state of other files.
- **[E]** When no pane is left, the original leaves the current pane at the index where its search ended (4, or one more
  if it began at 4) and binds nothing; the port stores the same index in the `Option` of the current pane.
- **[G, latent]** A current pane of 5 or more (the original reads `D_80127688` past its five panes) and a pane with a
  view, bars in motion and no viewport (the original reads the viewport handle at address 0 in `func_800A8A04`; the
  views of the player panes stay bound after `func_800A8710`, but no frame is drawn then) are not reached in the game.
  The port panics in both. Row for DEVIATIONS §1 in the fragment.
- **[A]** The specifications keep the first pane within -1 to 5 (and the current pane within -1 to 4) and give every pane
  with bars in motion a viewport (`split_screen_step.toml`); the skipping of panes without a viewport is compared in
  `split_screen_step_skip.toml`, where the bars are off or open and nothing is drawn.

### Verification

Two new specifications beside `split_screen_in_use.toml`: `split_screen_step.toml` (every pane in use, the bars of all
five slots in any state, a view or none per pane, 1000 cases, 43 stops: a bar of a full height of 0 divides by zero
in the alpha, `traps = "float_to_int"`) and `split_screen_step_skip.toml` (viewports or none, bars off or open, 1000
cases). Both have no layout table (the function does not read it), the letterbox bars as the first 0x50 bytes of
`D_8012A9A0`, the colour `D_8011A880` and the fog flag `D_8012B321` as state words, and the stub `func_800E42B4`. The
adapter `render_gfx_screen.rs` reads the bars with `render_effects_scene::read_letterbox` and writes the fog flag
back. Unit test: `stepping_goes_through_the_panes_in_use_and_ends_at_four`.

### Mutation check (part 2, ticket w2-0004, with the flame's draw)

25 mutants of `step_to_next_pane` (the adjustment of the first pane, the view test, the colour and the pane of the
bars, the start of the search and its bound, the skipping, the end test, both results, the active view and the
binding): all caught by the oracle, none needed the unit test.
