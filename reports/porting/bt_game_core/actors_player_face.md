# Port report: `actors::player` — plan `g5/face` (wave 4c step K0-c)

Worker w2. Status: **ported (5 of 6)**. Functions of this step: 6.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_80095124` | `EyeBlink::close_to_idle` | 440 | – | 0 | – |
| `func_8009518C` | `EyeBlink::open` | 440 | – | 0 | – |
| `func_800A0D14` | `Appearance::set_expression_after` | 466 | – | 0 | – |
| `func_800A0D68` | `Appearance::set_banjo_alone` | 408 | – | 0 | – |
| `func_800A0DB8` | `Appearance::set_feet` | 408 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none.

### Deferred

| Original | Planned Rust item | Waits for |
|---|---|---|
| `func_800A0714` | `apply_part_selectors(world, player, model_id)` | a whole `Player<W>` (K0-E) |

Each row has an entry in `integration/deferred.toml` (`waits_for_step`).

## Deviations from the plan

- The functions sit in two translation units (`core2/1E6E870.c` and `core2/1E79FD0.c`) and a specification has one `tu`, so there are two specifications: `face.toml` (the eyelids) and `face_appearance.toml` (the appearance setters).
- `EyeBlink::close_to_idle` and `open` take the channel as `i32` and panic beyond 0 to 3 (see glitch candidates); the plan leaves the channel's type open.

## C lookups

None needed.

## Glitch candidates and narrowed domains

`func_80095124`, `func_8009518C`: the channel indexes the four eyelid channels of 8 bytes with no test; a channel beyond 0 to 3 (also a negative one) writes beside the block. The port panics with "EyeBlink::close_to_idle: the channel N is not one of the four channels (0 to 3)" and the same for `open` (DEVIATIONS row in `integration/deviations.md`, unit tests). The oracle draws the channel 0 to 3.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (unit tests of the touched modules green), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` on every specification of this step (0 TODO markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings` (clean).
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (one lint, `unnecessary_lazy_evaluations` in the shoes adapter, fixed), `cargo test --release -p port_tests --test <adapter> -- --nocapture`: pass, 0 mismatches in every row above.
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 12 plans of this step (K0-c); their results are in the final answer to the coordinator (mutation round 1: ticket w2-0001, 90 mutants, 90 caught by the oracle, `mut/w2-0001/result.md`).
- No rustc ICE occurred.

## Wave 4c step K0-G

`func_800A0714` is ported as `face::apply_part_selectors` (625 cases, 0 traps, 0 mismatches, `face_parts.toml`; `allow` names `func_800F1214`). The tables `D_80119250` and `D_80119254` are `AppearanceData::pane_parts` (`PaneParts`, a declaration added by this step). Glitch candidate: a pane beyond the four (the port panics, "apply_part_selectors: the pane N is beside the table"); pane domain 0 to 3. Details: `actors_player_k0g_4c.md`.

## Wave 4c step K1a

Four functions of `appearance/face.rs`: `EyeBlink::close_eyes`, `EyeBlink::open_eyes`, `Appearance::set_expression` and `apply_appearance`. Specifications: entries added to `face.toml`, `face_appearance.toml` and `face_parts.toml` (its `PlayerState` layout gained the model block at +0x50 and a new `ModelBlock`); adapter `actors_player_face.rs` extended.

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_8009514C` | `EyeBlink::close_eyes` | 400 | 0 | 0 |
| `func_800951B4` | `EyeBlink::open_eyes` | 400 | 0 | 0 |
| `func_800A0CF4` | `Appearance::set_expression` | 406 | 0 | 0 |
| `func_800A06E8` | `apply_appearance` | 600 | 0 | 0 |

### Deviations from the plan

None. The callees (`func_80095124`, `func_8009518C`, `func_800A0D14`, `func_800A0714`, `func_80092B80`) run for real in the oracle.

### C lookups

The four bodies.

### Glitch candidates and narrowed domains

`apply_appearance` panics as `apply_part_selectors` (pane beside the table); the specification draws only the models the function knows plus a few others.

### Declarations added or missing

None.
