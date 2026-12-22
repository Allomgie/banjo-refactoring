# Plan: `bt_game_content::subsystems::minigame::tower_of_tragedy`, the quiz's state (from `su/quiz.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `multiplayer_active` → `in_multiplayer`.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-6 (2026-12-22):** aligned to main `29b3c97`: U6 renames main's 0x6B6 to `GameFlag::QUIZ_RUNNING` and moves 0x441 to `GameFlag::QUIZ_WON` (D-W5-84), `suquiz_entrypoint_27` is the body of main's up-call `MinigameWorld::resume_quiz`, the callees' main items are in §5. Record: `claude-workspace/wave5/coord/plancheck/PC_5c-6.md`.

The group's progress note, cut and open questions are in `minigame.md`.
This is the first of four plans of the Tower of Tragedy: the quiz's
state (this one, U6), the host's parts (U7, `tower_of_tragedy_host.md`),
the show (U8, `_show.md`) and the other kinds (U9, `_parts.md`). The
types all four share are declared here.

## 1. Summary

`su/quiz.c` keeps what the quiz's kinds share: who has buzzed, which
contestant the game lets buzz by itself and whether it will answer
right (drawn per phase from chance tables by the round and the sisters'
skill), the round's clock on the display, which pad plays which
contestant, the quiz's progress in game flags (the round, won, a
sister out), the scene of a special question, and the contestants'
voices.

The shape: the heap block becomes `Quiz`, an owned value in the
module's content state (`Content::minigames.tower_of_tragedy.quiz:
Option<Box<Quiz>>`); the 33 functions are free functions of the content
over `W: QuizWorld` in `tower_of_tragedy/quiz.rs`, called directly by
the quiz's kinds (5-0 §3.5); the tables are typed rows of ROM content.
"A quiz runs" has two tests in the original, the game flag 0x6B6 and
the pointer: both stay.

## 2. Contract (ids C…)

"Flag": `func_800DA298(0x6B6)`. A function that reads the block without
the flag's or the pointer's test stops in the original when no block is
allocated (a read or write through NULL): the port panics (`expect`).

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_suquiz` (C19) | r `sister_skill` | for contestant 0 or 1: C6's (`func_800DA564`) | none | 3 to 6: 1; others: 0; in a later round the sisters: 2 | none | 0 to 6 | – | – |
| C2 | `func_80800074_suquiz`, `func_8080009C_suquiz` (C19) | r the chances' table | – | none | the first parameter is not read | none | phase 0 to 5, skill 0 to 2 | the table by symbol | – |
| C3 | `func_808000C4_suquiz` (C4) | – | `func_80015E80(pad)` | none | the second of the six numbers equal to 1 | none | pads -1 to 3 | – | – |
| C4 | `suquiz_entrypoint_0` (the host's first update) | w flag, the block (zeroed), players, skills | `func_800DA544(0x6B6)`; `heap_alloc(0x38)` when there is no block; `func_800D3948`; multiplayer: C21 for 3 and 4, `_gcstatusDll_entrypoint_11` before each of 5 and 6; else C21 for 0, 1, 2 and `func_800DC298(0.5)` | none | – | none | – | the served heap; a kept block is zeroed again | – |
| C5 | `suquiz_entrypoint_1` (the host's and the remote display's update) | r/w clock, running, elapsed, buzzed | `func_800D9004`; with a block: `func_800D3948`, and with the clock running `_gcstatusDll_entrypoint_17`; clock runs: expired → `func_800C3F48`; `func_800D2498(0x117, clock, 0)`; nobody buzzed: `func_800D3948`, per contestant of the mode ascending, unless barred: C16 (flag), C15 (flag), C15 again, C3; any: `func_800DC128(0, count)`; still nobody and the delay is over: the scripted one; `func_800DB9B0` and, in a cutscene with someone buzzed, C28 | the clock is converted for the display **after** its store and the running byte's: stops for 2^31 or more | the buzzed byte against -1 | none | clock around 0 and the frame's delta | – | – |
| C6 | `suquiz_entrypoint_4` (20 calls of the kinds) | – | `func_800DA564(0x442, 3)` | none | counter 2, 3, 4 → 1, 2, 3; others 0 | none | counter 0 to 7 | – | – |
| C7 | `suquiz_entrypoint_2` (the host) | w flag, the block | with a block: `func_800DA524(0x6B6)`, `heap_free` | none | – | – | – | the free | – |
| C8 | `suquiz_entrypoint_3` (the host) | – | `func_800DA298(0x441)`; no: `func_800DA298(0x6E3)`; yes: `func_800DA524(0x6E3)`, `func_800DA524(0x6EB)`; no: `func_800DA564(0x442, 3)` | none | counter 4 → 6; 5 to 7 → 0 | none | – | – | – |
| C9 | `suquiz_entrypoint_5`, `suquiz_entrypoint_6`, `suquiz_entrypoint_7`, `suquiz_entrypoint_15`, `suquiz_entrypoint_16`; `suquiz_entrypoint_10` (C15), `suquiz_entrypoint_11` (C16) | r buzzed; phase; scripted right; clock; players | the flag; C16: the flag, then C15 with the flag again | none | without the flag: no, -1, 6, 0, yes, 0, no; `_6` and `_15` answer the signed byte, `_7` the unsigned byte, `_10` the signed byte of the contestant | none | contestant 0 to 6 | – | `_15`'s parameter is not read |
| C10 | `suquiz_entrypoint_8` (the host, the display) | r the phase times | C6's | none | – | none | phase 0 to 5 | the table by symbol | – |
| C11 | `suquiz_entrypoint_9` (the kinds), `suquiz_entrypoint_17` | – | for 1 `func_800DA298(0x582)`, for 0 `func_800DA298(0x583)`; `_17`: `func_800DA298(0x6E3)` | none | other contestants: no, without a call | none | 0 to 6 | – | – |
| C12 | `suquiz_entrypoint_12` (the host) [D: declared without a result; the caller tests it] | r the rounds' table | C6's, `func_800DC298(chance)` | none | – | none | – | – | – |
| C13 | `suquiz_entrypoint_13`, `suquiz_entrypoint_14` (the display), `suquiz_entrypoint_22` (the host), `suquiz_entrypoint_26` (the display) | r/w the camera's two vectors; r scene node | – | none | – | none | – | – | – |
| C14 | `suquiz_entrypoint_18` (the host) | – | 0: `func_800DA524(0x441)`, `func_800DA7A8(0x442, 0, 3)`; 1 to 3: the same with the step, then `_gcfrontend_entrypoint_9` (three entries); 4: `func_800DA544(0x441)`, the counter 4, `_gcfrontend_entrypoint_9` | none | other steps: nothing | none | 0 to 5 | – | – |
| C19 | `suquiz_entrypoint_19` (the host) | w scripted, buzzed, barred, delay, scripted right, elapsed, phase | first the phase's resets; then for the phases 0, 1, 2, 4: `func_800D3948`; per contestant of the mode ascending, unless barred: C11 (a flag for 0 and 1), C16 (the flag, C15's flag), C1 (the counter for 0 and 1), C2, `func_800DC0C0`; at the first whose draw is at most its chance: C6's, `func_800DC178(earliest, limit less a constant)` (C6's again between the two operands), C2, `func_800DC0C0`, and the loop ends | none | the phase is stored as its low byte; phases 3 and 5 only store | none | phase 0 to 5 | the random stream's state | – |
| C20 | `suquiz_entrypoint_20` (the host) | – | 1: `func_800DA544(0x582)`; 0: `func_800DA544(0x583)` | none | others: nothing | – | 0 to 6 | – | – |
| C21 | `suquiz_entrypoint_21` (C4, the contestant) | w players | – | none | the low byte is stored; the contestant indexes without a test | truncates | contestant 0 to 6; player -1 to 3 | – | – |
| C23 | `suquiz_entrypoint_23` (the host) | w clock, running | `func_800D3948`; yes: `_gcstatusDll_entrypoint_17` (minutes to seconds); no: C6's and the round's row | none (an integer to a float) | – | – | – | – | – |
| C24 | `suquiz_entrypoint_24` (the host) | w scene node | `func_800DA544(0x6E3)`, `func_800DA524(0x6EB)`, `_glcutDll_entrypoint_6(map, 0x8A)` | none | the node's low 16 bits | truncates | – | – | – |
| C25 | `suquiz_entrypoint_25` (the display) | – | `func_800DA298(0x6EB)`; no: `_glcutDll_entrypoint_17`, `func_800DA544(0x6EB)` | none | – | – | – | – | – |
| C27 | `suquiz_entrypoint_27` (`su/autobaddies`, 4a group 2) | – | `func_80108474(0x217, the spawn point, 0)` | the point's conversion inside the spawn | – | – | – | – | – |
| C28 | `suquiz_entrypoint_28` (C5, the contestant, the podium) | r the voices' row | `func_800C3F48(packed)` | the pitch times a constant is converted; ROM values, cannot stop with the game's table | the third parameter is not read | the packing masks and shifts | voice 0 to 3, contestant 0 to 6 | – | – |

(C15 and C16 are the rows of `_10` and `_11` in C9; C17 is `_17` in
C11; C18 is C14; C22 and C26 are in C13: the numbers follow the entry
points.) No exception to O6 or O7. O9's input for C5: a running clock
of 3.0e9.

## 3. State (ids T…)

| Symbol | Class | Becomes |
|---|---|---|
| `D_80127614` (a pointer in core2's bss; the block of 0x38 bytes on the heap) | game state | `TowerOfTragedy::quiz: Option<Box<Quiz>>` (D-20) |
| game flags 0x6B6, 0x441, 0x442 (three bits), 0x582, 0x583, 0x6E3, 0x6EB | state of `subsystems::progress` | `GameFlag` constants (5-0 T8). `QUIZ_RUNNING` (0x6B6), `QUIZ_WON` (0x441), `QUIZ_PROGRESS` (0x442), `SECOND_SISTER_OUT`, `FIRST_SISTER_OUT`, `QUESTION_SCENE_PENDING`, `QUESTION_SCENE_ENDED` (the names of `gameflags.h` hold where it has them). **Plan check 5c-6 (Q-PC6-1, -2, D-W5-84):** 0x6B6 is on main as `GameFlag::HEALTH_DISPLAY_SUPPRESSED`: U6 renames it to `QUIZ_RUNNING` and replaces the three private constants (`ui.rs` `HEALTH_DISPLAY_SUPPRESSED`, `PAUSE_BY_ANY_PAD`; `auto_spawn.rs` `QUIZ_FLAG`) by it; 0x441 is on main as `world::transit::map_exits::CAULDRON_KEEP_REDIRECT`: U6 moves it to `GameFlag::QUIZ_WON` and `map_exits` uses it; 0x6E3 has only a private name on main (`ui.rs` `PAUSE_BY_ANY_PAD_WITHDRAWN`), the others are new |
| `D_80800F70_suquiz` with `D_80800F74_suquiz` (read as pairs with a stride of eight bytes) | initialised data | `QuizData::rounds: [RoundRow; 4]` |
| `D_80800F90_suquiz` / `D_80800F94_suquiz` | initialised data | `QuizData::phase_times` |
| `D_80801050_suquiz` / `D_80801054_suquiz` | initialised data | `QuizData::chances` |
| `D_808010FC_suquiz` | initialised data | `QuizData::voices` |
| `D_808010F0_suquiz` | initialised data | `QuizData::display_spawn_point` |
| `D_808010E0_suquiz` (four words copied into a local list) | dropped: every element of the list that is read was written by the loop before (the copy is not observable) | – |

The loader (`bt_game`) reads the tables from the overlay's data at
start-up (K6).

## 4. Types (ids T-Q…)

Compiled in `workers/p5/g5c6/src/tot/mod.rs` (the declaration of
record). In brief:

```rust
pub const HOST: ActorId = ActorId(0x528);  // CONTESTANT 0x529, PODIUM 0x52B, DROP 0x52C, LIGHT 0x52E,
                                           // EXIT_DOOR 0x4CD, REMOTE_DISPLAY 0x217 (into `actor_ids`)
pub struct Contestant(pub i8);     // T-Q1 [O2]: FIRST_SISTER 0, SECOND_SISTER 1, BANJO 2, FIRST_PLAYER 3 .. LAST_PLAYER 6
pub const CONTESTANTS: usize = 7;
pub struct QuizPhase(pub u8);      // T-Q2 [O2]: SCENE 0, QUESTION_RESUMED 1, QUESTION 2, ANSWERING 3,
                                   //            SECOND_CHANCE 4, SECOND_ANSWERING 5; NOT_RUNNING 6
pub enum Round { First = 0, Second = 1, Final = 2, Won = 3 }                       // T-Q3
pub enum Resume { Opening = 0, FirstRound = 1, SecondRound = 2, FinalRound = 3,
                  Won = 4, AfterQuestionScene = 5, Over = 6 }                      // T-Q4
pub enum Voice { Buzz = 0, Right = 1, Wrong = 2, Squashed = 3 }                    // T-Q5
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quiz {                  // T-Q6, 0x38 bytes
    pub camera_position: Vec3,     // +0x00
    pub camera_rotation: Vec3,     // +0x0C
    pub buzz_delay: f32,           // +0x18
    pub elapsed: f32,              // +0x1C
    pub clock: f32,                // +0x20
    pub clock_running: bool,       // +0x24 [O1: written 0 and 1, only tested]
    pub phase: QuizPhase,          // +0x25
    pub scripted: i8,              // +0x26 [O4: -1 nobody; raw, read through scripted()]
    pub scripted_right: i8,        // +0x27 [O1: a getter answers the byte]
    pub buzzed: i8,                // +0x28 [O4, as scripted]
    pub barred: i8,                // +0x29 [O4]
    pub players: [i8; CONTESTANTS],// +0x2A [O5: handed on as it is; -1 none]
    pub sister_skill: [u8; 2],     // +0x31
    pub scene_node: i16,           // +0x34
}
pub struct RoundRow { pub clock_seconds: f32, pub special_question_chance: f32 }   // T-Q7
pub struct PhaseTimes { pub earliest_buzz: f32, pub limit: f32 }                   // T-Q8
pub struct Chances { pub buzz: f32, pub right: f32 }                               // T-Q9
pub struct VoiceCue { pub sound: i32, pub pitch: f32, pub volume: i32 }            // T-Q10
pub struct ContestantRow { /* U7 */ }                                              // T-Q11
pub struct QuizData { rounds, phase_times, chances, voices, display_spawn_point,
                      contestants, host: HostData, parts: PartsData, show: ShowData } // T-Q12
pub struct TowerOfTragedy { pub quiz: Option<Box<Quiz>>, pub data: QuizData }      // T-Q13 [O4]
```

- The three contestants of the block (`scripted`, `buzzed`, `barred`)
  stay signed bytes: C4 zeroes the block, so a fresh quiz names
  contestant 0 in all three until the first phase begins, and `Default`
  must be that block. The code reads them through `Quiz::scripted()`,
  `buzzed()`, `barred()` -> `Option<Contestant>` (one test, against -1).
- `Round` and `Resume` are enums: the two functions compute exactly
  these values from the flags [O2]; the adapter compares `as i32`.
- `Contestant` is a newtype: the value is the actor's variant, set by
  the placement.
- The bytes at +0x33 and +0x36 no code names are not fields; the adapter
  writes zeros for a block C4 made (it zeroes the block) and keeps them
  otherwise.
- Catalogue: `Quiz` (origin `D_80127614`, alias `QuizState`),
  `QuizData` and its rows (aliases `QRow`, `QPair`, `QuizPackedColor27`,
  `Broad50QuizList` for the dropped template), `Contestant`,
  `QuizPhase`, `Round`, `Resume`, `Voice`.

## 5. Functions (ids F-Q…)

All in `quiz` (`tower_of_tragedy/quiz.rs`), `W: QuizWorld`, the world
first.

| Id | Original | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F-Q1 | `func_80800000_suquiz` | `skill_of(world, contestant: Contestant) -> usize` (private) | ported | C1 | fixed |
| F-Q2 | `func_80800074_suquiz`, `func_8080009C_suquiz` | `chances(data: &QuizData, phase: QuizPhase, skill: usize) -> Chances` (private) | merged: the two read the two halves of one row [O14: a row, by value] | C2 | fixed |
| F-Q3 | `func_808000C4_suquiz` | `pressed_buzzer(world, player: i32) -> bool` (private) | ported | C3 | fixed |
| F-Q4 | `suquiz_entrypoint_0` | `begin(world)` | ported | C4 | fixed |
| F-Q5 | `suquiz_entrypoint_1` | `update(world)` | ported | C5 | fixed |
| F-Q6 | `suquiz_entrypoint_2` | `end(world)` | ported | C7 | fixed |
| F-Q7 | `suquiz_entrypoint_3` | `resume(world) -> Resume` | ported | C8 | fixed |
| F-Q8 | `suquiz_entrypoint_4` | `round(world) -> Round` | ported | C6 | fixed |
| F-Q9 | `suquiz_entrypoint_5` | `someone_buzzed(world) -> bool` | ported | C9 | fixed |
| F-Q10 | `suquiz_entrypoint_6` | `buzzed(world) -> Option<Contestant>` | ported [O4] | C9 | fixed |
| F-Q11 | `suquiz_entrypoint_7` | `phase(world) -> QuizPhase` | ported | C9 | fixed |
| F-Q12 | `suquiz_entrypoint_8` | `phase_limit(world, phase: QuizPhase) -> f32` | ported | C10 | fixed |
| F-Q13 | `suquiz_entrypoint_9` | `is_out(world, contestant) -> bool` | ported | C11 | fixed |
| F-Q14 | `suquiz_entrypoint_10` | `player_of(world, contestant) -> i32` | ported [O5] | C9 | fixed |
| F-Q15 | `suquiz_entrypoint_11` | `is_played(world, contestant) -> bool` | ported | C9 | fixed |
| F-Q16 | `suquiz_entrypoint_12` | `draw_special_question(world) -> bool` | ported | C12 | fixed |
| F-Q17 | `suquiz_entrypoint_13` | `camera_position(world: &W) -> Vec3` | ported [O6] | C13 | fixed |
| F-Q18 | `suquiz_entrypoint_14` | `camera_rotation(world: &W) -> Vec3` | ported [O6] | C13 | fixed |
| F-Q19 | `suquiz_entrypoint_15` | `scripted_right(world) -> i8` | ported; the unread parameter is not ported | C9 | fixed |
| F-Q20 | `suquiz_entrypoint_16` | `clock_expired(world) -> bool` | ported | C9 | fixed |
| F-Q21 | `suquiz_entrypoint_17` | `question_scene_pending(world) -> bool` | ported | C11 | fixed |
| F-Q22 | `suquiz_entrypoint_18` | `set_progress(world, step: u32)` | ported | C14 | fixed |
| F-Q23 | `suquiz_entrypoint_19` | `begin_phase(world, phase: QuizPhase)` | ported | C19 | fixed |
| F-Q24 | `suquiz_entrypoint_20` | `put_out(world, contestant)` | ported | C20 | fixed |
| F-Q25 | `suquiz_entrypoint_21` | `set_player(world, contestant, player: u32)` | ported | C21 | fixed |
| F-Q26 | `suquiz_entrypoint_22` | `set_camera(world, position: &Vec3, rotation: &Vec3)` | ported | C13 | fixed |
| F-Q27 | `suquiz_entrypoint_23` | `start_clock(world)` | ported | C23 | fixed |
| F-Q28 | `suquiz_entrypoint_24` | `start_question_scene(world, scene_map: MapId, node: u32)` | ported | C24 | fixed |
| F-Q29 | `suquiz_entrypoint_25` | `end_question_scene(world)` | ported | C25 | fixed |
| F-Q30 | `suquiz_entrypoint_26` | `scene_node(world: &W) -> i16` | ported | C13 | fixed |
| F-Q31 | `suquiz_entrypoint_27` | `spawn_remote_display(world)` (plan check 5c-6: the body of main's up-call `MinigameWorld::resume_quiz`, which `actors::framework::auto_spawn::resume_quiz` calls; main's name stays, Q-PC6-3, D-W5-84) | ported | C27 | fixed |
| F-Q32 | `suquiz_entrypoint_28` | `speak(world, voice: Voice, contestant: Contestant)` | ported; the unread third parameter is not ported | C28 | fixed |
| F-Q33 | – | `Quiz::scripted`, `buzzed`, `barred` -> `Option<Contestant>`; `Contestant::all(multiplayer: bool)` (the range of a mode, ascending) | views | – | fixed |

33 originals: 32 ported items, 2 merged into one (F-Q2). `phase`
answers `QuizPhase::NOT_RUNNING` without the flag; `player_of` answers 0
without the flag and the pad or -1 with it; `clock_expired` answers
`true` without the flag. `spawn_remote_display` is called by the core
(`su/autobaddies`, 4a group 2: main's `auto_spawn::resume_quiz` calls
`MinigameWorld::resume_quiz`, which exists on main): an up-call of the
core into the content, which `bt_game` wires (its forwarding stub's
`not_ported!` for `_suquiz_entrypoint_27` becomes the call of this
function).

**Bundle → narrow trait (erratum above; plan check 5c-6):**
`QuizServices: ActorWorld + ContentWorld`, bundle `QuizWorld`, one
method per callee below whose bound lies outside `ActorWorld`; the
Tower of Tragedy's kinds (U7 to U9) take it as a supertrait of their own
services traits. The list it replaces: `ActorWorld + ContentWorld +
ProgressWorld + SessionWorld + CutsceneWorld + UiWorld + EngineWorld +
SoundWorld + FrameworkWorld`.

**Main's names (plan check 5c-6, 2026-12-22, main `29b3c97`).** Every
callee is on main (paths below `bt_game_core` unless a crate is named):

- `func_800DA298`, `func_800DA544`, `func_800DA524`, `func_800DA564`, `func_800DA7A8` → `ProgressWorld::{progress_flag, set_progress_flag, clear_progress_flag, progress_counter(first, bits), set_progress_counter(first, value, bits)}` (the methods over `subsystems::progress`'s `get`, `set`, `clear`, `counter`, `set_counter`).
- `func_800D3948` `multiplayer_active` → `session::SessionWorld::in_multiplayer`; `_gcstatusDll_entrypoint_11` → `player_count`; `_gcstatusDll_entrypoint_17` → `time_limit`; `_gcfrontend_entrypoint_9` `unlock_replay_entry` → `SessionWorld::unlock_frontend_entry(entry: i32)`.
- `func_800D2498` → `subsystems::ui::show_counter(world, item: HudItem, value: u32, extra: u32)`; `HudItem(0x117)` has no constant on main (this unit adds `QUIZ_ROUND_CLOCK`, §8).
- `func_800D9004` → `bt_core::time`'s `unclamped_delta()`; `func_80015E80` → `bt_input::controller`'s `face_and_c_hold_frames(pad) -> [i32; 6]`; `func_800DC0C0`, `func_800DC128`, `func_800DC178`, `func_800DC298` → `bt_core::math::rng`'s `next_unit`, `next_int_in(lo, hi)`, `next_float_in(lo, hi)`, `chance(chance) -> bool`.
- `func_800C3F48` → `bt_audio::sfx`'s `play_packed(packed)`.
- `func_800DB9B0` → `subsystems::cutscene::in_cutscene(world) -> bool`; `_glcutDll_entrypoint_6`, `_17` → `subsystems::cutscene::director::{start_cutscene(world, cutscene_map: MapId, cutscene: i32), end_cutscene(world)}`.
- `func_80108474` → `actors::framework::spawn::spawn_at_point` (`W: ActorWorld`).

## 6. The cut

`tower_of_tragedy.rs` (the module's root): the actor ids, `Contestant`,
the enums, `Quiz`, the data structs, `TowerOfTragedy`, `QuizWorld`, the
family's list of kinds for the registry (K7; the minigames' first group
declares `MinigamesWorld`). `tower_of_tragedy/quiz.rs`: the 33
functions, in the original's order.

Local hunks outside the module (D-W5-84): `subsystems/progress.rs`
(`HEALTH_DISPLAY_SUPPRESSED` → `QUIZ_RUNNING`, the new `QUIZ_WON`),
`subsystems/ui.rs` and `actors/framework/auto_spawn.rs` (their private
0x6B6 constants replaced by `GameFlag::QUIZ_RUNNING`),
`world/transit/map_exits.rs` (`CAULDRON_KEEP_REDIRECT` replaced by
`GameFlag::QUIZ_WON`).

- `begin_phase` (70 lines of C) is cut into the phase's resets (a
  `match` on the phase) and a private `draw_scripted_buzzer(world, phase)
  -> Option<(Contestant, f32, bool)>` that runs the loop and answers the
  contestant, the delay and whether it answers right; the entry point
  stores the three and then `elapsed` and the phase.
- `update` (55 lines) keeps its three parts in order: the clock, the
  buzz of a pad, the scripted buzz and the voice; a private
  `pads_that_buzzed(world) -> (count, [i8; 4])` for the loop is
  preferred.
- The packing of a sound word (C28) is the same expression as in other
  kinds (the game select has it twice): use `bt_audio`'s constructor of
  a packed sound if `sfx.rs` has one, else a private `packed(cue:
  &VoiceCue) -> u32`; 5c-6 does not declare a shared one.

## 7. Idioms

- The getters nest (C16 calls the flag and then C15, which asks the flag
  again): keep the calls, since each flag read is a stub call of the
  log. `update` calls `player_of` a second time for the pad.
- C19's loop reuses its end variable for the round (a decompiler's
  artefact with no effect: the loop ends there): `round(world)` is called
  twice in a row for the two operands of the delay; keep both calls and
  their order (first operand first).
- C5: "the contestants of the mode in ascending order whose pad
  pressed the buzzer, one of them drawn at random"; the draw happens only
  when there is at least one.
- C8 and C6 are `match`es on the counter with the listed values and a
  last arm for the rest.
- C4: the block is zeroed whether it was just made or kept; write
  `*quiz = Quiz::default()`.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `QuizState.buzz_delay`, `.elapsed`, +0x20, +0x24, `.round`, `.unk_26`, `.unk_27`, `.buzzed`, `.last_buzzed`, +0x2A, +0x31, +0x34 | `buzz_delay`, `elapsed`, `clock`, `clock_running`, `phase`, `scripted`, `scripted_right`, `buzzed`, `barred`, `players`, `sister_skill`, `scene_node` |
| "round" of entry points 8 and 19 | the **phase** (N17's word for a stretch between dialogs fits) |
| the value of entry point 4 | the **round** |
| contestant 0 to 6 | `Contestant` and its constants |
| the entry points | §5 |
| counter 0x117 | `HudItem` constant `QUIZ_ROUND_CLOCK` |

Vocabulary of the four plans: the **quiz** (this state), the **show**
(the host's sequence), the **host**, a **contestant**, its **podium**,
the **drop**, to **buzz**, the **scripted** contestant (the one the game
lets buzz), a **round**, a **phase**, the **second chance**, a question's
**scene**, the **clock**.

## 9. For the specification and the adapter

- State: the pointer `D_80127614` as a state word that refers to a block
  object of 0x38 bytes (or NULL), with the layout of §4; the three
  contestant bytes with -1, 0, 2, 6, 8; `phase` 0 to 7; the running byte
  0 and 1; `scripted_right` 0, 1, 2; `players` -1 to 3.
- The flag's stub is `"random_bool"`, the same in all its calls of a
  case; with the flag set and the pointer NULL the original stops with a
  bad address and the port panics: both are in the cases.
- C5: clock at 0, just above the delta, the delta, 3.0e9; delay equal
  to, just below and just above the elapsed time after the step (the
  comparison is "delay at most elapsed"); the pads' stub answers 1 or
  not for all (a stub's value per case), so "one of several" is the
  random draw over all that play: fix the players' bytes to choose who
  plays.
- C19: the chances are ROM content; the draws come from the seed. To
  reach both sides of "draw at most the chance" with the game's table,
  the cases vary the seed; a second specification file fixes a seed for
  each side per phase if the mutation check shows a gap
  (`begin_phase_fixed.toml`).
- C8, C6: the counter's stub 0 to 7.
- Tables: `[[rom]]` by symbol; the adapter maps them into `QuizData`.
- Unit tests: `Quiz::default()` maps to the zeroed block; `Contestant::
  all`.
- Runner: a state word that is a pointer to a heap block which the
  function may free (C7) or allocate (C4): the served heap covers both
  (I11).

## 10. Considered and rejected

- **`Option<Contestant>` fields for `scripted`, `buzzed`, `barred`:**
  the zeroed block is "contestant 0", not "nobody"; a derived `Default`
  would differ.
- **The quiz as a field of the host's state:** the block is a global
  that the remote display, the contestants and the core's spawner read,
  and it outlives the host's actor across the scene's change of map.
- **Folding the flag into `quiz.is_some()`:** two tests that can
  disagree (C7 clears the flag only with a block; the getters trust the
  flag).
- **`QuizPhase` as an enum:** the phase is stored as it comes and handed
  out as a byte; 3 and 5 have no case in the resets.
- **`scripted_right: bool`, `player_of -> Option<PlayerSlot>`:** O1 and
  O5 (the byte and the pad number are handed on as they are; `player_of`
  answers 0 without a quiz, which is also a pad).
- **`MinigameWorld` methods for the quiz:** content calls content
  directly; nothing outside the content but `su/autobaddies` calls it.

## 11. Open questions

Q-5c6-8 (contestant 0 to 6), Q-5c6-9 (the sisters' names) of
`minigame.md`. The plan check's Q-PC6-1 (0x6B6), Q-PC6-2 (0x441) and
Q-PC6-3 (`resume_quiz`), also in `minigame.md` §11:
**Answered (provisional, D-W5-84, 2026-12-22):** U6 renames 0x6B6 to
`GameFlag::QUIZ_RUNNING` and replaces the three private constants; U6
moves 0x441 to `GameFlag::QUIZ_WON`, `map_exits` uses it; main's
`MinigameWorld::resume_quiz` stays, its body is `spawn_remote_display`.

## 12. Checks

- [x] All 33 functions read in full; each once in §5.
- [x] Contract complete (rows grouped where functions share one);
      stop points and wraps filled; O9's input for C5.
- [x] Thresholds: the clock's end, the delay's comparison, the chances
      (§9).
- [x] Tables as typed rows [O14]; no pointer kept.
- [x] Sets, flags and sentinels cite O1, O2, O4, O5.
- [x] No `&mut` output (the two vectors are returned).
- [x] No duplicate type (grep of the crates and `types.toml` for
      `Quiz`, `Contestant`).
- [x] `begin_phase` and `update` have their helpers; at most three
      parameters.
- [x] Names; ROM content; no values, bodies, C.
- [x] Compiled in the scratch crate.
- [ ] Not checked: [D] of C12 against the assembly; which sister is
      contestant 0; whether `bt_audio` has a constructor for a packed
      sound word.
