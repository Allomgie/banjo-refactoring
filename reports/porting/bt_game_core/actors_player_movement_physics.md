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

## Wave 4c rest

Plan `g4/movement_physics`, rest of the unit (layer L5): 54 functions. The plan names 94 originals; 36 were already on main (alias), two are dropped
(`func_80094E70`, `bamoveledge_entrypoint_0`: 8-byte size stubs), so the exact list is in `workers/w5/scripts/rest_list.txt` (54, 7124 bytes).
Files: `movement/physics.rs` (walk, climb, follow, `update_physics`, block steps), `movement/traction.rs`, `movement/modes/{goto,hover,ledge,thrust,spline}.rs`.
Specifications: `movement_physics_rest_{block,goto,hover,ledge,thrust,spline,traction,walk}.toml` (generated by `scripts/gen_specs*.py`); adapter
`port_tests/src/actors_player_movement_physics_rest.rs` with its world `..._rest_world.rs` and the generated `..._rest_macros.rs`; test `tests/actors_player_movement_physics_rest.rs`.
The adapter builds a whole `Player` from the blocks the spec's layout names (0x74 traction, 0x80 flags, 0x94 collision, 0xA0 slip, 0xC8 physics with the two hook words,
0xDC pitch, 0xE0 climb target, 0xE4 position, 0xF8 yaw, 0x128 stick) and writes them back; the goto hooks are layout callbacks (`goto.step`, `goto.easing`) logged through stubs.

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_8009B98C` | `Physics::set_work_position` | 308 | 0 | 0 | 0 |
| `func_8009BC5C` | `Physics::set_approach_rate` | 309 | 0 | 0 | 0 |
| `func_8009B7C0` | `Physics::stop_horizontal` | 300 | 0 | 0 | 0 |
| `func_8009B9F0` | `Physics::start_at_speed` | 305 | 0 | 0 | 0 (B-10) |
| `func_8009BB0C` | `Physics::target_velocity_y` | 300 | 0 | 0 | 0 |
| `func_8009BB94` | `Physics::speed` | 300 | 0 | 0 | 0 |
| `func_8009BBB8` | `Physics::speed_ratio` | 300 | 0 | 0 | 0 |
| `func_8009BCD4` | `Physics::slower_than` | 309 | 0 | 0 | 0 |
| `func_8009B4D0` | `Physics::step` | 308 | 0 | 0 | 0 |
| `func_8009B08C` | `Physics::approach_step` | 300 | 0 | 0 | 0 |
| `func_8009B170` | `Physics::fall_step` | 300 | 0 | 0 | 0 |
| `func_8009B1FC` | `Physics::fall_step_vertical` | 300 | 0 | 0 | 0 |
| `func_8009B3B8` | `Physics::integrate_step` | 300 | 0 | 0 | 0 |
| `func_8009B450` | `Physics::bob_step` | 300 | 0 | 0 | 0 |
| `func_8009B4FC` | `reset_physics` | 300 | 0 | 0 | 0 |
| `bamovegoto_entrypoint_0` | `GotoMove::reset` | 300 | 0 | 0 | 0 |
| `bamovegoto_entrypoint_1` | `Player::arrive` | 300 | 0 | 0 | 0 |
| `bamovegoto_entrypoint_2` | `GotoMove::time` | 300 | 0 | 0 | 0 |
| `bamovegoto_entrypoint_3` | `GotoMove::distance_left` | 300 | 0 | 0 | 0 |
| `bamovegoto_entrypoint_4` | `GotoMove::arrived` | 300 | 0 | 0 | 0 |
| `bamovegoto_entrypoint_7` | `GotoMove::set_duration` | 309 | 0 | 0 | 0 |
| `bamovegoto_entrypoint_8` | `GotoMove::set_speed` | 309 | 0 | 0 | 0 |
| `bamovegoto_entrypoint_9` | `GotoMove::set_timed` | 306 | 0 | 0 | 0 |
| `bamovegoto_entrypoint_10` | `GotoMove::set_gravity` | 306 | 0 | 0 | 0 |
| `bamovegoto_entrypoint_11` | `GotoMove::set_hooks` | 304 | 0 | 0 | 0 |
| `bamovegoto_entrypoint_13` | `start_goto` | 300 | 0 | 0 | 0 |
| `bamovegoto_entrypoint_14` | `goto_step` | 300 | 0 | 0 | 0 |
| `bamovehover_entrypoint_2` | `Physics::hover_step` | 300 | 0 | 0 | 0 |
| `bamovehover_entrypoint_3` | `HoverMove::set_anchor` | 308 | 0 | 0 | 0 |
| `bamovehover_entrypoint_4` | `HoverMove::set_anchor_velocity` | 308 + 301 (two entries: vector, NULL) | 0 | 0 | 0 |
| `bamoveledge_entrypoint_3` | `Physics::ledge_step` | 300 | 0 | 0 | 0 |
| `func_80800000` (thrust) | `Player::thrust_vector` | 306 | 0 | 0 | 0 (B-10) |
| `bamovethrust_entrypoint_2` | `Player::thrust_velocity` | 303 | 0 | 0 | 0 (B-10) |
| `bamovethrust_entrypoint_3` | `ThrustMove::set_speed` | 309 | 0 | 0 | 0 |
| `bamovethrust_entrypoint_4` | `ThrustMove::set_drag` | 309 | 0 | 0 | 0 |
| `bamovethrust_entrypoint_5` | `Player::thrust_step` | 300 | 0 | 0 | 0 |
| `bamovethrust_entrypoint_6` | `ThrustMove::speed` | 300 | 0 | 0 | 0 |
| `bamovespline_entrypoint_0` | `path_tangent` | 300 | 0 | 0 | 0 |
| `bamovespline_entrypoint_1` | `near_path_start` | 309 | 0 | 0 | 0 |
| `bamovespline_entrypoint_2` | `SplineMove::at_end` | 300 | 0 | 0 | 0 |
| `bamovespline_entrypoint_3` | `SplineMove::side_flag` | 300 | 0 | 0 | 0 |
| `func_80800000` (spline) | `spline_drive` | 300 | 0 | 0 | 0 |
| `func_80800374` | `spline_approach` | 300 | 0 | 0 | 0 (B-10) |
| `func_8080057C` | `spline_follow` | 300 | 0 | 0 | 0 (B-10) |
| `bamovespline_entrypoint_10` | `spline_step` | 300 | 0 | 0 | 0 (B-10) |
| `func_80094E78` | `Player::traction_medium` | 300 | 0 | 0 | 0 |
| `func_80094E98` | `traction` | 300 | 0 | 0 | 0 |
| `func_80094EEC` | `Player::in_medium` | 304 | 0 | 0 | 0 |
| `func_80094F14` | `TractionOverride::set` | 516 | 0 | 0 | 0 |
| `func_80094F38` | `TractionOverride::reset` | 300 | 0 | 0 | 0 |
| `func_8009AE08` | `walk_step` | 300 | 0 | 0 | 0 |
| `func_8009B27C` | `Player::climb_step` | 300 | 0 | 0 | 0 |
| `func_8009B414` | `Player::follow_position_step` | 300 | 0 | 0 | 0 |
| `func_8009B590` | `update_physics` | 1500 | 0 | 0 | 0 (B-10) |

`update_physics` runs every mode of its dispatch (specials 0 to 20 and -1): 12 goto, 11 bob, 8 integrate, 1 fall, 9 approach, 2/5/3 walk (2 with `set_target_yaw(yaw ideal)`, 5 with the ideal plus 180),
13 ledge, 6 stick then walk, 10 climb, 16 and 17 first-person, 14 walk, 15 thrust, 18 spline, 19 hover; all other modes do nothing.

### Mismatches found and fixes

None in the port. The runs of the specification showed differences only in the specification and adapter:

- missing `allow` entries (`baphysics_set_target_horizontal_velocity`, `func_8009BA9C`, `func_800EFD24`, `func_800F13F0`, `func_800F0E00`, `sqrtf`, `func_80013B70`, `func_80013ABC`, `func_80013728`, `func_80013AAC`, `func_800EE7F8`, `func_800F0F9C`; labels go through their holders, for example `func_800136E4` through `func_800136D0`);
- `bamovehover_entrypoint_4` was first assumed to take the vector as third argument; the oracle showed it copies from its second argument (pointer or NULL): spec now has two entries, and the Rust doc says so;
- the path handle (`func_800D7520`) is fetched once per function, so the adapter's world caches it (stub counts differed in `near_path_start`);
- `path_tangent` writes into the caller's array (a `Vec3Out*` object input in the spec); `spline_follow` writes its second path point straight into `physics.position` (+4), reproduced by `second_position_out` in the adapter.

### Deviations from the plan

- No `PhysicsBounds`/`PathCalls`/`FrameClock`: each function carries its own minimal bounds (as in K1b). Frame delta comes through `EngineWorld::frame_time().delta()`.
- Two new narrow traits (not methods on a wide trait): `PropertyDefaultsAccess` (`movement/traction.rs`, the property-defaults table value) and `FirstPersonMovementWorld` (`movement/physics.rs`, the first-person step `_bsfirstp_entrypoint_27`).
- The goto's `target` (+0x58) and `start` (+0x64) are the origin and destination (plan N2); named by use.

### C lookups

`baphysics.c` 130-400, 451-475, 515-629 and `goto.c`, `hover.c`, `ledge.c`, `thrust.c` in full: the plan's rows are too coarse for the call order inside `walk_step`, `update_physics` and the movers (which helper runs first, which argument is which), so each body was read before the port.

### Glitch candidates and narrowed domains

- Original quirks kept, with rows in `integration/decomp_notes.md`: `bamovehover_entrypoint_4` copies from its second argument; `bamovegoto_entrypoint_3` is declared void but returns the distance, `_7` and `_8` are declared int and return nothing; `bamovegoto_entrypoint_11` takes the easing as second and the step hook as third argument.
- `func_8009B1FC` writes only `step.y` and `position.y`; `func_8009B7C0` sets `velocity.z` to 0 and then `x` to `z` (so both are 0): kept as the original does it.
- No glitch needing a narrowed domain beyond the enum domains already in the specs (goto phase 0, 2 to 6; spline phase 0 to 4).
- B-10: seven functions differ only with a value just above the smallest normal float (`start_at_speed` 42 of 311, `thrust_vector` 105 of 372, `thrust_velocity` 52 of 309, `spline_approach` 61 of 300, `spline_follow` 66 of 1500, `spline_step` 41 of 1500, `update_physics` 4 of 1500); the b10 test shows every difference holds such a value; rows in `integration/deviations_sec5.md`.

### Declarations added or missing

`PropertyDefaultsAccess`, `FirstPersonMovementWorld` (above). No new enum member.

### Helpers (no SPEC/candidate of their own)

`RestWorld` (`port_tests/src/actors_player_movement_physics_rest_world.rs`: players, time, defaults, path handle cache, tangent and second-position outs), the generated macros `rest_path_world_but_movement!` and `rest_input_world_but_stick_angle!` (`..._rest_macros.rs`, from `scripts/gen_world_macros.py`), and `read_physics`, `write_physics`, `DefaultsWorld` of `actors_player_movement_physics.rs` made `pub`. Rust unit tests added to `goto.rs`, `traction.rs`, `physics.rs` (beside the existing `hover.rs` test): 20 movement tests green.

### Mutation check

The mutants are the plan's functions changed one line at a time by `scripts/gen_mutants.py` (a comparison and its boundary,
an operator, each float literal one step off or negated, a dropped statement, a negated condition): 267 mutants over the 54 functions,
one oracle target per function (`ACTORS_PLAYER_MOVEMENT_PHYSICS_REST_ONLY`). Round 1: 212 caught, 38 survived, 17 did not build
(`+` -> `-` inside trait bounds, an array length, or a build over 600 s under memory pressure). Closed in the specification
(round 2): the velocity gets components below the walk's 0.0001 cut-off, the spline and walk specifications run 1500 cases (the 40 and 90
degree thresholds, the walk modes), `spline_follow` has two further entries whose path parameter comes back as exactly 1.0 and 0.0
(the end flags), and `update_physics` carries the B-10 switch the larger run showed. Judged equivalent (`expect = "equivalent"`): the
three `<` -> `<=` of the clamp to the terminal velocity in `fall_step`, `fall_step_vertical` and `walk_step` and the one in
`thrust_step` (at equality the clamp stores the value it already has), the dropped `target_velocity.y = 0.0` of `start_at_speed` and the
dropped `horizontal_target.y = 0.0` of `walk_step` (`set_xz_direction` writes y as 0 itself), and the dropped y offset of `climb_step`
(its offset comes from `set_xz_direction`), and in later rounds the dropped `target.y = 0.0` of `spline_drive` (same reason) and the two hover
sign tests (`offset > 0.0` is reached only for a distance past the slack of 5, so neither the tie at 0 nor a literal 1.0 changes it).
Round 3 added the spline step values 0.0 and 0.5, the goto speed values 0.0 and 1.0 and a second `near_path_start` entry with the path's
points within 20 of each other. Survivors judged unreachable (a tie of two independently drawn floats, which the oracle cannot reach by
sampling, in boundary comparisons whose two sides are both the original's own code): `approach_step` `< 0.02`, `hover_step` `> SLACK`,
`near_path_start` `<` on the squared distance, and `spline_approach` `> 40`, `> 90` and the distance `<` that ends the phase. The counts of the last round are in the answer of this step and in the `result.md` of the last job.

### Gate and oracle runs

- The oracle test of this unit (`movement_physics_matches_the_original`, `the_b10_values_alone_explain_the_differences`) is green with 0 mismatches over all 54 functions (18.6 s), after the allow and hover fixes above.
- `cargo fmt --check`, `cargo clippy --all-targets` (crate and runner), `cargo doc --no-deps -p bt_game_core` are clean; unit tests `cargo test -p bt_game_core --lib movement::` green.
