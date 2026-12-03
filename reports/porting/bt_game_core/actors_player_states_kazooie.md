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
