## Findings: bt_game_core::actors::player::states::{die, choke_die, crash_out} (wave 4d, s1/die, TUs `overlays/ba/sudie.c`, `overlays/bs/die.c`, `overlays/bs/chokedie.c`, `overlays/bs/crashout.c`)

The 36 functions (5344 bytes) of the death family: the 13 helpers of `ba/sudie.c` that about twenty families call, the pair's three deaths of `bs/die.c` (knocked away 0x41, landing 0x102, falling 0x103: 12 entrypoints and the ring of dust), the choking death of `bs/chokedie.c` (0x120) and the crash-out of `bs/crashout.c` (0x11F: 2 local functions and 4 entrypoints). They become 36 public Rust items, one per original, and a few private helpers.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `basudie_entrypoint_0` to `_12` | `trigger_death`, `announce_death`, `start_death`, `start_death_with_camera`, `start_death_timed`, `update_death`, `leave_death`, `in_deep_water_while_dying`, `leave_death_in_place`, `start_death_in_place`, `update_death_in_place`, `answer_death_interrupt`, `set_death_terminal_velocity` | 3000 each | 0 (`_2`, `_3`, `_4`: 237 to 266, the NaN-free arcsine traps of the yaw) | 0 (`_2` to `_4`: B-10) |
| `bsdie_entrypoint_0` / `_1` / `_2` / `_3` | `die_knocked_enter` / `_update` / `_exit` / `die_knocked_hook` | 3000 each | enter: a few | 0 (enter: B-10) |
| `bsdie_entrypoint_4` / `_5` / `_6` / `_7` | `die_landing_enter` / `_update` / `_exit` / `die_landing_hook` | 3000 each | enter: a few | 0 (enter: B-10) |
| `bsdie_entrypoint_8` / `_9` / `_10` / `_11` | `die_falling_enter` / `_update` / `_exit` / `die_falling_hook` | 3000 each | enter: a few | 0 (enter: B-10) |
| `func_80800000_bsdie` | `puff_dust_ring` | 3000 | 0 | 0 |
| `bschokedie_entrypoint_0` / `_1` / `_2` / `_3` | `choke_die_enter` / `_update` / `_exit` / `choke_die_hook` | 3000 each | 0 | 0 |
| `func_80800000_bscrashout`, `func_808000B0_bscrashout` | `crash_sounds`, `set_crash_phase` | 3000 each | 0 | 0 (`set_crash_phase`: B-10) |
| `bscrashout_entrypoint_1` / `_2` / `_0` / `_3` | `crash_out_enter` / `_update` / `_exit` / `crash_out_hook` | 3000 each | 0 | 0 |

### Design

Free functions over `W: DieBounds` (`PlayersState + AttackServices + DieServices`, blanket impl); the five state tables are getters through `kazooie::hook_of`. `DieServices` is a new narrow trait with 36 methods, one per original callee outside the player's blocks (the death signal, the party's byte, the hit's origin, the marker's collision, the eyes, the camera and the letterbox, the death music, the impact shake, the floor's slope, the water's and the floor's heights, the interrupt answers, the cries, the dust, the face's sequence, the health, the interrupt's first value). The player's own blocks (step timers, physics, yaw, pitch, roll, animation controller, scratch words, control mask) run real. The helpers are called directly by choke-die and crash-out (one family). `PlayerStatesWorld`'s death methods stay as they are; this unit changes nothing in them. The landing and the falling update are one private function over `LandingDeath` (the plan's C11). The phases are `PlayerDeathPhase(u32)` (scratch word 0; KNOCKED, BOUNCED, SLIDING, LYING) and `CrashOutPhase(u32)` (CRASHING, GETTING_UP, DYING), each with a `match` and `_ => {}`, as the originals' `switch` has no default.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| names `DeathPhase`, `CrashPhase` | `PlayerDeathPhase`, `CrashOutPhase` | `DeathPhase` is a private enum of the T-Rex's states, `CrashPhase` is fly's | grep of `mapping/types.toml` and the crates |
| the plan's `ChokeDieBounds`, `CrashOutBounds` and the stand-in modules | one `DieBounds` for all three modules; no stand-ins | the three share the helpers and the callees; the drowning handover is only the state id 0x54 | the code |
| C3 / O9 (NaN coordinate stops after the broadcast and the modes) | NaN left out of the hit origin's domain | the original traps in the arcsine lookup of the yaw; the port's `yaw_towards_point` returns without a trap on NaN (not this unit's function; `bt_core::math::trig`) | oracle run 5 (candidate returned in all trap cases) |
| C6 "y exactly water − 150, water − floor exactly 100" | drawn per case by the test's populate step, and in unit tests | the stubs return independent values; `populate` draws the three heights around the thresholds | `die_shared` oracle, unit test `deep_water_needs_every_condition_in_order` |
| plan: the interrupt's first value read from the player | `DieServices::first_interrupt_value` (`func_80099A34`) | the original reads it through a call, other adapters stub it the same way | oracle |

### C lookups

All four TUs are asm-only in the decomp; literals, the order of the calls and the stack/register argument split come from the disassembly of the ELF in `oracle_build/us` (dumps in `scratch/`), and the oracle's stub logs confirmed the order. Findings from the asm: `bsdie_entrypoint_4`'s order differs from `_0` (the pitch's rate before the cry); `_8` sets the speed before the animation and gives the time as the bits 0x40599999; the sliding phase's slowdown is 12 in the knocked and landing deaths and 7 in the falling one; `basudie_entrypoint_7` reads timer 9 first and tests it against 0 as a float (a NaN counts as set); the choke-die tests the mark 0.4 twice (the face's sequence stops, later the third cough); the crash's phase store comes before its setup.

### Glitch candidates and narrowed domains

- B-10 rows: `integration/deviations_sec5.md` (the start family and the three enters, `set_crash_phase`). A coordinate difference or a speed just above the smallest normal float; unreachable in play.
- NaN hit origin / position: the original traps, the port's arcsine does not (see the deviation above). Candidate for `bt_core::math::trig::arcsin_cells`: it should stop where the console does.
- The control mask's push needs a count below 3 (`start_death_in_place`): the spec's push player is drawn on counts 0 to 2 (the port's `push` panics at 3, the original writes beside the block).
- Glitch candidates in the game: none found.

### Declarations

`integration/mapping.toml`: the four TUs set to ported (every function is on main), the old `rust_notes` kept plus one sentence each. `integration/types.toml`: `PlayerDeathPhase`, `CrashOutPhase`. `integration/lib_rs.txt`: the adapter. `integration/deviations_sec5.md`: two rows. No `deferred.toml`: the mapping's deferred list has no entry for these TUs.

### Deferred (what other units replace)

No stand-ins and no deferred entries. `DieServices` redeclares callees other owners also expose (the camera's death height and state mode, the letterbox, the eyes, the marker collision, the dust, the face's sequence, the music); they fold into the owners' bounds when those adapters exist.

### Helpers

None beyond the adapter's own (`pub const SPEC`, `SPECS`, `candidate`).

### Oracle and gate runs

10 oracle runs (`w2-o0001` to `w2-o0010`); the last passed (36 entries, 3000 cases each, 0 mismatches, 100 s). Earlier runs failed on: the player layout too small for the slot word (0x184), the unlisted label `func_800136E4` (allowed through `func_800136D0`), the missing control-mask block (+0x48), the unlisted real callee `func_800F1EA4`, the traps of the yaw lookup (`traps = "float_to_int"`), subnormal floats (B-10), and my NaN draws. Gate: see the final message.

### Unit tests

22 tests under `states::die::tests` (13), `choke_die::tests` (4), `crash_out::tests` (5), with a probe `DieServices` for `AttackProbe`: announcement, the three starts, the knock's order, the timer, deep water with every conjunct, the in-place start and exit, the terminal velocity, the dust ring, the phases of the knocked death, the slide, the drowning handover, the exits, the crash's enter, phases and update, and `fn_addr_eq` for all five hooks.

### Mutation check

`scripts/gen_die_mutants.py` generated 413 mutants of the three modules (comparisons, constants, removed statements and stores, phases, hook-table swaps, hand-written call-order swaps), once; the file was never regenerated after the first submit (4 copies were appended). Round 1 (`w2-0001`, m001 to m100): 93 caught, 4 caught-unit (constants only the unit tests see: the letterbox speed, the camera height, the two times), 3 survived: m009 and m010 (constants of `start_death_in_place` and `set_death_terminal_velocity`, whose targets in the file were the consumers only: re-run as `ap01`, `ap02` with the function's own targets) and m086 (start of a subrange 0.0 to 1.0: `set_subrange` stores the fractional part, so equivalent). Round 2 (`w2-0002`, m101 to m350): 247 caught, 1 survived (m149, the same equivalent), 2 build errors (array-length constants, cannot compile). Round 3 (`w2-0003`, m351 to m413 and `ap01` to `ap04`): 63 caught, 2 survived (m359, m360: the crash-out enter's store of phase 0 is overwritten by `set_crash_phase`, the next statement, with no call between: equivalent, appended as `ap05`, `ap06`), `ap03`, `ap04` expected-equivalent. Final round (`w2-0004`, `ap01` to `ap06` on the final tree): 2 caught, 4 expected-equivalent. Gate: green (`gate_full.sh 2 --no-stamp`, 999 s; two earlier red runs for an unused import and a `clone_on_copy` in my test files, fixed). `ap03` to `ap06` are redundant copies of the equivalents m086, m149, m359, m360; the originals carry `expect = "equivalent"` with the site reason (the only change to the frozen file). The last ticket is `--only m086,m149,m359,m360` on the final tree.
