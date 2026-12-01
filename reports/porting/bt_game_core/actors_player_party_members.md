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

## Wave 4c step K1a

Seven functions of `core2/1ED2190.c`: `func_800F8A5C`, `8DA8`, `8E78`, `9070` and `929C` as methods of `Party` in `party/parked.rs`, `func_800F9354` and `93C4` as free functions of `party/swap.rs`. Specifications: `party_parked.toml` (the four accessors of the vector, extended; the custom test `tests/actors_player_party_parked.rs` builds the vector as before), `party_members.toml` (`func_800F929C`) and the new `party_members_main.toml` (the main player's readers; a roster of eight players in use and the main slot). Adapters `actors_player_party_parked.rs` (the whole 0x3C-byte element is read into a `ParkedMember` and written back for `8E78` and `9070`), `actors_player_party_members.rs` (extended).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800F8A5C` | `Party::parked_map` | 2000 | 0 | 0 |
| `func_800F8DA8` | `Party::member_is_parked` | 2000 | 0 | 0 |
| `func_800F8E78` | `Party::unpark` | 2000 | 0 | 0 |
| `func_800F9070` | `Party::set_controlled` | 2000 | 0 | 0 |
| `func_800F929C` | `Party::follower_transformation` | 500 | 0 | 0 |
| `func_800F9354` | `swap::main_and_other` | 502 | 0 | 0 |
| `func_800F93C4` | `swap::main_and_transformation` | 501 | 0 | 0 |

Mismatches found: one specification error: `func_800F5410` (the transformation of a slot) calls `func_800A3274`, which the specification of the main player's readers had not allowed (first run: 100 % mismatches); fixed in `allow`.

### Deviations from the plan

- `func_800F8DA8`'s alias moved from `Party::parked` (K0-E) to the new `Party::member_is_parked` (plan F1 lists both items; `parked` keeps `func_800F88A0`).
- `func_800F929C` is `Party::follower_transformation` with only its own alias: `func_800F89BC`, the duplicate the plan merges into it, is a level-0 function that no K0 step ported (it is not in this unit); the step that ports it adds its alias to the item.
- `main_and_other` and `main_and_transformation` are `pub`, not private (plan F19): the adapter is a separate crate (as K0-E did for the screen functions).
- The plan names `Party::unpark(who)` as taking the vector's search through `Party::parked`; the port searches the `Vec` once (`position`, then `remove`).

### C lookups

`func_800F8A5C`, `func_800F9070` (plan unclear on the register argument): the C declares no parameter and calls `func_800F88A0()` with the caller's `a0`; the port takes the id as a parameter, the specification passes it in `a0`.

### Glitch candidates and narrowed domains

`parked_map` ("parked_map: no parked member of that transformation") and `set_controlled` ("set_controlled: no parked member of that transformation"): the original reads and stores through NULL. DEVIATIONS rows in `integration/deviations.md`. The oracle test draws an id some element holds for these two (the cases with no member are the panic cases, not walked).

### Declarations added or missing

None added (`PartyMode` split-up is a private constant of `party/parked.rs`).

## Wave 4c step K1b

Plan `g1/party_members`: 11 functions (`record_member`, `park_member`, `unpark_player`, `place_beside`, `rest_form_of`, `respawn_parked_members`, `main_pair`, `enter_swap_state`, `start_swap`, `poll_swap`, `update_party`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_800F8EBC` | `unpark_player` | 2000 | 0 | 0 | 0 |
| `func_800F9240` | `place_beside` | 524 | 0 | 0 | 0 |
| `func_800F92CC` | `main_pair` | 501 | 0 | 0 | 0 |
| `func_800F8B94` | `respawn_parked_members` | 2000 | 0 | 0 | 0 |
| `func_800F8B94` | `respawn_parked_members` | 2000 | 0 | 0 | 0 |
| `func_800F9214` | `rest_form_of` | 504 | 0 | 0 | 0 |
| `func_800F8914` | `record_member` | 2000 | 0 | 0 | 0 |
| `func_800F8EE4` | `park_member` | 2000 | 0 | 0 | 0 |
| `func_800F9488` | `enter_swap_state` | 2000 | 0 | 0 | 0 |
| `func_800F9A6C` | `start_swap` | 2000 | 0 | 0 | 0 |
| `func_800F9C6C` | `poll_swap` | 2000 | 0 | 0 | 0 |
| `func_800F9198` | `update_party` | 2000 | 0 | 0 | 0 |

### Deviations from the plan

`NEAR` = 48400.0 (the squared distance). The hand-back bytes are read `lbu` (the assembly zero-extends). The swap services (`PartyWorld`, `PlayerWorld`, `StateMachineWorld`, `ScreenEffectWorld`, `TransitWorld`, `CutsceneWorld`, `VitalsWorld`, `UiWorld`) are the existing traits; `set_control_lock`, `set_push_switches`, `park` and `unpark` are direct calls.

### C lookups

`8914`, `8B94`, `8EE4`, `9198`, `9214`, `9240`, `92CC`, `9488`, `9A6C`, `9C6C` read in full; the assembly of `9488` for the `lbu`.

### Glitch candidates and narrowed domains

Panics: `record_member`/`park_member: the party holds no vector of members`, `restore_camera`, `main_pair: the main player is neither Banjo nor Kazooie`. The swap spec keeps the vector at the ids 0xA, 0xB, 1 (otherwise `set_controlled`/`parked_map` read through NULL), the roster at Banjo, Kazooie in slots 0 and 1, and the main in 0..3. The vector is compared only up to the original's end pointer (`erase` leaves a stale tail); a pushed element's padding is unspecified.

### Declarations added or missing

`MemberCameraWorld::player_camera_pose` (`_plcamera_entrypoint_14`, in `parked.rs`); `member_at` and `store_member` are `pub`.

## Wave 4c rest

Plan `g1/party_members`, rest of `core2/1ED2190.c` (worker w3): 19 functions. `func_800F91EC` is dropped (plan C17); with it, every function of the TU is on main or dropped, so the TU is `ported`.

### Functions: cases, traps, mismatches

Generic test `actors_player_party_members_rest` (specs `party_rest_block.toml`, `party_rest_block_focus.toml`: 500 cases each, 0 traps, 0 undefined) and bespoke test `actors_player_party_rest` (specs `party_rest_vector.toml`, `party_rest_swap.toml`: 2000 cases each, the vector built by the test).

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_800F89BC` | `Party::follower_transformation` (alias of `func_800F929C`) | 500 | 0 | 0 | 0 |
| `func_800F9178` | `Party::section_started` | 500 | 0 | 0 | 0 |
| `func_800F9A24` | `Party::reset_swap` | 500 | 0 | 0 | 0 |
| `func_800F9A44` | `Party::restart_swap` | 500 | 0 | 0 | 0 |
| `func_800F9ADC` | `Party::end_clockwork_kazooie` | 500 | 0 | 0 | 0 |
| `func_800F9C38` | `Party::request_rejoin` | 500 + 500 (focus) | 0 | 0 | 0 |
| `func_800F9BA4` | `leave_clockwork_kazooie_cutscene` | 500 | 0 | 0 | 0 |
| `func_800F9BC4` | `request_regroup` | 500 + 500 (focus) | 0 | 0 | 0 |
| `func_800F8A80` | `Party::parked_entrance` | 2000 | 0 | 0 | 0 |
| `func_800F8B0C` | `Party::parked_position` | 2000 | 0 | 0 | 0 |
| `func_800F8B38` | `Party::parked_rotation` | 2000 | 0 | 0 | 0 |
| `func_800F8AA4` | `Party::controlled_member` | 2000 | 0 | 0 | 0 |
| `func_800F8F3C` | `Party::place_parked_pair` | 2000 | 0 | 0 | 0 |
| `func_800F8D50` | `restore_member_camera` | 2000 | 0 | 0 | 0 |
| `func_800F8DD8` | `free_party` | 2000 | 0 | 0 | 0 |
| `func_800F8E08` | `init_party` | 2000 | 0 | 0 | 0 |
| `func_800F9AAC` | `hand_back` | 2000 | 0 | 0 | 0 |
| `func_800F9AFC` | `return_from_clockwork_kazooie` | 2000 | 0 | 0 | 0 |
| `func_800F9B54` | `hand_back_from_clockwork_kazooie` | 2000 | 0 | 0 | 0 |

### Deviations from the plan

- The swap entries without actions (states 0, 1, 12, 18, 19: `reset_swap`, `restart_swap`, `end_clockwork_kazooie`, `request_rejoin`, the store of `request_regroup`) only store the state: `func_800F9488` has neither exit nor entry actions for them. They are `Party` methods without a world. The original runs `func_800F9488` for real in the oracle.
- `func_800F9AFC` also calls `func_800F93C4` and uses neither result: the port leaves the call out.
- `func_800F9B54` calls `func_800F82C0` (`Players::mark_leaving`, writes `D_801354B0[slot]`), not the world's `remove_player`; the spec holds the leaving bytes in the roster block (+0x20).
- `func_800F89BC` is the same test as `func_800F929C` (plan merge): alias on `Party::follower_transformation`.
- `func_800F8D50` looks the member up by id and passes its index to `restore_camera`.
- `init_party` zeroes the mode before `set_party_mode(TOGETHER)`, as the original does; `vector_new(0x3C, 2)` is `Vec::with_capacity(2)`, `vector_free` and the NULL store are `None`.

### C lookups

`1ED2190.c`: the bodies of all 19 functions (plan-unclear: none; lookup: `func_800F82C0`'s assembly for the leaving array, `func_800F9AFC`'s unused `func_800F93C4`).

### Glitch candidates and narrowed domains

Unique panics: `parked_entrance: no parked member of that transformation`, `parked_position: ...`, `parked_rotation: ...`, `restore_member_camera: no parked member of that transformation`, `controlled_member: the party holds no vector of members`, `hand_back_from_clockwork_kazooie: no clockwork Kazooie plays`; shared roster panics (`player slot N is outside the roster of eight`) for `return_from_clockwork_kazooie` and `hand_back` with an absent follower or a slot beside the roster. DEVIATIONS rows are in the fragment. Narrowed domains: the vector specs draw an id some member holds for the by-id functions; the swap spec makes one roster slot hold the follower's (`0xB` while split up, else 1) and the clockwork Kazooie's (`0x11`) transformation; slots of hand-backs are 0..7; `place_parked_pair` runs with a NULL vector now and then (the original tests it).

### Declarations added or missing

`swap::RegroupWorld::refresh_map_sections` (`func_800BEAF4`, owner `world::scene`; narrow trait). No deferred entries.

### Helpers

None: the new port_tests module `actors_player_party_members_rest` exposes `SPEC`, `SPECS` and `candidate`; `tests/actors_player_party_rest.rs` is the bespoke vector test.

### Gate and oracle runs

Oracle jobs: 17 (`w3-o0001` to `w3-o0017`; seven of them single-entry or failing investigation runs; the last runs are full, 0 mismatches). Unit tests: 11 new in `party.rs`. Mutation check: 47 mutants (`scripts/mutants.toml`). Round 1 (`w3-0001`): 45 caught, 2 survived (`8DD8-free-vector`, `8E08-init-vector`): the adapter wrote the vector word itself instead of reading the port's `members`, and the pointer word of an object block does not tell NULL from a pointer to offset 0; fixed: the members word is a `type = "ptr"` state word of the specifications, and the adapter writes the vector's token only while the port holds a vector. Round 2 (`w3-0003`): `8DD8-free-vector` caught, `8E08-init-vector` survived: the pointer the original stores from the `vector_new` stub reads back as NULL in the state, so the oracle cannot see it; the adapter now asserts that the port holds an empty vector after `init_party`. Round 3: see the result in the final message. Final gate: `gate_full.sh 3 --no-stamp` after the last edit.

### Stub wiring

`func_800F8128`, `func_800F759C`, `func_800D9240`, `func_800DB9B0`, `func_800BEAF4`, `func_800CF840`, `_plcamera_entrypoint_12`, `vector_new` (object `ParkedVector*`), `vector_free`.
