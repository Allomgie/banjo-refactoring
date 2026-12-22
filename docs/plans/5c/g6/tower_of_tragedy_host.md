# Plan: `bt_game_content::subsystems::minigame::tower_of_tragedy`, the host's parts (from `ch/quiz.c`: 52 of its first 54 functions; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-6 (2026-12-22):** aligned to main `29b3c97` (the option menu's, the camera's and the pod's names in §5); U7 adds `OptionMenuAt::KindState` and `KindState::option_menu` for the heap menu (PC_5c-6 M2, D-W5-85). Record: `claude-workspace/wave5/coord/plancheck/PC_5c-6.md`.

The group's progress note, cut and open questions are in `minigame.md`;
the Tower of Tragedy's shared types and vocabulary are in
`tower_of_tragedy.md` (U6).

## 1. Summary

What the quiz's host (actor 0x528) is made of, without its state
machine: the contestants' rows (models, scales, animation tables), the
**answer menu** (an option menu of three answers with a cursor a pad or
the game moves), the **questions** (drawing one that was not asked,
shuffling its answers, finding the right one and a special question's
scene in the text asset), the host's **camera** (a pod camera moved
between camera nodes by presets: cut, glide or swing), the phase's
**clock** with its ticks, and the **scores** with the searches for the
lowest and the highest.

The shape: one state struct `Host` in the host's data block 0 (0xD4
bytes) with the camera as a sub-struct, a small `HostLocal` in the local
block; the 52 functions are free functions over `W: HostWorld` (or over
`&Host` / `&mut Host` where they touch only the block), in four files by
part. The option menu is 4d's `OptionMenu` record, owned by `Host`
(R-object); the world functions reach it as `OptionMenuAt::Block { owner:
the host, block: 0 }`, which 4d L4 resolves through `Host`'s
`KindState::option_menu()` (P1-15). The show (U8) and the other kinds (U9) call these functions
directly.

## 2. Contract (ids C…)

"Chain": the pod camera of the pane being drawn, asked for anew by every
function that needs it: `func_800A89F8`, `func_800A9478`,
`func_800F5EF8`; "pod": the chain and `func_80110024`. "Block": the
host's `func_80100094(actor, 0)`, in the port an accessor's short borrow
(no stub; not listed).

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_chquiz` (the contestant) | r the row | for contestant 2: `func_8009EA2C` (a dragon: another model, a literal of the code) | none | the contestant indexes without a test | none | 0 to 6 | the table by symbol | – |
| C2 | `func_80800070_chquiz`, `func_8080008C_chquiz`, `func_808000A8_chquiz`, `func_808000C4_chquiz`, `func_808000E0_chquiz` (the contestant, the podium) | r the row | – | none | as C1 | none | 0 to 6 | `800C4`'s pointer as a table reference [O14] | – |
| C3 | `func_808000FC_chquiz` (C7) | w `menu` | `_gcnewoption_entrypoint_2` twice (the size: dropped), `heap_alloc`, `_5(menu, the menu's hook, 0, question, marker)`, `_40`, `_8(3)`, `_9(3)`, `_10(2)`, `_32(portrait)`, `_14(0, 0, 0, 0.0)`, `_28`, `_25(0)`, `_26(0)`, `_11` | none | – | – | question: a text id | the menu as a heap object | – |
| C4 | `func_80800218_chquiz` (U8's menu event 0) | r `answer_order` | `_gcnewoption_entrypoint_30(menu, texts)`; per option `_12(menu, i, order[i] + 10)` | none | – | the value is stored as 16 bits | – | the texts' row by symbol | – |
| C5 | `func_80800298_chquiz` (update), `func_808002F0_chquiz` (draw) | r `menu`, `menu_shown` | with a menu that is shown: `_gcnewoption_entrypoint_0(menu)`; `_1(menu, gfx)` | none | – | – | – | – | – |
| C7 | `func_8080034C_chquiz` (U8) | r/w `menu`, `menu_mode`, `menu_shown` | mode stored 0: for a new mode 0 nothing at all; else C3 with C17's question. Then by mode: 0: `_37(menu, 1)` if there is a menu; 1: `_46(-1)`; 2: `_25(1)`, `_26(1)`, `_29(1)`, the quiz's `buzzed` and `player_of`, `_46(player)`, `_44(1)`, `_41(0)`; 3: `_25(1)`, `_26(0)`, `_29(0)`, `_46(-1)`, `_44(0)`, with a struck answer `_43(struck, 0)`, `_13(struck, colours)`; 4: `_26(1)`, `_29(1)`, `_41(1 if the struck answer is option 0, else 0)`, `buzzed`, `player_of`, `_46(player)`. Then the mode is stored | none | the mode's low byte is stored whatever it is; "a menu exists" is read from the stored mode, not the pointer | – | mode 0 to 4 | – | – |
| C8 | `func_80800728_chquiz` (U8) | r the quiz, `struck_answer` | C28; the quiz's `scripted_right`; when wrong: `func_800DC128(0, 3)`, and again while the drawn option is the right or the struck one; `_gcnewoption_entrypoint_41(menu, option)`; `_26(menu, 1)` | none | the second parameter is not read | – | – | the candidates' template by symbol | the number of draws follows the seed |
| C9 | `func_808008B0_chquiz`, `func_808008D4_chquiz` (U8) | w `menu_shown`; `menu`, `menu_mode` | destroy, with a menu: `_gcnewoption_entrypoint_7`, `heap_free` | none | – | – | – | the free | – |
| C10 | `func_80800944_chquiz`, `func_808009D8_chquiz` (C12) | r/w the two bit sets | C14's (no call) | none | a question of neither catalogue: no, nothing | the bit's index is the question less the catalogue's first | questions of both catalogues and outside | – | – |
| C12 | `func_80800A70_chquiz` (U8) | w `answer_order`, the bit sets, `struck_answer`, `question` | C15 (three draws); the quiz's `draw_special_question` (the counter, a draw); then `func_800DC128(first, last + 1)` until a question is not asked; after as many asked draws as the catalogue has questions less one: C13 | none | the countdown goes on below zero | the countdown wraps only after 2^31 draws | – | the random stream | – |
| C13 | `func_80800C24_chquiz` (C12, U8's first update) | w the bit sets | – | none | clears 30 and 17 bytes: the eighteenth byte of the special set (its last question's bit) stays (G) | – | – | – | – |
| C14 | `func_80800B90_chquiz` (C10, U8), `func_80800B6C_chquiz`, `func_80800BD4_chquiz`, `func_80800C00_chquiz`, `func_80800E38_chquiz` | r/w `question`, `struck_answer`, `answer_order` | – | none | `E38` indexes without a test | – | option 0 to 2 | – | – |
| C15 | `func_80800DA8_chquiz` (C12) | w `answer_order` | `func_800DC128(0, 3)` three times | none | – | – | – | – | – |
| C16 | `func_80800C8C_chquiz` (C17a) | – | – | none | reads at least one character; ends at a comma or the text's end | the number wraps as 32 bits and is answered as 16 | digits | – | – |
| C17a | `func_80800CE8_chquiz` (U8's update) | r `question` | `_gldbstring_entrypoint_0(0, question)`, `_gldbstring_entrypoint_2(question)` | none | walks the asset's commands to the first 0x8E; no test for the asset's end | – | the special questions' assets | the asset from the developer's ROM (I9, `ids`) | – |
| C17 | `func_80800E44_chquiz` (C8, U8) | r `question`, `answer_order` | `_gldbstring_entrypoint_0(0, question)`, `_gldbstring_entrypoint_2(question)` | none | walks to the first 0x8D; answers 3 when no option shows the answer | – | every question's asset | as C17a | – |
| C18 | `func_80800EF4_chquiz` (C22) | – | `func_800A5800(node)`, `_cadbfunc_entrypoint_0`, `_cadbfunc_entrypoint_2` | none | – | – | – | two out vectors | – |
| C19 | `func_80800F34_chquiz` (U8, message "activated") | w movement, node | the chain; `_ncpod_entrypoint_16(camera, marker, 0x2C, 0x804)`; `func_80110024`, `_ncpod_entrypoint_12(pod, 0)`; C23; `func_8010FD88(camera)` | C23's | – | – | – | – | – |
| C20 | `func_80800FBC_chquiz` (U8's on remove) | – | the chain; `_ncpod_entrypoint_18(camera)`; equal to the quiz's shot set: `_ncpod_entrypoint_17(camera, 0)` | none | – | – | – | – | – |
| C21 | `func_8080100C_chquiz` (U8, 45 calls) | r the preset's row | C22 | none | the preset indexes without a test | – | 0 to 0x25 | the table by symbol | – |
| C22 | `func_80801058_chquiz` (C21, U8) | r/w the camera | the pod; `_ncpod_entrypoint_13(pod)`: yes: `func_8010FFB0(camera)` into the camera's place, `_ncpod_entrypoint_12(pod, 0)`; when the node differs from the camera's: C18 into the goal | none | group and shot index the nodes' table without a test | – | group 0 to 2, shot 0 to 9, movement 0 to 2 | – | – |
| C23 | `func_80801170_chquiz` (C19, U8's update) | r/w the camera | `func_800D90A4(&remaining)`, the eased progress, the pod; unless a shot runs: `_ncpod_entrypoint_10(pod)` and, if it is not the quiz's field of view, `_9(pod, a step towards it)`; by movement: cut, glide, swing: the pose, `_ncpod_entrypoint_8(pod, position, rotation)`; when the timer ended and the camera moved: arrived, the start becomes the goal | none (float arithmetic only) | movements above 4: no pose, and "arrived" when the timer ends | – | remaining at 0, the frame's delta, the duration; duration 0 | – | – |
| C24 | `func_808013E0_chquiz` (U8) [D: the C has an empty `return`; the callers test the register] | r movement | – | none | – | – | – | – | – |
| C25 | `func_80801408_chquiz`, `func_80801470_chquiz`, `func_808014F8_chquiz` (U8) | w movement, the camera's place | run: the chain, `_ncpod_entrypoint_20(camera, marker, shot, flags \| 0x20)`; take back, while a shot runs: `func_800F54E4`, `func_800F5EF8`, `func_8010FFB0`, then the pod, `_ncpod_entrypoint_12(pod, 0)`; option: the pod, `_ncpod_entrypoint_15(pod, first, second)` | none | – | – | – | – | – |
| C26 | `func_80801544_chquiz` (U8) | – | – | none | answers its argument | – | – | – | – |
| C27 | `func_8080154C_chquiz` (U8) | r scores | `func_800D3948`; yes: `_gcstatusDll_entrypoint_17`; a time limit: the quiz's `clock_expired`; else `_gcstatusDll_entrypoint_18` and the four players' scores (all four are compared); no: `clock_expired` | none | – | – | – | – | – |
| C28 | `func_80801600_chquiz` (U8) | r/w clock, previous clock | with the clock running: `func_800D9004`; not expired: `func_800F13C4` twice and, when the clock passed a whole second, `func_800C3FC0`; expired: `func_800C3FC0`; `func_800D2498(0x116, clock, 0)` | the clock is converted for the display after its stores: stops for 2^31 or more | – | – | clock around 0, around a whole second | – | – |
| C29 | `func_808016F8_chquiz`, `func_80801710_chquiz`, `func_8080171C_chquiz`, `func_80801724_chquiz`, `func_80801758_chquiz`, `func_80801784_chquiz` | r/w clock, running, scores, winner | – | none | the running byte is the argument's low byte and is answered as it is; `1784` indexes without a test | – | contestant 0 to 6 | – | – |
| C30 | `func_80801760_chquiz` (U8) | w a score | – | none | the event's row of the points' table | the sum is 32-bit (`wrapping_add`) | six events; contestant 0 to 6 (the quiz's `buzzed`, which a zeroed quiz makes 0) | the points' table by symbol (its base lies 0x63 bytes before the first row) | – |
| C31 | `func_80801794_chquiz` (U8's update) | r scores, winner | `func_800D3948`; multiplayer: four `func_800D2498` (the players' counters); else `func_800DA298(0x582)` and, if clear, a counter; `func_800DA298(0x583)` and a counter; a counter for the player; the quiz's `round` and, in the final round, a fourth counter | none | the multiplayer branch switches on a truth value against 3 to 6: no case can match (dead code, G) | – | – | – | – |
| C32 | `func_80801930_chquiz` (U8) | r scores | the quiz's `is_out` per contestant 0 to 2 (a flag for 0 and 1); then for the contestants after the first lowest: `is_out` again | none | with all three out: one contestant, -1 | – | – | the out array from `Tied::who` | – |
| C33 | `func_80801A54_chquiz`, `func_80801B7C_chquiz`, `func_80801C08_chquiz` (U8) | r scores | `1B7C`: `is_out` only for a contestant whose score is below the lowest so far | none | `1C08` answers -1 for nobody | – | – | – | – |

(C6 and C11 are not used.) No exception to O6 or O7. O9's input for
C28: a running clock of 3.0e9.

## 3. State (ids T…)

| Symbol | Class | Becomes |
|---|---|---|
| the host's data block 0 (0xD4 bytes; the descriptor's size) | game state | `Host` (T-H6); the constructor makes it (`ActorInfo::data_blocks`) |
| the host's local block: +0x00, +0x04 (floats), +0x1C (the show's state) | game state | `HostLocal` (T-H7) |
| the menu on the heap (`heap_alloc` of the record's size) | game state | `Host::menu: Option<Box<OptionMenu>>` (D-20, 4d's R-object) |
| `D_80807000_chquiz` (seven rows of 0x18 bytes) | initialised data | `QuizData::contestants: [ContestantRow; 7]`; the row's pointer to an animation table (`D_80806D00` to `D_80806F80`) is an `AnimationTableRef` [O14] |
| `D_808070A8`, `D_808070B0`, `D_808070B8` | initialised data | `HostData::option_texts`, `struck_colours`, `candidate_template` |
| `D_808070C4_chquiz` (three groups of ten node numbers) | initialised data | `HostData::shot_nodes` |
| `D_808070E4_chquiz`, 38 rows of eight bytes | initialised data | `HostData::presets: Vec<CameraPreset>` |
| the six bytes at `D_808071B1_chquiz` + 0x63 (the decompilation shows them as a 39th preset row) | initialised data | `HostData::points: [i8; 6]` |
| literals: the quiz's shot set (0x2C), field of view, the questions' text ranges, the sounds | code | constants of the files |

## 4. Types (ids T-H…)

Compiled in `workers/p5/g5c6/src/tot/host.rs` (the declaration of
record, with every offset and rule). In brief:

```rust
pub struct CameraMove(pub u8);     // T-H1 [O2]: CUT 0, GLIDE 1, SWING 2, ARRIVED 3, SHOT 4
pub struct QuizCamera {            // T-H2: the block's first 0x60 bytes
    pub from_position: Vec3, pub from_rotation: Vec3,   // +0x00, +0x0C
    pub goal_position: Vec3, pub goal_rotation: Vec3,   // +0x1C, +0x28
    pub position: Vec3, pub rotation: Vec3,             // +0x38, +0x44
    pub node: i16,                                      // +0x50
    pub remaining: f32, pub duration: f32,              // +0x54, +0x58
    pub movement: CameraMove,                           // +0x5C
}
pub struct MenuMode(pub u8);       // T-H3 [O2]: NONE 0, QUESTION 1, ANSWERING 2, SECOND_CHANCE 3, SECOND_ANSWERING 4
pub const ANSWERS: usize = 3;
pub enum Catalogue { General = 0, Special = 1, Neither = 2 }                    // T-H4 [O2]
pub enum ScoreEvent { Wrong = 0x63, SecondChanceWrong = 0x64, Right = 0x65,
                      SecondChanceRight = 0x66, TimedOut = 0x67, SecondChanceTimedOut = 0x68 } // T-H5 [O2]
pub struct Host {                  // T-H6
    pub camera: QuizCamera,        // +0x00
    pub answer_order: [i8; 3],     // +0x60
    pub scores: [i32; 7],          // +0x64
    pub winner: i32,               // +0x80 [raw: only the sign is read]
    pub clock: f32, pub previous_clock: f32, pub clock_start: f32,  // +0x84, +0x88, +0x8C
    pub clock_running: u8,         // +0x90 [O1]
    pub menu: Option<Box<OptionMenu>>,   // +0x94 [O4]
    pub menu_mode: MenuMode,       // +0x98
    pub menu_shown: bool,          // +0x99 [O1: written 0 and 1, tested]
    pub asked_general: [u8; 30],   // +0x9C
    pub asked_special: [u8; 18],   // +0xBA
    pub question: i32,             // +0xCC
    pub struck_answer: i32,        // +0xD0 [O4: -1 none; raw, read through struck()]
}
pub struct HostLocal { pub think_time: f32, pub confirm_time: f32, pub show: ShowState }  // T-H7
pub struct CameraPreset { pub shot: i8, pub movement: CameraMove, pub group: i8, pub seconds: f32 } // T-H8
pub struct HostData { shot_nodes: [[i8; 10]; 3], presets: Vec<CameraPreset>, points: [i8; 6],
                      option_texts: [i16; 4], struck_colours: [i16; 4], candidate_template: [i32; 3] } // T-H9
pub struct ContestantRow { model: i32, scale: f32, podium_model: i32, podium_scale: f32,
                           animations: AnimationTableRef, buzz_time: f32 }                // T-Q11
pub struct Tied<const N: usize> { pub who: [i32; N], pub count: i32 }                     // T-H10 [O6]
```

- `impl KindState for Host` overrides `option_menu()` with the menu at
  +0x94 (P1-15). **Plan check 5c-6: not on main** (`KindState` has only
  `timed_fade`/`set_timed_fade`; PC_5c-6 M2): U7 adds
  `KindState::option_menu(&mut self) -> Option<&mut OptionMenu>` (default
  `None`) and `OptionMenuAt::KindState { owner: ActorIndex }`, which
  `bt_game`'s `option_menu(at)` resolves through the owner's state
  (Q-PC6-4, D-W5-85).
- `Host::default()` must be the zeroed block (R-zero), and a zeroed
  `struck_answer` is option 0, not "none": the field is the word
  (`struck_answer: i32`), read through `Host::struck() -> Option<i32>`
  [O4: one test, against -1], as U6's three contestants.
- `clock_start` is written and never read by the TU; it is a field (the
  block is the kind's state and the byte image is compared).
- `winner` is written with a contestant or -1 and read only in C31's
  dead comparison.
- The bytes of the block no field names (+0x18 and +0x34 in the
  camera, +0x52, +0x5D, +0x63, +0x91, +0x9A) are the adapter's; the
  bit set's last byte (+0xCB) is part of `asked_special`.
- Catalogue: `Host` (aliases `QuizData`, `QuizFlagView1214`,
  `QuizOrderState`, `QuizTimerState`: the TU's views of the block),
  `QuizCamera` (`QuizCamera29`), `CameraPreset` (`QuizEnt`),
  `ContestantRow` (`QuizRecord1351`), `HostLocal`, `MenuMode`,
  `CameraMove`, `ScoreEvent`, `Catalogue`.

## 5. Functions (ids F-H…)

`W: HostWorld`; `actor` is the host's index. A function listed with
`host: &Host` or `&mut Host` touches only the block.

| Id | Original | Rust item | File | Contract | |
|---|---|---|---|---|---|
| F-H1 | `func_80800000_chquiz` | `contestant_model(world, contestant: Contestant) -> i32` | root | C1 | fixed |
| F-H2 | `func_80800070_chquiz` | `contestant_scale(data: &QuizData, contestant) -> f32` | root | C2 | fixed |
| F-H3 | `func_8080008C_chquiz` | `podium_model(data, contestant) -> i32` | root | C2 | fixed |
| F-H4 | `func_808000A8_chquiz` | `podium_scale(data, contestant) -> f32` | root | C2 | fixed |
| F-H5 | `func_808000C4_chquiz` | `contestant_animations(data, contestant) -> AnimationTableRef` | root | C2 | fixed |
| F-H6 | `func_808000E0_chquiz` | `buzz_time(data, contestant) -> f32` | root | C2 | fixed |
| F-H7 | `func_808000FC_chquiz` | `answer_menu::create(world, actor, question: i32)` (private; the menu is stored, not returned) | answer_menu | C3 | fixed |
| F-H8 | `func_80800218_chquiz` | `answer_menu::fill_options(world, actor)` | answer_menu | C4 | fixed |
| F-H9 | `func_80800298_chquiz` | `answer_menu::update(world, actor)` | answer_menu | C5 | fixed |
| F-H10 | `func_808002F0_chquiz` | `answer_menu::draw(world, actor, gfx: &mut DisplayList)` | answer_menu | C5 | fixed |
| F-H11 | `func_8080034C_chquiz` | `answer_menu::set_mode(world, actor, mode: MenuMode)` | answer_menu | C7 | fixed |
| F-H12 | `func_80800728_chquiz` | `answer_menu::move_scripted_cursor(world, actor)` | answer_menu | C8 | fixed |
| F-H13 | `func_808008B0_chquiz` | `answer_menu::hide(world, actor)` | answer_menu | C9 | fixed |
| F-H14 | `func_808008D4_chquiz` | `answer_menu::destroy(world, actor)` | answer_menu | C9 | fixed |
| F-H15 | `func_80800944_chquiz` | `questions::was_asked(host: &Host, question: i32) -> bool` | questions | C10 | fixed |
| F-H16 | `func_808009D8_chquiz` | `questions::mark_asked(host: &mut Host, question: i32)` | questions | C10 | fixed |
| F-H17 | `func_80800A70_chquiz` | `questions::draw_question(world, actor) -> i32` | questions | C12 | fixed |
| F-H18 | `func_80800B6C_chquiz` | `questions::question(world: &W, actor) -> i32` | questions | C14 | fixed |
| F-H19 | `func_80800B90_chquiz` | `questions::catalogue_of(question: i32) -> Catalogue` | questions | C14 | fixed |
| F-H20 | `func_80800BD4_chquiz` | `questions::set_struck_answer(world, actor, option: i32)` | questions | C14 | fixed |
| F-H21 | `func_80800C00_chquiz` | `questions::struck_answer(world: &W, actor) -> Option<i32>` | questions | C14 | fixed |
| F-H22 | `func_80800C24_chquiz` | `questions::forget_asked(host: &mut Host)` | questions | C13 | fixed |
| F-H23 | `func_80800C8C_chquiz` | `questions::parse_number(text: &[u8], position: &mut usize) -> i16` (private) | questions | C16 | fixed |
| F-H24 | `func_80800CE8_chquiz` | `questions::scene_of_question(world, actor) -> (i32, i32)` | questions | C17a | fixed [O6] |
| F-H25 | `func_80800DA8_chquiz` | `questions::shuffle_answers(world, actor)` (private) | questions | C15 | fixed |
| F-H26 | `func_80800E38_chquiz` | `questions::answer_of_option(host: &Host, option: i32) -> i32` | questions | C14 | fixed |
| F-H27 | `func_80800E44_chquiz` | `questions::right_option(world, actor) -> i32` | questions | C17 | fixed |
| F-H28 | `func_80800EF4_chquiz` | `camera::node_pose(world, node: i16) -> (Vec3, Vec3)` (private) | camera | C18 | fixed [O6] |
| F-H29 | `func_80800F34_chquiz` | `camera::open(world, actor)` | camera | C19 | fixed |
| F-H30 | `func_80800FBC_chquiz` | `camera::close(world)` | camera | C20 | fixed |
| F-H31 | `func_8080100C_chquiz` | `camera::use_preset(world, actor, preset: u8)` | camera | C21 | fixed |
| F-H32 | `func_80801058_chquiz` | `camera::move_to(world, actor, seconds: f32, group: i8, shot: i8, movement: CameraMove)` | camera | C22 | fixed |
| F-H33 | `func_80801170_chquiz` | `camera::update(world, actor) -> bool` | camera | C23 | fixed |
| F-H34 | `func_808013E0_chquiz` | `QuizCamera::is_settled(&self) -> bool` | camera | C24 | fixed |
| F-H35 | `func_80801408_chquiz` | `camera::run_shot(world, actor, shot: i32, flags: u32)` | camera | C25 | fixed |
| F-H36 | `func_80801470_chquiz` | `camera::take_back(world, actor)` | camera | C25 | fixed |
| F-H37 | `func_808014F8_chquiz` | `camera::set_pod_option(world, first: i32, second: i32)` | camera | C25 | fixed |
| F-H38 | `func_80801544_chquiz` | `camera::shot_of(contestant: i32) -> i32` | camera | C26 | fixed |
| F-H39 | `func_8080154C_chquiz` | `scores::round_is_over(world, actor) -> bool` | scores | C27 | fixed |
| F-H40 | `func_80801600_chquiz` | `scores::step_clock(world, actor) -> bool` | scores | C28 | fixed |
| F-H41 | `func_808016F8_chquiz` | `scores::set_clock(host: &mut Host, running: i32, seconds: f32)` | scores | C29 | fixed |
| F-H42 | `func_80801710_chquiz` | `scores::start_clock(host: &mut Host)` | scores | C29 | fixed |
| F-H43 | `func_8080171C_chquiz` | `scores::clock_running(host: &Host) -> u8` | scores | C29 | fixed |
| F-H44 | `func_80801724_chquiz` | `scores::reset_scores(host: &mut Host)` | scores | C29 | fixed |
| F-H45 | `func_80801758_chquiz` | `scores::set_winner(host: &mut Host, winner: i32)` | scores | C29 | fixed |
| F-H46 | `func_80801760_chquiz` | `scores::award(world, actor, event: ScoreEvent, contestant: i32)` | scores | C30 | fixed |
| F-H47 | `func_80801784_chquiz` | `scores::score(host: &Host, contestant: i32) -> i32` | scores | C29 | fixed |
| F-H48 | `func_80801794_chquiz` | `scores::show_counters(world, actor)` | scores | C31 | fixed |
| F-H49 | `func_80801930_chquiz` | `scores::lowest(world, actor) -> Tied<3>` | scores | C32 | fixed [O6] |
| F-H50 | `func_80801A54_chquiz` | `scores::highest_players(host: &Host) -> Tied<4>` | scores | C33 | fixed [O6] |
| F-H51 | `func_80801B7C_chquiz` | `scores::lowest_score(world, actor) -> i32` | scores | C33 | fixed |
| F-H52 | `func_80801C08_chquiz` | `scores::first_player_with(world: &W, actor, score: i32) -> i32` | scores | C33 | fixed |
| F-H53 | – | `camera::show_camera(world) -> Option<CameraRef>` (private): the chain | camera | – | preferred |
| F-H54 | – | `questions::text_command(asset: &[u8], command: u8) -> usize` (private): where the payload of the first command of a kind starts | questions | – | preferred (Q-5c6-12) |

52 originals, 52 ported. `set_clock`'s `running` keeps the integer [O5:
one caller passes what the option menu's entry point 47 answers, as it
is]. `first_player_with` and `Tied::who` keep -1 for "nobody" [O5: the
show stores the value in the actor's nine bits as it comes].
`camera::update` answers whether the move's timer has ended.
`right_option` answers 3 when no option shows the right answer.

**Bundle → narrow trait (erratum above; plan check 5c-6):**
`HostServices: QuizServices` (U6), bundle `HostWorld`, one method per
callee below whose bound lies outside `ActorWorld`; U8 and U9 add their
callees to the same trait (one family for the module, K3). The list it
replaces: `QuizWorld + CameraWorld + GfxWorld + PlayerWorld + PartyWorld
+ LightingWorld + EffectsWorld`.

**Main's names (plan check 5c-6, 2026-12-22, main `29b3c97`).** Paths
below `bt_game_core` unless a crate is named. The option menu
(`gcnewoption`, `subsystems::ui::option_menu`):

- entry 5 `OptionMenu::new` → the free function `reset_option_menu(world, at: OptionMenuAt, handler: OptionHandler, inner: Option<OptionHandler>, strings_id: i16, context: Option<MarkerId>)` over a menu the world already holds (`OptionMenu` derives `Default`; entry 4 `create_option_menu` is the block form); entries 0, 1, 7, 30, 32, 41, 44 → `update_option_menu`, `draw_option_menu`, `free_option_menu`, `pick_random_portraits`, `set_title_portrait`, `select_option(world, at, index)`, `set_title_later(world, at, on)` (`W: OptionMenuBounds`; 44 is a free function with `at`, not a method).
- The record's methods as planned: 8 `set_visible_count`, 9 `set_option_count`, 10 `set_mode`, 11 `start`, 12 `set_option_text(index, text)`, 13 `set_option_colour(index, [i16; 3])`, 14 `set_title_cycle`, 25 `set_frozen`, 26 `set_visible`, 28 `wave_out`, 29 `set_selection_lit`, 37 `close(cancelled) -> bool`, 40 `set_box_layout`, 43 `set_option_box_lit(index, on) -> bool`, 45 `selected() -> i16`, 46 `set_controller(i8)`, 47 `title_opened() -> bool`; entry 35 is `message_option_owner`, `OptionHandler::MessageOwner`.
- **Missing on main, added by U7 (PC_5c-6 M2, Q-PC6-4, D-W5-85):** every free function reaches the menu through `OptionMenuServices::option_menu(at: OptionMenuAt) -> &mut OptionMenu`, and `OptionMenuAt` has only `Block { owner, block }` and `PauseMenu`. U7 adds `OptionMenuAt::KindState { owner: ActorIndex }` and `KindState::option_menu(&mut self) -> Option<&mut OptionMenu>`; `bt_game`'s `option_menu(at)` resolves the new variant through the owner's state, so the host passes `OptionMenuAt::KindState { owner: actor }` to `reset_option_menu`, `update_option_menu`, `draw_option_menu`, `free_option_menu` and the other free functions.

The camera (`subsystems::camera`):

- `func_800A9478` `player_of_pane` → `views::player_of_pane` (`W: CameraState + GfxWorld + PlayerWorld`); `func_800F5EF8` `camera_of` → `player_control::player_camera(world, player) -> Option<CameraRef>`.
- `pod_of` / `pod_mut` → `pod::pod_mut(world, camera) -> &mut Pod` (`pod::pod` for reading); the `Pod` methods 8 `set_pose(position, rotation)`, 9 `set_field_of_view`, 10 `field_of_view`, 13 `camera_kind`; the free functions 12 `set_pod_camera_kind`, 15 `set_pod_letterbox(world, camera, on: u8, gradual: bool)`, 16 `enter_pod`, 17 `leave_pod(world, camera, keep_view) -> CameraStep`, 18 `pod_owner -> i16`, 20 `start_node_camera` (`W: PodWorld`).
- `func_8010FD88` `apply_camera` → `controller::update_camera_now(world, camera)`; `func_8010FFB0` → `controller::camera_pose(world, camera) -> (Vec3, Vec3)`.
- The node's functions: `func_800A5800` → `nodes`' `select(node) -> NodeDataRef`; `_cadbfunc_entrypoint_0`, `_2` → `node_db::node_position(world) -> Option<Vec3>`, `node_db::node_rotation(world) -> Option<Vec3>`.

The rest: `main_player` → `actors::player::party::roster`'s `Players::main()`; `func_8009EA2C` → `actors::player::lifecycle::handover::is_dragon_kazooie(world) -> bool` (`W: ProgressWorld`); `func_800A89F8` `current_pane` → `bt_render::gfx::split_screen`'s `current() -> Option<usize>`; `show_counter` → `subsystems::ui::show_counter(world, item: HudItem, value: u32, extra: u32)` (the `HudItem` constants of §8 are new on main); `bt_assets::text::strings::{acquire, release}`, `bt_audio::sfx`'s `play_with_pitch_and_volume`, `bt_core::time`, `bt_core::math`: as planned.

## 6. The cut

- **Files:** `tower_of_tragedy.rs` gets F-H1 to F-H6 (the contestants'
  rows, read by three kinds); `tower_of_tragedy/answer_menu.rs` (F-H7 to
  F-H14: one object, the menu); `questions.rs` (F-H15 to F-H27, F-H54:
  the catalogue, the asked sets, the answers' order, the text asset);
  `camera.rs` (T-H1, T-H2, T-H8, F-H28 to F-H38, F-H53); `scores.rs`
  (F-H39 to F-H52: the clock and the scores). `Host`, `HostLocal` and
  `HostWorld` are declared in `host.rs` with the kind (U8); U7's porter
  creates that file with the two structs and the bundle.
- **No function exceeds 80 lines.** `set_mode` (53 lines) is a `match`
  on the mode after the "make the menu" step; `camera::update` (55
  lines): the timer and the progress; the field of view; a `match` on
  the movement with one private function per pose (`glide_pose`,
  `swing_pose`: preferred); the arrival.
- **Repeated blocks:** the chain (ten times): F-H53 [O7: three stub
  calls in the original's order, no store between]. The two text walks
  (C17a, C17): F-H54. "The menu exists and is shown" (C5 twice): inline.
  The option menu's world functions take `OptionMenuAt::Block { owner:
  actor, block: 0 }` (P1-15: 4d L4 looks the record up through `Host`'s
  `option_menu()` after every call that can reach the world); the
  record's own methods are called on the block's menu in a short
  borrow.

## 7. Idioms

- C7: "a menu exists" is the stored mode not being `NONE`; with a mode
  of `NONE` asked and none stored, nothing happens, not even the store.
  Mode 4 selects option 1 exactly when the struck answer is option 0
  (with none struck: option 0).
- C8: "draw an option until it is neither the right nor the struck
  one"; the first draw happens before the two are marked.
- C12's loop: "draw a question of the catalogue until one is not
  asked; each asked draw counts down, and at zero the asked sets are
  forgotten" (the countdown starts at the catalogue's size less one and
  is not reset).
- C15 is three swaps of position `i` with a drawn position, in order
  (not a library shuffle: the draws and their order are the contract).
- C16 and the two walks index bytes: the cursor is a `usize` into the
  asset's slice; a walk beyond the asset panics where the original
  reads on (unreachable with the ROM's assets, which the I9 sweep
  shows).
- C22: the camera's place is refreshed from the real camera only while
  the pod is scripted; the goal changes only when the node differs
  from the camera's last node.
- C23, swing: the original computes the midpoint, the vector from the
  start to it, rotates that about the vertical by half a turn times the
  progress, adds it to the midpoint and replaces the height by a linear
  blend: order as the original (R-4.5a); use `bt_core::math`'s
  value-returning forms where they exist (D1).
- C29's `reset_scores` also sets the winner to -1.
- C32 and C33: "the first with the lowest score, then every later one
  with the same score"; `count` starts at 1 even when nobody qualifies.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `QuizRecord1351.local_0`, `.unk4`, `.unk8`, `.unkC`, `.unk10`, `.unk14` | `ContestantRow`: `model`, `scale`, `podium_model`, `podium_scale`, `animations`, `buzz_time` |
| `QuizCamera29.position`/`rotation`, `targetPosition`/`targetRotation`, `cameraPosition`/`cameraRotation`, `camera`, `elapsed`, `duration`, `moving` | `from_position`/`from_rotation`, `goal_position`/`goal_rotation`, `position`/`rotation`, `node`, `remaining`, `duration`, `movement` |
| `QuizEnt.b0`, `.b1`, `.b2`, `.w4` | `CameraPreset`: `shot`, `movement`, `group`, `seconds` |
| block +0x60, +0x64, +0x80, +0x84, +0x88, +0x8C, +0x90, +0x94, +0x98, +0x99, +0x9C, +0xBA, +0xCC, +0xD0 | `answer_order`, `scores`, `winner`, `clock`, `previous_clock`, `clock_start`, `clock_running`, `menu`, `menu_mode`, `menu_shown`, `asked_general`, `asked_special`, `question`, `struck_answer` |
| actor +0x18, +0x1C, +0x34 | `HostLocal`: `think_time`, `confirm_time`, `show` |
| index 0x63 to 0x68 of `func_80801760` | `ScoreEvent` |
| counters 0x10F to 0x118 | `HudItem` constants: `QUIZ_SCORE_SECOND_SISTER` (0x10F), `QUIZ_SCORE_FIRST_SISTER` (0x110), `QUIZ_SCORE_BANJO` (0x111), `QUIZ_SCORE_PLAYER_1` to `_4` (0x112, 0x114, 0x115, 0x113), `QUIZ_PHASE_CLOCK` (0x116), `QUIZ_FINAL_TARGET` (0x118) |
| the functions | §5 |

Vocabulary: the **answer menu**, an **option** (a place of the menu)
and an **answer** (a text of the question; `answer_order` maps options
to answers), the **struck** answer, a question's **catalogue**
(general, special), the camera's **preset**, **shot** and **node**, a
camera **movement**.

## 9. For the specification and the adapter

- The host is an actor of the case with data block 0 (the `Host`'s
  model: every field of §4 with its offset; `menu` a reference to a
  menu object or NULL) and its local block.
- Fields under O1 to O4: `menu_mode` 0 to 5 and 0xFF; `menu_shown` 0
  and 1; `clock_running` 0, 1, 2; `struck_answer` -1, 0, 1, 2;
  `movement` 0 to 5; `winner` -1, 3, 6.
- C10: questions at both ends of both catalogues and one outside each
  end (0x190F, 0x1910, 0x19FF, 0x1A00, 0x1A88, 0x1A89); C13 with all
  bits set (the surviving byte shows).
- C12: bit sets full but one question (the loop's long run and the
  forgetting); a budget of instructions raised for it, with the reason.
- C17, C17a: `asset` inputs with `ids` of the two catalogues' texts
  (`form = "inflated"`), every one (240 and 137); the adapter gets the
  bytes from `call.objects`.
- C23: `remaining` at 0, just above 0, the delta, the duration;
  `duration` 0 (the progress's division: an infinity or NaN operand is
  what the original computes too; if the eased remap traps there, the
  case stops on both sides); the pod's field of view equal to and off
  the quiz's.
- C28: clock values that cross a whole second within the frame, 0, the
  delta, 3.0e9 (O9).
- C27: the limit's and the target's stubs; scores at the target and one
  below, in each of the four players alone.
- C32, C33: scores with ties in every pattern of three and four; the
  two flags (a stub's value is one per case for both sisters, so "one
  sister out" needs the flags as two stubs by argument, which the runner
  has not: **unit tests** cover the mixed cases). With the runner's I23
  (P1-01) the flags' stub takes `per_call = 2`, one drawn answer per
  call in the C's order, so "one sister out" is a generated case too;
  the unit tests stay.
- Stubs: the option menu's world functions with the menu as an object;
  the record's own methods run for real with 4d's model of the record
  (they are state of the holder, 4d §5.1); the pod's and the camera's
  functions; the random numbers are state.
- Tables by symbol: `D_80807000`, `D_808070A8`, `D_808070B0`,
  `D_808070B8`, `D_808070C4`, `D_808070E4` (38 rows), `D_808071B1` with
  the offset 0x63.
- Runner: a stub value per argument within a case (the two flags);
  reported; since I23 (P1-01) the per-call values cover it (above).

## 10. Considered and rejected

- **`Host` split into four structs by part behind one block:** the
  block is one state (R-block); the camera alone is a sub-struct because
  eleven functions take only it and it is a contiguous prefix.
- **A typed bit set for the asked questions:** two byte arrays with two
  functions; a type would hide the off-by-one of C13, which is
  behaviour.
- **`Vec<Question>` or an iterator over unasked questions:** the draws
  from the random stream are the contract.
- **An enum with payload for the camera's movement:** all movements
  share the block's bytes; the arrival keeps the others' fields [O3].
- **The menu as a `MinigameWorld` or `UiWorld` handle:** 4d's R-object
  gives the holder the record.
- **`ScoreEvent` as the points themselves:** the points are ROM content.
- **Removing `show_counters`' dead switch:** faithful dead code stays
  (REVIEW_CRITERIA §5), with a comment and a finding (G).
- **`shot_of` dropped (it answers its argument):** it keeps the
  original's entry and names the conversion from a contestant to a
  shot of group 0.

- **`with_menu` (the record taken out of `Host` around a world
  function):** 4d L4's `OptionMenuAt` resolves the record through
  `Host::option_menu()` after every call (P1-15).
- **`new_option_menu(owner, argument, strings) -> Box<OptionMenu>` and the
  provisional names of the record's entry points:** 4d L4's
  `OptionMenu::new` and its names (P1-15, P2-109, P3-16).
- **`pod_of(camera) -> PodRef` and the pod's provisional names:** 4d L1's
  `pod_mut(world, camera)` and its names (P2-165).

## 11. Open questions

Q-5c6-8 (domains), Q-5c6-9 (the option menu's and the pod's provisional
names), Q-5c6-12 (the text asset's walker) of `minigame.md`. Against 4d
(R-up, no question to the author): the option menu on the heap (entry
points 5 and 7) beside 4d's `create_option_menu` for a block (settled: L4's
`OptionMenu::new` in `Host::menu`, addressed by `OptionMenuAt`, P1-15;
plan check 5c-6: main has `reset_option_menu` and no such `OptionMenuAt`,
PC_5c-6 M2). The plan check's Q-PC6-4 (in `minigame.md` §11):
**Answered (provisional, D-W5-85, 2026-12-22):**
`OptionMenuAt::KindState { owner }` and `KindState::option_menu(&mut
self) -> Option<&mut OptionMenu>` (P1-15's form), resolved by
`bt_game`'s `option_menu(at)`; U7 adds both.

## 12. Checks

- [x] All 52 functions read in full; each once in §5.
- [x] Contract complete (grouped rows name every function); stop points
      and wraps filled; O9's input for C28.
- [x] Thresholds: the clock's second boundary and end, the camera's
      timer, the target score (§9).
- [x] Pointers into tables cite O14 (`AnimationTableRef`, the rows); the
      menu is owned (O4).
- [x] Sets, flags, sentinels cite O1, O2, O4, O5.
- [x] No `&mut` output but `parse_number`'s cursor (a cursor the caller
      advances, not a result); results returned [O6].
- [x] No duplicate type (`OptionMenu` is 4d's; grep for `Camera`,
      `Preset`, `Question` in the crates: the camera crate's types are
      not these).
- [x] No function over 80 lines; `move_to` has six parameters.
- [x] Repeated blocks: F-H53, F-H54 (`with_menu` dropped: P1-15).
- [x] Names; ROM content named; no values, bodies, C.
- [x] Compiled in the scratch crate.
- [ ] Not checked: [D] of C24; the text asset's command format beyond
      the two commands the code reads; what the option menu's unnamed
      entry points do.
