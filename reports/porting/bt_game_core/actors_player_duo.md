# Port report: `actors::player` — plan `g1/duo` (wave 4c step K0-a)

Worker w2. Status: **ported (6 of 6; the world functions of the plan are other steps')**. Functions of this step: 6.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `baduo_entrypoint_3` | `Duo::meeting_requested` | 500 | – | 0 | – |
| `baduo_entrypoint_4` | `Duo::apart` | 500 | – | 0 | – |
| `baduo_entrypoint_10` | `Duo::set_meeting_requested` | 505 | – | 0 | – |
| `baduo_entrypoint_11` | `Duo::set_apart` | 505 | – | 0 | – |
| `baduo_entrypoint_8` | `Duo::set_meeting_point` | 509 | – | 0 | – |
| `baduo_entrypoint_9` | `Duo::set_meeting_yaw` | 509 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/duo.toml`.

## Deviations from the plan

See the module doc below. `baduo_entrypoint_8` is declared with one parameter and reads the point from the second argument register (K&R, D): the port takes the point explicitly, the specification's second input.

### Module docs (provenance and equivalence decisions)

From `party/duo.rs`:

> The pair's block and the split-off, rejoin and partner functions.
>
> Provenance: `overlays/ba/duo.c`, plan `4c/g1/duo.md` F3 (C3). This step (4c K0-a) ports the
> block's accessors (level 0): [`Duo::meeting_requested`] (`baduo_entrypoint_3`),
> [`Duo::apart`] (`_4`), [`Duo::set_meeting_requested`] (`_10`), [`Duo::set_apart`] (`_11`),
> [`Duo::set_meeting_point`] (`_8`) and [`Duo::set_meeting_yaw`] (`_9`). The functions that
> spawn, change states or move the camera are world functions of other steps.
>
> Equivalence decisions:
> - The two flag setters store the low byte of the `int` they get (O1); the port's argument is
> the byte (`as u8` at the caller's door), the spec draws the `int` whole.
> - `baduo_entrypoint_8` is declared with one parameter and copies the point its caller left in
> the second argument register (K&R, category D): the port takes the point explicitly.

## C lookups

`overlays/ba/duo.c` (overlay `baduo`).

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_duo -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.
