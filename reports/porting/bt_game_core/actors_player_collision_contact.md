## Findings: bt_game_core::actors::player (wave 4c, step K0-b: collision_contact)

Step K0-b ported 11 of the 13 level-0 functions of `4c/g4/collision_contact.md` with a body and two empty entry points: the player marker block's getters, setter and two collision switches (`1E67DA0.c`: `func_8008E92C`, `E938`, `E944`, `E95C`, `E9A0`, `E9AC`), the hit sphere radius
(`1E77A20.c`: `func_8009E138`), the entry points `bahitspline_entrypoint_1` and `_2` (`hitspline.c`, empty) and the ledge probe's `func_800967C8`, `func_8009700C`, `func_800970A4` and the entry `func_8009788C` (`1E700B0.c`).
Files: `collision/marker.rs`, `hit_spheres.rs`, `hit_spline.rs`, `ledge_grab.rs`. Specifications: `collision_contact_{marker,hit_spheres,hit_spline,ledge_grab}.toml`; adapter `port_tests/src/actors_player_collision_contact.rs`
(with the two stub worlds `EdgeWorld`, `CastWorld`); test `port_tests/tests/actors_player_collision_contact.rs`.

### Per function

| Original | Rust item | Cases | Traps | Mismatches | Notes |
|---|---|---|---|---|---|
| `func_8008E92C` | `PlayerMarker::hit_sphere` | 300 | 0 | 0 |  |
| `func_8008E938` | `PlayerMarker::marker` | 300 | 0 | 0 |  |
| `func_8008E9A0` | `PlayerMarker::set_carried_item` | 305 | 0 | 0 |  |
| `func_8008E9AC` | `PlayerMarker::carried_item` | 300 | 0 | 0 |  |
| `func_8008E944` | `PlayerMarker::set_collidable` | 300 | 0 | 0 | the oracle tests the block method the world function calls [A] |
| `func_8008E95C` | `PlayerMarker::set_collidable` | 300 | 0 | 0 | the oracle tests the block method the world function calls [A] |
| `func_8009E138` | `HitSpheres::radius` | 303 | 0 | 0 | sphere 0 to 2 |
| `bahitspline_entrypoint_1` | `enter_hit_spline` | 50 | 0 | 0 |  |
| `bahitspline_entrypoint_2` | `update_hit_spline` | 50 | 0 | 0 |  |
| `func_8009788C` | `LedgeGrab::enter` | 1500 | 0 | 0 |  |
| `func_800967C8` | `test_wall_edge` | 1500 | 0 | 0 | stub func_800BEE40; a second entry draws the tie |
| `func_8009700C` | `floor_below` | 1600 | 0 | 0 | stub func_800C6A7C |
| `func_800970A4` | `side_blocked` | 1510 | 0 | 0 | stub func_800C6A7C |

### Mismatches found and fixes

None in the port.

### Deviations from the plan

- `disable_marker_collision` and `enable_marker_collision` (`func_8008E944`, `func_8008E95C`) are one-line wrappers over a new block method `PlayerMarker::set_collidable(&self, markers: &mut Markers, collidable: bool)` (not in the plan). Evidence: no test world can hold a `Player<W>`: K0-D declared no constructor and `Player<W>` has 86 blocks, 40 of which have no `Default`, owned by other plans; the oracle therefore compares the block method (the logic: which marker, which bit), and the two world functions are an untested one-liner each \[A\].
- `test_wall_edge` is bounded by `GeometryWorld` and `floor_below`, `side_blocked` by `CollisionWorld` (narrower than the plan's `ContactBounds`); the plan's `LedgeHits` is declared with a `LedgeHit` record and the public constant `LEDGE_HIT_CAPACITY` (10).

### C lookups

- `func_800967C8` (plan unclear: its row gives the summary only): the C was read for the order of the tests (the ray against the wall, the plane, `along`, the map's path test with the limit 0.028, the distance against the first record's) and for the record layout (0x34 bytes: distance, start, end, normal, point).
- `func_8009700C`, `func_800970A4`: the C was read for the skip mask 0x420025 and the segments.
- `func_8008E9A0`: the assembly (`lw t6,12(a0); sw a1,4(t6)`) shows the store of the word at +4.
- `func_8009788C`: the C stores 1 at +0x24 and +0x26.

### Glitch candidates and narrowed domains

- `LedgeHits::push` panics with "ledge hit list full" at the eleventh edge at the same distance (the original writes beside the scratch list `D_80126E30`): glitch candidate, `integration/deviations.md`; unit tests.
- `HitSpheres::radius` panics with "hit sphere N is beside the three spheres" for N above 2: glitch candidate; the specification draws 0 to 2.
- `PlayerMarker::set_collidable` panics with "the player has no marker to switch the collision of (the original reads through NULL)": glitch candidate.
- Narrowed: `hit_sphere` is -1 to 2; the scratch list's count is 0 to 9 (the port's capacity is 10: a count of 10 then a tie would be the panic).

### Declarations added

`LedgeHit`, `LedgeHits`, `LEDGE_HIT_CAPACITY` (`ledge_grab.rs`); `PlayerMarker::set_collidable` (`marker.rs`).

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

Five functions: `Player::hit_sphere_radii` (`hit_spheres.rs`), `push_out_of_spline` (`hit_spline.rs`), and in `ledge_grab.rs` `nearest_wall_edge`, `headroom_clear` and `Player::leave_ledge_grab`. Specifications (new): `collision_contact_hit_sphere_radii.toml`, `collision_contact_hit_spline_push.toml`, `collision_contact_ledge_nearest.toml`, `collision_contact_ledge_k1a.toml`; adapter: the new `actors_player_collision_contact_k1a.rs` (hooked into `actors_player_collision_contact.rs`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_8008E4B8` | `Player::hit_sphere_radii` | 400 | 47 | 0 |
| `bahitspline_entrypoint_0` | `push_out_of_spline` | 600 | 0 | 0 (1 B-10) |
| `func_80096ACC` (with `func_80096DD4`) | `nearest_wall_edge` | 1564 | 0 | 0 |
| `func_80097104` | `headroom_clear` | 602 | 0 | 0 (7 B-10) |
| `func_80097858` | `Player::leave_ledge_grab` | 600 | 0 | 0 |

### Deviations from the plan

- `func_80097104`: the decomp types its first argument as a struct whose word at +0x98 is the ledge grab; the first vector read through it is the ledge's direction (confirmed by the oracle). The port reads `ledge_grab.direction` and `physics.velocity()` of the player in the slot.
- `func_80096ACC`: the scratch triangle buffer `D_80126D20` is the floor query's output (stub `func_800BED70` moves a cursor local); the specification draws the cursor over 0 to 8 triangles (a cursor that is not a multiple of 18 counts the partial triangle, as the original's loop does). The port gets the triangles through `GeometryWorld::gather_map_floor_triangles`. The list `D_80126E30` is a local of the port and not a state of the specification.
- `hit_sphere_radii` returns the three numbers; the original returns the list's address (the adapter maps it).

### C lookups

`func_80096ACC`, `func_80097104`, `func_80097858`, `func_8008E4B8` and the decomp's `State97104` (the player's first word at +0x98).

### Glitch candidates and narrowed domains

`hit_sphere_radii` panics (float trap) for a radius outside the integer range, as the original stops (the specification draws 3e9; `traps = "float_to_int"`). The eleventh tied wall edge writes beside the original's scratch list: the port panics (`ledge_grab` unit tests; no random case ties ten edges). B-10: the sums near zero in `push_out_of_spline` and `headroom_clear` (`b10` keys; the callers pass world coordinates).

### Declarations added or missing

None.

## Wave 4c step K1b

Plan `g4/collision_contact`: 5 functions (`hit_sphere_list`, `probe_sides`, `probe_ledge`, `update_ledge_grab`, `nearest`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_8008E9B8` | `Player::hit_sphere_list` | 400 | 55 | 0 | 0 |
| `func_80096DD4` | `nearest_wall_edge` | 1264 | 0 | 0 | 0 |
| `func_80096E30` | `probe_sides` | 1248 | 0 | 0 | 0 |
| `func_800972BC` | `probe_ledge` | 1200 | 0 | 0 | 0 |
| `func_800978A4` | `update_ledge_grab` | 1200 | 0 | 0 | 0 |

### Deviations from the plan

The ledge record: +0x0C is the edge point, +0x18 the hang point (computed). The `b10` key is needed for `probe_sides` and the others.

### C lookups

None.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

`EdgeProbe`, `LedgeBounds`.
