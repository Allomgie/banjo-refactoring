# Plan: `actors::bosses::hag1` — the quiz (from `ch/digger/boss.c`, decomp `dd255b2`; `hag1/quiz.rs`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-4 (2026-12-22):** the callees, messages, flag accessors, module paths and the group's services bounds are aligned with main (`main` at `3c78a01`) and with the checked 5b-1 plans; `hag1.md` §0.6 maps every callee of the six TUs to main's item. The record of every change, the items main lacks and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-4.md`.

Read `hag1.md` §0 first (the group's pattern, flags, demand, messages,
questions).

## 1. Summary

Grunty's questions. `start` picks an unasked question of a group (three
groups of twenty, a bit set each), locks the player and moves her into
the asking phase; `update` opens the option menu (4d L4, embedded in
Grunty's block at +0x10C, P1-15), waits for the answer, plays the
reaction and her reply line once, and reports the end to the script.
The menu reports through `OPTION_EVENT` (`option_event`), and the timer
slot 8 (`QUIZ_TIMER`, expiry `DIGGER_BOSS`; `hag1.md` §0.3 G6) marks a late answer wrong (`time_up`).

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_80802CDC`; Grunty's first update | `menu_up` | – | – | – |
| C2 | `func_80802D00`; Grunty's update (quiz phases) | step, `menu_up`, `answered_right`, `reply_running`, `delay` | IDLE: –. OPEN_MENU: C6. ASKING: the menu's update. MARK_WRONG: the menu's update; `step_timer(delay)` ran out → the menu's "wrong" mark. ANSWERED: the menu's close, `menu_up` off, `set_target_classes(1)`; right and `say_once(3)` false → `speaker_camera`, `say` (reply to right), REPLYING, `reply_running`; wrong and `say_once(4)` false → the same with the other reply; else `play_animation(6)`, REACTING. REACTING: `is_stopped` → unlock the main player, `show_accessory(false)`, `play_animation(8)`, IDLE, **true**. REPLYING: reply over → `play_animation(6)`, REACTING | – | **every step 0 to 6 and one outside**; `say_once` is evaluated only after the `answered_right` test (the C's `&&`): kept |
| C3 | `func_80802EF8`; Grunty's on-remove | – | – | – | **dropped**: empty (§5) |
| C4 | `func_80802FEC`; Grunty's update, `dialog_ended` | step, group, question | step OPEN_MENU; C8; `set_control_lock(main, false)`; `set_control_lock_at(main, 2, her position)`; `set_phase(phase, 4)` | C8's | groups 0 to 2; [D] one caller passes a fourth argument (ignored) |
| C5 | `func_80803078`; Grunty's `OPTION_EVENT` | step, `open`, `answered_right`, `delay`; the timer slot | event 0: C7. 2 and 3: C13, ANSWERED. 4: the chosen index (the menu's) against `right_index`, `open` off, `answered_right`, C13; right → the menu's "right" mark and the right jingle; wrong → "wrong" mark and the wrong jingle. 5: as 4 wrong without the compare. 9: the timer slot `QUIZ_TIMER`: its time and mode, `set_timer_expiry(QUIZ_TIMER, Some((DIGGER_BOSS, her marker)))` (C12 is the expiry's hook, P2-26), `show_timer` on, `start_timer`. 10: not `open` → MARK_WRONG, `delay` 0.4. Others: nothing | – | **events 0, 2, 3, 4 (right and wrong), 5, 9, 10 and one other** |
| C6 | `func_80803224`; C2 | the menu, step, `menu_up`, `open` | the menu reset to its zero state, then 4d L4's set-up in the C's order (init with `message_option_owner`, the question's text and her marker; count, rows, mode, title cycle, title portrait, portrait table, the two flags, start); step ASKING, `menu_up`, `open`; `set_target_classes(9)` | – | – |
| C7 | `func_80803338`; C5 | the menu | for the three answers: the option's text (the question's text plus 10 plus the row), the option on | – | – |
| C8 | `func_808033A0`, `func_80803424`; C4 | the group's asked set | a random index in the group (`next_int_in(0, 20)`); up to 20 tries: unasked → mark it, the group's first text id plus the index; else the next, wrapping; all asked → clear the set, a new random index, mark, return | **Draws:** one, or two when all were asked | **O9:** a group outside 0..2: the C's lookup gives NULL and the caller reads it: panic |
| C9 | `func_80803524`, `func_80803558`; C8 | the set | the bit `index & 7` of byte `index >> 3` | – | – |
| C12 | `chdiggerboss_entrypoint_2`; the timer slot's hook | step | the owner's actor; step ASKING → the menu's "wrong" mark | – | step ASKING and other |
| C13 | `func_80803610`; C5 | the timer slot | `timer_running` → `set_timer_expiry(QUIZ_TIMER, None)`, mode 0, `show_timer` off | – | [D] a result declared, none returned (unread) |

Exceptions: O9 at C8 (a group outside 0..2 panics); O6: C8's
count out-parameter becomes part of the `Option`'s tuple.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| Grunty +0x40 .. +0x58 | game state | `Quiz` (T1) |
| Grunty +0x10C | game state | `Grunty::menu` (4d L4's `OptionMenu`, P1-15) |
| timer slot 8 | game state | the timers' slot 8: `const QUIZ_TIMER: TimerSlot = TimerSlot(8)` (main has no slot constant for it); its expiry `pub const DIGGER_BOSS: TimerExpiry = TimerExpiry(8)` (allocated, PC-5b4-3, D-W5-72; this unit adds it and its arm in `bt_game`'s `run_timer_expiry`; `hag1.md` §0.3 G6) |
| `D_80809F28` (each group's first text id), `D_80809F34` (portraits) | initialised data | `QuizData::{groups, title_portraits}` |

## 4. Types

Declarations: `workers/p5/g5b4/src/hag1/quiz.rs` (compiled).

- **T1 `Quiz`**: `step: QuizStep` +0x40, `answered_right: bool` +0x41,
  `menu_up: bool` +0x42 (read by Grunty's draw: the menu draws),
  `group: u8` +0x43, `question: u16` +0x44, `reply_running: bool` +0x46
  (`i16`, 0/1), `open: bool` +0x48, `delay: f32` +0x4C, `asked:
  [AskedSet; 3]` +0x50, +0x53, +0x56.
- **T2 `AskedSet([u8; 3])`**: twenty bits (fixed: the C's bytes, O1).
- **T3 `QuizStep(u8)`**: `IDLE` 0, `OPEN_MENU` 1, `ASKING` 2,
  `MARK_WRONG` 3, `ANSWERED` 4, `REACTING` 5, `REPLYING` 6 (O2).
- **T4 `QuizData`**. Constants (p): `QUESTIONS_PER_GROUP` (20), the
  reply lines' indices (3, 4), their text ids, the jingles, the mark
  delay (0.4), the timer's time (5).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80802CDC` | `quiz::reset` | ported | C1 |
| F2 | `func_80802D00` | `quiz::update(world, actor) -> bool` | ported | C2 |
| F3 | `func_80802EF8` | an empty `fn` with its alias | **dropped**: an empty function called from Grunty's on-remove; no effect, no call (the alias rule of 2026-12-20: an empty `fn` carries `#[doc(alias)]`) | C3 |
| F4 | `func_80802FEC` | `quiz::start(world, actor, Phase, group: u8)` | ported | C4 |
| F5 | `func_80803078` | `quiz::option_event(world, actor, right_index: i16, event: u16)` | ported | C5 |
| F6 | `func_80803224` | `quiz::open_menu` | ported | C6 |
| F7 | `func_80803338` | `quiz::set_answers(&mut OptionMenu)` | ported | C7 |
| F8 | `func_808033A0` | `quiz::asked_of(&mut Quiz, group) -> Option<(&mut AskedSet, u32)>` | ported | C8 |
| F9 | `func_80803424` | `quiz::pick_question(world, actor, group) -> u16` | ported | C8 |
| F10 | `func_80803524` | `quiz::is_asked(&AskedSet, index) -> bool` | ported | C9 |
| F11 | `func_80803558` | `quiz::set_asked(&mut AskedSet, index, on)` | ported | C9 |
| F12 | `chdiggerboss_entrypoint_2` | `quiz::time_up(world, marker: MarkerId)` (main's pattern `wasp_statue::time_up`; `bt_game`'s `run_timer_expiry` dispatches `DIGGER_BOSS` to it) | ported | C12 |
| F13 | `func_80803610` | `quiz::stop_timer(world)` | ported | C13 |

13 originals: 12 ported, 1 dropped.

## 6. The cut

One file; no function over 70 lines. The menu calls go through 4d L4's
`OptionMenuAt::Block` (P1-15) with Grunty's block; C6's zeroing is the
menu's own reset (4d), not a byte fill.

## 7. Idioms

- C2's step 4 tests `answered_right` before `say_once`: `say_once`
  marks the line said, so the order is behaviour (kept).
- The C hands the menu by address to every 4d call; the port reaches it
  through `KindState::option_menu()` (P1-15).

## 8. Names

| Original | Name |
|---|---|
| +0x40 .. +0x56 | the quiz's **step**, **answered right**, **menu up**, **group**, **question**, **reply running**, **open**, **delay**, **asked** sets |
| `chdiggerboss_entrypoint_2` | **time up** |

## 9. For the specification and the adapter

- **State:** `Quiz` by offset; the menu's state (4d's adapter); the
  timer slot 8.
- **Cases:** every step; every event of C5 in every step; the right and
  the wrong answer with the reply line said and not; groups 0 to 2;
  an asked set with all twenty bits set (the clearing path) and with one
  free bit at each place relative to the random start (the wrap).
- **Random:** `next_int_in` once or twice (C8).

## 10. Considered and rejected

- **`[bool; 20]` for the asked sets:** the bits are what the oracle
  compares; three bytes per group keep them (O1).
- **A fresh `OptionMenu::default()` for C6's zeroing:** that is the
  plan, through 4d's reset if 4d has one; no byte fill.

## 11. Open questions

- **Q-5b4-10 (against 4b timers.md). The timer slot's hook** is called
  with an unused first word and the owner's marker (the C's `(s32, s32
  handle)`). Planned as `fn(&mut W, MarkerId)`; 4b's `TimerWorld` names
  the hook's type.
  **Answered (2026-12-12, P2-26):** as planned: the timer hook
  `fn(&mut W, MarkerId)` goes into 4b's block as (P) (wave-4 change, part
  A's work item); 4b's name for the type wins.
- **PC-5b4-3 (plan check; the coordinator's numbers). The timer's
  expiry id.** Main dispatches timer hooks by `TimerExpiry` numbers that
  the coordinator allocates; the quiz uses slot 8 and needs one.
  Recommendation: `TimerExpiry(8)` `DIGGER_BOSS`.
  **Answered (provisional, D-W5-72, 2026-12-22):** 8 is `DIGGER_BOSS`
  (1 to 9 now allocated); this unit adds `pub const DIGGER_BOSS:
  TimerExpiry = TimerExpiry(8)` and its arm in `run_timer_expiry` (§3).

## 12. Checks

- [x] All 13 functions read in full; each once in §5.
- [x] Draws C8; stop C8 (panic); no wrap (C8's index wraps by its own
      comparison, not by overflow).
- [x] Declarations compile.
- [ ] Not checked: 4d L4's names of the menu's entry points 9, 14, 21,
      28 to 30, 37, 38 (the `option_menu.md` rows read cover 8 to 12,
      14, 32, 35, 40).
