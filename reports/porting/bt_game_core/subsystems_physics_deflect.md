## Findings: bt_game_core::subsystems::physics::deflect (from overlays/su/deflect.c; wave 4d, unit l9/deflect)

Specification `verification/specs/bt_game_core/subsystems/physics_deflect.toml` (10 entry lines, 600 cases each). The unit ports the keep-out volume around an actor (61 callers: the guards, the doors, the freeze's ice, the bosses): a sphere, a cylinder or a box and a mask of what is kept out. The players in play are pushed out of it and remembered, the main camera is deflected (sphere and cylinder only), and the eggs and the actors of marker kind 0x27A in the 27 cubes around the centre get message 5. A fourth entry keeps the players out of a turned box; a fifth pushes the players the last call caught. The caught players are the leaf state `Physics::deflect` (`KeepOut`); the volumes are the enum `KeepOutVolume`; the three volume entries share one body (`keep_out`) and the six cube walks of the original are one function (`deflect_in_cubes`).

### Functions ported and compared

Final oracle run (`w4-o0004`): 10 entry lines, 6 000 cases, 0 mismatches. The entries `_0`, `_1` and `_2` have a second line each (the edge cases: the actors stand on the volume's edges); `_4` has three (random answers of the player tests, then two fixed sequences that make the transformation 0x11 and the attacks 1 and 0xB come up in turn).

| Original | Rust | Cases | Mismatches | Notes |
|---|---|---|---|---|
| `sudeflect_entrypoint_0` | `keep_out_of_sphere` | 600 + 600 | 0 | the sphere: players, camera, eggs, kind 0x27A; the second line has the actors at distance exactly the sum of the radii, one more and one less (margins 38 and 40) |
| `sudeflect_entrypoint_1` | `keep_out_of_cylinder` | 600 + 600 | 0 | the cylinder: the band's two edges (dy exactly the top plus the margin, the bottom minus it) and the circle's strict test |
| `sudeflect_entrypoint_2` | `keep_out_of_box` | 600 + 600 | 0 | the box: the centre is the middle of the corners (a local of the original), no camera call; the faces (equality excludes) |
| `sudeflect_entrypoint_3` | `keep_out_of_turned_box` | 600 | 0 | the players only (mask bit 2), the cube list's word is not touched |
| `sudeflect_entrypoint_4` | `push_caught_players` | 600 x 3 | 0 | per caught player: the first-person family, transformation 0x11, attack 1 or 0xB let the push happen |
| `func_80800630_sudeflect` | `may_push` (private) | (through `_4`) | 0 | |
| `func_808006A4`, `_808007F4`, `_80800940`, `_80800A98`, `_80800BEC`, `_80800D14` (`_sudeflect`) | `deflect_in_cubes` (private) | (through `_0` to `_2`) | 0 | the six walks: they differ in the marker test (egg or kind 0x27A), the margin (38, 40), the message's argument (0, -1) and the shape's test |
| `func_80800E44_sudeflect`, `func_80800ECC_sudeflect` | `KeepOutVolume::holds` | (through `_0` to `_2`) | 0 | the cylinder's and the box's arm (the sphere's arm is the walks' own overlap test) |

The 14 originals of the TU are all ported: 14 originals, 9 items (`keep_out_of_sphere`, `keep_out_of_cylinder`, `keep_out_of_box`, `keep_out`, `keep_out_of_turned_box`, `push_caught_players`, `may_push`, `deflect_in_cubes`, `KeepOutVolume::holds`), merged 7 as the plan counts them. The 8-byte jump stubs of the entries (`_sudeflect_entrypoint_N`) are not functions of the TU.

### Helpers

None. The adapter `subsystems_physics_deflect.rs` has a `pub const SPEC: ` and `candidate`; its `populate` is the test's, in the same file; it uses `Rng` of `subsystems_collision_volumes`. There is no test-world module (the narrow trait is small enough to implement in the adapter).

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §5 `DeflectEnv` (`ActorWorld + PhysicsState + PlayerWorld + CameraWorld + GridWorld + AbilitiesWorld + PendingFramework`) | one narrow trait `DeflectWorld: PhysicsState` with a method per original callee | `PendingFramework` does not exist on main; the listed traits are large and 4c's players trait lacks the pushes' answer (next row); the narrow trait is the form the brief prefers and keeps the adapter's world small | `deflect.rs` module doc; the oracle run |
| C1 to C4 (the pushes `push_out_of_sphere`, `_cylinder`, `_box`, `push_out_of_turned_box`) | the four methods return `bool` (whether the player was pushed) | the original's pushes tail-return the answer of 4b-2's push (`func_8009FA20`, `_F860`, `_F678`, `_F440`: "whether the player was pushed"), and `deflect.c` tests it: a player is remembered and counts as a hit only when the push moved it. 4c's wrappers (`actors/player/api/actions.rs`) return nothing, so the concrete world must call 4b-2's `push_player_out_of_*` directly (with the speed 4c's wrappers pass: the size factor times 1000) | disassembly of `func_800F4F34` (`jal func_8009FA20`, result left in `v0`); the first oracle runs stub the push as random 0 or 1 and match |
| T32 `Volume` | named `KeepOutVolume` | the catalogue and the code have other `Volume` types (`kit/volume.rs`); a generic name gets the family prefix | `types_classify` rule, grep of `crates/` |
| §4 `PROJECTILE_MARKER_KIND: i32` | `u32` | the kind is read as `unk24 >> 22` (unsigned) and compared with the constant | `deflect.rs` |
| C7 "send_message(actor, FINISH, ...)" | `send_message(actor, DEFLECTED, argument)` with a private `DEFLECTED = Message(5)` | the framework's name for 5 is `TARGET_DETONATE` (another meaning); the port names the use | `messages.rs` |
| C7 `CubeProps::in_range` over the cube's range | one world method `cube_props(cube) -> Vec<CubeProp>` (`func_800E9E88`, `func_800E9EB4`) | one method per callee; the walk keeps the original's flag test (`is_marker`) and the marker of the prop | the oracle: the case's cubes and pool are read by the original for real |
| C1, C2 call the cube search without an argument ([D]) | the port passes the centre | the first register still holds the centre there (the plan's own [D] note); the oracle's stub logs the argument and matches | `w4-o0004` |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `sudeflect_entrypoint_0` to `_4` | plan unclear (what the pushes answer) | the conditions `func_800F6438(player) && func_800F4F34(...)` test the push's answer (see Deviations); the plan's contract rows list the pushes without it |
| `func_80800ECC_sudeflect` | unverifiable by the plan's words | the box test compares `obj_min.y >= box_max.y || obj_max.y <= box_min.y` first, then x, then z, with the differences against 0.0 (`>= 0.0`, `<= 0.0`); equality excludes on every face |
| `sudeflect_entrypoint_2` | [D] site | the centre is computed per axis as `min + (max - min) * 0.5` into a local and handed to the cube search |

### Glitch candidates

None. The caught list has room for the eight slots and the three loops are bounded by 8; the walks read only what the cube search returns. The `expect("a marker's prop in a cube holds its marker")` in `deflect_in_cubes` states an invariant of the prop pool (a prop with the marker bit holds its marker); the original would dereference a NULL marker there.

### Declarations

`KeepOut` (completes the provisional declaration of 4b's step K0-D; the root now has `pub use deflect::KeepOut;` in its place, which is the one edit outside the leaf), `KeepOutMask`, `KeepOutVolume`, the trait `DeflectWorld`, the constants `PROJECTILE_MARKER_KIND`, `EGG_MARGIN`, `PROJECTILE_MARGIN`. No declaration was found missing. The seams on main bind as follows: `deflect_around(point, inner, outer, mode)` of `freeze/block.rs` and `freeze/chunks.rs` is `_sudeflect_entrypoint_0`, so `keep_out_of_sphere(world, point, inner, outer, KeepOutMask(mode as u32))`; `PhysicsWorld::keep_out_of_cylinder(centre, y_max, y_min, radius, mask: u32) -> u32` is `_sudeflect_entrypoint_1`, so `keep_out_of_cylinder(world, centre, y_max, y_min, radius, KeepOutMask(mask)).0`.

### Deferred entries

None added, none closed.

### Unit tests

`subsystems/physics/deflect/tests.rs` (9 tests, a recording test world): the players pushed are remembered in slot order (and the older entry after the count stays), a mask without a part asks nothing of it, the box has no camera and searches from the middle of its corners, eggs and projectiles get message 5 with their arguments (marker without the bit, a deleted actor and a wrong kind are skipped), the turned box reads only the players, the caught players are pushed unless their state forbids it, and the three volumes' edges (the cylinder's band and circle, the box's six faces, the sphere's lift).

### Runs

Oracle runs: 4 (`w4-o0001` build error of the adapter, `w4-o0002` and `w4-o0003` mismatches of the first draft: the original left allowed code that the spec did not allow (vector helpers of the sphere's and the circle's tests) and the adapter needed no scene for the entries `_3` and `_4`; `w4-o0004` 0 mismatches). Gate runs: see the final answer.

### Findings

- The pushes' answer is the keep-out's hit test: 4c's by-slot wrappers (`push_out_of_sphere`, `_cylinder`, `_box`, `_turned_box`) drop the answer that the original returns. Anything that wants to bind `DeflectWorld` to them gets a keep-out that remembers every player in play.
- The eggs' test (`sueggmisc_entrypoint_0`) and kind 0x27A are the only two filters; the plan's open question (what kind 0x27A is) stays open: the port keeps the provisional name `PROJECTILES`.
- The cylinder's band is tested with the margin on the actor, the circle with the radius plus the margin: both are the same margin (38 or 40) and the circle's test is strict, the band's is not.

### Decisions

- The narrow trait (see Deviations) instead of the plan's list of supertraits.
- The walks and the volumes' tests are private to the module (the plan's F8, F9, F10).

### Open questions

- Which actor is marker kind 0x27A (the plan's open question; unchanged).
- The concrete world's binding of the four pushes: 4b-2's functions directly (they answer), not 4c's wrappers (they do not).

### Notes

- The spec's `allow` lists the vector helpers the sphere's overlap test and the circle's test call (`func_800EE7F8`, `func_800F0008`, `func_800F0064` and their callees); the original runs them for real on both sides.
- The actor lookup (`func_80106790`) and the props of a cube's range (`func_800E9E88`, `func_800E9EB4`) run for real in the original; the adapter reads the same objects (the actor vector, the pool, the cubes) for the port. The adapter's `populate` builds the scene; the entries marked `EDGE` put the actors on the volumes' edges.

### Mutation testing

146 mutants (`scripts/mutants.toml`, target `deflect`, unit `deflect-unit`), every aliased function has at least one: the volume tests (margins, edges, strict and non-strict comparisons), the walks (marker, kind, message argument, count), the push answers, the mask bits, the caught list and its count, the caught players' state tests, and 12 routing mutants of the adapter's world stubs.

| Ticket | Mutants | Result |
|---|---|---|
| `w4-0001` | 100 | cancelled while waiting (the type `Volume` was renamed `KeepOutVolume` before any run; the mutant file was regenerated before the first run and is frozen since) |
| `w4-0002` | m001 to m100 | 100 caught |
| `w4-0003` | m101 to m146 | 45 caught, 1 survived (m110) |
| `w4-0004`, `w4-0005` | m110 | caught by the unit test `the_walk_counts_each_actor_it_deflects` (`w4-0005` after a lint fix of the tests; its hash went stale because this report was edited afterwards) |
| `w4-0006` | m110 | the last round, submitted after the report was final: caught by the same unit test |

First-round survivor: `m110` (the walk counts each deflected actor by two). The oracle only tests the returned count for zero or not, so a doubled count was invisible. Fixed with a unit test that deflects two eggs and expects 2; no equivalent mutants. The hash line of the last round (`w4-0006`) is quoted in the final message, as `mut.sh result` prints it.
