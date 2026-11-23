## Findings: bt_game_core::subsystems::physics::steps (part `rest_physics_steps_a`, wave 4b; from core2/1EE4270.c)

The first part of the rest of `g2/physics_steps.md`. The brief names 20 functions; this part ports 9 of them
(and the guard of a tenth, `func_8010ACE0`, whose call is blocked) and stops at the other 11, for two reasons that
the brief's cut did not see (the plan's rest is cut by contract-row order, and a function calls functions of the
later rows or of a later layer). The plan's core had no functions.

Ported, in `crates/bt-game-core/src/subsystems/physics/steps.rs` (the plan's §6 puts F1 to F21 there):

| Original | Rust | Plan |
|---|---|---|
| `func_8010A980` | `wall_segment_step` | F1 |
| `func_8010AA54`, `func_8010AA78`, `func_8010AA9C` | `last_wall_normal`, `last_step_end`, `last_floor_normal` | F2 to F4 |
| `func_8010AE30`, `func_8010AF8C` (and `func_8010ACE0`, same guard) | `in_walled_volume` | F6 |
| `func_8010AD4C` | `wall_ray_step` | F7 |
| `func_8010AE9C` | `wall_sweep_step` | F8 |
| `func_8010B69C` | `cap_below_ground_step` | F14 |

Added by this part: T6 `StepOutcome` (the plan's type, with its catalogue entry), the bound `StepsEnv` (a trait with
a blanket impl over `ActorWorld + ModelWorld + PhysicsState + CollisionWorld + GeometryWorld + ZoneWorld`; the
plan's `ResolveEnv`, `StepCalls`, `FireCalls` and `RouteCalls` are stand-ins of the plan's scratch crate that K0-D
did not make; the later parts add the bounds their functions need), and the private helpers `wall_lift` and
`lifted_wall_step` (F7 and F8 share one body: the raise, the query, the end, the lowering).

### Not ported by this part (blocked: stop at the function, as the brief asks)

- **`func_8010AAC0` (F5 `wall_sphere_step`)** needs items of `g2/collision_resolve.md` that are not on main:
  `MoverState` (its T6), `MoverAt` (T9), the mover `resolve_move` (`func_800D4584`, F22; by R-reach a service method
  of `CollisionWorld` or the plan's direct call, the plan says `ResolveEnv`), and `MoveSteps::follows_ground` (this
  plan's T4, a later part's). K0-D left `subsystems/collision/mover.rs` empty ("the rest of that plan declares
  them"); `collision_resolve` is in layer L4, after this part (L3). **`func_8010ACE0`** is that step behind the
  guard; its guard is ported (`in_walled_volume`), its call is not.
- **`func_8010AFF8`, `func_8010B040`, `func_8010B088`, `func_8010B0E0`, `func_8010B13C`, `func_8010B190` (F9
  `forward_step`)** call `func_8010C4AC` (F32 `step_speed`); **`func_8010B1F4` (F10 `fall_step`)** calls `func_8010C460`
  (F31 `probe_height`) and `func_8010C3E8` (F30 `delete_if_fallen`); **`func_8010B330` (F11 `snap_to_floor_step`)**
  calls F31; **`func_8010B410` (F12 `lift_onto_floor_step`)** calls F31 and F30. F30 to F32 are in the plan's
  F29 to F35, "the later part", and by R-reach a function calls those of its own module directly, so none of the four
  can be written until they are on main. `Heading` (T7) is also a later part's (the brief lists no type). The
  coordinator can either move F30 to F32 (three small functions) into this part or let the next part port them
  first and then these nine originals (F9 to F12).

Missing declarations, exactly: for F5: `MoverState<W>`, `MoverAt`, the call of `resolve_move` (with its trait), and
`MoveSteps::follows_ground`; for F9 to F12: the functions `probe_height`, `step_speed` and `delete_if_fallen`, the
type `Heading`, and, for the timed forms, `EngineWorld::frame_time` as a bound of `StepsEnv` (on main in stage F).
No service method was added (D-4b-5: none), no shared file touched, no change to code on main.

### Verification

`verification/specs/bt_game_core/subsystems/physics_steps.toml` (9 entries, 600 cases each, 5400 in all, all with 0
mismatches), the adapter `port_tests/src/subsystems_physics_steps.rs`, the test `port_tests/tests/subsystems_physics_steps.rs`
(`populate` builds the scene). The scene of a case is the actor vector (one to three actors, with the element size
at +0) behind the cell `D_80136EE0`, a marker per actor (`Marker` objects, the ids of
`actors_framework_array::model`), a cube prop per marker (`CubeProp` objects, `CubePropRef(k)` is object `k`, the
prop's marker word is read as the slot plus one), and the three last-result vectors as the block `LastStep`
(`D_80136F20` to `D_80136F4F`, 0x30 bytes, the padding after each vector undeclared). The 4a functions the
steps call (`func_8010A698`, `func_8010A624`, `func_8010A654`, `func_800EC708` with `func_800EC5C0`,
`func_80106790`, `func_8010A40C`) and the vector copy `func_800EE7F8` run for real on both sides; the five
callees of other modules are stubs: `func_800C6A7C` (`CollisionWorld::segment_hit`), `func_800BF340`, `func_800BF0E0`,
`func_800BED50` (`GeometryWorld`), `func_800CC6CC` (`ZoneWorld`). A stub writes its `to` and `normal` vectors
(inout parameters) whether it hits or not; both sides take the values written, so the in-out chain is compared.

Unit tests (`steps.rs`, 5 in all with K0-D's): the three readers, the outcome of a hit, and
`with_own_prop_not_solid` (the bit cleared during the step and put back, both ways; a step that sets it has it put
back to the old value). The wall steps themselves are compared in the oracle only: a unit-test world for them
would repeat the adapter's world.

Verification kind: snapshot, confirmed (R-6.5): the functions read and write the actor's position, the last results
and the prop's flags and call stubs; `verification_source` is not in my fragment (the TU entry stays `auto`
until the last part confirms it).

### Per function

| Function | Cases | Traps | Mismatches found |
|---|---|---|---|
| `func_8010A980` | 600: the prop's solid bit random, the filter 0, 0x4A0021, all ones, random; the query hits in half | – | none (first runs: test faults, below) |
| `func_8010AA54`, `func_8010AA78`, `func_8010AA9C` | 600 each; random vectors | – | none |
| `func_8010AD4C`, `func_8010AE9C` | 600 each; cached radius 1 to 2047, the actor bit in three quarters (the product with the actor's scale: 0, 0.5, 1, 2, -1, random), the collision scale 0, 128, 256, 512, -256, 300, random; the query hits in half | – | none |
| `func_8010AE30`, `func_8010AF8C` | 600 each; no territory in a third, else a group 1 to 127 and a volume 0 to 63, the volume's wall test drawn (the guard says no in about half of those) | – | none |
| `func_8010B69C` | 600; the stub's height 130 above `y` exactly, one ulp above, one ulp below, far above, far below, infinite, random | NaN draws were float traps (91 of 600 in the first run); NaN removed from the domain | see deviations |

First runs, all faults of mine in the test or the spec (6 runs of the oracle until green): the layout of the actor
vector was 8 bytes larger than the object the test builds (no pointer was relocated: the harness takes the
object's pointer fields from `size / layout size` elements); the prop's marker word had to be converted to the slot
plus one for the port's array of props; the vector's first word (the element size, read by `vector_at`) was 0, so
the original found actor 0 for every index. No mismatch was a fault of the port.

### Deviations from the plan

- **C10 (`func_8010B69C`, F14): "a NaN limit gives 0".** The console stops there: the compare `height < limit` is
  an ordered compare, which raises the invalid-operation exception for a NaN (the oracle: float trap in all 91
  NaN draws of the first run; the FCSR enables it). The port does not stop (guide §6.1: no code for NaN
  where the original traps; category A); the specification's domain has no NaN ground height (a height of the
  map; the stub is drawn without NaN) and says so. Infinite heights are in the domain (no trap, both branches).
  The same holds for the plan's F31 ("a NaN radius gives NaN"), which is the next part's. Evidence: the oracle run
  (`ended: original float trap, candidate returned` for the NaN draws). The plan's other statements of this function
  hold.
- **`StepsEnv`**: declared here with the traits of what the part's functions call, on main (the plan's trait lists
  stand-ins). A function takes `W: StepsEnv` as the plan has it; it is a blanket trait, so the later parts add
  supertraits without changing a signature. **Evidence:** compiles; `ResolveEnv`, `StepCalls`, `FireCalls`,
  `RouteCalls` do not exist on main.
- **F6**: `in_walled_volume` carries the aliases of the three originals, as the plan says; this part compares it
  through `func_8010AE30` and `func_8010AF8C` (each runs `func_8010AD4C` or `func_8010AE9C` for real, so the entry
  is the guard and the step in one: the adapter calls `in_walled_volume` and then the step, which is what the plan's
  F33 arm does). `func_8010ACE0` is not compared: its callee `func_8010AAC0` is not ported; its guard is the same
  code (read in the C, A).
- **`wall_ray_step` and `wall_sweep_step` share a body** (`lifted_wall_step`): the plan lists two functions of the
  same shape; the two public items and their signatures are the plan's.

### C lookups

`func_8010A980`, `func_8010AD4C`, `func_8010AE9C`, `func_8010B69C`, `func_8010ACE0`, `func_8010AE30`,
`func_8010AF8C` (kind "plan unclear": the contract rows give the callees but not the order of the stores or the
operands): the C showed that the segment form keeps the saved prop bit across the query, copies the end after the
query, passes the actor's filter as the mask; that the raise is added to the actor's `y` and the start point's
`y` before the query and subtracted afterwards (the float round trip, kept); that the lift is the collision scale
times (radius times 0.666), the product's grouping as written; that the sweep passes the lift as the radius and 3
as the steps; that the guards test the group (bits 31 to 25) and then the volume (bits 9 to 4) stored plus one.
`func_8010AAC0`, `func_8010B1F4`, `func_8010B330`, `func_8010B410` (to find what they call, for the blocked list).
`func_800EC708`, `func_800EC5C0`, `func_80106790` (the callees that run for real: which words the spec's objects
must hold; the marker's flags hold the radius in bits 15 to 5 and the actor bit in bit 0, the vector's first
word the element size).

### Findings

- **[Q]** The cut of the plan's rest by contract-row order does not respect the calls inside the plan: F9 to F12
  need F30 to F32 (a later part), F5 needs `collision_resolve`'s mover (L4). The coordinator decides the order
  (see "Not ported").
- **[A]** The measuring path of the marker's radius (`func_800EC504`, `func_800EC48C`) is not reached: the
  specification caches a radius from 1 to 2047 in every marker; `markers.toml` covers the measuring and caching
  of `func_800EC708`. The wall steps only multiply the result.
- **[A]** The guard of `func_8010ACE0` is the guard of the two compared forms (the same code in the C: the same
  group and volume fields, the same call of `func_800CC6CC` with the stored values less one).
- **[A]** The actor's collision filter is passed to the queries as the raw word (`SurfaceFlags(word)`); what its
  bits mean is `world::spatial`'s (the stubs log the word).
- **[D]** `func_8010B69C`'s call of `func_800BED50` with two arguments for a one-parameter callee; the decomp's
  comment calls the function a ceiling clamp, the callee is the ground-height query; `func_8010AD4C`,
  `func_8010AE9C` call `func_800EC708` whose pointer names are one level off; the four-argument form of the step
  table (rows in `integration/decomp_notes.md`).
- **[E]** The wall normal and the position are passed to the queries as copies and stored back; the lift's raise and
  lowering are the original's float operations (`+=` then `-=` of the same lift), so the position and the start
  point can differ from their input by rounding, as on the console.
- **Glitch candidates / narrowed domains:** none (no panic of the port beyond the plan's "the actor has a marker /
  a prop" accessors, which read through NULL in the original); the NaN domain above.
- **B-10:** no entry switches it off (the specials just above the smallest normal float are drawn for the
  vectors' floats); no mismatch showed one: the operations are sums with 4.0, 130.0 and the lift, and the product of
  the collision scale (a multiple of 1/256), the radius (at least 1) and 0.666, which do not turn normal operands
  into a subnormal result.

### Mutation check notes

First job (69 mutants: every operand, constant, comparison, store, order and argument of the nine entries): 65
caught, 3 survived, 1 build error (the text of the "collision scale left out" mutant was not valid Rust; rewritten).

- **The actor's own prop stays solid (clear removed): a gap of the oracle, closed by a unit test.** The query is a
  stub that does not read the prop and the bit is put back afterwards, so no oracle entry sees whether it was
  cleared meanwhile. The clear and the restore were split out into `with_own_prop_not_solid`; its unit tests see
  the bit cleared inside the step and put back as it was (both ways). The mutant is `caught-unit` by design.
- **`<` turned into `<=` in `cap_below_ground_step`: a gap, closed by cases.** At equal values the stored number is
  the same, except that `y` = -0.0 against the limit 0.0 stores the other zero (the oracle compares the bits). The
  test now draws `y` of -0.0 and 0.0 with the height 130 in a fifth of the cases.
- **The answer taken from `height >= limit` instead of after the store: equivalent** for operands that are not NaN
  (a `y` that is not below the limit is capped to it, so they compare equal; below it they stay unequal; zeros of
  either sign compare equal); a NaN stops the console at the compare (outside the domain). Carries
  `expect = "equivalent"` from the second round on.

Second job: the 21 mutants that the changes touch (all 18 of `wall_segment_step`, whose body moved into the
closure of the new helper and gained two mutants of the order of save, clear and restore, the repaired mutant, the
boundary mutant and the equivalent one); the other 50 are unchanged text of unchanged functions (job 1).

### Deferred entries closed

None (no entry of `mapping/deferred.toml` names these functions).

### Runs

Oracle runs until green: 6 (all faults of the test or the spec, none of the port), plus 2 after the mutation round (the helper, the zero cases). Gate runs: see the final answer.

---

## Findings: bt_game_core::subsystems::physics::steps and ::separation (part `rest_physics_steps_b`, wave 4b; from core2/1EE4270.c)

The second part of the rest of `g2/physics_steps.md`: 29 functions. Per D-4b-10 the order was F30 to F32
(`delete_if_fallen`, `probe_height`, `step_speed`) first, then the rest, F9 to F12 (the forward steps, the fall,
snap and lift steps) last. Not ported (part c, as the brief says): `func_8010AAC0` (F5) and `func_8010ACE0`.

### Ported

| Original | Rust | Plan |
|---|---|---|
| `func_8010C4AC`, `func_8010C460`, `func_8010C3E8` | `step_speed`, `probe_height`, `delete_if_fallen` | F32, F31, F30 |
| `func_8010AFF8`, `B040`, `B088`, `B0E0`, `B13C`, `B190` | `forward_step` (`Heading`, `timed`) | F9 |
| `func_8010B1F4`, `B330`, `B410`, `B514`, `B71C` | `fall_step`, `snap_to_floor_step`, `lift_onto_floor_step`, `slow_fall_step`, `vertical_velocity_step` | F10 to F13, F15 |
| `func_8010B800`, `B8A4`, `B910`, `B94C` | `follow_volumes_step`, `integrate_velocity_step`, `add_velocity_step` | F16 to F18 |
| `func_8010B990`, `BA80`, `BAEC`, `C3A8` | `move_actor` (table `D_80124714` = `MoveStep::decode`, the step = `run_step`), `move_actor_or_stay`, `move_actor_keep_if_all`, `move_actor_scaled` | F19 to F21, F29, F33 |
| `func_8010BB5C`, `BCC8`, `BDB0`, `C100`, `C2D8` | `push_point_out_of_cylinder`, `push_out_of_actor_cylinder`, `separate_cylinder_step`, `separate_sphere_step`, `push_out_of_actor_sphere` (+ `first_pushing_actor`, `spread_fire`) | F22 to F24, F27, F28, F34, F35 |
| `func_8010BF4C`, `func_8010BFA4` | `turn_and_move`, `slide_out_of_circle` | F25, F26 |

Types added: T7 `Heading`, T8 `MoveStep` (with `decode`), `MoveSteps::selector` and `follows_ground` (F5's radius choice, for part
c), `MoveResult::any` and `all`; `StepsEnv` now also bounds `EngineWorld`, `AnimationWorld`, `PhysicsWorld`, `SpatialWorld`,
`SceneWorld`, `CheatWorld` and `EffectsWorld` (the plan's stand-ins `ResolveEnv` and the rest are not on main; part c adds the
mover's bound). `run_step` keeps the plan's `steps` parameter (unused until part c: `_steps`).

**Service method added (D-4b-5):** `EffectsWorld::set_on_fire(victim: ActorIndex, source: Option<MarkerId>)`
(`_chflamer_entrypoint_1`, owner 4d L5 `fire`, the name of 4d's INTERFACE F8), in `subsystems/effects.rs`. No stub macro: no test world
implements `EffectsWorld` on main (no macro covers it); my adapter's world implements it with a stub of the original's call.
**Change to code on main:** `bt_core::math::vec3::add_assign_direction` (see "Findings").

### Per function

| Function | Cases | Traps | Mismatches found |
|---|---|---|---|
| `func_8010C4AC` | 600; speed random, cheat random | – | none |
| `func_8010C460` | 600; a measured sphere (vertex radius 1 to 65535, scale 0, 0.5, 1, 2, -1, random) | – | none |
| `func_8010C3E8` | 600; the floor level against `y`: equal, one ulp off, far off both ways; the hook's reply -1, 0, 1, 2, random; the actor accepts messages in half | – | none after the fix of my scene (a pointer field of the vector the layout did not declare) |
| `func_8010AFF8` .. `B190` | 600 each; rotation 0, 90, 180, -90, 359.99, whole, 1e12, NaN, random; speed, cheat | 94 to 204 per entry | the optimiser moved the `y` store of `add_assign_direction` behind the yaw's possible stop (see Findings) |
| `func_8010B8A4`, `B910`, `B94C`, `B800` | 600 each; velocity and gravity random; the volume search answers -1 in a third, else 0 to 62 | – | none |
| `func_8010B1F4`, `B514`, `B330`, `B410`, `B71C` | 600 each; the query hits in three quarters (an object with random flags at +8), writes `to` and the normal; the actor has a floor record (0 to 8) in two thirds, every record tinted; the floor level and the reply as above | – | the link of a pool slot overlaying the first two bytes of an actor's record (adapter, fixed); B71C: the query's `to` is the actor's own position (the port moved `y` after the copy; fixed to move first, as the original) |
| `func_8010B990`, `BA80`, `BAEC`, `C3A8`, `BF4C` | 600 each; the move word names for each row one valid step or none (the sphere wall step and the route row's overlay steps excluded), the bits above 23 random; every stub of the steps | 56 to 124 | none after the empty cube range was made (0, 0) |
| `func_8010BB5C` | 600; the point on the boundaries of the heights and the circle in a third (equal, one step off, on the axis, on the edge) | – | the B-10 values (see deviations) |
| `func_8010BCC8`, `BDB0`, `C100`, `C2D8` | 600 each; one to three actors near each other, props of markers with and without an actor and props that are no marker's, one to three cubes with ranges of them | – | none |
| `func_8010BFA4` | 600; the move in whole units, the obstacle near its end, no horizontal move in a sixth | – | none |

First runs, all faults of the adapter, the spec or the scene except two: a pointer field of the actor vector the layout did not
declare is not relocated (the actor's link); a cube range with a start of 0 and a count (the original's pool reads from
address 0); the two overlay labels `func_800136E4` and `func_800138D0` (named by their holders in `allow`, I13).

### Deviations from the plan

- **F33 `run_step`**: the sphere wall step (`MoveStep::WallSphere`, selectors 2 and 3 of row 5) panics with "the sphere wall step ... is
  ported by the part rest_physics_steps_c": F5 is part c's. Plan id F33, F5; evidence: the brief (D-4b-10). A move word that selects it
  cannot run until then; the oracle's words do not select it.
- **`StepsEnv`** (plan §5): the supertraits above instead of `ResolveEnv + StepCalls + FireCalls + RouteCalls` (not on main).
- **F9** is `forward_step(world, actor, motion, heading, timed)` as planned; **F34** `first_pushing_actor` also tests the other
  actor's solid bit (the plan's text puts it in F24 and F27, which share it).
- **N6 and N7**: the views `solid_to_actors` (territory bit 16) and `burning` (behaviour bit 24) are private functions of `steps.rs`:
  the flag words are 4a's `flags.rs`, which the brief forbids me to edit. `BURNS` (`KindFlag(0x8002_0000)`) is private for the same
  reason (4d names it `KindFlag::BURNS`).
- **C10 / C24 NaN**: as in part a, a NaN radius (`probe_height`) is outside the domain (the console stops at the compare).

### Glitch candidates and narrowed domains

- **G8** (`MoveStep::decode`): "physics: move step row R has no entry N"; DEVIATIONS row in `integration/deviations.md`; unit test per
  hole (row 4: every selector; row 2's selector 2; every selector past the end of a row).
- **Narrowed (oracle only):** vertex radius not 0 (a model that was measured; the unmeasured path is `measure_model`'s, compared in
  `model_draw.toml`); the cube range (0, 0) for none (a start of 0 with a count reads address 0); every floor record tinted (an untinted
  record is tinted through the fade overlay, compared in `rotation_flags_floor_probe.toml`); no route step (see Findings).

### C lookups

`func_8010B1F4`, `B330`, `B410`, `B514`, `B71C`, `B800`, `B8A4`, `B910`, `B94C`, `AFF8` .. `B190`, `B990`, `BA80`, `BAEC`, `BB5C`, `BCC8`,
`BDB0`, `BF4C`, `BFA4`, `C100`, `C2D8`, `C3A8`, `C3E8`, `C460`, `C4AC` (kind "plan unclear" and the [D] sites the brief names: the
contract rows give the callees but not the order of the stores, the operands, the arguments of the table's steps or the table's
entries): the C showed the table's rows (the selector to function map, the null entry of the route row, row 4 absent), that the
forward steps differ in the angle (yaw / pitch and yaw / negated pitch) and the product `speed * delta`, that `B514` moves the actor
before the hit test and `B1F4` only on a miss, that `B71C` casts to the actor's own position and `B330` against all providers, that
the pool's 12-byte element holds the marker at +0 and the flags at +8, and that the sphere push multiplies by the *other's*
collision scale.

### Findings

- **[G]** G8, G9, G10: DEVIATIONS rows in the fragment.
- **[Q]** `bt_core::math::vec3::add_assign_direction` did not keep its documented order in the optimised build: the store of `y` (before the
  yaw's table lookup, which can stop) was moved behind the possible stop, so a yaw of 1e12 left `y` unchanged where the console has stored
  it. The oracle showed it in the pitched forward steps (64 of 199 stopping cases per entry). Fixed with one `std::hint::black_box(&dst.y)`
  after the store (the one change to code on main). `bt_core/math/vec3.toml` did not see it (its cases kept the length and the pitch at values
  whose store lands either way, or the call was not inlined there).
- **[Q]** The route steps of the table (`subaddierouteDll_entrypoint_8` and `_9`, 4a's overlay code) are not selected by the oracle's
  move words: their cases read the route graph (directory, handle table, graph blocks), which only `navigation_route_entries_follow.toml`
  builds. The arms of `run_step` for them (`follow_territory(world, actor, previous)` and `follow_territory_sliding(.., results.any(BUMPED_ACTOR))`)
  are covered by nothing but reading (assumption \[A\]); a follow-up could add the graph to this spec.
- **[A]** The kinds of the oracle's actors are one getter with one descriptor (`kind_a.info`); the flags that matter are the second word's bit 17
  (`BURNS`) and the message hook's reply.
- **[A]** `normal_place`: the adapter tells the wall normal and the floor normal of `D_80136F30` and `D_80136F40` apart by value (a query passes one of
  the two); the test keeps the two different.
- **[D]** the rows in `integration/decomp_notes.md` (callees called without the actor; `void` functions that leave a result).
- **[E]** `forward_step` is one body for six originals; `add_velocity_step` for two; the table is a `match`.
- **B-10:** `func_8010BB5C` switches the values off (`b10 = ...`); a row in `integration/deviations_sec5.md` (unreachable). The angle
  functions (forward steps, turn, slide) compare with the values on and show no mismatch (`BF4C` has `b10` as `func_80102844` has).

### Mutation check notes

First job (ticket w7-0001, 173 mutants over every comparison, constant, order, argument and arm of the 29 functions): 163 caught,
7 survived, 1 expected-equivalent, 2 caught by unit tests only, no build error, none not applied.

- **Survivors closed by cases** (the second job re-runs them): the boundary `position.y < end.y` of `lift_onto_floor_step` and
  `slow_fall_step` (the stub's far point is now at the actor's height, or where the slow fall leaves it, in a third of the cases); the
  other actor's kind in `spread_fire` (the actors have two kinds now, `kind_a.info` and `kind_b.info`, whose flags differ); the model
  radius 1 and a radius of 0x8000 or more (read unsigned) of `push_out_of_actor_cylinder`; the side boundary of `slide_out_of_circle`
  (a move straight at the obstacle: the difference of the headings is exactly 0; it stays a survivor, see below); the boundary of `push_out_of_actor_sphere` (the other's
  sphere touches the point's sphere exactly).
- **`follow_volumes_step` "none test" `next < 0` for `next == -1`: equivalent** for the domain (the volume search answers -1 or 0 to 62; a
  value below -1 is not a territory volume).
- **`MoveSteps::follows_ground` without the snap's selector: only a unit test** (it is F5's radius choice, which part c uses; no step of this
  part calls it).
- **`MoveResult::all` as `any`: `caught-unit` in the first job**: the random masks of `func_8010BAEC` rarely were subsets of the result
  bits. The masks are now a subset of the six result bits in three quarters of the cases (the second job re-runs it).

Second job (w7-0002, the 10 mutants above): the two boundaries of the lift and the slow fall, the other's kind, the unsigned radius and
the sphere boundary were caught; three needed more: the radius test of `push_out_of_actor_cylinder` (`model_radius == 1`; now a case with
the other's radius 1 and the point on its axis), `MoveResult::all` as `any` (a mask of 0 is now drawn: "all of none" holds) and the side
of `slide_out_of_circle`. **The side boundary `side >= 0.0` is equivalent:** the turn side only picks between `along` and `along + 180`,
and the slide is `cos(h - a) * length` along `a`, the same displacement for both (no case differs, also with the heading exactly on the
obstacle); it carries `expect = "equivalent"`. Third job (w7-0003): `m131`, `m152`, `m173` (see the final answer for its verdicts).

### Deferred entries closed

None.

### Runs

Oracle runs until green: about 14 (all faults of the adapter, the spec or the scene except the `add_assign_direction` order and the move of
`y` in `vertical_velocity_step`).

---

## Findings: bt_game_core::subsystems::physics::steps (part `rest_physics_steps_c`, wave 4b; from core2/1EE4270.c)

The last part of the rest of `g2/physics_steps.md`: 2 functions, the sphere wall step and its guarded form. With it all 40 functions of
the plan are on main. `run_step` no longer panics: the `MoveStep::WallSphere` arm calls the step (guarded by `in_walled_volume` for
selector 3) and uses its `steps` parameter (the move word), which part b kept as `_steps`.

### Ported

| Original | Rust | Plan |
|---|---|---|
| `func_8010AAC0` | `wall_sphere_step` (+ the private helper `step_mover`, the plan's F5 state) | F5 |
| `func_8010ACE0` | `in_walled_volume` (part a) followed by `wall_sphere_step`: the `walled_only: true` arm of `MoveStep::WallSphere` in `run_step` | F6 + F5 |

Changes to code of earlier parts (all in `steps.rs`): `StepsEnv` gains the supertrait `ResolveEnv` (the collision mover's bound, `ResolveEnv`
of `subsystems::collision::mover`, a blanket trait over `CollisionEnv + MovementWorld + ProgressWorld`); `run_step`'s arm and its `steps`
parameter (above); the module's and `run_step`'s docs. No shared file, no service trait and no stub macro touched; **no service method
added (D-4b-5: none)** and none declared twice. No new `pub mod` line: the adapter and the helper module exist (`subsystems_physics_steps`,
`subsystems_physics_steps_world`, both in `lib.rs` on main), so there is no `lib_rs.txt` fragment.

What the step does (from the plan's C3 and the assembly of `func_8010AAC0`, see "C lookups"): the mover state is built from the marker's
radius (`func_800EC708`) times (0.6 or 0.5, by the move word's vertical row) times the collision scale, the lift is the larger of 1.25 times
that radius and the marker centre's `y` (a halfword, converted to float), the skipped surfaces are the actor's collision filter, no tracker, no
hooks; the mover (`resolve_move` with `MoverAt::Local`) runs from the start position to the actor's position with the move
(`position - previous`) taken before it; a non-zero contact count is a hit and its contact normal goes into `last_step.wall_normal`; unless the
mover is stuck, a hit whose normal has a dot product with the move's direction above -cos 20 degrees (-0.9396926; equality keeps the hit) is dropped.

### Per function

| Function | Cases | Traps | Mismatches found |
|---|---|---|---|
| `func_8010AAC0` | 600; registry of 0 to 3 providers (map or cube props; 8 in an eighth); marker centre 3 small whole numbers; the move short, axis-aligned (with the sweep stubs' normal at -cos 20 degrees exactly, one ulp each way, in half of those) or as drawn; the move word random (every vertical selector) | – | one: the B-10 value (a position of 1.4694e-38), see Findings |
| `func_8010ACE0` | as above, with the territory volume's wall test (`func_800CC6CC`) drawn | – | none |
| `func_8010B990` as `move_actor_sphere` | 600; as `move_actor` with the wall row 2 or 3 and the vertical row without the floor snap; the registry as above | 75 | none |

The oracle runs the collision mover `func_800D4584` for real on both sides (the plan calls it directly, R-reach through `ResolveEnv`; a free
function of another module cannot be a stub of the port), over the registry of providers `D_8012AA40`; the map's and the cube props' tests
(`func_800BEF00`, `func_800BF0E0`, `func_800BF228`, `func_800BEB4C`, `func_800CD23C`, `func_800CD3A8`, `func_800CD544`), the progress flag
`func_800DA298` (always 0) and the vertices of the last hit `func_800AAD28` are stubs, as in `collision_resolve_mover.toml`. The adapter's
world (`StepsWorld`) implements `CollisionState`, `CubePropsQueries`, `ProgressWorld` and `MovementWorld` (the last two unreached except the flag)
and, as the mover's queries share the world with the steps' own, switches on `in_mover` (set by the mover's first up-call, the progress flag) between
the steps' logging of a query and the mover's (the locals' tokens; the caller's `previous` by address). The entries that run the mover declare the floor
probe's normal (`func_800BEF00`) as an out-parameter (the mover's passes leave their normals unset before the stub writes them, so the original's
`inout` log would show stack garbage); the existing entries keep their `inout`. The state word `providers` (D_8012AA40) is declared for the whole file;
only the three new entries read it (the others never touch it).

First run of the oracle: green but for the one B-10 case. No other run needed: **2 oracle runs** until green (the first and the one with `b10`).

### Deviations from the plan

- **F5 `wall_sphere_step`: `previous: &mut Vec3`** (the plan has `&Vec3`), evidence: the compiler (`resolve_move` takes `previous: &mut Vec3`; part `rest_collision_resolve` records
  the same deviation) and the oracle (the original's mover pushes the start position out in place: the entry's `previous` input differs after the call).
  The runner's copy is read by nothing after the wall row (the last row).
- **`StepsEnv` carries `ResolveEnv`** (part a/b's deviation about the plan's stand-in bounds continues): the plan lists `ResolveEnv` too. Evidence: compiles.
- **F5's `step_mover`** returns the `MoverState` by value, as the plan; the private helper is `fn step_mover<W: StepsEnv>(world, actor, steps)`.

### Glitch candidates and narrowed domains

None added. The G8 panic of `MoveStep::decode` is unchanged: the selectors 2 and 3 of row 5, which part b mapped to `WallSphere` but could not run, now run.
Narrowed (oracle only): the progress flag `0x664` (the mover off) is always 0 in the entries (the mover's own specification covers the flag); a stub hands out the same triangle in every call of a case, so the
mover's contact count in the oracle is 0 or 5 (see the mutation notes).

### C lookups

`func_8010AAC0` (kind "unverifiable partly": the radius, lift and filter derivation and the facing test, which the plan C3 gives only by its callees): the C and the assembly
(`B/oracle_build/us`, `objdump`) showed that the radius is `marker_radius * (factor * collision_scale)` with the constant first (`0.6`/`0.5` times the scale, then the product with the
radius: the grouping the port copies), that the lift is compared against the marker's `+0x20` read as a signed halfword converted to float (the plan says "the marker centre's `y`"), that the
state's fields +0x00, +0x0C, +0x10, +0x18, +0x1C, +0x50, +0x54, +0x55, +0x56 are zeroed and the others left unset, that the move is `position - previous` taken before the mover runs, that the
wall normal is copied only on a hit, and that the facing test runs only if `stuck` (+0x54) is 0. `func_8010ACE0`: the guard is the same code as `func_8010AE30`/`func_8010AF8C` (part a).
No other lookup.

### Findings

- **[B-10]** The mover (`func_800D4584`) flushes subnormal sums as the console does and the port does not: one of 600 cases of `func_8010AAC0` with the specials on (a query position of
  1.4694e-38 against 1.4667e-38). The three entries carry `b10 = "..."` (the reason of `collision_resolve_mover.toml`, whose row stands for the same code) and a row in `deviations_sec5.md` (unreachable).
- **[A]** The adapter's `in_mover` switch: a mover query is told from a step's by the progress flag call that opens every mover run; the original has no such state (it is the adapter's logging only).
- **[A]** The mover's contact normal is the stub's normal unchanged for the sweeps the oracle draws; the facing boundary is therefore reachable (-cos 20 degrees exactly: `normal = (-0.9396926, 0, 0)` for a move along +x).
- **[Q]** `func_8010AAC0` calls `func_8010A698` and `func_8010A654` (the own-prop flag helper) and `func_8010A40C` without the actor argument in the C; the register still holds it ([D], as the plan's [D] forms): the port passes the actor (the helper `with_own_prop_not_solid` of part a).
- **[A]** The solid bit of the actor's own prop is cleared and restored around the step as in `wall_segment_step`; the stubs do not read it, so the oracle does not see a step that leaves it alone (the helper has its unit tests, part a).

### Mutation check notes (part c)

First job (ticket w7-0001, 61 mutants: the radius and lift constants and choices, the filter, `follows_ground` (each selector, the row), the move's direction and the mover's arguments, the
hit test, the normal's store (its field, its condition), the `stuck` test, the normalisation, the facing test (comparison, operands, sign, the constant and its neighbours), the answer, the
guard of selector 3, the move word's pass-through and the table's two selectors): 58 caught, 1 expected-equivalent, 2 survived, no build error, none not applied. Result:
`/home/lukas/banjo-tooie_refactoring/workers/w7/mut/w7-0001/result.md`.

- **c15 `raised < centre_y` as `<=`: equivalent** (both branches give the same value at equality; `expect = "equivalent"`).
- **c33 `contact_count != 0` as `> 1` and c34 as `& 1 != 0`: survived, unreachable by the oracle (not a gap the spec can close).** The stubs hand out one triangle (or none) per case
  (I17: an object stub's answer is the same in every call), so every pass of the mover hits or none does: the contact count is 0 or 5 in all 600 cases (measured with a temporary counter,
  removed). Counts 1 to 4 need two different answers in one case. The original's test is `if (hit)` on the byte, which the port copies as `!= 0`.
- No spec change followed the first job. The second job (the final result) re-runs c15, c33 and c34 on the final tree.

The wrapper `with_own_prop_not_solid` around the step is not mutated (as for `wall_segment_step` in part a: the stubs do not read the bit; the helper's unit tests see it).
Runs: oracle until green 2; gate runs: see the final answer.
