## Findings: bt_game_core::actors::player (wave 4c, step K0-b: movement_pose)

Step K0-b ported the 26 level-0 functions of `4c/g4/movement_pose.md`: the accessors and setters of the yaw, roll and pitch blocks,
the position block's setters, getters and history shift, and the turn mode setter. Files: `movement/yaw.rs`, `roll.rs`, `pitch.rs`,
`position.rs`, `turning.rs`. Specifications: `movement_pose_{yaw,roll,pitch,position,turning}.toml`; adapter
`port_tests/src/actors_player_movement_pose.rs`; test `port_tests/tests/actors_player_movement_pose.rs`.
Each block is the object behind a word of the player (+0xF8, +0xF4, +0xDC, +0xE4, +0xFC); the adapter decodes every field into
the port's struct and writes every field back, so the whole image of every object is compared.

### Per function

| Original | Rust item | Cases | Traps | Mismatches | Notes |
|---|---|---|---|---|---|
| `yaw_get` | `Yaw::get` | 300 | 0 | 0 |  |
| `yaw_getIdeal` | `Yaw::ideal` | 300 | 0 | 0 |  |
| `yaw_set` | `Yaw::set` | 306 | 0 | 0 | B-10 switch |
| `yaw_setIdeal` | `Yaw::set_ideal` | 306 | 0 | 0 | B-10 switch |
| `yaw_applyIdeal` | `Yaw::apply_ideal` | 300 | 0 | 0 |  |
| `yaw_setUpdateType` | `Yaw::set_update_mode` | 308 | 0 | 0 |  |
| `yaw_setVelocityBounded` | `Yaw::set_bounded_speed` | 381 | 0 | 0 |  |
| `baroll_get` | `Roll::get` | 300 | 0 | 0 |  |
| `baroll_getIdeal` | `Roll::ideal` | 300 | 0 | 0 |  |
| `baroll_setIdeal` | `Roll::set_ideal` | 306 | 0 | 0 | B-10 switch |
| `baroll_applyIdeal` | `Roll::apply_ideal` | 300 | 0 | 0 |  |
| `func_8009BFCC` | `Pitch::get` | 300 | 0 | 0 |  |
| `func_8009BFD8` | `Pitch::ideal` | 300 | 0 | 0 |  |
| `func_8009BF5C` | `Pitch::set_ideal` | 306 | 0 | 0 | B-10 switch |
| `func_8009BFBC` | `Pitch::apply_ideal` | 300 | 0 | 0 |  |
| `func_8009BFE4` | `Pitch::set_rate` | 381 | 0 | 0 |  |
| `func_8009C0BC` | `Position::place` | 308 | 0 | 0 | second argument is a vector (K&R omission) |
| `func_8009C0F8` | `Position::set` | 308 | 0 | 0 | second argument is a vector (K&R omission) |
| `func_8009C1F8` | `Position::set_pending` | 308 | 0 | 0 | second argument is a vector (K&R omission) |
| `func_8009C128` | `Position::get` | 306 | 0 | 0 |  |
| `func_8009C150` | `Position::y` | 300 | 0 | 0 |  |
| `func_8009C15C` | `Position::previous` | 306 | 0 | 0 |  |
| `func_8009C188` | `Position::before_previous` | 306 | 0 | 0 |  |
| `func_8009C1CC` | `Position::pending` | 306 | 0 | 0 |  |
| `func_8009C21C` | `Position::shift_history` | 300 | 0 | 0 |  |
| `func_8009D2D8` | `TurnControl::set_mode` | 314 | 0 | 0 |  |

### Mismatches found and fixes

None in the port. During the set-up of the specification: the first run named `func_800136E4` in `allow`, which the runner
refuses (a label inside `func_800136D0`; the runner's `allow` takes functions with a size): the holder `func_800136D0` is named, as
`bt_core/math/spatial.toml` does. With that, the four normalising setters differed by the B-10 effect only (see below).

### Deviations from the plan

None. The methods are the plan's F6, F8, F10 to F14, F16, F20 to F22 with its names (the first fields of the group's own declarations were not changed).

### C lookups

- `func_8009C0BC`, `func_8009C0F8`, `func_8009C1F8` (plan unclear on the argument): the K&R definitions omit the vector they copy; the C shows the copy from the caller's second argument and that `func_8009C0BC` copies it twice (to the position and the previous position). The plan's row C15 says the same ([D]); the oracle checks it.
- `func_8009C21C` (plan clear, checked): the shift copies the previous position to the one before, then the position to the previous one.

### Glitch candidates and narrowed domains

None. B-10: `yaw_set` (43 of 312 cases differ with the values on), `yaw_setIdeal` (54), `baroll_setIdeal` (43), `func_8009BF5C` (44): an angle just above
the smallest normal float makes the product with 1/360 inside `normalize_degrees` subnormal (the console flushes it, the port's `truncate_to_i32`
panics); every differing case holds such a value, none without them; unreachable through the callers (headings in degrees). `b10 = "..."`
in the four entries; the rows are in `integration/deviations_sec5.md`.

### Declarations added

None (every item is an `impl` block or a method of K0-D's declared struct). `Yaw`, `Roll`, `Pitch`, `Position` and `TurnControl` got their methods; `use bt_core::math::trig::normalize_degrees` was added to three files.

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
