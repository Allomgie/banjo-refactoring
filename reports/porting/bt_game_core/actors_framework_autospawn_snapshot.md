## Findings: bt_game_core::actors::framework::auto_spawn, plan autospawn_snapshot (step K0-g2: from overlays/su/autobaddies.c)

Wave 4a, step K0-g2: of the three functions of the plan in the step, one is
ported and two are blocked on world traits that step K0-D did not declare.
The snapshot (`overlays/su/baddie/store.c`) is the rest porter's.

| Original | Rust | File | Cases | Mismatches |
|---|---|---|---|---|
| `func_80800258_suautobaddies` | `auto_spawn::resume_quiz` | `auto_spawn.rs` | 200 | 0 |
| `func_80800104_suautobaddies` | not ported (blocked, below) | – | – | – |
| `suautobaddies_entrypoint_2` | not ported (blocked, below) | – | – | – |

The oracle test `actors_framework_autospawn_snapshot` ran green at the first
run. The kind of verification (`snapshot`) is confirmed: the functions have no
state of their own, and the effects are the stub calls.

### The function

`resume_quiz` asks the progress flag 0x6B6 and, when it is set, the cutscene
storage flag; when both hold it resumes the quiz. The stubs answer 0 or 1
per case, so the four combinations come up, and the cutscene query is
compared as asked only when the flag is set.

### Blocked functions (stopped at, as the brief says)

| Function | Missing | Where it goes | What exists already |
|---|---|---|---|
| `func_80800104_suautobaddies` (F127, `spawn_intro_text`) | `SessionWorld::in_special_sequence(&mut self) -> bool` (`func_800A9C98`), `SceneWorld::level_feature(&mut self, mask: i32) -> i32` (`_gclevel_entrypoint_4`) | `world.rs` (the coordinator adds them on main) | `CutsceneWorld::{cutscene_playing, cutscene_runs, ending_cutscene_runs}`, `ProgressWorld::progress_flag`, `UiWorld::{intro_text_seen, spawn_intro_text}` |
| `suautobaddies_entrypoint_2` (F133, `hand_over_items`) | `TimerWorld::call_after(&mut self, delay: f32, hook: fn(&mut Self))` (`func_800C9DAC`) | `world.rs` | `CollectiblesWorld::{item_count, set_item_count}` |

Both get an entry in `mapping/deferred.toml` (fragment `deferred.toml`) with
`waits_for = []` and the missing traits as the step. The bodies are short (a
chain of six `if !` tests and one call; two item counts, two calls and the
re-arming timer call, `1.5` seconds, the hook being the function itself); they
need nothing but the traits.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F127 and F133 (fixed) | not ported | the traits above are not declared (the brief: stop at that function and report) | `world.rs` of the step: no `SessionWorld`, no `TimerWorld`, no `level_feature` |
| F129 (`resume_quiz`, private) | `pub` | the adapter is in another crate | `cargo` visibility |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80800258_suautobaddies` | plan unclear | The order of the tests (flag first, cutscene storage second, as `&&`) |
| `func_80800104_suautobaddies`, `suautobaddies_entrypoint_2` | plan unclear | Which services each one asks (to find what is missing in `world.rs`); no behaviour that the plan lacks |

### Assumptions

- **\[E\]** The quiz's flag has no name in the game's header (Q-g2-43); the
  constant is `QUIZ_FLAG`, named after the rule that tests it.

### Open items

The snapshot (`store.c`: 11 functions), the other eight rules and the
entry points `suautobaddies_entrypoint_0`, `_1` and `_3` are the rest
porter's. Two traits to add on main: `SessionWorld` (with at least
`in_special_sequence`), `SceneWorld::level_feature`, and `TimerWorld`.

## Step K1 (wave 4a)

Ported, **no oracle entry yet** (unit tests for the world-bound pair would need a recording world; not written): the two functions K0 left blocked, `func_80800104_suautobaddies` (`auto_spawn::spawn_intro_text`: the seven conditions in the original's order, short-circuited) and `suautobaddies_entrypoint_2` (`auto_spawn::hand_over_items`: it schedules itself through `EngineWorld::timed_calls_mut`). The names of the world methods follow their docs in `world.rs` (`cutscene_playing` = `_glcutDll_entrypoint_1`, `level_feature` = `_gclevel_entrypoint_4`, `intro_text_seen` = `_gcintrotext_entrypoint_1`).

**Not ported** (the plan's rows C100, C103, C105, C106, C107, C109 need `SessionWorld` methods K0 did not declare, such as the game mode of `func_800D3934`, and `ManagerWorld` and `CollectiblesWorld` queries): `func_8080036C_suautobaddies`, `func_80800298_suautobaddies`, `func_80800194_suautobaddies`, `func_808003DC_suautobaddies`, `suautobaddies_entrypoint_3`, `suautobaddies_entrypoint_0`. The deferred entries K0 made for the two blocked functions are closed; the six are K1 functions that were not reached.


## Step K1-c3 (wave 4a): the auto-spawn's rules

The two functions K1 ported and the six it did not reach are compared in `autospawn_snapshot.toml` (adapter `port_tests/src/actors_framework_autospawn_snapshot.rs`, which uses the world of the spawn_respawn adapter; oracle test `port_tests/tests/actors_framework_autospawn_snapshot.rs`, a test of its own because the kinds' table of a case needs its getters written by the test; 800 cases per entry, 0 mismatches in the last run). The rules' pushes are the stubs `_chbaddiesetup_entrypoint_0` and `_4`: the adapter logs them when the port's queue holds the call (hook address and words), because an entry that allows the overlay `chbaddiesetup` is not possible in this file (the overlay sweep loads the primary overlay only); the queue's block is compared in `spawn_respawn.toml`. The origin actor's spawn runs the resident spawn functions for real; the kind registry's lookup is a stub that hands out a getter.

| Original | Rust | Entries | Cases | Traps | Mismatches |
|---|---|---|---|---|---|
| `func_80800104_suautobaddies` | `spawn_intro_text` (K1) | `spawn_intro_text`, `spawn_intro_text_all_clear` | the seven queries drawn 0 or 1 per case (each decides alone in some case), and one entry with all of them 0 | none | none |
| `func_80800194_suautobaddies` | `spawn_story_actor` (new) | four entries | the map 0xAF or another, the level 0xD or another (fixed per entry), the game mode, the four earlier queries drawn; the pushed call (the block image) and the flag set or cleared | none | none |
| `func_80800258_suautobaddies` | `resume_quiz` (K0) | `resume_quiz` | as before, 800 cases | none | none |
| `func_80800298_suautobaddies` | `spawn_origin_actor` (new) | three entries | the map 0x19C, 0x19D and another; the spawn at the origin (the registry stub, the getter, the hook as in the spawn entries) | none | none |
| `func_8080036C_suautobaddies` | `schedule_item_hand_over` (new) | three entries | the maps 0x154, 0xCA and another; the flag and the stored cutscene drawn; the timed call as the stub `func_800C9DAC(1.5, &_suautobaddies_entrypoint_2)` at its place in the log | none | none |
| `func_808003DC_suautobaddies` | `spawn_lens_flare` (new) | one | the query drawn; the push | none | none |
| `suautobaddies_entrypoint_3` | `spawn_all_jiggies_actor` (new) | three entries | the collected count 89, 90, 91 (fixed per entry); the replay mode, the stored cutscene and the unlocked entry drawn | none | none |
| `suautobaddies_entrypoint_2` | `hand_over_items` (K1) | one | the two item counts drawn (the stub answers 0 or 1); the re-armed timer call | none | none |
| `suautobaddies_entrypoint_0` | `spawn_system_actors` (new) | three entries | the seven rules in order (the six functions run for real), then the section option (`func_800EA05C`, `_gcsectionDll_entrypoint_2`, `_3`) and the special sequence 0 or 1; three combinations of map, level and jiggy count fixed per entry | none | none |

### Port decisions (the rest of the rules)

- The world methods the plan names and K1 found missing are declared on main: `SessionWorld::{special_sequence, in_story_mode, in_replay_mode, replay_entry_unlocked}` (`func_800A9CD0`, `func_800D3934`, `func_800D395C`, `_gcfrontend_entrypoint_3`) in `session.rs`, and `ManagerWorld::map_has_lens_flare` (`_chlensflare_entrypoint_0`; the plan puts it on `SceneWorld`, `level_feature` of the same family is on `ManagerWorld` on main, so it sits there) in `world.rs`. None of the traits had an implementer on main, so nothing else changed.
- The five actor ids, the four flags and the maps are named after the header (`MAP_AF_SM_SPIRAL_MOUNTAIN`, `MAP_19C_CS_CREDITS`, `MAP_19D_CS_CHARACTER_PARADE`, `MAP_154_IOH_PINE_GROVE`, `MAP_CA_MT_KICKBALL_3`; the flags `FLAG2_647`, `6A7`, `650`, `6E7` are unnamed in the header: Q-g2-43).
- `func_800EA05C` then `_gcsectionDll_entrypoint_2` then `_gcsectionDll_entrypoint_3(…, 0x2000)` (the section actor's test) is `ManagerWorld::map_has(MapOptions(0x2000))`: the adapter's method makes the three calls in the original's order. The port calls `map_has` without a `current_map` before it.
- The original `func_800DA544` and `func_800DA524` take the flag alone (set and clear): `ProgressWorld::set_progress_flag` and `clear_progress_flag`.
- The rules' deferred spawns are pushes of the hook `spawn_at_words` with the actor id and three zero words (the original passes the loader stub's address of `chbaddiesetup_entrypoint_8`; the adapter maps the hook to the `fn` symbol `_chbaddiesetup_entrypoint_8`).

### Findings

- **\[A\]** The timed call's delay and hook are compared as the stub call `func_800C9DAC(1.5, &_suautobaddies_entrypoint_2)`, logged by the adapter when the port's queue holds the entry (before the next stub call); the timed queue's own behaviour is `bt_core::time`'s.
- **\[A\]** `_gcsectionDll_entrypoint_4` (the map's level) is read as a byte (`LevelId(u8)`): the stub's values 0xD and 0xC, 0xE are compared; a value above 255 would be cut by the port and not by the original (the callers pass the map table's level bytes).
- No bug of the game, no deviation.

### Deviations from the plan

None. (F127 to F134 and the entry point are ported as the plan has them; the three private rules are `pub` because the adapter is in another crate, as K0 did for `resume_quiz`.)

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80800194_suautobaddies` | plan unclear | `func_800EA05C` is asked first; `func_800D3934` only after the four earlier tests and the level test; the flag 0x6A7 is set and the push made when the game mode is on or the map is Spiral Mountain, and cleared otherwise |
| `func_80800298_suautobaddies` | plan unclear | the flag 0x650 is asked first and the map only when it is set; the origin is `func_800EFD24` (a zeroed vector) |
| `func_8080036C_suautobaddies` | plan unclear | `func_800DB9B0` is asked after the map; the flag 0x6E7 is cleared before the timed call is made |
| `suautobaddies_entrypoint_0` | plan unclear | the order of the seven rules, then the section test, then the jiggy challenge push |

### Not in this step

The snapshot (`su/baddie/store.c`) and `suautobaddies_entrypoint_1` (the cutscene broadcast) are the rest porter's.
