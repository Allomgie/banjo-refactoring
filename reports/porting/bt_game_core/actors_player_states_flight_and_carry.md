# Port report: `actors::player::states` — plan `s2/flight_and_carry` (wave 4d)

Worker w5 (porter W4_P04). Status: **ported (54 of 54)**. Five TUs: `bs/bflap.c`, `bs/bflip.c`, `bs/hock.c`, `bs/carry.c`, `bs/throw.c` into `states::{feathery_flap, flap_flip, shock_jump, carry, throw}`.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_80800000_bscarry` | `carry_interrupt` | 4000 | 0 | 0 | – |
| `bsbflap_init` | `feathery_flap_enter` | 4000 | 0 | 0 | – |
| `func_80800120_bsbflap` | `count_flap_beat` | 4000 | 0 | 0 | – |
| `func_80800168_bsbflap` | `flap_duration` | 4000 | 0 | 0 | – |
| `func_808000D0_bscarry` | `carry_drone_interrupt` | 4000 | 0 | 0 | – |
| `func_808001D8_bsbflap` | `set_flap_duration` | 4000 | 0 | 0 | – |
| `func_80800210_bsbflap` | `advance_flap_time` | 4000 | 0 | 0 | – |
| `func_80800248_bsbflap` | `flap_time_crossed` | 4000 | 0 | 0 | – |
| `func_80800128_bscarry` | `apply_carry_speed` | 4000 | 0 | 0 | – |
| `func_80800294_bsbflap` | `play_flap_sounds` | 4000 | 0 | 0 | – |
| `func_808001D4_bscarry` | `leave_carry_session` | 4000 | 0 | 0 | – |
| `func_80800208_bscarry` | `enter_carry_session` | 4000 | 0 | 0 | – |
| `func_8080027C_bscarry` | `carry_exit` | 4000 | 0 | 0 | – |
| `func_8080029C_bscarry` | `carry_walk_enter` | 4000 | 0 | 0 | – |
| `bsbflap_update` | `feathery_flap_update` | 4000 | 0 | 0 | B-10 (flush) |
| `func_80800310_bscarry` | `carry_walk_update` | 4000 | 0 | 0 | – |
| `bsbflap_end` | `feathery_flap_exit` | 4000 | 0 | 0 | – |
| `bsbflap_entrypoint_3` | `feathery_flap_hook` | 4000 | 0 | 0 | – |
| `bscarry_entrypoint_0` | `carry_walk_hook` | 4000 | 0 | 0 | – |
| `func_80800000_bsbflip` | `apply_flip_speed` | 3000 | 0 | 0 | – |
| `func_808003D8_bscarry` | `carry_exit` | 4000 | 0 | 0 | – |
| `func_80800064_bsbflip` | `set_flip_phase` | 3000 | 0 | 0 | – |
| `func_808003F8_bscarry` | `carry_idle_enter` | 4000 | 0 | 0 | – |
| `func_8080047C_bscarry` | `carry_idle_update` | 4000 | 0 | 0 | – |
| `bsbflip_end` | `flap_flip_exit` | 3000 | 0 | 0 | – |
| `bscarry_entrypoint_1` | `carry_idle_hook` | 4000 | 0 | 0 | – |
| `bsbflip_init` | `flap_flip_enter` | 3000 | 0 | 0 | – |
| `func_80800500_bscarry` | `carry_exit` | 4000 | 0 | 0 | – |
| `func_80800520_bscarry` | `carry_run_enter` | 4000 | 0 | 0 | – |
| `bsbflip_update` | `flap_flip_update` | 3000 | 0 | 0 | – |
| `func_80800594_bscarry` | `carry_run_update` | 4000 | 0 | 0 | – |
| `bsbflip_entrypoint_3` | `flap_flip_hook` | 3000 | 0 | 0 | – |
| `bscarry_entrypoint_2` | `carry_run_hook` | 4000 | 0 | 0 | – |
| `func_8080065C_bscarry` | `carry_drone_exit` | 4000 | 0 | 0 | – |
| `func_80800684_bscarry` | `carry_drone_enter` | 4000 | 0 | 0 | – |
| `func_808006AC_bscarry` | `carry_drone_update` | 4000 | 0 | 0 | – |
| `bscarry_entrypoint_3` | `carry_drone_hook` | 4000 | 0 | 0 | – |
| `func_808006E0_bscarry` | `carry_rest_exit` | 4000 | 0 | 0 | – |
| `func_80800708_bscarry` | `carry_rest_enter` | 4000 | 0 | 0 | – |
| `func_80800730_bscarry` | `carry_rest_update` | 4000 | 0 | 0 | – |
| `bsbshock_entrypoint_0` | `shock_jump_charge_enter` | 4000 | 0 | 0 | – |
| `bscarry_entrypoint_4` | `carry_rest_hook` | 4000 | 0 | 0 | – |
| `bsthrow_entrypoint_0` | `throw_enter` | 3000 | 0 | 0 | – |
| `bsthrow_entrypoint_1` | `throw_update` | 3000 | 0 | 0 | – |
| `bsthrow_entrypoint_2` | `throw_exit` | 3000 | 0 | 0 | – |
| `bsthrow_entrypoint_3` | `throw_hook` | 3000 | 0 | 0 | – |
| `bsbshock_entrypoint_1` | `shock_jump_charge_update` | 4000 | 0 | 0 | – |
| `bsthrow_entrypoint_4` | `throw_interrupt` | 3000 | 0 | 0 | – |
| `bsbshock_entrypoint_2` | `shock_jump_charge_exit` | 4000 | 0 | 0 | – |
| `bsbshock_entrypoint_3` | `shock_jump_charge_hook` | 4000 | 0 | 0 | – |
| `bsbshock_entrypoint_4` | `shock_jump_enter` | 4000 | 0 | 0 | – |
| `bsbshock_entrypoint_5` | `shock_jump_update` | 4000 | 0 | 0 | – |
| `bsbshock_entrypoint_6` | `shock_jump_exit` | 4000 | 0 | 0 | – |
| `bsbshock_entrypoint_7` | `shock_jump_hook` | 4000 | 0 | 0 | – |

Oracle run o0008 on the final tree: 5 of 5 tests, 54 of 54 entries with 0 mismatches. Undefined results: none. The "Fix" column names the one function that needed a decision after a first mismatch (see Findings).

## Findings

- `anctrl_getIndex` reads the animation object's id (+0x34), not its index: the first port used `animation_index()` in the flap's update and in the flip's enter-effect check, so the flap sounds played on the wrong frames. Oracle run o0006 showed it; the ports now use `animation_id()` and the layout draws the id.
- The plan calls the target of the flip "standing state (1)"; the original's `BS_STATE_1_SLOW_WALK` is the value 2 (`SLOW_WALK_STATE`).
- `bsbflap_update`: the flap's phase 3 multiplies the target speed by 0.35; for a target speed just above 3.4e-38 the product is subnormal, which the console flushes and the port keeps (B-10, 2 of 4000 cases of o0007). The spec carries a `b10` reason for this entry; the key keeps such inputs out.
- The `bahold` calls: `bahold_entrypoint_5` (the held marker) runs for real; `bahold_entrypoint_6` (keep it attached) is stubbed, as it is a loader stub into the overlay.

## Helpers

None: the adapter `port_tests/src/actors_player_states_flight_and_carry.rs` has `pub const SPEC` (and `SPEC_FLAP/FLIP/SHOCK/CARRY/THROW`, `SPECS` = 5).

## Changes to shared files

- `port_tests/src/actors_player_states_attacks_world.rs`: `AtkWorld` and its helpers `me`, `ask`, `ask_with`, `ask_out`, `int`, `float` are `pub(crate)`; `answer_interrupt` asks the stub `func_80099B94` where it was `unreachable!`.
- `port_tests/src/lib.rs`: `pub mod actors_player_states_flight_and_carry;` (fragment `lib_rs.txt`).

## Deviations from the plan

- `LifecycleFlags::set_thrown` (4a) is not on main: the thrown bit (bit 22 of the flag word at +0x64) is set through a new narrow service method `CarryServices::mark_thrown` (plan Q-4dS2-13).
- The `InterruptId` constants for 18, 21, 22, 28, 29, 30 and 37 are not on main: they are private consts of the modules.
- The interrupt hooks of flap, flip and the shock jump are `AttackServices::answer_interrupt` directly (the original is `func_80099B94`); no wrapper.
- Open question: `FlightServices` and `CarryServices` duplicate a few methods of `AttackServices` (same original callees); they could move to one trait when step 4d is integrated.

## C lookups

None needed beyond the five C files and the oracle ELF's disassembly.

## Glitch candidates and narrowed domains

- Carry's stick-zone pops with a saved count of 0 panic in the port (a pop of an empty stack); the oracle's Pop layouts draw a saved count of at least 1. Reachable only if an exit runs without its push; none of the callers does.
- The held marker is drawn from 0..255 (the byte the item table is indexed by).
- B-10 as above (`bsbflap_update`) and for the entries that reach the sine of the direction (the `b10` reason of the spec).

## Declarations added or missing

None added to `types.toml`; the new traits are `FlightServices` and `CarryServices` (module-local). Missing: none.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy -p bt_game_core --all-targets -- -D warnings`, `cargo doc --no-deps` with `-D warnings`: clean. Unit tests of `states::`: 193 green.
- Oracle: runs o0001 to o0011 (11); o0011 (on the final tree) shows 0 mismatches in every row above. Unit tests of `states::`: 194 green.
- Mutation (frozen `scripts/mutants.toml`: 610 mutants from `make_mutants.py` plus 24 appended hook-row swaps `hook-0..23` by `append_hooks.py`, because the first regex did not match the four hooks whose interrupt entry is `<W as AttackServices>::answer_interrupt`; 634 in all, 51 oracle targets, 5 unit commands). Round 1 w5-0001: 601 caught, 4 caught by unit tests, 3 build errors (`carry-430`, `carry-431` turn an or-pattern into an expression; `throw-558` changes an array length), 26 survived.
  - The survivors were an oracle gap: the harness draws a field's `special` values only into the top struct, not into the blocks the player points to. The test's `DRAWN` table now draws the specials of the controller's timers, animation id/index and playback type, the stick's distance and the state block's interrupt and next state (oracle runs o0010, o0011: 0 mismatches). That closes `feathery_flap-36..41`, `flap_flip-159`, `173..176`, `221..227`, `shock_jump-332` and the four `throw-598..601`, which only a unit test had caught.
  - `feathery_flap-67` (`0.67 <=` against `<`) needs the time to be exactly 0.67 after the frame delta is added: closed by the unit test `the_second_phase_starts_at_the_time_0_67_inclusive`.
  - Equivalent (marked `expect = "equivalent"` with the reason in the file): `flap_flip-138`, `shock_jump-271`, `-314`, `-374` (`set_subrange` keeps the fractional part of the start, so 1.0 is stored as 0.0); `flap_flip-139` (the f32 sum 0.7866 + 1.0 minus 1.0 is bit-identical to 0.7866); `flap_flip-218` (`set_flip_phase(1)` right after ends with `words[0] = phase`); `shock_jump-376` (the call follows `reset`, which sets the subrange (0.0, 1.0), and nothing in between touches it).
  - Round 2 w5-0002 (`--only` the 30 mutants above, source hash 47233f883e5d, the final tree's): 22 caught by the oracle, 1 caught by the unit test (`feathery_flap-67`), 7 expected-equivalent (the list above). No survivor, no build error among them; the 3 build errors of round 1 stay (they do not compile). Source hash of the result = source hash of the final tree: yes.
- Coordinator review 2026-12-07: three aliased functions had no mutant (`carry_interrupt`, `feathery_flap_enter`, `set_flap_duration`). Cause: `make_mutants.py`'s `split_functions` lost the functions that follow a bodiless trait method declaration (the scan for the closing brace ran on into the next method), and its call-removal pattern did not match chained or multi-line calls. `scripts/append_missing.py` appended 49 mutants `miss-0..48` for the three functions (comparisons, constants, swapped replies/states/arms, removed calls and statements); nothing existing changed (683 mutants in all, 54 targets). Round 4 w5-0004 (`--only miss-*`): 44 caught, 3 caught-unit (`miss-3`, `miss-5`, `miss-10`: the throw-request path of `carry_interrupt`; an oracle gap, the state timers' specials were not drawn; closed by `("StateTimers", "*")` in `DRAWN`, oracle o0013: 0 mismatches), 1 survived (`miss-26`, equivalent: the line follows `set_horizontal_velocity` = `vec3::set_xz_direction`, which writes y = 0.0 into the velocity, nothing between touches it; checked by an oracle run with the call removed, o0012: 0 mismatches), 1 build error (`miss-46`, an i16 constant where an i32 is needed; replaced by the new id `miss-49`, `i32::from(FLAP_ANIMATION)`). Round 5 w5-0005 (`--only miss-3,miss-5,miss-10,miss-26,miss-49`): 4 caught by the oracle (`miss-3`, `miss-5`, `miss-10`, `miss-49`), 1 expected-equivalent (`miss-26`); no survivor, no build error. Source hash of the result = source hash of the final tree: yes. Oracle runs: 13.
