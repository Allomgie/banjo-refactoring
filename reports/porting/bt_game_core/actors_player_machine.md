# Port report: `actors::player` — plan `g3/machine` (wave 4c step K0-a)

Worker w2. Status: **ported (5 of 5; 4 getters merged without a body)**. Functions of this step: 5.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `bs_getCurrentState` | `StateMachine::current` | 500 | – | 0 | – |
| `func_8009E6EC` | `StateMachine::interrupt` | 500 | – | 0 | – |
| `func_8009E830` | `StateMachine::set_reply` | 502 | – | 0 | – |
| `func_8009CA70` | `state_has` | 515 | – | 0 | – |
| `func_8009CBDC` | `state_class` | 500 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/machine.toml`.

## Deviations from the plan

`func_8009CAAC`, `func_8009CAF8`, `func_8009CB44` (and `func_8009CB90`) are merged into `StateTableWorld::state_hook` (4d's `match` over the state holds them): no body, no oracle entry (Q-4c3-10). `func_8009CBDC` takes no player; the adapter handles it before it reads the player block.

### Module docs (provenance and equivalence decisions)

From `state_machine.rs`:

> Player states, interrupts, state timers and control masks (ARCHITECTURE §4.2).
>
> The state machine's block ([`StateMachine`], +0x120 of a player) and the state table
> (`D_80117F30`, ROM content: [`Players::state_table`](crate::actors::player::Players), 12 bytes a
> row). Wave 4c step K0-a ports the readers: [`StateMachine::current`] (`bs_getCurrentState`),
> [`StateMachine::interrupt`] (`func_8009E6EC`), [`StateMachine::set_reply`] (`func_8009E830`),
> [`state_has`] (`func_8009CA70`) and [`state_class`] (`func_8009CBDC`). The getters of the table
> (`func_8009CAAC`, `func_8009CAF8`, `func_8009CB44`, `func_8009CB90`) are
> [`StateTableWorld::state_hook`]: 4d's `match` over the state holds them, so 4c has no body for
> them (Q-4c3-10). `bs_setState`, the interrupt's sender and the drivers are later steps.
>
> Equivalence decisions:
>
> * A state beyond the table panics (Q-4c3-6): the original reads beside the table.
> * `func_8009E6EC` returns the halfword sign-extended: [`InterruptId`] holds the `i32`.
> * `func_8009E830` keeps the low 16 bits of its argument; the port takes the typed
> [`InterruptReply`] (O5: its 44 callers pass a literal 1 or 2).
>
> The module files below are listed under `bt_game::actors::player::state_machine` in
> `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

## C lookups

`core2/1E77A20.c`.

## Glitch candidates and narrowed domains

A state beyond the table panics (Q-4c3-6): the original reads beside the table.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_machine -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1a

Six functions of `core2/1E77A20.c` in `state_machine.rs`: `set_state` (`bs_setState`) and `send_interrupt` (`func_8009E7C8`) as functions over the world (`PlayersState + StateTableWorld`), and `StateMachine::{current_has, next_has, previous_has, current_is}` (`func_8009E674`, `func_8009E69C`, `func_8009E6C4`, `func_8009E71C`). Specifications: the new `machine_has.toml` (the four tests; `func_8009CA70` and `func_8009CBDC` run for real) and `machine_set.toml` (the table's getters `func_8009CAAC`, `func_8009CAF8`, `func_8009CB44` are stubs that hand out a callback stub's address or NULL; four entries of `bs_setState` for the combinations of the exit and enter hook present and absent, two of `func_8009E7C8`); adapter `actors_player_machine.rs` (extended: the world `SetWorld`, `set_call`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `bs_setState` (4 entries) | `set_state` | 4 x 306 | 0 | 0 |
| `func_8009E7C8` (2 entries) | `send_interrupt` | 2 x 308 | 0 | 0 |
| `func_8009E674` | `StateMachine::current_has` | 505 | 0 | 0 |
| `func_8009E69C` | `StateMachine::next_has` | 505 | 0 | 0 |
| `func_8009E6C4` | `StateMachine::previous_has` | 505 | 0 | 0 |
| `func_8009E71C` | `StateMachine::current_is` | 509 | 0 | 0 |

### Deviations from the plan

- C1, C2: the specification cannot make a hook change the state again or set the reply (a callback's `then` takes its arguments from the callback's own registers, which hold no constant). The two cases are unit tests of the port (`state_machine::tests::hooks`): the outer `set_state` stores read the block again after an exit hook that changes the state (previous 30, current 0, as the original's stores do), and the reply after the hook is what is returned (the code's low halfword is stored first).
- C5: `StateMachine::current_is` takes the table and a `StateClass` (the halfword); the specification draws the argument over the halfword (a word outside it never matches in the original and is not a `StateClass`).
- C4: the three trait tests take `StateTraits` (the mask word). The four tests are methods of `StateMachine` with the table passed (`&[StateRow]`).
- `call_hook` (private) asks the getter twice, as the original does (the stub log holds both).

### C lookups

`bs_setState`, `func_8009E7C8` and the three `E6xx` bodies, for the order of the getter calls and the stores.

### Glitch candidates and narrowed domains

The state words of the tests are drawn 0 to 400 (the table's rows: a state beyond reads beside the table; the port panics, Q-4c3-6). `set_state` accepts any state (it reads no table); a hook that is NULL on the second ask but not on the first cannot happen (the getter is pure).

### Declarations added or missing

None.

## Wave 4c rest

Worker w3. Status: **6 of 6 functions ported and oracle-green**, plus the plan's new F24. All in `actors/player/state_machine.rs` (the plan's §6 cut); nothing else of the module is touched.

| Original | Rust item | Specification | Cases | Traps | Mismatches |
|---|---|---|---|---|---|
| `bs_getNextState` | `StateMachine::next` | `machine.toml` | 500 | 0 | 0 |
| `bs_getPreviousState` | `StateMachine::previous` | `machine.toml` | 500 | 0 | 0 |
| `func_8009E74C` | `StateMachine::next_is` | `machine_has.toml` | 509 | 0 | 0 |
| `func_8009E77C` | `StateMachine::previous_is` | `machine_has.toml` | 509 | 0 | 0 |
| `func_8009E7AC` | `StateMachine::reset` | `machine_reset.toml` (new; core2/1E72180.c) | 200 | 0 | 0 |
| `func_8009E83C` | `update_state` | `machine_update.toml` (new; two entries: hook absent / present) | 200 + 200 | 0 | 0 |
| (new, F24) | `StateScratch::byte`, `set_byte` | unit tests only (no original) | - | - | - |

`update_state` asks the getter (`StateTableWorld::state_hook` with `StateScript::Update`) once and calls the hook it hands out; unlike `set_state` and `send_interrupt` it does not use `call_hook` (asked twice). The oracle's stub log holds the one ask. `reset` clears the previous, current and next ids; the interrupt, the reply and the word at +0x10 keep their bytes (all three are drawn in the specification, so a store over them shows). `StateScratch::byte` and `set_byte` take the index in bytes from +0x15C and are big-endian (byte 0 is the high byte of `words[0]`); an index of 16 or more panics (slice index).

### Deviations from the plan

None. `set_state`, `send_interrupt`, `StateTableWorld` and the other items on main keep their names and signatures.

### C lookups

None. The assembly of `func_8009E7AC` and `func_8009E83C` (the plan's rows give the contract) was read to confirm that `reset` stores zero through the player's word at +0x120 at offsets 0, 4 and 8, and that `update_state` asks `func_8009CB90` once with the current state and calls its answer with the player.

### Glitch candidates and narrowed domains

None new. A state beyond the table panics as before (Q-4c3-6).

### Declarations added or missing

None added except F24's two methods (plan T30). None missing. No service method was needed.

### Deferred entries closed

None: no deferred entry names these functions.

### Gate and oracle runs

`cargo fmt`, `cargo clippy --all-targets -- -D warnings` (port) and the runner's `cargo clippy --release --all-targets -p port_tests -- -D warnings` are clean; `cargo doc -D warnings` is clean; 48 unit tests of the state machine pass; the oracle test `actors_player_machine` is green on its first run (0 mismatches in every row of the module). Gate and mutation results are in the final answer to the coordinator.

### Helpers

No new `port_tests` module: the adapter `actors_player_machine` is extended (`SPEC_RESET`, `SPEC_UPDATE`).
