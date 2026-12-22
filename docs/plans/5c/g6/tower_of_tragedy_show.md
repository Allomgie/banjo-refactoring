# Plan: `bt_game_content::subsystems::minigame::tower_of_tragedy`, the host kind and the show (from `ch/quiz.c`: `func_808005C0`, `func_8080085C` and the 13 functions from `func_80803B54`; decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `replay_active` → `in_replay_mode`.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-6 (2026-12-22):** aligned to main `29b3c97` (the session's, the dialog's, the camera's and the catalogue's names in §5; the lines are main's `DialogId`, D-W5-84). Record: `claude-workspace/wave5/coord/plancheck/PC_5c-6.md`.

The group's progress note, cut and open questions are in `minigame.md`;
the shared types and vocabulary in `tower_of_tragedy.md` (U6); the
host's state and parts in `tower_of_tragedy_host.md` (U7).

## 1. Summary

The quiz's host as a kind (actor 0x528) and the **show** it runs: a
state machine of 56 states that leads through the opening, the three
rounds' introductions, question after question (anybody may buzz; an
answer; a second chance after a wrong one; the verdict with points), the
round's end with the loser under the drop, the final round against the
clock, the host's defeat and the way out; with the replay's and the
multiplayer quiz's own beginnings and ends. Three functions carry it:
entering a state (500 lines of C), the update (140) and the message hook
(525), which is mostly "this line of dialog has ended: go on with that
state".

The shape: the show's state is a newtype `ShowState` with named
constants, stored in the host's local block (U7's `HostLocal::show`);
`enter` dispatches to eleven private functions by family; the message
hook dispatches to one private function per message, and "which state
follows a line" is one `match` over named text ranges. The host's own
animation runs on the actor's state number, separately from the show's
state.

## 2. Contract (ids C…)

"Parts": U7's functions (F-H…), called directly; their own calls are in
U7's contract. "Send": `func_80101180(actor id, message, argument)`.

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chquiz_entrypoint_4` (the registry) | – | – | – | – | – | – | K7 | the hooks' slots |
| C2 | `func_808053BC_chquiz` (first update) | w `menu_mode` | `func_8010A828(actor, 9)`, the quiz's `begin`, `forget_asked` | none | – | – | – | – | – |
| C3 | `func_80805404_chquiz` (update) | the show's state, the two timers, lifecycle bit 20, the nine bits | by state (§7's table); then `func_800D3948` and, in multiplayer, `func_801039E4(marker)`; the quiz's `update`; `camera::update`; `answer_menu::update`; C8; with resources acquired: `_suexpression_entrypoint_10(block 1, marker, 0)` | U7's C28 | states without a case: only the tail | – | every state 0 to 57 | – | – |
| C4 | `func_80805878_chquiz` (on remove) | – | only after the first update ran: `camera::close`, `answer_menu::destroy`, with data block 1 `_suexpression_entrypoint_8(actor, 1)`, the quiz's `question_scene_pending` and, if not, `end` | none | – | – | – | – | – |
| C5 | `func_808064F4_chquiz` (draw) | – | `func_800EB854(actor)`: 0 → `func_801018A4(actor, gfx)`; else `answer_menu::draw` | none | – | – | – | – | – |
| C6 | `func_80803B54_chquiz` (C11, C12; 50 calls) | r marker, position | `_subaddiedialog_entrypoint_11(marker, text, options, position, the host's portrait)` | none | – | – | texts 0x1460 to 0x14DF | – | – |
| C7 | `func_80803B88_chquiz` (C8) | – | `func_800C8A98`, `func_800C8CB8`, `func_800C8F64(0xF)`, `func_800C8D4C`, `func_800C8E84`, `_chlightfader_entrypoint_1(light, 2.0, 1)` | none | – | – | – | the two rows by symbol | – |
| C8 | `func_80803BFC_chquiz` (C3) | r lifecycle bit 16, the playing animation | only with bit 16 set, by the animation the state number plays: the "wrong" one: stopped → `func_80102424(actor, 1)`; the "button" one: `_subaddieaudioquick_entrypoint_4` with a sound script and four moments, stopped → `func_80102424(actor, 5)`; the "defeat" one: C8a; others: nothing | none | – | – | – | the moments' rows by symbol | – |
| C8a | the defeat's arm of C8 | – | `func_80101F24`; `_subaddieskeleton_entrypoint_0(actor, bone)`; three `_subaddieaudioquick_entrypoint_3`; at three moments one `func_800C3F48` each; past the first moment `func_800DC298(a blend of the progress)` and, when it says yes, 0 to 3 times (in the first band `func_800DC298(0.75)` decides 0 or 1): `func_800DC0C0`, `func_80103EAC`, `func_800BBCB8`; in four windows of the progress `func_800BBCB8`; `func_80101E4C(actor, moments)` → C7; stopped → `func_800D395C`, C11 (the replay's result or `WON`), `func_80102424(actor, 1)` | none (no conversion; the particle count is a literal) | – | – | progress 0 to 1 around every moment | the bone's position as an out vector | – |
| C9 | `func_808040D4_chquiz`, `func_80804110_chquiz` (C13) | r the show's state | C11 with `RIGHT` or `WRONG` from `ANSWERING`, else the second chance's two | none | – | – | – | – | – |
| C10 | `func_8080414C_chquiz` (C13) [D: one path has no `return`; the result is the comparison's] | r the show's state | – | none | – | – | – | – | – |
| C11 | `func_80804170_chquiz` (C3, C8a, C9, C12; itself for three hand-ons) | w the show's state, the two timers, lifecycle bits 20 and 16, the nine bits | by state: parts, sends, `say`, the quiz's functions, the host's animation (`func_80102424`), music (`func_800FC660`), the intro text, the player's walk (`func_8008F8B0`, `8F8D8`, `8F990`, `8F904`), `_gcgoto_entrypoint_2`; the families of §6 | none (`func_800DC178(1.0, 2.0)` is the only arithmetic) | a state without a case is only stored; three arms return without storing (§7) | – | 1 to 56 and beside | – | – |
| C12 | `func_808058F0_chquiz` (message) | the show's state | by message (§6); answers 1 for a message it knows, 4 for a shot's end, the number asked for message 0x30, else 0 | none | the argument's two halfwords (high: the text or the option; low: the cue, the answer, the event) | "the state plus one" is 32-bit | every message; texts in and beside the ranges | – | – |
| C13 | `func_808005C0_chquiz` (C12 for the menu's message, C14) | r `menu_mode`, the show's state, `struck_answer` | event 4, only while answering: the option is the struck one → `func_800C3FC0` (a buzz); it is the right one (U7's `right_option`) → C9 right; else C9 wrong, then `set_struck_answer`. Event 0: `fill_options`. Event 9: `start_clock`; the quiz's `round`; unless final: `_gcnewoption_entrypoint_25(menu, 1)` and, in the question's menu mode, the quiz's `begin_phase(ANSWERING)`. Events 2 and 3: `answer_menu::destroy` | none | other events: nothing | – | events 0 to 10, options 0 to 3 | – | – |
| C14 | `func_8080085C_chquiz` (C3) | r `menu_mode` | with a menu mode: `_gcnewoption_entrypoint_45(menu)`, C13 with event 4 | none | – | – | – | – | – |

No exception to O6 or O7. No stop point of its own (the clock's is
U7's).

## 3. State (ids T…)

| Where | Class | Becomes |
|---|---|---|
| the host's local word 7 (actor +0x34) | game state | `HostLocal::show: ShowState` |
| the host's local words 0 and 1 (floats) | game state | `HostLocal::think_time`, `confirm_time` (both also serve as plain delays of the elimination and the way out) |
| the low nine bits of `ids` | game state | the view `picked(actor)` over `kind_value`: the contestant the show has picked (Q-5c6-7) |
| lifecycle bit 20; bit 16 | game state | the view `cursor_moved(actor)` over `kind_latch`; bit 16 (4a group 1's `visible`, Q-5c6-7) gates the animation's effects and is cleared when the quiz is won (who sets it is not in this TU) |
| the state number | game state | the host's animation: `HOST_IDLE` 1, `HOST_WRONG` 2, `HOST_RIGHT` 3, `HOST_PRESSES_BUTTON` 4, `HOST_SHOCKED` 5, `HOST_DEFEATED` 6 |
| data block 1 | game state | 4a's expression state (R-view) |
| `D_80807524` / `D_80807528_chquiz` (the animation table) | initialised data | the descriptor's `animations` (4a); the code compares the playing row's animation id with literals |
| `D_80807570`, `D_80807580` (moments; `D_80807598` is copied and never read); `D_8080755C`, `D_80807564` (the flash); `D_80807678` (a point); `D_808075B0` to `D_8080765C` (sound and particle scripts) | initialised data | `ShowData` (T-W2) and the module's script tables (`SoundScriptRef`, `ParticleScriptRef`: 4a group 1's types) |
| `D_80807684_chquiz` | the descriptor | `KindData`; block 0's size and the handlers' getter (`func_80108ED0`: `subsystems::combat`'s standard handlers, a `HandlersRef`) |

## 4. Types (ids T-W…)

Compiled in `workers/p5/g5c6/src/tot/show.rs`.

```rust
pub struct ShowState(pub i32);     // T-W1 [O2]; 56 constants, in the scratch file with a line each:
//  1 OPENING_SHOT, 2..6 OPENING_1..OPENING_5, 7 ROUND_1_INTRO, 8 ROUND_2_INTRO, 9 FINAL_ROUND_PRELUDE,
//  10 FINAL_ROUND_INTRO, 11 NEXT_QUESTION, 12 SCENE_ANNOUNCED, 13 QUESTION, 14 SECOND_CHANCE, 15 ANSWERING,
//  16 SECOND_ANSWERING, 17 WRONG, 18 SECOND_WRONG, 19 TIMED_OUT_ANSWERING, 20 SECOND_TIMED_OUT, 21 PASSED,
//  22 NOBODY_BUZZED, 23 RIGHT, 24 SECOND_RIGHT, 25 RIGHT_CHEER, 26 ROUND_OVER, 27 LOSER_SHOT, 28 LOSER_NAMED,
//  29 LOSER_WAIT, 30 BUTTON, 31 FINAL_VERDICT, 32 HOST_DEFEATED, 33 WON, 34 WON_FAREWELL, 35 WON_WALK_OUT,
//  36 WON_LAST_SHOT, 37 WON_LEAVE, 38..40 REPLAY_ROUND_1, _2, REPLAY_FINAL_ROUND, 41..43 the three _START,
//  44 REPLAY_RESULT, 45 REPLAY_LOST, 46 MULTIPLAYER_INTRO, 47..51 MULTIPLAYER_RULES_1.._5, 52 MULTIPLAYER_START,
//  53 MULTIPLAYER_WINNER, 54 MULTIPLAYER_WINNER_SHOT, 55 MULTIPLAYER_WINNER_NAMED, 56 MULTIPLAYER_OVER
impl ShowState { pub fn next(self) -> ShowState; pub fn is_answering(self) -> bool; }
pub struct ShowData { pub button_sound_times: [f32; 4], pub defeat_flash_times: [f32; 6],
                      pub flash_radii: [f32; 2], pub flash_colour: [u32; 3], pub exit_walk_goal: Vec3 } // T-W2
pub struct LineRange { pub first: DialogId, pub end: DialogId }    // T-W3: a run of lines one of which is drawn
```

- `ShowState` is a newtype: "the state plus one" is entered from two
  messages, a state without a case is stored, and the stored word is
  compared as a number [O2]. `MULTIPLAYER_OVER` is stored without being
  entered.
- The texts are literals of the code: `DialogId` constants (main's
  `subsystems::dialog::DialogId`; Q-PC6-6, D-W5-84) and
  `LineRange`s in a private module `lines` of the kind's file, named by
  what the host says (the table of §8).
- `D_80807598_chquiz` is copied into a local of C8a that nothing reads:
  dropped (no table, no field).
- Catalogue: `ShowState` (origin: the host's word +0x34), `ShowData`.

## 5. Functions (ids F-W…)

| Id | Original | Rust item | Contract | |
|---|---|---|---|---|
| F-W1 | `chquiz_entrypoint_4` | `host_entry<W: HostWorld>()`, `host_info<W>()` | C1 | fixed |
| F-W2 | `func_808053BC_chquiz` | `first_update<W>(world, actor)` | C2 | fixed |
| F-W3 | `func_80805404_chquiz` | `update<W>(world, actor)`; helpers `update_show(world, actor)` (the switch), `update_answering(world, actor, state: ShowState)` (the two answering states) | C3 | fixed (the helpers: preferred) |
| F-W4 | `func_80805878_chquiz` | `on_remove<W>(world, actor)` | C4 | fixed |
| F-W5 | `func_808058F0_chquiz` | `on_message<W>(world, actor, message, argument) -> i32`; helpers of §6 | C12 | fixed (the cut: preferred) |
| F-W6 | `func_808064F4_chquiz` | `draw<W>(world, actor, gfx)` | C5 | fixed |
| F-W7 | `func_80803B54_chquiz` | `say<W>(world, actor, text: DialogId, options: i32) -> bool` (private); `say_one_of(world, actor, lines: LineRange, options: i32)` beside it | C6 | fixed |
| F-W8 | `func_80803B88_chquiz` | `flash_at<W>(world, position: &Vec3)` (private) | C7 | fixed |
| F-W9 | `func_80803BFC_chquiz` | `update_animation_effects<W>(world, actor)`; helper `update_defeat_effects(world, actor)` | C8, C8a | fixed |
| F-W10 | `func_808040D4_chquiz` | `answer_right<W>(world, actor)` (private) | C9 | fixed |
| F-W11 | `func_80804110_chquiz` | `answer_wrong<W>(world, actor)` (private) | C9 | fixed |
| F-W12 | `func_8080414C_chquiz` | `ShowState::is_answering(self) -> bool` | C10 | fixed |
| F-W13 | `func_80804170_chquiz` | `enter<W>(world, actor, state: ShowState)`; the eleven family functions of §6 | C11 | fixed (the entry; the families: preferred) |
| F-W14 | `func_808005C0_chquiz` | `on_menu_event<W>(world, actor, option: i32, event: u32)` | C13 | fixed |
| F-W15 | `func_8080085C_chquiz` | `confirm_scripted_answer<W>(world, actor)` (private) | C14 | fixed |
| F-W16 | – | `picked<W: ActorWorld>(world, actor) -> i32`, `cursor_moved(world, actor) -> bool` (views), `halves(argument: i32) -> (i16, i16)` (the message argument's high and low halfword) | – | fixed |

15 originals, 15 ported. `on_menu_event` returns nothing (the original
is a K&R function without a result; its one caller answers 1 itself).
`say` answers what the kit's talk function answers. The descriptor:
update F-W3, alternative update the paths' standard value, draw F-W6,
on remove F-W4, first update F-W2, spawn the standard value, message
F-W5, the combat's standard handlers, data block 0 as `Host`.

**Bundle → narrow trait (erratum above; plan check 5c-6):** U7's
`HostServices` with what this unit's callees add (one method per callee
whose bound lies outside `ActorWorld`); the list it replaces: U7's
`HostWorld` + `TalkWorld`, `MusicWorld`, `TransitWorld`, `SceneWorld`,
`MinigameWorld` (the tournament's score), `ModelRenderWorld` and the
kit's bounds for the animation, the skeleton, the one-shot sounds and
the expression.

**Main's names (plan check 5c-6, 2026-12-22, main `29b3c97`).** Every
callee is on main (paths below `bt_game_core`):

- `SessionWorld` (`session`): `func_800D395C` `replay_active` → `in_replay_mode`; `func_800D3D04` → `current_replay_entry() -> ReplayEntry`; `_gcfrontend_entrypoint_10`, `_11` → `leave_replay_entry()`, `restart_replay_entry()`; `_gcstatusDll_entrypoint_17`, `_18` → `time_limit() -> i32`, `score_limit() -> i32`; `_gcstatusDll_entrypoint_11` → `player_count`.
- `_gcgoto_entrypoint_2` → `world::transit::goto::warp_with_transition` (`W: GotoServices`).
- `func_800EB854` → `world::scene::draw_lists`' `current_draw_layer(&self) -> i32`.
- The main player's walk (`func_8008F8B0`, `func_8008F8D8`, `func_8008F904`, `func_8008F990`; was 5a-1's `walk_main_player_to`) → `actors::player::api::main_player::{main_player_reset_drone_walk, main_player_set_drone_byte_04, main_player_set_drone_on_arrival, main_player_walk_to}`.
- `_subaddiedialog_entrypoint_11` → `actors::framework::kit::talk::start_dialog(world, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16) -> u32` (`W: DialogWorld`); F-W7's `say` passes the line's `DialogId.0` as the `u32` (the lines are `subsystems::dialog::DialogId(pub u32)` values; Q-PC6-6, D-W5-84: no `DialogId`).
- `_capod_entrypoint_17` `set_node_camera_value` → `subsystems::camera::pod::main_node_camera_passed(world, mark: f32) -> bool`.
- `show_intro_text` → `subsystems::ui::intro_text::show_intro_text` (`chintrotext_entrypoint_1`, `W: IntroTextBounds`); `fade_out_light` → `subsystems::effects::lights::fader::fade_out_light`; `set_control_lock` → the player's `set_control_lock(ControlLock)` (`actors::player::lifecycle`).
- The framework: `actors::framework::animation::playback::{play_animation, is_stopped, first_passed}` and the timer, `messages::send_to_actor_id` (`W: ActorWorld`), `markers`' `set_target_classes(layers: DrawLayerMask)` (or `draw::set_target_classes(framework, actor, classes)`), `model::model_of(world, marker) -> Option<AssetRef>`, `model_draw::standard_pre_draw(world, actor)`; `MusicWorld::start_track`; `MinigameWorld::set_tournament_score` (U1).
- The messages of the table above on main's catalogue (`actors::framework::messages`): `ACTIVATED` (0x95), `DIALOG_CHOICE` (0x30, "asks for a number"), `DIALOG_STEP` (0x2F), `DIALOG_ENDED` (0x2E), `SHOT_END` (0x0B), `OPTION_EVENT` (0x20), `PRE_DRAW` (0x1F), `RESOURCES_ACQUIRED` / `RESOURCES_RELEASED` (0x29, 0x2A: the plan's "talk starts, talk ends"), `PLAYER_NOTICE` (0x32). The quiz's own (0x82 to 0x8C, 0x6C, 0x3B) are not in the catalogue: §8's constants, home per Q-5c6-11.

## 6. The cut

**Files:** `tower_of_tragedy/host.rs`: U7's `Host`, `HostLocal`,
`HostWorld`; the entry, the hooks other than the message hook, F-W7 to
F-W12, F-W14 to F-W16, `ShowState`, the private module `lines`.
`tower_of_tragedy/host/enter.rs`: F-W13 and its families.
`tower_of_tragedy/host/messages.rs`: F-W5 and its helpers.

**`enter` (500 lines of C)**: a `match` on the state that calls one
family function and then stores the state, with the three exceptions of
§7. The families (each `fn(world, actor, state)` unless noted):

| Function | States | What they share |
|---|---|---|
| `enter_opening` | 1 to 6 | a line, a camera preset |
| `enter_round_intro` | 7 to 10 | the intro's line (`say_round_intro`), the scores' reset, the preset, the progress, the intro text. The three arms stay separate: they call the animation and the preset in different orders [O7] |
| `say_round_intro(world, actor, heard: GameFlag, first_time: DialogId, again: DialogId)` | (7, 8, 10) | the flag-gated line: three identical blocks [O7: the flag's read, its set and the line keep their order] |
| `enter_next_question(world, actor) -> Option<ShowState>` | 11 | answers the state to enter instead (the round is over; a general question goes straight to `QUESTION`) |
| `enter_question` | 13, 14 | the menu's mode, the phase, the clock, the sends |
| `enter_answering` | 15, 16 | the two arms differ in the menu's mode, the phase and the confirm time: one function with the three as a row of constants |
| `enter_verdict` | 17 to 24 | preset, a line drawn from a range (`say_one_of`), the menu hidden, points; the final round has other ranges |
| `enter_round_over(world, actor) -> bool` | 26 | answers whether it stored the state itself (the final round's branch) |
| `enter_elimination` | 25, 27 to 30, 32 | – |
| `enter_ending` | 33 to 37 | the exit, the walk, the last shot, the change of map |
| `enter_replay` | 38 to 45 | – |
| `enter_multiplayer` | 46 to 52, 54, 55 | – |
| `enter_multiplayer_winner(world, actor)` | 53 | – |

**`on_message` (525 lines)**: a `match` on the message:

| Message | Helper | Contract |
|---|---|---|
| `ACTIVATED` (0x95) | `on_activated(world, actor)` | opens the camera, then enters by the quiz's `resume` (and, for the opening, by the replay's entry or the mode) |
| the dialog asks for a number (0x30) | `dialog_number(world, actor, text, which: i16) -> i32` | the lowest score, the score limit, the time limit or the picked contestant's score, by the text |
| a step of the dialog, `DIALOG_STEP` (0x2F; not 4a g3's `DIALOG_CUE`, P4-06) | `on_dialog_cue(world, actor, cue: i16) -> i32` | 1: `BUTTON`; 2 to 5: four presets; 6: `HOST_DEFEATED`; 7 to 13: a light and a cheer for a contestant (a row of seven pairs, literals); else 0 |
| a line has ended (0x2E) | `on_line_ended(world, actor, text, answer: i16)` with `state_after_line(text: DialogId) -> Option<ShowState>` | the lines with one fixed successor are `state_after_line`'s `match` over the ranges of `lines`; the others have an arm: the opening's lines (the state plus one; one takes the camera back first), the round intros and the two multiplayer starts (start the quiz's clock, then `NEXT_QUESTION`), the tie's two steps, the replay's questions (by the answer), the multiplayer winner's two steps, the farewell |
| a shot has ended (0x0B) | inline | takes the camera back; two shots lead on; answers 4 |
| the menu (0x20) | F-W14 | – |
| a contestant buzzed (0x83) | inline | from `QUESTION` or `SECOND_CHANCE` into the answering state; answers 0 otherwise (the contestant reads the answer) |
| the drop has landed (0x88) | `on_drop_finished(world, actor)` | the replay's loss, the multiplayer's end (the scores to the tournament, once), or `LOSER_WAIT` |
| the drop is released (0x6C) | inline | the camera turns to the picked contestant |
| pre-draw (0x1F) | `pre_draw(world, actor)` | the standard pre-draw and a model part by the playing animation |
| talk starts, talk ends (0x29, 0x2A), 0x32 | inline | the expression; the main player's control lock |

**`update`**: `update_show` holds the switch (the table of §7),
`update_answering` its largest arm; the tail stays in `update`.

**Repeated blocks:** `say_one_of` (17 times); `say_round_intro` (3);
"the final round uses another range" (5 times in `enter_verdict`): a
private `verdict_lines(event, final_round: bool) -> LineRange`
(preferred).

## 7. Idioms

- **The update's switch**, in the problem's terms:

  | State | Each frame |
  |---|---|
  | `OPENING_SHOT` | when the pod's shot has passed a moment: `OPENING_1` |
  | `SCENE_ANNOUNCED` | when the camera has settled: read the scene of the question, begin the quiz's phase `SCENE`, hand the camera's place to the quiz, start the scene |
  | `QUESTION` | in the final round, a shoulder button with the clock running: `PASSED`; the clock ran out: `NOBODY_BUZZED` |
  | `SECOND_CHANCE` | the clock ran out: `NOBODY_BUZZED` |
  | `ANSWERING`, `SECOND_ANSWERING` | in the final round a shoulder button: `PASSED`; otherwise, for a contestant no pad plays, after the think time: move the cursor once, then after the confirm time confirm; the clock ran out: the state's "timed out" |
  | `RIGHT`, `SECOND_RIGHT` | the host's animation stopped: `RIGHT_CHEER` |
  | `LOSER_SHOT`, `WON_LAST_SHOT`, `MULTIPLAYER_WINNER_SHOT` | the camera has settled: the next state |
  | `LOSER_WAIT` | unless the player lost: after the wait, the replay's result or the next round's introduction |
  | `BUTTON` | the animation stopped: `FINAL_VERDICT` |
  | `WON_WALK_OUT` | after the wait: release the drop of the player's podium, once |
  | 11 to 27 except as said | the counters are shown (`show_counters`), in the place the original calls it: after the transitions of the arm, and for `LOSER_SHOT` only together with the transition |

- **Three arms of `enter` do not store the state they were asked for:**
  `NEXT_QUESTION` when it hands on (it enters another state and
  returns), `ROUND_OVER` in the final round (it enters `FINAL_VERDICT`,
  speaks, sets the picked contestant and returns), and every hand-on
  is a nested `enter` that stores its own state. Model them as the
  family function's result (`Option<ShowState>`, `bool`), not as a flag
  variable.
- `on_line_ended` falls through from one opening line to the common
  "state plus one": take the camera back for that line, then the common
  arm.
- The message's argument is two halfwords; `halves` names them once.
  `dialog_number` and `on_line_ended` read the text from the high half,
  `on_dialog_cue` the cue from the low half.
- `ROUND_OVER` picks the loser: one lowest → that one; several → one of
  them drawn (`func_800DC128`), with the tie's line; the nine bits take
  the value as it comes (-1 gives 0x1FF) [raw].
- The multiplayer's end stores `MULTIPLAYER_OVER` directly (no `enter`).
- The host's animation states are set with `play_animation`
  (`func_80102424`), never `start_animation`.
- R-local: `enter` and the helpers read `Host` and `HostLocal` in short
  borrows around every send and every part's call (a send reaches the
  contestants, which call back into the host's block through the
  quiz's functions).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| actor +0x34 values 1 to 56 | `ShowState` constants (§4) |
| state numbers 1 to 6 | `HOST_IDLE`, `HOST_WRONG`, `HOST_RIGHT`, `HOST_PRESSES_BUTTON`, `HOST_SHOCKED`, `HOST_DEFEATED` |
| animation ids of C8 and the pre-draw | constants `WRONG_ANIMATION`, `BUTTON_ANIMATION`, `DEFEAT_ANIMATION` and the three others the pre-draw lists |
| `unk6C_0`, `unk64_20` | `picked`, `cursor_moved` |
| messages 0x82 to 0x8C, 0x6C, 0x3B | `Message` constants: `QUIZ_LISTEN` (0x82), `QUIZ_BUZZED` (0x83), `QUIZ_RIGHT` (0x84), `QUIZ_WRONG` (0x85), `QUIZ_SECOND_CHANCE` (0x86), `QUIZ_VERDICT` (0x87), `QUIZ_DROP_LANDED` (0x88), `QUIZ_RESUME` (0x89), `QUIZ_RELEASE_PLAYER` (0x8A), `QUIZ_CHEER` (0x8B), `QUIZ_LIGHT` (0x8C), `QUIZ_DROP_RELEASED` (0x6C), `QUIZ_REST` (0x3B) (Q-5c6-11) |
| game flags 0x584, 0x585, 0x586 | `QUIZ_ROUND_1_INTRO_HEARD`, `_2_`, `QUIZ_FINAL_ROUND_INTRO_HEARD` |
| texts | `lines` (below) |

`lines`: `OPENING_1` to `OPENING_5` (0x1460, 0x1461, 0x1463, 0x1465,
0x1464), `FINAL_ROUND_PRELUDE` (0x1462), `ROUND_1_INTRO` / `_AGAIN`
(0x1466, 0x146A), `ROUND_2_INTRO` / `_AGAIN` (0x1467, 0x146B),
`FINAL_ROUND_INTRO` / `_AGAIN` (0x1468, 0x146C), the ranges
`NOBODY_BUZZED` (0x146D to 0x1472), `RIGHT` (0x1473), `WRONG` (0x1479),
`SECOND_WRONG` (0x147F), `FINAL_WRONG` (0x1485), `SCENE_ANNOUNCED`
(0x14A1, three lines), `SECOND_RIGHT` (0x14A4), `TIMED_OUT` (0x14AA),
`FINAL_TIMED_OUT` (0x14B0), `FINAL_SECOND_WRONG` (0x14B6),
`FINAL_NOBODY_BUZZED` (0x14BC), `PASSED` (0x149A), `SECOND_TIMED_OUT`
(0x14DA) (six lines each), `LOSER_ROUND_1` (0x148B to 0x148D by
contestant), `LOSER_LATER` (0x148E to 0x1490), `FINAL_LOST` (0x1491),
`FINAL_WON` (0x1492), `TIE_ROUND_1`, `TIE_LATER` (0x14C7, 0x14C8),
`TIE_BROKEN` (0x14C9 to 0x14CB), `WINNER_ALONE`, `WINNER_BY_TARGET`,
`WINNERS_TIED` (0x1493, 0x1494, 0x1495), `WINNER_NAMED` (0x1496 to
0x1499), `FAREWELL` (0x14A0), `REPLAY_ROUND_1` to `REPLAY_FINAL_ROUND`
(0x14CC to 0x14CE), `REPLAY_RULES_2`, `REPLAY_RULES_FINAL` (0x14D1,
0x14D2), `REPLAY_START_1` to `_3` (0x14D3 to 0x14D5), `REPLAY_WON`,
`REPLAY_LOST` (0x14CF, 0x14D0), `MULTIPLAYER_INTRO` (0x1469),
`MULTIPLAYER_RULES_1` to `_5` (0x14D6, 0x14C2 to 0x14C5),
`MULTIPLAYER_START_BY_SCORE`, `_BY_TIME` (0x14C6, 0x14D9); the intro
text `ROUND_TITLE` (0x1A89).

## 9. For the specification and the adapter

- The hooks as entries; the host with its two blocks (U7's models), the
  nine bits, lifecycle bits 16 and 20, the state number 1 to 6.
- `enter`: one generated case set per state is too thin for the big
  switch; the specification gives `state` the specials 1 to 57 and 0
  (every arm), with `cases` raised (reason: 56 arms, several with
  three-way branches on stubs).
- `on_message`: the message's specials: the sixteen it knows and one
  it does not; the argument's high half with every text of `lines`
  and the ends of each range plus one beside (the band of every range:
  0x146C against 0x146D, 0x1472 against 0x1473 and so on); the low half
  0, 1 and the cues 0 to 14.
- `update`: every state; the two timers at 0, the delta, above;
  the shoulder button's stub 0 and 1; `is_played` both ways.
- C8a: the animation's timer at each moment of the three tables and
  beside (the moments are ROM content: the cases take them from the
  build and place the timer a frame before, on and after each); the
  windows' bounds are literals: both sides of all eight.
- Stubs: the sends as stubs by actor id (their targets are the other
  kinds; the reply of the buzz's send is U9's side); the kit's talk; the
  quiz's functions run under `allow` with the quiz's block as state
  (U6's specification gives the layout) or as stubs by their original
  names, as the porter finds cheaper for the log: **fixed: under
  `allow`**, since content calls content directly (5-0 §3.5) and the
  flags' stubs are then the quiz's.
- What only unit tests cover: `state_after_line` for every line
  (against a table written from the C's cases); the descriptor's slots.
- Runner: nothing beyond 5-0's trial points.

## 10. Considered and rejected

- **An enum for `ShowState`:** blocked by O2 (the stored word is
  incremented and compared as a number; states without a case are
  stored).
- **A table of state transitions as data:** the transitions hang on
  different conditions with side effects in a fixed order; a table
  would be a second interpreter. The one part that is a pure mapping
  (a line's successor) is `state_after_line`.
- **One `ShowContext` struct passed to every helper:** the helpers need
  the world and the actor; the blocks are reached through the accessors
  (R-local), not carried.
- **Merging the three round introductions:** they order the animation
  and the camera differently [O7].
- **The show's state as the actor's state number:** the state number is
  the host's animation; the two change independently.
- **Returning `bool` from `on_message`:** the hook's `i32` is the reply
  (0, 1, 4, or a number for the dialog).

## 11. Open questions

Q-5c6-7 (the nine bits, lifecycle bits 16 and 20), Q-5c6-11 (the
messages' names) of `minigame.md`. The plan check's Q-PC6-6 (`TextId`; in
`minigame.md` §11): **Answered (provisional, D-W5-84, 2026-12-22):**
`DialogId` for dialog numbers, no `TextId`; the show's lines are
`DialogId` constants.

## 12. Checks

- [x] All 15 functions read in full; each once in §5.
- [x] Contract complete; stop points none of its own; wraps none.
- [x] Thresholds: the ranges' bands, the timers, the moments (§9).
- [x] Tables as rows and script references [O14].
- [x] The state, the messages, the texts cite O2; the picked contestant
      is raw [O5].
- [x] No `&mut` output.
- [x] No duplicate type (`DialogId` (main's, D-W5-84), `Message`, `AnimationIndex` are the
      earlier plans').
- [x] The three long functions have their helpers (§6); at most five
      parameters.
- [x] Repeated blocks: `say_one_of`, `say_round_intro`, `verdict_lines`.
- [x] Names and the glossary of states, messages and lines.
- [x] ROM content named; the texts' and messages' numbers are literals
      of the code, not data.
- [x] No body, no formula, no quoted C.
- [x] Compiled in the scratch crate (the family functions as private
      items).
- [ ] Not checked: who sets the host's lifecycle bit 16; whether
      contestant 8 as "buzzed" (tested in `on_activated`) can occur
      (no writer found in the group's TUs); [D] of C10.
