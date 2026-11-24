# Port report: `actors::player` — plan `g1/party_members` (wave 4c step K0-a)

Worker w2. Status: **ported 14 of 19 with an oracle (`parked` has Rust and unit tests only); 4 world functions open**. Functions of this step: 19.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_800F8B88` | `Party::mode` | 500 | – | 0 | – |
| `func_800F8B64` | `Party::byte` | 500 | – | 0 | – |
| `func_800F8B70` | `Party::byte` | 500 | – | 0 | – |
| `func_800F8B7C` | `Party::byte` | 500 | – | 0 | – |
| `func_800F90F8` | `Party::set_byte` | 505 | – | 0 | – |
| `func_800F9104` | `Party::set_byte` | 505 | – | 0 | – |
| `func_800F9110` | `Party::set_byte` | 505 | – | 0 | – |
| `func_800F9184` | `Party::talk_allowed` | 500 | – | 0 | – |
| `func_800F99E8` | `Party::swap_running` | 500 | – | 0 | – |
| `func_800F99FC` | `Party::swap_at_end` | 500 | – | 0 | – |
| `func_800F8A50` | `Party::left_yaw` | 500 | – | 0 | – |
| `func_800F90EC` | `Party::set_left_yaw` | 509 | – | 0 | – |
| `func_800F89E4` | `Party::left_at` | 512 | – | 0 | – |
| `func_800F9098` | `Party::set_left_at` | 554 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/party_members.toml`.

## Deviations from the plan

- `Party::set_left_at` is the store of `func_800F9098`; its world function `leave_at` (reads the current map) is a later step's. The specification stubs the map (`func_800EA05C`) and the adapter hands it to `set_left_at`.
- `Party::left_at` for a transformation other than Banjo and Kazooie: the original returns an undefined local (D); the port answers with the place of Banjo if he is parked, else Kazooie's (the plan's rule), **without the plan's log line** (a `Party` method has no log channel; the world function would write it). The specification draws only 0xA and 0xB.
- The three bytes' setters store the low byte; the swap's state is drawn over the closed 0..19 (the original stores only the literals of its unit), the section's flag over 0 and 1.
- **Not ported with an oracle:** `func_800F88A0` (`Party::parked`) is written and unit-tested; its oracle needs the members' heap vector (`vector_begin`/`vector_end` over a vector object with 0x3C-byte elements), not set up here. `func_800F8D80` (`restore_camera`), `func_800F911C` (`set_party_mode`), `func_800F9400`, `func_800F9444` (`reveal_screen`, `cover_screen`) are world functions that read and write `Players`; a world that holds `Players` cannot be built (see the declarations).

### Module docs (provenance and equivalence decisions)

From `party.rs`:

> The roster of playable characters, splitting up and swapping.
>
> Wave 4c's step K0-a ports the party block's accessors (plan `4c/g1/party_members.md` F5, F13,
> F14, F22 of `core2/1ED2190.c`): [`Party::mode`], [`Party::byte`], [`Party::set_byte`],
> [`Party::talk_allowed`], [`Party::swap_running`], [`Party::swap_at_end`], [`Party::left_at`],
> [`Party::left_yaw`], [`Party::set_left_yaw`] and [`Party::set_left_at`] (the store of
> `func_800F9098`; its world function `leave_at` reads the current map and is a later step's).
>
> Equivalence decisions:
> - The three bytes' setters store the low byte of their `int` (O1): the callers' door is the
> `u8` argument, the oracle's adapter takes the low byte.
> - `func_800F89E4` returns an undefined local for a transformation other than Banjo and
> Kazooie (category D; no caller passes one but `ba/setup.c`, which ignores the answer): the
> port answers with the place of the member the return-to-map rule picks (Banjo's if he is
> parked, else Kazooie's), so that it stays total.
> - `func_800F9098` stores the map in every case and the point for Banjo and Kazooie only.

## C lookups

`core2/1ED2190.c`.

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

**Missing:** a constructor for `Players<W>` (and `Player<W>`): the roster has 20 fields, among them `FormData` (no `Default`), `AppearanceData`, `EffectsData`, the egg tables; a test world needs all of them. Blocks the four world functions above.

## Deferred entries closed

Not closed. The four world functions and the `parked` oracle wait for a `Players` constructor (K0-D follow-up).

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_party_members -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K0-E

`restore_camera`, `set_party_mode`, `reveal_screen` and `cover_screen` are ported (`party/parked.rs`, `party/swap.rs`) as world functions over `CameraWorld`, `VitalsWorld` and `ScreenEffectWorld`; oracle specification `party_world.toml` (4 functions, 0 mismatches). `Party::parked` (`func_800F88A0`) has its oracle entry `party_parked.toml` with populated vectors (2000 cases, 0 mismatches). D-4b-5: `CameraWorld::player_camera` and `queue_camera_placement` declared. See `actors_player_k0e_4c.md`.
