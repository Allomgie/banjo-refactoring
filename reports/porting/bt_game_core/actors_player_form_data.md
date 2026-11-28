# Port report: `actors::player` — plan `g3/form_data` (wave 4c step K0-a)

Worker w2. Status: **ported (1 of 1)**. Functions of this step: 1.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `badata_entrypoint_16` | `death_track` | 50 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/form_data.toml`.

## Deviations from the plan

`badata_entrypoint_16` answers the constant 11 (the death track); the port is a `const fn`.

### Module docs (provenance and equivalence decisions)

From `state_machine/form_data.rs`:

> The per-transformation tables (`FormData`, `ba/data`, `overlays/ba/data.c`) and the form
> profiles.
>
> This step (4c K0-a) ports [`death_track`] (`badata_entrypoint_16`), the music track of a
> player's death: a literal of the code. The look-ups of the tables belong to later steps.

## C lookups

`overlays/ba/data.c` (overlay `badata`).

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_form_data -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1a

One function: `badata_entrypoint_33` (`overlays/ba/data.c`), `riding_state<W: PlayersState>(world: &W) -> PlayerStateId` in `state_machine/form_data.rs` (level 3: it reads the hand-over of the roster, not a player). Specification: the new `form_data_riding.toml` (the ride word `D_8012707C`; `func_8009EA64` runs for real); adapter `actors_player_form_data.rs` (extended).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `badata_entrypoint_33` | `riding_state` | 500 | 0 | 0 |

### Deviations from the plan

None (F21 as planned; the match gives the third ride for 0x305, Chuffy's for 0x171, the fourth for 0x2A2 and the ride for 0x38A and every other actor).

### C lookups

The body (a `switch` over four actors, `func_8009EA64`).

### Glitch candidates and narrowed domains

None; the ride word is drawn whole (a halfword) with the four ids among the specials.

### Declarations added or missing

None.
