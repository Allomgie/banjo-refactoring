## Findings: bt_game_content::actors::bosses::klungo::{doors, forcefield, leave, phial} (wave 5, unit 5b-5 U4)

What belongs to Klungo besides himself: the doors of his arenas, the bubble he raises, his walking off after the last fight, and the phial he throws with the actor that keeps its trail. 28 functions (F1 to F28 of the plan) in four TUs, each complete.

| TU | Rust (`actors::bosses::klungo::`) | Functions | Compared | Cases | Mismatches |
|---|---|---|---|---|---|
| `overlays/ch/klungo/doors.c` | `doors` | 5 of 5 | 5 entries | 9020 (two getters 10 each) | 0 |
| `overlays/ch/klungo/forcefield.c` | `forcefield` | 6 of 6 | 6 entries | 9000 | 0 |
| `overlays/ch/klungo/leave.c` | `leave` | 5 of 5 | 5 entries | 7500 | 0 |
| `overlays/ch/klungo/phial.c` | `phial` | 12 of 12 | 12 entries | 18000 | 0 |

### The port

- **Files.** New: `crates/bt-game-content/src/actors/bosses/klungo.rs` (messages, `KlungoPartsData`) and `klungo/{shared, doors, forcefield, leave, phial}.rs`; tests in `klungo/{forcefield, phial}/tests.rs` over `klungo/test_world.rs`. Local hunks: `actor_ids.rs` (six ids), `state.rs` (`Bosses.klungo_parts`), `actors/bosses.rs` (module, `BossesWorld`, six rows of `boss_kinds`).
- **Rule 19a, one trait or several:** one narrow trait `KlungoPartsServices` for forcefield, leave and phial (they share the clock, the random numbers, the light's fading, the path follower and the standard draw; the methods are grouped by the parts that use them), and one of its own for the doors, `KlungoDoorsServices: DoorWorld + ManagerWorld`, because they are members of the door library and need its bundle. The library is used, not copied.
- **Kinds.** Descriptors: overlays 319, 318, 320 and 317. The spawn hook is the framework's own for all six and stays out of `ActorInfo`, as in the sibling kinds. The leaving Klungo's `update` is empty in the original (`func_80102EC0`) and therefore `None`; he runs the alternative one, since he is on a path.
- **For U6 (Klungo).** `phial::PhialMotion::flight_time` is public: Klungo writes the seconds of the flight there when he throws, and the lead of the aim into the phial's `timer`. The phial's kind state 1 is the flight. `klungo::messages::PHASE_OVER` (0x2C, D-W5-65; its documentation names the shared id `OWNER_GONE`) ends the forcefield, `Message::DISMISS` the trail. `phial::add_trail_sprite` is public too.
- **D-W5-67 (private views per kind).** `phial::Tumble` names the two target angles, which hold the tumble's degrees per second crosswise.
- **Typed local state.** `KlungoDoorLocal`, `ForcefieldLocal`; the phial has the core's `Motion` and data block 0 `Phial`, the trail data block 0 `PhialTrail`, a vector in place of the original's array with a pointer to its end.
- **Services of the forcefield, the leaving Klungo and the phial** (original, meaning, port item, bound):

- `follow_path`: `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound `PathsEnv`).
- `frame_time`: `func_800D8FF8`, `func_800D9078`, `func_800D90A4`: the time of the last frame and the timers it steps (`EngineWorld::frame_time`; bound `EngineWorld`).
- `chance`: `func_800DC298`: true with a probability (`Rng::chance`; bound `EngineWorld`).
- `next_float_in`: `func_800DC178`: a float between two bounds (`Rng::next_float_in`; bound `EngineWorld`).
- `fade_out_light`: `_chlightfader_entrypoint_1`: fades a light out over a time (`lights::fader::fade_out_light`; bound `LightFadeBounds`).
- `set_standard_draw`: `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound `DrawWorld + ManagerWorld`).
- `update_loop_sound`: `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
- `set_loop_volume`: `_subaddieaudioloop_entrypoint_1`: the volume of the actor's loop sound (`kit::audio::set_loop_volume`; bound `ActorWorld + SoundWorld`).
- `create_animator`: `func_800E8B74`: a new animator for the frames of a sprite (`FrameAnimators::create`; the animators are the renderer's).
- `destroy_animator`: `func_800E8C08`: frees an animator (`FrameAnimators::destroy`).
- `set_animator_frame_count`: `func_800E8DB0`: how many frames an animator counts (`FrameAnimators::set_frame_count`).
- `set_animator_duration`: `func_800E8D28`: the seconds an animator's round takes (`FrameAnimators::set_duration`).
- `set_animator_keys`: `func_800E8D5C`: the curve of an animator (`FrameAnimators::set_keys`).
- `animator_frame`: `func_800E8C58`: the frame an animator is at (`FrameAnimators::frame`).
- `camera_rotation`: `func_800E3A58`: the rotation of the camera that draws (`View::rotation`; the view is the renderer's).
- `set_draw_distance_of`: `func_80101970`: hands the renderer the actor's draw distance (`model_draw::set_draw_distance_of`; bound `DrawWorld + ManagerWorld`).
- `set_standard_pre_draw`: `func_800DF47C` with `func_801015D0`: the next draw is prepared as every actor's (`ModelRenderWorld::set_pre_draw_hook` with `model_draw::standard_pre_draw`; bound `ResourceWorld`).
- `prepare_model_override`: `func_8010347C`: hands the renderer the model of a marker's actor and its radii (`metrics::prepare_model_override`; bound `ActorWorld + ModelWorld + ModelRenderWorld`).
- `draw_model`: `func_800DE448`: draws a model; whether it was drawn (`ModelRenderWorld::draw_model`; bound `ModelRenderWorld`).
- `play_footsteps`: `func_80105230`: plays the actor's footsteps at the times of its animation (`bt_audio::sfx::footsteps::play_footsteps`; the bound is the audio's environment).
- `set_path_speed`: `func_80105A9C`: the speed on the path (`paths::follower::set_path_speed`; bound `ActorWorld + PathState`).
- `set_snap_to_floor`: `func_80105BAC`: the path follower keeps the actor on the floor (`paths::follower::set_snap_to_floor`; bound `ActorWorld + PathState`).
- `cutscene_runs`: `_glcutDll_entrypoint_19`: whether a cutscene runs (`director::cutscene_runs`; bound `DirectorBounds`).
- `start_dialog`: `_subaddiedialog_entrypoint_11`: starts a dialog of the actor (`kit::talk::start_dialog`; bound `DialogWorld`).
- `main_enter_pod_with_node_camera`: `_capod_entrypoint_13`: puts the main camera into a pod with a node camera (`pod::main_enter_pod_with_node_camera`; bound `PodWorld`).
- `main_player`: `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
- `predicted_anchor_position`: `func_8010D12C`: where an anchor of a player is going to be (`player_sense::predicted_anchor_position`; bound `PlayerWorld + EngineWorld`).
- `play_one_shot`: `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of the actor (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
- `start_animation`: `func_80101FDC`: starts an animation, whose index is also the state (`animation::playback::start_animation`; bound `AnimationWorld + EngineWorld`).
- `move_actor`: `func_8010B990`: moves the actor by a move word (`physics::steps::move_actor`; bound `StepsEnv`).
- `segment_hit`: `func_800C6A7C`: the first surface the segment `from` to `to` meets; `to` becomes the point of the hit and `normal` its normal (`collision::segment_hit`; bound `CollisionEnv`).
- `in_map_bounds`: `func_800BFA1C`: whether a point is inside the map's box (`map_query::in_map_bounds`; bound `SceneWorld`).
- `drawn_point_or_position`: `_subaddieskeleton_entrypoint_3`: a point of the drawn model, or the actor's position when it was not drawn (`kit::skeleton::drawn_point_or_position`; bound `ActorWorld + EngineWorld`).
- `model_centre`: `func_80103DFC`: the middle of the actor's model (`metrics::model_centre`; bound `ActorWorld + ModelWorld`).
- `defer_spawn`: `func_80108A30`: spawns an actor after the frame (`spawn::defer_spawn`; bound `DeferredWorld`).
- `run_particle_script`: `func_800BABB8`: runs a particle script (`particles::script::run_script`; bound `ParticleWorld`).
- `create_from_script`: `func_800BBCB8`: runs a particle script at a position with a count (`particles::script::create_from_script`; bound `ParticleWorld`).
- `set_initial_rotation`: `func_800BA77C`: the rotation an emitter's particles start with (`Emitter::set_initial_rotation`; bound `ParticleWorld`).
- `spawn_particles`: `func_800BA22C`: an emitter emits particles (`Emitter::spawn`; bound `ParticleWorld`).
- `cached_asset`: `func_800D674C`: the asset of an id, loaded on a miss (`ModelWorld::cached_asset`; bound `ModelWorld`).
- `set_sprite_combine_mode`: `func_800E2588`: the combine mode of the sprites (`SpriteRenderer::set_combine_mode`; the sprites are the renderer's).
- `begin_sprite_batch`: `func_800E2594`: opens a batch of one sprite (`SpriteRenderer::begin_batch`).
- `set_keep_small`: `func_800E24D8`: whether far, small sprites are drawn (`SpriteRenderer::set_keep_small`).
- `set_sprite_roll`: `func_800E2530`: the roll of the next sprites in degrees (`SpriteRenderer::set_roll`).
- `draw_batched_billboard`: `func_800E2720`: draws a billboard of the batch's sprite, not flipped (`SpriteRenderer::draw_batched_billboard`).
- `end_sprite_batch`: `func_800E2A14`: closes the batch (`SpriteRenderer::end_batch`).

- **Services of the doors:**

- `electric_zap`: `_chelectricfence_entrypoint_1`: the zap at a position (`electric_sparks::electric_zap`; bound `ElectricSparkBounds`).
- `bounds`: `func_800EC75C`: the radius and the centre of a marker's sphere (`markers::bounds`; bound `ActorWorld + ModelWorld`).
- `set_model`: `func_80103140`: the actor's model, with the animation that goes with it; the old model (`model::set_model`; bound `ResourceWorld`).
- `follow_path`: `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound `PathsEnv`).
- `set_standard_draw`: `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound `DrawWorld + ManagerWorld`).

- **Correction of the short list of 2026-12-24:** `set_model` is a service of the doors, not a direct call (its bound `ResourceWorld` lies outside `DoorWorld`), and so are `follow_path` and `set_standard_draw`: with them `BossesWorld` needs no `DoorKindsWorld`. The descriptors name the service methods themselves as hooks (`Some(W::follow_path)`), in all four modules; this came after the coordinator's review of the port, with `forcefield::draw`'s alpha in two steps for the lint.
- **Differences between the plan and main.** The plan's C7 is wrong about `func_800F12D4`: it is `bt_core::math::scalar::remap_cosine_eased` (the forcefield's volume and radius both use it); the flight time is `Motion::speed` itself, no bit view; the doors' option bit 0x8000 has no name in `DoorOptions` (no reader).

### Rule 18: world forwarding

- `python3 tools/gen_world_forwarding.py` was run after the last change of the traits; `--check` is clean. No override row, no config edit.
- Changed: `crates/bt-game/src/world/forward/content_actors_bosses.rs` (the stand-ins of the two traits) and `forward/mod.rs`.

### For W2b (`<Module>Data` types with decomp symbols)

- `KlungoDoorsData`: `D_80800490_chklungodoors` (rows), `D_80800550_chklungodoors` (hum).
- `ForcefieldData`: `D_80800448`, `D_80800460`, `D_8080046C` (all `_chklungoforcefield`): pulse, light colour, hum.
- `LeaveData`: `D_80800178_chklungoleave` (footstep times).
- `PhialData` (all `_chklungophial`): `D_80800CC0` light colour, `D_80800CCC` throw, `D_80800CDC` bottle's splash, `D_80800D18` and `D_80800D50` breaking, `D_80800D28` puff, `D_80800D6C` stain, `D_80800D90` splash at the surface, `D_80800DCC` impact.
- Descriptors: `D_808004C0` and `D_80800508` (doors), `D_80800400` (forcefield), `D_80800130` (leave), `D_80800C30` and `D_80800C78` (phial, trail).

### Integration notes

- `integration/lib_rs.txt`: two `pub mod` lines. **MODULES entries (six):** `content_actors_bosses_klungo_doors` (`klungo_doors::SPEC`, `candidate`), `content_actors_bosses_klungo_doors_run` (`klungo_doors::SPEC_RUN`, `candidate`), `content_actors_bosses_klungo_doors_info` (`klungo_doors::SPEC_INFO`, `candidate_info`), `content_actors_bosses_klungo_forcefield` (`klungo_parts::SPEC`), `content_actors_bosses_klungo_leave` (`klungo_parts::SPEC_LEAVE`), `content_actors_bosses_klungo_phial` (`klungo_parts::SPEC_PHIAL`), as they stand in this worker's `lib.rs`. No helper adapter without a SPEC.
- `integration/mapping.toml`: four blocks, all `ported`. `integration/types.toml`: eleven types, `origin = []`.
- **Hunk in `actors/bosses.rs`** (to be united with 526, `mingy_jongo_parts`): `pub mod klungo;`, `BossesWorld` gets `KlungoPartsWorld + KlungoDoorsServices` (here still beside the base's `MingyWorld`, on main `MingyPartsWorld`), `boss_kinds` gets six rows. `state.rs`: one field in `Bosses`.
- **Shared test world:** `DoorCase` gets one new impl, `KlungoDoorsServices`, for the unit's own trait; no existing impl was changed.
- **ROM content of the tests (D-W5-108).** The doors' rows, the pulse's curve and the footstep times come from `[[rom]]` words; the unit tests use invented values.

### Deviations and equivalence decisions

- **\[D\]** `func_8080000C_chklungoleave` is declared to return an `int` but returns nothing, and hands the speed over as the float's bits; `func_80800038_chklungoleave` calls the path follower without the actor (still in its register); `func_80800228_chklungoforcefield` hands the light fader a fourth argument it does not read.
- **\[E\]** A door in a map without a row: the original reads through NULL; the port panics "klungo door: no row for this map".
- **\[E\]** `func_808006B4_chklungophial` clears the first two angles of the caller's rotation before it answers 0 for a normal with neither a yaw nor vertical; the port answers `None`. The caller does not look at them then; the adapter writes the zeros so that the object is compared.
- The empty `func_80800820_chklungophial` and `func_8080000C_chklungoleave`, which returns nothing, have spec entries like the others and are compared.
- **B-10:** the doors only. The specs do **not** use the `b10` switch (the sibling doors do); the test sets the door's three angles below 360 * 2^-126 (4.23e-36 degrees) to zero and leaves every other tiny value in (`flush_angles`). Without any filter (w5-o0008) 63, 70 and 8 of 3000 cases of `first_update`, `update` and `on_message` are unequal: the angle's share of a turn is subnormal, the console flushes it, the port's conversion to a whole number traps. w5-o0011 set every tiny word of each such case to zero alone: in 139 of the 141 one of the three angles is the cause, each time with the largest failing value 4.2317793e-36 (bisected); the other two are equal only with all angles at zero. Latent: the doors stand at whole degrees. One row in `integration/deviations_sec5.md`. The other 23 entries run with all tiny values and need no filter.

### Verification

- Unit tests: 6 pass (`actors::bosses::klungo`): the phial thrown over 200 frames arrives where it was aimed, one trail for all phials, a sprite's life from the flight to the dismissed trail's end, the full trail, and the two marker panics (rule 20). The doors' two panics have no unit test: their world is the door library's bundle, for which bt_game_content has no test world.
- Oracle: 14 tickets, w5-o0001 to o0014 (o0004, o0005, o0007, o0009 and o0010 cancelled in the queue; o0006 a type error of the test).
  - o0001, o0002: faults of the specs and adapters only (allow list, two stub signatures, the uninitialised draw offset, the cleared angles of `func_808006B4`). o0003: green, with the sibling's `b10` switch on the doors.
  - o0008 without it, o0011 the diagnosis (see B-10), o0012 green with `flush_angles`.
  - o0013, on the frozen port: 28 of 28 entries, 43520 cases, 0 mismatches. In 123 of the 3000 cases of `func_80800300_chklungodoors` both sides end in the original's float-to-integer trap.
  - o0014, final for the forcefield, the leaving Klungo and the phial (23 entries, 34500 cases, 0 mismatches): the first mutation round showed that nothing observed the alpha the forcefield sets only for its own draw. The stub `func_800DF47C` now logs it as a pointee (`DrawnActor`, the actor's byte 0x9B), so it is compared with the original. The doors' spec, adapter and test did not change after o0013.
- Mutation: the last round, w5-0003, is the whole job without `--only`: 334 mutants, 314 caught by the oracle, 2 by unit tests alone (the two data blocks' types), 1 by timeout (m0284: the gone sprite is not removed, an endless loop), 5 equivalent, 12 build errors, **0 survivors**. Source hash of the result = source hash of the final tree: yes. 158 of the 314 verdicts are carried over from w5-0002 (same sources), 9 more ran again as a check and ended as before.
  - Each of the 12 build errors has an appended compiling copy (m0322 to m0333), all caught.
  - Equivalent: m0004 (the yaw of a slide straight up), m0022, m0023, m0031 (the locked door sets its active bit twice, as the original does), m0078 (times or by a direction of 1 or -1).
  - w5-0001 (first half, 161) had 10 survivors: the five equivalents and five of `forcefield::draw`, which led to the `DrawnActor` pointee (see o0014). w5-0002 (the other half, those five and the first copies, 174): 0 survivors.
  - The list was frozen after its generation; later only copies were appended and the five equivalents flagged with their reason.
- `rest_fns.py`: 28 ported, 0 open in the four TUs (`rest_fns.py --tu`).
- Lints: fmt (both repositories), clippy `-D warnings` (bt_game_content and bt_game all targets; the two port_tests tests), rustdoc `-D warnings` (both repositories), `lint_port.py` 0 findings, `check_mapping.py tree` 0 problems, `gen_tu_map.py --check`, `gen_world_forwarding.py --check` and `types_classify.py --check` clean. `table_values.py`: only literals of the C, offsets and round numbers.
- Process: no git.
