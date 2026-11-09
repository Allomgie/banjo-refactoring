# Porting report: bt_assets::texture (worker w2, wave 2)

From `core2/1E88E90.c` (9 of its 10 functions: the sprite accessors and
`func_800B0CFC`) and `core2/1E8A640.c` (all 4 functions, the font accessors).
The block texture decoder `overlays/gl/rtc.c` is the submodule
`bt_assets::texture::block_codec`, reported in
`reports/porting/bt_assets/texture/block_codec.md`. Decomp `dd255b2`.
13 functions, all ported, nothing deferred. `func_800AF614` of the first TU
(the frame loader, `bt_render::sprite`) and `overlays/db/tex.c`
(`texture::model_textures`, layer C) are other units.

Module: `crates/bt-assets/src/texture.rs`. Specification:
`verification/specs/bt_assets/texture.toml`. Adapter and test in the runner
repository: `port_tests/src/assets_texture.rs`,
`port_tests/tests/assets_texture.rs`.

## Functions

The sprite accessors run on every asset of table type 0 (1,145 assets), the
font accessors on every asset of type 8 (3 assets), and each also on a struct
of random bytes (500 cases). Why these types: the sprite accessors take what
the asset cache hands out for a sprite id (`func_800D674C`, the caller of all
of them via `func_800EC3E8`, `func_800D3524`, `func_800BFC94`), which is the
cache's type 0 entry; the font table (`D_8011B560`, four ids) names assets
that are type 8 in the ROM's table. Time: the whole test takes about 5 s.

| Original | Rust | Cases (oracle) | Traps | Mismatches |
|---|---|---|---|---|
| `func_800AF5A0` | `SpriteHeader::frame_count` | 1,145 + 500 | 0 | 0 |
| `func_800AF5A8` | `SpriteHeader::format_flags` | 1,145 + 500 | 0 | 0 |
| `func_800AF5B0` | `SpriteHeader::icon_size` | 1,145 + 500 | 0 | 0 |
| `func_800AF5C4` | `SpriteHeader::size_in_quarters` | 1,145 + 500 | 0 | 0 |
| `func_800AF5D8` | `SpriteHeader::segment_2_offset` | 1,145 + 500 | 0 | 0 |
| `func_800AF5E4` | `SpriteHeader::segment_1_offset` | 1,145 + 500 | 0 | 0 |
| `func_800AF5F0` | `SpriteHeader::display_list_offset` | 1,145 + 500 | 0 | 0 |
| `func_800AF5FC` | `frame_entry_offset` | 1,145 + 1,145 + 502 | 0 | 0 |
| `func_800B0CFC` | `billboard_extent` | 1,145 + 500 + 501 (null) | 0 | 0 |
| `func_800B0D50` | `FontHeader::first_field` | 3 + 500 | 0 | 0 |
| `func_800B0D58` | `FontHeader::format_flags` | 3 + 500 | 0 | 0 |
| `func_800B0D60` | `FontHeader::data_base_offset` | 3 + 500 | 0 | 0 |
| `func_800B0D6C` | `glyph_entry_offset` | 3 + 3 + 502 | 0 | 0 |

No floats: no B-10 case.

## What the oracle sees, and what it cannot

- **Addresses become offsets.** Six originals return an address into the
  asset (`func_800AF5D8`, `func_800AF5E4`, `func_800AF5F0`, `func_800AF5FC`,
  `func_800B0D60`, `func_800B0D6C`). The port returns the offset from
  the start of the asset. The adapter turns it back into what the harness
  compares: a reference "object k at offset o" if the address lies inside the
  asset or struct, else the raw guest address (`Call::address`, which only an
  asset has). So on a struct input the offset fields are bounded to land
  inside the struct (the spec says so), and on an asset the whole 32-bit sum
  is compared.
- **Struct inputs of random bytes** give the header fields their sign and
  range edges, which the assets alone do not reach. The entry functions
  `frame_entry_offset` and `glyph_entry_offset` also run with frame and glyph
  indices far outside the asset (wrap of the 32-bit product).
- **`func_800AF5B0` and `func_800AF5C4`** have no `return` in the C. The
  oracle compares the two output words only (no `returns` in the spec).
- **`func_800B0CFC`** also runs with a null pointer (the case where the
  cache has not loaded the sprite); the original returns 1 without reading.
- **Not seen by the oracle:** the sign of the three 32-bit offsets (`+0x14`,
  `+0x18` of a sprite, `+8` of a font). A negative one gives an address
  before the asset, which the adapter cannot reproduce for a struct (no guest
  address) and no asset has. The 16-bit offset at `+0x12` is seen: the
  mutation to an unsigned read is caught. The unit tests pin the sign of all
  the fields. [A]
- **The font table names four assets** (ids `0xC20` to `0xC23`); three are
  type 8 and the fourth is an empty asset of another type, which the harness
  never selects. [A]

## Findings: bt_assets::texture (from core2/1E88E90.c, core2/1E8A640.c)

- **[G, latent]** All accessors read fixed offsets from the pointer without
  checking the pointer or the asset's size (`func_800B0CFC` alone tests for
  null). An asset shorter than the header (0x1C bytes for a sprite, 0xC for a
  font) reads the memory after it. The callers pass sprites and fonts that
  are larger. Port: the header parsers return `None` for a short slice; the
  adapter reports it. Deviation row in the fragment.
- **[D]** `func_800AF5B0`: declared `int` (K&R, `s16 sprite[3]`) with no
  `return`; the pointer stepping and the index temporary in the body are a
  matching artefact for `*width = sprite[2]; *height = sprite[3]`.
  `func_800AF5A0`, `func_800AF5A8`, `func_800AF5FC` are implicit-`int` K&R
  functions (`func_800AF5FC` returns an address, as its caller types it).
  `func_800AF5E4` and `func_800AF5F0` mask an `s32` with a 64-bit constant of
  all ones (no effect). `func_800B0D60` takes and returns `s32` where both are
  addresses. Decomp-notes rows in the fragment.
- **[Q]** `func_800AF5B0` (+4, +6) and `func_800AF5C4` (+8, +0xA) both return
  a width/height pair; which is the frame and which the sprite size is not
  settled. The callers show that +8/+0xA are in units of four pixels (the
  sprite renderer multiplies them by 4), and the text printer sizes inline
  icons with +4/+6. Names: `icon_size`, `size_in_quarters`. (The mapping's
  open question stays, with this evidence.)
- **[Q]** The first halfword of a font header (`func_800B0D50`, no caller):
  probably the glyph count. Named `first_field`, as the mapping says, with
  its meaning open.
- **[E]** The header is parsed once (`SpriteHeader::parse`,
  `FontHeader::parse`) and the accessors are methods; the original loads the
  field it needs at each call. Equivalent on every asset that holds a header.
- **[E]** `func_800B0CFC` takes `Option<&SpriteHeader>`: null is `None`.
- **[E]** `func_800AF5B0` and `func_800AF5C4` return the pair they store.
- **[E]** The three offsets `+0x12` (16 bits), `+0x14`, `+0x18` are named by
  what the sprite renderer does with them (`core2/1EBB4F0.c`: it sends them to
  segment moves with offsets 8 and 4, and adds the display list's frame
  index): `segment_2_offset`, `segment_1_offset`, `display_list_offset`. These
  names are readings of the callers, not of the data (type catalogue:
  confidence medium).
- **[A]** The sweeps assume the type numbers above (sprites = type 0, fonts =
  type 8). A sprite of another type would be seen by the same code, and the
  accessors read only bytes of the header.
- **[Q, verification kind]** `pure` instead of the automatic `snapshot` for
  both TUs (R-6.5): the functions read their argument and nothing else. For
  `core2/1E88E90.c` the kind applies to the functions of this module;
  `func_800AF614` (`bt_render::sprite`) will be `command_list` (override in
  the mapping fragment).

## Mutation check

Changes made to `texture.rs` one at a time, each run against the whole spec:
62 changes: the offset of every field, swapped pairs, signed against unsigned
reads, big against little endian, the frame directory and glyph table
constants, the wrap of the entry arithmetic (masked, saturating, absolute),
the null result, the comparison and the lower bound of the extent, clamping
of the results, truncations.

- **Caught:** 55.
- **Survived:** 7.
  - Equivalent (2): swapping the two extents (the function takes the larger);
    raising an extent of 1 to 1.
  - Gap of the oracle, closed by a unit test (2): a header size one byte too
    large for a sprite or a font (`SpriteHeader::SIZE`, `FontHeader::SIZE`);
    no asset or struct of the spec has exactly the size of the header.
    `a_short_asset_has_no_header` pins both.
  - Gap of the oracle for negative offsets (3): clamping the three 32-bit
    offsets at 0 (see above). The unit tests now use negative values for them
    (`sprite_fields_are_read_big_endian_and_signed`,
    `font_fields_are_read_big_endian_and_signed`), which kills these mutants
    in the port repository; the oracle cannot.
