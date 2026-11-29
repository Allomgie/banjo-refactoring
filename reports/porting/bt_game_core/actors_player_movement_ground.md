## Findings: bt_game_core::actors::player (wave 4c, step K0-b: movement_ground)

Step K0-b ported 27 of the 29 level-0 functions of `4c/g4/movement_ground.md` and dropped two: the tracker's mode setter, getters and setters (`1E9F060.c`, 15),
the water state's reset and four getters (`1E79FD0.c`, 5) and the climb target's six getters (`1E71B00.c`). `func_800C5BA4` and `func_800C5BC4` (the free and the
defragmentation of the heap block) are dropped by the plan (F2: the tracker is a value of the collision block, D-20) and have no entry. Files: `movement/ground_tracker.rs`,
`water.rs`, `climb_target.rs`. Specifications: `movement_ground_{tracker,water,climb_target}.toml`; adapter `port_tests/src/actors_player_movement_ground.rs`; test
`port_tests/tests/actors_player_movement_ground.rs`. The tracker functions take the tracker itself (the object of the case); every field is decoded and written back.

### Per function

| Original | Rust item | Cases | Traps | Mismatches | Notes |
|---|---|---|---|---|---|
| `func_800C5A10` | `GroundTracker::set_mode` | 305 | 0 | 0 | mode 0 to 4 (closed enum) |
| `func_800C670C` | `GroundTracker::water_found` | 300 | 0 | 0 |  |
| `func_800C6744` | `GroundTracker::floor_flags` | 300 | 0 | 0 |  |
| `func_800C674C` | `GroundTracker::floor_reserved` | 300 | 0 | 0 |  |
| `func_800C675C` | `GroundTracker::floor_normal` | 308 | 0 | 0 |  |
| `func_800C6784` | `GroundTracker::floor_height` | 300 | 0 | 0 |  |
| `func_800C67C8` | `GroundTracker::floor_owner` | 300 | 0 | 0 | the owner word (an AssetRef) round-trips as a pointer |
| `func_800C67D8` | `GroundTracker::water_height` | 300 | 0 | 0 |  |
| `func_800C67E0` | `GroundTracker::water_flags` | 300 | 0 | 0 |  |
| `func_800C67E8` | `GroundTracker::water_triangle` | 300 | 0 | 0 | returns a copy; the adapter returns the record's reference if the copy equals the record |
| `func_800C67F8` | `GroundTracker::floor_colours` | 300 | 0 | 0 |  |
| `func_800C6840` | `GroundTracker::floor_vertices` | 307 | 0 | 0 |  |
| `func_800C68A0` | `GroundTracker::set_probe_top` | 311 | 0 | 0 |  |
| `func_800C68D4` | `GroundTracker::set_wading_floor` | 306 | 0 | 0 |  |
| `func_800C68DC` | `GroundTracker::search_again` | 300 | 0 | 0 |  |
| `func_800C68E8` | `GroundTracker::set_fixed_water` | 318 | 0 | 0 | enable is 0 or 1 (narrowed) |
| `func_800A0E58` | `WaterState::float_depth` | 300 | 0 | 0 |  |
| `func_800A0FCC` | `WaterState::contact` | 300 | 0 | 0 |  |
| `func_800A0FD8` | `WaterState::below` | 300 | 0 | 0 |  |
| `func_800A0FE4` | `WaterState::dived` | 300 | 0 | 0 |  |
| `func_800A0FF0` | `WaterState::reset` | 300 | 0 | 0 |  |
| `func_80098590` | `ClimbTarget::bottom` | 308 | 0 | 0 |  |
| `func_800985B8` | `ClimbTarget::bottom_y` | 300 | 0 | 0 |  |
| `func_80098610` | `ClimbTarget::facing` | 300 | 0 | 0 |  |
| `func_8009861C` | `ClimbTarget::kind` | 300 | 0 | 0 |  |
| `func_80098628` | `ClimbTarget::radius` | 300 | 0 | 0 |  |
| `func_8009864C` | `ClimbTarget::top_y` | 300 | 0 | 0 |  |
| `func_800C5BA4` | – | – | – | – | dropped by the plan (F2): the free of the heap block |
| `func_800C5BC4` | – | – | – | – | dropped by the plan (F2): the defragmentation |

### Mismatches found and fixes

None.

### Deviations from the plan

None. `NO_WATER_HEIGHT` (-19000.0) is declared in `ground_tracker.rs` where the plan puts it.

### C lookups

- All 27 bodies were read (plan unclear on the order of the two lists F10/F11 against the originals, and on the K&R definitions): `func_800C670C` tests the water height against -19000 and returns the found byte (+0x8F); `func_800C6784` raises the floor to 15 below the water when the wading byte is not 0; `func_800C674C` returns an `s16` (sign-extended); `func_800C67E8` returns the address `ground + 0x10`; `func_800C68E8` stores the low byte of its flag word, so the specification draws 0 and 1 (the one caller passes those).
- `func_800A0FF0` (reset): the C stores contact 1, below 0, dived 0 and the depths 50, 70 and -1.0 (the saved float depth is not written).

### Glitch candidates and narrowed domains

No glitch. Narrowed: `func_800C68E8`'s `enable` is 0 or 1 (its one caller); `func_800C5A10`'s mode 0 to 4 (the port's closed enum; every caller passes a literal 1 to 4 or the next mode); the found flags, `keep_water` and `fixed_water` bytes 0 and 1 (the code writes literals or copies a flag).

### Declarations added

`pub const NO_WATER_HEIGHT` in `ground_tracker.rs`.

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

Two functions of the ground tracker (`core2/1E9F060.c`) in `movement/ground_tracker.rs`: `GroundTracker::new` (`func_800C5A38`, the allocation dropped, plan F1) and `GroundTracker::restart` (`func_800C5B84`, the mode set to searching; plan F3). New constant `NO_FLOOR_HEIGHT` (-18000). Specifications: the new `movement_ground_new.toml` (the heap is served; the adapter writes the port's value into a block it allocates and the harness compares the blocks) and an entry in `movement_ground_tracker.toml`; adapter `actors_player_movement_ground.rs` (extended: `new_tracker`, the arm `func_800C5B84`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800C5A38` | `GroundTracker::new` | 20 | 0 | 0 |
| `func_800C5B84` | `GroundTracker::restart` | 300 | 0 | 0 |

### Deviations from the plan

None. The bytes the original leaves to the allocation (keep-water flag, fixed water height, padding) are zero in the served heap and in the port's value.

### C lookups

`func_800C5A38`, for the fields it sets and the ones it leaves.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

None.

## Wave 4c rest

The rest of the plan `4c/g4/movement_ground`: 30 functions of the three TUs `core2/1E9F060.c` (the ground tracker, `movement/ground_tracker.rs`), `core2/1E79FD0.c` (the water state, `movement/water.rs`) and `core2/1E71B00.c` (the climb target, `movement/climb_target.rs`). `func_800C5BA4`, `func_800C5BC4`, `func_800A0E50` and `func_80098530` are dropped by the plan (the blocks are values of the player, D-20). Specifications (generated by the author's scripts, not by hand): `movement_ground_tracker_rest.toml`, `movement_ground_tracker_steps.toml`, `movement_ground_water_rest.toml` (+ `_class5`, `_class10`, which fix the movement class the update asks for at 5 and 10), `movement_ground_climb_target_rest.toml`; adapter `actors_player_movement_ground.rs`, with the helper module `actors_player_movement_ground_world.rs` (and its generated trait impls).

### Per function

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800C5E14` | `GroundTracker::next_mode` | 600 | 0 | 0 |
| `func_800C6704`, `func_800C673C`, `func_800C6754`, `func_800C67D0`, `func_800C67F0` | `GroundTracker::floor_found`, `probe_top`, `wading_floor`, `fixed_water`, `floor_triangle` | 600 | 0 | 0 |
| `func_800C68AC`, `func_800C68CC` | `GroundTracker::set_position`, `set_floor_skip` | 600 | 0 | 0 |
| `func_800C5EB8` | `store_floor_fields` | 600 | 0 | 0 |
| `func_800C5F40` | `store_floor` | 600 | 0 | 0 |
| `func_800C5F8C` | `GroundTracker::store_no_floor` | 600 | 0 | 0 |
| `func_800C5FCC` | `store_water` | 600 | 0 | 0 |
| `func_800C6038` | `GroundTracker::store_no_water` | 600 | 0 | 0 |
| `func_800C6060` | `step_airborne` | 1500 | 0 | 0 |
| `func_800C6320` | `step_grounded` | 1500 | 0 | 0 |
| `func_800C6420` | `step_swimming` | 1500 | 0 | 0 |
| `func_800C65E0` | `update_ground_tracker` | 1500 | 0 | 0 |
| `func_800A1040` | `WaterState::pop_depths` | 1500 | 0 | 0 |
| `func_800A106C` | `WaterState::push_depths` | 1556 | 0 | 0 |
| `func_800A0E64` | `splash` | 1500 | 0 | 0 |
| `func_800A10A0` | `update_water` | 1500 + 800 + 800 | 0 | 0 |
| `func_80098538` | `ClimbTarget::reset` | 1200 | 0 | 0 |
| `func_80098634`, `func_80098640` | `ClimbTarget::surface`, `top_exit` | 1200 | 0 | 0 |
| `func_80098658` | `ClimbTarget::offer_inner` | 10416 | 0 | 0 |
| `func_80098730` | `ClimbTarget::offer` | 10416 | 0 | 0 |
| `func_80098778` | `ClimbTarget::offer_with` | 38064 | 0 | 0 |
| `func_80098840` | `ClimbTarget::release` | 1200 | 0 | 0 |
| `func_800987CC` | `update_climb_target` | 1200 | 0 | 0 |
| `func_800985C4` | `climb_exit_point` | 1200 | 0 | 0 |

### Mismatches found and fixes

- `func_800A0E64`, `func_800A10A0`: the first run left the allowed code at `func_800DC0C0` (the random step under `func_800DC178`); added to `allow` (also `func_800DC178`'s state word `rng_primary`, which the adapter writes back).
- `func_800985C4`: the stub arguments named the prop kinds by the address of the build's data and the out vector by the stack; the original passes references to objects of the case. The kinds are a state block, the vector an input of layout `Vec`.
- The oracle also found the plan's row C2 inexact (`next_mode`): see the deviations.

### Deviations from the plan

- The three steps (`step_airborne`, `step_grounded`, `step_swimming`) and `store_floor_fields` are `pub` (the plan says private, merged): every original has its own oracle entry. `ClimbTarget::offer_inner` is `pub` for the same reason.
- `next_mode` follows the original: water not found: airborne; floor not found: swimming; the surface below the player (`water < position.y`): airborne; then the depth `water - floor_height`: below -20 airborne, above 100 swimming, else grounded. The plan's C2 says "water minus position".
- `store_water` keeps an unused `_world` parameter (the plan's signature).
- New narrow traits (D-4b-5): `WaterEffectsWorld` (`_fxripple_entrypoint_0`, `_fxsplash25d_entrypoint_0`; owner 4d L5) in `water.rs` and `PropSearchWorld` (`_gccubesearch_entrypoint_6`, owner 4d L7; `_gspropctrl_entrypoint_11`, owner 4a) in `climb_target.rs`; the plan wanted the owners' traits, which are not on main.
- `MovementData` (module root `movement.rs`) gains `no_floor_normal`, `climb_props` (new type `ClimbPropList`) and `splash_pitch`; the splash pitch's range is a plain `f32`.
- The spec narrows heights and positions of the tracker to +-300 (water and player of the water update to +-100): the plan's thresholds are all within a hundred units; the specials put fields at the exact thresholds.
- The probe stubs give NULL owners; the owner path is covered by the direct `func_800C5F40` / `func_800C5EB8` entries.
- `_gccubesearch_entrypoint_6` returns a pointer in the original, a `NodePropRef` (16 bits) in the port: the oracle draws it as 0 or 1.
- `func_800A0E64`, `func_800A10A0` and every function of `core2/1E71B00.c`'s climb part are `GLOBAL_ASM`: the contract is read from the assembly, not from decompiled C.

### C lookups

`core2/1E9F060.c` lines 237-545 (the tracker's probes and steps); the assembly of `func_800A0E64`, `func_800A10A0`, `func_80096544`, `func_800964DC`, `func_8009C128`, `func_80098538`, `func_80098658`, `func_80098730`, `func_80098778`, `func_800987CC`, `func_800985C4`, `func_80098840` (the callee argument shapes and the order of the calls).

### Glitch candidates and narrowed domains

None panics. Narrowed: see the deviations (heights and positions). `step_swimming` reads the frame parity through `FrameCounter::masked`, `update_ground_tracker` wraps the search timer from 0 to 255 (`wrapping_sub`), as the original.

### Declarations added or missing

Added: `WaterEffectsWorld`, `PropSearchWorld`, `ClimbPropList`, `MovementData` fields (above). Missing: none.

### Mutation check

Round 1 job file: `scripts/mutants.toml` (162 mutants over the three files, the oracle test `actors_player_movement_ground` and the unit tests `actors::player::movement`). The counts, the survivors and their judgement are in the answer; the report is part of the hashed tree, so the ticket is not named here.

### Gate and oracle runs

- The oracle test was run 9 times until all 30 functions were green (first runs: tracker rest and steps; then water; then climb), then once more after each later edit of the port.
- Unit tests of the crate (`cargo test -p bt_game_core --lib actors::player::movement`) green; new tests in all three modules.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (crate and runner), `cargo doc --no-deps -p bt_game_core` with warnings as errors, `lint_port.py`, `check_mapping.py tree` and `spec_skeleton.py --check` for each new specification are green.
- The whole runner suite (`gate_full.sh 3 --no-stamp`) and the mutation job are reported in the answer.

### Helpers (modules without a specification of their own)

`port_tests/src/actors_player_movement_ground_world.rs` (worlds of the oracle entries; included generated file `actors_player_movement_ground_world_impls.rs`). Not in the fuzz registry.
