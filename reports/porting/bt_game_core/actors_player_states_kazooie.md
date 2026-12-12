# Port report: `actors::player::states::kazooie` (S4, four translation units)

## Wave 4d unit s4/kazooie — Kazooie alone: `bs/kaz.c`, `bs/kaz/move.c`, `bs/kaz/still.c`, `bs/kaz/jump.c`

Worker w5, session W4_P04. Status: **58 of 58 functions ported and verified** (8804 bytes, nothing dropped), in
`crates/bt-game-core/src/actors/player/states/kazooie.rs` and its submodules `walk.rs` (move.c), `idle.rs` (still.c) and
`jump.rs` (jump.c). The plan merges F10 (the three exit hooks `bskazjump_entrypoint_4`, `bskazmove_entrypoint_1`,
`bskazstill_entrypoint_5` are one `kazooie_state_exit`) and F24 (`bskazstill_entrypoint_4` and `func_808001A4_bskazstill` are one
`kazooie_stand_next_state`); every original keeps its `#[doc(alias)]`.

### Functions: cases, traps, mismatches (oracle run w5-o0016, the last one)

| Original | Rust item | Bytes | Cases | Traps | Mismatches |
|---|---|---|---|---|---|
| `bskaz_entrypoint_0` | `kazooie_shoes_changed` | 48 | 3000 | – | 0 |
| `bskaz_entrypoint_1` | `enter_kazooie_state` | 108 | 3000 | – | 0 |
| `bskaz_entrypoint_2` | `leave_kazooie_state` | 56 | 3000 | – | 0 |
| `bskaz_entrypoint_3` | `kazooie_jump_state` | 116 | 3000 | – | 0 |
| `bskaz_entrypoint_4` | `kazooie_attack_state` | 44 | 3000 | – | 0 |
| `bskazmove_entrypoint_1` | `kazooie_state_exit` | 32 | 3000 | – | 0 |
| `bskazstill_entrypoint_5` | `kazooie_state_exit` | 32 | 3000 | – | 0 |
| `bskazjump_entrypoint_4` | `kazooie_state_exit` | 32 | 3000 | – | 0 |
| `func_80800000_bskazmove` | `shoes_speed_range` | 160 | 3000 | – | 0 |
| `bskazmove_entrypoint_0` | `apply_kazooie_walk_speed` | 292 | 3000 | – | 0 |
| `func_808001C4_bskazmove` | `walk_attack_state` | 152 | 3000 | – | 0 |
| `func_8080025C_bskazmove` | `remove_shoes_on_b` | 52 | 3000 | – | 0 |
| `bskazmove_entrypoint_2` | `kazooie_walk_enter` | 268 | 3000 | – | 0 |
| `bskazmove_entrypoint_3` | `kazooie_walk_update` | 492 | 3000 | – | 0 |
| `bskazmove_entrypoint_4` | `kazooie_walk_hook` | 20 | 3000 | – | 0 |
| `bskazmove_entrypoint_5` | `start_run_animation` | 408 | 3000 | – | 0 |
| `func_80800754_bskazmove` | `follow_shoes_mode` | 60 | 3000 | – | 0 |
| `bskazmove_entrypoint_6` | `run_effects` | 360 | 3000 | – | 0 |
| `bskazmove_entrypoint_7` | `kazooie_run_exit` | 56 | 3000 | – | 0 |
| `bskazmove_entrypoint_8` | `kazooie_run_enter` | 192 | 3000 | – | 0 |
| `bskazmove_entrypoint_9` | `kazooie_run_update` | 448 | 3000 | – | 0 |
| `bskazmove_entrypoint_10` | `kazooie_run_hook` | 20 | 3000 | – | 0 |
| `bskazmove_entrypoint_11` | `kazooie_shoes_update` | 120 | 3000 | – | 0 |
| `func_80800000_bskazstill` | `next_fidget` | 48 | 3000 | – | 0 |
| `func_80800030_bskazstill` | `set_idle_mode` | 372 | 3000 | – | 0 |
| `func_808001A4_bskazstill` | `kazooie_stand_next_state` | 416 | 3000 | – | 0 |
| `bskazstill_entrypoint_4` | `kazooie_stand_next_state` | 32 | 3000 | – | 0 |
| `bskazstill_entrypoint_0` | `kazooie_idle_exit` | 60 | 3000 | – | 0 |
| `bskazstill_entrypoint_1` | `kazooie_idle_enter` | 76 | 3000 | – | 0 |
| `bskazstill_entrypoint_2` | `kazooie_idle_update` | 664 | 3000 | – | 0 |
| `bskazstill_entrypoint_3` | `kazooie_idle_hook` | 20 | 3000 | – | 0 |
| `bskazstill_entrypoint_6` | `kazooie_land_enter` | 72 | 3000 | – | 0 |
| `bskazstill_entrypoint_7` | `kazooie_land_update` | 68 | 3000 | – | 0 |
| `bskazstill_entrypoint_8` | `kazooie_land_hook` | 20 | 3000 | – | 0 |
| `func_80800758_bskazstill` | `kazooie_drone_exit` | 40 | 3000 | – | 0 |
| `func_80800780_bskazstill` | `kazooie_drone_enter` | 40 | 3000 | – | 0 |
| `func_808007A8_bskazstill` | `kazooie_drone_update` | 32 | 3000 | – | 0 |
| `bskazstill_entrypoint_9` | `kazooie_drone_hook` | 20 | 3000 | – | 0 |
| `func_808007DC_bskazstill` | `kazooie_rest_exit` | 40 | 3000 | – | 0 |
| `func_80800804_bskazstill` | `kazooie_rest_enter` | 40 | 3000 | – | 0 |
| `func_8080082C_bskazstill` | `kazooie_rest_update` | 64 | 3000 | – | 0 |
| `bskazstill_entrypoint_10` | `kazooie_rest_hook` | 20 | 3000 | – | 0 |
| `bskazjump_entrypoint_0` | `kazooie_jump_enter` | 464 | 3000 | – | 0 |
| `bskazjump_entrypoint_1` | `kazooie_jump_update` | 668 | 3000 | – | 0 |
| `bskazjump_entrypoint_2` | `kazooie_jump_exit` | 68 | 3000 | – | 0 |
| `bskazjump_entrypoint_3` | `kazooie_jump_hook` | 20 | 3000 | – | 0 |
| `func_808004C4_bskazjump` | `set_fall_phase` | 188 | 3000 | – | 0 |
| `bskazjump_entrypoint_5` | `kazooie_fall_enter` | 208 | 3000 | – | 0 |
| `bskazjump_entrypoint_6` | `kazooie_fall_update` | 452 | 3000 | – | 0 |
| `bskazjump_entrypoint_7` | `kazooie_fall_hook` | 20 | 3000 | – | 0 |
| `bskazjump_entrypoint_8` | `kazooie_drop_enter` | 252 | 3000 | – | 0 |
| `bskazjump_entrypoint_9` | `kazooie_drop_update` | 188 | 3000 | – | 0 |
| `bskazjump_entrypoint_10` | `kazooie_drop_exit` | 40 | 3000 | – | 0 |
| `bskazjump_entrypoint_11` | `kazooie_drop_hook` | 20 | 3000 | – | 0 |
| `bskazjump_entrypoint_12` | `kazooie_tumble_exit` | 60 | 3000 | – | 0 |
| `bskazjump_entrypoint_13` | `kazooie_tumble_enter` | 224 | 3000 | – | 0 |
| `bskazjump_entrypoint_14` | `kazooie_tumble_update` | 200 | 3000 | – | 0 |
| `bskazjump_entrypoint_15` | `kazooie_tumble_hook` | 20 | 3000 | – | 0 |

Specifications: `kazooie_base.toml` (5), `kazooie_move.toml` (16), `kazooie_still.toml` (20), `kazooie_jump.toml` (17), generated by
`scripts/gen_specs.py`. All four Kazooie overlays, `bashoes` and `batimer` are listed under `overlays` (plural; they load at
distinct addresses) and run for real (`"<overlay>:*"` and the named functions in `allow`), as do the animation controllers of
`core2`, the stick, yaw, physics and flag helpers. Every other callee is a stub of its original (the contract rows C1..C18). The
ROM table `D_808008A0_bskazstill` (4 bytes) is declared by symbol and size (`[[rom]]`); no value is written anywhere. The hooks'
getters return the address of the original's resident stub; the adapter matches the port's hook against the state's four.

### Deviations from the plan

- **One narrow trait for every external call.** The plan's per-owner traits would have put about 25 wide traits into the adapter
  (shoes, dust, steps, voices, state machine, drone, rest, input, ...). All calls of the four TUs outside the unit are the methods
  of one new trait `KazooieServices` (one method per original callee, each documented with the original's name);
  `KazooieBounds = PlayersState + KazooieServices + KazooieTablesWorld + KazooieMovesWorld`, with a blanket impl. The concrete
  world must forward each method to its owner's function. **A decision for the reviewer.** The player's own blocks (stick, shoes,
  physics, yaw, pitch, roll, animation, flags, timers, model, fall damage, scratch words) stay direct data accesses.
- **Drop's enter sets the four modes one by one**, not through `func_8009FFD8` as the other states do (the oracle showed it): the
  animation mode is the dual update (4), then yaw, turn and physics mode.
- **Jump's update asks the A button twice** (`bakey_released`), as the original does.
- **Shoes hooks.** The shoes block's change hook and update hook are the two functions `kazooie_shoes_changed` and
  `kazooie_shoes_update`; the specification narrows the block's two hook fields to those values.

### C lookups

Decomp C of the four TUs; the callees' kinds and addresses from the symbol table; the hook tables of the four states (the order
exit, enter, update, interrupt and the interrupt entries: `_bskazshoessuckspline_entrypoint_0`, `func_80099B94`,
`func_8009AB78`, `_bsdrone_entrypoint_3`) read from the build's overlay data to name the stubs the getters answer with (the
values are not in the code); `func_8009D2D8` (the turn word at +0xFC) and `func_8008CA4C` from the asm.

### Glitch candidates and narrowed domains

- **Walk speed** (`bskazmove_entrypoint_0` and everything that calls it): a stick zone beyond 2 and a worn shoes mode outside 3
  to 5 make the port panic where the original reads stack garbage. The specifications narrow the zone to 0..2 and the shoes
  mode to 0..5 (DEVIATIONS row in `integration/deviations.md`).
- **Subnormal float into an integer conversion** (`bskazstill_entrypoint_2`, `bskazmove_entrypoint_3` and `bskazjump_entrypoint_0`, reached once the boundary draws put a stick or velocity value on a threshold): `b10` is set on this entry (the effect of
  DEVIATIONS section 5); unreachable through the callers.

### Declarations added or missing

Added: `IdleMode`, `AirPhase`, `KazooieTables`, `KazooieTablesWorld`, `KazooieMovesWorld`, `KazooieServices`, `KazooieBounds`, the
state id constants in `kazooie::ids`. Missing: nothing. `KazooieMovesWorld` stands for `kazooie_moves` (the claw clamber's
interrupt and the shock sparks), which a later unit ports.

### Deferred entries closed

None; none opened.

### Names across groups

`IdleMode`, `AirPhase` and `KazooieTables` are unique in the catalogue (grep of `mapping/types.toml`).

### Helpers (new `port_tests/src` modules without `pub const SPEC:`)

`actors_player_states_kazooie_world` (the adapter's world, load and store of the player's blocks).

### Files and fragments

Port: `kazooie.rs`, `kazooie/walk.rs`, `kazooie/idle.rs`, `kazooie/jump.rs`, the four specifications. Runner: the adapter
`actors_player_states_kazooie.rs`, the helper `actors_player_states_kazooie_world.rs`, the test
`port_tests/tests/actors_player_states_kazooie.rs`, `lib.rs`. Fragments in `integration/`: `mapping.toml` (four TUs),
`types.toml`, `deviations.md`, `lib_rs.txt`.

### Gate and oracle runs

Oracle runs: 16 (w5-o0001 to w5-o0016, the last three at 3000 cases, o0016 with the test drawing the `random_bool` stubs per case): the first five found the specification's apparatus (undeclared physics bytes, loaded
overlays' stub names, out-parameters, the hooks' domain); the later ones the two real findings above (drop's enter, jump's second
button query). The mutation result and the gate result are in the messages to the coordinator.

### Mutation testing (203 mutants)

Round 1 (w5-0001): 167 caught, 6 build errors (removed from the generator), 36 survived; two re-runs of the survivors left 17.
Cause of the rest: the harness draws the special values of a specification only into the fields of the struct the case's input
points to, not into the blocks that struct points to (`draw_fields` skips pointer fields), so the stick, physics and state
blocks never got their thresholds. The test now sets them itself (`BOUNDARY` in `tests/actors_player_states_kazooie.rs`:
velocity x at 0, 3, 3.5, 18, 18.5, 200, 250, 250.5, the previous state at the walk (0xBC), velocity y at 0 and 700, z at 0, stick distance 0 and 1, zone position 0.8,
zone 0 to 2) and draws the `random_bool` stubs per case (all no in a quarter of the cases, all yes in an eighth, else each by itself, so that a branch under test is not always overridden by a later query). The last round re-runs the 17 survivors of the earlier re-runs on the final tree:
every one is caught except the equivalent ones below (the ticket and the counts are in the message to the coordinator).

Equivalent (each with its argument):

- `walk-83-0`: the dead zone's value 0.0 to 1.0 is interpolated between the bounds 0 and 0 (`lerp(value, 0, 0)` is 0).
- `jump-76-0`, `jump-76-1`, `jump-138-0`, `jump-372-0`: the controller's `set_subrange` and `set_end_and_duration` keep only the
  fractional part, and an end of exactly 1.0 stays 1.0, so 1.0 for 0.0, 1.5042 for 0.5042, 1.6667 for 0.6667 are the same values.
- `jump-256-0`: the fall's enter clamps a rising vertical velocity above 700 to 700; at exactly 700 the clamp writes 700, so `>=`
  and `>` leave the same value.


## Wave 4d unit s4/kazooie_moves — Kazooie's moves: `bs/kaz/{die, hatch, ow, shock, shoesspringjump, shoessuckspline, spring, wingwhack}.c`

Worker w5, session W4_P04. Status: **60 of 60 functions ported and verified** (9924 bytes, nothing dropped), in
`crates/bt-game-core/src/actors/player/states/kazooie/{die, leg_spring, hatch, shock_jump, ow, springy_step_shoes,
claw_clamber_boots, wing_whack}.rs`; every original keeps its `#[doc(alias)]`. The unit's external calls are the methods of one
narrow trait `KazooieMovesServices` (in `die.rs`), gathered with the first unit's bounds in `KazooieMovesBounds`; the first
unit's `KazooieMovesWorld` stays the seam (its world forwards the claw clamber's interrupt and the shock sparks to this unit's
functions). Specifications: `verification/specs/bt_game_core/actors/player/states/kazooie_{die, leg_spring, hatch, shock_jump, ow,
springy_step_shoes, claw_clamber_boots, wing_whack}.toml`, generated by `scripts/gen_specs.py` of the worker.

### Functions: cases, traps, mismatches (oracle run w5-o0017, the last one)

| Original | Rust item | Bytes | Cases | Traps | Mismatches |
|---|---|---|---|---|---|
| `func_80800000_bskazdie` | `dust_ring` | 140 | 3000 | – | 0 |
| `bskazdie_entrypoint_0` | `kazooie_die_enter` | 468 | 3000 | – | 0 |
| `bskazdie_entrypoint_1` | `kazooie_die_update` | 404 | 3000 | – | 0 |
| `bskazdie_entrypoint_2` | `kazooie_die_exit` | 88 | 3000 | – | 0 |
| `bskazdie_entrypoint_3` | `kazooie_die_hook` | 20 | 3000 | – | 0 |
| `func_80800000_bskazspring` | `leg_spring_speed` | 100 | 3000 | – | 0 |
| `func_80800064_bskazspring` | `set_leg_spring_phase` | 480 | 3000 | – | 0 |
| `func_80800244_bskazspring` | `kazooie_leg_spring_exit` | 44 | 3000 | – | 0 |
| `func_80800270_bskazspring` | `kazooie_leg_spring_enter` | 48 | 3000 | – | 0 |
| `func_808002A0_bskazspring` | `kazooie_leg_spring_update` | 356 | 3000 | – | 0 |
| `bskazspring_entrypoint_0` | `kazooie_leg_spring_hook` | 20 | 3000 | – | 0 |
| `func_80800000_bskazhatch` | `set_hatch_stage` | 168 | 3000 | – | 0 |
| `func_808000A8_bskazhatch` | `kazooie_hatch_exit` | 44 | 3000 | – | 0 |
| `func_808000D4_bskazhatch` | `kazooie_hatch_enter` | 52 | 3000 | – | 0 |
| `func_80800108_bskazhatch` | `kazooie_hatch_interrupt` | 220 | 3000 | – | 0 |
| `func_808001E4_bskazhatch` | `after_hatch_state` | 60 | 3000 | – | 0 |
| `func_80800220_bskazhatch` | `kazooie_hatch_update` | 592 | 3000 | – | 0 |
| `bskazhatch_entrypoint_0` | `kazooie_hatch_hook` | 20 | 3000 | – | 0 |
| `bskazshock_entrypoint_0` | `shock_sparks` | 64 | 3000 | – | 0 |
| `bskazshock_entrypoint_1` | `kazooie_shock_bounce_enter` | 388 | 3000 | – | 0 |
| `bskazshock_entrypoint_2` | `kazooie_shock_bounce_update` | 628 | 3000 | – | 0 |
| `bskazshock_entrypoint_3` | `kazooie_shock_bounce_exit` | 52 | 3000 | – | 0 |
| `bskazshock_entrypoint_4` | `kazooie_shock_bounce_hook` | 20 | 3000 | – | 0 |
| `bskazshock_entrypoint_5` | `kazooie_shock_jump_enter` | 356 | 3000 | – | 0 |
| `bskazshock_entrypoint_6` | `kazooie_shock_jump_update` | 328 | 3000 | – | 0 |
| `bskazshock_entrypoint_7` | `kazooie_shock_jump_exit` | 40 | 3000 | – | 0 |
| `bskazshock_entrypoint_8` | `kazooie_shock_jump_hook` | 20 | 3000 | – | 0 |
| `func_80800000_bskazow` | `kazooie_ow_exit` | 40 | 3000 | – | 0 |
| `func_80800028_bskazow` | `kazooie_ow_enter` | 112 | 3000 | – | 0 |
| `func_80800098_bskazow` | `kazooie_ow_update` | 176 | 3000 | – | 0 |
| `bskazow_entrypoint_0` | `kazooie_ow_hook` | 20 | 3000 | – | 0 |
| `func_8080015C_bskazow` | `kazooie_ow_exit` | 40 | 3000 | – | 0 |
| `func_80800184_bskazow` | `kazooie_ow_heavy_enter` | 108 | 3000 | – | 0 |
| `func_808001F0_bskazow` | `kazooie_ow_update` | 176 | 3000 | – | 0 |
| `bskazow_entrypoint_1` | `kazooie_ow_heavy_hook` | 20 | 3000 | – | 0 |
| `func_80800000_bskazshoesspringjump` | `set_springy_phase` | 260 | 3000 | – | 0 |
| `bskazshoesspringjump_entrypoint_0` | `kazooie_springy_jump_exit` | 68 | 3000 | – | 0 |
| `bskazshoesspringjump_entrypoint_1` | `kazooie_springy_jump_enter` | 60 | 3000 | – | 0 |
| `bskazshoesspringjump_entrypoint_2` | `kazooie_springy_jump_update` | 192 | 3000 | – | 0 |
| `bskazshoesspringjump_entrypoint_3` | `kazooie_springy_jump_hook` | 20 | 3000 | – | 0 |
| `bskazshoessuckspline_entrypoint_0` | `claw_clamber_interrupt` | 164 | 3000 | – | 0 |
| `func_808000A4_bskazshoessuckspline` | `enter_wall_walk_state` | 108 | 3000 | – | 0 |
| `func_80800110_bskazshoessuckspline` | `leave_wall_walk_state` | 116 | 3000 | – | 0 |
| `bskazshoessuckspline_entrypoint_1` | `kazooie_clamber_exit` | 40 | 3000 | – | 0 |
| `bskazshoessuckspline_entrypoint_2` | `kazooie_clamber_walk_enter` | 80 | 3000 | – | 0 |
| `bskazshoessuckspline_entrypoint_3` | `kazooie_clamber_walk_update` | 284 | 3000 | – | 0 |
| `bskazshoessuckspline_entrypoint_4` | `kazooie_clamber_walk_hook` | 20 | 3000 | – | 0 |
| `bskazshoessuckspline_entrypoint_5` | `kazooie_clamber_idle_enter` | 104 | 3000 | – | 0 |
| `bskazshoessuckspline_entrypoint_6` | `kazooie_clamber_idle_update` | 148 | 3000 | – | 0 |
| `bskazshoessuckspline_entrypoint_7` | `kazooie_clamber_exit` | 40 | 3000 | – | 0 |
| `bskazshoessuckspline_entrypoint_8` | `kazooie_clamber_idle_hook` | 20 | 3000 | – | 0 |
| `func_80800000_bskazwingwhack` | `wing_trail` | 220 | 3000 | – | 0 |
| `func_808000DC_bskazwingwhack` | `kazooie_air_wing_whack_exit` | 108 | 3000 | – | 0 |
| `func_80800148_bskazwingwhack` | `kazooie_air_wing_whack_enter` | 304 | 3000 | – | 0 |
| `func_80800278_bskazwingwhack` | `kazooie_air_wing_whack_update` | 540 | 3000 | – | 0 |
| `bskazwingwhack_entrypoint_0` | `kazooie_air_wing_whack_hook` | 20 | 3000 | – | 0 |
| `func_808004A8_bskazwingwhack` | `kazooie_wing_whack_exit` | 52 | 3000 | – | 0 |
| `func_808004DC_bskazwingwhack` | `kazooie_wing_whack_enter` | 164 | 3000 | – | 0 |
| `func_80800580_bskazwingwhack` | `kazooie_wing_whack_update` | 860 | 3000 | – | 0 |
| `bskazwingwhack_entrypoint_1` | `kazooie_wing_whack_hook` | 20 | 3000 | – | 0 |

### Deviations from the plan

- **One narrow trait for the unit** (`KazooieMovesServices`, one method per original callee), with the aggregate
  `KazooieMovesBounds = KazooieBounds + KazooieMovesServices`. **A decision for the reviewer**, as in the first unit.
- **Hatch keeps the egg as marker index plus one** in scratch word 1 (`egg_of_word`/`word_of_egg`), 0 meaning none.
- **Wing whack's two sound loops are one loop** over the six (mark, voice, sound, pitch) rows, in the C's interleaved order.
- **The bounce's `frames() % -2 != 0`** is `% 2 != 0`; the exit's `pivot_height` call, a getter whose result is unread, is dropped.

### C lookups

Decomp C of the eight TUs; the sphere struct's layout (stride 0x28, the bone an `i16` at +4, +6 padding: `sh a2,4(t8)` in
`func_8009E5A4`) and the wing trail's call from the asm; the callees' kinds from the symbol table. No ROM table's value is written.

### Glitch candidates and narrowed domains

- **Subnormal squares and products** (`kazooie_die_enter`, `wing_trail`, `kazooie_air_wing_whack_enter`, `leg_spring_speed`,
  `kazooie_leg_spring_update`): the console flushes subnormals and traps on some, the port keeps them. The test's populate step
  flushes scalar floats below 1e-18 and the tiny components of the hit and wing vectors to 0 (DEVIATIONS section 5, two rows).
- **Hatch without the egg** and **leg spring's pop at count 0** panic where the original reads a NULL or past the block
  (DEVIATIONS, two rows); the cases keep one zone saved and the egg set.

### Declarations added or missing

Added: `KazooieMovesServices`, `KazooieMovesBounds`, `KazooieDiePhase`, `HatchStage`, `LegSpringPhase`, `SpringyPhase`, `BouncePhase`.
Missing: nothing.

### Deferred entries closed

None; none opened.

### Names across groups

`HatchStage`, `LegSpringPhase`, `SpringyPhase` are unique in the catalogue (grep of `mapping/types.toml`). The death's phase was
`DiePhase`, a name the van's family uses on main (`actors/transformations/van/states.rs`): it is `KazooieDiePhase` (family prefix, lesson (i)).

### Helpers (new `port_tests/src` modules without `pub const SPEC:`)

None. The adapter `actors_player_states_kazooie_moves` has its `SPEC`.

### Files and fragments

Port: the eight modules above, the eight specifications, `kazooie/hook_tests.rs` (unit tests of the twelve state-hook getters). Runner: the adapter `actors_player_states_kazooie_moves.rs`, the test
`port_tests/tests/actors_player_states_kazooie_moves.rs` (own scaled loop `run_scaled`, `_ONLY` and `_SCALE_VERBOSE` switches),
`lib.rs`. Fragments in `integration/`: `mapping.toml` (eight TUs, all `ported`), `types.toml`, `deviations.md`,
`deviations_sec5.md`, `lib_rs.txt`.

### Gate and oracle runs

Oracle runs: 24 (w5-o0001 to w5-o0024; o0024 all eight specifications at 3000 cases, 0 mismatches, 60 entry lines). Findings of the
earlier runs: the stub order of the wing whack's sounds, the sphere's bone width and padding, the wing as a layout pointer, the flush
threshold; after the first mutation round the drawn scratch byte, interrupt ids and `random` stub words (o0018 to o0024) showed the
two NULL-egg glitch candidates of the hatch.
Gate runs and the mutation result are in the messages to the coordinator.

### Mutation testing (892 mutants)

Generated once by `scripts/make_mutants.py` (comparisons, logic, negations, arithmetic, booleans, literals, buttons, deleted
calls, enum-variant swaps) and frozen in `scripts/mutants.toml`. Tickets: w5-0001 (all 892), w5-0002 (101 survivors), w5-0003 (34),
w5-0004 (9), w5-0005 and w5-0007 (`--only m0661`: the final gate found two rustdoc links to private items, fixed in `wing_whack.rs`
and `ow.rs`), and after the coordinator's review w5-0008 (the last one, `--only`: the 41 mutants m0893 to m0933 and the eleven
equivalent mutants again, on the tree with the hook tests and `KazooieDiePhase`).

Round 1: 681 caught, 9 caught by unit tests, 101 build errors, 101 survived. The 101 build errors are artefacts of the generator
and are never submitted again (a constant deleted that other code names, a literal that makes two discriminants equal, the deletion
of an arm of an exhaustive match, a deleted statement that leaves invalid syntax); the later rounds name their mutants with
`--only`, so the final round has 0 build errors and 0 not applied.
Cause of most survivors: the specifications drew scratch word 0 as a small `u32`, so the stage/phase byte (its first byte,
big-endian) was always 0 (hatch, leg spring; shock's source id the same at byte 8), the `KmState` interrupt range stopped at 0x30
(the hatch's 0x53 and the clamber's 0x58 never came), the `random` stub words stay 0 in a decoded case, and the thresholds of the
animation timer and horizontal speed were never drawn. Fixed in the specifications (`byte0`/`byte8` as `u8` fields, interrupt
range 0 to 0x60 with the two ids, `float0` at 152 and 153) and in the test's populate step (`random` words drawn 0 to 15, the
animation timer at 0.5, 0.16, 0.82 and 0.87, horizontal speed at 1.5 and 1200.5, the clamber walk's dead stick). The two glitch
candidates this opened (hatching without the egg; interrupt 0x53 with neither an egg nor the interrupt's marker, both a NULL
send in the original, a panic in the port) are kept out of the domain (DEVIATIONS row, `keep_an_egg`). Two wrappers that only
forwarded to a service (`kazooie_death_interrupt`, `kazooie_interrupt_later`) and three unused state-id constants were removed:
the hook tables name `W::answer_death_interrupt` and `W::answer_interrupt_later` directly.

Equivalent (each with its argument, true for that exact site):

- `m0039` (die.rs 249), `m0089` (die.rs 299), `m0386` (shock_jump.rs 112), `m0420` (shock_jump.rs 158), `m0468` (shock_jump.rs
  240): `set_subrange(0.0, e)` for `set_subrange(1.0, e)`; the controller stores the fractional part of the start, and 1.0 gives 0.0.
- `m0470` (shock_jump.rs 240): the deleted `set_subrange(0.0, 1.0)` follows `controller.reset`, which stores that very subrange.
- `m0204` (leg_spring.rs 176), `m0288` (hatch.rs 153): the byte stored first is stored again by `set_leg_spring_phase` or
  `set_hatch_stage` on the next statement, and nothing reads it in between (the C stores it twice too).
- `m0593`, `m0594` (springy_step_shoes.rs 113): the same for the phase word, stored again by `set_springy_phase(Crouch)`.
- `m0762` (wing_whack.rs 146): at a timer of exactly 0.5 both arms of the radius are clamped to 80.0 for every start radius
  (the first arm's input 0.5 is past 0.15, the second's past 0.6), so `<` and `<=` give the same radius.
- `m0126`, `m0545`, `m0512` to `m0515`, `m0696`: site removed after round 1 (the wrappers and constants above); they stay in the
  frozen file and were not submitted again.

The equivalent mutants carry `expect = "equivalent"` and their reason in `scripts/mutants.toml`. After the review the mutants of the
state-hook tables (m0893 to m0933: per hook the exit and enter swapped, the enter and update swapped and the interrupt hook replaced
by another function of the right type, for all twelve getters, and five of `after_hatch_state`) were appended with new ids, and the
text of the 27 mutants that name `DiePhase` follows the rename (same ids, same meaning). `scripts/gen_hook_tests.py` generates
`kazooie/hook_tests.rs`: one unit test per getter that checks the four pointers against the named functions with
`std::ptr::fn_addr_eq`, on a stand-in world whose services are never called.

`m0010` (`KazooieDiePhase::from_word`) is caught by the unit test of that function; `m0661` (the clamber walk's speed limit 1.0 for 2.0)
is caught in w5-0005 and w5-0007 once the test keeps the stick dead at a speed of 1.5 in a quarter of the cases.

### Oracle test split (2026-12-11)

`states_kazooie_moves_match_the_original` (one test, 558 s without the oracle store, 180000 cases) is now three tests in `actors_player_states_kazooie_moves.rs`, split by specification with the same entries, case counts, seeds and populate steps (the `_ONLY` and `_SCALE_VERBOSE` switches work in each): `kazooie_die_leg_spring_hatch_match_the_original` (54000 cases), `kazooie_shock_jump_ow_match_the_original` (51000) and `kazooie_boots_and_wing_whack_match_the_original` (springy step shoes, claw clamber boots, wing whack: 75000); `every_kazooie_spec_is_in_exactly_one_group` checks that each specification is in one group. Without the store the three tests run together in 480 s on a loaded machine (before: 558 s); by their share of the cases the longest is about 230 s alone. The totals are unchanged (180000 cases), with the store the file runs in under 14 s.
