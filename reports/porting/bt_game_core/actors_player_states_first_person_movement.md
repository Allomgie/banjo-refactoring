# Port report: `actors::player::states::first_person::movement` (S5)

## Wave 4d unit s5/movement — the first person's mover in `overlays/bs/firstp.c`

Worker w3, session W4_P03. Status: **30 of 30 functions ported and verified** (5140 bytes of the TU's 306 functions), all in
`crates/bt-game-core/src/actors/player/states/first_person/movement.rs`, below the declarations of step K-S5. The rest of
the TU is the other S5 units' plans.

### Functions: cases, traps, mismatches (oracle run w3-o0012, the last one)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_808052A4` | `halve_into_carry` | 400 | – | 0 |
| `func_808052C8` | `ramp_toward` | 400 | – | 0 |
| `func_8080549C` | `brake_segment` | 400 | – | 0 |
| `func_80805644` | `accelerate_segment` | 400 | – | 0 |
| `func_808057C8` | `spring_travel` | 400 | – | 0 |
| `func_80802534` | `FirstPersonTables::stop_animation` | 400 | – | 0 |
| `func_80805F48` | `stop_movement` | 400 | – | 0 |
| `func_80805F68` | `reset_physics` | 400 | – | 0 |
| `func_808061AC` | `set_movement_mode` (and `start_orbit`) | 400 | – | 0 |
| `func_8080633C` | `set_walk_targets` | 400 | – | 0 |
| `func_80806774` | `stop_walk` | 400 | – | 0 |
| `bsfirstp_entrypoint_27` | `update_first_person_movement` | 400 | – | 0 |
| `func_80806000` | `update_relative_velocity` | 400 | – | 0 |
| `func_80806130`, `func_8080613C`, `func_80806148` | `relative_angle`, `relative_speed`, `relative_velocity` | 400 each | – | 0 |
| `func_80806170` | `speed_fraction` | 400 | – | 0 |
| `func_8080649C` | `strafe_step` | 400 | – | 0 |
| `func_80806588` | `orbit_step` | 400 | – | 0 |
| `func_80809540` | `next_walk_zone` | 400 | – | 0 |
| `func_80809938` | `turn_ratio` | 400 | – | 0 |
| `func_8080995C` | `init_turn` | 400 | – | 0 |
| `bsfirstp_entrypoint_25` | `pace_first_person_animation` | 300 | – | 0 |
| `func_80809684` | `enter_walk_zone` | 300 | – | 0 |
| `func_80809740` | `pace_walk` | 300 | – | 0 |
| `func_80806BA0` | `update_walk_animation` | 300 | – | 0 |
| `func_80809900` | `play_walk_stop` | 300 | – | 0 |
| `func_808024B0` | `FirstPersonTables::walk_thresholds` | 400 | – | 0 |
| `func_80802560`, `func_80802594` | `FirstPersonTables::zone_animation` (zone 1, zone 2) | 400 each | – | 0 |

Specifications: `first_person_movement.toml` (24 entries: 22 functions and two more `next_walk_zone` entries, at rest and near the run threshold), `first_person_movement_animation.toml` (7: five functions and two more entries, the walk at rest and a velocity without depth) and
`first_person_movement_tables.toml` (3 address getters, no overlay key: they return ROM addresses). The first two list the
overlay under `overlays` (plural): the functions read ROM rows by pointer, which depend on the load address. The trig
functions of `core2` (sine, cosine, arcs, atan2, hypot), the vector helpers, the physics' setters and the profile's getters run
for real (allow); the frame's time step (`func_800D9004`), the map option (`func_800EA068`) and the footsteps
(`func_800A2CE8`) are stubs, as are the asset cache and the pose library in the animation specification, whose pool
apparatus is the view model's (K-S5). Mutation round: the first job (w3-0001) left eight survivors, closed by the extra entries above and a wider range of `speed_fraction`'s speed; one mutant (the playback type before the hold) is equivalent because the hold overwrites it. The final result is in the message to the coordinator.

### Deviations from the plan

- **The bound.** The plan's `FirstPersonBounds` is not on main; K-S5's `FirstPersonStateBounds` is. What the mover asks of the
  rest of the game is a narrow trait `MovementServices` (the frame's unclamped time step `func_800D9004`, the map option
  `func_800EA068`, the footsteps `func_800A2CE8`), and `MovementBounds: FirstPersonStateBounds + MovementServices` is the
  bound of the functions that need it. Chosen: narrow trait, no deferred entry.
- **Rows by reference.** The movement's table getters return references to the rows, not copies.
- **Private helpers made `pub`** where the oracle needs them: the integrators and the arc segments are called one by one.
- **K&R calls without arguments.** The original calls the physics' reset and `func_8009B7C0` with no arguments written, while the
  player is still in `a0`; the port passes the player.
- **`FirstPersonTables.movement`** is a new field of K-S5's `FirstPersonTables` (a `MovementTables` with the thresholds, the
  stop animations and the zone animations); the K-S5 adapter's table literal got `..FirstPersonTables::default()`.
- **Trig globals.** `func_800137C4` and `func_80013788` ignore their argument and read the globals the last sine/cosine call left:
  the port keeps the pairs (`sin_cos_radians`) the same way the segments use them.

### C lookups

Decomp symbols and sizes (`sizes.py` over the symbol table), the asm of the five integrators and of the two segment functions
for the trig-global semantics, and the profile row offsets read by the mover (`0x20`, `0x24`, `0x28` to `0x4C`, `0x50`,
`0x74` to `0x88`). No value of a ROM table is in the code, the tests, the specifications' comments or this report.

### Glitch candidates and narrowed domains

- **Zone beyond 2** (`func_80809684`, `func_80809740`): the port panics; `func_80809540` only returns 0 to 2 (DEVIATIONS row).
- **Arc table domain** (`func_8080549C`, `func_80805644`, `func_808057C8`): an argument outside the arcsine's and arccosine's
  table panics; the specification narrows the distance to 20 to 50 and positions and velocities to within 30 (accelerate 0 to
  30). DEVIATIONS row.
- **Character 0 in the orbit** (`func_80806588`, `bsfirstp_entrypoint_27`): with the build's profile table, the orbit's motion profile
  of character 0 reaches 0/0, so the original stops and the port computes a NaN. The specification narrows
  these two entries to characters 1 to 5 (layout `MoverOrbit`) and the swing's range to ±10. DEVIATIONS row.
- **Character beyond 5** (the table getters): the port panics (DEVIATIONS row).
- **No second animation controller** (`bsfirstp_entrypoint_25`): the port panics (DEVIATIONS row).
- **A time step of 0** (strafe and orbit): `0 · ∞` (invalid operation) on the console; the specification draws 0.005 to 0.25 s.

### Declarations added or missing

Added: `MovementTables`, `ZoneAnimation` (types.toml fragment), `MovementServices`, `MovementBounds`, and the field
`FirstPersonTables::movement`. Missing: nothing; the physics' reset needs `MovementDataAccess` (on main).

### Deferred entries closed

None; none opened.

### Names across groups

`MovementTables` and `ZoneAnimation` are unique in the catalogue (grep of `mapping/types.toml`). The function names follow the
plan's §8.

### Helpers (new `port_tests/src` modules without `pub const SPEC`)

None: `actors_player_states_first_person_movement` has `SPEC`, `SPEC_ANIMATION`, `SPEC_TABLES`, `SPECS` and `candidate`. The
adapter reuses `actors_player_states_first_person_world` (K-S5's helper) and `render_animation`'s pool helpers.

### Files and fragments

Port: `movement.rs` (new), `first_person.rs` (the `movement` field), the three specifications above. Runner: the adapter, the test
`port_tests/tests/actors_player_states_first_person_movement.rs`, the K-S5 adapter's one-line `..default()`, and `lib.rs`
(`pub mod`). Fragments in `integration/`: `mapping.toml` (the TU stays `planned`: most of its 306 functions are not on main),
`types.toml`, `deviations.md`, `deviations_sec5.md`, `lib_rs.txt`.

### Unit tests

`movement.rs` has eight level-1 tests: the constants' exact values, the halving, the ramp (up, down, short time, no time, at the
target), a spring at rest, the table rows and the panics for zone 0, zone 3 and character 6.

### Gate and oracle runs

Oracle runs: 12 (w3-o0001 to w3-o0012; the first nine found the allow lists, the orbit's character-0 domain and the animation
specification's apparatus; the last two added the entries the first mutation round asked for). The gate result and the mutation result are in the messages to the coordinator.
