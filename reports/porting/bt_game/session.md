# Findings report: `bt_game::session` (wave 6, unit `6-1 U1 session`)

The first real unit of `bt-game`: the session's root, the core1 main loop, the game-mode machine over `GameCore`, `game_init` and the two start maps.
26 of 26 original functions ported (25 new `SessionWorld` methods, see below), none deferred. Plan: `docs/plans/6-1/session.md`.
Files (new, `bt-game`): `src/session.rs` (root: `Session`, `SessionState`, `ResetServices`, `PlatformWorld`, `SessionDraw`, `FrontEndWorld`),
`session/main_loop.rs`, `session/game.rs`, `session/game_init.rs`, `session/start_maps.rs`. Edited in `bt-game-core`: `session.rs` (`ReplayEntry`,
`SequenceKind`, the renames, 25 new `SessionWorld` methods), `world/manager.rs` (`GameCore`: `memory_purged`, `timer`, `pause_delay`, `MODE_PLAYING`,
`MODE_SPECIAL_SEQUENCE`) and the users of the renames. Specifications (`scratch/gen_session_specs.py`): `verification/specs/bt_game/session/{main_loop,game,game_update,game_init,start_maps}.toml`.
Adapters (`mips-runner/port_tests`, `scratch/gen_session_adapter.py` for the world): `session_main_loop.rs`, `session_game.rs`, `session_game_init.rs`,
`session_start_maps.rs`, the shared test world `session_world.rs` (a helper, no `SPEC`), tests `tests/session_{main_loop,game,game_update,game_init,start_maps}.rs`.

## Functions

| Original | Rust item |
|---|---|
| `core1/1E29B60.c` (11): `func_8001209C`, `func_80012134`, `func_80012164`, `func_80012214`, `func_800123F4`, `func_80012520`, `func_80012530`, `func_8001253C`, `func_8001207C`, `func_80012128` and the loop's helpers | `main_loop::{switch_main_mode, request_intro, request_new_game, boot, run_frame, request_main_mode, main_mode, set_start_map}`; the reset helpers are `ResetServices` methods |
| `core2/1E80A70.c`, session part (11) | `game::{set_game_mode, shut_down_game, start_game, step_frame_time, update_game, mark_memory_purged, memory_purged, game_mode, mode_after_load, game_running, game_timer}` |
| `overlays/gc/game.c` (2) | `game_init::{init_game, free_game}` |
| `overlays/co/section.c` (2) | `start_maps::{new_game_map, intro_map}` |

## Differences to the plan and decisions

- **25 methods, not 26.** The plan's `unlock_replay_entry` is the committed `SessionWorld::unlock_frontend_entry` (PS-2, `_gcfrontend_entrypoint_9`): one home (D-W5-34), not added twice.
- **`PlatformWorld`** already exists in `actors::framework::world` (`wait_for_graphics`, `note_map_loaded`); the session's trait has it as supertrait and adds the boot's methods.
- `change_map`/`load_map`/`unload_map` and the other up-calls are the methods `ManagerWorld` already has (no new narrow method); `game()`/`game_mut()` are the live ones (Q-6W-9).
- `GameCore`'s placeholders `unknown_04`, `unknown_08` became `memory_purged`, `timer`, `pause_delay`. The `GameBlock` layout of `verification/specs/bt_game_core/world/manager.toml` still names them `unknown_04`/`unknown_08` (offsets and sizes agree); I left it, as renaming would re-run the manager's oracle test. The `world_manager` adapter reads the new fields.
- **Renames (Q-6-3)** with every caller: `in_story_mode` -> `in_bottles_revenge`, `game_sub_mode` -> `memory_purged`, `replay_entry_unlocked(ReplayEntry)`. Reports and plans mention the old names historically and were not changed.
- **Dropped, as the plan names (D-20, D-21) plus two the plan did not list:** tidy `func_80013430`/`func_800133A0`, the defrag `func_800A71E0` (the port keeps `release_deferred_assets`), the boot's heap calls `func_8001E7E8`, `heap_setup`, `func_800E692C`, the overlay ageing `func_8008160C` and loader `func_80019EC0`, `func_8001C1C0`, `func_801168F0`, `init_crc_check`, the per-frame code check, the endless loop `func_800124EC`; **not in the plan's list:** the overlay table init `func_800815CC` and the marker words `D_800459D8`/`D_80043388`. The adapter logs these calls where the original makes them (assumption A), so the comparison holds the order of what the port does make, not that it leaves them out.
- `func_800CA060` (shutdown) and `func_800C9B84` (mode switch) are the same function at two addresses; two methods (`clear_timed_calls`, `clear_timed_calls_at_shutdown`) so the stub logs match.
- `game::game_timer` (`func_800A8258`) is a synonym of the animation's `GameTimer::game_timer` (F-R3), ported as its own function here.
- **Q-61-1:** start-map functions stay free functions. **Q-61-2:** `MainMode(u8)`, `NONE`/`GAME`. `request_main_mode` stores mode + 1 (0 = none).
- ARCHITECTURE §4.18 edited (F-A): the four values of `D_8012B3F2` are "play modes"; "game mode" stays `GameCore::mode`.

## Declarations

`integration/types.toml`: `Session`, `MainLoop`, `MainMode` (`bt_game::session`), `ReplayEntry`, `SequenceKind` (`bt_game_core::session`), all `origin = []`.
`integration/lib_rs.txt`: `pub mod session_game; session_game_init; session_main_loop; session_start_maps; session_world`.
`integration/cargo_deps.txt`: `bt_game` (D-W5-44); cargo updated `mips-runner/Cargo.lock` by itself (the coordinator commits it).
**MODULES entries** (named, as the brief asks): `session_main_loop`, `session_game` (`SPEC`), **`session_game_update` (extra spec `session_game::SPEC_UPDATE`,
the same candidate)**, `session_game_init`, `session_start_maps`. Test world: every `SessionWorld` implementor got `unreachable!` stubs for the 25 methods (22 impls: 4 in `bt-game-core`, 18 in `port_tests`).

## Oracle

10 runs (w5-o0001 to w5-o0010). Runs 1 to 3, 5, 6 and 8 failed on specification or adapter faults only (an unquoted range, a missing layout, a
return type, and two allow-lists: `func_80012128`, `cosection_entrypoint_N`); no port bug was found. Last runs all green:
`session_start_maps` (2 entries), `session_game` (11, 4439 cases), `session_game_init` (2, 204), `session_main_loop` (8, 2409), `session_game_update` (1, 1500: narrowed domain, the pause delay's exact threshold and the fade-in at a world that did not update, which the wide domain of `game.toml` never hit).
Assumptions: the code check's time test `func_800D9004` answers 1.0 so the check never runs; `retraces_last_frame` is a random integer.

## Mutants

260 generated on every body of the five files of `bt-game/src/session*` (`scratch/gen_mutants.py`), frozen (s000-s259). 62 are no mutations (the generator
read generics `<W>` of signatures as comparisons: 14 build-errors in w5-0002 and 48 of the same kind left out of the later rounds). Rounds before the final: w5-0002 (s000-s099: 85 caught, 14 build-error, 1 survived), w5-0003 (s100-s259 without generics: 109 caught, 3 survived: s122 and s125 closed by the narrowed spec, s124 equivalent).
**Final round w5-0005 (198 ids, hash `557ed25a9ab0`; w5-0004 gave the same verdicts before the alias below was removed): 196 caught, 2 survived, 0 build-error, 0 not-applied.** Survivors, both equivalent: s035
(`set_game_mode(LOADING, 0 -> 1)` in `shut_down_game`) and s124 (`set_game_mode(PAUSED, 0 -> 1)` in `update_by_mode`): `fade_in` is read only when entering the playing or special-sequence mode.
"source hash of the result = source hash of the final tree: yes".

## Checks

The first gate was red on `check_mapping.py deferred` only: `#[doc(alias = "func_800A7840")]` on `SessionDraw::draw_frame` made the tool count the frame draw as ported (it is ported later by `bt_render`, F-H). The alias is removed; the final mutation round was repeated on the final tree.

`cargo fmt`, clippy `-D warnings` (`--lib --tests` of `bt_game_core`, `bt_game`, and `port_tests --lib`), `cargo doc` with `-D warnings` (both repos), `check_mapping.py tree` (84 modules, 0 problems), `types_classify --check`: clean. Unit tests: none beyond the oracle (plan §9: one oracle case each for `request_intro`, `request_new_game`, `mark_memory_purged`; they are entries of the specifications). One read-only `git diff --stat` was run by mistake.
