# Plan: `actors::player::lifecycle::common`, the common block (from `core2/1E7BFA0.c`, 45 functions `func_800A3040` to `func_800A3A80`; decomp `dd255b2`)

Read `lifecycle.md` §0 first (the group's cut, the questions Q-4c2-…).

## 1. Summary

The block +0xA0 holds what many modules share about a player: its
transformation, the targets of a hit, a talk and a throw, where it last
stood, how far a slip on a slope has built up, the start height of a
fall, the hurt sound's cooldown, and a few switches. Around it: the size
of the player per transformation (three ROM tables), the hurt sound, and
the block's init and frame.

Shape: a block (T1) with getters and setters; free functions over the
world for the init, the frame, the transformation's change (it switches
two other blocks), the sizes (they read ROM tables) and the hurt sound.

## 2. Contract (ids C…)

No stop point (C3: a transformation id past the size factors' 16 values
reads the next object; reproduced from the ROM, P1-24). Wraps: none (the byte
setters truncate: `as u8`, named). No random draw.

| Id | Original, callers | Reads / writes | Calls (in order) | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | the 11 getters (§5 F1) | one field each | – | the byte as it is; `3378` multiplies the slip by an unsigned conversion of 1.5 (that is 1; order as the original) | – |
| C2 | the 14 setters (§5 F2) | one field each (`38F0` two) | – | a byte setter stores the low byte of its `int` (`as u8`); `34F0`, `3514`, `3538`: **D** (the vector or the value arrives in a1 from a K&R caller, the setter reads it there; planned with the argument explicit, PORTING_GUIDE §6.5); `391C` **D** `int` without `return` (no reader) | values 0, 1, 0x100, -1 for each byte setter |
| C3 | `func_800A3048` (4c-4's `size_factor`; 4c-1) | the transformation | `cheat_active(7)` (false: 1.0); `shoes_mode_is(4)` (1.2); else `D_801194D0[transformation]` | the table is ROM content (T3) | every id 0 to 0x13; the ids 0x10 to 0x13 read past the 16 values: reproduced, 20 values read from the ROM, DEVIATIONS G row (Q-4c2-6, P1-24) |
| C4 | `func_800A3148` (13 callers; K&R) | the transformation | the row of `D_80119340`; the snowball (2): `_basnowball_entrypoint_4` scales all three; the first person (9): `_bsfirstp_entrypoint_6` (4d) overwrites them (K&R: the four arguments pass through; the assembly has no call before it in that path) | the products in the original's order | every id; 2 and 9 |
| C5 | `func_800A30B4` (4c-4) | – | C4, then the two corners (`func_800EFA4C` twice) | `height * 0.5` and the sums as the original | – |
| C6 | `func_800A3200` (1 caller) | the transformation | the row of `D_80119430`; the snowball scales | as C4 | – |
| C7 | `func_800A3298` (K&R) | `fall_start_height` | 4c-4's water height (K&R: the player passes through) | the difference as the original | – |
| C8 | `func_800A3304` (13 callers) | – | party `mode()` = 1 | the player is unused | modes 0 to 3 |
| C9 | `func_800A3410` (spawn, init, free, drone, 4c-1) | `transformation` | leaving Banjo (0xA): the backpack (`func_800947EC(player, 1, 0)`) and the model's switch (`func_800A0D68(player, 0)`); the store; entering 0xA: the same with 1 | the id's low byte (`as u8`) | 0xA to 0xA; 0xA to another; another to 0xA |
| C10 | `func_800A355C` (the frame, 4c-6) | `footing`, `fall_start_height`, `last_height` | the height (`func_8009C150`, K&R), the movement class, `is_stable`, `in_water`, 4c-6's attack (≠ 3) | footing 1 or 2 through `func_800A3550`; then the heights moved unless still falling (`footing` 2 and the height not above the last) | the height equal to the last; the classes 0xA and 5 |
| C11 | `func_800A3644` (the frame) | `slip`, `slip_hold` (cleared last) | the frame's time, 4c-4's speed, floor flags, the second floor's (when the first has neither 0x10 nor 0x40), `in_water`, `func_800F10B4` (interpolation), `func_800F13F0` (min); at a full slip the state timer 5 (floor 0x10) or 6 (0x40) with 0.18 | slip == 1.0 compared exactly; the hold path: 1.0 above speed 35, else 0.0 | speed 35, 20, 60 and either side; slip just below 1 |
| C12 | `func_800A380C` (place, init) | `slip` | – | a literal | – |
| C13 | `func_800A3820` (the init step) | the whole block, in the original's order | zero the two vectors (`func_800EFD24`), the position into `last_stable_position`, hold 0, slip 0 then C12, shadow 1, cooldown 0, footing 0, the height into both heights, transformation 0 then C9 with the hand-over's, `pushable` 1, `pushes_others` 1, `rejoined` 1 | O7 | – |
| C14 | `func_800A3970`, `func_800A392C` (the hit reaction, 3 callers) | `hurt_sound_cooldown` | cooldown not 0: false; else 10; the clockwork Kazooie (0x11) sends the interrupt 0x1F; then the sound (the argument, or by the transformation: code literals) at the position (`func_800C05B8(sound, 2, position, 0, 0, 0, 0)`) | **D**: `392C` is `int` without `return` and hands the sound call's v0 through; `3970` returns it; the one reader tests it (≠ 0) | cooldown 0, -0.0, positive; sound 0 and not 0; each transformation of the switch |
| C15 | `func_800A3A80` (the frame step) | `hurt_sound_cooldown`, `last_stable_position` | the cooldown counted down when not 0 (`func_800D9078`); stable: the position; stable or class 0xA (`StateMachine::current_is`): flags 5 and 0x12 cleared; in water: the same; C11; C10; a floor with 0x600 (`func_80096568`): `Physics::set_scale` with the bits of 0.75 (the original passes a float's bit pattern as an `int`; planned as `f32` 0.75) | O7 | each condition true and false |

Exceptions: O6 for C4 (`PlayerExtent` returned), C5 (the two corners
returned), C6 (the pair), the vector getters (returned). O7: none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| block +0xA0 (0x58 bytes) | game state | `CommonState` (T1) |
| `D_80119340` (20 × 12 bytes), `D_80119430` (20 × 8), `D_801194D0` (16 × 4) | ROM content (D-11, R-1.10) | `CommonTables` (T3), read at run time |

## 4. Types (ids T…)

Declarations: `workers/p4c/g2/src/g2/common.rs`, `types.rs`.

- **T1 [fixed]** `CommonState`: every field named (L1), with its offset in
  the declaration. Byte fields [O1: the setters store the low byte of an
  `int`, the getters hand it out]: `wanted_transformation`,
  `first_person_character`, `hit_kind`, `casts_shadow`, `slip_hold`,
  `rejoined`, `first_person_by_interrupt`, `pushable`, `pushes_others`.
  `transformation: TransformationId` (T2). Padding +0x51 to +0x53, +0x56,
  +0x57: no field [O10].
- **T2 [preferred]** `Footing` enum (`Unknown` 0, `Supported` 1, `Airborne`
  2) [O2: closed; the one setter is private and gets the literals].
- **T3 [fixed]** `CommonTables { extents: Vec<ExtentRow>, bodies:
  Vec<BodyRow>, size_factors: Vec<f32> }` with `ExtentRow`, `BodyRow`
  (`types.rs`); held by the roster's ROM data (the porter adds a field to
  4c-3's `FormData`-like holder or to `Players`; preferred: a field
  `common_tables` in `Players`). `size_factors` holds 20 values: the
  table's 16 and the four the original reads past its end (P1-24).
- **T33 [fixed]** `PlayerExtent` (the interface's).
- **T4 [preferred]** `CommonBounds`.

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| F1 | `func_800A3274`, `3280`, `32EC`, `32F8`, `3354`, `3360`, `336C`, `3394`, `33F8`, `3404`, `328C`, `32C4`, `33A0`, `33CC`, `3328`, `3378` | `CommonState::{transformation, first_person_character, hit_kind, dance_jiggy, pushable, pushes_others, casts_shadow, boots_time, wanted_transformation, first_person_by_interrupt, fall_start_height, hit_origin, talk_target, throw_target, last_stable_position, slip}` | ported (16) | C1 | fixed |
| F2 | `func_800A34A0`, `34AC`, `34CC`, `34D8`, `34E4`, `34F0`, `3514`, `3538`, `3544`, `3550`, `38F0`, `3904`, `3910`, `391C` | `CommonState::{set_first_person_character, set_hit_origin, set_hit_kind, set_dance_jiggy, set_casts_shadow, set_talk_target, set_throw_target, set_wanted_transformation, set_first_person_by_interrupt, set_footing (private), set_push_switches, set_rejoined, set_slip_hold, set_boots_time}` | ported (14) | C2 | fixed |
| F3 | `func_800A3048` | `size_factor(world, player, tables) -> f32` | ported | C3 | fixed |
| F4 | `func_800A3148` | `extent(world, player, tables) -> PlayerExtent` | ported | C4 | fixed |
| F5 | `func_800A30B4` | `extent_box(world, player, tables) -> (Vec3, Vec3)` | ported | C5 | fixed |
| F6 | `func_800A3200` | `sphere_extent(world, player, tables) -> (f32, f32)` (P; the radius 4b-2's sphere push-out reads, P2-39; formerly `body_size`) | ported | C6 | fixed |
| F7 | `func_800A3298` | `height_above_water(world, player) -> f32` | ported | C7 | fixed |
| F8 | `func_800A3304` | `pair_together(world) -> bool` | ported | C8 | fixed |
| F9 | `func_800A3410` | `set_transformation(world, player, id)` | ported | C9 | fixed |
| F10 | `func_800A355C` | `update_fall_height` (private) | ported | C10 | fixed |
| F11 | `func_800A3644` | `update_slip` (private) | ported | C11 | fixed |
| F12 | `func_800A380C` | `CommonState::reset_slip` | ported | C12 | fixed |
| F13 | `func_800A3820` | `init_common(world, player)` | ported | C13 | fixed |
| F14 | `func_800A3970`, `func_800A392C` | `hurt_sound(world, player, sound) -> bool`; `play_hurt_sound` (private) | ported | C14 | fixed |
| F15 | `func_800A3A80` | `update_common(world, player)` | ported | C15 | fixed |
| F16 | `func_800A3040` | – | dropped: the block's size (D-20) | – | fixed |

16 + 14 + 14 + 1 = 45. `LifecycleWorld::{size_factor, extent, extent_box,
sphere_extent, set_transformation, hurt_sound}` are these items (the world
passes its tables).

## 6. The cut

One file, `lifecycle/common.rs`. No function needs helpers beyond F14's
pair (the original's).

## 7. Idioms

- C1: `slip()` keeps the multiplication by the converted 1.5 (it is 1.0
  but the operation is the original's; R-4.5a).
- C15: the scale's argument is a float written as its bits in the C
  (`0x3F400000`); the Rust passes the float.
- C10: the "still falling" test is a negated `<=` on floats: NaN moves
  the heights; keep the negation, do not rewrite as `>`.

## 8. Names (ids N…)

- **N1** +0x18 `throw_target` (the interface's api name `hand_over_to` for
  `func_800F83B8` is 4c-1's alias; proposed rename `set_throw_target`; the
  readers are the throw states).
- **N2** +0x3C `casts_shadow` (the shadow code reads it through api
  `func_800F6E80`; the ride and the first person clear it) (P).
- **N3** +0x54 `pushable`, +0x55 `pushes_others` (as 4c-1's
  `ParkedMember` fields they are copied to: +0x54 → +0x1D, +0x55 → +0x1C;
  the push loop tests +0x55). Setter `set_push_switches` (the interface's
  `set_bytes_54`).
- **N4** +0x3E `rejoined` (set when the pair joins again; nothing reads it)
  (the interface's `set_byte_3e` → `set_rejoined`).
- **N5** +0x24 `boots_time` (the long-leg states start their timer 2 with
  it; the interface's `set_float_24` → `set_boots_time`).
- **N6** +0x38 `slip` (4c-4's `slip`, Q-4c4-13, P4-10: the walk
  integrator's float is this accessor), +0x3D `slip_hold`.
- **N8** `hit_origin` (`func_800A32C4`) and `hit_kind`
  (`func_800A32EC`) are the names 4c-4's flight asked for as `hit_source`
  and `hit_source_kind` (Q-4c4-21, P4-10); 4c-3 already calls
  `set_hit_origin`.
- **N7** +0x3F `first_person_by_interrupt` (P), +0x44 `dance_jiggy`,
  +0x48 `fall_start_height`, +0x4C `last_height`, +0x50 `footing`,
  +0x2C `last_stable_position`.

## 9. For the specification and the adapter

- Every byte setter with 0x100 and -1 (the truncation).
- C3: every id 0 to 0x13 with the cheat 7 on, the shoes' mode 4.
  DEVIATIONS G row (P1-24): "the transformation ids 0x10 to 0x13 take their
  size factor from the four words after the table `D_801194D0`, as the
  original reads them; the port loads 20 values from the ROM".
- C11: speed 20, 35, 60 and one ulp either side; the slip one step below
  1.0 so that the step reaches 1.0 exactly; both floor flags.
- C14: cooldown 0 and positive; the stub of the sound call returning 0
  and not 0.
- C15: the floor test true and false.
- Adapter: the tables are read from the ROM at their addresses (T3).

## 10. Considered and rejected

- `transformation()` returning `u8`: T2 exists.
- A bool for each byte field: the setters store the argument's low byte.
- One getter `pair_switch(which)`: the two bytes mean different things.

## 11. Open questions (ids Q…)

- Q-4c2-6 (§0.4): the size table read past its end.
- Q-4c2-12: provisional names N2, N7.
- Names for 4c-1 (its demand): N1, N2, N3.

## 12. Checks

- [x] C read in full; the 45 functions appear once.
- [x] Stop points, wraps filled.
- [x] Specials in §9.
- [x] O1, O2, O6, O10 cited.
- [x] No duplicate type.
- [x] Declarations compile.
- [ ] Not checked: where the porter places `CommonTables` (T3).
