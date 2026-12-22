# Plan: `actors::bosses::terry::{aftermath, arena_bits}` (from `ch/dino/boss.c` and `ch/bigterrysbits.c`, decomp `dd255b2`)

> **Plan check 5b-6 (2026-12-22):** module path, the contract's callee names, §5's bounds and §6.1's handlers aligned with main 7459abb; every change old → new in `wave5/coord/plancheck/PC_5b-6.md` §4. `bigterrysbits.c` is a module of its own (all nine functions); `dino/boss.c` gives this plan its last five (the aftermath), Terry's plan the other 34.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Read with `dragon_brothers.md` §0.

## 1. Summary

**A. The aftermath** (0x3D8, `dino/boss.c`'s second kind): in the
cutscene maps 0x112 and 0x115 it steps the cutscene after the fight
(pod shots 0x1D then 0x25 in map 0x112, shot 4 in map 0x115), then spawns the reward (0x234) with
the appear effect. **B. The arena's bits** (`bigterrysbits.c`): the
nest's **entry door** (0x461) and **exit door** (0x469), both sliding
doors of 5a-1's library that Terry opens and closes by message, and a
**breakable** (0x365) that the player breaks open (flag 0x173).

## 2. Contract (ids C…)

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| **A** | **aftermath** | | | | |
| C1 | `chdinoboss_entrypoint_1` | – | – | – | the descriptor (§6.1) |
| C2 | `func_808025E8`; first update | – | the map (`current_map`); the director's test `director::cutscene_runs` (`_glcutDll_entrypoint_19`; a test, not a step); the flag; Terry found (`kit::find::first_of_id`) → `defer_message`; else delete | – | maps 0x112, 0x115, other |
| C3 | `func_80802684`; update | timer | the countdown (`step_timer`, `func_800D9078`) → `defer_message` | – | **[D]** the C passes the countdown more arguments than it takes; the extra ones are not read (O5) |
| C4 | `func_808026D0`; message hook | `AftermathLocal.shot` | `SHOT_END` 0x1D → `main_release_pod`, the shot 0x25 (`main_enter_pod_with_node_camera`, flags 0x2820), `shot` 0x25, reply 4; 0x25 → the cutscene restarted with its music kept (`director::start_cutscene_keeping_music`, `_glcutDll_entrypoint_24`: maps 0x115, 0x113, cutscene 0x33), `shot` -1, reply 2; 4 → the cutscene ends (`director::end_cutscene`, `_17`), `shot` -1, reply 2; any other shot reply 2; `AFTER_LOOP` → C5 with the argument; `MAP_LOADED` (0x49, P1-02; not `CUTSCENE_STEP`) with 0x33: map 0x112 → timer 0.8, `shot` 0x1D, line 0x17FB (`kit::talk::start_dialog` without a camera target: M3), the shot 0x1D; map 0x115 → `shot` 4, the shot 4; reply 1 | – | each message, shot and map; others 0 |
| C5 | `func_80802864`; deferred hook | – | the reward (0x234) at a point (`spawn_at_point`; the C writes through the result unchecked: `None` panics "terry aftermath: reward spawn failed", a guard never hit, P1-11 as for Q-5b2-12, §9), scale, the director's test (`director::cutscene_runs`), the appear effect (`appear_effect`), delete | – | – |
| **B** | **arena_bits** | | | | |
| C6 | `chbigterrysbits_entrypoint_0` | – | – | – | the entry door's descriptor |
| C7 | `chbigterrysbits_entrypoint_1` | – | – | – | the breakable's descriptor |
| C8 | `chbigterrysbits_entrypoint_2` | – | – | – | the exit door's descriptor |
| C9 | `func_80800024`; entry door first update | – | replay (`in_replay_mode`) or flag, Banjo (transformation mask 1, `has_transformation_in`) as main player, the director (`ending_cutscene_runs`) → `start_animation`; `markers::set_draw_layer` (`func_8010A800`; was `set_target_class`); `door::make_sliding`, `set_move_time`, `set_open_delay`, `use_sound_preset`; the director again → `send_message` | – | each branch |
| C10 | `func_80800130`; breakable first update | – | in a cutscene (`director::ending_cutscene_runs`, `_glcutDll_entrypoint_20`) → delete | – | [D] `s32` without `return` (O6: none) |
| C11 | `func_80800160`; breakable update | – | `kit::util::shake_if_drilled` (`_6`) → C13 | – | – |
| C12 | `func_808001A8`; breakable message | – | `STRUCK`, `SHOT`: `kit::util::is_drilled_by` (`_5`); `set_active`; `start_animation`; C13 | – | others 0 |
| C13 | `func_8080022C`; C11, C12 | – | flag 0x173 set, the break's effects (`explode`, `kit::audio::play_one_shot`) | – | – |
| C14 | `func_8080029C`; exit door first update | – | flag and replay; the director → delete; `start_animation`; `markers::set_draw_layer` (was `set_target_class`); `door::make_sliding`, `set_move_time`, `set_open_delay` | – | each branch |

Exceptions: O5 at C3; O6 at C10. No O7 exception.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| aftermath local word 4 (+0x28) | game state | `AftermathLocal.shot` (R-local; -1 none, O4 kept raw) |
| the doors' data block | game state | 5a-1's door block (the library's) |
| the four descriptors | initialised data | the descriptors |

## 4. Types

Declarations: `workers/p5/g5b6/src/terry/{aftermath, arena_bits}.rs`
(compiled). `AftermathLocal`. Constants (p): `AFTERMATH_ID` 0x3D8,
`REWARD_ID` 0x234, the shots 0x1D, 0x25, 4, the maps 0x112, 0x115,
`BREAKABLE_ID` 0x365, `FLAG_BROKEN` 0x173, the door ids.

## 5. Functions (ids F…)

`<W>` is `AftermathWorld` (`AftermathServices`) for F1–F5 and
`ArenaBitsWorld` (`ArenaBitsServices: DoorWorld + ManagerWorld`, main's
door-member pattern as `battery_door`) for F6–F14 (`dragon_brothers.md`
§0.1). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chdinoboss_entrypoint_1` | `aftermath::aftermath_info` | ported | C1 |
| F2 | `func_808025E8` | `aftermath::first_update` | ported | C2 |
| F3 | `func_80802684` | `aftermath::update` | ported (O5) | C3 |
| F4 | `func_808026D0` | `aftermath::on_message` | ported | C4 |
| F5 | `func_80802864` | `aftermath::spawn_reward(world, actor, argument)` | ported | C5 |
| F6 | `chbigterrysbits_entrypoint_0` | `arena_bits::entry_door_info` | ported | C6 |
| F7 | `chbigterrysbits_entrypoint_1` | `arena_bits::breakable_info` | ported | C7 |
| F8 | `chbigterrysbits_entrypoint_2` | `arena_bits::exit_door_info` | ported | C8 |
| F9 | `func_80800024` | `arena_bits::entry_door_first_update` | ported | C9 |
| F10 | `func_80800130` | `arena_bits::breakable_first_update` | ported (O6) | C10 |
| F11 | `func_80800160` | `arena_bits::breakable_update` | ported | C11 |
| F12 | `func_808001A8` | `arena_bits::breakable_on_message` | ported | C12 |
| F13 | `func_8080022C` | `arena_bits::break_open` | ported | C13 |
| F14 | `func_8080029C` | `arena_bits::exit_door_first_update` | ported | C14 |

14 originals, all ported.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | handlers | first update | spawn | message |
|---|---|---|---|---|---|---|---|
| aftermath 0x3D8 | F3 | `follow_path` | `draw_nothing` | – | F2 | std | F4 |
| entry door 0x461 | 5a-1's door update | `follow_path` | `set_standard_draw` | – | F9 | std | 5a-1's door message |
| breakable 0x365 | F11 | `follow_path` | `set_standard_draw` | `Some(HandlersRef::DAMAGEABLE)` | F10 | std | F12 |
| exit door 0x469 | as the entry door | | | | F14 | | |

The doors' update and message are main's `door::update` and
`door::on_message` (`chdoor_entrypoint_0`, `_1`); the kinds give only
their first update (main's door-member pattern).

## 7. Idioms

- The doors through 5a-1's `door` functions with this module's
  `DoorStart` (5a-1's types).

## 8. Names

- N8 **aftermath**: the kind of the cutscene after the fight.

## 9. For the specification and the adapter

- The replay and the flags both ways; C3's countdown with the extra
  arguments ignored.
- **DEVIATIONS row (P1-11 as for Q-5b2-12):** C5's reward spawn
  (`dino/boss.c`:1413) panics on `None` where the console writes
  through null; unreachable while 0x234's descriptor has the standard
  constructor (`P1-11_CHECKS.md` §1). A guard never hit.

## 10. Considered and rejected

- **The aftermath in Terry's module file**: the mapping gives it its own
  module (`terry::aftermath`); kept.

## 11. Open questions

- **Q-5b6-11 (against the mapping; Q-5b6-3).** The mapping's note on
  `bigterrysbits.c` guessed the kinds of the three entry points wrongly;
  the descriptors give 0x461, 0x365, 0x469 (§6.1). Recommendation: the
  mapping's note corrected with the registry's rows.
  **Answered (2026-12-12, P2-34):** accepted: `bigterrysbits` by the
  descriptors; the mapping rows move with P4-05 at the porting.

## 12. Checks

- [x] 14 functions declared (`cover.sh`); `cargo check` passes.
- [ ] Not checked: the assembly of C3 and C10 ([D]).
