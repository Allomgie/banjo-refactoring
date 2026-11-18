# Plan: bt_game::actors::player::party, the roster (from core2/1ECE0B0.c (32 functions), overlays/pl/su.c, decomp dd255b2)

> **Progress note (group planner 4c-1, 2026-11-17).**
> **Answers applied (2026-11-18):** P1-21, P1-22, P1-23, P2-01, P2-39, P2-43, P2-47,
> P2-60, P2-61, P2-72, P2-74, P2-76, P2-78, P2-79, P2-81, P4-08, P4-09 (`wave4/APPLY_B.md`
> §1); the crate follows (`cargo check` clean). Open: none of the group's questions.
> Cut into five units: `party_roster` (this file; 36 functions, about 520 lines of C),
> `party_members` (57; `core2/1ED2190.c`, 890 lines), `duo` (25; `overlays/ba/duo.c`, 422 lines),
> `api_by_slot` (177; `core2/1ECE0B0.c`, about 1,500 lines), `api_main_player` (89;
> `core2/1E691A0.c`, 476 lines). Done: all five TUs read in full (every function of the
> mapping's lists); callers counted over the whole decomp (`workers/p4c/g1/out/callers.tsv`,
> `callers2.tsv`, `outside.tsv`); declarations in `workers/p4c/g1/src` compile (`cargo check`);
> all five plans written. Update the same day (the coordinator's follow-up): every planned item is
> declared with its `#[doc(alias)]` names. That covers 282 originals: all 384 less the 99 merged
> wrappers (their callees' owners carry the aliases) and the three dropped ones. The new
> modules are `decl::by_slot` (78) and `decl::main_player` (85 items for 89 originals). The
> `PlayerWorld` methods for the merges and for the main-player functions with outside callers
> are declared too; trait methods carry no alias (planner brief §5.3). Overlay entry points
> carry both the definition name and the underscore form (`baduo_entrypoint_7`,
> `_baduo_entrypoint_7`). Check script: `scripts/s53.py`. Next: nothing in scope; the open
> questions below wait for the author.
> The group's open questions are kept here (§11) and referenced from the other plans.

## 1. Summary

The roster of eight players and what runs over all of them: spawn and removal, the frame of
all players (they push each other apart, each one's update, the party's update, the removal of
the leaving ones), the two draw passes, the main player, and the four look-ups of `pl/su`. It
is `Players<W>` (4c T41) with its methods (level 3) and the world functions of `PartyWorld`
(level 4). The shape: `impl Players<W>` for everything that reads the roster only; free
functions `fn f<W: …>(world: &mut W, …)` for everything that calls another module.

## 2. Contract (C1…)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800F47C0` (4 in TU: 5184, 51A8, 51CC, 8850) | r slots, `active` | the callback per active player (I19 stub) | none | – | none | the four functions of the TU | callback names | – |
| C2 | `func_800F482C` (732C: 0x11, 0) | r/w slots | per chosen slot: `free_player`, `release_slot` (4b-3); slot := empty | none | – | none | 0 or 0x11 (literals) | – | `leaving` is left as it is |
| C3 | `func_800F4FC4` (weldar) | slots | `slot_of(0x11)`, `send_interrupt(0x1F)` if found, `ActorWorld::send_to_actor_id(0x15E, 0x2C, 0)` | none | – | none | none | – | – |
| C4 | `func_800F5008` (bt_game's draw) | r slots, `active`; w `drawn_last`, `drawn_last_count` | per active slot: `model_alpha`; opaque: `draw_player`; else collected | none | – | count is a `u8`, at most 8 | – | list cursor | – |
| C5 | `func_800F50D0` | r `drawn_last*` | if count: the pane's view position (GfxWorld, ViewWorld), the sort of group 5 (`_bainvisible_entrypoint_9`, writes `drawn_last`: O8), `draw_player` per entry | none | – | none | – | the 8-byte local the original passes to both callees | – |
| C6 | `func_800F5184`, `func_800F51A8`, `func_800F51CC` | via C1 | group 5's two model steps; `draw_overlays` | none | – | none | – | – | – |
| C7 | `func_800F5310` (sfx 2, api 1) | r slots | – | none | – | none | – | – | – |
| C8 | `func_800F53D0` (19 modules) | r slot | – | **read beside the array** for a slot outside -1..8; `NONE` (-1) reads the word before the roster, reproduced (P1-21): an empty slot, `None` | – | none | slots in use and `NONE` from `main_player()` (Q-4c1-3, P1-21) | the word before `D_80135490` | – |
| C9 | `func_800F53E4`, `func_800F6BE4` | r slot | – | none (range test) | – | none | any `int` | – | – |
| C10 | `func_800F54E4`, `func_800F5898`, `func_800F6B34`, `func_800F80D8`, `func_800F82C0` | `main`, `removing_all`, `leaving` | – | 82C0: beside the array outside 0..8 | 80D8 stores its argument | none | 80D8: slots in use and `NONE` | – | – |
| C11 | `func_800F6140`, `func_800F61E4`, `func_800F6204` | w slot, `leaving` | `func_800A907C`, `A9768`, `A93F8`, `A93E4` (4b-3 views), `new_player`, `set_controller` | none | controller as it comes (-1: none) | none | -1, 0 (8B94), a controller 0..3 | – | slot 0 when full (G) |
| C12 | `func_800F6224` (party, duo) | w new slot | `controller_of`, `func_800A907C`, `new_player`, `set_controller`, `player_position_of`, `place`, `Yaw::set_ideal`, `apply_ideal`, `func_800A92A8(2,2)` | none | – | none | `of` in use | – | slot 0 when full (G) |
| C13 | `func_800F6308` (no caller in the game, decomp dd255b2) | w slot | `func_800A8FDC`, `A907C`, `new_player`, `set_controller`, `place`, `A92A8(2,2)` | none | – | none | – | – | – |
| C14 | `func_800F65D0` | `D_8012762C` (4b), `main` | `current_level` | none | – | none | any `int` | – | – |
| C15 | `func_800F732C` | w `removing_all` | C2 (0x11), C2 (all) | none | – | none | – | – | – |
| C16 | `func_800F73C4` (map load) | everything of the roster | §6 F16 | none | count as it comes | none | 0..8 (Q-4c1-3) | – | – |
| C17 | `func_800F759C` | `updating`, slots, `leaving` | updating: `mark_leaving`; else `ActorWorld` 0xB5 message, `free_player`, `release_slot` | beside the array outside 0..8 | – | none | slots in use | – | – |
| C18 | `func_800F8128` | `main` | `set_main`, `show_slot_view` (4b-3) | none | – | none | slots in use | – | – |
| C19 | `func_800F84FC` | everything | §6 F19 | none | the previous pair stored as halfwords | none | – | – | – |
| C20 | `func_800F86C4` (duo) | `previous_*` | – | none | – | **low halfwords** (`as i16`) | any `int` | – | – |
| C21 | `func_800F8830`, `func_800F8850` | via C1 | `send_interrupt(0x99)` per active player | none | – | none | – | – | – |
| C22 | `_plsu_entrypoint_0` (3) | slots | `player_position_of` per slot in use | **undefined local** without a player | – | none | – | – | – |
| C23 | `_plsu_entrypoint_1`, `_2`, `_3` | slots, common state, collision | `CommonState::transformation`; `Player::is_stable`, `PlayerCollision::standing_on` | none | – | none | any id / marker | – | – |

Exceptions: C8 with `NONE` (P1-21, Q-4c-9's exception): no panic. The word before the roster
(0x8013548C) lies in the unnamed bss padding after `D_80135483`
(core2/core2bss2_80132560_80132EA0.s), and no instruction of `oracle_build/us` forms an address
in 0x80135484..0x8013548F (`workers/apply/B/word_before.py`: 0 sites, against 220 for the
roster), so the word is always 0: `Players::get(NONE)` returns `None`, as the original's read
returns an empty slot. A caller that then reads through that empty slot reads through address
0 (§E2: a crash on the console); what the port does there is not settled by P1-21 (open,
`W/APPLY_B.md` "Not applied"; until then `PlayersState::player`'s panic on an empty slot
stands). C8 for a slot outside -1..8, C10 (82C0), C17: read
or write beside the array → `PlayerSlot::index` panics (4c T1), DEVIATIONS row; C22: panic "nearest_player: no player in
the roster" with a DEVIATIONS row (glitch candidate: the three callers run in maps that have a
player, not shown for all frames). C11/C12: slot 0 when full is defined and wrong (category
G, Q-4c1-8). No O6, O7 or O9 exception in this unit.

## 3. State (T…)

All of `Players<W>` (4c T41) is game state; group 1 owns `slots`, `leaving`, `drawn_last`,
`drawn_last_count`, `updating`, `removing_all`, `main`, `previous_main`,
`previous_transformation`, `party`. The original's counters of `func_800F73C4` that clear
`drawn_last_count` and `updating` are those fields. `pl/su` has no state. Mechanism dropped:
`func_800F86D8` (each player's defragmentation, D-20; PORTING_GUIDE §6.6).

## 4. Types (T…)

- **T1 [fixed]** `PlayerSlot`, `Players<W>`, `PlayersState` as 4c §3–§4 (unchanged).
- **T2 [preferred]** `Removal { All, Transformation(TransformationId) }` for C2's argument [O4:
  one test `!= 0`; private, both callers pass literals].
- Catalogue: `Removal` (origin `func_800F482C`'s argument).

## 5. Functions (F…)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_800F47C0` | `for_each_active(world, visit: fn(&mut W, PlayerSlot))` (bound `PlayersState`) | ported | C1 | fixed |
| F2 | `func_800F482C` | `remove_players(world, Removal)` private | ported | C2 | preferred |
| F3 | `func_800F4FC4` | `PartyWorld::recall_clockwork_kazooie` → `recall_clockwork_kazooie(world)` | ported (new list) | C3 | fixed |
| F4 | `func_800F5008`, `func_800F50D0` | `draw_players(world, list)`, `draw_players_last(world, list)` | ported | C4, C5 | fixed |
| F5 | `func_800F5184`, `func_800F51A8`, `func_800F51CC` | `prepare_player_models`, `finish_player_models` (P), `draw_player_overlays` | ported | C6 | fixed |
| F6 | `func_800F5310` | `Players::count`; `PartyWorld::player_count` | ported | C7 | fixed |
| F7 | `func_800F53D0`; `func_800F53E4` + `func_800F6BE4` | `Players::get`; `Players::in_use` (duplicates merged, both aliases) | ported | C8, C9 | fixed |
| F8 | `func_800F54E4`, `func_800F5898`, `func_800F6B34`, `func_800F80D8`, `func_800F82C0` | `Players::main`, `slot_count`, `removing_all`, `set_main`, `mark_leaving` | ported | C10 | fixed |
| F9 | `func_800F6140` + `func_800F61E4` + `func_800F6204` | `spawn_player(world, controller)` (the second original: its callers pass -1; the third: the K&R form, its callers pass the controller explicitly, D) | ported, merged | C11 | fixed |
| F10 | `func_800F6224`; `func_800F6308` | `spawn_partner(world, of)`; `spawn_player_in(world, slot, controller, &position)` | ported | C12, C13 | fixed |
| F11 | `func_800F65D0` | `is_controlled(world, slot)` and `Players::is_controlled_in(slot, level)` | ported | C14 | fixed |
| F12 | `func_800F732C`, `func_800F759C`, `func_800F8128` | `remove_all_players`, `remove_player`, `set_main_player` | ported | C15, C17, C18 | fixed |
| F13 | `func_800F73C4` | `init_players(world, count)` with F16 | ported | C16 | fixed |
| F14 | `func_800F84FC` | `update_players(world)` with F19 | ported | C19 | fixed |
| F15 | `func_800F86C4` | `Players::set_previous(main, transformation)`; `PartyWorld::set_previous_main` | ported | C20 | fixed |
| F17 | `func_800F8830`, `func_800F8850` | private `interrupt_99(world, slot)` (F1's visitor); `interrupt_all_players(world)` | ported | C21 | fixed |
| F18 | `func_800F86D8` | – | dropped (D-20, §6.6) | – | fixed |
| F20 | `_plsu_entrypoint_0` | `Players::nearest_to(&point) -> (PlayerSlot, Vec3)`; `PartyWorld::nearest_player` | ported, O6: returned | C22 | fixed |
| F21 | `_plsu_entrypoint_1`, `_2`, `_3` | `Players::slot_of`, `both_apart`, `slot_standing_on`; `PartyWorld::slot_of_transformation`, `player_standing_on` | ported | C23 | fixed |

Signatures: `workers/p4c/g1/src/blocks.rs` (`impl Players<W>`) and `src/decl.rs`
(`mod party_roster`, `trait PartyWorld`). The 35 methods of 4c §5.2.1 stay, two renamed
(`party_byte_f9` → `member_died`, `set_party_byte_fd` → `set_entered_where_left`: Q-4c-7 left
the names to group 1); the additions of group 1 are listed in `decl.rs`.
- **Aliases:** every item of this table carries its `#[doc(alias)]` names, on the
  `impl Players<W>` method or on the `mod party_roster` function. The private `interrupt_99` is
  declared too. The `pl/su` entry points carry both `plsu_entrypoint_N` and `_plsu_entrypoint_N`.
- **No alias:** `func_800F86D8` is dropped, and `Players::present` is 4c's (outside this file).
- **`func_80090200`:** declared as `main_player::player_count`, which `PartyWorld::player_count`
  stands for.

## 6. The cut

- **Files:** `party.rs` (the module root: `Party`, re-exports), `party/roster.rs` (F1–F17,
  F20–F21: the slots), `party/draw.rs` (F4, F5: the passes over the roster in the frame's draw).
- **F16, `func_800F73C4` (42 lines)**, in this order: `reset_roster` (counters, slots,
  `leaving`, previous pair to -1, main := 0), `spawn_first_players(count)` (only outside a
  cutscene, a playing cutscene and a running swap), `respawn_parked_members`
  (`party_members` F8), the "at least one player" step (no slot in use: a new player
  without controller, made the transformation 4 through `become_transformation`; 4c's T2
  has no name for 4, Q-4c1-4), `choose_controlled_of_split_pair` (split up: Kazooie if controlled, else Banjo, else
  the clockwork Kazooie), then `enter_map` per slot in use.
- **F19, `func_800F84FC` (40 lines)**: `push_players_apart` (each pusher's extent through
  `Players`' lifecycle method, each pushable other through `push_out_of_cylinder`),
  `update_each_player` (`updating` 1, `update_player` per slot holding a player, `updating` 0),
  `update_party` (`party_members` F14), `report_main_change`, `remove_leaving_players`, then
  the previous pair stored. O7: every helper keeps the original's order of calls and stores.

## 7. Idioms

- C1, C4, C17, C19: slots 0 to 7 in ascending order, each slot read again when reached (a
  visitor or an update may add or remove players), as 4c §5.3 case 8.
- C22: the minimum over the slots in use in ascending order; ties keep the first (strict `<`).
- C4: the count of collected players is the index into `drawn_last` (at most 8).

## 8. Names (N…)

N1 roster = `Players`; slot = `PlayerSlot`; "in play" = the word `active`; "leaving" =
`D_801354B0`; "drawn last" = `D_801354B8`/`D_801354D8`; "updating" = `D_801354D9`;
"removing all" = `D_801354DA`; main = `D_801354DC`; previous main/transformation =
`D_801354E0`/`D_801354E2`. `func_800F47C0` for_each_active; `func_800F482C` remove_players;
the others as in §5.

## 9. For the specification and the adapter

- State words: `D_80135490` (8 pointers: the adapter builds players as objects; I17), `D_801354B0`
  (8 bytes), `D_801354B8`, `D_801354D8`..`D_801354E2`.
- Stubs in order as the "Calls" column; C1's callback is an I19 stub; C5's sort writes the
  array it is given (O8: the adapter writes back `drawn_last`).
- C22: specials for two players at the same distance; the empty roster is the panic case.
- C11: a full roster (eight players) returns 0; C16: `count` 0, 1, 8.
- C20: specials outside the `i16` range (65536 + 5, -1).
- C8 (P1-21): the slot -1 is a special of the specification; the adapter maps the word before
  `D_80135490` (empty in every case, as in the oracle).

## 10. Considered and rejected

- An iterator for `func_800F47C0`'s callers: the original calls through a pointer (I19); the
  four callers' specs need the callback's stub calls. F1 keeps the pointer.
- `Option<PlayerSlot>` for "full" in C11: the original returns slot 0 (G).
- Merging `func_800F5310` into `slot_count`: different results.
- A panic for `NONE` from `main_player()` in the by-slot functions that do not test the range
  (the planner's Q-4c1-3): overturned by P1-21 (Q-4c-9's exception; the -1 slot is specified
  and the word before the roster is read as the original does).

## 11. Open questions (the group's; Q-4c1-…)

- **Q-4c1-1 (against 4c §5.4.2, R-facade).** 25 functions of 4c's facade list are not pure
  wrappers: `func_800F4B4C`, `4BE4`, `5268`, `543C`, `549C`, `5754`, `57C0`, `5950`,
  `5A58`, `5FA8`, `5FE0`, `6018`, `6438`, `6604` (compares the cough's state with 2), `66F0`,
  `690C`, `6AA4`, `70BC`, `70EC`, `711C`, `7150`, `7364` (tests the slot), `7E9C`, `80E4`,
  `8358`. Planned as `api`'s own items (`api_by_slot.md`). Recommended: accept.
  **Answered (2026-11-18, P2-60):** accepted: the 25 functions are 4c-1's own items (`api_by_slot.md`), not facades.
- **Q-4c1-2 (category G).** `func_800F5268` tests the address of `_bafpctrl_entrypoint_5`,
  never 0: the "1" result cannot happen. Options: (a) reproduce (the port returns 2 in mode 3,
  a DEVIATIONS G row naming the constant test); (b) test something. Recommended (a).
  **Answered (2026-11-18, P1-23):** (a), reproduced: mode 3 returns 2, with a DEVIATIONS G row naming the constant test (`api_by_slot.md` C6).
- **Q-4c1-3 (O5, Q-4c-9 applied).** By-slot functions: the domain is the slots in use
  (callers pass `main_player()`, a loop over in-use slots, or a player's own `slot`; no ROM
  table or script gives a slot; the pointer users are `chbanjoctrl` and the table of
  `core2/1EAEB40.c`, both with the main player). `NONE` arrives unchecked from `main_player()`
  before the first player: the range-testing functions (`in_use`, `slot_in_use`,
  `is_controlled`) keep the original; the others read beside the array and panic (DEVIATIONS,
  glitch candidate). Recommended: accept.
  **Answered (2026-11-18, P1-21):** against the planner: where `NONE` arrives unchecked from `main_player()` nothing panics; the specification includes the slot -1 and the port reads the word before the roster as the oracle does (C8; always an empty slot).
- **Q-4c1-4 (names, provisional (P)).** `PartyMode::SWAPPING` (mode 3; 4c-3's
  `FormProfile` asks), `Duo::{meeting_requested, apart}`, `ParkedMember::{pushes_others,
  pushable}` (group 2 names the common state's bytes), `prepare_player_models`,
  `finish_player_models` (group 5's callees), the composites named after a class, trait,
  flag or drone mode number (`in_class_a`, `has_flag_17`, `drone_mode_is_9`, …: they wait for
  4c-3's and 4d's names of the classes and modes), and the by-slot merges with an unnamed
  callee (`api_by_slot.md` §8). Recommended: accept as provisional.
  **Answered (2026-11-18, P2-78):** accepted as provisional (P).
- **Q-4c1-5 (against 4b-3 `views.md`).** 4b-3 calls `PlayerWorld::main_camera`; 4c fixed
  `main_player_camera` (`func_8008FFE8`). Planned as 4c; 4b-3 renames.
  **Answered (2026-11-18, P2-43):** 4c's `main_player_camera` holds; 4b-3 renames its call.
- **Q-4c1-6 (against 4c §5.2.1).** `PlayerWorld` grows: the main-player functions of
  `1E691A0` and the pure by-slot merges whose callee is a block method, where a caller sits
  outside the player (4a, 4b, 4d, wave 5: `out/outside.tsv`, 160 functions without a method
  in 4c). Options: (a) one method each (planned; provided methods where the body only adds the
  main slot); (b) callers ask `main_player()` and call the by-slot method (one more call in
  their stub logs, unlike the original): rejected. Recommended (a).
  **Answered (2026-11-18, P2-61):** accepted, (a): one `PlayerWorld` method each.
- **Q-4c1-7 (undefined locals and NULL reads, author's rule).** Panics with unique messages
  and DEVIATIONS rows: `_plsu_entrypoint_0` without a player; `func_800F89E4` for another id;
  `func_800F92CC`, `func_800F9354` for a main player that is not Banjo or Kazooie (the swap
  states 2 to 6, glitch candidate); `func_800F8A5C`, `8A80`, `8B0C`, `8B38`, `9070`, `8D50`
  without a record. Recommended: accept.
  **Answered (2026-11-18, P1-22):** (a), (c), (d) panic with unique messages and DEVIATIONS rows marked as glitch candidates; (b) (`func_800F89E4` for another id) does not panic: the chosen member's left place, with a DEVIATIONS row and a log line (`party_members.md` C4).
- **Q-4c1-8 (category G).** `func_800F6140`, `func_800F6224` return slot 0 when the roster is
  full (4c fixed it). A DEVIATIONS G row. Recommended: accept.
  **Answered (2026-11-18, P1-23):** reproduced: slot 0 when the roster is full, with a DEVIATIONS G row (C11, C12).
- **Q-4c1-9 (category D, PORTING_GUIDE §6.5).** Wrappers declared `void` that hand the
  callee's result through, and K&R wrappers whose further arguments travel in registers: the
  merged items take the arguments explicitly and return the result. Recommended: accept.
  **Answered (2026-11-18, P2-01):** the porter reads each [D] site in `oracle_build/us`: a register that passes through becomes an explicit parameter with the caller's value, a missing return returns the callee's result.
- **Q-4c1-10 (pointer users).** `func_80090038` sits in the table `D_8011B680` of
  `core2/1EAEB40.c` (4b's); `func_800F6968`, `func_800F69E8` are stored as conditions by
  `ch/banjoctrl` (wave 5). Both are free functions `fn(&mut W, …)` usable as the holders'
  hooks; the holders' planners wrap them. Recommended: accept.
  **Answered (2026-11-18, P2-79):** accepted: they stay `fn` items, and the adapter maps their addresses.

Demands on the other groups of this round: `api_by_slot.md` §11.

## 12. Checks

- [x] C of every function read in full; each of the 36 appears once in §5.
- [x] Stop points and wraps filled; the threshold-free unit has its specials in §9.
- [x] O14: none (no table pointer). O1/O2/O4/O5 cited at T2 and C-rows.
- [x] Declarations compile (`workers/p4c/g1`, `cargo check`).
- [ ] Not checked: the 8-byte local of C5 (the porter takes its type from the C); the
  callees' final names in the 4b-3 and 4c-2/4c-5 plans (written at the same time).
