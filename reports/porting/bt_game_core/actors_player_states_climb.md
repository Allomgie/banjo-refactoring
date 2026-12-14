## Findings: bt_game_core::actors::player::states::climb (wave 4d, s1/climb, TU `overlays/bs/climb.c`)

The 19 functions (2224 bytes, overlay `bsclimb`) of the pair climbing a pole, a vine or a ladder: the idle (0x4F) with its look-around, the move (0x50) with its step sounds and its exits at the bottom and the top, the locked hold (0x9E), the session's shared start and end, the interrupt and the three state tables. They became `crates/bt-game-core/src/actors/player/states/climb.rs` over the narrow trait `ClimbServices` (plus the attack and walk services); the step sounds sit behind `ClimbTablesWorld`.

### Functions

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80800000_bsclimb` | `play_climb_step` | 2000 | 0 | 0 |
| `func_8080005C_bsclimb` | `climb_by_stick` | 2000 | 0 | 0 |
| `func_808000E8_bsclimb` | `set_up_climb` | 2000 | 0 | 0 |
| `func_808001D0_bsclimb` = `bsclimb_entrypoint_2` = `_6` = `_10` | `climb_exit` | 2000 each | 0 | 0 |
| `func_80800258_bsclimb` | `start_idle_countdown` | 2000 | 0 | 0 |
| `func_80800298_bsclimb` | `climbing_moves` | 2000 | 0 | 0 |
| `bsclimb_entrypoint_0` / `_1` | `climb_idle_enter` / `climb_idle_update` | 2000 each | 0 | 0 |
| `bsclimb_entrypoint_4` / `_5` | `climb_move_enter` / `climb_move_update` | 2000 each | 0 | 0 |
| `bsclimb_entrypoint_8` / `_9` | `climb_locked_enter` / `climb_locked_update` | 2000 each | 0 | 0 |
| `bsclimb_entrypoint_12` | `climb_interrupt` | 2000 | 0 | 0 |
| `bsclimb_entrypoint_3` / `_7` / `_11` (the three state tables) | `climb_idle_hook` / `climb_move_hook` / `climb_locked_hook` | 20 each | 0 | 0 |

### Design

Free functions over `ClimbBounds` (`PlayersState + AttackServices + WalkServices + ClimbServices + ClimbTablesWorld`, blanket impl). The state tables are getters through `kazooie::hook_of`, the three states share one exit (`climb_exit`) and one interrupt (`climb_interrupt`). Reused services: `set_state`, `button_pressed`, `use_ability`, `position`, `answer_interrupt`, `animation_settings` of `AttackServices`; `apart_and_backpack_free`, `set_backpack_pose` and `drone_state(DroneRequest::JumpTo)` of `WalkServices`. `ClimbServices` holds one method per callee that is a service of its own (the climbable's queries, the class tests, the collision, the camera, the random unit, the fall height, the control lock, the interrupt id and reply, the step effect). The player's own blocks (animation, yaw, turn control, stick, physics, scratch words and floats) are data methods, run for real in the oracle.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| step sound of a surface outside 1 to 3 | panics "climb: no step sound for surface N" | the original reads beside its 60-byte table; the climbable reports 1 to 3 | unit tests `should_panic`; spec: the surface stub draws 1 to 3 |
| the walk adapter's `drone_state` | the `DroneRequest::JumpTo` arm is added to the walk adapter (`_badrone_entrypoint_23`, destination as a local) | the climb is the first caller of the jump | `actors_player_states_walk.rs`, oracle |

### C lookups

`climb.c` is asm-only in the decomp for most entries. Orders of calls and argument types were read from the disassembly of the build and checked with the oracle's first-difference lines. Found that way: `func_8009DF94` is declared with four `s32`, so the pitch travels as the bits of its float (the adapter passes `to_bits`); `func_80098634`, `func_8009861C` and `func_8009CC68` take no arguments; the stick's block is read and written whole (zones, value, angle, distance, flags); and the callees `bastick_getY`, `func_8009BC5C`, `func_8009BB0C`, `func_8009B94C` and the timers' overlay run for real (spec `allow`).

### Glitch candidates and narrowed domains

- Surface outside 1 to 3: see the deviations; spec domain 1 to 3 (drawn in the test's `populate`).
- Floats below 1e-6 in the stubs' out-parameters and in scalar inputs (a normal float near the smallest, as the generator draws): the machine flushes them to zero where the port computes with them (seen in `start_idle_countdown` with 24 of 2000 cases and in the yaw to the bottom). No caller meets such coordinates; the test's `populate` sets them to 0.0 or 0.5.
- The equality of the player's height and the climbable's bottom or top: the collision holds the player there, so the port compares exactly; the test puts the two on equal and one-ulp-apart values.

### Helpers

None beyond the adapter's own (`pub const SPEC`, `SPECS`, `candidate`; the specs `climb_{helpers,idle,move,locked,hooks}.toml`).

### Declarations

`integration/mapping.toml`: `overlays/bs/climb.c` set to ported (all 19 functions), old `rust_notes` kept plus one sentence. `integration/types.toml`: `ClimbSoundRow`, `ClimbSounds`, `ClimbIdlePhase`. `integration/lib_rs.txt`: `pub mod actors_player_states_climb;`. The C struct `ClimbPair` (8 bytes) is the file's local view of a sound pair and is already declared in `types_local.toml`.

### Deferred (what other units replace)

None. `ClimbServices`' methods that repeat a callee of another family (the class tests, the collision and camera calls, the control lock) fold into the owners' traits when those are written; the three hooks' states are entered through `StateScript` rows by the player-state table's owner.

### Unit tests

38 under `states::climb::tests` (probe `AttackProbe` plus the services' answers): the step sound's row and step (two `should_panic` for the surfaces 0 and 4), the stick's velocity table around the dead zone, the moving test, the countdown, the session's start and end logs, the idle's phases (holding, look-around, unknown), the tail's priorities (A, let go, held flag), the move's steps at their marks, the stop to the idle, the bottom, the top with the exit point or the forced jump, the locked hold, the interrupt (climb or other), `ClimbIdlePhase::of`, and a `fn_addr_eq` test per state table plus difference tests between the tables.

### Oracle and gate runs

8 oracle tickets (`w4-o0001` to `w4-o0008`). `o0001`: hooks passed, the other four failed (`batimer_set` not found: the timers' overlay was missing). `o0002` to `o0004`: allowed callees added (`bastick_getY`, `func_8009BC5C`, `func_8009BB0C`, `func_8009B94C`), the denormal inputs set in `populate`. `o0005` did not build (a debug line), `o0006` located the last mismatch (coordinates near 1e-38), `o0007`: all 19 entries, 0 mismatches. `o0008` after the idle-velocity boundary was added to `populate` (a mutation gap): 5 tests, 19 entries, 0 mismatches. Gate: `gate_full.sh 4 --no-stamp` after the last edit, result in the message with this report.

### Mutation check

`scratch/gen_mutants.py` generated 283 mutants once (`c000` to `c282`): the line mutations of `climb.rs` before its `#[cfg(test)]` line (comparisons, logic, negations, arithmetic, float and hex literals, booleans), hand mutants for the bodies without operators (every function's calls, arguments, constants, state ids, animation ids, the three hook tables' pointer swaps) and for the adapter (stub callees and argument routing, the ROM row decoding, the getters' addresses and script mapping, the dispatch) and two for the walk adapter's jump. `c283` to `c285` were appended for `ClimbIdlePhase::of`. The target is the whole oracle test (5 specs), the unit tests `states::climb::` run for oracle survivors.

Rounds: `w4-0001` 95 mutants: 84 caught, 8 build errors, 2 caught-unit (`c022` and `c061`, the idle's velocity limit 30.0 and `<`: the oracle did not meet a still player with that velocity; `populate` now does, oracle `o0008` green), 1 survivor. `w4-0002` 97 (`c095` to `c189` and the re-run of `c022`, `c061`): 97 caught. `w4-0003` 94 (`c190` to `c282` and `c070`): 91 caught, 1 expected-equivalent, 2 survivors. The final round (`--only c070,c259,c261,c283,c284,c285`) ran on the final tree.

Survivors, all equivalent, each with `expect = "equivalent"` and a reason in the job file:
- `c070` (`target_velocity_y() > 0.0` to `> 1.0` in the move's top test): `climb_by_stick` has just set the target velocity to 0.0 or a magnitude of 100 to 300, so the value is never in (0, 1].
- `c259` and `c261` (the adapter's reads of the two steps' volumes exchanged): the build's three rows hold the same volume for both steps, so the exchange reads the same value (a fact of the ROM words the specification reads; the pitches differ and their exchange `c258`, `c260` was caught).

Not needed, with reasons:
- `c000` to `c007`: the `+` of the trait bound lines (`ClimbBounds`), so build errors without an arithmetic site (as the ledge unit's `m001`-`m008`).
- The duplicates `c130 = c047`, `c133 = c046`, `c198 = c073`, `c200 = c074`, `c219 = c013` (same text; they ran and were caught).
