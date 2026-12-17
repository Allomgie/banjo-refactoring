# Findings report: `bt_game_core::actors::player::states::state_hook` (wave 4d, unit `s1/state_hook`)

The player's state table, getter column: the four callers of the table's getters (`func_8009CAAC` script 0 exit, `func_8009CAF8` script 1 enter, `func_8009CB90` script 2 update, `func_8009CB44` script 3 interrupt; TU `core2/1E76360.c`, 4 x 0x4C = 304 B) become one function `state_hook<W: AllStateBounds>(state: PlayerStateId, script: StateScript) -> Option<StateHook<W>>` with one arm per row that has a getter (391 of 401 rows, in the table's order), each calling the getter the family module ported.

Files: `crates/bt-game-core/src/actors/player/states/state_hook.rs` (the function, the `AllStateBounds` bundle of 65 bounds, the 27 new constants of `impl PlayerStateId`); root edit `states.rs`: `pub mod state_hook;`. Specs: `verification/specs/bt_game_core/actors/player/states/state_hook_a.toml` and `state_hook_b.toml`. Adapter `port_tests/src/actors_player_states_state_hook.rs` (SPEC, SPECS, candidate), test `tests/actors_player_states_state_hook.rs`, helper world `src/actors_player_states_state_hook_world.rs` (generated, see Helpers).

## Functions (4 originals, 1 item)

| Original | Rust item |
|---|---|
| `func_8009CAAC` (script 0, exit) | `state_hook(state, StateScript::Exit)` |
| `func_8009CAF8` (script 1, enter) | `state_hook(state, StateScript::Enter)` |
| `func_8009CB90` (script 2, update) | `state_hook(state, StateScript::Update)` |
| `func_8009CB44` (script 3, interrupt) | `state_hook(state, StateScript::Interrupt)` |

All four carry `#[doc(alias)]` on `state_hook`. `func_8009CA70` and `func_8009CBDC` are aliased in `state_machine`, `func_8009CBFC` is empty and dropped (D-20): with this unit every original of `core2/1E76360.c` is ported, aliased or dropped, so `integration/mapping.toml` sets the TU to "ported" (question 6 of the coordinator).

## Design

One `match` over the state id; the getters of the 391 rows live in 90 overlays and have 174 plain returns (`StateHook<W>`, the arm wraps in `Some`) and 217 `Option<StateHook<W>>` returns (passed through). `_ => None` answers the ten rows without a getter (ids 0, 0x0B, 0x52, 0x5A, 0xD3 to 0xD5, 0xE2, 0xE3 and the terminator row 0xFFFF) and any id the table lacks (the original never asks for these). `AllStateBounds` is the bundle of the 65 distinct bounds the getters need (189 traits); it has a blanket impl.

Names (answers Q1; the coordinator confirmed the 27 names afterwards, each new constant has a one-line doc naming its family and state): a row uses a public `PlayerStateId::X` where one exists (196 rows), an already public module constant by path (131), a module-private constant made `pub` (37 sites, one word each, listed below by file), and 27 rows had no name: they get constants in `impl PlayerStateId` in `state_hook.rs` with descriptive names. I sent the list of 27 to the coordinator before writing them; the answer (as proposed) came later.

New constants: OW 0x0E, DROP 0x3F, CARRY_DRONE 0x40, SHACK_PACK_DRONE 0x5E, SHACK_PACK_REST 0x5F, SNOOZE_PACK_DRONE 0x60, SNOOZE_PACK_REST 0x61, KAZOOIE_SWIM_REST 0x65, KAZOOIE_SWIM_DRONE 0x66, FLIGHT_LOCKED 0x76, DIVE_LOCKED 0x78, DIVE_HURT 0x7F, DIVE_DRONE 0x97, DRONE 0x98, FLIGHT_DRONE 0x99, CLIMB_LOCKED 0x9E, CARRY_REST 0xA0, DIVE_SPIN 0xBF, MUMBO_SWIM_REST 0xF2, MUMBO_SWIM_DRONE 0xF3, KAZOOIE_OW 0x100, DIE_LANDING 0x102, DIE_FALLING 0x103, KAZOOIE_OW_HEAVY 0x13A, KAZOOIE_FLIGHT_LOCKED 0x178, KAZOOIE_FLIGHT_DRONE 0x17A, LEDGE_REST 0x18F.

## Edits in other families' files (visibility only)

Module-level `const X: PlayerStateId` made `pub` (one word each) at:
  - `actors/player/lifecycle/spawn.rs:170`
  - `actors/player/lifecycle/spawn.rs:171`
  - `actors/player/states/beak_buster.rs:43`
  - `actors/player/states/carry.rs:90`
  - `actors/player/states/carry.rs:91`
  - `actors/player/states/carry.rs:92`
  - `actors/player/states/carry.rs:93`
  - `actors/player/states/climb.rs:168`
  - `actors/player/states/climb.rs:169`
  - `actors/player/states/flap_flip.rs:49`
  - `actors/player/states/flap_flip.rs:53`
  - `actors/player/states/fly.rs:255`
  - `actors/player/states/fly.rs:259`
  - `actors/player/states/fly.rs:260`
  - `actors/player/states/fly.rs:263`
  - `actors/player/states/fly.rs:264`
  - `actors/player/states/fly.rs:265`
  - `actors/player/states/jump.rs:167`
  - `actors/player/states/jump.rs:168`
  - `actors/player/states/jump.rs:169`
  - `actors/player/states/jump.rs:171`
  - `actors/player/states/kazooie/talon_torpedo.rs:85`
  - `actors/player/states/ledge_hang.rs:172`
  - `actors/player/states/ledge_hang.rs:173`
  - `actors/player/states/ledge_hang.rs:174`
  - `actors/player/states/ledge_hang.rs:175`
  - `actors/player/states/rebound.rs:21`
  - `actors/player/states/shock_jump.rs:69`
  - `actors/player/states/shock_jump.rs:70`
  - `actors/player/states/splat.rs:59`
  - `actors/player/states/walk.rs:109`
  - `actors/player/states/walk.rs:110`
  - `actors/player/states/walk.rs:111`
  - `actors/player/states/walk.rs:113`
  - `actors/player/states/walk.rs:114`
  - `actors/player/states/walk.rs:117`
  - `actors/transformations/mumbo/states/swim.rs:43`
and `mod ids` in `states/fly.rs` made `pub mod ids`; a few inner `ids` modules were already `pub`. No other change.

## Helpers

`actors_player_states_state_hook_world.rs` in `port_tests`: `HookWorld`, a world whose 111 impl blocks (the 1826 methods of the 189 traits behind `AllStateBounds`) are all `unimplemented!`. It exists only so that `state_hook::<HookWorld>` and the 391 getters can be instantiated; it is generated by `scratch/gen_world.py` (header in the file says so; the generator stays in w2/scratch) and is not part of `lib_rs.txt` (fragment notes: it is declared in `port_tests/src/lib.rs` as `pub mod actors_player_states_state_hook_world;` next to the adapter, the integrator must add this line too).

## Deviations from the plan

- One function with `Some(..)` wrapping instead of four callers; arms use module paths.
- 27 new constants and 37 widened constants (above).
- **Two specification files** (A: 45 overlays and the 10 rows without a getter, 196 rows; B: 45 overlays, 205 rows) because the runner's relocated-overlay window holds 80 blocks and the getters live in 90 overlays (Q2). Each part populates `index` only from its own rows. Generated by `scripts/gen_state_hook_spec.py` (a thin wrapper of the generators kept in `scratch/`).
- The generated all-stub world (Q3): adapter `--test` build 72 to 82 s, well under the 10 minutes.
- Forwarding in the concrete World is out of scope (Q4).

## C lookups

The table `D_80117F38` (401 rows of 12 bytes), the 391 getters (`return D_xxx[index];` in the overlays), and each getter's table of four hooks (symbols and `sym + (A - B)` offsets, parsed by `scratch/tabs.py`). The row's hooks are compared by name because the table holds the resident loader stubs.

## Glitch candidates

None. The ten rows without a getter answer 0 in the original, `None` in the port.

## Tests and checks

- Oracle: the adapter calls `state_hook::<HookWorld>` and the original getter of the row (the family module's own function) and answers the address of the table's hook when both agree. 6 oracle runs (two build errors before; one run with spurious mismatches, see below; then green with 0 mismatches, also with the store off).
- Finding: `fn_addr_eq` on hooks that do nothing (empty exit or update) is not stable in a release build: the optimiser may copy such a leaf function per codegen unit, and the first run had 6 to 24 mismatches per entry where later builds had none. The adapter now takes two hooks as the same when their addresses agree, **or** when both are do-nothing hooks.
  - **Criterion of "clean run" (`does_nothing`):** the hook runs to its end on `HookWorld`, a world whose every method panics. A clean run therefore means the hook made no call of the world at all: no logged call, no write and no read the oracle could see.
  - **Scope:** it applies only to hooks that are empty in the original. The table entry the oracle compares is the original's address for the row and script; a hook that is not empty in the port can never pass as do-nothing, and the original's hook for that slot is the one `address_of` names for the answer.
  - A swap between a do-nothing hook and a non-empty one is still caught: the two are not the same address and not both do-nothing, so the entry answers MISMATCH. The mutant `swap-empty-hook` (the landing row, whose exit does nothing, hands out the crouch's hook) shows it. A swap between two do-nothing hooks of different rows is not visible and has no effect on any call, which is the point.
- Unit tests: two in the oracle test file (rows without a getter, a number the table lacks).
- Mutation: 600 mutants in `scripts/mutants.toml` (generated once by `scripts/gen_state_hook_mutants.py` and frozen; the last one, `swap-empty-hook`, appended): 391 arm removals, 98 "calls the next row's getter", 98 "passes the exit script", the fallback arm answering the idle hook, and 12 adapter mutants (script mapping, row lookup, comparison, answer routing, the original getter's script).
  - Earlier rounds: w2-0001 (115 mutants, all caught) ran before the doc lines of the new constants and is stale; w2-0002 to w2-0006 (the same ids in four chunks, then the two `expect` re-runs) ran on a tree that the report edit later made stale.
  - Final round on the unchanged tree, five chunks: w2-0007 (ids 0-149), w2-0008 (150-299), w2-0009 (300-449), w2-0010 (450-598 and `swap-empty-hook`), w2-0011 (593 and 595 with `expect`). Expected: 598 caught, 2 expected-equivalent, 0 survived, 0 build-error, 0 not-applied; every ticket must show "source hash of the result = source hash of the final tree: yes".
  - 593 (the adapter's disagreement arm answers 0): the arm runs only for a faulty port; with the unmutated port every case takes one of the first two arms, so its answer is never computed.
  - 595 (every pair of hooks the same): with the unmutated port the two hooks are always the same function, so the comparison never decides; it is the detector of the port-side mutants (next-row getter, `swap-empty-hook`), all caught.
- Gate (`gate_full.sh 2 --no-stamp`): fmt, clippy, tests (1042), doc, lint, spec skeleton and the mapping coverage checks pass; `check_mapping.py tree` is the only red check, until the coordinator's post script applies `integration/mapping_targets.toml` (state_machine keeps CA70 and CBDC, state_hook gets the four callers).

## Not needed

No mutants for the test file, `HookWorld` or the adapter's plumbing; of the adapter only the script mapping, the row lookup, the comparison and the answer routing.

## Deferred

Nothing.
