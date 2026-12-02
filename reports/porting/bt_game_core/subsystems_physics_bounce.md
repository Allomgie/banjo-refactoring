## Findings: bt_game_core::subsystems::physics::bounce (unit l9/bounce, wave 4d; from overlays/ch/bounce.c)

The whole TU of `plans/4d/l9/bounce.md`: 15 functions in the mapping, 14 ported (one of them the empty free), one dropped
(`chbounce_entrypoint_4`, no caller, D-20, F5). Specifications `verification/specs/bt_game_core/subsystems/physics_bounce.toml`
(9 entries), `physics_bounce_as.toml` (`_7` alone), `physics_bounce_territory.toml` (`_8` with the territory's query
answering -1) and six focused files (`physics_bounce_drop.toml`, `physics_bounce_edge_cap200.toml`, `_edge_speed10`, `_edge_slope`,
`_edge_follow`, `_edge_rest`; see Verification), adapter `port_tests/src/subsystems_physics_bounce.rs` with the helper `subsystems_physics_bounce_world.rs`
(the generated trait impls of the adapter's world), oracle test `port_tests/tests/subsystems_physics_bounce.rs`.

### Ported

`subsystems/physics/bounce.rs`, plus `PresentationFlags::set_bounces` in `actors/framework/flags.rs` (P4-02, Q-4dL9-18) and
`Physics::bounce` now holding `bounce::BounceSpawner` (the provisional declaration of wave 4b's K0-D is completed, R-field):

| Original | Rust | Plan |
|---|---|---|
| `chbounce_entrypoint_0` | `BounceSpawner::reset` | F1 |
| `chbounce_entrypoint_1` | `free_bounce` (empty; the call stays so that the log has it) | F2 |
| `chbounce_entrypoint_2`, `_3` | `BounceSpawner::set_angle`, `set_yaw` | F3, F4 |
| `chbounce_entrypoint_4` | dropped (no caller; its body passes the actor pointer as the row number) | F5 |
| `func_80800078_chbounce` | `pick_drop` (private) | F6 |
| `func_80800190_chbounce` | `spawn` with `start_record` (private) | F7 |
| `chbounce_entrypoint_5` | `start_bounce` | F8 |
| `chbounce_entrypoint_6` | `spawn_bounce` | F9 |
| `chbounce_entrypoint_7` | `spawn_bounce_as` (`bounce_sound_of`) | F10, F16 |
| `func_808007B8_chbounce` | `sweep` (private) | F11 |
| `chbounce_entrypoint_8` | `update_bounce` (`fly`, `bounce_off`, `rest`, `follow_limit`) | F12 |
| `chbounce_entrypoint_9` | `bounce_velocity_mut` | F13 |
| `chbounce_entrypoint_10` | `bounce_is_fresh` | F14 |
| `func_80800F74_chbounce` | `stop_bounce` (private) | F15 |

Types: `BounceRow` (T26), `BounceFlags` (T27), `BounceStage` (T28), `Bounce` (T29, the record of data block 2),
`BounceSpawner` (T21). The aliases follow main's convention (`chbounce_entrypoint_N`, not the plan's `_chbounce_...`).

### Missing service methods declared

Main has no typed data block 2, no marker-to-actor lookup, no marker radius, no path follower lookup and no contact
sound that fit the plan's stand-ins (`KindStates`, `PopulationWorld`), and the coordinator asked to leave the concrete
`World` alone. So the unit declares one narrow trait, **`BounceWorld`** (in `bounce.rs`, nine methods, each one original
callee or group of calls that always go together): `resize_bounce_record` (`func_80100074`), `bounce_record_mut`
(`func_80100094`), `store_bounce_record` (no call of the original: the original works in the record's memory, the port
on a copy that it stores back before a call into the world), `actor_of_marker` (`func_80106790`), `spawn_at_point`
(`func_80108474`), `marker_radius` (`func_800EC708`), `path_follower_mut` (`func_80105494`), `play_contact_sound`
(`func_800C4B64`, `func_800C4B70`, `func_800C4B7C`, `func_8010D930`) and `deliver_message` (`func_8010108C`). The bound
`BounceEnv` is an aggregate trait with a blanket impl (the pattern of `PhysicsEnv` in `carry.rs`) over `ActorWorld`,
`PhysicsState`, `ManagerWorld`, `ProgressWorld`, `CheatWorld`, `CollisionWorld`, `GeometryWorld`, `ZoneWorld`,
`SceneWorld`, `EngineWorld` and `BounceWorld`. The concrete world implements `BounceWorld` when the typed block, the
follower and the sound exist (the coordinator's list of what is missing). `PhysicsWorld` is not extended; the spawner
setters (`set_angle`, `set_yaw`) are the methods of `BounceSpawner` that l9/combat calls.

### Verification

Kind `snapshot`. The scene: the three spawn words, the spin and the 34 rows (state), one actor object with its marker and
prop (`_5`, `_8`, `_9`, `_10`) or a point object (`_6`, `_7`), and the objects the stubs hand out (the record, the
spawned actor, the follower). Stubs: `func_80100074`, `func_80100094`, `func_80106790`, `func_80108474`, `func_80105494`,
`func_800EC708`, `_gclevel_entrypoint_3`, `func_800D3E40`, `func_800EA068`, `func_800DA9E4`, `func_800CC338`,
`func_800BF0E0`, `func_800BEF00`, `func_800C6B78`, `func_800C6A7C`, `func_800BECCC`, `func_8010108C`, `func_800C4B64`,
`func_800C4B70`, `func_800C4B7C`, `func_8010D930`, `func_80104580` (the first call of an update, logged by the adapter
before the port runs) and `func_800FFAB0` (the deletion mark, logged after the port ran). The prop-flag functions, the
random numbers, the vector helpers and `func_800D8FF8` run for real on both sides.

| Entry | Cases |
|---|---|
| `_0`, `_1`, `_2`, `_3` | the spawn words and the spin; floats with the B-10 specials |
| `_5`, `_6` | rows 0 to 33, counts -1 to 3 (no spawn for 0 and below), flags from the single bits and combinations (thrown, fixed yaw, follows path), the random drop with both levels, the cheat and the map option, the factor branch (speed factor other than 1.0), a spawn that fails (NULL) |
| `_7` (own file) | as `_5` with counts 1 to 3 and the ids of the seven special sounds |
| `_8` | stage flying and resting, every flag bit, ages around 1.2, rows, spins around 0.1, the fall limit, sweeps that hit or miss against the map and the providers, a path follower; the territory's volume drawn, and -1 in the own file |
| `_9`, `_10` | any bits in the row's byte and the ready bit |

The focused files exist because the first mutation round (22 survivors) showed cases that the main files draw too
rarely; each pins the fields of one case and keeps the rest random (300 cases each):

| File | Entry | Pins | Kills |
|---|---|---|---|
| `_drop` | `_6` | the row's actor id 0x229, a seed whose first draw is the largest roll under the repeat chance | the drop's levels, the 0.05 chance |
| `_edge_cap200` | `_8` | flying, damping 1, velocity and normal that leave at exactly 200 with a steep normal | `speed < 200` |
| `_edge_speed10` | `_8` | flying, damping 1, normal 0, speed exactly 10 | `speed < 10` |
| `_edge_slope` | `_8` | flying, damping 1, a velocity and the normal (1, 1, 1) that scale to y 0.75 | `normal.y > 0.75` |
| `_edge_follow` | `_8` | flying, rows with y range 2 and base 0, velocity y -1 | the follower's landing boundary |
| `_edge_rest` | `_8` | resting, spin 0, actor height 0, floor level from {1000, 999, 1001, 0, -1000} | the yaw's wrap and the fall limit |

The adapter's `_9` writes a sentinel through the returned velocity reference and answers with the offset where it landed
(+0xC or not), so the field returned is compared, not assumed.

The level test and the progress flag stubs draw a value per call (`per_call = 2`): with one value for both calls the two levels
were always open or closed together, and the second level's drop was unreachable (found by mutants 26 and 30).

Runs: oracle 9 (`w2-o0001` to `w2-o0009`, the last green: 3 main files and 6 focused files, 17 entry lines, 0 mismatches,
0 undefined); full gate: 4 (the first RED on `doc` and on the runner's `clippy::too_many_arguments`, the second green, the third RED on the runner's relocated sweep, which found the link address among the stub's arguments; the last one after the final edit).

### Deviations from the plan

| Plan id | What was done | Why | Evidence |
|---|---|---|---|
| §2/§4 (`KindStates`, `PopulationWorld` stand-ins) | the narrow trait `BounceWorld` (above) | main has none of them; the coordinator: leave the concrete `World` alone | grep of main |
| T26 (`#[derive(Default)]` for `BounceRow`) | a manual `Default` | `ActorId` has no `Default` | compiler |
| aliases `_chbounce_entrypoint_N` | `chbounce_entrypoint_N` | the convention of main | grep of main |
| F10 | `spawn_bounce_as` returns `Option<ActorIndex>` but is `Some` for every case that does not panic | the plan's signature; the original reads through null after a failed spawn (G16) | C |
| F2 | `free_bounce` is a free function with the alias, not only the `PhysicsWorld::free_bounce` method of 4d-0 | the call stays in the log; the world forwards | the plan's F2 |
| record bytes | the port keeps no field for +0x25 (set to 0x81 by the spawn, read by nobody) and the low 13 bits of +0x26 | no reader; the adapter keeps them | C lookup, oracle compares them |

### Glitch candidates and narrowed domains

* G15: a row of 34 or more (`start_bounce`, `spawn_bounce`, `spawn_bounce_as`, a record whose row is past the table):
  "bounce: no row {row}"; DEVIATIONS row, unit test `a_row_past_the_table_panics`. The oracle's domain is rows 0 to 33.
* G16: "bounce: actor without a bounce record" (`bounce_velocity_mut`, `bounce_is_fresh`, `update_bounce`, `sweep`, and
  `spawn`'s own record) and "bounce: no actor spawned" (`spawn_bounce_as` when the last spawn failed or the row spawns
  nothing, count 0 or below: the original then looks the record up for NULL); DEVIATIONS row. The oracle's domain: the
  record stub is not NULL, and `_7` has its own file with counts 1 to 3.
* G17: the factor branch of the spawn is unreachable in the game (only `reset` and the branch write the word, both
  1.0); kept, and compared in the oracle (the case sets the factor).
* [A] The spawn leaves some fields of the record as the allocation of data block 2 holds them (the count, and for a
  thrown object the spin and the yaw); the port starts from a default record. The oracle's cases make the allocation
  zero (layout `BounceFresh`); whether `func_80100074` zeroes the block was not examined. If it does not, the original's
  count is stale after a spawn: no caller of the game reads it before the first contact, which increments it.

### C lookups

The plan has contract rows but not the bodies; every function was read (all of `ch/bounce.c` but the table), because the
plan is silent on the constants and on the order of calls: the sweep radius share (two thirds of the marker's radius,
0.6666667), the 3 sub-steps, the lift of `from` and `to` by the radius and the lowering after, the gravities 4000 (flag
0x100), 750 (0x800) and 1500, the rest test (`speed < 200 && normal.y > 0.75 || speed < 10`, with the scaled normal),
the cap of 800, the sound fade (`func_800F10B4` with 1 to 4 and 1 to 0.65), the grace of 1.2 s, the path follower's
landing test (integer half range plus base), the fall limit (1000 below the floor), message 0x4D and its answer test, the
drop's chance (0.04998779296875), the ids 0x229, 0x196, 0x197, the flag ids 0x30 and 0x31, the seven ids with their own
sound. The order of the lookups (`func_80100094` once at the start of an update, once at the start of the sweep and
once after the spawn's draws) and the arguments of `func_8010D930` (the record's place and, unseen by the oracle, the address of
`D_808014AC_chbounce`) come from the C. `chbounce_entrypoint_4` reads `chbounce_entrypoint_6(this, vec)`. While reading
the C I saw the initialised rows of `D_80800FE0_chbounce`; none of their values is written into the port, the tests,
the specifications, the notes or this report.

### Findings

* G15, G16 (DEVIATIONS rows, fragment `deviations.md`).
* D: the allocation assumption, the factor branch, the result of `_5`/`_7`, the dropped `_4`, `D_808014AC_chbounce` as
  an address (fragment `decomp_notes.md`).
* The deletion mark's own effect on the presentation word (the deletion bit) is the original's stub's (`func_800FFAB0`),
  so the adapter writes back only the bounce bit of that word (the first oracle run showed the difference).
* Arguments the oracle cannot see: the position and the sound script that `play_contact_sound` carries (the adapter
  logs the record's place; the fourth argument of `func_8010D930`, the address of `D_808014AC_chbounce`, is not in the
  stub's arguments: a link address would differ in the runner's relocated sweep, which found it).

### Fragments

`integration/mapping.toml` (`overlays/ch/bounce.c`, status `ported`), `deviations.md` (2 rows), `decomp_notes.md` (5 rows),
`types.toml` (`BounceSpawner`, `BounceRow`, `Bounce`), `lib_rs.txt` (the adapter). No `deferred.toml`. Helper (a module
without `SPEC` and `candidate`, to get a `pub mod` line without a registry entry): `subsystems_physics_bounce_world`.

### Mutation check

`scripts/mutants.toml` has 205 mutants (flags, stage values, the drop's logic and constants, the sweep, each boundary and
constant of the contact, the rest and the fall check). Round 1 (`w2-0001`): 183 caught, 22 survived. Of those:

* Equivalent or not observable by the oracle (8): 48 (`row & 0x7F`: a row is under 34 here, G15), 104 (the sign of the
  territory's bounce-back normal: the reflection and the rest test use the normal scaled by `2 * along`, so its sign
  cancels), 114 (`from.y` lowered after the sweep: `from` is a local not read again), 122 (the prop flag cleared around
  the provider sweep: the stub cannot see it and it is restored), 127 (`invalidate_floor`: the original's callee is a
  stub, the actor's floor record is none in every case; the call is logged by the adapter), 146 (the store before the sweep:
  the sweep reads only the record's flags, which the flight does not change), 163 (the up normal's sign: as 104), 177
  (`800 <= speed`: setting the length to the same 800 leaves the velocity unchanged).
* Spec gaps, closed by the focused files and the `_9` sentinel (14): 26, 30, 33 (`_drop`), 98 (`_9`), 131, 132, 133, 194,
  196 (`_edge_rest`), 150 (`_edge_follow`), 181 (`_edge_cap200`), 182, 183 (`_edge_slope`), 184 (`_edge_speed10`).

Round 2 (`--only` the 14 spec-gap mutants, after the focused files): 12 caught; 26 and 30 survived because the level stubs
gave both levels one value (fixed with `per_call = 2`). Round 3 (`--only` 26, 30): both caught. Round 4, the whole job on the final tree (after dropping the link address from
the stub's arguments): only the 8 equivalent mutants survive. The final result's source hash is the
final tree's. The 8 equivalent ones stay survivors by design; none needs a unit test beyond `a_row_past_the_table_panics`
and the three others in `bounce.rs`.
