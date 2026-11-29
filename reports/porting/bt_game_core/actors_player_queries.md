# Port report: `actors::player` — plan `g2/queries` (wave 4c step K0-a)

Worker w2. Status: **blocked, nothing ported** (1 function of this step: `func_800F4244` (`Player::active`)).

## Functions: cases, traps, mismatches, fix

None ported: every function is open.

## Deviations from the plan

None: no code written.

## C lookups

A method of `Player<W>`.

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

**Missing (exact):** A whole `Player<W>` / `Players<W>` cannot be constructed: `Player<W>` has 94 fields and no constructor, 65 of its block types lack `Default`, `FormData` has no `Default`, and `Players<W>` (20 fields) has none. No unit test and no oracle adapter can hold one. INTERFACE's `new_player` ("every block zeroed") is not declared in K0-D.

For this plan: A method of `Player<W>`. Recommendation: a K0-D follow-up that adds `Default` to the 65 block types and `FormData` (or a `Player::blank(slot)` and `Players::blank()` for tests) plus a runner test world that holds a `Players`; then these functions are small (a lookup and one field).

## Deferred entries closed

None. The functions wait for the constructor.

## Gate and oracle runs

No adapter, no specification, no test for this plan: nothing to run. The step's gate covers the other plans (final answer).

## Wave 4c step K0-E

`Player::active` (`func_800F4244`) is ported in `lifecycle/queries.rs`; oracle specification `lifecycle_player.toml` (300 cases, 0 mismatches). See `actors_player_k0e_4c.md`.

## Wave 4c step K1a

Three functions of `core2/1ECD170.c` in `lifecycle/queries.rs`: `Player::position` (`func_800F3BB0`), `Player::rotation` (`func_800F3E84`) and `Player::next_position` (`func_800F4200`). Specification: the new `lifecycle_queries.toml` (the getters run for real); adapter `actors_player_lifecycle_player.rs` (extended: `queries_call`; the result goes into the caller's vector, the original's out pointer).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800F3BB0` | `Player::position` | 500 | 0 | 0 |
| `func_800F3E84` | `Player::rotation` | 500 | 0 | 0 |
| `func_800F4200` | `Player::next_position` | 500 | 0 | 0 |

### Deviations from the plan

- F5: `Player::position` carries the alias `func_800F3BB0` only (`func_8009C128` is `Position::get`, `func_800F5A00` is not in this unit).
- F10: `func_800F4200` is category D (an `int` without `return`, no caller reads it); the port returns the vector and the specification compares the out vector only.

### C lookups

None beyond the three bodies.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

None.

## Wave 4c step K1b

Plan `g2/queries`: 2 functions (`movement_class`, `medium_class`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_800F3ED0` | `movement_class` | 1500 | 0 | 0 | 0 |
| `func_800F40EC` | `medium_class` | 1500 | 0 | 0 | 0 |

### Deviations from the plan

The class is read once per branch (a pure getter) where the original reads it up to five times. Private constants `WEARS_SHOES` 0x80, `AIRBORNE` 0x40000, `MOVE_TIMER` 3, `FROM_LIST_{2,3,8}`.

### C lookups

Both read in full.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

Services used: `PlayerWorld::attack_on(player, None)`, `PlayerStatesWorld::jump_is_airborne`.

### After the review (coordinator's addendum)

A new specification `lifecycle_classes_depth.toml` (`medium_class` only, the submarine in the water at depths 45 to 80 with the specials 49.999, 50, 50.001 and 75.5; 1,000 cases, 0 mismatches; `SPEC_DEPTH` of the lifecycle_player adapter) catches the mutant of the depth bound (func_800F40EC-2, 46 mismatches under it). The mutant of the egg's first `set_collidable(true)` (suegg_entrypoint_9-2) is not observable in the oracle: the flag is cleared again in the same function and the sweep between is a stub that logs only pointers.
