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
