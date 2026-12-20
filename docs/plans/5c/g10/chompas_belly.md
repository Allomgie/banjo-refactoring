# Plan: `subsystems::minigame::chompas_belly` with `::multiplayer` and `::ulcer` (from `ch/monsterinterior.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `multiplayer_active` → `in_multiplayer`.

> **Erratum (2026-12-19, wave-6 answers):** Presentation +0x78 bits 23..20 are the live accessor `PresentationFlags::kind_index` / `set_kind_index` (PS-1); read `kind_presentation_field` as that accessor (Q-61-10, Q-62-6). Lifecycle bit 24 means "may be possessed"; its only reader is Bottles' revenge (Q-63-4). 6-3's porter renames `lifecycle_bit_24` / `set_lifecycle_bit_24` to `possessable` / `set_possessable` at every call site; until then the live name is used.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Answers applied (2026-12-12):** Q-5c10-1 to Q-5c10-13 (P1-05,
> P1-17, P1-20, P1-01, P4-01, P2-22, P4-04, P1-04, P1-06 (against the
> planner in the name only, `chris_p_bacon.md` §10), P1-07), with
> P1-02, P1-03 and P1-24's renames in the rows; open: none.

> **Progress note (group planner 5c-10, updated 2026-12-12).**
> - Cut into 6 units (§0.1): `chompas_belly` (this), `twinkly_packing`,
>   `chris_p_bacon`, `mini_sub_challenge`, `pot_o_gold`, `trash_can`.
>   All six written; the group report is the last section of this file.
>   **Done.**
> - TUs read in full: all seven (`monsterinterior`, `fishshootgame`,
>   `minisubgame`, `potogoldbits`, `potogoldgame`, `trashcangame`,
>   `factory/twinklies`), every function; for the comparisons also
>   `balloonburst` (F-H2) and `jollyroger` (5c-5's shot helpers).
> - Scratch crate `workers/p5/g5c10`: stand-ins (copied from 5c-9's),
>   `group`, `shell_demand` and the six units declared; `cargo check`
>   result in §12 of each unit and in the group report.

## 0. The group (5c-10, score games on the sub game)

172 functions in seven TUs, about 6,473 lines: the score games whose
controller runs a timed round, mostly over 5c-6's sub game. This section
holds what all units share; each unit's plan refers to it.

### 0.1 The cut

| Unit (plan) | Modules (mapping targets) | TU | Functions | Lines (C) |
|---|---|---|---|---|
| `chompas_belly.md` (this) | `chompas_belly` (15), `chompas_belly::multiplayer` (6), `chompas_belly::ulcer` (10) | `ch/monsterinterior.c` | 31 | 986 |
| `twinkly_packing.md` | `twinkly_packing` (36: two controllers, box, three twinklies) | `ch/factory/twinklies.c` | 36 | 1,193 |
| `chris_p_bacon.md` | `chris_p_bacon` (25: host, fish, helper) | `ch/fishshootgame.c` | 25 | 873 |
| `mini_sub_challenge.md` | `mini_sub_challenge` (13: host, mine) | `ch/minisubgame.c` | 13 | 680 |
| `pot_o_gold.md` | `pot_o_gold` (25), `pot_o_gold::entrance` (10) | `ch/potogoldgame.c`, `ch/potogoldbits.c` | 35 | 1,419 |
| `trash_can.md` | `trash_can` (32: host, multiplayer host, garbage, lid, door) | `ch/trashcangame.c` | 32 | 1,322 |

Sum: 172. One unit per minigame: the mapping's targets follow the TUs,
except that the Pot o' Gold's two TUs (the game and its entrance pieces)
form one unit, because the entrance's lid answers the game's timer (its
`TimerExpiry` beside the game's, APPLY_DECISIONS #15) and the plan of one
can name the other's ids. All modules are
`bt_game_content::subsystems::minigame::<module>` (D-14). ARCHITECTURE
§4.12 (the minigame shell) and §4.14 (several kinds per TU) are the
pattern; 5-0 N-14 names Chompa's belly and Twinkly packing as users of
the round's result (T20) and of two small shared functions (§0.5).

### 0.2 Conventions (as 5c-9 §0.2, `5c-9/balloon_burst.md`)

The group takes 5c-9's §0.2 as written: kinds by K2 (`<kind>_entry()`,
`<kind>_info()`, alias the overlay's getter; the standard hooks by 5-0
§3.3's names; an empty hook of the overlay is a `Some` of an empty
function of the module), hooks by K3/K5 (read into locals, call, write
back; a store before a stop point stays before it; `SubGame` and
`Scoreboard` copied out of the block and back), the state number as
`AnimationIndex` constants (`states::…`, Q-5-9 (a)), blocks by K1
(R-local, R-block), ROM tables as `<Module>Data` in `Content::minigames`
(K6), integers in floats by T26 (`word_of`, `float_of_word`), literals in
`names::…`, every random draw named in order. The shell is 5c-6's
(`MinigameWorld`, `SubGame`, `Scoreboard`, `finish_round`,
`ResultDialog` of Q-5c9-1).

Two additions of this group:

- **Timers.** The owner's names (4b g2 `timers.md` F11 to F21):
  `start_timer`, `enable_timer` (`func_800CE88C`; 5c-9's rows use the
  same name since P4-01; **Q-5c10-6**),
  `set_timer_expiry`, `timer_display` (`func_800CEA84`), `timer_running`,
  `timer_expired`.
- **Written approach records** (as 5c-5, `cheato.md` T1): a talk
  record (`ApproachDialog`, 4a g3) that the code writes before use is
  state of `Content::minigames.<module>`, its initial value from the ROM
  (Chris P. Bacon's options, the trash can's repeat dialog).

### 0.3 Flag views and fields the group touches (R-bit, L1)

| Where | Bits | View | Owner | Units |
|---|---|---|---|---|
| lifecycle +0x64 | 29 | the kit's "player-driven" bit (`kit::joy`, 4a §4.2) | 4a g3 | ulcer, twinkly (steered by a player in the cut two-player mode) |
| | 24 | `lifecycle_bit_24()` / `set_…` (4a's neutral accessor; set by the constructor; P1-17, W-3) | 4a (**Q-5c10-3**) | ulcer, twinkly (cleared at the demonstration's spawn and at the end of the run) |
| | 20 | `kind_latch()` (5-0) | 5-0 | ulcer ("multiplayer": shared draw), Pot o' Gold controller ("an egg supply is out"), garbage ("jumps out") |
| | 19 | `kind_latch_2()` (4a's neutral accessor, P1-17) | 4a | ulcer ("demonstration", then "the sink sound played"), twinkly ("the sink sound played") |
| marker +0x28 | 13 | `marker_bit_13()` / `set_…` (4a's neutral accessor, P1-17, W-3) | 4a (**Q-5c10-3**) | twinkly ("demonstration twinkly": no fade at the end of the round) |
| | 9 | `set_collidable(bool)` | 4a g3 | ulcer, mine, fish |
| marker +0x18 | 0 | `has_actor` | 4a C4 | the egg that hit (`QUIET`) |
| ids +0x6C | 8..0 | `kind_value()` | 5-0 | Chompa's timer slot (copied into the ulcers); the mine's points less one |
| territory +0x70 | 31..25 | `territory_group()` (stored plus one) | 4a g3 | random points (Chompa, trash can, twinkly) |
| | 24 | `alternates` (F) | F | ulcer (:= not multiplayer) |
| | 15..10 | the state number | 5-0 | every kind |
| | 0 | `positional_sounds` | 4a g1 | ulcer, twinkly |
| behaviour +0x74 | 30 | `kind_behaviour_bit()` (4a's accessor, P1-17; Pot o' Gold's lid "the start sound played"; 5c-10's `behaviour_bit_30` is this accessor, Q-5c10-8) | 4a | the lid |
| | 20 | `behaviour_bit_20()` (4a's neutral accessor, P1-17; Q-5c9-3) | 4a | twinkly (cleared when it sinks) |
| | 15..7 | `placement_value()` | 4a g2 | the lid's close delay (Pot o' Gold), the trash can's camera phase (its private view `camera_phase`, **Q-5c10-4**, P1-20) |
| presentation +0x78 | 23..20 | `kind_presentation_field()` (D3 placeholder) | 5-0 | the trash can's chosen demonstration spot |
| actor +0x3C | – | `partner` (Q-5-5) | 5-0 | every controller and its targets |
| actor +0x50, +0x54 | – | `target_pitch`, `target_yaw` | 5-0 | as each unit says (T26 where an integer or a handle) |
| actor +0x58 | – | `timer` (T25) | 5-0 | every kind |
| actor +0x5F | – | the loop sound's source (as 5c-9) | 4a g1 | Chris P. Bacon |

### 0.4 Messages the group reads or sends (P1-03's table, P1-01's rule)

5c-9 §0.4's table holds (the owners' names: `SHOT_END`, `POD_NODE_REACHED`,
`PRE_DRAW`, `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED`, `DIALOG_ENDED`,
`DIALOG_STEP`, `DIALOG_CHOICE`, `PLAYER_NOTICE`, `AFTER_LOOP`,
`TOUCHED`, `SHOT`, `MAP_LOADED`, `DIALOG_CAMERA`, `DIALOG_SHOT`,
`FIRST_PERSON_RAISED`, `ACTIVATED`, `PLAYER_DIED`, `QUIET`). This group
adds:

| Id | Name | Owner | Notes |
|---|---|---|---|
| 0x07, 0x08 | mod: `pot_o_gold::entrance::messages::OPEN`, `CLOSE` (P) (P1-01; 5a-1's door constants are another sender's) | this group | the lid; the trash can sends them to its door (0x533) too; **Q-5c10-5** |
| 0x59 | `AFTER_LOOP_ALTERNATE` (4a g2, W4; P1-03): Chompa's own `defer_alternate_message` (`func_80108BD4`, 4a g2 F19) sends it, the argument a dialog id | 4a g2 | **Q-5c10-5** with Q-5c9-2 |
| 0x91 | `PLAYER_ON` (4a) | 4a | the lid |
| 0x99 | the animation-table reply (`ReplyRef::AnimationTable`, Q-5c6-10) | F3 | ulcer |

`AFTER_LOOP`'s argument is each kind's own (a size, a colour, a spot, a
mine record); `TOUCHED` is sent by the mine to itself and by the host to
every mine (`send_to_all(MINE, TOUCHED)`) to explode it.

### 0.5 Shared helpers of the shell (5-0 N-14; Q-5c10-1)

| Original(s) | Finding | Form |
|---|---|---|
| `8080060C_chmonsterinterior` / 5c-9's F-H2 (`808008F0_chballoonburst`, `80800620_chhoopswoop`) | the same statements; the sub game at +0x10 | **merged into F-H2** (a third alias; Q-5c9-1) |
| `808011BC_chmonsterinterior` / 5c-9's F-H3 users | the same up to the winner search (card `CHARACTER_POINTS`) | over **F-H3** `rank_multiplayer_round` |
| `80800C38_chmonsterinterior`, `80800B80_chfactorytwinklies` | 5c-6's `finish_round` (C18 names both) after the score is read | `round_result` per kind over `finish_round` |
| `80801C1C_chmonsterinterior` / `80802020_chfactorytwinklies` (rise out of the tube) | the same statements and literals | **F-H4** `rise_from_tube`, one function, both aliases |
| `80801C78_chmonsterinterior` / `8080207C_chfactorytwinklies` (sink back) | the same | **F-H5** `sink_into_tube`, one function, both aliases |
| twinkly's `8080064C`, `808011B0`; the trash can's results | differ in calls (the health display, the music, no scoreboard) | copies that differ: per kind |

F-H4 and F-H5 are N-14's "two small ones" (5-0 §6); by N-14 they are
helpers of the shell: 5c-6 adds them beside 5c-9's F-H1..F-H3 (P1-05:
`5c-6/minigame.md` F-M34, F-M35); the scratch crate's `shell_demand.rs`
re-exports 5c-6's declarations:

```rust
// subsystems::minigame (5c-6 F-M34, F-M35; Q-5c10-1, P1-05)
#[doc(alias = "func_80801C1C_chmonsterinterior")] #[doc(alias = "func_80802020_chfactorytwinklies")]
pub fn rise_from_tube<W: ShellHelperWorld>(world: &mut W, actor: ActorIndex) -> bool;
#[doc(alias = "func_80801C78_chmonsterinterior")] #[doc(alias = "func_8080207C_chfactorytwinklies")]
pub fn sink_into_tube<W: ShellHelperWorld>(world: &mut W, actor: ActorIndex) -> bool;
```

| Id | Contract |
|---|---|
| F-H4 | `step_timer` on the actor's local word 4 (counting down from 0.6); y := `remap(word 4, 0, 0.6, 0, −250)` (order as the original); answers the step's "done". |
| F-H5 | the same with the remap's ends swapped (`−250` to `0`). |

Both write the actor's position y and its local word 4; no stop point,
no draw. The local word 4 is the kinds' `tube_time` (T5 here, twinkly's
T7).

### 0.6 Demand of the group (R-up)

| Item | Original | Owner | Planned as | Units |
|---|---|---|---|---|
| D1 | F-H2 (third alias), F-H4, F-H5 | 5c-6 | §0.5; 5c-6 adds them (P1-05) | Chompa, twinkly |
| D2 | `_capod_entrypoint_19` | 4d L1 | `main_pod_look_at(point)` (5c-9's D2, Q-5c9-4; P2-32, wave-4 change: work item W-16) | Chris P. Bacon, mini-sub |
| D3 | `_capod_entrypoint_2`, `_3`, `_6`, `_7`, `_8`, `_13`, `_gcdialogcamera_entrypoint_0`, `_3`, `_4`, `_6`, `_8` | 4d L1, L3 | the saucer's names (5c-9 C7 to C9): `enter_pod`, `leave_pod`, `main_start_node_camera`, `main_set_dialog_shot`, `main_set_pod_camera_kind`, `focus_on_marker`, `place_at_player`; `_capod_entrypoint_13` `enter_pod_with_node_camera` (the 4d stand-in's doc) | Pot o' Gold, trash can, Chris P. Bacon |
| D4 | lifecycle bit 24, marker +0x28 bit 13 | 4a's flag table (P1-17) | neutral `lifecycle_bit_24()` / `set_…`, `marker_bit_13()` / `set_…` (**Q-5c10-3**; wave-4 change: work item W-3) | ulcer, twinkly |
| D5 | `_subaddiemulti_entrypoint_0`, `_4`, `_6` | 4a g3 (`m0`, `m4`, `m6`) | `lock_players`, `fix_cameras`, `keep_players_within` (4a g3 F41, F45, F47) | trash can, twinkly |
| D6 | `_subaddiefind_entrypoint_5`, `_9`; `_subaddierouteDll_entrypoint_4` to `_7`; `_subaddiejoy_entrypoint_9` | 4a g3 | 4a g3's names where its plans give one (`is_turn_frame`, `turn_after_step`, `turn_randomly_unless_blocked`, `steer`); `count_of_id` (5c-9), `count_near(id, point, radius)` and `joy_steer` neutral (5c-9's G3 list) | Chompa, twinkly, trash can |
| D7 | `_sumultiscore_entrypoint_7` | 5c-6 | `Scoreboard::add_score` (5c-6) | Chompa |
| D8 | `func_8010DD20`, `func_8010DC50`, `func_8010DCB4` (the shared draw slots) | 4a g1 (C39 to C41) | `apply_shared`, `acquire_shared`, `release_shared` (5c-9's names) | ulcer |

The other callees are named in their owners' plans (5c-9 §0.6's list
holds): the scratch crate's `group::GroupStandins` stands for the ones
the copied stand-ins lack (not demand).

### 0.7 The group's questions

Q-5c10-1 to Q-5c10-7 are in §11 of this plan; the units continue the
numbers: Q-5c10-8, Q-5c10-9 (`pot_o_gold.md`), Q-5c10-10
(`trash_can.md`), Q-5c10-11 (`chris_p_bacon.md`, progress flag 0), Q-5c10-12
(`mini_sub_challenge.md`), Q-5c10-13 (`twinkly_packing.md`).

## 1. Summary

Chompa's belly (single player and multiplayer): the **single-player
controller** explains the game, puts the player into the first-person
view, runs a 60-second round in which ulcers of three sizes rise out of
tubes and are shot with eggs, then says the result (`finish_round`);
the **multiplayer controller** runs the same round with a scoreboard and
names the winner (F-H3); the **ulcer** (three kinds, one per size)
rises, wanders on its route (or is steered by a player), scores when
shot and sinks. 31 functions; two are shell helpers (§0.5).

## 2. Contract (ids C)

Data block 0 of both controllers is `ChompasBellyGame` (T2). The
controller's `kind_value` is the round's timer slot (0 single player, 5
multiplayer), copied into each ulcer; `timer` the spawn period. The
ulcer's `partner` is the controller's marker; `kind_latch` "multiplayer";
`kind_latch_2` "spawned while the sub game is open (demonstration)",
later also "the sink sound played"; `alternates` := not multiplayer; its
local word 5 its size; data block 0 the kit's steering record (T6). No
row has a stop point, a wrap or a draw unless it says so.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chmonsterinterior_entrypoint_0` to `_4` | – | – | descriptors: single player (update C3, `follow_path`, standard draw, on-remove C5, first update C2, spawn hook, message C4); multiplayer (C14, `follow_path`, the draw C15, C5, first C13, message C16); three ulcers 0x452..0x454 (update C21, `follow_path`, `draw_with_message_setup`, handlers getter, empty on-remove C24, first C20, message C25) | – | the registry's rows | – |
| C2 | `8080003C` (first update) | block, `kind_value` | no main player present → `mark_for_deletion`, return; score := 0; `sub_game_start(game, NONE)`; `sub_game_hide_timer(0)`; `kind_value` := 0 | – | main player or not | – | – |
| C3 | `808000BC` (update) | state, block, `timer` | **3**: `show_counter(0xF7, score, 0)`; `timer_expired(kind_value)` → result := C11, `set_control_lock_at(main, 2, None)`, `send_interrupt_with_value(main, 0x5F, 0.0)`, state 4, return; else `count_down_repeating(timer, next_float_in(0.5, 1.0))` → roll `next_unit`: < 0.166666 → size 0, < 0.5 → 1, else 2; `defer_message(actor, size)`. **4**: `sub_game_players_ready` → `frame_players(5, 1, 0)`, `say(result.dialog, result.options, None, 0xB3)`, state 5. **7**: `collected_state(jiggy)` → `set_control_lock_at(main, 2, None)`, result := (0xCEB, 0x46), state 4. Others nothing | **random**: per frame in state 3 one draw for the period, one roll when it fires | states; roll bands 0.166666, 0.5 | – | – |
| C4 | `808002D4` (message hook) | block, state | `DIALOG_ENDED` → C7(high, low); `DIALOG_CHOICE` → C8, its result; `AFTER_LOOP` → C10(argument); `SHOT_END` argument 6 → `sub_game_close`, `send_interrupt(main, 0x62)`, `set_control_lock(main, 0)`, state 7, reply 4; other arguments reply 3; `MAP_LOADED` in state 1 only: an ending cutscene runs → `mark_for_deletion`; else `replace_progress_flag(0x370, 1)` was clear → `enter_first_person(main)`, `sub_game_run_shot(game, 0, 0x20, None)`, `spawn_intro_text(1)`; else `drone_clear(main)`, `send_interrupt(main, 0x8F)`, `send_interrupt(main, 0x63)`, `send_interrupt_with_word(main, 0x61, 0)`, `frame_players(5, 1, 0)`, `say(0xCEC, 0x46)`, `set_control_lock(main, 2)`; then state 2. `FIRST_PERSON_RAISED` → `say(replay ? 0x181A : 0x17F2, 0x46)`, `set_control_lock(main, 2)`. `DIALOG_SHOT` → `sub_game_show_intro`, its result. `AFTER_LOOP_ALTERNATE`: 0xCEC → C9, `sub_game_close`; 0xCEB → `sub_game_close`. Handled 1, others 0 | the halves `i16`; `DIALOG_SHOT`'s high half unsigned | each message; argument 6 or not; state 1 or not | – | – |
| C5 | `8080060C` (on remove, both controllers) | block | F-H2 with the block's `sub_game` (thin hook `on_remove`) | – | – | – | – |
| C7 | `8080078C` (dialog ended) | state, block | 0x17F2, 0x181A: answer > 0 → `sub_game_run_shot(game, 3, 0x20, None)`, `say(0x17F3, 0x44)`, `defer_message(actor, 0)`; else `say(0xCEC, 7)`; then `unlock_replay_entry(0x6B)`. 0x17F3: `frame_players(5, 1, 0)`, `say(0xCEC, 7)`. 0xCEB: `set_control_lock(main, 0)`, state 6; replay → answer > 0 `restart_replay_entry` else `leave_replay_entry`; else answer > 0 → `go_to(0x123, 1)`, else `defer_alternate_message(actor, 0xCEB)`. 0xCEC: `defer_alternate_message(actor, 0xCEC)`. 0x17FA: `sub_game_run_shot(game, 6, 0x20, None)`, `spawn_collectible(jiggy, 1, …)`. 0x17F7, 0x1807, 0x1808, 0x1809: `say(0xCEB, 0x46)`. Others nothing | every `say` with no position and voice 0xB3; `defer_alternate_message` is `func_80108BD4` | the dialogs listed; answers ≤ 0, > 0; replay or not | – | – |
| C8 | `808009C0` (dialog number) | score | 0x17F7 → score; 0x17F3 → 75; 0x1808, 0x181A → `record(0x85)` widened sign-extended; others 0 | – | – | – | – |
| C9 | `8080068C` (start the round) | state, `timer` | `release_players`; state 3; per player (count read per pass): single player `send_interrupt(i, 0x73)` then `send_interrupt_with_value(i, 0x5F, −1.0)`, multiplayer only the latter; `start_timer(kind_value, 60.0, 60)`; `enable_timer(kind_value, true)`; `timer` := 0.01; `set_music(0xC)` | the `i16` time local of the C is a literal | – | – | – |
| C10 | `80800A44` (spawn an ulcer; 46 lines) | the controller, the new ulcer | sizes 0..2 only (others nothing): `multiplayer_active`; point: the game open → the controller's position, else `random_point_in_group(territory_group − 1)` (**random**, 4b); y := the controller's y; `floor_height_between(point, 200, −200)` → y; **random** yaw `random_int_in(0, 359)`; `spawn_at_point(0x452 + size, point, yaw)`; on the ulcer: `partner` := the controller's marker, `kind_latch` := multiplayer, size, `kind_value` := the controller's, `kind_latch_2` := game open, `alternates` := not multiplayer; C12(ulcer, size) | **stop point**: the spawn converts the point (4a g2 C4); the stores after it stay after it (O9) | sizes −1, 0..2, 3; game open or not | – | – |
| C11 | `80800C38` (round result) | score | `finish_round(&ROUND, score)` (jiggy `(0x2E, 1)`, record 0x85, target 75); the line's dialog: `Jiggy` 0x17FA, `Record` 0x17F7, `EqualsRecord` 0x1809, `BelowRecord` 0x1808, `TargetMissed` 0x1807, `Replay` 0xCEB; options `line.dialog_options()` | the options through a pointer in the C: returned (O6) | each line | – | – |
| C12 | `80800BC8` (the ulcer's model) | the ulcer | `set_model(model of size)` from the multiplayer or the single-player row (`kind_latch` read) | – | sizes 0..2 | the table index | – |
| C13 | `80800DA4` (multiplayer first update) | block | `place_players_at_props(10)`; `kind_value` := 5; `scoreboard_set_up(board)`; `scoreboard_add_card(board, CHARACTER_POINTS, 0, 1)` | – | – | – | – |
| C14 | `80800E0C` (multiplayer update) | block, state, `timer` | `scoreboard_update(board)`; **1**: no screen effect and flag 0x6AD clear → `say(0xCEC, 7)`, state 2; **3**: `timer_expired(kind_value)` → C19; else `count_of_id(0x453) + count_of_id(0x452) + count_of_id(0x454)` (that order) < 5 → `count_down_repeating(timer, next_float_in(0.5, 1.0) / player_count)` → roll: < 0.25 → 0, < 0.6 → 1, else 2, `defer_message(actor, size)`; **4**: players ready → `frame_players(5, 1, 0)`, `say(result.dialog, result.options)`, state 5 | **random** as C3; the division as `f32` | counts 4, 5; states | – | – |
| C15 | `8080101C` (multiplayer draw) | block | `scoreboard_draw(board, list, 1)` | – | – | – | – |
| C16 | `80801050` (multiplayer message hook) | – | `DIALOG_ENDED` → C17; `DIALOG_CHOICE` → C18, its result; `AFTER_LOOP` → C10(argument); `ACTIVATED` → `lock_players_with(0, 0)`, `set_mesh_effects_enabled_except(0, 0, 0)`, then `(1, 0, 0)`. Handled 1, others 0 | – | each message | – | – |
| C17 | `80801114` (multiplayer dialog ended) | state | 0xCEC → C9; 0x17F8, 0x17F9 → `release_players`, state 6, `leave_replay_entry`; others nothing | – | – | – | – |
| C18 | `80801180` | winner | 0x17F8 → winner + 1; others 0 | – | – | – | – |
| C19 | `808011BC` (multiplayer results) | block, state | F-H3(board, `CHARACTER_POINTS`) → `Some(k)`: winner := k, dialog 0x17F8; `None`: 0x17F9; `lock_players_with(0, 0)`; state 4; result := (dialog, 6) | as F-H3 | as F-H3 | – | – |
| C20 | `808013D0` (ulcer's first update) | the ulcer, its blocks | `set_collision_scale(0.3)`; steer block word := 0; y −= 250; `tube_time` := 0.6; cruise speed := C26(size) (writes the top speed into the steering block); `timer` := C27(size); `set_scale(next_float_in(0.6, 0.8))`; `kit_init(actor)` (`_subaddieDll_entrypoint_1`); `SteerResult::reset` (route entry 3); `acquire_route`; demonstration (`kind_latch_2`) → lifecycle bit 24 := 0, `timer` := 5.5; `play_pooled_sound(4, positional_sounds, position, appear sound)` | **random**: C26's draw, C27's draw, the scale (in that order) | sizes 0..2; demonstration or not | – | – |
| C21 | `808014E8` (ulcer's update; 62 lines) | state, the blocks, `timer`, `target_yaw` | not state 4, `timer_expired(kind_value)` and not a demonstration → `set_collidable(false)`, state 4, `start_fade_out_and_delete`. **1**: F-H4 → state 2. **2**: `step_motion(position, 1.0)` (`func_8010C93C`); player-driven (bit 29) → `joy_steer(actor, &target_yaw, 3)` → factor, speed := top × 1.4, `turn_yaw(0.2, 8, 600)`, `move_forward(0x200025, factor)` (`func_8010C3A8`); else `is_turn_frame` → `steer(…, yaw, target_yaw, 400, 0x4802)`, block word := the result's block; `turn_randomly_unless_blocked(block word, 0x3F, 0.4, 20, 40)`; `turn_after_step(block word, 0.2, 4, 200)`; speed := `approach(speed, cruise, dt × 800)`; not a demonstration → `play_step_sounds(0x325)` (`func_8010B990`); then `step_timer(timer)` → state 3, `tube_time` := 0.6, lifecycle bit 24 := 0. **3**: not `kind_latch_2` and `remap(tube_time, 0, 0.6, 1, 0)` > 0.3 → `play_pooled_sound(5, …, sink sound)`, `kind_latch_2` := true; F-H5 → `mark_for_deletion`. 4, others nothing | `target_yaw` passed by reference (O8: the joystick writes it) | states; the band at 0.3; bit 29 set or not | the steering block | – |
| C24 | `808017E8` | – | nothing (the ulcer's on-remove slot) | – | – | – | – |
| C25 | `808017F0` (ulcer's message hook) | – | `SHOT` → C28(argument's marker); `ANIMATION_TABLE` → reply `kind_latch` ? none : the TU's animation table (F3, Q-5c6-10); `PRE_DRAW`: latch → `apply_shared(actor, actor_id − 0x44B, argument)`, else `standard_pre_draw`; `RESOURCES_ACQUIRED` / `RELEASED`: latch → `acquire_shared(actor_id − 0x44B)` / `release_shared(…)`. Handled 1, others 0 | the shared slot is the actor id less 0x44B (7..9) | each message; latch or not | the reply reference | – |
| C26 | `80801ADC` (speeds by size) | – | size 0, 1, 2: top speed (a code literal), then **random** `next_float_in` of the size's band; others −1.0 and no top speed | the C writes the top speed through a pointer before the draw: returned (O6; no stop point between) | sizes 0..2, others | – | – |
| C27 | `80801B7C` (lifetime by size) | – | **random** `next_float_in` of the size's band; others −1.0 | – | sizes 0..2, others | – | – |
| C28 | `80801930` (an ulcer is shot; 48 lines) | the controller's block | count := multiplayer_active ? 2 : **random** `random_int_in(6, 8)`; `new_emitter(count)`; player := `owner_of(egg)`; `model_point(actor)`; `run_emitter(emitter, point, point, 1.0, burst settings)`; `set_asset_type_from(emitter, sprite of size)`; `spawn(emitter, count)`; points := the size's points (ROM); multiplayer_active → `board.add_score(player, CHARACTER_POINTS, points)`, else score += points; `play_pooled_sound(1, positional_sounds, point, hit sound)`; `model_point(actor)` again; `show_score(points, player, point, 1)`; `mark_for_deletion`; the egg's marker has an actor → `send_message(egg, QUIET, 0)` | the score sum wraps nowhere in reach (≤ 3 points a hit, 60 s) [A] | multiplayer or not | the board's slot | – |
| C29 | `80801C1C` | the ulcer | F-H4 (§0.5) | the actor passed as a byte pointer in the C | – | – | – |
| C30 | `80801C78` | the ulcer | F-H5 (§0.5) | as C29 | – | – | – |

(C6, C22 and C23 are not used.) Exceptions to O6/O7: none (C11 and C26
return what the C writes through a pointer). O9: C10 (the spawn's conversion of the point; the input: a
controller position or random point outside the `i32` range).

## 3. State (ids T)

- **T1 `ChompasBellyData`** (`Content::minigames.chompas_belly`, ROM,
  read-only): the ulcers' model rows (single player, multiplayer), the
  points by size, the burst's emitter settings and sprites by size, the
  appear, sink and hit sounds, the animation table (the 0x99 reply).
  No variables.

## 4. Types (ids T)

```rust
/// T2. Data block 0 of both controllers (R-block, 0x544 bytes).
pub struct ChompasBellyGame {
    pub score: i32,            // +0x00
    pub winner: i32,           // +0x04 (player index)
    pub result: ResultDialog,  // +0x08, +0x0C (T-H1, Q-5c9-1)
    pub sub_game: SubGame,     // +0x10 (5c-6)
    pub board: Scoreboard,     // +0x28 (5c-6, Q-5c6-1 (a)); the multiplayer's
}
/// T3. The controllers' states: WAITING 1, INTRO 2, PLAYING 3, TIME_UP 4, RESULT 5, DONE 6, JIGGY_SHOT 7.
/// T4. The ulcer's size [O2: newtype; C26, C27 have a default arm].
pub struct UlcerSize(pub i32);   // FAST 0, MEDIUM 1, SLOW 2 (by speed; Q-5c10-7)
/// T5. The ulcer's local block (R-local).
pub struct UlcerLocal { pub unread: [u32; 3], pub speed: f32, pub tube_time: f32, pub size: UlcerSize, pub cruise_speed: f32 }
/// T6. The ulcer's data block 0 (R-block): the kit's steering record.
pub struct UlcerSteering { pub steer: SteerResult, pub block: i32, pub unread: [u32; 6], pub top_speed: f32 }
/// T7. C26's result (O6).
pub struct UlcerSpeed { pub speed: f32, pub top_speed: Option<f32> }
/// T8. The ulcer's states: RISING 1, RUNNING 2, SINKING 3, FADING 4.
```

`SteerResult` is 4a g3's (`kit::route`, 0xC bytes). `size` is written
only by C10 with 0..2; T4 keeps the C's default arms (C12 indexes, C26
and C27 answer −1 for other sizes).

Catalogue: `ChompasBellyData`, `ChompasBellyGame`, `UlcerSize`,
`UlcerLocal`, `UlcerSteering`, `UlcerSpeed`, `states`,
`ulcer::states`, `names`.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chmonsterinterior_entrypoint_0` | `single_player_info` (with `_entry`) | ported | C1 | fixed |
| F2 | `chmonsterinterior_entrypoint_1` | `multiplayer::multiplayer_info` | ported | C1 | fixed |
| F3 | `chmonsterinterior_entrypoint_2` to `_4` | `ulcer::fast_info`, `medium_info`, `slow_info` | ported | C1 | fixed |
| F4 | `8080003C` | `first_update` | ported | C2 | fixed |
| F5 | `808000BC` | `update` | ported | C3 | fixed |
| F6 | `808002D4` | `on_message` | ported | C4 | fixed |
| F7 | `8080060C` | `minigame::end_round_on_remove` (F-H2); hook `on_remove` | merged (§0.5) | C5 | fixed |
| F8 | `8080068C` | `start_round` | ported | C9 | fixed |
| F9 | `8080078C` | `dialog_ended(world, actor, dialog: i32, answer: i32)` | ported | C7 | fixed |
| F10 | `808009C0` | `dialog_number(world, actor, dialog: i32, answer: i32) -> i32` | ported | C8 | fixed |
| F11 | `80800A44` | `spawn_ulcer(world, controller, size: UlcerSize)` | ported | C10 | fixed |
| F12 | `80800C38` | `round_result(world, actor) -> ResultDialog` | ported (over `finish_round`) | C11 | fixed |
| F13 | `80801050` | `multiplayer::on_message` (module root by the mapping) | ported | C16 | fixed |
| F14 | `80800DA4` | `multiplayer::first_update` | ported | C13 | fixed |
| F15 | `80800E0C` | `multiplayer::update` | ported | C14 | fixed |
| F16 | `8080101C` | `multiplayer::draw` | ported | C15 | fixed |
| F17 | `80801114` | `multiplayer::dialog_ended` | ported | C17 | fixed |
| F18 | `80801180` | `multiplayer::dialog_number -> i32` | ported | C18 | fixed |
| F19 | `808011BC` | `multiplayer::results` (over F-H3) | ported | C19 | fixed |
| F20 | `80800BC8` | `ulcer::set_model_of_size(world, ulcer, size: UlcerSize)` | ported | C12 | fixed |
| F21 | `808013D0` | `ulcer::first_update` | ported | C20 | fixed |
| F22 | `808014E8` | `ulcer::update`; helper `ulcer::run(world, actor)` (state 2) | ported, helper | C21 | fixed / preferred |
| F23 | `808017E8` | `ulcer::on_remove` (empty) | ported | C24 | fixed |
| F24 | `808017F0` | `ulcer::on_message` | ported | C25 | fixed |
| F25 | `80801930` | `ulcer::shot(world, actor, egg: MarkerId)`; helper `burst(world, actor, count)` | ported, helper | C28 | fixed / preferred |
| F26 | `80801ADC` | `ulcer::speed_of(world, size) -> UlcerSpeed` | ported | C26 | fixed |
| F27 | `80801B7C` | `ulcer::lifetime_of(world, size) -> f32` | ported | C27 | fixed |
| F28 | `80801C1C` | `minigame::rise_from_tube` (F-H4) | merged (§0.5) | C29 | fixed |
| F29 | `80801C78` | `minigame::sink_into_tube` (F-H5) | merged (§0.5) | C30 | fixed |

31 originals: F3 holds three getters (29 rows). F13's module is the
mapping's (`chompas_belly`, not `::multiplayer`); the porter puts it in
`chompas_belly.rs` beside the single player's hook, named
`multiplayer_on_message`. Bundle `ChompasBellyWorld` over 5c-9's
`BalloonBurstWorld` traits plus `GroupStandins` and the steering (4a
g3).

## 6. The cut

`chompas_belly.rs` (F1, F4 to F13), `chompas_belly/multiplayer.rs` (F2,
F14 to F19), `chompas_belly/ulcer.rs` (F3, F20 to F27). F22 is 62 lines
with three states: state 2's two branches go to `run` (preferred); F25
keeps the score part and moves the emitter calls into `burst`
(preferred; O7: the order of the draws and calls stays).

## 7. Idioms

- C3, C14: the size roll as `if roll < a { 0 } else if roll < b { 1 }
  else { 2 }` with each controller's two bands (the mini-sub's roll
  runs the other way: its own bands, `mini_sub_challenge.md`).
- C4: the `MAP_LOADED` arm returns before the state store when the
  ending cutscene runs (the C's `return`).
- C10: the sizes outside 0..2 do nothing (the C's guard), not a panic.
- C21: `kind_latch_2` is read twice in state 3 before and after the
  store; keep the C's order.

## 8. Names (ids N)

N1 `ULCERS` (0x452 + size), `JIGGY` (`CollectibleRef(0x2E, 1)`),
`RECORD` (0x85), `TARGET` (75), `ROUND` (`RoundRules`). N2 flags:
`FIRST_TIME` (0x370), `RULES_SEEN` (0x6AD). N3 `EXIT_MAP` (0x123,
entrance 1), replay entry 0x6B, the counter 0xF7, the interrupts 0x5F,
0x61, 0x62, 0x63, 0x73, 0x8F. N4 texts: `INTRO` 0x17F2, `INTRO_REPLAY`
0x181A, `RULES` 0x17F3, `READY` 0xCEC, `PLAY_AGAIN` 0xCEB, `JIGGY_WON`
0x17FA, `NEW_RECORD` 0x17F7, `MISSED` 0x1807, `BELOW_RECORD` 0x1808,
`EQUALS_RECORD` 0x1809, `WINNER` 0x17F8, `DRAW` 0x17F9. N5
`MULTIPLAYER_ULCERS` (5), `SHARED_SLOT_BASE` (0x44B), the voice 0xB3.
N6 `defer_alternate_message` (`func_80108BD4`, 4a g2 F19's name, P1-03; 4a g2's push of three kinds),
`drone_clear` (`func_800F49D4` with no target, 5a-1's demand),
`random_point_in_group` (`func_800CD08C`, 4b), `floor_height_between`
(`func_80105138`, 4a C45).

## 9. For the specification and the adapter

- `ChompasBellyGame` as a `[[state]]` block (the board by 5c-6's layout).
- C3, C10, C14, C20, C28: the draws in order; C3 and C14 the roll bands
  (0.166666, 0.5; 0.25, 0.6) as specials of `next_unit`'s stub.
- C10: sizes −1 and 3 (the guard), a point outside the `i32` range (O9).
- C21: `tube_time` around the 0.3 band of the remap; bit 29 set and
  clear; `kind_latch_2` set and clear.
- C25: `kind_latch` set and clear for each message; the reply reference.
- C26, C27: sizes 0..2 and 3 (the −1 answer).
- F-H3: one player is outside the domain (as 5c-9).

## 10. Considered and rejected

- One controller kind with a `MinigameMode` field (the mapping's
  `rust_notes`): the two descriptors are separate kinds with separate
  hooks (stage F: a kind per getter, ARCHITECTURE §4.14).
- `[f32; 3]` const tables for the speeds and lifetimes (`rust_notes`):
  the bands are code literals in a `match`, not data (R-1.10: literals
  are code), and each draw is a call of the stub.
- `Option<UlcerSize>` with `None` for −1: C26 and C27 return −1.0, a
  value the caller stores (O4: one test, but the result is a float).

## 11. Open questions

- **Q-5c10-1 (against 5c-6; 5-0 N-14; with Q-5c9-1).** Chompa's on-remove
  is F-H2's third copy; Chompa's and the twinkly's rise and sink
  (F-H4, F-H5) are N-14's "two small ones". Options: (a) all as helpers
  of `subsystems::minigame` (5c-6 takes them with Q-5c9-1's three);
  (b) in `chompas_belly::ulcer`, the twinkly calls them there; (c) copies.
  Recommended (a).
  **Answered (2026-12-12, P1-05):** (a) 5c-6 adds F-H2 with Chompa's
  third alias, F-H4 and F-H5 (its F-M32, F-M34, F-M35);
  `shell_demand.rs` re-exports them.
- **Q-5c10-2 (against 5c-6, C18).** `finish_round`'s order fits both
  users of this group (C11 here, twinkly C12); the score is read before
  it (Chompa: the block; twinkly: `main_player` first, a stub call before
  `is_spawned`). No change asked; recorded so that 5c-6's
  specification of C18 covers the twinkly's leading call in the user's
  spec only.
  **Answered (2026-12-12, P1-05):** a record; C18 `finish_round` stays as
  5c-6 specifies it, no change.
- **Q-5c10-3 (against 5-0 P3-19 / 4a §4.2).** Lifecycle bit 24 (cleared
  by the ulcer and the twinkly; set by the constructor, R-bit) and the
  marker's +0x28 bit 13 (the twinkly's "demonstration") have no view.
  Options: (a) neutral accessors in 4a's flag table
  (`lifecycle_bit_24`, `marker_bit_13`); (b) private views. Recommended
  (a).
  **Answered (2026-12-12, P1-17):** (a) 4a's neutral accessors
  `lifecycle_bit_24` and `marker_bit_13` (wave-4 change: work item W-3);
  the kinds wrap private views.
- **Q-5c10-4 (against 4a g2 / 5-0).** The trash can host keeps its
  camera phase in `placement_value` (behaviour bits 15..7), which 4a g2
  names "the placement's value". Options: (a) the kind wraps
  `placement_value` in a private view `camera_phase`; (b) a second
  neutral accessor. Recommended (a) (one storage, a view by meaning, as
  Q-5c6-7 (a)).
  **Answered (2026-12-12, P1-20):** (a) the trash can wraps 4a g2's
  `placement_value` in a private view `camera_phase`; the respawn record
  sees the overwritten value as in the original.
- **Q-5c10-5 (messages; with Q-5c9-2, Q-5c5-4).** 0x07 and 0x08 (the
  Pot o' Gold lid, the trash can's door) and 0x59 (Chompa, a dialog id)
  get provisional per-receiver names. Recommended: per-receiver
  constants, as 5c-5 recommends.
  **Answered (2026-12-12, P1-01):** 0x07 and 0x08 are this group's
  module constants (P); 0x59 is 4a g2's `AFTER_LOOP_ALTERNATE`, because
  Chompa's sender is `defer_alternate_message` (P1-03; §0.4).
- **Q-5c10-6 (naming, against 5c-9's rows).** 5c-9 calls
  `func_800CE88C` `show_timer`; 4b g2's plan names it `enable_timer`
  and gives `show_timer` to `func_800CEBD8`. This group uses 4b's
  names. Recommended: the coordinator corrects 5c-9's rows.
  **Answered (2026-12-12, P4-01):** 5c-9's rows (and 5c-6, 5c-8) rename
  `show_timer` to `enable_timer`; this group's names stand.
- **Q-5c10-7 (names).** The ulcers' sizes and the twinkly's colours are
  named by what the code shows (speed, points); the game's names (small
  or large ulcers, the colours) are not in the code. Provisional.
  **Answered (2026-12-12, P2-22):** the provisional names stay; the
  author renames any of them at will.

## 12. Checks

- [x] every function has a row and an F id (31; F3 three getters)
- [x] stop points: C10 (O9); wraps: none
- [x] random draws named in order (C3, C10, C14, C20, C26 to C28)
- [x] raw values named (halves, the record's sign extension, the shared
      slot from the actor id)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/chompas_belly.rs`,
      `src/chompas_belly/*.rs`, `src/shell_demand.rs`): see the group
      report

## Group report (5c-10; planner brief §12)

### Per unit

| Unit | Functions | Planned (F ids) | Merged | Split (helpers) | Deferred | Dropped | O6/O7 exceptions | Stop points (O9) | Questions | Declarations compiled |
|---|---|---|---|---|---|---|---|---|---|---|
| `chompas_belly.md` | 31 | 29 rows (F3 three getters) | 3: `8080060C` into F-H2; `80801C1C`, `80801C78` into F-H4, F-H5 | 2 (`ulcer::run`, `ulcer::burst`) | 0 | 0 | none (C11, C26 return the out-values) | C10 | Q-5c10-1..7 | yes |
| `twinkly_packing.md` | 36 | 36 (F1–F6 six getters) | 2: `80802020`, `8080207C` into F-H4, F-H5 | 2 (`twinkly::run`, `fly_to_box`) | 0 | 0 | none (C10 returns `ResultDialog`) | C9, C19 | Q-5c10-13 | yes |
| `chris_p_bacon.md` | 25 | 25 | 0 | 1 (`enter_state`) | 0 | 0 | none | C4 (water height to `i16`), C15, C16 | Q-5c10-11 | yes |
| `mini_sub_challenge.md` | 13 | 13 | 0 | 2 (`time_up`, `spawn_mine`) | 0 | 0 | none | C6, C9, C10 (radius to `i32`) | Q-5c10-12 | yes |
| `pot_o_gold.md` | 35 | 35 | 0 | 4 (two ladders, two dialog helpers) | 0 | 0 | none (C24 returns the cell) | C3 (time to `i32`), C6 | Q-5c10-8, Q-5c10-9 | yes |
| `trash_can.md` | 32 | 32 (F1–F4 one row) | 0 | 1 (`random_spot`, preferred) | 0 | 0 | none | C15 | Q-5c10-10 | yes |

Not checked per unit: the decomp's [D] items the porter reads from the
assembly (the trash can's `223C` sound words, whose C sums a pointer;
`80800B64`'s result in a register; the twinkly's K&R functions'
argument registers); the `func_80090270` / `func_800DB9B0` meanings
(named by their owners' tables only); C27's twinkly lifetime band (an
equal-ends draw; its values not read, R-1.10).

### For the group

- **Cut:** 6 units, 9 modules (`chompas_belly`, `::multiplayer`,
  `::ulcer`, `twinkly_packing`, `chris_p_bacon`, `mini_sub_challenge`,
  `pot_o_gold`, `::entrance`, `trash_can`), 172 functions, about 6,473
  lines of C (986, 1,193, 873, 680, 1,419, 1,322). The plans are about
  1/5 of the C in lines (long table rows; §0 holds the group's part).
- **Plans:** `claude-workspace/wave5/plans/5c-10/chompas_belly.md`,
  `twinkly_packing.md`, `chris_p_bacon.md`, `mini_sub_challenge.md`,
  `pot_o_gold.md`, `trash_can.md`.
- **§3 documents read in full:** the planner brief, the group brief, the
  common brief; PORTING_GUIDE §3 and §6–§8; VERIFICATION §3, §4;
  REVIEW_CRITERIA §4, §5; ARCHITECTURE §4.3, §4.12, §4.14, §4.18 and the
  decision log; QUESTIONS_W4_W5 parts D, E; 5-0's INTERFACE rows T5, T6,
  T16, T20, the tannoy and N-14; 5c-6 `minigame.md` (C18, F-M29); 5c-9
  `balloon_burst.md` (whole) and `saucer_of_peril.md` (C7–C9,
  Q-5c9-7); 5c-5 `jolly_roger.md` §0.5 with its C; 4b g2 `timers.md`
  (the timer rows); 4a g3 `navigation.md` (the F table).
- **Not done:** nothing of the scope. Sibling plans 5c-7 and 5c-8 were
  not compared row by row (no shared helper found by name in the
  callees; their shell use is 5c-6's).
- **Shared types:** 5c-6's `SubGame`, `Scoreboard`, `CardKind`,
  `RoundRules` / `finish_round`, `RecordId`; 5c-9's `ResultDialog`
  (T-H1) and F-H2, F-H3; this group's F-H4, F-H5 (`shell_demand.rs`);
  `CameraPhase` (heggy's numbers) for Pot o' Gold and the trash can;
  4a g3's `SteerResult` for the ulcer and the twinkly; 5c-5's
  `ApproachDialog` as written state (Chris P. Bacon, trash can).
- **`TimerExpiry`:** `POT_O_GOLD_GAME` 4 (`pot_o_gold::time_up`) and
  `POT_O_GOLD_BITS` 5 (`entrance::close_lid`) declared in
  `pot_o_gold.rs` (APPLY_DECISIONS #15).
- **Questions against the interface plan (5-0) and the shell (5c-6):**
  Q-5c10-1 (F-H2's third copy; F-H4, F-H5 as shell helpers, with
  Q-5c9-1), Q-5c10-2 (`finish_round` fits both users; record only),
  Q-5c10-3 (lifecycle bit 24, marker bit 13), Q-5c10-4
  (`placement_value` as a camera phase), Q-5c10-5 (messages 0x07, 0x08,
  0x59), Q-5c10-11 (progress flag 0 shared by three groups), Q-5c10-13
  (the tannoy's signature kept for 5d-1). Against siblings and owners:
  Q-5c10-6 (5c-9's `show_timer` is 4b's `enable_timer`), Q-5c10-8
  (behaviour bit 30), Q-5c10-9 (four callees in no plan), Q-5c10-10
  (shot helpers in heggy's shape; Q-5c5-1, Q-5c9-7), Q-5c10-12
  (`TOUCHED` kept), Q-5c10-7 (names of sizes and colours).
- **Scratch crate:** `workers/p5/g5c10` (`group.rs`, `shell_demand.rs`,
  the six unit modules); `cargo check` clean, no warnings.
