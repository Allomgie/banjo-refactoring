# Port report: `actors::player` — plan `g2/conditions` (wave 4c step K0-a)

Worker w2. Status: **ported (5 of 5)**. Functions of this step: 5.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_8008D0A0` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D14C` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D370` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D8E4` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D964` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D0A0` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D14C` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D370` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D8E4` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D964` | `learned_and_together` | 500 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/conditions.toml`, `verification/specs/bt_game_core/actors/player/conditions_together.toml`.

## Deviations from the plan

- **Plan error, found by the oracle:** the plan put `func_8008D370` under `learned`; the C calls `func_800A3304` too (`learned(8) && pair_together`). All five (`D0A0`, `D14C`, `D370`, `D8E4`, `D964`, abilities 0x00, 0x02, 0x08, 0x10, 0x12) are one function `learned_and_together(world, ability)`; the unused `player` parameter of the originals is dropped.
- `pair_together` is `CommonState`'s function in `lifecycle/common.rs` (see `actors_player_common.md`).
- No crate unit tests: a world for `ProgressWorld + PartyWorld` needs about 60 methods, and the stub macros are private to `actors::framework` (module doc).

### Module docs (provenance and equivalence decisions)

From `input/conditions.rs`:

> The conditions that read the input (`PlayerInputWorld` queries; `core2/1E66990.c`).
>
> About half of the player's predicates say whether a move may start: an ability learned, and
> for most of the moves the pair together. This step (4c K0-a) ports [`learned_and_together`]
> (`func_8008D0A0`, `func_8008D14C`, `func_8008D370` and `func_8008D8E4`, `func_8008D964`),
> each original with its own ability. The ability alone (`func_8008D544`) and the other
> conditions belong to later steps.
>
> Equivalence decisions:
>
> * The plan merges `func_8008D370` into `learned`, the ability alone. The decompilation asks
> whether the pair is together there too (`func_800C6E38(8) && func_800A3304(..)`; found by
> the oracle): it is one of the moves of [`learned_and_together`].
> * The original takes the player and passes it through; neither the ability test nor the
> party's mode reads it, so the port takes the world only.
> * The ability is a parameter of the item: each original passes its own literal.
> * No unit test: a world for it implements `ProgressWorld` and `PartyWorld`, about eighty
> methods whose stub macros are private to `actors::framework`; the oracle covers it.

## C lookups

`core2/1E66990.c` for the five bodies.

## Glitch candidates and narrowed domains

None. The party-mode stub returns the byte whole (`value = "random"`) in `conditions.toml` and `random_bool` in `conditions_together.toml` so that the mode 2 occurs.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_conditions -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.
