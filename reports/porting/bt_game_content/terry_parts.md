# Findings report: `bt_game_content::actors::bosses::terry::{aftermath, arena_bits, phlegm, phlegm_spitter}` (wave 5, unit `5b-6 terry_parts + phlegm`)

What belongs to the fight with Terry besides Terry herself: the scene after the fight (the last 5 of the 39 functions of `overlays/ch/dino/boss.c`), the doors and the breakable piece of the nest (`overlays/ch/bigterrysbits.c`, 9 of 9), and the goo she
spits (`overlays/ch/phlegm.c`, 16 of 16). Plans `plans/5b/g6/terry_parts.md` and `plans/5b/g6/phlegm.md`. With this unit the three TUs are complete.
Modules `crates/bt-game-content/src/actors/bosses/terry/{aftermath,arena_bits,phlegm,phlegm_spitter}.rs`; specifications `verification/specs/bt_game_content/actors/bosses/terry/{aftermath,arena_bits,arena_bits_info,phlegm}.toml`; adapters
`port_tests/src/content_actors_bosses_terry_parts.rs` (aftermath and goo) and `content_actors_bosses_terry_arena_bits.rs`, each with its test of the same name. `rest_fns.py` reports 0 open for both plans.

## Functions

| Original | Rust | What it does |
|---|---|---|
| `chdinoboss_entrypoint_1` | `aftermath::aftermath_info` | The scene's descriptor. |
| `func_808025E8_chdinoboss` | `aftermath::first_update` | Stays for the cutscene. |
| `func_80802684_chdinoboss` | `aftermath::update` | Sends for the flight pad a moment after Terry's words have begun. |
| `func_808026D0_chdinoboss` | `aftermath::on_message` | The scene's messages: a map of the cutscene is there, a shot is over, the flight pad is due. |
| `func_80802864_chdinoboss` | `aftermath::spawn_reward` | Puts the flight pad into the nest: before the player's eyes in the cutscene, else silently, and then the scene is over. |
| `chbigterrysbits_entrypoint_0` | `arena_bits::entry_door_info` | The entry door's descriptor. |
| `chbigterrysbits_entrypoint_1` | `arena_bits::breakable_info` | The breakable piece's descriptor. |
| `chbigterrysbits_entrypoint_2` | `arena_bits::exit_door_info` | The exit door's descriptor. |
| `func_80800024_chbigterrysbits` | `arena_bits::entry_door_first_update` | Builds the entry door. |
| `func_8080029C_chbigterrysbits` | `arena_bits::exit_door_first_update` | Builds the exit door, which stands open once Terry is beaten. |
| `func_80800130_chbigterrysbits` | `arena_bits::breakable_first_update` | The ending cutscene has no breakable piece. |
| `func_80800160_chbigterrysbits` | `arena_bits::breakable_update` | The drilled piece shakes for as long as the player drills, and then breaks. |
| `func_808001A8_chbigterrysbits` | `arena_bits::breakable_on_message` | The player's drill sets the piece shaking; a shot breaks it. |
| `func_8080022C_chbigterrysbits` | `arena_bits::break_open` | Bursts the piece for good. |
| `chphlegm_entrypoint_0` | `phlegm::ball_info` | The ball's descriptor. |
| `chphlegm_entrypoint_1` | `phlegm::blob_info` | The blob's descriptor. |
| `func_80800024_chphlegm` | `phlegm::ball_first_update` | Gives the ball its spin. |
| `func_808000C4_chphlegm` | `phlegm::ball_update` | A frame of the ball. |
| `func_8080026C_chphlegm` | `phlegm::ball_on_message` | The ball's messages: it hatches, it is shot, it gets its model again. |
| `func_80800354_chphlegm` | `phlegm::blob_first_update` | The blob looks at the player and gets its speed and its wait. |
| `func_808003B4_chphlegm` | `phlegm::blob_update` | A frame of the blob: once hatched it can be hit and turns to the player. |
| `func_808005E4_chphlegm` | `phlegm::blob_on_message` | The blob's messages: it is shot and bursts, and its pieces are dressed. |
| `func_80800704_chphlegm` | `phlegm::draw` | Draws the whole blob. |
| `func_80800748_chphlegm` | `phlegm::splat` | Goo splats: drops of a sprite that fly up by `rise` for the goo's scale, and the sound. |
| `func_808007EC_chphlegm` | `phlegm::puff` | The trail of a flying ball: a few drops of a sprite. |
| `chphlegm_entrypoint_2` | `phlegm_spitter::spitter_info` | The spitter's descriptor. |
| `func_80800848_chphlegm` | `phlegm_spitter::first_update` | The first update: nothing to do. |
| `func_80800850_chphlegm` | `phlegm_spitter::update` | A frame of the spitter. |
| `func_808009DC_chphlegm` | `phlegm_spitter::on_message` | The spitter's messages: a ball is due, the talk is over, the spitter is placed. |
| `func_80800A58_chphlegm` | `phlegm_spitter::spit` | Drops a goo ball on the player. |

## Shape

- **Two modules for `phlegm.c`**, as the plan has it: the ball and the blob share their particles and the drawing of parts; the spitter is a kind of its own that only drops balls. One services trait, `PhlegmServices`, serves both modules, because the
  spitter needs hardly a method that the goo does not have.
- **The nest's surroundings** are members of the door library: `ArenaBitsServices: DoorWorld`. The two doors share their descriptor's hooks (`door_info`) and the building of the sliding door (`build_door`).
- **`blob_update`** is cut into `aim`, `waited`, `may_crawl` and `crawl`, in the order in which the original asks; the early return of the original is the short circuit of the three conditions.
- **The content** (points, curve, bones, scripts, sounds) are fields of `TerryContent`; the adapters read them from the ROM.
- **\[O3\]** The ball's spin lies in the actor's target pitch and yaw; the blob's speed in the framework's `Motion`.
- **\[O6\]** `phlegm::draw`, `phlegm::puff` and `arena_bits::breakable_first_update` have no result: the original declares one and returns none.

## Services (rules 19, 19a)

`AftermathServices: ActorWorld + ContentWorld`:

| Method | Original | Port item, bound |
|---|---|---|
| `progress_flag` | `func_800DA298` | `Progress::get`; bound `ProgressWorld` |
| `current_map` | `func_800EA05C` | `Manager::current_map`; bound `ManagerWorld` |
| `step_timer` | `func_800D9078` | `FrameTime::step_timer`; bound `EngineWorld` |
| `cutscene_runs` | `_glcutDll_entrypoint_19` | `cutscene::director::cutscene_runs`; bound `DirectorBounds` |
| `start_cutscene_keeping_music` | `_glcutDll_entrypoint_24` | `cutscene::director::start_cutscene_keeping_music`; bound `DirectorBounds` |
| `end_cutscene` | `_glcutDll_entrypoint_17` | `cutscene::director::end_cutscene`; bound `DirectorBounds` |
| `main_enter_pod_with_node_camera` | `_capod_entrypoint_13` | `pod::main_enter_pod_with_node_camera`; bound `PodWorld` |
| `main_release_pod` | `_capod_entrypoint_14` | `pod::main_release_pod`; bound `PodWorld` |
| `start_dialog` | `_subaddiedialog_entrypoint_11` | `talk::start_dialog`; bound `DialogWorld` |
| `defer_message` | `func_80108B04` | `spawn::defer_message`; bound `DeferredWorld` |
| `appear_effect` | `_chappearfx_entrypoint_1` | `appear_fx::appear_effect`; bound `AppearBounds` |
| `follow_path` | `func_80105834` | `paths::follower::follow_path`; bound `PathsEnv` |

`ArenaBitsServices: DoorWorld`:

| Method | Original | Port item, bound |
|---|---|---|
| `main_player` | `func_800F54E4` | `Roster::main`; bound `PartyWorld` |
| `shake_if_drilled` | `_subaddieDll_entrypoint_6` | `kit::util::shake_if_drilled`; bound `ActorWorld + PlayerWorld + PartyWorld + EngineWorld` |
| `is_drilled_by` | `_subaddieDll_entrypoint_5` | `kit::util::is_drilled_by`; bound `ActorWorld + PlayerWorld` |
| `in_replay_mode` | `func_800D395C` | `SessionWorld::in_replay_mode` |
| `explode` | `_chexploder_entrypoint_3` | `exploder::explode`; bound `ExploderBounds` |
| `follow_path` | `func_80105834` | `paths::follower::follow_path`; bound `PathsEnv` |
| `set_standard_draw` | `func_80101870` | `model_draw::set_standard_draw`; bound `DrawWorld + ManagerWorld` |

`PhlegmServices: ActorWorld + ContentWorld`:

| Method | Original | Port item, bound |
|---|---|---|
| `progress_flag` | `func_800DA298` | `Progress::get`; bound `ProgressWorld` |
| `set_progress_flag` | `func_800DA544` | `Progress::set`; bound `ProgressWorld` |
| `frame_delta` | `func_800D8FF8` | `FrameTime::delta`; bound `EngineWorld` |
| `step_timer` | `func_800D9078` | `FrameTime::step_timer`; bound `EngineWorld` |
| `step_timer_or_expire` | `func_800D90A4` | `FrameTime::step_timer_or_expire`; bound `EngineWorld` |
| `chance` | `func_800DC298` | `Rng::chance`; bound `EngineWorld` |
| `next_float_in` | `func_800DC178` | `Rng::next_float_in`; bound `EngineWorld` |
| `main_player` | `func_800F54E4` | `Roster::main`; bound `PartyWorld` |
| `main_player_position` | `func_8008FE68` | `main_player::player_position`; bound `PlayersState` |
| `main_player_noticeable` | `func_80090150` | `main_player::main_player_noticeable`; bound `PartyWorld + PlayerWorld` |
| `floor_flags_of` | `func_800F55FC` | `PartyWorld::floor_flags_of` |
| `main_transition_active` | `func_800C954C` | `ScreenEffectWorld::main_transition_active` |
| `start_dialog` | `_subaddiedialog_entrypoint_11` | `talk::start_dialog`; bound `DialogWorld` |
| `move_actor` | `func_8010B990` | `physics::steps::move_actor`; bound `StepsEnv` |
| `turn_yaw` | `func_80102BF8` | `rotation::turn_yaw`; bound `ActorWorld + EngineWorld` |
| `stick_strength_or_yaw` | `_subaddiejoy_entrypoint_9` | `kit::joy::stick_strength_or_yaw`; bound `JoyWorld` |
| `may_chase` | `_suchase_entrypoint_1` | `kit::chase::may_chase`; bound `ActorWorld + EngineWorld + SpatialWorld` |
| `segment_hit` | `func_800C6A7C` | `collision::segment_hit`; bound `CollisionEnv` |
| `play_animation` | `func_80102424` | `playback::play_animation`; bound `AnimationWorld + EngineWorld` |
| `start_animation` | `func_80101FDC` | `playback::start_animation`; bound `AnimationWorld + EngineWorld` |
| `is_stopped` | `func_80101DDC` | `playback::is_stopped`; bound `AnimationWorld` |
| `animation_timer` | `func_80101F24` | `playback::timer`; bound `AnimationWorld` |
| `set_model` | `func_80103140` | `model::set_model`; bound `ResourceWorld` |
| `model_centre` | `func_80103DFC` | `metrics::model_centre`; bound `ActorWorld + ModelWorld` |
| `set_part_selector` | `func_800DF744` | `ModelRenderWorld::set_part_selector`; bound `ModelRenderWorld` |
| `set_standard_draw` | `func_80101870` | `model_draw::set_standard_draw`; bound `DrawWorld + ManagerWorld` |
| `add_emitter` | `func_800B53A4` | `EmitterManager::add`; bound `ParticleWorld` |
| `set_emitter_asset` | `func_800BA3FC` | `Emitter::set_asset`; bound `ParticleWorld` |
| `run_particle_script` | `func_800BABB8` | `ParticleWorld::run_particle_script`; bound `ParticleWorld` |
| `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld` |
| `explode_at` | `_chexploder_entrypoint_4` | `exploder::explode_at`; bound `ExploderBounds` |
| `set_exploder_section` | `_chexploder_entrypoint_9` | `exploder::set_exploder_section`; bound `ExploderBounds` |
| `keep_exploder_bones` | `_chexploder_entrypoint_10` | `exploder::keep_exploder_bones`; bound `ExploderBounds` |
| `queue_reward_spawn` | `_chbaddiesetup_entrypoint_5` with `_chbaddiesetup_entrypoint_10` | `HitWorld::queue_reward_spawn`; bound `HitWorld` |
| `defer_message` | `func_80108B04` | `spawn::defer_message`; bound `DeferredWorld` |
| `follow_path` | `func_80105834` | `paths::follower::follow_path`; bound `PathsEnv` |

Regeneration: `tools/gen_world_forwarding.py` wrote `crates/bt-game/src/world/forward/content_actors_bosses.rs`; `--check` passes.

## The change in the core (M3)

`kit::talk::start_dialog` takes the camera's target as `Option<&Vec3>`: all three dialogs of this unit pass none, and `gcdialogexec_entrypoint_0` tests the pointer for null on both of its paths. The adapter and the driver of
`actors_framework_talk_control_dialog` have cases without a target (a quarter of those of `subaddiedialog_entrypoint_11`); the test is green (26 entries, 0 mismatches; row in that module's report). There is no other caller of the port item.

## Differences from the plans

- terry_parts C9: the mask of the entry door is Mumbo's bit (`TransformationId::MUMBO`, on main in `bt_game_core::actors::player`), not Banjo's: the door is closed for Mumbo.
- terry_parts: the reward (actor 0x234) is the flight pad. The first update of the scene looks for the flight pad, not for Terry. `MAP_LOADED` on a map other than the two gets the reply 1 and nothing else.
- terry_parts: `shake_if_drilled` answers true when nobody drills: the piece shakes while it is drilled and breaks when the drill ends.
- phlegm 1.A, C3: the lifecycle's first latch of a ball (bit 20) means that a blob hatches from it; Terry sets it for her volley over the nest, not the spitter. It is never cleared here, and such a ball cannot be hit.
- phlegm C5: the ball's own deferred message always spawns the blob: no test of the latch, no splat, no deletion. A shot deletes the ball only if the attacker is no player.
- phlegm C7: the hatched blob becomes collidable. The random number of its first update is its wait, not an offset of its yaw. Flag 0 (`FLOWN_OFF`) must be set before it crawls.
- phlegm C14: the spitter's state 1 waits for the screen's transition; she talks and spits from state 2, state 3 is the pause, state 4 the warning, which the end of the dialog ends.
- phlegm C16: the ball starts above the player and falls at the player. The latch the spitter sets is the second one (bit 19): the ball is never deleted as lost.
- phlegm, `MAX_BLOBS`: `MOST_CHASERS` counts the blobs that chase, among the first ten found. The nearest and the driven ones go on all the same.
- \[D\] and \[O5\]/\[O6\] points of both plans, settled with the built object: the scene's countdown is handed more than it takes, and nobody reads it; the draw's and the trail's results are never read.

## Decisions

- **Guards for what the original writes through null** (P1-11; `integration/deviations.md`): the flight pad, the blob and the ball that are not spawned. The spawn hook of all three descriptors is the standard constructor, so the guards are never hit.
- **Guards for what the original reads through null**: a shot without an attacker, a strike without a striker, an explosion without an exploder in the reply register. Each says so in its `# Panics` and has a row in
  `integration/deviations.md`.
- **Standard slots of the descriptors left `None`**: the spawn hook of all six kinds, which is the framework's own (`func_80107C2C`).

## Adapters

- `content_actors_bosses_terry_parts.rs`: the actors lie in the game's array, of which the test builds twelve, because the count of the chasing blobs has its edge at four and the search its room at ten. The functions of the TU, the search, the maths, the
  timers over the frame's time and the reply register run for real; a spawn is the stub of `func_80108C90`, which hands out an actor of the array.
- `content_actors_bosses_terry_arena_bits.rs`: the world is the door library's adapter (`DoorCase`), as for Klungo's doors. The getters' adapter compares the hooks with the module's functions, because no unit test has a world for the doors.
- Drawn on purpose: three, four and five chasing blobs, with the own one among them or not, driven and not; every bit of the move's result, alone and together; the ball on both sides of each bound where it is lost; the attacker's kind 0 and others; the
  wait's timer run out, about to run out and not.
- The scripts, points, curve, bones and actor ids are symbols and ROM words (D-W5-108).

## Declarations added

- Content: the four modules in `terry.rs` with their fields in `TerryContent`; the kinds in `boss_kinds` and the three traits in `BossesWorld` (`actors/bosses.rs`); the doc comment of `Bosses::terry` (`state.rs`).
- `port_tests/src/lib.rs`: the two modules and the `MODULES` rows of the four specifications.
- `integration/`: `mapping.toml` (three TUs, `ported`), `types.toml` (6 types), `lib_rs.txt`, `deviations.md` (6 rows), `deviations_sec5.md` (3 rows).

## Tests and checks

- Oracle: 8 runs (`w8-o0001` to `w8-o0008`). `w8-o0001` covered M3 as well (`actors_framework_talk_control_dialog`: 26 entries, 0 mismatches). `w8-o0001` to `w8-o0003` stopped on mistakes of the new specifications (names of second entries that the harness
  does not look up, an empty head, a missing stub, a point declared as a plain pointer, a helper of the maths that was not allowed); no mismatch came from the port. `w8-o0004` and `w8-o0005` ran everything: 30 functions (3000 cases each, the three getters
  of the nest's pieces 10), 0 traps, 0 mismatches. `w8-o0005` has the cases that the first mutation round asked for.
  Both ran with two limits against tiny numbers that nobody had measured (see B-10).
- B-10: `w8-o0006` ran without any limit: 26 entries agree, 51 cases differ in four functions (`ball_update` 1, `splat` 11, `entry_door_first_update` 2, `exit_door_first_update` 37 of 3000 each). `w8-o0007`, the same cases with a host that flushes
  subnormal results, has 0 mismatches, so all 51 are B-10. The tests now limit only these four functions and only the number that causes it (the frame's time, the rise, the yaw and roll); rows in `integration/deviations_sec5.md`. The limits are read from
  the arithmetic, not bisected. `w8-o0008` ran with these limits: 30 functions, 0 traps, 0 mismatches.
- Unit tests: 11 new ones, in `aftermath::tests` and `phlegm::tests` (the spitter's among them). They cover what the oracle cannot see: the hooks of the descriptors and their registration, the guards, the spitter's way from state to state, and that the ball
  keeps the motion its move leaves (the oracle's stub of the move changes nothing). The nest's pieces have none: their hooks are compared in the getters' adapter.
- Mutation: 470 generated mutants; 24 of them do not compile and stand in the job as compiling copies (`a000` to `a023`). The first round (`w8-0001`, `w8-0002`) was judged on the tests before the narrow limits; its eight survivors:
  - `p070`, `p072`, `p074`, `p144`, `p145`: the id under which a kind is registered was not compared; the getters' adapters compare it now.
  - `p395`: the piece's actor id was compared with the port's own constant; now with the ROM's.
  - `p232`: the player was always noticeable, because the case set the word beside; the case sets the right word.
  - `p190`: the ball keeps the motion its move leaves; the oracle's stub of the move changes nothing, a unit test sees it.
  - `p336`, `p362`: equivalent. Two pairs of constants have the same numbers and different meanings.
- No function of the unit has a loop, and no mutant ran into the time limit.
- Last round, on the final tests: `w8-0006` (235 mutants) and `w8-0007` (235) in parts, then the whole job `w8-0008` on the same sources (source hash `7baf1085ebfc`), in which 442 verdicts were carried over and 24 of the carried ones ran again as a check; all ended
  as before. 470 mutants: 466 caught by the oracle, 2 by unit tests (`p190`, `a014`), 2 equivalent (`p336`, `p362`), none survived, no time-outs and no build errors.
- `table_values.py` over the tests, the adapters, the specifications, this report and the fragments: only literals of the C code, offsets and coincidences.
- Lints: `cargo fmt --check` and clippy with `-D warnings` in both repositories, `cargo doc` with `-D warnings`, `check_mapping.py tree`, `lint_port.py`, `gen_world_forwarding.py --check` and `rest_fns.py` (0 open) without findings.
- Gate: `gate_full.sh 8 --no-stamp`, see the final message.
