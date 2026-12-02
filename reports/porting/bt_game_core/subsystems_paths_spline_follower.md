## Findings: bt_game_core::subsystems::paths::spline_follower (from su/spline.c; wave 4d l8)

The spline follower of the `suspline` overlay: 25 functions (3744 bytes), one
record (`SplineFollower`, the original's 0x8C-byte header plus its channels)
and the window onto four neighbouring keys (`KeyWindow`).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `suspline_entrypoint_0` | `SplineFollower::set_cut_key` | 2000 | 0 | 0 |
| `func_80800074_suspline` | `SplineFollower::is_cut_key` | 2000 | 0 | 0 |
| `func_808000B4_suspline` | `SplineFollower::unwraps_channel` | 2000 | 0 | 0 |
| `suspline_entrypoint_1` | `SplineFollower::is_finished` | 2000 | 0 | 0 |
| `suspline_entrypoint_2` | `SplineFollower::passed` | 2000 | 0 | 0 |
| `suspline_entrypoint_3` | `SplineFollower::vector_sample` | 2000 | 0 | 0 |
| `suspline_entrypoint_4` | `SplineFollower::scalar` | 2000 | 0 | 0 |
| `suspline_entrypoint_5` | `SplineFollower::set_position` | 2000 | 0 | 0 |
| `suspline_entrypoint_6` | `SplineFollower::progress` | 2000 | 0 | 0 |
| `suspline_entrypoint_7` | `SplineFollower::cut_jumped` | 2000 | 0 | 0 |
| `suspline_entrypoint_8` | `SplineFollower::set_progress` | 2000 | 0 | 0 |
| `suspline_entrypoint_9` | `SplineFollower::set_previous_progress` | 2000 | 0 | 0 |
| `suspline_entrypoint_10` | `SplineFollower::vector_channel` | 2000 | 0 | 0 |
| `suspline_entrypoint_11` | `SplineFollower::scalar_channel` | 2000 | 0 | 0 |
| `suspline_entrypoint_12` | `SplineFollower::set_flags` | 2000 | 0 | 0 |
| `func_80800224_suspline` | `SplineFollower::key_window` | 2000 | 15 | 0 |
| `suspline_entrypoint_13` | `SplineFollower::sample_speed` | 2000 | 19 | 0 |
| `suspline_entrypoint_14` | `SplineFollower::advance` | 2000 | 0 | 0 |
| `suspline_entrypoint_15` | `SplineFollower::advance_by` | 2000 | 0 | 0 |
| `suspline_entrypoint_16` | `SplineFollower::correct_speed` | 2000 | 0 | 0 |
| `suspline_entrypoint_17` | `SplineFollower::sample` | 2000 | 29 | 0 |
| `suspline_entrypoint_18` | `SplineFollower::new` | 2000 | 0 | 0 |
| `func_80800C8C_suspline` | `SplineFollower::new` | 2000 | 0 | 0 |
| `suspline_entrypoint_19` | `SplineFollower::new` | 2000 | 0 | 0 |
| `suspline_entrypoint_20` | `new_spline_follower_block` | 2000 | 0 | 0 |
Total 50000 cases, 0 undefined, 0 mismatches.

- **\[A\]** The follower owns its channels (`Vec<Vec<Vec3>>`, `Vec<Vec<f32>>`) instead of
  offset slots into one block (D-20); the oracle test lays the original's
  block out per case (`write_layout`) from the port's constructor.
- **\[A\]** The fourth scalar sample lands in `position.x`, as in the original (`scalar`
  channel 3 reads it back, `store_scalar_sample` writes it).
- **\[A\]** Key bits 72 to 79 double as the unwrap bits (byte +0x87), as in the original.
- **\[A\]** `ep18`, `ep19` and `func_80800C8C_suspline` are three views of the one
  constructor and all run `SplineFollower::new`; `ep20` is
  `new_spline_follower_block`.
- **\[E\]** `ep14` and `ep15` need `budget = 200_000_000` in the specification: on a
  degenerate path (points that coincide) the original's arc-length search
  runs past the default budget (`BudgetExceeded`) and then agrees with the port.
- **\[B\]** B-10 (subnormal results flushed on the console) on `ep13`, `ep16`, `ep17`.

### Deviations from the plan

- `key_window` is `pub` (the plan had it private): the oracle needs an entry
  for `func_80800224_suspline`.
- `new_spline_follower_block` returns the `SplineFollower` (the plan declared no
  return value): the caller owns the record in the port.
- G4 is new (below).
- The test is a hand-built-case test (own loop, own `same()`): the generic fuzz
  registry cannot drive it, since the block's offset slots depend on the
  point and channel counts.

### C lookups

The plan has no function bodies, so the C of `su/spline.c` was read in full
to write them.

### Glitch candidates and narrowed domains

| Id | Panic message starts with | Where | DEVIATIONS row |
|---|---|---|---|
| G1 | `G1` | key >= 80 or < 0, unwrap bit >= 8 (`set_cut_key`, `is_cut_key`, `unwraps_channel`) | 2 rows |
| G2 | `G2` | the window's key outside the channel (`key_window`) | 1 row |
| G3 | `G3` | channel or sample index beyond the counts (`vector_sample`, `scalar`, `*_channel`) | 1 row |
| G4 | `G4` | a linear evaluator over fewer than two points (`sample_speed`, `advance_by`, `sample`) | 1 row |

Narrowed domains: point count 2 or more for the evaluating entries
(`ep13`, `ep14`, `ep15`, `ep17`); progress in [0, 0.99999994]; channel indices
inside the channel counts. The B-10 switches are in the specification
with their reasons (`deviations_sec5.md`).

### Declarations

`SplineFollower` (size 0x8C; aliases `SplineAdvance32`, `SuSplineOffsetView`)
and `KeyWindow` in `integration/types.toml`.

### Deferred entries closed

None.

### Files and fragments

- `crates/bt-game-core/src/subsystems/paths/spline_follower.rs`
- `verification/specs/bt_game_core/subsystems/paths_spline_follower.toml`
- `port_tests/src/subsystems_paths_spline_follower.rs`, `port_tests/tests/subsystems_paths_spline_follower.rs`
- fragments: `lib_rs.txt`, `mapping.toml`, `types.toml`, `deviations.md`, `deviations_sec5.md`

### Mutation check

129 mutants of `spline_follower.rs`, tried against the oracle test and the unit tests.
The first round left four survivors and one mutant that does not build:

- `m006` (`MAX_VECTOR_CHANNELS` 4 to 3) does not compile (the constant is an array length); it was dropped.
- `m009` (the largest count excluded): closed by the unit tests `the_largest_count_is_allowed` and `a_count_beyond_the_largest_panics`.
- `m067` (the clamped window's upper end from the first key plus one) is equivalent: a clamped window's key is at most count - 2, so the next key is never clamped.
- `m074`, `m105` (a quadratic evaluator from a count of three or more) are equivalent: counts of four or more take the first branch.
- `m081`, `m116` (the speed scale clamp and the sample clamp at the bound) are equivalent: both store the same value.

Eight mutants (the G1 to G4 bounds, the count 0) are caught by unit tests only: a panic domain is not driven by the oracle.
