## Findings: bt_game_core::subsystems::collision (queries and mover; wave 4b, step rest_collision_resolve, plan g2/collision_resolve.md; core2/1ED4440.c, 1EADCF0.c, and parts of 1E9F060.c and 1EA1DA0.c)

Ported: all 23 functions of the plan's rest. `subsystems/collision/queries.rs`: `func_800FAB50`, `func_800FABF4`, `func_800FACA0`, `func_800FAD68`, `func_800FAE44`, `func_800FAF78`, `func_800FB040`, `func_800FB1B0`, `func_800FB1EC`, `func_800FB2AC`, `func_800FB338`, `func_800FB350`, `func_800FB3C0`, `func_800FB434`, `func_800FB508`, `func_800C5BE4`, `func_800C5CC0`, `func_800C84B0` (F1 to F18). `subsystems/collision/mover.rs`: `func_800D4400`, `func_800D4534`, `func_800D4564`, `func_800D4584`, `func_800D4D5C` (F19 to F22, F29) with the helpers F23 to F28 and the records T6, T7, T9. Also: `actors/player/movement.rs` (D-4b-5): `GroundTrackerRef` and the trait `MovementWorld`.

Files: the Rust above; specifications `collision_resolve.toml` (F1 to F8, F10 to F15), `collision_resolve_path.toml` (F9, with the further overlay `mlspline`; five entries with one map provider whose test answers a fixed sequence, so that the three lines of sight of a case differ), `collision_resolve_probe.toml` (F16, F17), `collision_resolve_kind.toml` (F18, the table read from the build by symbol and offset), `collision_resolve_mover.toml` (F19 to F22, F29) and `collision_resolve_mover_edges.toml` (boundary cases of F22: fixed normals of the stubs and positions built around the thresholds); adapter `port_tests/src/subsystems_collision_resolve.rs` and test `port_tests/tests/subsystems_collision_resolve.rs` (runner repository); fragments under `integration/`.

### Per function

All oracle entries run 600 cases (the `_off` entry too), 0 mismatches. "B-10" means the entry carries `b10`: with the special values on a subnormal intermediate differs (checked: 7 of 600 cases of `func_800D4584` differ without the field, and each differing case holds a value of about 1e-38).

| Original | Rust | Cases and traps | Mismatches |
|---|---|---|---|
| `func_800FAB50` | `segment_hit_with_margin` | registry of 0 to 8 entries; hit, miss; margin 0, negative | 0 (B-10) |
| `func_800FABF4` | `raised_segment_hit_with_margin` | as above, lift | 0 (B-10) |
| `func_800FACA0` | `snap_to_ground` | normal y below 0 with and without the two-sided bit | 0 |
| `func_800FAD68` | `push_out` | snap on and off, sphere hit and miss | 0 (B-10) |
| `func_800FAE44` | `push_out_from` | as above | 0 (B-10) |
| `func_800FAF78` | `slide_along` | | 0 |
| `func_800FB040` | `slide_along_sideways` | renew on and off, side from the state; traps `float_to_int` (none drawn) | 0 (B-10) |
| `func_800FB1B0` | `line_of_sight_hit` | | 0 |
| `func_800FB1EC` | `visible_path_parameter` | paths of 2 to 10 points, subtypes 0 to 2, t from -0.5 to 1.5 | 0 (B-10) |
| `func_800FB2AC` | `snap_to_map` | | 0 |
| `func_800FB338` | `surface_below` | | 0 |
| `func_800FB350` | `surface_at` | | 0 |
| `func_800FB3C0` | `short_sweep_hit` | radius 0, 1, 38; the points' distance at and around the radius | 0 |
| `func_800FB434` | `raised_sweep_hit` | | 0 (B-10) |
| `func_800FB508` | `copy_triangle` | | 0 |
| `func_800C5BE4` | `probe` | skip 0x1F00 (map alone) and other values | 0 |
| `func_800C5CC0` | `probe_in_steps` | spans of 0, 250, 500, 501, 1000, 2000, both directions | 0 |
| `func_800C84B0` | `surface_kind` | all 32 materials with and without bit 17, the table's 17 pairs from the build | 0 |
| `func_800D4400` | `snap_to_tracked_ground` | both forms of the state; floor height at 0, +-5, +-30 and a unit around them; floor normal y 0.432 and 0.9 | 0 |
| `func_800D4534` | `contact_vertices` | with and without a triangle | 0 |
| `func_800D4564` | `store_contact_vertices` | | 0 |
| `func_800D4584` | `resolve_move` | both forms; ground tracker non-NULL or NULL; `contact_count` 253 to 255 (wrap); mover off | 0 (B-10) |
| `func_800D4D5C` | `refresh_tracker` | both forms | 0 |

### Traps and domains

- Calls through NULL panic with a message of their own: `refresh_tracker: the mover state has no refresh hook` and `…: the mover state has no ground tracker` (the original calls through the NULL word; the plan says so for the refresh hook). No DEVIATIONS row: they are the plan's decided domain.
- `visible_path_parameter` panics for a path of fewer than two points (`spline_path::position`).
- `slide_along_sideways` panics where the sine table stops the console (`vec3::rotate_y`); no caller in the game.
- No glitch candidates found.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F22 | `resolve_move` takes `previous: &mut Vec3` (the plan: `&Vec3`) | the original pushes the previous position out (`func_800FAE44` writes it, snapped to the ground) and starts every pass from it, so the caller's buffer holds the pushed position after the call | the C writes `prev_pos` through `func_800FAE44`; the oracle compares the input vector after the call |
| 5 (R-reach), F1 to F18 | the functions have the narrowest bound each needs: `CollisionEnv` (providers' queries), `GeometryWorld` (F10 to F12, F20), `CollisionState` (F7, F18); `ResolveEnv` (`CollisionEnv + MovementWorld + ProgressWorld`) is declared in `mover.rs` | a caller needs no more than the function does | none needed |
| N3 | `SurfaceFlags::material` is not added to `world/spatial.rs` (another plan's file): a private `material_of` takes bits 12..8; `WATER_KIND` is `SurfaceFlags::WATER_SURFACE` (as K0-D) | no edit of another plan's file | K0-D's report |
| T6 | `MoverState<W>` has `Clone`, `Copy` and `Default` (hand-written: no bound on `W`) | the mover works on a copy of the state (see below) | unit tests |
| T9, F19, F21, F22, F29 | each function reads the state into a working copy (`StateCell`), publishes it before the hooks and the tracker's calls, reads it again after the tracker's update, and writes it back at its end, for both forms of `MoverAt` | the plan's protocol (T9) | the oracle runs both forms against one original |
| F3 | the unused second argument is named `_unused` | the compiler | none |

Missing declarations: none. **Added (D-4b-5): `GroundTrackerRef` and the trait `MovementWorld` (a trait of 4c, which did not exist on main) in `actors/player/movement.rs`**, with eight required methods (no default bodies): `tracker_floor_height` (`func_800C6784`), `tracker_floor_normal` (`func_800C675C`), `tracker_step_height` (`func_800C673C`), `set_tracker_position` (`func_800C68AC`), `set_tracker_skip` (`func_800C68CC`), `update_tracker` (`func_800C65E0`), `mover_state` and `set_mover_state` (APPLY_DECISIONS #8). No existing trait gets a method, so no stub macro or test world needed a change. 4c's group may have named the same trait elsewhere: the coordinator merges. No change to code on main.

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| all 23 | read in full at the start (the [D] sites F1, F6, F9, F13, F21, F29 and the 197-line `func_800D4584` need it) | `func_800D4584` writes `prev_pos` (the deviation above); the early test restores the end from the copy made before it, and runs the margin segment a second time if the end's height moved by at least the tracker's step height less one; `func_800D4564` and `func_800D4D5C` are K&R forms as the plan says; the repeated-contact branch and the falling-wall branch can leave `pass->tri` NULL (the port keeps `Option`) |

### Findings

- **\[G, reachable\]** `func_800FB338`, `func_800FB350`: never find a surface (G4); reproduced; row in `integration/deviations.md`.
- **\[D\]** `func_800FAB50`, `func_800FB3C0`, `func_800D4564`, `func_800D4D5C`, `func_800D4584`: K&R calls and the written previous position; rows in `integration/decomp_notes.md`.
- **\[E\]** The vertices of the last hit (`func_800AAD28`, `world::spatial`) are returned by `GeometryWorld::last_hit_vertices`; the port stores them into the state or a pass's record. In the oracle `func_800AAD28` runs for real and its source block `D_80127938` is a state word, because a stub could not tell the state's vertices from a local of the frame in its logged out-pointer. It is a pure copy of that block. A reviewer should confirm this reading of R-7.4.
- **\[A\]** A triangle is identified by `TriangleHit` equality (index in its list and the record) where the original compares pointers (O14). The oracle's stubs return one triangle per case, so a case sees one triangle or none; the third pass's combined normal (a contact that returns after another) is checked by unit tests only (`a_contact_that_returns_after_another_takes_the_combined_normal`, `the_combined_normal_is_the_normalised_sum`).
- **\[A\]** The refresh hook and the tracker's update are stubs that write five bytes of the state (an inout struct `StateWrites`: skip, old on-ground byte, `stuck`, contact count, `on_ground`); in half of the player-form cases the tracker is the state itself, so the update writes into the block the port reads again (T9's order of write-backs is compared). A hook that writes elsewhere is not modelled.
- **\[A\]** The marker-hit hook's argument is the state's address in the original and `hook_argument` in the port; the adapter sets it to the state's reference, so the stored word is compared.
- **\[Q\]** 4c's plan `g4/collision.md` asks 4b-2 for `CollisionWorld::resolve_move` and `refresh_tracker` as service methods (Q-4c4-3); the plan of this unit does not list them, so they are not added. The free functions take `MoverAt` and are what a world method would call.
- **\[Q\]** `CollisionEnv` still has `CubePropsQueries` (K0-world); the adapter's world implements its three methods until the collision plan's rest replaces them by direct calls.
- Functions without a caller: `func_800FAD68` (`push_out`) and `func_800FB040` (`slide_along_sideways`): ported and verified, doc ends with "No caller in the game".

### Deferred entries closed

None (no entry named these functions).

### Verification

The player form's refresh hook reads the block as the port last wrote it (a mutant that dropped the write-back before the hook survived until the contact count joined the written bytes). Oracle runs until green: queries 5, path 2, probes 1, kind 1, mover 3 (plus two more for the hooks' writes and the sequences, and one for the boundary entries). The module's unit tests: four in `mover.rs`. The mutation check: the ticket, the counts and the result path are in the final answer (this report is in the hashed tree).

### Mutation notes

Mutants judged equivalent (carried as `expect = "equivalent"` with their reason in `scripts/mutants.toml`): the `<` against `<=` at an assignment of the same value (`snap_to_ground`, the two slides), a span of 0 in `probe_in_steps`, the normalisation before a sign test (`early_check`), the restatement of an empty record, the direction of the ray in the slope correction, the restart of `pass.from` (it is the previous position already), the hit hook's argument (set and cleared within the call, read only by the stubbed probes), and the equality of a computed height difference with 0.01. Mutants that only a unit test sees (`caught-unit`): the combined normal of the third pass and the decision to push out of the triangle, which need two different triangles from one stub (a stub answers the same in every call, I17).
