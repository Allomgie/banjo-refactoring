# Plan: bt_game_core::subsystems::combat::freeze, the chunk ice (from overlays/ch/newfreezy.c, decomp dd255b2)

Group-wide questions: `combat.md` §11. Progress note: top of `combat.md`.
The service functions and the ice block are U3 (`freeze_block.md`);
this unit uses them by their U3 ids (U3-F3, U3-F12 …).

## 1. Summary

The chunk ice (actor 0x2FF) is the freeze's first choice: the frozen
actor answers message `ICE_CHUNKS` (0x38) with a list of rows (bone,
scale factor, one of three ice models, a parent bone or a placement
code) and their count; an actor that answers nothing gets the ice block
instead. The ice takes the frozen actor's current pose (and, if it
answers `LOOK_ANGLES`, turns two joints of the pose by its look angles),
makes one piece per bone in data block 0 (0x60 bytes each), measures each
bone's size and position from the bone matrices, picks the bone nearest
the hit point as the seed and spreads a growth front along the skeleton
from it; the pieces the rows name grow in when the front reaches them.
Every frame it deflects what comes near, sparkles on one piece, and when
the thaw time is over, the frozen actor is released, or a shot passes
the hit on, the pieces fly off with random speed and spin, bounce on the
map and settle; five seconds later, or when no piece is left in play, it
fades out and is deleted. Shape: a core kind in stage F's form; its
local block and data block 0 are typed states (R-block); the set-up is a
chain of free functions over the ice and the skeleton; the per-frame
update is split by the piece's state.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chnewfreezy_entrypoint_1` (the getter; `ge/markersDll`'s table) | – | – | none | the descriptor's address | none | – | K2 | – |
| C2 | `func_80800000_chnewfreezy` (descriptor: first update +0x34) | as U3-C1 | U3-F12 [D: the first register is the ice] | none | – | none | – | – | – |
| C3 | `func_80800020_chnewfreezy` [K&R: the parameter is the actor, read as its first word] (descriptor: on remove +0x28) | r/w the marker's `bone_matrices` (+0x10) | `BoneMatrixList::free` when there is one | none | – | none | – | – | – |
| C4 | `func_80800068_chnewfreezy` | – | – | – | – | – | – | – | merged into U3-F3 (copy) |
| C5 | `func_808000AC_chnewfreezy` (C7, C17) | – | U3-F13 [D: first register]; `set_collidable(ice, false)` | none | – | none | – | – | – |
| C6 | `func_808000D4_chnewfreezy` (C7, C17) | r/w lifecycle bit 20 (`shattered`), `target_yaw`; the pieces: state, velocity, spin, scale | 4a g3 `PlayerSense::position`; per piece not `UNUSED`: `yaw_between_points(piece, player)`, `next_float_in(−20, 20)`, `next_float_in(−65, 65)`, `next_float_in(800, 1000)`, `set_direction`, three `next_float_in(−25, 25)`; then U3-F15 (8 pieces) | none | – | none | – | – | the two unused locals |
| C7 | `func_808002C0_chnewfreezy` (descriptor: update +0x0C) | r/w the local block's front, `target_pitch`, `target_yaw`, `timer`, the pieces; r ids bits 8..0, behaviour bits 15..7, lifecycle bit 20, the frozen actor's presentation bit 2 | `start_fade_out_and_delete` (when shattered for 5 s; when no piece is left); the link; U3-F3, C5, C6; `deflect_around` (U6) with `radius × 0.75`; `step_timer`; `next_int_in(0, count × 5)`; per piece by state (C7a to C7c); `frame_time` | none | – | none | – | – | – |
| C7a | (C7, state `GROWN`) | r piece position, scale | only for the piece the draw picked: `View::position`, `pitch_and_yaw_between_points`, **two draws `next_float_in(0, 160)` both added to the yaw** (G10), `set_direction_from_angles(scale × 25)`, `add_assign`, `spawn_twinkle(0x9E5)` | none | – | none | – | – | – |
| C7b | (C7, state `GROWING`) | r front, `grow_start`, `grow_end`, `full_scale`, position, origin; w `progress`, state, scale, draw position | `remap_clamped(front, start, end, 0, 1)`, `subtract`, `scale_assign`, `add` | none (a zero span divides to an infinity or a NaN, no stop) | – | none | – | – | – |
| C7c | (C7, state `FLYING`) | r/w velocity, draw position, rotation, spin, state | `frame_time`; `scale_into`; the step added twice into the swept end; 4b `map_segment_hit(old, new, normal, 0x20020)`; on a hit: `length`, `distance`, `reflect`, `set_length(speed × 0.35)`, `scale_assign(spin, 0.35)`, below 250 `SETTLED`; else damping 0.95 (x, z), −50 on y per frame, spin 0.99 | none | – | none | – | – | – |
| C8 | `func_80800824_chnewfreezy` (C13, itself) | r the skeleton's joint parents; r/w the pieces' `grow_start`, `grow_end`, origin | `distance`; recursion | none (depth: the bone count) | – | none | `seed` a joint index | – | the empty tests |
| C9 | `func_80800974_chnewfreezy` (C16) | w the pieces' rotation | `BoneMatrixList::build_from_pose`, `find_bone_matrix`, `joint_bone_id`; `MatrixStack` set, `rotate_yaw_pitch_roll`, get; `euler_angles_degrees` | none | – | none | – | – | – |
| C10 | `func_80800AA4_chnewfreezy` (C16) | w the pieces' `full_scale` | `build_from_pose_scaled`, `find_bone_matrix`, `transform_point_row_vector` of the data's probe vector, `sqrt` | none | – | none | – | – | – |
| C11 | `func_80800BFC_chnewfreezy` (C16) | w the pieces' position, scale (0), origin | `update_from_pose`, `bone_position`, `scale_assign(size)`, `rotate_xyz`, `add_assign` | none | a bone without a position keeps the zeroed one | none | – | – | – |
| C12 | `func_80800D28_chnewfreezy` (C16) | r hit point, positions; w `grow_end` (all −1, the seed 100), the seed's `grow_start` (0) | `distance`; C8 when a seed exists | none | – | none | – | – | the farthest distance (computed, unread) |
| C13 | `func_80800E74_chnewfreezy` (C16) | r the rows; w per piece state, `grow_end` (−1 → 100), `full_scale`, model, parent, rotation, position | `joint_bone_id`; `pitch_and_yaw_between_points`; `add_assign_direction` for the codes −2 to −5 | none | – | none | rows from the reply; a model outside 0..2 is read by C15 (G13) | – | – |
| C14 | `func_808011A8_chnewfreezy` (C16, with look angles) | r/w the current pose's rotations of joints 0x12 and 1 | `bone_matrix_variant` (the current pose); `rotation`, `from_euler_degrees_yxz`, `multiply`, `set_rotation` (twice) | none | – | none | – | – | the initial quaternion (overwritten before it is read) |
| C15 | `func_808016B4_chnewfreezy` (descriptor: draw +0x14) | r centre, radius, pieces, alpha | `sphere_is_visible`; three model assets 0x74C, 0x74D, 0x74E; per piece not `UNUSED`: `alpha`, `set_env_alpha` (below 255), `set_render_mode(2)`, `draw(draw position, rotation, scale, model)` | none | – | none | model 0 to 2 (G13) | – | – |
| C16 | `chnewfreezy_entrypoint_0` (U3-F7) | r the frozen actor; w the new ice: local block, rotation, `target_pitch`, ids bits 8..0, data block 0, marker `bone_matrices`, behaviour bits 15..7, `scale` | `actor_of_marker`; `send_message(ICE_CHUNKS)`; `replies.pointer()`; `spawn_at_actor(0x2FF, frozen)`; `model_centre`; `model_of`, the skeleton section; `bone_count`; `resize_local_data(0, count × 0x60)`; `BoneMatrixList::new` (when none); `set_bone_matrix_variant(current_pose(of_actor(frozen)))`; `send_message(LOOK_ANGLES)`, `replies.vector`; C14; C9, C10, C11, C12, C13; C18; `markers::radius`; U3-F14 | **the radius's conversion to a whole number** (O9 input: a piece 3.0e9 away; a NaN or an infinity); before its store | the reply's count | **the count keeps nine bits**; **the radius keeps nine bits** (a radius of 512 or more wraps) | the frozen marker's actor; the point in whole units | – | – |
| C17 | `func_808017FC_chnewfreezy` (descriptor: message hook +0x40) | r `target_pitch` | `TOUCHED`: only above 0.75 (the age): U3-F3, U3-F16, C6, C5. `STRUCK`: U3-F17. `SHOT`: U3-F3, U3-F18, C6, C5. `ACTIVATED`: `validate`, else `mark_for_deletion` | none | 1 for the four, 0 else | none | as U3-C6 | – | – |
| C18 | `func_808012F8_chnewfreezy` (C16) | r centre, pieces | `distance` | none | – | none | – | – | – |

**Exceptions.** O6: C11's bone position is an output of bt_render's
`bone_position` (`Option<Vec3>`): `None` keeps the piece's position as
it was, as the original writes nothing. O7: C16's stores in the
original's order (the radius before the scale that reads it).

**[D] forms.** C2 and C5 call U3's service functions without an
argument: the first register is the ice actor (assembly); C3's K&R
parameter is read as the actor's marker.

**G rows.**

- **G10.** C7a jitters the sparkle's direction twice in the yaw and never
  in the pitch (the loop does not index). Reproduced.
- **G11.** C16 does not test the spawn: no actor (`spawn_at_actor` gives
  none) and the original writes through null. Panic "freeze: no chunk
  ice was spawned" (DEVIATIONS row; glitch candidate: a full actor array
  while an actor freezes).
- **G12.** C16 with a frozen actor without an animation controller or
  without a skeleton section: the original reads through null. Panic
  "freeze: chunk ice for an actor without a pose" (DEVIATIONS row; the
  known repliers of `ICE_CHUNKS` all have both: not reachable from them).
- **G13.** C15 indexes its three models by the row's model byte: a value
  outside 0..2 reads past the original's local array. Panic "freeze: a
  piece's model outside the three" (O5, data-driven: the rows are ROM
  content of the repliers; DEVIATIONS row).
- U3's G8 holds here: the chunk ice also passes the block's kind test,
  its `target_pitch` (C17's gate) starts at the size ratio.

## 3. State (ids T)

No variable. Initialised data (ROM content, `FreezeData::chunk_ice`):
the probe vector of C10 and the third look angle of C14 (the initial
quaternion is overwritten before it is read: not content, O10). The
descriptor's data is the registry's. Per actor: the local block
(`ChunkIceLocal`), data block 0 (`IcePieces`), data block 1 (U3's
`IceLink`), the actor fields of §8; the marker's `bone_matrices`.

## 4. Types (ids T)

```rust
/// T15 [fixed]. The chunk ice's local block (0x20 bytes, R-block).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChunkIceLocal {
    /// Words 0 to 2: the hit point (whole units as floats).
    pub hit_point: Vec3,
    /// Word 3: the growth front's distance from the seed.
    pub front: f32,
    /// Words 4 to 6: the frozen actor's model centre (the draw's sphere).
    pub centre: Vec3,
    /// Word 7: the frozen actor's scale.
    pub size: f32,
}
impl KindState for ChunkIceLocal {}

/// T16 [fixed]. `FreezeData::chunk_ice`: the two values of the overlay's data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChunkIceData {
    pub probe: Vec3,
    pub look_roll: f32,
}

/// T17 [fixed, O2 second form: the reader compares with 1 to 5].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PieceState(pub i8);
impl PieceState {
    pub const GROWING: PieceState = PieceState(1);
    pub const GROWN: PieceState = PieceState(2);
    pub const UNUSED: PieceState = PieceState(3);
    pub const FLYING: PieceState = PieceState(4);
    pub const SETTLED: PieceState = PieceState(5);
}

/// T18 [fixed]. One bone's piece, 0x60 bytes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IcePiece {
    pub position: Vec3,       // +0x00
    pub rotation: Vec3,       // +0x0C
    pub velocity: Vec3,       // +0x18
    pub origin: Vec3,         // +0x24, where the piece grows from
    pub spin: Vec3,           // +0x30
    pub draw_position: Vec3,  // +0x3C
    pub full_scale: f32,      // +0x48
    pub scale: f32,           // +0x4C
    pub progress: f32,        // +0x50
    pub grow_start: f32,      // +0x54
    /// +0x58: −1 until the front's spread reaches the piece.
    pub grow_end: f32,
    pub state: PieceState,    // +0x5C
    /// +0x5D: which of the three ice models.
    pub model: i8,
    /// +0x5E: the parent bone, or a placement code −2 to −5.
    pub parent: i8,
}

/// T19 [fixed]. Data block 0: one piece per bone (R-block).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IcePieces(pub Vec<IcePiece>);
impl KindState for IcePieces {}

/// T20 [fixed: Q-4dL9-14, answers Q-5b1-8]. A row of the lists the
/// repliers of `ICE_CHUNKS` hold (12 bytes, ROM content).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IceChunkRow {
    pub bone: i32,       // +0x00
    pub scale: f32,      // +0x04
    pub model: i8,       // +0x08
    pub parent: i8,      // +0x09
}
/// T20. A list of rows (the content's tables hold them: 5b-1's `WalkerData`, …).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IceChunks { pub rows: Vec<IceChunkRow> }
/// T20. The reply: which list (numbered by `bt_game`'s loader) and the count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IceChunksRef { pub list: usize, pub count: i32 }

/// R-up (Q-4dL9-14): the lists are the content's; `bt_game` resolves them.
pub trait IceChunksWorld {
    fn ice_chunks(&self, list: IceChunksRef) -> &IceChunks;
}

pub const CHUNK_ICE: ActorId = ActorId(0x2FF);
/// C15's three models (asset ids of the code).
pub const ICE_MODELS: [i32; 3] = [0x74C, 0x74D, 0x74E];
```

The pad byte +0x5F is not a field (O10). Catalogue: `ChunkIceLocal`,
`ChunkIceData`, `PieceState`, `IcePiece`, `IcePieces`, `IceChunkRow`,
`IceChunks`, `IceChunksRef`, `IceChunksWorld`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F19 | `chnewfreezy_entrypoint_1` + `D_80801978` | `chunks_info<W: FreezeEnv>() -> ActorInfo<W>`, `chunks_entry<W>()` | ported (K2) | C1 | fixed |
| F20 | `func_80800000_chnewfreezy` | the descriptor's first update names U3-F12 | merged (duplicate wrapper) [D] | C2 | fixed |
| F21 | `func_80800020_chnewfreezy` | `fn chunks_on_remove<W>(world, ice)` | ported | C3 | fixed |
| F22 | `func_80800068_chnewfreezy` | U3-F3 | merged (copy) | C4 | fixed |
| F23 | `func_808000AC_chnewfreezy` | `fn release_and_seal<W>(world, ice)` | ported [D] | C5 | fixed |
| F24 | `func_808000D4_chnewfreezy` | `fn shatter_pieces<W>(world, ice)` | ported | C6 | fixed |
| F25 | `func_808002C0_chnewfreezy` | `fn chunks_update<W>(world, ice)`; helpers `sparkle_piece`, `grow_piece`, `fly_piece` (C7a to C7c) | ported, split (a long function: one helper per piece state) | C7 | fixed |
| F26 | `func_80800824_chnewfreezy` | `fn spread_growth(pieces: &mut [IcePiece], skeleton: &Skeleton, count: usize, seed: usize)` | ported (recursive, as the original: the visit order decides each piece's start) | C8 | fixed |
| F27 | `func_80800974_chnewfreezy` | `fn pose_rotations<W>(world, ice, skeleton)` | ported | C9 | fixed |
| F28 | `func_80800AA4_chnewfreezy` | `fn measure_pieces<W>(world, ice, skeleton)` | ported | C10 | fixed |
| F29 | `func_80800BFC_chnewfreezy` | `fn place_pieces<W>(world, ice, skeleton)` | ported | C11 | fixed |
| F30 | `func_80800D28_chnewfreezy` | `fn seed_growth<W>(world, ice, skeleton)` | ported | C12 | fixed |
| F31 | `func_80800E74_chnewfreezy` | `fn apply_rows<W>(world, ice, skeleton, rows: &[IceChunkRow])` | ported | C13 | fixed |
| F32 | `func_808011A8_chnewfreezy` | `fn turn_look_joints<W>(world, yaw: f32, pitch: f32)` | ported | C14 | fixed |
| F33 | `func_808012F8_chnewfreezy` | `fn reach(local: &ChunkIceLocal, pieces: &[IcePiece], count: usize) -> f32` | ported | C18 | fixed |
| F34 | `chnewfreezy_entrypoint_0` | `spawn_chunk_ice<W: FreezeEnv>(world, frozen: MarkerId, point: IntVec3) -> Option<ActorIndex>` | ported | C16 | fixed |
| F35 | `func_808016B4_chnewfreezy` | `fn chunks_draw<W>(world, ice, list: &mut DisplayList)` | ported | C15 | fixed |
| F36 | `func_808017FC_chnewfreezy` | `fn chunks_on_message<W>(world, ice, message, argument: i32) -> i32` | ported | C17 | fixed |

Counts: 18 originals; 16 items (plus three private helpers of F25);
merged 2 (F20 into U3-F12, F22 into U3-F3); split 1 (F25); deferred 0;
dropped 0.

```rust
/// F34. Puts chunk ice on a frozen actor whose kind lists ice chunks; `None` when it lists none.
#[doc(alias = "chnewfreezy_entrypoint_0")]
pub fn spawn_chunk_ice<W: FreezeEnv + IceChunksWorld>(world: &mut W, frozen: MarkerId, point: IntVec3) -> Option<ActorIndex>;
```

`FreezeEnv` gains `IceChunksWorld` and bt_render's animation and model
services (4a g1's way, §5.2 of its animation plan).

## 6. The cut

`freeze/chunks.rs`: F19 to F25, F34 to F36 (the kind and its hooks).
`freeze/chunks_build.rs`: F26 to F33 (the set-up from the skeleton).
F25 is about 90 lines of C; split into the loop and one helper per
state (the sparkle, the growth, the flight), each a few calls, the loop
keeps the remaining count and the front's step.

## 7. Idioms

- The loops run to the ids field's count (bits 8..0), as the original;
  the pieces' `Vec` has that length (C16 sizes the block from the same
  field), an index past it panics like the original's read past the
  block.
- C6's three draws for the velocity: the order of the calls as the
  assembly has them (the length's draw is an argument of the call; the
  porter takes the order from the assembly).
- F26 keeps the recursion; the depth is the bone count.
- The pose: C16 sets bt_render's current pose to the frozen actor's
  (`set_bone_matrix_variant`); C9 to C11 and C14 read it; the port keeps
  the global step as bt_render has it.

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N26 | the decomp's "chunk", "part", "fragment", "slot" (0x60 bytes) | `IcePiece` (one per bone) |
| N27 | `actorData[0..2]`, `[3]`, `[4..6]`, `[7]` | `hit_point`, `front`, `centre`, `size` |
| N28 | piece states 1 to 5 | `GROWING`, `GROWN`, `UNUSED`, `FLYING`, `SETTLED` |
| N29 | `unk50`, `unk54` in the chunk ice | `target_pitch` used as the **age**, `target_yaw` as the **time since the shatter** (5-0 §4.1) |
| N30 | lifecycle bit 20 (`unk64_20`) | **shattered** (Q-4dL9-13) |
| N31 | ids bits 8..0 | the **piece count** (Q-4dL9-13) |
| N32 | behaviour bits 15..7 (4a g3's `instance_number`) | the **reach** in whole units (Q-4dL9-13) |
| N33 | messages 0x38, 0x94 | 5b-1's `ICE_CHUNKS`, `LOOK_ANGLES` |
| N34 | `FreezyConfig241` | `IceChunkRow` (5b-1 names the lists `IceChunks`) |

## 9. For the specification and the adapter

- **State:** the ice and the frozen actor; the ice's local block (8
  words), data block 0 (`count × 0x60` bytes), data block 1 (the link);
  the frozen marker's `bone_matrices`; bt_render's current pose and the
  matrix stack; the overlay's data as `[[rom]]` (`chnewfreezy`); the
  replier's row list behind the reply's pointer.
- **Raw values:** piece states 0 to 6 (0 and 6 fall through every arm);
  `parent` −6 to the bone count; `model` 0 to 2 (3 as the G13 case);
  `grow_end` −1 and others; the count 0, 1, 511.
- **Thresholds:** age exactly 0.75; the shatter time exactly 5; speed
  exactly 250; `progress` exactly 1; the swept distance equal to twice
  the step.
- **O9 input:** C16 with a piece position of 3.0e9 (the reach's
  conversion stops after the pieces are written).
- **Random draws:** the update draws several numbers per call (a piece
  index, the sparkle's chance, the scatter's velocities), so a stub's
  one value per case would make them all equal: the rng runs for real
  (`allow` of bt_core's `func_800DC0C0`, `func_800DC128`,
  `func_800DC178`) with its four seed words as `[[state]]` (the form of
  `bt_core/math/rng.toml`).
- **Stubs:** the map's segment test (`random_bool`, with `{ out =
  "f32[3]" }` for the normal and `{ inout = "f32[3]" }` for the moved end
  point), bt_render's `bone_position` (`random_bool` and an out vector:
  some or none), `find_bone_matrix` (`returns = "ptr"`, `object =
  "f32[16]"`), `send_message` (logged), the reply registers
  (`func_80101080` returns a `ptr` with `object = { type =
  "IceChunkRow*", nullable = true }`, the list of the replier;
  `func_80101038` with `{ out = "f32[3]" }`), `spawn_at_actor`
  (`object = { type = "Actor*", nullable = true }`), `model_centre`
  (out vector), `markers::radius` (`random`), the twinkle, the draw
  calls (logged with the `display_list` cursor), `start_fade_out_and_
  delete`, `sphere_is_visible` (`random_bool`).
- **Objects and layouts:** the ice and the frozen actor as `Actor*`
  objects; the local block as a `ChunkIceLocal` layout (8 floats); data
  block 0 as an object of `count` `IcePiece` layouts (0x60 bytes each,
  the pad byte random); the skeleton's joint list as a layout of 0x10
  bytes per joint (the parent at +0x0E) for F26.
- **Callbacks:** the descriptor (K2: the address of the build's data);
  F35 is a function of the spec with a `display_list` input.
- **G cases:** G11, G12, G13 as `harness::undefined`; G10 an ordinary
  case.

## 10. Considered and rejected

- **The pieces as raw 0x60-byte slots:** R-block's typed state.
- **Two arrays (the mapping's open question: a 0x18-byte step in the
  update):** the update's record type in the decomp spans the whole 0x60
  bytes; one array (the C's strides are all 0x60).
- **An iterative spread:** the order in which the recursion reaches a
  piece decides its start; the recursion stays.
- **The reach as `f32` field:** it is stored in nine bits of the flag
  word, and read back from there by the scale, the deflect and the draw;
  the port reads the field (the wrap is behaviour).
- **A breadth-first spread over a parent array (the asm review's
  porting note):** a different visit order gives pieces other start
  distances; the recursion's order is behaviour (F26).
- **The freeze config as a method of the kind returning a slice (the
  rust note):** the repliers are content kinds; the reply names a list
  the core resolves through `IceChunksWorld` (Q-4dL9-14).

The mapping's entry of `ch/newfreezy.c` (read in full 2026-11-17),
answered: the 0x18-byte step against 0x60-byte records — rejected above
(one array of 0x60-byte pieces: in the assembly the update's loop
pointer steps by 0x60, and 0x18 is the offset of the piece's velocity,
checked 2026-11-17); the piece states — T17 (the asm review's "2 attached,
sparkling" is `GROWN`, which sparkles; "1 following" is `GROWING`;
"5 settled" is `SETTLED`); the quaternion helpers `func_800D93A0` and
`func_800D9470` of `func_808011A8` — bt_core's committed
`quaternion::from_euler_degrees_yxz` and `quaternion::multiply`, as C14
says (they run for real in the spec, `allow`); the three asm-only
functions — F25, F26, F27, ported from the assembly as the review says.

## 11. Open questions

In `combat.md` §11: Q-4dL9-13 (the actor fields), Q-4dL9-14 (the
`ICE_CHUNKS` reply and its rows).

## 12. Checks

- [x] The C of the 18 functions read in full; each once in §5.
- [x] Stop points: the reach's conversion (assembly: the unsigned
  conversion's sequence, the console stops on its first conversion for
  2^31 or more, a NaN or an infinity).
- [x] Wraps: the count and the reach in nine bits.
- [x] Thresholds with specials.
- [x] No table pointers: the rows through `IceChunksRef` (O14).
- [x] Closed sets: O2 `PieceState`.
- [x] No duplicate type (grep `IceChunks`, `IcePiece`, `PieceState`).
- [x] One representation (the count in the ids field; the `Vec` follows).
- [x] Long function split (F25).
- [x] Repeated blocks: the copy of U3-F3 merged.
- [x] Names.
- [x] No initialised data.
- [x] No body or quoted C.
- [x] Ids, rejected forms.
- [x] Questions.
- [x] Declarations compiled: `workers/p4d/l9/src/subsystems/combat/freeze/{chunks,chunks_build}.rs` (`cargo check` clean, no warnings, against stand-ins in `standins.rs`).
- Not checked: the rows' model values in the repliers' lists (G13's
  reachability; a count script over the content's tables); the draw
  order of C6 (porter, assembly); `func_800D674C`'s name (bt_assets'
  alias on that address names a different function: the porter checks
  which function C15 calls).
