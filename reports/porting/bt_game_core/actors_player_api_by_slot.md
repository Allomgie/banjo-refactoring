# Port report: `actors::player` — plan `g1/api_by_slot` (wave 4c step K0-a)

Worker w2. Status: **blocked, nothing ported** (1 function of this step: `func_800F5950` (`extent_bounds_of`, plan F5)).

## Functions: cases, traps, mismatches, fix

None ported: every function is open.

## Deviations from the plan

None: no code written.

## C lookups

`func_800F5950` reads the extent through `func_800A3148` of the player in the slot: it needs `world.player(slot)` (a `Player<W>` with its collision block).

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

**Missing (exact):** A whole `Player<W>` / `Players<W>` cannot be constructed: `Player<W>` has 94 fields and no constructor, 65 of its block types lack `Default`, `FormData` has no `Default`, and `Players<W>` (20 fields) has none. No unit test and no oracle adapter can hold one. INTERFACE's `new_player` ("every block zeroed") is not declared in K0-D.

For this plan: `func_800F5950` reads the extent through `func_800A3148` of the player in the slot: it needs `world.player(slot)` (a `Player<W>` with its collision block). Recommendation: a K0-D follow-up that adds `Default` to the 65 block types and `FormData` (or a `Player::blank(slot)` and `Players::blank()` for tests) plus a runner test world that holds a `Players`; then these functions are small (a lookup and one field).

## Deferred entries closed

None. The functions wait for the constructor.

## Gate and oracle runs

No adapter, no specification, no test for this plan: nothing to run. The step's gate covers the other plans (final answer).

## Wave 4c step K0-E

`extent_bounds_of` (`func_800F5950`) is ported in `actors/player/api/queries.rs` over `LifecycleWorld::extent`, oracle specification `api_by_slot.toml` (500 cases, 0 mismatches, `b10` off: DEVIATIONS §5 row). See `actors_player_k0e_4c.md`.

## Wave 4c step K1a

Ten functions of `core2/1ECE0B0.c`, in `actors/player/api/{queries,state,actions}.rs` (free functions bound by `PlayersState`, level 3 of INTERFACE §5.1). Specifications: `api_by_slot.toml` (the two that meet empty slots) and the new `api_by_slot_blocks.toml` (roster of eight players in use; `overlays = ["bacough"]` for `func_800F6604`). Adapter `actors_player_api_by_slot.rs` (extended), test `actors_player_api_by_slot.rs`.

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800F543C` | `queries::transformation_mask_of` | 504 | 0 | 0 |
| `func_800F5FA8` | `actions::take_talk_button` | 504 | 0 | 0 |
| `func_800F6438` | `queries::is_present` | 504 | 0 | 0 |
| `func_800F6604` | `state::is_coughing` | 504 | 0 | 0 |
| `func_800F6640` | `queries::is_drawn` | 504 | 0 | 0 |
| `func_800F690C` | `state::has_flag_17` | 504 | 0 | 0 |
| `func_800F6C1C` | `state::state_has_interrupt_hook` | 504 | 0 | 0 |
| `func_800F7364` | `queries::clear_model_word_84` | 504 | 0 | 0 |
| `func_800F8004` | `actions::input_frozen` | 504 | 0 | 0 |
| `func_800F8088` | `actions::input_fully_locked` | 504 | 0 | 0 |

Traps: none (no float-to-int conversion). Mismatches found: none; the first run of `func_800F6604` failed in every case because the specification lacked the overlay `bacough` (the original ran into a syscall); fixed by `overlays = ["bacough"]` and `allow = ["bacough:bacough_entrypoint_1"]`.

### Deviations from the plan

- F12 `is_present` (the plan: `bool`): it returns the player's `active` word as an `i32`, as the original does (O1: the specification draws values beyond 0 and 1; a `bool` differs from the original's word for 2 or -1). The `PlayerWorld` method can map it with `!= 0`.
- F16 `has_flag_17` (the plan: `bool`): it returns the flag byte as the original does (the C function has no `return`; the callee's result stays in the register; the flag block's bytes are drawn beyond 0 and 1, O1).
- `func_800F543C` is `transformation_mask_of` (reads the slot's common block); K0-D's `TransformationId::mask` (id to mask) also carries this alias, since it is the same computation.
- `Players::get_mut` (no alias) was added in `party/roster.rs` beside `Players::get` for the two functions that test the slot's pointer.

### C lookups

`func_800F8088`, `func_800F690C`, `func_800F5FA8`, `func_800F6C1C` (plan unclear: the plan names the items, not the exact tests): bodies read; `func_800F8088` is `bakey_getBitfield && bastick_func_8009F1A4` (the plan row had no formula), `func_800F8004` ors the clockwork holds into each side.

### Glitch candidates and narrowed domains

None new. `func_800F5FA8`, `6604`, `6640`, `690C`, `6C1C`, `543C`, `8004`, `8088` read the roster's pointer without a test: the specification gives them a roster of players in use (the callers loop over the slots in use, plan C1); the port panics on an empty slot (`PlayersState::player`).

### Declarations added or missing

`Players::get_mut`. Nothing missing.

## Wave 4c step K1b

Plan `g1/api_by_slot`: 2 functions (`has_transformation_in`, `in_first_person_family`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_800F64A4` | `has_transformation_in` | 520 | 0 | 0 | 0 |
| `func_800F6720` | `in_first_person_family` | 504 | 0 | 0 | 0 |

### Deviations from the plan

None.

### C lookups

None beyond the plan.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

None.
