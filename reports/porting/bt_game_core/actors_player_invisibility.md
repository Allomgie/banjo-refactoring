# Port report: `actors::player` — plan `g5/invisibility` (wave 4c step K0-c)

Worker w2. Status: **ported (1 of 1)**. Functions of this step: 1.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `bainvisible_entrypoint_2` | `Invisibility::alpha` | 202 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none.

## Deviations from the plan

None. `Invisibility::alpha` takes the part as `i32` as the plan says.

## C lookups

None needed.

## Glitch candidates and narrowed domains

`bainvisible_entrypoint_2`: reads the alpha at `block + part * 0x30 + 0x28` with an `int` index and no test; a part other than 0 and 1 reads beside the block. The port panics with "Invisibility::alpha: the part N is not one of the two parts (0 or 1)" (DEVIATIONS row, unit tests). The oracle draws the part 0 and 1.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (unit tests of the touched modules green), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` on every specification of this step (0 TODO markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings` (clean).
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (one lint, `unnecessary_lazy_evaluations` in the shoes adapter, fixed), `cargo test --release -p port_tests --test <adapter> -- --nocapture`: pass, 0 mismatches in every row above.
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 12 plans of this step (K0-c); their results are in the final answer to the coordinator (mutation round 1: ticket w2-0001, 90 mutants, 90 caught by the oracle, `mut/w2-0001/result.md`).
- No rustc ICE occurred.

## Wave 4c step K1a

One function: `sort_by_distance` (`bainvisible_entrypoint_9`, `appearance/invisibility.rs`): a stable insertion sort of the slots by the XZ distance to a point, farthest first. Specification (new): `invisibility_sort.toml`; adapter `actors_player_invisibility.rs` extended (`sort`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `bainvisible_entrypoint_9` | `sort_by_distance` | 655 | 0 | 0 |

### Deviations from the plan

None. The signature is the plan's (`&W`, `&mut [PlayerSlot]`, `&Vec3`); `func_8009BC08` is `Physics::work_position`, `func_800EFC7C` is `distance_squared_xz`.

### C lookups

The body.

### Glitch candidates and narrowed domains

A list of more than eight slots writes beside the original's eight distances: the port panics ("sort_by_distance: more than eight players"); the specification draws a count of 0 to 8. Fixture positions are drawn from few values so that equal distances occur.

### Declarations added or missing

None.
