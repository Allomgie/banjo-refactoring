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
