# Plan: `actors::npc::mole::training` (from `overlays/ch/mole/_training.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Unit U4 of group 5c-1. Conventions, flag views, messages and demand:
`jamjars.md` §0. Library: Jamjars' lesson (U1); option menu: 4d L4
(`option_menu.md`); the handler's door: 5c-6's `MinigameWorld` (P2-166).

## 1. Summary

The move-training spot: a mole kind that sits on a hill (U2) with the
hill's model, greets the player (through U1's `notice_player` or
`talk_once`), opens an option menu of the moves of its category (the
placement's yaw holds the category), lets the player pick a move, checks
that the move's ability is learned, explains it (`talk`) and returns to
waiting. Category 6 only talks once and stores progress flag 0x53.

Shape: one K2 module; the state number as `AnimationIndex` constants
(Q-5-9 (a)); `target_yaw` holds the category or the chosen move index as
a float number (U1 §0.1); the option menu in data block 0 through L4's
free functions and `OptionMenu` methods; the handler as a free function
that the world's `MinigameWorld::mole_training_option_event` calls
(P2-166); the move rows and the category choices as ROM in
`MoleTrainingData` (K6); the option texts are code literals (constants).

## 2. Contract

| Id | Original | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C-T1 | `func_80800000` (on remove) | data block 0 | `destroy_option_menu(actor, 0)` if the block exists | none | **[D]** `s32` without a return | – | – | – | the return register |
| C-T2 | `func_80800034` (draw) | r state | states 5, 6, 7: `draw_option_menu(at, gfx)` | none | – | – | – | – | – |
| C-T3 | `func_80800088` (update) | r partner, state; w state (direct stores 4, 12), target_yaw | by state: C-T4 (1), C-T5 (2), store 4 (3), C-T8 (4), `update_option_menu` (5), destroy + ability check → `start_animation` 8 or 10 (7), destroy + 11 (6), `jamjars::talk(row.dialog, none, false)` → `set_player_hold(FREE)` + 12 (10), C-T9 (9), C-T10 (11), C-T10 (12), `set_player_hold(FREE)` + store 12 (13) | target_yaw → row index (truncation, O9) | – | – | runs only with a partner; states 8 and others: nothing (reproduced, P1-13, Q-5c1-15) | – | – |
| C-T4 | `func_80800270` | r target_yaw | category 6: flag 0x53 clear → `jamjars::talk_once(none, 350)`; set → as the others; others (0..5, 7): `main_player_transformation_mask() & 0x701` and `jamjars::notice_player(none, 0, none)` → `start_animation(2)` | as C-T3 | – | – | categories 0..7; others nothing | – | – |
| C-T5 | `func_808003D4` | r target_yaw; w state (store 3) | category 6: flag 0x53 clear → `store_progress_flag(0x53, true)`; others: `jamjars::set_player_hold(WALKED_IN)`, store 3 | as C-T3 | – | – | as C-T4 | – | – |
| C-T6 | `func_808004D0` | the menu's option texts | `set_option_text(i, text)` by category (two or three options; code literals) | as C-T3 | **[D]** `volatile int` without a return | – | categories 0..5, 7 | – | the return register |
| C-T7 | `chmole_training_entrypoint_0` (the handler, P2-166) | w target_yaw | event 3: target_yaw := the category's choice at `index` (int → float), `start_animation(7)`; event 0: C-T6; event 2: `start_animation(6)` | int → float (O9) | – | – | `index` within the category's choices (O5); events 0, 2, 3, others nothing | `context` resolves the actor; `at` reaches the menu | – |
| C-T8 | `func_80800988`, `func_808008E4`, `func_80800A48` | w data block 0 (the menu) | `create_option_menu(actor, 0, MoleTraining, none, 0x184A)`; `set_visible_count`, `set_option_count`, `set_mode(Pick)`; `set_title_portrait` (flag 0x578 → 0xF, else 0x9E); `set_option_portrait(i, 0xD or 0xC by parity)`; `set_title_cycle(0, 1, 3, 4.0)`; `start`; `start_animation(5)`. A48: categories 1, 2, 4 → three options, 0, 3, 5, 7 → two; 6 and move indices 10..26 → `start_animation(4)` | as C-T3 | – | – | – | – | – |
| C-T9 | `func_80800BA8` | r/w target_yaw, state | move index 10..26: target_yaw := yaw (float → int → float), store 4; else store 11 | the two conversions | – | – | – | – | – |
| C-T10 | `func_80800C28`, `func_80800C3C` | w state; target_yaw | store 13; target_yaw := yaw (float → int → float), store 1 | as C-T9 | – | – | – | – | – |
| C-T11 | `func_80800C70` (first update) | w target_yaw | target_yaw := yaw (float → int → float); `jamjars::set_up(actor, true)` | as C-T9 | – | – | yaw 0..7 (the category) | – | – |
| C-T12 | `chmole_training_entrypoint_1` (descriptor) | – | – | – | update, draw, on remove, first update, constructor; no message hook | – | – | `ActorInfo<W>` (K2) | – |

## 3. State

The state number (territory 15..10; with direct stores), `target_yaw`
(category 0..7, or move index 10..26), `partner` (the hill), data block 0
(the option menu, L4's record); Jamjars' fields through U1's functions.
Static: `MoleTrainingData` (ROM). Flags 0x53 and 0x578 (progress).

## 4. Types

| Id | Rust | Notes |
|---|---|---|
| T-T1 | `training::state` constants 1..13 | `WAITING`, `GREETED`, `WALKED_IN`, `MENU_DUE`, `MENU_OPEN`, `MENU_CANCELLED`, `MOVE_CHOSEN`, `MOVE_UNKNOWN`, `PRACTICE_OVER`, `EXPLAINING`, `LEAVING`, `RESETTING`, `RELEASING` (provisional) |
| T-T2 | `TrainingCategory(u8)` [O2] | the placement's yaw; `TALK_ONLY` 6 |
| T-T3 | `TrainingRow { dialog: i16, ability: i8 }` | 8 bytes per row from the address the code reads (P2-07, Q-5c1-14); bytes 3..7 not read (L1: `unknown_0x03` to `unknown_0x07`) |
| T-T4 | `MoleTrainingData { rows: Vec<TrainingRow>, choices: [Vec<i16>; 7] }` | ROM; rows by move index (27), the choices per category without 6 |

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F-T1 | `func_80800000`, `func_80800034` | `training::on_remove`, `training::draw` (hooks) | ported | C-T1, C-T2 | fixed |
| F-T2 | `func_80800088` | `training::update` (hook) | ported | C-T3 | fixed |
| F-T3 | `func_80800270`, `func_808003D4` | private `greet`, `walk_in` | ported | C-T4, C-T5 | preferred |
| F-T4 | `func_808004D0` | private `set_option_texts(world, at, category)` | ported | C-T6 | preferred |
| F-T5 | `chmole_training_entrypoint_0` | `training::option_event(world, at, context, index, event)` (the body of `MinigameWorld::mole_training_option_event`) | ported | C-T7 | fixed |
| F-T6 | `func_808008E4`, `func_80800988`, `func_80800A48` | private `set_portraits`, `open_menu(world, actor, visible, count)`, `menu_due` | ported | C-T8 | preferred |
| F-T7 | `func_80800BA8`, `func_80800C28`, `func_80800C3C` | private `practice_over`, `start_leaving`, `reset_category` | ported | C-T9, C-T10 | preferred |
| F-T8 | `func_80800C70` | `training::first_update` (hook) | ported | C-T11 | fixed |
| F-T9 | `chmole_training_entrypoint_1` | `training::mole_training_entry`, `mole_training_info` | K2 | C-T12 | fixed |

15 functions. The yaw-to-category conversion repeats three times (C-T9,
C-T10, C-T11): one private `category_from_yaw` (same statements).

## 6. The cut

One module `mole::training` beside `spots` and `hill`. The impl of
`MinigameWorld::mole_training_option_event` is the game world's (bt_game,
R-up), one line calling F-T5; this plan declares F-T5 only.

## 7. Idioms

- The update is a `match` on the state with a do-nothing last arm; the
  direct state stores are `set_kind_state` (U2's helper), the others
  `start_animation`, as the C chooses per arm.
- Each category switch is a `match` on `TrainingCategory` with the C's
  arms; the option texts and counts are code literals (constants), the
  choices ROM rows.
- The menu: `create_option_menu`, then `option_menu_mut(world, at)` for
  the methods (L4 F2), never held across a call into the world.

## 8. Names

`TALK_ONLY_FLAG` (0x53), `PORTRAIT_FLAG` (0x578), `TRAINABLE_FORMS`
(0x701), `MENU_STRINGS` (0x184A), `GREETING_RANGE` (350); the portraits
by their 4d L4 ids. Category names from the moves they list are left to
the porter (preferred).

## 9. Spec & adapter

Equivalence on the state, `target_yaw`, the menu's record (L4's fields)
and the calls into U1 and L4 in order. The adapter converts the handler's
first argument (the owner's marker) to `context` and its menu pointer to
`at` (`OptionMenuAt::Block { owner, block: 0 }`), as 4d L4's
`run_handler` passes them.

## 10. Considered and rejected

- A typed `TrainingTarget` enum (category or move) for `target_yaw`:
  rejected, the field is Jamjars' shared float (U1 §0.1) and the C mixes
  both readings in one field.
- The choice tables as code constants: rejected, they are initialised
  data (R-1.9).

## 11. Open questions

- **Q-5c1-14** (T-T3): the code reads the rows at two bytes before the
  symbol the decomp names for them (the dialog half sits in the last
  bytes of the word before); the decomp's split into two symbols does
  not follow the rows. Options: (a) one ROM table of 27 eight-byte rows
  starting at the dialog half, fields `dialog` and `ability`, the rest
  unknown (L1); (b) the two symbols as raw bytes, read by offset.
  Recommendation (a); the plan assumes (a), the content extractor reads
  the rows from that address.
  **Answered (2026-12-12, P2-07):** (a): one ROM table extracted from the
  address range the code reads (27 eight-byte rows from the dialog half),
  typed by its rows, with a module-doc note; the decomp's two symbols are
  aliases only.
- **Q-5c1-15** (C-T3, [G]?): no arm leaves state 8 (move not learned),
  state 9 is entered by no code of the group, and category 6 stays in
  state 2 after storing flag 0x53; the kind has no message hook. Unless
  the kind's animation table chains these states (4a's start animation),
  they are dead ends. Options: (a) port as is (no arm); (b) record as a
  game bug. Recommendation (a), with a check against the descriptor's
  animation table at port time; the plan assumes (a).
  **Answered (2026-12-12, P1-13):** (a): states 8 and 9 ported without
  arms (defined behaviour, reproduced), checked against the descriptor's
  animation table at port time.

## 12. Checks

- Every state of C-T3 with and without a partner; the direct stores do
  not start an animation.
- C-T4, C-T5 per category, flag 0x53 clear and set; the form mask.
- C-T7: events 0, 2, 3 and another; every index of every category.
- C-T8: the record after opening (counts, mode, portraits by flag 0x578,
  title cycle) for a three- and a two-option category.
- C-T9 to C-T11: yaw values with fractions (the truncation).
