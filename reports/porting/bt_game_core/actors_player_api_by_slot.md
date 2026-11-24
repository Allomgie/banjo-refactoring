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
