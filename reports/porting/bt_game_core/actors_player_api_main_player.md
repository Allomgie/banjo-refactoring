# Port report: `actors::player` — plan `g1/api_main_player` (wave 4c step K0-a)

Worker w2. Status: **blocked, nothing ported** (4 functions of this step: `func_8008FD48`, `func_8008FE68`, `func_8008FF40`, `func_80090010`).

## Functions: cases, traps, mismatches, fix

None ported: every function is open.

## Deviations from the plan

None: no code written.

## C lookups

Each is the by-slot item with `main_player()`; the by-slot items read the player in the slot (transformation, position, rotation, yaw) through `world.player(slot)`.

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

**Missing (exact):** A whole `Player<W>` / `Players<W>` cannot be constructed: `Player<W>` has 94 fields and no constructor, 65 of its block types lack `Default`, `FormData` has no `Default`, and `Players<W>` (20 fields) has none. No unit test and no oracle adapter can hold one. INTERFACE's `new_player` ("every block zeroed") is not declared in K0-D.

For this plan: Each is the by-slot item with `main_player()`; the by-slot items read the player in the slot (transformation, position, rotation, yaw) through `world.player(slot)`. Recommendation: a K0-D follow-up that adds `Default` to the 65 block types and `FormData` (or a `Player::blank(slot)` and `Players::blank()` for tests) plus a runner test world that holds a `Players`; then these functions are small (a lookup and one field).

## Deferred entries closed

None. The functions wait for the constructor.

## Gate and oracle runs

No adapter, no specification, no test for this plan: nothing to run. The step's gate covers the other plans (final answer).

## Wave 4c step K0-E

The four queries are ported in `actors/player/api/main_player.rs` over `PlayersState`; `main_player_rotation` reads the three angle blocks itself because `Player::rotation` (`func_800F3E84`) is not on main (deviation 1 of the step's report). Oracle specification `api_main_player.toml` (1612 cases, 0 mismatches). See `actors_player_k0e_4c.md`.
