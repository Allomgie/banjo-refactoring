## Findings: bt_game_core::actors::player (wave 4c, step K0-b: collision_knockback)

Step K0-b ported the one level-0 function of `4c/g4/collision_knockback.md`: `babounce_entrypoint_7` (`Knockback::set_attacker`, `overlays/ba/bounce.c`). File: `collision/knockback.rs`.
Specification `collision_knockback_set_attacker.toml` (two entries: a marker, and NULL); adapter `port_tests/src/actors_player_collision_knockback.rs`; test
`port_tests/tests/actors_player_collision_knockback.rs`. The marker is the object the word refers to (the port's `MarkerId` is its index).

### Per function

| Original | Rust item | Cases | Traps | Mismatches | Notes |
|---|---|---|---|---|---|
| `babounce_entrypoint_7` | `Knockback::set_attacker` | 300 + 301 | 0 | 0 | two entries: a marker and NULL |

### Mismatches found and fixes

None.

### Deviations from the plan

None.

### C lookups

`babounce_entrypoint_7` (plan clear, checked): stores its second argument at +0x10 of the block.

### Glitch candidates and narrowed domains

None.

### Declarations added

None.

### Mutation check

The mutants are the plan's functions changed one at a time (a getter that returns the neighbouring field, a setter
that writes the wrong field, a dropped normalisation, a swapped pair, each comparison and boundary, each literal one step
off). They are written by `scripts/gen_mutants.py` into `scripts/mutants.toml` of worker w3 (one job for the whole step, 158
mutants over the six tests). Round 1 (w3-0002): 149 caught, 9 survived. Closed in the specification and the adapter:
`just_landed` (the two ground bytes are now drawn from 0 to 3, so both are 0 together), `floor_below` (the adapter now
writes the normal the port returns, not only what the cast wrote) and the three tie mutants of `test_wall_edge` (a second
entry of `func_800967C8` with fixed geometry where the ray meets the edge's end exactly and the first record's distance ties).
Judged equivalent (carried as `expect = "equivalent"`): `floor_height` with `<=` (at equality the limit equals the floor height),
`test_wall_edge` with the height in `to_hit` (the edge direction has y = 0), and the two wrappers `disable_marker_collision` /
`enable_marker_collision` with the constant swapped (a `Player<W>` cannot be built in a test; the block method they call is
tested through both originals): unreachable. The counts of the last round are in the answer of step K0-b and in the
`result.md` of the last job.

### Gate and oracle runs

- The oracle test of this plan was run 2 times until green (first run: one spec entry without an `allow` or a B-10
  switch, see "Mismatches found"; second run green), then once more in every later edit of the port. Unit tests of the
  crate (`cargo test -p bt_game_core --lib actors::player`) green.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (crate and runner), `cargo doc --no-deps -p bt_game_core`
  with warnings as errors, `lint_port.py`, `check_mapping.py tree` and `coverage`, `spec_skeleton.py --check` are green.
- The whole runner suite (`gate_full.sh 3 --no-stamp`) and the mutation check are reported in the answer of step K0-b
  (the result of the last job is in its `result.md`; the report is part of the hashed tree, so the ticket is not named here).
