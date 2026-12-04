## Findings: bt_game_core::world::transit::{goto, restart}, wave 4d l8/warps (overlays/gc/goto.c, overlays/su/restart.c; ge/markersDll.c already on main)

Ported: the 20 functions of `overlays/gc/goto.c` into `world/transit/goto.rs` (the 16 the plan lists plus `gcgoto_entrypoint_7/9/10/11`, whose logic was missing and whose names only sat on `EnterTriggerHandler` variants; the coordinator accepted this on 2026-12-04) and the one function of `overlays/su/restart.c` into `world/transit/restart.rs`. `world/transit/entrances.rs` stays the empty shell: `gemarkersDll_entrypoint_1` is already `entrance_marker_id` in `transit.rs`, so the TU `ge/markersDll.c` is set to "ported" without a function in `entrances.rs`.

### What is ported

| Original | Rust | Spec entry |
|---|---|---|
| `func_80800000_gcgoto` | `goto::list_contains` | goto.toml |
| `gcgoto_entrypoint_0` | `goto::remap_lagoon_map` | goto.toml |
| `func_8080011C_gcgoto` | `goto::request_unless_locked` | goto.toml |
| `gcgoto_entrypoint_1`, `_6` | `goto::warp_to` | goto.toml |
| `gcgoto_entrypoint_2` | `goto::warp_with_transition` | goto.toml |
| `func_808001E0_gcgoto` | `goto::warp_near_marker` | goto.toml (with and without a node) |
| `func_808003D0_gcgoto` | `goto::warp_from_packed` | goto.toml |
| `gcgoto_entrypoint_3` | `goto::warp_from` | goto.toml |
| `gcgoto_entrypoint_4` | `goto::warp_with_camera` | goto.toml |
| `gcgoto_entrypoint_5` | `goto::warp_with_camera_at_player_height` | goto.toml |
| `gcgoto_entrypoint_7` | `goto::empty_warp_trigger` | goto.toml |
| `gcgoto_entrypoint_8` | `goto::soft_reset` | goto.toml |
| `gcgoto_entrypoint_9` | `goto::warp_to_code_chamber` | goto.toml |
| `gcgoto_entrypoint_10` | `goto::warp_to_jade_snake_grove` | goto.toml |
| `gcgoto_entrypoint_11` | `goto::warp_from_temple` | goto.toml |
| `gcgoto_entrypoint_12` | `goto::init_warps` (empty) | goto.toml |
| `gcgoto_entrypoint_13`, `_14`, `_15` | `Warps::clear_lock`, `Warps::set_lock`, `Warps::locked` | goto.toml |
| `surestart_entrypoint_0` | `restart::restart_as` | restart.toml |

Every function carries both aliases (`gcgoto_entrypoint_N` and `_gcgoto_entrypoint_N`, `surestart_entrypoint_0` and `_surestart_entrypoint_0`). The four enum variants of `EnterTriggerHandler` keep their aliases; their doc comments link to the functions (`triggers.rs`, nothing else changed there).

### Design decisions

- The original's warp lock (`D_801275C0`, a byte) is `Warps::lock: u8`; the tables of the lagoon exit lists and the warp-marker ids are `GotoTables` (state of the case, not constants); the restart table is `RestartTable` (80 rows of `RestartRow`). No table value is written anywhere in Rust, the specs or the tests.
- Services: `GotoServices: TransitState` (narrow, one method per callee) and `RestartServices: TransitState`; no method on a wide trait.
- The map of a warp is an `i32` inside the functions (the root's `request_warp` takes an `i32`; the lagoon remap compares the whole word, see the equivalence notes in the module doc).
- `warp_near_marker` takes the search position as `Option<Vec3>`: the original's two callers (with and without a node) become one function.

### Verification

- Unit tests: 42 in `world::transit::{goto, restart}` (a logging `Probe` world; computed sine table). One test was added after the first mutation round (`a_node_gives_the_position_of_the_search`/`a_locked_node_warp_reads_nothing` now check which node is read).
- Oracle: `world_transit_goto` (spec `goto.toml`, `overlays = ["gcgoto"]`, 22 entries x 400 cases, 0 traps, 0 mismatches) and `world_transit_restart` (spec `restart.toml`, overlay `surestart`, 800 cases, 0 traps, 0 mismatches).
- Oracle runs: 5 (restart 2, goto 3: first runs fixed the spec: MapId domains, `sqrtf` and the vector trigonometry as `allow`, the position as a `Position` object, the lock as 0/1, the B-10 reason). Gate runs: see the final message.

### Deviations from the plan

- `gcgoto_entrypoint_7/9/10/11` ported with bodies (plan: selectors only on main).
- `entrances.rs` left as the shell (markersDll function already on main).

### C lookups

None.

### Glitch candidates and narrowed domains

- G1 (`DEVIATIONS.md`): `warp_from_temple` panics with "warp_from_temple: the temple boss's exit sets no map" when the temple boss's exit gives no map (the original would read the map from a zero word).
- Domains: map arguments are `MapId` values inside the map range or -1; `gcgoto_entrypoint_15` (the lock setter) is drawn with 0/1 (the original's byte vs the bool of the Rust side) [A]; restart's transformation is drawn 0..20 and 255; B-10 (subnormal floats) is switched off on `gcgoto_entrypoint_4` and `_5` (yaw goes through the sine table of the vector functions) with a reason in the spec.

### Findings

- `func_808003D0_gcgoto` takes the exit as the low byte of a packed word and the map as `packed >> 8` (arithmetic); an exit beyond 0..255 moves the map (R1), documented in `warp_from_packed` and covered by a unit test.
- Kickball 3's exit 4 sets flag 0x503 before the remap; the order (flag, remap, request, update switch, lock) is kept (O7).

### Changes to code on main

- `world/transit.rs`: fields of the provisional structs `Warps { lock: u8 }`, `GotoTables { lagoon_exits, warp_marker_ids }`, `RestartTable { rows }`.
- `world/triggers.rs`: intra-doc links on the four `EnterTriggerHandler` variants.
- `lib_rs.txt`: two `pub mod` lines for the adapters.

### Fragments

`integration/mapping.toml` (TUs `gc/goto.c`, `ge/markersDll.c`, `su/restart.c` set to "ported", `rust_notes` extended, verification snapshot), `types.toml` (Warps, GotoTables, RestartRow, RestartTable, WarpMarkerId), `deviations.md` (G1), `lib_rs.txt`. No deferred.toml, no decomp notes.

### Helpers

None (both new port_tests modules have a `pub const SPEC:`).

### The mutation check

Generated by `scripts/make_mutants.py` (189 mutants over `goto.rs` and `restart.rs`: comparisons, arithmetic, constants, conditions, removed calls, plus a hand list for enum-to-enum matches and the table walks). First round: 175 caught by the oracle, 9 caught by unit tests, 5 survivors:

- `goto-18` (`PLAYER_HEIGHT` 0x24F => 0x250): equivalent; no code compares an id with it (every id that is neither of the other two takes that branch), the constant only documents the third marker id.
- `goto-60` (the `return;` after `warp_with_camera` in `warp_near_marker` removed): equivalent; the lock is set by then, so the request that follows is `request_unless_locked`'s own early return.
- `goto-h152` (`packed & 0xFF` => `packed as u8 as i32`): equivalent; the two are the same value for every `i32`.
- `goto-65` (the lock check of `warp_from_packed` removed): the oracle cannot see it (reading a node prop is not a logged call); caught by the unit test `a_locked_node_warp_reads_nothing` (now also asserts that no node is read).
- `goto-h155` (the first node instead of the given one): caught by `a_node_gives_the_position_of_the_search` (now asserts which node is read).

The nine unit-caught mutants (`restart-110`, `restart-119`, `goto-h127`, `goto-h146`, `goto-h167`, `restart-h176`, `-h178`, `-h179`, `-h188`) are decisions between two calls of one stub or enum matches the oracle's stubs answer alike; each has its unit test.
