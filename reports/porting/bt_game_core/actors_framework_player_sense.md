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
