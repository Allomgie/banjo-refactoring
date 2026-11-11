# Findings: bt_render::sprite (from core2/1E88E90.c, 1E8F430.c, 1E91790.c, 1EAC810.c, 1EBB4F0.c, 1EC2350.c, overlays/fx/fontstring.c, overlays/fx/kern.c)

Worker w7, wave 3b layer B. The module and its submodules are in
`crates/bt-render/src/sprite.rs` and `crates/bt-render/src/sprite/`; the
specifications are `verification/specs/bt_render/sprite/*.toml`; the adapter and
the test are `port_tests/src/render_sprite.rs` and
`port_tests/tests/render_sprite.rs` of the runner.

## What is ported, and what is not

114 of the 115 functions the mapping gives to `bt_render::sprite` and its
submodules are ported; 112 are compared with the original (0 mismatches), the other
two (`func_800B798C`, the queue's `queue`, and `func_800E8B3C`, the pool's
defragmentation) are not, for the reasons given under "Verification":

| Part | Original | Rust | Functions |
|---|---|---|---|
| fonts | `core2/1EAC810.c` (font part) | `sprite::font` | 8 |
| text codes | `overlays/fx/fontstring.c` | `sprite::text_codes` | 5 |
| frame texture | `core2/1E88E90.c` (`func_800AF614`) | `sprite::frame_texture` | 1 |
| text printer | `core2/1E91790.c` (text part) | `sprite::bitmap_font` | 18 |
| sprite renderer | `core2/1EBB4F0.c` | `sprite::renderer` | 39 (the mapping says "all"; the dossier lists 37, `func_800E1DF4` and `func_800E22F0` are K&R) |
| kerned text | `overlays/fx/kern.c` | `sprite::kerned_text` | 7 |
| print queue | `core2/1E8F430.c` | `sprite::print_queue` | 22 of 23 (`func_800B798C` not compared) |
| frame animators | `core2/1EC2350.c` | `sprite::frame_animator` | 14 (`func_800E8B3C` not compared; it is the four the skeleton missed, `func_800E8C08`, `func_800E8D5C`, `func_800E8DB0`, `func_800E8E3C`, and ten more) |

**Not ported** (the deferred fragment): `func_800B7448`, which draws the whole print
queue. For every inline icon the draw asks the asset cache for the sprite with the id
the string holds, so one call asks several ids; the oracle's stubs answer one value per
callee or one object per argument (I17, I18), and the cache under `allow` would need
its state in the case, next to the render-state cache that is also under `allow`
in the same call. Everything it calls is ported and compared
(`func_800B71F4`, `func_800B7174`, `func_800B62CC`, `func_800B60C0`). The skeleton
`verification/specs/bt_render/sprite.toml` (109 functions) is removed: its functions are
in the specifications of the parts.

## Verification

Every ported function but two has at least one entry in a specification; the oracle
test runs 18 specifications (a spec per part, several for the fonts, the renderer, the print
queue and the animators) and all pass with 0 mismatches, 0 undefined cases.

| Part | Specification | Entries | Cases per entry |
|---|---|---|---|
| fonts | `font.toml`, `font_unloaded.toml` | 11 (8 functions; the lazy load and the NULL sheet in the second file) | 500 to 740 |
| text codes | `text_codes.toml` | 5 | 500 to 990 |
| frame texture | `frame_texture.toml` | 1 | 1500 |
| text printer | `bitmap_font.toml`, `bitmap_font_gradient.toml` | 16 + 3 | 2000 to 2225, 1500 |
| renderer | `renderer.toml`, `renderer_batch.toml` | 32 functions in 43 entries, 7 functions in 11 entries | 1500 to 3800 |
| kerned text | `kerned_text.toml` | 10 (7 functions; the print functions with the cache answering 0 and 1) | 1500 |
| print queue | `print_queue.toml`, `print_queue_free.toml` | 18 functions (the glyph image, the gradient, the control codes, the glyph lookup, the entry, the setters); the free (300 cases) | 1500 to 1513 |
| character and icon | `print_queue_draw.toml`, `print_queue_draw_unheld.toml` | `func_800B62CC` and `func_800B60C0`, the character again with the font dropped meanwhile | 2500 |
| frame animators | `frame_animator.toml` and the `_none`, `_one` and `_two` variants | 13 functions in 18 entries (the variants start the case with no pool, one animator, two) | 800 to 804 |

`func_800B798C` (the queue's `queue`) is not compared: its heap block holds the vector
library's own pointers into the vector's header (interior pointers) and the caller's
string pointer, which the harness can neither express in a layout nor compare (a pointer to
an own object or NULL is all it knows). The port's `queue` is covered by unit tests
(`print_queue::tests`) [A]. `func_800E8B3C` (the animators' defragmentation) moves the
pool's block and is a no-op of the port (D-20): there is no defragmenting heap in the runner.
The draw specifications keep the font sheet and the icon's sprite as objects of the case
(the stubs `func_800D674C`, `func_800D6C34`), the gradient strip's address as a scalar state
word (the draws only name the strip), the characters at 33 to 48, 0 and 0x20 and a sprite that
spells out 48 frames: the size byte of an inline icon is the next byte of the string and
selects the frame, so a larger character would read frames the sprite object does not have.
## Mutation check

One change at a time to the port (every comparison, boundary, constant, order and
write that came to mind in each part), each run against the entries of the changed
function (the list is the script `scripts/mutate.py` of the worker). 118 mutations were
run: 116 caught, 2 survived (both equivalent).

| Part | Run | Caught |
|---|---|---|
| frame texture | 9 | 9 |
| text printer | 15 | 15 |
| renderer | 22 | 20 |
| kerned text | 8 | 8 |
| fonts | 7 | 7 |
| text codes | 4 | 4 |
| frame animators | 12 | 12 (step, phase fraction, last frame, frame limit, alive test, reset phase and duration, frame count byte order, last animator frees the pool, key count, initial elements, zeroed element) |
| print queue | 19 | 19 (gradient ramp and rows, default rows, jitter, font and marker codes, ordinary byte, icon id, space advance and fixed spacing, icon reset, bilerp font, palette colours, memory and test, the setters) |
| character and icon | 14 | 14 (centring, glyph height, strip line and memory, step, gradient test, jitter range, icon centring, vertical, frame, alpha, cache reset, font ready after an icon) |
| foundation encodings | 8 | 8 (pop count, palette count, block last, env colour op, alpha compare, dither, tile sync, quarters wrap) |

Two rounds were needed: the palette colour count and the palette test of the print queue
survived the first run because the sheets of `print_queue.toml` never had the colour-indexed
format flags 1 and 5; the print queue's specifications (the draw ones too) now have them in the
sheet layout's special values (1, 0x80 and 5 added),
and both mutations are caught. The font fallback of `func_800D3724` survived because the
mutation was run against `font.toml` only; it lives in `font_unloaded.toml` and is caught there.

The two survivors, both in the renderer, are equivalent:

- `fade_start < distance` as `<=` in `func_800E1C00`: at equality the fade factor is
  `(1 - 0) * 256 = 256` and the alpha stays.
- `set_scale` writing `scale + 0.0 * old - 0.0`: equivalent for every finite state (the mutation only
  differs for an infinite or NaN old scale, which the spec does not reach).

The small-cull fraction `0.15` as `0.16` and the ratio `0.1` as `0.2` in `func_800E1C00` first survived: the cull's
band (distance over 15% of the limit, size under a tenth of the distance) was out of reach with the view's scale
0.1 to 10 and sprites of up to 100 units. `func_800E1C00` now has its own specification, `renderer_cull.toml`
(20000 cases): the view's scale is 0.001 to 0.02 (limit 20 to 400 units) and the sprites are 1 to 6 units. Both
mutants are caught there, and the cull's other mutants (distance, fade distance, fade factor) were moved to it.

## Findings

### G (bugs of the game)

- **[G, latent]** `func_800AF614`: the loop for the mask of a width or height that is a multiple of 8
  shifts a signed value right until it is 0; for a size of 0 or a negative multiple of 8 it
  starts at -1 or below and never ends. No sprite has such a size. The port panics.
  (Fragment: deviations.)
- **[G, unknown]** `func_800AF614`: the render tile of a colour-indexed 4-bit frame is described as
  RGBA (format 0), where the IA 4 and I 4 frames name their format. Probably the indexed
  format was meant; whether the console shows a difference depends on the RDP's
  treatment of a 4-bit RGBA tile with the look-up table on. Reproduced.
- **[G, latent]** `func_800B7EA0` passes what the cache returns to `func_800AF614` without a check;
  a sprite the cache cannot load is a read at address 0. The port panics.
- **[G, latent]** the font number (also as a `u8` of the style) and the character index
  `D_8011B560` and `D_8012B370` unchecked (`func_800D3524`, `func_800D36C4`, `func_800D3724`,
  `func_800D35D0`); the port panics.
- **[G, latent]** `func_800B5C7C` fills `count` rows of 32 bytes into the 8-row gradient strip `D_801281B0`,
  so a count above 8 writes past it, and a count of 1 divides by zero. The one caller passes 8. The port
  panics in both.
- **[G, latent]** `func_800B60C0`, `func_800B62CC` and `func_800B71F4` read the font's sheet and the icon's sprite
  from the cache without a check (address 0 if it cannot load them); the size byte of an inline icon
  (the byte after its id, so any 0 to 255) selects the sprite's frame unchecked, while the game's strings use 1 to 4.
  The port panics where the original reads outside the asset.
- **[G, latent]** The animators of `core2/1EC2350.c` check nothing: an id that is not an animator reads a free slot of the pool,
  more than eight keys write past the element (the callers pass two), no keys read before the table,
  and a sprite the cache cannot load is a read at address 0. The port panics.
- **[G, latent, reproduced]** `func_80800084_fxkern` (the kerned layout) tests the end of the string only from the
  second character on, so a string that starts with a zero byte still lays out one character; the port does the same.

### D (decomp artefacts)

- **[D]** `func_800D36C4` is declared with one parameter and calls `func_800D35D0()` without
  arguments; the font stays in `$a0` and the character in `$a1`. The real signature is
  `(font, ch)`, and the font is the encoding.
- **[D]** `func_800E1C00`'s output (`view_pos` in the callers) is the world position: the
  offset from the camera that the depth function writes is overwritten by a copy of the position.
- **[D]** `func_800E3220` calls `func_800E1DF4()` without arguments (the registers hold its own).
- **[D]** The setters of `core2/1EBB4F0.c` are declared `int` or `long` and return nothing; `func_800B8DEC`,
  `fxfontstring_entrypoint_2` and `_3`, `func_80800224_fxkern`, `fxkern_entrypoint_0` and `_2` are declared
  with a result and have no `return` statement; no caller reads it.
- **[D]** `func_800B5E74` is declared with a result and is a state machine over the string's bytes: `unk1C` says
  which byte comes next (the escape letter, the three colour bytes, the alpha, the two bytes of an icon's id, its size).
  It returns 1 for a byte it consumed, 0x21 for an ordinary byte and 0 for an unknown letter. `D_80128180` is one 0x2C-byte block
  seen through nine structs, and `D_801281A4` the bytes +0x24 to +0x27 of it. `func_800B5DF4` and `func_800B5DFC` are empty;
  `func_800B7AE8` also turns fixed spacing on when it turns the background on.
- **[D]** `func_800E8A60` is empty, `func_800E8B3C` only moves the pool's block, `func_800E8DE4` is declared `int` and
  returns nothing, and `func_800E8CB0` returns the element's address (the port gives a reference).
- **[D]** `func_800AF614` reads the header halfwords +8 and +0xA as the texture's width and height in
  texels, while the renderer multiplies the same halfwords by four for the drawn size
  (`bt_assets::texture` calls them `size_in_quarters`).

### Q (open questions)

- **[Q]** The callback of `func_800E24E4` (the two callers, `overlays/ch/factory/toxiccloud.c` and
  `overlays/su/baddie/draw25d.c`, are not ported) is a function pointer; the port has
  `Option<SpriteCallback>`, a plain function that gets the settings and the argument. The
  shape of the callers' callbacks decides whether that is enough.
- **[Q]** The five combine modes of the renderer (1 to 5): the port names what the commands do
  (the depth buffer, the coverage mode, the blend alpha 0x80 of mode 3) but not what they
  look like. The meaning of the draw-distance rule (a sprite of 20000 units only: small far sprites are
  culled) is left to the callers' ports.
- **[Q]** `D_8011B560` entry byte +3 (never read) and the three style bytes +0xD to +0xF.
- **[Q]** `func_800B7448` (the draw of the queue) needs the cache's answers per asset id: either a stub keyed by the
  argument (a new kind of stub: the oracle's stubs return one value per callee, or one object per argument position),
  or the asset cache run for real under `allow` with its state in the case, which then shares the case with the
  render-state cache (also under `allow`). Which of the two is the author's call; the port needs only `SpriteAssets`.
- **[Q]** `PrintState::entry_font_ready` (+4): only the draw of an inline icon sets it (`func_800B62CC` stores
  the answer of `func_800D3724` for the string's font after the icon); nothing in the unit reads it.
  Whether `func_800B7448` does is open until it is ported.

### A (assumptions the runner has to confirm, or does not reach)

- **[A]** The callback path of `func_800E1C00` is not covered by the oracle: the runner cannot call a
  function pointer a case holds (the brief's limit). The entries of `func_800E24E4` and the state keep the
  callback 0. A unit test covers the settings' fields only.
- **[A]** The positions of the text and of a rectangle are kept on and around the screen: the conversion to
  quarter pixels stops where it does not fit an `i32`, which the port reproduces with `truncate_to_i32`, and
  the oracle does not reach.
- **[A]** The font specifications leave out the characters whose glyph entries lie beyond the 49 spelled
  out (encoding 0 above 0x51, encoding 2 above 0x30): their random bytes would make the addresses of
  the glyph's pixels point outside the sheet. The glyph tests of `font.toml` cover the whole range of the
  encodings; the printer's drawing covers the characters 0x21 to 0x30 and the specials.
- **[A]** The matrices the stubs `guOrtho` and `guMtxIdent` would fill are zero on both sides (as in the
  camera's specification); the matrices of `mlMtxApply` and `guMtxF2L` run for real and are compared
  byte for byte.
- **[A]** The 2D draws are run with a projection state in which the view-projection matrix of the frame
  is "an earlier matrix" object; the projection override is 0 or 1.
- **[A]** `func_800D6C34` (the cache holds the sheet) is a stub with the answers 0 and 1; the port's
  trait gives a flag. The original returns the cache's own word; the specification does not run other values.
- **[A]** The queue's `func_800B798C` is not in the oracle (the vector's header holds interior pointers and the caller's
  string pointer, which the harness cannot express): the port keeps a `Vec` of entries with a copy of the string, covered by
  unit tests only. The copy is an equivalence decision: the original keeps the caller's pointer, and the callers' strings stay
  until the draw.
- **[A]** The pool's defragmentation `func_800E8B3C` is a no-op and is not compared (D-20: there is no defragmenting heap in the
  runner); the pool's own bytes, the link of a free slot included, are compared after every other function.
- **[A]** The character and icon draws are checked with the sprite and font objects of the case, the gradient strip's address
  as a state word, the matrix pool as the renderer's, and the characters 33 to 48, 0 and 0x20 (see "Verification"); a larger
  character in the string that is the size of an icon would select a frame the case's sprite does not have.
- **[A]** B-10: the entries of the renderer with float inputs have the harness's B-10 values off
  (`b10 = "..."`); with them on, the rotation matrices and the cull differ by flushed subnormal
  products (DEVIATIONS §5, fragment). The reachability is "unreachable": positions are map points, scales
  0.1 to 10, angles whole degrees.

### E (equivalence decisions)

- The text style, the font table, the renderer settings and the kerned text's offsets are owned structs,
  passed in. The ROM tables (the fonts' asset ids and widths, the kerning table) are arguments
  (R-1.10).
- Strings are `&[u8]` / `Vec<u8>` without a terminator, as in `bt_core::util`; the helpers of
  `text_codes` append to a `Vec<u8>`.
- Pointers into assets (the glyph's pixels, a sprite's segments and display lists, a palette) are
  `Address::Asset { asset, offset }`. The oracle adapter names an asset by the index of the case's object;
  the fonts get unique ids of the adapter, which maps them back to the (random, repeating) ids of the table for
  the stubs.
- The renderer's matrices: the conversion of a matrix is `FixedPointMatrix`, and a command that loads
  one names its slot (`MatrixSlot::address`); the sprite renderer's functions take the pool as
  `SpriteMatrices`, which extends the camera's `MatrixPool`.
- `func_800AF614` returns the two out-parameters as `FrameSize`.
- The foundation's `TexelCoord` got `from_quarters_wrapping` for the I4 glyph's half-texel edge.

## Additions to the foundation (for the coordinator)

- `gfx/display_list.rs`: `Command::{PopMatrix, TileSync, LoadBlock, LoadTlut, SetEnvColor, SetBlendColor, SetAlphaCompare,
  SetColorDither}` with `Command::load_block`; the re-exports `AssetId`, `AlphaCompare`, `ColorDither`.
- `gfx/modes.rs`: `AlphaCompare`, `ColorDither`, `TexelCoord::from_quarters_wrapping`.
- `gfx/address.rs`: `AssetId`, `Address::Asset { asset, offset }`, `StaticData::{SpriteSetup, TextSetup,
  TextEnd, TextGradientStrip}` (the last is a buffer of the build's bss).
- `gfx/gbi.rs`: the encodings of the new commands (`pop_matrix`, `load_block`, `load_tlut`, `set_color`, the alpha
  compare and the colour dither) with unit tests of every field.
- `port_tests/src/display_list.rs`: the symbols of the new static data, `CaseAddresses::asset` and the
  `Address::Asset` arm.
- `port_tests/src/render_gfx.rs`: `read_cache` and `write_cache` are `pub(crate)`, for the print queue's adapter.
- `gfx/render_state.rs` and the camera's modules are used as they are; the print queue's draws take the render-state cache
  and the projection state as arguments.

Nothing else existing was changed.

## Functions without a caller (decomp `dd255b2`)

`fxfontstring_entrypoint_0` to `_2` have no caller in the game (the dossier; the dialog
box calls `_3`), and `func_80800000_fxfontstring` is called only by them; the module doc
of `text_codes` says so. The callers of the other functions were not traced one by one: the
dossier's "Called from" column lists other translation units only, so a function listed
without a caller there may be called inside its own TU (the printer's `func_800B8148` and
`func_800B81CC`, the renderer's `func_800E2180` and `func_800E204C`, for example, are).
