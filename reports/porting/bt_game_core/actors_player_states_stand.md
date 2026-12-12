## Findings: bt_game_core::actors::player::states::{stand, turn, twirl} (wave 4d, s1/stand, TUs `overlays/bs/stand.c`, `bs/turn.c`, `bs/twirl.c`)

The 25 functions of the pair's standing, turning and twirling states: the idle with its fidget sequences, the landing and the drone's wrappers (`stand.c`, 17), the skid turn (`turn.c`, 4) and the twirl (`twirl.c`, 4). They become 25 Rust items in three modules; `bsstand_entrypoint_8` and `func_80800038_bsstand` are the one `stand_next_state`, and `stand_drone_interrupt` is the table's fourth entry (no original of its own), so the aliases cover all 25 originals.

### Functions

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80800000_bsstand` | `stand::current_fidget_sequence` | 1500 | 0 | 0 |
| `func_80800018_bsstand` | `stand::next_fidget_position` | 1500 | 0 | 0 |
| `func_80800038_bsstand` / `bsstand_entrypoint_8` | `stand::stand_next_state` | 1500 each | 0 | 0 |
| `func_80800274_bsstand` | `stand::play_long_fidget_cues` | 1500 x 2 | 0 | 0 (B-10) |
| `bsstand_entrypoint_0` / `_1` / `_2` / `_3` | `stand_enter` / `stand_update` / `stand_exit` / `stand_hook` | 1500 (hook 20) | 0 | 0 (update: B-10) |
| `bsstand_entrypoint_4` / `_5` / `_6` / `_7` | `landing_enter` / `landing_update` / `landing_exit` / `landing_hook` | 1500 (hook 20) | 0 | 0 (update: B-10) |
| `bsstand_entrypoint_9` / `_10` / `_11` / `_12` | `stand_drone_enter` / `_update` / `_exit` / `stand_drone_hook` | 1500 (hook 20) | 0 | 0 |
| `bsturn_entrypoint_0` / `_1` / `_2` / `_3` | `turn_enter` / `turn_update` / `turn_exit` / `turn_hook` | 1500 each | 0 | 0 (enter, update: B-10) |
| `bstwirl_init` / `bstwirl_update` / `func_80800000_bstwirl` / `bstwirl_entrypoint_0` | `twirl_enter` / `twirl_update` / `twirl_exit` / `twirl_hook` | 1500 each | 0 | 0 (enter, update: B-10) |

### Design

Free functions over `StandBounds` (`PlayersState + AttackServices + WalkServices + StandServices + StandTablesWorld`), `TurnBounds`, `TwirlBounds`; the state tables are getters through `kazooie::hook_of`, the fourth entry (`func_8009AB78`) is `WalkServices::answer_interrupt_carrying`. The attack and the walk services are reused (the decision's buttons, the jump, the pair's meeting, the swap, the first person, the slide, the dust puff). New narrow traits: `StandServices` (14 methods: the state class, the release, the split test, the blink calls, the eyes, one effect, the drone's four hooks, the egg block), `TurnServices` (the random voice), `TwirlServices` (the random unit). The fidget sequences are ROM tables: `StandTables { alone, together }` as a value type, read through `StandTablesWorld::fidget_step(sequence, position)`.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F1 `current_fidget_step(tables, scratch)` for `func_80800000_bsstand` | `current_fidget_sequence(scratch) -> FidgetSequence`; the step lookup `current_fidget_step(world, scratch)` is a separate helper without alias | the original returns the address of the sequence's row from a pointer table (`lw` of the table at the sequence word), the callers read the byte at the position; the oracle compares the row address | read of the disassembly of the build (`objdump`), oracle run 4 |
| F1 table access | `StandTablesWorld::fidget_step(sequence, position)` instead of a `&StandTables` getter | the verification world (`AtkWorld`) has fixed tables and reads the ROM bytes per call from the case; a value getter cannot be answered there | adapter `impl StandTablesWorld for AtkWorld` |
| F4 `func_80800274_bsstand(player)` | the original takes the controller as second argument; the port times the cues on the player's own controller | in the game the argument is the player's own primary controller (`baanim_getAnimCtrlPtr`); the adapter puts the case's controller there | disassembly, oracle run 5 |
| C-index test | the animation tests use `AnimationController::animation_id()` (`anctrl_getIndex`), not `animation_index()` | `anctrl_getIndex` reads the instance's id (+0x34), not the controller's start index (+0x18); the two differ before `start` | oracle run 4 (landing update, 1 of 1500), disassembly |
| `StandServices` drone methods | redeclared (`drone_enter/update/exit/interrupt`) instead of `PlayersState`/`PlayerStatesWorld` | same as the walk and carry units: the owners' trait is not answerable by the adapter yet | see Deferred |
| flag 0x29 | `TWIRLING` constant local to `twirl.rs` | no shared flag table yet | - |

### C lookups

All three TUs are asm-only in the decomp. The order of calls and the arguments were read from the disassembly of the build (`mips-linux-gnu-objdump -d -j .bsstand` etc.) and checked by the oracle's first-difference lines: F1/F2 reads, F4's second argument, `bsstand_entrypoint_5`'s `anctrl_getIndex`, `bsturn_entrypoint_0`'s four individual mode setters and `sqrtf` of `z*z + x*x`, the turn voice's arguments (pitches as int bits, volumes 30000/32000), `_bamotor_entrypoint_1(0.5, 0.25, 0.4)`.

### Glitch candidates and narrowed domains

- Fidget sequence word other than 0 and 1 and a position beyond the sequence: the original reads beside its tables; the port panics ("stand: the fidget sequence word is neither 0 nor 1", "stand: the fidget position lies outside its sequence"). Written only by `stand_enter` (0 or 1, position 0 and below the length): unreachable in play. The spec's domains: sequence 0..1, position inside the sequence.
- Stick zone 0 to 4 only (`StickZone` is a closed enum).
- B-10 (subnormal results): `turn_enter` (entry speed's square root), `twirl_enter` (velocity components) and the mark comparisons: rows in `integration/deviations_sec5.md`; unreachable in play.
- `turn_exit` takes the yaw through the yaw's setter, which stops (as the original) for NaN and infinite angles (O9); the spec's angle specials contain them.

### Helpers

None beyond the adapter's own (`pub const SPEC`, `SPECS`, `candidate`).

### Declarations

`integration/mapping.toml`: the three TUs set to ported, old `rust_notes` kept plus one sentence. `integration/types.toml`: `FidgetStep`, `FidgetSequence`, `StandTables` (no C origin: the sequences are ROM bytes). `integration/lib_rs.txt`: `pub mod actors_player_states_stand;`. `integration/deviations_sec5.md`: three B-10 rows. Specs: `stand_decision.toml`, `stand_idle.toml`, `stand_landing.toml`, `stand_hooks.toml`, `turn.toml`, `twirl.toml`.

### Deferred (what other units replace)

`StandServices`' drone methods fold into the owners' bounds, `TurnServices::play_voice_random` and `TwirlServices::next_unit` into the audio and random owners' traits once their adapters answer them. `PlayerStatesWorld::stand_next_state` (no callers on main) forwards to this unit's `stand_next_state` when the concrete world is written.

### Unit tests

19 under `states::stand::tests`, 6 in `turn::tests`, 6 in `twirl::tests` (probe `AttackProbe` plus the services' answers): the decision's order (zone, Z, B, A, the swap's early return, first person, slide, water, flags), the fidget position's wrap, F1's two panics, the enter's sequence by pair state and the release by class, the exit, the turn in place, the landing, the drone wrappers, the step bits' values, the dust counter's wrap and puffs, the turn's decision order and exit, the twirl's voice choice, flag, exit and update order, and `fn_addr_eq` for all five tables (exit, enter, update, interrupt of each, thin hooks included).

### Oracle and gate runs

10 oracle runs (`w3-o0001` to `w3-o0010`); the last passed (6 tests, 28 entries, 0 mismatches, 47 s). Earlier runs failed on: the walk's `bswalk:*` allow entry and the missing state pool of the getter spec (run 1), the allow entry `func_800136E4` that does not exist in the build and overlay globs naming overlays the spec does not load (runs 2, 3), F1/F4/`anctrl_getIndex` as in the deviations table, the unlisted real callee `yaw_set`, the sine table not installed in the test (run 4), the subnormal results of `turn_enter` and `twirl_enter` (B-10 rows added, run 6), a lifetime error of the adapter (run 5); runs 7 and 8 were green; run 9 repeated it after the test's draws were strengthened (below), run 10 after the gate's clippy and fmt findings in the test file (a redundant match guard, one line's layout) were fixed. The first gate (1177 s) was red for these two findings only: the suite itself passed (855 of 855). Gate: ran after the last edit, see the final message.

### Mutation check

`scratch/gen_mutants.py` generated 417 mutants once (355 lexical: comparisons, logic, arithmetic, boolean literals, `if !` removals, numeric literals, removed statements, hook-pointer swaps, delegation swaps; 62 hand-written: zone arms, buttons, requests, state swaps, order of the decision, sequence and step bits, the landing exit's extra call, flag set/clear, voices, ability). Every aliased function has at least one mutant. Rounds: `w3-0001` 102 mutants (all hand-written, 40 of turn and twirl): 102 caught. `w3-0002` 160 mutants: 137 caught, 14 survived, 9 build errors. The 14 survivors were gaps of the oracle, not equivalents: `IDLE`'s bit value (a bit no step uses) and the cue marks, which the oracle could only hit when both timers of a controller drew the two values around the mark (`anctrl_isAt` is a crossing). Closed by a unit test of the step bits and by the oracle test's `set_crossings` (in half of the cases the two timers of every controller are put around one of the marks), and the 14 re-run in the last ticket. The 9 build errors belong to the first ticket's generator: it mutated a `+` in the trait bounds of `StandBounds` (8) and an enum discriminant (`Alone = 1`); the file is frozen, so they stay in `mutants.toml`, were not repeated in the last ticket and mean no gap (they do not compile). `w3-0003` (169 mutants: the 155 not yet run and the 14 re-run): 155 caught, 5 caught by unit tests only, 9 survived: all gaps of the oracle test's draws, none equivalent: the landing's voice cue and the idle's chain cue need a controller whose animation id matches the cue's animation together with timers around the mark (the first draw coupled neither), the stick's distance exactly 0 and the random unit exactly 0.5 were not drawn. Closed in the test (`set_crossings` now sets the id that belongs to the mark, `set_stick`, the unit's boundary values; the idle's and the landing's specs run 4000 cases; oracle run 9, 0 mismatches). Of the five unit-only ones, three (`s1-0164`, `s1-0336`, `s1-0337`) were closed the same way; two stay unit-only for a reason: `s1-0003` (the bit value 0x01 added to `IDLE`: the build's sequences have no step with that bit, so no oracle case can differ; the unit test pins the bit values) and `s1-0240` (`stand_drone_interrupt`: the table's fourth entry has no original function of its own, so it has no oracle entry; the getter spec checks only the address, a unit test checks the delegation). Final ticket `w3-0005` (`w3-0004` was the same run before the last two edits of the test file): the 14 survivors of `w3-0003` (9 survived, 3 closed, 2 unit-only) re-run on the final tree: its verdicts are in `workers/w3/mut/w3-0005/result.md` and in the coordinator message.

