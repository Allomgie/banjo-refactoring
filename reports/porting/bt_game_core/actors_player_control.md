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

## Wave 4c rest

Ports the rest of `g3/control`: 13 functions, 892 bytes, in `state_machine/control_mask.rs`, `death_trigger.rs` and `control_locks.rs` (`core2/1E6B700.c`, `core2/1E76500.c`). Dropped by the plan (D-20): `func_80091E10`, `_E18`, `_EA0`, `func_8009CC10`.

### Functions (13 of 13 oracle-green, 0 mismatches)

New specifications (generated by `scripts/mkspec_control.py`): `control_mask_rest.toml`, `death_trigger.toml`, `control_locks_rest.toml`. Adapter `actors_player_control.rs` extended (`SPECS`, `DeathWorldCase`, `LocksWorld`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80091E20` | `ControlMaskStack::reset` | 600 | 0 | 0 |
| `func_80091E48` | `ControlMaskStack::push` | 607 | 0 | 0 |
| `func_80091E6C` | `ControlMaskStack::pop` | 600 | 0 | 0 |
| `func_80091EA8` | `release_death_trigger` | 600 | 0 | 0 |
| `func_80091EC8` | `reset_death_trigger` | 600 | 0 | 0 |
| `func_80091EF0` | `signal_death` | 600 | 0 | 0 |
| `func_80091F30` | `update_death_trigger` | 600 | 0 | 0 |
| `func_80091F74` | `set_death_trigger` | 604 | 0 | 0 |
| `func_80091FE4` | `no_cutscene` | 600 | 0 | 0 |
| `func_8009CC90` | `ControlLocks::reset` | 600 | 0 | 0 |
| `func_8009CDE0` | `announce_control_lock` | 606 x 3 (replies 2, 1, 3) | 0 | 0 |
| `func_8009CEE8` | `ControlLocks::announce_again` | 600 | 0 | 0 |
| `func_8009CF04` | `update_control_locks` | 600 x 2 (replies 2, 1) | 0 | 0 |

The party's byte (`D_801354FC`) is a state word read and written by `func_800F8B70`/`func_800F9104` for real; `func_800DB9B0`, `func_80101238` and `func_800A05DC` are stubs; the interrupt of the announcement is the stub `func_8009E7C8` reached through the state table's hook (its answer fixed per entry).

### Deviations from the plan

- **DeathBounds (C9, F8 to F13).** The plan's bound is `PlayersState + ActorWorld + CutsceneWorld + TransitWorld`. Those traps are wide (`CutsceneWorld`, `TransitWorld` about 20 and 30 methods, `ActorWorld` needs a framework with actors for a broadcast answer). `DeathBounds` is `PlayersState + DeathWorld`, a narrow trait with the three calls of the original (`cutscene_in_progress`, `broadcast_player_died`, `return_after_death`) and a blanket impl for every `ActorWorld + CutsceneWorld + TransitWorld` (coordinator note 12). The blanket impl's bodies (`messages::broadcast` with `PLAYER_DIED` and the slot) are not run by the oracle (assumption \[A\]); a unit test checks the message code 0x96.
- **`PLAYER_DIED`** is a private constant in `death_trigger.rs` (the plan puts the constant in 4a's `Message` block: not touched, not our file).
- **`SendBounds`** is `PlayersState + StateTableWorld` (a one-method trait) and `announce_control_lock` calls the existing generic `send_interrupt`; the four interrupt codes (0x1E, 0x1C, 0x1D, 0x25) are private constants in `control_locks.rs` (the plan names them as `InterruptId` constants of the root, `answers.md` §8).
- **`set_death_trigger`, `no_cutscene`, `announce_control_lock` are `pub`** (the plan: private) so that the oracle calls each original on its own.
- No other deviation; names, signatures and the cut are the plan's.

### C lookups

One: `func_80091F74` and `func_80091FE4` (core2/1E6B700.c, kind: plan unclear on the flow for `state == 3` with the party's byte set): the byte is not stored then, as the plan says; also the decompilation's `func_80091EC8` stores 0 before `func_80091F74(…, 1)` (dead store, kept). `func_8009CDE0` for the interrupt codes of the four kinds. Nothing differed from the plan.

### Glitch candidates and narrowed domains

Two rows for DEVIATIONS §1 (fragment `deviations.md`), both Q-4c3-12: a fourth control mask ("control mask 3 is beyond the three of the block") and a ninth control lock (existing panic "control lock 8 is beyond the eight of the block"). The kind in force of a stack with a count beyond eight panics ("control lock count N is beyond the eight"). The death byte is closed to 0 to 3 (Q-4c3-6); the specification draws it so. The pop of an empty mask stack wraps to 255 as the original does.

### Declarations added or missing

New traits: `DeathWorld`, `DeathBounds` (`death_trigger.rs`), `SendBounds` (`control_locks.rs`). No type of `types.toml`. TU entries `core2/1E6B700.c` and `core2/1E76500.c` to `ported` (mapping.toml); decomp notes on two functions declared `int` without a return and the dead store of the reset (decomp_notes.md). No `lib_rs.txt` line.

### Deferred entries closed

None.

### Helpers

None.

### Unit tests

12 new (the mask's reset/push/pop and the push panic; the locks' reset, `announce_again`, the kind in force and its panic; the death trigger's message code and states).

### Gate and oracle runs

Final gate `gate_full.sh 2 --no-stamp`: GREEN in 384 s on 24 cores (fmt, clippy, tests, doc, check_mapping tree/coverage/deferred, lint_port, spec_skeleton, types_classify, gen_tu_map, runner clippy, runner suite 517 of 517). Oracle test runs for this unit: 2 (the first build took 11 minutes behind other jobs; all 13 functions were green on the first run).

### Mutation

Round 1 (`w2-0001`, 52 mutants, `scripts/mutants.toml` from `scripts/gen_mutants.py`): 47 caught, 2 caught-unit, 2 expected-equivalent, 1 build-error. m007 (pop direction) was a build-error: the build ran over 600 s under load; it is re-run. caught-unit: m029 (the message code of the death broadcast: the oracle's world answers through the stub, so the blanket impl's constant is checked by the unit test `the_message_of_a_death_is_0x96`, assumption \[A\]) and m038 (the kind in force without scanning the top request: equivalent, a LOCKED top request is the result anyway; only the panic beyond the room differs, a unit test). Equivalent: m021 (the reset's dead first store), m030 (the broadcast's slot argument, not run by the oracle: \[A\]). Round 2: `--only m007,m021,m029,m030,m038` on the final tree; its result is in the report message.
