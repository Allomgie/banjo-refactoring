# Findings report: `bt_game_core::subsystems::cutscene` leaves `director`, `intro_sync`, `sequence_tables` (wave 4d, unit `l2/director`)

Port of the cutscene director, the intro's sync clock and the two sequence tables' lookups: 39 functions (3248 bytes) of four
TUs, `overlays/gl/cutDll.c` (28 functions), `overlays/gl/introsyncDll.c` (9), `overlays/seq/dat.c` (1) and
`overlays/seq/define.c` (1). Plan: `plans/4d/l2/director.md` (rows F1 to F39). Files
(`crates/bt-game-core/src/subsystems/cutscene/`): `director.rs` (the director record `CutsceneDirector`, the step
`DirectorStep`, `DirectorServices`, the 28 functions), `intro_sync.rs` (`IntroClock`, the two row types,
`IntroSyncServices`, the 9 functions), `sequence_tables.rs` (`SequenceTables`, the two lookups); the root
`cutscene.rs` gains the fields `Cutscenes::director` and `Cutscenes::intro_clock`. Specifications
(`verification/specs/bt_game_core/subsystems/`): `cutscene_director.toml` (28 entries), `cutscene_intro_sync.toml` (9),
`cutscene_sequence_animation.toml` (1), `cutscene_sequence_flag.toml` (1). Adapter and test (`mips-runner/port_tests`):
`src/subsystems_cutscene_director.rs` (`SPEC`, `SPECS`, `candidate` dispatching on the file's TU),
`tests/subsystems_cutscene_director.rs`.

## Functions (39 originals, 39 oracle entries)

Every entry ran 3000 cases (the two sequence lookups 500), 0 traps, 0 mismatches (last run w3-o0002).

| TU | Original | Rust item |
|---|---|---|
| `gl/cutDll.c` | `func_80800000`, `func_8080000C` | `CutsceneDirector::set_players_parked`, `set_playing` |
| | `func_80800018` | `set_step` (the step machine; one private function per step) |
| | `_0`, `_2`, `_3`, `_4`, `_5` | `reset_cutscene_director`, `prepare_cutscene_director`, `clear_cutscene_director`, `clean_up_cutscene`, `begin_cutscene_play` |
| | `_1`, `_8`, `_9`, `_18` | `CutsceneDirector::playing`, `cutscene_map`, `return_map`, `cutscene_id` |
| | `_6`, `_7`, `_10`, `_11`, `_12` | `start_cutscene`, `set_cutscene_map`, `set_cutscene_return_map`, `set_cutscene_parks_players`, `suppress_theme_hold` |
| | `_13`, `_14`, `_15`, `_16`, `_17` | `set_keep_zone_music`, `set_cutscene_transition`, `set_cutscene_unlock`, `request_cutscene_map`, `end_cutscene` |
| | `_19`, `_20`, `_21`, `_22`, `_23`, `_24` | `cutscene_runs`, `ending_cutscene_runs`, `force_cutscene_warp`, `set_cutscene_id`, `in_cutscene_map`, `start_cutscene_keeping_music` |
| `gl/introsyncDll.c` | `func_80800000`, `func_808000BC` | `intro_row_of`, `micros_since` |
| | `_0` to `_6` | `start_intro_sync`, `wait_for_intro_step`, `set_intro_time`, `intro_time`, `advance_intro_clock`, `scaled_frame_time`, `set_intro_speed_for` |
| `seq/dat.c` | `seqdat_entrypoint_0` | `sequence_animation` |
| `seq/define.c` | `seqdefine_entrypoint_0` | `sequence_flag` |

## Deviations from the plan

- **Narrow traits instead of `L2World`.** The director, the clock and the tables each have their own service trait
  (`DirectorServices`: one method per original function of other owners, bound `CutsceneState + DirectorServices`;
  `IntroSyncServices`; `SequenceTables`), as note (12) asks. The adapter implements them with logging stubs; the concrete
  world forwards each method to the item its doc names.
- **The ROM tables come through the world, not a `OnceLock`.** The sequence tables and the clock's two row tables are
  methods of the world traits; no table value is written anywhere in the source, a test or a note. The sequence lookups take
  the world by `&W`.
- **Q-4dL2-8 and Q-4dL2-9 confirmed from the assembly.** `glintrosyncDll_entrypoint_0` has no return value (the register
  holds the row, the callers ignore it); `glintrosyncDll_entrypoint_6` passes the map through the first argument register
  to the level lookup (the port passes it explicitly).
- **`set_intro_level_flag` is a service.** The intro byte lives in `bt_assets::anim::AnimationSettings`, which has no setter
  on main yet; the concrete world implements the method on that type's setter (not part of this unit).
- **Narrowed domains of the stub words.** The oracle draws maps from 0 to 3 in the director's entries and from 0 to 0x1FF in the
  intro's: a map is a `u16` in the port, and the original's input -1 (the first run's mismatch of
  `glintrosyncDll_entrypoint_6`, w3-o0001) is not a map. The levels the stubs answer are drawn from 0 to 3, and in the intro's
  entry for the speed half of the cases the level 0xD.
- **The spin.** `wait_for_intro_step` stays a loop over `cycle_count` (Q-4dL2-7); the oracle's counter stub advances by a
  per-call step, so the loop ends.

## C lookups

`overlays/gl/cutDll.c` lines 1 to 357 read in full, `overlays/gl/introsyncDll.c` (180 lines), `overlays/seq/dat.c` and
`define.c` in full. Assembly read for: the step machine's jump (no arm for step 0), `entrypoint_19`'s missing return path
(the matching C is K&R; the port returns false when the ids differ), `entrypoint_20`'s two ids (0x8C, 0x8A), the intro's
`osGetCount` conversions (signed word, `0.0213333331`, one unsigned conversion) and the level call of `entrypoint_6`.

## Glitch candidates and narrowed domains

- `seqdat_entrypoint_0` and `seqdefine_entrypoint_0` index their tables with no bound test (256 and 72 `s16` rows): an
  index outside the table reads the bytes behind it. The port panics (`expect`); covered by unit tests
  (`an_animation_row_past_the_table_panics`, `a_flag_row_past_the_table_panics`), not by the oracle (its draws stay inside
  the table). Row in `integration/deviations.md`, marked glitch candidate.
- The conversions of the intro's clock panic where the console traps (`truncate_to_u32`, a NaN or an out-of-range float);
  the spec lists the `float_to_int` traps for the four entries.
- Narrowed domains: see the plan's deviations above (maps 0 to 3 / 0 to 0x1FF).

## Helpers

None: the new port_tests module `subsystems_cutscene_director` has `pub const SPEC` (and `SPECS`, `candidate`).

## Deferred entries closed

None.

## Fragments

`integration/mapping.toml` (the four TUs, all `ported`; `rust_notes` = the current text plus one sentence), `types.toml` (five
new types: `CutsceneDirector`, `DirectorStep`, `IntroClock`, `IntroStartRow`, `IntroSpeedRow`), `lib_rs.txt`
(`pub mod subsystems_cutscene_director;`), `deviations.md` (one row, the sequence tables' unchecked index).

## Gate, oracle and mutation runs

- Oracle: 2 runs (w3-o0001: 1 entry failed on the map word -1, fixed by the domain; w3-o0002: 39 entries, 0 mismatches).
- Gate: see the final message (`gate_full.sh 3 --no-stamp` after the last edit).
- Mutation, round 1 (w3-0001, generated by `scripts/make_mutants.py`: comparisons, boundaries, arithmetic, constants, bool
  literals, negations, removed statements; 208 mutants over the non-test lines of the three files): 191 caught by the
  oracle, 2 caught by the sequence unit tests (the table lengths 256 and 72), 12 survived, 3 build errors (statement
  removals of a multi-line `let`; replaced by three hand-written value mutants).
- Survivors: two unit tests were added for the wait (`the_wait_ends_when_the_time_equals_the_target` kills `<` to `<=` of the
  wait's loop; `a_target_in_the_past_ends_the_wait_at_zero_microseconds` kills the target 0 to 1; a third pins the loop's
  re-read). The others carry `expect = "equivalent"`:

| id | mutant | why no input separates |
|---|---|---|
| director93 | reset: `set_players_parked(false)` removed | the step-1 transition at the start of the reset already stores it, nothing between sets it |
| director107, 108 | clear: `set_playing(false)` to true / removed | `set_step(Idle)` at the end stores it again |
| director109, 110 | clear: `set_players_parked(false)` to true / removed | `set_step(Idle)` at the end stores it again |
| director119, 120 | clear: `map_requested = false` to true / removed | `set_step(Idle)` at the end stores it again |
| director127 | clear: `step = Cleared` removed | `set_step` stores the step after, and the idle arm never reads it |
| intro180 | wait: `target < 0.0` to `<=` | at exactly 0.0 both branches give 0 |
| intro181 | wait: `0.0` to `1.0` | a target in [0, 1) truncates to 0, the other branch's value |

- Round 2 (`--only`: the 12 survivors and the 3 replacements): result in the second message.
