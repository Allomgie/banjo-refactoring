## Findings: bt_game_core::actors::player (wave 4c, step K0-b: collision)

Step K0-b ported the 12 level-0 getters of `4c/g4/collision.md` (`1E6F080.c`) that read the collision block alone: `size`, `skip`, `displacement`, `just_landed`, `contact_flags`,
`contact_normal`, `contact_vertices`, `medium`, `contact`, `stable`, `below_water`, `standing_on`. File: `collision/queries.rs` (impl of `PlayerCollision<W>`). Specification
`collision_queries.toml`; adapter `port_tests/src/actors_player_collision.rs`; test `port_tests/tests/actors_player_collision.rs`. The getters take `&self`: the adapter builds a
`PlayerCollision<()>` of a blank tracker and the fields the getter reads, from the object behind the word at +0x94 of the player; nothing is written back.

### Per function

| Original | Rust item | Cases | Traps | Mismatches | Notes |
|---|---|---|---|---|---|
| `func_80095870` | `PlayerCollision::size` | 336 | 0 | 0 | returns (lift, radius) through two out pointers |
| `func_8009588C` | `PlayerCollision::skip` | 300 | 0 | 0 |  |
| `func_80096394` | `PlayerCollision::displacement` | 308 | 0 | 0 |  |
| `func_8009640C` | `PlayerCollision::just_landed` | 300 | 0 | 0 |  |
| `func_80096434` | `PlayerCollision::contact_flags` | 300 | 0 | 0 |  |
| `func_80096440` | `PlayerCollision::contact_normal` | 308 | 0 | 0 |  |
| `func_8009646C` | `PlayerCollision::contact_vertices` | 308 | 0 | 0 |  |
| `func_800964D0` | `PlayerCollision::medium` | 300 | 0 | 0 | medium 1 to 4 (closed enum) |
| `func_8009650C` | `PlayerCollision::contact` | 300 | 0 | 0 |  |
| `func_80096518` | `PlayerCollision::stable` | 300 | 0 | 0 |  |
| `func_80096524` | `PlayerCollision::below_water` | 300 | 0 | 0 |  |
| `func_800965D4` | `PlayerCollision::standing_on` | 300 | 0 | 0 | the marker is an object of the case (MarkerId = its index) |

### Mismatches found and fixes

None.

### Deviations from the plan

None.

### C lookups

- `func_8009640C` (the plan marks it [D]: one path from the assembly): `lw v1,148(a0); lbu v0,24(v1); sltiu t6,v0,1; beqz t6 -> return t6 (0); lbu v0,86(v1); sltu t7,zero,v0` shows: returns 1 when `was_on_ground == 0` and `on_ground != 0`, else 0 (the register holds the comparison). The oracle confirms it (300 cases, both branches).
- `func_8009650C`, `func_80096518`, `func_80096524`: the assembly loads the bytes with `lbu` (the decomp's `char` is not sign-extended), so the results are zero-extended.

### Glitch candidates and narrowed domains

No glitch. Narrowed: the medium is 1 to 4 (the port's closed enum; the one setter's callers pass those literals); the `below_water` byte is 0 or 1.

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

## Wave 4c step K1a

Eight forwards of the collision block to the ground tracker of `core2/1E6F080.c`, in `collision/queries.rs`: `PlayerCollision::{floor_height, floor_normal, water_height, water_found, floor_material_is, floor_has, floor_flags, water_flags}`. They take `&self` and call the tracker's getter on the inline `tracker`. Specification: the new `collision_tracker.toml` (the block's first word is the tracker; the tracker's getters of `core2/1E9F060.c` run for real); adapter `actors_player_collision.rs` (extended: `tracker_forwards`, second spec).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80096364` | `PlayerCollision::floor_height` | 400 | 0 | 0 |
| `func_800963C0` | `PlayerCollision::floor_normal` | 408 | 0 | 0 |
| `func_800964DC` | `PlayerCollision::water_height` | 400 | 0 | 0 |
| `func_80096544` | `PlayerCollision::water_found` | 400 | 0 | 0 |
| `func_80096568` | `PlayerCollision::floor_material_is` | 405 | 0 | 0 |
| `func_8009659C` | `PlayerCollision::floor_has` | 405 | 0 | 0 |
| `func_80096628` | `PlayerCollision::floor_flags` | 400 | 0 | 0 |
| `func_800966BC` | `PlayerCollision::water_flags` | 400 | 0 | 0 |

### Deviations from the plan

- `floor_flags` and `water_flags` return `SurfaceFlags` (the tracker's type), not the plain word of the interface list; `floor_has` returns the masked word (`u32`), `floor_material_is` compares the masked flags (0x1F00) with the raw argument word.
- `func_80096544` is declared `void` and hands out its callee's register; the port returns the bool.

### C lookups

The eight bodies, for the argument of `func_80096568` (compared raw, not shifted).

### Glitch candidates and narrowed domains

None. The specification draws the flags and the arguments over values the masked comparison can match (0x100, 0x800, 0x1F00) next to random words.

### Declarations added or missing

None.

## Wave 4c step K1b

Plan `g4/collision`: 2 functions (`floor_slope`, `surface_kind`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_800963E4` | `PlayerCollision::floor_slope` | 400 | 0 | 0 | 0 |
| `func_80096694` | `surface_kind` | 600 | 0 | 0 | 0 |

### Deviations from the plan

`arccos` needs `func_80013A7C` and `func_80013ABC` in `allow`.

### C lookups

None.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

None.
