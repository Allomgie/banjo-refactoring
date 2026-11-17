# Plan: `actors::framework` rotation, flags, floor (from `core2/1EDC070.c`, `1EDC7B0.c`, `1EDDC40.c`, decomp `dd255b2`)

Group-wide parts (world traits, handles, flag views, the lower-crate
table, the open questions Q-g1-…) are in `animation.md` (§4.2, §5.1,
§5.2, §11). Declarations: `workers/p4a/g1/src/body.rs`, compiled.

## 1. Summary

Three components of the actor's body: its **rotation** (pitch, yaw,
roll at +0x44, target pitch and yaw at +0x50: setters, step-limited and
damped turns, facing tests, the alignment to a slope), its **flags**
(the kind-flag test, single-bit setters, the territory test, the
marker's sync, the blob shadow's request), and its **floor record** (a
pool of records with the floor's triangle, colours, normal and height;
the floor casts that fill it; the tint an actor takes from the floor).
The footsteps of `core2/1EDDC40.c` are `bt_audio`'s (ported).

Shape: what touches one actor is a method on `Actor`; what touches one
record a method on `FloorRecord`; the pool is `FloorRecords`
(`Framework::floors`); functions without an up-call take `&Framework` or
`&mut Framework`; the casts and the functions that call other units take
the world.

## 2. Contract (ids C…)

"norm" is `normalize_degrees` (`func_800136E4`), which stops for an
angle of about 7.7e11 degrees or more (and for NaN); the damped turn
(`func_800F1FF0`), the facing test (`func_800F20BC`), the yaw to a point
(`func_800F1DF4`) and the slope angles (`func_800F1B78`) stop the same
way (their `# Panics`). "angle stop" below means that.

| Id | Original (callers) | Reads / writes | Calls | Stops | Raw / wraps | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|---|
| C1 | `func_80102780` (3) \[D\] | r +0x44..0x4F | – | none | – | – | result by value |
| C2 | `func_8010279C` (shad 2) | w +0x44, +0x48, +0x4C | – | angle stop per component, **after the stores of the components before it** | – | huge second or third angle | §2.1 |
| C3 | `func_801027F4` (4) | r +0x44.., +0x94 bit 31; `D_80135AA0` | – | none | – | mirrored and not | `D_80135AA0` is scratch: no caller keeps the pointer over a second call \[A: the four callers pass it on at once\]; the adapter does not compare it |
| C4 | `func_80102844` (4) | w +0x54, +0x48 | C17, C6, C10, C15; `play_animation` | angle stop; the float-to-int of `max_step` (C10), after the store of +0x54 | – | tolerance 10 fixed; animation -1 is `None` | – |
| C5 | `func_801028C4` (3) | w +0x54, then +0x48 | C17 | angle stop in the damped turn after the store of +0x54; `func_800F2094` after both stores (its result is unused) | – | – | §2.1 |
| C6 | `func_80102924` (21), C7 `func_80102950` (7) | w +0x54 / +0x50 | – | angle stop before the store | – | – | – |
| C8 | `func_8010297C` (4) | w +0x54; rng | `next_unit` | angle stop | – | offset sign at 0.0 (>= 0 adds the minimum) | – |
| C9 | `func_80102A04` (2, TU) | r +0x74 bit 4 | – | angle stop | `max_step` is an `s32` | difference at ±50 (>= 50 or < -50 snaps); at ±max_step; target == current returns it unwrapped | – |
| C10 | `func_80102B2C` (51), C11 `func_80102B6C` (12) | w +0x48 / +0x44 | C9 | **the float-to-int conversion of `max_step` stops for a value outside the `s32` range**, before any store | truncation of `max_step` | max_step 0.5 (becomes 0), negative, 3e9 | – |
| C12 | `func_80102BAC` (16), C13 `func_80102C58` (3) | w +0x48 / +0x44 | – | angle stop before the store | – | – | – |
| C14 | `func_80102BF8` (69) | w +0x48 | – | as C12 | – | the frame step multiplies the last two arguments | – |
| C15 | `func_80102CF4` (57) \[D, asm\], `func_80102CCC` (5) \[D\], `func_80102CA4` (1) \[D, asm\], `func_80102D4C` (4) \[D\], `func_80102D20` (0) | r rotation, targets | – | angle stop | – | tolerance 3 fixed for CCC and CA4 | the result is the callee's |
| C17 | `func_80102D78` (85) \[D, asm\] | r +0x04 | – | angle stop | – | – | \[asm\] the point is the second register passed on |
| C18 | `func_80102D98` (2) | w +0x54; rng | `chance`, C8 | angle stop | the marker's number (15 bits) masked, then `FrameCounter::masked` | – | the chance is drawn only when the frame test passes |
| C19 | `func_80102E08` (4) | w +0x08, then +0x44, +0x4C | `floor_below` (from 50 above to 50 below, filter +0x14) | the slope's angles after the store of +0x08 | – | hit and miss; a slope the callee refuses | §2.1 |
| C20 | `func_80102EC0` (149) | – | – | none | – | – | empty; kinds use it as a hook that does nothing |
| C21 | `func_80102EC8` (1) \[asm\] | r +0x70 | `zone_volume_at(position, group - 1, volume - 1)` | none | – | no territory (group 0): `true` without a call \[asm\]; the callee's -1 is `false` | – |
| C22 | `func_80102F14` (0), `func_80102F44` (1) | w +0x74 / +0x78 bit 18 | – | none | – | bit set and clear | returns whether the bit was set, and sets it |
| C23 | `func_80102F74` (17) \[D, asm\] | r descriptor | the kind's getter (`kind_info`) | none | – | – | – |
| C24 | `func_80102FA0` (55) | r descriptor +0x24, +0x3C | – | none | bit 31 of the flag selects the word and is masked off | flag 0x8000_0000 alone (false) | – |
| C25 | `func_80102FDC` (113) | w +0x38 | – | none | – | – | – |
| C26 | `func_80102FE8` (8), `func_80103110` (191) | w +0x74 bit 5 / +0x7C bit 14 | – | none | parameters only tested (O1) | – | – |
| C27 | `func_80103014` (47) | marker, prop | `markers::place` | as `place` (record Q-F14) | – | – | Q-F14: check the B-10 deviation of `place` with this caller |
| C28 | `func_80103040` (manager) | r +0x74 bit 20, +0x7C bit 12, +0x40, the linked actor's +0x7C bit 12 and +0x64 bit 16 | the kind's getter (once, only on a placing path); `shadow::place_shadow` | none | – | the four paths (own flag; link with its flag; link on no floor; none) | – |
| C29 | `func_80104350`, `func_80104378`, `func_801043A0` | w `D_80136E80` | – | none | – | – | the third is dropped (D-20) |
| C30 | `func_801043D8` (8), `func_80104544` (5), `func_80104580` (7) \[asm\] | r +0x8E, record +3 / w record +3 | – | an id beyond the pool: panic | – | no record: `None`, `false`, nothing | – |
| C31 | `func_80104410` (4) | w spare record +3, +0x24, +0x28 | – | none | – | – | without a record the spare is reset and handed out |
| C32 | `func_80104460` (1) | w pool, +0x8E, record | – | none | – | – | a recycled slot keeps its height and normal: only the valid byte, the flags, the tinted byte, the vertices (zero) and the colours (all 0xFF) are written |
| C33 | `func_80104504` (3), `func_80103938` (model unit) | w pool, +0x8E | – | none | – | – | – |
| C34 | `func_801045AC` (9) | w record, actor +0x98 | `last_hit_vertices`, `last_hit_colours` | **in order:** each vertex's float-to-short (three stores of a vertex before the next), then the colours, each normal byte's float-to-byte, the height's float-to-int, then valid, flags; then the tint's conversions before the tint and the tinted byte | the height keeps the low 16 bits of the `s32` (`as i16`) | normal component 2.0 (the byte keeps the low 8 bits of the `s32`: `as i8`); height 40000 | §2.1 |
| C35 | `func_80104668` (shad) | r record | – | none | – | flag `NO_PLACEMENT` (0x8000) set; no valid record | by value: no stop between the stores (§2.1) |
| C36 | `func_8010473C` (1) | r record | – | no record: panic (the original reads through NULL) | – | – | the optional normal is `FloorRecord::normal` |
| C37 | `func_80104780` (manager) | w +0x98..0x9A | – | the colour's conversions before any store of the tint; an actor with the conditions and no record: panic | each component is the old times three plus the new, shifted right by two (integers) | conditions: +0x78 bit 1, +0x74 bit 5 clear, record valid; flags 0x0420_0000 with the grey tint | – |
| C38 | `func_8010486C` | w record +0..2 | – | float-to-int per component, after the bytes before it | the low byte of the `s32` | – | §2.1 |
| C39 | `func_801048E4`, `func_80104958` | r record / w record +4.. | (`func_800AAD28` is the caller's, F4) | C39b: float-to-short per vertex | – | – | – |
| C40 | `func_801049B4` | r record | – | float-to-int of each interpolated component; the divisions are guarded (a zero denominator becomes 0.1, the lengths get 0.01 added) | – | flag `WHITE`; three equal colours (no interpolation); flag `GREY`; denominator exactly 0 | pure; the result by value |
| C41 | `func_80104D80`, `func_80104E24`, `func_80105390` | – | – | float-to-int | clamp: below 0 is 0, 0x100 and above is 0xFF | components -1, 0, 255, 256 | pure, by value |
| C42 | `func_80104E78` (8) | w record, tint | `floor_below` (100 above to 300 below), C34; miss: tint white | as C34 | – | hit and miss | returns whether hit |
| C43 | `func_80104F2C` (constructor) | w record, tint, +0x08, +0x44, +0x4C | as C42; the slope's angles | as C19 | parameters only tested | the four combinations; both false: no cast | – |
| C44 | `func_80105010` (7) | w record or spare, tint | `floor_below` (80 ahead to 80 behind along the yaw), `last_hit_vertices`, `last_hit_colours` | as C34; the height is the far point's y | – | – | it always tints, also when the record was tinted (unlike C34) |
| C45 | `func_80105138` (2) | – | `floor_height_between(position or the actor's, above, below, filter, height)` | none | – | position `None` | O6 exception: the output is passed on to the stub (§2.1) |
| C46 | `func_8010518C` (2), `func_801051C8` (1) | r record | – | none | – | no valid record: 0; `None` | adapter: `None` writes (0, 1, 0) and returns 0 |

### 2.1 Exceptions

- **C2, C5, C19, C34, C38, C43, C44 keep the original's order of stores
  (O6/O7 by stop point).** The functions store field by field, and an
  operation that can stop lies between the stores. They are written as
  the original: store, compute the next, store. No helper may gather the
  values first.
  Stopping inputs (O9): C2 a second angle of 1e12 (the pitch is stored);
  C5 a yaw of 1e12 (the target yaw is stored, the damped turn stops);
  C19 a yaw of 1e12 with a hit (the height is stored, the slope's angles
  stop); C34 and C38 a normal component of 1e10 (the vertices and
  colours are stored, and the normal's bytes before it); C34 a hit
  height of 1e10 (the normal is stored); C43 as C19 and C34; C44 as C34.
- **C10, C11:** the conversion of `max_step` to an integer happens in the
  caller before `stepped_angle`; it stays there (a float parameter on the
  entry point, the truncation inside it), stop case `max_step = 3e9`.
- **C35 (O6, by value).** `func_80104668` writes three outputs; nothing
  between the stores can stop (`max_f32`, the unpacked normal,
  `yaw_and_tilt_of_vector` have no stop). It returns
  `Option<FloorPlacement>`; the shadow stores the parts.
- **C45 (O6 exception, D7).** The output pointer goes to the stub
  unchanged; it stays `&mut f32`.
- **C3 (O6).** The static buffer becomes the returned value.
- **O8:** none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80136E80` | game state | `FloorRecords::pool` (`Framework::floors`), room 8, growing |
| `D_80136E88` (0x2C) | game state: the record of an actor without one; its bytes survive between calls | `FloorRecords::spare` |
| `D_80135AA0` (three floats) | scratch (C3) | a local; search: the symbol appears only in `func_801027F4` |
| `D_80124420` (default footstep times), `D_8012442C` | `bt_audio`'s (footsteps) | – |
| actor +0x44..0x57, flags | game state | `Actor::rotation` (stage F), `target_pitch`, `target_yaw` |

## 4. Types (ids T…)

- **T1** `Actor` gets `target_pitch: f32` (+0x50) and `target_yaw: f32`
  (+0x54) (L1; `unknown_50` shrinks by eight bytes at its start). The
  collision filter at +0x14 is group 2's field (the casts pass it as it
  is; working name `collision_filter: u32`).
- **T2 `KindFlags { pub first: u32, pub second: u32 }`** (descriptor
  +0x24, +0x3C; T4 of the interface plan) with `has`. **T3** the
  `KindFlag` constants of `animation.md` §4.2.
- **T4 `FadeState`** is declared with the flags (`flags.rs`); see
  presentation.md.
- **T5 `FloorRecord`** (0x2C bytes; `Copy`, `Default`):
  `packed_normal: [i8; 3]` +0x00, `valid: bool` +0x03 (O1: 0 and 1
  stored, tested only), `vertices: [ShortVec3; 3]` +0x04, `height: i16`
  +0x16, `colours: [[u8; 4]; 3]` +0x18, `collision_flags: u32` +0x24,
  `tinted: bool` +0x28 (O1). The three bytes behind `tinted` are padding
  of a pool element that nothing reads (O10: the adapter keeps them).
  Constants: `WHITE` 0x20_0000, `GREY` 0x400_0000, `KEEPS_COLOUR`
  0x420_0000, `NO_PLACEMENT` 0x8000 (collision flags as this unit
  decides on them; `subsystems::collision` owns the word).
- **T6 `FloorRecords { pub pool: Option<FreeListPool<FloorRecord>>, pub
  spare: FloorRecord }`**, `FLOOR_RECORD_ROOM = 8` (R-4.11: the pool
  grows, as the original's free list).
- **`FloorPlacement { position: Vec3, rotation: Vec3, height_above:
  f32 }`**: the result of C35.

Catalogue entries: `FloorRecord` (origin `core2/1EDDC40.c` `local_type`,
`LocalRecord`), `FloorRecords` (`D_80136E80`, `D_80136E88`), `KindFlags`.

## 5. Functions (ids F…)

All fixed unless (p). `W` bounds as in `body.rs`.

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80102FA0` | `KindFlags::has(self, flag: KindFlag) -> bool` | P | C24 |
| F2 | `func_8010486C` | `FloorRecord::set_normal(&mut self, normal: &Vec3)` | P | C38 |
| F3 | `func_801048E4` | `FloorRecord::normal(&self) -> Vec3` | P | C39 |
| F4 | `func_80104958` | `FloorRecord::set_vertices(&mut self, vertices: &[Vec3; 3])`; the up-call `last_hit_vertices` moves to the two callers | P | C39 |
| F5 | `func_801049B4` | `FloorRecord::colour_at(&self, position: &Vec3) -> IntRgb`; helpers `vertex_colours(&self) -> [IntRgb; 3]`, `interpolate(vertices, colours, position) -> IntRgb` (p) | P | C40 |
| F6 | `func_80104350` | `FloorRecords::init(&mut self)` | P | C29 |
| F7 | `func_80104378` | `FloorRecords::free(&mut self)` | P | C29 |
| F8 | `func_801043A0` | – | D (D-20) | C29 |
| F9 | `func_801043D8` | `FloorRecords::of_actor(&self, actor: &Actor) -> Option<&FloorRecord>`, `of_actor_mut` | P | C30 |
| F10 | `func_80104410` | `FloorRecords::of_actor_or_spare(&mut self, actor: &Actor) -> &mut FloorRecord` | P | C31 |
| F11 | `func_80104460` | `acquire_floor(framework: &mut Framework, actor: ActorIndex)` | P | C32 |
| F12 | `func_80104504`, `func_80103938` | `release_floor(framework: &mut Framework, actor: ActorIndex)` | M (the second tests the id and calls the first, which tests it again) | C33 |
| F13 | `func_80104544` | `FloorRecords::has_valid(&self, actor: &Actor) -> bool` | P | C30 |
| F14 | `func_80104580` | `invalidate_floor(framework: &mut Framework, actor: ActorIndex)` | P | C30 |
| F15 | `func_801045AC` | `store_floor_hit<W: ActorWorld + SpatialWorld>(world, actor, normal: &Vec3, hit: &Vec3, collision_flags: u32)` | P | C34 |
| F16 | `func_80104668` | `floor_placement(framework: &Framework, actor, point: &Vec3) -> Option<FloorPlacement>` | P | C35 |
| F17 | `func_8010473C` | `floor_height(framework: &Framework, actor) -> f32` | P | C36 |
| F18 | `func_80104780` | `update_floor_tint(framework: &mut Framework, actor)` | P | C37 |
| F19 | `func_80104D80` | `brightened(colour: IntRgb, amount: i32) -> IntRgb` | P | C41 |
| F20 | `func_80104E24` | `clamped(colour: IntRgb) -> IntRgb` | P | C41 |
| F21 | `func_80105390`, `func_80800450_subaddiefade` | `grey(colour: IntRgb) -> IntRgb` | M (identical bodies in two TUs) | C41 |
| F22 | `func_80104E78` | `probe_floor<W>(world, actor) -> bool` | P | C42 |
| F23 | `func_80104F2C` | `probe_floor_if<W>(world, actor, update_tint: bool, snap_to_floor: bool)` | P | C43 |
| F24 | `func_80105010` | `probe_floor_ahead<W>(world, actor) -> bool` | P | C44 |
| F25 | `func_80105138` | `floor_height_near<W: ActorWorld + CollisionWorld>(world, actor, position: Option<&Vec3>, above: f32, below: f32, height: &mut f32)` | P | C45 |
| F26 | `func_8010518C` | `floor_collision_flags(framework: &Framework, actor) -> u32` | P | C46 |
| F27 | `func_801051C8` | `floor_normal(framework: &Framework, actor) -> Option<Vec3>` | P | C46 |
| F28 | `func_80102EC0` | `do_nothing(_actor: ActorIndex)` | P | C20 |
| F29 | `func_80102EC8` | `in_territory<W: ActorWorld + SpatialWorld>(world, actor, position: &Vec3) -> bool` | P | C21 |
| F30 | `func_80102F74` | `kind_has<W: ActorWorld>(world, actor, flag: KindFlag) -> bool` | P | C23 |
| F31 | `func_80103014` | `sync_marker_rotation<W>(world, actor)` (the bounds of `markers::place`) | P | C27 |
| F32 | `func_80103040` | `update_shadow<W: ShadowWorld>(world, actor)` | P | C28 |
| F33 | `func_80102F14` | `Actor::take_behaviour_latch(&mut self) -> bool` | P | C22 |
| F34 | `func_80102F44` | `Actor::take_presentation_latch(&mut self) -> bool` | P | C22 |
| F35 | `func_80102FDC` | `Actor::set_scale(&mut self, scale: f32)` | P | C25 |
| F36 | `func_80102FE8` | `Actor::set_marker_fixed(&mut self, fixed: bool)` | P | C26 |
| F37 | `func_80103110` | `Actor::set_active(&mut self, active: bool)` | P | C26 |
| F38 | `func_80102780` | `Actor::rotation_angles(&self) -> Vec3` | P | C1 |
| F39 | `func_8010279C` | `Actor::set_rotation(&mut self, rotation: &Vec3)` | P | C2 |
| F40 | `func_801027F4` | `Actor::drawn_rotation(&self) -> Vec3` | P | C3 |
| F41 | `func_801028C4` | `Actor::face_point_damped(&mut self, target: &Vec3, factor: f32, max_step: f32, dead_zone: f32)` | P | C5 |
| F42 | `func_80102924` | `Actor::set_target_yaw(&mut self, yaw: f32)` | P | C6 |
| F43 | `func_80102950` | `Actor::set_target_pitch(&mut self, pitch: f32)` | P | C7 |
| F44 | `func_8010297C` | `Actor::set_target_yaw_randomly(&mut self, rng: &mut Rng, yaw: f32, min_offset: f32, max_offset: f32)` | P | C8 |
| F45 | `func_80102A04` | `Actor::stepped_angle(&self, current: f32, target: f32, max_step: i32) -> f32` | P | C9 |
| F46 | `func_80102B2C` | `Actor::turn_yaw_by(&mut self, max_step: f32)` | P | C10 |
| F47 | `func_80102B6C` | `Actor::turn_pitch_by(&mut self, max_step: f32)` | P | C11 |
| F48 | `func_80102BAC` | `Actor::turn_yaw_damped(&mut self, factor: f32, max_step: f32, dead_zone: f32)` | P | C12 |
| F49 | `func_80102C58` | `Actor::turn_pitch_damped(&mut self, factor: f32, max_step: f32, dead_zone: f32)` | P | C13 |
| F50 | `func_80102CA4` | `Actor::pitch_reached(&self) -> bool` | P | C15 |
| F51 | `func_80102CCC` | `Actor::yaw_reached(&self) -> bool` | P | C15 |
| F52 | `func_80102CF4` | `Actor::facing_target(&self, tolerance: f32) -> bool` | P | C15 |
| F53 | `func_80102D20` | `Actor::facing(&self, tolerance: f32, yaw: f32) -> bool` | P | C15 |
| F54 | `func_80102D4C` | `Actor::pitch_within(&self, tolerance: f32) -> bool` | P | C15 |
| F55 | `func_80102D78` | `yaw_towards(actor: &Actor, target: &Vec3) -> f32` | P | C17 |
| F56 | `func_80102844` | `turn_towards_and_animate<W: AnimationWorld + EngineWorld>(world, actor, max_step: f32, animation: Option<AnimationIndex>, target: &Vec3) -> bool` | P | C4 |
| F57 | `func_80102BF8` | `turn_yaw<W: ActorWorld + EngineWorld>(world, actor, factor: f32, max_step: f32, dead_zone: f32)` | P | C14 |
| F58 | `func_80102D98` | `turn_randomly<W: ActorWorld + EngineWorld>(world, actor, mask: u32, value: u32, chance: f32, min_offset: f32, max_offset: f32) -> bool` | P | C18 |
| F59 | `func_80102E08` | `align_to_floor<W: ActorWorld + SpatialWorld>(world, actor) -> bool` | P | C19 |

59 originals: 58 ported, 1 dropped. Two originals of other units merge
into items of this one: `func_80103938` (model and draw) into F12,
`func_80800450_subaddiefade` (presentation) into F21. Helper (fixed): `floor_tint(colour: IntRgb) -> IntRgb`, the
`brightened(colour, 40)` then `clamped` that C34, C37 and C44 repeat.

The three parameters of the damped turns are named after
`turn_towards_damped`: `factor`, `max_step`, `dead_zone` (the interface
plan left the names to the owner); `turn_yaw` scales the last two by the
frame's step.

Stage F's bridge: F6, F7 replace `init_floors`, `free_floors`; F12
replaces `release_floor` and `release_floor_record`; F18
`update_floor_tint`; F30 `kind_has`; F31 `sync_marker`; F32
`update_shadow`. `bt_audio`'s `FootstepEnvironment` is served by
`has_passed` (animation), F26, the actor's position and
`sounds_are_positional` (Q-g1-11).

## 6. The cut

- `rotation.rs`: F38 to F59 (the methods in one `impl Actor` block, the
  four world functions below it).
- `flags.rs` (existing): the views of `animation.md` §4.2. `kind.rs`
  (existing): T2, T3, F1, F30. `body.rs` (new, small): F28, F29, F31 to
  F37 (the single-bit setters, the territory test, the marker sync, the
  shadow request).
- `floor.rs`: T5, T6, F2 to F27 and `floor_tint`.
- Long functions: `func_801049B4` (87 lines) → `colour_at` with its two
  helpers; the entry point handles the `WHITE` flag, the equal colours
  and the `GREY` flag, `interpolate` holds the geometry.
- Repeated blocks: the cast's set-up of C42 and C43 (copy the position
  twice, lower one, raise the other) → a private `fn cast_below<W>(world,
  actor, above: f32, below: f32) -> Option<(Vec3, Vec3, FloorHit)>` (p;
  O7: no store lies inside it); the tint from a floor colour →
  `floor_tint`.

## 7. Idioms

- **C9's nested conditional** is a clamp of the difference to
  `±max_step`, with the comparisons as the original writes them (`<`,
  `>`: a difference equal to the step takes the step either way).
- **C15's five functions** are one comparison with different operands;
  they stay five entry points over `is_angle_within` (they differ in the
  operands, not in a constant alone).
- **C21:** "no territory" answers `true` without asking the zones.
- **C28's condition** in the problem's terms: an actor with a blob
  shadow asks for it when it was drawn in this frame, or when its shadow
  (the linked actor) was drawn or is not on a floor.
- **C37's loop** is three components; the tint is `Rgb8`, the sum is
  computed in `i32`.
- **F10** resets three fields of the spare, not the whole record.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| +0x44 / +0x48 / +0x4C | pitch, yaw, roll (`rotation.x/y/z`) |
| +0x50, +0x54 | target pitch, target yaw |
| `func_80102A04`'s snap | the turn snaps (behaviour bit 4, `snaps_turn`) |
| floor-info record | floor record (N29); `valid`, `tinted` |
| `D_80136E88` | the spare record |
| collision flags 0x200000, 0x4000000, 0x8000 | `WHITE`, `GREY`, `NO_PLACEMENT` |
| `func_80102EC8` | in territory (N20) |
| `func_80102F14`, `func_80102F44` | take the kind's latch (Q-g1-7) |
| `func_80104E78` family | probe the floor (the interface plan's word) |

## 9. For the specification and the adapter

- **State:** the actor (+0x04, +0x14, +0x38, +0x40, +0x44 to +0x57,
  +0x64, +0x70 to +0x7F, +0x8E, +0x94, +0x98), the marker (+0x12 for
  C18), `D_80136E80` with its records, `D_80136E88`, the descriptor's
  flag words and +0x1C, the rng, the frame counter and the frame time.
- **Values:** O1 fields `valid`, `tinted`: the original's byte values 0
  and 1 only (every writer stores a constant); collision flags with each
  of the three constants and with `KEEPS_COLOUR`; the fade and flag
  words with random other bits (the setters keep them).
- **Stopping inputs:** §2.1.
- **Thresholds:** C9 (±50, ±max_step, equality), C8 (offset 0.0), C41
  (-1, 0, 255, 256), C40 (denominator 0.0; equal colours), C15
  (difference equal to the tolerance), C21 (callee -1 and 0).
- **Stubs:** `floor_below` (returns a hit object with the flags at +8,
  or NULL; writes the far point and the normal), `func_800AAD28`,
  `func_800AAAE0` (out-parameters), `zone_volume_at`,
  `floor_height_between`, the kind's getter, `markers::place`'s callees,
  `shadow::place_shadow` (until presentation is ported: a stub).
- **Adapter derives:** the pool's chain; C46's (0, 1, 0); C3's static
  buffer is not compared.
- **Unit tests only:** the panics of C30, C36, C37; C32's kept bytes of
  a recycled slot.

## 10. Considered and rejected

- **`Option<FloorRecord>` inline in the actor:** the pool's slot order
  and the handle in the actor are compared (decision A5).
- **Building a `FloorRecord` and assigning it (C34, C44):** stores
  before stops (§2.1); and C32 shows that a record keeps old bytes.
- **`valid` and `tinted` as one enum:** two bytes with independent
  writers (C44 sets both, C30 clears one).
- **One `turn(axis, mode)` function for F46 to F49 and F57:** each
  original keeps its entry point; they differ in field and callee.
- **`FloorRecord::colour_at` returning `Rgb8`:** the callers brighten and
  clamp the integers first.
- **An out-parameter for C35:** O6 holds, no stop between the stores.

## 11. Open questions

The group's list is in `animation.md` §11. This unit's: Q-g1-5 (the bit
names it decides on), Q-g1-7 (the latch bits), Q-g1-11 (the footsteps'
`ActorRef`), and, against the interface plan, the name of +0x14
(group 2's: the casts' filter).

## 12. Checks

- [x] Every function read in full; 59 in §5.
- [x] Contract complete; stops and wraps filled.
- [x] Thresholds with specials.
- [x] No pointer into a table in this unit (the descriptor is stage F's
      `KindRef`).
- [x] O1 (`valid`, `tinted`, the `bool` parameters), O4 (`Option` of the
      record id), O5 (none narrowed here).
- [x] `&mut` outputs: C45 only (O6, D7); stop-point exceptions have their
      inputs.
- [x] No duplicate type: grepped for `FloorTint` (`bt_render`'s is the
      player's, another type), `IntRgb`, `Rgb8`, `ShortVec3`,
      `YawAndTilt`, `FreeListPool`.
- [x] Long function cut; repeated blocks have helpers; no signature over
      seven parameters.
- [x] No placeholder names. No data values, no bodies, no quoted C.
- [x] Compiled in `workers/p4a/g1` (`body.rs`; the `Actor` methods as
      the trait `ActorBody`).
- [ ] Not checked: the callers' argument values beyond the counts; the
      stop behaviour of `yaw_and_tilt_of_vector` beyond its
      documentation (no `# Panics`).
