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

## Wave 4c step K1a

Four functions: `func_800F6140` (`spawn_player`), `func_800F759C` (`remove_player`) and `func_800F8128` (`set_main_player`) of `core2/1ECE0B0.c` in `party/roster.rs`, and `plsu_entrypoint_1` (`Players::slot_of`, overlay `plsu`). Specifications: the new `party_roster_world.toml` (the three world functions; `func_800F6140` has two entries, the view's answer random 0 or 1 and -1) and `party_roster_plsu.toml`; adapter `actors_player_party_roster.rs` (extended: a test world `RosterCase` whose camera, lifecycle and actor-message services are the specification's stubs) and the generated stub macros `actors_player_k1a_worlds.rs` (helper module, no registry entry; `scripts/gen_worlds.py` of the worker makes it: the unreachable methods of a service trait but the ones an adapter implements).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800F6140` (two entries) | `spawn_player` | 505 + 505 | 0 | 0 |
| `func_800F759C` | `remove_player` | 504 | 0 | 0 |
| `func_800F8128` | `set_main_player` | 504 | 0 | 0 |
| `plsu_entrypoint_1` | `Players::slot_of` | 506 | 0 | 0 |

Mismatches found while writing the adapter: the history's pad setter (`bakey_setControllerIndex`) runs `func_800BD268` too, which the specification had to allow (first run: the original left the allowed code in 452 cases).

### Deviations from the plan

- F9: `func_800F6140`'s two siblings `func_800F61E4` and `func_800F6204` are not in this unit; the item carries only `func_800F6140`'s alias, the step that ports the others adds theirs.
- F9: `spawn_player` takes `PlayersState + CameraWorld + LifecycleWorld` (the plan's bounds without the roster's own); the quadrant the view binds is `Option<usize>` of `controller` (`-1` is `None`, the camera plan's form of the original's -1).
- `Players::get_mut` (no alias, below the roster's accessors) is the mutable twin of `Players::get`.

### C lookups

None beyond the three bodies (the plan names the calls, not their arguments: `func_800A907C(index, controller, -1)`, then `func_800A9768(mapped)`, `func_800A93F8(index)`, `func_800A93E4(index)` with their results dropped, `func_800F43A8(index)`, the leaving byte, `bakey_setControllerIndex(player, mapped)`).

### Glitch candidates and narrowed domains

`spawn_player` with a full roster: a G row (`integration/deviations.md`). `remove_player` and `set_main_player` panic through `PlayerSlot::index` only for a slot outside 0 to 7 (set_main_player takes any slot; `show_slot_view` ignores a negative one); the specification draws -1 to 7 for the latter and 0 to 7 for the former. `plsu_entrypoint_1`'s argument is a byte in the port (`TransformationId`): the specification draws 0 to 255 (the original compares an `int`).

### Declarations added or missing

None.

## Wave 4c step K1b

Plan `g1/party_roster`: 3 functions (`spawn_partner`, alias `func_800F6204` on `spawn_player`, `Players::both_apart`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_800F6204` | `spawn_player` | 505 | 0 | 0 | 0 |
| `func_800F6204` | `spawn_player` | 505 | 0 | 0 | 0 |
| `func_800F6224` | `spawn_partner` | 501 | 0 | 0 | 0 |
| `func_800F6224` | `spawn_partner` | 501 | 0 | 0 | 0 |
| `plsu_entrypoint_2` | `Players::both_apart` | 500 | 0 | 0 | 0 |

### Deviations from the plan

None.

### C lookups

None.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

None.
