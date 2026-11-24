# Port report: `actors::player` — plan `g1/party_roster` (wave 4c step K0-a)

Worker w2. Status: **blocked, nothing ported** (9 functions of this step: `func_800F53D0`, `func_800F54E4`, `func_800F5898`, `func_800F65D0`, `func_800F6B34`, `func_800F6BE4`, `func_800F80D8`, `func_800F82C0`, `func_800F86C4`).

## Functions: cases, traps, mismatches, fix

None ported: every function is open.

## Deviations from the plan

None: no code written.

## C lookups

Every one is a method of `Players<W>` (`get`, `in_use`, `main`, `slot_count`, `removing_all`, `set_main`, `mark_leaving`, `set_previous`, `is_controlled_in`): the unit needs a `Players` value.

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

**Missing (exact):** A whole `Player<W>` / `Players<W>` cannot be constructed: `Player<W>` has 94 fields and no constructor, 65 of its block types lack `Default`, `FormData` has no `Default`, and `Players<W>` (20 fields) has none. No unit test and no oracle adapter can hold one. INTERFACE's `new_player` ("every block zeroed") is not declared in K0-D.

For this plan: Every one is a method of `Players<W>` (`get`, `in_use`, `main`, `slot_count`, `removing_all`, `set_main`, `mark_leaving`, `set_previous`, `is_controlled_in`): the unit needs a `Players` value. Recommendation: a K0-D follow-up that adds `Default` to the 65 block types and `FormData` (or a `Player::blank(slot)` and `Players::blank()` for tests) plus a runner test world that holds a `Players`; then these functions are small (a lookup and one field).

## Deferred entries closed

None. The functions wait for the constructor.

## Gate and oracle runs

No adapter, no specification, no test for this plan: nothing to run. The step's gate covers the other plans (final answer).

## Wave 4c step K0-E

The nine accessors of `Players<W>` are ported in `actors/player/party/roster.rs` (K0-E), with unit tests and the oracle specification `party_roster.toml` (9 functions, 0 mismatches). The roster's globals are one block of 0x54 bytes from `D_80135490`; `D_801354E0` and `D_801354E2` have no symbols, so the block is drawn whole. Glitch candidates: `get` (slot outside -1 to 7) and `mark_leaving` (outside 0 to 7) panic where the original reads or writes beside the arrays. See `actors_player_k0e_4c.md`.
