## Findings: bt_game_core::actors::framework::player_sense (from `core2/1EE5DF0.c`; wave 4a, step K0-g3)

Of the plan `g3/player_sense.md` (38 framework functions of the TU, 8 more are
physics') step K0-g3 ports 5, the level-0 core. The other 33 are K1 and the plan's
rest.

Specification `verification/specs/bt_game_core/actors/framework/player_sense.toml`,
adapter `port_tests/src/actors_framework_player_sense.rs`, oracle test
`port_tests/tests/actors_framework_player_sense.rs` (500 cases per function).

### Functions ported

| Original | Rust item | Cases | Mismatches | Cases and traps |
|---|---|---|---|---|
| `func_8010D1E8` | `refresh_player_sense` | 500 | 0 | the four words of the stubs are drawn from 0, 1, 0x10000, -0x10000, -1, 0x7FFF, 0x8000, 0x12345678, i32::MIN in half of the cases; the position comes through an out-parameter that points into the block `D_80136F50`; the list of players in range stays; the stored `present` and `noticeable` are the low halves of the words |
| `func_8010D23C` | `PlayerSense::present` | 500 | 0 | the halfword over its range, sign-extended into the `int` result |
| `func_8010D254` | `PlayerSense::position` | 500 | 0 | copies the position to the caller's array |
| `func_8010CAC0` | `PlayerSense::player_within` | 500 | 0 | the centre on the radius along each axis and on a 3-4-5 triangle, one ulp either side of it; the radius over 0, 1, 0xFFFFFFFF (-1), 0x80000000 and 0x7FFFFFFF; `present` 0 in a sixth of the cases (and its special values 0, 1, -1, 0x7FFF, -32768) |
| `func_8010CB0C` | `PlayerSense::player_within_cylinder` | 500 | 0 | the position on the circle's radius, on the top bound and on the bottom bound (heights relative to the centre, inclusive; the circle exclusive), one ulp either side; negative radius, top and bottom |

The state is one block of 0x40 bytes at `D_80136F50` (position, the two halfwords,
the two words, the eight slots, the count and the cursor), set at random in every case
and compared whole.

The oracle compares the stubs' log: for the refresh, the position stub first, then the
four words in the original's order (position, present, noticeable, transformation,
movement class).

Unit tests (`bt_game_core`): the guard while the player is not present, the sphere's
surface (inclusive) against the cylinder's circle (exclusive) and heights (inclusive), the
radius read as a signed integer, the refresh (low halves, order of the up-calls, the list
of players untouched).

### Bridge, call sites and shared files

`PendingFramework::refresh_player_sense` and `PendingFramework::player_sense_position`
are removed (`world.rs`). Stage F's call sites, all in `manager.rs`:

- `update`: the bounds gain `PlayerWorld`; the call `world.refresh_player_sense()`
  (line 200) is `refresh_player_sense(world)`; the reference point
  `world.player_sense_position()` (line 204) is
  `world.framework().player_sense.position()` (the original copies it with
  `func_8010D254`);
- `run_first_updates` (line 491): `refresh_player_sense(world)`, bounds gain
  `PlayerWorld`; `settle_actors` (line 508) gains `PlayerWorld` as it calls it;
- the unit-test world of `manager.rs` and of `markers.rs` lose the two methods; the
  manager's gains a `PlayerWorld` impl.

In the runner: `actors_framework_manager.rs` (the adapter's world implements
`PlayerWorld`; the sense is a state block `player_sense` read by
`actors_framework_player_sense::sense_from_bytes` and written back) and
`actors_framework_markers.rs` (the two methods removed).

Stage F's specification `manager.toml`: `func_8010D1E8` and `func_8010D254` (with
`func_800EE7F8`) move from `stubs` to `allow` in `func_800FF62C` (and `func_8010D1E8` in
`func_801001D8` and `func_801002C0`); their callees (`func_8008FE68`, `func_80090128`,
`func_80090150`, `func_8008FD48`, `func_8008FF6C`) are stubs; a state word
`player_sense` (the block) and its layout are added. Stage F's four oracle tests stay at
0 mismatches (array 4800, messages 4400, manager 9200, markers 14000 cases).

Shared files touched in the port repository: `player_sense.rs` (the module K0-D
created), `world.rs` (the two removals), `manager.rs` (above), `markers.rs` (the test
world), `manager.toml`.

### Deviations from the plan

None.

### Narrowed domains and glitch candidates

None. `player_within` keeps the plan's `u32` radius (§5.4, Q-g3-14) and reads it as the
original does, through `i32`.

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_8010D1E8`, `func_8010D23C`, `func_8010D254` | plan unclear (types) | `D_80136F5C` and `D_80136F5E` are `s16`; `func_8010D1E8` is declared `int` without a `return` (both callers ignore the value); `func_8010D254` copies through `func_800EE7F8` with the destination as an `s32` |
| `func_8010CAC0`, `func_8010CB0C` | plan unclear (conversions) | both convert their `u32` parameters with `(f32)(s32)`; the guard is `D_80136F50.active == 0` (the halfword, so -1 and 0x7FFF are present) |

### Findings

- **[D]** `func_8010D1E8`: declared `int`, no `return`. DECOMP_NOTES row.
- **[D]** `func_8010CAC0`, `func_8010CB0C`: unsigned parameters read as signed. DECOMP_NOTES row.
- **[E]** The refresh stores each value as soon as the up-call returns it, in the original's order.
- **[A]** The five accessors of `PlayerWorld` the refresh uses are the plan's seven-method trait of step K0-D; the names are the plan's (Q-g3-23).
- **[A]** B-10: the specification keeps the subnormal special values on; the ulp cases avoid values next to zero (a subnormal operand stops the console, and no game value is one). No deviation of §5.


## Step K1 (wave 4a)

| Original | Rust | Cases | Mismatches | Notes |
|---|---|---|---|---|
| `func_8010D640` | `player_or_camera_position_in_play` | 500 | 0 | the player's position (stub `func_8008FE68`) when the sense says present and `func_800DB9B0` (stub) says no cutscene, else the camera's (`func_800E3980`, checked in the machine code: the C is cut off after the first branch); the destination is an object so the stubs' out argument is a reference both sides log |

Deviations from the plan: none. C lookups: `func_8010D640` (the decompiled text ends after the first branch; the machine code shows the camera call in the else path). Glitch candidates: none.


## The rest of the plan (wave 4a, worker w5, "4a rest player_sense")

Of the plan's 38 framework functions, K0 and K1 ported 6; this step ports the other
32: the 31 the brief lists and `func_8010CE28`, a K&R definition (`actor`, `angle`
untyped) that the unit's list and the skeleton missed (the mapping and the plan have it as
F21; `faces_player` needs it). The 8 physics functions of the TU stay out.

Specifications: `verification/specs/bt_game_core/actors/framework/player_sense.toml`
(extended; 500 cases per function) and `player_sense_notice.toml` (new, 400 cases:
`func_8010D5DC`, the hook, with the kinds as I19 callbacks as `messages.toml` has them).
Adapters: `port_tests/src/actors_framework_player_sense.rs` (extended: one world for the
sense, the party, the territory, the camera, the frame's time step and the group-1 turn)
and `actors_framework_player_sense_notice.rs` (new, a helper-sized copy of the messages
adapter's world); oracle tests `tests/actors_framework_player_sense.rs` and
`tests/actors_framework_player_sense_notice.rs`.

### Functions ported

| Original | Rust item | Cases | Mismatches | Cases and traps |
|---|---|---|---|---|
| `func_8010D248`, `D278`, `D284` | `PlayerSense::noticeable`, `transformation`, `movement_class` | 500 each | 0 | the halfword sign-extended; the two words |
| `func_8010CB84` | `player_within_circle` | 500 | 0 | the position on the radius along x and z (strict), one ulp either side; the radius read as signed (-1, 0x7FFFFFFF, i32::MIN); present 0 in a sixth |
| `func_8010C9B0`, `C9FC`, `CA74` | `noticeable_player_within`, `_cylinder`, `_circle` | 500 each | 0 | as the three "present" tests but guarded by the `noticeable` halfword (its own special values); the callee's result passes through (C9B0 and CA74 have no `return`) |
| `func_8010C500` | `player_in_territory` | 500 | 0 | the territory word's group 0 (none), 1, 127, volume field 0; the volume query answers -1 in half of the cases; asked only with a territory |
| `func_8010C550` | `player_of_slot_in_territory` | 500 | 0 | as above; the slot's position (a local) is asked only with a territory; the slot over -3..10 |
| `func_8010C5C0`, `C668` | `player_in_territory_near_height`, `player_in_territory_between` | 500 each | 0 | the player's height on each bound (strict) and one ulp either side; the territory asked only when both height tests hold |
| `func_8010C710` | `squared_distance_to_player` | 500 | 0 (98 traps) | the actor 46340, 46341, 46342 from the player along each axis and on the diagonal (32767/32768): the conversion stops from 2^31 on both sides |
| `func_8010C754` | `distance_to_player` | 500 | 0 (102 traps) | as above; the root of the integer, truncated |
| `func_8010CD28`, `CD50`, `CE28` | `yaw_to_player`, `yaw_to_player_of`, `pitch_and_yaw_to_player` | 500 each | 0 (B-10 off) | float results compared bit for bit; the pitch is 360 minus the callee's |
| `func_8010CD88` | `faces_player` | 500 | 0 (B-10 off) | the tolerances set to the differences it computes (and one ulp off): the strict comparisons on their bound |
| `func_8010CE70` | `turn_to_player_and_animate` | 500 | 0 (B-10 off) | the step is an integer (-120..120, 0, 1, -1); only the case without an animation (see [A]) |
| `func_8010CEAC` | `turn_yaw_to_player_or_camera` | 500 | 0 (B-10 off) | the sense's `present` halfword chooses player or camera through `func_8010D600` (real); the store of the raw target yaw before the damped turn |
| `func_8010CBD0` | `player_body_sphere` | 500 | 0 | the slot as it comes (-3..10); the vector is an object so that the stub's out argument is a reference both sides log |
| `func_8010CC10` | `collect_players_within` | 500 | 0 | roster 0..8 drawn, per-slot presence, bodies on the bound (radii added) and one ulp either side; 324 of 500 cases find at least one |
| `func_8010CCE0`, `CCEC` | `PlayersInRange::rewind`, `next_player` | 500 each | 0 | count 0..8, cursor 0..9 (the domain), slots random |
| `func_8010CEF8`, `CFBC` | `player_touches_actor`, `player_touches_sphere` | 500 each | 0 | 0..5 hit spheres of the main player (random main slot incl. -1), one on the bound (radii added) at the first or the last place, one ulp either side; the height offset and radius integers |
| `func_8010D09C`, `D12C` | `predicted_position`, `predicted_anchor_position` | 500 each | 0 (B-10 off) | the frame's time step from a state word (above 0); anchors 0..9; the order of the three position queries |
| `func_8010D290` | `first_player_outside_transformations` | 500 | 0 | the main slot -1 and 0..7; presence and mask per call |
| `func_8010D350` | `player_crossed_by` | 500 | 0 (B-10 off) | skip -1 and 0..7; the cylinder's height grows with every present player tested (154 of 500 cases find a player) |
| `func_8010D490` | `nearest_player_in_cone` | 500 | 0 | an axis-aligned cone in two thirds of the cases, players on the axis at the length (one ulp either side), nearer, or tied with the player before; skip -1 and 0..7 (200 of 500 cases find a player; an eighth of the cones are 12000 long with the players at 9999, 10000, 10001 and 5000 along the axis, the bound of the original's starting distance of 1e8 squared) |
| `func_8010D600` | `player_or_camera_position` | 500 | 0 | the callee writes the destination (an object) |
| `func_8010D5DC` | `forward_player_notice` | 400 | 0 | `player_sense_notice.toml`; the reply of the hook is the result; 422 hook calls |

The oracle test now draws what the stubs answer and write (`harness::stub_outputs`): the
codec leaves them 0, and K0's test had given only the refresh's four words a value in half
of its cases, so its position stubs and `func_8010D640`'s presence and cutscene answers had
been 0 in every case. With them drawn, K0's and K1's five functions that use stubs stay at
0 mismatches.

Unit tests (`bt_game_core`: 14 new ones beside K0's five): the list of players in range (order, count and
cursor cleared, `slot_count` asked before every step, the end of the list, the panic of a ninth
hit and of a cursor beside the slots), the body sphere's bound, the first player outside
a mask (order of up-calls, the main slot skipped), the cylinder that grows with every present
player, the aim offset added to the zero vector, the hit spheres, the position of the player
or the camera, the readers, and the stop of a squared distance from 2^31. The territory, the
predictions and the turns are compared in the oracle test only (their worlds need all of
`SpatialWorld`, `EngineWorld` and `AnimationWorld`).

Mismatches found on the way, all on the test side or B-10: callees missing from `allow`
(`func_800EFB24`, `func_800EEAA4`, `func_80102A04`, `func_800EFE50`, `func_800F0064`), an
`Actor` layout without its pointer fields, the angle tables (installed from the build as
the angle tests do), stub outputs the codec leaves 0, and the B-10 divergences listed
below. The port itself differed from the original nowhere else. Runs until green: about
15 runs of the oracle test, 3 of the port gate, 1 of the whole suite (`gate_full.sh`).

### Bridge, call sites and shared files

The rest replaces no `PendingFramework` method (K0 removed `refresh_player_sense` and
`player_sense_position` already). Shared files touched: none. `PREVIOUS_POSITION` (the
anchor that is last frame's position) is declared in `player_sense.rs`, as the plan has it.
Everything the rest asks of the world is on main (R-D); no trait of its own was needed.

### Deviations from the plan

None. Two notes that are not deviations: `func_8010CE28` (F21) is in the unit although the
brief's list lacks it; `func_8010CEAC` stores the target yaw raw (`target_yaw = yaw`), not through
`set_target_yaw` (the original stores into +0x54 without a wrap; the plan says "the store").

### Narrowed domains and glitch candidates

| Where | Domain or glitch | Panic message | DEVIATIONS row |
|---|---|---|---|
| `collect_players_within` (F26) | a ninth hit would write the count word; the roster has eight slots (Q-g3-22: the stub of `slot_count` is 0 to 8) | "players in range: a ninth player would be written past the eight slots" | glitch candidate, unreachable |
| `PlayersInRange::next_player` (F28) | a cursor below the count outside the eight slots reads beside the block; the specification's cursor is 0..9, its count 0..8 | "players in range: the cursor lies outside the eight slots" | glitch candidate, unreachable |
| `nearest_player_in_cone` (F35) | the point handed to `func_800F5BF0` is never written in the original; the port hands in zero (the plan decides, no panic) | none | glitch candidate, unknown |
| `predicted_position`, `predicted_anchor_position` (F31, F32) | a frame time of 0: the factor is infinite and the console stops on 0 times infinity; the port yields NaN (the standing "invalid operation" row of VERIFICATION §3). The specification's time step is above 0 | none | [A] below |
| `player_crossed_by`, `nearest_player_in_cone` | `skip` outside -1 and 0..7 skips nobody (plan, O5); the specification draws -1 and 0..7 | none | - |

### C lookups

I read the decompiled C of the whole TU once, at the start (it is 628 lines of small
functions), to check the plan's rows against the code, and the machine code of the functions
the plan marks [D]. Nothing else was read.

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_8010CE28` | plan unclear | a K&R definition of the TU that the unit's list lacks: `*angle = 360.0f - *angle` after `func_800F18FC`, which stores the yaw first |
| `func_8010C754` | [D] | the machine code converts the integer result of `func_8010C710` (`cvt.s.w`) before `sqrtf`; `$a0` still holds the actor, so the call without an argument works |
| `func_8010C9B0`, `CA74`, `CD28`, `CD50`, `D5DC`, `D600` | [D] | the callee's result stays in `$v0` / `$f0` (checked in the machine code, all six); `func_8010D600` reloads `dest` into `$a0` in the delay slot of its branch, so both branches pass it |
| `func_8010CEAC` | [D] | the three constants are passed as integers (`0x3DCCCCCD`, `0x40800000`, `0x43340000`): with a pointer first, o32 puts them in `$a1` to `$a3`, where `func_80102BF8` reads 0.1, 4.0 and 180.0; the store is raw |
| `func_8010CEF8` | [D] | `f32 point` is one float used as a vector of three; the frame has room (checked in the machine code) |
| `func_8010D490` | unverifiable (the glitch) | `func_800F5BF0` (`core2/1ECE0B0.c`) adds the player's aim offset (`func_800EF04C`) to the point it is given: the uninitialised local is a real read, as the plan says |

### Findings

- **[G, unknown]** `func_8010D490`: the point passed to `func_800F5BF0` is never written; the callee adds the aim offset to stack residue. DEVIATIONS row.
- **[G, unreachable]** `func_8010CC10` (a ninth hit), `func_8010CCEC` (a cursor beside the slots): DEVIATIONS rows.
- **[D]** `func_8010C9B0`, `CA74`; `C754`; `CD28`, `CD50`, `CE28`; `CEAC`; `CEF8`; `D5DC`, `D600`: DECOMP_NOTES rows.
- **[E]** The loops over the roster ask `slot_count` before every step (F26, F34, F35), as the original's condition does; `predicted_anchor_position` asks its anchor after the last frame's position and before the vector steps, which read nothing the party can see; the cylinder's height of `player_crossed_by` is one variable that grows in the loop.
- **[A]** B-10: the specification keeps the subnormal special values on for every function except `func_8010CD28`, `CD50`, `CE28`, `CD88`, `CE70`, `CEAC`, `D09C`, `D12C` and `D350`, which switch them off with a reason (1, 11, 4, 3, 4, 21, 10, 16 and 3 of 500 cases differ with them on; none with them off): world coordinates and angles driven to a target are not subnormal. DEVIATIONS §5 rows.
- **[A]** `func_8010CE70`: only the case without an animation is compared, as for `func_80102844` in `rotation_flags_floor.toml`; the animation's start needs the animation pool and is compared in `animation.toml`. A mutant that drops the animation argument survives (expected equivalent).
- **[A]** `func_8010D09C`, `D12C`: the oracle's time step is above 0. At 0 the console stops on 0 times infinity (a zero component of the move), where the port yields NaN.
- **[A]** `func_8010D490`: the stub writes the point, so the port's zero start cannot be seen; a mutant that starts at (1, 0, 0) survives (expected equivalent).
- **[A]** The cached position's whole-unit values and the radii on the thresholds keep sums and squares exact; the ulp cases avoid values next to zero (a subnormal operand stops the console).
