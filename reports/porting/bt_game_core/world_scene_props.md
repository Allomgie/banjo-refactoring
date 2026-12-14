## Findings: bt_game_core::world::scene::props, plan l7/props (wave 4d, TU `overlays/gs/propprop.c`)

### Functions

All six functions of the TU (1684 bytes); the TU becomes `ported`. The 8-byte jump stubs at 80088c18..30 are not part of it.

| Original | Address | Bytes | Rust |
|---|---|---|---|
| `gspropprop_entrypoint_0` | 80800000 | 0x1C | `prop_position` |
| `func_8080001C_gspropprop` | 8080001C | 0x34 | `sprite_prop_extent` |
| `func_80800050_gspropprop` | 80800050 | 0x38 | `model_prop_extent` |
| `gspropprop_entrypoint_1` | 80800088 | 0xCC | `prop_radius` |
| `gspropprop_entrypoint_2` | 80800154 | 0x3C0 | `advance_sprite_prop` (the pure part is `sprite_frame`) |
| `gspropprop_entrypoint_3` | 80800514 | 0x180 | `draw_plain_prop` |

Every function carries `#[doc(alias)]`.

### Design

Free functions over a world trait, as in the sibling kinds: `PropServices` has one method per callee of another unit (the two prop-type lookups, the cache's model/sprite/marker assets, the billboard extent, the model's vertex list and draw radius, the frame counter, the two prop draws) and `PropsWorld: ActorWorld + PropServices` is a blanket-implemented bound. No state of its own: the props are 4a's (`Framework::props`). The sprite animation is the pure `sprite_frame(animation, phase, offset_bit, mirror_bit, counter) -> Option<SpriteFrame>`; `advance_sprite_prop` reads the header through `PropServices::sprite_animation` (`SpriteAnimation::from_words`: frame count at +0, the animation word at +0x10: step bits 31..28, mode 27..25, offset rule 24..23, mirror rule 22..21) and stores the frame, then the mirror bit.

### Deviations from the plan

None in behaviour. The plan's T1 (the sprite header's reader) lives here because `bt_assets` has no reader yet (`SpriteAnimation`).

### C lookups

`propprop.c` and the asm of all six functions (`objdump` of the decompressed ELF). Facts taken from them and not from the plan: offset rule 3 reads the prop's head bit 1 (the same bit as the sprite mirror bit, not `sprite_offset()` = bit 9); a marker prop keeps its mirror bit in flag bit 5; mode 4 flips and mirrors by the same comparison, mode 1 only mirrors it, mode 2 flips by it and mirrors by rule; the product order `extent * 0.5 * scale * 0.01` and the immediates 0.01 (`0x3c23d70a`).

### Glitch candidates / narrowed domains

- G-L7-16: a sprite header with a zero frames-per-step, a zero cycle (frame count 1 in modes 1/2, 0 in any mode) or no frames traps the original (`break 7`, division by zero). The port panics ("props: sprite {asset} with a zero step or cycle"). The headers are ROM data. The oracle cannot compare a `break 7` with a panic (`traps` knows only the float trap), so the test's populate draws only non-trapping headers; the traps are the unit tests' (`#[should_panic]`).
- A marker's prop whose first word is 0 or above 256 (a marker's slot plus one) panics in the port (`CubeProp::marker()`); the original passes the word on to the marker lookup. Not drawn: populate keeps marker heads in 1..=256.
- The lookups' results are halfwords of their tables, sign-extended; populate draws them so, and the adapter logs the draws' ids as the original passes them (`as i16`).

### Helpers

No helper module: the adapter `world_scene_props` has `SPEC` and `candidate` (and is the one `pub mod` line of `lib_rs.txt`). `SpriteAnimation` and `SpriteFrame` are public types of the module (see `types.toml`).

### Declarations

Public: `SpriteAnimation`, `SpriteFrame`, `PropServices`, `PropsWorld`, the seven functions. Private: `PERCENT`, `sprite_scale_percent`, `cycle_length`, `back_and_forth`, `frame_offset`, `mirror_by_rule`.

Root edit (doc only, no signature change): the seam docs of `SceneWorld::advance_sprite_prop` and `draw_plain_prop` in `world/scene.rs` now say the root binds them to the free functions of this module.

### Deferred

Nothing.

### Unit tests

24 tests in `props/tests.rs` (a logging test world): header parsing, position, the extents' and radius' call order, loop, phase, modes 1/2/4 on the way back, the offset and mirror rules, the reversal by xor, the traps (`#[should_panic]` and `None`), the call order and stores of `advance_sprite_prop` (plain and marker prop), the model and sprite draws.

### Oracle and gate runs

Oracle: 5 runs (`w3-o0001` to `w3-o0005`); the last one passed with 0 mismatches in 12000 cases (2000 per function, `scene_props.toml`). Run 1 failed on the `break 7` traps (see above) and on the draws' id sign extension; both are fixed in populate and the adapter, not in the port. Run 3 and 4 only added a temporary debug print to find a populate bug (`no_trap` turned a frame count of 0 in mode 1 into 1, which still traps); removed.

Gate: `gate_full.sh 3 --no-stamp`, one full run after the last source edit (see the final report for the result).

### Mutation check

Job file: `w3/scripts/mutants.toml` (the worker's, outside the repository); 84 mutants, `p001` to `p084`, frozen from round 1: 73 over `props.rs` (constants, shifts and masks of the header, the rule arms, comparisons, the reversal, the stores, the draw's fields) and 11 of the adapter's stub-argument routing.

- Round 1 (`w3-0001`, `p001` to `p042`): 41 caught, 1 survivor (`p038`).
- Round 2 (`w3-0002`, `p043` to `p084`): 42 caught.
- `p038` (mode 4's flip with a strict comparison) is marked `expect = "equivalent"`: the comparisons differ only at `frame == frames`, and there (cycle `2 * frames`) the reversal `cycle - frame` gives `frames` again, so reversing or not leaves the frame as it was.
- Last round: see the final report (`p038` rerun with the flag, after the last edit).

Caveat: none beyond `p038`'s reason, which holds for every frame count because it only uses the cycle formula.
