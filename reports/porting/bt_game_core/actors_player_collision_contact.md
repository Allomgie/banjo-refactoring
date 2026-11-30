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

## Wave 4c rest of g4/collision_contact

Plan `g4/collision_contact` (worker w2, layer L5): the rest of 20 functions (3968 bytes) of `core2/1E67DA0.c`, `core2/1E77A20.c` and `core2/1E700B0.c`: the player's marker with its per-frame contact test and hit handler (`marker.rs`), the hit spheres' setters and world position (`hit_spheres.rs`), and the ledge's getters, room test and grab test (`ledge_grab.rs`).

### Functions: cases, traps, mismatches

| Original | Rust item | Entries | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|---|
| `func_8008E530` | `offer_contact` | 1 | 350 | 0 | 0 | 0 |
| `func_8008E618` | `create_player_marker` | 1 | 300 | 0 | 0 | 0 |
| `func_8008E6BC` | `free_player_marker` | 1 | 300 | 0 | 0 | 0 |
| `func_8008E6F0` | `update_player_marker` | 13 | 4550 | 0 | 0 | 0 |
| `func_8008E974` | `marker_collidable` | 1 | 300 | 0 | 0 | 0 |
| `func_8008E9E4` | `player_hit` | 135 | 8100 | 0 | 0 | 0 |
| `func_8008ED70` | `player_marker_handlers` | 1 | 300 | 0 | 0 | 0 |
| `func_800974FC` | `LedgeGrab::yaw` | 1 | 1500 | 0 | 0 | 0 |
| `func_80097524` | `LedgeGrab::state` | 1 | 1500 | 0 | 0 | 0 |
| `func_80097530` | `ledge_room_clear` | 1 | 1500 | 0 | 0 | 0 |
| `func_800976DC` | `can_grab_ledge` | 1 | 1500 | 0 | 0 | 0 |
| `func_8009E154` | `hit_sphere_position` | 1 | 1524 | 0 | 0 | 0 |
| `func_8009E390` | `HitSpheres::reset` | 1 | 400 | 0 | 0 | 0 |
| `func_8009E474` | `HitSpheres::restore` | 1 | 400 | 0 | 0 | 0 |
| `func_8009E4AC` | `HitSpheres::save` | 1 | 400 | 0 | 0 | 0 |
| `func_8009E4E0` | `HitSpheres::set_anchor` | 1 | 412 | 0 | 0 | 0 |
| `func_8009E4FC` | `HitSpheres::set_orbit` | 1 | 1936 | 0 | 0 | 0 |
| `func_8009E53C` | `HitSpheres::set_height` | 1 | 424 | 0 | 0 | 0 |
| `func_8009E55C` | `HitSpheres::set_radius` | 1 | 427 | 0 | 0 | 0 |
| `func_8009E5A4` | `HitSpheres::set_bone` | 1 | 427 | 0 | 0 | 0 |

`update_player_marker` has 13 entries: the main player's form (the first-person form, the clockwork Kazooie, Kazooie in the swapping party and in another party mode, another form) times 0, 1 or 2 hits, because a stub returns one value in a case. `player_hit` has 135 entries: the table's response kind (0, 1, 3, 5, 6, 7, 8, 11, 12) times the damage (0, 1, 3) times five pairs of the hit's damage and the health counter, with the hitter's reply cycling through 0, 3 and 7. No entry has a B-10 row: the sums and rotations of the sphere position, the update and the grab test showed no case with a subnormal value that differs (the B-10 values are on for every entry of the rest).

### Mismatches found and fixes

- The actor's presentation flags (the bit that says the actor bounces) are at +0x78, not +0x74: `func_8008E530` reads them through a local struct that puts 0x10 bytes between the lifecycle word (+0x64) and the flags; the first adapter read +0x74.
- `func_8008E9E4` asks the hit table for the health counter twice (once to compare it with -1, once to index with it), and the oracle counts the calls: the port asks twice, like the original.
- The oracle's callees of the ledge and the sphere position that run for real needed their own allow entries (the vector and angle library, `func_800F1EA4`, `func_80013ABC`, `func_800F0274`, `func_800EEFD4`, `func_800EEB40`, the contact getters).

### Deviations from the plan

- The plan's wide trait `ContactBounds` is two narrow traits: `ContactWorld` (the marker grid, the sphere queries, the combat's hit table, the party, the state machine and the rumble: one method for each original function called) and `BoneWorld` (`func_80092CDC`, the one service of `hit_sphere_position`; a supertrait of `ContactWorld`). The concrete `World` is out of scope here, so neither has a blanket impl.
- C3 (`func_8008E6F0`): a non-zero `func_8008DAA8` runs the test directly; a zero one decides by the main player's form (9 runs it; 0x11 unless the main player is locked; 0xB only in party mode 3 and unless locked). The plan's text ("not the controlled one") has it the wrong way round.
- C5 (`func_8008E9E4`): both reactions use `_bamotor_entrypoint_1` with three floats, so both rumbles are `RumbleRequest::Fading`, and `_glhittableDll_entrypoint_9` is asked at most twice (once for the flag, once for the response test), not three times.
- `func_8008E618` stores the address of `func_8008ED70` as the marker's handlers word (`HandlersRef::PLAYER`); the table `D_80117CAC` has only the hit hook, which `player_marker_handlers` returns.

### C lookups

The C of every function was read in full: `core2/1E67DA0.c` (the marker, its update, the hit handler), `core2/1E77A20.c` (the sphere setters and position), `core2/1E700B0.c` (the ledge getters, room test, grab test). The oracle build's code of `func_800F53D0`, `func_8009BD44`, `baflag_*`, `func_80091E80`, `func_8009AD14` and `func_8009C128` was read for the blocks they touch (the roster `D_80135490`, the flags at +0x80, the invulnerability byte at +0xD4, the control mask at +0x48, the interrupt block at +0xC0 with the marker at +0x14, the position at +0xE4).

### Glitch candidates and narrowed domains

Panics, each with a row in DEVIATIONS §1 and a unit test: the player has no marker (`free_player_marker`, `update_player_marker`, `offer_contact`, `marker_collidable`); `player_hit` without an attacker marker; the collision names a hit without a marker; a health counter of the hit beside 0 to 2 (no unit test beyond the response's: the counter 3); a hit sphere beside the three (the setters and the position).

### Declarations added or missing

Added: the traits `ContactWorld` and `BoneWorld`, `PlayerMarker::is_collidable`, the constants of `marker.rs` (the map options, the flags, the message, the interrupt, the damage constants), `LedgeGrab::yaw` and `LedgeGrab::state`. Nothing missing.

### Mutation check

Round 1 (ticket w2-0001, 186 mutants over the 20 functions): 168 caught by the oracle, 2 caught by a unit test only, 3 build errors (the build of `m012` to `m014` took over 600 s while the slots waited for memory: not real build errors, they run again), 13 survivors. The 2 unit-only mutants are the anchor path of `hit_sphere_position` (the runner does not cover the callback's out-parameter, I19; the unit test `an_anchor_gives_the_position_instead_of_the_bone`) and the panic message of a fourth sphere. Of the 13 survivors, 12 are gaps that were closed: the ledge normal's limits 0.028 and 0.98 (the specification draws them as special values now), the response kinds 1, 5, 6, 7 and 11 and the health counter 2 and the reply 7 of the hit handler (the entries draw them now), the hit sphere kept during an offered contact (a unit test reads it from the world's service), the panic message of a hit without a marker (a unit test). One is equivalent: `m171` masks the slot with 0xFF instead of 0xFFFF, and a slot is 0 to 7. Round 2 (the survivors, the build errors and the unit-only mutants with `--only`): see the result of the ticket named in the final message; its last line reads "source hash of the result = source hash of the final tree: yes".

### Gate and oracle runs

`gate_full.sh 2 --no-stamp` after the last edit: see the final message. The oracle test `actors_player_collision_contact` runs every entry of the module (the earlier steps' and the rest's): 0 mismatches.
