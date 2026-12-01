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

## Findings: bt_game_core::actors::player (wave 4c, rest of movement_pose, layer L8)

The rest of `4c/g4/movement_pose.md`: 29 functions, 3,336 bytes, of `core2/yaw.c` (6), `core2/baroll.c` (6),
`core2/1E75710.c` (5), `core2/1E75920.c` (5) and `core2/1E76880.c` (7). Files (under `crates/bt-game-core/src/actors/player/movement/`):
`yaw.rs`, `roll.rs`, `pitch.rs` (with the floor alignment as `Player` methods), `position.rs`, `turning.rs` (with `update_turning`).
Six specifications in `verification/specs/bt_game_core/actors/player/` (generated by `scripts/gen_specs_pose.py`):
`movement_pose_rest_yaw`, `_roll`, `_pitch`, `_position`, `_turning`, `_turn_update`. Adapter
`port_tests/src/actors_player_movement_pose_rest.rs` (`SPEC` is the yaw one, `SPECS` all six), test
`port_tests/tests/actors_player_movement_pose_rest.rs`.

The follows read the frame's time step from the engine in the original; the port's follows take it as an argument and the
specification's state word `frame_delta` (`D_8012C760`, read by `func_800D8FF8`) supplies it on both sides. The three follows that
the original exposes with a limit and a rate (`__yaw_update_limited`, `__baroll_update`, `func_8009BE28`) and the constant-speed
one (`__yaw_update_limitless`) are private in the port: the adapter reaches them through the block's `update` with the mode and
the fields set, and puts the fields back (the original does not write them). The turn control's update is run over a world of
one player (`PoseCase`, helper) whose `PlayerInputWorld::stick_angle_in_view` is the stub of `bastick_getAngleRelativeToBanjo`;
the floor alignment runs for real over the collision block's tracker (`func_80096628`, `func_800963C0` allowed). No new service
trait and no deferred entry.

### Per function

| Original | Rust item | Cases | Traps | Mismatches | Notes |
|---|---|---|---|---|---|
| `__yaw_update_limitless` | `Yaw::follow_unbounded` | 406 x 2 | 0 | 0 | random angles; angles at the edges; B-10 |
| `__yaw_update_limited` | `Yaw::follow_limited` | 415 x 2 | 0 | 0 | the same; B-10 |
| `yaw_init`, `yaw_update` | `Yaw::reset`, `Yaw::update` | 400, 400 x 2 | 0 | 0 | every mode 0 to 3 and outside |
| `yaw_setVelocityUnbounded`, `yaw_rotateTimed` | `Yaw::set_unbounded_speed`, `Yaw::turn_within` | 409, 404 x 2 | 0 | 0 | time above 0 |
| `__baroll_update`, `baroll_update` | `Roll::follow`, `Roll::update` | 412 x 2, 400 x 2 | 0 | 0 | B-10 on the follow |
| `baroll_reset`, `baroll_set`, `baroll_setAngularVelocity`, `baroll_resetAngularVelocity` | `Roll::reset`, `set`, `set_rate`, `reset_rate` | 400, 406, 464, 400 | 0 | 0 | B-10 on `set` |
| `func_8009BE28`, `func_8009BF34` | `Pitch::follow`, `Pitch::update` | 415 x 2, 400 x 2 | 0 | 0 | B-10 on the follow |
| `func_8009BF04`, `func_8009BF8C`, `func_8009C000` | `Pitch::reset`, `set`, `reset_rate` | 400, 406, 400 | 0 | 0 | B-10 on `set` |
| `func_8009C038`, `func_8009C08C`, `func_8009C25C` | `Position::reset`, `update`, `apply_pending` | 300 each | 0 | 0 | |
| `func_8009C118`, `func_8009C1B4` | `Position::set_y`, `add_y` | 308 each | 0 | 0 | |
| `func_8009CF98` | `Player::reset_turning` | 400 | 0 | 0 | |
| `func_8009CFD8`, `func_8009D2E4` | `TurnControl::set_threshold`, `mode` | 409, 400 | 0 | 0 | |
| `func_8009CFE8` | `Player::steer_ideal_by_stick` | 400 | 0 | 0 | the dead zone's edge in the specials |
| `func_8009D2F0`, `func_8009D3A8` | `Player::align_to_floor_scaled`, `align_to_floor` | 415, 405 | 0 | 0 | B-10; XZ length of the normal at most 1 |
| `func_8009D088` | `update_turning` | 400 x 7 | 0 | 0 | seven stick angles (stub value); every mode 0 to 9, 10 and -1 |

The five size functions (`yaw_size`, `baroll_getStructSize`, `func_8009BE20`, `func_8009CF90`, `func_8009C030`) are dropped (D-20);
`hitspline` in the machine list is an interface name, not a function of this plan.

### Mismatches found and fixes

First run (w5-o0001), after the adapter compiled at the first attempt: 12 entries differed. All but two groups held a B-10 value
(an input just above the smallest normal float): the follows, `baroll_set` and `func_8009BF8C` got `b10` switches with reasons
(DEVIATIONS section 5 fragment). The floor alignment trapped on the original where the port panics "the arcsine argument is outside the
index table": the specification drew normals whose XZ length exceeds 1; the normal's x and z are now drawn within 0.7 (a surface normal; a
glitch candidate beyond, see below). No port logic was changed because of the oracle.

### Deviations from the plan

- F18 (`update_turning`): takes the frame's time step as an argument instead of reading it through `EngineWorld::frame_time`; the plan's
  bound `PlayersState + PlayerInputWorld` stays, no wide trait is added, and the concrete caller passes `world.frame_time().delta()` as for
  the stepping methods. Evidence: the plan's §5 says the yaw's update needs the delta.
- F17 (`func_8009CFE8`): the Rust name is `Player::steer_ideal_by_stick`, not `steer_by_stick` (N7): `flight.rs` already has
  `Player::steer_by_stick` (compiler error E0592, duplicate definitions).
- F4, F5, F9, F12 (the follows): private instead of `pub(crate)`; the adapter reaches them through `update`.
- B-10: the follows, `baroll_set`, `func_8009BF8C`, `func_8009D2F0` and `func_8009D3A8` carry `b10` in their entries; rows in the fragment
  `deviations_sec5.md` (unreachable).

### C lookups

`yaw.c`, `baroll.c`, `1E75710.c`, `1E75920.c`, `1E76880.c` were read in the C (the functions are small, and the plan's C13 leaves the
branches of the modes 4, 7 and 8 to the reader). Plan unclear (C13): mode 4's snap of the yaw happens only inside the pushed-stick
branch, and mode 7 calls the stick's angle twice only inside the threshold test's branch; the port follows the C. `func_8009C08C` calls
`func_8009C21C` with no argument (K&R): the port's `update` is the shift, then the clear, which the oracle confirms.

### Glitch candidates and narrowed domains

- `yaw_rotateTimed` with `time` 0 and the facing at the ideal: 0/0 stops the console; the port yields NaN (category A, plan C4). The
  specification keeps `time` above 0.
- The floor alignment with a normal whose XZ length exceeds about 1.0000076: the original reads past the arcsine's table (a float trap),
  the port panics (`bt_core::math::angle::yaw_and_tilt_of_vector`); the specification draws the normal's x and z within 0.7.

### Declarations added

`YawUpdateMode` constants (`NONE`, `DEFAULT`, `UNBOUNDED`, `BOUNDED`) and `TurnMode` constants (`OFF` to `FOLLOW_ALSO`), as `impl` blocks in
`yaw.rs` and `turning.rs` (the newtypes are K0-D's). Nothing in `types.toml`.

### Helpers

`actors_player_movement_pose_rest_world` (port_tests module without `pub const SPEC:`): the `PoseCase` world.

### Oracle runs

5 oracle runs (w5-o0001 to w5-o0005; green at the 3rd, the 4th after making the follows private, the 5th after three focus entries for the mutation survivors), 46 entry lines, 0 mismatches. The mutation check follows in its own message (the result is in
its `result.md`).
