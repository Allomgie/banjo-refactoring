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

## Wave 4c rest

Plan `g1/party_roster` (worker w3, on main 544c91f): the rest, 18 functions (2444 bytes) in layer L7: 16 of `core2/1ECE0B0.c` (`func_800F47C0`, `func_800F482C`, `func_800F4FC4`, `func_800F5008`, `func_800F50D0`, `func_800F5184`, `func_800F51A8`, `func_800F51CC`, `func_800F5310`, `func_800F61E4`, `func_800F6308`, `func_800F732C`, `func_800F73C4`, `func_800F84FC`, `func_800F8830`, `func_800F8850`) and `plsu_entrypoint_0` and `plsu_entrypoint_3` of `overlays/pl/su.c` (the main-side stubs `_plsu_entrypoint_0` and `_3` carry the alias only). `func_800F86D8` is dropped (D-20).

Rust: `party::roster` (`for_each_active`, `remove_all_players`, `recall_clockwork_kazooie`, `spawn_player_in`, `init_players`, `update_players`, `interrupt_all_players`, `Players::count`, `Players::nearest_to`, `Players::slot_standing_on`, the alias `func_800F61E4` on `spawn_player`) and the new `party::draw` (`draw_players`, `draw_players_last`, `prepare_player_models`, `finish_player_models`, `draw_player_overlays`, the narrow trait `RosterDrawWorld`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `plsu_entrypoint_0` | `Players::nearest_to` | 500 | 0 | 0 | 0 |
| `plsu_entrypoint_3` | `Players::slot_standing_on` | 503 | 0 | 0 | 0 |
| `func_800F5310` | `Players::count` | 500 | 0 | 0 | 0 |
| `func_800F47C0` | `for_each_active` | 504 | 0 | 0 | 0 |
| `func_800F5184` | `prepare_player_models` | 500 | 0 | 0 | 0 |
| `func_800F51A8` | `finish_player_models` | 500 | 0 | 0 | 0 |
| `func_800F51CC` | `draw_player_overlays` | 500 | 0 | 0 | 0 |
| `func_800F8850` (with `func_800F8830`) | `interrupt_all_players` | 500 | 0 | 0 | 0 |
| `func_800F732C` (with `func_800F482C`) | `remove_all_players` | 500 | 0 | 0 | 0 |
| `func_800F5008` (4 entries) | `draw_players` | 504 each | 0 | 0 | 0 |
| `func_800F50D0` (2 entries) | `draw_players_last` | 504 each | 0 | 0 | 0 |
| `func_800F4FC4` | `recall_clockwork_kazooie` | 500 | 0 | 0 | 0 |
| `func_800F6308` (2 entries) | `spawn_player_in` | 520 each | 0 | 0 | 0 |
| `func_800F61E4` (2 entries, `party_roster_world.toml`) | `spawn_player` | 500 each | 0 | 0 | 0 |
| `func_800F73C4` (2 entries) | `init_players` | 2004 each | 0 | 0 | 0 |
| `func_800F73C4` (`party_roster_init_split.toml`, focus: split-up party) | `init_players` | 2003 | 0 | 0 | 0 |
| `func_800F84FC` | `update_players` | 2000 | 0 | 0 | 0 |

### Deviations from the plan

- `func_800F73C4` (`init_players`): the plan has it clear the drawn-last count. The assembly (looked up after the oracle's first mismatch at +0x48) stores zero to the bytes +0x49 ("the update runs") and +0x4A ("every player is being removed") and to the eight slots and leaving flags, and leaves +0x48. The port does the same (`reset_roster`; unit test `the_start_of_a_map_empties_the_roster_but_not_the_drawn_last_list`).
- The parked members' vector of `func_800F8B94` is a real empty vector in the specification (`MembersGlobal` and `ParkedVector`, begin and end NULL, `vector_begin` and `vector_end` allowed), so the original's two vector calls need no stubs; the port's members are `Some(vec![])`.
- `func_800F47C0` takes a function: the specification draws one of four visitors (`fn` input); the adapter maps the token to the port's own visit, which logs the visitor's stub. `func_800F8830` is a stub there, a real function in `func_800F8850`'s entry.
- The model steps of `func_800F5184`, `func_800F51A8` and the draw pass's sort and pane are calls of group 5 and the split screen: the narrow trait `RosterDrawWorld` (four methods: `drawn_pane`, `sort_by_distance`, `reset_model_marks`, `clear_skin_matrices`) instead of a method on a widely implemented trait. The recall reuses `DuoWorld::send_to_actor_id`.
- `init_players` and `update_players` have large bounds (the union of the traits of `update_party`, `respawn_parked_members` and `spawn_player`): the roster's own functions call those directly, the other modules' work goes through the traits.

### C lookups

None of C. Assembly: `func_800F73C4` once (the stores of its first part, see above), after the oracle's first run; the 16 functions of `core2/1ECE0B0.c` were read from C and assembly when the plan was made.

### Glitch candidates and narrowed domains

- `plsu_entrypoint_0` returns an unset local when no player is nearer than the largest float: the port panics (glitch candidate, row in `integration/deviations.md`); the specification keeps slot 0 filled.
- `func_800F50D0`: no pane, a pane without a view or a count above eight panic (glitch candidate, row); the specification draws pane 0 and 3.
- `func_800F6308`: a slot outside 0 to 7 panics through `PlayerSlot::index` (row); a held player is replaced.
- Narrowed: the span out-parameter of `func_800A3148` in the update's specification is drawn from 1 to 100 (not 0 to 100): half of the smallest normal float is a subnormal result in the port that the console's FPU does not keep (`func_800F5950`'s `height * 0.5`; first oracle run: 0 vs 5.9e-39 as the top of the cylinder). Not reachable with a real extent.

### Declarations added or missing

Added: `RosterDrawWorld` (`party::draw`). Missing: none. The concrete `World` implements it by calling the model's owner (group 5) and the split screen.

### Helpers

New `port_tests` modules without `pub const SPEC: `: `actors_player_party_roster_rest` (adapter helper of the seven new specifications, exposes `SPEC_*` and `candidate`) and `actors_player_party_roster_worlds` (generated unreachable stubs of the service traits, by `scripts/gen_worlds.py`, no code of its own). Both have a `pub mod` line in `integration/lib_rs.txt`.

### Gate and oracle runs

Oracle runs: 4 (run 1: 7 entries with mismatches, from the adapter's struct inputs, the fn visitor, the init's blocks, the subnormal domain; run 2: only `func_800F73C4` (the reset above); run 3: 42 entry lines, 0 mismatches; run 4, after the first mutation round showed that the choice of the main player was rarely reached: the focus specification `party_roster_init_split.toml` was added, 43 entry lines, 0 mismatches). Mutation: 70 mutants; round 1: 63 caught, 1 caught by unit tests, 6 survivors; four are equivalent under the oracle (the removal byte and the update byte are read only by stubbed callees, the parked members' vector is empty, the sort is a stub) and carry `expect = "equivalent"`; two (the choice of the main player) were fixed by the focus specification. Gate: green before the mutation round (533 of 533); the final run is reported in the final answer.
