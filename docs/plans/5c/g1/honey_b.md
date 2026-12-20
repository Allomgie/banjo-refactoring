# Plan: `actors::npc::honey_b` (from `overlays/ch/honeyb.c`, 22 of its 23 functions; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Unit U7 of group 5c-1. Conventions, flag views, messages and demand:
`jamjars.md` §0. The sub game: 5c-6 `sub_game.md` (the host keeps a
`SubGame` in its data block, `Embeds<SubGame>`); the exchange: 4a g3's
`ItemExchange`; the extra health: 4c's `gcextra` (E1 to E3). The TU's
`chhoneyb_entrypoint_2` (an info-bar icon-row renderer) is mapped to
`bt_game::subsystems::ui::infobar::icon_row`, not to this group.

## 1. Summary

Honey B in her hive trades Empty Honeycombs for health upgrades. When
the player arrives (`ACTIVATED` without flag 0x4E9) she walks them in and
greets them once; on talk she says how many upgrades the combs buy (or
what is missing), offers the trade, takes the combs (item exchange),
and counts the health display up one segment at a time with a rising
pitch, then applies the upgrades and tells every companion (actor 0x4B8,
one per upgrade, placed with variant 0x32 + n) how many are bought; a
companion fades out when its upgrade is bought.

Shape: two K2 modules (`honey_b`, `honey_b::companion`); Honey B's
state number with constants, her local block as `HoneyBLocal`, data
block 1 as `HoneyBBlock { game: SubGame, exchange: ItemExchange }` with
`Embeds<SubGame>`; the upgrade arithmetic as private functions over 4c's
`extra_health` (E1, E2).

## 2. Contract

| Id | Original | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C-B1 | `chhoneyb_entrypoint_0`, `_1` (descriptors) | – | – | – | the descriptors (ROM): Honey B's update, empty alt hook, standard draw, on remove, first update, constructor, message; the companion's update, empty alt hook, draw with message set-up, first update, constructor, message | – | – | `ActorInfo<W>` × 2 | – |
| C-B2 | `func_80800018` (say) | – | `start_dialog(own marker, dialog, options, position, 0x9B)`, `play_animation(2)` | none | – | – | – | – | – |
| C-B3 | `func_80800058` (count) | w local `affordable`, `needed`; block exchange count | per upgrade from the next to E2: combs − needed ≥ cost → affordable + 1, needed + cost; `exchange.set_count(needed)` | none | – | – | – | – | – |
| C-B4 | `func_8080011C` (start the count-up) | w state (animation 3), local `slide`, `shown`, `target`; timer; behaviour 30 := 0 | `set_main_player_control_lock(2)`, `main_player_max_health`, `start_track_if_free(0xA)` | none | **[D]** `int` without a return | – | – | – | the return register |
| C-B5 | `func_80800194` (first update) | local `walk_point`; block 1 | `props_of_id(0x1C1)` first found → its position; `exchange.init(0x4B7, 0x258, 3)`; C-B3; `sub_game::start(game, 0)`; `game.set_view(ROM view)`; `reset_health_display(1)` (`func_800A16BC`) | none | – | – | – | – | – |
| C-B6 | `func_80800240` (on remove) | block 1 | expression present → `release_expression(0)`; game open → `sub_game::close` | none | – | – | – | – | – |
| C-B7 | `func_808002AC` (update) | state, local, timer, behaviour 29 | C-B10; `keep_out_of_cylinder(position, 400, 0, 80, 14)`; C-B13; `set_health_display(state == 1)`; 1: not in cutscene → `add_items(0x49, 0)` (show), nothing affordable and upgrades left → `show_counter(0x107, next cost, 0)`; `talk_button_facing(position, 600, 60, 0)` → all bought: frame players (3, 0, 0) + 0x1521; `GREETED` (flag 0, P1-06) set → C-B11(0x1519, 0); else frame players + 0x1519. 4: behaviour 29 → frame players + 0x1518. 5: `model_centre`, `exchange.update` → 0x1553. 3: the count-up (counter 0x119 with `shown`/`target`; slide in at twice the frame delta to 1.0, then a pitched sound (0x66C, pitch mapped over 1..10 to 0.8..1.5, volume 0x7D00); timer done → all shown: C-B9, lock 0, state 1; else next segment, slide 0, timer 0.75) | `shown` to float for the pitch (O9) | – | – | states 2 and others: nothing | – | – |
| C-B8 | `func_80800920`, `func_80800968` (choice, message) | behaviour 29 | 0x2E → C-B11(high, low); 0x30 → 0x1520: combs missing, 0x151B: affordable, else −1; 0x32: interrupt 0x8D, behaviour 29 := 1; 0x52: `set_shot_scaled(row, scale)`; 0x0B → 3; 0x95: expression (0, 0x9B), look limits (60, 20); flag 0x4E9 clear and not in cutscene → drone walk to `walk_point` (pace 300), `sub_game::run_shot(1, 0x60, none)`, state 4; 0x57 → `sub_game::show_intro` | none | **[D]** 0x52 passes the scale's bits in an integer register (no prototype in scope): the callee reads the scale | – | – | the replies as `i32` | – |
| C-B9 | `func_8080062C` (apply) | – | `add_extra_health(affordable)` (E3), `request_health_display(main player's transformation)` (`func_800A1658`, 4b's name (P), P2-26), C-B3, `send_to_actor_id(0x4B8, messages::UPGRADES_BOUGHT, bought)` (the module's constant, P1-03) | none | – | – | – | – | – |
| C-B10 | `func_80800680` (expression) | – | expression of the actor (**[D]** called without its argument: the register holds the actor); animation 0x4AD near its start, end or in the middle window (`animation_timer`, `in_animation_window`) → blink; `update_expression(own marker)` | none | – | – | – | – | – |
| C-B11 | `func_80800744` (dialog ended) | – | 0x1518 → flag 0x4E9, then as 0x1519: `set_progress_flag(GREETED)` (flag 0, P1-06), the next line by `affordable` (0: missing 1 → 0x151F else 0x1520; 1: 0x151A; more: 0x151B), frame players (3, 1, 0); 0x151A/B → 0x151C; 0x151C by answer 1 → 0x151D / 0x151E (options 0x4E); 0x151D: `exchange.begin`, frame players (2, 1, 0), state 5; 0x1553: close, C-B4; others: close, state 1. Then C-B2 with the next line | none | – | – | – | – | – |
| C-B12 | `func_80800B58`, `B78`, `B98`, `BD8`, `C0C` (arithmetic) | – | combs (`item_count(0x49)`), bought (E1), the cost of upgrade n (−1 outside 1..E2), combs missing for the next, the next cost | none | **[D]** `B58`, `B78`, `C0C` have no `return`: the callee's value stays in the register (as Q-5c1-13 (a)) | – | n ≥ 1 | `i32` | – |
| C-B13 | `func_80800B2C` | – | `update_loop_sound(position, on, row)` | none | – | – | – | – | – |
| C-B14 | `func_80800C34`, `func_80800C58`, `func_80800C78` (companion) | placement value | first update: `set_collision_scale(0.7)` (**[D]** the float's bits in an integer register); update: push the players out (`func_8010C964`, **[D]** without its argument); message: 0x95 → bought ≥ placement − 0x32 or in cutscene → delete; 0x29/0x2A bone matrices of slot 2 acquire/release; 0x1F skinned pre-draw (slot 2), part 3 off; 0x23 with bought ≥ placement − 0x32 → `start_fade_out_and_delete` | none | answers 1 / 0 | – | placement 0x32 + n | – | – |

## 3. State

Honey B: state number; behaviour 30 (`talking`, cleared in C-B4), 29
(`arrived`); `timer`; scale. Local block (`HoneyBLocal`): `walk_point`
(words 0..2), `target` (3), `affordable` (4), `needed` (5), `shown` (6),
`slide` (7, f32). Data block 0: the expression (acquired on 0x95); block
1: `HoneyBBlock`. Progress flags 0x4E9 and 0 (Q-5c1-21). Companion: its
placement value only.

## 4. Types

| Id | Rust | Notes |
|---|---|---|
| T-B1 | `honey_b::state` constants 1..5 | `WAITING`, `TALKING`, `COUNTING_UP`, `WALKING_IN`, `TAKING_COMBS` |
| T-B2 | `HoneyBLocal { walk_point: Vec3, target: i32, affordable: i32, needed: i32, shown: i32, slide: f32 }` | R-local |
| T-B3 | `HoneyBBlock { game: SubGame, exchange: ItemExchange }` | data block 1 (`Embeds<SubGame>`, 5c-6) |
| T-B4 | `HoneyBData { view: [f32; 4], framing: [f32; 4], hive_sound: SoundScriptRef }` | ROM |

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F-B1 | `chhoneyb_entrypoint_0`, `_1` | `honey_b_entry`/`_info`; `companion::companion_entry`/`_info` | K2 | C-B1 | fixed |
| F-B2 | `func_80800018`, `func_80800058`, `func_8080011C` | private `say`, `count_affordable`, `start_count_up` | ported | C-B2 to C-B4 | preferred |
| F-B3 | `func_80800194`, `func_80800240`, `func_808002AC` | `first_update`, `on_remove`, `update` (hooks) | ported | C-B5 to C-B7 | fixed |
| F-B4 | `func_8080062C`, `func_80800680`, `func_80800744` | private `apply_upgrades`, `update_expression_blink`, `dialog_ended` | ported | C-B9 to C-B11 | preferred |
| F-B5 | `func_80800920`, `func_80800968` | private `dialog_choice`; `on_message` (hook) | ported | C-B8 | fixed |
| F-B6 | `func_80800B2C`, `B58`, `B78`, `B98`, `BD8`, `C0C` | private `hive_sound`, `combs`, `upgrades_bought`, `upgrade_cost`, `combs_missing`, `next_cost` | ported | C-B12, C-B13 | preferred |
| F-B7 | `func_80800C34`, `C58`, `C78` | `companion::{first_update, update, on_message}` (hooks) | ported | C-B14 | fixed |

22 functions.

## 6. The cut

One module `npc::honey_b` with `companion` nested (same TU, its own
descriptor; reached by Honey B only through the actor id and message
0x23). The icon-row renderer of the same TU is the UI's.

## 7. Idioms

- The sub game and the exchange live in one block value; each call takes
  `&mut` of the field it needs (K5: copy out, call, write back where a
  call can reach Honey B again).
- The count-up keeps the C's order inside state 3 (display, counter
  test, slide, timer) and the countdown of 4b's `bt_core::time`.
- The upgrade loop is a `while` over the upgrade number with the C's two
  reads of E2 per round (a stop-free read; kept for the order of calls).

## 8. Names

Dialogs by role (`GREETING` 0x1519, `FIRST_GREETING` 0x1518, `ALL_BOUGHT`
0x1521, `OFFER` 0x151C, `ACCEPTED` 0x151D, `TAKEN` 0x1553, …), counters
`NEXT_COST_COUNTER` (0x107), `HEALTH_COUNTER` (0x119), items `COMBS`
(0x49), `COMB_ITEM` (0x4B7), actor `COMPANION` (0x4B8), marker prop
0x1C1 `WALK_POINT_PROP`, flags `MET` (0x4E9), `GREETED` (the module's
alias of the neutral `progress::FLAG_0`, P1-06); message 0x23 as the
module constant `honey_b::messages::UPGRADES_BOUGHT` (P1-03, its
sender's module).

## 9. Spec & adapter

Equivalence on the state, the local block, block 1 (5c-6's `SubGame`
bytes and 4a's exchange record), timer, the flags, items and extra
health, the HUD calls and the companion's lifecycle. The adapter maps
block 1's first 0x18 bytes to `SubGame` and the rest to the exchange.

## 10. Considered and rejected

- The cost as a ROM table: rejected, it is arithmetic in code.
- The companion as its own unit: rejected (three small hooks, one TU).

## 11. Open questions

- **Q-5c1-21** (C-B7, C-B11; with Q-5c1-17): Honey B tests and sets
  progress flag **0** as "greeted" (the literal 0 in the C); Mumbo's
  missing paid flag also falls back to flag 0. Options: (a) keep flag 0
  as a named constant (`GREETED`), sharing it with Mumbo's fallback as
  the original does; (b) record it as a game bug and give Honey B a flag
  of her own. Recommendation (a), the behaviour and the save data stay;
  the plan assumes (a).
  **Answered (2026-12-12, P1-06):** (a): flag 0 kept; `GREETED` is the
  module's alias of the neutral `progress::FLAG_0`, whose doc lists every
  reader (Mumbo's `NO_PAID_FLAG`, Chris P. Bacon's round flag, Jolly).
- **Q-5c1-22** (C-B5, C-B9, against 4d L3's stand-in): `func_800A16BC`
  and `func_800A1658` are listed by 4d L3 as `UiWorld::reset_health_display`
  and an unnamed health-display request (F48: "asks for a change unless
  it is the shown one"); no owner plan of `subsystems::ui` names
  `func_800A1658` as a method. Options: (a) demand on 4b's UI owner:
  `request_health_display(transformation)` (D12); (b) reach it by its
  alias. Recommendation (a); the plan assumes (a).
  **Answered (2026-12-12, P2-26):** (a): `request_health_display(transformation)`
  goes into 4b's UI block as (P) (wave-4 change: part A's work item).

## 12. Checks

- C-B3 with 0, 1, many affordable upgrades; at E2; combs exactly the
  cost.
- C-B7 state 1 per branch (all bought, flag 0 set / clear, in cutscene);
  state 3 across the slide's end and the timer's, the last segment.
- C-B11 every dialog and answer; C-B8 0x95 with flag 0x4E9 set / clear
  and in a cutscene; 0x30 replies.
- C-B12 at n = 0, 1, E2, E2 + 1.
- The companion: 0x95 and 0x23 at, below and above its upgrade number.
