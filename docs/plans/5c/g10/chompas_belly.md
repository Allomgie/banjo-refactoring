# Plan: `bt_game_content::subsystems::minigame::chompas_belly`, `bt_game_content::subsystems::minigame::chompas_belly::multiplayer` and `bt_game_content::subsystems::minigame::chompas_belly::ulcer` (from `ch/monsterinterior.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `multiplayer_active` → `in_multiplayer`.

> **Erratum (2026-12-19, wave-6 answers):** Presentation +0x78 bits 23..20 are the live accessor `PresentationFlags::kind_index` / `set_kind_index` (PS-1); read `kind_presentation_field` as that accessor (Q-61-10, Q-62-6). Lifecycle bit 24 means "may be possessed"; its only reader is Bottles' revenge (Q-63-4). 6-3's porter renames `lifecycle_bit_24` / `set_lifecycle_bit_24` to `possessable` / `set_possessable` at every call site; until then the live name is used.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-10 (2026-12-22):** aligned to main `ecbb66a` and to
> the checked 5c-6 API (PC_5c-6 §8, D-W5-83). The heading names the three
> modules in full (tool fix). The new §0.8 maps every callee of the group
> to its main item and its reach by rule 19a; where a row of a unit says
> another word, §0.8 wins. In the rows: the sub game, the scoreboard and
> the records are 5c-6's (`sub_game::…`, `scoreboard::…`,
> `MinigameWorld::{submit_record, record}` with `RecordOrder`, `RecordId`);
> `say` is `start_dialog`; `show_score` is content `score_popup::queue`;
> the messages carry the catalogue's names (0x57 `DIALOG_FRAME_SHOT`, 0x52
> `DIALOG_AIM_YOURSELF`, 0x91 `STOOD_ON_TALK`, 0x98 `QUIET_BLAST`) and the
> flag views main's (§0.3). C5, C29, C30 are 5c-6 U1's (F-M32, F-M34,
> F-M35; D-W5-86 moves their mapping rows to `subsystems::minigame`, after
> which this unit ports 28 of the TU's 31); their names stand after a `;`
> so that the tool does not count them here once the TU is shared. Two
> callees were misread: `func_8010C93C` pushes the players out of the ulcer
> (`push_players_out_of_actor`, the rows' former "step_motion") and
> `func_8010B990` is `move_actor` with the steps 0x325 (the former
> "play_step_sounds"). `ResultDialog` is 5c-9's T-H1 with `dialog:
> DialogId` (D-W5-84); it lives in core
> `subsystems::minigame::round`, beside `RoundLine` (D-W5-98, Q-PC10-1). The bundle is the
> narrow `ChompasBellyServices` (§5). Missing items and questions:
> `claude-workspace/wave5/coord/plancheck/PC_5c-10.md` §5, §6.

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
`ResultDialog` of Q-5c9-1; plan check 5c-10: the API of PC_5c-6 §8, §0.8
here; `ResultDialog` is core `subsystems::minigame::round`'s, D-W5-98).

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
| lifecycle +0x64 | 29 | `LifecycleFlags::player_driven` (the kit's bit, `kit::joy`) | 4a g3 | ulcer, twinkly (steered by a player in the cut two-player mode) |
| | 24 | `lifecycle_bit_24()` / `set_…` (4a's neutral accessor; set by the constructor; P1-17, W-3) | 4a (**Q-5c10-3**) | ulcer, twinkly (cleared at the demonstration's spawn and at the end of the run) |
| | 20 | `kind_latch()` (5-0) | 5-0 | ulcer ("multiplayer": shared draw), Pot o' Gold controller ("an egg supply is out"), garbage ("jumps out") |
| | 19 | `kind_latch_2()` (4a's neutral accessor, P1-17) | 4a | ulcer ("demonstration", then "the sink sound played"), twinkly ("the sink sound played") |
| marker +0x28 | 13 | `marker_bit_13()` / `set_…` (4a's neutral accessor, P1-17, W-3) | 4a (**Q-5c10-3**) | twinkly ("demonstration twinkly": no fade at the end of the round) |
| | 9 | `set_collidable(bool)` | 4a g3 | ulcer, mine, fish |
| marker +0x18 | 0 | `has_actor` | 4a C4 | the egg that hit (`QUIET_BLAST`) |
| ids +0x6C | 8..0 | `kind_value()` | 5-0 | Chompa's timer slot (copied into the ulcers); the mine's points less one |
| territory +0x70 | 31..25 | `territory_group()` (stored plus one) | 4a g3 | random points (Chompa, trash can, twinkly) |
| | 24 | `alternates` (F) | F | ulcer (:= not multiplayer) |
| | 15..10 | the state number (`TerritoryFlags::kind_state`) | 5-0 | every kind |
| | 0 | `sounds_are_positional` | 4a g1 | ulcer, twinkly |
| behaviour +0x74 | 30 | `BehaviourFlags::talk_latched()` (main's name of bit 30, P1-17's `kind_behaviour_bit`; Pot o' Gold's lid "the start sound played" as a private view, Q-5c10-8) | 4a | the lid |
| | 20 | `BehaviourFlags::has_blob_shadow()` (main's name of bit 20; Q-5c9-3's `behaviour_bit_20` was never made) | 4a | twinkly (cleared when it sinks) |
| | 15..7 | `placement_value()` | 4a g2 | the lid's close delay (Pot o' Gold), the trash can's camera phase (its private view `camera_phase`, **Q-5c10-4**, P1-20) |
| presentation +0x78 | 23..20 | `PresentationFlags::kind_index()` (erratum 2026-12-19) | 5-0 | the trash can's chosen demonstration spot |
| actor +0x3C | – | `partner` (Q-5-5) | 5-0 | every controller and its targets |
| actor +0x50, +0x54 | – | `target_pitch`, `target_yaw` | 5-0 | as each unit says (T26 where an integer or a handle) |
| actor +0x58 | – | `timer` (T25) | 5-0 | every kind |
| actor +0x5F | – | the loop sound's source (as 5c-9) | 4a g1 | Chris P. Bacon |

### 0.4 Messages the group reads or sends (P1-03's table, P1-01's rule)

5c-9 §0.4's table holds (the owners' names: `SHOT_END`, `POD_NODE_REACHED`,
`PRE_DRAW`, `RESOURCES_ACQUIRED`, `RESOURCES_RELEASED`, `DIALOG_ENDED`,
`DIALOG_STEP`, `DIALOG_CHOICE`, `PLAYER_NOTICE`, `AFTER_LOOP`,
`TOUCHED`, `SHOT`, `MAP_LOADED`, `DIALOG_AIM_YOURSELF`, `DIALOG_FRAME_SHOT`,
`FIRST_PERSON_RAISED`, `ACTIVATED`, `PLAYER_DIED`, `QUIET_BLAST`). This group
adds:

| Id | Name | Owner | Notes |
|---|---|---|---|
| 0x07, 0x08 | mod: `pot_o_gold::entrance::messages::OPEN`, `CLOSE` (P) (P1-01; 5a-1's door constants are another sender's) | this group | the lid only (the switch and the expiry send them); the doors 0x533 (trash can) and 0x409 (Pot o' Gold) are door-library doors and receive `interactables::door::messages::{OPEN, CLOSE}` (plan check 5c-10, Q-PC10-2); **Q-5c10-5** |
| 0x59 | `AFTER_LOOP_ALTERNATE` (4a g2, W4; P1-03): Chompa's own `defer_alternate_message` (`func_80108BD4`, 4a g2 F19) sends it, the argument a dialog id | 4a g2 | **Q-5c10-5** with Q-5c9-2 |
| 0x91 | `Message::STOOD_ON_TALK` (catalogue; D-W5-5; was `PLAYER_ON`) | 4a | the lid |
| 0x99 | the animation-table reply (`ReplyRef::AnimationTable`, Q-5c6-10) | F3 | ulcer |

`AFTER_LOOP`'s argument is each kind's own (a size, a colour, a spot, a
mine record); `TOUCHED` is sent by the mine to itself and by the host to
every mine (`send_to_all(MINE, TOUCHED)`) to explode it.

### 0.5 Shared helpers of the shell (5-0 N-14; Q-5c10-1)

| Original(s) | Finding | Form |
|---|---|---|
| `func_8080060C_chmonsterinterior` / 5c-9's F-H2 (`func_808008F0_chballoonburst`, `func_80800620_chhoopswoop`) | the same statements; the sub game at +0x10 | **merged into F-H2** (a third alias; Q-5c9-1) |
| `func_808011BC_chmonsterinterior` / 5c-9's F-H3 users | the same up to the winner search (card `CHARACTER_POINTS`) | over **F-H3** `rank_multiplayer_round` |
| `func_80800C38_chmonsterinterior`, `func_80800B80_chfactorytwinklies` | 5c-6's `finish_round` (C18 names both) after the score is read | `round_result` per kind over `finish_round` |
| `func_80801C1C_chmonsterinterior` / `func_80802020_chfactorytwinklies` (rise out of the tube) | the same statements and literals | **F-H4** `rise_from_tube`, one function, both aliases |
| `func_80801C78_chmonsterinterior` / `func_8080207C_chfactorytwinklies` (sink back) | the same | **F-H5** `sink_into_tube`, one function, both aliases |
| twinkly's `8080064C`, `808011B0`; the trash can's results | differ in calls (the health display, the music, no scoreboard) | copies that differ: per kind |

F-H4 and F-H5 are N-14's "two small ones" (5-0 §6); by N-14 they are
helpers of the shell: 5c-6 adds them beside 5c-9's F-H1..F-H3 (P1-05:
`5c-6/minigame.md` F-M34, F-M35); the scratch crate's `shell_demand.rs`
re-exports 5c-6's declarations:

```rust
// subsystems::minigame (5c-6 F-M34, F-M35; Q-5c10-1, P1-05)
#[doc(alias = "func_80801C1C_chmonsterinterior")] #[doc(alias = "func_80802020_chfactorytwinklies")]
pub fn rise_from_tube<W: ShellHelperWorld /* 5c-6 U1's bound */>(world: &mut W, actor: ActorIndex) -> bool;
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
| D2 | `_capod_entrypoint_19` | 4d L1 | `pod::main_set_node_camera_look_point(&point)` (on main: W-16 landed under this name; 5c-9's D2, Q-5c9-4, P2-32) | Chris P. Bacon, mini-sub |
| D3 | `_capod_entrypoint_2`, `_3`, `_6`, `_7`, `_8`, `_13`, `_gcdialogcamera_entrypoint_0`, `_3`, `_4`, `_6`, `_8` | 4d L1, L3 | main's (plan check 5c-10, §0.8): `pod::{main_enter_pod, main_leave_pod, main_start_node_camera, main_set_dialog_shot, main_set_pod_camera_kind, main_enter_pod_with_node_camera}`, `dialog::camera::{dialog_camera_takes, set_shot_scaled, set_shot_position, aim_at, place_at_player}` | Pot o' Gold, trash can, Chris P. Bacon |
| D4 | lifecycle bit 24, marker +0x28 bit 13 | 4a's flag table (P1-17) | on main: `LifecycleFlags::lifecycle_bit_24` / `set_…`, `MarkerPacked::marker_bit_13` / `set_marker_bit_13` (**Q-5c10-3**; W-3 landed) | ulcer, twinkly |
| D5 | `_subaddiemulti_entrypoint_0`, `_4`, `_6` | 4a g3 (`m0`, `m4`, `m6`) | `lock_players`, `fix_cameras`, `keep_players_within` (4a g3 F41, F45, F47) | trash can, twinkly |
| D6 | `_subaddiefind_entrypoint_5`, `_9`; `_subaddierouteDll_entrypoint_4` to `_7`; `_subaddiejoy_entrypoint_9` | 4a g3 | 4a g3's names where its plans give one (`is_turn_frame`, `turn_after_step`, `turn_randomly_unless_blocked`, `steer`); `count_of_id`; the former `count_near` is `kit::find::actors_of_id_within` (its length); `kit::joy::stick_strength_or_yaw` (all on main, §0.8) | Chompa, twinkly, trash can |
| D7 | `_sumultiscore_entrypoint_7` | 5c-6 | `Scoreboard::add_score` (5c-6) | Chompa |
| D8 | `func_8010DD20`, `func_8010DC50`, `func_8010DCB4` (the shared draw slots) | 4a g1 (C39 to C41) | `apply_shared`, `acquire_shared`, `release_shared` (5c-9's names) | ulcer |

The other callees are named in their owners' plans (5c-9 §0.6's list
holds): the scratch crate's `group::GroupStandins` stands for the ones
the copied stand-ins lack (not demand). **Plan check 5c-10:** D1 and D7
are 5c-6 U1 to U3 (not yet on main; dependencies); D2 to D6 and D8 are on
main under the names of §0.8.

### 0.7 The group's questions

Q-5c10-1 to Q-5c10-7 are in §11 of this plan; the units continue the
numbers: Q-5c10-8, Q-5c10-9 (`pot_o_gold.md`), Q-5c10-10
(`trash_can.md`), Q-5c10-11 (`chris_p_bacon.md`, progress flag 0), Q-5c10-12
(`mini_sub_challenge.md`), Q-5c10-13 (`twinkly_packing.md`).

### 0.8 Main's names (plan check 5c-10, 2026-12-22)

Every callee of the seven TUs, by its original, with the item on main
(`ecbb66a`) that carries its alias, or the checked 5c-6 API (PC_5c-6 §8,
D-W5-83) for the shell. Where a row of a unit says another word, this
table wins. **Reach** (rule 19a, `BRIEF_RULES_W5`): **D** called directly
(bound inside `ActorWorld`, a `Framework` or record method, `bt_core`);
**L** a library called directly, its narrow services trait a supertrait of
the unit's services trait; **S** a method of the unit's narrow
`<Kind>Services` trait with the main item's name and signature less the
world (where an existing trait has the callee, that trait's exact name,
given in the table); **M** a `MinigameWorld` method (5c-6 U1). The units'
bundles (`ChompasBellyWorld` …, `GroupStandins`, `shell_demand.rs`) are
read as the list of what the kinds reach (erratum 2026-12-20).

| Plan's word | Original | Main item | Reach |
|---|---|---|---|
| `sub_game::start(game, NONE)` | `_susubgame_entrypoint_0` | `subsystems::minigame::sub_game::start(world, &mut SubGame, SubGameOptions::NONE)` (5c-6 U2) | L `SubGameServices` |
| "the game open" | `_susubgame_entrypoint_2` | `SubGame::step(&self) -> SubGameStep`; open is `!= SubGameStep::CLOSED` | D |
| `sub_game::show_intro` | `_susubgame_entrypoint_3` | `show_intro(world, &mut game, host, text, argument) -> i32` | L |
| `sub_game::close` | `_susubgame_entrypoint_4` | `close(world, &mut game) -> bool` | L |
| `sub_game::frame_players(shot, argument, flags)` | `_susubgame_entrypoint_5` | `frame_players(world, &mut game, host, shot, argument, flags)` | L |
| `sub_game::run_shot(game, shot, flags, None)` | `_susubgame_entrypoint_6` | `run_shot(world, &mut game, host, shot, flags, target: Option<MarkerId>)` | L |
| `sub_game::all_players_ready`, "players ready" | `_susubgame_entrypoint_9` | `all_players_ready(world) -> bool` | L |
| `sub_game::place_player_at_start` | `_susubgame_entrypoint_10` | `place_player_at_start(world, host, way, start_prop, first_time: GameFlag) -> bool` | L |
| `sub_game::hide_timer(0)` | `_susubgame_entrypoint_11` | `hide_timer(world, TimerSlot(0))` | L |
| `game.set_view` | `_susubgame_entrypoint_12` | `SubGame::set_view(&mut self, &[f32; 4])` | D |
| `scoreboard::set_up`, `add_card`, `update`, `draw` | `_sumultiscore_entrypoint_3`, `_4`, `_6`, `_12` | `scoreboard::{set_up, add_card(world, board, kind: CardKind, anchor: u8, layer: u8), update, draw(world, board, gfx, layer: i32)}` (5c-6 U3) | L `ScoreboardServices` |
| `board.add_score`, score, flash | `_sumultiscore_entrypoint_7`, `_8`, `_11` | `Scoreboard::{add_score(player, kind, points), score(player, kind) -> i16, flash(player, kind, seconds)}` | D |
| `finish_round(&ROUND, score)` | – | `minigame::finish_round(world, &RoundRules, score) -> RoundOutcome`, `RoundLine::dialog_options` | L `RoundServices` |
| F-H2, F-H3, F-H4, F-H5 | §0.5 | `minigame::{end_round_on_remove(world, actor, &mut SubGame), rank_multiplayer_round(world, &mut Scoreboard, CardKind) -> Option<i32>, rise_from_tube, sink_into_tube}` (5c-6 U1, F-M32..35; bound as 5c-6 U1 declares it) | L |
| `submit_record(order, record, value)`, `record(record)` | `func_800D2054`, `func_800D211C` | `MinigameWorld::submit_record(RecordOrder::{HIGHER_IS_BETTER, LOWER_IS_BETTER}, RecordId, i32) -> RecordResult`, `record(RecordId) -> i16` | M |
| `set_tournament_score` | `func_800AA20C` | `MinigameWorld::set_tournament_score(player, score)` | M |
| `score_popup::queue` (was `show_score`) | `_chscorepoints_entrypoint_2` | content `subsystems::minigame::score_popup::queue(world, points, viewer, &position, options)` (5c-6 U4) | L `ScorePopupServices` |
| replay, multiplayer, players | `func_800D395C`, `func_800D3948`, `_gcstatusDll_entrypoint_11` | `SessionWorld::{in_replay_mode, in_multiplayer, player_count}` | S |
| `unlock_frontend_entry` (was `unlock_replay_entry`), `leave_replay_entry`, `restart_replay_entry` | `_gcfrontend_entrypoint_9`, `_10`, `_11` | `SessionWorld::{unlock_frontend_entry(entry: i32), leave_replay_entry, restart_replay_entry}` | S |
| `set_theme_phase` (was `set_music`) | `func_800FDC28` | `bt_audio::music::theme::set_theme_phase(phase: u32)` (5c-6's `RoundServices` name) | S |
| tracks | `func_800FC6B0`, `func_800FC660`, `func_800FCAE0`, `func_800FCA90`, `func_800FCCD4` | `MusicWorld::{start_track_if_free, start_track, fade_track}`; `bt_audio::music::tracks::{stop_track_at_zero, is_track_playing}` | S |
| timers | `func_800CE8D8`, `func_800CE88C`, `func_800CE928`, `func_800CEA60`, `func_800CEA84`, `func_800CEAA8`, `func_800CEAD0` | `subsystems::timers::{start_timer(slot: TimerSlot, time, display: i16), enable_timer, set_timer_expiry(slot, Option<TimerExpiryCall>), timer_time, timer_display, timer_running, timer_expired}` | S |
| dt, `step_timer`, `step_timer_or_expire`, `count_down_repeating`, `step_towards` → `count_up_to_limit` | `func_800D8FF8`, `func_800D9078`, `func_800D90A4`, `func_800D9154`, `func_800D91EC` | `bt_core::time::FrameTime::{delta, step_timer, step_timer_or_expire, count_down_repeating, count_up_to_limit}` | S |
| `next_unit`, `random_int_in` → `next_int_in`, `next_float_in`, `chance` | `func_800DC0C0`, `func_800DC128`, `func_800DC178`, `func_800DC298` | `bt_core::math::rng::Rng::{next_unit, next_int_in, next_float_in, chance}` | S |
| `remap`, `approach`, the sine, lerp, vectors | `func_800F10B4`, `func_800F12D4`, `func_800F15F8`, `func_80013970`, `func_800EFE50`, `func_800EE7F8` … | `bt_core::math::scalar::{remap_clamped, remap_cosine_eased, approach}`, `trig::sin_degrees`, `geometry::lerp`, `vec3::*` | D |
| progress flags | `func_800DA298`, `func_800DA544`, `func_800DA524`, `func_800DA3B8`, `func_800DA9E4` | `ProgressWorld::{progress_flag, set_progress_flag, clear_progress_flag, store_progress_flag, replace_progress_flag(flag, on: bool) -> bool}` | S |
| collectibles | `func_800D0A9C`, `func_800D0B68`, `func_800D1000`, `func_800D0634` | `collectibles::registry::{is_spawned, collected_state, spawn_collectible(item, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>)}`, `Collectibles::marker(item)` | S |
| `main`, interrupts | `func_800F54E4`, `func_800F7B9C`, `func_800F7C0C`, `func_800F7C58`, `func_800F7CF4` | `main_player()`; `send_interrupt(player, InterruptId)`, `requests::{send_interrupt_with_value, send_interrupt_with_word, send_interrupt_at}`; ids 0x5F `InterruptId::UNLIMITED_AMMO`, 0x61 `START`, 0x62 `VIEW_WANTED`, 0x63 `VIEW_RELEASED`, 0x73 `FORCE_VIEW`; 0x5E, 0x85, 0x8F, 0x93 not on main (module constants of the units) | S |
| control locks | `func_800F82D4`, `func_800F8300`, `func_80090708` | `PlayerWorld::{set_control_lock(player, ControlLock), set_control_lock_at(player, ControlLock, Option<&Vec3>), set_main_player_control_lock(ControlLock)}` | S |
| player queries | `func_800F6438`, `func_800F64A4`, `func_800F5A00`, `func_800F5F24`, `func_800F5410`, `func_800F6C5C`, `func_800F55FC`, `func_800F5A2C`, `func_800F8294`, `func_8008FE68`, `func_80090270` | `queries::{is_present, has_transformation_in(player, TransformationMask)}`, `position`, `PlayerWorld::{yaw_of, transformation_of, is_stable, place}`, `PartyWorld::floor_flags_of`, `anchor_position(player, AnchorId)`, `main_player::{player_position, main_player_busy}` | S |
| `egg_mode_set`, `set_player_scale`, `set_state_timer` | `func_800946C4`, `func_800F849C`, `func_800F7ECC` | `EggSelection::set_mode(EggMode)`, `movement::physics` `set_scale`, `StateTimers::set(PlayerStateTimerId, time)` | S |
| `raise_first_person_on_arrival(main)`, `set_drone_on_arrival(main, None, 0)` | `func_800F49D4` (with `_bsfirstp_entrypoint_18` / with none) | `Drone::set_on_arrival` (`main_player_set_drone_on_arrival`); the first-person form as `targitzan_temple.rs`'s services method `raise_first_person_on_arrival(player)` | S |
| the multiplayer kit | `_subaddiemulti_entrypoint_0` … `_6` | `kit::multi::{lock_players(state), lock_players_with(state, Option<&Vec3>), release_players, place_players_at_props(first_id), fix_cameras(place), owner_of(marker) -> PlayerSlot, keep_players_within(centre, radius_squared)}` | S |
| `start_dialog` (was `say(dialog, options, point, voice)`) | `_subaddiedialog_entrypoint_11` | `kit::talk::start_dialog(world, owner: Some(the speaker's marker), dialog: u32, options: u32, camera_target, argument: the voice)`; `camera_target` becomes `Option<&Vec3>` (D-W5-82; M3) | S |
| `approach` (was `talk_on_approach`), `talk_button` (was `player_within`) | `_subaddiedialog_entrypoint_7`, `_4` | `kit::talk::{approach(actor, point, &ApproachDialog) -> Option<u32>, talk_button(point, range, classes) -> i32}` | S |
| find | `_subaddiefind_entrypoint_2`, `_4`, `_5`, `_9` | `kit::find::{first_of_id, actors_of_id, actors_of_id_within(…, measure)` (the plans' `count_near`: its length)`, count_of_id}` on `Framework` | D |
| route, joystick | `_subaddieDll_entrypoint_1`, `_subaddierouteDll_entrypoint_1`, `_3` … `_7`, `_subaddiejoy_entrypoint_9` | `kit::util::assign_territory_here` (was `kit_init`), `kit::route::{acquire_route, SteerResult::reset, is_turn_frame, turn_after_step, turn_randomly_unless_blocked, steer}`, `kit::joy::stick_strength_or_yaw(actor, &mut yaw, StickYawOptions) -> f32` (was `joy_steer`) | S (`reset` D) |
| fade, link, quick and loop sounds | `_subaddiefade_entrypoint_2`, `_3`, `_subaddielink_entrypoint_0`, `_1`, `_4`, `_subaddieaudioquick_entrypoint_2`, `_4`, `_subaddieaudioloop_entrypoint_2`, `_4` | `kit::fade::{start_fade_in, start_fade_out_and_delete}`; `kit::link::TrackedActor::{clear, track, actor}` (the plans' `ActorLink`); `kit::audio::{play_one_shot, play_one_shot_at_any, stop_loop_sound, update_loop_sound}` | D (fade, link), S (audio) |
| messages, spawn, deletion | `func_8010108C`, `func_8010114C`, `func_80101180`, `func_80101074`, `func_80108528`, `func_80108B04`, `func_80108BD4`, `func_800FFAB0`, `func_800FFA88`, `func_80106790` | `send_message`, `send_to_marker`, `send_to_actor_id` (the plans' `send_to_all`), `MessageReplies::set_pointer`, `spawn::spawn_at_point(actor_id, position, yaw) -> Option<ActorIndex>`, `Framework::{mark_for_deletion, mark_marker_for_deletion}` (was `delete_marker`), `array::of_marker` | D; `spawn::{defer_message, defer_alternate_message}` S (`DeferredWorld`, as `bill_drill_boulder.rs`) |
| body, model, animation | `func_8010A570`, `func_8010A3E8`, `func_80102FDC`, `func_80103110`, `func_80102D78`, `func_80102BF8`, `func_80101FDC`, `func_80102424`, `func_80101E14`, `func_80101E4C`, `func_80101DDC`, `func_80101F24`, `func_80103140`, `func_801032B0`, `func_80103DFC`, `func_80103EAC`, `func_80103EF4`, `func_80105138` | `markers::set_collidable(world, actor, on)`, `set_collision_scale`, `ActorBody::{set_scale, set_active}`, `rotation::yaw_towards` (D); `rotation::turn_yaw`, `playback::{start_animation, play_animation, has_passed, first_passed, is_stopped, timer}` (the plans' "animation time"), `model::{set_model, set_model_keeping_animation}`, `metrics::{model_centre (was model_point), scaled_model_radius, scaled_model_height}`, `floor::floor_height_near(world, actor, Option<&Vec3>, above, below) -> Option<f32>` (was `floor_height_between`) (S) | D / S |
| descriptor hooks | `func_80105834`, `func_80101870`, `func_801018A4`, `func_8010A730`, `func_801015D0`, `func_80108ED0`, `func_80107C2C`, `func_80102EC0` | `paths::follower::follow_path`, `model_draw::{set_standard_draw, draw_with_message_setup, standard_pre_draw}`, `draw::draw_nothing`, `combat::damageable_handlers` (main's `HandlersRef`), `spawn::construct_actor`, `body::do_nothing` | the registry rows |
| particles | `func_800B53A4`, `func_800B5BE4`, `func_800BABB8`, `func_800BBCB8`, `func_800BA22C`, `func_800BA3FC`, `func_800BA670`, `func_800BA4D0`, `func_800BA544`, `func_800BA994`, `func_800BAB80` | `ParticleWorld::{add_emitter (was new_emitter), slot_emitter, run_particle_script (was run_emitter), create_from_script (was particles_at), spawn_particles, set_emitter_asset}`; `set_emitter_asset_type_from(emitter, sprite: u16)` (D-W5-93); `Emitter::{set_min_y (was set_emitter_floor), set_last_bounce_callback, set_velocity_cone, set_color}`; the splash hook `effects::water::ripple_where_landed` (`fxsplash_entrypoint_0`) | S |
| sounds | `func_8010D930`, `func_800C4B64`, `func_800C4AF0`, `func_800C4350`, `func_800C4140` | `play_in_channel(category, pan_mode, position, …)` (`bt_audio::sfx::channel_pool`, combat's services name; was `play_pooled_sound`), `SoundWorld::{set_default_pitch, play_sound_script (was play_script_at), run_sound_script (was sfx_loop), play_packed_positional_sound}` | S |
| counters, health display, intro text | `func_800D2498`, `func_800D24E8`, `func_800D2748`, `func_800D2770`, `func_800D28A0`, `func_800A16BC`, `_chintrotext_entrypoint_2` | `ui::{show_counter(HudItem, u32, u32), set_counter(HudItem, i32, i32) -> bool (was set_counter_value), flash_counter}`, `Counters::{set_style (was counter_setup), set_now (was reset_counter)}`, `HealthDisplay::hold(on)` (was `reset_health_display`), `intro_text::show_map_intro_text(even_excluded) -> bool` | S |
| pod, dialog camera, view | `_capod_entrypoint_2`, `_3`, `_6`, `_7`, `_8`, `_13`, `_19`, `_gcdialogcamera_entrypoint_0`, `_3`, `_4`, `_6`, `_8`, `func_800E3980`, `func_800E1610` | `camera::pod::{main_enter_pod(target, PodOwner, PodFlags) -> bool, main_leave_pod(keep_view) -> i32, main_start_node_camera(track, node, flags) -> i32, main_set_dialog_shot(shot, variant), main_set_pod_camera_kind(PodCameraKind), main_enter_pod_with_node_camera(track, target, node, flags) -> bool, main_set_node_camera_look_point(&point)}` (W-16 landed under this name; was `main_pod_look_at`); `dialog::camera::{dialog_camera_takes(Shot) -> bool, set_shot_scaled(&framing, scale), set_shot_position(&position), aim_at(marker) (was focus_on_marker), place_at_player}`; `ViewWorld::camera_position`; `shakes::start_shake_at` | S |
| world, map, cutscenes | `_gcgoto_entrypoint_1`, `func_800EA05C`, `func_800EA090`, `func_800CD08C`, `func_800CC63C`, `_glcutDll_entrypoint_20`, `func_800DB9B0`, `func_800C954C`, `func_800BF544`, `func_800BF99C`, `func_800BEA88`, `func_800BF48C`, `func_800BF744`, `_glid_entrypoint_0`, `func_800BED50`, `func_800C6920` | `goto::warp_to(MapId, exit)` (was `go_to`), `ManagerWorld::current_map`, `map_entrance`, `zones::{random_point_in_territory(group), territory_volume}`, `director::ending_cutscene_runs`, `cutscene::in_cutscene`, `ScreenEffectWorld::main_transition_active` ("a screen effect"), `map_layers::{set_layer_mesh_effects_enabled_except, set_layer_effect_enabled, layer_mesh_groups}`, `MapLayers::{set_tint, set}`, `MeshGroups::for_each_run`, `map_query::ground_height_below`, `collision::floor_height_or_default` | S |
| pushes and keep-outs | `func_8010C93C`, `func_8010C788`, `func_8008FB10`, `func_8010B990`, `func_8010C3A8`, `_sudeflect_entrypoint_0`, `_1`, `func_800F4F34` | `push_out::{push_players_out_of_actor, push_players_out_of_cylinder}`, `main_player::main_player_push_out_of_cylinder`, `steps::{move_actor(world, actor, &mut Motion, MoveSteps), move_actor_scaled(…, speed_scale)}`, `deflect::{keep_out_of_sphere, keep_out_of_cylinder}`, `actions::push_out_of_sphere` | S |
| player sense | `func_8010C9B0`, `func_8010CB84`, `func_8010CC10`, `func_8010CCE0`, `func_8010CCEC`, `func_8010CEAC`, `func_8010D600`, `func_8010C754` | `PlayerSense::{noticeable_player_within, player_within_circle (was present), rewind, next_player}`, `collect_players_within`, `turn_yaw_to_player_or_camera` (was `look_at_player`), `player_or_camera_position`, `distance_to_player` | S |
| lights | `func_800C8A98`, `func_800C8CB8`, `func_800C8E54`, `func_800C8E84`, `func_800C8C90`, `_chlightfader_entrypoint_1` | `LightServices::{allocate_light (was new_point_light), set_light_position, set_light_radii_pair, set_light_colour(&IntRgb)}`, `LightList::set_map_ambient_color` (was the stand-in `set_light_tint`, Q-5c10-9), `lights::fader::fade_out_light(light, duration, FadeFlags)` | S |
| Q-5c10-9's stand-ins | `_sueggmisc_entrypoint_3`, `_chappearfx_entrypoint_1`, `func_800C0850` | `eggs::common::disable_homing_eggs` (was `egg_supply_reset`), `effects::appear_fx::appear_effect(target, AppearFlags, AppearKind, size_scale)`, `dialog::clear_dialog_choice` (was `exit_prep`): the owners' names (P4-04) | S |
| the tannoy | `_chmrtannoy_entrypoint_0` | content `world::environments::grunty_industries::tannoy::announce(world)` (landed; Q-5c10-13) | L `TannoyWorld` |
| door and switch library | `_chdoormake_entrypoint_3`, `_5`, `_7`, `_8`, `_chdoor_entrypoint_0`, `_1`, `_chswitch_entrypoint_6`, `_7`, `_8`, `_10` | `interactables::door::{make_sliding (was door_make), set_move_time (was door_set_speed), set_close_delay (was door_set_delay), use_sound_preset (was door_set_sound), update, on_message}`; `interactables::switch::{update, bind_flag (was switch_set_flag), set_pressers (was switch_set_sound), on_message (was switch_set_state)}` | L `DoorWorld`, `SwitchWorld` |
| prop search, prop points | `_gccubesearch_entrypoint_0`, `_1`, `_9`, `_gspropctrl_entrypoint_10`, `_11` | `prop_search::{first_prop_with_id_near_actor, first_prop_with_id_near, props_with_id}`, `vec3::{copy_short, short_to_float}` | S (search), D (vectors) |
| the rest of the multiplayer kit | `_subaddiemulti_entrypoint_1` … `_5` | `kit::multi::{lock_players_with, release_players, place_players_at_props, fix_cameras, owner_of}` (as above) | S |
| the route's turns | `_subaddierouteDll_entrypoint_4`, `_5`, `_6` | `kit::route::{is_turn_frame, turn_after_step, turn_randomly_unless_blocked}` | S |
| the shared draw (5c-9's D8) | `func_8010DD20`, `func_8010DC50`, `func_8010DCB4` | `animation::shared::{apply_shared, acquire_shared, release_shared}` | S |
| the TU's local data, model, animation pool | `func_80100094`, `func_801039E4`, `func_80104248` | `array::local_data` (the kinds' private views, D-W5-87), `model::model_of`, `animation::pool::of_actor` | D |
| player roster, hits | `func_800F53D0`, `func_800F7A2C`, `func_8009055C` | `party::roster` `get(slot)`; `requests::hit_from_point(player, kind, point)` (was "send_interrupt_at(player, 7, …)"); `main_player_send_interrupt_with_word(InterruptId, word)` (was "set_main_player_state_flag(0x85, …)") | S |
| skeleton, poses, bones | `_dbskeleton_entrypoint_1`, `func_800B27E0`, `func_8008AEDC`, `func_8008C27C`, `func_800DFC20` | `bt_assets::model::skeleton` `scale`, `bt_assets::model` `section_offset`, `bt_render::animation::controller` `animation`, `instance` `current_pose`, `model::bone_pose` `translation` | S |
| air bubbles | `_fxairbub_entrypoint_1` | `effects::water::air_bubbles::spawn_air_bubbles` | S |
| maths | `func_800136E4`, `func_800EE88C`, `func_800EEAD4`, `func_800EEB9C`, `func_800EF04C`, `func_800EFA4C`, `func_800F13C4`, `func_800F18FC`, `func_800F1DF4`, `func_800F1EA4`, `func_800F3214`, `func_800F3780` | `trig::normalize_degrees`, `vec3::{short_to_float, distance, set_xz_direction (was offset_along_yaw), add_assign, set}`, `scalar::fmod`, `angle::{pitch_and_yaw_between_points, yaw_between_points, yaw_of_xz_vector}`, `color::lerp_int_rgb`, `curve_lookup::evaluate` (was `curve_at`) | D |

Messages, checked one by one against the catalogue (the ids each hook
switches on and sends, read from the TUs): 0x0B `SHOT_END`, 0x0E
`POD_NODE_REACHED`, 0x1F `PRE_DRAW`, 0x29/0x2A `RESOURCES_ACQUIRED`/
`RESOURCES_RELEASED`, 0x2E `DIALOG_ENDED`, 0x2F `DIALOG_STEP`, 0x30
`DIALOG_CHOICE`, 0x32 `PLAYER_NOTICE`, 0x3D `AFTER_LOOP`, 0x3E `TOUCHED`,
0x40 `SHOT`, 0x49 `MAP_LOADED`, 0x52 `DIALOG_AIM_YOURSELF` (the plans'
`DIALOG_CAMERA`), 0x57 `DIALOG_FRAME_SHOT` (the plans' `DIALOG_SHOT`),
0x59 `AFTER_LOOP_ALTERNATE`, 0x77 `FIRST_PERSON_RAISED`, 0x91
`STOOD_ON_TALK` (the plans' `PLAYER_ON`; D-W5-5), 0x95 `ACTIVATED`, 0x96
`PLAYER_DIED`, 0x98 `QUIET_BLAST` (the plans' `QUIET`; sent to the egg's
shooter marker with `send_to_marker`), 0x99 `ANIMATION_TABLE`
(`ReplyRef::AnimationTable`). 0x07/0x08: the Pot o' Gold lid's own
`pot_o_gold::entrance::messages::{OPEN, CLOSE}` (P1-01); the two doors
that the trash can and the Pot o' Gold entrance build with the door
library (0x533, 0x409: `chdoor` entries in their descriptors) receive
`interactables::door::messages::{OPEN, CLOSE}` (5a-1, on main;
Q-PC10-2).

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
| C1 | `chmonsterinterior_entrypoint_0`, `chmonsterinterior_entrypoint_1`, `chmonsterinterior_entrypoint_2`, `chmonsterinterior_entrypoint_3`, `chmonsterinterior_entrypoint_4` | – | – | descriptors: single player (update C3, `follow_path`, standard draw, on-remove C5, first update C2, spawn hook, message C4); multiplayer (C14, `follow_path`, the draw C15, C5, first C13, message C16); three ulcers 0x452..0x454 (update C21, `follow_path`, `draw_with_message_setup`, handlers getter, empty on-remove C24, first C20, message C25) | – | the registry's rows | – |
| C2 | `func_8080003C_chmonsterinterior` (first update) | block, `kind_value` | no main player present → `mark_for_deletion`, return; score := 0; `sub_game::start(game, NONE)`; `sub_game::hide_timer(0)`; `kind_value` := 0 | – | main player or not | – | – |
| C3 | `func_808000BC_chmonsterinterior` (update) | state, block, `timer` | **3**: `show_counter(0xF7, score, 0)`; `timer_expired(kind_value)` → result := C11, `set_control_lock_at(main, 2, None)`, `send_interrupt_with_value(main, 0x5F, 0.0)`, state 4, return; else `count_down_repeating(timer, next_float_in(0.5, 1.0))` → roll `next_unit`: < 0.166666 → size 0, < 0.5 → 1, else 2; `defer_message(actor, size)`. **4**: `sub_game::all_players_ready` → `sub_game::frame_players(5, 1, 0)`, `start_dialog(result.dialog, result.options, None, 0xB3)`, state 5. **7**: `collected_state(jiggy)` → `set_control_lock_at(main, 2, None)`, result := (0xCEB, 0x46), state 4. Others nothing | **random**: per frame in state 3 one draw for the period, one roll when it fires | states; roll bands 0.166666, 0.5 | – | – |
| C4 | `func_808002D4_chmonsterinterior` (message hook) | block, state | `DIALOG_ENDED` → C7(high, low); `DIALOG_CHOICE` → C8, its result; `AFTER_LOOP` → C10(argument); `SHOT_END` argument 6 → `sub_game::close`, `send_interrupt(main, 0x62)`, `set_control_lock(main, 0)`, state 7, reply 4; other arguments reply 3; `MAP_LOADED` in state 1 only: an ending cutscene runs → `mark_for_deletion`; else `replace_progress_flag(0x370, 1)` was clear → `raise_first_person_on_arrival(main)`, `sub_game::run_shot(game, 0, 0x20, None)`, `show_map_intro_text(1)`; else `set_drone_on_arrival(main, None, 0)`, `send_interrupt(main, 0x8F)`, `send_interrupt(main, 0x63)`, `send_interrupt_with_word(main, 0x61, 0)`, `sub_game::frame_players(5, 1, 0)`, `start_dialog(0xCEC, 0x46)`, `set_control_lock(main, 2)`; then state 2. `FIRST_PERSON_RAISED` → `start_dialog(replay ? 0x181A : 0x17F2, 0x46)`, `set_control_lock(main, 2)`. `DIALOG_FRAME_SHOT` → `sub_game::show_intro`, its result. `AFTER_LOOP_ALTERNATE`: 0xCEC → C9, `sub_game::close`; 0xCEB → `sub_game::close`. Handled 1, others 0 | the halves `i16`; `DIALOG_FRAME_SHOT`'s high half unsigned | each message; argument 6 or not; state 1 or not | – | – |
| C5 | F-H2, ported by 5c-6 U1 (F-M32; the mapping row moves there, D-W5-86); `func_8080060C_chmonsterinterior` (on remove, both controllers) | block | F-H2 with the block's `sub_game` (thin hook `on_remove`) | – | – | – | – |
| C7 | `func_8080078C_chmonsterinterior` (dialog ended) | state, block | 0x17F2, 0x181A: answer > 0 → `sub_game::run_shot(game, 3, 0x20, None)`, `start_dialog(0x17F3, 0x44)`, `defer_message(actor, 0)`; else `start_dialog(0xCEC, 7)`; then `unlock_frontend_entry(0x6B)`. 0x17F3: `sub_game::frame_players(5, 1, 0)`, `start_dialog(0xCEC, 7)`. 0xCEB: `set_control_lock(main, 0)`, state 6; replay → answer > 0 `restart_replay_entry` else `leave_replay_entry`; else answer > 0 → `warp_to(0x123, 1)`, else `defer_alternate_message(actor, 0xCEB)`. 0xCEC: `defer_alternate_message(actor, 0xCEC)`. 0x17FA: `sub_game::run_shot(game, 6, 0x20, None)`, `spawn_collectible(jiggy, 1, …)`. 0x17F7, 0x1807, 0x1808, 0x1809: `start_dialog(0xCEB, 0x46)`. Others nothing | every `say` with no position and voice 0xB3; `defer_alternate_message` is `func_80108BD4` | the dialogs listed; answers ≤ 0, > 0; replay or not | – | – |
| C8 | `func_808009C0_chmonsterinterior` (dialog number) | score | 0x17F7 → score; 0x17F3 → 75; 0x1808, 0x181A → `record(RecordId(0x85))` widened sign-extended; others 0 | – | – | – | – |
| C9 | `func_8080068C_chmonsterinterior` (start the round) | state, `timer` | `release_players`; state 3; per player (count read per pass): single player `send_interrupt(i, 0x73)` then `send_interrupt_with_value(i, 0x5F, −1.0)`, multiplayer only the latter; `start_timer(kind_value, 60.0, 60)`; `enable_timer(kind_value, true)`; `timer` := 0.01; `set_theme_phase(0xC)` | the `i16` time local of the C is a literal | – | – | – |
| C10 | `func_80800A44_chmonsterinterior` (spawn an ulcer; 46 lines) | the controller, the new ulcer | sizes 0..2 only (others nothing): `in_multiplayer`; point: the game open → the controller's position, else `random_point_in_territory(territory_group − 1)` (**random**, 4b); y := the controller's y; `floor_height_near(point, 200, −200)` → y; **random** yaw `next_int_in(0, 359)`; `spawn_at_point(0x452 + size, point, yaw)`; on the ulcer: `partner` := the controller's marker, `kind_latch` := multiplayer, size, `kind_value` := the controller's, `kind_latch_2` := game open, `alternates` := not multiplayer; C12(ulcer, size) | **stop point**: the spawn converts the point (4a g2 C4); the stores after it stay after it (O9) | sizes −1, 0..2, 3; game open or not | – | – |
| C11 | `func_80800C38_chmonsterinterior` (round result) | score | `finish_round(&ROUND, score)` (jiggy `(0x2E, 1)`, record 0x85, target 75); the line's dialog: `Jiggy` 0x17FA, `Record` 0x17F7, `EqualsRecord` 0x1809, `BelowRecord` 0x1808, `TargetMissed` 0x1807, `Replay` 0xCEB; options `line.dialog_options()` | the options through a pointer in the C: returned (O6) | each line | – | – |
| C12 | `func_80800BC8_chmonsterinterior` (the ulcer's model) | the ulcer | `set_model(model of size)` from the multiplayer or the single-player row (`kind_latch` read) | – | sizes 0..2 | the table index | – |
| C13 | `func_80800DA4_chmonsterinterior` (multiplayer first update) | block | `place_players_at_props(10)`; `kind_value` := 5; `scoreboard::set_up(board)`; `scoreboard::add_card(board, CHARACTER_POINTS, 0, 1)` | – | – | – | – |
| C14 | `func_80800E0C_chmonsterinterior` (multiplayer update) | block, state, `timer` | `scoreboard::update(board)`; **1**: no screen effect and flag 0x6AD clear → `start_dialog(0xCEC, 7)`, state 2; **3**: `timer_expired(kind_value)` → C19; else `count_of_id(0x453) + count_of_id(0x452) + count_of_id(0x454)` (that order) < 5 → `count_down_repeating(timer, next_float_in(0.5, 1.0) / player_count)` → roll: < 0.25 → 0, < 0.6 → 1, else 2, `defer_message(actor, size)`; **4**: players ready → `sub_game::frame_players(5, 1, 0)`, `start_dialog(result.dialog, result.options)`, state 5 | **random** as C3; the division as `f32` | counts 4, 5; states | – | – |
| C15 | `func_8080101C_chmonsterinterior` (multiplayer draw) | block | `scoreboard::draw(board, list, 1)` | – | – | – | – |
| C16 | `func_80801050_chmonsterinterior` (multiplayer message hook) | – | `DIALOG_ENDED` → C17; `DIALOG_CHOICE` → C18, its result; `AFTER_LOOP` → C10(argument); `ACTIVATED` → `lock_players_with(0, 0)`, `set_layer_mesh_effects_enabled_except(0, 0, 0)`, then `(1, 0, 0)`. Handled 1, others 0 | – | each message | – | – |
| C17 | `func_80801114_chmonsterinterior` (multiplayer dialog ended) | state | 0xCEC → C9; 0x17F8, 0x17F9 → `release_players`, state 6, `leave_replay_entry`; others nothing | – | – | – | – |
| C18 | `func_80801180_chmonsterinterior` | winner | 0x17F8 → winner + 1; others 0 | – | – | – | – |
| C19 | `func_808011BC_chmonsterinterior` (multiplayer results) | block, state | F-H3(board, `CHARACTER_POINTS`) → `Some(k)`: winner := k, dialog 0x17F8; `None`: 0x17F9; `lock_players_with(0, 0)`; state 4; result := (dialog, 6) | as F-H3 | as F-H3 | – | – |
| C20 | `func_808013D0_chmonsterinterior` (ulcer's first update) | the ulcer, its blocks | `set_collision_scale(0.3)`; steer block word := 0; y −= 250; `tube_time` := 0.6; cruise speed := C26(size) (writes the top speed into the steering block); `timer` := C27(size); `set_scale(next_float_in(0.6, 0.8))`; `assign_territory_here(actor)` (`_subaddieDll_entrypoint_1`); `SteerResult::reset` (route entry 3); `acquire_route`; demonstration (`kind_latch_2`) → lifecycle bit 24 := 0, `timer` := 5.5; `play_in_channel(4, sounds_are_positional, position, appear sound)` | **random**: C26's draw, C27's draw, the scale (in that order) | sizes 0..2; demonstration or not | – | – |
| C21 | `func_808014E8_chmonsterinterior` (ulcer's update; 62 lines) | state, the blocks, `timer`, `target_yaw` | not state 4, `timer_expired(kind_value)` and not a demonstration → `set_collidable(false)`, state 4, `start_fade_out_and_delete`. **1**: F-H4 → state 2. **2**: `push_players_out_of_actor(position, 1.0)` (`func_8010C93C`); player-driven (bit 29) → `stick_strength_or_yaw(actor, &target_yaw, 3)` → factor, speed := top × 1.4, `turn_yaw(0.2, 8, 600)`, `move_actor_scaled(0x200025, factor)` (`func_8010C3A8`); else `is_turn_frame` → `steer(…, yaw, target_yaw, 400, 0x4802)`, block word := the result's block; `turn_randomly_unless_blocked(block word, 0x3F, 0.4, 20, 40)`; `turn_after_step(block word, 0.2, 4, 200)`; speed := `approach(speed, cruise, dt × 800)`; not a demonstration → `move_actor(0x325)` (`func_8010B990`); then `step_timer(timer)` → state 3, `tube_time` := 0.6, lifecycle bit 24 := 0. **3**: not `kind_latch_2` and `remap(tube_time, 0, 0.6, 1, 0)` > 0.3 → `play_in_channel(5, …, sink sound)`, `kind_latch_2` := true; F-H5 → `mark_for_deletion`. 4, others nothing | `target_yaw` passed by reference (O8: the joystick writes it) | states; the band at 0.3; bit 29 set or not | the steering block | – |
| C24 | `func_808017E8_chmonsterinterior` | – | nothing (the ulcer's on-remove slot) | – | – | – | – |
| C25 | `func_808017F0_chmonsterinterior` (ulcer's message hook) | – | `SHOT` → C28(argument's marker); `ANIMATION_TABLE` → reply `kind_latch` ? none : the TU's animation table (F3, Q-5c6-10); `PRE_DRAW`: latch → `apply_shared(actor, actor_id − 0x44B, argument)`, else `standard_pre_draw`; `RESOURCES_ACQUIRED` / `RELEASED`: latch → `acquire_shared(actor_id − 0x44B)` / `release_shared(…)`. Handled 1, others 0 | the shared slot is the actor id less 0x44B (7..9) | each message; latch or not | the reply reference | – |
| C26 | `func_80801ADC_chmonsterinterior` (speeds by size) | – | size 0, 1, 2: top speed (a code literal), then **random** `next_float_in` of the size's band; others −1.0 and no top speed | the C writes the top speed through a pointer before the draw: returned (O6; no stop point between) | sizes 0..2, others | – | – |
| C27 | `func_80801B7C_chmonsterinterior` (lifetime by size) | – | **random** `next_float_in` of the size's band; others −1.0 | – | sizes 0..2, others | – | – |
| C28 | `func_80801930_chmonsterinterior` (an ulcer is shot; 48 lines) | the controller's block | count := in_multiplayer ? 2 : **random** `next_int_in(6, 8)`; `add_emitter(count)`; player := `owner_of(egg)`; `model_centre(actor)`; `run_particle_script(emitter, point, point, 1.0, burst settings)`; `set_emitter_asset_type_from(emitter, sprite of size)`; `spawn(emitter, count)`; points := the size's points (ROM); in_multiplayer → `board.add_score(player, CHARACTER_POINTS, points)`, else score += points; `play_in_channel(1, sounds_are_positional, point, hit sound)`; `model_centre(actor)` again; `score_popup::queue(points, player, point, 1)`; `mark_for_deletion`; the egg's marker has an actor → `send_to_marker(egg, QUIET_BLAST, 0)` | the score sum wraps nowhere in reach (≤ 3 points a hit, 60 s) [A] | multiplayer or not | the board's slot | – |
| C29 | F-H4, ported by 5c-6 U1 (F-M34, D-W5-86); `func_80801C1C_chmonsterinterior` | the ulcer | F-H4 (§0.5) | the actor passed as a byte pointer in the C | – | – | – |
| C30 | F-H5, ported by 5c-6 U1 (F-M35, D-W5-86); `func_80801C78_chmonsterinterior` | the ulcer | F-H5 (§0.5) | as C29 | – | – | – |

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
    pub result: ResultDialog,  // +0x08, +0x0C (core `subsystems::minigame::round::ResultDialog`, D-W5-98)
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
| F3 | `chmonsterinterior_entrypoint_2`, `chmonsterinterior_entrypoint_3`, `chmonsterinterior_entrypoint_4` | `ulcer::fast_info`, `medium_info`, `slow_info` | ported | C1 | fixed |
| F4 | `func_8080003C_chmonsterinterior` | `first_update` | ported | C2 | fixed |
| F5 | `func_808000BC_chmonsterinterior` | `update` | ported | C3 | fixed |
| F6 | `func_808002D4_chmonsterinterior` | `on_message` | ported | C4 | fixed |
| F7 | `func_8080060C_chmonsterinterior` | `minigame::end_round_on_remove` (F-H2); hook `on_remove` | merged (§0.5) | C5 | fixed |
| F8 | `func_8080068C_chmonsterinterior` | `start_round` | ported | C9 | fixed |
| F9 | `func_8080078C_chmonsterinterior` | `dialog_ended(world, actor, dialog: i32, answer: i32)` | ported | C7 | fixed |
| F10 | `func_808009C0_chmonsterinterior` | `dialog_number(world, actor, dialog: i32, answer: i32) -> i32` | ported | C8 | fixed |
| F11 | `func_80800A44_chmonsterinterior` | `spawn_ulcer(world, controller, size: UlcerSize)` | ported | C10 | fixed |
| F12 | `func_80800C38_chmonsterinterior` | `round_result(world, actor) -> ResultDialog` | ported (over `finish_round`) | C11 | fixed |
| F13 | `func_80801050_chmonsterinterior` | `multiplayer::on_message` (module root by the mapping) | ported | C16 | fixed |
| F14 | `func_80800DA4_chmonsterinterior` | `multiplayer::first_update` | ported | C13 | fixed |
| F15 | `func_80800E0C_chmonsterinterior` | `multiplayer::update` | ported | C14 | fixed |
| F16 | `func_8080101C_chmonsterinterior` | `multiplayer::draw` | ported | C15 | fixed |
| F17 | `func_80801114_chmonsterinterior` | `multiplayer::dialog_ended` | ported | C17 | fixed |
| F18 | `func_80801180_chmonsterinterior` | `multiplayer::dialog_number -> i32` | ported | C18 | fixed |
| F19 | `func_808011BC_chmonsterinterior` | `multiplayer::results` (over F-H3) | ported | C19 | fixed |
| F20 | `func_80800BC8_chmonsterinterior` | `ulcer::set_model_of_size(world, ulcer, size: UlcerSize)` | ported | C12 | fixed |
| F21 | `func_808013D0_chmonsterinterior` | `ulcer::first_update` | ported | C20 | fixed |
| F22 | `func_808014E8_chmonsterinterior` | `ulcer::update`; helper `ulcer::run(world, actor)` (state 2) | ported, helper | C21 | fixed / preferred |
| F23 | `func_808017E8_chmonsterinterior` | `ulcer::on_remove` (empty) | ported | C24 | fixed |
| F24 | `func_808017F0_chmonsterinterior` | `ulcer::on_message` | ported | C25 | fixed |
| F25 | `func_80801930_chmonsterinterior` | `ulcer::shot(world, actor, egg: MarkerId)`; helper `burst(world, actor, count)` | ported, helper | C28 | fixed / preferred |
| F26 | `func_80801ADC_chmonsterinterior` | `ulcer::speed_of(world, size) -> UlcerSpeed` | ported | C26 | fixed |
| F27 | `func_80801B7C_chmonsterinterior` | `ulcer::lifetime_of(world, size) -> f32` | ported | C27 | fixed |
| F28 | `func_80801C1C_chmonsterinterior` | `minigame::rise_from_tube` (F-H4) | merged (§0.5) | C29 | fixed |
| F29 | `func_80801C78_chmonsterinterior` | `minigame::sink_into_tube` (F-H5) | merged (§0.5) | C30 | fixed |

31 originals: F3 holds three getters (29 rows). F13's module is the
mapping's (`chompas_belly`, not `::multiplayer`); the porter puts it in
`chompas_belly.rs` beside the single player's hook, named
`multiplayer_on_message`. Bundle `ChompasBellyWorld` over 5c-9's
`BalloonBurstWorld` traits plus `GroupStandins` and the steering (4a
g3). **Plan check 5c-10 (rule 19):** one narrow trait for the three
modules, `ChompasBellyServices: ActorWorld + ContentWorld + SubGameServices
+ ScoreboardServices + RoundServices + MinigameWorld + ScorePopupServices`,
with one method per S row of §0.8 the kinds reach (timers, frame time,
rng, session, music, progress, collectibles, the player's interrupts,
locks, presence and the drone, the multiplayer kit, `start_dialog`, the
route and the joystick, `defer_message`, `defer_alternate_message`,
`random_point_in_territory`, `floor_height_near`, `ending_cutscene_runs`,
`main_transition_active`, the layers' mesh effects, the moves and the
push, the shared draw (`apply_shared`, `acquire_shared`,
`release_shared`), particles, sounds, the counter, the intro text).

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
`random_point_in_territory` (`func_800CD08C`, 4b), `floor_height_near`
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
- **Q-PC10-1 (plan check 5c-10; also twinkly_packing, 5c-9).** The home of
  `ResultDialog`: 5c-9's `balloon_burst.md` declares it (T-H1), 5c-6's API
  does not list it. Recommended: core, beside `RoundLine`.
  **Answered (provisional, D-W5-98, 2026-12-22):** core `subsystems::minigame::round`,
  beside `RoundLine`, as `ResultDialog { dialog: DialogId, options: i32 }`;
  5c-6 U1 adds it, else its first user (D-W5-78).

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
  `RoundRules` / `finish_round`, `RecordId`; `ResultDialog` (T-H1; core
  `subsystems::minigame::round`, D-W5-98); 5c-9's F-H2, F-H3; this group's F-H4, F-H5 (`shell_demand.rs`);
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
