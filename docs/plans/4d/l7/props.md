# Plan: `bt_game_core::world::scene::props` (from `gs/propprop.c`; decomp `dd255b2`)

Group-wide questions and the progress note: `lifecycle.md`. This unit:
Q-4dL7-44 to Q-4dL7-46, G-L7-16.

## 1. Summary

The cube props' scene side: a sprite prop's animation frame and mirror
bit from the frame counter and its sprite's animation word (modes: still,
back and forth, loop, back and forth with a flip; the prop's five-bit
phase offsets the cycle), a prop's extent and radius (half the model's
draw radius or the sprite's extent, times the prop's percent scale), its
position as integers, and the plain draw of a prop as a model (with its
two rotation bytes) or a sprite (scale, darkening, flip, frame). Shape:
free functions of `world::scene` over 4a group 2's `CubeProp` (the
prop's bits are 4a's, Q-4dL7-44), reached through `SceneWorld`'s leaf
methods (4b-1's names). No state.

## 2. Contract (ids C)

"The prop's bits" name 4a group 2's `CubeProp` fields by their place:
the marker bit (+0x0A bit 0), the phase (+0x0A bits 10..6), the frame
(+0x0A bits 15..11), the mirrored bit (+0x03 bit 1; a marker prop's: the
word +0x08 bit 5), the offset bit (+0x02 bit 1), the model bit (+0x08
bit 1), the sprite scale (+0x00 bits 9..2), the model scale (+0x0A as a
byte of the word +0x08), the darkening fields, the flip bit (+0x00 bit 1).

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_8080001C_gspropprop` (C4) | – | `prop_sprite_id(prop)`, `asset_for_draw`, `billboard_extent` | none | the extent (an `int` as `f32`) | none | a sprite prop | – | – |
| C2 | `func_80800050_gspropprop` (C4) | – | `prop_model_id(prop)`, `asset_for_draw`, `model_vertices`, `draw_radius` | none | the radius | none | a model prop | – | – |
| C3 | `gspropprop_entrypoint_0` | r the prop's three halfwords +0x04..+0x09 | – | none | – | none | – | – | no caller |
| C4 | `_1` | r the model bit, the scale | C2 or C1 | none | extent · 0.5 · scale · 0.01 (the original's order of products) | none | – | – | no caller |
| C5 | `_2` (`advance_sprite_prop`, 4b-1) | r the marker bit, phase, offset bit, mirror bits; w the frame bits, then the mirrored bit (the marker prop's word +0x08 bit 5, else +0x03 bit 1) | marker: `model_asset(prop)` (4a); else `prop_sprite_id`, `asset_for_draw`; with a sprite and mode ≠ 0: `frame_counter()` | none | the frame's low five bits (O1) | `i32` arithmetic as the original (`%`, `/` signed) | any cube prop | – | the frame counter's junk arguments [D] |
| C6 | `_3` (`draw_plain_prop`, 4b-1) | r the prop's position, model bit, rotation bytes +0x02, +0x03, model scale byte +0x0A; or its sprite fields | `short_to_float`; model: `prop_model_id`, `draw_model_prop(list, position, (0, 2·b2, 2·b3), scale·0.01, model)`; sprite: `prop_sprite_id`, `draw_sprite_prop(list, SpritePropDraw { position, scale·0.01, sprite, darkening, flip, frame })` | none | – | none | a plain prop | – | – |

**C5 in steps** (the asm order): the sprite; nothing for none or mode 0;
`back = mode is 1 or 2`; `cycle = mode 3 ? frames : (frames − back)·2`;
`start = phase · cycle / 32`; `frame = (counter % (cycle·step)) / step +
start) % cycle`; the offset by the offset rule (1: phase bit 1; 2: 1;
3: the offset bit; else 0); the flip `u3` and mirror by the mode (4:
`u3 = frame ≥ frames`, then as 1; 1: `mirror = frame ≥ frames`; 2: `u3 =
frame ≥ frames`, then as the rest; the rest: the mirror rule — 1: phase
bit 0; 2: 1; else the prop's mirror bit); `mirror ^ offset ^ u3` reverses
the frame (`cycle − frame`); the frame moves by `±offset` (`+` when
`back`); below 0 it wraps by `frames`, else `% frames`.

**Exceptions.** None (O6, O7, O9). C5's arithmetic is a pure helper
returning `SpriteFrame`; C5 stores the frame, then the mirror bit.

**[D] forms.**

- C1, C2 are K&R; the prop reaches the lookups in the argument register
  (asm read): the port passes it. C2's decomp has no `return`; the asm
  returns the radius call's `$f0` (read).
- C5's decomp passes four junk arguments to the frame counter; it takes
  none.

**G rows.**

- **G-L7-16.** C5 divides by the step and the cycle (and takes `%
  frames`); a sprite with mode ≠ 0 and a step of 0, or a back-and-forth
  sprite with one frame (cycle 0), or no frames, traps in the original
  (`break 7`, asm read). Panic "props: sprite {id} with a zero step or
  cycle" (DEVIATIONS row: the original crashes; glitch candidate: the
  sprites' headers are ROM data, not checked).

## 3. State (ids T)

None. The props are 4a group 2's (`Framework::props`).

## 4. Types (ids T)

```rust
pub struct SpriteAnimation {       // the sprite header's frame count and +0x10 word
    pub frame_count: i16, pub frames_per_step: u8, pub mode: u8,
    pub offset_rule: u8, pub mirror_rule: u8,
}
pub struct SpriteFrame { pub frame: i32, pub mirrored: bool }
```

T1 [fixed] (R-lower: `bt_assets::texture` reads it; Q-4dL7-45, P4-01). T2
[preferred]. Catalogue: `SpriteAnimation`, `SpriteFrame`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_8080001C_gspropprop` | `sprite_prop_extent<W: PropsWorld>(world, prop: CubePropRef) -> f32` | ported [D] | C1 | fixed |
| F2 | `func_80800050_gspropprop` | `model_prop_extent<W: PropsWorld>(world, prop) -> f32` | ported [D] | C2 | fixed |
| F3 | `gspropprop_entrypoint_0` | `prop_position(prop: &CubeProp) -> IntVec3` | ported (no caller) | C3 | fixed |
| F4 | `_1` | `prop_radius<W: PropsWorld>(world, prop) -> f32` | ported (no caller) | C4 | fixed |
| F5 | `_2` | `advance_sprite_prop<W: PropsWorld>(world, prop)`; `SceneWorld::advance_sprite_prop` (4b-1); helper `sprite_frame(animation: &SpriteAnimation, phase: u32, offset_bit: bool, mirror_bit: bool, counter: i32) -> SpriteFrame` (pure; the mapping's rust note) | ported, split (85 lines) | C5 | fixed |
| F6 | `_3` | `draw_plain_prop<W: PropsWorld>(world, prop, list: &mut DisplayList)`; `SceneWorld::draw_plain_prop` (4b-1) | ported | C6 | fixed |

`PropsWorld` [preferred]: `SceneState + SceneWorld + ModelWorld +
EngineWorld` + 4a group 2's prop access (its `CubeProp`, `CubePropFlags`
and `NodeLinks` views take the place of this plan's (P) reads; P4-01) and
the sprite header's animation, `ModelWorld::sprite_animation` (P4-01)
(stand-ins in the scratch crate). Every function once: 6
ported.

## 6. The cut

One unit (6 functions, 126 lines).

## 7. Idioms

- `sprite_frame` is a pure function (header, bits, counter) → frame and
  mirror; F5 gathers the inputs, calls it, writes the two fields in the
  original's order through 4a's prop update.
- The `switch` with fall-through (modes 4 → 1, 2 → the rest) becomes a
  `match` whose arms repeat the shared tail (named helper `mirror_by_rule`
  inside `sprite_frame`; no new behaviour).
- F6: `SpritePropDraw` (4b-1's T) filled from the prop's fields.

## 8. Names (ids N)

N1 (4b-1's): `advance_sprite_prop`, `draw_plain_prop`. N2 (P):
`sprite_prop_extent`, `model_prop_extent`, `prop_position`,
`prop_radius`, `sprite_frame`, `SpriteAnimation` and its field names.

## 9. For the specification and the adapter

- `overlay = "gspropprop"`; props as 0xC-byte objects (4a group 2's
  layout); the sprite header as a stub object (frame count, the
  animation word).
- Stubs: the frame counter (several values per case, including
  multiples of the cycle), the sprite lookups (none, mode 0, each mode
  and rule), the draw calls (logged).
- G-L7-16 is a trap entry (the original's `break 7`).

## 10. Considered and rejected

- **A `u8` frame in the prop:** the original stores the low five bits of
  an `int`; 4a's field keeps the bits (O1).

## 11. Open questions

- **Q-4dL7-44 (against 4a group 2: the prop's bits).** C5, C6 and C4 read
  and write bits of `CubeProp` that 4a's stand-in does not name (phase,
  frame, mirrored, offset bit, the two scales, darkening, flip, the
  marker prop's mirror bit). Demand on 4a group 2: named accessors
  (R-bit) on `CubeProp`; until then the plan names them by place (§2).
  **Answered (2026-11-18, P4-01):** demand accepted; 4a names `CubeProp`'s phase, frame, mirrored and offset bits, and the plan's places in §2 map onto them.
- **Q-4dL7-45 (against 4a, `bt_assets::texture`).** The sprite header's
  animation word (+0x10) and frame count: a reader returning
  `SpriteAnimation` beside `billboard_extent`.
  **Answered (2026-11-18, P4-01):** demand accepted; 4a gives the sprite header's animation reader with `bt_assets::texture`, returning T1.
- **Q-4dL7-46 (the lookups).** `gsproplookup_entrypoint_0`, `_1`
  (`actors::framework::props`) give the prop's model and sprite ids;
  4b-1 names `prop_asset_id` for ep0; ep1 has no name yet. Named
  `prop_model_id`, `prop_sprite_id` (P) on 4a's props.
  **Answered (2026-11-18, P2-137):** the two lookup names stay provisional (P), named by behaviour until 4a names them.

## 12. Checks

- [x] Every function once (6); C1, C2 and C5's traps against the asm.
- [x] O5: the prop from the scene's draw lists and the cube walks.
- [x] Declarations compile (`src/props.rs`).
- [ ] Not checked: 4a's names for the prop's bits and the sprite header
  (Q-4dL7-44, Q-4dL7-45).
