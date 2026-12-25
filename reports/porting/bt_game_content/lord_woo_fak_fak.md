## Findings: bt_game_content::actors::bosses::lord_woo_fak_fak (wave 5, unit 5b-8)

Lord Woo Fak Fak, the anglerfish boss of Jolly Roger's Lagoon: 33 of the 37 functions of the TU `overlays/ch/anglerboss.c`. The last four are the light at his lure (unit lord_woo_fak_fak_parts).

| TU | Rust | Functions | Compared | Cases | Mismatches |
|---|---|---|---|---|---|
| `overlays/ch/anglerboss.c` | `actors::bosses::lord_woo_fak_fak`, `mr_patch::boss_shot` | 33 of 37 | 31 entries | 93000 | 0 |

`func_80802210` and `func_80802288` are `mr_patch::boss_shot::{start, release}`: aliases, call sites and mapping only. Mr. Patch's entries compare the port of the two; here the original's own copies run inside their callers.

### The port

- **Files.** New: `crates/bt-game-content/src/actors/bosses/lord_woo_fak_fak.rs`, `lord_woo_fak_fak/tests.rs`.
- **Local hunks:**
  - `bt_game_content`: `actor_ids.rs` (`LORD_WOO_FAK_FAK` and its light, flare, bubble and door), `state.rs` (`Bosses.lord_woo_fak_fak`), `actors/bosses.rs` (module, `BossesWorld`, `lord_woo_fak_fak_kinds()` in `boss_kinds`), `mr_patch/boss_shot.rs` (two aliases and the table of its documentation).
  - `bt_game_core`: `ReplyRef::WooFakFakTarget` in `actors/framework/messages.rs`.
  - `bt_game`: the arm for it in the override `target_points` in `world/forward/overrides/actors_framework/framework_world.rs`.
  - `port_tests`: the arm for it in `actors_framework_messages.rs` and `actors_framework_player_sense_notice.rs`, beside Mr. Patch's (the kinds of those tests never answer with it).
- **Rule 19a:** one narrow trait, `LordWooFakFakServices: BossShotServices + ContentWorld`. No new HandlersRef, TimerExpiry or CustomHitsRef.

#### Services (original, meaning, port item, bound)

- `progress_flag`: `func_800DA298`: whether a progress flag is set (`Progress::get`; bound `ProgressWorld`).
- `set_progress_flag`: `func_800DA544`: sets a progress flag (`Progress::set`; bound `ProgressWorld`).
- `frame_delta`: `func_800D8FF8`: the frame's time in seconds (`FrameTime::delta`; bound `EngineWorld`).
- `step_timer`: `func_800D9078`: counts a timer down by the frame's time; whether it ran out (`FrameTime::step_timer`; bound `EngineWorld`).
- `step_timer_or_expire`: `func_800D90A4`: as [`step_timer`](Self::step_timer), but a timer that has run out before counts too (`FrameTime::step_timer_or_expire`; bound `EngineWorld`).
- `frame_masked`: `func_8001210C`: the bits of a mask in the frame's number (`FrameCounter::masked`; bound `EngineWorld`).
- `next_float_in`: `func_800DC178`: a float between two bounds (`Rng::next_float_in`; bound `EngineWorld`).
- `next_int_in`: `func_800DC128`: a whole number from the lower bound up to, but not including, the upper one (`Rng::next_int_in`; bound `EngineWorld`).
- `chance`: `func_800DC298`: true with a probability (`Rng::chance`; bound `EngineWorld`).
- `ending_cutscene_runs`: `_glcutDll_entrypoint_20`: whether the ending cutscene runs (`cutscene::director::ending_cutscene_runs`; bound `DirectorBounds`).
- `in_replay_mode`: `func_800D395C`: whether the replay menu started the fight (`SessionWorld::in_replay_mode`).
- `unlock_frontend_entry`: `_gcfrontend_entrypoint_9`: unlocks an entry of the replay menu (`SessionWorld::unlock_frontend_entry`).
- `leave_replay_entry`: `_gcfrontend_entrypoint_10`: leaves the replay (`SessionWorld::leave_replay_entry`).
- `restart_replay_entry`: `_gcfrontend_entrypoint_11`: starts the replay again (`SessionWorld::restart_replay_entry`).
- `show_map_intro_text`: `_chintrotext_entrypoint_2`: shows the map's name (`intro_text::show_map_intro_text`; bound `IntroTextBounds`).
- `show_intro_text`: `_chintrotext_entrypoint_1`: shows a line of a string file as an intro text (`intro_text::show_intro_text`; bound `IntroTextBounds`).
- `show_counter`: `func_800D2498`: shows a counter of the HUD (`ui::show_counter`; bound `UiState + UiWorld`).
- `set_counter_now`: `func_800D2770`: sets a counter of the HUD, its display too, at once (`Counters::set_now`; bound `UiState`).
- `spawn_collectible_now`: `func_800D10D4`: spawns a collectible at once (`registry::spawn_collectible_now`; bound `CollectibleServices`).
- `start_dialog`: `_subaddiedialog_entrypoint_11`: starts a dialog (`talk::start_dialog`; bound `DialogWorld`).
- `main_player`: `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
- `first_player_outside_transformations`: `func_8010D290`: the first player in play without one of the transformations (`player_sense::first_player_outside_transformations`; bound `PlayerWorld + PartyWorld`).
- `is_present`: `func_800F6438`: whether a player is in play (`queries::is_present`; bound `PlayersState`).
- `player_position_of`: `func_800F5A00`: where a player is (`Player::position`; `PlayerWorld::player_position_of`).
- `player_or_camera_position_in_play`: `func_8010D640`: where the main player is, or the camera without one or in a cutscene (`player_sense::player_or_camera_position_in_play`; bound `ActorWorld + PlayerWorld + CutsceneWorld + ViewWorld`).
- `force_state`: `func_800F608C`: brings a player into a state (`requests::force_state`; bound `SendBounds`).
- `place`: `func_800F8294`: places a player (`lifecycle::place`; bound `PlayersState + LifecycleWorld + CameraWorld`).
- `set_control_lock`: `func_800F82D4`: locks or frees a player's control (`Player::set_control_lock`; bound `PlayersState`).
- `reset_drone_walk`: `func_800F497C`: lets a player's drone walk start again (`Drone::reset_walk`; bound `PartyWorld`).
- `set_drone_on_arrival`: `func_800F49D4`: the hook a player's drone calls on arrival, and its argument (`Drone::set_on_arrival`; `PlayerWorld::set_drone_on_arrival`).
- `walk_to`: `func_800F4AC0`: has a player's drone walk to a target (`drone::walk_to`; bound `DroneBounds + PlayerPositionWorld`).
- `place_player_camera_behind`: `_plcamera_entrypoint_8`: puts a player's camera behind the player (`player_camera::place_player_camera_behind`; bound `PlayerCameraServices`).
- `props_of_id_and_selector`: `_subaddiemarker_entrypoint_1`: the node props with an id and a selector (`kit::marker::props_of_id_and_selector`; bound `ActorWorld + SpatialWorld`).
- `defer_message`: `func_80108B04`: sends the actor [`Message::AFTER_LOOP`] once the actors have run (`spawn::defer_message`; bound `DeferredWorld`).
- `leave_cube_grid`: `_subaddieDll_entrypoint_0`: takes an actor out of the cube grid (`kit::util::leave_cube_grid`; bound `ActorWorld + PhysicsWorld + SpatialWorld + TriggerWorld + EngineWorld`).
- `play_animation`: `func_80102424`: plays an entry of the kind's animations, which becomes the actor's state (`playback::play_animation`; bound `AnimationWorld + EngineWorld`).
- `is_stopped`: `func_80101DDC`: whether the actor's animation has ended (`playback::is_stopped`; bound `AnimationWorld`).
- `has_passed`: `func_80101E14`: whether the animation has just passed a time (`playback::has_passed`; bound `AnimationWorld`).
- `animation_timer`: `func_80101F24`: the animation's time, 0 to 1 (`playback::timer`; bound `AnimationWorld`).
- `timer_within`: `func_80102320`: whether the animation's time lies between two (`playback::timer_within`; bound `AnimationWorld`).
- `animation_id`: `func_801022E4`: the animation that plays (`playback::animation_id`; bound `AnimationWorld`).
- `move_actor`: `func_8010B990`: moves an actor (`steps::move_actor`; bound `StepsEnv`).
- `follow_path`: `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound `PathsEnv`).
- `play_one_shot`: `_subaddieaudioquick_entrypoint_2`: plays a sound once at a point (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
- `play_one_shot_at`: `_subaddieaudioquick_entrypoint_3`: plays a sound once when the animation passes a time (`kit::audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
- `set_theme_phase`: `func_800FDC28`: sets the phase of the music's theme (`Theme::set_theme_phase`; bound `MusicWorld`).
- `add_emitter`: `func_800B53A4`: a new emitter for so many particles (`EmitterManager::add`; `ParticleWorld::add_emitter`).
- `run_particle_script`: `func_800BABB8`: runs a particle script on an emitter, on none to make one (`ParticleWorld::run_particle_script`).
- `set_max_y`: `func_800BA568`: the height above which an emitter's particles end (`EmitterSettings::set_max_y`; bound `ParticleWorld`).
- `set_start_size_range`: `func_800BA7C4`: the sizes an emitter's particles start with (`EmitterSettings::set_start_size_range`; bound `ParticleWorld`).
- `set_end_size_range`: `func_800BA7FC`: the sizes they end with (`EmitterSettings::set_end_size_range`; bound `ParticleWorld`).
- `set_velocity_cone`: `func_800BA994`: the cone an emitter's particles fly into (`EmitterSettings::set_velocity_cone`; bound `ParticleWorld`).
- `spawn_particles`: `func_800BA22C`: spawns particles of an emitter (`Emitter::spawn`; bound `ParticleWorld`).
- `drawn_point`: `_subaddieskeleton_entrypoint_2`: a point of the model drawn in this frame (`kit::skeleton::drawn_point`; bound `ActorWorld + EngineWorld`).
- `model_centre`: `func_80103DFC`: the middle of an actor's model (`metrics::model_centre`; bound `ActorWorld + ModelWorld`).
- `standard_pre_draw`: `func_801015D0`: prepares the draw of an actor's model as for any kind (`model_draw::standard_pre_draw`; bound `DrawWorld`).
- `set_standard_draw`: `func_80101870`: draws an actor as any kind (`model_draw::set_standard_draw`; bound `DrawWorld + ManagerWorld`).
- `draw_with_message_setup`: `func_801018A4`: draws an actor's model, which the kind prepares when it gets [`Message::PRE_DRAW`] (`model_draw::draw_with_message_setup`; bound `DrawWorld + ManagerWorld`).
- `set_render_callbacks`: `func_800DF660`: the callbacks of the next draw and their arguments (`DrawSettings::set_render_callbacks`; bound `ModelRenderWorld`).
- `set_packed_vertices_of`: `func_80100AC4` with `func_800DF720`: the packed vertices of the next draw (`ModelRenderWorld::set_packed_vertices_of`; bound `ModelRenderWorld`).
- `set_part_selector`: `func_800DF744`: selects what a part of the drawn model shows (`ModelRenderWorld::set_part_selector`; bound `ModelRenderWorld`).

### Differences of the plan, settled with the C and the built object

1. **C6 is no slip.** `func_80800FEC` tests and draws the same word of the block, +0xA0, the jiggy at his lure. No stand-in for the draw was needed.
2. The taunts of the beaten boss are four texts, not five: the upper end of `func_800DC128` is excluded.
3. C24 and C31: `func_80801F54` and `func_80802430` do not look at whether the point of his mouth was found. For the bubbles that is reachable (he need only be off the screen); for the particle it is not, for it asks first whether he was drawn, and a drawn one has its points.
4. More unchecked reads than the brief names: the light when he wakes (`func_808012E0`), and the light and the jiggy when he is beaten (`func_80802108`).

### For lord_woo_fak_fak_parts

- **The light at his lure (0x45E):** `LORD_WOO_FAK_FAK_LURE`; `lure_states::{LIT, LIT_AT_ONCE}` are the states he puts it in. He reads two things of it: whether it is visible, and the word of its `target_yaw` (+0x54), which holds the handle of its light. It gets `Message::OWNER_GONE` when he is beaten, and its scale and partner at the spawn.
- **The bubble (0x460):** `messages::BUBBLE_TIMED_OUT` is what it sends him. He sets its velocity, scale and partner.
- **The flare (0x45F):** the kind value of its ids is the player it was aimed at; its kind latch says that it homes (second phase). He sets its velocity and its partner.
- **The door (0x46C):** `LORD_WOO_FAK_FAK_DOOR` with `door::messages::{OPEN, CLOSE}`.

### Rule 18: world forwarding

- `gen_world_forwarding.py` ran after the last change of the trait; `--check` is clean. No config edit, no override row.
- Changed by the generator: `forward/content_actors_bosses.rs` (the stand-ins of `LordWooFakFakServices`).

### For W2b (`<Module>Data` types with decomp symbols)

`LordWooFakFakData` (all `_changlerboss`):

| Field | Symbol |
|---|---|
| `waking_sound`, `hurt_sound` | `D_80802DA0`, `D_80802DAC` |
| `eye_sound`, `blow_sound`, `inhale_sound` | `D_80802F44`, `D_80802F50`, `D_80802F60` |
| `pop_sound`, `beaten_sound` | `D_80802F70`, `D_80802F80` |
| `boil_parts` | `D_80802F8C` |
| `swim_sound` | `D_80802FF8` |
| `mouth_bubbles`, `bleeding` | `D_80803008`, `D_80803060` |
| `boil_points` | `D_80803054` |

### Integration notes

- `integration/lib_rs.txt`: one `pub mod` line. **MODULES entry (one):** `content_actors_bosses_lord_woo_fak_fak` (`SPEC`, `candidate`). No helper adapter without a SPEC.
- `integration/mapping.toml`: one block, `in_progress` (four functions are open), with a corrected summary. `integration/types.toml`: five types; main has none of these names. `integration/deviations.md`: six rows.
- **Descriptor slots left `None`** are named in the module's documentation (D-W5-111).

### Deviations and equivalence decisions

- **Guards:** the spawned jiggy, light and flare that are not there, waking without the light, the defeat without the light or the jiggy: a row and a unit test each.
- **His mouth without a pose:** the port leaves the bubbles and the particle out, and with them their random draws (a row and a unit test each). The oracle's domain is narrowed to a point that is found for these two calls only; the flare checks its answer and has both.
- **The search for a hidden boil** ends only if there is one (row; no deviation).
- **[O5], [O6]:** dropped arguments and results are named in the module's documentation.
- **B-10, tiny numbers:** none. Every entry is at 0 with the smallest normal floats among its cases; no entry has a `b10`.

### Verification

- Unit tests: 17 pass (`actors::bosses::lord_woo_fak_fak`): the kind and its descriptor, a new block, the player's arrival, the waypoint reached by a move, the light when he wakes, the handle of the lure's light in the draw, three bubbles in three actors, what he does without a pose, and one for each guard.
- Oracle: 5 tickets, two of them cancelled.
  - w5-o0001: 25 of 31 entries at 0; the other six were faults of the bench (a NULL place, and a stub's pointers after its first answer).
  - w5-o0002: cancelled in the queue, for the unit test of the three bubbles.
  - w5-o0003: 30 of 31; `update` lacked a callee in its allow list that the original calls through a pointer (state gliding).
  - w5-o0004: cancelled in the queue, for a stronger unit test of the new block.
  - **w5-o0005: 31 entries, 93000 cases, 0 mismatches.** Port, adapter, specification and oracle test are unchanged since.
- **Directed cases:**
  - Every state from 0 to 31, so one beyond on each side; the states in which a hit or a bubble's message counts more often.
  - The boils left 0 to 6, with one exposed or none; the section of the hit 0 to 15, the eye's and the exposed boil's more often.
  - The hits his eye takes 1 to 6 in both phases; the messages of the C and unknown ones, with the replay, the ending's cutscene and the flags on and off.
  - The waypoint 400 and 800 units away and just below and above, the player 1400 units away likewise; the angle to the player at both ends of what he aims within; the top he rises to just above him.
  - The animation's time at 0.399, 0.4, 0.401, 0.749, 0.75 and 0.751; the other marks are answers of the stubs `func_80101E14` and `func_80102320`, on both sides, as every chance draw.
  - The target player found and not, present and not; each point of his model found and not; a bubble there or none; the prize there and not. The harness translates the pointer of a stub's first answer only: the three bubbles are one actor, or only the first is there, or none. What each of three different bubbles gets (velocity, partner, scale) is checked by the unit test `each_bubble_has_its_own_way`.
- Mutation: 671 mutants (256 statements removed, 249 numbers, 113 conditions and arithmetic, 31 booleans, 20 by hand, 2 compiling copies), frozen after the first generation, the copies appended. Chunks w5-0001 to w5-0004, last round over the whole job w5-0005: **646 caught by the oracle, 20 caught by a unit test, 3 equivalent, 2 build errors, 0 survived.** 613 of the caught verdicts were carried over from the chunks; 33 more ran again as a check and ended as before. No loops (no `timeout`), no alarm. The sources have not changed since that round.
  - Build errors, each with a compiling copy that is caught: m0227 (m0669) and m0350 (m0670).
  - Equivalent, accepted by the coordinator: m0487 (`set_state(SWIMMING)`, the call before it, has already made him hittable; the original makes the call twice as well), m0514 (at the top itself the step takes him above it and he is set back to the same height) and m0517 (at equal heights the top is stored over the same number).
  - Only a unit test can see: m0126 to m0142 (the new block's values, and the block itself), m0154 (the player's arrival, a call that comes back later), m0638 (a boil's timer at exactly 0) and m0367 (the lowest bit of the light's handle: the oracle's cases draw the word as a whole or half float, where it is never set; the unit test gives an odd handle).
- `rest_fns.py`: 33 ported, 0 open.
- Lints: the gate runs clippy with `-D warnings` and `cargo doc -D warnings` over all crates of both repositories; `lint_port`, `gen_world_forwarding --check`, `gen_tu_map --check`, `types_classify --check`, `check_mapping.py tree` and `cargo fmt --check` have no finding; `table_values.py` has only chance hits (offsets, ranges, small numbers).
- Process: no git.
