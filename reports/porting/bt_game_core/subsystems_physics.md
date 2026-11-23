## Findings: bt_game_core::subsystems::physics::carry and ::push_out (step `rest_physics`, wave 4b; from core2/1EB2130.c, core2/1EC3810.c, core2/1EE5DF0.c)

The rest of `g2/physics.md` (the plan has no core). The brief names 24 functions; 22 are ported, `func_800D88C0`
is dropped and `func_800D8F40` is moved, both as the plan says (F3, F10). Specification
`verification/specs/bt_game_core/subsystems/physics.toml` (28 entries, 400 cases each, 11,200 cases), adapter
`port_tests/src/subsystems_physics.rs` with the helper `subsystems_physics_world.rs` (the port's world, the pool and
carry codecs), oracle test `port_tests/tests/subsystems_physics.rs`.

### Ported

`subsystems/physics/carry.rs` (plan F1 to F15) and `subsystems/physics/push_out.rs` (F16 to F22):

| Original | Rust | Plan |
|---|---|---|
| `func_800D8870`, `func_800D8898` | `init_surface_attachments`, `free_surface_attachments` | F1, F2 |
| `func_800D88F8`, `func_800D8954` | `acquire_surface_attachment`, `release_surface_attachment` | F4, F5 |
| `func_800D8988` | `attachment` (G6) | F6 |
| `func_800D89C8` | `rebuild_attached_point` | F7 |
| `func_800D8B80` | `attach_point` (helper `triangle_corners`, F9) | F8 |
| `func_800EA370`, `func_800EA3A0` | `clear_carry_slots` | F11 |
| `func_800EA390`, `func_800EA398` | `init_carry`, `free_carry` | F12 |
| `func_800EA400` | `carry_contact` | F13 |
| `func_800EA45C`, `func_800EA51C` | `record_carried_players`, `move_carried_players` | F14, F15 |
| `func_8010C788` | `push_players_out_of_cylinder` | F16 |
| `func_8010C820` | `push_players_out_of_actor_column` | F17 |
| `func_8010C878`, `func_8010C93C` | `push_players_out_of_actor` | F18 |
| `func_8010C908` | `push_players_out_of_actor_scaled` | F19 |
| `func_8010C964` | `push_main_player_out_of_actor_sphere` | F20 |
| `func_8010D690` | `push_players_out_of_actor_sphere` | F21 |
| `func_8010D6E0` | `push_players_out_of_sphere` | F22 |

Not ported, as the plan says: `func_800D88C0` (the pool's defragmentation, dropped, D-20, F3) and `func_800D8F40` (returns
the address of the hit table `D_8012C030`; the table and the getter go to `combat::hit_table`, L9's, F10, Q-4b2-16; the
type `combat::hit_table` is not on main). The bound `PhysicsEnv` is a trait with a blanket impl over
`PhysicsState + ActorWorld + EngineWorld + ModelWorld + FrameworkWorld + PlayerWorld + PartyWorld`.

### Missing service methods declared (D-4b-5)

Grepped on main first (none existed; 4c's names where its plan has them):

| Method | Trait | Original | Needed by |
|---|---|---|---|
| `push_out_of_cylinder` | `PlayerWorld` | `func_800F4EC8` | F16 |
| `push_out_of_sphere` | `PlayerWorld` | `func_800F4F34` | F22 |
| `push_main_player_out_of_sphere` | `PlayerWorld` | `func_8008FB58` | F20 |
| `can_be_interrupted` | `PlayerWorld` | `func_800F682C` | F22 |
| `slot_of_transformation` | `PartyWorld` (`actors/player/party.rs`) | `_plsu_entrypoint_1` | F16 |
| `vertex_list_of` | `FrameworkWorld` | `func_80103C94` (`vertices_of`) | F14, F15 |

Each is required, with a doc naming the original and its owner. Stubs: `unreached_player_push_outs!` in the crate's
`test_stubs.rs` and in the runner's `framework_stubs.rs` (called from `unreached_player_gates!` in both, so that every
world that has the gates has the pushes), an explicit stub in the worlds that list the methods themselves (the crate's
`dialog.rs` test world; the runner's `subsystems_cheats`, `subsystems_cutscene`, `subsystems_dialog`,
`subsystems_effects_world`, `subsystems_timers_world` worlds), `vertex_list_of` in the 11 `FrameworkWorld` impls (the
crate's `progress.rs`, `cutscene.rs`; the runner's `world_manager/traits.rs`, `world_mesh_fx/world.rs`,
`world_spatial_grid/traits.rs`, `subsystems_progress.rs`, `subsystems_ui_world.rs`, `subsystems_effects_world.rs`,
`subsystems_cutscene.rs`, `subsystems_collision_volumes/area.rs` twice) and `slot_of_transformation` in the two `PartyWorld`
impls (`world_manager/traits.rs`, `world_transit_world.rs`). The test worlds of other adapters that reach none of them
have `unreachable!` bodies. `vertex_list_of` returns an owned `VertexList` (a copy of the list the handle names), not
the plan's `VertexBufferRef`: the carry code holds the world's matrix stack and the physics state while it reads three
vertices, which a borrow of the list would block; the handle of 4a has no reader of single vertices.

### Verification

`physics.toml`: `callees = "function"`; stubs for the players (`func_800F54E4`, `func_800F8B88`, `_plsu_entrypoint_1`,
`func_800F4EC8`, `func_800F6438`, `func_800F682C`, `func_800F4F34`, `func_8008FB58`, `func_800F5A00`, `func_800F8418`)
and for the carrier's vertex list (`func_80103C94`, one named object); the free list, the matrix stack, the vector
helpers, `func_80106790` and the framework's sphere (`func_80103F38` over a measured actor) run for real.

| Entry | Cases and traps |
|---|---|
| `func_800D8870`, `func_800D8898` | pool present or none; the heap's alloc and free are compared |
| `func_800D88F8` | pool of 1 to 8 slots, no free slot in a third of the cases (the growth by ten: new block, old freed) |
| `func_800D8954`, `func_800D8988` | block 1 to 5 (of a pool of 6 to 9), record 0 to 3; the answer of `func_800D8988` is the record's place in the pool |
| `func_800D89C8` | active record in three quarters of the cases; the position on the tolerance (0.1, equal rebuilds), one float above, 0.05, 0.1 below and random; scale 1 and 0.25 to 4 |
| `func_800D8B80` | random, repeated-vertex (degenerate), collinear, normal exactly 100000 and beyond 100000, large edges; a yaw the matrix stack stops at (1e12, infinity) in a tenth of the cases (50 traps compared: the partial writes of the record, the stack) |
| `func_800EA370`, `func_800EA3A0` | slots with carriers and triangles cleared |
| `func_800EA390`, `func_800EA398` | empty |
| `func_800EA400` | one marker and one triangle, slot 0 to 7 |
| `func_800EA45C`, `func_800EA51C` | up to three carriers with a pose and a block, carriers in a random set of slots 0 to 3; the move: the player's position on the record's point (half), 0.05 off or beyond |
| `func_8010C788` (two entries: party mode 3 and 1) | slots of the stubs (negative partner included) |
| `func_8010C820`, `func_8010C878`, `func_8010C93C`, `func_8010C908` | actors with a model radius of 0 (a fifth), the integer wrap of the radius plus 30 |
| `func_8010C964`, `func_8010D690`, `func_8010D6E0` | measured actors, collision scales 0 to 512, the ignored hit sources, players present or not and interruptible or not |

0 mismatches in 11,200 cases. Unit tests in `carry.rs` (15): the glitch rows' panics, the tolerance, a degenerate
triangle, the normal's limit, a vertex beyond the list.

### Deviations from the plan

| Plan id | What was done | Why | Evidence |
|---|---|---|---|
| F14 / C10 | `vertex_list_of(actor) -> Option<VertexList>` instead of `vertices_of` with a `VertexBufferRef` | no reader of single vertices behind the handle; a borrowed list blocks the matrix stack | compiler: the world cannot lend the list and the stack |
| O7 (C5's order of writes) | `attach_point` writes the point, runs the stack, then writes the vertex indices | the C stores the indices after `func_8001980C` and `func_80019224` (the plan puts them before the stack) | C lookup of `func_800D8B80`; the oracle compares the stop |
| F14, F15 | the callers copy the record out of the pool and store it back | the pool and the stack are two borrows of the one world | a stop of the stack keeps no partial write of the record in the callers (the game has stopped); `attach_point` itself keeps them and the oracle compares them |
| T5 / G7 | a carry slot without a triangle panics too ("physics: carry slot without a triangle") | `func_800EA45C` reads three halfwords through the stored pointer | C: no test; reachability latent |
| `func_800D89C8` after a stop | not compared for the out vector | the original has written the unmoved rebuilt point into the out vector before the matrix stack stops; the port has no such value | oracle run: array differs only at the stop; the record's `active` is compared in the other entries |

### Glitch candidates and narrowed domains

* G6 `attachment`: "physics: attachment slot beyond the block of four" (slots 4 to 7), DEVIATIONS row, unit test.
* G7: "physics: carrier without vertices", "physics: carrier without an attachment block", "physics: carry slot without a
  triangle", DEVIATIONS row, unit tests.
* C9 `carry_contact`: "physics: carry slot beyond the eight", DEVIATIONS row, unit tests.
* Missing pool: "physics: no attachment pool". A record's triangle naming a vertex beyond the list: "physics: a record's
  triangle names a vertex beyond the vertex list" (indices are `s16`; a negative one addresses before the list).
* The oracle's domain: block 1 to 5, vertex indices 0 to 7, scale 0.25 to 4 (a scale of 0 makes the inverse placement
  infinite), slots 0 to 3 for carriers.

### C lookups

* `func_800D89C8`, `func_800D8B80`, `func_800D88F8`, `func_800D8988`, the callers `func_800EA45C`, `func_800EA51C`,
  `func_800EA3A0`, `func_800EA400` and the push functions (kind: plan has contract rows but no bodies; read to write
  them): the plan's O7 order is wrong (above); `func_800EA51C` clears only the carrier word, not the triangle; the
  radius of `func_8010C878` is `scale * (f32)(u16) * size_scale` in that order; `func_8010C908` reads the collision scale
  of the actor (the assembly of `func_8010C908` shows `$a0` still the actor).
* Assembly of `func_8010C908` and `func_8010C93C` (unverifiable-by-oracle doubt: the K&R call without an argument).

### Findings

* G6, G7 and the carry slot glitch: DEVIATIONS rows (fragment `deviations.md`).
* D: the union of `func_800D88F8`, K&R `s16` ids, `func_800D8898` without a return, the order of stores in
  `func_800D8B80`, the argument-less call of `func_8010C908`, `func_8010C93C` is `func_8010C878` (fragment
  `decomp_notes.md`).
* The overflow guard of `func_800D8B80` (normal component beyond 1e5 scaled by 1e-5) cannot change a result: the
  vertices are `s16`, so the normal's components are integers, the scaled normal is at least 1, and the scaling keeps the
  order of the components. The degenerate test (`length < 0.001`) is true only for the zero normal.
* Two entries of the plan's §9 specials (exactly 100000, exactly 0.001) are therefore reached only as far as the
  integer geometry allows (a normal of exactly 100000 and 100400 is drawn).
* `func_800D8954` of a slot already on the chain makes the chain a loop (as the original); the oracle compares it.

### Fragments

`integration/mapping.toml` (the three TUs), `deviations.md` (3 rows), `decomp_notes.md` (6 rows), `types.toml`
(`SurfaceAttachment`, `CarrySlot` completed with size, origin, aliases and fields), `lib_rs.txt` (the adapter and its
helper `subsystems_physics_world`). No `deferred.toml` (none of the unit's functions was deferred; `func_800D8F40`
waits for combat's table).

### Mutation check notes

104 mutants in the first job (`w7-0001`): 88 caught, 2 caught-unit, 1 build-error, 13 survived; the second job re-runs
the survivors, the caught-unit and the build-error mutants (`--only`) after the spec's and test's changes below; its
`result.md` is the last one (the figures are in the final answer, so that this file does not change after the last
submit).

* **Closed by cases:** the axis ties of `func_800D8B80` (m38, m39: the normals (-k², -k², k²) and (-ak, -ak, k²) are drawn
  now); the partner's slot 0 of `func_8010C788` (m76: the stub `_plsu_entrypoint_1` answers 0, -1 or a slot in
  three quarters of the cases); m27 (a build error) rewritten.
* **Equivalent** (`expect = "equivalent"` with the reasons in the job file): m30 (the sign of the cross product: the
  axis comes from absolute values, the weights from the edges); m31, m32, m34, m36 (the overflow guard and the
  degenerate test of `func_800D8B80`: the vertices are `s16`, so a normal is integral; a scaled normal is at least 1 and
  keeps the order of its components; the length is 0 or at least 1); m60, m84 (no-ops of the mutant list); m77 (the
  main player's slot is only a word the stub hands out).
* **Only a unit test or the glitch sees them:** m06 and m55 (a slot 4 of a block, a player slot beyond the eight:
  caught by the unit tests of the glitch rows; the oracle cannot hold them, the original reads the next block);
  m68 and m69 (the loops of `move_carried_players` and `record_carried_players` over eight slots against four: a carrier in
  the slots 4 to 7 is the glitch G6, the port panics, no oracle case can hold one).

### Runs

About 12 oracle runs of the unit until green (the first ones for scene and stub-argument fixes), `gate_port.sh` 3 times.
