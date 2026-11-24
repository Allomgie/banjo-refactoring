# Port report: `actors::player` — plan `g2/lifecycle` (wave 4c step K0-a)

Worker w2. Status: **ported 6 of 7; `func_800F44DC` deferred**. Functions of this step: 6.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `baflag_isTrue` | `PlayerFlags::get` | 505 | – | 0 | – |
| `baflag_isFalse` | `PlayerFlags::is_clear` | 505 | – | 0 | – |
| `baflag_set` | `PlayerFlags::set` | 505 | – | 0 | – |
| `baflag_clear` | `PlayerFlags::clear` | 505 | – | 0 | – |
| `func_8009AD78` | `ComponentSwitches::get` | 504 | – | 0 | – |
| `func_8009ADF0` | `ComponentSwitches::set` | 524 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/lifecycle.toml`, `verification/specs/bt_game_core/actors/player/lifecycle_switches.toml`.

## Deviations from the plan

- `func_800F44DC` (`Player::set_active`) is not ported: it needs a whole `Player<W>`, which cannot be built (see the declarations).
- The switches' component index is the closed set `OptionalComponent` (2 to 14): `lifecycle_switches.toml` draws it over [2, 14].

### Module docs (provenance and equivalence decisions)

From `lifecycle/flags.rs`:

> The player flags' block `PlayerFlags` and its functions (`core2/baflag.c`).
>
> The block at +0x80 of a player: one byte per flag, which the setters store as 1 and 0. This
> step (4c K0-a) ports [`PlayerFlags::get`] (`baflag_isTrue`), [`PlayerFlags::is_clear`]
> (`baflag_isFalse`), [`PlayerFlags::set`] (`baflag_set`) and [`PlayerFlags::clear`]
> (`baflag_clear`); the clearing of all flags belongs to a later step.
>
> Equivalence decisions:
>
> * A flag beyond the block's 0x42 bytes panics (Q-4c3-6): the original reads or writes beside
> the block. No caller does it.
> * [`PlayerFlags::get`] hands the byte out as it is (O1), not as a `bool`.

From `lifecycle/switches.rs`:

> The component switches' block `ComponentSwitches` and its functions (`core2/baphysics.c`).
>
> The block at +0xC4 of a player: one byte per optional component, which the player updates
> only while it is on. This step (4c K0-a) ports [`ComponentSwitches::get`] (`func_8009AD78`)
> and [`ComponentSwitches::set`] (`func_8009ADF0`); the clearing belongs to a later step.
>
> Equivalence decisions:
>
> * The component is the [`OptionalComponent`] of the block's slots 2 to 14; the original takes
> any index and the callers pass those.
> * [`ComponentSwitches::set`] stores the low byte of its argument (O1), not a `bool`.

## C lookups

`core2/baflag.c`, `core2/baphysics.c`.

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

**Missing:** a way to construct a `Player<W>` (94 fields, no constructor; 65 of its block types have no `Default`). This blocks `func_800F44DC` here.

## Deferred entries closed

Not closed. `func_800F44DC` waits for a `Player` constructor (a K0-D follow-up); see the final answer.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_lifecycle -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K0-E

`set_active` (`func_800F44DC`) is ported as a free function over `PlayersState + CameraWorld` in `lifecycle.rs`; oracle specification `lifecycle_player.toml` (306 cases, 0 mismatches). `Player::new` and the `Default`s of the blocks are the constructor of the step. See `actors_player_k0e_4c.md`.
