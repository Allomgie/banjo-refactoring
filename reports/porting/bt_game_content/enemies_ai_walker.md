## Findings: bt_game_content::actors::enemies::ai::walker (wave 5, unit 5b-1 U1 and U2, walker and walker_hit)

The walker library of the ground enemies: all 61 functions of the four overlays `sucoaster`, `sucoasterdata`, `sucoasterhit` and `sucoasterplayer`. It is a library, not a kind: no descriptor and no registration. The member kinds follow in U4 and U5. Plans: `docs/plans/5b/g1/walker.md` and `walker_hit.md`.

| TU | Rust | Functions | Specs |
|---|---|---|---|
| `overlays/su/coaster.c` | `ai::walker`, `ai::walker::common` | 40 | `walker.toml` (37), `walker_states.toml` (2: `update`, `update_state`, 5000 cases), `walker_attack_range.toml` (1), `walker_requests.toml` |
| `overlays/su/coaster/data.c` | `ai::walker::params` | 6 | `walker_data.toml` (6) |
| `overlays/su/coaster/hit.c` | `ai::walker::hit` | 10 | `walker_hit.toml` (10), `walker_hit_requests.toml` |
| `overlays/su/coaster/player.c` | `ai::walker::input_control` | 5 | `walker_input_control.toml` (5), `walker_input_control_requests.toml` |

### The port

- **New files:** `crates/bt-game-content/src/actors/enemies/ai/walker.rs`, `walker/{common,params,hit,input_control}.rs`.
- **Hunks outside the module:** `bt-game-content/src/state.rs`, `actors/enemies.rs`.
- **Core items** (accepted with step 1):
  - `HandlersRef(9)` = `WALKER_HIT`.
  - `block_part` and `block_part_mut`; `impl KindState for Motion`; `BehaviourFlags::burning` and `set_burning`.
  - Messages `STATE_REQUEST` 0x42, `BEAT` 0x9A, `STOMPED` 0xB6.
  - `TransformationMask` derives `Default`.
- **Host pattern.** `Walker` is the first 0x1C bytes of data block 0. A member's state holds it (`WalkerHost: Embeds<Walker>`), and a member calls `walker::update::<W, Hillbilly>`.
- **State changes** go through the actor's own message hook (`request_state`, `on_message`), as in the original.
- **Second aliases for the flyer (its porter does not port these again)**, all in `walker::common`:
  - `sucoasterfly_entrypoint_2` = `on_remove`
  - `sucoasterfly_entrypoint_6` = `draw`
  - `func_80802128_sucoasterfly` = `release_expression`
  - `func_8080215C_sucoasterfly` = `hold_gaze`
- **Public beyond the plan check's §8.** 19 aliased functions are `pub` so that the oracle can call them:
  - `walker`: `adjust_speed`, `update_state`, `target_in_territory`, `target_in_sight`, `turn_at_rate`, `set_leash`, `step_length`, `become_corpse`, `flee_yaw`, `steer_about`, `target_in_attack_range`, `flight_is_over`, `fears_target`, `yaw_to_target`, `acquire_expression`, `target`.
  - `hit`: `update_cue_loop`, `emit_stun_ring`. `input_control`: `attack_on_button`.

### Services (rule 19a)

`AiServices: ActorWorld + ContentWorld` (in `walker::common`, shared with the flyer), `WalkerServices: AiServices`, and the blanket bundle `WalkerWorld`. Each line names the original callee, the port item and its bound.

`AiServices`:

- `set_standard_draw`: Draws the actor's model the standard way (`func_80101870`; `model_draw::set_standard_draw`, `DrawWorld + ManagerWorld`).
- `update_expression`: One frame of the actor's expression (`suexpression_entrypoint_10`; `expression::update_expression`, `ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld`).
- `acquire_expression`: Makes the actor's expression block for a model in a slot (`suexpression_entrypoint_7`; `Actor::acquire_expression`, which needs `ExpressionWorld`'s tables).
- `override_capacity`: The capacity of a model's list of bone overrides, 0 for a model without a row (`suexpression_entrypoint_1`; `ExpressionModels::override_capacity`, `ExpressionWorld`).
- `hit_reward`: The reward of a hit (`glhittableDll_entrypoint_10`; `CombatWorld::hit_reward`).
- `hit_knock_back`: The knock back of a hit (`glhittableDll_entrypoint_7`; `CombatWorld::hit_knock_back`).
- `hit_damage`: The damage of a hit (`glhittableDll_entrypoint_9`; `CombatWorld::hit_damage`).
- `hit_health_counter`: The health counter a hit works on (`glhittableDll_entrypoint_6`; `CombatWorld::hit_health_counter`).
- `hit_player_damage`: The damage a hit does to a player (`glhittableDll_entrypoint_8`; `CombatWorld::hit_player_damage`).
- `can_attack`: Whether a player can deal hits (`func_800F70EC`; `HitWorld::can_attack`).
- `attack_counts`: Whether a player's attack counts (`func_800F6C1C`; `HitWorld::attack_counts`).
- `spawn_hit_sparks`: Sparks at the actor, from the attacker (`func_80109600`; `HitWorld::spawn_hit_sparks`).
- `set_on_fire`: Sets the victim on fire (`chflamer_entrypoint_1`; `HitWorld::set_on_fire`).
- `freeze_actor`: Freezes the actor at a point (`chfreezy_entrypoint_1`; `HitWorld::freeze_actor`).
- `is_drop_point`: Whether a node prop is a point a reward may drop at (`func_80108EF4`; `combat::is_drop_point`, `HitWorld`).
- `set_prop_filter`: Sets the filter of the node search and its argument (`func_800EB860`; `HitWorld::set_prop_filter`).
- `clear_prop_filter`: Clears the filter of the node search (`func_800EB874`; `HitWorld::clear_prop_filter`).
- `marker_radius`: The radius of a marker's prop (`func_800EC708`; `HitWorld::marker_radius`).
- `queue_reward_spawn`: Queues the spawn of a reward through the bounce (`chbaddiesetup_entrypoint_5` with `chbaddiesetup_entrypoint_10`; `HitWorld::queue_reward_spawn`).
- `drops_reward`: Whether a beaten actor drops its reward (`func_8010A430`; `CombatWorld::drops_reward`).
- `play_in_channel`: Plays a script in a category's channel (`func_8010D930`; `HitWorld::play_in_channel`).
- `rumble`: Rumbles the controller of the player near the actor (`subaddiejoy_entrypoint_10`; `HitWorld::rumble`).
- `main_player`: The main player (`func_800F54E4`; `Players::main`, `PlayerWorld`).
- `yaw_of`: A player's yaw, in degrees (`func_800F5F24`; `Yaw::get`, `PlayerWorld`).

`WalkerServices`:

- `section_of`: The section the actor stands in, -1 for none (`subaddiesect_entrypoint_1`; `kit::section::section_of`, `ActorWorld + SpatialWorld`).
- `follow_section`: Keeps the actor in step with the loading of its section; whether it is loaded (`subaddiesect_entrypoint_0`; `kit::section::follow_section`, `ResourceWorld + SpatialWorld`).
- `step_timer`: Counts a timer down by the frame's time; whether it ran out (`func_800D9078`; `FrameTime::step_timer`, `EngineWorld`).
- `frame_delta`: The frame's time (`func_800D8FF8`; `FrameTime::delta`, `EngineWorld`).
- `frame_masked`: The frame counter under a mask (`func_8001210C`; `FrameCounter::masked`, `EngineWorld`).
- `chance`: A draw that holds with a probability (`func_800DC298`; `Rng::chance`, `EngineWorld`).
- `next_float_in`: A random float between two bounds (`func_800DC178`; `Rng::next_float_in`, `EngineWorld`).
- `in_cutscene`: Whether a cutscene runs (`func_800DB9B0`; `cutscene::in_cutscene`, `ProgressWorld`).
- `play_animation`: Starts the animation of a state and makes it the actor's state (`func_80102424`; `playback::play_animation`, `AnimationWorld + EngineWorld`).
- `has_passed`: Whether the actor's animation has passed a time (`func_80101E14`; `playback::has_passed`, `AnimationWorld`).
- `is_stopped`: Whether the actor's animation has stopped (`func_80101DDC`; `playback::is_stopped`, `AnimationWorld`).
- `entry_duration`: The duration of an animation entry of the actor (`func_8010203C`; `playback::entry_duration`, `AnimationWorld`).
- `set_duration`: Sets the duration of the actor's animation (`func_80101CDC`; `playback::set_duration`, `AnimationWorld`).
- `has_animation_entry`: Whether the actor's kind has an animation entry (`func_801021BC`; `playback::has_animation_entry`, `AnimationWorld`).
- `set_respawn_state`: Moves the actor's respawn to a state; whether it did (`func_80107070`; `respawn::set_respawn_state`, `PhysicsWorld + AnimationWorld + …`).
- `is_turn_frame`: Whether the actor steers in this frame (`subaddierouteDll_entrypoint_4`; `kit::route::is_turn_frame`, `ActorWorld + EngineWorld`).
- `steer`: A steering step (`subaddierouteDll_entrypoint_7`; `kit::route::steer`, `SteerWorld`).
- `turn_after_step`: Turns the actor after a step (`subaddierouteDll_entrypoint_5`; `kit::route::turn_after_step`, `ActorWorld + EngineWorld`).
- `turn_randomly_unless_blocked`: Turns the actor by a random offset unless a block bit is set (`subaddierouteDll_entrypoint_6`; `kit::route::turn_randomly_unless_blocked`, `ActorWorld + EngineWorld`).
- `acquire_route`: Gives the actor its route (`subaddierouteDll_entrypoint_1`; `kit::route::acquire_route`, `ActorWorld + SpatialWorld`).
- `turn_yaw`: Turns the actor's yaw towards its target yaw, damped (`func_80102BF8`; `rotation::turn_yaw`, `ActorWorld + EngineWorld`).
- `move_actor`: Moves the actor by the move steps (`func_8010B990`; `steps::move_actor`, `StepsEnv`).
- `move_actor_or_stay`: Moves the actor, and back where a result bit says (`func_8010BA80`; `steps::move_actor_or_stay`, `StepsEnv`).
- `last_wall_normal`: The normal of the wall the last move hit (`func_8010AA54`; `steps::last_wall_normal`, `PhysicsState`).
- `push_players_out_of_sphere`: Pushes the players out of a sphere around the actor (`func_8010D6E0`; `push_out::push_players_out_of_sphere`, `PhysicsEnv`).
- `scaled_model_radius`: The actor's model radius times its scale (`func_80103EAC`; `metrics::scaled_model_radius`, `ActorWorld + ModelWorld`).
- `sphere_centre`: The centre of the actor's sphere, and its radius (`func_80103F38`; `metrics::sphere_centre`, `ActorWorld + ModelWorld`).
- `may_chase`: Whether the actor may chase (`suchase_entrypoint_1`; `kit::chase::may_chase`, `ActorWorld + EngineWorld + SpatialWorld`).
- `territory_volume_at`: The volume of a territory group that holds a point, trying one first; -1 for none (`func_800CC338`; `SpatialWorld::territory_volume_at`).
- `refresh_territory_volume`: Finds the actor's territory volume again; whether it has one (`subaddieDll_entrypoint_3`; `kit::util::refresh_territory_volume`, `ActorWorld + SpatialWorld`).
- `reset_activity_radius`: Resets the radius the actor is active in (`subaddieDll_entrypoint_4`; `kit::util::reset_activity_radius`; a services method by D-W5-52).
- `is_noticeable`: Whether enemies notice a player (`func_800F6478`; `lifecycle::queries::is_noticeable`, `PlayerWorld`).
- `movement_class`: How a player moves (`func_800F5C94`; `lifecycle::queries::movement_class`, `PlayerWorld`).
- `has_transformation_in`: Whether a player is in one of the transformations (`func_800F64A4`; `api::queries::has_transformation_in`, `PlayersState`).
- `attack_on`: The attack a player makes on a marker (`func_800F52B8`; `abilities::attack_on`, `PlayersState + AbilityActionsWorld`).
- `yaw_to_player_of`: The yaw from the actor to a player (`func_8010CD50`; `player_sense::yaw_to_player_of`, `ActorWorld + PlayerWorld`).
- `first_player_outside_transformations`: The first player outside the transformations (`func_8010D290`; `player_sense::first_player_outside_transformations`, `PlayerWorld + PartyWorld`).
- `player_or_camera_position_in_play`: The player's or the camera's position, whichever is in play (`func_8010D640`; `PlayersInRange::player_or_camera_position_in_play`, `PlayerWorld + CutsceneWorld + ViewWorld`).
- `player_position_of`: A player's position (`func_800F5A00`; `Player::position`, `PlayerWorld`).
- `first_hit_sphere`: A player's first hit sphere (`func_800F57F0`; `PlayerWorld::first_hit_sphere`).
- `velocity_of`: A player's velocity (`func_800F5D70`; `PartyWorld::velocity_of`).
- `previous_position`: Where an egg was a frame ago (`suegg_entrypoint_18`; `eggs::common::previous_position`, `EggActorBounds`).
- `last_move`: An egg's last move (`suegg_entrypoint_19`; `eggs::common::last_move`, `EggActorBounds`).
- `play_positional_sound_muffled_underwater`: Plays a sound at a point, muffled under water (`func_800C4104`; `SoundWorld::play_positional_sound_muffled_underwater`).
- `run_sound_script`: Runs a script on a source (a new one for `None`) (`func_800C4350`; `SoundWorld::run_sound_script`).
- `set_source_sound`: Sets a source's sound (`func_800C301C`; `SoundWorld::set_source_sound`).
- `set_source_volume`: Sets a source's volume (`func_800C3058`; `SoundWorld::set_source_volume`).
- `set_source_pitch`: Sets a source's pitch (`func_800C31DC`; `SoundWorld::set_source_pitch`).
- `play_source`: Plays a source (`func_800C3BDC`; `SoundWorld::play_source`).
- `finish_source`: Finishes a source (`func_800C2FDC`; `SoundWorld::finish_source`).
- `play_footsteps`: The footsteps of the actor's animation, without a frame list (`func_80105230`; `bt_audio::sfx::footsteps::play_footsteps`; as `ChompasLunchServices::play_footsteps`).
- `start_shake_at`: Starts a camera shake whose source is at a point (`func_800E1610`; `shakes::start_shake_at`, `CameraState + EngineWorld`).
- `request_constant`: A constant rumble of a controller channel (`func_80018820`; `Rumble::request_constant`, `EngineWorld`).
- `hold_frames`: Frames a button of a pad has been held (`func_80016B30`; `InputState::hold_frames`, `EngineWorld`).
- `shoulder_button_hold_frames`: Frames a shoulder button of a pad has been held (`func_80016B54`; `InputState::shoulder_button_hold_frames`, `EngineWorld`).
- `stick_strength_or_yaw`: The stick's strength, and its heading into `yaw` (`subaddiejoy_entrypoint_9`; `kit::joy::stick_strength_or_yaw`, `JoyWorld`).
- `surface_points`: Points on the surface of the actor's hit volumes (`subaddievolume_entrypoint_0`; `kit::volume::surface_points`, `ActorWorld + EngineWorld + ModelWorld + …`).
- `slot_emitter`: The emitter of a slot of the move group (`func_800B5BE4`; `ParticleWorld::slot_emitter`).
- `run_particle_script`: Runs a particle script on an emitter (`func_800BABB8`; `ParticleWorld::run_particle_script`).
- `spawn_custom_hit_sparks`: The custom sparks of a hit (`func_8010965C`; `effects::spawn_custom_hit_sparks`, `CustomHitsWorld + ParticleWorld + EffectTablesQuery`).
- `set_bounce_yaw`: Sets the yaw of the next bounce (`chbounce_entrypoint_3`; `HitWorld::set_bounce_yaw`).
- `set_bounce_angle`: Sets the angle of the next bounce (`chbounce_entrypoint_2`; `HitWorld::set_bounce_angle`).
- `start_bounce`: Starts a bounce of a row on the actor (`chbounce_entrypoint_5`; `HitWorld::start_bounce`).

### Rule 18: world forwarding

- `gen_world_forwarding.py` was run after the last body edit, and `--check` is clean. No override rows, no config edit.
- Two files changed: `crates/bt-game/src/world/forward/content_actors_enemies.rs` (`AiServices` with 24 and `WalkerServices` with 63 `not_ported!` methods) and `forward/mod.rs`.

### For W2b (data with decomp symbols)

- `WalkerData`: the nine kind rows and the nine lists of the data overlay (`coaster/data.c`).
- `WalkerHitData`: `D_80800CC4_sucoasterhit` (hit sound), `D_80800CDC_sucoasterhit` (stunned loop), `D_80800CE8_sucoasterhit` and `D_80800D14_sucoasterhit` (stun ring's emitter and particle).

### Integration notes

- `integration/lib_rs.txt`: `pub mod content_enemies_ai_walker;`.
- **MODULES entries** (in my `port_tests/src/lib.rs`), all with the same `candidate`: `content_enemies_ai_walker` with the suffixes none, `_states`, `_attack_range`, `_data`, `_hit`, `_input_control`, `_requests`, `_hit_requests`, `_input_control_requests`.
- `integration/mapping.toml`: four `[[tu]]` blocks, all `ported`. `integration/types.toml`: 15 types. `integration/deviations_sec5.md`: B-10 row.
- Generators: `scratch/walker/gen_specs.py` (specs), `scratch/walker/finish_mutants.py` (mutants; the base list is frozen).

### Deviations and equivalence decisions

- **`hit::update_cue_loop` skips a random draw when no sound source is free** (`func_80800870_sucoasterhit`; found in the coordinator's review; D-W5-106, provisional).
  - The original draws the pitch (`func_800DC178(-0.05, 0.05)`) even if `func_800C4350` hands out no source (0). The port draws only with a source, so its random sequence is then one draw behind.
  - Reachable: a walker is stunned while no sound source is free. The oracle did not draw a new source of 0.
  - Status: deviation, to be fixed in the next walker unit, with a directed case and the mutants of `update_cue_loop`.
- **The message of a state request.** The original sends its message with the low byte unset (uninitialised stack). The port sends 0 there. The plain specs compare the message number only; the `_requests` specs make the request itself a stub and compare the state and the reason of every request.
- **The hit handlers read the attacker without a check.** The original faults without one, the port panics. The cases always have an attacker.
- **`target_in_territory` without a target** panics, where the original reads a position through a null pointer. The cases always have a target.
- **Tiny distances in the cases.** The oracle keeps positions, anchors, rotations and target yaws at 0 or 1e-6 and more, and velocities out of the subnormal range (B-10). A walker exactly on its anchor is a drawn case and agrees.
- **Common traps** are declared for `set_target_speed` and `read_stick` only (a speed beyond `i32` from a drawn scale).
- **`TurnRate`** names its fields after the turn's arguments (factor, dead zone, largest step).
- **`HitFacts`** is the shared first part of the two hit handlers. `emit_ground_ring` and `GroundRing` are not of this unit.
- **B-10**: the row in `integration/deviations_sec5.md` (`b10` in the specs of the functions listed there).
- **The contact hooks return 0.** The original leaves the result of `on_touched`, `on_struck` and `on_shot` unset and nobody reads it; the adapter asserts the port's 0.
- **The expression's acquire is a stub** that stores a handle in the actor, so the path after it is compared; the acquire itself is its own module's.

### Verification

- Unit tests: 7.
- Oracle: 16 runs, w4-o0001 to w4-o0020 (w4-o0011, o0015, o0016 and o0018 were cancelled before they started). The last one, w4-o0020, passed: 9 tests, 129100 cases, 0 mismatches.
- Mutation, scouting rounds w4-0002, w4-0003, w4-0004 (1110 generated mutants and 5 copies): 1009 caught, 2 timeouts (loops), 88 survived, 16 build errors.
  - The survivors led to sharper cases: the notice delay, timers, facing angles at the borders, the senses' answers, the buttons, the hit table, speeds at the borders, the end of the notice.
  - Claimed equivalent:
    - m0212: at a ratio of exactly 0.4 the branch stores 0.4 again.
    - m0886: only the first `STUN_RING_POINTS` (5) places of the array are handed out and read.
  - Corrected later, m0033 (the start without `walker.steer.reset()`): it was claimed equivalent for a block just made as zeroes. `func_800FFECC` keeps the words of a block that is there already, so the reset counts. Unit 5b-1 walkers added that case, and the mutant is caught there (`m0033w`, ticket w6-0001, 790 mismatches in `sucoaster_entrypoint_0`). The number of equivalent ones in the final round below still includes it.
  - Unreachable (the table is constant ROM data): m0522 and m1047. No row of the table has an attack range of 0 or 1. The tool's flag for both is `equivalent`.
  - Compiling copies of the build errors: x001 to x016.
- Mutation, final round: all 1126 mutants on one tree (source hash 11adb01f74ad), in the tickets w4-0010 to w4-0014: 1103 caught, 2 timeouts (endless loops, counted as caught), 5 with the flag `equivalent` (3 equivalent, 2 unreachable), 16 build errors, no other survivor.
  - Each of the 16 build errors has a compiling copy (x001 to x016), and all copies are caught.
  - m0819 and m1047 ran twice. m0819 was claimed equivalent at first and is caught, so the claim is withdrawn. m1047 survived the first ticket and is flagged since.
  - An earlier final round (w4-0008, w4-0009) had 5 survivors, 4 of them in `update_notice`. They led to a directed case, and the round started again.
  - `mut.sh result`: "source hash of the result = source hash of the final tree: yes" for all five tickets.
- `rest_fns.py --repo .` with both plans: 0 open.
- Lints: `check_mapping.py tree`, `lint_port.py`, `gen_tu_map.py --check`, `types_classify.py --check` and `gen_world_forwarding.py --check` are clean, as is `cargo fmt --check` in both repositories. The coordinator ran `cargo clippy -p bt_game_content -p bt_game --all-targets -- -D warnings` and `cargo doc --no-deps -p bt_game_content -p bt_game_core` with `-D warnings` on a copy of the tree in w7: exit 0 for both. Since then only the oracle test and this report have changed; the gate repeats both checks.
- Gate: see the final message (run after this report).
