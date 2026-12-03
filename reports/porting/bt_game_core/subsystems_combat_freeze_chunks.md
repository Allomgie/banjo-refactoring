# Findings report: `bt_game_core::subsystems::combat::freeze::{chunks, chunks_build}` (wave 4d, unit `l9/freeze_chunks`)

Port of the chunk ice of `overlays/ch/newfreezy.c` (actor 0x2FF, the freeze's first choice): 15 of the TU's 18
functions are ported here (the other three, `func_80800000_chnewfreezy`, `func_80800068_chnewfreezy` and
`chnewfreezy_entrypoint_1`'s duplicate wrapper, are the freeze block's: merged). Plan:
`plans/4d/l9/freeze_chunks.md`. Files: `crates/bt-game-core/src/subsystems/combat/freeze/chunks.rs` (the kind, the
update, the draw, the spawn, the message hook, the types and the `ChunkIceEnv` trait; 4 unit tests) and
`chunks_build.rs` (the set-up chain F26 to F33). Specifications:
`verification/specs/bt_game_core/subsystems/combat_freeze_chunks.toml` (15 entries) and
`combat_freeze_chunks_descriptor.toml` (the kind's descriptor). Adapter and test:
`port_tests/src/subsystems_combat_freeze_chunks.rs`, `port_tests/tests/subsystems_combat_freeze_chunks.rs`.

## Functions (16 oracle entries for 18 originals)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `chnewfreezy_entrypoint_1` + `D_80801978_chnewfreezy` | `chunks_info`, `chunks_entry` (the descriptor spec) | 20 | 0 | 0 |
| `func_80800000_chnewfreezy` | the descriptor's first update: the freeze block's `start_thaw_timer` (alias added) | (descriptor) | 0 | 0 |
| `func_80800020_chnewfreezy` | `chunks_on_remove` | 400 | 0 | 0 |
| `func_80800068_chnewfreezy` | the freeze block's `restore_target_classes` | (block's spec) | – | – |
| `func_808000AC_chnewfreezy` | `release_and_seal` | 400 | 0 | 0 |
| `func_808000D4_chnewfreezy` | `shatter_pieces` | 400 | 0 | 0 |
| `func_808002C0_chnewfreezy` | `chunks_update` (+ `sparkle_piece`, `grow_piece`, `fly_piece`) | 400 | 0 | 0 |
| `func_80800824_chnewfreezy` | `spread_growth` | 400 | 0 | 0 |
| `func_80800974_chnewfreezy` | `pose_rotations` | 400 | 0 | 0 |
| `func_80800AA4_chnewfreezy` | `measure_pieces` | 400 | 0 | 0 |
| `func_80800BFC_chnewfreezy` | `place_pieces` | 400 | 0 | 0 |
| `func_80800D28_chnewfreezy` | `seed_growth` | 400 | 0 | 0 |
| `func_80800E74_chnewfreezy` | `apply_rows` | 400 | 0 | 0 |
| `func_808011A8_chnewfreezy` | `turn_look_joints` | 400 | 0 | 0 |
| `func_808012F8_chnewfreezy` | `reach` | 400 | 0 | 0 |
| `chnewfreezy_entrypoint_0` | `spawn_chunk_ice` | 400 | 0 | 0 |
| `func_808016B4_chnewfreezy` | `chunks_draw` | 400 | 0 | 0 |
| `func_808017FC_chnewfreezy` | `chunks_on_message` | 400 | 0 | 0 |

Every item carries its `#[doc(alias)]`. The oracle test runs the 16 entries (final run w6-o0010: 16 entry
lines, 0 mismatches). What runs for real on both sides: the heap's handle table (`func_80100094`,
`func_8001B798`), the actor link and the freeze block's services (`su/freezy.c`, `subaddielink`, the link's
search `subaddiefind_entrypoint_8`), the vector functions, the angle, trigonometric and vector maths, the
skeleton's bone ids, the quaternion helpers; what is a stub: the random draws, the bone matrix list's
builders, the pose, the matrix stack, the draws, the map's segment test, the messages' replies, the spawn, the
sounds, particles and flash. The call log of the stubs is part of the comparison, so the order and the
number of the draws, matrices and sends are verified. The ice's two data blocks (handles 3 and 4) are heap
blocks behind the resident handle table the test places (twelve entries, one block object each); the ice is
element 0 of the actor vector as well (a copy of its bytes), because the original finds the ice by its marker
in the shot's path.

## Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §5 bounds `W: FreezeEnv (+ IceChunksWorld)` on F19 to F36 | The items are generic over a new narrow trait `ChunkIceEnv: FreezeEnv + IceChunksWorld` with 36 methods, one per original callee that the oracle replaces by a stub (random int draw, view and player positions, deflect, twinkle, map segment, marker radius, spawn, replies, skeleton, bone matrix lists, matrix stack, pose, draws, model centre, frame time, ice blocks). | No service of main offers these; a missing service method gets its own narrow trait (brief). | `chunks.rs` |
| §5 `frame_time`, `model_centre` (C7c, C16) | `ChunkIceEnv::frame_delta` and `frozen_model_centre`. | Neither exists on main under a usable name. | compile |
| C11 / O6 `bone_position -> Option<Vec3>` | `bone_position(piece, list, skeleton, bone, &mut Vec3)` writes into the piece's own position and leaves it when the joint has none. The call and `draw_model` take the piece's index. | The original hands a pointer into the piece to the stubbed callee; the oracle logs the pointer as object plus offset, so the adapter must name the piece. Same semantics as O6. | oracle run 2 (the out pointer must point into the piece) |
| §4 `Combat` derives | `Eq` removed from `Combat`. | `ChunkIceData` holds floats (ROM content). | compile |
| §4 `FreezeData` with `chunk_ice` | `FreezeScripts` (the block unit's name) gets the field `pub chunk_ice: ChunkIceData`, `Clone, Debug, Default, PartialEq`. | The block unit named the type `FreezeScripts`. | `freeze.rs` |
| §6 the messages | `Message::ICE_CHUNKS` (0x38) and `Message::LOOK_ANGLES` (0x94) added to `actors/framework/messages.rs` with the value tests. | They were not on main. | `messages.rs` |
| C17 argument of the message hook | `argument_marker(argument)`: 0 is no marker, else the slot plus one (the convention of the kit's sends). | The plan left the argument open (`argument: i32`). | `chunks.rs` |
| §3 F20 `func_80800000_chnewfreezy` merged | Carries the alias on the block's `start_thaw_timer`. | As planned (merged); the alias is the only edit to `freeze.rs` besides `chunk_ice`. | `freeze.rs` |
| §9 spec: the draws as real (`random_in` of the block) | The draws are stubs (`func_800DC178`, `per_call = 48`); the strike path reaches `FreezeEnv::random_in`, a stub of the same function, in one entry. | One stub per callee: two stubs of the same function made the harness return the first one's single value for every call (found in oracle run 7). | oracle run 8 |

## C lookups

| Function | Kind | What the C showed |
|---|---|---|
| `su/freezy.c` `sufreezy_entrypoint_7` (the shot's path) | the actor of a marker | The assembly resolves the ice's marker through the vector (`func_80106790`), not through the pointer the hook holds: the ice has to be the vector's element 0 in the test. |
| `ch/newfreezy.c` `func_808000AC_chnewfreezy` | registers the call leaves unset \[D\] | The wrapper calls `sufreezy_entrypoint_2` without an argument: the first register is the ice (as in the block unit). |

## Glitch candidates and narrowed domains

- **G10** (`sparkle_piece`): the sparkle's direction is jittered twice in the yaw and never in the pitch.
  Reproduced; verified by `chunks_update`.
- **G11** (`spawn_chunk_ice`): no actor spawned. Panic "freeze: no chunk ice was spawned"; DEVIATIONS row.
- **G12** (`spawn_chunk_ice`): a frozen actor without a pose. Panic "freeze: chunk ice for an actor without a
  pose"; DEVIATIONS row.
- **G13** (`chunks_draw`): a piece's model outside the three. Panic "freeze: a piece's model outside the
  three"; DEVIATIONS row.
- A bone without a matrix (`place_pieces`, `pose_rotations`, `measure_pieces`): panic "freeze: a piece's bone has
  no matrix"; DEVIATIONS row.
- The Euler angles of `pose_rotations` go through the arcsine table: a quotient beyond the table is read past
  the table's end by the original, bt_core's `arcsin_degrees` panics. DEVIATIONS row; narrowed domain: the
  matrix entries the stub of `mlMtxGet` hands back lie within ±0.7 (a rotation matrix stays within the table), so
  the quotients stay below 1. The gimbal branch of `euler_angles_degrees` is the bt_core spec's.
- B-10 (subnormal results, `docs/DEVIATIONS.md` §5): the angle functions flush a subnormal product on the console
  where the port's `truncate_to_i32` panics. The spec's functions carry `b10 = "..."` (the angles, positions and
  scales of the ice are game values, none near that size); the first oracle runs hit it through the harness'
  values just above the smallest normal float (`apply_rows`, `turn_look_joints`).
- Narrowed domains of the test: the vector's four actors all have markers (the link's search passes every actor);
  the ice has a bone matrix list except in the spawn; the skeletons have eight joints; the pieces' state is drawn
  from 0 to 6; the hit table's match is -1, -2 or a cell (as in the block's test); the message hook's frozen actor
  is always in the link for messages 0x3E and 0x40.

## Mutation check

Two jobs, `scripts/gen_mutants.py` generating `scripts/mutants.toml` (operators, comparison boundaries, flags, float
literals and `+= / -=` on single lines of `chunks.rs` and `chunks_build.rs` outside the unit tests).

First job `w6-0001` (110 mutants): 77 caught, 3 caught-panic (the recursion's index tests), 15 build errors (the
generator also turned generic angle brackets into comparisons; fixed: only ` < ` and ` > ` with spaces), 15
survived. The survivors showed two gaps of the test, closed in the test: the update's sparkle index is a random
draw that almost never named a piece (the test now draws it mostly within the piece indices), and the flying
piece's map hit never made the swept segment shorter than the full step (the pieces' draw positions and the
segment stub's end point now lie within the same small range). The oracle was run again (w6-o0011, green).

Second job `w6-0002` (112 mutants): 102 caught, 2 caught-panic, 8 survived. Judged: `chunks_build.rs:296`
(`radius < far` to `<=`: equal values store the same), `chunks_build.rs:182` (the dead `nearest` start) and
`chunks_build.rs:276` to `279` (the zero quaternion's words, overwritten by `from_euler_degrees_yxz` before they are
read) are equivalent. The two others were **not** equivalent and are closed: `chunks.rs:588` (`reached < swept` to
`<=`: a hit exactly at the step's end leaves the step alone, the mutant scales it by 0.9) and `chunks.rs:597` (the
settle threshold 250 to 251). The bounce's arithmetic moved into the private `bounce_piece`, and two unit tests
(`a_hit_at_the_steps_end_leaves_the_step_alone`, `a_bounce_settles_below_250`) check both boundaries with exactly
representable values. The oracle was run again (w6-o0012, green).

Final job `w6-0003` (113 mutants: the generated set of `scripts/gen_mutants.py`, seed 3, which includes both
boundary mutants, plus the hand-made `manual-settle` for the threshold's literal): 102 caught, 2 caught-panic,
2 caught-unit (`chunks.rs:578` `reached < swept` to `<=` by `a_hit_at_the_steps_end_leaves_the_step_alone`, and
`manual-settle` 250 to 251 by `a_bounce_settles_below_250`: the two boundaries of the bounce are decided by unit
tests with exactly representable values, the oracle's drawn values do not hit them), 7 survived: `chunks.rs:586`
(`speed < SETTLE_SPEED` to `<=`, equality at exactly 250: closed afterwards by one more assertion of
`a_bounce_settles_below_250`, speed exactly 250 stays flying), `chunks_build.rs:296` (`radius < far` to `<=`: equal
values store the same), `chunks_build.rs:182` (the dead `nearest` start) and `chunks_build.rs:276` to `279` (the zero
quaternion's words, overwritten by `from_euler_degrees_yxz` before they are read), all equivalent. Because the
assertion changed the test file, the job was repeated for that mutant on the final tree (`w6-0004`, `--only` the
`chunks.rs:586` mutant; its result is in `workers/w6/mut/w6-0004/result.md` and in the final message).

## Declarations

Added beyond the plan: the narrow trait `ChunkIceEnv`, the field `FreezeScripts::chunk_ice`, `Message::ICE_CHUNKS`
and `LOOK_ANGLES`, `BoneListRef` and `IceModel` (opaque references the world hands out). Nothing found missing:
the actor link, `set_collidable`, the vector and angle functions, `Skeleton::joint_bone_id` and the quaternion
helpers are on main.

## Deferred entries closed

None (the TU has no deferred entry for these functions).

## Names across groups

`IcePiece`, `IcePieces`, `IceChunkRow`, `IceChunks`, `ChunkIceLocal`, `ChunkIceData`, `PieceState`,
`BoneListRef`, `IceModel`, `ChunkIceEnv`. `IceChunksRef` is the catalogue's (placed by l9/combat); this unit
gives it its two fields and leaves the entry as it is.

## Helpers

None: `subsystems_combat_freeze_chunks` exposes `SPEC`, `SPEC_DESCRIPTOR`, `SPECS` and `candidate` (and the
constants `ACTOR`, `HEADER`, `ROOM`, `PIECES`, `PIECE`, `ROW` its test uses); the test installs the trigonometric
tables itself (`port_tests::trig::install_tables`), because the shared `run_oracle` does not.

## Files and fragments

- Port: `subsystems/combat/freeze/chunks.rs`, `chunks_build.rs`, `freeze.rs` (alias, `chunk_ice`),
  `subsystems/combat.rs` (`Eq`), `actors/framework/messages.rs` (two messages and value tests).
- Specs: the two TOML files above (generated by `scripts/gen_specs.py`).
- Runner: `port_tests/src/subsystems_combat_freeze_chunks.rs`, `port_tests/tests/subsystems_combat_freeze_chunks.rs`,
  `pub mod subsystems_combat_freeze_chunks;` in `lib.rs` and `integration/lib_rs.txt`.
- Fragments (`workers/w6/integration/`): `mapping.toml` (`ch/newfreezy.c`, `in_progress`), `types.toml` (nine
  types), `deviations.md` (six rows), `lib_rs.txt`.

## Runs

Oracle runs of `subsystems_combat_freeze_chunks`: 12 (w6-o0001 to w6-o0012). The mismatches found and fixed:
the vector's object index (o0001); the trigonometric tables not installed, the out pointer of `func_800AE630`
into the piece, the allow list (`func_800EEAA4`), the `toucher` input (o0001/o0002); `func_800EFD24` and
`func_800EF3DC` missing in the allow list, the overlay `subaddiefind` not loaded (o0002); the link block's
pointer not translated (the `Block` layout had no pointer field), the harness' subnormal values, the arcsine
table's quotient (o0003); **a real finding of the port: `place_pieces` added the bone's position instead of the
ice's position (a shadowed variable); fixed** (o0004); a bone matrix list handle of 0 in the cases (o0005); the
vector's other actors without markers, `vector_size` missing in the allow list (o0006); the hit table's match
drawn as a random word, matrix range (o0007); two stubs of the same draw function (o0008); the ice is the
vector's element 0 (o0009); o0010 after removing the debugging output, the final run. Gate runs: see the final
message.
