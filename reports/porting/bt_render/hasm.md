## Findings: bt_render::animation::keyframes, bt_render::model::bone_evaluation, bt_render::model::point_transforms and bt_render::model::matrix_pool_writer (from the hand-written assembly units core2/1EB9DB0, core2/1E88110 and core2/1EEFCA0)

Ported: the 14 functions of the three `[[non_c]]` units of the mapping with the
module `bt_render::*` (decomp `dd255b2`; there is no C source, the port was
written from the assembly, the headers and the C callers):

| Unit | Rust module | Functions |
|---|---|---|
| `core2/1EB9DB0` | `bt_render::animation::keyframes` | 2 |
| `core2/1E88110` | `bt_render::model::bone_evaluation` | 7 |
| `core2/1EEFCA0` | `bt_render::model::point_transforms` (4), `bt_render::model::matrix_pool_writer` (1) | 5 |

Specifications: `verification/specs/bt_render/animation/keyframes.toml`,
`verification/specs/bt_render/model/hasm_bones.toml` and
`hasm_matrices.toml`. Adapter and tests of the runner:
`port_tests/src/render_hasm.rs`, `port_tests/tests/render_hasm.rs` (the oracle
and the in-place call of `func_80116568`) and
`port_tests/tests/render_hasm_assets.rs` (facts about the assets of the ROM).
Every public item carries its `#[doc(alias)]`.

Status: compared in the MIPS runner (2026-11-11, decomp `dd255b2`), 0
mismatches in all entries (counts below). The three units are `[[non_c]]`
entries without a status; their new notes are in
`integration/non_c_notes.md`.

The seams that the C ports left open are closed: `BoneEvaluation` implements
`bone_matrices::BoneMatrixEvaluator` (`func_800AE820`), the frame's matrix
arena (`Arena<FixedPointMatrix>`) implements `bone_matrices::MatrixPoolWriter`
(`func_80116684`), `KeyframeInterpolator` implements
`bt_assets::anim::KeyframeEvaluator` (`func_800E04C0`) and
`bt_render::model::bone_pose::BonePose` implements `bt_assets::anim::BonePose`
(`func_800E084C`). The adapters of the callers (`render_model_runtime`,
`assets_anim`) were not rewired, as asked.

Dependencies: only ported code: `bt_core::math::trig::sin_cos_degrees`
(`func_800137AC`), `bt_core::math::float::truncate_to_i32`,
`bt_render::model::bone_overrides::BoneOverrideList` (`func_800E0CB4`,
`func_800E0E94`, `func_800E0FE8`, which the hooks of the bone evaluation call
for real, with the quaternion library and the trig unit below them),
`bt_render::gfx::matrix::FixedPointMatrix` and `gfx::arena::Arena`.

Verification kinds (R-6.5): `keyframes.toml` and `hasm_matrices.toml` are
`pure` (no global state; the functions write only through their arguments),
`hasm_bones.toml` is `snapshot`: the hooks of `func_800AE820` write two global
scratch blocks (`D_8011A4A0`, `D_8011A5A0`), which are written before they are
read in every call and so are not state words. The units have no TU entry in
the mapping, so there is no `verification_source` to remove.

### Types (R-5.4)

No new catalogue entry. The types the functions touch are in the catalogue
already: `BonePose`, `BoneOverrideList`, `BoneOverrideEntry`, `Skeleton`,
`Matrix4F`, `Quaternion` and `FixedPointMatrix`; the track and the keyframe of
an animation file are `bt_assets::anim::Track` and `Keyframe` (catalogue entry
for the keyframe from the animation port). A packed normal (three signed bytes
of a 4-byte record) and a point (three halfwords) are plain arrays, not
structures of the original. `integration/types.toml` is not needed.

### Names

| Original | Rust | What it does |
|---|---|---|
| `func_800E04C0` | `keyframes::evaluate_track` (`KeyframeInterpolator`) | the value of one animation track at a frame |
| `func_800E084C` | `keyframes::store_bone_transform` (`BonePose` of `bt_assets::anim`) | scale and translation as they are, the Euler rotation as a quaternion |
| `func_800AE820` | `bone_evaluation::evaluate_bone_matrices` (`BoneEvaluation`) | one matrix per joint from the pose |
| `func_800AE8A8` | the first pass of it, `accumulate_rotations_and_scales` | accumulated quaternion and scale |
| `func_800AEAA0` | the second pass, `build_rotation_matrices` | rotation matrix with scale |
| `func_800AEBA8` | the third pass, `place_bones` | translation |
| `func_800AEDA0`, `func_800AF04C`, `func_800AF2F0` | the override hooks, `overridden` and the three `apply_*` calls | the bone override list changes the rotation, scale and translation |
| `func_801163B0` | `point_transforms::rotate_packed_normals` | packed normals rotated by a matrix |
| `func_8011649C` | `project_vectors_on_axis` | first component := dot product with an axis |
| `func_801164E0` | `unpack_normals_with_projection` | unpack and project |
| `func_80116568` | `transform_points`, `transform_points_in_place` | points through a matrix, rounded |
| `func_80116684` | `matrix_pool_writer::convert_to_fixed_point` | float matrices to the RSP's fixed point |

The passes and hooks of `func_800AE820` are not callable on their own (they
share registers and the output block; the hooks save every register and call
into C), so they are parts of one Rust function, and the oracle runs them
through it. `transform_points_in_place` is the use of `func_80116568` by the
morph code (one array as source and destination, porting guide §6.7); the
computation is the same.

### Equivalence decisions (E)

- **E1, the parent's registers.** A joint whose parent is the joint just
  done takes the registers of that joint, any other parent is loaded from its
  matrix block. The registers hold what was stored for the joint, bit for bit,
  so the port always reads the block. The `chain` entry of the specification
  (every joint the child of the one before) and the random parents show the two
  paths equal.
- **E2, the address in element 12.** The first pass leaves the address of the
  bone's translation in element 12 of the matrix for the third pass. The port
  reads the translation from the pose in the third pass; element 12 is
  rewritten by that pass in any case.
- **E3, counts.** Every loop of `core2/1EEFCA0` is a do-while: a count of 0 or
  less processes one element (compared in the specification with the special
  values 0 and -1). The port takes the count and runs `max(count, 1)`.
- **E4, rounding.** `func_80116568` and `func_80116684` round (`round.w.s`,
  `cvt.w.s`, default mode: nearest, ties to even); `guMtxF2L` truncates. The
  port has its own `round_to_i32` (ties-to-even, the same range check as
  `truncate_to_i32`); it is private to `point_transforms`.
- **E5, order of a stop.** `func_80116568` rounds x and y, stores x, rounds z,
  stores y and z; the port stores in that order, so a stop in y, or z, leaves
  the destination as the original does (compared with the matrix `MatrixTraps`,
  359 stops).
- **E6, the pose store before the sine.** `func_800E084C` copies scale and
  translation before it calls the sine function; the port stores in that order
  (a stop in the sine leaves them stored, compared).
- **E7, the matrix arena.** `func_80116684` writes into the matrix pool at its
  cursor. The port converts matrix by matrix and pushes onto the arena, which
  panics when full (DEVIATIONS §1, `func_8001A4B8`: nothing checks the size of
  the frame's buffers).
- **E8, constants.** 1/64, 1/128, 1/360, 360.0 (`func_800E04C0`) and 1/127
  (`func_801163B0`, `func_801164E0`) are float literals of the assembly kept as
  bit patterns.

### Findings

- **[G, latent]** `func_800AE8A8` (first pass of `func_800AE820`): the test for
  the identity rotation is zero only for (0, 0, 0, `0x00800000`), never for the
  unit quaternion (the constant would have to be `0xC0800000`), so the skip of
  the product never happens. Kept as written. The multiplication by the
  identity gives the parent's quaternion, so only time is lost. The
  specification runs the one quaternion that passes the test (entries `Tiny`
  and `Link`). DEVIATIONS §1 (`integration/deviations.md`).
- **[G, latent]** `func_800AEDA0`, `func_800AF04C`, `func_800AF2F0`: index the
  four words of the bone set by `bone >> 5` without a bound. A bone of 128 or
  more reads the first entries of the list. The skeletons have at most 109
  bones; the port panics.
- **[G, latent]** `func_800AE820`: a first joint with the parent 0 (uninitialised
  registers), a joint whose parent comes later (an address read as a float) and
  a skeleton without joints (the loops test at the end) are outside what the
  port reproduces; it panics. The oracle test `render_hasm_assets` checks all
  of the ROM: 445 skeletons in 1,145 models, at most 90 joints, none without
  joints, every first joint has the parent -1, every other parent is an earlier
  joint, every bone is 0 to 108.
- **[G, latent]** `func_800E04C0`: a track with no keyframes reads memory before
  its keyframes. None of the 79,335 tracks of the 1,231 animations of the ROM
  has fewer than one (the same test); the port panics.
- **[D]** `core2/1E875C0.c` `func_800AE598` passes a fourth argument to
  `func_80116684`, which takes three. The first pass stores an address in a
  float slot of the output matrix. `D_80126630` and `D_80126634` are the same
  float. `integration/decomp_notes.md`.
- **[Q]** The constant 1/127 (`0x3C010204`, `D_80126630` and `D_80126634`) is
  loaded by `lwc1` from the data of the unit, so under R-1.10 it is initialised
  data, though a plain float literal of the assembly. The port has it as a
  bit-pattern constant in code (brief: "numeric constants the code loads are
  code"). It is not an IEEE-standard value in the sense of R-1.10a (1/127
  is a game constant). To be listed in `ROM_CONTENT_EXCEPTIONS.md` as
  *proposed* (the file is shared, so the coordinator adds the row); until the
  author approves it, the alternative is to read the word from the ROM. The same question arises for no other constant: 1/64,
  1/128, 1/360, 360.0, 65536.0 and 0.5 are built with `lui` (code).
- **[Q]** `round.w.s` of a subnormal value: the console stops the game (B-7),
  and so does the port (`round_to_i32` rejects a subnormal). A subnormal
  *result* of the preceding arithmetic is flushed to zero on the console and
  kept on the host, so the port stops where the console goes on: the B-10 class
  (`integration/deviations_sec5.md`), listed with its reachability.
- **[A]** The sine function `func_800137AC` returns the cosine in `$f0` and the
  sine in `$f2`: `store_bone_transform` reads both after one call per angle.
  Compared in 1,500 cases (a swap of the two is caught by the mutation check).
- **[A]** The CP0 instructions that set and clear Status.FR (`func_80116568`,
  `func_80116684`, `func_800AE820`) and the register saves have no effect a
  Rust caller can see; the runner models them and the results agree.
- **[A]** `func_80116684`: a stop in the conversion of any element but the first
  of a matrix leaves part of the matrix stored in the original; the port
  stores nothing of that matrix. The oracle runs the stop at the first element
  of each matrix (nothing stored; the matrices before it are complete).
- **[A]** `func_800AE820` with a rotation override whose Euler angle is beyond
  the turn count of the sine function (about 7.7e11 degrees) stops in the middle
  of the first pass; the original leaves the address in element 12 where the
  port leaves the old value. The specification keeps the angles in range, so
  no case traps.
- **[A]** Slice lengths: every function takes slices where the original takes
  pointers and a count, and panics where the original would read or write
  beyond them.
- **[B-10]** Entries and reachability in `integration/deviations_sec5.md`.
  The specification switches the tiny special values off with a reason in all
  entries but the two of `func_80116568`, where the oracle shows no
  divergence.

### Verification

Oracle run (release profile, the gate): every entry 0 mismatches. The cases
are the combinations of the special values, then random ones.

| Original | Port | Entries | Cases | Stops (traps) | Mismatches |
|---|---|---|---|---|---|
| `func_800E04C0` | `evaluate_track` | 4 (plain, angle, whole turns, edge of a turn) | 1,536 + 1,536 + 1,536 + 1,500 | 39 + 39 + 39 + 0 | 0 |
| `func_800E084C` | `store_bone_transform` | 1 | 1,500 | 146 | 0 |
| `func_800AE820` (with `func_800AE8A8`, `func_800AEAA0`, `func_800AEBA8`, `func_800AEDA0`, `func_800AF04C`, `func_800AF2F0`) | `evaluate_bone_matrices` | 8 (no overrides, the identity test flat, the identity test through a chain, chain, rotation list, scale list, translation list, all three) | 12,000 | 0 | 0 |
| `func_801163B0` | `rotate_packed_normals` | 1 | 1,000 | 0 | 0 |
| `func_8011649C` | `project_vectors_on_axis` | 1 | 1,036 | 0 | 0 |
| `func_801164E0` | `unpack_normals_with_projection` | 1 | 1,000 | 0 | 0 |
| `func_80116568` | `transform_points` | 2 (plain, with stops) | 1,000 + 1,000 | 0 + 359 | 0 |
| `func_80116684` | `convert_to_fixed_point` | 2 (plain, with stops) | 1,000 + 1,000 | 0 + 214 | 0 |

Also: `in_place_call_matches_the_port` (500 cases with one array as source and
destination of `func_80116568`) and `the_assets_meet_the_assumptions_of_the_ports`
(the facts about the ROM above).

Coverage of the paths (what the specification was made to reach): all three
branches of `func_800E04C0` before the first keyframe, inside and after the
last, with and without a span; both flags; one keyframe; the angle reduction
at exactly 360 degrees and a few ulps below; the pose store with and without a
stop in the sine; the chain and random parents; the three hooks with a bone in
each of the four words of the bone set; the identity test with its one
quaternion; ties of the rounding; the edges of the range of the conversion
(2^31, -2^31, -2^31 - 256) in both rounding functions.

### Mutation check

184 changes of the port, one at a time (every constant, comparison, bound,
index, sign, grouping, order of stores and of operands I could think of in
the four modules), each run against the entries of the changed function in
the debug profile (overflow checks on) with a rebuild after touching the
source: `keyframes.rs` 73, `bone_evaluation.rs` 73, `point_transforms.rs` and
`matrix_pool_writer.rs` 38. **173 caught, 11 survived**; the arena order of
`matrix_pool_writer` is caught by a unit test, the other 172 by the oracle.

Gaps of the first pass that the survivors showed and that were closed in the
specifications (the changes were run again and are caught):

- the constant 1/360 changed by one ulp (`func_800E04C0`): the reduction of an
  angle is only at the edge of a turn for a result a few ulps below 360. New
  entries `TrackAngleTurns` and `TrackTurnEdge` (frame 9.999999 over 0 to 360
  degrees give 359.99997, for which the changed constant cuts a turn off);
- the identity test of the rotation (`func_800AE8A8`): changing its constant,
  its w, z or y word was not seen, because a root with a tiny w has no effect
  on its own matrix (x, y and z are zero). New entry `Link`: the root has the
  rotation (0, 0, 0, w) and the next joint carries the root's accumulated
  quaternion (its w is 1 or tiny);
- the word of the bone set (`bone >> 5`) and the bit (`bone & 31`) of the
  hooks: bones above 31 were not reached. The pose has 109 bones and the joints
  and override entries name the first bone of each word as special values;
- the lower end of the range of the rounding (`func_80116568`): the edge
  values -2^31 and -2^31 - 256 are special values of the stop test, likewise
  -32768 and just below it for `func_80116684`;
- the order of the arena pushes of `matrix_pool_writer`: the unit test checks
  the first two matrices.

The 11 survivors, none a gap of the specification:

| Change | Why it survives |
|---|---|
| `keyframes.rs`: the single keyframe taken from the last instead of the first (`keys[last]`) | equivalent: with one keyframe they are the same |
| `difference <= 0` for `difference < 0` in the angle reduction | equivalent: a difference of 0 is never out of range |
| `result / 360` for `result * (1/360)` in the angle reduction | equivalent for every result I could find below 1,800 degrees (all floats within 200 ulps of the multiples of 360 from 360 to 2,160 were compared: the two forms first differ at 1,800, which a track of 16-bit values in 1/64 degree reaches only by overshoot of a cubic; a gap that the oracle cannot close, since the result would have to land within an ulp of 1,800) |
| the frame's sign bit masked in the unsigned compare | equivalent: the frame numbers are 14-bit, so every negative frame is a large number either way |
| `* 1.0`, `z.cos * sx_cy` for `sx_cy * z.cos`, `bones_mut()[bone + 0]` | equivalent on purpose (controls of the check) |
| `bone_evaluation.rs`: the sign bit of x masked in the identity test | needs x = -0.0 with y = z = 0 and a tiny w: the product with a tiny w is then taken, whose subnormal results the console flushes and the host keeps (B-10); not comparable |
| `bone <= BONE_SET_CAPACITY` | equivalent: bone 128 indexes the fifth word, which panics as well |
| `parent <= joint` in the check of the parent | outside the domain: the original reads uninitialised registers or an address as a float there (the assertion is the port's, category A) |
| `matrix_pool_writer`/`point_transforms`: `is_finite` for `is_normal` in `round_to_i32` | outside the domain: a subnormal operand stops the console before the rounding (B-7), a subnormal result is the B-10 class |
