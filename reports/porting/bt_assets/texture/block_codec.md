# Porting report: bt_assets::texture::block_codec (worker w2, wave 2)

From `overlays/gl/rtc.c` (the `glrtc` overlay): `glrtc_entrypoint_0` and the
five `static` functions it calls (`func_80800170_glrtc`,
`func_808002C8_glrtc`, `func_8080031C_glrtc`, `func_80800474_glrtc`,
`func_808005B0_glrtc`). All six ported, nothing deferred. Decomp `dd255b2`.

Module: `crates/bt-assets/src/texture/block_codec.rs`. Specification:
`verification/specs/bt_assets/texture/block_codec.toml`. Adapter and test in
the runner repository: `port_tests/src/assets_block_codec.rs`,
`port_tests/tests/assets_block_codec.rs`.

## Functions

| Original | Rust | Cases (oracle) | Traps | Mismatches |
|---|---|---|---|---|
| `glrtc_entrypoint_0` (tile bytes random, or all 0 or all 255) | `decode` | 1,500 | 0 | 0 |
| `glrtc_entrypoint_0` (tile bytes 0 or 1) | `decode` | 1,500 | 0 | 0 |
| `func_80800170_glrtc` (format 0 tile) | `decode_tile_rgba5551` (private) | through `decode` | – | – |
| `func_808002C8_glrtc` | `interpolate_channel` (private) | through `decode` | – | – |
| `func_8080031C_glrtc` (format 1 tile) | `decode_tile_rgba8888_from_rgba5551` (private) | through `decode` | – | – |
| `func_80800474_glrtc` (format 2 tile) | `decode_tile_rgba8888` (private) | through `decode` | – | – |
| `func_808005B0_glrtc` | `write_channel` (private) | through `decode` | – | – |

Each entry runs 1,500 cases as the test prints them (`cases` of the spec; the special
values of the header fields and the tile bytes are among them). No floats: no B-10 case.

## What the oracle sees, and what it cannot

- **Constructed images, not assets.** The decoder has no caller in the game,
  and no asset of the ROM is known to be stored in this format, so there is
  nothing to run it on. It decodes without any check, so a constructed image
  reaches all of it. The spec's struct inputs bound the header (format 0 to 2,
  at most 3 x 3 tiles, so the image fits) and make the tile bytes random;
  an unknown format and no tiles are special values. The output is a random
  struct of the size of the largest image: both sides must leave the bytes
  they do not write as they were, and the harness compares the whole object.
- **Equal endpoints** (a channel without an index word) are rare in random
  bytes, so there are two further sources of them: the special values 0 and
  255 for all tile bytes, and a second entry with tile bytes of 0 or 1, where
  a channel is equal or not about equally often.
- **Not covered:** a truncated image and an output that is too small. The
  original reads and writes past the buffers there (no check); the port
  panics. The oracle's inputs never reach it (the structs are large enough
  for every header they can have).
- **`bcopy`** (libultra) runs for real on both sides (`allow = ["_bcopy"]`;
  the build's symbol is `_bcopy`, the call goes through its alias).

## Findings: bt_assets::texture::block_codec (from overlays/gl/rtc.c)

- **[G, latent]** `func_8080031C_glrtc` (format 1): the fourth call of the
  channel writer, for alpha, gets `&channels[0][0]`, the plane of the *red*
  channel, with no indices. Every pixel's alpha is therefore the first red
  endpoint, not 255, and the 255 stored into the alpha endpoints is never
  read. The decomp's own comment calls the call "needed for the match" and its
  header says "alpha 255"; the oracle shows the compiled code passes the red
  plane. Reproduced (the unit test pins it). No caller, so it cannot be seen
  in the game. DEVIATIONS row in the fragment.
- **[G, latent]** `glrtc_entrypoint_0`: no check of the data or the output.
  A truncated image makes the original read past the data; an output buffer
  that is too small is written past its end. The port panics (slice index).
  Deviation row in the fragment.
- **[D]** `func_80800474_glrtc`: the endpoint union is never fully
  initialised (`bytes[0]` and `bytes[4]` hold stack garbage). Only the low 20
  bits of each 32-bit word are used, so the garbage never reaches the output;
  the port builds the two 20-bit values directly. Decomp-notes row.
- **[D]** `func_8080031C_glrtc`: the alpha write passes `&channels[0][0]`
  where the preceding loop and the function's comment suggest the alpha plane
  (see the first finding). Decomp-notes row.
- **[E]** The 4x4 tile functions are private functions of the module, called
  from `decode`. `func_808002C8_glrtc` (the interpolation of one channel of a
  16-bit palette) is `interpolate_channel`; `func_808005B0_glrtc` is
  `write_channel`. Both keep the original's integer widths: the 16-bit
  interpolation computes in `int` and cuts the sums on the store (the sum
  `low + step` can carry out of the 16 bits, and the result is right only
  because of that cut); the 8-bit interpolation keeps the quotient in a
  `char`, modulo 256.
- **[E]** The output is a `&mut [u8]` with the pixels in memory order (16-bit
  pixels most significant byte first, 32-bit pixels R G B A): the original
  stores through `u16 *` and `u8 *` on a big-endian machine. Byte order is
  therefore fixed by the format, not by the host.
- **[E]** An image with an unknown format byte does nothing (the original's
  `switch` has no default); the port returns before the loops. The read
  position is not advanced by the original in that case either.
- **[E]** The format byte is the enum `BlockFormat` (0, 1, 2 explicit);
  the port reads it once, the original re-tests it for every tile.
- **[A]** No asset is stored in this format, as far as the port knows
  (nothing calls the decoder). If one turns up, the sweep over it is a cheap
  addition to the spec (an `asset` input with `form = "inflated"` and a
  `buffer` of the decoded size).
- **[Q]** Who calls `_glrtc_entrypoint_0`? No C caller and no reference
  outside the syscall table (the mapping's open question stays).
- **[Q, verification kind]** `pure` instead of the automatic `snapshot`
  (R-6.5): the functions read their arguments and write the output buffer;
  they touch no globals (the oracle's spec has no state words) and call only
  the TU's own functions and `bcopy`.

## Mutation check

Changes made to `block_codec.rs` one at a time, each run against the whole
spec (both entries). 86 changes: stride and tile origin arithmetic, tile
counts, the three format values and pixel sizes, byte order of the endpoint
and index words, every mask, shift and constant of the three tile decoders,
the order and the targets of the channel writes (including the alpha plane),
the equal-endpoint tests, the interpolation (divisor, sign, rounding,
operands, the alpha bit), and the index decoding.

- **Caught:** 81.
- **Survived:** 5, all equivalent:
  - the order of the three masks in the 16-bit interpolation (the masks do
    not overlap, so the channels are independent);
  - the mask `0xF` on the top byte of the first format 2 endpoint (bits 20 to
    23 are shifted out before they are read; the original masks for the
    union and the port keeps the mask for clarity);
  - the mask `0xFF` against `0xF8` after `<< 3` (the low three bits are zero);
  - always interpolating the middle entries, even for indices 0 (they are
    never read then);
  - `as i8 as u8` against `as u8` (the same low 8 bits).
