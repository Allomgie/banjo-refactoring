## Findings: bt_assets::anim (from core2/1EB9940.c and func_800E6A00 of core2/1EBE020.c)

Ported: all 10 functions of `core2/1EB9940.c` and the getter `func_800E6A00`
of `core2/1EBE020.c`, in `crates/bt-assets/src/anim.rs`, every item with its
`#[doc(alias)]`. The rest of `core2/1EBE020.c` is the cache and the
decompression and is not this module's. Nothing is deferred. Three of the ten
functions (`func_800E0450`, `func_800E0464`, `func_800E04AC`) are not in the
wave plan's list, but the mapping gives the whole TU to this module.

Compared against the original in the MIPS runner (decomp `dd255b2`) over
every animation asset of the developer's ROM: 16,323 cases, 0 traps, 0
mismatches (`verification/specs/bt_assets/anim.toml` and `anim_settings.toml`;
adapter `port_tests/src/assets_anim.rs`, test `port_tests/tests/assets_anim.rs`).
The kind of `core2/1EB9940.c` is confirmed `pure` (no global state; the
auto-suggested `snapshot` is dropped); `func_800E6A00` is `snapshot`.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `func_800E0050` | `Animation::bone_transform` | 1231 | 0 | 0 |
| `func_800E0170` | `Animation::write_pose` | 1231 | 0 | 0 |
| `func_800E02F8` | `Animation::translation_y_values` | 1231 | 0 | 0 |
| `func_800E0414` | `Animation::frame_at` | 1231 | 0 | 0 |
| `func_800E0440` | `Animation::end_frame` | 1231 | 0 | 0 |
| `func_800E0448` | `Animation::start_frame` | 1231 | 0 | 0 |
| `func_800E0450` | `Animation::frame_count` | 1231 | 0 | 0 |
| `func_800E0464` | `Animation::track_count` | 1231 | 0 | 0 |
| `func_800E046C` | `Animation::normalized_time_of_frame` (5 entries, 5 frame windows) | 6155 | 0 | 0 |
| `func_800E04AC` | `unused_hook` | 20 | 0 | 0 |
| `func_800E6A00` | `AnimationSettings::default_mode_flag` | 300 | 0 | 0 |

`func_800E0450`, `func_800E0464`, `func_800E0414` (beyond its use by the
three evaluators), `func_800E0440`, `func_800E0448`, `func_800E046C` and
`func_800E04AC` have no caller in the game (decomp `dd255b2`); their doc
comments say so. Each sweep takes at most 3.2 s, so nothing is sampled (D1).

## Design

- **The data are asset bytes.** All callers hand the functions an animation
  from the asset cache (`func_800D674C`, by the controller's animation
  index). The animations are the 1231 assets of type 6: every one of them
  walks as a track list ending exactly at the end of the file, and no asset
  of another type does (checked with a throwaway probe over all types, not
  kept). The spec selects `type = [6]`. 18 of them have equal first and last
  frame, 70 start at a nonzero frame, 131 tracks use channel codes 9 to 15,
  and the bone numbers are 1 to 108.
- **Parsed once.** `Animation::parse` reads the file into the two frames and
  a `Vec<Track>` (bone, channel code, keyframes, offset in the file), the
  shape the mapping's rust note asks for. Offsets, not pointers: the
  original gives its keyframe evaluator the address of the track in the file;
  the port gives it the `Track` and the stub log compares `offset`.
- **Two seams** for the hand-written assembly of `core2/1EB9DB0` (mapped to
  `bt_render::animation`, a later wave): the traits `KeyframeEvaluator`
  (`func_800E04C0`) and `BonePose` (`func_800E084C`). The functions of this
  module decide which tracks are evaluated, at which frame and span, in which
  order, and where the values go.
- **Flag byte.** `func_800E6A00` is `AnimationSettings::default_mode_flag`, a
  struct owning the byte `D_801275E0` (zero like the bss).

## What the oracle compares, and the test double

- `func_800E04C0` is a stub on both sides (R-7.4: a callee of a later wave).
  Each call is logged: the track as a reference into the asset (object and
  offset), the frame's bits and the span. So the order of the calls, the
  track and frame selection and the span are compared exactly. The stub's
  value is one number per case (the harness draws it once), so the nine
  floats show which channel each call wrote, not which call wrote what.
- `func_800E084C` runs for real in `func_800E0170` (`allow`, with the two
  trigonometric routines it calls), because the stack array it receives is
  not comparable through a stub log (a stack address). Its effect, the
  nine floats of the bone in the pose array, is what shows the values. The
  Rust side's `BonePose` is a test double in the adapter: it copies scale and
  translation to the bone's slot (header 8 bytes, 40 bytes per bone) and
  turns the rotation into a quaternion with the ported
  `quaternion::from_euler_degrees_zyx`. The whole pose array (1092 words,
  random start) is compared with the original. The double is test code, and
  it matching the original's stores for all 1231 assets over random rotations
  of up to 1e6 degrees is evidence for it and for the port. When
  `bt_render::animation` ports `func_800E084C` it can take this double's
  quaternion call as the starting point.
- The sine table is installed from the build before the first case (D-18).

## Findings: bt_assets::anim

- **[G, latent]** `func_800E0170`: the bone's nine floats are initialised only
  when the bone number changes from the previous one, starting from 0; an
  animation whose first track is bone 0, or with no tracks, stores stack
  garbage. All 1231 assets start with bones 1 to 108. The port returns
  `UninitialisedTransform` there (the adapter maps it to an undefined case,
  a mismatch on a real asset, which does not occur). Fragment `deviations.md`.
- **[G, latent]** `func_800E02F8` writes the values into the caller's array
  with no bound. The only caller asks for four bones; no asset has more than
  38 tracks of channel code 7. The port returns a `Vec`. `deviations.md`.
- **[G, latent]** `func_800E046C` of a single-frame animation (18 assets)
  divides by zero for any other frame (an infinity); no caller. Reproduced.
  `deviations.md`.
- **[D]** `AnimTrack` and `EntryE0170` are one struct; `StateE0170.tracks[1]`
  stands for a variable-length list. `func_800E0170`'s timer is passed by the
  callers as `*(s32 *)` without a prototype. The extra pointer in
  `func_800E0414` and the missing return types of `func_800E0450`,
  `func_800E0464`, `func_800E04AC` are matching artefacts. `decomp_notes.md`.
- **[D]** `D_801275E0` is a byte for `func_800E6A00` but a struct with a
  pointer at +0x20 in `overlays/gl/dialog.c` (where `D_80127600` is the same
  address). `decomp_notes.md`.
- **[Q]** What `D_801275E0` means (nothing in the C writes it; six users).
  Carried in the open questions of `core2/1EBE020.c` (`mapping.toml`).
- **[Q]** What `func_800E02F8` (the y translations of a bone range, for the
  lake monster) is for. Open question of `core2/1EB9940.c`.
- **[Q]** `func_800E04C0` and `func_800E084C` (hand-written, `core2/1EB9DB0`,
  `bt_render::animation`) have no Rust counterpart. They cannot be entries of
  `mapping/deferred.toml` (that file lists C TU functions); the coordinator
  should track them with the wave that ports `bt_render::animation`. The
  traits are the seam; `BonePose::store_bone`'s contract is the test double's.
- **[A]** The values of the keyframes are not visible to the oracle (the
  evaluator is stubbed and gets only the track's offset), so the keyframe
  parse (`Keyframe` fields, the 14-bit frame mask) rests on the unit tests and
  on `bt_render::animation`'s later comparison of `func_800E04C0`.
- **[A]** The order of the values `func_800E02F8` collects is visible only
  through the order of the stub calls (the stub value is constant within a
  case); the unit test pins the order of the returned values.
- **[A]** Reproduction of the early return of `func_800E0050` after a bone's
  tracks: the assets never repeat a bone after another bone, so the original
  and a port without the return agree on every asset; a unit test with a
  repeated bone pins it.
- **[E]** `use_span` is a `bool`; the output of `func_800E02F8` is a `Vec`;
  the unread halfword at +6 and trailing bytes of the file are not kept; a
  file that does not parse (truncated, negative counts) is an error. All
  assets parse. `(float)(int)` conversions are `as f32`, the same rounding as
  `cvt.s.w`.
- **[E]** No float-to-integer conversion exists in this unit, so no
  `truncate_to_i32`; the only trap-prone operation, the sine inside the pose
  double, is the ported one.
- **B-10.** The special values just above the smallest normal float are on
  for `norm_time`; no case differs (a product with the frame span of at least
  1 is not subnormal). No `deviations_sec5.md`.

## Mutation check

101 deliberate changes to `anim.rs` (`scripts/mutate.py`; results in
`scripts/mutation_results_oracle.txt`), one at a time, each run against the
whole oracle test (about 16,000 cases): the parse offsets, sizes and bit
fields; every comparison, constant and operand of the frame arithmetic and
`func_800E046C` (including its `==` against `>=`, `<=`, `!=`, `>` and the
0.999999 constant); the defaults; the channel mapping; the bone-change logic,
the stores and the span of `func_800E0170`; the range tests, the code and the
span of `func_800E02F8`; the flag.

- **Caught by the oracle:** 87.
- **Survived the oracle:** 14, of which
  - 6 are equivalent: two commutations of the frame sum and product (IEEE
    commutes a single operation), a clamp of `norm_time` to 1 and to 0 (the
    specified range is the controller's 0 to 1, where they change nothing),
    `code % 9` for the channel (equal to the subtraction for codes 0 to 15)
    and the channel in place of the code in the check for code 7 (equal for
    0 to 15);
  - 8 are not seen by the oracle for the reasons listed under [A] (the
    keyframe fields and frame mask, the early return of `func_800E0050` and
    `found` never set, the evaluator not called in the uninitialised case,
    the uninitialised case accepted, a negative track count accepted, the
    reversed order of `func_800E02F8`'s values) and all 8 are caught by the
    unit tests of the module (12 tests; run as `UNIT=1` mutation, 8 of 8).

## Runner and spec notes

- No change to `runner/`. `port_tests` gets the adapter, the test, the `pub mod`
  line and the `bt_assets` dependency (fragments `lib_rs.txt`,
  `cargo_deps.txt`).
- One TU per specification, hence `anim.toml` (`core2/1EB9940.c`) and
  `anim_settings.toml` (`core2/1EBE020.c`); the adapter exposes `SPEC` and
  `SPEC_SETTINGS` for the fuzz registry (the fuzz codec refuses the asset
  inputs of the first, as for `compression.toml`).
- An asset input gives one case per asset with the other inputs drawn once,
  so `func_800E046C`, whose interesting case needs the asset's own last frame,
  has five entries with frame windows of different widths (the last-frame
  branch is reached whenever a window holds an asset's last frame).
- Fragments: `mapping.toml`, `types.toml`, `deviations.md`, `decomp_notes.md`,
  `lib_rs.txt`, `cargo_deps.txt`. No `deferred.toml`, no `deviations_sec5.md`.
