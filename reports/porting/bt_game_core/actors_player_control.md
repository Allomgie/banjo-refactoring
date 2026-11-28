# Port report: `actors::player` — plan `g3/control` (wave 4c step K0-a)

Worker w2. Status: **ported (6 of 6)**. Functions of this step: 6.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_80091E80` | `ControlMaskStack::allows` | 507 | – | 0 | – |
| `func_8009CC18` | `ControlLocks::target` | 500 | – | 0 | – |
| `func_8009CD70` | `ControlLocks::set_target` | 509 | – | 0 | – |
| `func_8009CD70` | `ControlLocks::set_target` | 500 | – | 0 | – |
| `func_8009CCFC` | `ControlLocks::push` | 507 | – | 0 | – |
| `func_8009CC68` | `ControlLocks::top` | 500 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/control_mask.toml`, `verification/specs/bt_game_core/actors/player/control_locks.toml`, `verification/specs/bt_game_core/actors/player/control_locks_null.toml`, `verification/specs/bt_game_core/actors/player/control_locks_push.toml`, `verification/specs/bt_game_core/actors/player/control_locks_top.toml`.

## Deviations from the plan

See the module docs below. The callees `func_800EE7F8` and `func_800EFD24` (vector copy and reset) run for real (`allow`).

### Module docs (provenance and equivalence decisions)

From `state_machine/control_mask.rs`:

> The control mask stack (`ControlMaskStack`, `core2/1E6B700.c`).
>
> The block at +0x48 of a player: three masks and their count. The lifecycle and others test the
> top mask per part of the update. This step (4c K0-a) ports the test [`ControlMaskStack::allows`]
> (`func_80091E80`); the reset, push and pop belong to later steps.
>
> Equivalence decisions:
>
> * With an empty stack the original reads the byte before the block; the port panics (R-4.11).
> * The original takes a word and a mask beyond the byte never matches; the port takes a
> [`ControlMask`] (O5), whose bits are those of the byte.

From `state_machine/control_locks.rs`:

> The control locks (`ControlLocks`, `core2/1E76500.c`).
>
> The block at +0xF0 of a player: a stack of up to eight requests from the world, each a kind and
> an optional target. This step (4c K0-a) ports [`ControlLocks::top`] (`func_8009CC68`),
> [`ControlLocks::target`] (`func_8009CC18`), [`ControlLocks::push`] (`func_8009CCFC`) and
> [`ControlLocks::set_target`] (`func_8009CD70`); the reset, the pop, the announcement and the
> update belong to later steps.
>
> Equivalence decisions:
>
> * A popped request keeps its bytes and a push overwrites them field by field (O3), so the
> requests are a fixed array.
> * The original tests no room: a push at eight, or a read of the top request of an empty
> stack, reaches beside the block; the port panics (R-4.11, Q-4c3-12).
> * The target is set for `None` too: `has_target` is true and the point is zero.

## C lookups

`core2/1E6B700.c`, `core2/1E76500.c`.

## Glitch candidates and narrowed domains

Count domains differ per function (a lock stack of 8; the ports panic beyond the block by design, with a unique message), so each domain has its own specification file: `control_locks.toml` (count 1..8), `control_locks_push.toml` (0..7), `control_locks_top.toml` (0..8). The NULL point of `set_target` is its own file (`control_locks_null.toml`; a pointer input is NULL or not, not both).

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_control -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1a

One function: `Player::pop_control_lock` (`func_8009CCA4`, `state_machine/control_locks.rs`). Specification `control_locks_pop.toml` (callees = "tu": `func_8009BDAC`, `bastatetimer_set` and `func_8009BD38` run for real); adapter `actors_player_control.rs` extended (`pop`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_8009CCA4` | `Player::pop_control_lock` | 400 | 0 | 0 |

### Deviations from the plan

None. The invulnerability time is the constant 1.2 (the original's literal `0x3F99999A`).

### C lookups

`func_8009CCA4` (and its caller `func_800F457C`).

### Glitch candidates and narrowed domains

None: the count is drawn 0 to 8.

### Declarations added or missing

None.
