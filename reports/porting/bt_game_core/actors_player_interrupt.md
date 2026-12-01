# Port report: `actors::player` — plan `g3/interrupt` (wave 4c step K0-a)

Worker w2. Status: **ported (10 of 10)**. Functions of this step: 10.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_8009989C` | `Interrupt::queue` | 504 | – | 0 | – |
| `func_80099A34` | `Interrupt::value` | 500 | – | 0 | – |
| `func_80099A40` | `Interrupt::value` | 500 | – | 0 | – |
| `func_80099A4C` | `Interrupt::marker` | 500 | – | 0 | – |
| `func_80099A58` | `Interrupt::word` | 500 | – | 0 | – |
| `func_80099A64` | `Interrupt::word` | 500 | – | 0 | – |
| `func_80099A70` | `Interrupt::word` | 500 | – | 0 | – |
| `func_80099A7C` | `Interrupt::position` | 500 | – | 0 | – |
| `func_8009AD14` | `Interrupt::set_marker` | 503 | – | 0 | – |
| `func_8009AD20` | `Interrupt::set_word` | 503 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/interrupt.toml`.

## Deviations from the plan

See the module doc below. Of the three `set_word` originals only `func_8009AD20` is in this step's list; `AD2C`, `AD38` are merged into the same method and are the K1 porter's to map. The marker word is narrowed to 0..256 and mapped to `MarkerId(word - 1)`.

### Module docs (provenance and equivalence decisions)

From `state_machine/interrupt.rs`:

> The interrupt's arguments and its deferred queue (`Interrupt`, `core2/1E72EA0.c`).
>
> The block at +0xC0 of a player: the arguments a sender fills in for the running state's hook
> and the queue of five interrupts a state could not take. This step (4c K0-a) ports the getters
> [`Interrupt::value`] (`func_80099A34`, `func_80099A40`), [`Interrupt::marker`]
> (`func_80099A4C`), [`Interrupt::word`] (`func_80099A58`, `func_80099A64`, `func_80099A70`) and
> [`Interrupt::position`] (`func_80099A7C`), the setters [`Interrupt::set_marker`]
> (`func_8009AD14`) and [`Interrupt::set_word`] (`func_8009AD20`, and the two words that follow
> it, `func_8009AD2C` and `func_8009AD38`, merged into the one item), and
> [`Interrupt::queue`] (`func_8009989C`). The setters of the floats and the position, the reset
> and the replay belong to later steps.
>
> Equivalence decisions:
>
> * A float or word index beyond the block's two floats or three words panics (Q-4c3-6): the
> original's getters are one function per field and the merged items take the index.
> * The queue is a fixed array: a freed entry keeps its arguments, and a queued interrupt leaves
> the entry's second and third words as they were (O3, O10).

## C lookups

`core2/1E72EA0.c`.

## Glitch candidates and narrowed domains

The marker word's narrowing is a typed-id narrowing (the original stores any word); the specification draws the typed domain.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_interrupt -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c rest

Ports the rest of plan `g3/interrupt` (layer L7): 37 originals, 2980 bytes. Five of `core2/1E72EA0.c` (400 bytes) into `state_machine/interrupt.rs` — `Interrupt::set_value` (`func_8009ACF4`, `func_8009AD04`), `Interrupt::set_position` (`func_8009AD44`), `Interrupt::reset` (`func_8009AC6C`) and `replay_queued_interrupt` with the private `Interrupt::take_queued` (`func_80099970`) — and 32 of `core2/1ECE0B0.c` (2580 bytes) into `state_machine/requests.rs`: the plain senders, the named senders (hit, push, throw, knock, fire, call, shoot, give, hurt sound), `transform`, `held_item_ready`, `force_state` (with the private `rest_with_arrival`, `func_800F604C`) and `rest_and_lock`. `func_800F7B9C` is `send_interrupt` of `state_machine.rs` (a second `doc(alias)` there, plan F19). `func_800995B0` (8 bytes) is dropped by the plan. The thirteen originals of the plan that K0-a had ported already (the getters, `set_marker`, `set_word`, `queue`) are not touched.

### Functions (37 of 37 oracle-green, 0 mismatches)

Specifications `verification/specs/bt_game_core/actors/player/`: `interrupt.toml` (extended by four entries), `interrupt_replay.toml`, `interrupt_replay_sparse.toml`, `requests_{plain,named,flight,transform,carry,rest_bee,rest_banjo,rest_mumbo,rest_plain,lock}.toml`, all but the first two generated by `scripts/gen_specs_interrupt.py`. Each sender is repeated per answer of the stubbed `func_8009E7C8` (1 and 2; the senders that return the answer also 3 and -1): the entry count below is that number. The adapter is `port_tests/src/actors_player_interrupt.rs` (the block-only functions) with the helper `port_tests/src/actors_player_requests.rs` (the roster world of the senders and the replay).

| Original | Rust item | Entries | Cases (all entries) | Traps | Mismatches |
|---|---|---|---|---|---|
| `func_8009ACF4` | `Interrupt::set_value` | 1 | 509 | 0 | 0 |
| `func_8009AD04` | `Interrupt::set_value` | 1 | 509 | 0 | 0 |
| `func_8009AD44` | `Interrupt::set_position` | 1 | 509 | 0 | 0 |
| `func_8009AC6C` | `Interrupt::reset` | 1 | 500 | 0 | 0 |
| `func_80099970` | `replay_queued_interrupt` | 2 | 1000 | 0 | 0 |
| `func_800F7B9C` | `send_interrupt` | 4 | 1680 | 0 | 0 |
| `func_800F7C58` | `send_interrupt_with_word` | 4 | 2000 | 0 | 0 |
| `func_800F78C8` | `send_interrupt_with_word` | 4 | 1680 | 0 | 0 |
| `func_800F7C9C` | `send_interrupt_with_words` | 4 | 3600 | 0 | 0 |
| `func_800F7C0C` | `send_interrupt_with_value` | 4 | 2480 | 0 | 0 |
| `func_800F7CF4` | `send_interrupt_at` | 4 | 2320 | 0 | 0 |
| `func_800F7D38` | `send_interrupt_at_with_value` | 4 | 9520 | 0 | 0 |
| `func_800F7D90` | `send_interrupt_at_with_word` | 4 | 5200 | 0 | 0 |
| `func_800F7BC8` | `send_interrupt_from` | 4 | 1840 | 0 | 0 |
| `func_800F7664` | `give_item` | 4 | 2000 | 0 | 0 |
| `func_800F7E3C` | `request_hurt_sound` | 4 | 1680 | 0 | 0 |
| `func_800F798C` | `hit` | 2 | 1000 | 0 | 0 |
| `func_800F796C` | `hit` | 2 | 840 | 0 | 0 |
| `func_800F79DC` | `hit_from_marker` | 2 | 920 | 0 | 0 |
| `func_800F7A2C` | `hit_from_point` | 2 | 1160 | 0 | 0 |
| `func_800F76B0` | `push_from_marker` | 2 | 920 | 0 | 0 |
| `func_800F7700` | `push_from_point` | 2 | 1160 | 0 | 0 |
| `func_800F7874` | `call_to_actor` | 2 | 1016 | 0 | 0 |
| `func_800F7A7C` | `shoot` | 2 | 9800 | 0 | 0 |
| `func_800F7DE8` | `interrupt_48` | 2 | 920 | 0 | 0 |
| `func_800F7750` | `throw_from` | 2 | 18224 | 0 | 0 |
| `func_800F7844` | `throw_from` | 2 | 9512 | 0 | 0 |
| `func_800F77E8` | `throw_from` | 2 | 872 | 0 | 0 |
| `func_800F7814` | `throw_from` | 2 | 872 | 0 | 0 |
| `func_800F7B1C` | `knock_from` | 2 | 9512 | 0 | 0 |
| `func_800F7AF4` | `knock_from` | 2 | 872 | 0 | 0 |
| `func_800F78EC` | `fire_to` | 2 | 9512 | 0 | 0 |
| `func_800F8730` | `transform` | 2 | 1240 | 0 | 0 |
| `func_800F87A4` | `held_item_ready` | 2 | 1008 | 0 | 0 |
| `func_800F608C` (+ `func_800F604C`) | `force_state` (+ `rest_with_arrival`) | 4 | 2112 | 0 | 0 |
| `func_800F521C` | `rest_and_lock` | 1 | 524 | 0 | 0 |

Findings on the way (all in the specification or the adapter; the port had none):

- The adapter reads only the blocks a specification declares in `PlayerState` (the other bytes of the player are random, a "pointer" there is not NULL). Run 1 failed on this.
- The wrappers (`func_800F78C8`, `func_800F7E3C`, `func_800F796C`, `func_800F7844`, `func_800F77E8`, `func_800F7814`, `func_800F7AF4`) call another original of the same TU, which must be in `allow` (it runs for real); `func_800F608C` the same for `func_800F604C`. Run 2 failed on this.
- The interrupt: the original's `func_8009E7C8` is the stub, the port's `send_interrupt` runs the adapter's one hook, which hands the stored code (its low halfword, as the port stores it) to the same stub and stores the answer as the state's reply. The state block is not compared beyond the three state ids (the stubbed original does not write the code and the reply). The codes of the senders that take one are drawn 0 to 255 for that reason.
- The resting state on arrival (`func_800F608C`, `func_800F521C`) reads the arrival form profile, which for the pair, Kazooie and the swimming forms reads the state timers, the party and the water; the specifications cover the bee, Banjo and Mumbo on dry land (the profiles that depend on the arrival) and the forms with a fixed profile, one specification each. The water block's first byte is pinned to 0 \[A\]: the other profiles are `form_data`'s and are verified there.
- `rest_and_lock` runs the control lock's setter for real: the lock 0 pops (the state timer and the invulnerability byte are blocks of the case), any other pushes.

### Deviations from the plan

| Plan id | What I did | Why, evidence |
|---|---|---|
| C19, F31 (`KNOCKED_AWAY`) | `knock_from` sends `InterruptId::HIT_FROM_POINT_UNGUARDED` (0x2E) | main names the code 0x2E that way (`answers.rs`); the plan's `KNOCKED_AWAY` does not exist on main and the original sends 0x2E (`func_800F7B1C`) |
| F39 (`rest_with_arrival(world, player, arrival: i32)`) | the private helper takes an `Arrival` | the way's numbers are mapped to `Arrival::BEE_CLASS_9`, `CLASS_18`, `TURNED`, `DATA_5` in `force_state` (the plan's §7 asks for the handover's constants) |
| F37 (`transform` takes a `TransformationId`) | as planned (a byte); the original compares the whole word | the specification draws 0 to 19 (the ids); a value beyond a byte cannot reach the port \[O5\] |
| F20 to F25 (stores through one borrow) | `hit` and `give_item` reuse `send_interrupt_with_words`; the others store inline | the same stores in the same order; no helper with optional arguments (plan §6) |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800F7750`, `func_800F78EC`, `func_800F7B1C`, `func_800F7AF4` | plan unclear (C18 to C20: "another literal word") | the words 0xE (throw, fire) and 0x10 (knock); the literals 840.0 and -1500.0; the knock's code 0x2E; `func_800F7844` and `func_800F7814` are `void`, `func_800F77E8` and `func_800F7AF4` return the callee's answer |
| `func_800F7C58`, `func_800F7D38`, `func_800F7D90`, `func_800F7A7C` | plan unclear (order of stores) | the plan's order is right: position before the float or word for 7D38 and 7D90; for 7A2C and 7700 the word comes first |
| `func_800F8730`, `func_800F87A4` | unverifiable detail | the setter takes the argument from the register; `func_800F56D8` is the held-item test; the transformation is read after the send |

### Glitch candidates and narrowed domains

- None new. A float index beyond two or a word index beyond three still panics (K0-a's messages); no sender passes one. The specifications draw the slot 0 to 7 (the callers loop over the eight), the interrupt codes 0 to 255 (the port stores the low halfword), the queued codes 0 to 255 and 0x7FFF, the lock 0 to 255 (the port takes a byte), the transformation 0 to 19.
- `force_state` for a way beyond 1 to 5 does nothing, as in the original.

### Declarations added or missing

- Added: `Interrupt::{set_value, set_position, reset}`, `replay_queued_interrupt`, the senders of `requests.rs`, the constants `DEFAULT_THROW_SPEED` and `DEFAULT_THROW_FALL` (`requests.rs`). No trait method, no new trait: the senders use `SendBounds` (and `TransitWorld::restart_as` for `transform`), which main has.
- Missing: none. `StateMachineWorld`'s methods for the senders (R-up, plan §5) are the concrete world's.

### Deferred entries closed

None (no deferred entry named these functions).
