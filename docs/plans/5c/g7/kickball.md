# Plan: `bt_game_content::subsystems::minigame::kickball` (from `su/kickball.c`; decomp `dd255b2`)

> **Plan check 5c-7 (2026-12-22):** aligned to main `29b3c97` and to 5c-6's checked API (`PC_5c-6.md` §8, D-W5-83/-84). The heading names this unit's TU only (`su/kickball.c`, 21 functions); the group's other TUs are the units of §0.1 (the old heading made the tool count all 162 here). Main's names for every callee the group names: §0.7, paragraph "Main's names (plan check 5c-7)"; the flag views §0.4 and the messages §0.5 are main's. Bounds: narrow services traits (§0.3). Record: `claude-workspace/wave5/coord/plancheck/PC_5c-7.md`.

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `BIND_CONTROLLER` → `Message::POSSESSED` (1). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name. Lifecycle bit 24 means "may be possessed"; its only reader is Bottles' revenge (Q-63-4). 6-3's porter renames `lifecycle_bit_24` / `set_lifecycle_bit_24` to `possessable` / `set_possessable` at every call site; until then the live name is used.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **PROGRESS NOTE of group 5c-7 (keep current; a resumed run starts here)**
>
> - **Answers applied (2026-12-12):** Q-5c7-1..10 (`QUESTIONS_W5.md`
>   P1-02, P1-05, P1-12, P1-13, P1-14, P1-17, P2-22, P2-30, P2-34; P1-03's
>   0x0E, P4-09's 0x01); each §11 question carries its `Answered` line;
>   the scratch crate follows (`ButtonHistory` in the kicker's block).
>   Open: none of the group's own; 0x01 is `Message::POSSESSED` on main
>   (the 2026-12-19 erratum, P1-01/Q-63-1).
> - **Plan check 5c-7 (2026-12-22):** tool fixes (headings, §2 names
>   written out), alignment to main and to 5c-6 §8; record
>   `wave5/coord/plancheck/PC_5c-7.md`. Porting order: U1, U4, U2, U3
>   (§0.1; Q-PC7-1..4 answered provisionally, D-W5-93, in §11).
> - **State (2026-11-22, run 3): DONE.** All four unit plans written
>   (`kickball.md`, `kickball_controllers.md`, `kickball_balls.md`,
>   `kickball_kickers.md`). Run 3 also merged the kickers' wander (a 42nd
>   pair, §0.2 (c); counts updated). The scratch crate `workers/p5/g5c7`
>   passes `cargo check` with all declarations. The group report (last
>   section of this file) is final; its counts are checked against the
>   unit plans.
> - Read in full: the three TUs (every function), their mapping entries
>   (`workers/p5/g5c7/out/tus.txt`), the stage F record, 5-0's interface
>   plan, 5c-6's `minigame.md`, `scoreboard.md`, the documents of the
>   brief's §3 (ARCHITECTURE §4.12 to §4.19 and the decision log,
>   PORTING_GUIDE §3, §6.1 to §6.8, §7, §8, VERIFICATION §3 and §4,
>   REVIEW_CRITERIA §4 and §5, QUESTIONS_W4_W5), 5c-5's §0 of
>   `jolly_roger.md` (conventions, flag views, messages, `dialog_shot`) and
>   its `mayahem_hosts.md` rows of the kickball coach; the callees' rows of
>   4a to 4d and of the wave-5 plans (`out/where.txt`, `out/names.txt`,
>   `out/names2.txt`).
> - The twins compared function by function (`tools/pairs.py`,
>   `out/pairs.txt`, `out/difs.txt`, `out/difs2.txt`): §0.2.
> - Nothing left in scope.

## 0. The group (5c-7, kickball)

162 functions in three TUs, about 5,350 lines: the rules of kickball
(`su/kickball.c`) and its two games, Mayahem Temple's (`ch/stoneballcontrol.c`,
Stony's game) and Hailfire Peaks' Colosseum (`ch/collballcontrol.c`). Each
game has a controller (the match), three ball kinds and a kicker kind. Every
function is read. This section holds what all four units share; each
unit's plan refers to it.

### 0.1 The cut

| Unit (plan) | Modules (mapping targets) | Originals | Lines (C) |
|---|---|---|---|
| `kickball.md` (this) | `kickball` (`su/kickball.c`, 21) | 21 | 501 |
| `kickball_controllers.md` | `kickball::mayan` (21), `kickball::colosseum` (29); the shared `kickball::controller` | 50 | 1,770 |
| `kickball_balls.md` | `kickball::mayan::ball` (26), `kickball::colosseum::ball` (25); the shared `kickball::ball` | 51 | 1,690 |
| `kickball_kickers.md` | `kickball::mayan::kicker` (24), `kickball::colosseum::kicker` (16); the shared `kickball::kicker` | 40 | 1,390 |

Sum 162. **Porting counts (plan check 5c-7):** the rows above are the
mapping's targets; a unit ports the functions it declares, so U2 ports 43
originals (its 50 rows less the 8 Colosseum kicker rows, plus the Mayan
blast of `mayan::ball`), U3 50 (its 51 less the Mayan blast), U4 48 (its
40 plus the 8 Colosseum kicker rows). When P2-34's move of the 84 merged
rows (W-18) is made, each unit moves (D-W5-93, Q-PC7-3) the rows of the shared functions it
declares, in its own commit, and the tool's counts become 21, 43, 50, 48.
Order (D-W5-93, Q-PC7-4): U1, then U4, U2, U3 (U4 needs only U1 and `ball::states`, U2 calls
U4's `kicker::{set_state, knock, set_slot}`, U3 calls U2's `blast` and
U4's `slot_of`; whichever of U3 and U4 lands first adds `kickball/ball.rs`
with only `pub mod states`, D-W5-78). The cut follows the kinds: the controller, the ball and the
kicker of both games, so that each shared function sits in the unit of the
twins that share it. Every original has its row in the unit of its mapping
target; where a shared function's two originals have targets in two units
(the mapping keeps the Colosseum's kicker speeds, knock and slot functions
with its controller and the Mayan blast with its ball, Q-5c7-3), the row
of the other unit points to the plan that declares the function.

All modules are `bt_game_content::subsystems::minigame::kickball…` (the
mapping's `bt_game::subsystems::minigame::kickball…`, D-14: content; the
brief's crate slot). `su/kickball.c` is called only by the two games, so
its functions are content calling content (K4: direct calls).

### 0.2 The twins (5-0 N-10, widened: Q-5c7-1, decided by P1-14)

Decided (P1-14): every pair below is one function in
`kickball::{controller, ball, kicker}` with both aliases, tested against
both originals; the kickers' updates are shared steps with two short
heads; 5-0 N-10 is updated to say so (part A).


5-0 N-10 says: copies that differ, `kickball::{colosseum, mayan}` over
`kickball`, "the nine shared functions move into the common module" (the
coarse survey's nine pairs). The group compared all 71 Mayan functions
with the 70 of the Colosseum token by token (`tools/pairs.py`: local names,
overlay symbols and the overlay's own data symbols abstracted; a second
pass with the literals abstracted too; the differing tokens listed for
every pair): **42 pairs** are one function, not nine (41 by the token
passes; the kickers' wander by reading, its tokens differ only in the
field access and the order of one sum).

| Class | Pairs (Mayan / Colosseum) | Form |
|---|---|---|
| (a) the same statements and literals; only the overlay's own ROM tables and its own twin functions differ | the kicker speeds `80800040`, `80800070`, `8080009C`, `808000C8`, `808000F4` (both TUs the same addresses); `80800114` / `80800114`; `80800130` / `80800138`; `80800B4C` / `8080324C`; `80800D20` / `80800B5C`; `80800DB4` / `80800BF0`; `80800EBC` / `80800CF8`; `8080120C` / `80801038`; `808012E0` / `808010B8`; `80801320` / `808010F8`; `80801734` / `80801500`; `808017AC` / `80801578`; `80801808` / `808015D4`; `80801B00` / `80801920`; `80802418` / `808020F4`; `80802588` / `80802264`; `80802614` / `808022F0`; `80802648` / `80802324`; `80802F14` / `80802A50`; `entrypoint_1` / `entrypoint_1`; `8080367C` / `80803208`; `808036C0` / `80803420`; `8080419C` / `80803EF4`; `808047E8` / `808044F4`; `80804D40` / `80804A48`; `80804DA0` / `80804AA8` (30) | one function, both aliases (5-0 §6, PORTING_GUIDE §6.7); the tables are rows of `KickballData` by `Game` (R-rows) |
| (b) the same statements up to code literals (texts, ids, map, music, chances, one compared value) | `80800F24` / `80800D60`, `80801944` / `80801764`, `80802C30` / `80802764` (three of N-10's nine); `808024F8` / `808021D4`; `80803148` / `80802CE0`; `80803FF4` / `80803D54`; `80804218` / `80803F70`; `80804810` / `8080451C`; the controller's update `8080079C` / `808006FC` (the Mayan's state-1 arm is its own function `80800144`, the Colosseum's is inline: the same statements) (9) | R-param: one function over `&KickballGame` (5-0 §6) |
| (c) a difference that is not observable | `80800000` / `80800000` (the Mayan returns the dialog's result, no caller reads it); `80804B60` / `8080486C` (a sum into a third vector versus the add in place: the same values); `80800BCC` / `808032CC` (the kickers' wander: the target through the data block's array versus its offsets, the random term added before or after the rotation: the same values) (3) | one function (PORTING_GUIDE §6.7) |

The declarations differ in K&R versus prototype form and in the pointer
types of arguments in several pairs of (a); none of these is a register
hand-over (each argument is passed; checked per pair).

The rest differ and stay separate (copies that differ): the controllers'
message hooks, match ends, first updates, spawns, placement, quotas and
counts (the Colosseum has big balls, a temple-less field and lower scores
win); the balls' first updates, updates, goal tests and scores, the bumps
(radius and the sound callee), the kick (the sound callee); the kickers'
aim pick, push, first update. The kickers' updates differ in one
call of 1,659 tokens (the Mayan writes the state number where the
Colosseum calls its state setter): they share every other step as
functions of the common module and keep their own chase head (R-lib,
Q-5c7-2). The descriptor getters stay per kind (K2).

The shared functions carry every alias (5-0 §6: "the shared function
carries all aliases"); a hook slot gets a thin per-game hook that passes
`&mayan::GAME` or `&colosseum::GAME` (5-0 §6's form), without an alias.

### 0.3 Conventions (5-0 §3 applied; as 5c-5 §0.2)

- **Kinds** (K2): per kind `<kind>_entry()` and `<kind>_info()` (the alias
  is the overlay's getter). Standard hook values: the spawn hook
  `construct_from_argument` (`func_80107C2C`), the alternative update
  `follow_path` (`func_80105834`), the controllers' empty draw
  (`func_8010A730`).
- **Hooks** (K3, K5): `fn name<W: <Bound>>(world: &mut W, actor:
  ActorIndex, …)`. Bounds (plan check 5c-7, rule 19a and the erratum of
  2026-12-20): narrow services traits instead of the bundles:
  `KickballServices` (U1; was `RulesWorld`),
  `KickballControllerServices: KickballServices + ScoreboardServices`
  (U2; was `ControllerWorld`), `KickballBallServices` (U3) and
  `KickerServices` (U4) (both were `ControllerWorld`/`KickerWorld`), each
  over `KickballServices` and the bounds of the shared functions it calls.
  A callee inside the bound is called directly; the others are methods
  (one line each, the port item and its bound; an existing trait's method
  keeps its name and signature). Locals are read
  into Rust locals, the calls made, stores written back; a store the
  original makes before a call that can stop stays before it.
- **State numbers** (Q-5-9 (a)): `AnimationIndex` constants of each kind's
  `states` module; a `match` over the state ends with a do-nothing arm.
  The controllers, the balls and the kickers also write the state number
  directly (the territory bits, without the animation) where the C does:
  `set_kind_state` (5-0's raw write), not `start_animation`.
- **Blocks** (K1): the controller's data block 0 is `Match` (T7, both
  games: the two TUs' views lay it out alike); the balls' `BallState`
  (U3), the kickers' `KickerState` (U4); the local block of the balls and
  the kickers is main's `subsystems::physics::steps::Motion` (T8; D-W5-60:
  no kind-local copy; `anchor` is the target, `velocity` the step,
  `vertical` the kicker's turn, through private views; whichever unit lands
  first adds `impl KindState for Motion`, D-W5-78).
- **Data** (K6): `KickballData` (T12) in `Content::minigames.kickball`;
  no initialised variable of the three TUs is written by the code. No
  values of initialised data in the plans.
- **Integers in floats** (T26): none in this group.
- **Literals** (PORTING_GUIDE §8; homes by 5-0 §4.3, plan check 5c-7):
  game flags beside `GameFlag` (0x65A is main's `GameFlag::KICKBALL_NO_JUMP`,
  which U2 renames `KICKBALL_RUNNING`, D-W5-93; 0x6AD is
  `ui::intro_text::SHOWING_FLAG`;
  the others are new, the header has no names); the ball and kicker ids,
  which other kinds spawn and search, in `bt_game_content::actor_ids`; the
  maps as `MapId` constants with the `maps.h` names (`MT_KICKBALL_STADIUM`,
  `MT_KICKBALL_1` …; none of the nine is on main); dialog texts as
  `DialogId` constants of the module (D-W5-84; `kit::talk::start_dialog`
  takes the `u32`, `.0`); records as `RecordId` (5c-6 U1); music,
  HUD items and sounds as module constants.

### 0.4 Flag views (R-bit, L1; Q-5c6-7 (a), Q-5c7-4, P1-17)

Each bit or range below is one accessor of main's flag table
(`actors/framework/flags.rs`); the views in the table are this group's
private wrappers over them. **Main's names (plan check 5c-7; framework
deciders keep theirs, D-W5-8, -87):** lifecycle bit 31 `blocks_routes`
(`kit::route`), bit 29 `player_driven` (`kit::chase`, `kit::joy`), bits
28..27 `controller` / `set_controller`, bit 24 `lifecycle_bit_24` (6-3
renames it `possessable`), bit 20 `kind_latch`, bit 19 `kind_latch_2`;
ids `kind_value`, `actor_id`; behaviour bit 17 `in_snapshot` (the snapshot
decides on it; was `behaviour_bit_17`); presentation 23..20 `kind_index`;
activity bit 12 `drawn_this_frame` (was `frame_flag()`); the state number
`TerritoryFlags::kind_state` / `set_kind_state`.

| Where | Bits | View | Kind | Units |
|---|---|---|---|---|
| lifecycle +0x64 | 31 | `started()` (set by the first update; read by no function of the group) | kicker | U4 |
| | 29 | `controlled()`: a player's controller drives it | kicker | U4 |
| | 28..27 | `controller_index()` | kicker | U4 |
| | 24 | `third_slot()` (set with the slot) | kicker | U4 |
| | 20 | `kind_latch` (P3-19): `talking()` (controller), `kick_requested()` (kicker) | both | U2, U3, U4 |
| | 19 | `kind_latch_2` (P1-17; 5c-5 D1's `kind_flag_19`): `played_before()` (controller), `big()` (Colosseum ball) | both | U2, U3 |
| ids +0x6C | 8..0 | `kind_value` (P3-19): the kicker's slot | kicker | U1, U4 |
| | 20..9 | `actor_id()` (F) | balls | U2 (the counts) |
| territory +0x70 | 15..10 | the state number | all | all |
| behaviour +0x74 | 17 | main's `in_snapshot` (the ball's first update clears it: `set_in_snapshot(false)`) | balls | U3, Q-5c7-4 |
| presentation +0x78 | 23..20 | `kind_index` (P3-19): `shot_phase()` (controller) | controller | U2 |
| activity +0x7C | 12 | `drawn_this_frame` (F) | kicker draw, balls | U1, U3 |
| actor +0x3C | – | `partner` (Q-5-5): the controller's marker (balls, kickers) | balls, kickers | all |
| actor +0x58 | – | `timer` (T25): the controller's exit pause, the kicker's kick strength | both | U2, U4 |
| actor +0x50, +0x54 | – | `target_pitch` (the ball: its squared speed; the kicker: the kick phase), `target_yaw` | balls, kickers | U3, U4 |
| actor +0x9B | – | the alpha (`kit::fade`'s) | balls | U1, U3 |
| marker +0x24 | 31..22 | the marker kind (4a group 2) | balls | U3 |

### 0.5 Messages (P2-18; the senders' names)

| Id | Name | Owner | Notes |
|---|---|---|---|
| 0x01 | `Message::POSSESSED` (on main's catalogue; the 2026-12-19 erratum, P1-01, Q-63-1; was the provisional `kicker::messages::BIND_CONTROLLER`) | 6-3 (Bottles' revenge, `ch/evilspirit.c`, the only sender) | the kickers bind their reader to the controller in their bits 28..27 (U4) |
| 0x0B | `SHOT_END` | 5a-1 | the controllers: the opening shot ended (phase 2), reply 3 |
| 0x0E | `Message::POD_NODE_REACHED` (on main's catalogue; P1-03; not 5c-5's `SHOT_STEP`) | the pod | the controllers: the pod's node-camera step; the stage's line at a mark |
| 0x2E | `DIALOG_ENDED` | 4a g3 | the dialog in the high half, the answer in the low half (read as two `i16`) |
| 0x30 | `DIALOG_CHOICE` | 4a g3 | the result dialog's queries (the winner, the record) |
| 0x3D | `AFTER_LOOP` | 4a g2 | `defer_message`'s delivery: spawn a ball of the argument's kind |
| 0x49 | `MAP_LOADED` (P1-02) | 4a g2 (N47) | the controllers: start the opening shot (sent per actor after the automatic spawns, the cutscene id as argument) |

### 0.6 What the group shares with its sub-wave

- **5c-5's `dialog_shot` (§0.5 of `jolly_roger.md`, Q-5c2-1):** not used.
  The controllers talk with `kit::talk` at their own position through a
  two-line helper of their own (`controller::say`, the two TUs' copies
  merged) and frame the opening with the pod's node camera directly
  (`main_enter_pod_with_node_camera`, `main_release_pod`,
  `main_node_camera_passed`); no `DIALOG_SHOT` or dialog-camera calls.
  The phase they keep is the opening shot's (presentation bits), not a
  `ShotPhase`.
- **5c-6's shell** (as checked, `PC_5c-6.md` §8, D-W5-83): the match end
  calls `MinigameWorld::submit_record(order: RecordOrder, record:
  RecordId, value: i32) -> RecordResult` and `record(record: RecordId) ->
  i16` (5c-6 U1; main's `MinigameWorld` moves to `subsystems::minigame`)
  and, in the Colosseum, `MinigameWorld::set_tournament_ascending(value:
  u32)` (F-M30 = F-M24, P1-05); the ranking is the scoreboard's
  `scoreboard::rank<W: ScoreboardServices>(world, scores: &[i32; 4],
  count: usize, ascending: bool) -> Ranking` (5c-6 U3,
  `sumultiscore_entrypoint_2`; was `MinigameWorld::rank_scores`), called
  directly, `ScoreboardServices` a supertrait of U2's services trait;
  `Ranking { places: [Place; 4], winner: Option<usize> }`. No `SubGame`,
  no `finish_round` (kickball's end is its own).
- **5c-5's kickball coach and stadium guard** (`mayahem_hosts.md`): no
  call between them and this group; flag 0x65A ("kickball runs", set by
  both controllers) is this group's write: main's
  `GameFlag::KICKBALL_NO_JUMP` (the stony's jump reads it), which
  `kickball_controllers.md` renames `GameFlag::KICKBALL_RUNNING` with
  `stony.rs` (D-W5-93, Q-PC7-1).

### 0.7 Demand of the group (R-up)

| Item | Original | Owner | Planned as |
|---|---|---|---|
| D1 | `func_800CEB54` | 4b g2 (timers) | `TimerWorld::timer_left_below(timer, seconds)` (provisional) |
| D2 | `func_800F5D70` | 4c (player physics) | `PlayerWorld::velocity_of(player)` (provisional) |
| D3 | `_subaddiefind_entrypoint_0`, `_6`, `_subaddiejoy_entrypoint_3`, `_subaddiemulti_entrypoint_4` | 4a g3 (Q-5b6-5) | `kit::find_nearest`, `find_all_of_ids`, `stick_speed`, `multi_start` (provisional) |
| D4 | `func_800AA200` | 5c-6 | `MinigameWorld::set_tournament_ascending` (decided, P1-05: 5c-6 adds it) |
| D5 | the input reader `func_800BD0DC`, `BD09C`, `BD268`, `BD28C`, `BD2D0`, `BCFC4`, `BCD78`, `BD030` | 4c (`ButtonHistory`, D-20) | a `ButtonHistory` value in the kicker's block, the calls its methods; no `ReaderWorld` (P2-30, Q-5c7-10) |
| D6 | lifecycle bits 31, 29, 28..27, 24; behaviour bit 17 | 4a's flag table (P1-17; wave-4 change: work item W-3) | neutral accessors by position, private views (§0.4, Q-5c7-4) |
| D7 | `func_800138D0` | lower (5-0 §5) | `blend_wave(phase)` (the mapping's open question names it the texture blend) |

**Main's names (plan check 5c-7).** D1 to D3, D5 to D7 are on main; D4
comes with 5c-6 U1:

- D1 `timers::timer_crossed_time(world, slot: TimerSlot, threshold: f32)
  -> bool` (the time went below the threshold in this step; was
  `timer_left_below`); D2 `PartyWorld::velocity_of(player) -> Vec3`; D3
  `kit::find::nearest_to_point(framework, point, id: Option<ActorId>,
  excluded_state: Option<u32>) -> Nearest` (was `find_nearest`),
  `kit::find::actors_of_ids(framework, ids: &[i16], limit) ->
  Vec<ActorIndex>` (was `find_all_of_ids`), `kit::joy::steer_by_stick(world,
  actor) -> f32` (was `stick_speed`), `kit::multi::fix_cameras(world, place)`
  (was `multi_start`); D4 5c-6 U1's `MinigameWorld::set_tournament_ascending`;
  D5 `bt_input::mapping::ButtonHistory` (`new`, `free`, `set_controller`,
  `set_mode(HistoryMode::Live)`, `update`, `just_released`, `just_pressed`,
  `state_duration`); D6 §0.4; D7 `bt_core::math::trig::cos_degrees` (the
  blend is the cosine of the phase; `blend_wave` is dropped).
- The model draw (U1, U3): `ModelRenderWorld::{set_render_mode,
  set_pre_draw_hook, set_env_alpha, set_part_selector (was
  set_model_option), draw_model}`; `model::model_of(world, marker)`;
  `model_draw::{standard_pre_draw, set_standard_draw}`;
  `metrics::prepare_model_override`; the model points
  `EngineWorld::model_points(handle).get(index)` (`func_800DBEFC`, was
  `model_point`); the last draw's visibility a services method
  `model_draw_result(&mut self) -> i32` (`func_800DF350`, the name of the
  weather's environments).
- Animation and turning: `playback::{play_animation, start_animation,
  has_passed, set_duration, animation_id}`; the controller through
  `animation::pool::of_actor_mut` (`set_animation_index`, `start`,
  `set_playback_type`); `rotation::yaw_towards(actor, target)`,
  `Rotation::turn_yaw_by(max_step)` ("turn n", `func_80102B2C`),
  `Rotation::facing_target(tolerance)`; `bt_core::math::angle::
  yaw_between_points` (`func_800F1DF4`, was `lower::yaw_towards`);
  `normalize_degrees`, `sin_cos_degrees` (`SinCos`, was `sin_deg`/`cos_deg`).
- Numbers: `EngineWorld::rng_mut()`'s `next_float_in` (was `random_in`),
  `next_unit` (`random_unit`), `next_int_in` (`random_int_in`), `chance`;
  `EngineWorld::frame_time()`, `bt_core::time::step_timer`;
  `scalar::remap_clamped`, `float::{truncate_to_i32, truncate_to_u32}`,
  `vec3::{set_xz_direction_keep_y, length, …}`, `geometry::{is_point_in_sphere,
  is_point_in_circle_xz}`.
- World and blocks: `local::{block, block_mut, set_block}` (R-local),
  `ManagerWorld::current_map`, `map_query::map_ray_hit`,
  `GridWorld::{cubes_around, cubes_around_and_outside}` with
  `CubeProps::in_range` (was `markers_around`), the actor of a marker a
  services method `actor_of_marker(&mut self, marker) -> ActorIndex`
  (`func_80106790`, 5a's switch and breakables name; was `actor_of`),
  `spawn::{spawn_at_actor, defer_message, construct_from_argument}`,
  `markers::set_collidable`, `Framework::mark_for_deletion`,
  `paths::follower::follow_path`, `draw::draw_nothing` (`func_8010A730`).
- Player: `PlayerWorld::{player_position_of, place, set_rotation,
  set_control_lock, is_stable, attack_on, push_main_player_out_of_sphere}`,
  `main_player::main_player_has_transformation_in` ("not a Stony"),
  `StateMachineWorld::send_interrupt(player, InterruptId::STONY_KICKED)`
  (0x38), `requests::push_from_point(world, player, kind, point)` (was
  `push_from`), `ControlMaskStack::{push, pop}` (was
  `push_control_mask`/`pop_control_mask`), `PlayerAttach::{attach,
  detach}`, `attach::send_attach_event`, `SessionWorld::player_count`.
- Sounds, effects, HUD: `kit::audio::play_one_shot`;
  `SoundWorld::play_packed_positional_sound(packed, position, distances)`
  (`func_800C4140`, PS-2; was `play_packed_at`); the music mode a services
  method `set_theme_phase(&mut self, phase: u32)` (`func_800FDC28`, the
  name of jinjo's and 5c-6's services); `MusicWorld::start_track_if_free`
  (the jingles); `EffectsWorld::spawn_debris(DebrisBurst)` (was
  `spawn_dust_cloud`); `ParticleWorld::{run_particle_script,
  spawn_particles, create_from_script}`; the emitter's asset type a
  services method `set_emitter_asset_type_from(&mut self, emitter:
  EmitterId, sprite: u16)` (`func_800BA670`; `subsystems::effects`' name,
  D-W5-93, Q-PC7-2);
  `Actor::start_fade_out_and_delete` (`kit::fade`); the counters
  `Counters::{set_style, set_now}` (`hud_mut().counters`),
  `ui::{set_counter, flash_counter}`.
- Session, camera, dialog, timers, progress: `SessionWorld::{in_replay_mode,
  leave_replay_entry, restart_replay_entry}`; `pod::{main_release_pod,
  main_enter_pod_with_node_camera, main_node_camera_passed(world, mark)}`,
  `camera::facades::fix_main_camera`; `kit::talk::start_dialog(world,
  owner, dialog: u32, options, camera_target: &Vec3, argument: i16) -> u32`
  (was `kit::talk`; D-W5-67: `Option<&Vec3>` once 5b-5 U5 lands);
  `ui::intro_text::{show_intro_text, show_map_intro_text}`;
  `goto::warp_to(world, map, exit)`; `timers::{start_timer, enable_timer,
  timer_expired}`; `ProgressWorld::{progress_flag, set_progress_flag,
  store_progress_flag(flag, value: i32), replace_progress_flag}`;
  `collectibles::registry::is_spawned`.

### 0.8 The group's questions

Q-5c7-1 to Q-5c7-6 are in §11 of this plan; the units continue the
numbers: Q-5c7-7, Q-5c7-8 (`kickball_controllers.md`), Q-5c7-9
(`kickball_balls.md`), Q-5c7-10 (`kickball_kickers.md`).

## 1. Summary

The rules of kickball, shared by both games: the controller's block
(`Match`: slots, kickers, scores, holding, stage), the stage of the map,
the goals' points, the pitch's walls, the scores and their sounds, the
HUD, the start points and yaws, the pushing apart of two balls, the
kickers' turn and walk animation, and the draws of the balls and the
kickers with their shadow. 21 functions, all ported; no merges (the twins'
merges are U2 to U4's).

## 2. Contract table

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_sukickball` | r the partner's model | `set_render_mode(3)`, `draw_model(position, the ROM rotation, scale, no pivot, model_of(partner))` | none | – | – | partner set (the spawner writes it) [O5: a missing partner panics] | gfx stand-in (I19) | – |
| C2 | `sukickball_entrypoint_0` (draw) | r block 0's phase, w block 0's model point; r alpha, rotation x and z, partner | `set_pre_draw_hook`, `cos_degrees(phase)` (D7); pass 1 when the blend is at least the code's first bound: option (3,1), env alpha, `draw_model`, visible → `model_point(4)`; pass 2 below the second bound: option (3,2), env alpha `alpha − blend`, the same with point 5; visible → C1 at the position lowered, scale 0.4 | the float-to-`i32` of the blend (`truncate_to_i32`) | the blend as `i32`, its absolute value; the second alpha as `i32` (negative when the blend exceeds the alpha) | the absolute value of `i32::MIN` stays negative (`wrapping_abs`) | – | gfx stand-in | the rotation template's read (all three axes are written before use) |
| C3 | `sukickball_entrypoint_1` (draw) | r ids nine bits (slot), activity bit 12, partner | `set_model_option(1, colours[slot])`, the standard draw, bit 12 → C1 at the position, scale 0.5 | none | – | – | slot below the table's length [O5: `set_slot` writes 0 to 3; data-driven: the table is ROM content, out of range panics (E)] | gfx | – |
| C4 | `sukickball_entrypoint_2` | r the local speed, the animation id; r/w block 0's footstep cooldown | speed above 0.5: idle playing → switch to walk and restart; duration `remap_clamped(speed, slow, fast, 1.0, 0.5)`; else not idle → idle, duration 8, restart; cooldown ≤ 0 and (`has_passed(0.5)` or else `has_passed(0.0)`) → the footstep at the position, cooldown 1 | none | the footstep's packed sound and range words | – | – | – | – |
| C5 | `sukickball_entrypoint_3` | – | `current_map` | none | – | – | maps: the five stages, others `ROUND_1` | – | – |
| C6 | `sukickball_entrypoint_4` | r/w the point | per goal: the line's coordinate; the other axis outside the mouth → `next_float_in(±mouth)` | none | – | – | goals 0 to 3; another goal leaves the point | point in/out (I21) | – |
| C7 | `sukickball_entrypoint_5` | r/w position, r/w `previous` | `map_ray_hit(previous → position, mask, radius)`: hit → the push (difference, projection on the normal, flat, length 5) added, `previous` := position, 1; else the four walls with the goal mouths (the code's bounds, one of them 690 where the others are 696), clamped → position := `previous` | none | – | – | – | `previous` in/out | – |
| C8, C9 | `sukickball_entrypoint_6`, `sukickball_entrypoint_7` | r `slot_kinds[slot]` | – | none | – | – | slot 0 to 3 [O5: callers loop below 4 or the team count] | – | – |
| C10 | `sukickball_entrypoint_8` | r `kickers[slot]` | – | none | the word as a marker | – | slot 0 to 3 (the controller asks slot stage + 1) | – | – |
| C11 | `sukickball_entrypoint_9` | r state number, stage; r/w scores, the sound cooldowns | only in `PLAYING`: the event's points (+2, +4, −1 and −2 clamped at 0; `BURST` nothing); the sound: team 0 outside multiplayer, or in multiplayer `chance(0.5)`, picks the good or the bad one; the sound when its cooldown ≤ 0, cooldown 1 | none | the scores as `i32` (`+=` cannot wrap for real scores: plain `+` panics in debug: `wrapping_add`) | the score's add (`wrapping_add`) | team 0 to 3; events 1 to 5, others nothing | – | – |
| C12 to C14 | `sukickball_entrypoint_10`, `sukickball_entrypoint_11`, `sukickball_entrypoint_12` | w/r `holding[slot]` | – | none | the stored byte (`as u8`) | – | slot 0 to 3 | – | – |
| C15 | `sukickball_entrypoint_13` | r/w both points | within the radius: the copies, equal x and z → `next_float_in(±5)` twice on `b`; the difference set to the radius times 1.1; `b` := old `a` − difference, `a` := old `b` + difference; the heights restored; 1; else 0 | none | – | – | – | both points in/out | the difference's ROM template (all three written) |
| C16 | `sukickball_entrypoint_14` | w target yaw; r the local target, state, slot | `yaw_towards` (4a's row [D]); state `FACE` → C17; not facing within 8 → turn by 8 | none | – | – | – | – | – |
| C17 | `sukickball_entrypoint_15` | – | ROM row | none | – | – | slot below the table's length [O5, E] | – | – |
| C18 | `sukickball_entrypoint_16` | w the point | per goal | none | – | – | goals 0 to 3, another leaves the point | point out | – |
| C19 | `sukickball_entrypoint_17` [D: declared `s32`, no `return`; no caller reads it] | r stage, slot kinds | not `TEMPLE`: for slots 0 to 3, player slots → C18, `place(player, point)` | none | – | – | – | – | – |
| C20 | `sukickball_entrypoint_18` | r stage | the first item's style by stage (rounds one style, multiplayer another, the temple none); the three others' styles (`Counters::set_style`) | none | – | – | – | – | – |
| C21 | `sukickball_entrypoint_19` | r scores, winners, `scores_shown`; w `scores_shown` | for each of `count` items: not shown yet → `Counters::set_now(item, 0)`, else `ui::set_counter(world, item, score, 0)`; flash and a winner → `ui::flash_counter(world, item)` | none | – | – | count 1 to 4 [O5: the team count; above 4 the scores' read panics (E): DEVIATIONS row]; count 0 or less: only the store | – | – |

## 3. State

The controller's data block 0 is `Match` (T7), installed by the
controller's first update (`set_block`, R-zero: the zeroed block). The
local block of the balls and the kickers is main's `Motion` (T8, D-W5-60). No state of
its own in `Content`; the ROM tables are `KickballData` (T12).

## 4. Types

```rust
pub struct Stage(pub u8);       // T1 [O2]: ROUND_1..ROUND_3, TEMPLE, MULTIPLAYER
pub struct SlotKind(pub u8);    // T2 [O2]: EMPTY, KICKER, PLAYER
pub struct BallKind(pub u8);    // T3 [O2]: NONE, SCORING, PENALTY, BURSTING
pub struct GoalEvent(pub i32);  // T4 [O2, O5]: SCORED, PENALTY, BURST, BIG_PENALTY, BIG_SCORE
pub struct Goal(pub i32);       // T5: 0..3; the goal tests return Option<Goal> [O4]
pub type Slot = usize;          // T6
pub struct Match { goal_sound_timers: [f32; 2], slot_kinds: [SlotKind; 4],
    kickers: [Option<MarkerId>; 4], scores: [i32; 4], winners: [u8; 4],
    holding: [BallKind; 4], scores_shown: bool, stage: Stage,
    team_count: u8, winner: u8, set_up: bool }          // T7 (R-block)
// T8 (R-local): main's subsystems::physics::steps::Motion { anchor (the target), speed,
//     velocity (the step), vertical (the turn) } (D-W5-60; plan check 5c-7)
pub enum Game { Mayan, Colosseum }                       // T9
pub struct BallIds<T> { scoring: T, penalty: T, bursting: T } // T10
pub struct KickballGame { … }                            // T11 (R-param; §0.2)
pub struct KickballData { kicker_colours, shadow_rotation, start_yaws,
    mayan: GameTables, colosseum: GameTables }           // T12 (R-rows)
pub struct GameTables { … }; pub struct KickballRecords { … } // T13, T14
```

Decisions: T1 to T5 newtypes with constants [fixed: O2, the values are the
code's]; T7's `scores_shown`, `set_up` as `bool` (the bytes are written 0
and 1 only) [fixed]; T7 one type for both games [fixed: the two TUs'
views read the same offsets]; T11 [preferred: Q-5c7-1]; T12 to T14
[preferred: the field split follows the TUs' tables, the loader's].

## 5. Functions

| F | Original | Rust | Status | C | Decision |
|---|---|---|---|---|---|
| F1 | `func_80800000_sukickball` | `draw_shadow(world, partner, gfx, position, scale)` | ported | C1 | fixed |
| F2 | `sukickball_entrypoint_0` | `draw_ball` (draw hook of the six ball kinds) | ported | C2 | fixed |
| F3 | `sukickball_entrypoint_1` | `draw_kicker` (draw hook) | ported | C3 | fixed |
| F4 | `sukickball_entrypoint_2` | `animate_walk(world, kicker, slow, fast)` | ported | C4 | fixed |
| F5 | `sukickball_entrypoint_3` | `stage_of_map(world) -> Stage` | ported | C5 | fixed |
| F6 | `sukickball_entrypoint_4` | `goal_point(world, goal, &mut point)` | ported | C6 | fixed |
| F7 | `sukickball_entrypoint_5` | `keep_inside(world, actor, &mut previous) -> bool` | ported | C7 | fixed |
| F8 | `sukickball_entrypoint_6` | `is_player_slot(world, controller, slot) -> bool` | ported | C8 | fixed |
| F9 | `sukickball_entrypoint_7` | `is_kicker_slot(…) -> bool` | ported | C9 | fixed |
| F10 | `sukickball_entrypoint_8` | `kicker_of(…) -> Option<MarkerId>` | ported | C10 | fixed |
| F11 | `sukickball_entrypoint_9` | `score_goal(world, controller, team, event)` | ported | C11 | fixed |
| F12 | `sukickball_entrypoint_10` | `set_holding(world, controller, slot, kind)` | ported | C12 | fixed |
| F13 | `sukickball_entrypoint_11` | `clear_holding` | ported | C13 | fixed |
| F14 | `sukickball_entrypoint_12` | `holding(…) -> BallKind` | ported | C14 | fixed |
| F15 | `sukickball_entrypoint_13` | `separate(world, &mut a, &mut b, radius) -> bool` | ported | C15 | fixed |
| F16 | `sukickball_entrypoint_14` | `face_target(world, kicker)` | ported | C16 | fixed |
| F17 | `sukickball_entrypoint_15` | `start_yaw(world, slot) -> f32` | ported | C17 | fixed |
| F18 | `sukickball_entrypoint_16` | `start_point(slot, &mut point)` | ported | C18 | fixed |
| F19 | `sukickball_entrypoint_17` | `hold_players_at_start(world, controller)` | ported [D: no result] | C19 | fixed |
| F20 | `sukickball_entrypoint_18` | `set_up_scores(world, controller)` | ported | C20 | fixed |
| F21 | `sukickball_entrypoint_19` | `show_scores(world, controller, flash, count)` | ported | C21 | fixed |

Callers: F1 by F2, F3; F2 is the draw of every ball descriptor (U3); F3,
F4, F16 the kickers' (U4); F5, F17 to F21 the controllers and kickers;
F6 to F15 the balls, kickers and controllers. Bound (plan check 5c-7):
`KickballServices: ActorWorld + ContentWorld` (was the bundle
`RulesWorld`); what the code reaches: `EngineWorld` (frame time, rng,
model points), `SoundWorld`, `ModelRenderWorld`, `UiState + UiWorld` (the
counters), `PlayerWorld` (`place`), `ManagerWorld` (`current_map`),
`MapQueryWorld` (`map_ray_hit`); methods `model_draw_result`
(`func_800DF350`). Main's names: §0.7.

## 6. Cut

`kickball.rs` (T1 to T14, F1 to F21, `mod controller; mod ball; mod
kicker; pub mod mayan; pub mod colosseum;`). About 170 lines.

## 7. Idioms

- I1 [fixed]: the controller-taking functions (F8 to F14, F19 to F21)
  keep the actor argument (the original's) and read `Match` through
  `block::<Match>(world, controller, 0)` (R-local); none of them calls
  out between the read and the write except F11's sounds, which come
  after the score's store.
- I2 [fixed]: F6, F7, F15, F18 take the points as `&mut Vec3` (in/out, as
  the original's pointers; I21: the oracle feeds the arrays).
- I3 [fixed]: the random draws keep their number and order (F6's one or
  two draws, F11's draw only in multiplayer, F15's two).
- I4 [fixed]: F2's blend: `truncate_to_i32(wave × alpha as f32)` then
  `wrapping_abs`; the second pass's alpha is `alpha as i32 − blend`.

## 8. Names

`Stage` (kickball's own word for the match a map holds: the three rounds,
the temple, multiplayer), `SlotKind`, `BallKind` (named by what a goal
does: scoring, penalty, bursting; the mapping's open question on fire, ice
and normal balls is Q-5c7-6's), `GoalEvent`, `Goal`, `Match` (N20: the
round of kickball is a match), `Motion`, `KickballGame`, `KickballData`,
`GameTables`, `KickballRecords`; the functions as in §5. `kickers` is the
controller's list of computer players (the kicker kind), `holding` what a
slot carries.

## 9. Spec / adapter

- The oracle calls F8 to F14, F19 to F21 with a controller whose block 0
  is a `Match` (the adapter builds the actor; 0x3D bytes); F2 to F4, F16
  with a ball or kicker actor with blocks; the draws with a gfx stand-in
  (I19). F6, F7, F15, F18 with point arrays (I21).
- Stubs in order: the model draw's calls, the counters, `place`, the
  sounds, `next_float_in` / `chance` through the rng (O13: the stubbed draws
  return the oracle's values), `map_ray_hit`.
- DEVIATIONS rows: F3 and F17 out of their tables, F21 with a count above
  4 (the E rule: a unique panic message each).

## 10. Rejected

- One generic module for both games with every function over
  `&KickballGame` (merging the twins: 5-0 §10 rejects it; §0.2 merges
  only what is one function).
- `Match` as two types, one per game (the TUs' views are the same block).
- A `Team` type beside `Slot` (the team of a slot is the slot).

## 11. Open questions

- **Q-5c7-1 (against 5-0 N-10).** N-10 lists nine shared functions of the
  twins; the group finds 42 pairs that are one function (§0.2: 30 the
  same statements and literals, 9 the same up to literals, 3 with an
  unobservable difference). Options: (a) every pair one function in the
  common module (`kickball::{controller, ball, kicker}`), the literal
  differences as `KickballGame` (5-0 §6's R-param form inside the
  twins' common module); (b) only N-10's nine and the pairs of class (a)
  (5-0 §6's rule for the twins, "each function they share exactly"); (c)
  only N-10's nine. Recommended: (a). Planned: (a) — N-10 itself merges
  three pairs of class (b), so (a) applies its form to the rest.
  **Answered (2026-12-12, P1-14):** (a): every pair is one function in
  `kickball::{controller, ball, kicker}` with both aliases, tested against
  both originals, and 5-0 N-10 is updated.
- **Q-5c7-2 (against 5-0 §6 "copies that differ").** The kickers' updates
  differ in one call. Options: (a) shared steps (`kicker::begin_update`,
  `state_step`, `chase_rest`, `end_update`) and two short updates with
  their own chase head (R-lib inside the twins); (b) two full copies; (c)
  one update with a flag of the game (an options member: 5-0 rejects).
  Recommended and planned: (a).
  **Answered (2026-12-12, P1-14):** (a): the kickers' updates are shared
  steps of `kickball::kicker` with two short heads of their own.
- **Q-5c7-3 (for the coordinator: the mapping).** The shared functions
  sit in `kickball::{controller, ball, kicker}`, where the mapping has the
  twins' targets (and puts the Colosseum's kicker speeds, knock and slot
  functions with its controller, the Mayan blast with its ball). The
  aliases are on the shared functions; the mapping's rows of the 84
  merged originals move to the common module's paths (the registry's
  rows are deferred, Q-5-7).
  **Answered (2026-12-12, P2-34):** accepted: the 84 kickball rows move
  to the common module's paths at the porting (P4-05; wave-4 change: work
  item W-18).
- **Q-5c7-4 (DEMAND on 5-0, P3-19).** Neutral accessors for lifecycle
  bits 31, 29, 28..27 and 24 and behaviour bit 17 (§0.4); the kinds wrap
  them in private views (Q-5c6-7 (a)). Planned as `kind_flag_31()` and
  so on, placeholders until 5-0 names them.
  **Answered (2026-12-12, P1-17):** one neutral accessor per bit or range,
  named by position, in 4a's flag table (wave-4 change: work item W-3),
  each kind wrapping private views (§0.4); bit 19 is `kind_latch_2`.
- **Q-5c7-5 (messages).** 0x01 to the kickers (bind the reader) has no
  sender in the group's TUs: a provisional name `BIND_CONTROLLER` until
  the sender's group names it; 0x49 to the controllers starts the
  opening, planned with 4d L2's name `CUTSCENE_STEP` (the sender is not in
  the group: the coordinator checks whether it is a cutscene's step).
  **Answered (2026-12-12, P1-02):** 0x49 is 4a g2's `Message::MAP_LOADED`;
  0x01 stays the kicker module constant `BIND_CONTROLLER` (P) until its
  sender's plan names it. sender: Bottles' revenge (`ch/evilspirit.c`,
  wave 6, 6-3); names settled with 6-3 (P4-09).
- **Q-5c7-6 (names for the author).** The stage names (`ROUND_1` to
  `ROUND_3`: are the three matches named in the game, e.g. quarter-final,
  semi-final, final?) and the ball kinds (scoring, penalty, bursting: the
  mapping asks which is fire, ice or normal; the Colosseum's big balls
  are lifecycle bit 19). Planned with the neutral names.
  **Answered (2026-12-12, P2-22):** the provisional names stay; the
  author renames any of them at will.
- **Q-PC7-1 (plan check 5c-7; flag 0x65A).** Main names it
  `GameFlag::KICKBALL_NO_JUMP` (4d T3's reader name, marked [P]); the two
  controllers are its only setters (the match runs), the stony's jump its
  one reader. Recommended: rename it to the setters' meaning.
  **Answered (provisional, D-W5-93, 2026-12-22):** `kickball_controllers.md` renames 0x65A to
  `GameFlag::KICKBALL_RUNNING` and switches `stony.rs`'s reader in the
  same commit (local hunks in `progress.rs`, `stony.rs`; as D-W5-84).
- **Q-PC7-2 (plan check 5c-7; `func_800BA670`).** Main has the
  emitter's asset type in three local traits under three names
  (`subsystems::effects::egg_effects`' `set_emitter_asset_type_from`, the
  eggs' explosion's `set_emitter_asset_type`, the submarine's
  `set_asset_type_from`). Recommended: the owner module's name.
  **Answered (provisional, D-W5-93, 2026-12-22):** the balls' services method is `subsystems::effects`' existing
  `set_emitter_asset_type_from(&mut self, emitter: EmitterId, sprite:
  u16)`.
- **Q-PC7-3 (plan check 5c-7; P2-34's mapping move).** Which unit
  moves which of the merged rows. Recommended: each unit its own.
  **Answered (provisional, D-W5-93, 2026-12-22):** each unit moves the mapping rows of the shared functions it
  declares, in its own commit (`kickball_controllers.md` 23 rows to
  `kickball::controller`, `kickball_balls.md` 24 to `kickball::ball`,
  `kickball_kickers.md` 38 to `kickball::kicker`, 8 of them from
  `colosseum`).
- **Q-PC7-4 (plan check 5c-7; the order of U2 to U4).** The three
  units call each other (U2 → U4's `set_state`, `knock`, `set_slot`; U3 →
  U2's `blast`, U4's `slot_of`; U4 → U3's `ball::states`).
  **Answered (provisional, D-W5-93, 2026-12-22):** order `kickball.md` → `kickball_kickers.md` →
  `kickball_controllers.md` → `kickball_balls.md`; the first of the
  kickers and the balls to land adds `kickball/ball.rs` with only
  `pub mod states` (D-W5-78), the balls fill it.

## 12. Checks

- [x] 21 originals, 21 rows; each with its alias (`cargo check` of
      `workers/p5/g5c7`, `src/kickball.rs`).
- [x] No quoted C, no values of initialised data (the tables named only).
- [x] Every O5 narrowing says whether the value is data-driven (C3, C17:
      ROM rows; C21: the team count of a ROM row or the session).
- [x] Stop points: C2's conversion; the others have none.
- [x] [D] marks: C16 (4a's `yaw_towards` row), C19 (no result).

## Group report

**Done.** Group 5c-7 (kickball) is planned in four units; 162 originals,
each with a row and an alias:

| Unit | Originals | Shared functions declared | Own functions | Kinds |
|---|---|---|---|---|
| `kickball.md` | 21 | – | 21 | – |
| `kickball_controllers.md` | 50 | 12 (`kickball::controller`: 22 originals of this unit and the Mayan blast of U3) | 18 + 2 descriptors | 2 controllers |
| `kickball_balls.md` | 51 | 12 (`kickball::ball`: 24 originals) | 20 + 6 descriptors | 6 balls |
| `kickball_kickers.md` | 40 | 19 + 4 steps (`kickball::kicker`: 30 originals of this unit and 8 of U2's Colosseum rows) | 8 + 2 descriptors | 2 kickers |

- **Merges:** 42 pairs of the twins are one function each (84
  originals), the Mayan opening step is the Colosseum's update arm (one
  more original): §0.2, Q-5c7-1 (wider than 5-0 N-10's nine). The
  kickers' updates share their steps (Q-5c7-2).
- **Not ported:** none. No stubs of the group's own.
- **Open questions:** Q-5c7-1 to Q-5c7-10 (ten): Q-5c7-1, -2 (the
  twins' form against 5-0), -3 (mapping rows for the coordinator), -4
  (DEMAND: flag accessors, 5-0), -5 (message names), -6 (names for the
  author), -7 (undefined values: the spawns' and the chance's
  narrowings, `kickball_controllers.md`), -8 (DEMAND on 5c-6:
  `set_tournament_ascending`), -9 (the Mayan count's unset word and the
  Colosseum's goal test without its own argument [D], `kickball_balls.md`),
  -10 (the reader as a handle, DEMAND on 4c, `kickball_kickers.md`).
- **For the coordinator:** Q-5c7-1 and Q-5c7-2 decide the twins' form
  (planned as recommended); Q-5c7-3 moves 84 mapping rows to the common
  module; demand D1 to D7 (§0.7) goes to 4b, 4c, 4a g3, 5c-6 and 5-0.
- **Shared with the sub-wave:** 5c-5's `dialog_shot` is not used (§0.6);
  the message names are 5c-5's and 4a's (§0.5).
- **Scratch crate:** `workers/p5/g5c7` (`src/kickball.rs`,
  `src/kickball/*`, `src/kdemand.rs`); `cargo check` passed.
