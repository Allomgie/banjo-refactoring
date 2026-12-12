# Port report: `actors::player::states` — plan `s2/attacks` (wave 4d)

Worker w3. Status: **ported (41 of 41)**. Six TUs: `bs/bbarge.c`, `bs/bbuster.c`, `bs/bbilldrill.c`, `bs/breegullbash.c`, `bs/claw.c`, `bs/bpeck.c` into `states::{beak_barge, beak_buster, bill_drill, breegull_bash, claw_swipe, rat_a_tat_rap}`.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `bsbbarge_setSubstate` | `set_barge_phase` | 3000 | 0 | 0 | – |
| `bsbbarge_end` | `beak_barge_exit` | 3000 | 0 | 0 | – |
| `bsbbarge_init` | `beak_barge_enter` | 3000 | 0 | 0 | – |
| `bsbbarge_update` | `beak_barge_update` | 3000 | 0 | 0 | – |
| `bsbbarge_entrypoint_0` | `beak_barge_hook` | 3000 | 0 | 0 | – |
| `bsbbuster_setSubstate` | `set_buster_phase` | 3000 | 0 | 0 | – |
| `bsbbuster_end` | `beak_buster_exit` | 3000 | 0 | 0 | – |
| `bsbbuster_init` | `beak_buster_enter` | 3000 | 0 | 0 | – |
| `bsbbuster_update` | `beak_buster_update` | 3000 | 0 | 0 | – |
| `bsbbuster_entrypoint_0` | `beak_buster_hook` | 3000 | 0 | 0 | – |
| `func_80800000_bsbbilldrill` | `clear_drill_light` | 3000 | 0 | 0 | – |
| `func_80800008_bsbbilldrill` | `update_drill_light` | 3000 | 0 | 0 | – |
| `func_808000C0_bsbbilldrill` | `fade_drill_light` | 3000 | 0 | 0 | – |
| `func_80800100_bsbbilldrill` | `shake_drill_pivot` | 3000 | 0 | 0 | – |
| `func_80800158_bsbbilldrill` | `drill_dust_emitter` | 3000 | 0 | 0 | – |
| `func_8080019C_bsbbilldrill` | `throw_drill_dust` | 3000 | 0 | 0 | – |
| `func_80800250_bsbbilldrill` | `puff_drill_smoke` | 3000 | 0 | 0 | – |
| `func_80800298_bsbbilldrill` | `slow_drill_walk` | 3000 | 0 | 0 | – |
| `func_808002DC_bsbbilldrill` | `set_drill_phase` | 3000 | 0 | 0 | – |
| `func_808005C0_bsbbilldrill` | `spin_drill` | 3000 | 0 | 0 | – |
| `bsbbilldrill_entrypoint_0` | `bill_drill_exit` | 3000 | 0 | 0 | – |
| `bsbbilldrill_entrypoint_1` | `bill_drill_enter` | 3000 | 0 | 0 | – |
| `bsbbilldrill_entrypoint_2` | `bill_drill_update` | 3000 | 0 | 0 | – |
| `bsbbilldrill_entrypoint_3` | `bill_drill_hook` | 3000 | 0 | 0 | – |
| `func_80800000_bsbreegullbash` | `bash_dust_puff` | 3000 | 0 | 0 | – |
| `func_808000A4_bsbreegullbash` | `bash_dust_rings` | 3000 | 0 | 0 | – |
| `func_808001B4_bsbreegullbash` | `raise_backpack` | 3000 | 0 | 0 | – |
| `func_808001D4_bsbreegullbash` | `lower_backpack` | 3000 | 0 | 0 | – |
| `bsbreegullbash_entrypoint_0` | `breegull_bash_exit` | 3000 | 0 | 0 | – |
| `bsbreegullbash_entrypoint_1` | `breegull_bash_enter` | 3000 | 0 | 0 | – |
| `bsbreegullbash_entrypoint_2` | `breegull_bash_update` | 3000 | 0 | 0 | – |
| `bsbreegullbash_entrypoint_3` | `breegull_bash_hook` | 3000 | 0 | 0 | – |
| `bsclaw_entrypoint_0` | `claw_swipe_exit` | 3000 | 0 | 0 | – |
| `bsclaw_entrypoint_1` | `claw_swipe_enter` | 3000 | 0 | 0 | – |
| `bsclaw_entrypoint_2` | `claw_swipe_update` | 3000 | 0 | 0 | – |
| `bsclaw_entrypoint_3` | `claw_swipe_hook` | 3000 | 0 | 0 | – |
| `bsbpeck_entrypoint_0` | `rat_a_tat_rap_enter` | 3000 | 0 | 0 | – |
| `func_80800168_bsbpeck` | `peck_once` | 3000 | 0 | 0 | – |
| `bsbpeck_entrypoint_1` | `rat_a_tat_rap_update` | 3000 | 0 | 0 | – |
| `bsbpeck_entrypoint_2` | `rat_a_tat_rap_exit` | 3000 | 0 | 0 | – |
| `bsbpeck_entrypoint_3` | `rat_a_tat_rap_hook` | 3000 | 0 | 0 | – |

Oracle run o0013 on the final tree: see "Gate and oracle runs". Undefined results: none.

## Helpers

`port_tests/src/actors_player_states_attacks_world.rs`: `AtkWorld`, the world the adapter hands to the ports (a wrapper around the call, whose services answer through the stubs; the player block is loaded from and stored back into the original's memory image).

## Deviations from the plan

- The ports use three narrow service traits (`AttackServices`, `BillDrillServices`, `BashServices`, plus `BillDrillTablesWorld` for the overlay's ROM tables) instead of the step-4c bundles; the world of step 4d implements them.
- B-10: on the 13 functions listed in `deviations_sec5.md` the console flushes a subnormal intermediate and the port keeps it; the specification's `b10` key keeps nonzero floats below 2^-30 out of the inputs of those entries.
- The previous-state test of the rap's enter hook is a tautology mix in the original; it is ported as it behaves (`deviations.md`).
- Pointer arguments that the original passes on (ROM table rows, the input object) are compared by identity (`ptr` stub arguments), the others by value.

## C lookups

None needed.

## Glitch candidates and narrowed domains

None beyond the B-10 narrowing above. The ROM tables' values appear nowhere in the repository: the ports read `BillDrillTables` from the world.

## Declarations added or missing

Added: `AttackServices`, `BillDrillServices`, `BillDrillTablesWorld`, `BashServices`, `BillDrillTables` (types.toml fragment). Missing: none.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt`, `cargo clippy -p bt_game_core --all-targets -- -D warnings`, unit tests of `states::` (176 green: barge 9, buster 9, drill 12, bash 5, claw 5, rap 7 among them), `lint_port.py` (0 findings), `check_mapping.py tree` (0 problems), `cargo doc --no-deps` with `-D warnings` (clean).
- Oracle: runs o0001 to o0013; the last runs show 0 mismatches in every row above.
- Mutation (frozen `scripts/mutants.toml`, 1007 mutants, source hash 4b970bbe6fd3): round 1 w3-0001: 904 caught by the oracle, 2 caught by unit tests, 70 build errors (deleting or altering a constant or a statement that does not compile; not counted as tested), 31 survived. Round 2 w3-0002 (`--only` the 7 claw mutants, after new unit tests for the state id 0x189 and the window bounds): 5 caught by unit tests, 2 survived. Round 3 (state hooks, after the coordinator's review): 30 mutants m1008 to m1037 appended (per hook: exit/enter, enter/update and exit/update swapped, the interrupt answer replaced by the update or the exit function) with one fn-pointer unit test per hook (`the_hook_hands_out_the_four_functions_of_the_state`); the 26 equivalent mutants below carry `expect = "equivalent"` with a reason in `scripts/mutants.toml`. 26 of the survivors are equivalent at the exact site:
  - `set_subrange(0.0, x)` with start 1.0 or end 1.x (m0078, m0079, m0257, m0336, m0576) and `set_end_and_duration(1.x)` (m0052, m0242, m0333, m0544): `anctrl_setSubrange` keeps the fractional part, and the f32 literal 1.x minus 1 equals the f32 literal 0.x exactly (checked for 0.6, 0.7299, 0.74).
  - Scratch writes overwritten at once by the phase set that follows: `words[1] = 0` (m0108, m0109) by `set_barge_phase`, `PHASE_BYTE` 0 (m0290, m0291, m0599, m0600) by `set_buster_phase` / `set_drill_phase`, `SPIN_SOURCE_BYTE` 0 (m0595, m0596) by the phase 1 arm of `set_drill_phase`.
  - `bash_dust_puff`: the start velocity (m0676 to m0678) has all three components overwritten (x and z by the direction, y by `vertical`).
  - `bash_dust_rings`: the loops step by 60 degrees, so no angle lies in (359, 360]: `<= 359` and `< 360` (m0686, m0687, m0694, m0695) are the same loops.
  - `claw_swipe_update` m0831 (`time <= 0.2488`) and m0838 (`time >= 0.2288`): at the bound the neighbouring window holds the time anyway.
- No rustc ICE occurred.

### Oracle test split (2026-12-11)

`states_attacks_match_the_original` (one test, 515 s without the oracle store, 123000 cases) is now three tests in `actors_player_states_attacks.rs`, split by specification with the same entries, case counts, seeds and populate steps (the `_ONLY` switch works in each): `attacks_barge_buster_claw_match_the_original` (beak barge, beak buster, claw swipe: 42000 cases), `attacks_bill_drill_matches_the_original` (bill drill: 42000) and `attacks_bash_and_peck_match_the_original` (breegull bash, rat-a-tat rap: 39000); `every_attacks_spec_is_in_exactly_one_group` checks that each specification is in one group. Without the store the three tests run together in 349 s on a loaded machine (before: 515 s); by their share of the cases each is about 170 s alone. The totals are unchanged (123000 cases), with the store the file runs in under 9 s.
