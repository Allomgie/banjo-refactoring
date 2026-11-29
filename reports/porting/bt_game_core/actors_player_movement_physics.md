## Findings: bt_game_core::actors::player (wave 4c, step K0-b: movement_physics)

Step K0-b ported the 29 level-0 functions of `4c/g4/movement_physics.md`: the physics block's accessors and setters (`baphysics.c`, 18) and the
level-0 entry points of the five modes (`bamovegoto_entrypoint_6`, `_12`; `bamovehover_entrypoint_0`, `_1`; `bamoveledge_entrypoint_1`, `_2`;
`bamovespline_entrypoint_4`, `_5`, `_7`; `bamovethrust_entrypoint_0`, `_1`). Files: `movement/physics.rs`, `movement/modes/{goto,hover,ledge,spline,thrust}.rs`.
Specifications: `movement_physics.toml` and `movement_physics_{goto,hover,ledge,spline,thrust}.toml` (one per overlay); adapter
`port_tests/src/actors_player_movement_physics.rs`; test `port_tests/tests/actors_player_movement_physics.rs`.
The physics block (0xC4 bytes at +0xC8) is decoded field by field into the port's `Physics<()>` (the two hook words at +0x7C and +0x80 stay as they are)
and written back whole.

### Per function

| Original | Rust item | Cases | Traps | Mismatches | Notes |
|---|---|---|---|---|---|
| `func_8009BAF4` | `Physics::mode` | 300 | 0 | 0 |  |
| `baphysics_get_target_horizontal_velocity` | `Physics::target_speed` | 300 | 0 | 0 |  |
| `baphysics_set_target_horizontal_velocity` | `Physics::set_target_speed` | 310 | 0 | 0 |  |
| `func_8009BB18` | `Physics::target_yaw` | 300 | 0 | 0 |  |
| `baphysics_set_target_yaw` | `Physics::set_target_yaw` | 306 | 0 | 0 | B-10 switch |
| `baphysics_get_vertical_velocity` | `Physics::vertical_velocity` | 300 | 0 | 0 |  |
| `baphysics_set_vertical_velocity` | `Physics::set_vertical_velocity` | 310 | 0 | 0 |  |
| `func_8009BB24` | `Physics::velocity` | 308 | 0 | 0 |  |
| `func_8009BA9C` | `Physics::set_velocity` | 308 + 301 | 0 | 0 | two entries: the vector, and NULL (clear) |
| `func_8009B94C` | `Physics::set_target_velocity` | 308 + 301 | 0 | 0 | two entries: the vector, and NULL (clear) |
| `baphysics_set_horizontal_velocity` | `Physics::set_horizontal_velocity` | 360 | 19 | 0 | B-10 switch; traps = float_to_int |
| `func_8009BB5C` | `Physics::horizontal_speed` | 300 | 0 | 0 |  |
| `func_8009BADC` | `Physics::gravity` | 300 | 0 | 0 |  |
| `baphysics_set_gravity` | `Physics::set_gravity` | 310 | 0 | 0 |  |
| `func_8009BAE8` | `Physics::terminal_velocity` | 300 | 0 | 0 |  |
| `baphysics_set_terminal_velocity` | `Physics::set_terminal_velocity` | 310 | 0 | 0 |  |
| `func_8009BC08` | `Physics::work_position` | 308 | 0 | 0 |  |
| `func_8009BD18` | `Physics::set_scale` | 310 | 0 | 0 |  |
| `bamovegoto_entrypoint_6` | `GotoMove::enter` | 300 | 0 | 0 |  |
| `bamovegoto_entrypoint_12` | `GotoMove::set_destination` | 308 | 0 | 0 |  |
| `bamovehover_entrypoint_0` | `leave_hover` | 300 | 0 | 0 |  |
| `bamovehover_entrypoint_1` | `Physics::enter_hover` | 300 | 0 | 0 |  |
| `bamoveledge_entrypoint_1` | `leave_ledge` | 300 | 0 | 0 |  |
| `bamoveledge_entrypoint_2` | `enter_ledge` | 300 | 0 | 0 |  |
| `bamovespline_entrypoint_4` | `SplineMove::on_path` | 300 | 0 | 0 |  |
| `bamovespline_entrypoint_5` | `leave_spline` | 300 | 0 | 0 |  |
| `bamovespline_entrypoint_7` | `SplineMove::set_path` | 305 | 0 | 0 |  |
| `bamovethrust_entrypoint_0` | `leave_thrust` | 300 | 0 | 0 |  |
| `bamovethrust_entrypoint_1` | `ThrustMove::enter` | 300 | 0 | 0 |  |

### Mismatches found and fixes

None in the port. The first run of `func_8009BB24` differed because its specification entry lacked `allow = ["func_800EE7F8"]` (the original left the allowed code);
fixed in the specification. B-10 switches added for the two functions that normalise or take a sine.

### Deviations from the plan

- The empty leave and enter functions (`leave_hover`, `leave_ledge`, `enter_ledge`, `leave_spline`, `leave_thrust`) take no argument (the plan: "kept as an empty `fn` for the entry point"); the original's parameter is the unused actor.
- The plan's F13 lists `_6` as `GotoMove::enter` (phase 0): the C confirms it (it stores the byte 0 at +0x54). `_12` is `set_destination` (copy to +0x64).

### C lookups

- The setters of `baphysics.c` and the five overlays' entry points (plan unclear: the plan's F6/F7/F13/F14/F15/F18/F19 name the Rust items by list order against the originals): each C body was read to match the original to the item (for example `func_8009B94C` is the target velocity's copy-or-clear, `func_8009BA9C` the velocity's, `bamovespline_entrypoint_4` tests the phase 4, `_7` stores the low halfword of its word at +0x94).
- `func_8009B94C`, `func_8009BA9C`: the C shows that the second argument is a pointer to a vector (named `flag` in the decomp) that is copied, or NULL that clears: `Option<&Vec3>`.

### Glitch candidates and narrowed domains

No glitch. Domains of the specification (the port's enums have no value for the others): the goto phase takes the six values 0, 2 to 6 the original stores, the spline phase 0 to 4. B-10: `baphysics_set_target_yaw` (40 of 312 cases) and
`baphysics_set_horizontal_velocity` (139 of 498; 19 trap cases of the sine's conversion, as in `set_xz_direction`) differ only with a value just above the smallest normal float; unreachable through the callers; rows in `integration/deviations_sec5.md`.

### Declarations added

`ENTER_VELOCITY` (private constant of `modes/hover.rs`, the original's three literals). `Physics::enter_hover` is the plan's F15 (`HoverMove::enter` clears the anchors, `Physics` sets the velocity).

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

## Wave 4c step K1a

Four functions of the physics and its modes: `reset_gravity` and `reset_terminal_velocity` (`baphysics_reset_gravity`, `baphysics_reset_terminal_velocity`, `movement/physics.rs`), `Physics::set_goto_phase` (`func_80800000_bamovegoto`, `physics.rs`) and `Player::set_spline_phase` (`func_808000F4_bamovespline`, `modes/spline.rs`). New declarations: `MovementData` (the two defaults `D_80117EF0`, `D_80117EF4`) and the state accessor `MovementDataAccess` in `movement.rs`. Specifications (new): `movement_physics_reset.toml`, `movement_physics_goto_phase.toml`, `movement_physics_spline_phase.toml`; adapter `actors_player_movement_physics.rs` (extended: `reset`, `DefaultsWorld`, two arms).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `baphysics_reset_gravity` | `reset_gravity` | 300 | 0 | 0 |
| `baphysics_reset_terminal_velocity` | `reset_terminal_velocity` | 300 | 0 | 0 |
| `func_80800000_bamovegoto` | `Physics::set_goto_phase` | 403 | 0 | 0 |
| `func_808000F4_bamovespline` | `Player::set_spline_phase` | 405 | 0 | 0 |

### Deviations from the plan

- The plan reaches the ROM defaults through `MovementWorld::movement_data`. A new required method would break every other implementor of `MovementWorld`, so the accessor is its own trait `MovementDataAccess`; `MovementData` holds only the two physics defaults for now (the other values of `movement_ground.md` T3 join with the functions that read them). The plan's R-up methods `MovementWorld::reset_gravity` and `reset_terminal_velocity` are not added: the free functions are bounded by `PlayersState + MovementDataAccess`, which 4d's world can satisfy.
- `set_goto_phase` and `set_spline_phase` take the typed phases; the specification draws the phases the callers pass (goto 0 and 2 to 6, spline 0 to 4).

### C lookups

The four bodies.

### Glitch candidates and narrowed domains

The goto phase 1 and any value beyond 6 are not phases of the port's enum (narrowed out of the specification's domain).

### Declarations added or missing

`MovementData` (partial) and `MovementDataAccess` (types.toml fragment).

## Wave 4c step K1b

Plan `g4/movement_physics`: 6 functions (`set_physics_mode`, `leave_goto`, `enter_spline`, `leave_path`, `enter_path_at`, `reset_fall_limits`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `baphysics_set_type` | `set_physics_mode` | 1510 | 0 | 0 | 0 |
| `bamovegoto_entrypoint_5` | `Physics::leave_goto` | 400 | 0 | 0 | 0 |
| `bamovespline_entrypoint_6` | `Player::enter_spline` | 400 | 0 | 0 | 0 |
| `bamovespline_entrypoint_8` | `Player::leave_path` | 400 | 0 | 0 | 0 |
| `bamovespline_entrypoint_9` | `Player::enter_path_at` | 409 | 0 | 0 | 0 |
| `func_8009BC34` | `reset_fall_limits` | 300 | 0 | 0 | 0 |

### Deviations from the plan

`set_physics_mode` is bounded only by `PlayersState` (no `PhysicsBounds`).

### C lookups

None.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

`PlayerPhysicsMode::{BOB, GOTO, LEDGE, THRUST, SPLINE, HOVER}`.
