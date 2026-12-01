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

## Wave 4c rest

Plan `g4/collision`, rest of the unit: 34 functions of `core2/1E6F080.c` (3304 bytes). Of the plan's 59 originals 22 were on main already (the getters and forwards of steps K0-b, K1a, K1b) and three are dropped with D-20 (`func_80095790`, the block's size; `func_80095C10`, the tracker's free; `func_80096728`, its defragmentation: the tracker is a value of the block).

Files: `actors/player/collision.rs` (the narrow trait `CollisionBounds`, the setters of the block, the hooks of the mover state, `skip_in_map_b8`, `set_ground_medium`, `touches_wall`, `approach`, `set_collision_mode`, `reset_collision`, `update_collision` with its five steps, `refresh_tracker_only`, `Player::hold_on_climb_target`) and `actors/player/collision/queries.rs` (the rest of the block's getters and the forwards to the tracker, `Player::height_above_floor{,_or_water}`).
Specifications: `collision_rest_{block,world,mode,climb,update}.toml` (generated by `scripts/gen_specs_collision.py`; the block is decoded whole into the port's `PlayerCollision`, its tracker with it, and written back whole). Adapter: `port_tests/src/actors_player_collision_rest.rs` with its world `..._rest_world.rs`; test `tests/actors_player_collision_rest.rs`. The ledge grab's two functions and the state timer run for real (the leave and the enter of the mode 7), the tracker's own functions, the position, the physics, the yaw, the water, the climb target, the flags and the control mask too; the mover (`func_800D4584`, `func_800D4D5C`), the ledge grab's update, the three entry points of the hit spline, the queries' switch, the section lookup, the may-move test, the surface kind, the standing-on message, the map and the sphere test are stubs.

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_80095798` | `Player::hold_on_climb_target` | 600 | 0 | 0 | 0 |
| `func_80095898` | `PlayerCollision::keep_position` | 300 | 0 | 0 | 0 |
| `func_800958A4` | `touches_wall` | 340 | 0 | 0 | 0 |
| `func_8009590C` | `PlayerCollision::set_probe_top` | 309 | 0 | 0 | 0 |
| `func_80095964` | `PlayerCollision::skip_water_surfaces` | 304 | 0 | 0 | 0 |
| `func_800959C8` | `PlayerCollision::set_size` | 381 | 0 | 0 | 0 |
| `func_800959FC` | `PlayerCollision::set_skip` | 303 | 0 | 0 | 0 |
| `func_80095A08` | `PlayerCollision::set_skip_bits` | 320 | 0 | 0 | 0 |
| `func_80095A40` | `PlayerCollision::reset_size` | 300 | 0 | 0 | 0 |
| `func_80095A64` | `clear_standing_on` | 300 | 0 | 0 | 0 |
| `func_80095A6C` | `record_standing_on` | 300 | 0 | 0 | 0 |
| `func_80095A74` | `skip_in_map_b8` | 304 + 304 (2 entries) | 0 | 0 | 0 |
| `func_80095AD0` | `reset_collision` | 300 | 0 | 0 | 0 |
| `func_80095C34` | `approach` | 375 | 0 | 0 | 0 (B-10) |
| `func_80095C94` | `update_collision` | 4000 | 0 | 0 | 0 (B-10) |
| `func_800961A0` | `PlayerCollision::set_keep_position` | 307 | 0 | 0 | 0 |
| `func_800961AC` | `set_collision_mode` | 313 | 0 | 0 | 0 |
| `func_80096254` | `PlayerCollision::set_medium` | 304 | 0 | 0 | 0 |
| `func_80096260` | `set_ground_medium` | 300 + 300 + 300 (3 entries) | 0 | 0 | 0 |
| `func_800962B0` | `PlayerCollision::set_wading_floor` | 306 | 0 | 0 | 0 |
| `func_800962D4` | `Player::height_above_floor` | 300 | 0 | 0 | 0 |
| `func_8009630C` | `Player::height_above_floor_or_water` | 300 | 0 | 0 | 0 |
| `func_80096388` | `PlayerCollision::mode` | 300 | 0 | 0 | 0 |
| `func_80096500` | `PlayerCollision::clamped` | 300 | 0 | 0 | 0 |
| `func_80096530` | `PlayerCollision::hit_three_times` | 300 | 0 | 0 | 0 |
| `func_800965C8` | `PlayerCollision::active` | 300 | 0 | 0 | 0 |
| `func_800965E0` | `PlayerCollision::floor_colours` | 302 | 0 | 0 | 0 |
| `func_80096604` | `PlayerCollision::floor_vertices` | 308 | 0 | 0 | 0 |
| `func_8009664C` | `PlayerCollision::floor_reserved` | 300 | 0 | 0 | 0 |
| `func_80096670` | `PlayerCollision::floor_owner` | 300 | 0 | 0 | 0 |
| `func_800966E0` | `PlayerCollision::water_triangle` | 300 | 0 | 0 | 0 |
| `func_80096704` | `PlayerCollision::restart_tracker` | 300 | 0 | 0 | 0 |
| `func_80096768` | `refresh_tracker_only` | 300 | 0 | 0 | 0 |
| `func_8009679C` | `PlayerCollision::search_again` | 300 | 0 | 0 | 0 |

The entries of `func_80096260` differ in the surface kind the stub answers (0x18, another one, a drawn one), those of `func_80095A74` in the map (0xB8, another one).

### Mismatches found and fixes

None in the port. The runs of the specifications showed differences only in the specifications and the adapter:

- missing `allow` entries (the trig and vector helpers behind the climb hold and the update, `func_800F13F0` and `func_800F0E00` behind `approach`);
- the update reads the climb target and the yaw (mode 5): the update's `PlayerState` layout names them;
- the adapter wrote the whole state timer block back, which turned the undeclared random bytes of the other timers into 0 or 1: it decodes and writes the ledge timer (index 7) only;
- the hit hook's marker is an object of the case (`Marker*`), not a scalar word;
- `approach` and `update_collision` differ from the original only with a B-10 value (see below).

### Deviations from the plan

- The plan composes the update's bound from existing traits (`CollisionWorld`, the mover's `ResolveEnv`, the ledge grab's and the hit spline's worlds). The port has one narrow trait instead, `CollisionBounds` (14 methods, each one callee of the original: `func_8008E454`, `func_800BEAAC`, `func_800CB840`, `func_800CB870`, `func_800D4584`, `func_800D4D5C`, `func_800978A4`, `_bahitspline_entrypoint_0`, `_bahitspline_entrypoint_1`, `_bahitspline_entrypoint_2`, `func_800C84B0`, `func_8010114C`, `func_800EA05C`, `func_800C6C94`), so that the oracle can stub the mover and the leaves one by one. The concrete world forwards each method to the mover (`resolve_move`, `refresh_tracker`), the ledge grab and the hit spline.
- `touches_wall` asks the sphere test through `CollisionBounds::sphere_touches` (the original's `func_800C6C94`, which answers a pointer or NULL), not through `CollisionWorld::sphere_hit`.
- The hit spline's three entry points (`enter`, `update`, `leave`) are called through the world; the free functions `enter_hit_spline` and `update_hit_spline` of step K0-b stay as they are (the concrete world calls them).
- The original's second write of the sweep's size from its targets in the set-up (after `func_80095A40`), and of the stuck and contact-count bytes in the modes 2, 6 and 10 (the update's start has cleared them), are redundant and left out.
- `refresh_tracker_only` (`func_80096768`) is public (the plan: private) and `approach` (`func_80095C34`) is public: the oracle reaches them.
- The mover's stub writes the three bytes the sweep reports (stuck, contact count, on ground) and the two positions. The mover state's `contact` and `standing_on` stay none in the oracle: a stub cannot hand out a triangle or the marker the player stands on. The copy of the contact triangle, the message to the actor the player stands on, the links the set-up makes in the port's own fields (`ground_tracker`, `hook_argument`: not in the image), the hooks as values and the edge of one degree of the climb hold are covered by unit tests of the port (`collision.rs`, a test world that implements `CollisionBounds`).
- The hooks of the mover state are `fn` fields of the block in the specification (the symbols `func_80095A6C` and `func_80095A64` as tokens); the hit hook's argument (the slot) is the port's own, the original's second argument is the state pointer.
- The setters take the port's names: the original names the first float of `func_800959C8` the radius and the second the height; the first goes to +0x64/+0x04 (`lift`), the second to +0x68/+0x08 (`radius`), as in plan N1.

### C lookups

`core2/1E6F080.c`: every function of the table (the reads and writes of the block, the order of the update's calls, the switch of the modes, the literals 56, 80, 35, 1, 0x400005, 0x18, 0xB8, 0x91), `func_800961AC`'s switch (the original's call of `func_80097858` and `func_8009788C` without or with the player), `func_80096768`; `core2/1E9F060.c`: the tracker functions the forwards call (`func_800C5A10`, `func_800C5A38`, `func_800C5B84`, `func_800C674C`, `func_800C6784`, `func_800C67C8`, `func_800C67E8`, `func_800C67F8`, `func_800C6840`, `func_800C68A0`, `func_800C68D4`, `func_800C68DC`).

### Glitch candidates and narrowed domains

- `func_80095964`, `func_80095A6C`, `func_80096768` are declared with a result (`s32` or `int`) and return nothing: the register is whatever the callee left. The port returns nothing and the specification does not compare a result.
- `func_80096500` and `func_8009650C` read a `char`; the specification draws 0 or 1 for the bytes the code writes as 0 or 1 (`clamped`, `below_water`, `active`), so that a byte of 2 or 255 is not read through the sign.
- `func_800961A0` stores the low byte of its word (`keep_position`), as does `func_800962B0` (`wading_floor`): the specification draws words past 255.
- The medium is the closed enum 1 to 4 (the setter's callers pass literals); the specification draws 1 to 4.
- `func_80095A40` computes its first argument through an unsigned cast of 80.0: no effect.
- B-10: `approach` with a current value and a step within a factor of two of the smallest normal float (the console flushes the sum), and `update_collision` with a coordinate just above the smallest normal float (a quotient inside the climbing mode's angle helpers is infinite on both sides; the console stops with a float trap, the port with the panic of `truncate_to_i32`, which the harness reports as different endings). Both functions carry a `b10` reason; every differing case holds such a value.

### Declarations added or missing

New narrow trait: `CollisionBounds` (see above). No entry in `types.toml`, no deferred entry: every function of the table is on main or dropped.

### Mutation check

One job over the operator mutants of the functions of the table (comparisons, arithmetic, literals, negated conditions, dropped statements) and hand-written mutants for what operators do not reach (constants, wrong fields of the getters, the wrong tracker call of a forward, a dropped leave or enter of a mode, the wrong bit of the skip mask). The oracle targets run per original through the switch `ACTORS_PLAYER_COLLISION_REST_ONLY`; the unit tests of the module run for the survivors. The result is in the final report of the unit.
